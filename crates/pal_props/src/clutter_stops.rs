//! Roadside stops, road works and checkpoints: a food truck one can walk into, with six signs, a road roller, a guard hut, a raised boom and surveyors' tools.
//! The truck's long side with the hatch looks along -Z, its cab points along +X; the back door at -X stands open, so nobody is ever shut in.
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::PI;

const LINING: S = s(Mat::MetalBare, 0xC9CFCE);
const TYRE: S = s(Mat::Rubber, 0x2A2D38);
const WELL: S = s(Mat::Rubber, 0x1E222C);
const CLOTH: S = s(Mat::Fabric, 0xF3EEE2);
const WOOD: S = s(Mat::WoodPainted, 0xE6D3AE);
/// Height of the truck's floor, of its counter and of its roof.
const FLOOR: f32 = 0.56; const COUNTER: f32 = 1.42; const ROOF: f32 = 2.78;
/// Ends of the box (x), and of the hatch in its long side.
const BOX: (f32, f32) = (-2.5, 1.55); const HATCH: (f32, f32) = (-1.95, 0.95);

fn flipped(mut m: MeshData) -> MeshData { for c in m.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } m }
fn wheel(k: &mut K, x: f32, z: f32, r: f32, w: f32) {
    let o = z.signum(); k.rod(vec3(x, r, z - o * w * 0.5), vec3(x, r, z + o * w * 0.5), r, 18, TYRE); k.rod(vec3(x, r, z + o * w * 0.5), vec3(x, r, z + o * (w * 0.5 + 0.012)), r * 0.62, 14, CREAM);
    if k.lod < 2 { k.rod(vec3(x, r, z + o * w * 0.5), vec3(x, r, z + o * (w * 0.5 + 0.035)), r * 0.2, 12, CHROME) }
    if k.hi() { if r < 0.5 { for i in 0..4 { let a = i as f32 / 4.0 * PI * 2.0; k.bolt(vec3(x + a.cos() * r * 0.38, r + a.sin() * r * 0.38, z + o * (w * 0.5 + 0.012)), Vec3::Z * o, 0.018, STEEL) } } }
}
/// A wall panel between two corners, with a thin lining on its inner side.
fn panel(k: &mut K, lo: Vec3, hi: Vec3, inner: Vec3, p: S) {
    let (c, d) = ((lo + hi) * 0.5, hi - lo); k.b(c, d, 0.0, p); if k.lod < 2 { let t = d * (Vec3::ONE - inner.abs()) - (Vec3::ONE - inner.abs()) * 0.01 + inner.abs() * 0.012; k.b(c + inner * (d.dot(inner.abs()) * 0.5 + 0.006), t, 0.0, LINING) }
    k.sb(c, d);
}
fn food_truck(k: &mut K) {
    let (x0, x1) = BOX; let (h0, h1) = HATCH; let mid = (x0 + x1) * 0.5; let len = x1 - x0; let (zf, zb) = (-1.08f32, 1.08f32); let t = 0.06; let sill = COUNTER - 0.05; let lintel = 2.42;
    // box: floor, long back wall, front wall round the hatch, wall towards the cab, back wall round the open door
    k.b(vec3(mid, FLOOR - 0.06, 0.0), vec3(len, 0.12, zb - zf), 0.01, s(Mat::MetalBare, 0x8E979B)); k.sb(vec3(mid, FLOOR - 0.1, 0.0), vec3(len, 0.2, zb - zf));
    panel(k, vec3(x0, FLOOR, zb - t), vec3(x1, ROOF, zb), -Vec3::Z, PAINT); panel(k, vec3(x0, FLOOR, zf), vec3(x1, sill, zf + t), Vec3::Z, PAINT); panel(k, vec3(x0, lintel, zf), vec3(x1, ROOF, zf + t), Vec3::Z, PAINT);
    panel(k, vec3(x0, sill, zf), vec3(h0, lintel, zf + t), Vec3::Z, PAINT); panel(k, vec3(h1, sill, zf), vec3(x1, lintel, zf + t), Vec3::Z, PAINT); panel(k, vec3(x1 - t, FLOOR, zf + t), vec3(x1, ROOF, zb - t), -Vec3::X, PAINT);
    for z in [(zf + t, -0.56), (0.56, zb - t)] { panel(k, vec3(x0, FLOOR, z.0), vec3(x0 + t, ROOF, z.1), Vec3::X, PAINT) } panel(k, vec3(x0, 2.62, -0.56), vec3(x0 + t, ROOF, 0.56), Vec3::X, PAINT);
    k.rb(vec3(mid, ROOF + 0.05, 0.0), vec3(len + 0.1, 0.13, zb - zf + 0.1), 0.05, 2, CREAM); k.sb(vec3(mid, ROOF + 0.05, 0.0), vec3(len + 0.1, 0.13, zb - zf + 0.1));
    // two steps to the back door, and the door itself folded back against the side
    for (i, y) in [(0.0, 0.2), (1.0, 0.39f32)] { let x = x0 - 0.46 + i * 0.26; k.b(vec3(x, y - 0.02, 0.0), vec3(0.27, 0.04, 0.96), 0.006, GALV); k.sb(vec3(x + 0.02, y * 0.5, 0.0), vec3(0.31, y, 0.96)) } for z in [-0.44f32, 0.44] { k.beam(vec3(x0 - 0.58, 0.05, z), vec3(x0, FLOOR - 0.06, z), 0.03, 0.06, 0.0, DARK) }
    k.b(vec3(x0 - 0.03, 1.6, 1.0), vec3(0.045, 1.96, 0.16), 0.01, PAINT); k.b(vec3(x0 - 0.05, 1.55, 0.6), vec3(0.03, 0.4, 0.03), 0.006, CHROME);
    // counter on brackets, and the hatch held up by two struts, with a scalloped cloth along its edge
    let cx = (h0 + h1) * 0.5; let w = h1 - h0; k.b(vec3(cx, COUNTER, zf - 0.14), vec3(w + 0.16, 0.05, 0.5), 0.014, WOOD); k.sb(vec3(cx, COUNTER, zf - 0.14), vec3(w + 0.16, 0.05, 0.5)); for x in [h0 + 0.2, cx, h1 - 0.2] { k.beam(vec3(x, COUNTER - 0.36, zf), vec3(x, COUNTER - 0.03, zf - 0.32), 0.03, 0.03, 0.0, DARK) }
    let dir = vec3(0.0, 0.2, -0.98).normalize(); let hinge = vec3(cx, lintel + 0.02, zf - 0.02); let q = Quat::from_rotation_arc(-Vec3::Z, dir); k.br(hinge + dir * 0.52, vec3(w, 0.05, 1.04), 0.012, q, PAINT); k.br(hinge + dir * 0.52 - Vec3::Y * 0.033, vec3(w - 0.08, 0.012, 0.96), 0.0, q, LINING); k.sbr(hinge + dir * 0.52, vec3(w, 0.06, 1.04), q);
    for x in [h0 + 0.06, h1 - 0.06] { k.rod(vec3(x, 1.86, zf - 0.02), vec3(x, hinge.y + dir.y * 0.8 - 0.05, hinge.z + dir.z * 0.8), 0.014, 7, CHROME) }
    let edge = hinge + dir * 1.03; let n = 14; if k.lod < 2 { for i in 0..n { let a = h0 + w * i as f32 / n as f32; let b = a + w / n as f32; let c = if i % 2 == 0 { CLOTH.tint() } else { CLOTH }; let m = grid(&lin(a, b, if k.hi() { 3 } else { 2 }), &[0.0, 1.0], 180.0, |x, v| vec3(x, edge.y + 0.01 - v * (0.13 + 0.07 * ((x - a) / (b - a) * PI).sin()), edge.z - 0.012 * v)); k.put(two_sided(m), c) } }
    else { k.b(edge - Vec3::Y * 0.08, vec3(w, 0.17, 0.02), 0.0, CLOTH.tint()) }
    // the kitchen: worktop along the back, hotplate, two pots, hood, shelf with jars, a board with today's three dishes
    k.b(vec3(-0.75, FLOOR + 0.44, 0.78), vec3(3.1, 0.88, 0.46), 0.0, LINING.k(0.92)); k.b(vec3(-0.75, FLOOR + 0.9, 0.76), vec3(3.16, 0.04, 0.52), 0.0, CHROME); k.sb(vec3(-0.75, FLOOR + 0.46, 0.77), vec3(3.14, 0.92, 0.5));
    if k.lod < 2 {
        let top = FLOOR + 0.92; k.b(vec3(-0.35, top + 0.02, 0.76), vec3(0.95, 0.04, 0.4), 0.0, BLACK); for x in [-0.58f32, -0.12] { k.c(vec3(x, top + 0.04, 0.76), 0.13, 0.14, 0.2, 11, 0.0, if x < -0.3 { CORAL } else { GALV }); k.c(vec3(x, top + 0.24, 0.76), 0.145, 0.02, 0.05, 11, 0.0, GALV); k.ball(vec3(x, top + 0.305, 0.76), 0.022, 8, BLACK) }
        k.cone(vec3(-0.35, 2.12, 0.66), vec3(-0.35, 2.5, 0.78), 0.35, 0.14, 4, GALV); k.rod(vec3(-0.35, 2.45, 0.8), vec3(-0.35, ROOF + 0.44, 0.8), 0.09, 12, GALV); k.c(vec3(-0.35, ROOF + 0.44, 0.8), 0.15, 0.03, 0.09, 12, 0.004, DARK);
        k.b(vec3(-1.6, 1.98, 0.9), vec3(1.1, 0.03, 0.24), 0.0, WOOD); let jar = [0xC2503E, 0xE0A83A, 0x7D8F4E, 0xE9DDC3, 0x7C4A6B]; for i in 0..if k.hi() { 5 } else { 3 } { let x = -2.02 + i as f32 * 0.21; k.c(vec3(x, 1.995, 0.9), 0.07, 0.065, 0.17, 7, 0.0, s(Mat::Plastic, jar[i])); k.c(vec3(x, 2.165, 0.9), 0.055, 0.055, 0.03, 7, 0.0, CREAM) }
        k.b(vec3(0.75, 1.98, 0.99), vec3(1.0, 0.7, 0.03), 0.0, s(Mat::WoodPainted, 0x26345A)); if k.hi() { for (i, (a, b)) in [(0.62, 0.16), (0.5, 0.16), (0.7, 0.16)].into_iter().enumerate() { let y = 2.14 - i as f32 * 0.17; k.b(vec3(1.13 - a * 0.5, y, 0.97), vec3(a, 0.035, 0.006), 0.0, CREAM); k.b(vec3(0.3 + b * 0.5, y, 0.97), vec3(b, 0.035, 0.006), 0.0, AMBER) } }
        k.b(vec3(cx, ROOF - 0.035, -0.1), vec3(1.9, 0.03, 0.08), 0.0, LAMP);
        // on the counter: napkins, two bottles, a bell
        let y = COUNTER + 0.025; k.b(vec3(h1 - 0.35, y + 0.06, zf - 0.2), vec3(0.14, 0.12, 0.1), 0.0, CREAM); for (x, c) in [(h0 + 0.32, 0xC2503E), (h0 + 0.42, 0xE0A83A)] { let p = s(Mat::Plastic, c); k.c(vec3(x, y, zf - 0.22), 0.034, 0.03, 0.15, 8, 0.0, p); k.cone(vec3(x, y + 0.15, zf - 0.22), vec3(x, y + 0.21, zf - 0.22), 0.026, 0.006, 8, p) } k.dome(vec3(cx + 0.1, y, zf - 0.24), 0.05, 0.05, 12, CHROME)
    }
    // lower band, lettering, seams and a row of bulbs under the hatch
    for z in [zf - 0.006, zb + 0.006] { k.b(vec3(mid, 0.72, z), vec3(len - 0.02, 0.24, 0.02), 0.0, CREAM) } k.text(vec3(cx, 0.92, zf - 0.016), "HOT & FRESH", 0.2, 0.008, INK); k.mark(vec3(-2.2, 1.95, zf - 0.012), 0.3, 0.008, CORAL);
    if k.hi() { for i in 0..9 { let x = lerp(h0 + 0.12, h1 - 0.12, i as f32 / 8.0); k.ball(vec3(x, lintel - 0.035, zf - 0.05), 0.026, 6, LAMP) } k.rod(vec3(h0 + 0.05, lintel - 0.004, zf - 0.05), vec3(h1 - 0.05, lintel - 0.004, zf - 0.05), 0.006, 5, BLACK); for x in [-1.5f32, 0.4] { k.b(vec3(x, 1.7, zb + 0.004), vec3(0.012, 2.0, 0.01), 0.0, PAINT.k(0.72)) } }
    // cab, with a short bonnet; its floor is no place to stand, so it is closed
    let g = GLASS_D; k.rb(vec3(2.06, 1.0, 0.0), vec3(1.1, 0.96, 2.06), 0.08, 2, PAINT); k.rb(vec3(2.86, 0.86, 0.0), vec3(0.72, 0.68, 1.9), 0.12, 2, PAINT); k.sb(vec3(2.06, 1.0, 0.0), vec3(1.1, 0.96, 2.06)); k.sb(vec3(2.86, 0.86, 0.0), vec3(0.72, 0.68, 1.9));
    let front = |y: f32| lerp(2.62, 2.28, ((y - 1.44) / 0.92).clamp(0.0, 1.0)); let ys = [1.44f32, 2.36]; for z in [-1.0f32, 1.0] { k.beam(vec3(front(ys[0]) - 0.03, ys[0], z * 0.97), vec3(front(ys[1]) - 0.03, ys[1], z * 0.97), 0.08, 0.08, 0.012, PAINT); k.b(vec3(1.6, 1.9, z * 0.97), vec3(0.1, 0.94, 0.08), 0.0, PAINT); let m = grid(&[0.0, 1.0], &ys, 180.0, |u, y| vec3(lerp(1.62, front(y) - 0.03, u), y, z * 0.965)); k.put(two_sided(m), g) }
    let m = grid(&[-0.95, 0.95], &ys, 180.0, |z, y| vec3(front(y) - 0.02, y, z)); k.put(two_sided(m), g); k.rb(vec3(1.95, 2.42, 0.0), vec3(0.86, 0.13, 2.04), 0.05, 2, CREAM); k.sb(vec3(1.95, 1.94, 0.0), vec3(0.84, 1.08, 2.0));
    for z in [-0.68f32, 0.68] { k.rod(vec3(3.2, 0.94, z), vec3(3.245, 0.94, z), 0.125, 14, CHROME); k.rod(vec3(3.245, 0.94, z), vec3(3.256, 0.94, z), 0.1, 14, LAMP) } if k.lod < 2 { for i in 0..5 { k.b(vec3(3.225, 0.76 + i as f32 * 0.075, 0.0), vec3(0.03, 0.03, 0.96), 0.0, DARK) } k.mir_z(|k| { k.b(vec3(2.5, 1.55, 1.12), vec3(0.05, 0.24, 0.16), 0.02, DARK); k.rod(vec3(2.5, 1.45, 1.0), vec3(2.5, 1.5, 1.12), 0.012, 6, DARK) }) }
    k.b(vec3(3.27, 0.52, 0.0), vec3(0.09, 0.15, 2.06), 0.03, CREAM); k.b(vec3(x0 - 0.04, 0.5, 0.86), vec3(0.08, 0.13, 0.4), 0.02, CREAM); k.b(vec3(x0 - 0.04, 0.5, -0.86), vec3(0.08, 0.13, 0.4), 0.02, CREAM); for z in [-0.98f32, 0.98] { k.b(vec3(x0 - 0.02, 0.86, z), vec3(0.04, 0.22, 0.09), 0.008, TAIL) }
    k.b(vec3(0.3, 0.4, 0.0), vec3(5.2, 0.12, 0.9), 0.0, WELL); for x in [-1.5f32, 2.62] { for z in [-0.96f32, 0.96] { k.rod(vec3(x, 0.44, z), vec3(x, 0.44, z + z.signum() * 0.125), 0.46, 14, WELL); wheel(k, x, z + z.signum() * 0.02, 0.38, 0.24) } }
    // gas bottles on the back wall's outside
    if k.lod < 2 { for z in [0.72f32, 0.98] { k.c(vec3(x0 - 0.17, 0.62, z), 0.115, 0.115, 0.5, 12, 0.0, CORAL); k.dome(vec3(x0 - 0.17, 1.12, z), 0.115, 0.06, 14, CORAL) } k.b(vec3(x0 - 0.17, 0.6, 0.85), vec3(0.3, 0.03, 0.56), 0.0, DARK) }
}
trait MirZ { fn mir_z(&mut self, f: impl Fn(&mut K)); }
impl MirZ for K { fn mir_z(&mut self, f: impl Fn(&mut K)) { f(self); self.at(Mat4::from_scale(vec3(1.0, 1.0, -1.0)), &f) } }

/// Name board for the edge of the truck's roof, 2.5 m wide, foot at the origin, read from -Z; `what` puts the dish on top of it.
fn sign(k: &mut K, name: &str, h: f32, what: impl Fn(&mut K)) {
    for x in [-0.9f32, 0.9] { k.b(vec3(x, 0.09, 0.02), vec3(0.05, 0.2, 0.05), 0.0, DARK) } k.board(vec3(0.0, 0.36, 0.0), 2.5, 0.42, 0.05, CREAM, Some(INK)); k.text(vec3(0.0, 0.36 - h * 0.5, -0.03), name, h, 0.012, INK); k.at(t(0.0, 0.6, 0.0), |k| what(k)); k.sb(vec3(0.0, 0.32, 0.0), vec3(2.5, 0.6, 0.08));
}
fn sign_cakes(k: &mut K) { sign(k, "GRIDDLE CAKES", 0.2, |k| { let c = s(Mat::Plastic, 0xD9964A); k.c(vec3(0.0, 0.0, 0.0), 0.52, 0.56, 0.05, 28, 0.012, CREAM); for i in 0..4 { let j = [0.0, 0.03, -0.02, 0.02][i]; k.lathe(vec3(j, 0.05 + i as f32 * 0.13, -j), &[(0.0, 0.0), (0.38, 0.0), (0.44, 0.06), (0.38, 0.12), (0.0, 0.125)], 26, if i % 2 == 0 { c } else { c.k(1.1) }) } let y = 0.575; k.lathe(vec3(0.0, y, 0.0), &[(0.0, 0.03), (0.2, 0.028), (0.27, 0.0)], 20, s(Mat::Plastic, 0x9A5427)); if k.lod < 2 { for a in [0.4f32, 2.3, 3.9, 5.2] { let d = vec3(a.cos(), 0.0, a.sin()); k.tube(&[d * 0.2 + Vec3::Y * (y + 0.01), d * 0.41 + Vec3::Y * (y - 0.03), d * 0.46 + Vec3::Y * (y - 0.12), d * 0.465 + Vec3::Y * (y - 0.12 - a * 0.05)], &[0.045, 0.045, 0.04, 0.05], 8, s(Mat::Plastic, 0x9A5427)) } } k.b(vec3(0.02, y + 0.07, 0.0), vec3(0.17, 0.08, 0.17), 0.015, s(Mat::Plastic, 0xF2D978)) }) }
fn sign_lemonade(k: &mut K) { sign(k, "LEMONADE", 0.24, |k| { let glass = s(Mat::Plastic, 0xF0CF52); k.c(Vec3::ZERO, 0.24, 0.33, 0.78, 26, 0.02, glass); k.c(vec3(0.0, 0.78, 0.0), 0.34, 0.34, 0.03, 26, 0.008, CREAM); k.rod(vec3(0.08, 0.6, 0.02), vec3(0.26, 1.22, 0.08), 0.03, 10, CORAL); let c = vec3(-0.27, 0.86, -0.02); k.at(t(c.x, c.y, c.z) * rz(0.35) * rx(PI * 0.5), |k| { k.c(vec3(0.0, -0.035, 0.0), 0.2, 0.2, 0.07, 24, 0.01, s(Mat::Plastic, 0xE8B72E)); k.c(vec3(0.0, -0.04, 0.0), 0.17, 0.17, 0.08, 24, 0.0, s(Mat::Plastic, 0xF7EFC2)); if k.lod < 2 { for i in 0..8 { let a = i as f32 / 8.0 * PI * 2.0; k.br(vec3(a.cos() * 0.09, 0.0, a.sin() * 0.09), vec3(0.1, 0.09, 0.045), 0.0, Quat::from_rotation_y(-a), s(Mat::Plastic, 0xF0CF52)) } } }) }) }
fn sign_soup(k: &mut K) { sign(k, "TOMATO SOUP", 0.22, |k| { k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.24, 0.0), (0.26, 0.05), (0.44, 0.24), (0.52, 0.5), (0.55, 0.52), (0.5, 0.54), (0.44, 0.46), (0.0, 0.46)], 30, s(Mat::Plastic, 0x2B9A98)); k.c(vec3(0.0, 0.455, 0.0), 0.455, 0.455, 0.02, 30, 0.0, s(Mat::Plastic, 0xD0452F)); k.rod(vec3(0.1, 0.5, 0.0), vec3(0.62, 0.92, 0.1), 0.028, 8, CHROME); if k.lod < 2 { for (x, z, r) in [(-0.18f32, -0.12f32, 0.09f32), (0.02, 0.14, 0.07), (-0.05, -0.25, 0.05)] { k.dome(vec3(x, 0.47, z), r, r * 0.5, 10, s(Mat::Plastic, 0x6F9A4A)) } } k.ball(vec3(-0.75, 0.2, 0.0), 0.2, 22, s(Mat::Plastic, 0xD0452F)); k.c(vec3(-0.75, 0.38, 0.0), 0.09, 0.02, 0.05, 6, 0.0, s(Mat::Plastic, 0x5C8A3E)) }) }
fn sign_corn(k: &mut K) { sign(k, "CHARCOAL CORN", 0.2, |k| k.at(t(-0.1, 0.24, 0.0) * rz(-0.32), |k| { let g = s(Mat::Plastic, 0xF0C23E); let n = if k.hi() { 13 } else { 7 }; for i in 0..n { let u = i as f32 / (n - 1) as f32; let r = 0.2 * (1.0 - (u * 1.02 - 0.32).max(0.0).powi(2) * 1.9).max(0.12).sqrt(); let x = -0.55 + u * 1.2; k.at(t(x, 0.0, 0.0) * rz(-PI * 0.5), |k| k.lathe(Vec3::ZERO, &[(r * 0.88, -0.05), (r, -0.02), (r, 0.025), (r * 0.88, 0.05)], 14, if i % 4 == 2 { g.k(0.62) } else { g })) } for (a, l) in [(0.5f32, 0.75f32), (-0.45, 0.62), (0.05, 0.5)] { let c = s(Mat::Plastic, 0x7FA04C); let m = grid(&lin(0.0, 1.0, 5), &[-1.0, 0.0, 1.0], 180.0, |u, v| vec3(-0.6 + u * l, (a * 0.55) * u + 0.05 * a.signum(), v * 0.17 * (u * PI).sin().max(0.04) * 1.2 - 0.02 - v.abs() * 0.05)); k.put(two_sided(m), c) } })) }
fn sign_pies(k: &mut K) { sign(k, "MUSHROOM PIES", 0.2, |k| { let p = s(Mat::Plastic, 0xF1E4CC); k.lathe(vec3(-0.12, 0.0, 0.0), &[(0.0, 0.0), (0.17, 0.0), (0.13, 0.14), (0.12, 0.42), (0.0, 0.42)], 20, p); k.lathe(vec3(-0.12, 0.4, 0.0), &[(0.12, 0.02), (0.4, 0.0), (0.46, 0.06), (0.4, 0.24), (0.22, 0.38), (0.0, 0.43)], 26, s(Mat::Plastic, 0xB8674F)); if k.lod < 2 { for (a, h, r) in [(3.6f32, 0.18f32, 0.07f32), (4.6, 0.26, 0.055), (5.4, 0.16, 0.06), (0.8, 0.22, 0.07), (2.2, 0.2, 0.06)] { let q = lerp(0.44, 0.27, (h - 0.1) / 0.25); k.ball(vec3(-0.12 + a.cos() * q * 0.93, 0.4 + h, a.sin() * q * 0.93), r, 8, p) } } k.lathe(vec3(0.62, 0.0, 0.0), &[(0.0, 0.0), (0.2, 0.0), (0.28, 0.14), (0.31, 0.16), (0.28, 0.2), (0.15, 0.26), (0.0, 0.28)], 20, s(Mat::Plastic, 0xD9A05A)) }) }
fn sign_fish(k: &mut K) { sign(k, "FISH ROLLS", 0.22, |k| { let bun = s(Mat::Plastic, 0xD99A52); for (y, h) in [(0.0, 0.17f32), (0.27, 0.2)] { k.rb(vec3(0.0, y + h * 0.5, 0.0), vec3(1.1, h, 0.42), h * 0.46, 3, bun) } let c = s(Mat::Plastic, 0x7FA3BD); let body = grid(&lin(0.0, PI * 2.0, if k.hi() { 14 } else { 8 }), &lin(0.0, 1.0, if k.hi() { 10 } else { 5 }), 180.0, |a, u| { let r = (u * PI).sin().max(0.0).powf(0.7) * 0.15; vec3(-0.8 + u * 1.45, 0.24 + a.sin() * r, a.cos() * r * 0.7) }); k.put(two_sided(body), c); let tail = grid(&[-1.0, 0.0, 1.0], &[0.0, 1.0], 180.0, |a, u| vec3(0.6 + u * (0.24 + 0.1 * a.abs()), 0.24 + a * 0.2 * u, 0.0)); k.put(two_sided(tail), c); k.ball(vec3(-0.64, 0.29, -0.075), 0.026, 8, INK); let leaf = grid(&lin(-0.56, 0.56, if k.hi() { 16 } else { 6 }), &[-1.0, 1.0], 180.0, |x, v| vec3(x, 0.185 + (x * 21.0).sin() * 0.022, v * 0.27)); k.put(two_sided(leaf), s(Mat::Plastic, 0x7FA04C)) }) }

/// Road roller, drum in front (-Z), canopy on four posts, a seat one can stand on.
fn road_roller(k: &mut K) {
    let y = AMBER; let g = DARK; k.at(t(0.0, 0.62, -1.35), |k| { k.rod(vec3(-0.78, 0.0, 0.0), vec3(0.78, 0.0, 0.0), 0.62, 32, s(Mat::MetalBare, 0x9AA3A6)); k.mir(|k| { k.b(vec3(0.86, 0.1, 0.1), vec3(0.09, 0.3, 1.2), 0.02, y); k.rod(vec3(0.78, 0.0, 0.0), vec3(0.93, 0.0, 0.0), 0.14, 14, g) }); k.b(vec3(0.0, 0.1, 0.72), vec3(1.8, 0.3, 0.12), 0.02, y); k.b(vec3(0.0, 0.7, 0.1), vec3(1.5, 0.05, 0.16), 0.0, g) });
    k.sb(vec3(0.0, 0.6, -1.35), vec3(1.75, 1.2, 1.2)); k.b(vec3(0.0, 0.86, -0.42), vec3(0.5, 0.42, 0.5), 0.03, g); k.rb(vec3(0.0, 1.06, 1.12), vec3(1.3, 0.78, 1.6), 0.09, 3, y); k.b(vec3(0.0, 0.72, 0.05), vec3(1.5, 0.12, 0.8), 0.02, g); k.sb(vec3(0.0, 0.86, 0.8), vec3(1.5, 1.18, 2.24));
    for z in [-0.78f32, 0.78] { k.at(ry(PI * 0.5), |k| wheel(k, -1.2, z, 0.6, 0.42)) } k.b(vec3(0.0, 1.55, 0.72), vec3(0.62, 0.12, 0.5), 0.04, BLACK); k.b(vec3(0.0, 1.86, 0.98), vec3(0.6, 0.52, 0.1), 0.04, BLACK); k.rod(vec3(0.0, 0.8, -0.1), vec3(0.0, 1.66, 0.16), 0.03, 8, g); k.at(t(0.0, 1.68, 0.17) * rx(0.5), |k| k.ring(Vec3::ZERO, 0.2, 0.017, 20, BLACK));
    k.mir(|k| { for z in [-0.2f32, 1.7] { k.rod(vec3(0.66, 0.78, z), vec3(0.66, 2.72, z), 0.026, 8, g); k.sc(vec3(0.66, 1.4, z), 0.035, 1.32) } if k.lod < 2 { k.rod(vec3(0.45, 1.05, 1.92), vec3(0.45, 1.05, 1.95), 0.09, 12, TAIL); k.rod(vec3(0.66, 1.72, -0.21), vec3(0.66, 1.72, -0.29), 0.1, 12, DARK); k.rod(vec3(0.66, 1.72, -0.29), vec3(0.66, 1.72, -0.3), 0.085, 12, LAMP) } }); k.rb(vec3(0.0, 2.76, 0.75), vec3(1.6, 0.09, 2.3), 0.04, 3, y); k.sb(vec3(0.0, 2.76, 0.75), vec3(1.6, 0.09, 2.3)); k.c(vec3(0.0, 2.8, 0.75), 0.08, 0.07, 0.14, 12, 0.01, s(Mat::Emissive, 0xF0A030).glow(60));
    if k.lod < 2 { for i in 0..6 { k.b(vec3(0.0, 0.86 + i as f32 * 0.08, 1.925), vec3(0.8, 0.03, 0.02), 0.0, g) } }
}
/// Guard hut, 2.2 m square inside, open on its -Z side, windows left and right.
fn guard_hut(k: &mut K) {
    let w = s(Mat::WoodPainted, 0xE9DDC3); let b = s(Mat::WoodPainted, 0x2B9A98); let h = 2.5; k.b(vec3(0.0, 0.05, 0.0), vec3(2.5, 0.1, 2.5), 0.01, TIMBER_G); k.sb(vec3(0.0, 0.05, 0.0), vec3(2.5, 0.1, 2.5)); let part = |k: &mut K, lo: Vec3, hi: Vec3, p: S| { k.b((lo + hi) * 0.5, hi - lo, 0.01, p); k.sb((lo + hi) * 0.5, hi - lo) };
    part(k, vec3(-1.2, 0.1, 1.1), vec3(1.2, h, 1.2), w); for x in [-1.2f32, 1.1] { part(k, vec3(x, 0.1, -1.2), vec3(x + 0.1, 1.05, 1.1), b); part(k, vec3(x, 1.95, -1.2), vec3(x + 0.1, h, 1.1), w); for z in [(-1.2f32, -0.9f32), (0.7, 1.1)] { part(k, vec3(x, 1.05, z.0), vec3(x + 0.1, 1.95, z.1), w) } k.b(vec3(x + 0.05, 1.06, -0.1), vec3(0.2, 0.04, 1.7), 0.006, TIMBER) }
    for x in [(-1.1f32, -0.62f32), (0.62, 1.1)] { part(k, vec3(x.0, 0.1, -1.2), vec3(x.1, h, -1.1), b) } part(k, vec3(-0.62, 2.2, -1.2), vec3(0.62, h, -1.1), w); k.at(t(0.0, h + 0.1, 0.0) * rx(0.09), |k| { k.b(Vec3::ZERO, vec3(2.9, 0.08, 3.0), 0.015, OXBLOOD); k.sb(Vec3::ZERO, vec3(2.9, 0.08, 3.0)) });
    if k.lod < 2 { k.b(vec3(0.0, 0.86, 0.86), vec3(1.7, 0.05, 0.46), 0.01, TIMBER); k.b(vec3(-0.5, 0.93, 0.86), vec3(0.3, 0.09, 0.2), 0.01, DARK); k.c(vec3(0.35, 0.1, 0.2), 0.17, 0.17, 0.5, 14, 0.01, TIMBER_D); k.b(vec3(0.0, 1.7, 1.09), vec3(0.9, 0.6, 0.02), 0.0, s(Mat::WoodPainted, 0xD9CDA8)); if k.hi() { for i in 0..4 { k.b(vec3(-0.25 + i as f32 * 0.17, 1.62 + (i % 2) as f32 * 0.16, 1.075), vec3(0.12, 0.09, 0.01), 0.0, if i == 2 { CORAL } else { CREAM }) } } k.board(vec3(0.0, 2.34, -1.215), 0.9, 0.2, 0.02, INK, None); k.text(vec3(0.0, 2.28, -1.23), "SURVEY POST", 0.1, 0.006, CREAM); k.rod(vec3(0.0, 2.45, 0.0), vec3(0.0, 2.3, 0.0), 0.012, 5, BLACK); k.cone(vec3(0.0, 2.3, 0.0), vec3(0.0, 2.2, 0.0), 0.04, 0.16, 14, b); k.ball(vec3(0.0, 2.2, 0.0), 0.05, 10, LAMP) }
}
/// Boom beside a road, raised: 5 m of coral and cream, counterweight behind. The arm goes up along +X.
fn boom_up(k: &mut K) {
    k.b(vec3(0.0, 0.08, 0.0), vec3(0.62, 0.16, 0.62), 0.02, CONC); k.b(vec3(0.0, 0.62, 0.0), vec3(0.3, 0.95, 0.34), 0.02, AMBER); k.sb(vec3(0.0, 0.56, 0.0), vec3(0.4, 1.12, 0.4)); k.rod(vec3(0.0, 1.0, -0.24), vec3(0.0, 1.0, 0.24), 0.07, 12, DARK);
    let d = vec3(0.34, 0.94, 0.0).normalize(); let p = vec3(0.0, 1.0, -0.21); let n = 10; for i in 0..n { let (a, b) = (p + d * (0.1 + i as f32 * 0.49), p + d * (0.1 + (i + 1) as f32 * 0.49)); k.beam(a, b, 0.05, 0.1, 0.0, if i % 2 == 0 { CORAL } else { CREAM }) } k.beam(p - d * 0.62, p + d * 0.1, 0.05, 0.1, 0.0, DARK); k.br(p - d * 0.6, vec3(0.3, 0.26, 0.12), 0.02, Quat::from_rotation_arc(Vec3::Y, d), DARK);
}
/// Surveyor's level on three legs, 1.5 m high.
fn survey_level(k: &mut K) {
    let y = AMBER; k.around(3, |k, _| { k.beam(vec3(0.0, 1.3, 0.05), vec3(0.0, 0.0, 0.56), 0.035, 0.05, 0.004, TIMBER); k.cone(vec3(0.0, 0.09, 0.52), vec3(0.0, -0.03, 0.57), 0.028, 0.006, 8, GALV) }); k.c(vec3(0.0, 1.28, 0.0), 0.09, 0.09, 0.05, 16, 0.006, DARK);
    k.rb(vec3(0.0, 1.43, 0.0), vec3(0.13, 0.16, 0.2), 0.03, 3, y); k.rod(vec3(0.0, 1.45, 0.1), vec3(0.0, 1.45, -0.2), 0.036, 14, DARK); k.rod(vec3(0.0, 1.45, -0.2), vec3(0.0, 1.45, -0.205), 0.028, 14, GLASS); k.sc(vec3(0.0, 0.0, 0.0), 0.16, 1.5);
}
/// Measuring staff with its red and white hands, 3 m high, held up by two struts.
fn survey_staff(k: &mut K) {
    let red = s(Mat::WoodPainted, 0xD9573D); let w = s(Mat::WoodPainted, 0xF1EADB); let n = if k.hi() { 15 } else { 5 }; for i in 0..n { let h = 3.0 / n as f32; k.b(vec3(0.0, (i as f32 + 0.5) * h, 0.0), vec3(0.09, h, 0.035), 0.0, if i % 2 == 0 { red } else { w }) } k.mir(|k| k.rod(vec3(0.02, 1.5, 0.02), vec3(0.5, 0.0, 0.45), 0.014, 6, TIMBER)); k.sc(vec3(0.0, 0.0, 0.0), 0.06, 3.0);
}
/// Paper lanterns on a line between two poles, 7 m along X. Shot, the whole line goes out (pal_living/src/lamps.rs).
fn lamp_string(k: &mut K) {
    k.mir(|k| { k.rod(vec3(3.5, -0.3, 0.0), vec3(3.5, 2.75, 0.0), 0.035, 9, TIMBER_G); k.rod(vec3(3.5, 2.6, 0.0), vec3(4.15, 0.0, 0.0), 0.006, 4, CREAM); k.sc(vec3(3.5, 0.0, 0.0), 0.05, 2.75) }); let y = |x: f32| 2.68 - 0.42 * (1.0 - (x / 3.5) * (x / 3.5));
    let pts: Vec<Vec3> = lin(-3.5, 3.5, if k.hi() { 14 } else { 7 }).into_iter().map(|x| vec3(x, y(x), 0.0)).collect(); k.tube(&pts, &[0.008], 4, BLACK);
    for i in 0..8 { let x = -3.0 + i as f32 * 6.0 / 7.0; let r = [0.17, 0.13, 0.19, 0.15][i % 4]; let c = s(Mat::Emissive, [0xFFB25A, 0xF6E2B0, 0xEE7F55][i % 3]).glow(58); let t = y(x) - 0.05; k.lathe(vec3(x, t - r * 1.8, 0.0), &[(r * 0.42, 0.0), (r * 0.86, r * 0.35), (r, r * 0.9), (r * 0.86, r * 1.45), (r * 0.42, r * 1.8)], 12, c); if k.lod < 2 { for h in [0.0, r * 1.8] { k.c(vec3(x, t - r * 1.8 + h - 0.008, 0.0), r * 0.44, r * 0.44, 0.016, 10, 0.0, DARK) } } }
}
/// Board of the swimming school on two posts, read from both sides, with a life ring on a hook.
fn swim_board(k: &mut K) {
    k.mir(|k| { k.b(vec3(1.05, 0.95, 0.0), vec3(0.09, 2.1, 0.09), 0.01, TIMBER_G); k.sc(vec3(1.05, 0.0, 0.0), 0.06, 2.0) }); k.b(vec3(0.0, 1.62, 0.0), vec3(2.2, 0.62, 0.05), 0.012, s(Mat::WoodPainted, 0x2B9A98)); k.sb(vec3(0.0, 1.62, 0.0), vec3(2.2, 0.62, 0.06)); let c = s(Mat::WoodPainted, 0xF1EADB);
    k.text(vec3(0.0, 1.76, -0.028), "SWIMMING", 0.2, 0.008, c); k.text(vec3(0.0, 1.48, -0.028), "SCHOOL", 0.2, 0.008, c); k.text_b(vec3(0.0, 1.76, 0.028), "SWIMMING", 0.2, 0.008, c); k.text_b(vec3(0.0, 1.48, 0.028), "SCHOOL", 0.2, 0.008, c);
    k.at(t(0.0, 0.88, -0.03) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.27, 0.06, 24, s(Mat::Plastic, 0xF1EADB)); if k.lod < 2 { for i in 0..4 { let a = i as f32 * PI * 0.5 + 0.4; k.br(vec3(a.cos() * 0.27, 0.0, a.sin() * 0.27), vec3(0.135, 0.135, 0.12), 0.02, Quat::from_rotation_y(-a), s(Mat::Plastic, 0xD9573D)) } } });
}
/// Four steps in the sand, 2.6 m, walking toward -Z.
fn footprints(k: &mut K) { let c = s(Mat::Sand, 0xA98D60); for i in 0..4 { let o = if i % 2 == 0 { -1.0f32 } else { 1.0 }; for (dz, r, sz) in [(-0.07f32, 0.078f32, 1.55f32), (0.115, 0.06, 1.12)] { k.at(t(o * 0.14, 0.0, 0.98 - i as f32 * 0.65 + dz) * ry(o * -0.14) * Mat4::from_scale(vec3(1.0, 1.0, sz)), |k| k.lathe(Vec3::ZERO, &[(r, 0.003), (r - 0.008, 0.008), (0.0, 0.008)], 14, c)) } } } // sole and heel of a boot, 37 cm together: smaller ones read as dots from three steps away
/// The groove of a keel that was pulled up the beach, 3 m along Z, with the sand it pushed aside.
fn keel_mark(k: &mut K) {
    let n = if k.hi() { 12 } else { 4 }; let w = |z: f32| 0.05 * (z * 2.1).sin(); let m = grid(&[-0.16, 0.16], &lin(-1.5, 1.5, n), 180.0, |x, z| vec3(x + w(z), 0.008, z)); let m = if m.verts.first().is_some_and(|q| q.n().y < 0.0) { flipped(m) } else { m }; k.put(m, s(Mat::Sand, 0xB59A6C));
    for o in [-0.24f32, 0.24] { let p: Vec<Vec3> = lin(-1.5, 1.5, n).into_iter().map(|z| vec3(o + w(z), -0.035, z)).collect(); let r: Vec<f32> = (0..p.len()).map(|i| 0.06 + 0.018 * ((i * 5 % 7) as f32 / 7.0)).collect(); k.tube(&p, &r, 7, s(Mat::Sand, 0xE2C896)) }
}
/// One lost sandal, bigger than life so that one sees it: 0.34 m.
fn sandal(k: &mut K) { let sole = s(Mat::Rubber, 0xF3EEE2).tint(); k.at(Mat4::from_scale(vec3(1.0, 1.0, 2.5)), |k| k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.066, 0.0), (0.07, 0.012), (0.066, 0.026), (0.0, 0.026)], 16, sole)); let y = 0.024; k.mir(|k| k.tube(&[vec3(0.0, y, -0.09), vec3(0.022, y + 0.045, -0.05), vec3(0.052, y + 0.05, 0.01), vec3(0.062, y - 0.005, 0.07)], &[0.009, 0.012, 0.012, 0.009], 6, INK)) }
/// A kite that came down: a cloth diamond on two sticks, its tail with bows behind it.
fn kite(k: &mut K) {
    let y = |x: f32, z: f32| 0.14 + 0.18 * (z + 0.6).max(0.0) * 0.5 - 0.10 * x.abs(); let q = [vec3(0.0, 0.0, -0.75), vec3(0.5, 0.0, -0.2), vec3(0.0, 0.0, 0.75), vec3(-0.5, 0.0, -0.2)]; let mid = vec3(0.0, 0.0, -0.2);
    for i in 0..4 { let (a, b) = (q[i], q[(i + 1) % 4]); let m = grid(&lin(0.0, 1.0, if k.hi() { 4 } else { 1 }), &[0.0, 1.0], 180.0, |u, v| { let p = mid.lerp(a.lerp(b, u), v); vec3(p.x, y(p.x, p.z), p.z) }); k.put(two_sided(m), if i % 2 == 0 { CLOTH.tint() } else { CLOTH }) }
    k.rod(vec3(0.0, y(0.0, -0.75) - 0.012, -0.75), vec3(0.0, y(0.0, 0.75) - 0.012, 0.75), 0.009, 5, TIMBER); k.mir(|k| k.rod(vec3(0.0, y(0.0, -0.2) - 0.012, -0.2), vec3(0.5, y(0.5, -0.2) - 0.012, -0.2), 0.008, 5, TIMBER));
    let tail = |u: f32| vec3((u * 5.0).sin() * 0.16, 0.03 + (1.0 - u).powi(3) * 0.2, 0.75 + u * 1.5); k.tube(&lin(0.0, 1.0, 12).into_iter().map(tail).collect::<Vec<_>>(), &[0.006], 4, INK); if k.lod < 2 { for i in 1..5 { let p = tail(i as f32 / 5.0); for o in [-1.0f32, 1.0] { let m = grid(&[0.0, 1.0], &[-1.0, 1.0], 180.0, |u, v| p + vec3(o * 0.09 * u, 0.01, v * 0.045 * u)); k.put(two_sided(m), CORAL.mat(Mat::Fabric)) } } }
}
/// Dance floor of planks, 5 m square, on short legs that reach into the sand.
fn dance_floor(k: &mut K) {
    let n = if k.lod == 2 { 1 } else { 10 }; for i in 0..n { let w = 5.0 / n as f32; let x = -2.5 + (i as f32 + 0.5) * w; let c = if i % 2 == 0 { TIMBER } else { TIMBER.k(0.9) }; k.b(vec3(x, 0.2, 0.0), vec3(w - 0.02, 0.05, 5.0), 0.006, c) } for z in [-2.3f32, 0.0, 2.3] { k.b(vec3(0.0, 0.12, z), vec3(4.9, 0.12, 0.1), 0.0, TIMBER_D) } for x in [-2.4f32, 2.4] { k.b(vec3(x, -0.2, 0.0), vec3(0.06, 0.74, 4.96), 0.0, TIMBER_D); for z in [-2.4f32, 2.4] { k.b(vec3(x, 0.5, z), vec3(0.09, 0.7, 0.09), 0.01, TIMBER_G) } } for z in [-2.45f32, 2.45] { k.b(vec3(0.0, -0.2, z), vec3(4.96, 0.74, 0.05), 0.0, TIMBER_D) }
    if k.lod < 2 { for i in 0..12 { let (u, v) = (0.15 + (i * 7 % 12) as f32 / 14.0, 0.1 + (i * 5 % 12) as f32 / 13.0); k.br(vec3(u * 4.8 - 2.4, 0.228, v * 4.8 - 2.4), vec3(0.05, 0.004, 0.05), 0.0, Quat::from_rotation_y(i as f32), [CORAL, AMBER, TEAL][i % 3].mat(Mat::Fabric)) } }
    k.sb(vec3(0.0, -0.17, 0.0), vec3(5.0, 0.79, 5.0));
}
/// Rope with floats, 8 m along X, lies on the water (y = 0).
/// What floats is moored: a line straight down to a weight on the sea bed, for water between 1 and 1.6 m deep.
fn moor(k: &mut K, x: f32, z: f32, y: f32) { k.rod(vec3(x, y, z), vec3(x, -1.5, z), 0.012, 4, CREAM); k.b(vec3(x, -1.55, z), vec3(0.34, 0.3, 0.34), 0.03, s(Mat::Concrete, 0x8A8F8C)) }
fn lane_rope(k: &mut K) { for x in [-3.9f32, 3.9] { moor(k, x, 0.0, 0.02) } let y = |x: f32| 0.03 + 0.02 * (x * 1.9).sin(); let p: Vec<Vec3> = lin(-4.0, 4.0, if k.hi() { 16 } else { 6 }).into_iter().map(|x| vec3(x, y(x), 0.05 * (x * 0.9).sin())).collect(); k.tube(&p, &[0.012], 4, CREAM); for i in 0..11 { let x = -3.75 + i as f32 * 0.75; k.at(t(x, y(x), 0.05 * (x * 0.9).sin()) * rz(PI * 0.5), |k| k.lathe(vec3(0.0, -0.12, 0.0), &[(0.0, 0.0), (0.07, 0.02), (0.085, 0.12), (0.07, 0.22), (0.0, 0.24)], 9, s(Mat::Plastic, if i % 2 == 0 { 0xE8603C } else { 0xF1EADB }))) } }
/// Bathing raft, 3 m square, deck 0.4 m over the water (y = 0), a ladder at its -Z side.
fn pontoon(k: &mut K) {
    let n = if k.lod == 2 { 1 } else { 9 }; for i in 0..n { let w = 3.0 / n as f32; k.b(vec3(-1.5 + (i as f32 + 0.5) * w, 0.375, 0.0), vec3(w - 0.025, 0.05, 3.0), 0.006, if i % 2 == 0 { TIMBER_G } else { TIMBER_G.k(0.9) }) } k.mir(|k| { k.rod(vec3(1.0, 0.1, -1.4), vec3(1.0, 0.1, 1.4), 0.24, 14, TEAL); k.b(vec3(1.45, 0.29, 0.0), vec3(0.08, 0.12, 2.98), 0.008, TIMBER) }); for z in [-1.45f32, 1.45] { k.b(vec3(0.0, 0.29, z), vec3(2.98, 0.12, 0.08), 0.008, TIMBER) }
    for x in [-0.25f32, 0.25] { k.pipe(&[vec3(x, -0.8, -1.56), vec3(x, 0.95, -1.56), vec3(x, 0.95, -1.2), vec3(x, 0.4, -1.2)], 0.12, 0.02, 7, CHROME) } for i in 0..4 { k.rod(vec3(-0.25, -0.65 + i as f32 * 0.28, -1.56), vec3(0.25, -0.65 + i as f32 * 0.28, -1.56), 0.016, 6, CHROME) } k.sb(vec3(0.0, 0.1, 0.0), vec3(3.0, 0.6, 3.0)); for x in [-1.3f32, 1.3] { moor(k, x, 1.3, 0.2) }
}
/// Swimming ring, 0.9 m across.
fn swim_ring(k: &mut K) { let r = s(Mat::Plastic, 0xF1EADB).tint(); k.ring(vec3(0.0, 0.13, 0.0), 0.32, 0.125, 26, r); if k.lod < 2 { for i in 0..5 { let a = i as f32 / 5.0 * PI * 2.0; let p: Vec<Vec3> = [-0.2f32, 0.0, 0.2].into_iter().map(|o| vec3((a + o).cos() * 0.32, 0.13, (a + o).sin() * 0.32)).collect(); k.tube(&p, &[0.13], if k.hi() { 12 } else { 8 }, s(Mat::Plastic, 0xF1EADB)) } } }
/// Peg of the castle contest with a rosette and two ribbons, 0.7 m.
fn award_peg(k: &mut K) { k.cone(vec3(0.0, 0.66, 0.0), vec3(0.0, -0.12, 0.0), 0.022, 0.014, 7, TIMBER_G); let c = CLOTH.tint(); k.at(t(0.0, 0.6, -0.03) * rx(-PI * 0.5), |k| { k.lathe(Vec3::ZERO, &[(0.13, 0.0), (0.12, 0.018), (0.075, 0.012), (0.07, 0.022), (0.0, 0.026)], 16, c); k.c(vec3(0.0, 0.02, 0.0), 0.05, 0.05, 0.012, 12, 0.0, CREAM) }); for (o, l) in [(-0.045f32, 0.3f32), (0.045, 0.25)] { let m = grid(&[-0.028, 0.028], &lin(0.0, 1.0, 3), 180.0, |x, v| vec3(o * (1.0 + v) + x, 0.54 - v * l, -0.035 - 0.02 * (v * 4.0).sin())); k.put(two_sided(m), c) } }
/// Goal made of two oars and a piece of fishing net, 2.6 m wide, open toward -Z.
fn oar_goal(k: &mut K) {
    k.mir(|k| { k.rod(vec3(1.3, -0.3, 0.0), vec3(1.3, 1.35, 0.0), 0.026, 8, TIMBER); k.rb(vec3(1.3, 1.62, 0.0), vec3(0.17, 0.56, 0.035), 0.015, 2, CORAL); k.rod(vec3(1.3, 1.3, 0.02), vec3(1.3, 0.0, 0.9), 0.006, 4, CREAM); k.sc(vec3(1.3, 0.0, 0.0), 0.05, 1.9) }); k.rod(vec3(-1.3, 1.34, 0.0), vec3(1.3, 1.34, 0.0), 0.012, 5, CREAM);
    if k.lod < 2 { let c = s(Mat::Fabric, 0x3A4766); let (nx, ny) = if k.hi() { (13, 7) } else { (6, 3) }; let at = |u: f32, v: f32| vec3((u - 0.5) * 2.6, 1.33 * (1.0 - v), 0.88 * v - 0.12 * (u * PI).sin() * (v * PI).sin()); let r = if k.hi() { 0.004 } else { 0.007 }; for i in 0..=nx { let u = i as f32 / nx as f32; k.tube(&lin(0.0, 1.0, 4).into_iter().map(|v| at(u, v)).collect::<Vec<_>>(), &[r], 3, c) } for j in 1..=ny { let v = j as f32 / ny as f32; k.tube(&lin(0.0, 1.0, 5).into_iter().map(|u| at(u, v)).collect::<Vec<_>>(), &[r], 3, c) } }
}
/// Bathing hut, 2 m square inside, striped, on low runners; the doorway toward -Z stands open.
fn bath_hut(k: &mut K) {
    let h = 2.15; let part = |k: &mut K, lo: Vec3, hi: Vec3| k.sb((lo + hi) * 0.5, hi - lo); k.b(vec3(0.0, 0.1, 0.0), vec3(2.2, 0.08, 2.2), 0.01, TIMBER_G); k.sb(vec3(0.0, -0.13, 0.0), vec3(2.2, 0.54, 2.2)); for x in [-0.8f32, 0.8] { k.b(vec3(x, -0.12, 0.0), vec3(0.12, 0.4, 2.2), 0.0, TIMBER_D) }
    let n = if k.lod == 2 { 4 } else { 10 }; let bw = 2.2 / n as f32; let col = |i: i32| if i % 2 == 0 { PAINT.mat(Mat::WoodPainted) } else { s(Mat::WoodPainted, 0xF4F1EA) }; let top = |x: f32| h + 0.62 * (1.0 - x.abs() / 1.1);
    for i in 0..n { let a = -1.1 + (i as f32 + 0.5) * bw; k.b(vec3(a, (0.14 + top(a)) * 0.5, 1.08), vec3(bw, top(a) - 0.14, 0.05), 0.0, col(i)); k.mir(|k| k.b(vec3(1.08, (0.14 + h) * 0.5, a), vec3(0.05, h - 0.14, bw), 0.0, col(i))); if a.abs() > 0.52 { k.b(vec3(a, (0.14 + top(a)) * 0.5, -1.08), vec3(bw, top(a) - 0.14, 0.05), 0.0, col(i)) } else { k.b(vec3(a, (2.12 + top(a)) * 0.5, -1.08), vec3(bw, top(a) - 2.12, 0.05), 0.0, col(i)) } }
    part(k, vec3(-1.1, 0.14, 1.05), vec3(1.1, h + 0.3, 1.11)); for x in [-1.11f32, 1.05] { part(k, vec3(x, 0.14, -1.1), vec3(x + 0.06, h, 1.1)) } for x in [(-1.1f32, -0.55f32), (0.55, 1.1)] { part(k, vec3(x.0, 0.14, -1.11), vec3(x.1, h, -1.05)) } part(k, vec3(-0.55, 2.12, -1.11), vec3(0.55, h + 0.4, -1.05));
    k.mir(|k| { let (a, b) = (vec3(0.0, h + 0.68, 0.0), vec3(1.28, h - 0.06, 0.0)); let d = b - a; let q = Quat::from_rotation_z(d.y.atan2(d.x)); k.br((a + b) * 0.5, vec3(d.length(), 0.05, 2.5), 0.008, q, s(Mat::WoodPainted, 0x26345A)); k.sbr((a + b) * 0.5, vec3(d.length(), 0.06, 2.5), q) }); k.b(vec3(0.0, 0.62, 0.84), vec3(2.0, 0.05, 0.4), 0.008, TIMBER); if k.hi() { for x in [-0.6f32, 0.1, 0.7] { k.rod(vec3(x, 1.65, 1.05), vec3(x, 1.68, 0.96), 0.012, 6, CHROME) } k.b(vec3(0.72, 1.3, 0.98), vec3(0.34, 0.66, 0.05), 0.02, CORAL.mat(Mat::Fabric)) }
}
/// Buoy that came loose, on its side in the sand or afloat: 0.7 m body, a ring on top.
fn buoy(k: &mut K) { k.at(t(0.0, 0.3, 0.0) * rx(1.25), |k| { k.lathe(vec3(0.0, -0.42, 0.0), &[(0.0, 0.0), (0.16, 0.03), (0.34, 0.26), (0.36, 0.4), (0.3, 0.52), (0.12, 0.78), (0.09, 0.9), (0.0, 0.91)], 20, s(Mat::MetalPainted, 0xD9573D)); k.lathe(vec3(0.0, -0.42, 0.0), &[(0.335, 0.22), (0.352, 0.26), (0.374, 0.4), (0.33, 0.49)], 20, CREAM); k.at(t(0.0, 0.53, 0.0) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.07, 0.014, 12, GALV)) }); k.sb(vec3(0.0, 0.26, 0.05), vec3(0.6, 0.5, 0.8)) }
/// The truck with one of the six signs on the hatch side of its roof.
fn with_sign(k: &mut K, sign: fn(&mut K)) { food_truck(k); k.at(t(-0.5, ROOF + 0.11, -0.84), sign) }
fn truck_cakes(k: &mut K) { with_sign(k, sign_cakes) }
fn truck_lemonade(k: &mut K) { with_sign(k, sign_lemonade) }
fn truck_soup(k: &mut K) { with_sign(k, sign_soup) }
fn truck_corn(k: &mut K) { with_sign(k, sign_corn) }
fn truck_pies(k: &mut K) { with_sign(k, sign_pies) }
fn truck_fish(k: &mut K) { with_sign(k, sign_fish) }
pub static PROPS: &[Prop] = &[px("food_truck_cakes", truck_cakes, 3.8, 4.2, true, false), px("food_truck_lemonade", truck_lemonade, 3.8, 4.2, true, false), px("food_truck_soup", truck_soup, 3.8, 4.2, true, false), px("food_truck_corn", truck_corn, 3.8, 4.2, true, false), px("food_truck_pies", truck_pies, 3.8, 4.2, true, false), px("food_truck_fish", truck_fish, 3.8, 4.2, true, false),
    px("road_roller", road_roller, 2.4, 1.6, true, false), px("guard_hut", guard_hut, 2.0, 1.4, true, false), px("boom_up", boom_up, 2.8, 2.0, true, false), px("survey_level", survey_level, 0.9, 0.8, true, false), px("survey_staff", survey_staff, 1.5, 1.2, true, false),
    px("lamp_string", lamp_string, 3.8, 2.6, true, false), px("swim_board", swim_board, 1.3, 1.2, true, false),
    px("footprints", footprints, 1.3, 1.4, false, false), px("keel_mark", keel_mark, 1.6, 1.2, false, false), px("sandal", sandal, 0.25, 0.4, false, false), px("kite", kite, 1.2, 0.8, false, false),
    px("dance_floor", dance_floor, 3.5, 2.6, true, false), px("lane_rope", lane_rope, 4.0, 3.0, false, false), px("pontoon", pontoon, 2.2, 1.8, false, false), px("swim_ring", swim_ring, 0.5, 0.6, false, false), px("award_peg", award_peg, 0.45, 0.5, false, false), px("oar_goal", oar_goal, 1.8, 1.6, true, false), px("bath_hut", bath_hut, 2.0, 1.6, true, false), px("buoy", buoy, 0.6, 0.6, true, false)];
