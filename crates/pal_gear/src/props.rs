//! Containers, supply drop, glider and the Courier.
use crate::style::*;
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::math::{lerp, saturate};
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Wing-tip gearbox pivot. Rotate each complete assembly here before spinning
/// the blades in their own plane. The wing, its flaps and its struts stay fixed.
fn nacelle_mount() -> Mat4 {
    let pivot = vec3(0.0, 2.30, -1.0);
    Mat4::from_translation(pivot) * Mat4::from_rotation_x(-0.61) * Mat4::from_translation(-pivot)
}
pub fn rotor_mount(hub: Vec3) -> Mat4 { nacelle_mount() * Mat4::from_translation(hub) }
/// Unpitched hub centres in `gear/courier` space, passed to `rotor_mount`.
pub const COURIER_HUBS: [Vec3; 2] = [Vec3::new(-8.6, 4.75, -1.0), Vec3::new(8.6, 4.75, -1.0)];
/// Where jumpers leave the hull: centre of the open tail ramp, on its deck.
pub const COURIER_RAMP: Vec3 = Vec3::new(0.0, -1.95, 7.4);

pub fn list() -> Vec<Entry> { vec![
    ("gear/chest_closed", || chest(false)), ("gear/chest_open", || chest(true)), ("gear/bonded_closed", || bonded(false)), ("gear/bonded_open", || bonded(true)), ("gear/ammo_box", ammo_box), ("gear/supply_crate", supply_crate),
    ("gear/supply_chute", supply_chute), ("gear/glider", glider), ("gear/courier", courier), ("gear/courier_rotor", courier_rotor),
] }

// ---------- levels of detail ----------
// The generic simplifier smears colours across hard-edged kit parts, so distant versions come from the same builders with bevels off,
// corners square, fewer segments and small parts dropped. The wrappers below shadow the kit functions for this file only.
thread_local! { static LOW: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) }; }
thread_local! { static FAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// 0 = full detail, 1 = middle, 2 = far.
fn lv() -> usize { if !low() { 0 } else if FAR.with(|f| f.get()) { 2 } else { 1 } }
fn low() -> bool { LOW.with(|l| l.get() > 0.0) }
fn soft(b: f32) -> f32 { if low() { 0.0 } else { b } }
fn segs(n: u32) -> u32 { if low() { (n / 2).max(6) } else { n } }
fn slab(o: &[Vec2], h: &[Vec<Vec2>], d: f32, b: f32) -> MeshData { crate::tk::slab(o, h, d, soft(b)) }
fn plate(o: &[Vec2], h: &[Vec<Vec2>], d: f32, b: f32) -> MeshData { crate::tk::plate(o, h, d, soft(b)) }
fn deck(o: &[Vec2], h: &[Vec<Vec2>], d: f32, b: f32) -> MeshData { crate::tk::deck(o, h, d, soft(b)) }
fn turn(p: &[(f32, f32)], b: f32, n: u32) -> MeshData { crate::tk::turn(p, soft(b), segs(n)) }
fn rod(r: f32, h: f32, b: f32, n: u32) -> MeshData { crate::tk::rod(r, h, soft(b), segs(n)) }
fn block(x: f32, y: f32, z: f32, b: f32) -> MeshData { if low() { brick(x, y, z, 0.0) } else { crate::tk::block(x, y, z, b) } }
fn rnd(p: &[(f32, f32, f32)], n: u32) -> Vec<Vec2> { if low() { p.iter().map(|q| vec2(q.0, q.1)).collect() } else { crate::tk::rnd(p, n) } }
fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, n: u32) -> Vec<Vec2> { crate::tk::rrect(x, y, w, h, soft(r), n) }
fn half(n: usize, min: usize) -> usize { if low() { (n / 2).max(min.min(n)) } else { n } }
fn tube(p: &[Vec3], r: &[f32], n: u32) -> MeshData { pal_core::mesh::tube(p, r, half(n as usize, 3) as u32) }
fn ring(c: Vec3, u: Vec3, v: Vec3, e: f32, n: u32) -> Vec<Vec3> { crate::tk::ring(c, u, v, e, half(n as usize, 8) as u32) }
/// Drop connected parts whose bounding diagonal is below `min`.
fn prune(m: MeshData, min: f32) -> MeshData {
    let mut id: std::collections::HashMap<[i32; 3], usize> = Default::default(); let mut up: Vec<usize> = vec![]; fn root(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i] } i }
    let key: Vec<usize> = m.verts.iter().map(|v| *id.entry(v.pos.map(|x| (x * 8192.0).round() as i32)).or_insert_with(|| { up.push(up.len()); up.len() - 1 })).collect();
    for t in m.idx.chunks(3) { let a = root(&mut up, key[t[0] as usize]); for k in 1..3 { let b = root(&mut up, key[t[k] as usize]); up[b] = a } }
    let mut bb = vec![(Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)); up.len()]; for (v, k) in m.verts.iter().zip(&key) { let q = root(&mut up, *k); bb[q] = (bb[q].0.min(v.p()), bb[q].1.max(v.p())) }
    let mut o = m.clone(); o.idx = m.idx.chunks(3).filter(|t| { let b = bb[root(&mut up, key[t[0] as usize])]; b.0.distance(b.1) >= min }).flatten().copied().collect(); o.compact()
}
/// Finish a model at the current level of detail. The level is cleared before the parallel bake: rayon may run another builder on this thread meanwhile.
fn finish(a: Asm, edge: f32, ao: f32, ground: bool) -> MeshData { let l = LOW.with(|l| l.replace(0.0)); if l > 0.0 { Asm(prune(a.0, l)).done(edge * 2.5, ao, ground) } else { a.done(edge, ao, ground) } }
/// Hand-tuned LOD chain (mesh, max distance) for this file's models; `None` = use the automatic one. Colliders come from the entry itself.
pub fn lods(name: &str) -> Option<Vec<(MeshData, f32)>> { let f = list().into_iter().find(|e| e.0 == name)?.1; chain(name, &f().0) }
/// The same for a model that is built already: `full` is what the entry of `name` returns.
pub fn chain(name: &str, full: &MeshData) -> Option<Vec<(MeshData, f32)>> {
    let (near, far) = match name { "gear/chest_closed" | "gear/chest_open" | "gear/bonded_closed" | "gear/bonded_open" => (0.09, 0.185), "gear/ammo_box" => (0.05, 0.12), "gear/supply_crate" => (0.10, 0.20), "gear/courier" => (0.45, 1.60), "gear/supply_chute" => (0.20, 0.50), "gear/glider" => (0.07, 0.20), "gear/courier_rotor" => (0.20, 0.50), _ => return None };
    let f = list().into_iter().find(|e| e.0 == name)?.1; let (a, b) = full.bounds(); let r = (b - a).length() * 0.5;
    let at = |min: f32, far: bool| { FAR.with(|l| l.set(far)); LOW.with(|l| l.set(min)); f().0 }; Some(vec![(full.clone(), (r * 14.0).max(12.0)), (at(near, false), (r * 40.0).max(35.0)), (at(far, true), (r * 160.0).clamp(60.0, 1600.0))])
}

// ---------- local paints: painted steel and cloth versions of the shared palette ----------
const TEAL_ST: Pt = pt(Mat::MetalPainted, 0x2B8B90, 0.34);
const TEAL_LO: Pt = pt(Mat::MetalPainted, 0x1D5D68, 0.28);
const CREAM: Pt = pt(Mat::MetalPainted, 0xEADFC4, 0.5);
const CORAL_ST: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.36);
const INK: Pt = pt(Mat::MetalPainted, 0x2B3A58, 0.26);
const WEB: Pt = pt(Mat::Fabric, 0xD8BC8C, 0.2);
const FOAM: Pt = pt(Mat::Rubber, 0x33404C, 0.22);
/// Lamp amber: deeper than AMBER so that it stays orange once exposed.
const SEAM_LT: Pt = pt(Mat::Emissive, 0xFF7A12, 0.0).glow(50);
const BRASS_D: Pt = pt(Mat::MetalBare, 0xD39A3C, 0.22);
const GLASS: Pt = pt(Mat::Plastic, 0x23485E, 0.3);

// ---------- local kit ----------
/// Shift the outline of a slab: (x, y) offset.
fn off(p: &[Vec2], x: f32, y: f32) -> Vec<Vec2> { p.iter().map(|q| *q + vec2(x, y)).collect() }
/// Rectangle by centre and size with one 45 degree clipped corner (upper, on the side given by `s`).
fn clipped(cx: f32, cy: f32, w: f32, h: f32, cut: f32, s: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5 * s, h * 0.5); off(&pts(&[(-a, -b), (a, -b), (a, b - cut), (a - cut * s, b), (-a, b)]), cx, cy) }
/// Round strut between two points.
fn strut(a: Vec3, b: Vec3, r: f32, segs: u32) -> MeshData { rod(r, a.distance(b), 0.0, segs).rot(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y))).at(a) }
/// Square bar between two points: `w` across, `h` in the upright direction.
fn bar(a: Vec3, b: Vec3, w: f32, h: f32, bevel: f32) -> MeshData { let z = (b - a).normalize_or(Vec3::Z); let x = Vec3::Y.cross(z).normalize_or(Vec3::X); let q = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)); brick(w, h, a.distance(b), bevel).rot(q).at((a + b) * 0.5) }
/// Cheap box: only the rims of the two z faces are chamfered (28 tris).
fn brick(x: f32, y: f32, z: f32, b: f32) -> MeshData { let (p, q) = (x * 0.5, y * 0.5); slab(&pts(&[(-p, -q), (p, -q), (p, q), (-p, q)]), &[], z, b.min(x.min(y) * 0.34).min(z * 0.45)) }
/// Torus around +Y.
fn torus(r: f32, t: f32, n: u32, m: u32) -> MeshData { let g: Vec<Vec<Vec3>> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; (0..=m).map(|j| { let b = j as f32 / m as f32 * TAU; let q = r + t * b.cos(); vec3(a.cos() * q, t * b.sin(), a.sin() * q) }).collect() }).collect(); patch(&g, 60.0, |p| p - vec3(p.x, 0.0, p.z).normalize_or(Vec3::X) * r) }
/// Open surface through a grid of points, facing along `out(point)`.
fn patch(gr: &[Vec<Vec3>], angle: f32, out: impl Fn(Vec3) -> Vec3) -> MeshData {
    let w = gr[0].len() as u32; let mut m = MeshData::new(); let mut l = 0.0;
    for (i, r) in gr.iter().enumerate() { if i > 0 { l += r[r.len() / 2].distance(gr[i - 1][r.len() / 2]) } let mut u = 0.0; for (j, p) in r.iter().enumerate() { if j > 0 { u += p.distance(r[j - 1]) } m.verts.push(Vertex::new(*p, Vec3::Y, vec2(u, l))) } }
    for i in 0..gr.len() as u32 - 1 { for j in 0..w - 1 { let a = i * w + j; m.idx.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]); } }
    face(m, angle, out)
}
/// Orient an open surface along `out` and compute normals; degenerate triangles are dropped.
fn face(mut m: MeshData, angle: f32, out: impl Fn(Vec3) -> Vec3) -> MeshData {
    let mut s = 0.0; let mut idx = Vec::with_capacity(m.idx.len());
    for t in m.idx.chunks(3) { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let n = (b - a).cross(c - a); if n.length_squared() > 1e-14 { s += n.dot(out((a + b + c) / 3.0).normalize_or_zero()); idx.extend_from_slice(t) } }
    m.idx = idx; if s < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } m.smooth_normals(angle)
}
/// Closed thin cloth from a grid; `t` = thickness, `up` = side that keeps the grid position.
fn cloth(gr: &[Vec<Vec3>], t: f32, up: Vec3) -> MeshData {
    let (h, w) = (gr.len(), gr[0].len()); let at = |i: usize, j: usize| gr[i][j];
    let low: Vec<Vec<Vec3>> = (0..h).map(|i| (0..w).map(|j| { let n = (at((i + 1).min(h - 1), j) - at(i.saturating_sub(1), j)).cross(at(i, (j + 1).min(w - 1)) - at(i, j.saturating_sub(1))).normalize_or(up); at(i, j) - if n.dot(up) < 0.0 { -n } else { n } * t }).collect()).collect();
    let mut m = patch(gr, 40.0, |_| up); m.append(&patch(&low, 40.0, |_| -up));
    let mut rim: Vec<(usize, usize)> = (0..w).map(|j| (0, j)).collect(); rim.extend((1..h).map(|i| (i, w - 1))); rim.extend((0..w - 1).rev().map(|j| (h - 1, j))); rim.extend((0..h - 1).rev().map(|i| (i, 0)));
    let c = (at(0, 0) + at(h - 1, w - 1) + at(0, w - 1) + at(h - 1, 0)) * 0.25; let e = [rim.iter().map(|q| at(q.0, q.1)).collect::<Vec<_>>(), rim.iter().map(|q| low[q.0][q.1]).collect()];
    m.with(patch(&e, 40.0, |p| p - c))
}
/// Raised plate on a planar quad (corners in order), rounded corners, chamfered rim. Open at the back.
fn pane(q: [Vec3; 4], h: f32, r: f32, out: Vec3) -> MeshData {
    let (w, l) = (q[0].distance(q[1]), q[0].distance(q[3])); let o = rnd(&[(0.0, 0.0, r), (w, 0.0, r), (w, l, r), (0.0, l, r)], 2);
    let mut n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(out); if n.dot(out) < 0.0 { n = -n } let mid = vec2(w, l) * 0.5; let k = vec2(1.0 - 2.0 * h / w, 1.0 - 2.0 * h / l);
    let map = |p: Vec2, z: f32| { let (u, v) = (p.x / w, p.y / l); q[0].lerp(q[1], u).lerp(q[3].lerp(q[2], u), v) + n * z };
    let mut m = MeshData::new(); let c = o.len() as u32; for p in &o { m.verts.push(Vertex::new(map(mid + (*p - mid) * k, h), n, *p)) } for i in 1..c - 1 { m.idx.extend([0, i, i + 1]) }
    let b = m.verts.len() as u32; for p in &o { for (s, z) in [(Vec2::ONE, -h * 0.5), (k, h)] { let mut v = Vertex::new(map(mid + (*p - mid) * s, z), n, *p); v.wind = 1; m.verts.push(v) } }
    for i in 0..c { let (x, y) = (b + i * 2, b + (i + 1) % c * 2); m.idx.extend([x, y, y + 1, x, y + 1, x + 1]) }
    face(m, 35.0, |_| out)
}
/// Aerofoil ring: leading edge, chord vector (towards the trailing edge), thickness vector (up).
fn foil(le: Vec3, chord: Vec3, up: Vec3) -> Vec<Vec3> { [(0.0, 0.0), (0.05, 0.34), (0.2, 0.54), (0.42, 0.52), (0.72, 0.32), (1.0, 0.07), (1.0, -0.07), (0.72, -0.24), (0.42, -0.4), (0.2, -0.42), (0.05, -0.28)].iter().map(|(c, t)| le + chord * *c + up * *t).collect() }
/// Low domed rivet facing +Y.
fn rivet(r: f32) -> MeshData { let mut m = MeshData::new(); for (k, y) in [(1.0, -r * 0.2), (0.62, r * 0.5)] { for i in 0..6 { let a = i as f32 / 6.0 * TAU; m.verts.push(Vertex::new(vec3(a.cos() * r * k, y, a.sin() * r * k), Vec3::Y, Vec2::ZERO)) } }
    for i in 0..6u32 { let j = (i + 1) % 6; m.idx.extend([i, i + 6, j, j, i + 6, j + 6]) } for i in 1..5u32 { m.idx.extend([6, 6 + i + 1, 6 + i]) } face(m, 60.0, |p| p + Vec3::Y * r) }
/// (At a distance it is drawn whole or not at all, never with stakes missing.)
/// The Palisade mark: four stakes of heights 5:7:4:6 crossed by one rail, facing -Z, `s` = height of the tallest stake.
fn mark(s: f32, t: f32) -> MeshData { let mut m = MeshData::new(); if LOW.with(|l| l.get()) > s * 0.57 { return m }
    for (i, h) in [5.0f32, 7.0, 4.0, 6.0].iter().enumerate() { let (h, w, x) = (h / 7.0 * s, s * 0.15, (1.5 - i as f32) * s * 0.25); let (l, r) = if i % 2 == 0 { (h, h - w) } else { (h - w, h) }; m.append(&slab(&off(&pts(&[(-w * 0.5, 0.0), (w * 0.5, 0.0), (w * 0.5, l), (-w * 0.5, r)]), x, -s * 0.5), &[], t, 0.0)); }
    m.with(slab(&rrect(0.0, -s * 0.1, s * 1.12, s * 0.12, 0.0, 1), &[], t * 1.4, 0.0)) }

// ---------- salvage locker ----------
/// Seam height, hinge axis and opening angle of the lid.
const SEAM: f32 = 0.405;
const HINGE: Vec3 = Vec3::new(0.0, 0.42, 0.315);
const SWING: f32 = 1.86;
fn oct(x: f32, z: f32, c: f32) -> Vec<Vec2> { pts(&[(-x + c, -z), (x - c, -z), (x, -z + c), (x, z - c), (x - c, z), (-x + c, z), (-x, z - c), (-x, -z + c)]) }
fn casting(h: f32) -> MeshData { block(0.112, h, 0.112, 0.014) }

fn chest_base(a: &mut Asm) {
    let bay = rrect(0.0, 0.0, 0.93, 0.45, 0.03, 1); let lean = |p: Vec3| { let k = 1.035 - 0.12 * p.y; vec3(p.x * k, p.y, p.z * k) };
    let wall = deck(&oct(0.525, 0.285, 0.035), std::slice::from_ref(&bay), 0.33, 0.012); a.add(if low() { wall } else { tessellate(wall, 0.30) }.at(vec3(0.0, 0.215, 0.0)).warp(lean).pt(TEAL_ST));
    a.add(block(1.0, 0.05, 0.53, 0.012).at(vec3(0.0, 0.052, 0.0)).pt(STEEL_DK));
    a.add(deck(&oct(0.548, 0.308, 0.045), std::slice::from_ref(&bay), 0.034, 0.009).at(vec3(0.0, SEAM - 0.017, 0.0)).pt(STEEL_DK));
    let lip = oct(0.512, 0.272, 0.034); a.add(deck(&oct(0.540, 0.300, 0.043), std::slice::from_ref(&lip), 0.032, 0.0).at(vec3(0.0, SEAM + 0.016, 0.0)).pt(SEAM_LT)); a.add(deck(&lip, &[bay], 0.036, 0.004).at(vec3(0.0, SEAM + 0.017, 0.0)).pt(STEEL_DK));
    // corner castings with lashing slots
    for z in [-0.252, 0.252f32] { a.add(casting(0.125).at(vec3(0.500, 0.0625, z * 1.02)).both().pt(SAND)); let s = z.signum();
        a.add(slab(&ngon(0.0, 0.0, 0.021, 6, 0.0), &[], 0.006, 0.0).at(vec3(0.500, 0.064, z * 1.02 + s * 0.0555)).both().pt(VOID)); a.add(slab(&ngon(0.0, 0.0, 0.021, 6, 0.0), &[], 0.006, 0.0).ry(FRAC_PI_2).at(vec3(0.5555, 0.064, z * 1.02)).both().pt(VOID)); }
    // pressed ribs, front and back
    for z in [-1.0f32, 1.0] { for x in [0.215, 0.375f32] { let _ = z; a.add(slab(&rrect(0.0, 0.0, 0.052, 0.19, 0.012, 1), &[], 0.04, 0.010).at(vec3(x, 0.235, z * 0.286)).both().pt(TEAL_LO)); } }
    a.add(slab(&rrect(0.0, 0.0, 0.052, 0.19, 0.012, 1), &[], 0.04, 0.010).at(vec3(0.0, 0.235, 0.286)).pt(TEAL_LO));
    // lot plate with the four-stake mark
    a.add(slab(&clipped(0.0, 0.0, 0.25, 0.165, 0.042, -1.0), &[], 0.028, 0.006).at(vec3(0.0, 0.232, -0.292)).pt(CORAL_ST)); a.add(mark(0.105, 0.008).at(vec3(0.0, 0.230, -0.307)).pt(CREAM));
    // latch keepers, hinge leaves
    a.add(block(0.085, 0.075, 0.030, 0.006).at(vec3(0.295, 0.335, -0.302)).both().pt(STEEL_DK)); a.add(block(0.11, 0.10, 0.018, 0.005).at(vec3(0.30, 0.350, 0.305)).both().pt(STEEL_DK));
    for x in [0.262, 0.338f32] { a.add(rod(0.019, 0.034, 0.0, 9).right().at(vec3(x - 0.017, HINGE.y, HINGE.z + 0.006)).both().pt(STEEL)); }
    // drop handles
    for z in [-0.125, 0.125f32] { a.add(block(0.030, 0.075, 0.046, 0.008).at(vec3(0.540, 0.275, z)).both().pt(STEEL_DK)); }
    let hx = 0.572; a.add(tube(&[vec3(0.55, 0.285, -0.125), vec3(hx, 0.262, -0.122), vec3(hx + 0.006, 0.232, -0.095), vec3(hx + 0.006, 0.228, 0.0), vec3(hx + 0.006, 0.232, 0.095), vec3(hx, 0.262, 0.122), vec3(0.55, 0.285, 0.125)], &[0.0115], 6).both().pt(STEEL_LT));
    a.add(rod(0.019, 0.135, 0.004, 8).rx(FRAC_PI_2).at(vec3(hx + 0.006, 0.228, -0.0675)).both().pt(CORAL));
}
/// Lid in closed position; the clipped corner carries a locator lamp.
fn chest_lid(a: &mut Asm) {
    let (y0, h, cut) = (SEAM + 0.032, 0.235, 0.105); let slope = |p: Vec3| vec3(p.x * (1.0 - 0.10 * (p.y - y0)), p.y, p.z * (1.0 - 0.75 * (p.y - y0).max(0.0)));
    let prof = |x: f32, e: f32| pts(&[(-x, y0 + 0.022), (x, y0 + 0.022), (x, y0 + h + e), (-x + cut, y0 + h + e), (-x, y0 + h + e - cut)]);
    a.add(deck(&oct(0.548, 0.308, 0.045), &[rrect(0.0, 0.0, 0.93, 0.45, 0.03, 2)], 0.034, 0.009).at(vec3(0.0, y0 + 0.017, 0.0)).pt(STEEL_DK));
    a.add(slab(&prof(0.528, 0.0), &[], 0.590, 0.018).warp(slope).pt(TEAL_ST));
    // ranging band 3:1:1 wrapped over one shoulder
    for (x, w, p) in [(0.235, 0.150, CORAL_ST), (0.135, 0.050, CREAM), (0.085, 0.050, INK)] { a.add(slab(&rrect(x, y0 + 0.030 + h * 0.5 - 0.013, w, h - 0.018, 0.0, 1), &[], 0.602, 0.010).warp(slope).pt(p)); }
    // stiffening ribs on the calm side, stacking rails
    for x in [-0.075, -0.195f32, -0.315] { a.add(slab(&rrect(x, y0 + 0.024 + h * 0.5, 0.050, h - 0.030, 0.0, 1), &[], 0.612, 0.012).warp(slope).pt(TEAL_LO)); }
    for z in [-0.213, 0.213f32] { a.add(casting(0.078).at(vec3(0.474, y0 + h - 0.026, z)).pt(SAND)); a.add(casting(0.078).at(vec3(-0.488, y0 + h - cut - 0.022, z * 1.11)).pt(SAND)); }
    // locator lamp in the clipped corner
    let c = vec3(-0.523 + cut * 0.5, y0 + h - cut * 0.5, 0.0); let tilt = |m: MeshData| m.rz(PI * 0.25).at(c);
    tilt(block(0.090, 0.016, 0.270, 0.005)).pt(STEEL_DK).pipe(a); tilt(brick(0.054, 0.034, 0.210, 0.012).at(vec3(0.0, 0.010, 0.0))).pt(SEAM_LT).pipe(a);
    for z in [-0.055, 0.055f32] { tilt(brick(0.072, 0.046, 0.014, 0.005).at(vec3(0.0, 0.009, z))).pt(STEEL_DK).pipe(a) }
    // over-centre latch levers and hinge knuckles
    a.add(block(0.070, 0.050, 0.034, 0.008).at(vec3(0.295, y0 + 0.042, -0.302)).both().pt(STEEL_DK)); a.add(slab(&rnd(&[(-0.028, -0.115, 0.010), (0.028, -0.115, 0.010), (0.034, 0.030, 0.006), (-0.034, 0.030, 0.006)], 2), &[], 0.018, 0.005).at(vec3(0.295, y0 + 0.030, -0.326)).both().pt(BRASS_D));
    a.add(rod(0.0195, 0.040, 0.0, 9).right().at(vec3(0.280, HINGE.y, HINGE.z + 0.006)).both().pt(STEEL_LT)); a.add(block(0.050, 0.075, 0.016, 0.005).at(vec3(0.300, y0 + 0.035, 0.312)).both().pt(STEEL_DK));
}
trait Pipe: Sized { fn pipe(self, a: &mut Asm); fn pipe_map(self, f: impl Fn(Self) -> MeshData) -> MeshData { f(self) } }
impl Pipe for MeshData { fn pipe(self, a: &mut Asm) { a.add(self); } }

fn chest(open: bool) -> Built { locker(open, false) }
/// Bonded locker: the same case in ink steel under customs seal. Two brass bands over the lid, a lead seal on a wire, an amber lamp.
fn bonded(open: bool) -> Built { locker(open, true) }
/// The case in the colours of the bonded store.
fn inked(m: MeshData) -> MeshData { let c = |p: Pt| MeshData::new().with(brick(1.0, 1.0, 1.0, 0.0).pt(p)).verts[0].col; let swap = [(c(TEAL_ST), c(BOND)), (c(TEAL_LO), c(BOND_LO)), (c(CORAL_ST), c(BRASS)), (c(CREAM), c(BRASS)), (c(SAND), c(STEEL_LT))]; m.map(|v| if let Some(s) = swap.iter().find(|s| s.0[..3] == v.col[..3]) { v.col[..3].copy_from_slice(&s.1[..3]) }) }
const BOND: Pt = pt(Mat::MetalPainted, 0x2A3A66, 0.36); const BOND_LO: Pt = pt(Mat::MetalPainted, 0x1C274A, 0.3); const LEAD: Pt = pt(Mat::MetalBare, 0xAEB4BC, 0.5); const AMBER_LT: Pt = pt(Mat::Emissive, 0xFFB347, 0.0).glow(150);
fn bond_base(a: &mut Asm) {
    for x in [-0.27, 0.27f32] { a.add(slab(&rrect(x, 0.225, 0.085, 0.36, 0.01, 1), &[], 0.618, 0.008).pt(BRASS)); for y in [0.10, 0.33f32] { for z in [-0.311, 0.311f32] { a.add(rivet(0.013).rx(if z < 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 }).at(vec3(x, y, z)).pt(STEEL_LT)); } } }
}
fn bond_lid(a: &mut Asm, sealed: bool) {
    let y0 = SEAM + 0.032; let slope = |p: Vec3| vec3(p.x * (1.0 - 0.10 * (p.y - y0)), p.y, p.z * (1.0 - 0.75 * (p.y - y0).max(0.0))); for x in [-0.27, 0.27f32] { a.add(slab(&rrect(x, y0 + 0.125, 0.085, 0.226, 0.01, 1), &[], 0.630, 0.008).warp(slope).pt(BRASS)); }
    // the wire through both hasps and the lead seal on it: gone once somebody has opened it
    if sealed { a.add(tube(&[vec3(-0.06, y0 + 0.05, -0.318), vec3(-0.035, SEAM - 0.02, -0.334), vec3(0.0, SEAM - 0.05, -0.34), vec3(0.035, SEAM - 0.02, -0.334), vec3(0.06, y0 + 0.05, -0.318)], &[0.006], 6).pt(STEEL_LT)); a.add(turn(&[(0.0, 0.0), (0.052, 0.0), (0.058, 0.008), (0.054, 0.02), (0.04, 0.024), (0.0, 0.024)], 0.002, 18).rx(-FRAC_PI_2).at(vec3(0.0, SEAM - 0.085, -0.325)).pt(LEAD)); a.add(mark(0.05, 0.005).at(vec3(0.0, SEAM - 0.085, -0.352)).pt(BOND)); }
    a.add(block(0.10, 0.03, 0.10, 0.008).at(vec3(0.0, y0 + 0.240, 0.0)).pt(STEEL_DK)); a.add(turn(&[(0.0, 0.0), (0.032, 0.0), (0.032, 0.02), (0.022, 0.042), (0.0, 0.048)], 0.0, 14).at(vec3(0.0, y0 + 0.254, 0.0)).pt(AMBER_LT));
}
fn locker(open: bool, bond: bool) -> Built {
    let a = locker_asm(open, bond); if !open { return (finish(a, 0.62, 0.25, true), vec![Shape::boxy(vec3(0.0, 0.335, 0.0), vec3(1.12, 0.67, 0.63))]) }
    let base = Shape::boxy(vec3(0.0, SEAM * 0.5 + 0.01, 0.0), vec3(1.12, SEAM + 0.03, 0.63)); let q = Quat::from_rotation_x(SWING);
    let lc = HINGE + q * (vec3(0.0, SEAM + 0.032 + 0.118, 0.0) - HINGE);
    (finish(a, 1.10, 0.25, true), vec![base, Shape::Box { c: lc, h: vec3(0.55, 0.118, 0.305), rot: q }])
}
/// All parts of a locker before light and edges are worked in; the painter (bake/containers.rs) starts from them too.
pub fn locker_asm(open: bool, bond: bool) -> Asm {
    let mut a = Asm::default(); let mut lid = Asm::default(); chest_base(&mut a); chest_lid(&mut lid); if bond { a.0 = inked(a.0); lid.0 = inked(lid.0); bond_base(&mut a); bond_lid(&mut lid, !open) }
    if !open { a.add(lid.0); return a }
    // lid liner: glowing perimeter, waffle foam
    let y0 = SEAM + 0.032; lid.add(deck(&rrect(0.0, 0.0, 0.93, 0.45, 0.03, 2), &[rrect(0.0, 0.0, 0.895, 0.415, 0.03, 2)], 0.012, 0.0).at(vec3(0.0, y0 + 0.016, 0.0)).pt(SEAM_LT)); lid.add(deck(&rrect(0.0, 0.0, 0.895, 0.415, 0.03, 2), &[], 0.02, 0.0).at(vec3(0.0, y0 + 0.014, 0.0)).pt(FOAM));
    for x in 0..5 { for z in 0..2 { lid.add(brick(0.142, 0.02, 0.155, 0.0).at(vec3((x as f32 - 2.0) * 0.165, y0 + 0.004, (z as f32 - 0.5) * 0.178)).pt(FOAM.hue(0x465766))); } }
    let q = Quat::from_rotation_x(SWING); a.add(lid.0.at(-HINGE).rot(q).at(HINGE));
    // foam tray over a lit floor: the cut-outs glow
    a.add(deck(&rrect(0.0, 0.0, 0.94, 0.46, 0.0, 1), &[], 0.02, 0.0).at(vec3(0.0, 0.296, 0.0)).pt(SEAM_LT.glow(38)));
    let cuts = [rnd(&[(-0.40, 0.045, 0.02), (0.02, 0.045, 0.02), (0.06, 0.085, 0.02), (0.06, 0.165, 0.02), (-0.40, 0.165, 0.02)], 1), rrect(-0.275, -0.085, 0.25, 0.15, 0.03, 1), ngon(-0.055, -0.085, 0.068, 12, 0.5), ngon(0.125, -0.085, 0.068, 12, 0.5), rnd(&[(0.24, -0.165, 0.02), (0.40, -0.165, 0.02), (0.40, 0.165, 0.02), (0.14, 0.165, 0.02), (0.14, 0.065, 0.02), (0.24, 0.02, 0.02)], 1)];
    a.add(deck(&rrect(0.0, 0.0, 0.928, 0.448, 0.03, 1), &cuts, 0.045, 0.007).at(vec3(0.0, 0.340, 0.0)).pt(FOAM));
    // stay struts
    let tip = HINGE + q * (vec3(0.445, y0 + 0.012, -0.05) - HINGE); let foot = vec3(0.445, 0.345, 0.02); let mid = foot.lerp(tip, 0.55); a.add(strut(foot, mid, 0.0105, 6).both().pt(STEEL_DK)); a.add(strut(mid, tip, 0.006, 6).both().pt(STEEL_LT));
    a
}

// ---------- ammo box ----------
/// Squat tote: slate end frames rise above a mustard body and carry a full-width bar.
fn ammo_box() -> Built { let a = ammo_box_asm(); (finish(a, 0.52, 0.16, true), vec![Shape::boxy(vec3(0.0, 0.16, 0.0), vec3(0.6, 0.32, 0.33))]) }
pub fn ammo_box_asm() -> Asm {
    let mut a = Asm::default();
    let end = rnd(&[(-0.165, 0.0, 0.012), (0.165, 0.0, 0.012), (0.172, 0.060, 0.012), (0.150, 0.215, 0.02), (0.042, 0.335, 0.03), (-0.042, 0.335, 0.03), (-0.150, 0.215, 0.02), (-0.172, 0.060, 0.012)], 2);
    let win = rnd(&[(-0.085, 0.222, 0.012), (0.085, 0.222, 0.012), (0.030, 0.285, 0.012), (-0.030, 0.285, 0.012)], 2);
    a.add(plate(&end, &[win], 0.040, 0.008).at(vec3(0.268, 0.0, 0.0)).both().pt(SLATE));
    a.add(plate(&rnd(&[(-0.146, 0.022, 0.012), (0.146, 0.022, 0.012), (0.150, 0.070, 0.010), (0.134, 0.168, 0.008), (-0.134, 0.168, 0.008), (-0.150, 0.070, 0.010)], 2), &[], 0.505, 0.006).pt(MUSTARD));
    // lid: overlapping lip, two-step deck
    a.add(plate(&rnd(&[(-0.146, 0.160, 0.004), (0.146, 0.160, 0.004), (0.144, 0.182, 0.006), (0.100, 0.206, 0.008), (-0.100, 0.206, 0.008), (-0.144, 0.182, 0.006)], 2), &[], 0.498, 0.006).pt(INK));
    for x in [-0.16, 0.0, 0.16f32] { a.add(plate(&rnd(&[(-0.150, 0.158, 0.003), (0.150, 0.158, 0.003), (0.149, 0.185, 0.004), (0.103, 0.212, 0.006), (-0.103, 0.212, 0.006), (-0.149, 0.185, 0.004)], 1), &[], 0.026, 0.004).at(vec3(x, 0.0, 0.0)).pt(SLATE)); }
    // carry bar with grip sleeve
    a.add(rod(0.0145, 0.56, 0.0, 8).right().at(vec3(-0.28, 0.306, 0.0)).pt(STEEL_LT)); a.add(turn(&[(0.0, 0.0), (0.025, 0.0), (0.025, 0.018), (0.020, 0.018), (0.020, 0.094), (0.0225, 0.094), (0.0225, 0.106), (0.020, 0.106), (0.020, 0.182), (0.025, 0.182), (0.025, 0.20), (0.0, 0.20)], 0.0, 10).right().at(vec3(-0.10, 0.306, 0.0)).pt(CORAL));
    a.add(turn(&[(0.027, 0.0), (0.024, 0.013), (0.0, 0.015)], 0.0, 10).right().at(vec3(0.286, 0.306, 0.0)).both().pt(BRASS));
    // front: three raised rounds on a clipped plate, ribs, toggle clasp
    for s in [-1.0f32, 1.0] { a.add(slab(&clipped(0.0, 0.0, 0.176, 0.092, 0.024, -s), &[], 0.022, 0.004).rx(-s * 0.12).at(vec3(0.0, 0.090, s * 0.1455)).pt(CREAM));
        for i in 0..3 { let o = pts(&[(-0.013, -0.032), (0.013, -0.032), (0.013, 0.010), (0.007, 0.032), (-0.007, 0.032), (-0.013, 0.010)]); a.add(slab(&o, &[], 0.008, 0.0).rx(-s * 0.12).at(vec3((i as f32 - 1.0) * 0.042, 0.090, s * 0.1565)).pt(INK)); }
        for x in [0.142, 0.200f32] { a.add(brick(0.028, 0.090, 0.026, 0.006).rx(-s * 0.165).at(vec3(x, 0.112, s * 0.140)).both().pt(MUSTARD.hue(0xC4871F))); } }
    a.add(slab(&rnd(&[(-0.024, 0.0, 0.006), (0.024, 0.0, 0.006), (0.030, 0.052, 0.006), (-0.030, 0.052, 0.006)], 2), &[], 0.014, 0.004).at(vec3(0.0, 0.140, -0.154)).pt(BRASS));
    // rubber feet, end bolts and a warm end plate
    for z in [-0.115, 0.115f32] { a.add(brick(0.056, 0.026, 0.066, 0.008).at(vec3(0.268, 0.013, z)).both().pt(RUBBER)); a.add(rivet(0.011).right().at(vec3(0.2885, 0.190, z)).both().pt(STEEL_LT)); }
    a.add(plate(&clipped(0.0, 0.100, 0.176, 0.104, 0.026, 1.0), &[], 0.010, 0.003).at(vec3(0.290, 0.0, 0.0)).both().pt(MUSTARD)); for i in 0..3 { let o = pts(&[(-0.014, -0.034), (0.014, -0.034), (0.014, 0.010), (0.007, 0.034), (-0.007, 0.034), (-0.014, 0.010)]); a.add(plate(&off(&o, (i as f32 - 1.0) * 0.044, 0.100), &[], 0.006, 0.0).at(vec3(0.2955, 0.0, 0.0)).both().pt(INK)); }
    a
}

// ---------- supply drop ----------
/// Ring centres of the crate's lift eyes; the chute's lines end here.
const EYE: Vec3 = Vec3::new(0.50, 1.275, 0.50);

fn supply_crate() -> Built { let a = supply_crate_asm(); (finish(a, 1.05, 0.3, true), vec![Shape::boxy(vec3(0.0, 0.6, 0.0), vec3(1.32, 1.2, 1.32))]) }
pub fn supply_crate_asm() -> Asm {
    let mut a = Asm::default(); let (lo, hi) = (0.13, 1.17); let cy = (lo + hi) * 0.5;
    a.add(block(1.10, hi - lo - 0.04, 1.10, 0.02).at(vec3(0.0, cy, 0.0)).pt(ORANGE.hue(0xDC6C2A)));
    for k in 0..4 { let r = k as f32 * FRAC_PI_2; let mut s = Asm::default();
        let hole = clipped(0.0, 0.0, 0.80, 0.70, 0.17, if k % 2 == 0 { -1.0 } else { 1.0 });
        s.add(slab(&rrect(0.0, 0.0, 1.12, hi - lo - 0.02, 0.01, 1), &[hole], 0.060, 0.012).at(vec3(0.0, cy, -0.565)).pt(ORANGE));
        for x in [-0.30, 0.30f32] { s.add(slab(&rrect(0.0, 0.0, 0.085, 0.66, 0.0, 1), &[], 0.034, 0.012).at(vec3(x, cy, -0.560)).pt(ORANGE.hue(0xC95F22))); }
        if k % 2 == 0 { s.add(slab(&clipped(0.0, 0.0, 0.36, 0.36, 0.085, -1.0), &[], 0.040, 0.008).at(vec3(0.0, cy, -0.562)).pt(CREAM)); s.add(mark(0.235, 0.012).at(vec3(0.0, cy, -0.584)).pt(INK)); }
        else { for i in 0..3 { s.add(slab(&rrect(0.0, 0.0, 0.46, 0.075, 0.01, 1), &[], 0.040, 0.012).at(vec3(0.0, cy + (i as f32 - 1.0) * 0.17, -0.560)).pt(SLATE)); } }
        a.add(s.0.ry(r)); }
    // ink corner castings and posts
    for z in [-0.565, 0.565f32] { for y in [lo + 0.075, hi - 0.065] { a.add(block(0.19, 0.18, 0.19, 0.022).at(vec3(0.565, y, z)).both().pt(INK)); } a.add(block(0.10, 0.80, 0.10, 0.018).at(vec3(0.578, cy, z * 1.023)).both().pt(SLATE));
        for y in [lo + 0.075, hi - 0.065] { a.add(rivet(0.022).rx(z.signum() * FRAC_PI_2).at(vec3(0.565, y, z * 1.168)).both().pt(STEEL_LT)); a.add(rivet(0.022).right().at(vec3(0.660, y, z)).both().pt(STEEL_LT)); } }
    // lid deck with clipped hatch
    a.add(block(0.98, 0.035, 0.98, 0.012).at(vec3(0.0, hi - 0.004, 0.0)).pt(ORANGE)); a.add(deck(&clipped(0.0, 0.0, 0.62, 0.62, 0.14, 1.0), &[], 0.03, 0.01).at(vec3(0.0, hi + 0.018, 0.0)).pt(SLATE));
    // skids with upturned toes
    let sk = rnd(&[(-0.60, 0.050, 0.02), (-0.50, 0.0, 0.04), (0.50, 0.0, 0.04), (0.60, 0.050, 0.02), (0.60, 0.095, 0.01), (-0.60, 0.095, 0.01)], 3);
    a.add(plate(&sk, &[], 0.15, 0.014).at(vec3(0.40, 0.0, 0.0)).both().pt(RUBBER)); for z in [-0.40, 0.0, 0.40f32] { a.add(brick(1.02, 0.05, 0.12, 0.012).at(vec3(0.0, 0.112, z)).pt(STEEL_DK)); }
    // webbing: two loops over the lid and a belly band, buckles
    let loopy = |x: f32, y0: f32, y1: f32, t: f32| slab(&rrect(0.0, (y0 + y1) * 0.5, x, y1 - y0, 0.012, 1), &[rrect(0.0, (y0 + y1) * 0.5, x - t, y1 - y0 - t, 0.010, 1)], 0.075, 0.004);
    a.add(loopy(1.222, lo - 0.004, hi + 0.043, 0.02).at(vec3(0.0, 0.0, 0.245)).pt(WEB)); a.add(loopy(1.222, lo - 0.004, hi + 0.043, 0.02).at(vec3(0.0, 0.0, -0.245)).pt(WEB));
    for z in [-0.245, 0.245f32] { a.add(brick(0.030, 0.13, 0.115, 0.010).at(vec3(0.612, 0.80, z)).both().pt(STEEL_LT)); a.add(brick(0.040, 0.030, 0.085, 0.008).at(vec3(0.614, 0.80, z)).both().pt(CORAL)); }
    // lift eyes
    for z in [-EYE.z, EYE.z] { a.add(turn(&[(0.070, 0.0), (0.070, 0.018), (0.034, 0.030), (0.026, 0.060), (0.0, 0.062)], 0.0, 10).at(vec3(EYE.x, hi + 0.020, z)).both().pt(STEEL)); let s = z.signum(); a.add(torus(0.050, 0.0155, 10, 5).rx(FRAC_PI_2).ry(PI * 0.25 * s).at(vec3(EYE.x, EYE.y, z)).both().pt(STEEL_LT)); }
    // caged beacon
    let b = hi + 0.032; a.add(turn(&[(0.115, 0.0), (0.115, 0.022), (0.082, 0.034), (0.082, 0.05), (0.0, 0.05)], 0.004, 12).at(vec3(0.0, b, 0.0)).pt(STEEL_DK)); a.add(turn(&[(0.066, 0.0), (0.062, 0.075), (0.040, 0.105), (0.0, 0.112)], 0.0, 10).at(vec3(0.0, b + 0.048, 0.0)).pt(SEAM_LT));
    for i in 0..2 { let q = Quat::from_rotation_y(i as f32 * FRAC_PI_2 + 0.4); a.add(tube(&[q * vec3(-0.092, b + 0.03, 0.0), q * vec3(-0.090, b + 0.12, 0.0), q * vec3(-0.055, b + 0.168, 0.0), q * vec3(0.055, b + 0.168, 0.0), q * vec3(0.090, b + 0.12, 0.0), q * vec3(0.092, b + 0.03, 0.0)], &[0.0085], 5).pt(STEEL_DK)); }
    a
}

/// Chute gore: cloth without rim walls, because tapes and hem cord cover every edge.
fn gore(gr: &[Vec<Vec3>], t: f32) -> MeshData { let c = |p: Vec3| p - Vec3::Y * 3.4; let low: Vec<Vec<Vec3>> = gr.iter().map(|r| r.iter().map(|p| *p - c(*p).normalize_or(Vec3::Y) * t).collect()).collect(); patch(gr, 40.0, c).with(patch(&low, 40.0, |p| -c(p))) }
fn supply_chute() -> Built {
    const N: usize = 16; let mut a = Asm::default(); let (r, y0, h) = (2.5f32, 4.05, 1.75);
    // meridian: t 0 at the skirt, 1 at the vent; the skirt tucks in slightly
    let mer = |t: f32| { let an = -0.16 + (FRAC_PI_2 + 0.16 - 0.13) * t; vec2(r * an.cos().max(0.0).powf(0.92), y0 + h * (an.sin() + 0.16) / 1.16) };
    let at = |i: f32, t: f32, bulge: f32, lift: f32| { let k = i.fract(); let b = (k * PI).sin(); let m = mer(t); let an = i / N as f32 * TAU; let w = (1.0 - t * 0.55) * bulge; let q = m.x * (1.0 + 0.075 * b * w) * if bulge > 0.0 { 1.0 } else { 1.004 }; let sc = lift * b * (1.0 - (t / 0.16).min(1.0)).powi(2); vec3(an.cos() * q, m.y + 0.05 * b * w + sc, an.sin() * q) };
    let ts: &[f32] = [&[0.0, 1.0 / 7.0, 2.0 / 7.0, 3.0 / 7.0, 4.0 / 7.0, 5.0 / 7.0, 6.0 / 7.0, 1.0][..], &[0.0, 0.16, 0.43, 5.0 / 7.0, 1.0], &[0.0, 0.36, 5.0 / 7.0, 1.0]][lv()]; let (rows, cap, cols) = (ts.len() - 1, [5, 3, 2][lv()], [4usize, 2, 2][lv()]);
    for i in 0..N { let paint = match i % 4 { 3 => CREAM_CL, _ => CORAL_CL };
        let grid = |t0: usize, t1: usize| -> Vec<Vec<Vec3>> { ts[t0..=t1].iter().map(|t| (0..=cols).map(|c| { let u = (c as f32 / cols as f32).min(0.9999); at(i as f32 + u, *t, 1.0, 0.17) }).collect()).collect() };
        a.add(gore(&grid(0, cap), 0.02).pt(paint)); a.add(gore(&grid(cap, rows), 0.02).pt(CREAM_CL));
        // seam tape and hem cord
        let tape: Vec<Vec3> = ts.iter().map(|t| at(i as f32, *t, 0.0, 0.0)).collect(); if lv() < 2 { a.add(tube(&tape, &[0.030], 4).pt(INK_CL)); }
        let hem: Vec<Vec3> = (0..=cols).map(|c| at(i as f32 + (c as f32 / cols as f32).min(0.9999), 0.0, 1.0, 0.17)).collect(); if lv() < 2 { a.add(tube(&hem, &[0.026], 3).pt(INK_CL)); }
        // suspension line to the nearest lift eye
        let p = at(i as f32, 0.0, 0.0, 0.0); let an = (i as f32) / N as f32 * TAU + 1e-3; let e = vec3(EYE.x * an.cos().signum(), EYE.y + 0.05, EYE.z * an.sin().signum()); a.add(tube(&[p, p.lerp(e, 0.5) + vec3(p.x, 0.0, p.z) * 0.012, e], &[0.013], 3).pt(WEB)); }
    a.add(torus(mer(1.0).x, 0.035, segs(16), segs(5).min(5)).at(vec3(0.0, mer(1.0).y, 0.0)).pt(INK_CL));
    for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0f32)] { a.add(brick(0.055, 0.11, 0.055, 0.012).at(vec3(EYE.x * x, EYE.y + 0.075, EYE.z * z)).pt(CORAL_ST)); }
    (finish(a, 2.4, 0.9, false), vec![])
}
const CORAL_CL: Pt = pt(Mat::Fabric, 0xF0684A, 0.2);
const CREAM_CL: Pt = pt(Mat::Fabric, 0xF3E8D2, 0.2);
const INK_CL: Pt = pt(Mat::Fabric, 0x2F3E5C, 0.2);

// ---------- glider ----------
/// Span of the sail in metres, and the points where lines are tied: (cell seam 0..=3, chord).
pub const SAIL_PINS: [(usize, f32); 11] = [(0, 0.10), (0, 0.84), (1, 0.10), (1, 0.48), (1, 0.84), (2, 0.10), (2, 0.48), (2, 0.84), (3, 0.14), (3, 0.72), (0, 0.48)];
/// Point of the sail. `u` -1..1 across the span (seams at thirds), `c` 0 leading .. 1 trailing edge. Straight trailing edge, clipped rear corners.
pub fn sail(u: f32, c: f32) -> Vec3 {
    let s = u.abs().min(1.0); let le = 0.66 - 0.30 * s.powf(2.2); let te = -0.66 + 0.16 * s * s + 0.17 * saturate((s - 0.80) / 0.20); let ch = le - te; let b = ((s * 3.0).fract() * PI).sin(); let arc = (c * PI).sin().max(0.0);
    let y = 0.86 - 0.36 * s * s + ch * 0.17 * (c.powf(0.62) * PI).sin().max(0.0) + 0.060 * b * arc.powf(0.6) + 0.009 * c * c * b * (c * 11.0 + u * 13.0).sin();
    g(1.86 * (u - 0.05 * u * u * u), y, le - ch * c)
}
/// Authored white: `Instance.tint` gives the canvas its colour, `tint2` the odd cell and the trim. Two whites, so that pal_bake can tell them apart.
const SAIL_CL: Pt = pt(Mat::Fabric, 0xFFFFFF, 0.0).tint(); const SAIL_CO: Pt = Pt { flag: 2, ..pt(Mat::Fabric, 0xFDFDFD, 0.0) }; const SAIL_IN: Pt = pt(Mat::Fabric, 0x26345A, 0.0);
const CORD: Pt = pt(Mat::Fabric, 0xE3D4B0, 0.0);
fn glider() -> Built { (finish(glider_asm(), 1.0, 0.4, false), vec![]) }
/// Unfinished parts, for pal_bake.
pub fn glider_asm() -> Asm {
    let mut a = Asm::default(); let (nu, nc) = [(6usize, 11usize), (3, 5), (2, 3)][lv()]; let third = |k: i32| k as f32 / 3.0;
    // six billowed cells: cream, one coral cell on the right, navy leading band and trailing hem
    for k in -3..3i32 { let (u0, u1) = (third(k), third(k + 1)); let grid = |c0: f32, c1: f32, n: usize| -> Vec<Vec<Vec3>> { (0..=n).map(|i| (0..=nu).map(|j| sail((u0 + (u1 - u0) * j as f32 / nu as f32).clamp(-1.0, 1.0), c0 + (c1 - c0) * i as f32 / n as f32)).collect()).collect() };
        a.add(cloth(&grid(0.0, 0.09, [2, 1, 1][lv()]), 0.007, Vec3::Y).pt(SAIL_IN)); a.add(cloth(&grid(0.09, 0.965, nc), 0.006, Vec3::Y).pt(if k == 1 { SAIL_CO } else { SAIL_CL })); a.add(cloth(&grid(0.965, 1.0, 1), 0.010, Vec3::Y).pt(SAIL_IN)); }
    // folding spar in the nose of the sail with brass sleeves at the folds, clipped end caps
    let sp = |u: f32| sail(u, 0.012) - Vec3::Y * 0.016; let n = [18, 10, 6][lv()]; let spar: Vec<Vec3> = (0..=n).map(|i| sp(-1.0 + 2.0 * i as f32 / n as f32)).collect(); a.add(tube(&spar, &[0.0215], 10).pt(SAIL_IN));
    for u in [-2.0f32, -1.0, 1.0, 2.0] { let c = sp(u / 3.0); let d = (sp(u / 3.0 + 0.01) - sp(u / 3.0 - 0.01)).normalize(); let m = if low() { rod(0.029, 0.09, 0.0, 6) } else { turn(&[(0.020, 0.0), (0.030, 0.0), (0.030, 0.016), (0.0265, 0.020), (0.0265, 0.070), (0.030, 0.074), (0.030, 0.090), (0.020, 0.090)], 0.0018, 14) }; a.add(m.at(Vec3::Y * -0.045).rot(Quat::from_rotation_arc(Vec3::Y, d)).at(c).pt(BRASS_D)); }
    for s in [-1.0f32, 1.0] { let c = sp(s); a.add(if low() { brick(0.06, 0.05, 0.05, 0.0) } else { turn(&[(0.0, -0.030), (0.027, -0.030), (0.027, 0.012), (0.019, 0.026), (0.0, 0.026)], 0.003, 12).rz(-FRAC_PI_2 * s) }.at(c).pt(SAIL_CO)); }
    // battens under every seam with brass shoes at the hem
    for k in -3..=3i32 { if lv() == 2 && k != 0 { continue } let u = third(k) * 0.996; let p: Vec<Vec3> = (0..=[9, 5, 3][lv()]).map(|i| sail(u, 0.02 + 0.99 * i as f32 / [9.0, 5.0, 3.0][lv()]) - Vec3::Y * 0.013).collect(); let e = p[p.len() - 1]; a.add(tube(&p, &[if k == 0 { 0.0105 } else { 0.0075 }], 6).pt(STEEL_DK)); if !low() { a.add(turn(&[(0.0, -0.030), (0.0125, -0.030), (0.0125, 0.010), (0.008, 0.018), (0.0, 0.018)], 0.0015, 10).rx(FRAC_PI_2).at(e).pt(BRASS_D)); } }
    // lines from webbing tabs, gathered at one brass ring above the bar
    let hub = vec3(0.0, 0.235, 0.0);
    if lv() < 2 { for (k, c) in SAIL_PINS { for s in [-1.0f32, 1.0] { if k == 0 && s < 0.0 { continue } let q = sail(s * third(k as i32) * 0.99, c) - Vec3::Y * 0.012; let d = (hub - q).normalize(); let e = q + d * 0.055;
        a.add(crate::items::ribbon(&[q - d * 0.006, q + d * 0.036], Vec3::Z, 0.026, 0.004).pt(SAIL_IN)); if !low() { a.add(torus(0.0135, 0.0028, 12, 5).rx(FRAC_PI_2).rot(Quat::from_rotation_arc(Vec3::NEG_Y, d)).at(q + d * 0.045).pt(BRASS_D)); }
        let mid = e.lerp(hub, 0.5) - Vec3::Y * 0.010; let end = hub - d * 0.036; a.add(tube(&[e, mid, end], &[0.0034], 5).pt(CORD)); if !low() { a.add(tube(&[e + d * 0.004, e + d * 0.030], &[0.0060], 6).pt(SAIL_CO)); a.add(tube(&[end - d * 0.034, end], &[0.0056], 6).pt(CORD)); } } } }
    a.add(torus(0.036, 0.0068, 22, 8).rx(FRAC_PI_2).at(hub).pt(BRASS_D));
    // risers: two webbing straps from the ring to the bar with a steel slide buckle and a loose, stitched tail
    for s in [-1.0f32, 1.0] { let (p, q) = (hub + vec3(0.020 * s, -0.030, 0.0), vec3(0.296 * s, 0.016, 0.0)); let d = (q - p).normalize(); let side = d.cross(Vec3::Z).normalize() * s;
        a.add(crate::items::ribbon(&[p - d * 0.012, p.lerp(q, 0.5), q], Vec3::Z, 0.036, 0.0045).pt(SAIL_IN)); if low() { continue }
        a.add(crate::items::ribbon(&[p.lerp(q, 0.56) + side * 0.005, p.lerp(q, 0.80) + side * 0.008, p.lerp(q, 0.86) + side * 0.016], Vec3::Z, 0.034, 0.003).pt(SAIL_CO)); let c = p.lerp(q, 0.52); let rot = Quat::from_rotation_arc(Vec3::Y, d); for z in [-0.021f32, 0.021] { a.add(brick(0.013, 0.040, 0.006, 0.002).at(Vec3::Z * z).rot(rot).at(c).pt(STEEL_LT)); } for y in [-0.017f32, 0.0, 0.017] { a.add(brick(0.013, 0.006, 0.046, 0.002).at(Vec3::Y * y).rot(rot).at(c).pt(STEEL_LT)); } }
    // control bar: grips stay where the hands are animated (x 0.115 to 0.255)
    a.add(rod(0.0155, 0.65, 0.003, 14).right().at(vec3(-0.325, 0.0, 0.0)).pt(STEEL_LT)); a.add(if low() { rod(0.021, 0.14, 0.0, 6) } else { turn(&[(0.0, 0.0), (0.025, 0.0), (0.025, 0.010), (0.0195, 0.014), (0.0205, 0.040), (0.0188, 0.055), (0.0208, 0.070), (0.0188, 0.085), (0.0205, 0.100), (0.0195, 0.126), (0.025, 0.130), (0.025, 0.14), (0.0, 0.14)], 0.0, 14) }.right().at(vec3(0.115, 0.0, 0.0)).both().pt(RUBBER));
    for s in [-1.0f32, 1.0] { a.add(if low() { brick(0.05, 0.05, 0.05, 0.0) } else { turn(&[(0.0, -0.022), (0.023, -0.022), (0.023, 0.022), (0.0, 0.022)], 0.003, 14).rz(FRAC_PI_2) }.at(vec3(0.296 * s, 0.0, 0.0)).pt(BRASS_D)); a.add(rod(0.020, 0.018, 0.003, 12).right().at(vec3(0.321 * s - 0.009, 0.0, 0.0)).pt(SAIL_CO)); }
    // player-coloured streamers at the clipped rear corners
    for (s, len, y) in [(-1.0f32, 0.80f32, 0.0f32), (1.0, 0.80, 0.0), (-1.0, 0.52, 0.035), (1.0, 0.52, 0.035)] { let p = sail(s * (0.90 - y), 1.0); let f = |t: f32| p + vec3(0.030 * s * (t * 5.0 + y * 40.0).sin(), -0.09 * t + 0.030 * t * (t * 9.0 + y * 60.0).sin(), len * t); let n = [14, 4, 2][lv()]; let path: Vec<Vec3> = (0..=n).map(|i| f(i as f32 / n as f32)).collect(); a.add(crate::items::ribbon(&path, Vec3::X, 0.034, 0.002).pt(ACCENT)); }
    a
}

// ---------- the Courier ----------
/// Hull stations: z, half width, crown y, keel y, waist y.
const HULL: [[f32; 5]; 11] = [[-10.75, 0.75, -0.25, -1.20, -0.75], [-10.45, 1.28, 0.20, -1.62, -0.72], [-9.80, 1.70, 0.62, -1.95, -0.62], [-8.60, 1.98, 0.95, -2.18, -0.52], [-6.50, 2.08, 1.30, -2.30, -0.45], [-4.00, 2.10, 1.78, -2.32, -0.40],
    [0.00, 2.10, 1.92, -2.32, -0.40], [2.50, 2.10, 1.95, -2.25, -0.40], [5.20, 2.04, 1.97, -1.92, -0.36], [8.00, 1.86, 2.00, -1.75, -0.22], [10.80, 1.58, 2.02, -1.60, 0.0]];
const FLOOR: f32 = -1.62;
const BAY: f32 = 5.2;
fn station(z: f32) -> [f32; 5] { let n = HULL.len(); let k = (0..n - 2).find(|&k| z < HULL[k + 1][0]).unwrap_or(n - 2); let (a, b) = (HULL[k], HULL[k + 1]); let h = b[0] - a[0]; let t = saturate((z - a[0]) / h);
    let sl = |i: usize, c: usize| { let (p, q) = (HULL[i.saturating_sub(1)], HULL[(i + 1).min(n - 1)]); (q[c] - p[c]) / (q[0] - p[0]) }; let mut o = [z; 5];
    for c in 1..5 { let (t2, t3) = (t * t, t * t * t); o[c] = a[c] * (2.0 * t3 - 3.0 * t2 + 1.0) + sl(k, c) * h * (t3 - 2.0 * t2 + t) + b[c] * (3.0 * t2 - 2.0 * t3) + sl(k + 1, c) * h * (t3 - t2) } o }
/// Hull surface at station `z`, angle `an` (0 = right waist, 90 deg = crown), pushed outwards by `o`.
fn hull(z: f32, an: f32, o: f32) -> Vec3 { let s = station(z); let (sn, cs) = an.sin_cos(); let e = if sn > 0.0 { 3.3f32 } else { 3.0 }; let q = |v: f32| v.signum() * v.abs().powf(2.0 / e); let hy = if sn > 0.0 { s[2] - s[4] } else { s[4] - s[3] };
    let p = vec3(s[1] * q(cs), s[4] + hy * q(sn), z); if o == 0.0 { return p } p + hull_n(z, an) * o }
fn hull_n(z: f32, an: f32) -> Vec3 { let e = 0.03; let dz = hull((z + e).min(10.79), an, 0.0) - hull((z - e).max(-10.74), an, 0.0); let da = hull(z, an + e, 0.0) - hull(z, an - e, 0.0); let n = da.cross(dz).normalize_or(Vec3::Y); let s = station(z); if n.dot(hull(z, an, 0.0) - vec3(0.0, s[4], z)) < 0.0 { -n } else { n } }
/// Angle on the right-hand side at which the hull passes height `y`.
fn hull_a(z: f32, y: f32) -> f32 { let s = station(z); let up = y > s[4]; let (h, e) = if up { (s[2] - s[4], 3.3) } else { (s[4] - s[3], 3.0) }; let v = (((y - s[4]).abs() / h).min(1.0)).powf(e * 0.5).asin(); if up { v } else { -v } }
/// Conformal raised panel on the hull with a chamfered rim. Angles in radians, `h` = height above the skin.
fn hull_panel(z: (f32, f32), an: impl Fn(f32) -> (f32, f32), h: f32, nz: usize, na: usize) -> MeshData {
    let (nz, na) = (half(nz, 1), half(na, 1)); let r = h.min((z.1 - z.0).abs() * 0.3); let zs: Vec<f32> = (0..=nz).map(|i| z.0 + r + (z.1 - z.0 - 2.0 * r) * i as f32 / nz as f32).collect(); let ra = r / 2.0;
    let row = |zq: f32, o: f32, grow: f32| -> Vec<Vec3> { let (a0, a1) = an(zq); let (a0, a1) = (a0 + (ra - grow) * (a1 - a0).signum(), a1 - (ra - grow) * (a1 - a0).signum()); (0..=na).map(|j| hull(zq, a0 + (a1 - a0) * j as f32 / na as f32, o)).collect() };
    let out = |p: Vec3| p - vec3(0.0, station(p.z.clamp(-10.7, 10.7))[4], p.z); let top: Vec<Vec<Vec3>> = zs.iter().map(|q| row(*q, h, 0.0)).collect(); let edge = |g: [Vec<Vec3>; 2]| patch(&g, 40.0, out).map(|v| v.wind = 1); let lo = -0.02;
    let mut m = patch(&top, 40.0, out); m.append(&edge([row(z.0, lo, ra), top[0].clone()])); m.append(&edge([top[nz].clone(), row(z.1, lo, ra)]));
    for j in [0, na] { let rim: Vec<Vec3> = zs.iter().enumerate().map(|(i, q)| { let e = if i == 0 { z.0 } else if i == nz { z.1 } else { *q }; row(e, lo, ra)[j] }).collect(); m.append(&edge([rim, top.iter().map(|r| r[j]).collect()])); } m
}
/// Place a +Y part on the hull surface.
fn on_hull(m: MeshData, z: f32, an: f32, o: f32) -> MeshData { m.rot(Quat::from_rotation_arc(Vec3::Y, hull_n(z, an))).at(hull(z, an, o)) }
/// Height of the hull roof above (x, z).
fn crown(x: f32, z: f32) -> f32 { let s = station(z); let c = (x.abs() / s[1]).min(1.0).powf(1.65); s[4] + (s[2] - s[4]) * (1.0 - c * c).max(0.0).sqrt().powf(1.0 / 1.65) }
/// Lower edge of the tail opening.
fn sill(z: f32) -> f32 { let t = saturate((z - BAY) / (10.8 - BAY)); lerp(FLOOR, station(z)[4] - 0.02, t.powf(1.25)) }

fn courier() -> Built {
    let mut a = Asm::default(); let zs: Vec<f32> = [-10.75, -10.6, -10.35, -10.0, -9.4, -8.6, -7.6, -6.5, -5.2, -4.0, -2.0, 0.0, 1.5, 3.0, 4.2, BAY].to_vec(); let aft = [BAY, 6.3, 7.4, 8.5, 9.7, 10.8f32];
    let out = |p: Vec3| p - vec3(0.0, station(p.z.clamp(-10.7, 10.7))[4], p.z); let arc = |z: f32, a0: f32, a1: f32, n: usize, o: f32| -> Vec<Vec3> { let n = half(n, 2); (0..=n).map(|j| hull(z, a0 + (a1 - a0) * j as f32 / n as f32, o)).collect() };
    // --- skin: orange crown, cream belly
    let up: Vec<Vec<Vec3>> = zs.iter().chain(aft[1..].iter()).map(|z| arc(*z, 0.0, PI, 24, 0.0)).collect(); a.add(patch(&up, 45.0, out).pt(ORANGE));
    let lo: Vec<Vec<Vec3>> = zs.iter().map(|z| arc(*z, 0.0, -PI, 20, 0.0)).collect(); a.add(patch(&lo, 45.0, out).pt(CREAM));
    let side: Vec<Vec<Vec3>> = aft.iter().map(|z| arc(*z, 0.0, hull_a(*z, sill(*z)), 4, 0.0)).collect(); a.add(patch(&side, 45.0, out).both().pt(CREAM));
    a.add(slab(&ring(vec3(0.0, 0.0, 0.0), vec3(0.74, 0.0, 0.0), vec3(0.0, 0.46, 0.0), 3.0, 20).iter().map(|p| p.truncate()).collect::<Vec<_>>(), &[], 0.16, 0.05).at(vec3(0.0, -0.72, -10.75)).pt(SLATE));
    // --- hold: lining, floor, bulkhead, frames, benches, warm light
    let hold: Vec<f32> = vec![-3.8, -1.5, 1.0, 3.0, BAY, 6.3, 7.4, 8.5, 9.7, 10.8]; let cut = |z: f32| hull_a(z, if z <= BAY { FLOOR } else { sill(z) });
    let lin: Vec<Vec<Vec3>> = hold.iter().map(|z| { let c = cut(*z); arc(*z, c, PI - c, 20, -0.16) }).collect(); a.add(patch(&lin, 45.0, |p| -out(p)).pt(SAND.hue(0xCDBE9E)));
    a.add(brick(3.9, 0.10, BAY + 3.8, 0.0).at(vec3(0.0, FLOOR - 0.05, (BAY - 3.8) * 0.5)).pt(SLATE)); { let c = hull_a(-3.8, FLOOR - 0.1); let o: Vec<Vec2> = arc(-3.8, c, PI - c, 20, -0.10).iter().map(|p| p.truncate()).collect(); a.add(slab(&o, &[], 0.10, 0.0).at(vec3(0.0, 0.0, -3.80)).pt(SLATE.hue(0x6F8090))); } a.add(slab(&rrect(0.0, 0.0, 0.95, 2.1, 0.12, 2), &[], 0.06, 0.02).at(vec3(0.0, FLOOR + 1.06, -3.75)).pt(ORANGE));
    for z in [-2.0, 0.2, 2.4, 4.6, 6.8, 9.0f32] { let c = cut(z); let r0 = arc(z - 0.09, c, PI - c, 14, -0.17); let r1 = arc(z - 0.05, c, PI - c, 14, -0.27); let r2 = arc(z + 0.05, c, PI - c, 14, -0.27); let r3 = arc(z + 0.09, c, PI - c, 14, -0.17); a.add(patch(&[r0, r1, r2, r3], 40.0, |p| -out(p)).pt(ORANGE.hue(0xCB6428))); }
    a.add(brick(0.46, 0.09, 7.4, 0.03).at(vec3(1.50, FLOOR + 0.48, 1.0)).both().pt(TEAL)); a.add(brick(0.09, 0.46, 7.4, 0.03).at(vec3(1.74, FLOOR + 0.80, 1.0)).both().pt(TEAL)); for z in [-2.2, 0.0, 2.2, 4.2f32] { a.add(brick(0.40, 0.44, 0.08, 0.01).at(vec3(1.50, FLOOR + 0.22, z)).both().pt(STEEL_DK)); }
    a.add(brick(0.16, 0.05, 11.0, 0.015).at(vec3(0.62, 1.70, 3.0)).both().pt(pt(Mat::Emissive, 0xFFD9A0, 0.0).glow(60))); for x in [-0.8, 0.0, 0.8f32] { a.add(brick(0.10, 0.03, BAY + 3.5, 0.01).at(vec3(x, FLOOR + 0.005, 0.7)).pt(STEEL)); }
    // --- tail opening frame: rear hoop and sills
    let hoop = [arc(10.62, 0.0, PI, 20, 0.0), arc(10.68, 0.0, PI, 20, 0.07), arc(10.88, 0.0, PI, 20, 0.05), arc(10.88, 0.0, PI, 20, -0.20), arc(10.66, 0.0, PI, 20, -0.22)]; a.add(patch(&hoop, 40.0, |p| { let q = out(p); q.normalize_or_zero() * 0.2 + Vec3::Z }).pt(SLATE));
    let sl: Vec<Vec<Vec3>> = (0..=7).map(|i| { let z = BAY - 0.1 + (10.86 - BAY + 0.1) * i as f32 / 7.0; let p = hull(z.min(10.8), hull_a(z.min(10.8), sill(z)), -0.08); let (w, h) = (0.13, 0.10); [(-w, -h), (w, -h), (w, h), (-w, h)].iter().map(|(x, y)| vec3(p.x + x, p.y + y, z)).collect() }).collect(); a.add(skin(&sl, 40.0).both().pt(SLATE));
    // --- ramp
    let (r0, r1) = (vec3(0.0, FLOOR - 0.06, BAY + 0.02), vec3(0.0, FLOOR - 0.78, 9.6)); let dir = (r1 - r0).normalize(); let nr = Vec3::X.cross(dir) * -1.0; let len = r0.distance(r1); let ang = (r0.y - r1.y).atan2(r1.z - r0.z); let place = |m: MeshData, t: f32, h: f32| m.rx(ang).at(r0 + dir * (len * t) + nr * h);
    a.add(place(block(3.10, 0.16, len, 0.04), 0.5, 0.0).pt(SLATE)); for x in [-1.5, 1.5f32] { a.add(place(brick(0.12, 0.26, len, 0.03).at(vec3(x, 0.0, 0.0)), 0.5, 0.03).pt(ORANGE)); }
    for i in 0..7 { a.add(place(brick(2.5, 0.05, 0.10, 0.018), 0.10 + 0.108 * i as f32, 0.095).pt(STEEL)); } for (t, w, p) in [(0.895, 0.36, CORAL_ST), (0.945, 0.12, CREAM), (0.978, 0.12, INK)] { a.add(place(brick(2.84, 0.05, w, 0.012), t, 0.075).pt(p)); }
    for x in [-1.0, 0.0, 1.0f32] { a.add(place(brick(0.14, 0.12, len * 0.9, 0.03).at(vec3(x, 0.0, 0.0)), 0.5, -0.12).pt(STEEL_DK)); } a.add(rod(0.13, 3.5, 0.02, 10).right().at(vec3(-1.75, FLOOR - 0.10, BAY + 0.02)).pt(STEEL_DK));
    let ram0 = r0 + dir * (len * 0.52) + vec3(1.42, 0.12, 0.0); let ram1 = vec3(1.62, 0.55, 8.7); let rm = ram0.lerp(ram1, 0.55); a.add(strut(ram1, rm, 0.075, 8).both().pt(STEEL_DK)); a.add(strut(rm, ram0, 0.045, 8).both().pt(STEEL_LT));
    // --- waist strake, hoops, belly keel, panel seams
    a.add(hull_panel((-10.2, 10.6), |_| (-0.010, 0.012), 0.085, 22, 1).both().pt(SLATE));
    for z in [-5.6, -3.5, 2.2, 4.5, 6.3, 7.9, 9.4f32] { a.add(hull_panel((z - 0.09, z + 0.09), |_| (0.03, PI - 0.03), 0.055, 1, 18).pt(ORANGE.hue(0xC95F22))); }
    for z in [-8.2, -5.6, -3.4, -0.9, 1.6, 4.1f32] { a.add(hull_panel((z - 0.05, z + 0.05), |_| (-0.03, -PI + 0.03), 0.03, 1, 16).pt(CREAM.hue(0xC9BB9C))); }
    for z in [(-9.4, -4.5), (0.0, 4.9)] { a.add(hull_panel(z, |_| (-FRAC_PI_2 - 0.13, -FRAC_PI_2 + 0.13), 0.07, 4, 2).pt(SLATE)); } // the four-stake mark on belly and flanks, wrapped onto the skin
    a.add(tessellate(mark(2.3, 0.1), 0.7).rx(-FRAC_PI_2).at(vec3(0.0, 0.0, -2.25)).warp(|p| { let s = station(p.z); let c = (p.x.abs() / s[1]).min(1.0).powf(1.5); vec3(p.x, s[4] - (s[4] - s[3]) * (1.0 - c * c).sqrt().powf(1.0 / 1.5) + if p.y < 0.0 { -0.03 } else { 0.08 }, p.z) }).pt(CORAL_ST));
    a.add(tessellate(mark(0.95, 0.1), 0.6).ry(-FRAC_PI_2).at(vec3(0.0, 0.62, -4.55)).warp(|p| { let q = hull(p.z, hull_a(p.z, p.y), if p.x > 0.0 { 0.03 } else { -0.08 }); vec3(q.x, p.y, p.z) }).both().pt(CREAM));
    a.add(hull_panel((-7.9, -6.5), |z| (hull_a(z, -0.12), hull_a(z, 0.50)), 0.035, 2, 2).both().pt(ORANGE.hue(0xCF6526))); a.add(hull_panel((6.65, 7.55), |z| (hull_a(z, 0.15), hull_a(z, 1.0)), 0.035, 1, 3).both().pt(ORANGE.hue(0xCF6526)));
    a.add(hull_panel((-6.7, -4.5), |_| (-FRAC_PI_2 + 0.28, -FRAC_PI_2 + 0.75), 0.03, 2, 3).both().pt(CREAM.hue(0xD8C9A8)));
    // --- sliding side doors with window, rails and step
    let dz = (-3.15, -1.15); a.add(hull_panel(dz, |z| (hull_a(z, -1.50), hull_a(z, 1.0)), 0.075, 2, 8).both().pt(CREAM)); a.add(hull_panel((-2.75, -1.55), |z| (hull_a(z, 0.05), hull_a(z, 0.75)), 0.11, 1, 3).both().pt(SLATE)); a.add(hull_panel((-2.66, -1.64), |z| (hull_a(z, 0.12), hull_a(z, 0.68)), 0.13, 1, 3).both().pt(GLASS));
    for y in [-1.56, 1.08f32] { a.add(hull_panel((-3.3, 1.0), |z| (hull_a(z, y - 0.05), hull_a(z, y + 0.05)), 0.10, 3, 1).both().pt(STEEL_DK)); } a.add(on_hull(brick(0.10, 0.10, 0.55, 0.03), -1.38, hull_a(-1.38, -0.55), 0.12).both().pt(CORAL_ST)); a.add(brick(0.5, 0.08, 1.7, 0.025).at(vec3(2.12, -1.86, -2.15)).both().pt(STEEL_DK));
    // --- portholes
    for i in 0..5 { let z = 0.45 + 1.15 * i as f32; let q = hull_a(z, 0.45); a.add(on_hull(turn(&[(0.34, -0.06), (0.34, 0.04), (0.31, 0.075), (0.25, 0.075), (0.24, 0.02)], 0.0, 14), z, q, 0.0).both().pt(CREAM)); a.add(on_hull(turn(&[(0.25, 0.02), (0.14, 0.045), (0.0, 0.055)], 0.0, 14), z, q, 0.0).both().pt(GLASS)); }
    bow(&mut a); wings(&mut a); undercarriage(&mut a); tail(&mut a);
    (finish(a, 3.0, 1.5, false), vec![])
}

/// Wheelhouse with a forward-leaning windscreen, rope fender, lamps, mast.
fn bow(a: &mut Asm) {
    let house = |y: f32, grow: f32| -> Vec<Vec3> { let f = 8.35 + 0.36 * (y - 0.9) + grow; let w = 1.50 + grow - 0.05 * (y - 0.9); [(-0.78, f), (0.78, f), (w, f - 0.85), (w, 4.3 - grow), (-w, 4.3 - grow), (-w, f - 0.85)].iter().map(|(x, q)| g(*x, y, *q)).collect() };
    a.add(skin(&[house(0.55, 0.0), house(2.50, 0.0)], 30.0).pt(CREAM)); a.add(skin(&[house(0.6, 0.06), house(1.12, 0.06), house(1.18, 0.0)], 30.0).pt(ORANGE));
    // visor roof
    a.add(skin(&[house(2.44, 0.16), house(2.50, 0.24), house(2.60, 0.24), house(2.66, 0.18)], 30.0).pt(SLATE)); a.add(skin(&[house(2.64, 0.02), house(2.74, -0.04), house(2.80, -0.22)], 30.0).pt(CREAM));
    // windows: one per facet, three along each side
    let (lo, hi) = (house(1.27, 0.0), house(2.36, 0.0)); let quad = |i: usize, j: usize, u0: f32, u1: f32| [lo[i].lerp(lo[j], u0), lo[i].lerp(lo[j], u1), hi[i].lerp(hi[j], u1), hi[i].lerp(hi[j], u0)];
    let mut win = |q: [Vec3; 4], n: Vec3| { let c = (q[0] + q[1] + q[2] + q[3]) * 0.25; let k = |s: f32| q.map(|p| c + (p - c) * s); a.add(pane(k(1.0), 0.035, 0.12, n).pt(SLATE)); a.add(pane(q.map(|p| { let d = p - c; p - d.normalize() * 0.11 }), 0.055, 0.09, n).pt(GLASS)); };
    win(quad(0, 1, 0.04, 0.485), -Vec3::Z); win(quad(0, 1, 0.515, 0.96), -Vec3::Z); win(quad(1, 2, 0.08, 0.92), vec3(1.0, 0.0, -1.0)); win(quad(5, 0, 0.08, 0.92), vec3(-1.0, 0.0, -1.0));
    for (u0, u1) in [(0.04, 0.33), (0.37, 0.66)] { win(quad(2, 3, u0, u1), Vec3::X); win(quad(4, 5, 1.0 - u1, 1.0 - u0), -Vec3::X); }
    // rope fender round the bow with lashings
    let mut p: Vec<Vec3> = [-7.4, -8.4, -9.3, -9.9, -10.35, -10.62].iter().map(|z| hull(*z, -0.02, 0.17)).collect(); let r: Vec<Vec3> = p.iter().rev().map(|q| vec3(-q.x, q.y, q.z)).collect(); p.push(vec3(0.42, -0.80, -10.98)); p.push(vec3(-0.42, -0.80, -10.98)); p.extend(r);
    let sp = spline(&p, 2); a.add(tube(&sp, &[0.235], 9).pt(RUBBER)); let n = sp.len(); for i in [1usize, 4, 7, 10] { for k in [i, n - 1 - i] { let d = (sp[(k + 1).min(n - 1)] - sp[k - 1]).normalize_or(Vec3::X); a.add(turn(&[(0.21, -0.11), (0.265, -0.08), (0.265, 0.08), (0.21, 0.11)], 0.0, 10).rot(Quat::from_rotation_arc(Vec3::Y, d)).at(sp[k]).pt(WEB)); } }
    // bow lamps, towing bitts on the foredeck, chin hatch
    let l = |m: MeshData| on_hull(m, -10.12, -0.62, 0.0).both(); a.add(l(turn(&[(0.30, -0.14), (0.30, 0.10), (0.27, 0.14), (0.22, 0.14), (0.21, 0.05)], 0.0, 14)).pt(SLATE)); a.add(l(turn(&[(0.22, 0.05), (0.12, 0.10), (0.0, 0.115)], 0.0, 14)).pt(pt(Mat::Emissive, 0xFFE2B0, 0.0).glow(70)));
    for (z0, z1, p) in [(-9.25, -8.80, CREAM), (-8.74, -8.59, INK)] { a.add(hull_panel((z0, z1), |_| (0.03, PI - 0.03), 0.03, 1, 18).pt(p)); }
    // mooring bitts, flood lamps under the visor
    for x in [0.52f32, 0.95] { a.add(turn(&[(0.10, 0.0), (0.10, 0.22), (0.15, 0.25), (0.15, 0.31), (0.0, 0.33)], 0.0, 9).at(vec3(x, crown(x, -9.72) - 0.05, -9.72)).both().pt(STEEL_DK)); } a.add(brick(0.62, 0.07, 0.10, 0.02).at(vec3(0.735, crown(0.735, -9.72) + 0.12, -9.72)).both().pt(STEEL_DK));
    for x in [0.30f32, 0.62] { a.add(brick(0.24, 0.17, 0.16, 0.03).at(vec3(x, 2.85, -8.95)).both().pt(SLATE)); a.add(brick(0.18, 0.11, 0.05, 0.015).at(vec3(x, 2.85, -9.035)).both().pt(pt(Mat::Emissive, 0xFFE2B0, 0.0).glow(50))); }
    // roof kit: caged beacon, twin horns, mast with bar scanner
    a.add(turn(&[(0.0, 0.0), (0.22, 0.0), (0.22, 0.07), (0.15, 0.10), (0.0, 0.10)], 0.0, 10).at(vec3(0.0, 2.78, -7.6)).pt(SLATE)); a.add(turn(&[(0.0, 0.0), (0.14, 0.0), (0.13, 0.18), (0.07, 0.26), (0.0, 0.27)], 0.0, 9).at(vec3(0.0, 2.87, -7.6)).pt(SEAM_LT));
    for x in [0.62, 0.86f32] { a.add(turn(&[(0.0, 0.0), (0.05, 0.0), (0.055, 0.45), (0.13, 0.62), (0.10, 0.62), (0.0, 0.5)], 0.0, 10).fwd().at(vec3(x, 2.92, -7.2)).pt(BRASS)); a.add(brick(0.07, 0.14, 0.07, 0.01).at(vec3(x, 2.83, -7.35)).pt(SLATE)); }
    a.add(strut(vec3(-0.75, 2.75, -6.4), vec3(-0.75, 3.55, -6.2), 0.055, 8).pt(CREAM)); a.add(strut(vec3(-0.75, 2.75, -5.8), vec3(-0.75, 3.4, -6.2), 0.035, 6).pt(CREAM)); a.add(brick(1.3, 0.13, 0.20, 0.04).ry(0.5).at(vec3(-0.75, 3.62, -6.2)).pt(CORAL_ST));
}

fn wings(a: &mut Asm) {
    // centre saddle and cargo spine
    let sad = |z: f32, w: f32, t: f32| ring(vec3(0.0, 1.55, z), vec3(w, 0.0, 0.0), vec3(0.0, t - 1.55, 0.0), 4.0, 20); a.add(skin(&[sad(-4.6, 1.15, 2.20), sad(-3.9, 1.30, 2.52), sad(-2.7, 1.42, 2.74), sad(0.7, 1.42, 2.74), sad(2.0, 1.15, 2.52), sad(3.0, 0.75, 2.34), sad(5.6, 0.65, 2.34), sad(8.6, 0.55, 2.34)], 40.0).warp(|p| vec3(p.x, p.y.max(crown(p.x, p.z) - 0.07), p.z)).pt(SLATE));
    // main plane: orange outer panels, slate centre
    let f = |x: f32| { let t = (x.abs() / 8.0).min(1.0); let c = lerp(3.1, 2.35, t); foil(vec3(x, 2.36 - 0.05 * t, -1.0 - c * 0.46), vec3(0.0, 0.0, c), vec3(0.0, lerp(0.72, 0.56, t), 0.0)) };
    a.add(skin(&[f(-1.2), f(-1.8), f(-5.2)], 40.0).both().pt(CREAM)); a.add(skin(&[f(5.2), f(8.0)], 40.0).both().pt(ORANGE)); for (x, w, p) in [(5.35, 0.45, CORAL_ST), (5.70, 0.15, INK)] { let r = |x: f32| { let c = f(x)[3].lerp(f(x)[8], 0.5); f(x).iter().map(|q| c + (*q - c) * vec3(1.0, 1.06, 1.015)).collect::<Vec<_>>() }; a.add(skin(&[r(x - w * 0.5), r(x + w * 0.5)], 40.0).both().pt(p)); }
    // flap line, rib seams, hinge fairings
    for (x0, x1) in [(1.9, 4.9), (6.0, 7.6)] { let q = |x: f32, k: f32| f(x)[4].lerp(f(x)[5], k) + Vec3::Y * 0.004; a.add(pane([q(x0, 0.06), q(x1, 0.06), q(x1, 0.92), q(x0, 0.92)], 0.03, 0.05, Vec3::Y).both().pt(SLATE)); let u = |x: f32, k: f32| f(x)[7].lerp(f(x)[6], k); a.add(pane([u(x0, 0.06), u(x1, 0.06), u(x1, 0.92), u(x0, 0.92)], 0.03, 0.05, -Vec3::Y).both().pt(SLATE)); }
    for x in [2.6, 4.2, 6.8f32] { a.add(plate(&rnd(&[(-1.35, 2.20, 0.1), (0.1, 1.90, 0.25), (0.75, 2.02, 0.1), (0.75, 2.3, 0.0), (-1.35, 2.34, 0.05)], 2), &[], 0.16, 0.05).at(vec3(x, 0.0, -0.2)).both().pt(SLATE)); }
    // lift struts from the sponsons
    let sf = |p: Vec3, c: f32| foil(p - vec3(0.0, 0.0, c * 0.5), vec3(0.0, 0.0, c), vec3(-0.10, 0.10, 0.0)); a.add(skin(&[sf(vec3(2.35, -1.05, 0.35), 0.52), sf(vec3(5.0, 2.12, -0.75), 0.42)], 40.0).both().pt(CREAM)); a.add(brick(0.30, 0.18, 0.7, 0.05).at(vec3(4.95, 2.06, -0.75)).both().pt(SLATE));
    let mut nacelles = Asm::default();
    {
        let a = &mut nacelles;
        let hub = COURIER_HUBS[1]; let ov = |p: Vec3| vec3(p.x, p.y, p.z * 1.22); let n = |m: MeshData| m.warp(ov).at(vec3(hub.x, 0.0, hub.z)).both();
        a.add(n(turn(&[(0.0, 0.66), (0.52, 0.66), (0.58, 0.34), (0.68, 0.34), (0.76, 0.80)], 0.0, 16)).pt(STEEL_DK)); a.add(n(turn(&[(0.70, 0.76), (0.78, 0.76), (0.98, 1.50), (1.02, 2.95)], 0.05, 18)).pt(CREAM));
        a.add(n(turn(&[(0.98, 2.90), (1.06, 2.93), (1.06, 3.13), (0.96, 3.17)], 0.0, 18)).pt(SLATE)); a.add(n(turn(&[(1.0, 3.12), (0.97, 3.50), (0.86, 3.86), (0.66, 4.12), (0.40, 4.22), (0.30, 4.22)], 0.0, 18)).pt(ORANGE)); a.add(turn(&[(0.42, 4.12), (0.42, 4.32), (0.24, 4.38), (0.24, 4.62)], 0.0, 12).at(vec3(hub.x, 0.0, hub.z)).both().pt(STEEL_DK));
        // intake scoop, side louvres, pivot drum, exhaust ring
        let scoop = rnd(&[(1.02, 1.72, 0.0), (1.50, 1.98, 0.10), (1.52, 2.80, 0.12), (1.05, 2.90, 0.0)], 3); a.add(plate(&scoop, &[], 0.95, 0.08).at(vec3(hub.x, 0.0, hub.z)).both().pt(ORANGE)); a.add(slab(&rrect(0.0, 0.0, 0.68, 0.56, 0.12, 3), &[], 0.06, 0.01).at(vec3(hub.x, 2.39, hub.z - 1.51)).both().pt(VOID)); for i in 0..3 { a.add(brick(0.70, 0.045, 0.06, 0.012).rx(0.5).at(vec3(hub.x, 2.22 + 0.17 * i as f32, hub.z - 1.545)).both().pt(STEEL)); }
        a.add(turn(&[(0.62, 0.0), (0.62, 0.30), (0.50, 0.38), (0.0, 0.38)], 0.0, 16).right().at(vec3(hub.x + 0.84, 2.30, hub.z)).both().pt(SLATE)); a.add(turn(&[(0.31, 0.0), (0.29, 0.10), (0.0, 0.12)], 0.0, 12).right().at(vec3(hub.x + 1.18, 2.30, hub.z)).both().pt(CORAL_ST)); a.add(turn(&[(0.40, 0.0), (0.60, 0.0), (0.66, 0.06), (0.66, 0.42)], 0.0, 16).right().at(vec3(hub.x - 1.18, 2.30, hub.z)).both().pt(SLATE));
        for i in 0..3 { a.add(brick(0.10, 0.07, 0.72, 0.02).at(vec3(hub.x + 0.965, 1.30 + 0.15 * i as f32, hub.z)).both().pt(SLATE)); } for i in 0..6 { let an = i as f32 / 6.0 * TAU; a.add(rivet(0.05).right().at(vec3(hub.x + 1.22, 2.30 + an.sin() * 0.41, hub.z + an.cos() * 0.41)).both().pt(STEEL_LT)); }
        // navigation lamps: red to port, green to starboard
        for (s, c) in [(-1.0, 0xFF4A3Cu32), (1.0, 0x4BE08A)] { a.add(brick(0.10, 0.18, 0.34, 0.04).at(vec3(s * (hub.x + 1.03), 3.32, hub.z)).pt(STEEL_DK)); a.add(brick(0.12, 0.12, 0.24, 0.05).at(vec3(s * (hub.x + 1.09), 3.32, hub.z)).pt(pt(Mat::Emissive, c, 0.0).glow(110))); }
    }
    a.add(nacelles.0.transform(nacelle_mount()));
}

fn wheel(r: f32, w: f32) -> (MeshData, MeshData) { let h = w * 0.5; (turn(&[(r * 0.5, -h), (r * 0.90, -h), (r, -h * 0.6), (r, h * 0.6), (r * 0.90, h), (r * 0.5, h)], 0.0, 14).right(), turn(&[(0.0, -h * 1.02), (r * 0.30, -h * 1.02), (r * 0.34, -h * 0.80), (r * 0.56, -h * 1.10), (r * 0.60, -h * 0.9), (r * 0.60, h * 0.9), (r * 0.56, h * 1.10), (r * 0.34, h * 0.80), (r * 0.30, h * 1.02), (0.0, h * 1.02)], 0.0, 9).right()) }
fn undercarriage(a: &mut Asm) {
    let shell = |m: MeshData| m.warp(|p| vec3(p.x.max(1.90), p.y, p.z)).both(); // stays inside the hull wall, clear of the hold
    let sp = |z: f32, w: f32, h: f32, y: f32| ring(vec3(2.05, y, z), vec3(w, 0.0, 0.0), vec3(0.0, h, 0.0), 3.4, 16);
    a.add(skin(&[sp(-0.95, 0.30, 0.22, -1.40), sp(-0.65, 0.62, 0.42, -1.44), sp(0.2, 0.92, 0.60, -1.50), sp(3.4, 0.92, 0.60, -1.50), sp(4.5, 0.66, 0.42, -1.40), sp(5.0, 0.36, 0.24, -1.34)], 45.0).pipe_map(shell).pt(ORANGE));
    let bd = |z: f32| ring(vec3(2.05, -1.50, z), vec3(0.95, 0.0, 0.0), vec3(0.0, 0.63, 0.0), 3.4, 16); for (z, w, p) in [(3.05, 0.45, CREAM), (2.70, 0.15, INK), (3.42, 0.15, INK)] { a.add(skin(&[bd(z - w * 0.5), bd(z + w * 0.5)], 45.0).pipe_map(shell).pt(p)); }
    // main wheels: two per side in dark wells
    a.add(brick(0.78, 0.10, 2.15, 0.03).at(vec3(2.32, -2.08, 1.45)).both().pt(VOID)); for z in [0.92, 1.98f32] { let (t, h) = wheel(0.50, 0.40); let c = vec3(2.36, -2.38, z); a.add(t.at(c).both().pt(RUBBER)); a.add(h.at(c).both().pt(MUSTARD)); a.add(bar(vec3(2.06, -1.95, z), vec3(2.06, -2.40, z), 0.12, 0.16, 0.02).both().pt(STEEL)); }
    a.add(strut(vec3(2.06, -2.38, 0.92), vec3(2.06, -2.38, 1.98), 0.07, 8).both().pt(STEEL_LT));
    // nose leg
    a.add(brick(0.9, 0.08, 1.5, 0.03).at(vec3(0.0, -2.24, -7.6)).pt(VOID)); a.add(strut(vec3(0.0, -2.1, -7.5), vec3(0.0, -2.48, -7.75), 0.11, 10).pt(STEEL_LT)); a.add(strut(vec3(-0.45, -2.48, -7.75), vec3(0.45, -2.48, -7.75), 0.06, 8).pt(STEEL)); let (t, h) = wheel(0.40, 0.28); let c = vec3(0.34, -2.48, -7.75); a.add(t.at(c).both().pt(RUBBER)); a.add(h.at(c).both().pt(MUSTARD));
    for x in [-0.56, 0.56f32] { a.add(brick(0.06, 0.42, 1.4, 0.02).rz(x * 0.5).at(vec3(x, -2.36, -7.55)).pt(CREAM)); }
}

/// Box-kite tail: two stacked planes tied by end plates and a central fin.
fn tail(a: &mut Asm) {
    let (y0, y1, x1) = (2.75, 4.45, 3.35);
    a.add(plate(&rnd(&[(-10.95, 2.0, 0.0), (-7.4, 2.0, 0.0), (-8.5, 3.1, 0.4), (-9.0, 4.40, 0.1), (-10.95, 4.40, 0.1)], 3), &[], 0.34, 0.10).pt(ORANGE));
    let pl = |x: f32, y: f32, z: f32, c: f32| foil(vec3(x, y, z), vec3(0.0, 0.0, c), vec3(0.0, 0.30, 0.0)); a.add(skin(&[pl(-x1, y0, 9.0, 1.75), pl(0.0, y0, 8.6, 2.2), pl(x1, y0, 9.0, 1.75)], 40.0).pt(CREAM)); a.add(skin(&[pl(-x1, y1, 9.3, 1.65), pl(0.0, y1, 8.95, 2.05), pl(x1, y1, 9.3, 1.65)], 40.0).pt(ORANGE));
    // end plates carry the ranging band
    let ep = |y0: f32, y1: f32, e: f32| { let q = |y: f32| { let t = (y - 2.2) / 2.75; (-(8.72 + 0.55 * t) + e, -(10.95 + 0.10 * t) - e) }; pts(&[(q(y0).1, y0), (q(y0).0, y0), (q(y1).0, y1), (q(y1).1, y1)]) };
    a.add(plate(&rnd(&[(-10.95, 2.20, 0.25), (-8.75, 2.20, 0.35), (-9.30, 4.95, 0.35), (-11.05, 4.95, 0.12)], 3), &[], 0.20, 0.06).at(vec3(x1, 0.0, 0.0)).both().pt(CREAM)); for (b0, b1, p) in [(3.05, 3.80, CORAL_ST), (3.80, 4.05, INK)] { a.add(plate(&ep(b0, b1, 0.015), &[], 0.24, 0.02).at(vec3(x1, 0.0, 0.0)).both().pt(p)); }
    // moving surfaces, brace wires, tail lamp
    for y in [y0, y1] { a.add(brick(2.75, 0.10, 0.42, 0.03).at(vec3(1.72, y + 0.005, 10.72)).both().pt(SLATE)); } a.add(strut(vec3(0.2, y0 + 0.1, 9.9), vec3(x1 - 0.1, y1 - 0.12, 9.9), 0.035, 6).both().pt(STEEL)); a.add(strut(vec3(1.35, 1.75, 9.6), vec3(2.3, y0 - 0.08, 9.6), 0.06, 8).both().pt(STEEL));
    a.add(turn(&[(0.0, 0.0), (0.12, 0.0), (0.10, 0.12), (0.0, 0.16)], 0.0, 8).at(vec3(0.0, 4.62, 9.9)).pt(CORAL.glow(110)));
}

fn courier_rotor() -> Built {
    let mut a = Asm::default(); let (rh, rt) = (0.55f32, 5.0f32);
    let sec = |r: f32| { let t = (r - rh) / (rt - rh); let c = if t < 0.12 { lerp(0.30, 1.0, t / 0.12) } else { lerp(1.0, 0.56, (t - 0.12) / 0.88) }; let w = lerp(0.52, 0.10, t.powf(0.6)); let d = vec3(0.0, -w.sin(), w.cos()); let u = vec3(0.0, w.cos(), w.sin()); let f = foil(vec3(r, 0.05 + 0.10 * t * t, 0.0) - d * c * 0.35, d * c, u * lerp(0.17, 0.07, t)); match lv() { 0 => f, 1 => [0, 2, 4, 5, 7, 9].iter().map(|k| f[*k]).collect(), _ => [0, 2, 5, 9].iter().map(|k| f[*k]).collect() } };
    let mut b = Asm::default(); let span = |r0: f32, r1: f32, n: usize| -> Vec<Vec<Vec3>> { (0..=n).map(|i| sec(lerp(r0, r1, i as f32 / n as f32))).collect() };
    let st = [vec![rh, rh + 0.28, rh + 0.55, 1.9, 2.9, 3.75], vec![rh, rh + 0.55, 1.9, 3.75], vec![rh, rh + 0.55, 3.75]][lv()].clone(); b.add(skin(&st.iter().map(|r| sec(*r)).collect::<Vec<_>>(), 40.0).pt(SLATE.hue(0x46566A))); b.add(skin(&span(3.75, 4.5, 1), 40.0).pt(CORAL_ST)); b.add(skin(&span(4.5, 4.75, 1), 40.0).pt(CREAM)); b.add(skin(&span(4.75, rt, 1), 40.0).pt(CORAL_ST));
    b.add(rod(0.13, 0.62, 0.0, 9).right().at(vec3(0.18, 0.05, 0.0)).pt(STEEL_LT)); b.add(block(0.26, 0.24, 0.34, 0.04).at(vec3(0.74, 0.05, 0.02)).pt(STEEL_DK)); b.add(strut(vec3(0.42, -0.13, 0.26), vec3(0.70, 0.02, 0.22), 0.035, 6).pt(STEEL));
    for i in 0..3 { a.add(b.0.clone().ry(i as f32 / 3.0 * TAU)); }
    a.add(turn(&[(0.0, -0.18), (0.36, -0.18), (0.40, -0.06), (0.40, 0.16), (0.30, 0.30)], 0.0, 14).pt(STEEL_DK)); a.add(turn(&[(0.0, 0.26), (0.33, 0.26), (0.29, 0.44), (0.17, 0.60), (0.0, 0.66)], 0.0, 12).pt(ORANGE)); a.add(turn(&[(0.0, -0.26), (0.48, -0.26), (0.48, -0.17), (0.0, -0.17)], 0.0, 12).pt(STEEL));
    (finish(a, 1.6, 0.7, false), vec![])
}
