//! What makes a room somebody's room: furniture of a trade, things of a household, carpets, and what hangs on the walls. `pal_world/src/rooms.rs` decides who lived where.
//!
//! * `room/<name>`      stands on the floor, back at +Z, front toward -Z, origin at the middle of its footprint. Has colliders.
//! * `room/rug_<name>`  lies on the floor, no collider.
//! * `room/hang_<name>` hangs on a wall like `clutter/wall_*`: origin = its middle ON the finished wall face, grows toward -Z into the room, no collider.
//!
//! One mesh is a whole arrangement (a bench with the vice and the tools on it), so a furnished room costs few instances. Nothing here is drawn beyond [`REACH`].
//! No readable words, nothing glows like loot.
use super::super::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use rayon::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
#[path = "kit_room_hang.rs"]
mod hang;
#[path = "kit_room_home.rs"]
mod home;
#[path = "kit_room_trade.rs"]
mod trade;

/// Metres at which each level of detail ends; the last one ends the drawing. Seen from outside, a window shows a room up to about here.
pub const REACH: [f32; 3] = [7.0, 18.0, 42.0];
const fn q(name: &'static str, f: fn(&mut K), r: f32) -> Prop { px(name, f, r, 0.9, false, false) }

const OAK: S = s(Mat::WoodRough, 0xB98A56);
const WALNUT: S = s(Mat::WoodRough, 0x7A5236);
const PINE: S = s(Mat::WoodRough, 0xD2A870);
const MILK: S = s(Mat::WoodPainted, 0xEFE4CC);
const SEA: S = s(Mat::WoodPainted, 0x5E948F);
const NAVY: S = s(Mat::WoodPainted, 0x33456E);
const MOSS: S = s(Mat::WoodPainted, 0x7C8E5C);
const BRICKRED: S = s(Mat::WoodPainted, 0xA9563F);
const BRASS: S = s(Mat::MetalPainted, 0xC29A50);
const COPPER: S = s(Mat::MetalPainted, 0xC47A4E);
const IRON: S = s(Mat::MetalPainted, 0x4A5160);
const PAPER: S = s(Mat::Flat, 0xEFE4C6);
const LINEN: S = s(Mat::Fabric, 0xE6DAC0);
const CHINA: S = s(Mat::Plastic, 0xEEF0EA);
const CLAY: S = s(Mat::Plastic, 0xC0714C);
const LEAF: S = s(Mat::Fabric, 0x5F8F4E);
const LEAF_D: S = s(Mat::Fabric, 0x41713F);
const CORK: S = s(Mat::Fabric, 0xB88A5C);
/// Cloth that takes the colour of the household (`WorldObject.tint`).
const DYED: S = s(Mat::Fabric, 0xF4F0E6).tint();
const MIX: [u32; 7] = [0xA9563F, 0x33456E, 0xD9A441, 0x5E948F, 0x7C8E5C, 0xE2D2AC, 0x7A4A5C];
fn dye(m: Mat, i: usize) -> S { s(m, MIX[i % MIX.len()]) }

// ---- the vocabulary all pieces share: heights are given as the surface something stands on
/// Four square legs of a top `w` x `d` whose underside is at `h`.
fn legs(k: &mut K, w: f32, d: f32, h: f32, th: f32, p: S) { for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.b(vec3(x * (w * 0.5 - th * 0.7), h * 0.5, z * (d * 0.5 - th * 0.7)), vec3(th, h, th), 0.006, p) } } }
/// Table: top at `h`, apron, legs, one collider.
fn table(k: &mut K, w: f32, d: f32, h: f32, p: S) { k.b(vec3(0.0, h - 0.025, 0.0), vec3(w, 0.05, d), 0.01, p); if k.lod < 2 { k.b(vec3(0.0, h - 0.1, 0.0), vec3(w - 0.12, 0.1, d - 0.12), 0.0, p.k(0.86)) } legs(k, w - 0.06, d - 0.06, h - 0.05, 0.07, p.k(0.92)); k.sb(vec3(0.0, h * 0.5, 0.0), vec3(w, h, d)) }
/// Open case with a back, sides and `n` shelves between `y0` and `y1`; returns the height of every shelf.
fn case(k: &mut K, w: f32, d: f32, y0: f32, y1: f32, n: usize, p: S) -> Vec<f32> {
    k.b(vec3(0.0, (y0 + y1) * 0.5, d * 0.5 - 0.01), vec3(w - 0.02, y1 - y0, 0.02), 0.0, p.k(0.8)); for x in [-1.0f32, 1.0] { k.b(vec3(x * (w * 0.5 - 0.02), (y0 + y1) * 0.5, 0.0), vec3(0.04, y1 - y0, d), 0.006, p) } k.b(vec3(0.0, y1 - 0.02, -0.005), vec3(w + 0.04, 0.04, d + 0.03), 0.008, p);
    (0..n).map(|i| { let y = y0 + (y1 - y0) * i as f32 / n as f32 + 0.04; k.b(vec3(0.0, y - 0.015, 0.0), vec3(w - 0.07, 0.03, d - 0.02), 0.0, p.k(0.94)); y }).collect() }
/// Rows of drawer fronts with knobs, on the plane `z` toward -Z.
fn drawers(k: &mut K, x: [f32; 2], y: [f32; 2], z: f32, cols: usize, rows: usize, p: S, knob: S) {
    if k.lod > 1 { return } let (w, h) = ((x[1] - x[0]) / cols as f32, (y[1] - y[0]) / rows as f32);
    for i in 0..cols { for j in 0..rows { let c = vec3(x[0] + (i as f32 + 0.5) * w, y[0] + (j as f32 + 0.5) * h, z - 0.008); k.b(c, vec3(w - 0.018, h - 0.018, 0.016), 0.004, p); if k.hi() { k.b(c - Vec3::Z * 0.018, vec3(if w > 0.4 { 0.12 } else { 0.03 }, 0.022, 0.022), 0.0, knob) } } }
}
/// Standing books from `x0` to `x1`, spines toward -Z, now and then one that leans.
fn books(k: &mut K, x0: f32, x1: f32, y: f32, z: f32, h: f32, seed: i32) {
    if k.lod > 1 { let m = (x0 + x1) * 0.5; k.b(vec3(m, y + h * 0.42, z), vec3(x1 - x0, h * 0.84, 0.14), 0.0, dye(Mat::Fabric, seed as usize)); return }
    let mut x = x0; let mut i = 0; while x < x1 - 0.02 { let r = |n: u32| hash2(i, seed, n); let w = (if k.hi() { 0.026 } else { 0.07 } + r(3) * 0.028).min(x1 - x); let hh = h * (0.7 + r(4) * 0.3); let lean = if r(5) > 0.93 { 0.16 } else { 0.0 }; k.br(vec3(x + w * 0.5, y + hh * 0.5, z + r(6) * 0.015), vec3(w - 0.002, hh, 0.13 + r(7) * 0.04), 0.0, Quat::from_rotation_z(lean), dye(Mat::Fabric, (r(8) * 7.0) as usize)); x += w + lean * 0.2; i += 1 }
}
/// A row of `n` jars or bottles; `tall` makes bottles.
fn jars(k: &mut K, x0: f32, x1: f32, y: f32, z: f32, n: usize, tall: bool, seed: i32) {
    if k.lod > 1 { return } for i in 0..n { let r = hash2(i as i32, seed, 13); let x = lerp(x0, x1, (i as f32 + 0.5) / n as f32); let (rad, h) = if tall { (0.034, 0.2 + r * 0.07) } else { (0.042 + r * 0.012, 0.11 + r * 0.06) }; let c = dye(Mat::Plastic, (r * 41.0) as usize); let at = vec3(x, y, z + (r - 0.5) * 0.05);
        if tall { k.lathe(at, &[(0.0, 0.0), (rad, 0.0), (rad, h * 0.6), (rad * 0.36, h * 0.8), (rad * 0.36, h), (0.0, h)], 8, c.k(0.8)) } else { k.c(at, rad, rad, h, 8, 0.0, c); if k.hi() { k.c(at + Vec3::Y * h, rad * 0.9, rad * 0.9, 0.018, 8, 0.0, LINEN) } } }
}
/// Loose sheets lying on a surface.
fn papers(k: &mut K, c: Vec3, n: usize, seed: i32) { if k.lod > 1 { return } for i in 0..n { let r = |j: u32| hash2(i as i32, seed, j); k.br(c + vec3((r(1) - 0.5) * 0.5, 0.004 + i as f32 * 0.003, (r(2) - 0.5) * 0.24), vec3(0.21, 0.003, 0.29), 0.0, Quat::from_rotation_y((r(3) - 0.5) * 1.6), PAPER.k(0.9 + r(4) * 0.1)) } }
/// A cup, bowl or pot turned on the wheel.
fn pot(k: &mut K, at: Vec3, r: f32, h: f32, p: S) { k.lathe(at, &[(0.0, 0.0), (r * 0.7, 0.0), (r, h * 0.55), (r * 0.92, h), (r * 0.78, h), (r * 0.8, h * 0.6), (0.0, h * 0.5)], 12, p) }
/// Potted plant: `n` arching leaves of length `l`.
fn plant(k: &mut K, at: Vec3, r: f32, l: f32, n: usize, p: S) {
    pot(k, at, r, r * 1.5, CLAY); let base = at + Vec3::Y * r * 1.35; let n = if k.lod == 0 { n } else { (n / 2).max(4) };
    for i in 0..n { let a = i as f32 * 2.399 + at.x * 7.0; let e = 0.5 + hash2(i as i32, 3, 17) * 0.75; let d = vec3(a.cos(), 0.0, a.sin()); let u = [Vec3::ZERO, d * l * 0.35 * e.cos() + Vec3::Y * l * 0.55 * e.sin(), d * l * 0.85 * e.cos() + Vec3::Y * l * 0.62 * e.sin()]; let side = d.cross(Vec3::Y) * l * 0.13; let mut m = MeshData::new();
        for (j, w) in [0.35f32, 1.0, 0.04].iter().enumerate() { let nrm = (Vec3::Y * 0.8 - d * 0.3).normalize(); for s in [-1.0f32, 1.0] { m.verts.push(Vertex::new(base + u[j] + side * s * *w, nrm, vec2(s * 0.1, j as f32 * 0.2))) } } for j in 0..2u32 { let o = j * 2; m.idx.extend([o, o + 1, o + 2, o + 1, o + 3, o + 2]) } k.put(leaf(m), if i % 3 == 0 { p.k(0.82) } else { p }) }
}
/// Both faces of a thin sheet, 1.6 mm apart so that they never share a plane.
fn leaf(mut m: MeshData) -> MeshData { for v in &mut m.verts { v.pos = (Vec3::from(v.pos) + v.n() * 0.0008).into() } let mut o = m.clone(); for v in &mut o.verts { let n = v.n(); v.pos = (Vec3::from(v.pos) - n * 0.0016).into(); v.set_n(-n) } for c in o.idx.chunks_mut(3) { c.swap(1, 2) } m.with(o) }
/// Lying cylinder along X.
fn roll(k: &mut K, c: Vec3, len: f32, r: f32, p: S) { k.rod(c - Vec3::X * len * 0.5, c + Vec3::X * len * 0.5, r, 10, p) }
/// Round dial facing -Z with a hand.
fn dial(k: &mut K, c: Vec3, r: f32, face: S, rim: S) { if k.lod > 1 { return } k.put(cyl(r, r, 0.02, k.segs(14), 0.0, 3).rx(-FRAC_PI_2).at(c), rim); k.put(cyl(r * 0.84, r * 0.84, 0.006, k.segs(14), 0.0, 2).rx(-FRAC_PI_2).at(c - Vec3::Z * 0.02), face); if k.hi() { k.br(c + vec3(r * 0.2, r * 0.2, -0.029), vec3(r * 0.7, r * 0.09, 0.004), 0.0, Quat::from_rotation_z(0.8), IRON) } }
/// Stool, seat at `h`.
fn stool(k: &mut K, at: Vec3, h: f32, seat: S, leg: S) { k.c(at + Vec3::Y * (h - 0.05), 0.17, 0.17, 0.05, 12, 0.01, seat); for i in 0..if k.lod > 1 { 0 } else { 4 } { let a = i as f32 * FRAC_PI_2 + 0.78; let d = vec3(a.cos(), 0.0, a.sin()); k.rod(at + d * 0.17, at + d * 0.11 + Vec3::Y * (h - 0.05), 0.017, 5, leg) } if k.lod > 1 { k.c(at, 0.05, 0.05, h - 0.05, 5, 0.0, leg) } }

/// All pieces; carpets and hung things carry their prefix.
pub fn all() -> impl Iterator<Item = &'static Prop> { trade::PROPS.iter().chain(home::PROPS).chain(hang::PROPS) }
/// Mesh levels and colliders of a piece. What stands on the floor gets its origin in the middle of its ground area, so the furnisher can turn it freely.
pub fn piece(p: &Prop) -> (Vec<(MeshData, f32)>, Vec<Shape>) {
    let (mut l, mut s) = super::super::clutter::build(p); if p.name.starts_with("hang_") { return (l, s) }
    let (a, b) = l[0].0.bounds(); let d = -vec3((a.x + b.x) * 0.5, a.y.max(0.0), (a.z + b.z) * 0.5); for (m, _) in &mut l { for v in &mut m.verts { v.pos = (Vec3::from(v.pos) + d).into() } }
    for q in &mut s { match q { Shape::Box { c, .. } | Shape::Cyl { c, .. } | Shape::Sphere { c, .. } => *c += d } } (l, s)
}
/// Small things, carpets and what hangs on walls end at 29 m, furniture at 42 m.
pub fn register(reg: &mut MeshRegistry) {
    let ps: Vec<&Prop> = all().collect(); let built: Vec<_> = ps.par_iter().map(|p| piece(p)).collect();
    for (p, (mut l, s)) in ps.iter().zip(built) { let n = l.len(); let (a, b) = l[0].0.bounds(); let far = if (b - a).length() < 1.6 || s.is_empty() { REACH[2] * 0.7 } else { REACH[2] }; for (i, e) in l.iter_mut().enumerate() { e.1 = if i + 1 == n { far } else { REACH[i] } } reg.add_lods(&format!("room/{}", p.name), l, s); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Budgets, standing on the floor or back on the wall, and colliders exactly where a body could be stopped.
    #[test]
    fn pieces_keep_their_contract() {
        let mut sum = 0; let mut n = 0; let mut bad = vec![];
        for p in all() { let (l, s) = piece(p); let t: Vec<usize> = l.iter().map(|e| e.0.tris()).collect(); let (a, b) = l[0].0.bounds(); let flat = p.name.starts_with("rug_"); let hung = p.name.starts_with("hang_"); sum += t[0]; n += 1;
            println!("{:<18} {:5.2} x {:4.2} x {:4.2}  {t:?} shapes {}", p.name, b.x - a.x, b.y - a.y, b.z - a.z, s.len());
            if t[0] > if hung || flat { 1400 } else { 2600 } { bad.push(format!("{} {t:?}", p.name)) } if t.len() > 1 && t[t.len() - 1] * 2 > t[0] && t[0] > 800 { bad.push(format!("{}: far level too heavy {t:?}", p.name)) }
            if hung { if !s.is_empty() || b.z > 0.004 || (a.x + b.x).abs() > 0.12 || a.z < -0.36 { bad.push(format!("{} hangs wrong {a} {b}", p.name)) } }
            else if flat { if !s.is_empty() || b.y > 0.03 { bad.push(format!("{} is no carpet", p.name)) } } else { if s.is_empty() { bad.push(format!("{} has no collider", p.name)) } if a.y < -0.015 || a.y > 0.03 || (a.x + b.x).abs() > 0.01 || (a.z + b.z).abs() > 0.01 { bad.push(format!("{} stands wrong {a} {b}", p.name)) } } }
        println!("{n} pieces, {sum} triangles close up"); assert!(bad.is_empty(), "{bad:#?}")
    }
}
