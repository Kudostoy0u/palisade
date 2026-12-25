//! Far versions of the dearest meshes of the city. [`improve`] runs once, after everything is registered; names, first levels' shape, origins and
//! colliders stay as their designers made them. Nothing here is drawn by hand: every level is derived from the near one, so it follows when that changes.
//!
//! What saves triangles, in the order in which it is applied:
//! 1. **Buried faces.** Our parts are whole boxes; the backs and ends that lie inside a wall, between two setts or against the next house can never be seen.
//!    Rays from every face decide it ([`seen`]). Costs nothing visible, so the first level gets it as well.
//! 2. **Rows of vertices.** Broad faces are cut up near by, so that shade has somewhere to live. Further off the same parts are used uncut, and each corner
//!    takes the mean shade of the near mesh around it ([`shade`]), so the brightness does not jump at the change.
//! 3. **Chamfers and slivers.** A chamfer or a face goes only once it is thinner than a fraction of a pixel ([`px`]) at the distance where its level begins.
use crate::clutter::{self, util::*, Prop};
use glam::Vec3A;
use pal_core::mesh::*;
use pal_core::*;
use rayon::prelude::*;
use std::collections::HashMap;

/// What stands against a mesh wherever the city uses it, for the test which faces can be seen.
#[derive(Clone, Copy, PartialEq)]
enum Site { /// stands free: only the ground under it hides anything
    Free, /// a bay of the closed storeys: house behind, the next bays left and right
    Bay, /// lies in the ground: nobody is ever below it
    Paved, /// hangs or stands in the air: nothing hides it but itself
    Air }
/// (mesh, where it stands, distances at which levels 0 to 3 end; beyond that the designer's coarsest). The house fronts and the hall's windows keep their last level here to the end: the designer's coarsest `front_a`, `front_c` and `back` have no windows. A level that would save nothing is left out by [`levels`].
/// `KEEP`: the levels stay as the designer drew them and only lose their buried faces.
const KEEP: [f32; 4] = [0.0; 4];
/// No coarser level after this: one thin bar may go when it is under a pixel, but a row of them is a railing, and a needle or a flagpole is the skyline.
const END: f32 = 5000.0;
// the pavements are not Paved: along the cross streets they stand half a metre over the edge of their terrace, and one looks up at them from the lower one
const LIST: &[(&str, Site, [f32; 4])] = &[
    ("city/front_a", Site::Bay, [66.0, 140.0, 300.0, END]), ("city/front_b", Site::Bay, [66.0, 140.0, 300.0, END]), ("city/front_c", Site::Bay, [66.0, 140.0, 300.0, END]), ("city/back", Site::Bay, [66.0, 140.0, 300.0, END]),
    ("city/pavement", Site::Air, [46.0, 120.0, 260.0, 800.0]), ("city/pavement_up", Site::Air, [46.0, 120.0, 260.0, 800.0]), ("city/street", Site::Paved, KEEP), ("city/street_up", Site::Paved, KEEP),
    ("city/hoarding", Site::Free, [46.0, 140.0, 600.0, 1600.0]), ("city/press", Site::Free, [66.0, 140.0, 300.0, 800.0]), ("city/fire_stair", Site::Air, [50.0, END, END, END]), ("city/pavilion", Site::Free, [60.0, 140.0, 300.0, 800.0]),
    ("city/tram", Site::Free, [60.0, 140.0, 300.0, 800.0]), ("city/hall_window", Site::Air, [60.0, 240.0, END, END]), ("city/arcade", Site::Air, [50.0, 140.0, 400.0, 1600.0]), ("city/quoin", Site::Air, [60.0, 200.0, 600.0, 1600.0]),
    ("city/stakes", Site::Free, [120.0, 240.0, 480.0, 1200.0]), ("city/shaft", Site::Air, [80.0, 200.0, 500.0, 1600.0]), ("city/tank", Site::Free, [60.0, 130.0, 300.0, 800.0]), ("city/gangway", Site::Air, [60.0, END, END, END]), ("city/kiosk", Site::Free, [40.0, 100.0, 220.0, 800.0]),
    ("city/tower_step", Site::Air, [80.0, END, END, END]), ("city/tower_dome", Site::Air, [80.0, END, END, END]), ("city/parapet", Site::Air, [40.0, END, END, END]), ("city/span", Site::Air, [60.0, 140.0, END, END]),
    ("city/street_foot0", Site::Paved, KEEP), ("city/street_foot1", Site::Paved, KEEP), ("city/street_crest0", Site::Paved, KEEP), ("city/street_crest1", Site::Paved, KEEP),
    ("clutter/van", Site::Free, KEEP), ("clutter/car_sedan", Site::Free, KEEP), ("clutter/car_pickup", Site::Free, KEEP), ("clutter/market_stall", Site::Free, KEEP), ("clutter/crate_stack", Site::Free, KEEP),
];

/// Metres covered by one pixel at `d` metres, on the full height of the target screen (1,664 lines, 54 degrees).
fn px(d: f32) -> f32 { d * 0.000_618 }

fn prop(name: &str) -> Option<&'static Prop> {
    let (group, n) = name.split_once('/')?; if group == "clutter" { return clutter::all().into_iter().find(|q| q.name == n) }
    crate::REGIONS.iter().find(|r| r.0 == group)?.1.iter().find(|q| q.name == n)
}
/// The off switch: `false` gives every mesh back exactly as its designer registered it. For one run without the mesh cache: `CITY_FAR_OFF=1`.
pub const ON: bool = true;
/// Puts the better levels in place. Unknown names are skipped, so a renamed mesh simply keeps its designer's levels.
pub fn improve(reg: &mut MeshRegistry) { for g in ["city", "clutter"] { improve_group(reg, g) } }
/// The same for the meshes `group/...` only. Each group's `register` calls this once, at its end: a second run would work on levels that are already reduced.
pub fn improve_group(reg: &mut MeshRegistry, group: &str) { if !ON || std::env::var_os("CITY_FAR_OFF").is_some() { return } let v: Vec<MeshAsset> = LIST.par_iter().filter(|q| q.0.split('/').next() == Some(group)).filter_map(|(n, site, d)| improved(reg, n, *site, *d)).collect(); for a in v { reg.replace(a); } }
fn improved(reg: &MeshRegistry, name: &str, site: Site, d: [f32; 4]) -> Option<MeshAsset> {
    let a = reg.asset(reg.get(name)?); let l = levels(a, prop(name)?, site, d); let (lods, lod_dist) = l.into_iter().map(|(m, d)| (m.optimized(), d)).unzip();
    Some(MeshAsset { name: a.name.clone(), lods, lod_dist, shapes: a.shapes.clone(), min: a.min, max: a.max })
}
/// All levels of one mesh, for the pictures and tests.
pub fn levels_of(reg: &MeshRegistry, name: &str) -> Option<MeshAsset> { let (n, site, d) = LIST.iter().find(|q| q.0 == name)?; improved(reg, n, *site, *d) }
pub fn names() -> impl Iterator<Item = &'static str> { LIST.iter().map(|q| q.0) }
/// Any mesh without its buried faces, seen from everywhere.
pub fn bare(m: &MeshData) -> MeshData { seen(m, &MeshData::new(), Site::Air) }
fn levels(a: &MeshAsset, q: &Prop, site: Site, d: [f32; 4]) -> Vec<(MeshData, f32)> {
    let near = &a.lods[0]; let around = neighbours(near, site); let alone = if site == Site::Bay { MeshData::new() } else { around.clone() };
    if d == KEEP { return a.lods.iter().zip(&a.lod_dist).map(|(m, d)| (seen(m, &around, site), *d)).collect() } let end = a.lod_dist.last().copied().unwrap_or(5000.0);
    // the first level takes nothing for granted behind a front: the machine hall is open up to the closed storeys, there one looks at their backs
    let blunt = { let mut k = K::new(0, q.r); (q.f)(&mut k); unbevel(&k.m) }; let pixels: Vec<f32> = d[..3].iter().filter(|x| **x < end).map(|x| px(*x)).collect();
    let (first, far) = rayon::join(|| seen(near, &alone, site), || far_seen(&blunt, &around, site, &pixels)); let mut l: Vec<(MeshData, f32)> = vec![(first, d[0].min(end))]; let tree = Rays::new(near, 0);
    for (k, m) in far.into_iter().enumerate() {
        let m = shade(m, near, &tree); let to = d[k + 1].min(end);
        // not worth a level of its own: the one before it reaches further instead
        if m.tris() * 100 > l[l.len() - 1].0.tris() * 88 { if let Some(e) = l.last_mut() { e.1 = to } } else { l.push((m, to)) }
    }
    // beyond that the designer's own coarsest one, if there is one that is really coarser
    if let Some(m) = a.lods.last().filter(|_| a.lods.len() > 1 && end > d[3]) { if m.tris() < l[l.len() - 1].0.tris() { l.push((m.clone(), end)) } } if let Some(e) = l.last_mut() { e.1 = end } l
}

/// One placed piece of a block: its registered mesh, where it stands, its scale and tint, as in `WorldObject`.
pub struct Piece<'a> { pub mesh: &'a MeshAsset, pub pos: Vec3, pub rot: Quat, pub scale: f32, pub tint: [u8; 4] }
/// One closed mesh for a whole block, once for each distance in `from` (metres, ascending): everything that stands there, in the level it has at that distance,
/// in its real colours, without anything that cannot be seen from outside. Glass stays glass, and what can be seen through it stays behind it. Corners are relative
/// to `origin`. It has no collider and takes seconds, not milliseconds: build it with the world and keep it, not at every start.
pub fn shell(pieces: &[Piece], origin: Vec3, from: &[f32]) -> Vec<MeshData> {
    from.iter().map(|d| { let parts: Vec<MeshData> = pieces.par_iter().filter_map(|q| { let l = q.mesh.lod_dist.iter().position(|x| d < x)?; let mut m = q.mesh.lods[l].clone().transform(Mat4::from_scale_rotation_translation(Vec3::splat(q.scale), q.rot, q.pos - origin)); let slots = m.verts.iter().any(|v| v.flags != 0);
            for v in &mut m.verts { if !slots || v.flags & 1 != 0 { for k in 0..3 { v.col[k] = (v.col[k] as u32 * q.tint[k] as u32 / 255) as u8 } } v.flags = 0; } Some(m) }).collect();
        let mut all = MeshData::new(); for m in &parts { all.append(m); } let ground = neighbours(&all, Site::Free); far_seen(&all, &ground, Site::Free, &[px(*d) * 0.6]).pop().unwrap_or_default().optimized() }).collect()
}

/// Solid things that always stand against the mesh. They hide faces, they are never drawn.
/// The same solids for a picture of the mesh alone.
pub fn context(reg: &MeshRegistry, name: &str) -> MeshData { LIST.iter().find(|q| q.0 == name).and_then(|q| Some(neighbours(&reg.asset(reg.get(name)?).lods[0], q.1))).unwrap_or_default() }
fn neighbours(m: &MeshData, site: Site) -> MeshData {
    let (lo, hi) = m.bounds(); let slab = |a: Vec3, b: Vec3| bbox(b - a, 0.0, 1).at((a + b) * 0.5); let mut o = MeshData::new();
    match site {
        Site::Bay => { o.append(&slab(vec3(-7.5, -0.4, 0.26), vec3(7.5, 15.72, 5.0))); for q in [-1.0f32, 1.0] { let (a, b) = (q * 2.501, q * 7.5); o.append(&slab(vec3(a.min(b), 0.0, -0.249), vec3(a.max(b), 14.6, 0.3))); } }
        Site::Free => { o.append(&slab(vec3(lo.x - 30.0, lo.y - 1.0, lo.z - 30.0), vec3(hi.x + 30.0, lo.y - 0.002, hi.z + 30.0))); }
        Site::Paved | Site::Air => {} } o
}
fn see_through(m: u8) -> bool { Mat::from_u8(m).info().flags & (material::M_GLASS | material::M_CUTOUT) != 0 }

/// The mesh without the faces nobody can see. Its look does not change from anywhere, also not from inside.
fn seen(m: &MeshData, around: &MeshData, site: Site) -> MeshData { let rock = Rock::new(m, around, site, true); let open = visible(m, &rock, site, 0.05, &vec![1; m.tris()]); only(m, &open) }
fn only(m: &MeshData, keep: &[bool]) -> MeshData { let mut o = m.clone(); o.idx = m.idx.chunks_exact(3).zip(keep).filter(|x| *x.1).flat_map(|x| x.0.iter().copied()).collect(); o.compact() }
/// Which triangles can be seen, from at least `need` directions at one spot (0 = not asked). A face of which a few samples showed nothing needs more than
/// one: it is either half covered, with a strip in full view, or the flank of a joint, which nobody sees from afar.
/// Samples `step` metres apart, so that no visible strip falls between two of them; each looks in its own
/// third of the directions, its neighbours in the others.
fn visible(m: &MeshData, rock: &Rock, site: Site, step: f32, need: &[u8]) -> Vec<bool> {
    let dirs = sphere_dirs(160);
    m.idx.par_chunks_exact(3).zip(need).map(|(c, need)| { if *need == 0 { return false } if see_through(m.verts[c[0] as usize].mat) { return true } let (p, nn, area) = tri(m, c); if area < 1e-9 { return false } let long = [(0, 1), (1, 2), (2, 0)].iter().map(|(a, b)| p[*a].distance(p[*b])).fold(0.0, f32::max); let side = ((long / step).ceil() as usize).clamp(4, 40); let near = facing(&dirs, nn, site == Site::Paved && p.iter().all(|q| q.y < 0.5));
        samples(side).enumerate().any(|(n, (u, v))| { let o = p[0] + (p[1] - p[0]) * u + (p[2] - p[0]) * v + nn * 0.0015; let (mut inside, mut free) = (0, 0); if rock.covered(o, nn) { return false } for d in near.iter().skip(n % 3).step_by(3) { match rock.look(o, *d) { Look::Free => { free += 1; if free >= *need { return true } } Look::Inside => { inside += 1; if inside > 2 { return false } } Look::Blocked => {} } } false }) }).collect()
}
/// The mesh as it can be seen from afar, once for each pixel size (metres, ascending): without buried faces and without those too thin to be drawn there.
fn far_seen(m: &MeshData, around: &MeshData, site: Site, pixels: &[f32]) -> Vec<MeshData> {
    let (Some(first), Some(last)) = (pixels.first(), pixels.last()) else { return vec![] }; let flat = Flat::new(m, around, site); let keep = flat.keep(m, *first);
    // the coarsest level is what hides things, so a face behind a lath that goes later on is still there when it does
    let rock = Rock::new(&only(m, &flat.keep(m, *last)), around, site, false); let need: Vec<u8> = keep.iter().zip(&flat.face).map(|(k, f)| if !k { 0 } else if flat.of[*f].0 > 0.0 { 1 } else { 5 }).collect(); let open = visible(m, &rock, site, first.max(0.05), &need);
    pixels.iter().map(|px| { let k: Vec<bool> = flat.keep(m, *px).iter().zip(&open).map(|(a, b)| *a && *b).collect(); only(m, &k) }).collect()
}
/// The flat faces of a mesh and how much of each can be seen.
struct Flat { /// of each triangle
    face: Vec<usize>, /// of each face: width as it can be seen, real width, broadest of its part
    of: Vec<(f32, f32, bool)> }
impl Flat {
    fn new(m: &MeshData, around: &MeshData, site: Site) -> Flat {
        let rock = Rock::new(m, around, site, false); let dirs = sphere_dirs(48); let (face, part) = faces(m); let n = face.iter().max().map_or(0, |x| x + 1);
        let open: Vec<f32> = m.idx.par_chunks_exact(3).map(|c| { if see_through(m.verts[c[0] as usize].mat) { return 1.0 } let (p, nn, _) = tri(m, c); let near = facing(&dirs, nn, site == Site::Paved && p.iter().all(|q| q.y < 0.5)); let (mut s, mut w) = (0.0f32, 1e-6f32);
            for (u, v) in samples(3) { let o = p[0] + (p[1] - p[0]) * u + (p[2] - p[0]) * v + nn * 0.0015; for d in &near { let k = d.dot(nn); w += k; if rock.free(o, *d) { s += k } } } s / w }).collect();
        // per flat face: area, extent, how open it is, part it belongs to
        let mut f = vec![(0.0f32, Vec3::splat(f32::MAX), Vec3::splat(f32::MIN), 0.0f32, 0usize); n]; for (t, c) in m.idx.chunks_exact(3).enumerate() { let (p, _, a) = tri(m, c); let e = &mut f[face[t]]; e.0 += a; for q in p { e.1 = e.1.min(q); e.2 = e.2.max(q) } e.3 += a * open[t]; e.4 = part[t] }
        // a face deep in a joint shows only a part of its width
        let wide: Vec<f32> = f.iter().map(|(a, lo, hi, ..)| a / (*hi - *lo).length().max(1e-3)).collect(); let girth: Vec<f32> = f.iter().zip(&wide).map(|((a, _, _, o, _), w)| w * (o / a.max(1e-9) * 2.0).min(1.0)).collect();
        let mut most = vec![0.0f32; part.iter().max().map_or(0, |x| x + 1)]; for (g, q) in girth.iter().zip(&f) { most[q.4] = most[q.4].max(*g) }
        Flat { face, of: girth.iter().zip(&wide).zip(&f).map(|((g, w), q)| (*g, *w, *g >= most[q.4] * 0.999)).collect() }
    }
    /// The broadest face of a part carries its colour and goes last; the flanks of a bar or a sill go when they are under a pixel. A broad face that shows
    /// only through a joint closes that joint: without it one could look through the mesh. Whether a broad face is hidden is for [`visible`] to say, the few samples here can miss a strip.
    fn keep(&self, m: &MeshData, pixel: f32) -> Vec<bool> { let k: Vec<bool> = self.of.iter().map(|(g, w, most)| *w > pixel * 2.0 || *g > pixel * if *most { FACE } else { FLANK }).collect(); m.idx.chunks_exact(3).enumerate().map(|(t, c)| see_through(m.verts[c[0] as usize].mat) || k[self.face[t]]).collect() }
}
/// Share of a pixel under which a face is dropped: the broadest of its part, and the others.
const FACE: f32 = 0.4; const FLANK: f32 = 0.9;
fn tri(m: &MeshData, c: &[u32]) -> ([Vec3; 3], Vec3, f32) { let p = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); let n = (p[1] - p[0]).cross(p[2] - p[0]); (p, n.normalize_or(Vec3::Y), n.length() * 0.5) }
/// Points spread over a triangle, the middle first.
fn samples(side: usize) -> impl Iterator<Item = (f32, f32)> { std::iter::once((0.333, 0.333)).chain((0..side).flat_map(move |i| (0..side - i).map(move |j| ((i as f32 + 0.3) / side as f32, (j as f32 + 0.3) / side as f32)))) }
/// Directions a viewer of this side can be in, straight ahead first. Nobody is ever below what lies in the
/// ground, but where a terrace ends one sees its sides from lower down; the wires over the street are not in it.
fn facing(dirs: &[Vec3], n: Vec3, in_ground: bool) -> Vec<Vec3> { let mut v: Vec<Vec3> = dirs.iter().copied().filter(|d| d.dot(n) > 0.02 && (!in_ground || d.y > if n.y.abs() < 0.5 { -1.0 } else { 0.0 })).collect(); v.sort_by(|a, b| b.dot(n).total_cmp(&a.dot(n))); v }
/// What a ray from a face meets. `Free`: somebody can stand there and see the face, far away or in a room of the same mesh (a ceiling is seen only from below).
enum Look { Free, Blocked, Inside }
/// Everything opaque around a face. A ray that comes out through the back of a triangle started inside a solid part.
/// `own` = the mesh itself, `around` = its surroundings, counted on in `nrm`; `close` = the viewer may be inside it (first level), else he is at least 40 m away; `open` = the surroundings are ground to stand on, not houses.
struct Rock { own: Rays, around: Rays, nrm: Vec<Vec3>, reach: f32, close: bool, open: bool }
impl Rock {
    fn new(m: &MeshData, around: &MeshData, site: Site, close: bool) -> Rock {
        let mut s = MeshData::new(); s.verts = m.verts.clone(); s.idx = m.idx.chunks_exact(3).filter(|c| !see_through(m.verts[c[0] as usize].mat)).flatten().copied().collect(); let own = s.tris() as u32; let (lo, hi) = s.bounds();
        Rock { nrm: [&s, around].iter().flat_map(|m| m.idx.chunks_exact(3).map(|c| tri(m, c).1)).collect(), own: Rays::new(&s, 0), around: Rays::new(around, own), close, open: site != Site::Bay, reach: (hi - lo).length() + 1.0 }
    }
    fn look(&self, o: Vec3, d: Vec3) -> Look {
        let far = self.around.nearest(o, d, self.reach); let own = self.own.nearest(o, d, far.map_or(self.reach, |h| h.0));
        match own.or(far) { None => Look::Free, Some((_, t)) if self.nrm[t as usize].dot(d) > 0.0 => Look::Inside,
            // from afar a face is seen only along a line that leaves the mesh; the ground is no obstacle to somebody who stands on it lower down
            Some((x, _)) => if x > ROOM && if own.is_some() { self.close } else { self.open } { Look::Free } else { Look::Blocked } }
    }
    /// `look` is `Free`, for a viewer who is not inside the mesh (`close` is false). Any hit of the mesh itself will do, so it is much quicker.
    fn free(&self, o: Vec3, d: Vec3) -> bool {
        let far = self.around.nearest(o, d, self.reach); if far.is_some_and(|(x, t)| x <= ROOM || !self.open || self.nrm[t as usize].dot(d) > 0.0) { return false }
        !self.own.any(o, d, far.map_or(self.reach, |h| h.0))
    }
    /// Something lies flat against the face here.
    fn covered(&self, o: Vec3, n: Vec3) -> bool { self.own.any(o, n, 0.006) || self.around.any(o, n, 0.006) }
}
/// A box tree over triangles that looks into the nearer half first. With `pal_core::mesh::TriBvh` the whole file took two and a half times as long;
/// where two faces lie in one place, or a ray grazes an edge, the two may name another triangle.
struct Rays { nodes: Vec<Node>, /// corner, two edges, number
    tris: Vec<(Vec3, Vec3, Vec3, u32)> }
/// `n` triangles from `a` on, or (`n` = 0) two halves: the next node and node `a`.
struct Node { lo: Vec3A, hi: Vec3A, a: u32, n: u32 }
struct Leaf { t: (Vec3, Vec3, Vec3, u32), lo: Vec3A, hi: Vec3A, mid: Vec3A }
type Span = (Vec3A, Vec3A);
impl Rays {
    /// The triangles of `m`, counted from `first` on.
    fn new(m: &MeshData, first: u32) -> Rays {
        let mut l: Vec<Leaf> = m.idx.chunks_exact(3).zip(first..).map(|(c, i)| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); let (lo, hi) = (a.min(b).min(c), a.max(b).max(c)); Leaf { t: (a, b - a, c - a, i), lo: lo.into(), hi: hi.into(), mid: ((lo + hi) * 0.5).into() } }).collect();
        let mut nodes = Vec::with_capacity(l.len()); if !l.is_empty() { Self::split(&mut l, 0, &mut nodes) } Rays { nodes, tris: l.into_iter().map(|x| x.t).collect() }
    }
    /// Halves where the surface of the two boxes times their triangles is smallest.
    fn split(l: &mut [Leaf], at: u32, nodes: &mut Vec<Node>) {
        const BINS: usize = 12; let none: Span = (Vec3A::splat(f32::MAX), Vec3A::splat(f32::MIN)); let join = |a: Span, b: Span| (a.0.min(b.0), a.1.max(b.1)); let cost = |s: Span, n: usize| { let d = (s.1 - s.0).max(Vec3A::ZERO); (d.x * d.y + d.y * d.z + d.z * d.x) * n as f32 };
        let all = l.iter().fold(none, |s, x| join(s, (x.lo, x.hi))); let mid = l.iter().fold(none, |s, x| join(s, (x.mid, x.mid))); let size = mid.1 - mid.0;
        // a flat box is made a hair thicker, or a grazing ray is lost to rounding
        let hair = all.0.abs().max(all.1.abs()) * 1e-6 + 1e-5; let id = nodes.len(); nodes.push(Node { lo: all.0 - hair, hi: all.1 + hair, a: at, n: l.len() as u32 }); if l.len() <= 2 { return }
        let mut best = (cost(all, l.len()), None);
        for ax in (0..3).filter(|ax| size[*ax] > 1e-6) {
            let bin = |x: &Leaf| (((x.mid[ax] - mid.0[ax]) / size[ax] * BINS as f32) as usize).min(BINS - 1); let mut b = [(none, 0usize); BINS]; for x in l.iter() { let q = &mut b[bin(x)]; *q = (join(q.0, (x.lo, x.hi)), q.1 + 1) }
            for cut in 1..BINS { let sum = |b: &[(Span, usize)]| b.iter().fold((none, 0), |s, q| (join(s.0, q.0), s.1 + q.1)); let (p, q) = (sum(&b[..cut]), sum(&b[cut..])); if p.1 > 0 && q.1 > 0 { let c = cost(p.0, p.1) + cost(q.0, q.1); if c < best.0 { best = (c, Some((ax, cut))) } } }
        }
        let half = match best.1 { Some((ax, cut)) => { let mut n = 0; for i in 0..l.len() { if (((l[i].mid[ax] - mid.0[ax]) / size[ax] * BINS as f32) as usize).min(BINS - 1) < cut { l.swap(i, n); n += 1 } } n } None if l.len() <= 4 => return, None => l.len() / 2 };
        let (p, q) = l.split_at_mut(half); Self::split(p, at, nodes); nodes[id].a = nodes.len() as u32; nodes[id].n = 0; Self::split(q, at + half as u32, nodes);
    }
    /// Distance and number of the first triangle the ray meets before `max`.
    fn nearest(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u32)> { self.trace::<false>(o, d, max) }
    fn any(&self, o: Vec3, d: Vec3, max: f32) -> bool { self.trace::<true>(o, d, max).is_some() }
    fn trace<const ANY: bool>(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u32)> {
        let (from, inv) = (Vec3A::from(o), Vec3A::from(d.recip())); let enter = |n: &Node, best: f32| { let (a, b) = ((n.lo - from) * inv, (n.hi - from) * inv); let near = a.min(b).max_element().max(0.0); (near <= a.max(b).min_element().min(best)).then_some(near) };
        let (mut best, mut found) = (max, None); let mut todo = [(0u32, 0.0f32); 64]; let mut n = (!self.nodes.is_empty() && enter(&self.nodes[0], best).is_some()) as usize;
        while n > 0 { n -= 1; let (i, near) = todo[n]; if near > best { continue } let q = &self.nodes[i as usize];
            if q.n == 0 { let (l, r) = ((i + 1, enter(&self.nodes[i as usize + 1], best)), (q.a, enter(&self.nodes[q.a as usize], best))); let (first, last) = if l.1.unwrap_or(f32::MAX) <= r.1.unwrap_or(f32::MAX) { (l, r) } else { (r, l) };
                for (i, near) in [last, first] { if let Some(x) = near { todo[n] = (i, x); n += 1 } } continue }
            for (p, e1, e2, id) in &self.tris[q.a as usize..(q.a + q.n) as usize] { let h = d.cross(*e2); let det = e1.dot(h); if det.abs() < 1e-12 { continue } let s = (o - *p) / det; let u = s.dot(h); if !(0.0..=1.0).contains(&u) { continue } let c = s.cross(*e1); let v = d.dot(c); if v < 0.0 || u + v > 1.0 { continue }
                let t = e2.dot(c); if t > 1e-5 && t < best { best = t; found = Some((t, *id)); if ANY { return found } } } }
        found
    }
}
/// Nobody's eye comes closer than this to a face on the far side of a gap, metres.
const ROOM: f32 = 0.15;
/// Even directions, always the same.
fn sphere_dirs(n: usize) -> Vec<Vec3> { (0..n).map(|i| { let y = 1.0 - (i as f32 + 0.5) * 2.0 / n as f32; let a = i as f32 * 2.399_963; let r = (1.0 - y * y).max(0.0).sqrt(); vec3(a.cos() * r, y, a.sin() * r) }).collect() }
/// Numbers of the flat face (neighbours over a common edge with the same normal and paint) and of the part (whatever hangs together) of each triangle.
fn faces(m: &MeshData) -> (Vec<usize>, Vec<usize>) {
    fn root(p: &mut [usize], mut i: usize) -> usize { while p[i] != i { p[i] = p[p[i]]; i = p[i] } i }
    let n = m.tris(); let mut p: Vec<usize> = (0..n).collect(); let mut w = p.clone(); let key = |i: u32| m.verts[i as usize].pos.map(|x| (x * 2048.0).round() as i32); let nn: Vec<Vec3> = m.idx.chunks_exact(3).map(|c| { let q = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero() }).collect();
    let mut edge: HashMap<([i32; 3], [i32; 3]), usize> = HashMap::new(); for (t, c) in m.idx.chunks_exact(3).enumerate() { for k in 0..3 { let (a, b) = (key(c[k]), key(c[(k + 1) % 3])); if let Some(&o) = edge.get(&(b, a)) { let (x, y) = (root(&mut w, o), root(&mut w, t)); w[x.max(y)] = x.min(y); if nn[o].dot(nn[t]) > 0.999 && m.verts[m.idx[o * 3] as usize].mat == m.verts[c[0] as usize].mat { let (x, y) = (root(&mut p, o), root(&mut p, t)); p[x.max(y)] = x.min(y) } } edge.insert((a, b), t); } }
    let number = |p: &mut [usize]| { let mut id = vec![usize::MAX; n]; let mut c = 0; (0..n).map(|t| { let r = root(p, t); if id[r] == usize::MAX { id[r] = c; c += 1 } id[r] }).collect::<Vec<_>>() }; (number(&mut p), number(&mut w))
}
/// Chamfered boxes (`cbox`, 44 triangles) back to sharp ones (12).
fn unbevel(m: &MeshData) -> MeshData {
    let form = cbox(Vec3::ONE, 0.1, false).idx; let n = form.len(); let mut o = m.clone(); o.idx.clear(); let mut i = 0;
    while i < m.idx.len() { let c = &m.idx[i..(i + n).min(m.idx.len())]; let b = c.iter().copied().min().unwrap_or(0);
        let same = c.len() == n && (c.iter().zip(&form).all(|(x, y)| *x == y + b) || c.chunks_exact(3).zip(form.chunks_exact(3)).all(|(x, y)| x[0] == y[0] + b && x[1] == y[2] + b && x[2] == y[1] + b));
        if !same { o.idx.extend_from_slice(&m.idx[i..i + 3]); i += 3; continue }
        for q in 0..8 { let v = [0, 1, 2].map(|a| m.verts[b as usize + a * 8 + q]); let w = (v[0].p() - v[1].p()).length() * std::f32::consts::FRAC_1_SQRT_2; let s = v.map(|x| x.n().normalize_or_zero()); for a in 0..3 { let e = v[a].p() + (s[(a + 1) % 3] + s[(a + 2) % 3]) * w; o.verts[b as usize + a * 8 + q].pos = e.into() } }
        o.idx.extend_from_slice(&c[..36]); i += n }
    o
}
/// Colour and shade of the near mesh, averaged around each corner of the far one.
fn shade(mut m: MeshData, near: &MeshData, tree: &Rays) -> MeshData {
    let part: Vec<Vec<(u32, f32, Vec4)>> = m.idx.par_chunks_exact(3).map(|c| { let v = [0, 1, 2].map(|i| m.verts[c[i] as usize]); let p = v.map(|x| x.p()); let nn = (p[1] - p[0]).cross(p[2] - p[0]); let area = nn.length() * 0.5; let nn = nn.normalize_or(Vec3::Y); let side = ((area / 0.03).sqrt().ceil() as usize).clamp(3, 10); let mut o = vec![];
        for i in 0..side { for j in 0..side - i { let (b1, b2) = ((i as f32 + 0.33) / side as f32, (j as f32 + 0.33) / side as f32); let b = [1.0 - b1 - b2, b1, b2]; let q = p[0] * b[0] + p[1] * b[1] + p[2] * b[2];
            let same = |lift: f32| { let (_, t) = tree.nearest(q + nn * lift, -nn, lift + 0.06)?; let t = t as usize * 3; let w = [0, 1, 2].map(|k| near.verts[near.idx[t + k] as usize]); (w[0].mat == v[0].mat && w[0].flags == v[0].flags && same_paint(w[0].col, v[0].col)).then_some(w) };
            let Some(w) = same(0.06).or_else(|| same(0.012)) else { continue }; 
            let at = bary(q, w.map(|x| x.p())); let col = (0..3).map(|k| { let c = w[k].col; vec4(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32) * at[k] }).sum::<Vec4>(); for k in 0..3 { let g = b[k] * b[k] * area; if g > 0.0 { o.push((c[k], g, col * g)) } } } } o }).collect();
    let mut sum = vec![(0.0f32, Vec4::ZERO); m.verts.len()]; for (i, g, c) in part.into_iter().flatten() { let s = &mut sum[i as usize]; s.0 += g; s.1 += c }
    let mean = { let (g, a) = sum.iter().fold((1e-6, 0.0), |s, x| (s.0 + x.0, s.1 + x.1.w)); (a / g) as u8 };
    for (v, (g, c)) in m.verts.iter_mut().zip(&sum) { if *g > 1e-7 { let c = *c / *g; v.col = [c.x, c.y, c.z, c.w].map(|x| x.round().clamp(0.0, 255.0) as u8) } else if !see_through(v.mat) { v.col[3] = mean } }
    m
}
/// The same colour, maybe lighter or darker: shade is painted into the vertices.
fn same_paint(a: [u8; 4], b: [u8; 4]) -> bool { let f = |c: [u8; 4]| vec3(c[0] as f32, c[1] as f32, c[2] as f32) + 4.0; let (a, b) = (f(a), f(b)); let k = a.length() / b.length(); (0.35..2.0).contains(&k) && a.normalize().dot(b.normalize()) > 0.985 }
fn bary(p: Vec3, t: [Vec3; 3]) -> [f32; 3] { let (a, b, c) = (t[1] - t[0], t[2] - t[0], p - t[0]); let (d00, d01, d11, d20, d21) = (a.dot(a), a.dot(b), b.dot(b), c.dot(a), c.dot(b)); let d = d00 * d11 - d01 * d01; if d.abs() < 1e-14 { return [1.0, 0.0, 0.0] } let v = ((d11 * d20 - d01 * d21) / d).clamp(0.0, 1.0); let w = ((d00 * d21 - d01 * d20) / d).clamp(0.0, 1.0 - v); [1.0 - v - w, v, w] }
#[cfg(test)]
mod tests { use super::*;
    /// Every level is lighter than the one before and reaches further, nothing is lost of what the game needs, and it fits into the renderer's five levels.
    #[test] fn levels_descend_and_colliders_stay() {
        let mut reg = MeshRegistry::new(); crate::register(&mut reg); for n in names() { let a = reg.asset(reg.get(n).expect(n)); assert!(a.lods.len() <= 5 && a.lods.len() == a.lod_dist.len(), "{n}: levels");
            for k in 1..a.lods.len() { assert!(a.lods[k].tris() < a.lods[k - 1].tris(), "{n}: level {k} is not lighter"); assert!(a.lod_dist[k] > a.lod_dist[k - 1], "{n}: level {k} ends too early") }
            for m in &a.lods { assert!(m.tris() > 0 && m.verts.iter().all(|v| v.p().is_finite()) && m.idx.iter().all(|i| (*i as usize) < m.verts.len()), "{n}: broken mesh"); let (lo, hi) = m.bounds(); assert!(lo.cmpge(a.min - 0.05).all() && hi.cmple(a.max + 0.05).all(), "{n}: a far level sticks out") } } }
    /// A board that is covered but for a strip is still there from afar.
    #[test] fn a_strip_beside_a_poster_stays() { let mut m = bbox(vec3(0.3, 3.4, 0.05), 0.0, 1).at(vec3(0.0, 1.7, 0.0)); let board = m.tris(); m.append(&bbox(vec3(3.0, 2.6, 0.03), 0.0, 1).at(vec3(0.0, 1.5, -0.045))); let f = &far_seen(&m, &MeshData::new(), Site::Air, &[px(46.0)])[0];
        assert!(board > 0 && f.idx.chunks_exact(3).any(|c| { let (p, n, _) = tri(f, c); n.z < -0.9 && p.iter().any(|q| q.y > 3.3) }), "the board behind the poster is gone") }
    /// Buried faces go, all others stay: two boxes side by side lose only the pair where they touch.
    #[test] fn only_buried_faces_go() { let mut m = bbox(Vec3::ONE, 0.0, 1); m.append(&bbox(Vec3::ONE, 0.0, 1).at(vec3(1.0, 0.0, 0.0))); assert_eq!(bare(&m).tris(), m.tris() - 4); assert_eq!(bare(&bbox(Vec3::ONE, 0.0, 1)).tris(), 12); }
    /// Windows of a wall, seen straight on from the street, below the cornice: share of the near mesh's panes, blinds, shutters and frames that `far` still shows, and share of the wall that became a hole.
    fn windows_left(near: &MeshData, far: &MeshData) -> (f32, f32) {
        const STEP: f32 = 0.05; let (lo, hi) = near.bounds(); let trees = [near, far].map(|m| (m, Rays::new(m, 0)));
        let window = |(m, r): &(&MeshData, Rays), x: f32, y: f32| r.nearest(vec3(x, y, lo.z - 1.0), Vec3::Z, 50.0).map(|(_, t)| !matches!(Mat::from_u8(m.verts[m.idx[t as usize * 3] as usize].mat), Mat::BrickPainted | Mat::Concrete | Mat::Plaster | Mat::StoneBlock));
        let (mut all, mut left, mut solid, mut hole) = (0, 0, 0, 0); for i in 0..((hi.x - lo.x) / STEP) as i32 { for j in 0..((hi.y.min(14.6) - lo.y) / STEP) as i32 { let (x, y) = (lo.x + (i as f32 + 0.37) * STEP, lo.y + (j as f32 + 0.41) * STEP); let (a, b) = (window(&trees[0], x, y), window(&trees[1], x, y)); if a == Some(true) { all += 1; left += (b == Some(true)) as i32 } if a.is_some() { solid += 1; hole += b.is_none() as i32 } } }
        assert!(all > 1000, "no windows found: the test looks at nothing"); (left as f32 / all as f32, hole as f32 / solid as f32)
    }
    /// No house front goes blank on the way out. Control: the designer's own coarsest `back`, a bare brick wall, must be noticed.
    #[test] fn windows_stay_at_every_distance() {
        let mut reg = MeshRegistry::new(); crate::register(&mut reg);
        for n in ["city/front_a", "city/front_b", "city/front_c", "city/back", "city/hall_window"] { let a = reg.asset(reg.get(n).expect(n)); let left: Vec<(f32, f32)> = a.lods.iter().map(|m| windows_left(&a.lods[0], m)).collect(); let tris: Vec<usize> = a.lods.iter().map(|m| m.tris()).collect(); println!("WINDOWS {n} up to {:?} m, triangles {tris:?}, (windows left, holes) {left:.3?}", a.lod_dist); assert!(left.iter().all(|x| x.0 > 0.85 && x.1 < 0.01), "{n}: a level loses its windows or its wall: {left:?}") }
        let q = prop("city/back").expect("city/back"); let [near, blank] = [0, 2].map(|l| { let mut k = K::new(l, q.r); (q.f)(&mut k); k.m }); assert!(windows_left(&near, &blank).0 < 0.01);
    }
}
