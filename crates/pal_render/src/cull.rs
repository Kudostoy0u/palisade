//! CPU visibility: chunk + sphere culling, distance LOD with crossfade, and counting-sorted instance lists per view.
use crate::assets::*;
use pal_core::{glam::*, *};

/// Which things a view collects. The far shadow maps are redrawn only every second or fourth frame, so they hold the world alone;
/// everything dynamic goes into a layer of its own that is redrawn every frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Take { All, World, Dynamic, /// the world and dynamic things that stand still
    Still }
/// Convex region; planes point inwards. `lod_add` coarsens shadow LODs; `min_r` drops casters too small to matter.
#[derive(Clone, Copy)]
pub struct View { pub planes: [Vec4; 5], /// lens, watched body, radius there: static things touching this cone get the pipeline that can fade them
    pub lens: Option<(Vec3, Vec3, f32)>, pub main: bool, pub lod_add: u32, /// the same for battered build pieces: their folded corners cost 2,000 triangles and are not in the outline
    pub worn_add: u32, pub min_r: f32, pub skinned: bool, pub on: bool, pub take: Take }
impl View {
    pub const OFF: View = View { planes: [Vec4::ZERO; 5], lens: None, main: false, lod_add: 0, worn_add: 0, min_r: 0.0, skinned: false, on: false, take: Take::All };
    pub fn aabb(&self, lo: Vec3, hi: Vec3) -> bool { self.planes.iter().all(|p| { let n = p.xyz(); let v = Vec3::select(n.cmpge(Vec3::ZERO), hi, lo); n.dot(v) + p.w >= 0.0 }) }
    #[inline] pub fn sphere(&self, c: Vec3, r: f32) -> bool { for p in &self.planes { if p.x * c.x + p.y * c.y + p.z * c.z + p.w < -r { return false } } true }
    /// Side planes of a perspective camera plus the near plane (projection is infinite).
    pub fn camera(cam: &scene::Camera, aspect: f32) -> View {
        let (r, u, f) = (cam.rot * Vec3::X, cam.rot * Vec3::Y, cam.fwd()); let ty = (cam.fov_y * 0.5).tan() * 1.01; let tx = ty * aspect; let pl = |n: Vec3| { let n = n.normalize(); n.extend(-n.dot(cam.pos)) };
        View { planes: [pl(f * tx + r), pl(f * tx - r), pl(f * ty + u), pl(f * ty - u), pl(f)], lens: None, main: true, lod_add: 0, worn_add: 0, min_r: 0.0, skinned: true, on: true, take: Take::All } }
    /// Orthographic light box: four sides and the far plane; open towards the light.
    pub fn light(x: Vec3, y: Vec3, dir: Vec3, c: Vec3, r: f32, depth: f32, lod_add: u32, min_r: f32, skinned: bool) -> View { let pl = |n: Vec3, d: f32| n.extend(d - n.dot(c)); View { planes: [pl(x, r), pl(-x, r), pl(y, r), pl(-y, r), pl(dir, depth)], lens: None, main: false, lod_add, worn_add: lod_add.max((min_r > 0.0) as u32), min_r, skinned, on: true, take: Take::All } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
pub enum Kind { Static, Dyn, Skin }
#[derive(Clone, Copy, Debug)]
pub struct Run { pub kind: Kind, pub lod: u32, pub fx: bool, pub holo: bool, pub base: u32, pub count: u32 }
#[derive(Default)]
pub struct List { pub entries: Vec<u32>, pub runs: Vec<Run>, pub tris: u64, tmp: Vec<(u32, u32)>, cnt: Vec<u32> }
#[derive(Clone, Copy)]
pub struct DynObj { pub c: Vec3, pub r: f32, pub mesh: u32, pub inv_scale: f32, pub skin: bool, /// its place changed since the last frame
    pub moves: bool, /// needs the fx pipeline
    pub fx: bool, pub holo: bool }

const FULL: u32 = 63;
fn entry(i: u32, tint_all: bool, fade_in: bool, f: u32) -> u32 { i | (fade_in as u32) << 22 | (tint_all as u32) << 23 | f << 24 }

impl List {
    /// `zoom` scales distances so narrow FOVs keep detail.
    pub fn build(&mut self, v: &View, cam: Vec3, zoom: f32, meshes: &MeshTab, world: Option<&WorldVis>, dynamic: &[DynObj]) {
        self.entries.clear(); self.runs.clear(); self.tris = 0; if !v.on { return }
        self.tmp.clear(); if let Some(w) = world.filter(|_| v.take != Take::Dynamic) { for c in &w.chunks {
            if c.max_r < v.min_r || !v.aabb(c.min, c.max) { continue } let near = (cam - cam.clamp(c.min, c.max)).length() * zoom; if near > c.max_dist * meshes.far { continue }
            for i in c.first..c.first + c.count { let o = &w.objs[i as usize]; if o.r < v.min_r || !v.sphere(o.c, o.r) || !w.visible[i as usize] { continue } let m = &meshes.table[o.mesh as usize]; self.emit(v, m, &m.near, o.c.distance(cam) * o.inv_scale * zoom, i, v.lens.is_some_and(|(a, b, r)| { let d = b - a; let t = ((o.c - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); (a + d * t).distance_squared(o.c) < (o.r + r).powi(2) })) } } }
        self.sort(meshes, Kind::Static); if v.take == Take::World { return }
        for k in [Kind::Dyn, Kind::Skin] { if k == Kind::Skin && !v.skinned { continue } self.tmp.clear(); for (i, o) in dynamic.iter().enumerate() { if o.skin != (k == Kind::Skin) || (o.holo && !v.main) || (o.moves && v.take == Take::Still) || o.r < v.min_r || !v.sphere(o.c, o.r) { continue } let m = &meshes.table[o.mesh as usize]; let d = o.c.distance(cam) * o.inv_scale * zoom; let n = self.tmp.len(); self.emit(v, m, &m.dist, d, i as u32, o.fx); if o.holo { self.tmp.truncate((n + 1).min(self.tmp.len())); if let Some(t) = self.tmp.get_mut(n) { t.0 = t.0 / 4 * 4 + 2; t.1 |= FULL << 24 } } } self.sort(meshes, k) }
    }
    #[inline] fn emit(&mut self, v: &View, m: &MeshGpu, dist: &[f32; 5], d: f32, i: u32, fx: bool) {
        if m.no_shadow && !v.main { return } let n = m.lods as usize; for l in 0..n { let e = dist[l]; if d >= e { continue }
            if !v.main { let l = (l as u32 + if m.battered { v.worn_add } else { v.lod_add }).min(m.lods - 1); self.tmp.push(((m.lod0 + l) * 4 + fx as u32, entry(i, m.tint_all, false, FULL))); return }
            let s = e * 0.9; if d < s { self.tmp.push(((m.lod0 + l as u32) * 4 + fx as u32, entry(i, m.tint_all, false, FULL))) } else { let f = (((d - s) / (e - s)) * 62.0) as u32; self.tmp.push(((m.lod0 + l as u32) * 4 + 1, entry(i, m.tint_all, false, f))); if l + 1 < n { self.tmp.push(((m.lod0 + l as u32 + 1) * 4 + 1, entry(i, m.tint_all, true, f))) } }
            return } }
    fn sort(&mut self, meshes: &MeshTab, kind: Kind) {
        if self.tmp.is_empty() { return } let k = meshes.lods.len() * 4; self.cnt.clear(); self.cnt.resize(k + 1, 0); for t in &self.tmp { self.cnt[t.0 as usize + 1] += 1 }
        let base = self.entries.len() as u32; let mut acc = base; for i in 0..k { let c = self.cnt[i + 1]; self.cnt[i] = acc; if c > 0 { let l = &meshes.lods[i / 4]; self.runs.push(Run { kind, lod: i as u32 / 4, fx: i % 4 == 1, holo: i % 4 == 2, base: acc, count: c }); self.tris += (l.count.iter().sum::<u32>() / 3) as u64 * c as u64 } acc += c }
        self.entries.resize(acc as usize, 0); for t in &self.tmp { let p = &mut self.cnt[t.0 as usize]; self.entries[*p as usize] = t.1; *p += 1 }
    }
}
