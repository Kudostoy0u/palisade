//! Ground flora: bushes, ferns, flowers, reeds, grass, mushrooms, the fallen log and the stump, plus the layered ground cover (tall grass, drifts, litter, root skirts).
//! Small plants mix a few alpha cards (volume) with real opaque blades, leaflets, petals and cattails (crisp up close).
//! Opaque leaves emit both windings because only cut-out materials are drawn two-sided. All lean to +X.
use super::{util::*, Entry};
use glam::*;
use pal_core::{math::*, mesh::*, Mat, Shape};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

// ---------- low-level helpers ----------

/// Push a vertex with full attributes.
fn vert(m: &mut MeshData, p: Vec3, n: Vec3, uv: Vec2, mat: Mat, c: Rgb, ao: f32, wind: f32) -> u32 {
    let mut v = Vertex::new(p, n, uv); v.mat = mat as u8; v.col = [c[0], c[1], c[2], (saturate(ao) * 255.0) as u8]; v.wind = wind.clamp(0.0, 255.0) as u8; m.verts.push(v); m.verts.len() as u32 - 1
}
/// Triangle wound so that it faces `out`.
fn face(m: &mut MeshData, a: u32, b: u32, c: u32, out: Vec3) { let [p, q, r] = [a, b, c].map(|i| m.verts[i as usize].p()); if (q - p).cross(r - p).dot(out) >= 0.0 { m.idx.extend([a, b, c]) } else { m.idx.extend([a, c, b]) } }
/// Triangle visible from both sides.
fn both(m: &mut MeshData, a: u32, b: u32, c: u32) { m.idx.extend([a, b, c, a, c, b]) }
/// Lift baked occlusion so shaded wood stays coloured instead of going black.
fn lift_ao(m: MeshData, lo: f32) -> MeshData { m.map(|v| v.col[3] = (255.0 * lerp(lo, 1.0, v.col[3] as f32 / 255.0)) as u8) }
/// Sway weight growing linearly with height, so parts at the same height always move together.
fn sway(y: f32, top: f32, max: f32) -> f32 { max * saturate(y / top) }

/// Shared look of one small plant: total height (for sway), sway at the top, root and tip colour.
#[derive(Clone, Copy)]
struct Look { top: f32, wind: f32, root: Rgb, tip: Rgb }

/// Arching path from `p`: heads toward angle `a`, reaches `out` metres sideways and `h` up; `arch` > 0 bends the end down.
fn arc(p: Vec3, a: f32, h: f32, out: f32, arch: f32, n: usize) -> Vec<Vec3> {
    (0..n).map(|i| { let t = i as f32 / (n - 1) as f32; p + hdir(a) * out * t.powf(1.3) + Vec3::Y * h * (t * (1.0 + arch) - arch * t * t * t) + Vec3::X * 0.13 * h * t.powf(1.4) }).collect()
}
/// Opaque tapering blade of grass, two-sided.
fn blade(m: &mut MeshData, path: &[Vec3], a: f32, w: f32, k: &Look, tone: f32) {
    let n = path.len(); let side = hdir(a + FRAC_PI_2); let mut prev = [0u32; 2];
    for (i, p) in path.iter().enumerate() { let t = i as f32 / (n - 1) as f32; let c = mul_rgb(mix_rgb(k.root, k.tip, t.powf(0.8)), tone); let ao = lerp(0.4, 1.0, (t * 1.5).min(1.0)); let wd = sway(p.y, k.top, k.wind); let nn = hdir(a) * 0.35 + Vec3::Y * 0.9;
        if i == n - 1 { let e = vert(m, *p, nn, Vec2::ZERO, Mat::Flat, c, ao, wd); both(m, prev[0], prev[1], e); break }
        let hw = w * (0.72 + 0.5 * t) * (1.0 - t.powf(2.2)); let q = [-1.0f32, 1.0].map(|s| vert(m, *p + side * s * hw + hdir(a) * hw * 0.35, nn + side * s * 0.45, vec2(s * hw, p.y), Mat::Flat, c, ao, wd));
        if i > 0 { both(m, prev[0], prev[1], q[0]); both(m, prev[1], q[1], q[0]); } prev = q; }
}
/// Full 0..1 cut-out card rooted at path[0], bent along the path.
fn tuft(m: &mut MeshData, path: &[Vec3], a: f32, hw: f32, mat: Mat, k: &Look, tone: f32) {
    m.append(&strip(path, hdir(a + FRAC_PI_2), 1, |t| hw * lerp(0.85, 1.05, t), |_| 0.0, mat, |t, s, p, _, v| { let c = mul_rgb(mix_rgb(k.root, k.tip, t), tone); v.col = [c[0], c[1], c[2], (255.0 * lerp(0.45, 1.0, t)) as u8]; v.set_n(hdir(a) * 0.4 + Vec3::Y * 0.9 + hdir(a + FRAC_PI_2) * s * 0.3); v.wind = sway(p.y, k.top, k.wind) as u8; }));
}
/// Slim open-ended stalk.
fn stalk(m: &mut MeshData, path: &[Vec3], r0: f32, r1: f32, segs: u32, mat: Mat, k: &Look) {
    let n = path.len(); let b = m.verts.len() as u32;
    for (i, p) in path.iter().enumerate() { let t = i as f32 / (n - 1) as f32; for s in 0..segs { let d = hdir(s as f32 / segs as f32 * TAU + 0.5); vert(m, *p + d * lerp(r0, r1, t), d + Vec3::Y * 0.5, vec2(s as f32 * 0.02, p.y), mat, mix_rgb(k.root, k.tip, t), lerp(0.4, 1.0, (t * 1.6).min(1.0)), sway(p.y, k.top, k.wind)); } }
    for i in 0..n as u32 - 1 { for s in 0..segs { let (p, q) = (b + i * segs + s, b + i * segs + (s + 1) % segs); let out = hdir((s as f32 + 0.5) / segs as f32 * TAU + 0.5); face(m, p, q, p + segs, out); face(m, q, q + segs, p + segs, out); } }
}
/// Two-sided sliver standing in for a stem in far LODs, so heads never float.
fn far_stem(m: &mut MeshData, a: Vec3, b: Vec3, w: f32, k: &Look) { let v = [(a - Vec3::X * w, k.root), (a + Vec3::X * w, k.root), (b, k.tip)].map(|(p, c)| vert(m, p, Vec3::Y, Vec2::ZERO, Mat::Flat, c, 0.8, sway(p.y, k.top, k.wind))); both(m, v[0], v[1], v[2]) }
/// Flower head: `n` petals of radius `r` opening along `up`; `cup` lifts the rim, `notch` is the radius between petals, eye = centre button,
/// round = blunt two-cornered petals (3 tris each per side) instead of pointed ones (2).
struct Bloom { n: u32, r: f32, cup: f32, notch: f32, petal: Rgb, heart: Rgb, eye: Option<Rgb>, flag: u8, back: bool, round: bool }
fn bloom(m: &mut MeshData, c: Vec3, up: Vec3, roll: f32, b: &Bloom, wind: f32) {
    let x = up.any_orthonormal_vector(); let y = up.cross(x); let start = m.verts.len(); let mid = vert(m, c, up, Vec2::ZERO, Mat::Flat, b.heart, 0.8, wind); let per = if b.round { 3 } else { 2 }; let k = b.n * per;
    for i in 0..k { let j = i % per; let tip = j > 0; let off = if per == 2 { j as f32 * 0.5 } else { [0.0, 0.27, 0.73][j as usize] }; let a = roll + ((i / per) as f32 + off) / b.n as f32 * TAU; let d = x * a.cos() + y * a.sin(); let r = if tip { b.r } else { b.r * b.notch }; let lift = b.cup * b.r * if tip { 1.0 } else { 0.6 };
        vert(m, c + d * r + up * lift, up * 0.8 + d * 0.45 + Vec3::Y * 0.3, vec2(a.cos(), a.sin()) * r, Mat::Flat, if tip { b.petal } else { mix_rgb(b.petal, b.heart, 0.4) }, 1.0, wind); }
    for i in 0..k { let (p, q) = (mid + 1 + i, mid + 1 + (i + 1) % k); face(m, mid, p, q, up); if b.back { face(m, mid, p, q, -up) } }
    for v in &mut m.verts[start..] { v.flags |= b.flag }
    if let Some(e) = b.eye { let r = b.r * 0.3; let t = vert(m, c + up * r * 0.75, up, Vec2::ZERO, Mat::Flat, e, 1.0, wind); let q: Vec<u32> = (0..4).map(|i| { let a = roll + i as f32 * FRAC_PI_2; let d = x * a.cos() + y * a.sin(); vert(m, c + d * r + up * r * 0.12, d + up * 0.6, Vec2::ZERO, Mat::Flat, mul_rgb(e, 0.75), 0.9, wind) }).collect(); for i in 0..4 { face(m, t, q[i], q[(i + 1) % 4], up) } }
}

// ---------- bushes ----------

struct Bush { seed: u64, blobs: Vec<Blob>, pal: Palette, card: (f32, f32), cards: usize, core: f32, stems: usize, blossom: Option<(Rgb, Rgb, usize)>, caps: bool }
fn bl(x: f32, y: f32, z: f32, r: f32, sq: f32) -> Blob { Blob { c: vec3(x + y * 0.13, y, z), r: vec3(r, r * sq, r * 0.96) } }

/// Even leaf-card cover for shrub-sized crowns: golden-angle points per blob, buried ones dropped, about `n` cards in total. Strong value range: dark
/// undersides and gaps, warm tops.
fn foliage(crown: &Crown, n: usize, size: (f32, f32), loose: f32, pal: &Palette, seed: u64) -> MeshData {
    let mut r = Rng::new(seed); let mut m = MeshData::new(); let area: Vec<f32> = crown.blobs.iter().map(|b| b.r.x * b.r.z + b.r.y * (b.r.x + b.r.z)).collect(); let total: f32 = area.iter().sum(); let (top, reach) = (crown.c.y + crown.r.y, crown.r.x);
    let spin: Vec<(f32, f32)> = crown.blobs.iter().map(|_| (r.f() * TAU, r.f())).collect();
    let points = |want: f32| { let mut o = vec![]; for (bi, b) in crown.blobs.iter().enumerate() { let c = (want * area[bi] / total).round().max(3.0); for j in 0..c as usize { let y = 1.0 - 2.0 * (j as f32 + 0.5) / c; let a = j as f32 * 2.399963 + spin[bi].0; let q = (1.0 - y * y).max(0.0).sqrt(); let d = vec3(a.cos() * q, y, a.sin() * q); let p = b.c + d * b.r; if p.y < 0.04 || (d.y < -0.55 && j % 2 == 0) || crown.blobs.iter().enumerate().any(|(k, o)| k != bi && o.k(p) < 0.84) { continue } o.push((bi, d)); } } o };
    let kept = points(n as f32 * 1.5).len().max(1) as f32 / (n as f32 * 1.5);
    for (i, (bi, d)) in points(n as f32 * 0.98 / kept).into_iter().enumerate() { let b = crown.blobs[bi]; let deep = i % 9 == 4; let sprig = loose > 0.5 && i % 13 == 6 && d.y > -0.1; let p = b.c + d * b.r * if deep { r.range(0.5, 0.72) } else if sprig { 1.12 } else if loose < 0.3 { r.range(0.86, 0.98) } else { r.range(0.84, 1.03) };
        let out = (b.out(p) + (p - crown.c) / crown.r * 0.4 + Vec3::Y * 0.15).normalize(); let f = (b.out(p) + r.on_sphere() * if sprig { 1.3 } else { loose }).normalize(); let sz = r.range(size.0, size.1) * if sprig { 0.72 } else { 1.0 }; let u = Quat::from_axis_angle(f, r.f() * TAU) * f.any_orthonormal_vector(); let v = f.cross(u); let fold = sz * r.range(0.05, 0.17); let base = m.verts.len() as u32; let jit = r.f() - 0.5; let alt = saturate((spin[bi].1 * 0.6 + r.f() * 0.4 - 0.45) * 1.6 * pal.jitter);
        for (k, (cu, cv)) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].iter().enumerate() { let q = p + (u * *cu + v * *cv) * sz - f * if k % 2 == 0 { fold } else { -fold * 0.3 }; let nn = (out * 1.2 + (q - b.c) / b.r * 0.7).normalize(); let li = crown.light(p.lerp(q, 0.6) + out * 0.07);
            let t = saturate(li * 0.85 + nn.y * 0.34 - 0.24 + jit * 0.3 + (q.y / top - 0.5) * 0.18 - if deep { 0.25 } else { 0.0 }).max(0.13); let mut c = mix_rgb(pal.at(t), pal.alt, alt * 0.5 * t); if pal.snow > 0.0 { c = mix_rgb(c, [236, 243, 251], smoothstep(0.5, 0.95, nn.y * 0.62 + li * 0.45 + jit * 0.5) * pal.snow) }
            vert(&mut m, q, nn, vec2(cu + 0.5, cv + 0.5), Mat::Leaves, c, lerp(0.6, 1.0, saturate(li * 1.3)), wind_at(q, top, reach)); }
        m.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]); }
    m
}
/// Lumpy snow pillow hugging the top of a blob.
fn snow_cap(m: &mut MeshData, b: &Blob, crown: &Crown, segs: u32, rings: u32, seed: u64) {
    let mut r = Rng::new(seed); let ph = r.f() * TAU; let base = m.verts.len() as u32; let top = crown.c.y + crown.r.y;
    let put = |m: &mut MeshData, a: f32, t: f32| { let edge = 1.05 + 0.2 * (a * 3.0 + ph).sin() + 0.12 * (a * 5.0 - ph).cos(); let th = t * edge; let d = vec3(a.cos() * th.sin(), th.cos(), a.sin() * th.sin()); let k = if rings == 1 { 1.0 + 0.04 * t } else { 1.17 - 0.10 * t - 0.28 * smoothstep(0.72, 1.0, t) }; let k = k + 0.05 * (a * 2.0 + ph * 3.0).sin() * t; let p = b.c + d * b.r * k; vert(m, p, (d / b.r).normalize() * (1.0 - 0.4 * t) + Vec3::Y * lerp(0.5, -0.25, smoothstep(0.6, 1.0, t)) + hdir(a) * 0.5 * t, vec2(p.x, p.z) * 0.2, Mat::Snow, mix_rgb([250, 252, 255], [206, 222, 242], t * t), lerp(1.0, 0.72, t * t), wind_at(p, top, crown.r.x)) };
    put(m, 0.0, 0.0); for j in 1..=rings { for s in 0..segs { put(m, s as f32 / segs as f32 * TAU, match (rings, j) { (3, 1) => 0.42, (3, 2) => 0.8, (2, 1) => 0.76, _ => 1.0 }); } }
    let at = |j: u32, s: u32| base + 1 + (j - 1) * segs + s % segs; for s in 0..segs { let o = hdir((s as f32 + 0.5) / segs as f32 * TAU) * 0.6 + Vec3::Y; face(m, base, at(1, s), at(1, s + 1), o); for j in 1..rings { face(m, at(j, s), at(j, s + 1), at(j + 1, s), o); face(m, at(j, s + 1), at(j + 1, s + 1), at(j + 1, s), o); } }
}
fn bush(s: Bush) -> Built {
    let lift = if s.stems > 4 { 1.0 } else { 0.5 }; // leaves that face down get skylight as if tilted up by this much
    let crown = Crown::new(s.blobs.clone()); let top = crown.c.y + crown.r.y; let mut lods = vec![];
    let stems: Vec<Vec<Vec3>> = { let mut r = Rng::new(s.seed + 5); (0..s.stems).map(|i| { let b = s.blobs[i % s.blobs.len()]; let a = (b.c.z).atan2(b.c.x) + r.range(-0.4, 0.4); let e = b.c + r.on_sphere() * b.r * 0.35; let root = hdir(a) * r.range(0.05, 0.16) - Vec3::Y * 0.2; spline(&[root, root.lerp(e, 0.35) + Vec3::Y * 0.12 + r.on_sphere() * 0.05, root.lerp(e, 0.7) + r.on_sphere() * 0.06, e], 7) }).collect() };
    let wood = |m: &mut MeshData, segs: u32, rows: usize, step: usize| for p in stems.iter().step_by(step) { let q: Vec<Vec3> = (0..rows).map(|i| along(p, i as f32 / (rows - 1) as f32)).collect(); let l = limb(&q, segs, |t, _| 0.034 * (1.0 - 0.7 * t), |t, _, _, _| mix_rgb([104, 82, 66], [128, 104, 78], t), |_| 0.0).map(|v| { let p = v.p(); v.wind = (wind_at(p, top, crown.r.x) * smoothstep(0.0, 0.6, p.y)) as u8; v.col[3] = (255.0 * lerp(0.4, 0.95, crown.light(p))) as u8 }); m.append(&l); };
    let mean = (s.card.0 + s.card.1) * 0.5;
    let blossoms = |m: &mut MeshData, n: usize, size: f32, petals: u32, round: bool| if let Some((c0, c1, _)) = s.blossom { let mut r = Rng::new(s.seed + 9); let (mut made, mut t) = (0, 0); while made < n && t < 4000 { t += 1; let b = s.blobs[r.below(s.blobs.len())]; let d = r.on_sphere(); if d.y < 0.08 { continue } let p = b.c + d * b.r * 1.03; if crown.inside(p) < 0.99 || p.y < 0.12 { continue }
        for _ in 0..2 + r.below(4) { if made >= n { break } let q = p + r.on_sphere() * 0.14; let q = b.c + (q - b.c).normalize() * (b.r * r.range(1.04, 1.13)); let up = (b.out(q) + Vec3::Y * 0.35 + r.on_sphere() * 0.3).normalize(); let c = if r.chance(0.72) { c0 } else { c1 }; bloom(m, q, up, r.f() * TAU, &Bloom { n: petals, r: size * r.range(0.8, 1.2), cup: 0.3, notch: 0.5, petal: c, heart: mix_rgb(mul_rgb(c, 0.8), [236, 170, 80], 0.35), eye: None, flag: 0, back: false, round }, wind_at(q, top, crown.r.x)); made += 1; } } };
    let nb = s.blossom.map_or(0, |b| b.2);
    let hollow = |coarse: bool| leafy(&crown.cores(s.core, &s.pal, coarse).map(|v| { let c = mul_rgb(s.pal.dark, if s.caps { 0.60 } else { 0.78 }); v.col = [c[0], c[1], c[2], 120] }), if coarse { 0.10 } else { 0.31 }); let mut m = hollow(false); wood(&mut m, 4, 6, 1); m.append(&foliage(&crown, s.cards, s.card, 0.6, &s.pal, s.seed)); blossoms(&mut m, nb, 0.06, 5, true); if s.caps { for (i, b) in s.blobs.iter().enumerate() { snow_cap(&mut m, b, &crown, 9, 3, s.seed + i as u64) } } lods.push((m, 16.0));
    let n = s.cards / 2; let k = 1.36; let mut m = hollow(true); wood(&mut m, 3, 4, 1); m.append(&foliage(&crown, n, (s.card.0 * k, s.card.1 * k), 0.5, &s.pal, s.seed)); blossoms(&mut m, nb * 3 / 4, 0.07, 4, false); if s.caps { for (i, b) in s.blobs.iter().enumerate() { snow_cap(&mut m, b, &crown, 6, 2, s.seed + i as u64) } } lods.push((m, 42.0));
    let c = crown.merged(5); let mut m = c.cores(0.72, &s.pal, true); if s.stems > 4 { wood(&mut m, 3, 2, 2) } m.append(&foliage(&c, 52, (mean * 1.6, mean * 1.9), 0.38, &s.pal, s.seed)); blossoms(&mut m, nb / 2, 0.085, 2, false); if s.caps { for (i, b) in c.blobs.iter().enumerate() { snow_cap(&mut m, b, &c, 5, 1, s.seed + i as u64) } } lods.push((m, 120.0));
    let leggy = s.stems > 4; let c = crown.merged(if leggy { 3 } else { 2 }); let mut m = c.cores(if leggy { 0.8 } else { 0.76 }, &s.pal, true); m.append(&foliage(&c, if s.caps { 14 } else if leggy { 18 } else { 20 }, (mean * 1.7, mean * 2.0), 0.28, &s.pal, s.seed)); if leggy { for p in stems.iter().step_by(5) { far_stem(&mut m, p[0], p[p.len() - 1], 0.05, &Look { top, wind: 60.0, root: [104, 82, 66], tip: [92, 84, 56] }) } } if s.caps { for (i, b) in c.blobs.iter().enumerate() { snow_cap(&mut m, b, &c, 5, 1, s.seed + i as u64) } } lods.push((m, 360.0));
    // World's target: shaded leaves at L* 28 or more, sunlit ones 6-10 below the grass (palettes)
    if !s.caps { for l in &mut lods { l.0 = lift_ao(std::mem::take(&mut l.0), 0.8).map(|v| if v.mat == Mat::Leaves as u8 { let n = v.n(); v.set_n(n + Vec3::Y * lift * saturate(0.45 - n.y)) }) } }
    Built { lods, shapes: vec![] }
}
const MEADOW: Palette = Palette { dark: [90, 146, 72], mid: [108, 112, 32], lite: [160, 137, 40], alt: [178, 132, 38], jitter: 0.34, snow: 0.0 };
const WOODY: Palette = Palette { dark: [122, 214, 128], mid: [66, 96, 45], lite: [106, 126, 51], alt: [108, 130, 58], jitter: 0.3, snow: 0.0 };
fn bush_a() -> Built { bush(Bush { seed: 201, blobs: vec![bl(0.0, 0.70, 0.0, 0.62, 0.95), bl(0.54, 0.44, 0.14, 0.44, 0.95), bl(0.22, 0.40, 0.54, 0.42, 0.95), bl(-0.42, 0.46, 0.38, 0.45, 0.98), bl(-0.52, 0.38, -0.24, 0.40, 0.95), bl(-0.04, 0.42, -0.56, 0.42, 0.95), bl(0.42, 0.40, -0.42, 0.40, 0.95), bl(0.22, 1.00, 0.18, 0.40, 0.92), bl(-0.24, 1.06, 0.06, 0.38, 0.92), bl(0.06, 0.96, -0.28, 0.38, 0.92)], pal: MEADOW, card: (0.36, 0.56), cards: 400, core: 0.6, stems: 3, blossom: None, caps: false }) }
fn bush_b() -> Built { bush(Bush { seed: 214, blobs: vec![bl(0.0, 0.46, 0.0, 0.62, 0.86), bl(0.66, 0.36, 0.2, 0.48, 0.84), bl(0.24, 0.34, 0.66, 0.44, 0.86), bl(-0.46, 0.38, 0.48, 0.44, 0.86), bl(-0.78, 0.32, -0.06, 0.40, 0.88), bl(-0.34, 0.36, -0.58, 0.46, 0.84), bl(0.42, 0.34, -0.56, 0.44, 0.84), bl(0.14, 0.74, -0.10, 0.38, 0.8)], pal: Palette { dark: [88, 162, 98], mid: [78, 106, 42], lite: [118, 134, 50], alt: [152, 141, 49], ..MEADOW }, card: (0.36, 0.56), cards: 330, core: 0.6, stems: 0, blossom: Some(([240, 104, 80], [250, 240, 222], 42)), caps: false }) }
fn bush_c() -> Built { bush(Bush { seed: 229, blobs: vec![bl(0.04, 1.76, 0.0, 0.34, 0.95), bl(0.38, 1.40, 0.24, 0.36, 0.85), bl(-0.38, 1.50, 0.18, 0.34, 0.85), bl(-0.08, 1.34, -0.44, 0.36, 0.85), bl(0.66, 0.96, -0.22, 0.36, 0.82), bl(-0.66, 0.90, -0.14, 0.36, 0.82), bl(0.10, 0.88, 0.62, 0.38, 0.82), bl(0.0, 1.08, 0.0, 0.36, 1.0), bl(-0.46, 0.46, 0.46, 0.30, 0.8), bl(0.40, 0.42, -0.52, 0.32, 0.8)], pal: WOODY, card: (0.36, 0.56), cards: 380, core: 0.45, stems: 10, blossom: None, caps: false }) }
fn bush_snow() -> Built { bush(Bush { seed: 243, blobs: vec![bl(0.0, 0.56, 0.0, 0.58, 0.95), bl(0.52, 0.38, 0.18, 0.42, 0.88), bl(0.12, 0.36, 0.54, 0.40, 0.88), bl(-0.46, 0.40, 0.26, 0.42, 0.9), bl(-0.38, 0.34, -0.40, 0.40, 0.88), bl(0.26, 0.36, -0.50, 0.42, 0.88), bl(0.06, 0.96, 0.02, 0.40, 0.85)], pal: Palette { dark: [40, 74, 70], mid: [78, 124, 104], lite: [120, 156, 124], alt: [132, 128, 92], jitter: 0.3, snow: 0.8 }, card: (0.36, 0.54), cards: 330, core: 0.6, stems: 2, blossom: None, caps: true }) }

// ---------- small plants ----------

/// One fern frond made of real leaflets: narrow blades in pairs along an arched rib.
fn frond(m: &mut MeshData, path: &[Vec3], a: f32, len: f32, pairs: usize, k: &Look, tone: f32) {
    let side = hdir(a + FRAC_PI_2); let step = 0.84 / pairs as f32; let look = |t: f32, y: f32| (mul_rgb(mix_rgb(k.root, k.tip, t), tone), lerp(0.55, 1.0, t), sway(y, k.top, k.wind));
    let rib = pairs > 4; let mut prev: Option<[u32; 2]> = None; for i in 0..if rib { 4 } else { 0 } { let t = i as f32 / 3.0; let p = along(path, t * 0.96); let (c, ao, w) = look(t * 0.8, p.y); let hw = 0.011 * (1.0 - t * 0.6); let q = [-1.0f32, 1.0].map(|s| vert(m, p + side * s * hw, Vec3::Y + side * s * 0.3, vec2(s * hw, p.y), Mat::Flat, mix_rgb(c, [150, 150, 80], 0.35), ao, w)); if let Some(o) = prev { both(m, o[0], o[1], q[0]); both(m, o[1], q[1], q[0]); } prev = Some(q); }
    for i in 0..pairs { let t = 0.13 + i as f32 * step; let u = i as f32 / (pairs - 1).max(1) as f32; let l = len * (0.5 + u * 3.0).min(1.0) * (1.08 - u).powf(0.7); let (p, q) = (along(path, t), along(path, (t + step * if rib { 0.72 } else { 1.0 }).min(1.0))); let tan = (q - p).normalize_or(Vec3::Y); let up = { let c = side.cross(tan); if c.y < 0.0 { -c } else { c } };
        for s in [-1.0f32, 1.0] { let e = p.lerp(q, 0.5) + (side * s * 0.88 + tan * 0.5) * l - up * l * 0.2 - Vec3::Y * l * 0.1; let nn = up * 0.5 + Vec3::Y * 0.8 + side * s * 0.4; let hue = if (i + (s > 0.0) as usize) % 2 == 0 { 0.10 } else { 0.0 };
            let v = [(p, t * 0.55), (q, t * 0.6 + 0.05), (e, 0.35 + t * 0.6 + hue)].map(|(p, g)| { let (c, ao, w) = look(saturate(g), p.y); vert(m, p, nn, vec2(p.x + p.z, p.y), Mat::Flat, c, ao, w) }); both(m, v[0], v[1], v[2]); } }
}
fn fern_a() -> Built {
    let k = Look { top: 0.85, wind: 130.0, root: [58, 96, 44], tip: [146, 190, 72] };
    let make = |n: usize, pairs: usize, cards: usize, rows: usize| { let mut r = Rng::new(301); let mut m = MeshData::new();
        for i in 0..n { let inner = i % 5 >= 3; let a = i as f32 * 2.39996 + r.range(-0.15, 0.15); let (h, out, arch) = if inner { (r.range(0.52, 0.62), r.range(0.30, 0.44), 1.3) } else { (r.range(0.26, 0.36), r.range(0.66, 0.84), 2.1) }; let p = arc(hdir(a) * 0.04 - Vec3::Y * 0.04, a, h, out, arch, 9); let far = pairs == 4; frond(&mut m, &p, a, if inner { 0.16 } else { 0.18 } * if far { 0.82 } else { 1.0 }, pairs, &k, r.range(0.9, 1.08) * if far { 0.94 } else { 1.0 }); }
        for i in 0..cards { let a = i as f32 * TAU / cards as f32 + 0.4; let p = arc(-Vec3::Y * 0.05, a, 0.46, 0.5, 0.7, rows); tuft(&mut m, &p, a, 0.32, Mat::Fern, &k, 0.86); } m };
    let far = |n: usize, rows: usize, cards: usize, w: f32| { let mut m = make(0, 0, cards, 2); for i in 0..n { let inner = i % 3 == 2; let a = i as f32 * 2.39996; let (h, out, arch) = if inner { (0.56, 0.36, 1.3) } else { (0.31, 0.74, 2.1) }; blade(&mut m, &arc(-Vec3::Y * 0.04, a, h, out, arch, rows), a, w, &k, 0.96); } m };
    Built { lods: vec![(make(9, 11, 4, 4), 12.0), (make(9, 6, 4, 3), 28.0), (make(9, 4, 4, 2), 60.0), (far(5, 4, 3, 0.055), 110.0)], shapes: vec![] }
}
/// Clump of flowers over grassy leaves.
fn flowers(seed: u64, heads: usize, spread: f32, pick: impl Fn(usize) -> (Bloom, f32), card: Option<Rgb>) -> Built {
    let k = Look { top: 0.62, wind: 150.0, root: [62, 104, 44], tip: [138, 182, 70] };
    let make = |lod: usize| { let mut r = Rng::new(seed); let mut m = MeshData::new(); let nh = [heads, heads * 3 / 4, heads / 2, heads / 3][lod];
        for i in 0..heads { let a = i as f32 * 2.39996 + r.range(-0.3, 0.3); let d = spread * ((i as f32 + 0.5) / heads as f32).sqrt(); let (b, h) = pick(i); let h = h * r.range(0.85, 1.12); let base = hdir(a) * d * 0.45 - Vec3::Y * 0.03; let out = d * 0.6; let roll = r.f() * TAU; let tilt = r.on_sphere() * 0.22; if i >= nh { continue }
            let p = arc(base, a, h, out, 0.15, 3); let e = p[2]; if lod < 2 { stalk(&mut m, &p, 0.007, 0.005, 3, Mat::Flat, &k) } else { far_stem(&mut m, p[0], e, 0.012, &k) }
            let up = (Vec3::Y + hdir(a) * 0.6 + Vec3::X * 0.12 + tilt).normalize(); let g = [1.0, 1.06, 1.15, 1.35][lod]; let b = Bloom { r: b.r * g, n: if lod < 2 { b.n } else { 2 }, eye: b.eye.filter(|_| lod == 0), round: lod == 0, notch: if lod < 2 { b.notch } else { 0.9 }, ..b }; bloom(&mut m, e, up, roll, &b, sway(e.y, k.top, k.wind)); }
        for i in 0..[10, 7, 0, 0][lod] { let a = i as f32 * 2.39996 + 1.0; let p = arc(hdir(a) * r.range(0.02, spread * 0.6), a, r.range(0.2, 0.36), r.range(0.1, 0.24), 0.5, 3); blade(&mut m, &p, a, r.range(0.014, 0.022), &k, r.range(0.85, 1.1)); }
        for i in 0..[4, 3, 3, 2][lod] { let a = i as f32 * PI / [4, 3, 3, 2][lod] as f32 + 0.5 + (i % 2) as f32 * PI; let p = arc(hdir(a) * 0.04 - Vec3::Y * 0.04, a, 0.36, 0.16, 0.2, 2); tuft(&mut m, &p, a, 0.27, Mat::Fern, &k, 0.9); }
        if let Some(c) = card { for i in 0..[2, 2, 2, 1][lod] { let a = i as f32 * FRAC_PI_2 + 0.9; let p = arc(-Vec3::Y * 0.04, a, 0.5, 0.05, 0.0, 2); let kk = Look { root: [214, 226, 176], tip: c, ..k }; tuft(&mut m, &p, a, 0.27, Mat::Flower, &kk, 1.0); } } m };
    Built { lods: vec![(make(0), 10.0), (make(1), 24.0), (make(2), 50.0), (make(3), 90.0)], shapes: vec![] }
}
fn flowers_a() -> Built { flowers(331, 11, 0.36, |i| { let (petal, heart, eye, r, n, cup) = match i % 5 { 0 | 2 | 3 => ([236, 100, 80], [150, 44, 44], [64, 44, 52], 0.062, 5, 0.55), 1 => ([250, 240, 216], [226, 206, 150], [226, 168, 58], 0.05, 5, 0.25), _ => ([250, 220, 98], [226, 170, 52], [196, 122, 44], 0.044, 5, 0.35) }; (Bloom { n, r, cup, notch: 0.7, petal, heart, eye: Some(eye), flag: 0, back: true, round: true }, [0.56, 0.44, 0.5, 0.42, 0.36][i % 5]) }, Some([255, 196, 172])) }
fn flowers_b() -> Built { flowers(347, 11, 0.36, |i| (Bloom { n: 5, r: 0.062, cup: 0.14, notch: 0.42, petal: [255, 255, 255], heart: [214, 214, 220], eye: Some([242, 190, 70]), flag: 1, back: true, round: true }, [0.5, 0.4, 0.46, 0.34][i % 4]), None) }
fn reeds_a() -> Built {
    let k = Look { top: 1.9, wind: 210.0, root: [54, 70, 36], tip: [168, 186, 88] };
    let make = |lod: usize| { let mut r = Rng::new(361); let mut m = MeshData::new(); let st = [7, 6, 4, 3][lod];
        for i in 0..7 { let a = i as f32 * 2.39996; let h = r.range(1.45, 1.8); let p = arc(hdir(a) * r.range(0.03, 0.2) - Vec3::Y * 0.08, a, h, r.range(0.06, 0.2), 0.0, 4); if i >= st { continue }
            let (segs, w) = [(5, 0.017), (4, 0.018), (3, 0.023), (3, 0.031)][lod]; let vary = [1.0, 0.82, 1.14, 0.90, 1.08, 0.76, 0.96][i]; let w = w * vary; let sp = if lod == 0 { p.clone() } else { vec![p[0], p[2], p[3]] }; if lod < 3 { let far = [1.0, 1.5, 2.2][lod]; /* thinner than a pixel, the stalk vanished and the head hung in the air */ stalk(&mut m, &sp, 0.011 * far, 0.007 * far, 3, Mat::Flat, &k) } else { far_stem(&mut m, p[0], p[3], 0.022, &k) }
            let (u, e) = ((p[3] - p[2]).normalize(), p[3]); let q: Vec<Vec3> = [-0.15, -0.125, 0.045, 0.07].iter().map(|d| e + u * *d * vary).collect(); let q = if lod < 2 { q } else { vec![q[0], q[3]] }; let n = q.len();
            let head = limb(&q, segs, |t, _| if n == 4 && (t < 0.1 || t > 0.9) { w * 0.5 } else { w }, |t, _, _, _| mix_rgb([92, 56, 38], [138, 88, 54], t), |_| 0.0).map(|v| { v.mat = Mat::Flat as u8; v.wind = sway(v.pos[1], k.top, k.wind) as u8 }); m.append(&head);
            if lod == 0 { stalk(&mut m, &[e + u * 0.06, e + u * 0.22], 0.005, 0.001, 3, Mat::Flat, &Look { root: [190, 170, 110], tip: [214, 196, 132], ..k }) } }
        for i in 0..[12, 9, 0, 0][lod] { let a = i as f32 * 2.39996 + 0.7; let p = arc(hdir(a) * r.range(0.04, 0.2) - Vec3::Y * 0.06, a, r.range(0.9, 1.5), r.range(0.2, 0.55), 0.35, if lod == 0 { 5 } else { 4 }); blade(&mut m, &p, a, r.range(0.017, 0.026) * if lod == 0 { 1.0 } else { 1.3 }, &k, r.range(0.84, 1.1)); }
        let nc = [4, 4, 4, 2][lod]; for i in 0..nc { let a = i as f32 * PI / nc as f32 + 0.3 + (i % 2) as f32 * PI; let p = arc(hdir(a) * 0.06 - Vec3::Y * 0.06, a, 1.25, 0.16, 0.0, if lod < 2 { 3 } else { 2 }); tuft(&mut m, &p, a, 0.36, Mat::Fern, &k, 0.92); } m };
    Built { lods: vec![(make(0), 16.0), (make(1), 36.0), (make(2), 75.0), (make(3), 120.0)], shapes: vec![] }
}
fn grass_tuft_a() -> Built {
    let k = Look { top: 0.52, wind: 150.0, root: [66, 112, 42], tip: [186, 212, 96] };
    let make = |n: usize, rows: usize, w: f32, cards: usize| { let mut r = Rng::new(383); let mut m = MeshData::new();
        for i in 0..n { let a = i as f32 * 2.39996 + r.range(-0.3, 0.3); let f = (i as f32 + 0.5) / n as f32; let p = arc(hdir(a) * 0.11 * f.sqrt() - Vec3::Y * 0.03, a, r.range(0.4, 0.54) - f * 0.14, 0.05 + 0.3 * f * r.range(0.8, 1.2), 0.2 + 0.7 * f, rows); blade(&mut m, &p, a, w * r.range(0.8, 1.2), &k, r.range(0.86, 1.08)); }
        for i in 0..cards { let a = i as f32 * PI / cards as f32 + 0.2 + (i % 2) as f32 * PI; let p = arc(-Vec3::Y * 0.03, a, 0.42, 0.08, 0.0, 2); tuft(&mut m, &p, a, 0.24, Mat::Fern, &k, 0.95); } m };
    Built { lods: vec![(make(26, 4, 0.013, 3), 10.0), (make(14, 3, 0.02, 3), 22.0), (make(6, 2, 0.03, 3), 40.0), (make(0, 0, 0.0, 3), 70.0)], shapes: vec![] }
}

// ---------- mushrooms ----------

fn mushroom(m: &mut MeshData, c: Vec3, h: f32, r: f32, tilt: Vec3, segs: u32, lod: usize, tone: Rgb) {
    let up = (Vec3::Y + tilt).normalize(); let x = up.any_orthonormal_vector(); let z = x.cross(up); let top = c + up * h; let bend = |t: f32| c.lerp(top, t) - tilt * h * 0.35 * (t * PI).sin();
    let ring = |m: &mut MeshData, o: Vec3, rad: f32, y: f32, n: u32, wob: f32, nr: f32, ny: f32, f: &dyn Fn(u32) -> (Rgb, f32)| -> Vec<u32> { (0..n).map(|s| { let a = s as f32 / n as f32 * TAU; let d = x * a.cos() + z * a.sin(); let w = 1.0 + wob * (a * 2.0 + r * 40.0).sin() + wob * 0.6 * (a * 5.0).cos(); let (c, ao) = f(s); vert(m, o + d * rad * w + up * y, d * nr + up * ny, vec2(a * rad, y), Mat::Flat, c, ao, 0.0) }).collect() };
    let join = |m: &mut MeshData, a: &[u32], b: &[u32], o: Vec3, dn: f32| { let n = a.len(); for i in 0..n { let j = (i + 1) % n; let mid = (m.verts[a[i] as usize].p() + m.verts[b[j] as usize].p()) * 0.5; let out = (mid - o).reject_from(up).normalize_or(up) + up * dn; face(m, a[i], a[j], b[i], out); face(m, a[j], b[j], b[i], out); } };
    let ss = if lod == 0 { 7 } else { 5 }; let sr = r * 0.34; let pale = [240, 226, 200];
    let st: Vec<(f32, f32, Rgb, f32)> = if lod == 0 { vec![(-0.08, 1.45, [176, 156, 124], 0.4), (0.12, 1.3, [222, 204, 170], 0.7), (0.5, 0.88, pale, 0.9), (0.93, 0.8, [214, 194, 160], 0.5)] } else { vec![(-0.08, 1.4, [186, 166, 134], 0.45), (0.93, 0.85, pale, 0.7)] };
    let mut prev: Option<Vec<u32>> = None; for (t, k, cc, ao) in st { let o = bend(t); let q = ring(m, o, sr * k, 0.0, ss, 0.03, 1.0, 0.1, &|_| (cc, ao)); if let Some(p) = &prev { join(m, p, &q, o, 0.0) } prev = Some(q); }
    // cap: under-gills, rolled rim, dome
    let o = top - up * r * 0.12; let dark = mul_rgb(tone, 0.72); let lite = mix_rgb(tone, [255, 232, 190], 0.45); let gs = if lod == 0 { segs * 2 } else { segs };
    let gi = ring(m, o, sr * 0.7, -0.02 * r, gs, 0.0, 0.0, -1.0, &|_| ([150, 118, 92], 0.45)); let go = ring(m, o, r * 0.94, -r * 0.16, gs, 0.05, 0.25, -1.0, &|s| if s % 2 == 0 { ([246, 226, 190], 0.85) } else { ([176, 140, 106], 0.6) }); join(m, &gi, &go, o, -3.0);
    let prof: &[(f32, f32, f32, f32, f32)] = if lod == 0 { &[(0.94, -0.16, 0.9, -0.5, 0.0), (1.0, -0.06, 1.0, 0.2, 0.08), (0.86, 0.22, 0.8, 0.7, 0.45), (0.5, 0.46, 0.4, 1.0, 0.85)] } else { &[(1.0, -0.12, 1.0, 0.1, 0.05), (0.7, 0.34, 0.6, 0.8, 0.6)] };
    let mut prev: Option<Vec<u32>> = None; for (rr, y, nr, ny, t) in prof { let q = ring(m, o, r * rr, r * y, segs, 0.05, *nr, *ny, &|_| (mix_rgb(dark, lite, *t), 1.0)); if let Some(p) = &prev { join(m, p, &q, o, 0.4) } prev = Some(q); }
    let t = vert(m, o + up * r * 0.54, up, Vec2::ZERO, Mat::Flat, mix_rgb(tone, lite, 0.6), 1.0, 0.0); if let Some(p) = prev { for i in 0..p.len() { face(m, t, p[i], p[(i + 1) % p.len()], up) } }
}
fn mushroom_a() -> Built {
    let set: [(f32, f32, f32, f32, f32, f32, Rgb); 5] = [(0.02, 0.0, 0.245, 0.14, 0.12, 0.02, [206, 134, 80]), (-0.155, 0.05, 0.165, 0.10, -0.26, 0.12, [216, 152, 94]), (0.15, 0.10, 0.125, 0.082, 0.3, 0.22, [198, 126, 76]), (0.05, -0.16, 0.095, 0.064, 0.14, -0.34, [222, 162, 104]), (-0.10, -0.12, 0.06, 0.042, -0.12, -0.25, [226, 172, 116])];
    let make = |n: usize, segs: u32, lod: usize| { let mut m = MeshData::new(); for (i, (x, z, h, r, tx, tz, c)) in set.iter().take(n).enumerate() { mushroom(&mut m, vec3(*x, 0.0, *z), *h, *r, vec3(*tx, 0.0, *tz), if i > 2 { segs - 3 } else { segs }, lod, *c) } if lod == 0 { lift_ao(m.bake_ao(32, 0.25, true), 0.35) } else { m } };
    Built { lods: vec![(make(5, 12, 0), 8.0), (make(4, 7, 1), 22.0), (make(3, 5, 1), 50.0)], shapes: vec![] }
}

// ---------- log and stump ----------

/// Closed tube from point rings with seamless bark UVs. rings[i][s]; colours and openness alongside.
fn shell(rings: &[Vec<Vec3>], col: &[Vec<(Rgb, f32)>], reps: f32) -> MeshData {
    let n = rings[0].len(); let tile = Mat::Bark.info().tile_m; let mut m = MeshData::new(); let mut len = 0.0; let mid = |r: &[Vec3]| r.iter().sum::<Vec3>() / n as f32;
    for (i, r) in rings.iter().enumerate() { if i > 0 { len += mid(r).distance(mid(&rings[i - 1])) } for s in 0..=n { let (c, ao) = col[i][s % n]; vert(&mut m, r[s % n], Vec3::Y, vec2(s as f32 / n as f32 * reps, -len / tile), Mat::Bark, c, ao, 0.0); } }
    let w = n as u32 + 1; for i in 0..rings.len() - 1 { let c = (mid(&rings[i]) + mid(&rings[i + 1])) * 0.5; for s in 0..n as u32 { let a = i as u32 * w + s; let out = m.verts[a as usize].p() + m.verts[(a + w + 1) as usize].p() - c * 2.0; face(&mut m, a, a + 1, a + w, out); face(&mut m, a + 1, a + w + 1, a + w, out); } }
    m
}
/// Sawn or torn end: concentric growth rings from the bark edge to the pith. `lift(k, s)` offsets along `n`; inner rings use every second boundary point,
/// averaged with its neighbours so they stay inside the bark grooves.
fn end_grain(edge: &[Vec3], c: Vec3, n: Vec3, ks: &[(f32, Rgb)], lift: impl Fn(usize, usize) -> f32) -> MeshData {
    let mut m = MeshData::new(); let ne = edge.len(); let half = ks.len() > 2 && ne >= 12; let mut prev: Vec<u32> = vec![];
    for (i, (k, col)) in ks.iter().enumerate() { let st = if i > 0 && half { 2 } else { 1 }; let cur: Vec<u32> = (0..ne).step_by(st).map(|s| { let e = if i > 0 && half { (edge[s] * 2.0 + edge[(s + 1) % ne] + edge[(s + ne - 1) % ne]) * 0.25 } else { edge[s] }; let p = c + (e - c) * *k + n * lift(i, s); vert(&mut m, p, n, vec2(p.x + p.z, p.y), Mat::Flat, *col, 1.0, 0.0) }).collect();
        if i > 0 { let (np, nc) = (prev.len(), cur.len()); if np == nc { for s in 0..nc { let t = (s + 1) % nc; face(&mut m, prev[s], prev[t], cur[s], n); face(&mut m, prev[t], cur[t], cur[s], n); } } else { for s in 0..nc { let t = (s + 1) % nc; let (a, b, d) = (prev[s * 2], prev[(s * 2 + 1) % np], prev[(s * 2 + 2) % np]); face(&mut m, a, b, cur[s], n); face(&mut m, b, cur[t], cur[s], n); face(&mut m, b, d, cur[t], n); } } }
        prev = cur; }
    let p = vert(&mut m, c + n * lift(ks.len(), 0), n, Vec2::ZERO, Mat::Flat, [150, 104, 66], 1.0, 0.0); for s in 0..prev.len() { face(&mut m, prev[s], prev[(s + 1) % prev.len()], p, n) } m
}
const PALE: Rgb = [232, 200, 150]; const RING: Rgb = [196, 150, 100]; const HEART: Rgb = [206, 158, 108];
fn ring_set(n: usize) -> Vec<(f32, Rgb)> { match n { 2.. => vec![(1.0, [150, 116, 84]), (0.87, PALE), (0.74, RING), (0.66, PALE), (0.47, RING), (0.39, mix_rgb(PALE, HEART, 0.5)), (0.2, RING)], 1 => vec![(1.0, [170, 134, 98]), (0.9, PALE), (0.45, HEART)], _ => vec![(1.0, PALE)] } }
/// Dark drying cracks running from near the pith to the rim of a sawn face.
fn cracks(m: &mut MeshData, c: Vec3, n: Vec3, r: f32, angs: &[(f32, f32)]) { let x = n.any_orthonormal_vector(); let y = n.cross(x); for (a, l) in angs { let d = x * a.cos() + y * a.sin(); let s = n.cross(d); let o = c + n * 0.004; let v = [(o + d * r * (1.0 - l), Vec3::ZERO), (o + d * r * 0.93, s), (o + d * r * 0.93, -s)].map(|(p, w)| vert(m, p + w * 0.013, n, Vec2::ZERO, Mat::Flat, [112, 78, 54], 0.7, 0.0)); face(m, v[0], v[1], v[2], n); } }
/// Bracket fungus: half-disc shelf sticking out along `out`.
fn shelf(m: &mut MeshData, p: Vec3, out: Vec3, r: f32, segs: u32, c: Rgb) {
    let out = vec3(out.x, 0.0, out.z).normalize_or(Vec3::Z); let side = Vec3::Y.cross(out); let p = p - out * r * 0.25; let t = vert(m, p + Vec3::Y * r * 0.34, Vec3::Y, Vec2::ZERO, Mat::Flat, mul_rgb(c, 0.8), 0.8, 0.0); let b = vert(m, p - Vec3::Y * r * 0.28, -Vec3::Y, Vec2::ZERO, Mat::Flat, [214, 190, 158], 0.5, 0.0);
    let e: Vec<[u32; 3]> = (0..=segs).map(|i| { let a = (i as f32 / segs as f32 - 0.5) * PI * 1.1; let d = out * a.cos() * 1.15 + side * a.sin(); [(0.66, 0.24, 0.35, 1.0, c), (1.0, 0.02, 1.0, 0.5, [250, 232, 200]), (0.94, -0.1, 0.5, -1.0, [226, 204, 172])].map(|(k, y, nr, ny, c)| vert(m, p + (d * k + Vec3::Y * y) * r, d * nr + Vec3::Y * ny, Vec2::ZERO, Mat::Flat, c, 0.95, 0.0)) }).collect();
    for i in 0..segs as usize { let o = out + side * ((i as f32 + 0.5) / segs as f32 - 0.5) * 3.0; let (a, d) = (e[i], e[i + 1]); face(m, t, a[0], d[0], Vec3::Y); face(m, a[0], d[0], a[1], o + Vec3::Y); face(m, d[0], d[1], a[1], o + Vec3::Y); face(m, a[1], d[1], a[2], o - Vec3::Y * 0.3); face(m, d[1], d[2], a[2], o - Vec3::Y * 0.3); face(m, b, a[2], d[2], -Vec3::Y); }
}
const BARK: Rgb = [154, 126, 102]; const GROOVE: Rgb = [100, 80, 72]; const MOSS: Rgb = [122, 148, 64]; const MOSS_D: Rgb = [82, 112, 54];

fn log_a() -> Built {
    const L: f32 = 3.2; const CY: f32 = 0.285;
    let axis = |x: f32| vec3(x, CY + 0.025 * (x * 1.3).sin(), 0.035 * (x * 1.1 + 0.6).cos() - 0.02); let radius = |x: f32| lerp(0.345, 0.295, x / L + 0.5) * (1.0 + 0.10 * (-(x + L * 0.5) * 5.0).exp());
    // surface point for angle a (0 = +Z, PI/2 = up) and station x, plus colour
    let surf = |x: f32, a: f32, g: f32| { let fine = g >= 0.0; let c = axis(x); let d = vec3(0.0, a.sin(), a.cos()); let w = fbm3(vec3(x * 0.9, a.cos() * 1.3, a.sin() * 1.3), 2, 41); let g = saturate(g + 0.55 * noise3(vec3(x * 2.6, a * 3.1, 9.0), 45)); let m = smoothstep(0.42, 0.72, d.y * 0.62 + 0.42 * fbm3(vec3(x * 2.1, a * 1.1, 3.0), 2, 53) + 0.12 * (x * 1.7 + 1.0).sin() + 0.08);
        let r = radius(x) * (1.0 + 0.035 * (a * 3.0 + x).sin()) + if fine { lerp(-0.03, 0.014, g) * (1.0 - m * 0.75) + 0.024 * m } else { 0.0 }; let wood = mix_rgb(GROOVE, mul_rgb(BARK, 1.0 + 0.22 * w), if fine { g } else { 0.72 }); let damp = smoothstep(0.2, 0.0, c.y + d.y * r); let wood = mix_rgb(wood, [92, 82, 66], damp * 0.4); (c + d * r, (mix_rgb(wood, mix_rgb(MOSS_D, MOSS, saturate(0.5 + w)), m), 1.0)) };
    let make = |segs: usize, rows: usize, lod: usize| {
        let mut m = MeshData::new(); let mut rn = Rng::new(411); let jag: Vec<f32> = (0..segs).map(|s| if s % 2 == 0 { rn.range(0.05, 0.24) } else { rn.range(-0.08, 0.02) } * if lod < 2 { 1.0 } else { 0.4 }).collect(); let (mut rings, mut cols) = (vec![], vec![]);
        for i in 0..rows { let t = i as f32 / (rows - 1) as f32; let x0 = lerp(-L * 0.5, L * 0.5 - 0.12, t); let (mut r, mut c) = (vec![], vec![]); for s in 0..segs { let a = (s as f32 + if lod < 2 { 0.7 * noise2(vec2(x0 * 1.6, s as f32 * 0.37), 47) } else { 0.0 }) / segs as f32 * TAU; let slant = if i == 0 { 0.07 * a.sin() } else { 0.0 }; let x = x0 + slant + if i == rows - 1 { jag[s] } else { 0.0 }; let (p, q) = surf(x, a, if lod < 2 { 1.0 - (s % 2) as f32 } else { -1.0 }); r.push(p); c.push(q); } rings.push(r); cols.push(c); }
        m.append(&shell(&rings, &cols, 1.0));
        let c0 = axis(-L * 0.5); m.append(&end_grain(&rings[0], c0, vec3(-1.0, 0.0, 0.0), &ring_set(2 - lod.min(2)), |_, _| 0.0));
        // torn end: fibres stand proud around a hollow heart
        let c1 = axis(L * 0.5 - 0.1); if lod < 2 { let mut q = Rng::new(17); let fib: Vec<f32> = (0..segs * 3).map(|_| q.f()).collect(); m.append(&end_grain(&rings[rows - 1], c1, Vec3::X, &[(1.0, [168, 126, 86]), (0.86, PALE), (0.5, HEART)], |i, s| match i { 0 => 0.0, 1 => fib[s] * 0.14 - 0.05, 2 => -0.10 + fib[s + segs] * 0.12, _ => -0.16 })); } else { m.append(&end_grain(&rings[rows - 1], c1, Vec3::X, &[(1.0, PALE)], |_, _| 0.0)); }
        let mut m = m.smooth_normals(52.0);
        if lod == 0 { cracks(&mut m, c0, vec3(-1.0, 0.07 / 0.36, 0.0).normalize(), 0.31, &[(0.5, 0.8), (2.4, 0.55), (4.4, 0.65)]) }
        if lod < 2 { for (x, a, l, r, lean) in [(-0.62f32, 1.02f32, 0.30f32, 0.075f32, 0.5f32), (0.42, 2.45, 0.24, 0.085, 0.7), (0.98, 0.35, 0.36, 0.06, 0.45)] { let d = vec3(lean, a.sin(), a.cos()).normalize(); let b = axis(x) + vec3(0.0, a.sin(), a.cos()) * radius(x) * 0.8; let (sg, rw) = [(7u32, 3usize), (5, 2)][lod]; let p: Vec<Vec3> = (0..rw).map(|i| b + d * (l * i as f32 / (rw - 1) as f32)).collect();
            let mut s = limb(&p, sg, |t, a| r * (1.0 - 0.25 * t + 0.5 * (-t * 5.0).exp()) * (1.0 + 0.08 * (a * 3.0).sin()), |t, _, _, n| mix_rgb(mul_rgb(BARK, 0.9 + 0.1 * t), MOSS, saturate(n.y * 1.4 - 0.75) * (1.0 - t)), |_| 0.0); s.idx.truncate(s.idx.len() - sg as usize * 3); m.append(&s); let e = s.verts.len() - 1 - (sg as usize + 1); let mut j = Rng::new((x * 100.0) as i64 as u64); let edge: Vec<Vec3> = (0..sg as usize).map(|i| s.verts[e + i].p()).collect(); let jj: Vec<f32> = (0..sg).map(|_| j.range(-0.02, 0.05)).collect(); m.append(&end_grain(&edge, b + d * l, d, &[(1.0, [176, 134, 92]), (0.6, PALE)], |i, s| if i == 1 { jj[s] } else { 0.0 })); } }
        if lod < 2 { for (x, a, r) in [(-1.12f32, 0.35f32, 0.15f32), (-0.93, 0.66, 0.105), (-1.27, 0.74, 0.08), (0.56, 0.2, 0.12), (0.74, 0.52, 0.085), (-0.2, 2.85, 0.14), (-0.02, 2.55, 0.095)] { let (p, _) = surf(x, a, 0.6); shelf(&mut m, p, vec3(0.0, 0.0, a.cos()), r, if lod == 0 { 5 } else { 3 }, [222, 150, 88]) } }
        let mut m = if lod < 2 { lift_ao(m.bake_ao(if lod == 0 { 40 } else { 20 }, 0.6, true), 0.4) } else { m.map(|v| v.col[3] = (255.0 * lerp(0.35, 1.0, saturate(v.pos[1] / 0.5))) as u8) };
        if lod < 2 { let k = Look { top: 0.7, wind: 90.0, root: [58, 96, 44], tip: [136, 178, 70] }; let mut r = Rng::new(5); for (x, z, n) in [(-0.35f32, 0.36f32, 5usize), (1.25, -0.36, 4)] { for i in 0..n { let a = if z > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 } + (i as f32 / (n - 1) as f32 - 0.5) * 2.6; let p = arc(vec3(x, -0.03, z), a, r.range(0.24, 0.36), r.range(0.24, 0.34), 1.2, 6); frond(&mut m, &p, a, 0.10, if lod == 0 { 6 } else { 4 }, &k, r.range(0.9, 1.05)); } } } m };
    // Two upright steps, 0.42 and 0.60 m high, within 6 cm of the round trunk. The old second box stood on its edge, and feet sank into it: the walking code takes only upright
    // boxes for something to step on. A low sill beside the log was tried too and is worse (QA-019, `cargo run --example nature_walk -- log_a`).
    let step = |top: f32, z: f32| Shape::Box { c: vec3(0.0, (top - 0.05) * 0.5, 0.0), h: vec3(L * 0.5, (top + 0.05) * 0.5, z), rot: Quat::IDENTITY };
    let shapes = if UPRIGHT { vec![step(CY + 0.315, 0.235), step(0.42, 0.31)] } else { let side = 0.262; [0.0, FRAC_PI_4].map(|r| Shape::Box { c: vec3(0.0, CY + 0.005, 0.0), h: vec3(L * 0.5, side, side), rot: Quat::from_rotation_x(r) }).to_vec() };
    Built { lods: vec![(make(24, 11, 0), 18.0), (make(14, 7, 1), 45.0), (make(9, 4, 2), 110.0), (make(6, 2, 3), 250.0)], shapes }
}

fn stump_a() -> Built {
    const R: f32 = 0.33; let roots = [(0.2f32, 1.0f32), (1.35, 0.75), (2.3, 1.05), (3.5, 0.85), (4.55, 1.0), (5.45, 0.7)];
    let cut = |p: Vec3| 0.74 + 0.16 * p.x + 0.05 * p.z; // slanted saw plane
    let lobe = |a: f32| roots.iter().map(|(b, k)| k * (-(wrap_angle(a - b) / 0.27).powi(2)).exp()).fold(0.0f32, f32::max);
    let surf = |a: f32, y: f32, g: f32| { let fine = g >= 0.0; let e = (-(y + 0.02).max(0.0) * 5.2).exp(); let l = lobe(a); let w = fbm3(vec3(a.cos() * 1.4, y * 1.2, a.sin() * 1.4), 2, 61); let g = saturate(g + 0.55 * noise3(vec3(y * 3.4, a * 3.1, 4.0), 65)); let r = R * (1.0 + 0.05 * (a * 2.0 + 1.0).sin()) + e * (0.05 + 0.34 * l) + 0.035 * l + if fine { lerp(-0.034, 0.012, g) } else { 0.0 };
        let p = hdir(a) * r + Vec3::Y * y; let m = saturate(smoothstep(0.38, 0.75, 0.38 + 0.75 * fbm3(p * 3.4, 2, 71) + 0.22 * (a - 4.3).cos() + 0.42 * l * e - y * 0.15)); let wood = mix_rgb(GROOVE, mul_rgb(BARK, 1.0 + 0.2 * w), if fine { g } else { 0.7 }); (p, (mix_rgb(wood, mix_rgb(MOSS_D, MOSS, saturate(0.5 + w)), m), 1.0)) };
    let make = |segs: usize, ys: &[f32], lod: usize| { let mut m = MeshData::new(); let (mut rings, mut cols) = (vec![], vec![]);
        for t in ys { let (mut r, mut c) = (vec![], vec![]); for s in 0..segs { let a = (s as f32 + if lod < 2 { 0.6 * noise2(vec2(*t * 2.0, s as f32 * 0.37), 67) } else { 0.0 }) / segs as f32 * TAU; let top = cut(hdir(a) * R); let y = if *t < 0.0 { -0.14 } else { top * t }; let (p, q) = surf(a, y, if lod < 2 { 1.0 - (s % 2) as f32 } else { -1.0 }); r.push(p); c.push(q); } rings.push(r); cols.push(c); }
        m.append(&shell(&rings, &cols, 1.0)); let top = &rings[rings.len() - 1]; let c = vec3(0.03, cut(vec3(0.03, 0.0, 0.02)), 0.02); let n = vec3(-0.16, 1.0, -0.05).normalize(); m.append(&end_grain(top, c, n, &ring_set(2 - lod.min(2)), |_, _| 0.0)); let mut m = m.smooth_normals(50.0);
        if lod == 0 { cracks(&mut m, c, n, 0.31, &[(1.1, 0.7), (3.0, 0.8), (5.0, 0.5)]) }
        // hinge: a torn row of fibres left standing on the high side
        if lod < 2 { let mut r = Rng::new(431); let k = [11, 6][lod]; for i in 0..k { let u = (i as f32 + 0.5) / k as f32 * 2.0 - 1.0; let b = vec3(0.235 - 0.10 * u * u + r.range(-0.012, 0.012), 0.0, u * 0.235); let h = r.range(0.06, 0.2) * (1.0 - 0.45 * u.abs()); let w = 0.26 / k as f32 * 1.3; let o = b + Vec3::Y * (cut(b) - 0.02); let q = [vec3(-0.03, 0.0, -w), vec3(-0.03, 0.0, w), vec3(0.035, 0.0, w), vec3(0.035, 0.0, -w)]; let tip = o + vec3(r.range(0.0, 0.05), h, r.range(-0.02, 0.02));
            for j in 0..4 { let (p, s) = (q[j], q[(j + 1) % 4]); let out = (p + s).normalize(); let v = [(o + p, RING), (o + s, HEART), (tip, [246, 220, 174])].map(|(p, c)| vert(&mut m, p, out + Vec3::Y * 0.3, vec2(p.z, p.y), Mat::Flat, c, 1.0, 0.0)); face(&mut m, v[0], v[1], v[2], out); } } }
        if lod < 2 { for (a, y, r) in [(5.75f32, 0.26f32, 0.125f32), (5.98, 0.37, 0.095), (5.62, 0.43, 0.07), (5.9, 0.52, 0.055)] { let (p, _) = surf(a, y, 0.6); shelf(&mut m, p, hdir(a), r, if lod == 0 { 5 } else { 3 }, [222, 150, 88]) } }
        if lod < 2 { lift_ao(m.bake_ao(if lod == 0 { 40 } else { 20 }, 0.5, true), 0.4) } else { m.map(|v| v.col[3] = (255.0 * lerp(0.35, 1.0, saturate(v.pos[1] / 0.45))) as u8) } };
    Built { lods: vec![(make(34, &[-1.0, 0.03, 0.12, 0.24, 0.42, 0.68, 0.96, 1.0], 0), 16.0), (make(18, &[-1.0, 0.05, 0.22, 0.5, 1.0], 1), 42.0), (make(12, &[-1.0, 0.2, 1.0], 2), 100.0), (make(6, &[-1.0, 1.0], 3), 250.0)], shapes: vec![Shape::Cyl { c: vec3(0.0, -0.2, 0.0), r: 0.36, h: 0.94 }] }
}

// ---------- layered ground cover ----------
// Everything here is placed by the thousand: mostly small opaque blades (little overdraw), a few low cards for volume at the root, and LODs that keep
// the same plants in the same places (`keep`) so a switch thins the piece instead of reshuffling it.

/// Hue families of the ground layer, root then tip.
type Hue = [Rgb; 2];
const BLUE: Hue = [[50, 94, 54], [112, 162, 92]];
const LEAF: Hue = [[54, 106, 42], [132, 188, 70]];
const LIME: Hue = [[88, 126, 40], [200, 214, 86]];
const STRAW: Hue = [[142, 124, 58], [222, 192, 104]];
fn look(h: Hue, top: f32, wind: f32) -> Look { Look { top, wind, root: h[0], tip: h[1] } }
/// Hue for fern-texture cards: that texture is already green, so pull the tint toward straw or blue-greens turn emerald.
fn on_card(h: Hue) -> Hue { [mix_rgb(h[0], [128, 104, 52], 0.2), mix_rgb(h[1], [190, 160, 84], 0.2)] }
/// Evenly pick k of n items, stable in position.
fn keep(i: usize, n: usize, k: usize) -> bool { (i + 1) * k / n > i * k / n }
/// Uneven outline of a patch as a fraction of its radius.
fn rim(a: f32, ph: f32) -> f32 { 0.80 + 0.12 * (a * 2.0 + ph).sin() + 0.09 * (a * 3.0 - ph * 1.7).cos() + 0.05 * (a * 5.0 + ph * 3.1).sin() }
/// Spot i of n in a patch of radius r: (position, angle, 0 centre .. 1 edge). `dense` 0.5 = even, more = crowded centre and thin edge.
fn spot(i: usize, n: usize, r: f32, dense: f32, ph: f32, g: &mut Rng) -> (Vec3, f32, f32) { let a = i as f32 * 2.399963 + g.range(-0.35, 0.35); let f = ((i as f32 + 0.5) / n as f32).powf(dense); (hdir(a) * r * rim(a, ph) * f, a, f) }
fn item(seed: u64, i: usize) -> Rng { Rng::new(seed.wrapping_mul(7919).wrapping_add(i as u64 * 104729)) }
/// Seed head: n slim awns set in turn round the last `len` metres of a stem that ends at `e` heading `u`.
fn plume(m: &mut MeshData, e: Vec3, u: Vec3, len: f32, spread: f32, n: usize, c: Hue, wind: f32) {
    for j in 0..n { let t = j as f32 / n as f32; let s = hdir(j as f32 * 2.399963); let p = e - u * len * (1.0 - t); let q = p + u * len * 0.24; let l = len * lerp(0.42, 0.2, t); let tip = p.lerp(q, 0.7) + (u * 0.85 + s * spread) * l - Vec3::Y * l * spread * 0.2; let nn = s * 0.5 + Vec3::Y * 0.9;
        let v = [(p, 0.1), (q, 0.35), (tip, 1.0)].map(|(p, k)| vert(m, p, nn, Vec2::ZERO, Mat::Flat, mix_rgb(c[0], c[1], k), 1.0, wind)); both(m, v[0], v[1], v[2]); }
}
/// Two-sided triangle: point down at `a`, `w` wide at `b`. Far stand-in for a flower or seed head.
fn wedge(m: &mut MeshData, a: Vec3, b: Vec3, w: f32, roll: f32, c: Hue, flag: u8, wind: f32) { let s = hdir(roll) * w; let v = [(a, c[0]), (b - s, c[1]), (b + s, c[1])].map(|(p, c)| vert(m, p, Vec3::Y, Vec2::ZERO, Mat::Flat, c, 1.0, wind)); for i in v { m.verts[i as usize].flags |= flag } both(m, v[0], v[1], v[2]) }
/// Closed little cup, solid from every side: n sides, 2n - 2 triangles.
fn cup(m: &mut MeshData, c: Vec3, up: Vec3, r: f32, n: usize, roll: f32, col: Hue, flag: u8, wind: f32) {
    let x = up.any_orthonormal_vector(); let y = up.cross(x); let b = vert(m, c - up * r * 0.35, Vec3::Y * 0.8, Vec2::ZERO, Mat::Flat, col[0], 0.8, wind); let q: Vec<u32> = (0..n).map(|i| { let a = roll + i as f32 / n as f32 * TAU; let d = x * a.cos() + y * a.sin(); vert(m, c + d * r + up * r * 0.45, d * 0.4 + Vec3::Y, Vec2::ZERO, Mat::Flat, col[1], 1.0, wind) }).collect();
    for i in 0..n { let j = (i + 1) % n; let out = m.verts[q[i] as usize].p() + m.verts[q[j] as usize].p() - (c + up * r * 0.45) * 2.0 - up * r * 0.5; face(m, b, q[i], q[j], out); if i > 0 && j > 0 { face(m, q[0], q[i], q[j], up) } } for i in std::iter::once(b).chain(q) { m.verts[i as usize].flags |= flag }
}

/// A clump of tall grass: upright heart, arching skirt, seed heads above.
struct Clump { seed: u64, n: usize, root: f32, h: (f32, f32), out: (f32, f32), arch: (f32, f32), w: f32, hues: &'static [Hue], heads: usize, head: Hue, plume: (f32, f32), card: Hue, dist: [f32; 4] }
fn clump(s: Clump) -> Built {
    let ph = s.seed as f32 * 1.37; let (top, wind) = (s.h.1 * 1.15, 175.0);
    let make = |lod: usize| { let mut m = MeshData::new(); let k = [s.n, s.n * 6 / 10, s.n * 5 / 10, 5][lod]; let g = [1.0, 1.4, 1.9, 3.4][lod];
        for i in 0..s.n { let mut r = item(s.seed, i); let (p, a, f) = spot(i, s.n, s.root, 0.55, ph, &mut r); let a = a + r.range(-0.4, 0.4); let h = lerp(s.h.1, s.h.0, f) * r.range(0.82, 1.08); let out = lerp(s.out.0, s.out.1, f) * r.range(0.8, 1.2); let arch = lerp(s.arch.0, s.arch.1, f); let hue = s.hues[((0.5 + 0.38 * (a + ph).sin() + r.range(-0.24, 0.24)).clamp(0.0, 0.999) * s.hues.len() as f32) as usize]; let (w, tone) = (s.w * r.range(0.75, 1.25), r.range(0.86, 1.1)); if !keep(i, s.n, k) { continue }
            let q = arc(p - Vec3::Y * 0.05, a, h, out, arch, 9); let rows = [4, 3, 2, 2][lod]; let q: Vec<Vec3> = if rows == 2 { vec![q[0], along(&q, if f < 0.6 { 1.0 } else { 0.85 })] } else { (0..rows).map(|j| along(&q, (j as f32 / (rows - 1) as f32).powf(0.85))).collect() }; blade(&mut m, &q, a, w * g, &look(hue, top, wind), tone); }
        let nh = [s.heads, s.heads * 6 / 10, s.heads / 2, 1][lod]; for i in 0..s.heads { let mut r = item(s.seed + 50, i); let (p, a, f) = spot(i, s.heads, s.root * 0.8, 0.5, ph, &mut r); let h = s.h.1 * r.range(0.98, 1.2) * (1.0 - 0.2 * f); let q = arc(p - Vec3::Y * 0.05, a, h, 0.12 + 0.3 * f, 0.12, 4); if !keep(i, s.heads, nh) { continue }
            let (e, u) = (q[3], (q[3] - q[2]).normalize()); let k = look([s.card[0], mix_rgb(s.card[1], s.head[0], 0.7)], top, wind); let wd = sway(e.y, top, wind); let len = s.plume.0 * r.range(0.85, 1.15); far_stem(&mut m, q[0], if lod == 0 { q[2] } else { e }, 0.006 * g, &k); if lod == 0 { far_stem(&mut m, q[1].lerp(q[2], 0.8), e, 0.004, &k) }
            match lod { 0 => plume(&mut m, e, u, len, s.plume.1, 8, s.head, wd), 1 => plume(&mut m, e, u, len, s.plume.1 * 1.3, 4, s.head, wd), _ => wedge(&mut m, e + u * len * 0.3, e - u * len * 0.9, [0.0, 0.0, 0.019, 0.034][lod], a, [mix_rgb(s.head[0], s.head[1], 0.7), mix_rgb(s.head[0], s.head[1], 0.3)], 0, wd) } }
        let nc = 3; for i in 0..nc { let a = i as f32 * PI / nc as f32 + ph + (i % 2) as f32 * PI; let h = s.h.0 * [0.8, 0.85, 1.05, 1.3][lod]; let q = arc(hdir(a) * 0.06 - Vec3::Y * 0.06, a, h, 0.12, 0.1, 2); tuft(&mut m, &q, a, s.root + s.out.1 * [0.3, 0.32, 0.34, 0.4][lod], Mat::Fern, &look(on_card(s.card), top, wind), 0.96); } m };
    Built { lods: (0..4).map(|l| (make(l), s.dist[l])).collect(), shapes: vec![] }
}
fn grass_tall_a() -> Built { clump(Clump { seed: 501, n: 36, root: 0.26, h: (0.62, 0.98), out: (0.10, 0.46), arch: (0.25, 0.95), w: 0.014, hues: &[LEAF, LIME, LEAF], heads: 7, head: [[150, 132, 74], [226, 204, 136]], plume: (0.26, 0.5), card: LEAF, dist: [12.0, 26.0, 50.0, 110.0] }) }
fn grass_tall_b() -> Built { clump(Clump { seed: 523, n: 30, root: 0.36, h: (0.55, 0.92), out: (0.06, 0.30), arch: (0.1, 0.6), w: 0.021, hues: &[BLUE, LEAF, BLUE], heads: 9, head: [[132, 104, 74], [190, 160, 112]], plume: (0.18, 0.16), card: BLUE, dist: [12.0, 26.0, 50.0, 110.0] }) }
fn grass_dry_a() -> Built { clump(Clump { seed: 547, n: 34, root: 0.26, h: (0.56, 0.86), out: (0.10, 0.46), arch: (0.2, 0.95), w: 0.014, hues: &[STRAW, STRAW, LIME, STRAW], heads: 11, head: [[184, 146, 78], [232, 204, 136]], plume: (0.30, 0.34), card: STRAW, dist: [12.0, 26.0, 50.0, 110.0] }) }
/// Low mixed sward: short blades in patches of hue, trefoil leaves between, a few pale clover heads.
fn grass_mix_a() -> Built {
    let (n, nc, nb) = (38, 30, 6); let top = 0.45; let hues = [BLUE, LEAF, LIME, STRAW, LEAF];
    let make = |lod: usize| { let mut m = MeshData::new(); let g = [1.0, 1.5, 2.2, 3.4][lod];
        for i in 0..n { let mut r = item(561, i); let (p, a, f) = spot(i, n, 0.8, 0.6, 2.0, &mut r); let hue = hues[((0.5 + 0.5 * (p.x * 3.1 + 1.0).sin() * (p.z * 2.7).cos() + r.range(-0.2, 0.2)).clamp(0.0, 0.999) * 5.0) as usize]; let a = a + r.range(-1.2, 1.2); let (h, out, w, tone) = (r.range(0.26, 0.42) * (1.0 - 0.35 * f), r.range(0.06, 0.18), r.range(0.011, 0.018), r.range(0.88, 1.1)); if !keep(i, n, [n, 20, 14, 5][lod]) { continue }
            let q = arc(p - Vec3::Y * 0.03, a, h, out, 0.5, 5); let q = if lod < 2 { vec![q[0], q[2], q[4]] } else { vec![q[0], q[3]] }; blade(&mut m, &q, a, w * g, &look(hue, top, 120.0), tone); }
        for i in 0..nc { let mut r = item(577, i); let (p, a, _) = spot(i, nc, 0.72, 0.55, 2.0, &mut r); let h = r.range(0.07, 0.17); let l = r.range(0.038, 0.055); let up = (Vec3::Y + r.on_sphere() * 0.3).normalize(); let tone = r.range(0.88, 1.12); if !keep(i, nc, [nc, 14, 0, 0][lod]) { continue }
            let c = p + Vec3::Y * h; let wd = sway(h, top, 120.0); let x = up.any_orthonormal_vector(); let y = up.cross(x); let (dk, lt) = (mul_rgb([60, 122, 66], tone), mul_rgb([128, 186, 96], tone)); if lod == 0 { far_stem(&mut m, p - Vec3::Y * 0.02, c, 0.004, &look(LEAF, top, 120.0)) }
            for j in 0..3 { let b = a + j as f32 * TAU / 3.0; let d = x * b.cos() + y * b.sin(); let s = up.cross(d); let l = l * g.min(1.5); let v = [(c, dk), (c + d * l * 0.75 - s * l * 0.52 + up * l * 0.25, lt), (c + d * l * 1.05, mix_rgb(dk, lt, 0.6)), (c + d * l * 0.75 + s * l * 0.52 + up * l * 0.25, lt)].map(|(p, c)| vert(&mut m, p, up + d * 0.3, Vec2::ZERO, Mat::Flat, c, 0.95, wd)); if lod == 0 { face(&mut m, v[0], v[1], v[2], up); face(&mut m, v[0], v[2], v[3], up) } else { face(&mut m, v[0], v[1], v[3], up) } } }
        for i in 0..nb { let mut r = item(593, i); let (p, a, _) = spot(i, nb, 0.6, 0.5, 2.0, &mut r); let e = p + Vec3::Y * r.range(0.2, 0.28); let wd = sway(e.y, top, 120.0); if lod > 1 { continue } far_stem(&mut m, p, e, 0.005, &look(LEAF, top, 120.0)); cup(&mut m, e, Vec3::Y, 0.028 * g, 5 - lod, a, [[214, 170, 176], [250, 240, 232]], 0, wd); }
        for i in 0..[4, 4, 4, 5][lod] { let a = i as f32 * 2.399963 + 0.5; let o = hdir(a) * [0.12, 0.42, 0.45, 0.4, 0.15][i]; let q = arc(o - Vec3::Y * 0.04, a, 0.27, 0.05, 0.0, 2); tuft(&mut m, &q, a, 0.3 + 0.03 * lod as f32, Mat::Fern, &look(on_card([LEAF, BLUE, LIME, LEAF, BLUE][i]), top, 120.0), 1.0); } m };
    Built { lods: (0..4).map(|l| (make(l), [10.0, 22.0, 42.0, 80.0][l])).collect(), shapes: vec![] }
}

/// What stands on one stem of a flower drift.
#[derive(Clone, Copy)]
enum Head { Poppy(Hue), Daisy(Hue, Option<Rgb>, u8), Spire(Hue) }
/// Irregular low drift of flowers, crowded in the middle and straggling out. `pick(i)`: head, radius or spire length, stem height.
fn drift(seed: u64, n: usize, hue: Hue, hue2: Hue, pick: fn(usize) -> (Head, f32, f32)) -> Built {
    let ph = seed as f32 * 0.77; let top = 0.6; let wind = 135.0; let nb = 16;
    let make = |lod: usize| { let mut m = MeshData::new(); let k = [n, n * 7 / 10, n / 2, 8][lod]; let g = [1.0, 1.12, 1.4, 2.0][lod];
        for i in 0..n { let mut r = item(seed, i); let (p, a, f) = spot(i, n, 1.3, 0.86, ph, &mut r); let p = p + r.on_sphere() * vec3(0.12, 0.0, 0.12); let (hd, rad, h) = pick(i); let h = h * r.range(0.82, 1.12) * (1.06 - 0.3 * f); let out = 0.05 + 0.1 * r.f(); let up = (Vec3::Y + hdir(a) * 0.3 + Vec3::X * 0.15 + r.on_sphere() * 0.32).normalize(); let roll = r.f() * TAU; let rad = rad * r.range(0.98, 1.34) * g; if !keep(i, n, k) { continue }
            let e = p + hdir(a) * out + Vec3::Y * h + Vec3::X * 0.1 * h; let wd = sway(e.y, top, wind); let st = look([hue[0], mix_rgb(hue[1], hue2[1], r.f())], top, wind); if lod < 3 { far_stem(&mut m, p - Vec3::Y * 0.03, e, 0.007 * g, &st) }
            match (hd, lod) {
                (Head::Poppy(c), 0) => bloom(&mut m, e, up, roll, &Bloom { n: 5, r: rad, cup: 0.5, notch: 0.8, petal: c[1], heart: c[0], eye: None, flag: 0, back: true, round: false }, wd),
                (Head::Daisy(c, eye, flag), 0) => bloom(&mut m, e, up, roll, &Bloom { n: 5, r: rad, cup: 0.3, notch: 0.5, petal: c[1], heart: c[0], eye, flag, back: false, round: false }, wd),
                (Head::Spire(c), 0) => plume(&mut m, e + Vec3::Y * 0.02, up.lerp(Vec3::Y, 0.6).normalize(), rad, 0.62, 9, c, wd),
                (Head::Poppy(c), 1) => cup(&mut m, e, up, rad, 4, roll, c, 0, wd), (Head::Daisy(c, _, flag), 1) => cup(&mut m, e, up, rad * 0.8, 4, roll, c, flag, wd), (Head::Spire(c), 1) => for q in 0..2 { wedge(&mut m, e + Vec3::Y * rad * 0.25, e - Vec3::Y * rad * 0.95, 0.032, roll + q as f32 * FRAC_PI_2, [mix_rgb(c[0], c[1], 0.6), mix_rgb(c[0], c[1], 0.35)], 0, wd) },
                (Head::Poppy(c), _) => wedge(&mut m, e - Vec3::Y * rad * 0.6, e + Vec3::Y * rad * 0.5, rad * 0.9, roll, c, 0, wd), (Head::Daisy(c, _, flag), _) => wedge(&mut m, e - Vec3::Y * rad * 0.5, e + Vec3::Y * rad * 0.35, rad * 0.8, roll, c, flag, wd), (Head::Spire(c), _) => wedge(&mut m, e, e - Vec3::Y * rad, 0.026 * g, roll, [c[1], c[0]], 0, wd) } }
        for i in 0..nb { let mut r = item(seed + 90, i); let (p, a, f) = spot(i, nb, 1.15, 0.6, ph, &mut r); let q = arc(p - Vec3::Y * 0.03, a, r.range(0.18, 0.32) * (1.0 - 0.3 * f), r.range(0.1, 0.2), 0.6, 3); let (w, t) = (r.range(0.014, 0.022), r.range(0.88, 1.1)); if lod < 2 && keep(i, nb, [nb, 6][lod]) { blade(&mut m, &q, a, w * g, &look(if i % 3 == 0 { hue2 } else { hue }, top, wind), t) } }
        for i in 0..[6, 6, 5, 4][lod] { let a = i as f32 * 2.399963 + ph; let o = hdir(a) * rim(a, ph) * [0.12, 0.4, 0.62, 0.75, 0.9, 0.98][i]; let q = arc(o - Vec3::Y * 0.04, a, 0.26 - 0.015 * i as f32, 0.04, 0.0, 2); tuft(&mut m, &q, a, 0.29 + 0.05 * lod as f32, Mat::Fern, &look(on_card(if i % 2 == 0 { hue } else { hue2 }), top, wind), 0.98); } m };
    Built { lods: (0..4).map(|l| (make(l), [11.0, 24.0, 48.0, 100.0][l])).collect(), shapes: vec![] }
}
fn flower_drift_a() -> Built { drift(601, 30, LEAF, LIME, |i| match i % 5 { 0 | 2 => (Head::Poppy([[150, 44, 46], [248, 118, 88]]), 0.064, 0.44), 3 => (Head::Poppy([[170, 60, 48], [252, 146, 100]]), 0.052, 0.36), _ => (Head::Daisy([[226, 180, 84], [252, 242, 216]], None, 0), 0.056, 0.36) }) }
fn flower_drift_b() -> Built { drift(619, 30, LEAF, BLUE, |i| match i % 5 { 0 | 2 | 3 => (Head::Spire([[84, 76, 178], [140, 128, 232]]), 0.24, 0.48), 1 => (Head::Daisy([[226, 156, 40], [250, 226, 84]], None, 0), 0.062, 0.36), _ => (Head::Daisy([[226, 156, 40], [252, 236, 120]], None, 0), 0.052, 0.3) }) }
fn flower_drift_c() -> Built { drift(641, 32, LEAF, LIME, |i| (Head::Daisy([[212, 212, 220], [255, 255, 255]], Some([244, 192, 66]), 1), [0.074, 0.06, 0.068, 0.054][i % 4], [0.42, 0.33, 0.37, 0.28][i % 4])) }

/// Three ferns grown together, each with its own size and turn.
fn fern_b() -> Built {
    let k = Look { top: 0.95, wind: 125.0, root: [50, 90, 34], tip: [146, 186, 60] }; let kc = Look { root: [66, 96, 40], tip: [140, 168, 70], ..k }; let plants = [(vec3(-0.34, 0.0, 0.10), 1.08f32, 6usize, 0.3f32), (vec3(0.42, 0.0, 0.26), 0.86, 5, 1.4), (vec3(0.12, 0.0, -0.44), 0.76, 4, 2.6)];
    let make = |lod: usize| { let mut m = MeshData::new(); for (pi, (c, s, n, ph)) in plants.iter().enumerate() { let away = c.normalize_or(Vec3::X);
        for i in 0..*n { let mut r = item(661 + pi as u64, i); let a = ph + i as f32 * TAU / *n as f32 + r.range(-0.2, 0.2); let inner = i % 3 == 2; let (h, out, arch) = if inner { (r.range(0.56, 0.68), r.range(0.3, 0.42), 1.2) } else { (r.range(0.34, 0.44), r.range(0.6, 0.74), 1.9) }; let out = out * (1.0 + 0.22 * hdir(a).dot(away)); let tone = r.range(0.88, 1.1) * if pi == 1 { 1.06 } else { 1.0 }; if lod > 1 && !keep(i, *n, *n / 2 + (lod == 2 && pi == 0) as usize) { continue }
            let p = arc(*c + hdir(a) * 0.04 - Vec3::Y * 0.05, a, h * s, out * s, arch, 9); match lod { 0 => frond(&mut m, &p, a, 0.215 * s, 8, &k, tone), 1 => frond(&mut m, &p, a, 0.21 * s, 4, &k, tone), 2 => frond(&mut m, &p, a, 0.225 * s, 3, &k, tone), _ => blade(&mut m, &[p[0], along(&p, 0.72)], a, 0.12 * s, &k, tone * 0.88) } }
        for j in 0..match lod { 0 | 1 => 2, 2 => 3, _ => 1 + (pi < 2) as usize } { let a = *ph + 0.8 + j as f32 * 2.0; tuft(&mut m, &arc(*c - Vec3::Y * 0.05, a, 0.42 * s, 0.24, 0.4, 2), a, 0.34 * s, Mat::Fern, &kc, 0.95) } } m };
    Built { lods: (0..4).map(|l| (make(l), [13.0, 30.0, 60.0, 110.0][l])).collect(), shapes: vec![] }
}
/// Bank of waterside reeds, 2.5 m along X: tall at the back (+Z), sedge and young shoots toward the water (-Z).
fn reeds_b() -> Built {
    let (n, nt) = (38, 6); let top = 1.9; let wind = 205.0; let hues = [BLUE, LEAF, LIME, LEAF];
    let make = |lod: usize| { let mut m = MeshData::new(); let g = [1.0, 1.4, 2.2, 3.6][lod];
        for i in 0..n { let mut r = item(701, i); let u = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0; let back = (i * 7 % 5) as f32 / 4.0; let x = (u + r.range(-0.05, 0.05)) * 1.12; let hump = 0.62 + 0.38 * (u * 3.4 + 0.8).sin().abs(); let edge = 1.0 - 0.45 * u.abs().powi(3); let h = lerp(0.5, 1.72, back) * hump * edge * r.range(0.88, 1.1); let p = vec3(x, -0.08, lerp(-0.36, 0.34, back) + r.range(-0.08, 0.08)); let a = r.f() * TAU; let hue = hues[(((u * 2.2 + 0.4).sin() * 0.5 + 0.5 + r.range(-0.2, 0.2)).clamp(0.0, 0.999) * 4.0) as usize]; let (w, t, out) = (r.range(0.016, 0.026), r.range(0.86, 1.1), r.range(0.12, 0.36)); if !keep(i, n, [n, 21, 14, 5][lod]) { continue }
            let q = arc(p, a, h, out * h, 0.35, 7); let rows = [4, 3, 2, 2][lod]; let q: Vec<Vec3> = if rows == 2 { vec![q[0], q[5]] } else { (0..rows).map(|j| along(&q, j as f32 / (rows - 1) as f32)).collect() }; blade(&mut m, &q, a, w * (0.45 + 0.42 * h) * g, &look([mul_rgb(hue[0], 0.70), hue[1]], top, wind), t); } /* the foot stands in shade and water: darker than a meadow's */
        for i in 0..nt { let mut r = item(733, i); let u = [-0.72, -0.46, -0.32, 0.12, 0.5, 0.64][i]; let h = [1.3, 1.74, 1.45, 1.62, 1.78, 1.3][i] * r.range(0.96, 1.04); let p = vec3(u * 1.05, -0.08, r.range(-0.05, 0.28)); let q = arc(p, r.f() * TAU, h, 0.14, 0.0, 4); if !keep(i, nt, [nt, 5, 4, 2][lod]) { continue }
            let (e, d) = (q[3], (q[3] - q[2]).normalize()); let k = look([[88, 112, 60], [178, 184, 102]], top, wind); let w = 0.0155 * [1.0, 1.15, 1.6, 2.4][lod] * [1.0, 0.84, 1.12, 0.92, 1.06, 0.78][i]; far_stem(&mut m, q[0], e, 0.02 * g.min(1.8), &k); if lod < 3 { far_stem(&mut m, e - d * 0.1, q[1], 0.009 * g.min(1.8), &k) } let c = [[80, 48, 36], [132, 84, 54]]; let wd = sway(e.y, top, wind);
            if lod < 2 { let path = [e - d * 0.17, e - d * 0.12, e + d * 0.06]; let path = if lod == 0 { &path[..] } else { &path[1..] }; m.append(&limb(path, 4, |t, _| if t < 0.1 && lod == 0 { w * 0.6 } else { w }, |t, _, _, _| mix_rgb(c[0], c[1], t), |_| wd).map(|v| v.mat = Mat::Flat as u8)); if lod == 0 { far_stem(&mut m, e + d * 0.06, e + d * 0.22, 0.007, &look([[196, 176, 116]; 2], top, wind)) } } else { wedge(&mut m, e + d * 0.12, e - d * 0.17, w * 1.3, i as f32, [c[1], c[0]], 0, wd) } }
        for i in 0..[5, 4, 4, 3][lod] { let x = [-0.75, 0.35, -0.2, 0.85, 0.0][i]; let a = [1.35, 1.75, 1.5, 1.4, 1.6][i] + (i % 2) as f32 * PI; let q = arc(vec3(x, -0.08, [0.12, 0.05, 0.2, 0.0, -0.1][i]), a, [0.7, 0.8, 0.85, 0.55, 0.5][i], 0.06, 0.0, 2); tuft(&mut m, &q, a, 0.38 + 0.03 * lod as f32, Mat::Fern, &look(on_card([LEAF, BLUE, LEAF, LIME, BLUE][i]), top, wind), 0.9); } m };
    Built { lods: (0..4).map(|l| (make(l), [15.0, 32.0, 60.0, 110.0][l])).collect(), shapes: vec![] }
}

// ---------- litter and root skirts ----------

/// Fallen leaf: folded along the midrib, tip and stalk curled up, one side dug in, so it reads on ground that is not quite flat.
fn fallen(m: &mut MeshData, c: Vec3, a: f32, n: Vec3, l: f32, w: f32, col: Rgb, fine: bool) {
    let x = (hdir(a) - n * n.dot(hdir(a))).normalize_or(Vec3::X); let s = n.cross(x); let (dk, lt) = (mul_rgb(col, 0.74), mix_rgb(col, [250, 226, 160], 0.08)); let v = [(x * -0.5, 0.16, lt), (x * -0.06 + s * w, 0.12, col), (x * 0.5, 0.2, col), (x * -0.06 - s * w, 0.12, mix_rgb(col, dk, 0.5)), (x * -0.02, 0.0, dk)].map(|(o, y, k)| vert(m, c + (o + n * y) * l, n + o * 0.6, Vec2::ZERO, Mat::Flat, k, 1.0, 0.0));
    if fine { for (p, q) in [(0, 1), (1, 2), (2, 3), (3, 0)] { face(m, v[p], v[q], v[4], n) } } else { face(m, v[0], v[1], v[2], n); face(m, v[0], v[2], v[3], n); m.verts.pop(); }
}
/// Hand-shaped fallen leaf: five uneven lobes round a stalk notch.
fn maple(m: &mut MeshData, c: Vec3, a: f32, n: Vec3, l: f32, col: Rgb) {
    let x = (hdir(a) - n * n.dot(hdir(a))).normalize_or(Vec3::X); let s = n.cross(x); let mid = vert(m, c, n, Vec2::ZERO, Mat::Flat, mul_rgb(col, 0.76), 1.0, 0.0); let q: Vec<u32> = [(-2.75f32, 0.42f32), (-2.0, 0.66), (-1.5, 0.46), (-0.92, 0.94), (-0.42, 0.52), (0.0, 1.1), (0.42, 0.52), (0.92, 0.88), (1.5, 0.46), (2.0, 0.7), (2.75, 0.4)].iter().map(|(b, r)| { let d = x * b.cos() + s * b.sin(); vert(m, c + d * l * *r + n * l * if *r > 0.6 { 0.2 } else { 0.05 }, n + d * 0.5, Vec2::ZERO, Mat::Flat, if *r > 0.6 { col } else { mul_rgb(col, 0.88) }, 1.0, 0.0) }).collect(); for w in q.windows(2) { face(m, mid, w[0], w[1], n) }
}
/// Thin roof-shaped twig along a path.
fn twig(m: &mut MeshData, path: &[Vec3], w: f32, c: Rgb) { let n = path.len(); let mut prev = [0u32; 3]; for (i, p) in path.iter().enumerate() { let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::X); let s = d.cross(Vec3::Y).normalize_or(Vec3::Z); let w = w * (1.0 - 0.6 * i as f32 / (n - 1) as f32); let q = [(-1.0f32, 0.72f32), (0.0, 1.12), (1.0, 0.8)].map(|(k, t)| vert(m, *p + s * k * w + Vec3::Y * w * (1.0 - k.abs() * 1.6), Vec3::Y + s * k * 0.7, Vec2::ZERO, Mat::Flat, mul_rgb(c, t), 0.95, 0.0)); if i > 0 { for j in 0..2 { face(m, prev[j], prev[j + 1], q[j], Vec3::Y); face(m, prev[j + 1], q[j + 1], q[j], Vec3::Y) } } prev = q; } }
/// Flat leafy card that makes the bed under loose litter; its cut-out edge is the feathered outline.
fn bed(m: &mut MeshData, c: Vec3, a: f32, hw: f32, hl: f32, mat: Mat, col: [Rgb; 2]) { let (x, z) = (hdir(a), hdir(a + FRAC_PI_2)); let v = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(i, j)| { let o = x * i * hw + z * j * hl; let p = c + o; let k = saturate(vec2(p.x, p.z).length() / 1.2); vert(m, p - Vec3::Y * (0.018 * k + 0.016 * smoothstep(1.1, 1.5, vec2(p.x, p.z).length())), Vec3::Y + o * 0.25, vec2(i * 0.5 + 0.5, j * 0.5 + 0.5), mat, mix_rgb(col[0], col[1], k), 0.9, 0.0) }); face(m, v[0], v[1], v[2], Vec3::Y); face(m, v[0], v[2], v[3], Vec3::Y) }
struct Litter { seed: u64, leaves: usize, bed: [Rgb; 2], cols: &'static [Rgb], stars: usize, nuts: usize, twigs: usize, needles: bool }
fn litter(s: Litter) -> Built {
    let ph = s.seed as f32 * 0.61; let dome = |p: Vec3| 0.034 * (1.0 - saturate(vec2(p.x, p.z).length() / 1.3).powi(2));
    let make = |lod: usize| { let mut m = MeshData::new(); let nb = 9; let mat = if s.needles { Mat::Needles } else { Mat::Leaves };
        for i in 0..nb { let mut r = item(s.seed, i); let (p, a, _) = spot(i, nb, 0.92, 0.55, ph, &mut r); let (hw, hl) = if s.needles { (r.range(0.3, 0.38), r.range(0.5, 0.62)) } else { let q = r.range(0.36, 0.5); (q, q) }; let t = r.range(0.84, 1.12); let tone = s.cols[r.below(s.cols.len())]; let y = 0.006 + 0.0025 * (nb - i) as f32 + dome(p) * 0.5; if keep(i, nb, [9, 9, 9, 8][lod]) { bed(&mut m, p + Vec3::Y * y, a + r.range(-0.8, 0.8), hw, hl, mat, s.bed.map(|c| mul_rgb(mix_rgb(c, tone, 0.38), t))) } }
        for i in 0..s.leaves { let mut r = item(s.seed + 7, i); let (p, a, f) = spot(i, s.leaves, 1.3, 0.62, ph, &mut r); let p = p + r.on_sphere() * vec3(0.1, 0.0, 0.1); let a = a + r.f() * TAU; let n = (Vec3::Y + r.on_sphere() * 0.34 + hdir(a) * 0.05).normalize(); let c = mul_rgb(s.cols[r.below(s.cols.len())], r.range(0.9, 1.1)); let l = r.range(0.11, 0.18) * (1.0 - 0.15 * f); let w = r.range(0.24, 0.36); let y = dome(p) + r.range(0.004, 0.016); if !keep(i, s.leaves, [s.leaves, s.leaves / 2, s.leaves / 5, 0][lod]) { continue }
            let o = p + Vec3::Y * y; let l = l * [1.0, 1.15, 1.5, 1.0][lod];
            if s.needles { let d = hdir(a); for sd in [-0.12f32, 0.12] { let e = o + (d + hdir(a + FRAC_PI_2) * sd) * l * 1.1 + Vec3::Y * 0.012; let q = hdir(a + FRAC_PI_2) * 0.006 * if lod == 0 { 1.0 } else { 1.8 }; let v = [(o - q, 0.8), (o + q, 0.8), (e, 1.15)].map(|(p, k)| vert(&mut m, p, Vec3::Y, Vec2::ZERO, Mat::Flat, mul_rgb(c, k), 1.0, 0.0)); face(&mut m, v[0], v[1], v[2], Vec3::Y); } }
            else if keep(i, s.leaves, s.stars) && lod < 2 { maple(&mut m, o + Vec3::Y * 0.008, a, n, l * 0.72, c) } else { fallen(&mut m, o, a, n, l, w, c, lod == 0) } }
        for i in 0..s.twigs { let mut r = item(s.seed + 13, i); let (p, a, _) = spot(i, s.twigs, 1.0, 0.5, ph + 1.0, &mut r); let d = hdir(a + 1.2 + r.f()); let l = r.range(0.16, 0.34); let o = p + Vec3::Y * (dome(p) + 0.014); let bow = d.cross(Vec3::Y) * r.range(-0.07, 0.07); if lod == 0 { twig(&mut m, &[o - d * l, o + bow, o + d * l + Vec3::Y * 0.012], 0.013, [122, 92, 68]) } else if lod == 1 { twig(&mut m, &[o - d * l, o + d * l], 0.015, [122, 92, 68]) } }
        for i in 0..s.nuts { let mut r = item(s.seed + 19, i); let (p, a, _) = spot(i, s.nuts, 0.85, 0.5, ph + 2.0, &mut r); let d = (hdir(a + 2.0) + Vec3::Y * 0.12).normalize(); if lod > 1 { continue } let (l, w) = if s.needles { (0.13, 0.038) } else { (0.052, 0.018) }; let o = p + Vec3::Y * (dome(p) + w * 0.75); let rows = if s.needles && lod == 0 { 5 } else { 3 }; let q: Vec<Vec3> = (0..rows).map(|j| o + d * l * (j as f32 / (rows - 1) as f32 - 0.5)).collect(); let needles = s.needles;
            m.append(&limb(&q, if lod == 0 { 5 } else { 3 }, |t, a| if needles { w * (0.55 + 1.3 * t * (1.0 - t) * 1.6 - 0.3 * t) * (1.0 + 0.12 * (a * 5.0 + t * 20.0).sin()) } else if t < 0.3 { w * 1.18 } else { w * (1.05 - 0.6 * t * t) }, |t, _, _, _| if needles { mix_rgb([112, 74, 50], [176, 128, 84], (t * 9.0).sin() * 0.5 + 0.5) } else if t < 0.3 { [120, 92, 62] } else { [186, 138, 72] }, |_| 0.0).map(|v| v.mat = Mat::Flat as u8)); } m };
    Built { lods: (0..4).map(|l| (make(l), [9.0, 18.0, 30.0, 45.0][l])).collect(), shapes: vec![] }
}
fn litter_leaves_a() -> Built { litter(Litter { seed: 751, leaves: 64, bed: [[122, 100, 62], [136, 128, 66]], cols: &[[154, 122, 72], [176, 142, 80], [126, 98, 62], [138, 148, 70], [112, 134, 66]], stars: 0, nuts: 5, twigs: 6, needles: false }) }
fn litter_leaves_b() -> Built { litter(Litter { seed: 773, leaves: 60, bed: [[176, 100, 48], [200, 134, 58]], cols: &[[236, 178, 66], [226, 138, 52], [200, 74, 52], [168, 48, 56], [244, 204, 98]], stars: 16, nuts: 0, twigs: 5, needles: false }) }
fn litter_needles_a() -> Built { litter(Litter { seed: 797, leaves: 84, bed: [[138, 96, 62], [150, 116, 74]], cols: &[[176, 122, 74], [150, 100, 62], [196, 150, 92], [126, 128, 72]], stars: 0, nuts: 4, twigs: 5, needles: true }) }

/// Rounded faceted stone sunk in the ground.
fn pebble(m: &mut MeshData, c: Vec3, r: f32, h: f32, seed: u64, col: Rgb, fine: bool) {
    let mut g = Rng::new(seed); let n = 6; let ph = g.f() * TAU; let k: Vec<f32> = (0..n).map(|_| g.range(0.82, 1.15)).collect(); let rows: &[(f32, f32)] = if fine { &[(1.0, -0.35), (0.98, 0.42), (0.55, 0.95)] } else { &[(1.0, -0.3), (0.7, 0.85)] }; let mut s = MeshData::new();
    let q: Vec<Vec<u32>> = rows.iter().enumerate().map(|(j, (w, y))| (0..n).map(|i| { let a = ph + (i as f32 + j as f32 * 0.3) / n as f32 * TAU; let d = hdir(a); let moss = saturate(y * 0.9 - 0.25 + 0.4 * (a - 4.0).cos()); vert(&mut s, c + d * r * w * k[i] * vec3(1.15, 1.0, 0.9) + Vec3::Y * h * (y + 0.12 * (a + ph).sin()), d * 0.6 + Vec3::Y * (0.3 + y), Vec2::ZERO, Mat::Rock, mix_rgb(col, [150, 190, 96], moss * 0.55), lerp(0.55, 1.0, saturate(y + 0.3)), 0.0) }).collect()).collect();
    for w in q.windows(2) { for i in 0..n { let j = (i + 1) % n; let o = hdir(ph + (i as f32 + 0.5) / n as f32 * TAU) + Vec3::Y * 0.3; face(&mut s, w[0][i], w[0][j], w[1][i], o); face(&mut s, w[0][j], w[1][j], w[1][i], o) } } let t = &q[q.len() - 1]; for i in 1..n - 1 { face(&mut s, t[0], t[i], t[i + 1], Vec3::Y) } m.append(&s.smooth_normals(38.0));
}
/// Skirt that hides the seam between a trunk and the ground: mossy swell, surface roots and small stones round a hollow of 0.45 m radius.
fn root_moss_a() -> Built {
    let roots = [(0.35f32, 1.0f32), (1.5, 0.72), (2.55, 0.95), (3.85, 0.8), (5.1, 1.0)]; let lobe = |a: f32| roots.iter().map(|(b, k)| k * (-(wrap_angle(a - b) / 0.3).powi(2)).exp()).fold(0.0f32, f32::max);
    let make = |lod: usize| { let mut b = MeshData::new(); let segs = [20, 14, 11, 8][lod]; let prof: &[(f32, f32)] = match lod { 0 => &[(0.0, 0.0), (0.12, 1.0), (0.5, 0.5), (1.0, -0.35)], 1 => &[(0.0, 0.2), (0.14, 1.0), (1.0, -0.35)], _ => &[(0.06, 1.0), (1.0, -0.35)] };
        let q: Vec<Vec<u32>> = prof.iter().map(|(t, y)| (0..segs).map(|i| { let a = i as f32 / segs as f32 * TAU; let l = lobe(a); let r = lerp(0.45, 0.98 * (rim(a, 0.7) + 0.12) + 0.08 * l, *t); let h = (0.13 + 0.10 * l + 0.04 * (a * 4.0 + 1.0).sin()) * y; let g = noise2(vec2(a * 2.2, t * 3.0), 91) * 0.5 + 0.5; vert(&mut b, hdir(a) * r + Vec3::Y * h, hdir(a) * 0.4 + Vec3::Y, Vec2::ZERO, Mat::Grass, mix_rgb([170, 146, 112], mix_rgb([176, 164, 120], [226, 206, 150], g), saturate(1.25 - t * 0.9)), lerp(0.5, 1.0, saturate(t * 3.0 + 0.1)), 0.0) }).collect()).collect();
        for w in q.windows(2) { for i in 0..segs { let j = (i + 1) % segs; face(&mut b, w[0][i], w[0][j], w[1][i], Vec3::Y); face(&mut b, w[0][j], w[1][j], w[1][i], Vec3::Y) } } let mut b = b.smooth_normals(60.0);
        for (i, (a, k)) in roots.iter().enumerate() { let mut r = item(811, i); let bend = r.range(-0.35, 0.35); let at = |t: f32| hdir(a + bend * t * t) * lerp(0.42, 0.72 + 0.36 * k, t) + Vec3::Y * (lerp(0.2 * k + 0.06, -0.09, t.powf(0.8))); let bark = |_: f32, _: f32, p: Vec3, n: Vec3| mix_rgb([150, 128, 108], [128, 138, 78], saturate(n.y * 0.9 - 0.3 + 0.4 * (p.x * 9.0 + p.z * 4.0).sin()));
            match lod { 0 => { b.append(&limb(&[at(0.0), at(0.35), at(0.68), at(1.0)], 5, |t, _| 0.085 * k * (1.0 - 0.72 * t), bark, |_| 0.0)); } 1 => { b.append(&limb(&[at(0.0), at(0.5), at(1.0)], 3, |t, _| 0.095 * k * (1.0 - 0.7 * t), bark, |_| 0.0)); } 2 => twig(&mut b, &[at(0.0), at(0.95)], 0.085 * k, [84, 72, 50]), _ => {} } }
        let stones = [(0.92f32, 0.74f32, 0.13f32), (1.18, 0.9, 0.08), (2.05, 0.82, 0.1), (3.15, 0.72, 0.14), (3.42, 0.93, 0.085), (4.5, 0.8, 0.11), (5.75, 0.86, 0.12)]; for (i, (a, d, r)) in stones.iter().enumerate() { if lod < 2 && (lod == 0 || r > &0.095) { pebble(&mut b, hdir(*a) * *d, *r, r * 0.8, 830 + i as u64, mul_rgb([206, 200, 196], 0.92 + 0.03 * i as f32), lod == 0) } }
        let mut m = box_uv(&b); let nb = 14; for i in 0..nb { let mut r = item(853, i); let a = i as f32 / nb as f32 * TAU + r.range(-0.2, 0.2); let p = hdir(a) * r.range(0.62, 1.0) - Vec3::Y * 0.02; let (h, w) = (r.range(0.16, 0.34), r.range(0.013, 0.02)); if lod < 2 && keep(i, nb, [nb, 5][lod]) { blade(&mut m, &arc(p, a, h, h * 0.55, 0.6, 3), a, w * [1.0, 1.6][lod], &look([LEAF, BLUE, LIME][i % 3], 0.4, 90.0), r.range(0.9, 1.1)) } } if lod == 3 { m = m.map(|v| v.col[1] = (v.col[1] as f32 * 0.93) as u8) } m };
    Built { lods: (0..4).map(|l| (make(l), [10.0, 22.0, 42.0, 80.0][l])).collect(), shapes: vec![] }
}

pub fn entries() -> Vec<Entry> { vec![("bush_a", bush_a), ("bush_b", bush_b), ("bush_c", bush_c), ("bush_snow", bush_snow), ("fern_a", fern_a), ("flowers_a", flowers_a), ("flowers_b", flowers_b), ("reeds_a", reeds_a), ("grass_tuft_a", grass_tuft_a), ("mushroom_a", mushroom_a), ("log_a", log_a), ("stump_a", stump_a),
    ("grass_tall_a", grass_tall_a), ("grass_tall_b", grass_tall_b), ("grass_dry_a", grass_dry_a), ("grass_mix_a", grass_mix_a), ("flower_drift_a", flower_drift_a), ("flower_drift_b", flower_drift_b), ("flower_drift_c", flower_drift_c), ("fern_b", fern_b), ("reeds_b", reeds_b),
    ("litter_leaves_a", litter_leaves_a), ("litter_leaves_b", litter_leaves_b), ("litter_needles_a", litter_needles_a), ("root_moss_a", root_moss_a)] }

#[cfg(test)]
mod t {
    use super::*;
    use rayon::prelude::*;
    fn layer(n: &str) -> bool { ["grass_tall", "grass_dry", "grass_mix", "flower_drift", "fern_b", "reeds_b", "litter", "root_moss"].iter().any(|k| n.starts_with(k)) }
    /// Every opaque triangle that opposes its normals must be the back of a two-sided leaf (a twin with the same corners, wound the other way) or part of a
    /// closed solid that is right side out (flower cups, whose undersides keep an upward normal on purpose). Anything else really is inside out. All LODs.
    #[test]
    fn winding() {
        use std::collections::{HashMap, HashSet}; let mut bad = vec![];
        for (n, f) in entries() { for (li, (m, _)) in f().lods.iter().enumerate() {
            let key = |i: u32| m.verts[i as usize].pos.map(|x| (x * 8192.0).round() as i64); let turn = |t: [[i64; 3]; 3]| { let k = (0..3).min_by_key(|k| t[*k]).unwrap(); [t[k], t[(k + 1) % 3], t[(k + 2) % 3]] };
            let tris: Vec<[u32; 3]> = m.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).filter(|t| { let v = &m.verts[t[0] as usize]; !matches!(v.mat, x if x == Mat::Leaves as u8 || x == Mat::Needles as u8 || x == Mat::Fern as u8 || x == Mat::Flower as u8) }).collect();
            let all: HashSet<_> = tris.iter().map(|t| turn(t.map(key))).collect(); let solo: Vec<[u32; 3]> = tris.iter().copied().filter(|t| !all.contains(&turn([key(t[0]), key(t[2]), key(t[1])]))).collect();
            let mut par: HashMap<[i64; 3], [i64; 3]> = HashMap::new(); fn root(p: &HashMap<[i64; 3], [i64; 3]>, mut a: [i64; 3]) -> [i64; 3] { while let Some(b) = p.get(&a) { if *b == a { break } a = *b } a }
            for t in &solo { for k in 0..3 { let (a, b) = (root(&par, key(t[k])), root(&par, key(t[(k + 1) % 3]))); if a != b { par.insert(a, b); } } }
            let (mut edge, mut vol): (HashMap<_, i32>, HashMap<_, f32>) = Default::default(); for t in &solo { let r = root(&par, key(t[0])); let o = Vec3::from_array(r.map(|x| x as f32 / 8192.0)); let [a, b, c] = t.map(|i| m.verts[i as usize].p() - o); *vol.entry(r).or_default() += a.dot(b.cross(c)); for k in 0..3 { let (a, b) = (key(t[k]), key(t[(k + 1) % 3])); *edge.entry((r, a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 } } }
            let open: HashSet<_> = edge.iter().filter(|(_, d)| **d != 0).map(|(k, _)| k.0).collect(); let against = |t: &[u32; 3]| { let v = t.map(|i| &m.verts[i as usize]); let g = (v[1].p() - v[0].p()).cross(v[2].p() - v[0].p()); g.length() > 1e-8 && g.dot(v[0].n() + v[1].n() + v[2].n()) < 0.0 };
            let flipped = tris.iter().filter(|t| against(t)).count(); let lone: Vec<_> = solo.iter().filter(|t| against(t)).collect(); let wrong = lone.iter().filter(|t| { let r = root(&par, key(t[0])); open.contains(&r) || vol[&r] <= 0.0 }).count();
            println!("winding {n:18} lod{li}: {flipped:4} of {:4} against normals = {:4} leaf backs + {:3} cup undersides + {wrong} wrong", tris.len(), flipped - lone.len(), lone.len() - wrong); if wrong > 0 { bad.push(format!("{n} lod{li}: {wrong}")) } } }
        assert!(bad.is_empty(), "inside out: {bad:?}");
    }
    /// Triangle budgets, shrinking LODs, sane base height, colliders only on wood, rigid wood, and the tint flag on petals of flowers_b and flower_drift_c alone.
    #[test]
    fn ground_flora() {
        let t = std::time::Instant::now(); let all: Vec<_> = entries().par_iter().map(|(n, f)| { let t = std::time::Instant::now(); let b = f(); (*n, b, t.elapsed().as_secs_f32()) }).collect(); println!("ground flora: wall {:.3} s, thread sum {:.3} s", t.elapsed().as_secs_f32(), all.iter().map(|x| x.2).sum::<f32>());
        assert_eq!(all.len(), 25);
        for (n, b, _) in &all { let tr: Vec<usize> = b.lods.iter().map(|l| l.0.tris()).collect(); let (lo, hi) = match *n { "bush_a" | "bush_b" | "bush_c" | "bush_snow" => (600, 1500), "mushroom_a" => (150, 900), "log_a" | "stump_a" => (700, 1500), _ if layer(n) => (200, 700), _ => (150, 600) };
            assert!((lo..=hi).contains(&tr[0]), "{n} {tr:?}"); assert!(b.lods.windows(2).all(|w| w[1].0.tris() < w[0].0.tris() && w[1].1 > w[0].1), "{n} lods"); if n.starts_with("bush") { assert!(tr[3] <= 60, "{n} far {}", tr[3]) }
            if layer(n) { assert!(tr.len() == 4 && tr[1] * 2 <= tr[0] && tr[2] * 100 <= tr[0] * 17 && tr[3] <= 24, "{n} {tr:?}"); let far = b.lods[3].1; assert!(if n.starts_with("litter") { far == 45.0 } else { (60.0..=110.0).contains(&far) }, "{n} switch-out") }
            let wood = matches!(*n, "log_a" | "stump_a"); assert_eq!(wood, !b.shapes.is_empty(), "{n} colliders");
            for (l, _) in &b.lods { assert!(l.bounds().0.y < 0.0, "{n} floats"); assert!(l.verts.iter().all(|v| v.p().is_finite() && v.uv[0].is_finite() && v.uv[1].is_finite()), "{n}");
                assert_eq!(l.verts.iter().any(|v| v.flags & 1 != 0), matches!(*n, "flowers_b" | "flower_drift_c"), "{n} tint"); assert!(l.verts.iter().all(|v| v.flags == 0 || v.col[0] > 200 && v.col[2] > 200), "{n} tinted non-petal");
                if wood || *n == "mushroom_a" { assert!(l.verts.iter().all(|v| v.wind == 0 || v.mat == Mat::Flat as u8 && v.col[1] > v.col[0]), "{n} sways") } } }
    }
}
