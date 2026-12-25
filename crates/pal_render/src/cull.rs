//! CPU visibility: chunk + sphere culling, distance LOD with crossfade, and counting-sorted instance lists per view.
use crate::{assets::*, slim::{self, Slim}};
use pal_core::{glam::*, hidden::Hidden, *};

/// Which things a view collects. The far shadow maps are redrawn only every second or fourth frame, so they hold the world alone;
/// everything dynamic goes into a layer of its own that is redrawn every frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Take { All, World, Dynamic, /// the world and dynamic things that stand still
    Still }
/// Convex region; planes point inwards. `lod_add` coarsens shadow LODs; `min_r` drops casters too small to matter.
#[derive(Clone, Copy)]
pub struct View { pub planes: [Vec4; 5], /// lens, watched body, radius there: static things touching this cone get the pipeline that can fade them
    pub lens: Option<(Vec3, Vec3, f32)>, /// the way before 24 Dec 05:50, for comparisons: touching is decided by spheres
    pub lens_by_sphere: bool, /// centre and radius of the hole in a house wall: the same pipeline for what touches it
    pub hole: Vec4, /// seconds since the last frame, 0 for a cut: how far a post goes on its way out or back
    pub dt: f32, pub main: bool, pub lod_add: u32, /// the same for battered build pieces: their folded corners cost 2,000 triangles and are not in the outline
    pub worn_add: u32, pub min_r: f32, pub skinned: bool, pub on: bool, pub take: Take, /// metres in which still things hand over, see `swap_band`
    pub swap: f32 }
impl View {
    pub const OFF: View = View { planes: [Vec4::ZERO; 5], lens: None, lens_by_sphere: false, dt: 0.0, hole: Vec4::ZERO, main: false, lod_add: 0, worn_add: 0, min_r: 0.0, skinned: false, on: false, take: Take::All, swap: 0.0 };
    pub fn aabb(&self, lo: Vec3, hi: Vec3) -> bool { self.planes.iter().all(|p| { let n = p.xyz(); let v = Vec3::select(n.cmpge(Vec3::ZERO), hi, lo); n.dot(v) + p.w >= 0.0 }) }
    #[inline] pub fn sphere(&self, c: Vec3, r: f32) -> bool { for p in &self.planes { if p.x * c.x + p.y * c.y + p.z * c.z + p.w < -r { return false } } true }
    /// Side planes of a perspective camera plus the near plane (projection is infinite).
    pub fn camera(cam: &scene::Camera, aspect: f32) -> View {
        let (r, u, f) = (cam.rot * Vec3::X, cam.rot * Vec3::Y, cam.fwd()); let ty = (cam.fov_y * 0.5).tan() * 1.01; let tx = ty * aspect; let pl = |n: Vec3| { let n = n.normalize(); n.extend(-n.dot(cam.pos)) };
        View { planes: [pl(f * tx + r), pl(f * tx - r), pl(f * ty + u), pl(f * ty - u), pl(f)], lens: None, lens_by_sphere: false, dt: 0.0, hole: Vec4::ZERO, main: true, lod_add: 0, worn_add: 0, min_r: 0.0, skinned: true, on: true, take: Take::All, swap: 0.0 } }
    /// Orthographic light box: four sides and the far plane; open towards the light.
    pub fn light(x: Vec3, y: Vec3, dir: Vec3, c: Vec3, r: f32, depth: f32, lod_add: u32, min_r: f32, skinned: bool) -> View { let pl = |n: Vec3, d: f32| n.extend(d - n.dot(c)); View { planes: [pl(x, r), pl(-x, r), pl(y, r), pl(-y, r), pl(dir, depth)], lens: None, lens_by_sphere: false, dt: 0.0, hole: Vec4::ZERO, main: false, lod_add, worn_add: lod_add.max((min_r > 0.0) as u32), min_r, skinned, on: true, take: Take::All, swap: 0.0 } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
pub enum Kind { Static, Dyn, Skin }
#[derive(Clone, Copy, Debug)]
pub struct Run { pub kind: Kind, pub lod: u32, pub fx: bool, pub holo: bool, pub base: u32, pub count: u32 }
#[derive(Default)]
pub struct List { pub entries: Vec<u32>, pub runs: Vec<Run>, pub tris: u64, tmp: Vec<(u32, u32)>, cnt: Vec<u32>, slim: Slim }
#[derive(Clone, Copy)]
pub struct DynObj { pub c: Vec3, pub r: f32, pub mesh: u32, pub inv_scale: f32, pub skin: bool, /// its place changed since the last frame
    pub moves: bool, /// needs the fx pipeline
    pub fx: bool, pub holo: bool }

/// Does the sphere around `c` touch the way from `a` to `b` of width `r`?
fn near_sphere((a, b, r): (Vec3, Vec3, f32), c: Vec3, radius: f32) -> bool {
    let d = b - a;
    let t = ((c - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0);
    (a + d * t).distance_squared(c) < (radius + r).powi(2)
}
/// Does the way from `a` to `b` pass through the upright box around `c`? `half` = half its size, with the width of the way added.
/// By boxes, not spheres: the sphere of a house front reaches across the whole street, and what counts as touched is drawn without early depth test.
fn meets(a: Vec3, b: Vec3, c: Vec3, half: Vec3) -> bool {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    for k in 0..3 {
        let (at, way) = (a[k] - c[k], b[k] - a[k]);
        if way.abs() < 1e-5 { if at.abs() > half[k] { return false } continue }
        let (p, q) = ((-half[k] - at) / way, (half[k] - at) / way);
        from = from.max(p.min(q)); to = to.min(p.max(q));
    }
    from <= to
}

const FULL: u32 = 63;
/// Share of a level's range in which people, vehicles and the last level of everything hand over; also the most that still things may take.
const SWAP_BAND: f32 = 0.1;
/// Seconds in which a still thing passes from one level to the next. Both are drawn meanwhile, as dots of each other.
const SWAP_TIME: f32 = 0.35;
/// Seconds in which the band follows the speed of the camera: whoever stops sees the dots close, whoever starts never sees a jump.
const SWAP_CALM: f32 = 0.2;
/// Metres of hand-over for the next frame. 0 for a camera that stands: every still thing is then drawn in exactly one level, without dots.
pub fn swap_band(was: f32, moved: f32, dt: f32) -> f32 {
    if dt <= 0.0 { return 0.0 }
    let next = was + (moved / dt * SWAP_TIME - was) * (dt / SWAP_CALM).min(1.0);
    if next > 0.01 { next.min(60.0) } else { 0.0 }
}
fn entry(i: u32, tint_all: bool, fade_in: bool, f: u32) -> u32 { i | (fade_in as u32) << 22 | (tint_all as u32) << 23 | f << 24 }

impl List {
    /// `zoom` scales distances so narrow FOVs keep detail. `hidden`: leaves out static things behind walls, for the camera's view only.
    pub fn build(&mut self, v: &View, cam: Vec3, zoom: f32, meshes: &MeshTab, world: Option<&WorldVis>, hidden: Option<&Hidden>, dynamic: &[DynObj]) {
        self.entries.clear(); self.runs.clear(); self.tris = 0; if !v.on { return }
        self.tmp.clear(); if let Some(w) = world.filter(|_| v.take != Take::Dynamic) { for c in &w.chunks {
            if c.max_r < v.min_r || !v.aabb(c.min, c.max) { continue } let near = (cam - cam.clamp(c.min, c.max)).length() * zoom; if near > c.max_dist * meshes.far || hidden.is_some_and(|h| h.hides(c.bounds.0, c.bounds.1, 0.0)) { continue }
            for i in c.first..c.first + c.count { let o = &w.objs[i as usize]; if o.r < v.min_r || !v.sphere(o.c, o.r) || !w.visible[i as usize] { continue } if hidden.is_some_and(|h| h.hides(o.c, o.half, w.sway[i as usize])) { continue } let m = &meshes.table[o.mesh as usize]; let (far, swap) = (o.c.distance(cam) * o.inv_scale * zoom, v.swap * o.inv_scale * zoom);
                let touches = v.lens.is_some_and(|cone| if v.lens_by_sphere { near_sphere(cone, o.c, o.r) } else { let (from, to, r) = cone; meets(from, to, o.c, o.half + r) });
                if v.main && !v.lens_by_sphere && (touches || self.slim.holds(i)) && slim::is_slim(o) { let keep = self.slim.keep(i, o, v.lens, v.dt); self.emit_share(v, m, far, i, swap, keep) } else { let p = v.hole.truncate(); self.emit(v, m, &m.near, far, i, swap, touches || (v.hole.w > 0.0 && meets(p, p, o.c, o.half + v.hole.w))) } } }
            if v.main { self.slim.end_frame() } }
        self.sort(meshes, Kind::Static); if v.take == Take::World { return }
        for k in [Kind::Dyn, Kind::Skin] { if k == Kind::Skin && !v.skinned { continue } self.tmp.clear(); for (i, o) in dynamic.iter().enumerate() { if o.skin != (k == Kind::Skin) || (o.holo && !v.main) || (o.moves && v.take == Take::Still) || o.r < v.min_r || !v.sphere(o.c, o.r) { continue } let m = &meshes.table[o.mesh as usize]; let d = o.c.distance(cam) * o.inv_scale * zoom; let n = self.tmp.len(); self.emit(v, m, &m.dist, d, i as u32, f32::MAX, o.fx); if o.holo { self.tmp.truncate((n + 1).min(self.tmp.len())); if let Some(t) = self.tmp.get_mut(n) { t.0 = t.0 / 4 * 4 + 2; t.1 |= FULL << 24 } } } self.sort(meshes, k) }
    }
    /// One still thing of which only the share `keep` is drawn, as even dots over all of it.
    fn emit_share(&mut self, v: &View, m: &MeshGpu, d: f32, i: u32, swap: f32, keep: f32) {
        if keep <= 0.0 { return } if keep >= 1.0 { return self.emit(v, m, &m.near, d, i, swap, false) }
        let n = self.tmp.len(); self.emit(v, m, &m.near, d, i, 0.0, true); self.tmp.truncate(n + 1);
        if let Some(t) = self.tmp.get_mut(n) { t.0 = t.0 / 4 * 4 + 1; t.1 = entry(i, m.tint_all, false, (((1.0 - keep) * FULL as f32) as u32).min(FULL - 1)) | slim::WHOLE }
    }
    #[inline] fn emit(&mut self, v: &View, m: &MeshGpu, dist: &[f32; 5], d: f32, i: u32, swap: f32, fx: bool) {
        if m.no_shadow && !v.main { return } let n = m.lods as usize; for l in 0..n { let e = dist[l]; if d >= e { continue }
            // a standing crop's next level is a closed roof as high as its near plants: as their shadow it put the whole near field in the dark, with a hard edge
            if !v.main { if l == 0 && m.battered && !m.worn && v.worn_add > 0 { return } let l = (l as u32 + if m.battered { v.worn_add } else { v.lod_add }).min(m.lods - 1); self.tmp.push(((m.lod0 + l) * 4 + fx as u32, entry(i, m.tint_all, false, FULL))); return }
            let most = e * SWAP_BAND; let s = e - if l + 1 < n { swap.min(most) } else { most }; if d < s { self.tmp.push(((m.lod0 + l as u32) * 4 + fx as u32, entry(i, m.tint_all, false, FULL))) } else { let f = (((d - s) / (e - s)) * 62.0) as u32; self.tmp.push(((m.lod0 + l as u32) * 4 + 1, entry(i, m.tint_all, false, f))); if l + 1 < n { self.tmp.push(((m.lod0 + l as u32 + 1) * 4 + 1, entry(i, m.tint_all, true, f))) } }
            return } }
    fn sort(&mut self, meshes: &MeshTab, kind: Kind) {
        if self.tmp.is_empty() { return } let k = meshes.lods.len() * 4; self.cnt.clear(); self.cnt.resize(k + 1, 0); for t in &self.tmp { self.cnt[t.0 as usize + 1] += 1 }
        let base = self.entries.len() as u32; let mut acc = base; for i in 0..k { let c = self.cnt[i + 1]; self.cnt[i] = acc; if c > 0 { let l = &meshes.lods[i / 4]; self.runs.push(Run { kind, lod: i as u32 / 4, fx: i % 4 == 1, holo: i % 4 == 2, base: acc, count: c }); self.tris += (l.count.iter().sum::<u32>() / 3) as u64 * c as u64 } acc += c }
        self.entries.resize(acc as usize, 0); for t in &self.tmp { let p = &mut self.cnt[t.0 as usize]; self.entries[*p as usize] = t.1; *p += 1 }
    }
}

#[cfg(test)]
mod swap_tests { use super::*;
    fn run(mut band: f32, speed: f32, secs: f32) -> f32 { let dt = 1.0 / 60.0; for _ in 0..(secs / dt) as u32 { band = swap_band(band, speed * dt, dt) } band }
    #[test] fn who_stands_sees_one_level_only() { assert_eq!(run(0.0, 0.0, 1.0), 0.0); assert_eq!(run(run(0.0, 8.0, 2.0), 0.0, 1.5), 0.0) }
    #[test] fn a_runner_passes_a_level_in_its_time() { let b = run(0.0, 8.0, 2.0); assert!((b - 8.0 * SWAP_TIME).abs() < 0.05, "{b}") }
    #[test] fn a_frozen_picture_has_no_band() { assert_eq!(swap_band(3.0, 0.0, 0.0), 0.0) }
}

#[cfg(test)] mod meets_tests {
    use super::*;
    #[test] fn only_what_is_in_the_way() {
        let (eye, man) = (vec3(0.0, 2.0, 4.0), vec3(0.0, 1.5, 0.0)); let near = |c: Vec3, half: Vec3| meets(eye, man, c, half + 1.0);
        assert!(near(vec3(0.3, 1.8, 2.0), Vec3::splat(0.2)), "a post between lens and player");
        assert!(!near(vec3(4.0, 10.0, 0.0), vec3(0.3, 10.0, 15.0)), "a house front four metres to the side");
        assert!(near(vec3(0.0, 1.0, 9.0), vec3(3.0, 3.0, 5.0)), "the lens stands inside the box");
        assert!(!near(vec3(0.0, 1.8, -3.0), Vec3::splat(0.5)), "behind the player");
    }
}
