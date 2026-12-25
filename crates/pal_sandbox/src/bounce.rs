//! Models of what throws people: a trampoline of salvaged pipe with a laced tarpaulin, in as many shapes as it swings through, and the wet rocks round a blowhole.
use crate::{launch::{rule_of, Spring}, models::*};
use pal_core::{math::*, mesh::*, *};
use std::f32::consts::{PI, TAU};

const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; const ROPE: [u8; 3] = [226, 214, 186]; const CREAM: [u8; 3] = [0xE9, 0xDD, 0xC3]; const INK: [u8; 3] = [0x26, 0x34, 0x5A]; const FOOT: [u8; 3] = [0x2A, 0x2C, 0x34];

pub fn register(reg: &mut MeshRegistry) {
    // built three times and not thinned out: thinning takes the thin pipe away
    let m = |far| frame(far).bake_ao(48, 0.5, true); reg.add_lods(NAMES[TRAMPOLINE], vec![(m(0), 18.0), (m(1), 55.0), (m(2), 280.0)], vec![]);
    for (k, sag) in SAGS.iter().enumerate() { reg.add_lods(NAMES[cloth_mesh(k)], vec![(cloth(*sag, 0), 18.0), (cloth(*sag, 1), 55.0), (cloth(*sag, 2), 280.0)], vec![]); }
    // rock can be thinned out, the rope cannot
    let m = blowhole().bake_ao(48, 0.7, true); let with = |mut rock: MeshData, far| { rock.append(&rope_round(far)); rock.append(&wet(far)); rock }; let (a, b) = (m.simplified(0.4, 0.03), m.simplified(0.15, 0.08)); reg.add_lods(NAMES[BLOWHOLE], vec![(with(m, 0), 20.0), (with(a, 1), 60.0), (with(b, 2), 280.0)], vec![]);
}
/// How deep the middle of the cloth hangs, metres; below zero it stands up over the frame. Close together round the place where it comes to rest.
const SAGS: [f32; 13] = [-0.14, -0.09, -0.05, -0.015, 0.01, REST, 0.06, 0.085, 0.12, 0.17, 0.23, 0.30, 0.375];
const REST: f32 = 0.035;
/// Seconds until it hangs still.
pub(crate) const SWING: f32 = 0.9;
/// The mesh for a cloth that threw somebody `t` seconds ago: down as far as it goes, up over the frame, and out in three swings.
pub(crate) fn cloth_at(t: f32) -> usize { let sag = if t >= SWING { REST } else { REST + 0.34 * (-4.5 * t).exp() * (TAU * 3.2 * t).cos() * smoothstep(SWING, SWING * 0.7, t) }; let k = (0..SAGS.len()).min_by(|a, b| (SAGS[*a] - sag).abs().total_cmp(&(SAGS[*b] - sag).abs())).unwrap_or(5); cloth_mesh(k) }
/// The pipe, the legs and the lacing; `far` = 0 near, 1 middle, 2 far away and without lacing.
fn frame(far: usize) -> MeshData {
    let (ring_n, pipe_n, foot_n) = [(10, 8, 14), (6, 5, 8), (5, 4, 6)][far];
    let r = rule_of(Spring::Trampoline); let (w, d, y) = (r.half.x + 0.08, r.half.y + 0.08, r.top); let mut m = MeshData::new(); let mut g = Rng::new(17);
    // frame: a rounded ring of pipe, clamped where two lengths meet, on six splayed legs
    let c = 0.32; let mut ring = vec![]; for (i, (sx, sz)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() { for k in 0..=5 { let a = (i as f32 + k as f32 / 5.0) * PI * 0.5; ring.push(vec3(sx * (w - c) + a.cos() * c, y, sz * (d - c) + a.sin() * c)) } } ring.push(ring[0]);
    m.append(&tube(&ring, &[0.036], ring_n).paint(Mat::MetalPainted, INK));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let top = vec3(x * (w - 0.1), y - 0.01, z * (d - 0.1)); let foot = vec3(x * (w + 0.06), 0.02, z * (d + 0.06)); m.append(&tube(&[top, foot], &[0.03], pipe_n).paint(Mat::MetalPainted, CORAL)); m.append(&cylinder(0.085, 0.07, 0.04, foot_n, if far == 0 { 0.008 } else { 0.0 }).paint(Mat::Rubber, FOOT).at(foot.with_y(0.0)));
        m.append(&bbox(vec3(0.11, 0.1, 0.11), if far == 0 { 0.02 } else { 0.0 }, if far == 0 { 2 } else { 1 }).paint(Mat::MetalBare, [186, 188, 196]).at(top)); }
    for s in [-1.0f32, 1.0] { m.append(&tube(&[vec3(0.0, y, s * d), vec3(0.0, 0.02, s * (d + 0.05))], &[0.028], pipe_n).paint(Mat::MetalPainted, CORAL)); m.append(&cylinder(0.075, 0.065, 0.035, foot_n, if far == 0 { 0.006 } else { 0.0 }).paint(Mat::Rubber, FOOT).at(vec3(0.0, 0.0, s * (d + 0.05))));
        m.append(&tube(&[vec3(-w + 0.12, y * 0.42, s * (d + 0.02)), vec3(w - 0.12, y * 0.42, s * (d + 0.02))], &[0.02], pipe_n).paint(Mat::MetalBare, [176, 178, 186]));
        for x in [-0.72f32, 0.72] { m.append(&lathe(&[vec2(0.03, -0.045), vec2(0.052, -0.045), vec2(0.052, 0.045), vec2(0.03, 0.045)], foot_n).paint(Mat::MetalBare, [196, 192, 184]).rz(PI * 0.5).at(vec3(x, y, s * d))); } }
    if far == 2 { return m } let (tw, td) = (w - 0.17, d - 0.17);
    let mut lace = |a: Vec3, b: Vec3| { let mid = (a + b) * 0.5 + Vec3::Y * g.range(0.004, 0.014); m.append(&tube(&[a, mid, b], &[0.0085], if far == 0 { 5 } else { 3 }).paint(Mat::Fabric, [232, 222, 196])); if far > 0 { return } m.append(&cylinder(0.02, 0.018, 0.008, 8, 0.0).paint(Mat::MetalBare, [214, 186, 120]).at(a - Vec3::Y * 0.002)); };
    for k in 0..14 { let t = (k as f32 + 0.5) / 14.0 * 2.0 - 1.0; for s in [-1.0f32, 1.0] { lace(vec3(t * (tw - 0.1), y + 0.02, s * (td - 0.045)), vec3(t * (tw - 0.1) + 0.05, y + 0.02, s * d)) } }
    for k in 0..10 { let t = (k as f32 + 0.5) / 10.0 * 2.0 - 1.0; for s in [-1.0f32, 1.0] { lace(vec3(s * (tw - 0.045), y + 0.02, t * (td - 0.1)), vec3(s * w, y + 0.02, t * (td - 0.1) + 0.05)) } } m
}
/// The tarpaulin: striped and patched. The further it is from rest, the more of the way it bends in the middle. The squares of `far` = 1 and 2 keep the lines where the colours change.
fn cloth(sag: f32, far: usize) -> MeshData {
    let all = |n: usize| (0..=n).collect::<Vec<_>>(); let (xs, zs) = match far { 0 => (all(30), all(22)), 1 => (vec![0, 1, 3, 5, 6, 9, 12, 15, 18, 20, 22, 24, 25, 27, 29, 30], vec![0, 1, 4, 7, 10, 13, 15, 17, 19, 21, 22]), _ => (vec![0, 1, 6, 12, 18, 24, 29, 30], vec![0, 1, 6, 11, 16, 21, 22]) };
    let r = rule_of(Spring::Trampoline); let (tw, td, y) = (r.half.x - 0.09, r.half.y - 0.09, r.top); let mut m = MeshData::new(); let n = (30usize, 22usize); let bend = 1.0 + 0.6 * smoothstep(0.03, 0.2, (sag - REST).abs());
    let f = |u: f32, v: f32| { let e = ((1.0 - u.powi(4)) * (1.0 - v.powi(4))).max(0.0).powf(bend); y + 0.012 - sag * e + 0.006 * ((u * 9.0).sin() * (v * 7.0).cos()) * (1.0 - u * u) };
    // every square has its own corners, so that stripes, hem and patches keep sharp edges
    for side in [1.0f32, -1.0] { let mut q = MeshData::new(); let mut col = vec![];
        for z in zs.windows(2) { for x in xs.windows(2) { let (i, j) = (x[0], z[0]); let hem = i == 0 || j == 0 || i + 1 == n.0 || j + 1 == n.1; let patch = (5..9).contains(&i) && (13..17).contains(&j) || (20..25).contains(&i) && (4..7).contains(&j);
            let c = if hem { INK } else if patch { if i < 12 { [0x4F, 0x9E, 0xA0] } else { [0xD9, 0x99, 0x3A] } } else if (i / 6) % 2 == 0 { CORAL } else { CREAM }; let b = q.verts.len() as u32; let up = if patch { 0.004 } else { 0.0 };
            for (a, d) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (u, v) = (x[a] as f32 / n.0 as f32 * 2.0 - 1.0, z[d] as f32 / n.1 as f32 * 2.0 - 1.0); let e = 0.02; let nrm = vec3((f(u - e, v) - f(u + e, v)) / (2.0 * e * tw), 1.0, (f(u, v - e) - f(u, v + e)) / (2.0 * e * td)).normalize_or(Vec3::Y);
                // scalloped between the eyelets
                let k = 1.0 - 0.022 * (1.0 - (u * 7.0 * PI * 0.5).cos().abs()) * v.abs().powi(8); q.verts.push(Vertex::new(vec3(u * tw, f(u, v) + if side < 0.0 { -0.008 } else { up }, v * td * k), nrm * side, vec2(u * tw, v * td)));
                let worn = 0.84 + 0.16 * smoothstep(0.1, 0.8, vec2(u, v).length()) - 0.08 * noise3(vec3(u * 5.0, 0.0, v * 5.0), 7).abs(); col.push(mul_rgb(c, worn)) }
            if side > 0.0 { q.idx.extend([b, b + 2, b + 1, b + 1, b + 2, b + 3]) } else { q.idx.extend([b, b + 1, b + 2, b + 1, b + 3, b + 2]) } } }
        let mut q = q.paint(Mat::Fabric, [255; 3]); for (v, c) in q.verts.iter_mut().zip(col) { v.col = [c[0], c[1], c[2], v.col[3]] } m.append(&q); }
    // stitches round the patches
    if far == 0 { for (x0, x1, z0, z1) in [(5.0f32, 9.0f32, 13.0f32, 17.0f32), (20.0, 25.0, 4.0, 7.0)] { let at = |i: f32, j: f32| { let (u, v) = (i / n.0 as f32 * 2.0 - 1.0, j / n.1 as f32 * 2.0 - 1.0); vec3(u * tw, f(u, v) + 0.006, v * td) };
        for k in 0..8 { let t = (k as f32 + 0.5) / 8.0; for (a, b) in [(at(x0 + (x1 - x0) * t, z0 - 0.2), at(x0 + (x1 - x0) * t + 0.12, z0 + 0.35)), (at(x0 + (x1 - x0) * t, z1 + 0.2), at(x0 + (x1 - x0) * t + 0.12, z1 - 0.35)), (at(x0 - 0.2, z0 + (z1 - z0) * t), at(x0 + 0.35, z0 + (z1 - z0) * t + 0.12)), (at(x1 + 0.2, z0 + (z1 - z0) * t), at(x1 - 0.35, z0 + (z1 - z0) * t + 0.12))] { m.append(&tube(&[a, b], &[0.004], 4).paint(Mat::Fabric, [236, 228, 206])); } } } }
    m
}
/// Five weathered posts with a pale rope, 1.5 m outside the rim and open towards one side: people see where not to camp and still walk in.
fn rope_round(far: usize) -> MeshData {
    let (n, thick) = ([12, 7, 5][far], [0.016, 0.018, 0.03][far]); let mut m = MeshData::new(); let at = |i: usize| { let a = 0.4 + i as f32 * 1.12; let r = 2.02 + 0.08 * (i as f32 * 2.7).sin(); vec3(a.cos() * r, 0.0, a.sin() * r) };
    let head = |i: usize| at(i) + vec3(0.03 * (i as f32 * 1.9).sin(), 0.58 + 0.05 * (i as f32 * 3.1).cos(), 0.04 * (i as f32 * 2.3).cos());
    for i in 0..5 { let (a, b) = (at(i) - Vec3::Y * 0.6, head(i)); m.append(&tube(&[a, b, b + (b - a).normalize_or(Vec3::Y) * 0.09], &[0.052, 0.046, 0.040], n).paint(Mat::WoodRough, mix_rgb([176, 170, 158], [204, 198, 184], i as f32 / 4.0)));
        if far < 2 { let k = head(i) - Vec3::Y * 0.02; for d in 0..3 { m.append(&cylinder(0.060, 0.060, 0.022, 14, 0.008).paint(Mat::Fabric, ROPE).at(k + Vec3::Y * (d as f32 * 0.021 - 0.02))); } } }
    for i in 0..4 { let (a, b) = (head(i), head(i + 1)); let steps = [10, 6, 3][far]; let way: Vec<Vec3> = (0..=steps).map(|k| { let t = k as f32 / steps as f32; a.lerp(b, t) - Vec3::Y * (0.62 * t * (1.0 - t) * (1.0 + 0.2 * i as f32 % 0.5)) }).collect(); m.append(&tube(&way, &vec![thick; way.len()], [7, 5, 4][far]).paint(Mat::Fabric, ROPE)); }
    m
}
/// A low collar of worn rock with a throat: wet and dark at the rim, green with algae, white with salt outside.
fn collar() -> MeshData {
    let (n, k) = (56usize, 22usize); let mut m = MeshData::new();
    let prof = |t: f32, a: f32| -> Vec2 { let j = 1.0 + 0.09 * (a * 3.0 + 1.0).sin() + 0.05 * (a * 7.0).cos() + 0.03 * (a * 13.0 + 2.0).sin(); // inside out: throat, lip, slope into the ground
        let (r, y) = if t < 0.3 { let u = t / 0.3; (0.40 + 0.16 * u * u, 0.03 + 0.37 * u.powf(0.7)) } else { let u = (t - 0.3) / 0.7; let step = 0.035 * ((u * 14.0 + (a * 5.0).sin()).sin()); (0.56 + 1.45 * u, 0.40 * (1.0 - smoothstep(0.0, 0.78, u)) * (1.0 + 0.10 * (a * 4.0 + 1.0).sin()) + step * (1.0 - u) - 0.55 * smoothstep(0.7, 1.0, u)) }; vec2(r * j, y) };
    for i in 0..=k { let t = i as f32 / k as f32; for q in 0..=n { let a = q as f32 / n as f32 * TAU; let p = prof(t, a); m.verts.push(Vertex::new(vec3(a.cos() * p.x, p.y, a.sin() * p.x), Vec3::Y, vec2(a * 0.9, t * 2.0))) } }
    let w = n as u32 + 1; for i in 0..k as u32 { for q in 0..n as u32 { let a = i * w + q; m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]) } }
    m.displace(0.055, 3.4, 5).smooth_normals(34.0)
}
/// What is wet and shines: the sea stands high in the throat, so whoever walks over it wades instead of hanging over a hole; near by the rim itself is smooth and shines.
fn wet(far: usize) -> MeshData {
    let mut m = cylinder(0.53, 0.53, 0.02, 28, 0.0).paint(Mat::Plastic, [24, 112, 122]).at(Vec3::Y * 0.27); if far > 0 { return m } m.append(&cylinder(0.55, 0.55, 0.01, 28, 0.0).paint(Mat::Glass, [120, 214, 208]).at(Vec3::Y * 0.31));
    let c = collar(); let mut film = MeshData::new(); for t in c.idx.chunks_exact(3) { if t.iter().any(|i| { let p = Vec3::from(c.verts[*i as usize].pos); !(0.5..1.0).contains(&rad(p)) || p.y < 0.12 }) { continue } for i in t { let mut v = c.verts[*i as usize]; v.pos = (Vec3::from(v.pos) + vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32) / 127.0 * 0.008).into(); film.idx.push(film.verts.len() as u32); film.verts.push(v) } }
    m.append(&tone(film.paint(Mat::Plastic, [255; 3]), |p, _| { let r = rad(p) + 0.22 * noise3(p * 3.0, 4); mix_rgb(mix_rgb([40, 47, 50], [66, 70, 69], smoothstep(0.8, 1.05, r)), [58, 82, 40], algae(p, r)) })); m
}
/// How green the rock is at `p`, `r` metres from the middle.
fn algae(p: Vec3, r: f32) -> f32 { (1.0 - smoothstep(0.62, 0.92, r)) * smoothstep(-0.35, 0.25, noise3(p * 5.0 + Vec3::ONE * 7.0, 9)) * 0.85 }
/// The rock with its colours, and stones round it.
fn blowhole() -> MeshData {
    let mut m = tone(collar().paint(Mat::Rock, [255; 3]), |p, _| { let (r, n) = (rad(p), noise3(p * 3.0, 4)); let ragged = r + 0.22 * n;
        let c = mix_rgb([92, 106, 110], [214, 196, 158], smoothstep(0.95, 1.3, ragged)); let c = mix_rgb(c, [255, 246, 214], smoothstep(1.02, 1.16, ragged) * (1.0 - smoothstep(1.4, 1.75, ragged))); // salt where the spray dries
        let c = mix_rgb(c, [118, 158, 84], algae(p, ragged));
        if r < 0.62 { mix_rgb([52, 150, 150], c, smoothstep(0.22, 0.42, p.y)) } else { c } });
    let mut g = Rng::new(23); for i in 0..13 { let a = i as f32 / 13.0 * TAU + g.range(-0.2, 0.2); let r = g.range(1.05, 1.6); let z = g.range(0.12, 0.3); m.append(&sphere(z, 16).displace(z * 0.3, 1.3 / z, i + 40).smooth_normals(44.0).rx(1.3).scaled(vec3(1.0, 0.62, g.range(0.8, 1.3))).ry(g.f() * TAU).paint(Mat::Rock, mix_rgb([132, 126, 108], [226, 212, 176], g.f())).at(vec3(a.cos() * r, 0.03, a.sin() * r))); } m
}
