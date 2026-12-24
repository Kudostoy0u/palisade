//! Models of what throws people: a trampoline of salvaged pipe with a laced tarpaulin, at rest and pushed down, and the wet rocks round a blowhole.
use crate::{launch::{rule_of, Spring}, models::*};
use pal_core::{math::*, mesh::*, *};
use std::f32::consts::{PI, TAU};

const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; const CREAM: [u8; 3] = [0xE9, 0xDD, 0xC3]; const INK: [u8; 3] = [0x26, 0x34, 0x5A]; const FOOT: [u8; 3] = [0x2A, 0x2C, 0x34];

pub fn register(reg: &mut MeshRegistry) {
    for k in 0..2 { let m = trampoline(k == 1).bake_ao(48, 0.5, true); let (a, b) = (m.simplified(0.45, 0.02), m.simplified(0.18, 0.06)); reg.add_lods(NAMES[TRAMPOLINE + k], vec![(m, 18.0), (a, 55.0), (b, 280.0)], vec![]); }
    let m = blowhole().bake_ao(48, 0.7, true); let (a, b) = (m.simplified(0.4, 0.03), m.simplified(0.15, 0.08)); reg.add_lods(NAMES[BLOWHOLE], vec![(m, 20.0), (a, 60.0), (b, 280.0)], vec![]);
}
fn trampoline(down: bool) -> MeshData {
    let r = rule_of(Spring::Trampoline); let (w, d, y) = (r.half.x + 0.08, r.half.y + 0.08, r.top); let mut m = MeshData::new(); let mut g = Rng::new(17);
    // frame: a rounded ring of pipe, clamped where two lengths meet, on six splayed legs
    let c = 0.32; let mut ring = vec![]; for (i, (sx, sz)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() { for k in 0..=5 { let a = (i as f32 + k as f32 / 5.0) * PI * 0.5; ring.push(vec3(sx * (w - c) + a.cos() * c, y, sz * (d - c) + a.sin() * c)) } } ring.push(ring[0]);
    m.append(&tube(&ring, &[0.036], 10).paint(Mat::MetalPainted, INK));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let top = vec3(x * (w - 0.1), y - 0.01, z * (d - 0.1)); let foot = vec3(x * (w + 0.06), 0.02, z * (d + 0.06)); m.append(&tube(&[top, foot], &[0.03], 8).paint(Mat::MetalPainted, CORAL)); m.append(&cylinder(0.085, 0.07, 0.04, 14, 0.008).paint(Mat::Rubber, FOOT).at(foot.with_y(0.0)));
        m.append(&bbox(vec3(0.11, 0.1, 0.11), 0.02, 2).paint(Mat::MetalBare, [186, 188, 196]).at(top)); }
    for s in [-1.0f32, 1.0] { m.append(&tube(&[vec3(0.0, y, s * d), vec3(0.0, 0.02, s * (d + 0.05))], &[0.028], 8).paint(Mat::MetalPainted, CORAL)); m.append(&cylinder(0.075, 0.065, 0.035, 12, 0.006).paint(Mat::Rubber, FOOT).at(vec3(0.0, 0.0, s * (d + 0.05))));
        m.append(&tube(&[vec3(-w + 0.12, y * 0.42, s * (d + 0.02)), vec3(w - 0.12, y * 0.42, s * (d + 0.02))], &[0.02], 8).paint(Mat::MetalBare, [176, 178, 186]));
        for x in [-0.72f32, 0.72] { m.append(&lathe(&[vec2(0.03, -0.045), vec2(0.052, -0.045), vec2(0.052, 0.045), vec2(0.03, 0.045)], 12).paint(Mat::MetalBare, [196, 192, 184]).rz(PI * 0.5).at(vec3(x, y, s * d))); } }
    // the tarpaulin: striped, patched, sagging a little, or pushed down
    let (tw, td) = (w - 0.17, d - 0.17); let n = (30usize, 22usize); let sag = if down { 0.34 } else { 0.035 };
    let f = |u: f32, v: f32| { let e = (1.0 - u.powi(4)) * (1.0 - v.powi(4)); let e = if down { e.max(0.0).powf(1.6) } else { e }; y + 0.012 - sag * e + 0.006 * ((u * 9.0).sin() * (v * 7.0).cos()) * (1.0 - u * u) };
    // every square has its own corners, so that stripes, hem and patches keep sharp edges
    for side in [1.0f32, -1.0] { let mut q = MeshData::new(); let mut col = vec![];
        for j in 0..n.1 { for i in 0..n.0 { let hem = i == 0 || j == 0 || i == n.0 - 1 || j == n.1 - 1; let patch = (5..9).contains(&i) && (13..17).contains(&j) || (20..25).contains(&i) && (4..7).contains(&j);
            let c = if hem { INK } else if patch { if i < 12 { [0x4F, 0x9E, 0xA0] } else { [0xD9, 0x99, 0x3A] } } else if (i / 6) % 2 == 0 { CORAL } else { CREAM }; let b = q.verts.len() as u32; let up = if patch { 0.004 } else { 0.0 };
            for (a, d) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (u, v) = ((i + a) as f32 / n.0 as f32 * 2.0 - 1.0, (j + d) as f32 / n.1 as f32 * 2.0 - 1.0); let e = 0.02; let nrm = vec3((f(u - e, v) - f(u + e, v)) / (2.0 * e * tw), 1.0, (f(u, v - e) - f(u, v + e)) / (2.0 * e * td)).normalize_or(Vec3::Y);
                // scalloped between the eyelets
                let k = 1.0 - 0.022 * (1.0 - (u * 7.0 * PI * 0.5).cos().abs()) * v.abs().powi(8); q.verts.push(Vertex::new(vec3(u * tw, f(u, v) + if side < 0.0 { -0.008 } else { up }, v * td * k), nrm * side, vec2(u * tw, v * td)));
                let worn = 0.84 + 0.16 * smoothstep(0.1, 0.8, vec2(u, v).length()) - 0.08 * noise3(vec3(u * 5.0, 0.0, v * 5.0), 7).abs(); col.push(mul_rgb(c, worn)) }
            if side > 0.0 { q.idx.extend([b, b + 2, b + 1, b + 1, b + 2, b + 3]) } else { q.idx.extend([b, b + 1, b + 2, b + 1, b + 3, b + 2]) } } }
        let mut q = q.paint(Mat::Fabric, [255; 3]); for (v, c) in q.verts.iter_mut().zip(col) { v.col = [c[0], c[1], c[2], v.col[3]] } m.append(&q); }
    // stitches round the patches, and the lacing
    for (x0, x1, z0, z1) in [(5.0f32, 9.0f32, 13.0f32, 17.0f32), (20.0, 25.0, 4.0, 7.0)] { let at = |i: f32, j: f32| { let (u, v) = (i / n.0 as f32 * 2.0 - 1.0, j / n.1 as f32 * 2.0 - 1.0); vec3(u * tw, f(u, v) + 0.006, v * td) };
        for k in 0..8 { let t = (k as f32 + 0.5) / 8.0; for (a, b) in [(at(x0 + (x1 - x0) * t, z0 - 0.2), at(x0 + (x1 - x0) * t + 0.12, z0 + 0.35)), (at(x0 + (x1 - x0) * t, z1 + 0.2), at(x0 + (x1 - x0) * t + 0.12, z1 - 0.35)), (at(x0 - 0.2, z0 + (z1 - z0) * t), at(x0 + 0.35, z0 + (z1 - z0) * t + 0.12)), (at(x1 + 0.2, z0 + (z1 - z0) * t), at(x1 - 0.35, z0 + (z1 - z0) * t + 0.12))] { m.append(&tube(&[a, b], &[0.004], 4).paint(Mat::Fabric, [236, 228, 206])); } } }
    let mut lace = |a: Vec3, b: Vec3| { let mid = (a + b) * 0.5 + Vec3::Y * g.range(0.004, 0.014); m.append(&tube(&[a, mid, b], &[0.0085], 5).paint(Mat::Fabric, [232, 222, 196])); m.append(&cylinder(0.02, 0.018, 0.008, 8, 0.0).paint(Mat::MetalBare, [214, 186, 120]).at(a - Vec3::Y * 0.002)); };
    for k in 0..14 { let t = (k as f32 + 0.5) / 14.0 * 2.0 - 1.0; for s in [-1.0f32, 1.0] { lace(vec3(t * (tw - 0.1), y + 0.02, s * (td - 0.045)), vec3(t * (tw - 0.1) + 0.05, y + 0.02, s * d)) } }
    for k in 0..10 { let t = (k as f32 + 0.5) / 10.0 * 2.0 - 1.0; for s in [-1.0f32, 1.0] { lace(vec3(s * (tw - 0.045), y + 0.02, t * (td - 0.1)), vec3(s * w, y + 0.02, t * (td - 0.1) + 0.05)) } } m
}
/// A dark throat in a low collar of worn, wet rock, white with salt outside. Somebody has laid a grating over it, so nobody falls in.
fn blowhole() -> MeshData {
    let (n, k) = (56usize, 22usize); let mut m = MeshData::new();
    let prof = |t: f32, a: f32| -> Vec2 { let j = 1.0 + 0.09 * (a * 3.0 + 1.0).sin() + 0.05 * (a * 7.0).cos() + 0.03 * (a * 13.0 + 2.0).sin(); // inside out: throat, lip, slope into the ground
        let (r, y) = if t < 0.3 { let u = t / 0.3; (0.40 + 0.16 * u * u, 0.03 + 0.37 * u.powf(0.7)) } else { let u = (t - 0.3) / 0.7; let step = 0.035 * ((u * 14.0 + (a * 5.0).sin()).sin()); (0.56 + 1.45 * u, 0.40 * (1.0 - smoothstep(0.0, 0.78, u)) * (1.0 + 0.25 * (a * 4.0 + 1.0).sin()) + step * (1.0 - u) - 0.55 * smoothstep(0.7, 1.0, u)) }; vec2(r * j, y) };
    for i in 0..=k { let t = i as f32 / k as f32; for q in 0..=n { let a = q as f32 / n as f32 * TAU; let p = prof(t, a); m.verts.push(Vertex::new(vec3(a.cos() * p.x, p.y, a.sin() * p.x), Vec3::Y, vec2(a * 0.9, t * 2.0))) } }
    let w = n as u32 + 1; for i in 0..k as u32 { for q in 0..n as u32 { let a = i * w + q; m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]) } }
    let m = m.displace(0.055, 3.4, 5).smooth_normals(34.0); let wet = [52, 60, 66];
    let mut m = tone(m.paint(Mat::Rock, [255; 3]), |p, _| { let r = rad(p) + 0.22 * noise3(p * 3.0, 4); let c = mix_rgb(wet, [150, 152, 150], smoothstep(0.75, 1.15, r)); let c = mix_rgb(c, [226, 222, 208], smoothstep(1.15, 1.6, r) * 0.8); if rad(p) < 0.5 { mix_rgb([14, 18, 24], c, smoothstep(0.05, 0.4, p.y)) } else { c } });
    m.append(&cylinder(0.5, 0.5, 0.02, 24, 0.0).paint(Mat::Glass, [18, 40, 48]).at(Vec3::Y * 0.05));
    // grating of old rebar, lashed to four pegs
    let rust = [126, 70, 44]; for i in 0..6 { let x = (i as f32 - 2.5) * 0.19; let l = (0.72f32 * 0.72 - x * x).max(0.05).sqrt(); m.append(&tube(&[vec3(x, 0.44, -l), vec3(x, 0.435 + 0.012 * (i as f32 * 2.3).sin(), 0.0), vec3(x, 0.44, l)], &[0.017], 7).paint(Mat::MetalBare, mul_rgb(rust, 0.85 + 0.05 * i as f32))); }
    for z in [-0.34f32, 0.0, 0.34] { let l = (0.72f32 * 0.72 - z * z).sqrt(); m.append(&tube(&[vec3(-l, 0.465, z), vec3(l, 0.465, z)], &[0.015], 7).paint(Mat::MetalBare, rust)); }
    for i in 0..4 { let a = i as f32 * PI * 0.5 + 0.6; let p = vec3(a.cos() * 0.86, 0.12, a.sin() * 0.86); m.append(&tube(&[p, p + Vec3::Y * 0.42 + p.with_y(0.0) * 0.1], &[0.024], 8).paint(Mat::MetalBare, [150, 146, 140])); let q = p + Vec3::Y * 0.32; let e = vec3(a.cos() * 0.66, 0.45, a.sin() * 0.66); for d in [-0.012f32, 0.012] { m.append(&tube(&[q + Vec3::Y * d, (q + e) * 0.5 - Vec3::Y * 0.015, e + Vec3::Y * d], &[0.009], 5).paint(Mat::Fabric, CORAL)); } }
    let mut g = Rng::new(23); for i in 0..13 { let a = i as f32 / 13.0 * TAU + g.range(-0.2, 0.2); let r = g.range(1.05, 1.6); let z = g.range(0.12, 0.3); m.append(&sphere(z, 16).displace(z * 0.3, 1.3 / z, i + 40).smooth_normals(44.0).scaled(vec3(1.0, 0.62, g.range(0.8, 1.3))).ry(g.f() * TAU).paint(Mat::Rock, mix_rgb([116, 120, 120], [212, 208, 196], g.f())).at(vec3(a.cos() * r, 0.03, a.sin() * r))); } m
}
