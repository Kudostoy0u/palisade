//! Beach things: balls, buckets, spades, sand castles, parasols, towels, windbreaks, a lookout chair and an ice cart.
//! `beach_ball`, `football`, `bucket`, `sand_castle` and `sand_heap` are moved by pal_living/src/loose.rs, which knows their sizes: keep both in step.
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const VINYL: S = s(Mat::Plastic, 0xF1EADB);
const CLOTH: S = s(Mat::Fabric, 0xF3EEE2);
const SAND: S = s(Mat::Sand, 0xE2C48E);
const WET: S = s(Mat::Sand, 0xC9A870);

/// Part of a ball between two meridians and two parallels (0 = pole on top, PI = below).
fn gore(k: &mut K, r: f32, a: (f32, f32), v: (f32, f32), n: (usize, usize), p: S) { let m = grid(&lin(a.0, a.1, n.0), &lin(v.0, v.1, n.1), 180.0, |u, w| vec3(u.cos() * w.sin(), w.cos(), u.sin() * w.sin()) * r); k.put(m.at(vec3(0.0, r, 0.0)), p) }
fn beach_ball(k: &mut K) {
    let r = 0.21; let (n, m) = match k.lod { 0 => (4, 14), 1 => (2, 8), _ => (1, 5) };
    let col = [VINYL.tint(), VINYL, s(Mat::Plastic, 0xE8A93C), VINYL.tint(), VINYL, s(Mat::Plastic, 0xEE6345)]; for (i, c) in col.into_iter().enumerate() { let a = i as f32 / 6.0 * TAU; gore(k, r, (a, a + TAU / 6.0), (0.24, PI - 0.24), (n, m), c) }
    for (a, b) in [(0.0, 0.24), (PI - 0.24, PI)] { gore(k, r, (0.0, TAU), (a, b), (n * 6, 2), s(Mat::Plastic, 0x2C3B62)) }
    if k.hi() { k.c(vec3(0.0, r * 2.0 - 0.002, 0.0), 0.011, 0.008, 0.008, 8, 0.002, VINYL) } k.sc(vec3(0.0, 0.02, 0.0), 0.17, 0.38)
}
/// Leather ball: twelve dark patches where an icosahedron has its corners.
fn football(k: &mut K) {
    k.sc(vec3(0.0, 0.02, 0.0), 0.09, 0.18);
    let r = 0.11; let base = s(Mat::Leather, 0xEFE8D8); if k.lod > 0 { k.ball(vec3(0.0, r, 0.0), r, 14, base); return }
    k.ball(vec3(0.0, r, 0.0), r, 22, base); let g = (1.0 + 5f32.sqrt()) * 0.5; let seam = s(Mat::Leather, 0x26345A);
    for i in 0..12 { let (a, b) = (if i & 1 == 0 { 1.0 } else { -1.0 }, if i & 2 == 0 { g } else { -g }); let c = match i / 4 { 0 => vec3(0.0, a, b), 1 => vec3(a, b, 0.0), _ => vec3(b, 0.0, a) }.normalize(); let x = c.any_orthonormal_vector(); let y = c.cross(x);
        let m = grid(&lin(0.0, TAU, 5), &[0.0, 0.2, 0.36], 180.0, |u, v| { let e = x * u.cos() + y * u.sin(); (c * v.cos() - e * v.sin() * -1.0).normalize() * (r + 0.0016) }); let m = if m.verts.first().is_some_and(|q| q.n().dot(c) < 0.0) { flipped(m) } else { m }; k.put(m.at(vec3(0.0, r, 0.0)), seam) }
}
/// Thin cloth: a second skin 5 mm behind the first, so the two never fight for the same depth.
fn sheet(m: MeshData) -> MeshData { let back = flipped(m.clone().map(|v| { let q = v.p() - v.n() * 0.005; v.pos = q.to_array() })); m.with(back) }
/// Low round heap of loose sand.
fn mound(r: f32, h: f32, seed: u32) -> MeshData { grid(&lin(0.0, TAU, 18), &[0.0, 0.3, 0.55, 0.78, 1.0], 180.0, move |u, v| { let k = 1.0 + 0.16 * noise3(vec3(u.cos() * 1.7, u.sin() * 1.7, 0.5), seed); let y = h * (1.0 - v * v).powf(0.8) * (1.0 + 0.35 * noise3(vec3(u.cos() * v * 3.0, 2.0, u.sin() * v * 3.0), seed + 3)); vec3(u.cos() * r * v * k, y - 0.012 * v, u.sin() * r * v * k) }) }
fn flipped(mut m: MeshData) -> MeshData { for c in m.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } m }
fn pail(k: &mut K, up: bool) {
    let c = s(Mat::Plastic, 0xF1EADB).tint(); let sg = 16; k.lathe(Vec3::ZERO, &[(0.0, 0.004), (0.082, 0.0), (0.088, 0.008), (0.122, 0.225), (0.134, 0.23), (0.134, 0.244), (0.12, 0.244), (0.084, 0.022), (0.0, 0.02)], sg, c);
    if k.lod > 1 { return } if k.hi() { for y in [0.09f32, 0.165] { k.ring(vec3(0.0, y, 0.0), lerp(0.088, 0.122, y / 0.225) + 0.001, 0.004, sg, c.k(0.94)) } }
    let h = |a: f32| if up { vec3(a.cos() * 0.13, 0.225 + a.sin() * 0.14, 0.0) } else { vec3(a.cos() * 0.13, 0.225 + a.sin() * 0.03, -a.sin() * 0.135) }; let p: Vec<Vec3> = lin(0.0, PI, if k.hi() { 12 } else { 6 }).into_iter().map(h).collect(); k.tube(&p, &[0.005], 6, s(Mat::Plastic, 0xEE6345));
    for x in [-0.128f32, 0.128] { k.b(vec3(x, 0.225, 0.0), vec3(0.016, 0.03, 0.03), 0.004, s(Mat::Plastic, 0xEE6345)) }
}
fn bucket(k: &mut K) { pail(k, false); k.sc(Vec3::ZERO, 0.12, 0.24) }
/// Half a litre of something, stoppered. Glass takes the colour it is given.
fn bottle(k: &mut K) {
    let sg = [16, 9, 6][k.lod.min(2) as usize]; let c = s(Mat::Glass, 0xEDF2EC).tint(); k.lathe(Vec3::ZERO, &[(0.0, 0.004), (0.032, 0.0), (0.036, 0.008), (0.036, 0.155), (0.03, 0.182), (0.0145, 0.212), (0.013, 0.25), (0.0165, 0.253), (0.0165, 0.268), (0.0, 0.268)], sg, c); if k.lod > 1 { return }
    k.lathe(vec3(0.0, 0.05, 0.0), &[(0.0366, 0.0), (0.0366, 0.075)], sg, s(Mat::Plaster, 0xEFE6CF)); k.lathe(vec3(0.0, 0.268, 0.0), &[(0.0118, 0.0), (0.0128, 0.012), (0.0, 0.014)], sg, s(Mat::WoodRough, 0xC79A66)); k.sc(vec3(0.0, 0.0, 0.0), 0.036, 0.28)
}
fn tin(k: &mut K) {
    let sg = [18, 10, 6][k.lod.min(2) as usize]; k.lathe(Vec3::ZERO, &[(0.0, 0.003), (0.034, 0.003), (0.0375, 0.0), (0.0375, 0.006), (0.036, 0.008)], sg, GALV); k.lathe(vec3(0.0, 0.008, 0.0), &[(0.036, 0.0), (0.036, 0.096)], sg, s(Mat::MetalPainted, 0xF1EADB).tint()); k.lathe(vec3(0.0, 0.104, 0.0), &[(0.036, 0.0), (0.0375, 0.002), (0.0375, 0.008), (0.034, 0.005), (0.0, 0.005)], sg, GALV);
    if k.hi() { k.lathe(vec3(0.0, 0.04, 0.0), &[(0.0364, 0.0), (0.0364, 0.026)], sg, s(Mat::MetalPainted, 0x2C3B62)); for y in [0.024f32, 0.082] { k.ring(vec3(0.0, y, 0.0), 0.0362, 0.0012, sg, GALV) } } k.sc(Vec3::ZERO, 0.036, 0.11)
}
/// Child's spade that stands in the sand; the blade is half buried.
fn spade(k: &mut K) {
    let red = s(Mat::Plastic, 0xF1EADB).tint(); k.at(rz(0.12) * rx(-0.1), |k| { let blade = [vec2(-0.07, 0.16), vec2(-0.075, 0.02), vec2(-0.045, -0.09), vec2(0.0, -0.12), vec2(0.045, -0.09), vec2(0.075, 0.02), vec2(0.07, 0.16), vec2(0.025, 0.19), vec2(-0.025, 0.19)]; k.ex(&blade, 0.012, 0.003, Mat4::IDENTITY, red);
        k.rod(vec3(0.0, 0.16, 0.0), vec3(0.0, 0.62, 0.0), 0.014, 8, TIMBER); k.rod(vec3(-0.07, 0.63, 0.0), vec3(0.07, 0.63, 0.0), 0.016, 8, red); k.c(vec3(0.0, 0.57, 0.0), 0.02, 0.018, 0.05, 8, 0.003, red) });
    if k.lod < 2 { k.put(mound(0.2, 0.07, 5), WET) } k.sc(Vec3::ZERO, 0.03, 0.6)
}
use super::street::rough;
fn turret(k: &mut K, c: Vec3, r: f32, h: f32, teeth: u32) {
    let sg = 14; k.lathe(c, &[(r * 1.3, -0.04), (r * 1.16, 0.012), (r * 1.06, 0.03), (r, h * 0.92), (r * 1.05, h * 0.95), (r * 1.05, h), (0.0, h)], sg, SAND); if k.lod > 1 { return }
    for i in 0..teeth { let a = (i as f32 + 0.5) / teeth as f32 * TAU; k.br(c + vec3(a.cos() * r * 0.86, h + r * 0.1, a.sin() * r * 0.86), vec3(r * 0.34, r * 0.3, r * 0.3), 0.006, Quat::from_rotation_y(-a), SAND.k(1.03)) }
}
/// Four towers, walls, a keep, a moat; a feather and a shell. 0.9 m wide.
fn sand_castle(k: &mut K) {
    k.jit = 0.03; k.put(mound(0.62, 0.05, 3), WET); if k.lod < 2 { k.ring(vec3(0.0, 0.02, 0.0), 0.47, 0.045, 24, SAND.k(0.93)) } let e = 0.27;
    for (i, (x, z)) in [(-e, -e), (e, -e), (e, e), (-e, e)].into_iter().enumerate() { turret(k, vec3(x, 0.03, z), 0.078, [0.25, 0.235, 0.26, 0.21][i], 6) }
    for i in 0..4 { k.at(ry(i as f32 * PI * 0.5), |k| { k.b(vec3(0.0, 0.1, -e), vec3(e * 2.0 - 0.1, 0.14, 0.075), 0.012, SAND.k(0.97)); if k.hi() { for q in [-0.13f32, -0.045, 0.045, 0.13] { k.b(vec3(q, 0.182, -e), vec3(0.045, 0.03, 0.07), 0.006, SAND) } } if i == 0 && k.lod < 2 { k.dome(vec3(0.0, 0.03, -e - 0.034), 0.05, 0.09, 10, s(Mat::Sand, 0x7E6440)) } }) }
    turret(k, vec3(0.02, 0.03, 0.03), 0.12, 0.3, 8); turret(k, vec3(0.02, 0.32, 0.03), 0.07, 0.15, 6); if k.lod > 1 { k.sc(Vec3::ZERO, 0.3, 0.3); return }
    // a driftwood mast with a scrap of cloth, shells along the wall
    k.rod(vec3(0.02, 0.45, 0.03), vec3(0.035, 0.68, 0.03), 0.005, 6, TIMBER_G); let f = sheet(grid(&lin(0.0, 0.11, 3), &lin(0.0, 1.0, 1), 180.0, |u, v| vec3(0.035 + u, 0.67 - v * 0.075 * (1.0 - u * 5.0) - u * 0.25, 0.03 + (u * 40.0).sin() * 0.008))); k.put(f, s(Mat::Fabric, 0xEE6345));
    if k.hi() { for i in 0..9 { let a = i as f32 * 0.7 + 0.3; let c = vec3(a.cos() * 0.43, 0.052, a.sin() * 0.42); k.dome(c, 0.022, 0.014, 8, s(Mat::Plaster, [0xF4E6D2, 0xE9C6B2, 0xD9D3C6][i % 3])) } } k.sc(Vec3::ZERO, 0.3, 0.3)
}
/// What is left when somebody ran through it.
fn sand_heap(k: &mut K) {
    k.jit = 0.05; k.put(mound(0.62, 0.07, 3), WET); for (i, (x, z, a, h)) in [(-0.22f32, -0.2f32, 0.34f32, 0.17f32), (0.2, 0.1, 0.42, 0.2), (-0.1, 0.24, 0.3, 0.13), (0.27, -0.26, 0.2, 0.1)].into_iter().enumerate() { k.put(mound(a * 0.62, h * 0.9, 11 + i as u32).at(vec3(x, 0.03, z)), SAND.k(1.0 - 0.03 * i as f32)) }
    if k.lod < 2 { k.rod(vec3(0.02, 0.17, 0.0), vec3(0.24, 0.15, 0.1), 0.005, 6, TIMBER_G); for i in 0..7 { let a = i as f32 * 2.4; k.put(rough(Vec3::splat(0.05), 0.02, 0.012, 40 + i).at(vec3(a.cos() * 0.46, 0.05, a.sin() * 0.44)), SAND) } }
}
/// Cloth shade on a leaning pole. Tinted gores between cream ones.
fn parasol(k: &mut K) {
    k.sc(Vec3::ZERO, 0.035, 2.1); let n = 8; k.at(rz(-0.13), |k| { k.rod(vec3(0.0, -0.1, 0.0), vec3(0.0, 2.24, 0.0), 0.021, 10, s(Mat::WoodPainted, 0xEDE3CC)); if k.hi() { k.c(vec3(0.0, 1.12, 0.0), 0.028, 0.028, 0.09, 10, 0.004, GALV); k.ball(vec3(0.0, 2.27, 0.0), 0.032, 10, CORAL) }
        let (r, top, low) = (1.24, 2.2, 1.74); let m = if k.hi() { 5 } else { 2 }; let at = move |a: f32, v: f32, sag: f32| { let q = r * v; vec3(a.cos() * q, top - (top - low) * v.powf(1.7) - sag, a.sin() * q) };
        for i in 0..n { let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU); let c = if i % 2 == 0 { CLOTH.tint() } else { CLOTH }; let w = if k.hi() { 4 } else { 2 };
            let g = grid(&lin(0.0, 1.0, w), &lin(0.02, 1.0, m), 180.0, |u, v| { let l = at(a, v, 0.0).lerp(at(b, v, 0.0), u); l - Vec3::Y * (u * PI).sin() * 0.035 * v }); k.put(sheet(g), c);
            if k.lod < 2 { let f = grid(&lin(0.0, 1.0, if k.hi() { 6 } else { 2 }), &[0.0, 1.0], 180.0, |u, v| { let l = at(a, 1.0, 0.0).lerp(at(b, 1.0, 0.0), u); l - Vec3::Y * ((u * PI).sin() * 0.035 + v * (0.06 + 0.07 * (u * PI).sin())) }); k.put(sheet(f), c.k(0.95)) }
            if k.hi() { k.rod(at(a, 0.04, 0.02), at(a, 0.98, 0.012), 0.005, 5, GALV); k.rod(vec3(0.0, 1.62, 0.0), at(a, 0.55, 0.02), 0.004, 5, GALV) } } });
    if k.lod < 2 { k.put(mound(0.26, 0.09, 21), SAND) }
}
/// Towel 0.9 x 1.8 m with broad stripes, one corner thrown over, lies 1 cm above the ground it is tilted to.
fn towel(k: &mut K) {
    let (w, l) = (0.9f32, 1.8f32); let n = if k.hi() { 8 } else { 3 }; for (i, (a, b, tint)) in [(0.0f32, 0.14f32, true), (0.14, 0.24, false), (0.24, 0.76, true), (0.76, 0.86, false), (0.86, 1.0, true)].into_iter().enumerate() {
        let m = grid(&lin(0.0, 1.0, n), &lin(a, b, if k.hi() { 5 } else { 1 }), 180.0, |u, v| { let (x, z) = ((u - 0.5) * w, (0.5 - v) * l); let d = ((x - w * 0.5) + (-z - l * 0.5) + 0.34).max(0.0); let (mut p, y) = (vec3(x, 0.0, z), 0.018 + 0.012 * noise3(vec3(x * 5.0, 1.0, z * 5.0), 7).abs()); if d > 0.0 { p.x -= d * 0.92; p.z += d * 0.92 } p.y = y + (d * 0.4).min(0.024); p });
        let m = if m.verts.first().is_some_and(|q| q.n().y < 0.0) { flipped(m) } else { m }; k.put(sheet(m), if tint { CLOTH.tint() } else { CLOTH.k(if i == 1 { 1.0 } else { 0.97 }) }) }
}
/// Striped cloth on five poles, open side toward -Z. 3.6 m along X.
fn windbreak(k: &mut K) {
    let px_ = [-1.8f32, -0.9, 0.0, 0.9, 1.8]; let z = |x: f32| -0.34 * (x / 1.8) * (x / 1.8); for (i, x) in px_.into_iter().enumerate() { k.rod(vec3(x, -0.1, z(x)), vec3(x + 0.02, 1.24 + [0.03, 0.0, 0.05, -0.02, 0.02][i], z(x)), 0.017, 8, TIMBER_G) }
    for i in 0..4 { let (a, b) = (px_[i], px_[i + 1]); for j in 0..3 { let (u0, u1) = (j as f32 / 3.0, (j + 1) as f32 / 3.0); let m = grid(&lin(u0, u1, if k.hi() { 4 } else { 1 }), &lin(1.0, 0.0, if k.hi() { 4 } else { 1 }), 180.0, |u, v| { let x = lerp(a, b, u); vec3(x, 0.12 + v * 1.02 - (u * PI).sin() * 0.03 * v, lerp(z(a), z(b), u) + (u * PI).sin() * 0.09) }); k.put(sheet(m), if (i * 3 + j) % 2 == 0 { CLOTH.tint() } else { CLOTH }) } }
    k.sb(vec3(0.0, 0.62, -0.12), vec3(3.6, 1.2, 0.3))
}
/// Lookout for the person who watches the swimmers: seat 1.9 m up, ladder at the front, a small roof.
fn lookout_chair(k: &mut K) {
    let w = s(Mat::WoodPainted, 0xEFE6D2); let red = s(Mat::WoodPainted, 0xD9573D); let y = 1.9; k.mir(|k| { k.beam(vec3(0.72, -0.1, -0.7), vec3(0.46, y + 0.55, -0.36), 0.09, 0.09, 0.01, w); k.beam(vec3(0.72, -0.1, 0.7), vec3(0.46, y + 1.72, 0.4), 0.09, 0.09, 0.01, w); k.beam(vec3(0.66, 0.42, -0.62), vec3(0.62, 0.42, 0.62), 0.05, 0.09, 0.008, w.k(0.95)); k.beam(vec3(0.68, 0.3, 0.62), vec3(0.52, y - 0.1, -0.44), 0.04, 0.08, 0.006, w.k(0.93)); k.beam(vec3(0.49, y + 0.5, -0.42), vec3(0.49, y + 0.5, 0.44), 0.06, 0.06, 0.008, red) });
    for i in 0..5 { let u = i as f32 / 4.0; let q = vec3(0.0, 0.3 + u * 1.32, lerp(-0.665, -0.45, u)); k.b(q, vec3(lerp(1.32, 1.1, u), 0.06, 0.09), 0.01, if i % 2 == 0 { w } else { w.k(0.94) }) }
    k.b(vec3(0.0, y, 0.0), vec3(1.14, 0.06, 1.0), 0.01, w.k(0.97)); for i in 0..4 { k.b(vec3(0.0, y + 0.3 + i as f32 * 0.17, 0.41 + i as f32 * 0.004), vec3(0.9, 0.13, 0.035), 0.008, if i == 3 { red } else { w }) } k.b(vec3(0.0, y + 0.22, 0.12), vec3(0.86, 0.06, 0.56), 0.012, red.k(1.05));
    let m = sheet(grid(&lin(-0.72, 0.72, 6), &lin(0.62, -0.75, 4), 180.0, |x, z| vec3(x, y + 1.74 - (z + 0.05) * 0.1 - 0.05 * ((x / 0.72) * (x / 0.72)), z))); k.put(m, CLOTH.tint()); k.mir(|k| k.beam(vec3(0.46, y + 0.5, -0.36), vec3(0.5, y + 1.72, -0.62), 0.05, 0.05, 0.006, w));
    // ring buoy on the side, a flag that tells whether one may swim
    k.at(t(0.67, 1.2, 0.0) * rz(PI * 0.5 + 0.13), |k| { k.ring(Vec3::ZERO, 0.27, 0.06, 20, s(Mat::Plastic, 0xEFE6D2)); for i in 0..4 { let a = i as f32 * PI * 0.5; k.ring(vec3(a.cos() * 0.27, 0.0, a.sin() * 0.27), 0.001, 0.068, 8, CORAL) } }); k.rod(vec3(-0.5, y + 1.6, 0.42), vec3(-0.52, y + 2.9, 0.42), 0.016, 8, w); let f = sheet(grid(&lin(0.0, 0.62, 6), &lin(0.0, 0.4, 3), 180.0, |u, v| vec3(-0.52 - u, y + 2.86 - v - u * 0.12, 0.42 + (u * 9.0).sin() * 0.05))); k.put(f, s(Mat::Fabric, 0xE8A93C));
    k.sb(vec3(0.0, y, 0.0), vec3(1.14, 0.08, 1.0)); k.sramp(vec3(0.0, 0.0, -1.0), vec3(0.0, y + 0.02, -0.44), 1.1, 0.12); k.sb(vec3(0.0, y + 0.6, 0.44), vec3(1.0, 1.1, 0.07)); for x in [-0.6f32, 0.6] { k.sb(vec3(x, 0.95, 0.55), vec3(0.12, 1.9, 0.12)) } for x in [-0.49f32, 0.49] { k.sb(vec3(x, y + 0.4, 0.0), vec3(0.06, 0.45, 0.86)) }
}
/// Two-wheeled cart with a chest of ice under a striped roof. Sells toward -Z.
fn ice_cart(k: &mut K) {
    let b = s(Mat::WoodPainted, 0xF1EADB).tint(); let w = s(Mat::WoodPainted, 0xF0E7D4); k.b(vec3(0.0, 0.72, 0.0), vec3(1.5, 0.56, 0.8), 0.03, b); k.b(vec3(0.0, 1.02, 0.0), vec3(1.6, 0.05, 0.9), 0.012, w); for x in [-0.38f32, 0.38] { k.c(vec3(x, 1.045, 0.05), 0.17, 0.17, 0.03, 18, 0.006, GALV); k.c(vec3(x, 1.075, 0.05), 0.022, 0.03, 0.045, 10, 0.004, BLACK) }
    for i in 0..5 { k.b(vec3(-0.6 + i as f32 * 0.3, 0.72, -0.405), vec3(0.03, 0.5, 0.02), 0.004, w) } k.mark(vec3(0.0, 0.8, -0.418), 0.2, 0.006, CORAL); k.text(vec3(0.0, 0.58, -0.418), "SEA ICE", 0.13, 0.006, INK);
    k.mir(|k| { k.at(t(0.86, 0.4, 0.05) * rz(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.38, 0.028, 26, BLACK); k.ring(Vec3::ZERO, 0.35, 0.016, 24, CREAM); k.c(vec3(0.0, -0.05, 0.0), 0.05, 0.05, 0.1, 12, 0.006, CORAL); for i in 0..5 { let a = i as f32 / 5.0 * PI; let d = vec3(a.cos(), 0.0, a.sin()) * 0.35; k.rod(-d, d, 0.008, 6, CREAM) } }); k.rod(vec3(0.7, 1.04, -0.36), vec3(0.7, 2.12, -0.36), 0.02, 8, w); k.rod(vec3(0.7, 1.04, 0.36), vec3(0.7, 2.2, 0.36), 0.02, 8, w); k.beam(vec3(0.55, 0.62, 0.4), vec3(0.5, 0.86, 1.05), 0.045, 0.045, 0.008, TIMBER) });
    k.rod(vec3(-0.52, 0.86, 1.05), vec3(0.52, 0.86, 1.05), 0.022, 10, TIMBER_D); for i in 0..8 { let x = -0.9 + (i as f32 + 0.5) * 0.225; let c = if i % 2 == 0 { CLOTH.tint() } else { CLOTH }; let top = |x: f32, z: f32| vec3(x, 2.34 - z.abs().powi(2) * 0.35, z); let m = grid(&[x - 0.1125, x + 0.1125], &lin(0.62, -0.62, if k.hi() { 8 } else { 4 }), 180.0, top); k.put(sheet(m), c); if k.lod < 2 { let f = grid(&lin(x - 0.1125, x + 0.1125, 4), &[0.0, 1.0], 180.0, |q, v| vec3(q, 2.205 - v * (0.09 + 0.06 * ((q - x) / 0.1125 * PI * 0.5).cos()), -0.62)); k.put(sheet(f), c.k(0.95)) } }
    k.b(vec3(-0.5, 0.2, 0.28), vec3(0.07, 0.42, 0.07), 0.008, TIMBER_D); k.b(vec3(0.5, 0.2, 0.28), vec3(0.07, 0.42, 0.07), 0.008, TIMBER_D); k.sb(vec3(0.0, 0.62, 0.0), vec3(1.7, 0.86, 0.9)); for x in [-0.7f32, 0.7] { for z in [-0.36f32, 0.36] { k.sc(vec3(x, 1.0, z), 0.025, 1.2) } }
}
/// Net for a ball game, 6 m along X, 2.3 m high.
fn beach_net(k: &mut K) {
    k.mir(|k| { k.rod(vec3(3.0, -0.1, 0.0), vec3(3.0, 2.42, 0.0), 0.04, 10, s(Mat::WoodPainted, 0xD9573D)); for z in [-0.9f32, 0.9] { k.rod(vec3(3.0, 2.3, 0.0), vec3(3.7, 0.02, z), 0.005, 5, CREAM); k.b(vec3(3.7, 0.05, z), vec3(0.04, 0.16, 0.04), 0.006, TIMBER_G) } }); let sag = |x: f32| -0.07 * (1.0 - (x / 3.0) * (x / 3.0));
    for (y, h) in [(2.34f32, 0.06f32), (1.42, 0.04)] { let m = sheet(grid(&lin(-2.97, 2.97, if k.hi() { 12 } else { 4 }), &[h * 0.5, -h * 0.5], 180.0, |x, v| vec3(x, y + v + sag(x), 0.0))); k.put(m, CLOTH) }
    if k.lod < 2 { let c = s(Mat::Fabric, 0x3A4766); let (nx, ny) = if k.hi() { (40, 7) } else { (16, 3) }; let mut m = MeshData::new(); let r = 0.0035 * if k.hi() { 1.0 } else { 1.6 }; for i in 1..nx { let x = -2.97 + 5.94 * i as f32 / nx as f32; m.append(&tube(&[vec3(x, 2.32 + sag(x), 0.0), vec3(x, 1.43 + sag(x), 0.0)], &[r], 3)); } for j in 1..ny { let y = 1.42 + 0.92 * j as f32 / ny as f32; m.append(&tube(&lin(-2.97, 2.97, 6).into_iter().map(|x| vec3(x, y + sag(x), 0.0)).collect::<Vec<_>>(), &[r], 3)); } k.put(m, c) }
    for x in [-3.0f32, 3.0] { k.sc(vec3(x, 0.0, 0.0), 0.05, 2.42) }
}
pub static PROPS: &[Prop] = &[px("bottle", bottle, 0.3, 0.6, false, false), px("tin", tin, 0.2, 0.6, false, false), px("beach_ball", beach_ball, 0.36, 0.6, false, false), px("football", football, 0.22, 0.6, false, false), px("bucket", bucket, 0.3, 0.6, false, false), px("spade", spade, 0.45, 0.6, true, false), px("sand_castle", sand_castle, 0.7, 0.5, true, false), px("sand_heap", sand_heap, 0.7, 0.5, true, false),
    px("parasol", parasol, 1.7, 1.2, false, false), px("towel", towel, 1.0, 0.8, false, false), px("windbreak", windbreak, 1.9, 1.2, true, false), px("lookout_chair", lookout_chair, 2.2, 1.3, true, false), px("ice_cart", ice_cart, 1.6, 1.0, true, false), px("beach_net", beach_net, 3.3, 3.0, true, false)];
