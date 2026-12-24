//! Models of the buried caches: soft ground in four states, the tin, the banded stake and its rag. Origin on the ground.
use crate::models::*;
use pal_core::{math::*, mesh::*, *};
use std::f32::consts::{PI, TAU};

const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; const CREAM: [u8; 3] = [0xE9, 0xDD, 0xC3]; const INK: [u8; 3] = [0x26, 0x34, 0x5A]; const AMBER: [u8; 3] = [0xD9, 0x99, 0x3A];

pub fn register(reg: &mut MeshRegistry) {
    for s in 0..4 { let mut m = soil(s, 30, 11); clods(&mut m, s, 6); let mut l = soil(s, 18, 6); clods(&mut l, s, 4); if s >= 2 { let t = tin(s == 3).rx(if s == 3 { 0.0 } else { -0.35 }).ry(0.35).at(vec3(-0.04, if s == 3 { 0.05 } else { -0.09 }, 0.0)); m.append(&t); l.append(&t.simplified(0.3, 0.03)); }
        let m = m.bake_ao(40, 0.4, true).with(fringe(24)); let l = l.bake_ao(24, 0.4, true).with(fringe(12)); let far = l.simplified(0.35, 0.05); reg.add_lods(NAMES[SOIL + s], vec![(m, 14.0), (l, 45.0), (far, 220.0)], vec![]); }
    let s = stake().bake_ao(40, 0.4, true); let (a, b) = (s.simplified(0.4, 0.02), s.simplified(0.15, 0.06)); reg.add_lods(NAMES[STAKE], vec![(s, 14.0), (a, 45.0), (b, 260.0)], vec![]);
    reg.add_lods(NAMES[RAG], vec![(rag(14, 4), 30.0), (rag(6, 1), 260.0)], vec![]);
}
/// Height of the loose earth: a mound, then a hole that grows, with what was dug out lying around it. Never below the terrain, which would show through.
fn height(p: Vec2, s: usize) -> f32 {
    let a = p.y.atan2(p.x); let r = p.length() / (0.72 + 0.05 * (a * 3.0 + s as f32).sin() + 0.03 * (a * 7.0).sin()); if r >= 1.0 { return -0.12 }
    let mound = 0.23 * (1.0 - r * r).powf(1.5); let ring = |at: f32, w: f32, h: f32| h * (-((r - at) / w).powi(2)).exp(); let bumps = 0.018 * (p.x * 23.0 + s as f32).sin() * (p.y * 19.0).cos() * (1.0 - r);
    let h = match s { 0 => mound, 1 => mound - 0.13 * (-((p - vec2(0.1, 0.05)).length() / 0.2).powi(2)).exp() + ring(0.55, 0.16, 0.03), 2 => ring(0.58, 0.2, 0.18) + 0.03, _ => ring(0.6, 0.17, 0.19) + 0.015 }; (h + bumps).max(0.012) * smoothstep(1.02, 0.6, r) - 0.10 * smoothstep(0.93, 1.0, r)
}
fn soil(s: usize, n: usize, rings: usize) -> MeshData {
    let mut m = MeshData::new(); let at = |r: f32, a: f32| { let p = Vec2::from_angle(a) * 0.8 * r; vec3(p.x, height(p, s), p.y) };
    for i in 0..=rings { let r = i as f32 / rings as f32; for j in 0..=n { let a = j as f32 / n as f32 * TAU; let p = at(r, a); let e = 0.02; let d = |o: Vec2| height(vec2(p.x, p.z) + o, s); let nrm = vec3(d(vec2(-e, 0.0)) - d(vec2(e, 0.0)), e * 2.0, d(vec2(0.0, -e)) - d(vec2(0.0, e))); m.verts.push(Vertex::new(p, nrm.normalize_or(Vec3::Y), vec2(p.x, p.z))) } }
    let w = n as u32 + 1; for i in 0..rings as u32 { for j in 0..n as u32 { let a = i * w + j; m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]) } }
    for t in m.idx.chunks_mut(3) { let p = |k: usize| Vec3::from(m.verts[t[k] as usize].pos); if (p(1) - p(0)).cross(p(2) - p(0)).y < 0.0 { t.swap(1, 2) } }
    // fresh earth is dark and damp where it was turned last
    tone(m.paint(Mat::Dirt, [255; 3]), move |p, _| { let r = vec2(p.x, p.z).length(); mix_rgb([206, 204, 200], [132, 126, 122], if s == 0 { 0.35 + 0.3 * smoothstep(0.6, 0.0, r) } else { smoothstep(0.62, 0.25, r) }) })
}
/// Crumbs of earth that thin out over the grass around the mound.
fn fringe(n: usize) -> MeshData {
    let mut m = MeshData::new(); for j in 0..=n { let a = j as f32 / n as f32 * TAU; for (k, r) in [0.62f32, 1.02].into_iter().enumerate() { let p = Vec2::from_angle(a) * r; m.verts.push(Vertex::new(vec3(p.x, 0.03, p.y), Vec3::Y, vec2(j as f32 / n as f32 * 3.0, k as f32))) } }
    for j in 0..n as u32 { let a = j * 2; m.idx.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]) } m.card_paint(Mat::EdgeSoil, [225, 222, 216], 0)
}
fn clods(m: &mut MeshData, s: usize, seg: u32) {
    let mut g = Rng::new(31 + s as u64); for i in 0..[7, 11, 15, 18][s.min(3)] { let a = g.f() * TAU; let r = 0.4 + 0.45 * g.f() * g.f().sqrt(); let p = Vec2::from_angle(a) * r; let z = g.range(0.018, 0.05); let y = height(p, s).max(0.0) + z * 0.1;
        let c = if i % 4 == 3 { (Mat::Rock, [215, 208, 200]) } else { (Mat::Dirt, mul_rgb([190, 186, 180], g.range(0.75, 1.05))) }; m.append(&sphere(z, seg + 2).displace(z * 0.55, 0.8 / z, i as u32 + 3).smooth_normals(40.0).scaled(vec3(1.0, 0.8, g.range(0.8, 1.3))).rx(g.range(-0.5, 0.5)).ry(g.f() * TAU).paint(c.0, c.1).at(vec3(p.x, y, p.y))); }
}
/// Ink tin with a cream band and lot stripes, corners folded in coral. Open: the lid leans back and a rolled chart looks out.
fn tin(open: bool) -> MeshData {
    let (w, h, d) = (0.44, 0.22, 0.28); let mut m = MeshData::new(); let mut add = |s: Vec3, b: f32, mat: Mat, c: [u8; 3], p: Vec3| { m.append(&bbox(s, b, 1).paint(mat, c).at(p)); };
    // walls and the band around them, four boards each, so that the open tin is hollow
    for (k, z) in [-1.0f32, 1.0].into_iter().enumerate() { add(vec3(w, h, 0.014), 0.005, Mat::MetalPainted, INK, vec3(0.0, h * 0.5, z * d * 0.5)); add(vec3(0.014, h, d), 0.005, Mat::MetalPainted, INK, vec3(z * w * 0.5, h * 0.5, 0.0));
        add(vec3(w + 0.022, 0.075, 0.008), 0.003, Mat::MetalPainted, CREAM, vec3(0.0, 0.1, z * (d * 0.5 + 0.008))); add(vec3(0.008, 0.075, d + 0.022), 0.003, Mat::MetalPainted, CREAM, vec3(z * (w * 0.5 + 0.008), 0.1, 0.0));
        for x in [-1.0f32, 1.0] { add(vec3(0.045, 0.045, 0.045), 0.008, Mat::MetalPainted, CORAL, vec3(x * (w * 0.5 - 0.013), 0.022, z * (d * 0.5 - 0.013))) } let _ = k; }
    add(vec3(w, 0.014, d), 0.005, Mat::MetalPainted, INK, vec3(0.0, 0.01, 0.0)); for k in 0..3 { add(vec3(0.02, 0.05, 0.006), 0.002, Mat::MetalPainted, if k == 2 { CORAL } else { INK }, vec3(-0.14 + k as f32 * 0.035, 0.1, -d * 0.5 - 0.013)) }
    if open { add(vec3(w - 0.03, 0.03, d - 0.03), 0.01, Mat::Fabric, [176, 152, 112], Vec3::Y * 0.05); let roll = vec3(0.02, 0.16, 0.02);
        m.append(&tube(&[vec3(-0.17, 0.0, 0.0), vec3(0.17, 0.0, 0.0)], &[0.032], 12).paint(Mat::Fabric, CREAM).ry(0.35).at(roll)); m.append(&lathe(&[vec2(0.034, -0.012), vec2(0.037, -0.012), vec2(0.037, 0.012), vec2(0.034, 0.012)], 14).paint(Mat::Fabric, CORAL).rz(PI * 0.5).ry(0.35).at(roll)); }
    let lid = bbox(vec3(w + 0.02, 0.045, d + 0.02), 0.012, 2).paint(Mat::MetalPainted, mul_rgb(INK, 1.12)).with(tube(&[vec3(-0.08, 0.02, 0.0), vec3(-0.07, 0.055, 0.0), vec3(0.07, 0.055, 0.0), vec3(0.08, 0.02, 0.0)], &[0.008], 8).paint(Mat::MetalBare, [200, 200, 205])).with(bbox(vec3(0.05, 0.06, 0.012), 0.004, 1).paint(Mat::MetalPainted, AMBER).at(vec3(0.0, -0.012, -d * 0.5 - 0.016)));
    m.with(if open { lid.at(vec3(0.0, 0.0, -d * 0.5)).rx(1.9).at(vec3(0.0, h, d * 0.5)) } else { lid.at(Vec3::Y * (h + 0.012)) })
}
/// Surveyor's stake, 1.35 m, banded for ranging, with a clipped lot plate on its front. Drawn leaning.
fn stake() -> MeshData {
    let mut m = MeshData::new(); let mut y = -0.1; for (k, h) in [0.42f32, 0.2, 0.2, 0.2, 0.2].iter().enumerate() { let c = if k == 0 { [178, 146, 108] } else if k % 2 == 1 { CORAL } else { CREAM }; let w = 0.058 - k as f32 * 0.0008; m.append(&grain(bbox(vec3(w, *h, w), 0.006, 1)).paint(if k == 0 { Mat::WoodRough } else { Mat::WoodPainted }, c).at(Vec3::Y * (y + h * 0.5))); y += h; }
    m.append(&cylinder(0.04, 0.012, 0.13, 4, 0.002).ry(PI * 0.25).paint(Mat::WoodPainted, CORAL).at(Vec3::Y * (y - 0.004)));
    let q = [vec2(-0.11, -0.075), vec2(0.11, -0.075), vec2(0.11, 0.035), vec2(0.07, 0.075), vec2(-0.11, 0.075)]; m.append(&extrude(&q, 0.012, 0.003).ry(PI).paint(Mat::MetalPainted, INK).at(vec3(0.0, 0.86, -0.036)));
    for (i, w) in [0.1f32, 0.065].into_iter().enumerate() { m.append(&bbox(vec3(w, 0.016, 0.006), 0.002, 1).paint(Mat::MetalPainted, CREAM).at(vec3(0.075 - w * 0.5, 0.88 - i as f32 * 0.036, -0.044))); }
    m.append(&sphere(0.013, 8).paint(Mat::MetalPainted, AMBER).at(vec3(-0.06, 0.83, -0.043)));
    // the knot of the rag
    m.append(&tube(&(0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; vec3(a.cos() * 0.042, 1.08 + 0.008 * (a * 2.0).sin(), a.sin() * 0.042) }).collect::<Vec<_>>(), &[0.014], 7).paint(Mat::Fabric, CORAL)); m
}
/// Torn strip of coral cloth along +Z from the knot, seen from both sides.
fn rag(n: usize, k: usize) -> MeshData {
    let mut m = MeshData::new(); for side in [1.0f32, -1.0] { let o = m.verts.len() as u32; for i in 0..=n { let t = i as f32 / n as f32; for j in 0..=k { let s = j as f32 / k as f32 - 0.5; let w = lerp(0.035, 0.19, smoothstep(0.0, 0.55, t)) * (1.0 - 0.12 * t); let torn = if i == n { 0.05 * (j as f32 * 2.3).sin() } else { 0.0 };
            let x = 0.035 * (t * 7.5 + s * 0.8).sin() * t + side * 0.0012; let dx = 0.035 * 7.5 / 0.46 * (t * 7.5 + s * 0.8).cos() * t; m.verts.push(Vertex::new(vec3(x, s * w, t * 0.46 + torn), vec3(1.0, 0.0, -dx).normalize() * side, vec2(t * 0.46, s * w))) } }
        let q = k as u32 + 1; for i in 0..n as u32 { for j in 0..k as u32 { let a = o + i * q + j; m.idx.extend([a, a + 1, a + q, a + 1, a + q + 1, a + q]) } } }
    for t in m.idx.chunks_mut(3) { let p = |k: usize| Vec3::from(m.verts[t[k] as usize].pos); if (p(1) - p(0)).cross(p(2) - p(0)).dot(m.verts[t[0] as usize].n()) < 0.0 { t.swap(1, 2) } }
    tone(m.paint(Mat::Fabric, CORAL), |p, _| mix_rgb(CORAL, [205, 96, 72], saturate(p.z * 2.0)))
}
