//! Broadleaf trees: oak, maple, birch, poplar, in several ages. Every crown is a hand-placed set of a few large lobes of unequal size;
//! a flared trunk forks into stems that reach the lobes, so the gaps between them show pale wood. Highlights live on the top lobes only.
use super::{util::*, Entry};
use glam::*;
use pal_core::{math::*, mesh::*, Mat, Shape};
use std::f32::consts::{PI, TAU};

/// Lobe: x, y, z, radius, vertical squash. Before wind shear.
type Lobe = (f32, f32, f32, f32, f32);
/// Wind lean of the whole tree (tan 7 deg toward +X), eased in from the ground.
const LEAN: f32 = 0.123;
#[derive(Clone, Copy)]
struct Spec {
    seed: u64, /// trunk radius at chest height
    r: f32, /// height where the trunk divides, and the tips of the stems it divides into (first = leader)
    fork: f32, stems: &'static [(f32, f32, f32)], lobes: &'static [Lobe], /// dead bare branches: azimuth, height, length
    snags: &'static [(f32, f32, f32)], bark: Rgb, moss: f32, flare: f32, pal: Palette, card: (f32, f32), /// leaf coverage multiplier
    dens: f32, /// opaque heart of each lobe, fraction of its radius
    core: f32, birch: bool, base: Vec2, scale: f32, /// extra shoulders per lobe
    sat: u32, /// share of the wind lean: 1 in the open, 0 for a street tree that was tied to a stake
    lean: f32,
}
struct Skel { trunk: Vec<Vec3>, tf: f32, stems: Vec<(Vec<Vec3>, f32)>, limbs: Vec<(Vec<Vec3>, f32)>, twigs: Vec<(Vec<Vec3>, f32)>, crown: Vec<Blob>, roots: Vec<(Vec<Vec3>, f32)>, top: f32 }

fn shear(p: Vec3, lean: f32) -> Vec3 { let y = p.y.max(0.0); p + Vec3::X * LEAN * lean * y * smoothstep(-1.0, 3.0, y) }

fn skeleton(s: &Spec) -> Skel {
    let k = s.scale; let mut r = Rng::new(s.seed); let b = vec3(s.base.x, 0.0, s.base.y); let v = |x: f32, y: f32, z: f32| shear(vec3(x, y, z) * k, s.lean) + b * (1.0 + y * 0.12); let w = s.r * k;
    let mut wob = |a: f32| { let q = r.in_disc() * a; vec3(q.x, 0.0, q.y) };
    let f = v(0.0, s.fork, 0.0) + wob(w * 0.55); let tip = |t: (f32, f32, f32)| v(t.0, t.1, t.2);
    let stem = |a: Vec3, e: Vec3, n1: Vec3, n2: Vec3| { let d = e - a; let h = vec3(d.x, 0.0, d.z); [a + h * 0.42 + Vec3::Y * d.y * 0.30 + n1, a + h * 0.76 + Vec3::Y * d.y * 0.64 + n2, e] };
    let lead = stem(f, tip(s.stems[0]), wob(w * 0.8), wob(w * 0.8)); let mut c = vec![b - Vec3::Y * 0.5 * k.max(0.7), v(0.0, s.fork * 0.33, 0.0) + wob(w * 0.25), v(0.0, s.fork * 0.68, 0.0) + wob(w * 0.38), f]; let tf = (c.len() - 1) as f32 / (c.len() + 2) as f32; c.extend(lead);
    let trunk = spline(&c, 31); let stems: Vec<(Vec<Vec3>, f32)> = s.stems[1..].iter().map(|t| { let st = along(&trunk, tf - 0.045 - 0.02 * wob(1.0).x.abs()); let q = stem(st, tip(*t), wob(w * 0.9), wob(w * 0.9)); let mut c = vec![along(&trunk, tf - 0.13), st, st + (q[0] - st) * 0.45]; c.extend(q); (spline(&c, 13), w * 0.66) }).collect();
    let crown: Vec<Blob> = s.lobes.iter().map(|l| { let rr = l.3 * k; Blob { c: v(l.0, l.1, l.2), r: vec3(rr * 1.05, rr * l.4, rr) } }).collect();
    let axes: Vec<(&[Vec3], f32)> = std::iter::once((&trunk[(tf * 30.0) as usize - 1..], w * 0.7)).chain(stems.iter().map(|s| (&s.0[4..], s.1))).collect(); let (mut limbs, mut twigs) = (vec![], vec![]);
    for bl in &crown { let mut best = (f32::MAX, Vec3::ZERO, 0.0); for (p, rad) in &axes { for (i, q) in p.iter().enumerate() { let d = bl.c - *q; let h = vec2(d.x, d.z).length(); let cost = d.length() + (h * 0.55 - d.y).max(0.0) * 2.2; if cost < best.0 { best = (cost, *q, rad * (1.0 - 0.75 * i as f32 / p.len() as f32)) } } }
        let (_, st, rad) = best; let d = bl.c - st; let end = bl.c + d.normalize_or(Vec3::Y) * bl.r.x * 0.25; if d.length() > bl.r.x * 0.45 { let d = end - st; let h = vec3(d.x, 0.0, d.z); let n = d.length() * 0.07;
            limbs.push((spline(&[st - h * 0.04, st + h * 0.24 + Vec3::Y * d.y * 0.20 + wob(n), st + h * 0.60 + Vec3::Y * d.y * 0.50 + wob(n), end], 9), (rad * 0.62).clamp(0.03, w * 0.5))) }
        for i in 0..4 { let a = wob(1.0); let dir = vec3(a.x, [-0.55, -0.25, 0.1, 0.5][i], a.z).normalize(); let q = bl.c + (st - bl.c) * 0.35; let e = bl.c + dir * bl.r * 0.84; twigs.push((vec![q, q.lerp(e, 0.5) + wob(bl.r.x * 0.12), e], (w * 0.11).max(0.014))) } }
    for (a, y, l) in s.snags { let q = trunk.iter().copied().min_by(|p, o| (p.y - y * k).abs().total_cmp(&(o.y - y * k).abs())).unwrap_or(f); let d = hdir(*a) * *l * k; limbs.push((spline(&[q, q + d * 0.35 + Vec3::Y * l * 0.10 * k, q + d * 0.7 + Vec3::Y * l * 0.38 * k + wob(l * 0.08), q + d + Vec3::Y * l * 0.42 * k], 9), w * 0.24)) }
    // every lobe grows smaller shoulders toward its neighbours and outward, so the crown reads as one lumpy mass instead of separate balls
    let mut full = crown.clone(); for (i, b) in crown.iter().enumerate() { let mut near: Vec<(f32, Vec3)> = crown.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| (o.c.distance(b.c) - o.r.x - b.r.x, o.c)).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((gap, o)) = near.first() { if *gap < b.r.x * 1.1 { let d = (*o - b.c).normalize_or(Vec3::Y); full.push(Blob { c: b.c + d * b.r * 0.80 - Vec3::Y * b.r.y * 0.08, r: b.r * 0.62 }) } }
        let a0 = wob(1.0); let a = a0.z.atan2(a0.x); for q in 0..s.sat { let d = hdir(a + q as f32 * 2.4) + Vec3::Y * [-0.35, 0.45, 0.0][q as usize % 3]; full.push(Blob { c: b.c + d.normalize() * b.r * 0.70, r: b.r * vec3(0.60, 0.54, 0.60) }) } }
    let crown = full; let mut roots = vec![]; if s.flare > 0.0 { let n = if w > 0.3 { 6 } else { 4 }; let a0 = s.seed as f32; for i in 0..n { let a = a0 + (i as f32 + wob(0.28).x) / n as f32 * TAU; let l = w * (2.1 + wob(0.7).x) * s.flare.max(0.7); let d = hdir(a); let side = hdir(a + 1.57) * wob(l * 0.25).x; roots.push((vec![b + d * w * 0.20 + Vec3::Y * w * 1.30, b + d * w * 0.95 + Vec3::Y * w * 0.40, /* down on the soil soon: a felled tree is cut at 24 cm, and roots still in the air there made its stump a stool (BASICS 141) */ b + d * w * 1.50 + side * 0.25 + Vec3::Y * w * 0.02, b + d * (w + l * 0.50) + side * 0.6 - Vec3::Y * w * 0.06, b + d * (w + l * 0.74) + side - Vec3::Y * w * 0.45, /* on a slope the lower side of the tree stands free: the tip has to reach the ground there too */ b + d * (w + l * 0.92) + side - Vec3::Y * w * 1.75], w * 0.42)) } }
    let top = crown.iter().map(|b| b.c.y + b.r.y).fold(1.0, f32::max); Skel { trunk, tf, stems, limbs, twigs, crown, roots, top }
}
/// Trunk plus leader radius at path fraction t.
fn trunk_r(s: &Spec, k: &Skel, t: f32) -> f32 { let w = s.r * s.scale; let a = 1.12 - 0.27 * (t / k.tf).min(1.0); let b = lerp(1.0, 0.16, saturate((t - k.tf) / (1.0 - k.tf))); w * a * lerp(1.0, 0.86, smoothstep(k.tf - 0.04, k.tf + 0.06, t)) * b }

/// Patch of earth round the foot, all but level with the ground (higher it looked like a plastic dome); its rim dives under, so that on a slope the lower side stands on soil and not on air.
fn mound(c: Vec3, w: f32, ph: f32, n: usize, near: bool) -> MeshData {
    let mut m = MeshData::new(); let tile = Mat::Dirt.info().tile_m; let rings = [(0.90f32, 0.07f32, 0.55f32), (1.80, 0.0, 0.85), (2.30, -0.60, 0.9)];
    for (r, y, ao) in rings { for i in 0..n { let a = i as f32 / n as f32 * TAU; let wob = 1.0 + 0.13 * (a * 3.0 + ph).sin() + 0.08 * (a * 5.0 - ph * 2.0).sin(); let q = c + hdir(a) * r * w * wob; let p = vec3(q.x, y * w * (1.0 + 0.3 * (a * 2.0 + ph).sin()), q.z); let mut v = Vertex::new(p, (hdir(a) * 0.35 + Vec3::Y).normalize(), vec2(p.x, p.z) / tile); v.mat = Mat::Dirt as u8; v.col = [150, 142, 128, (255.0 * ao) as u8]; m.verts.push(v) } }
    let skip = if near { 1 } else { 2 }; /* far off one band from the trunk to the rim is enough */ for k in 0..3 - skip { for i in 0..n { let (a, b) = ((k * n + i) as u32, (k * n + (i + 1) % n) as u32); let (c, d) = (a + (n * skip) as u32, b + (n * skip) as u32); m.idx.extend([a, b, d, a, d, c]) } } m
}
fn wood(s: &Spec, k: &Skel, crown: &Crown, lod: usize) -> MeshData {
    let (ts, tn, ss, sn, ls, ln) = [(16, 20, 9, 10, 6, 7), (9, 11, 6, 6, 4, 4), (6, 7, 4, 4, 3, 3), (3, 5, 0, 0, 0, 0)][lod]; let ph = s.seed as f32 * 1.7; let w = s.r * s.scale; let y0 = k.trunk[0].y;
    let col = bark_col(s.bark, s.moss, ph); let (birch, bk) = (s.birch, s.bark); let colour = move |t: f32, a: f32, p: Vec3, n: Vec3| { let c = col(t, a, p, n); if birch { mix_rgb(mix_rgb(c, bk, 0.6), [96, 84, 80], smoothstep(0.7, 0.0, p.y + 0.22 * (a * 3.0 + ph).sin()) * 0.8) } else { c } };
    let pw = 1.45f32; let path: Vec<Vec3> = (0..tn).map(|i| along(&k.trunk, (i as f32 / (tn - 1) as f32).powf(pw))).collect();
    // the trunk itself swells towards every root, so a root is the end of a ridge in the bark and not a board leaning on it
    let toes: Vec<f32> = k.roots.iter().map(|(p, _)| { let d = p[1] - p[0]; d.z.atan2(d.x) }).collect(); let toe = move |y: f32, a: f32| { let up = smoothstep(2.3 * w, 0.0, y - y0); toes.iter().map(|c| { let g = (a - c + 3.0 * PI).rem_euclid(TAU) - PI; (-(g / 0.36).powi(2)).exp() }).fold(0.0, f32::max) * 0.72 * up * up };
    let mut m = limb(&path, ts, |t, a| { let t = t.powf(pw); let y = along(&k.trunk, t).y; let ridge = 1.0 + 0.07 * (a * 5.0 + ph + (y - y0) * 0.5).sin() * saturate(1.2 - t) + 0.035 * (a * 3.0 - y * 1.1).sin(); trunk_r(s, k, t) * (flare(y, a, w * 2.0, s.flare * if lod < 2 { 0.16 } else { 0.42 }, 5.0, ph) + if lod < 2 { toe(y, a) } else { 0.0 }) * ridge }, &colour, |_| 0.0);
    if lod < 2 { for (p, r) in &k.roots { let q = spline(p, if lod == 0 { 8 } else { 5 }); /* thin inside the trunk, swelling out of its side, thin again in the soil: no end of the root is ever seen */ m.append(&limb(&q, if lod == 0 { 6 } else { 4 }, |t, _| r * smoothstep(-0.04, 0.38, t) * lerp(1.0, 0.10, smoothstep(0.34, 0.74, t)), &colour, |_| 0.0)); }
        if w > 0.28 && s.pal.snow == 0.0 { m.append(&mound(k.trunk[0], w, ph, if lod == 0 { 10 } else { 6 }, lod == 0)); } }
    if ss > 0 { for (p, r) in &k.stems { let q: Vec<Vec3> = (0..sn).map(|i| along(p, i as f32 / (sn - 1) as f32)).collect(); m.append(&limb(&q, ss, |t, _| r * lerp(1.0, 0.17, t) * lerp(0.55, 1.08, smoothstep(0.0, 0.2, t)), &colour, |_| 0.0)); } }
    if ls > 0 { for (p, r) in &k.limbs { let q: Vec<Vec3> = (0..ln).map(|i| along(p, i as f32 / (ln - 1) as f32)).collect(); m.append(&limb(&q, ls, |t, _| r * lerp(1.0, 0.2, t) * lerp(0.7, 1.12, smoothstep(0.0, 0.12, t)), &colour, |_| 0.0)); } }
    if lod == 0 { for (p, r) in &k.twigs { m.append(&limb(p, 3, |t, _| r * (1.0 - t * 0.75), &colour, |_| 0.0)); } }
    if birch && lod < 2 { m.append(&lenticels(s, k, if lod == 0 { 44 } else { 18 })); }
    // The crown's shadow already darkens the wood below it: bark in the open is a little deeper and bark in the crown keeps most of its light, so the shadow's edge is no hard ring (BASICS 87)
    m.map(|v| { let p = v.p(); v.wind = (wind_at(p, k.top, crown.r.x) * smoothstep(0.0, k.top * 0.5, p.y) * 0.8) as u8; let l = crown.light(p); if !birch { let t = lerp(1.06, 0.84, saturate(l * 1.2)); for c in &mut v.col[..3] { *c = (*c as f32 * t).min(255.0) as u8 } } v.col[3] = (255.0 * lerp(0.80, 1.0, saturate(l * 1.2)) * (0.62 + 0.38 * saturate((p.y + 0.1) / 0.7))) as u8; })
}
/// Dark peeling dashes hugging a birch trunk and its stems.
fn lenticels(s: &Spec, k: &Skel, n: usize) -> MeshData {
    let mut r = Rng::new(s.seed + 91); let mut m = MeshData::new();
    for i in 0..n { let on = if i % 3 == 2 && !k.stems.is_empty() { Some(&k.stems[r.below(k.stems.len())]) } else { None }; let u = (i as f32 + r.f()) / n as f32; let (c, rad, t) = match on { Some((p, w)) => { let u = lerp(0.22, 0.8, r.f()); (along(p, u), w * lerp(1.0, 0.17, u), along(p, u + 0.03) - along(p, u - 0.03)) } None => { let u = lerp(0.10, 0.85, u); (along(&k.trunk, u), trunk_r(s, k, u), along(&k.trunk, u + 0.02) - along(&k.trunk, u - 0.02)) } };
        let t = t.normalize_or(Vec3::Y); let x = t.any_orthonormal_vector(); let y = x.cross(t); let rad = rad * 1.04 + 0.008; let a0 = r.f() * TAU; let half = r.range(0.35, 1.0); let th = r.range(0.016, 0.04) * if r.chance(0.2) { 2.2 } else { 1.0 }; let b = m.verts.len() as u32;
        for j in 0..5 { let u = j as f32 / 4.0 * 2.0 - 1.0; let a = a0 + u * half; let d = x * a.cos() + y * a.sin(); let e = th * (1.0 - u * u) + 0.002; for q in [-1.0f32, 1.0] { let mut v = Vertex::new(c + d * rad + t * q * e, d, vec2(a * 0.2, q * e)); v.mat = Mat::Bark as u8; v.col = [84, 74, 74, 255]; m.verts.push(v) } }
        for j in 0..4u32 { let a = b + j * 2; m.idx.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]) } }
    m
}

/// Crown shading: soft mass normal and palette position. Shade is coloured, never black; the light tone needs height in the crown, an up-facing side and open sky.
fn shade(c: &Crown, b: &Blob, p: Vec3, pal: &Palette, jit: f32) -> (Vec3, Rgb, u8) {
    let out = b.out(p); let n = (out * 0.75 + ((p - c.c) / c.r).normalize_or(Vec3::Y) * 0.65 + Vec3::Y * 0.18).normalize(); let li = c.light(p + out * 0.15 * b.r.x); let h = saturate((p.y - (c.c.y - c.r.y)) / (2.0 * c.r.y));
    let top = smoothstep(0.42, 0.95, h * 0.62 + li * 0.42) * smoothstep(-0.05, 0.75, out.y); let t = 0.08 + 0.42 * saturate(li * 1.25) * (0.72 + 0.28 * saturate(out.y * 0.5 + 0.5)) + 0.50 * top + jit; let mut col = pal.at(saturate(t));
    if pal.snow > 0.0 { let s = smoothstep(0.35, 0.72, out.y * 0.75 + li * 0.45 + jit * 1.5 - (1.0 - pal.snow) * 0.4); col = mix_rgb(col, [236, 243, 251], s) }
    (n, col, (255.0 * lerp(0.5, 1.0, saturate(li * 1.3))) as u8)
}
fn bump(b: usize, d: Vec3) -> f32 { 1.0 + 0.17 * noise3(d * 1.9 + b as f32 * 7.3, 5) + 0.07 * noise3(d * 4.1 + b as f32 * 3.1, 6) }
/// Leaf-cluster cards over the lobes: `n` before culling where lobes meet.
fn foliage(c: &Crown, n: usize, size: (f32, f32), pal: &Palette, seed: u64) -> MeshData {
    let mut r = Rng::new(seed); let mut m = MeshData::new(); let area: Vec<f32> = c.blobs.iter().map(|b| b.r.x * b.r.z + b.r.y * (b.r.x + b.r.z)).collect(); let sum: f32 = area.iter().sum();
    for (bi, b) in c.blobs.iter().enumerate() { let cnt = (n as f32 * area[bi] / sum).round().max(4.0) as usize; let ph = r.f() * TAU; let hue = r.range(-1.0, 1.0) * pal.jitter;
        for i in 0..cnt { let y = 1.0 - 2.0 * (i as f32 + 0.5) / cnt as f32; let a = ph + i as f32 * 2.399963 + r.range(-0.25, 0.25); let q = (1.0 - y * y).max(0.0).sqrt(); let dir = (vec3(a.cos() * q, y, a.sin() * q) + r.on_sphere() * 0.12).normalize(); if dir.y < -0.55 && r.chance(0.35) { continue }
            let tuft = r.chance(0.12); let p = b.c + dir * b.r * bump(bi, dir) * if tuft { r.range(1.0, 1.1) } else { r.range(0.84, 0.99) }; if c.blobs.iter().enumerate().any(|(j, o)| j != bi && o.k(p) < 0.80) { continue }
            let out = b.out(p); let face = (out * if tuft { 0.25 } else { 1.0 } + r.on_sphere() * 0.47).normalize_or(out); let sz = r.range(size.0, size.1) * if tuft { 0.8 } else { 1.0 }; let u = Quat::from_axis_angle(face, r.f() * TAU) * face.any_orthonormal_vector(); let v = face.cross(u); let fold = sz * r.range(0.05, 0.16); let base = m.verts.len() as u32; let jit = r.range(-0.07, 0.07); let warm = saturate(hue * 0.7 + r.range(-0.3, 0.3) * pal.jitter);
            for (k, (cu, cv)) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].iter().enumerate() { let q = p + (u * *cu + v * *cv) * sz - face * if k % 2 == 0 { fold } else { -fold * 0.3 }; let (nn, col, ao) = shade(c, b, p.lerp(q, 0.7), pal, jit); let col = mix_rgb(col, pal.alt, warm * (1.0 - pal.snow)); let mut w = Vertex::new(q, nn, vec2(cu + 0.5, cv + 0.5)); w.mat = Mat::Leaves as u8; w.col = [col[0], col[1], col[2], ao]; w.wind = wind_at(q, c.c.y + c.r.y, c.r.x) as u8; m.verts.push(w) }
            m.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]) } }
    m
}
/// Leafy heart of each lobe: a closed low-poly shell with the middle of the leaf card on every face. Hides the far side of the crown and keeps distant crowns whole.
fn hearts(c: &Crown, k: f32, pal: &Palette, coarse: bool, dim: f32) -> MeshData {
    let base = if coarse { octa() } else { ico() }; let ur = if coarse { 0.10 } else { 0.31 }; let mut o = MeshData::new();
    for (bi, b) in c.blobs.iter().enumerate() { for (fi, t) in base.idx.chunks(3).enumerate() { let id = o.verts.len() as u32; let a0 = (fi * 5 + bi * 3) as f32; for q in 0..3 { let d = base.verts[t[q] as usize].p(); let p = b.c + d * b.r * k; let (n, col, ao) = shade(c, b, b.c + d * b.r * 0.95, pal, -dim); let a = a0 + q as f32 * TAU / 3.0;
        let mut v = Vertex::new(p, n, vec2(0.49 + a.cos() * ur, 0.46 + a.sin() * ur)); v.mat = Mat::Leaves as u8; v.col = [col[0], col[1], col[2], ao]; v.wind = wind_at(p, c.c.y + c.r.y, c.r.x) as u8; o.verts.push(v) } o.idx.extend([id, id + 1, id + 2]) } }
    o
}

fn grow(specs: &[Spec]) -> Built {
    let mut lods: Vec<MeshData> = (0..4).map(|_| MeshData::new()).collect(); let share = specs.len(); let mut shapes = vec![];
    for s in specs { let k = skeleton(s); let c = Crown::new(k.crown.clone()); let area: f32 = c.blobs.iter().map(|b| 4.19 * (b.r.x * b.r.z + b.r.y * (b.r.x + b.r.z))).sum(); let mean = (s.card.0 + s.card.1) * 0.5;
        // card size grows as sqrt(area per card), so coverage is the same at every LOD
        let area = area * 0.62; let n0 = ((area * 3.1 * s.dens / (mean * mean)) as usize).min(1500 / share); let at = |n: usize, q: f32| { let k = (area * 3.1 * s.dens / n as f32).sqrt() / mean * q; (s.card.0 * k, s.card.1 * k) };
        lods[0].append(&wood(s, &k, &c, 0)).append(&hearts(&c, s.core, &s.pal, false, 0.13)).append(&tight(foliage(&c, n0, s.card, &s.pal, s.seed), 0));
        let n1 = (n0 * 2 / 5).min(430 / share); lods[1].append(&wood(s, &k, &c, 1)).append(&hearts(&c, s.core + 0.06, &s.pal, true, 0.16)).append(&tight(foliage(&c, n1, at(n1, 0.92), &s.pal, s.seed), 1));
        let n2 = 90 / share; let c2 = c.merged(12 / share); lods[2].append(&wood(s, &k, &c, 2)).append(&hearts(&c2, 0.86, &s.pal, true, 0.07)).append(&foliage(&c2, n2, at(n2, 0.56), &s.pal, s.seed));
        // the last LOD fits 120 triangles: trunk first, then the most lobes whose hearts and cards still fit (foliage gives every lobe at least four cards), then more cards
        let w3 = wood(s, &k, &c, 3); let room = (120 / share).saturating_sub(w3.tris()); let mut m = (6 / share).max(1);
        let (h3, f3) = loop { let far = c.merged(m); let h = hearts(&far, 0.9, &s.pal, true, 0.05); let mut n = (room.saturating_sub(h.tris()) / 2).clamp(1, 24); let mut f = foliage(&far, n, at(n, 0.36), &s.pal, s.seed);
            while n > 4 * m && h.tris() + f.tris() > room { n -= 1; f = foliage(&far, n, at(n, 0.36), &s.pal, s.seed) } if m == 1 || h.tris() + f.tris() <= room { break (h, f) } m -= 1 };
        lods[3].append(&w3).append(&h3).append(&f3);
        let w = s.r * s.scale; let f = along(&k.trunk, k.tf); let mid = along(&k.trunk, k.tf * 0.6); let y1 = mid.y; shapes.push(Shape::Cyl { c: vec3(mid.x * 0.4 + s.base.x * 0.6, -0.5, mid.z * 0.4 + s.base.y * 0.6), r: w * 1.12, h: y1 + 0.5 }); shapes.push(Shape::Cyl { c: vec3((mid.x + f.x) * 0.5, y1, (mid.z + f.z) * 0.5), r: w, h: f.y - y1 }); }
    Built { lods: lods.into_iter().zip([32.0, 85.0, 240.0, 1100.0]).collect(), shapes }
}

// ---------------------------------------------------------------- species
const OAK: Palette = Palette { dark: [51, 88, 58], mid: [71, 114, 29], lite: [136, 149, 8], alt: [107, 121, 13], jitter: 0.4, snow: 0.0 };
const BASE: Spec = Spec { seed: 1, r: 0.45, fork: 2.6, stems: &[], lobes: &[], snags: &[], bark: [226, 200, 168], moss: 0.6, flare: 1.0, pal: OAK, card: (1.05, 1.55), dens: 1.0, core: 0.60, birch: false, base: Vec2::ZERO, scale: 1.0, sat: 2, lean: 1.0 };

fn oak_young() -> Built { grow(&[Spec { seed: 5, r: 0.15, fork: 1.9, stems: &[(0.15, 4.3, 0.1), (-0.8, 3.2, 0.4)], lobes: &[(0.2, 4.1, 0.0, 1.35, 0.95), (-0.95, 3.0, 0.45, 0.95, 0.85), (0.95, 2.95, -0.45, 0.85, 0.85)], moss: 0.2, flare: 0.7, card: (0.7, 1.05), pal: Palette { mid: [79, 121, 26], ..OAK }, ..BASE }]) }
fn oak_a() -> Built { grow(&[Spec { seed: 11, stems: &[(0.9, 7.4, 0.3), (-2.3, 6.0, -0.5)], lobes: &[(0.7, 7.5, 0.3, 2.25, 0.80), (3.1, 5.7, 0.7, 1.80, 0.78), (-2.6, 6.1, -0.5, 1.95, 0.80), (0.3, 5.0, -2.7, 1.50, 0.76), (0.2, 5.5, 2.8, 1.60, 0.78), (-3.7, 4.1, 1.0, 1.05, 0.75), (4.2, 4.0, -1.1, 0.95, 0.75)], ..BASE }]) }
fn oak_b() -> Built { grow(&[Spec { seed: 27, r: 0.54, fork: 1.75, stems: &[(1.4, 5.9, -0.6), (-2.6, 5.2, 0.6), (0.6, 5.0, 2.8)], lobes: &[(1.5, 6.1, -0.7, 2.10, 0.72), (-2.7, 5.5, 0.5, 2.00, 0.70), (0.5, 5.3, 3.0, 1.60, 0.72), (4.3, 4.6, 0.4, 1.60, 0.70), (-0.6, 4.7, -3.2, 1.45, 0.70), (-4.8, 3.8, -0.8, 1.20, 0.72), (3.5, 3.6, -2.7, 0.95, 0.75)], moss: 0.8, flare: 1.15, pal: Palette { dark: [55, 88, 54], mid: [83, 116, 26], lite: [146, 148, 4], alt: [119, 117, 20], ..OAK }, ..BASE }]) }
fn oak_c() -> Built { grow(&[Spec { seed: 43, r: 0.44, fork: 4.2, stems: &[(-0.5, 9.8, 0.2), (1.9, 8.0, -0.6)], lobes: &[(-0.7, 10.0, 0.2, 1.95, 0.95), (2.0, 8.1, -0.7, 1.75, 0.90), (-2.2, 7.4, 0.9, 1.60, 0.88), (0.4, 7.0, 2.3, 1.35, 0.85), (-0.6, 6.2, -2.2, 1.25, 0.82), (2.7, 5.6, 1.2, 0.95, 0.80)], pal: Palette { dark: [43, 82, 60], mid: [59, 106, 37], lite: [117, 143, 22], alt: [86, 114, 29], ..OAK }, ..BASE }]) }
fn oak_old() -> Built { grow(&[Spec { seed: 61, r: 0.82, fork: 2.3, stems: &[(1.0, 8.2, 1.0), (-3.4, 7.0, -0.8), (3.6, 6.4, -1.6)], lobes: &[(0.8, 8.7, 1.1, 2.60, 0.74), (-3.7, 7.3, -0.9, 2.35, 0.74), (4.3, 6.8, -1.7, 2.15, 0.72), (0.2, 6.6, 4.0, 1.75, 0.70), (-5.7, 5.4, 1.0, 1.55, 0.72), (6.3, 5.2, 0.6, 1.50, 0.72), (-0.6, 5.8, -3.6, 1.75, 0.70)], snags: &[(2.2, 3.4, 3.2), (5.2, 4.4, 2.2)], moss: 1.0, flare: 1.35, bark: [214, 194, 168], card: (1.2, 1.75), pal: Palette { dark: [52, 84, 56], mid: [73, 108, 29], lite: [138, 144, 20], alt: [115, 112, 26], ..OAK }, ..BASE }]) }

/// Street trees: a round, lightly clipped crown over a bare trunk, clear to 2.6 m even at the smallest size the city uses (0.92). Named `oak_` because
/// harvest, felling, falling leaves and the colour on the map all go by that prefix. No roots and no lean: they stand in an iron grate (`city/tree_grate`).
const STREET: Spec = Spec { r: 0.155, fork: 2.75, bark: [208, 190, 164], moss: 0.0, flare: 0.0, card: (0.62, 0.92), core: 0.66, sat: 0, lean: 0.0, pal: Palette { dark: [52, 88, 50], mid: [86, 124, 32], lite: [152, 164, 30], alt: [116, 134, 24], jitter: 0.3, snow: 0.0 }, ..BASE };
/// Ball, 6 m.
fn oak_street_a() -> Built { grow(&[Spec { seed: 131, stems: &[(0.05, 5.3, 0.0), (0.75, 4.5, 0.35), (-0.70, 4.6, -0.40)], lobes: &[(0.0, 4.62, 0.0, 1.24, 1.02), (0.76, 4.66, 0.16, 0.92, 0.96), (0.10, 4.56, 0.80, 0.88, 0.96), (-0.74, 4.68, 0.26, 0.92, 0.96), (-0.32, 4.58, -0.76, 0.88, 0.96), (0.50, 4.66, -0.64, 0.86, 0.96), (0.44, 3.98, 0.30, 0.86, 0.82), (-0.48, 3.96, 0.20, 0.86, 0.82), (0.04, 3.98, -0.50, 0.84, 0.82), (0.34, 5.30, 0.16, 0.88, 0.94), (-0.36, 5.28, -0.10, 0.90, 0.94)], ..STREET }]) }
/// Upright oval, 7 m.
fn oak_street_b() -> Built { grow(&[Spec { seed: 137, r: 0.165, stems: &[(0.0, 6.2, 0.05), (0.60, 4.7, -0.30), (-0.55, 5.2, 0.35)], lobes: &[(0.0, 4.80, 0.0, 1.10, 1.22), (0.68, 4.42, 0.26, 0.80, 1.05), (-0.22, 4.34, 0.74, 0.78, 1.05), (-0.72, 4.50, -0.20, 0.80, 1.05), (0.20, 4.40, -0.74, 0.78, 1.05), (-0.04, 3.76, 0.0, 0.84, 0.80), (0.46, 5.48, 0.26, 0.78, 1.05), (-0.50, 5.56, -0.06, 0.80, 1.05), (0.02, 6.06, 0.04, 0.82, 0.95)], ..STREET }]) }
/// Low and broad, 5.4 m, a little fuller on one side.
fn oak_street_c() -> Built { grow(&[Spec { seed: 149, r: 0.17, stems: &[(-0.05, 4.9, 0.0), (0.95, 4.2, -0.30), (-0.85, 4.3, 0.45)], lobes: &[(0.0, 4.34, 0.0, 1.26, 0.92), (0.92, 4.38, -0.10, 0.94, 0.88), (0.42, 4.30, 0.84, 0.90, 0.88), (-0.52, 4.36, 0.78, 0.90, 0.88), (-0.94, 4.44, -0.10, 0.96, 0.88), (-0.38, 4.32, -0.84, 0.90, 0.88), (0.54, 4.36, -0.76, 0.88, 0.88), (0.52, 3.82, 0.32, 0.92, 0.70), (-0.56, 3.82, 0.24, 0.92, 0.70), (0.04, 3.80, -0.58, 0.90, 0.70), (0.44, 4.88, 0.14, 0.92, 0.84), (-0.46, 4.92, -0.06, 0.94, 0.84)], ..STREET }]) }

const CRIMSON: Palette = Palette { dark: [134, 46, 64], mid: [210, 66, 52], lite: [250, 132, 70], alt: [224, 134, 56], jitter: 0.35, snow: 0.0 };
/// Green maple: yellower and lighter than the oaks, so mixed woods show two greens.
const MAPLE: Palette = Palette { dark: [65, 86, 48], mid: [109, 120, 21], lite: [200, 168, 38], alt: [153, 130, 25], jitter: 0.4, snow: 0.0 };
const GOLD: Palette = Palette { dark: [150, 88, 54], mid: [222, 146, 48], lite: [252, 206, 92], alt: [232, 116, 52], jitter: 0.35, snow: 0.0 };
fn maple_young() -> Built { grow(&[Spec { seed: 51, r: 0.13, fork: 1.5, stems: &[(0.0, 4.2, 0.0), (0.6, 3.2, 0.5)], lobes: &[(0.0, 4.0, 0.0, 1.15, 1.15), (0.55, 2.75, 0.4, 0.95, 1.0), (-0.6, 2.7, -0.4, 0.90, 1.0)], moss: 0.0, flare: 0.6, bark: [218, 196, 180], card: (0.65, 0.95), pal: GOLD, ..BASE }]) }
fn maple_a() -> Built { grow(&[Spec { seed: 58, r: 0.34, fork: 2.2, stems: &[(0.2, 7.9, 0.0), (-1.3, 6.0, 0.7), (1.4, 5.8, -0.8)], lobes: &[(0.1, 8.2, 0.0, 1.75, 1.05), (-1.6, 6.2, 0.8, 1.65, 0.98), (1.7, 6.1, -0.8, 1.60, 0.98), (0.6, 5.0, 1.9, 1.40, 0.92), (-0.7, 4.8, -1.9, 1.40, 0.92), (2.3, 4.2, 0.9, 0.95, 0.88)], moss: 0.3, flare: 0.8, bark: [214, 192, 176], card: (0.95, 1.4), pal: MAPLE, ..BASE }]) }
fn maple_c() -> Built { grow(&[Spec { seed: 74, r: 0.36, fork: 2.5, stems: &[(-0.3, 8.6, 0.2), (1.7, 6.6, 0.5), (-1.6, 6.0, -0.9)], lobes: &[(-0.4, 9.0, 0.2, 1.65, 1.10), (1.9, 6.9, 0.6, 1.60, 1.02), (-1.9, 6.4, -1.0, 1.55, 0.98), (0.4, 5.4, -2.0, 1.40, 0.92), (-0.4, 5.3, 2.0, 1.45, 0.92), (-2.6, 4.5, 0.6, 1.00, 0.88), (2.8, 4.9, -0.7, 1.05, 0.88)], moss: 0.3, flare: 0.8, bark: [214, 192, 176], card: (0.95, 1.4), pal: CRIMSON, ..BASE }]) }
fn maple_b() -> Built { grow(&[Spec { seed: 66, r: 0.30, fork: 1.3, stems: &[(1.0, 7.2, 0.4), (-1.6, 6.4, -0.6), (0.4, 5.8, -1.8)], lobes: &[(1.2, 7.5, 0.5, 1.75, 0.92), (-1.9, 6.7, -0.6, 1.70, 0.92), (0.4, 6.0, -2.3, 1.40, 0.88), (2.9, 5.5, -0.5, 1.20, 0.86), (-0.6, 5.4, 2.1, 1.35, 0.88), (-3.2, 4.8, 0.7, 0.95, 0.85)], moss: 0.3, flare: 0.8, bark: [222, 200, 180], card: (0.95, 1.4), pal: GOLD, ..BASE }]) }
fn maple_old() -> Built { grow(&[Spec { seed: 69, r: 0.52, fork: 2.0, stems: &[(-0.4, 9.2, 0.3), (2.4, 7.4, 0.6), (-2.4, 7.0, -1.0)], lobes: &[(-0.6, 9.6, 0.3, 2.15, 0.98), (2.7, 7.7, 0.6, 1.95, 0.92), (-2.9, 7.3, -1.1, 1.90, 0.92), (0.2, 6.4, -2.6, 1.60, 0.86), (0.0, 6.6, 2.8, 1.65, 0.88), (3.9, 5.2, -1.2, 1.15, 0.85), (-3.9, 5.0, 1.2, 1.10, 0.85)], snags: &[(4.1, 3.6, 2.0)], moss: 0.5, flare: 1.1, bark: [206, 186, 172], card: (1.1, 1.6), pal: Palette { dark: [146, 58, 56], mid: [222, 96, 48], lite: [252, 164, 76], alt: [236, 170, 66], jitter: 0.5, snow: 0.0 }, ..BASE }]) }

const BIRCH: Palette = Palette { dark: [102, 138, 53], mid: [184, 187, 33], lite: [240, 218, 85], alt: [230, 193, 73], jitter: 0.4, snow: 0.0 };
const BB: Spec = Spec { r: 0.17, bark: [255, 252, 244], moss: 0.0, flare: 0.65, pal: BIRCH, card: (0.62, 0.98), dens: 0.86, core: 0.50, birch: true, ..BASE };
fn birch_young() -> Built { grow(&[Spec { seed: 74, r: 0.075, fork: 1.7, stems: &[(0.1, 4.6, 0.0), (-0.5, 3.5, 0.3)], lobes: &[(0.1, 4.6, 0.0, 0.70, 1.35), (-0.55, 3.45, 0.3, 0.62, 1.1), (0.5, 3.0, -0.3, 0.58, 1.05)], card: (0.5, 0.78), ..BB }]) }
fn birch_a() -> Built { grow(&[Spec { seed: 71, fork: 3.0, stems: &[(0.3, 10.0, 0.0), (-1.1, 8.0, 0.5)], lobes: &[(0.30, 9.7, 0.0, 1.05, 1.55), (-1.05, 8.0, 0.45, 1.10, 1.35), (1.05, 7.5, -0.45, 1.10, 1.30), (0.0, 6.0, -1.15, 0.95, 1.25), (-0.95, 5.5, 0.9, 0.90, 1.20), (1.35, 5.3, 0.7, 0.80, 1.15)], ..BB }]) }
fn birch_b() -> Built { grow(&[
    Spec { seed: 82, r: 0.15, fork: 4.0, stems: &[(0.9, 9.2, 0.2), (1.7, 7.0, 0.9)], lobes: &[(0.85, 9.0, 0.2, 1.00, 1.6), (1.6, 6.9, 0.8, 0.95, 1.3), (0.5, 6.4, -0.8, 0.85, 1.25)], base: vec2(0.26, 0.06), ..BB },
    Spec { seed: 85, r: 0.13, fork: 3.0, stems: &[(-1.6, 7.4, -0.3), (-0.8, 5.6, -1.3)], lobes: &[(-1.45, 7.3, -0.3, 1.0, 1.45), (-0.8, 5.6, -1.2, 0.85, 1.2), (-1.9, 5.4, 0.5, 0.80, 1.15)], base: vec2(-0.24, -0.1), ..BB }]) }
fn birch_old() -> Built { grow(&[Spec { seed: 88, r: 0.26, fork: 2.4, stems: &[(0.8, 11.4, 0.2), (-2.0, 9.0, 0.4), (1.9, 7.8, -1.2)], lobes: &[(0.7, 11.1, 0.2, 1.35, 1.45), (-1.75, 9.1, 0.4, 1.35, 1.25), (1.9, 8.4, -1.1, 1.30, 1.25), (-0.1, 7.6, 1.6, 1.15, 1.15), (-1.7, 6.6, -1.1, 1.05, 1.15), (2.6, 6.3, 0.6, 0.95, 1.10)], snags: &[(1.0, 4.4, 1.5)], card: (0.72, 1.1), ..BB }]) }

const POPLAR: Palette = Palette { dark: [50, 98, 88], mid: [102, 152, 112], lite: [198, 224, 168], alt: [136, 170, 104], jitter: 0.3, snow: 0.0 };
const PB: Spec = Spec { r: 0.27, fork: 3.0, bark: [230, 222, 200], moss: 0.3, flare: 0.8, pal: POPLAR, card: (0.75, 1.15), core: 0.62, sat: 1, ..BASE };
fn poplar_young() -> Built { grow(&[Spec { seed: 92, r: 0.10, fork: 1.5, stems: &[(0.0, 5.6, 0.0), (0.25, 3.4, 0.2)], lobes: &[(0.0, 4.9, 0.0, 0.58, 2.5), (0.12, 3.5, 0.12, 0.74, 1.9), (-0.15, 2.6, -0.12, 0.66, 1.4)], card: (0.55, 0.85), ..PB }]) }
fn poplar_a() -> Built { grow(&[Spec { seed: 95, stems: &[(0.0, 12.6, 0.0), (0.7, 8.0, 0.4), (-0.7, 7.2, -0.4)], lobes: &[(0.05, 11.0, 0.0, 0.95, 3.0), (0.40, 8.2, 0.30, 1.20, 2.4), (-0.50, 7.0, -0.25, 1.25, 2.3), (0.35, 5.0, -0.40, 1.20, 1.6), (-0.35, 4.4, 0.45, 1.05, 1.4)], ..PB }]) }
fn poplar_old() -> Built { grow(&[Spec { seed: 97, r: 0.42, fork: 2.6, stems: &[(0.5, 14.6, 0.0), (-1.1, 11.0, 0.5), (1.3, 8.6, -0.6)], lobes: &[(0.4, 12.8, 0.0, 1.15, 2.7), (-0.95, 10.2, 0.4, 1.20, 2.3), (0.8, 8.9, -0.4, 1.50, 1.8), (-0.6, 6.8, -0.5, 1.45, 1.6), (0.8, 5.4, 0.6, 1.25, 1.4)], snags: &[(3.4, 4.0, 1.4)], card: (0.9, 1.3), ..PB }]) }

fn oak_snow_a() -> Built { grow(&[Spec { seed: 12, r: 0.44, fork: 2.3, stems: &[(0.6, 6.8, 0.2), (-2.2, 5.6, 0.4)], lobes: &[(0.5, 7.0, 0.2, 2.10, 0.74), (-2.6, 5.7, 0.4, 1.75, 0.72), (2.9, 5.2, -0.5, 1.65, 0.72), (0.2, 4.7, -2.6, 1.35, 0.72), (0.4, 4.9, 2.6, 1.40, 0.72)], bark: [206, 192, 184], moss: 0.0, pal: Palette { dark: [66, 96, 98], mid: [98, 128, 104], lite: [146, 164, 122], alt: [150, 136, 98], jitter: 0.3, snow: 0.9 }, ..BASE }]) }

pub fn entries() -> Vec<Entry> { vec![("oak_a", oak_a), ("oak_b", oak_b), ("oak_c", oak_c), ("oak_young", oak_young), ("oak_old", oak_old), ("oak_street_a", oak_street_a), ("oak_street_b", oak_street_b), ("oak_street_c", oak_street_c), ("maple_a", maple_a), ("maple_b", maple_b), ("maple_c", maple_c), ("maple_young", maple_young), ("maple_old", maple_old),
    ("birch_a", birch_a), ("birch_b", birch_b), ("birch_young", birch_young), ("birch_old", birch_old), ("poplar_a", poplar_a), ("poplar_young", poplar_young), ("poplar_old", poplar_old), ("oak_snow_a", oak_snow_a)] }
