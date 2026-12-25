//! Models around fishing: the rack for two rods, the float, foam, and the marks of a cast. Rod and fish are made in pal_gear (`fish.rs`).
use crate::models::*;
use pal_core::{math::*, mesh::*, *};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; const CREAM: [u8; 3] = [0xE9, 0xDD, 0xC3]; const INK: [u8; 3] = [0x26, 0x34, 0x5A]; const AMBER: [u8; 3] = [0xD9, 0x99, 0x3A];
const PLANK: [u8; 3] = [0xC2, 0xA0, 0x78]; const RUBBER: [u8; 3] = [0x2A, 0x2C, 0x34];

pub fn register(reg: &mut MeshRegistry) {
    let m = rack().bake_ao(48, 0.6, true); let (a, b) = (m.simplified(0.45, 0.02), m.simplified(0.15, 0.06)); reg.add_lods(NAMES[RACK_MESH], vec![(m, 16.0), (a, 50.0), (b, 260.0)], vec![]);
    let l = lure(); let far = l.simplified(0.3, 0.05); reg.add_lods(NAMES[LURE], vec![(l, 12.0), (far, 90.0)], vec![]);
    reg.add_lods(NAMES[CORD], vec![(cord(8, true), 14.0), (cord(4, true), 200.0)], vec![]); reg.add_lods(NAMES[STRING], vec![(cord(5, false), 9.0), (cord(4, false), 90.0)], vec![]);
    reg.add_lods(NAMES[FOAM], vec![(foam(9, 0.022), 40.0), (foam(5, 0.035), 220.0)], vec![]);
    reg.add_lods(NAMES[BEAD], vec![(sphere(0.035, 8).paint(Mat::Plastic, CREAM).emissive(170), 200.0)], vec![]);
    for (k, c) in [(RING, AMBER), (RING_NO, CORAL)] { reg.add_lods(NAMES[k], vec![(ring(c), 200.0)], vec![]); }
}
/// Rack for two rods: posts and rails of driftwood boards, clipped sign with a fish mark, a tackle crate at the foot. Front to -Z.
fn rack() -> MeshData {
    let mut g = Rng::new(8); let mut m = MeshData::new(); let mut wood = |s: Vec3, k: f32| grain(bbox(s, 0.014, 1)).paint(Mat::WoodRough, mul_rgb(PLANK, k * g.range(0.93, 1.05)));
    for x in [-0.68f32, 0.68] { m.append(&wood(vec3(0.12, 1.42, 0.12), 0.8).at(vec3(x, 0.63, 0.06))); m.append(&wood(vec3(0.09, 0.72, 0.07), 0.72).rx(-0.55).at(vec3(x, 0.28, 0.22))); m.append(&bbox(vec3(0.135, 0.05, 0.135), 0.01, 1).paint(Mat::MetalPainted, INK).at(vec3(x, 1.34, 0.06))); }
    for (y, h) in [(1.12f32, 0.15f32), (0.3, 0.17)] { m.append(&wood(vec3(1.62, h, 0.06), 1.0).at(vec3(0.0, y, -0.03))); } m.append(&wood(vec3(1.5, 0.05, 0.3), 0.9).at(vec3(0.0, 0.1, -0.12)));
    for x in [-0.46f32, 0.46] { for s in [-1.0f32, 1.0] { m.append(&tube(&[vec3(x + s * 0.036, 1.12, -0.05), vec3(x + s * 0.036, 1.12, -0.13), vec3(x + s * 0.03, 1.15, -0.165)], &[0.011], 7).paint(Mat::Rubber, RUBBER)); } m.append(&lathe(&[vec2(0.034, 0.0), vec2(0.044, 0.0), vec2(0.044, 0.05), vec2(0.034, 0.05), vec2(0.034, 0.0)], 14).paint(Mat::MetalPainted, INK).at(vec3(x, 0.12, -0.13))); }
    for x in [-0.2f32, 0.2] { m.append(&wood(vec3(0.07, 0.62, 0.04), 0.78).at(vec3(x, 1.33, 0.075))); }
    // sign: ink board, cream fish of two strokes, coral edge
    let q = [vec2(-0.36, -0.13), vec2(0.36, -0.13), vec2(0.36, 0.05), vec2(0.27, 0.14), vec2(-0.36, 0.14)]; m.append(&extrude(&q.map(|p| p * 1.07), 0.03, 0.006).ry(PI).paint(Mat::MetalPainted, CORAL).at(vec3(0.0, 1.5, 0.045))); m.append(&extrude(&q, 0.03, 0.005).ry(PI).paint(Mat::MetalPainted, INK).at(vec3(0.0, 1.5, 0.028)));
    let mut mark = vec![]; for i in 0..=10 { let t = i as f32 / 10.0; mark.push(vec2(-0.2 + 0.3 * t, 0.075 * (PI * t.powf(0.75)).sin())) } mark.extend([vec2(0.21, 0.07), vec2(0.17, 0.0), vec2(0.21, -0.07)]); for i in (1..=9).rev() { let t = i as f32 / 10.0; mark.push(vec2(-0.2 + 0.3 * t, -0.075 * (PI * t.powf(0.75)).sin())) }
    m.append(&extrude(&mark, 0.012, 0.003).ry(PI).paint(Mat::MetalPainted, CREAM).at(vec3(0.0, 1.505, 0.01))); m.append(&sphere(0.013, 8).paint(Mat::MetalPainted, INK).at(vec3(0.13, 1.525, 0.002)));
    // tackle crate with floats in it, a coil of line
    let c = vec3(0.98, 0.0, -0.02); for (s, p) in [(vec3(0.36, 0.2, 0.03), vec3(0.0, 0.12, -0.14)), (vec3(0.36, 0.2, 0.03), vec3(0.0, 0.12, 0.14)), (vec3(0.03, 0.2, 0.25), vec3(-0.165, 0.12, 0.0)), (vec3(0.03, 0.2, 0.25), vec3(0.165, 0.12, 0.0)), (vec3(0.36, 0.03, 0.3), vec3(0.0, 0.035, 0.0))] { m.append(&wood(s, 0.95).at(c + p)); }
    for (x, z, k) in [(-0.09f32, 0.05f32, 0usize), (0.05, -0.05, 1), (0.1, 0.07, 0), (-0.03, -0.07, 0)] { m.append(&lure().scaled(Vec3::splat(1.35)).rz(0.5 + k as f32).ry(x * 30.0).at(c + vec3(x, 0.2, z))); }
    let coil: Vec<Vec3> = (0..=60).map(|i| { let a = i as f32 / 60.0 * TAU * 3.0; vec3(a.cos() * (0.13 + 0.006 * (a * 0.7).sin()), 0.02 + i as f32 * 0.0008, a.sin() * 0.13) }).collect(); m.append(&tube(&coil, &[0.012], 6).paint(Mat::Fabric, [214, 200, 168]).at(vec3(-0.98, 0.0, -0.1))); m
}
/// Float: coral below, cream band, ink cap with a stick, sits in the water at y = 0.
fn lure() -> MeshData {
    let p = [vec2(0.0, -0.05), vec2(0.008, -0.05), vec2(0.024, -0.034), vec2(0.036, -0.01), vec2(0.037, 0.008), vec2(0.03, 0.03), vec2(0.014, 0.046), vec2(0.0, 0.049)]; let m = tone(lathe(&p, 16).paint(Mat::Plastic, [255; 3]), |p, _| if p.y > 0.022 { INK } else if p.y > -0.006 { CREAM } else { CORAL });
    m.with(cylinder(0.005, 0.0035, 0.075, 7, 0.001).paint(Mat::Plastic, CREAM).at(Vec3::Y * 0.045)).with(sphere(0.011, 8).paint(Mat::Plastic, CORAL).emissive(90).at(Vec3::Y * 0.124))
}
/// Broken ring of foam, radius 1, flat on the water.
fn foam(n: usize, w: f32) -> MeshData {
    let mut m = MeshData::new(); let arcs = [(0.1f32, 1.25f32), (1.75, 0.8), (3.0, 1.5), (4.95, 0.95)];
    for (a0, l) in arcs { let o = m.verts.len() as u32; for i in 0..=n { let t = i as f32 / n as f32; let a = a0 + l * t; let k = w * (PI * t).sin().max(0.04); let r = 1.0 + 0.02 * (a * 3.0).sin(); for s in [-1.0f32, 1.0] { let mut v = Vertex::new(vec3(a.cos(), 0.0, a.sin()) * (r + s * k), Vec3::Y, vec2(t, s * 0.02)); v.col = [240, 250, 250, 255]; m.verts.push(v) } } for i in 0..n as u32 { let a = o + i * 2; m.idx.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]) } }
    up(mat(m, Mat::Plastic))
}
fn ring(c: [u8; 3]) -> MeshData {
    // the dark edge lies a little lower than the ring itself
    let mut m = arcs(0.3, 0.36, 0.18).paint(Mat::Plastic, c).emissive(190); m.append(&arcs(0.276, 0.384, 0.12).paint(Mat::Plastic, [30, 22, 30]).at(Vec3::Y * -0.012)); m
}
/// Four arcs from radius `from` to `to`, each `gap` short of its quarter at both ends.
fn arcs(from: f32, to: f32, gap: f32) -> MeshData {
    let mut m = MeshData::new(); for q in 0..4 { let a0 = q as f32 * FRAC_PI_2 + gap; let o = m.verts.len() as u32; for i in 0..=8 { let a = a0 + (FRAC_PI_2 - gap * 2.0) * i as f32 / 8.0; for r in [from, to] { m.verts.push(Vertex::new(vec3(a.cos(), 0.0, a.sin()) * r, Vec3::Y, vec2(a, r))) } } for i in 0..8u32 { let a = o + i * 2; m.idx.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]) } }
    up(m)
}
/// Half a metre of grappler cord, `crate::grapple::THICK` across: light, inside a dark shell turned inside out, so that a dark edge runs along both sides from wherever one looks.
fn cord(n: u32, marks: bool) -> MeshData {
    let r = crate::grapple::THICK * 0.5; let way = [Vec3::ZERO, vec3(0.0, 0.0, 0.5)]; let mut m = tube(&way, &[r * 0.68], n).paint(Mat::Fabric, [246, 226, 178]).emissive(40);
    // coral marks, so that one sees it run out and come in
    if marks { m.append(&tube(&[vec3(0.0, 0.0, 0.36), vec3(0.0, 0.0, 0.48)], &[r * 0.8], n).paint(Mat::Fabric, CORAL).emissive(40)); }
    let mut shell = tube(&way, &[r], n).paint(Mat::Fabric, [44, 26, 24]); for t in shell.idx.chunks_exact_mut(3) { t.swap(1, 2) } m.append(&shell); m
}
/// Flat things face the sky.
fn up(mut m: MeshData) -> MeshData { for t in m.idx.chunks_mut(3) { let p = |k: usize| Vec3::from(m.verts[t[k] as usize].pos); if (p(1) - p(0)).cross(p(2) - p(0)).y < 0.0 { t.swap(1, 2) } } m }
