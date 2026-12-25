//! Rocks, cliffs, the arch and the sea stack. A formation is a smooth union of a few chunks; each chunk is a bevelled intersection of tilted
//! planes (leaning sides, face breaks, corner and rim chops) whose sides are pushed in and out by shared, gently dipping strata.
//! Turf, moss and snow are real shells: the rock grown by `t` and kept only near up-facing surfaces, so they get a rounded hanging lip.
//! Meshes are simplified from a dense surface net, then normals (area weighted), AO and colours are rebuilt from the field at every LOD.
use super::util::{box_uv, hdir, strip, Built, Rgb, UPRIGHT};
use super::Entry;
use glam::*;
use pal_core::{math::*, mesh::*, phys, Mat, Shape};
use rayon::prelude::*;
use std::collections::HashMap;

/// `side` = response to the block relief, `ax` = which horizontal axis of the chunk the face normal follows.
#[derive(Clone)]
struct Plane { n: Vec3, d: f32, side: f32, ax: usize }
/// `prof` = hard cap thickness, its overhang, height and depth of the soft band under it. `neg` = blocks knocked out.
#[derive(Clone)]
struct Chunk { pl: Vec<Plane>, k: f32, c: Vec3, h: Vec3, yaw: f32, gain: f32, prof: [f32; 4], neg: Vec<Chunk>, seed: i32 }
/// x, z, width, height, depth, yaw in degrees, underside height (None = runs into the ground).
type Spec = (f32, f32, f32, f32, f32, f32, Option<f32>);
/// Bevel, side lean range (deg), facet planes per side, their tilt (rad), rim slant strength, chance that a side tucks in at the ground, strata gain,
/// shared slant heading, share of chunks that get a spalled block knocked out, small notches along the vertical corners, strength of cap over soft band.
#[derive(Clone, Copy)]
struct Style { k: f32, lean: (f32, f32), facets: usize, tilt: (f32, f32), slant: f32, tuck: f32, gain: (f32, f32), diag: f32, spall: f32, nick: usize, prof: f32 }
/// Shell of another material: thickness, reach down from the rim, slope margin, rounding, lowest y, how patchy (0..1), shell depth below the surface,
/// bit mask of the chunks whose tops carry it, how far the edge wanders in from the rim (metres, 0 = not at all).
#[derive(Clone, Copy)]
struct Cap { mat: Mat, t: f32, h: f32, m: f32, k: f32, y0: f32, patchy: f32, tint: Rgb, deep: f32, on: u32, rim: f32 }
/// Jointed relief: gently dipping bands split into staggered blocks, each pushed in or out and slightly tilted, with a soft groove between.
struct Strata { bands: Vec<(f32, f32)>, amp: f32, wide: f32, tilt: f32, dip: Vec2, warp: f32, wf: f32, groove: f32, gw: f32 }
struct Rock { ch: Vec<Chunk>, lean: Vec2, join: f32, st: Strata, cut: Vec<Plane>, cap: Option<Cap>, seed: u32, nf: f32, base: f32, moss: f32 }

fn dir(a: f32) -> Vec3 { vec3(a.cos(), 0.0, a.sin()) }
fn tilt(a: f32, up: f32) -> Vec3 { dir(a) * up.cos() + Vec3::Y * up.sin() }

/// One convex block, sometimes with a corner block knocked out.
fn chunk(r: &mut Rng, s: Spec, y: &Style) -> Chunk {
    let (x, z, w, h, d, yaw, floor) = s; let y0 = floor.unwrap_or(0.0); let hh = h - y0; let yr = -yaw.to_radians(); let half = [w * 0.5, d * 0.5]; let c = vec3(x, y0, z); let mid = c + Vec3::Y * hh * 0.5; let small = half[0].min(half[1]);
    let mut pl: Vec<Plane> = vec![]; let a: [f32; 4] = std::array::from_fn(|i| yr + i as f32 * std::f32::consts::FRAC_PI_2 + r.range(-0.12, 0.12)); let ln: [f32; 4] = std::array::from_fn(|_| r.range(y.lean.0, y.lean.1).to_radians());
    let axis = Vec2::from_angle(yr); let mut add = |n: Vec3, p: Vec3, cut: f32, side: f32| { let n = n.normalize(); pl.push(Plane { n, d: n.dot(p) - cut, side, ax: (n.xz().dot(axis).abs() < n.xz().perp_dot(axis).abs()) as usize }) };
    for i in 0..4 { add(tilt(a[i], ln[i]), mid + dir(a[i]) * half[i % 2], 0.0, r.range(0.7, 1.0)) } let top = c + Vec3::Y * hh; add(Vec3::Y + dir(y.diag + r.range(-0.8, 0.8)) * r.range(0.04, 0.12), top, 0.0, 0.0); // the first five planes are the quick reject test
    for i in 0..4 { let (di, hf, ot) = (dir(a[i]), half[i % 2], half[(i + 1) % 2]); let t = vec3(-di.z, 0.0, di.x);
        // shallow facets: planes through points of the face, turned away from it, spread along it so each one trims a different part
        for j in 0..y.facets { let u = (j as f32 + r.range(0.2, 0.8)) / y.facets as f32 * 2.0 - 1.0; let v = r.range(-0.42, 0.42); let yaw = u * r.range(y.tilt.0, y.tilt.1); let pit = v * r.range(0.2, 0.9) * y.tilt.1 * 1.6; let q = mid + di * hf + t * u * ot * 0.62 + Vec3::Y * hh * v - di * (ln[i].tan() * hh * v); add(tilt(a[i] + yaw, ln[i] + pit), q, small * 0.02, r.range(0.3, 1.0)); }
        if r.chance(y.tuck) { add(tilt(a[i], -r.range(0.2, 0.5)), c + di * hf + Vec3::Y * hh * r.range(0.08, 0.24), 0.0, 0.0) } }
    for i in 0..4 { let j = (i + 1) % 4; let b = a[i] + 0.785 + r.range(-0.3, 0.3); let q = mid + dir(a[i]) * half[i % 2] + dir(a[j]) * half[j % 2]; add(tilt(b, r.range(y.lean.0, y.lean.1 + 8.0).to_radians()), q, small * r.range(0.2, 0.62), r.range(0.2, 0.9)); }
    // one big slanted chop along the shared heading, then smaller rim chops
    let sb = y.diag + r.range(-0.5, 0.5); add(tilt(sb, r.range(0.75, 1.05)), top + dir(sb) * small * lerp(0.75, r.range(-0.1, 0.4), y.slant), 0.0, 0.1);
    for i in 0..4 { if !r.chance(0.8) { continue } let q = top + dir(a[i]) * (half[i % 2] - ln[i].tan() * hh * 0.5); add(tilt(a[i] + r.range(-0.45, 0.45), r.range(0.45, 0.95)), q, small.min(hh) * r.range(0.06, 0.26), 0.2); }
    if floor.is_some() { add(-Vec3::Y + dir(r.f() * std::f32::consts::TAU) * 0.08, c, 0.0, 0.0); for i in 0..4 { add(tilt(a[i], -r.range(0.7, 0.95)), c + dir(a[i]) * half[i % 2], small.min(hh) * r.range(0.05, 0.2), 0.0) } }
    let plain = Style { facets: 0, slant: 0.0, spall: 0.0, nick: 0, prof: 0.0, tuck: 0.0, lean: (-9.0, 4.0), gain: (0.0, 0.0), k: y.k * 0.6, ..*y }; let mut neg = vec![];
    // a block missing from corner i at height v
    let gone = |r: &mut Rng, i: usize, v: f32, w: f32, h: f32, d: f32, yaw: f32| { let j = (i + 1) % 4; let lo = (v - 0.5) * hh; let q = c + dir(a[i]) * (half[i % 2] - ln[i].tan() * lo) + dir(a[j]) * (half[j % 2] - ln[j].tan() * lo); let y1 = y0 + hh * v; chunk(r, (q.x, q.z, w, y1 + h, d, yaw, Some(y1)), &plain) };
    if r.chance(y.spall) { let i = r.below(4); let v = r.range(0.45, 0.72); let big = half[0].max(half[1]); let (w, h, d) = (big * r.range(0.7, 1.3), hh * r.range(0.2, 0.55), small * r.range(0.7, 1.1)); let h = if y.prof > 0.6 { hh * (1.05 - v) } else { h }; // on a cliff the gap runs out through the top, or it looks like a window
        let t = yaw + r.range(-22.0, 22.0) + if i.is_multiple_of(2) { 90.0 } else { 0.0 }; neg.push(gone(r, i, v, w, h, d, t)) }
    for q in 0..y.nick { let v = if r.chance(0.6) { r.range(0.02, 0.3) } else { r.range(0.84, 0.95) }; let s = small * r.range(0.2, 0.5); let (w, h, d, t) = (s * r.range(1.0, 1.8), s * r.range(0.9, 2.6), s, yaw + r.range(32.0, 58.0)); neg.push(gone(r, q % 4, v, w, h, d, t)) }
    let e = y.prof * (hh / 9.0).clamp(0.3, 1.25) * smoothstep(2.0, 6.5, w) * if r.chance(0.3) { 0.65 } else { 1.0 }; let prof = [r.range(0.9, 1.5) * e, r.range(0.16, 0.34) * e, r.range(0.9, 1.6) * e, r.range(0.35, 0.7) * e];
    Chunk { pl, k: y.k, c, h: vec3(w, hh, d) * 0.5, yaw: yr, gain: r.range(y.gain.0, y.gain.1), prof, neg, seed: r.below(9999) as i32 }
}
/// Bevelled max of planes: only the two nearest planes blend, so cost is one pass and corners stay crisp.
fn hull(pl: &[Plane], p: Vec3, s: [f32; 2], k: f32, stop: f32) -> f32 {
    let (mut a, mut b) = (-1e9f32, -1e9f32);
    for q in pl { let v = q.n.dot(p) - q.d + q.side * s[q.ax]; if v > a { b = a; a = v; if a > stop { return a } } else if v > b { b = v } }
    let h = ((k - (a - b)) / k).max(0.0); a + h * h * k * 0.25
}
impl Chunk {
    /// Relief of the hard cap over the soft band: negative = pushed out. `y` is the dipping height, `n` breaks the band up along the face.
    fn ledge(&self, y: f32, n: f32) -> f32 { let [cap, over, high, deep] = self.prof; if over <= 0.0 { return 0.0 } let t = self.c.y + self.h.y * 2.0 - y + n * 0.25 * cap; if t > cap + high * 1.5 { return 0.0 } let e = 0.09 + 0.05 * cap; let a = smoothstep(cap - e, cap + e, t); lerp(-over * smoothstep(0.7, -0.4, n), deep * smoothstep(-0.75, 0.15, n) * (1.0 - smoothstep(cap + high * 0.55, cap + high * 1.3, t)), a) }
}
impl Strata {
    #[allow(clippy::too_many_arguments)]
    fn new(r: &mut Rng, lo: f32, hi: f32, band: (f32, f32), amp: f32, wide: f32, tilt: f32, groove: f32, gw: f32, warp: f32) -> Self { let mut y = lo; let mut bands = vec![]; while y < hi + band.1 { y += r.range(band.0, band.1); bands.push((y, r.f())); } Strata { bands, amp, wide, tilt, dip: vec2(0.11, 0.05), warp, wf: 0.5 / wide, groove, gw } }
    /// Nearest band, its neighbour across the closest boundary, blend toward it (0..0.5) and distance to that boundary.
    fn band(&self, p: Vec3, seed: u32) -> (usize, usize, f32, f32, f32) {
        let y = p.y + self.dip.dot(p.xz()) + self.warp * noise2(p.xz() * self.wf, seed); let n = self.bands.len(); let i = self.bands.iter().position(|b| y < b.0).unwrap_or(n - 1); let up = self.bands[i].0 - y; let dn = if i > 0 { y - self.bands[i - 1].0 } else { 9.0 };
        let (near, o) = if up < dn { (up, (i + 1).min(n - 1)) } else { (dn, i.saturating_sub(1)) }; (i, o, 0.5 - 0.5 * smoothstep(0.0, self.gw, near), near, y)
    }
    fn hue(&self, p: Vec3, seed: u32) -> f32 { let (i, o, t, _, _) = self.band(p, seed); lerp(self.bands[i].1, self.bands[o].1, t) }
    /// Offset of one block row at horizontal coordinate u.
    fn row(&self, b: usize, u: f32, y: f32, s: i32) -> (f32, f32) {
        let u = u / self.wide + hash2(b as i32, s, 3); let c = u.floor(); let f = u - c; let c = c as i32; let edge = |k: i32| 0.3 * (hash2(k, b as i32, s as u32) - 0.5); let (l, h) = (edge(c), 1.0 + edge(c + 1)); let c = if f < l { c - 1 } else if f > h { c + 1 } else { c }; let (l, h) = (c as f32 + edge(c), c as f32 + 1.0 + edge(c + 1)); let (dl, dh) = ((u - l) * self.wide, (h - u) * self.wide);
        let top = self.bands[b].0; let v = |k: i32| { let q = |z| hash2(k, b as i32 * 7 + z, s as u32) - 0.5; self.amp * (q(1) + 0.35) + self.tilt * (q(2) * 2.0 * (u - k as f32 - 0.5) * self.wide + q(3) * 2.0 * (y - top + 0.7 * self.gw)) }; let (near, o) = if dl < dh { (dl, c - 1) } else { (dh, c + 1) };
        (lerp(v(c), v(o), 0.5 - 0.5 * smoothstep(0.0, self.gw, near)), near)
    }
    fn at(&self, bd: &(usize, usize, f32, f32, f32), u: f32, s: i32, mask: f32) -> f32 {
        let (a, na) = self.row(bd.0, u, bd.4, s); let v = if bd.2 > 0.001 { lerp(a, self.row(bd.1, u, bd.4, s).0, bd.2) } else { a }; let g = |d: f32| { let q = (d / self.gw).powi(2); 1.0 / (1.0 + q * q * 6.0) }; v + self.groove * mask * g(bd.3).max(0.8 * g(na))
    }
}
impl Rock {
    fn f(&self, p: Vec3) -> f32 {
        let p = p - vec3(self.lean.x, 0.0, self.lean.y) * p.y;
        let n = noise3(p * self.nf, self.seed); let mask = smoothstep(-0.35, 0.35, n + 0.25); let bd = self.st.band(p, self.seed); let mut d = 1e9f32; let slack = self.st.amp * 1.3 + self.ch.iter().map(|c| c.prof[1]).fold(0.0, f32::max);
        for c in &self.ch { if c.pl[..5].iter().any(|q| q.n.dot(p) - q.d - slack > d + self.join) { continue } let l = Vec2::from_angle(-c.yaw).rotate(p.xz() - c.c.xz()); let e = c.ledge(bd.4, n); let s = [l.y, l.x].map(|u| self.st.at(&bd, u + 50.0, c.seed, mask) * c.gain + e); let v = hull(&c.pl, p, s, c.k * (1.0 + 0.7 * n), d + self.join); if v < d + self.join { let v = c.neg.iter().fold(v, |v, g| if v > -1.5 * g.h.max_element() { let w = hull(&g.pl, p, [0.0; 2], g.k, 1e9); if w > g.k + 0.02 - v.min(0.0) { v } else { sdf::ss(v, w, g.k) } } else { v }); d = if d > 1e8 { v } else { sdf::su(d, v, self.join) } } }
        if !self.cut.is_empty() { let v = hull(&self.cut, p, [0.35 * n; 2], 0.4, 1e9); d = sdf::ss(d, v, 0.3) }
        d
    }
    /// Plan distance to the tops of the chunks that carry the shell.
    fn zone(&self, c: &Cap, p: Vec3) -> f32 {
        if c.on == !0 { return -9.0 } let p = p - vec3(self.lean.x, 0.0, self.lean.y) * p.y; let mut d = 1e9f32;
        for (i, k) in self.ch.iter().enumerate() { if c.on >> i & 1 == 1 { let l = Vec2::from_angle(-k.yaw).rotate(p.xz() - k.c.xz()).abs() - k.h.xz(); let top = k.c.y + k.h.y * 2.0; d = d.min(l.max_element().max(top - if k.prof[1] > 0.05 { 0.2 + 0.7 * k.prof[0] } else { 1.0 } - p.y).max(p.y - top - 0.7)) } } d
    }
    /// Shell field given the rock distance at p.
    fn g(&self, c: &Cap, p: Vec3, d0: f32) -> f32 {
        if d0 > c.t * 3.0 + 0.1 { return d0 - c.t * 1.5 } else if d0 < -c.deep * 1.6 { return -d0 - c.deep } let z = self.zone(c, p); if z > 0.6 { return z.max(d0 - c.t) }
        let q = p.xz() * (0.4 / c.h.max(0.05)); let n = noise2(q, self.seed + 5); let l = noise2(q * 0.23, self.seed + 6);
        let t = c.t * (1.0 + 0.3 * n); let h = c.h * (1.0 + 0.34 * n - c.patchy * 0.5 * (l + 0.1).max(0.0)); let d1 = self.f(p + Vec3::Y * h);
        let mut mask = sdf::si(c.m + c.patchy * 0.8 * c.h * (l - 0.1).max(0.0) - (d1 - d0), c.y0 + c.h * n - p.y, c.k).max(z);
        if c.rim > 0.0 { let q = noise2(p.xz() * 1.9, self.seed + 8) * 0.5 + noise2(p.xz() * 0.55, self.seed + 7) * 0.9; mask = sdf::si(mask, c.rim * (0.15 + q) + self.f(p - Vec3::Y * (c.rim * 2.0 + 0.1)), c.k) }
        sdf::si(sdf::si(d0 - t, mask, c.k), -d0 - c.deep, c.k * 0.2)
    }
    /// Openness from the field itself: smooth, noise free, includes the shells and a soft contact with the ground.
    fn ao(&self, p: Vec3, n: Vec3, size: f32) -> f32 { let mut o = 0.0; for (d, w) in [(0.02f32, 0.35f32), (0.05, 0.35), (0.12, 0.45)] { let d = d * size; o += w * (1.0 - self.all(p + n * d) / d).clamp(0.0, 1.0) } (lerp(1.0, 1.0 - o, 0.46) * lerp(0.88, 1.0, smoothstep(-0.02, 0.10, p.y / size + n.y.max(0.0) * 0.05))).clamp(0.5, 1.0) }
    fn all(&self, p: Vec3) -> f32 { let d = self.f(p); self.cap.map_or(d, |c| d.min(self.g(&c, p, d))) }
    fn bounds(&self) -> (Vec3, Vec3) { let (mut lo, mut hi) = (Vec3::splat(1e9), Vec3::splat(-1e9)); for c in &self.ch { let e = c.h.x.hypot(c.h.z) * 0.86 + (c.h.y - self.base) * 0.2; lo = lo.min(c.c - vec3(e, 0.0, e)); hi = hi.max(c.c + vec3(e, c.h.y * 2.12, e)); } let m = self.ch[0].k; (vec3(lo.x - m, self.base, lo.z - m), hi + m + self.cap.map_or(0.0, |c| c.t * 1.5)) }
    /// Convexity in about -1 (crease) .. 1 (edge) at radius r.
    fn conv(&self, p: Vec3, r: f32) -> f32 { let c = self.f(p); let mut s = 0.0; for a in [Vec3::X, Vec3::Y, Vec3::Z] { s += self.f(p + a * r) + self.f(p - a * r) - 2.0 * c } (s / r).clamp(-1.0, 1.0) }
    fn colour(&self, p: Vec3, n: Vec3, cv: f32, ao: f32) -> Rgb {
        let hue = self.st.hue(p, self.seed); let big = noise3(p * self.nf * 0.45, self.seed + 9); let span = self.ch.iter().map(|c| c.c.y + c.h.y * 2.0).fold(0.0, f32::max); let up = saturate(p.y / span);
        let mut c = mix_rgb([200, 200, 222], [236, 220, 203], hue * 0.75 + big * 0.35); c = mul_rgb(c, 0.93 + 0.07 * up + 0.05 * n.y + 0.05 * big);
        c = mix_rgb(c, [190, 187, 226], (1.0 - ao) * 0.8 + (-cv).max(0.0) * 0.6); // hue only: the ao channel already carries the darkness c = mix_rgb(c, [255, 251, 243], cv.max(0.0) * self.wear);
        if self.moss > 0.0 { let q = noise3(p * self.nf * 1.3, self.seed + 3); let m = smoothstep(0.5, 0.72, n.y + q * 0.4 + (1.0 - up) * 0.12) * self.moss; c = mix_rgb(c, [176, 192, 116], m) }
        c
    }
}
fn cull(m: &MeshData, hide: impl Fn(Vec3) -> bool) -> MeshData { let h: Vec<bool> = m.verts.iter().map(|v| hide(v.p())).collect(); let mut o = m.clone(); o.idx = m.idx.chunks(3).filter(|t| !t.iter().all(|i| h[*i as usize])).flatten().copied().collect(); o.compact() }
/// Drop connected pieces smaller than `min` square metres (stray turf crumbs).
fn no_crumbs(m: &MeshData, min: f32) -> MeshData {
    let mut p: Vec<u32> = (0..m.verts.len() as u32).collect(); fn root(p: &mut [u32], mut i: u32) -> u32 { while p[i as usize] != i { p[i as usize] = p[p[i as usize] as usize]; i = p[i as usize] } i }
    for t in m.idx.chunks(3) { for k in 1..3 { let (a, b) = (root(&mut p, t[0]), root(&mut p, t[k])); p[a as usize] = b } } let mut area = vec![0.0f32; p.len()];
    for t in m.idx.chunks(3) { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); area[root(&mut p, t[0]) as usize] += (b - a).cross(c - a).length() * 0.5 }
    let mut o = m.clone(); o.idx = m.idx.chunks(3).filter(|t| area[root(&mut p, t[0]) as usize] > min).flatten().copied().collect(); o.compact()
}
/// Field with a coarse cache: exact near the surface, nearest coarse sample far from it. Makes dense surface nets several times cheaper.
fn cached<'a>(lo: Vec3, hi: Vec3, cell: f32, f: impl Fn(Vec3) -> f32 + Sync + 'a) -> impl Fn(Vec3) -> f32 + Sync + 'a {
    let grid = |s: f32, g: &(dyn Fn(Vec3) -> f32 + Sync)| { let d = ((hi - lo) / s).ceil().as_uvec3() + 3; ((0..d.x * d.y * d.z).into_par_iter().map(|i| g(lo + vec3((i % d.x) as f32, (i / d.x % d.y) as f32, (i / d.x / d.y) as f32) * s)).collect::<Vec<f32>>(), d, s) };
    let near = move |(g, d, s): &(Vec<f32>, UVec3, f32), p: Vec3| { let q = ((p - lo) / *s).round().max(Vec3::ZERO).as_uvec3().min(*d - 1); let v = g[(q.z * d.x * d.y + q.y * d.x + q.x) as usize]; (v.abs() > s * 1.5).then_some(v) };
    let a = grid(cell * 6.0, &f); let b = grid(cell * 2.0, &|p| near(&a, p).unwrap_or_else(|| f(p))); move |p| near(&b, p).unwrap_or_else(|| f(p))
}
fn reduce(m: &MeshData, tris: usize) -> MeshData { if m.tris() <= tris.max(8) { m.clone() } else { m.simplified(tris as f32 / m.tris() as f32, 0.25) } }

/// Rebuild every attribute from the field. `cap_of(tri centroid, tri normal)` decides the material of each triangle.
fn dress(k: &Rock, m: MeshData, cap_of: impl Fn(Vec3, Vec3) -> bool, size: f32) -> MeshData {
    let mut m = m.smooth_normals(13.0); for v in &mut m.verts { v.col[3] = (k.ao(v.p(), v.n(), size) * 255.0) as u8 } let n = m.verts.len(); let r = k.ch[0].k * 0.45; let mut near: Vec<Vec<u32>> = vec![vec![]; n];
    let tri: Vec<(Vec3, f32, bool)> = m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|i| m.verts[t[i] as usize].p()); let q = (a + b + c) / 3.0; let n = (b - a).cross(c - a).normalize_or(Vec3::Y); let cap = cap_of(q, n); (n, if cap { 0.0 } else { k.conv(q, r) }, cap) }).collect();
    // needle triangles take the normal of the neighbour across their longest edge, or they flash as dark slits
    let key = |i: u32| m.verts[i as usize].pos.map(f32::to_bits); let edge = |t: &[u32], j: usize| { let (a, b) = (key(t[j]), key(t[(j + 1) % 3])); if a < b { (a, b) } else { (b, a) } };
    let thin: Vec<Option<usize>> = m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|i| m.verts[t[i] as usize].p()); let l = [a.distance(b), b.distance(c), c.distance(a)]; let j = (0..3).max_by(|x, y| l[*x].total_cmp(&l[*y])).unwrap_or(0); ((b - a).cross(c - a).length() < l[j] * l[j] * 0.10).then_some(j) }).collect();
    let mut side: HashMap<_, Vec<usize>> = HashMap::new(); for (i, t) in m.idx.chunks(3).enumerate() { for j in 0..3 { side.entry(edge(t, j)).or_default().push(i) } }
    let lend: Vec<Option<Vec3>> = m.idx.chunks(3).enumerate().map(|(i, t)| { let (mut i, mut t, mut hop) = (i, t, 0); while let Some(j) = thin[i] { let o = side.get(&edge(t, j)).and_then(|v| v.iter().find(|o| **o != i)); let Some(o) = o else { break }; i = *o; t = &m.idx[i * 3..i * 3 + 3]; hop += 1; if hop > 4 { break } } (hop > 0).then_some(tri[i].0) }).collect();
    for (i, v) in m.idx.iter().enumerate() { near[*v as usize].push(i as u32 / 3) }
    let vc: Vec<f32> = m.verts.iter().map(|v| k.conv(v.p(), r)).collect(); let mut o = MeshData::new(); let mut seen = HashMap::new();
    for (ti, t) in m.idx.chunks(3).enumerate() { let (fnn, _, cap) = tri[ti]; let fnn = lend[ti].unwrap_or(fnn); for &i in t { let mut v = m.verts[i as usize]; if let Some(n) = lend[ti] { v.set_n(n) } let ao = v.col[3] as f32 / 255.0;
        if let (true, Some(c)) = (cap, k.cap) { let q = noise2(v.p().xz() * 0.7 + 3.0, k.seed); let s = 0.90 + 0.10 * v.n().y + 0.07 * q; let e = mul_rgb(c.tint, s); let e = if c.mat == Mat::Snow { mix_rgb(e, [190, 206, 238], (1.0 - ao) * 0.6 + (0.6 - v.n().y).max(0.0) * 0.35) } else { mix_rgb(e, [176, 176, 132], (0.8 - v.n().y).max(0.0) * 0.8) }; v.mat = c.mat as u8; v.col = [e[0], e[1], e[2], v.col[3]] }
        else { let (mut s, mut w) = (0.0, 0.0); for &q in &near[i as usize] { let q = &tri[q as usize]; if !q.2 && q.0.dot(fnn) > 0.93 { s += q.1; w += 1.0 } } let cv = s / f32::max(w, 1.0) * 0.75 + vc[i as usize] * 0.25; let e = k.colour(v.p(), v.n(), cv, ao); v.mat = Mat::Rock as u8; v.col = [e[0], e[1], e[2], v.col[3]] }
        o.idx.push(*seen.entry((i, v.col, v.mat, v.nrm)).or_insert_with(|| { o.verts.push(v); o.verts.len() as u32 - 1 })); } }
    let mut o = box_uv(&o); if k.nf < 0.4 { for v in o.verts.iter_mut().filter(|v| v.mat == Mat::Rock as u8) { v.uv = v.uv.map(|u| u * 0.62) } } o
}

/// Fit oriented boxes: seeded from the chunks, then a deterministic hill climb on what gameplay feels, the distance error of rays (straight down and
/// sideways), plus signed volume samples so nothing sticks into open space.
/// How deep an oriented box reaches into an axis-aligned one (separating axes), 0 when they are apart.
fn overlap(c: Vec3, h: Vec3, q: Quat, lo: Vec3, hi: Vec3) -> f32 {
    let d = c - (lo + hi) * 0.5; let e = (hi - lo) * 0.5; let u = [q * Vec3::X, q * Vec3::Y, q * Vec3::Z]; let w = [Vec3::X, Vec3::Y, Vec3::Z]; let mut deep = f32::MAX;
    let mut test = |a: Vec3| { let l = a.length(); if l > 0.05 { let a = a / l; deep = deep.min(e.dot(a.abs()) + (0..3).map(|i| h[i] * u[i].dot(a).abs()).sum::<f32>() - d.dot(a).abs()) } };
    for i in 0..3 { test(u[i]); test(w[i]); for a in w { test(u[i].cross(a)) } } deep.max(0.0)
}
/// Boxes fitted to the surface. `keep_out` stays empty for certain (the walkable passage of the arch); no box may leave the bounds of the mesh by more than 0.2 m.
fn colliders(k: &Rock, surf: &MeshData, boxes: usize, iters: usize, upright: bool, keep_out: Option<(Vec3, Vec3)>) -> Vec<Shape> {
    let mut r = Rng::new(k.seed as u64 + 91); let (lo, hi) = surf.bounds(); let edge = (lo - 0.2, hi + 0.2); let lo = vec3(lo.x, 0.0, lo.z); let bvh = TriBvh::new(surf); let sz = (hi - lo).max_element(); let far = sz * 0.12;
    let mut rays: Vec<(Vec3, Vec3, f32, f32)> = vec![]; let mut pts: Vec<(Vec3, f32, f32)> = vec![]; let mut wt: Vec<f32> = vec![]; // wt turns a ray error into a distance along the surface normal
    for i in 0..1000 { let t = vec3(r.range(lo.x, hi.x), r.range(lo.y, hi.y), r.range(lo.z, hi.z)); let d = if i % 2 == 0 { -Vec3::Y } else { let a = r.f() * std::f32::consts::TAU; vec3(a.cos(), -0.1, a.sin()).normalize() }; let o = t - d * 40.0; let end = -o.y / d.y; let (h, w) = bvh.hit_tri(o, d, 80.0).filter(|h| h.0 < end).map_or((end, 1.0), |(h, t)| { let t = &surf.idx[t as usize * 3..]; let [a, b, c] = [0, 1, 2].map(|k| surf.verts[t[k] as usize].p()); (h, (b - a).cross(c - a).normalize_or(d).dot(d).abs().max(0.3)) }); rays.push((o, d, h, end)); wt.push(w) }
    for _ in 0..300 { let p = vec3(r.range(lo.x, hi.x), r.range(lo.y, hi.y), r.range(lo.z, hi.z)); pts.push((p, k.all(p), 1.0)) }
    if let Some((a, b)) = keep_out { for _ in 0..200 { let p = vec3(r.range(a.x, b.x), r.range(a.y, b.y), r.range(a.z, b.z)); pts.push((p, sz, 4.0)) } }
    #[derive(Clone, Copy)] struct B { c: Vec3, h: Vec3, q: Quat }
    let sh = |b: &B| Shape::Box { c: b.c, h: b.h, rot: b.q };
    let ev = |b: &B, o: &mut Vec<f32>| { o.clear(); let (s, iq, rad) = (sh(b), b.q.conjugate(), b.h.length_squared()); o.extend(rays.iter().map(|x| { let m = x.0 - b.c; let t = -m.dot(x.1); if (m + x.1 * t).length_squared() > rad { x.3 } else { phys::ray_shape(&s, x.0, x.1, 80.0).map_or(x.3, |h| h.0.min(x.3)) } })); o.extend(pts.iter().map(|x| ((iq * (x.0 - b.c)).abs() - b.h).max_element())) };
    let mut bx: Vec<B> = k.ch.iter().take(boxes).map(|c| B { c: c.c + Vec3::Y * c.h.y * 0.9, h: c.h * vec3(0.94, 1.1, 0.94), q: Quat::from_rotation_y(-c.yaw) }).collect(); let nr = rays.len();
    // spare boxes: halve the largest one along its longest side
    while bx.len() < boxes { let Some(i) = (0..bx.len()).max_by(|a, b| bx[*a].h.element_product().total_cmp(&bx[*b].h.element_product())) else { break }; let mut b = bx[i]; let ax = (0..3).max_by(|x, y| b.h[*x].total_cmp(&b.h[*y])).unwrap_or(1); b.h[ax] *= 0.5; let mut o = Vec3::ZERO; o[ax] = b.h[ax]; let o = b.q * o; bx[i] = B { c: b.c - o, ..b }; bx.push(B { c: b.c + o, ..b }) }
    let cost = |j: usize, d: f32| if j < nr { let r = &rays[j]; let open = |t: f32| t > r.3 - 0.05; if open(d) != open(r.2) { sz * 0.03 } else { ((d - r.2).abs() * wt[j]).min(far) } } else { let t = &pts[j - nr]; if (d < 0.0) != (t.1 < 0.0) { t.1.abs().min(far * 2.0) * 1.5 * t.2 } else { 0.0 } };
    let bad = |b: &B| { let r = (0..3).fold(Vec3::ZERO, |a, i| { let mut e = Vec3::ZERO; e[i] = b.h[i]; a + (b.q * e).abs() }); let out = (edge.0 - (b.c - r)).max(b.c + r - edge.1).max(Vec3::ZERO).element_sum(); out + keep_out.map_or(0.0, |(a, z)| overlap(b.c, b.h, b.q, a, z)) };
    let mut val: Vec<Vec<f32>> = bx.iter().map(|b| { let mut v = vec![]; ev(b, &mut v); v }).collect(); let n = bx.len(); let m = nr + pts.len(); let mut best = f32::MAX; let mut new = vec![]; let mut wrong: Vec<f32> = bx.iter().map(bad).collect();
    let two = |val: &[Vec<f32>], t: &mut Vec<(u32, f32, f32)>| { t.clear(); t.resize(m, (0, f32::MAX, f32::MAX)); for (o, v) in val.iter().enumerate() { for (t, d) in t.iter_mut().zip(v) { if *d < t.1 { *t = (o as u32, *d, t.1) } else if *d < t.2 { t.2 = *d } } } }; let mut near = vec![]; two(&val, &mut near); // nearest and second nearest box per sample
    for it in 0..iters { let i = it % n; let old = bx[i]; let s = 0.07 * sz * (1.0 - it as f32 / iters as f32).powi(2) + 0.004 * sz; let b = &mut bx[i];
        if it > 0 { match r.below(4) { 0 => b.c += r.on_sphere() * s * r.f(), 1 => b.h = (b.h + r.on_sphere() * s * r.f()).max(Vec3::splat(0.03 * sz)),
            2 => { let ax = r.below(3); let e = r.range(-1.0, 1.0) * s; let sg = if r.chance(0.5) { 1.0 } else { -1.0 }; b.h[ax] = (b.h[ax] + e).max(0.03 * sz); let mut o = Vec3::ZERO; o[ax] = e * sg; b.c += b.q * o } // move one face
            _ => { let turn = r.on_sphere() * r.f() * (s / sz * 3.0); b.q = (Quat::from_scaled_axis(if upright { Vec3::Y * turn.y } else { turn }) * b.q).normalize() } } }
        ev(&bx[i], &mut new); let w = bad(&bx[i]); let mut c = 1000.0 * (w + wrong.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1).sum::<f32>()); for j in 0..m { let t = &near[j]; c += cost(j, new[j].min(if t.0 == i as u32 { t.2 } else { t.1 })); if c >= best { break } }
        if c < best { best = c; wrong[i] = w; std::mem::swap(&mut val[i], &mut new); two(&val, &mut near) } else { bx[i] = old } }
    bx.iter().filter(|b| keep_out.is_none_or(|(a, z)| overlap(b.c, b.h, b.q, a, z) < 0.01)).map(sh).collect()
}

/// Snow and stone as one surface at every distance (BASICS 128). As two simplified meshes the stone's edges came through the snow as stripes. `false` brings the two meshes back.
const SNOW_WELDED: bool = true;
struct Fit { /// boxes may turn but not lean: feet sink into the lower part of a leaning one (QA-019)
    upright: bool, boxes: usize, solid: usize, iters: usize, keep_out: Option<(Vec3, Vec3)>, blades: f32 }
/// lods: (triangles, switch distance); the last two use a single welded mesh with per-triangle material so nothing can poke through.
/// `solid` = how many leading chunks collide (the rest is loose stuff you walk over), `blades` = hanging grass tufts per metre of turf edge.
fn finish(k: Rock, cell: f32, lods: &[(usize, f32)], fit: Fit) -> Built {
    let (lo, hi) = k.bounds(); let nop = |_: Vec3, _: Vec3, _: &mut Vertex| {}; let size = (hi - lo).max_element();
    let body = sdf_mesh(lo, hi, cell, cached(lo, hi, cell, |p| k.f(p)), nop);
    let cap = k.cap.as_ref().map(|c| { let l = vec3(lo.x, (c.y0 - c.h * 2.0).max(lo.y), lo.z); let s = sdf_mesh(l, hi, cell * 0.9, cached(l, hi, cell, |p| k.g(c, p, k.f(p))), nop); no_crumbs(&cull(&s, |p| k.f(p) < -c.t * 0.3), c.h * c.h * if c.mat == Mat::Snow { 1.6 } else { 4.5 }) });
    let snow = SNOW_WELDED && k.cap.is_some_and(|c| c.mat == Mat::Snow); let fine = cell * if snow { 1.0 } else { 1.8 };
    let union = match &k.cap { None => body.clone(), Some(_) => sdf_mesh(lo, hi, fine, cached(lo, hi, fine, |p| k.all(p)), nop) };
    // turf is 6 cm of grass: boxes are fitted to the stone alone, so a stone and its bare twin get the very same ones
    let bare = (fit.upright && k.cap.is_some_and(|c| c.mat == Mat::Grass)).then(|| reduce(&body, 1500));
    let rock = match &k.cap { None => body, Some(c) => { let bvh = TriBvh::new(cap.as_ref().unwrap_or(&body)); // hide rock only where turf that survived the crumb filter really covers it
        let hid: Vec<bool> = body.verts.par_iter().map(|v| { let (p, n) = (v.p(), v.n()); k.g(c, p, k.f(p)) < -c.t * 0.4 && bvh.hit(p, (n + Vec3::Y * 0.3).normalize(), c.t * 3.0).is_some() && bvh.hit(p, Vec3::Y, c.t * 4.0).is_some() }).collect();
        let mut o = body.clone(); o.idx = body.idx.chunks(3).filter(|t| !t.iter().all(|i| hid[*i as usize])).flatten().copied().collect(); o.compact() } };
    let shapes = if fit.solid == 0 { vec![] } else if fit.solid < k.ch.len() { let big = Rock { ch: k.ch[..fit.solid].to_vec(), lean: k.lean, join: k.join, st: Strata { bands: k.st.bands.clone(), ..k.st }, cut: vec![], cap: None, ..k }; let (a, b) = big.bounds(); colliders(&big, &reduce(&sdf_mesh(a, b, cell * 1.5, cached(a, b, cell, |p| big.f(p)), nop), 1500), fit.boxes, fit.iters, fit.upright, None) } else if let Some(bare) = &bare { colliders(&Rock { ch: k.ch.clone(), st: Strata { bands: k.st.bands.clone(), ..k.st }, cut: k.cut.clone(), cap: None, ..k }, bare, fit.boxes, fit.iters, fit.upright, fit.keep_out) } else { colliders(&k, &reduce(&union, 1500), fit.boxes, fit.iters, fit.upright, fit.keep_out) };
    let tufts = |i: usize| cap.as_ref().filter(|_| fit.blades > 0.0 && i < 3).map(|c| fringe(&k, c, fit.blades * [1.0, 0.5, 0.2][i], [1.0, 1.25, 1.8][i]));
    // coarse triangles cut corners, so slide the sample back onto the surface before asking which material is outermost there
    // (at the farthest LOD turf only counts on up-facing triangles: a green cliff side reads as a hole)
    let far = |mut p: Vec3, n: Vec3| k.cap.is_some_and(|c| { for _ in 0..4 { p -= n * k.all(p).clamp(-c.h, c.h) * 0.9 } let d = k.f(p); k.g(&c, p, d) < d - c.t * 0.35 }); let n = lods.len();
    let out = lods.par_iter().enumerate().map(|(i, (t, d))| {
        let m = if (i + 2 < n && !snow) || cap.is_none() { let hair = tufts(i); let t = t - hair.as_ref().map_or(0, |h| h.tris()); let share = if cap.is_some() { 0.22 } else { 0.0 }; let mut m = dress(&k, reduce(&rock, (t as f32 * (1.0 - share)) as usize), |_, _| false, size); if let Some(c) = &cap { m.append(&dress(&k, reduce(c, (t as f32 * share) as usize), |_, _| true, size)); }
            if let Some(h) = hair { m.append(&h); } m } else { let up = if i + 1 == n && k.cap.is_some_and(|c| c.mat == Mat::Grass) { 0.3 } else { -2.0 }; let hair = tufts(i); let mut m = dress(&k, reduce(&union, t - hair.as_ref().map_or(0, |h| h.tris())), |p, q| q.y > up && far(p, q), size); if let Some(h) = hair { m.append(&h); } m };
        (m, *d) }).collect();
    Built { lods: out, shapes }
}

/// Turf tint: the terrain multiplies the same texture by its own tone (measured in the engine: L* 66 beside ground of 63-67), so plain white reads as neon beside it.
const TURF: Rgb = [199, 214, 166];
fn turf(t: f32, h: f32, y0: f32, on: u32) -> Option<Cap> { Some(Cap { mat: Mat::Grass, t, h, m: h * 0.62, k: t * 0.9, y0, patchy: 0.25, tint: TURF, deep: (t * 1.5).max(h * 0.45), on, rim: h * 0.75 }) }
/// Tufts along the open edge of the turf: hanging where there is air in front of them, upright where there is not.
fn fringe(k: &Rock, turf: &MeshData, per_m: f32, wide: f32) -> MeshData {
    let mut used: HashMap<(u32, u32), u32> = HashMap::new(); for t in turf.idx.chunks(3) { for j in 0..3 { let (a, b) = (t[j], t[(j + 1) % 3]); *used.entry((a.min(b), a.max(b))).or_default() += 1 } }
    let mut r = Rng::new(k.seed as u64 + 17); let mut o = MeshData::new(); let mut run = r.f(); let s = k.cap.map_or(0.3, |c| c.h.min(0.55));
    for t in turf.idx.chunks(3) { for j in 0..3 { let (a, b) = (t[j], t[(j + 1) % 3]); if used.get(&(a.min(b), a.max(b))) != Some(&1) { continue }
        let [p, q, c] = [a, b, t[(j + 2) % 3]].map(|i| turf.verts[i as usize].p()); let clump = smoothstep(-0.35, 0.3, noise2(p.xz() * 0.8, k.seed + 21)); run += p.distance(q) * per_m * (0.25 + 1.2 * clump); if run < 1.0 { continue } run = r.f() * 0.6;
        let e = (q - p).normalize_or(Vec3::X); let out = { let u = (p + q) * 0.5 - c; let u = u - e * u.dot(e); vec3(u.x, 0.0, u.z).normalize_or(Vec3::NEG_Z) }; let yaw = out.z.atan2(out.x) + r.range(-0.6, 0.6); let d = hdir(yaw); let root = p.lerp(q, r.f()) - d * 0.12 * s + Vec3::Y * 0.02;
        let l = s * r.range(0.6, 1.25); let air = k.f(root + out * 0.4 * s + Vec3::Y * 0.02) > 0.12 * s && k.f(root + out * 0.5 * s - Vec3::Y * 0.6 * s) > 0.0; let path = if air { [root, root + d * l * 0.42 + Vec3::Y * l * 0.20, root + d * l * 0.72 - Vec3::Y * l * r.range(0.25, 0.7)] } else { [root - Vec3::Y * 0.05, root + d * l * 0.1 + Vec3::Y * l * 0.45, root + d * l * 0.3 + Vec3::Y * l * 0.8] };
        tuft(&mut o, &path, yaw, l * 0.46 * wide, r.range(0.86, 1.08)) } }
    o
}
/// Two-sided cut-out tuft along a bent path, coloured like the terrain's own blades.
fn tuft(o: &mut MeshData, path: &[Vec3], yaw: f32, hw: f32, tone: f32) {
    let d = hdir(yaw); let side = vec3(-d.z, 0.0, d.x);
    o.append(&strip(path, side, 1, |t| hw * lerp(0.8, 1.0, t), |_| 0.0, Mat::Fern, |t, s, _, _, v| { let c = mul_rgb(mix_rgb([98, 152, 46], [140, 194, 60], t), tone); v.col = [c[0], c[1], c[2], (255.0 * lerp(0.7, 1.0, t)) as u8]; v.set_n(d * 0.35 + Vec3::Y * 0.9 + side * s * 0.25); v.wind = (110.0 * t * t) as u8 }));
}

fn blocks(r: &mut Rng, sp: &[Spec], y: &Style) -> Vec<Chunk> { sp.iter().map(|s| chunk(r, *s, y)).collect() }
fn small(seed: u32, sp: &[Spec], moss: f32) -> Built {
    let mut r = Rng::new(seed as u64); let ch = blocks(&mut r, sp, &Style { k: 0.05, lean: (0.0, 13.0), facets: 2, tilt: (0.3, 0.75), slant: 1.0, tuck: 0.6, gain: (0.4, 1.0), diag: seed as f32 * 2.4, spall: 0.3, nick: 0, prof: 0.0 }); let st = Strata::new(&mut r, -0.5, 1.2, (0.25, 0.5), 0.05, 0.45, 0.10, 0.006, 0.05, 0.03);
    finish(Rock { ch, lean: vec2(0.06, -0.02), join: 0.055, st, cut: vec![], cap: None, seed, nf: 2.2, base: -0.3, moss }, 0.024, &[(800, 16.0), (320, 45.0), (96, 160.0)], Fit { upright: UPRIGHT, boxes: sp.len() + if UPRIGHT { 2 } else { 0 }, solid: sp.len(), iters: 2400, keep_out: None, blades: 0.0 })
}
fn medium(seed: u32, sp: &[Spec], moss: f32) -> Built {
    let mut r = Rng::new(seed as u64); let ch = blocks(&mut r, sp, &Style { k: 0.1, lean: (3.0, 16.0), facets: 2, tilt: (0.25, 0.65), slant: 1.0, tuck: 0.45, gain: (0.5, 1.1), diag: seed as f32 * 2.4, spall: 0.5, nick: 0, prof: 0.0 }); let st = Strata::new(&mut r, -0.8, 2.6, (0.6, 1.2), 0.07, 900.0, 0.0, 0.0, 0.10, 0.06);
    finish(Rock { ch, lean: vec2(0.06, -0.02), join: 0.09, st, cut: vec![], cap: None, seed, nf: 1.0, base: -0.45, moss }, 0.042, &[(1700, 28.0), (680, 75.0), (200, 180.0), (90, 350.0)], Fit { upright: UPRIGHT, boxes: sp.len() + if UPRIGHT { 2 } else { 0 }, solid: sp.len(), iters: 3600, keep_out: None, blades: 0.0 })
}
/// Pale growth in the hollows of stones without turf.
const LICHEN: f32 = 0.22;
fn large(seed: u32, sp: &[Spec], cap: Option<Cap>) -> Built {
    let mut r = Rng::new(seed as u64); let ch = blocks(&mut r, sp, &Style { k: 0.13, lean: (2.0, 12.0), facets: 2, tilt: (0.12, 0.45), slant: 0.8, tuck: 0.25, gain: (0.7, 1.15), diag: seed as f32 * 2.4, spall: 0.6, nick: 1, prof: 0.3 }); let st = Strata::new(&mut r, -1.2, 5.0, (1.0, 2.2), 0.12, 900.0, 0.0, 0.0, 0.14, 0.1); let blades = if cap.is_some_and(|c| c.mat == Mat::Grass) { 2.2 } else { 0.0 };
    finish(Rock { ch, lean: vec2(0.06, -0.02), join: 0.09, st, cut: vec![], moss: if cap.is_none() { LICHEN } else { 0.0 }, cap, seed, nf: 0.6, base: -0.8 }, 0.085, &[(2800, 45.0), (1120, 120.0), (340, 300.0), (130, 700.0)], Fit { upright: UPRIGHT, boxes: sp.len() + if UPRIGHT { 2 } else { 0 }, solid: sp.len(), iters: 3600, keep_out: None, blades })
}
struct Grand<'a> { seed: u32, sp: &'a [Spec], base: f32, cap: Option<Cap>, cut: Vec<Plane>, lean: (f32, f32), keep_out: Option<(Vec3, Vec3)>, prof: f32 }
/// Cliffs: a few big leaning planes per buttress, deep breaks where buttresses meet, a hard cap over a soft band, small blocks only at the foot.
fn grand(g: Grand) -> Built {
    let mut r = Rng::new(g.seed as u64); let n = g.sp.len(); let big = |s: &Spec| s.3 - s.6.unwrap_or(0.0) > 2.4; let base = Style { k: 0.17, lean: g.lean, facets: 1, tilt: (0.10, 0.30), slant: 0.35, tuck: 0.0, gain: (0.7, 1.1), diag: g.seed as f32 * 2.4, spall: 0.35, nick: 4, prof: g.prof };
    let ch = g.sp.iter().map(|s| if big(s) { chunk(&mut r, *s, &Style { lean: (g.lean.0.min(1.0), g.lean.1.min(58.0 / s.3)), ..base }) } else { chunk(&mut r, *s, &Style { k: 0.11, lean: (2.0, 16.0), facets: 1, tilt: (0.2, 0.5), slant: 0.9, spall: 0.0, nick: 0, prof: 0.0, ..base }) }).collect(); let st = Strata::new(&mut r, -3.5, 19.0, (2.2, 4.6), 0.16, 900.0, 0.0, 0.0, 0.22, 0.3);
    let upright = UPRIGHT && g.keep_out.is_none(); // nobody sinks into the arch, and its curve fits leaning boxes better
    finish(Rock { ch, lean: vec2(0.06, -0.02), join: 0.10, st, cut: g.cut, moss: if g.cap.is_none() { LICHEN } else { 0.0 }, cap: g.cap, seed: g.seed, nf: 0.3, base: g.base }, 0.185, &[(4400, 90.0), (1760, 220.0), (530, 600.0), (150, 1800.0)], Fit { upright, boxes: 14, solid: n, iters: if upright { 12000 } else { 9000 }, keep_out: g.keep_out, blades: 1.6 })
}
fn cliff(seed: u32, on: u32, sp: &[Spec]) -> Built { grand(Grand { seed, sp, base: -2.2, cap: turf(0.07, 0.5, 1.0, on), cut: vec![], lean: (2.0, 8.0), keep_out: None, prof: 1.0 }) }

fn rock_s_a() -> Built { small(14, &[(-0.04, 0.03, 0.88, 0.58, 0.68, 12.0, None), (0.3, -0.2, 0.5, 0.3, 0.42, -25.0, None)], 0.75) }
fn rock_s_b() -> Built { small(35, &[(-0.08, 0.03, 0.66, 0.68, 0.58, -18.0, None), (0.28, -0.08, 0.46, 0.38, 0.46, 24.0, None)], 0.75) }
const M_A: [Spec; 3] = [(-0.1, 0.1, 1.75, 1.5, 1.4, 10.0, None), (0.75, -0.2, 1.05, 0.85, 1.1, -22.0, None), (-0.55, -0.62, 0.9, 0.5, 0.75, 28.0, None)];
fn rock_m_a() -> Built { medium(42, &M_A, 0.8) }
/// The `_bare` stones share shape, colliders and distances with their namesakes, without lawn: for steep faces.
fn rock_m_a_bare() -> Built { medium(42, &M_A, LICHEN * 0.8) }
fn rock_m_b() -> Built { medium(47, &[(0.2, 0.0, 1.25, 1.9, 1.2, -14.0, None), (-0.55, 0.12, 1.2, 1.15, 1.25, 16.0, None), (0.55, -0.62, 0.85, 0.55, 0.7, 34.0, None)], 0.8) }
const L_A: [Spec; 4] = [(-0.3, 0.3, 3.3, 3.0, 2.6, 8.0, None), (1.35, 0.0, 1.9, 2.0, 2.2, -16.0, None), (-1.45, -0.55, 1.6, 1.35, 1.7, 22.0, None), (0.35, -1.25, 1.5, 0.85, 1.2, -8.0, None)];
fn rock_l_a() -> Built { large(58, &L_A, turf(0.06, 0.26, 0.9, 0b0001)) }
fn rock_l_a_bare() -> Built { large(58, &L_A, None) }
const L_B: [Spec; 4] = [(0.4, 0.2, 3.0, 4.2, 2.6, -10.0, None), (-1.0, 0.3, 2.4, 2.6, 2.4, 14.0, None), (1.6, -0.45, 1.6, 1.7, 1.7, 26.0, None), (-0.5, -1.15, 1.9, 1.1, 1.4, -20.0, None)];
fn rock_l_b() -> Built { large(67, &L_B, turf(0.06, 0.26, 0.9, 0b0011)) }
fn rock_l_b_bare() -> Built { large(67, &L_B, None) }
fn rock_snow_a() -> Built { large(71, &[(-0.2, 0.2, 3.0, 2.5, 2.4, 12.0, None), (1.3, 0.1, 1.8, 1.6, 2.0, -18.0, None), (-1.35, -0.4, 1.5, 1.1, 1.5, 24.0, None), (0.3, -1.2, 1.3, 0.7, 1.1, -10.0, None)], Some(Cap { mat: Mat::Snow, t: 0.17, h: 0.5, m: 0.19, k: 0.16, y0: 0.05, patchy: 0.15, tint: [252, 253, 255], deep: 0.255, on: !0, rim: 0.0 })) }
// buttresses first, then ledges, then foot blocks; `on` marks the chunks with turf
const C_A: [Spec; 8] = [(3.4, 1.0, 7.6, 12.0, 4.6, -7.0, None), (-3.2, 1.2, 7.8, 9.2, 4.4, 6.0, None), (-4.9, -0.6, 5.2, 4.4, 3.8, -5.0, None), (6.6, -0.2, 2.8, 6.6, 3.8, 16.0, None), (0.3, -1.0, 2.4, 2.9, 2.6, 22.0, None), (2.0, -1.9, 1.6, 1.3, 1.5, -18.0, None), (-1.6, -2.1, 1.1, 0.8, 1.0, 35.0, None), (0.4, 1.9, 5.0, 8.6, 2.8, 3.0, None)];
fn cliff_a() -> Built { cliff(83, 0b0101, &C_A) }
fn cliff_a_bare() -> Built { grand(Grand { seed: 83, sp: &C_A, base: -2.2, cap: None, cut: vec![], lean: (2.0, 8.0), keep_out: None, prof: 1.0 }) }
fn cliff_b() -> Built { cliff(97, 0b0101, &[(-4.6, 1.1, 8.4, 9.2, 4.6, 5.0, None), (3.0, 0.8, 7.4, 8.4, 4.4, -6.0, None), (-0.9, -0.7, 5.6, 3.7, 3.6, 8.0, None), (7.4, 0.8, 4.0, 5.6, 4.2, 14.0, None), (-7.9, -0.4, 2.4, 2.8, 3.0, -20.0, None), (4.6, -1.7, 1.9, 1.5, 1.7, 26.0, None), (6.1, -1.8, 1.1, 0.8, 1.1, -30.0, None), (-4.8, -1.8, 1.4, 1.0, 1.3, 18.0, None), (-0.8, 1.8, 5.0, 7.6, 2.8, -3.0, None)]) }
fn cliff_c() -> Built { cliff(109, 0b0101, &[(0.9, 1.0, 6.9, 13.7, 4.8, 6.0, None), (-3.1, 0.9, 4.9, 9.8, 4.4, -9.0, None), (3.1, -0.7, 4.4, 5.8, 3.8, -8.0, None), (-1.2, -1.1, 2.6, 4.0, 2.4, 20.0, None), (-3.6, -1.7, 1.8, 1.4, 1.6, -24.0, None), (-1.6, 1.7, 4.0, 9.0, 2.8, 3.0, None), (0.3, -2.3, 1.3, 0.8, 1.2, 32.0, None)]) }
fn cliff_wall_a() -> Built { cliff(151, 0b0101, &[(-2.9, 0.9, 6.8, 8.7, 4.6, 4.0, None), (3.3, 1.3, 6.2, 9.0, 4.2, -5.0, None), (3.9, -0.5, 4.4, 3.1, 3.6, 6.0, None), (0.6, 0.0, 2.2, 6.4, 3.4, 18.0, None), (-1.0, -1.7, 1.7, 1.3, 1.6, -22.0, None), (-4.9, -1.6, 1.2, 0.7, 1.1, 30.0, None), (0.4, 2.0, 4.6, 8.2, 2.6, 2.0, None)]) }
fn cliff_wall_b() -> Built { cliff(163, 0b0101, &[(1.9, 1.0, 7.8, 8.5, 4.6, -4.0, None), (-4.0, 1.2, 4.8, 9.1, 4.4, 8.0, None), (-3.3, -0.4, 4.6, 5.0, 3.8, -7.0, None), (5.2, -0.5, 2.0, 3.0, 2.8, 24.0, None), (0.0, -1.7, 1.5, 1.0, 1.4, 20.0, None), (3.2, -1.8, 1.0, 0.6, 0.9, -28.0, None), (-1.9, 2.0, 4.6, 8.0, 2.6, -3.0, None)]) }
fn cliff_end_a() -> Built { cliff(173, 0b0011, &[(-2.8, 0.9, 5.6, 8.6, 4.4, 4.0, None), (0.7, 0.8, 4.4, 5.6, 4.0, -8.0, None), (3.3, 0.7, 3.4, 2.9, 3.4, 12.0, None), (5.1, 0.4, 1.9, 1.2, 2.0, -20.0, None), (-0.6, -1.6, 1.8, 1.4, 1.5, 24.0, None), (2.2, -1.7, 1.0, 0.7, 1.0, -34.0, None)]) }
fn cliff_low_a() -> Built { cliff(181, 0b0011, &[(-1.2, 0.7, 4.9, 3.5, 3.4, 5.0, None), (2.2, 0.8, 3.4, 2.7, 3.2, -9.0, None), (0.9, -0.8, 2.2, 1.3, 1.9, 14.0, None), (-3.1, -1.4, 1.1, 0.7, 1.0, -26.0, None)]) }
fn cliff_tall_a() -> Built { cliff(191, 0b0101, &[(0.9, 1.2, 6.6, 17.0, 5.2, -5.0, None), (-2.9, 1.0, 4.8, 12.4, 4.6, 9.0, None), (2.5, -0.7, 4.8, 7.0, 4.0, 7.0, None), (-1.6, -1.2, 2.6, 4.4, 2.6, -18.0, None), (-3.8, -1.7, 1.6, 1.2, 1.5, 26.0, None), (-1.4, 1.9, 4.0, 11.4, 2.8, 4.0, None), (0.4, -2.4, 1.2, 0.8, 1.1, -30.0, None)]) }
fn arch_a() -> Built {
    let p = |n: Vec3, at: Vec3| { let n = n.normalize(); Plane { n, d: n.dot(at), side: 0.6, ax: 0 } }; // faceted tunnel through z
    let cut = vec![p(vec3(1.0, 0.10, 0.0), vec3(2.7, 0.0, 0.0)), p(vec3(-1.0, 0.05, 0.05), vec3(-2.6, 0.0, 0.0)), p(vec3(1.0, 1.1, 0.06), vec3(1.7, 4.6, 0.0)), p(vec3(-1.0, 1.4, -0.05), vec3(-1.5, 4.8, 0.0)), p(vec3(0.05, 1.0, 0.04), vec3(0.0, 5.4, 0.0))];
    let sp = [(-0.4, 0.1, 9.6, 8.9, 3.9, 3.0, Some(3.8)), (-4.5, 0.0, 4.2, 7.4, 4.4, 7.0, None), (4.4, 0.1, 4.0, 6.6, 4.2, -9.0, None), (5.6, -0.8, 2.2, 2.8, 2.6, 18.0, None), (-4.2, -1.75, 1.6, 1.3, 1.3, 24.0, None), (4.0, 1.7, 1.4, 1.0, 1.2, -20.0, None)];
    grand(Grand { seed: 127, sp: &sp, base: -2.0, cap: turf(0.07, 0.5, 3.0, 0b001), cut, lean: (2.0, 7.0), keep_out: Some((vec3(-2.05, 0.0, -4.0), vec3(2.05, 4.1, 4.0))), prof: 0.8 })
}
fn sea_stack_a() -> Built { grand(Grand { seed: 139, sp: &[(0.2, 0.2, 4.7, 14.6, 4.4, 10.0, None), (-1.3, -0.3, 3.4, 9.2, 3.6, -14.0, None), (1.5, -0.9, 2.8, 4.8, 3.0, 24.0, None), (-1.4, 1.4, 2.4, 3.0, 2.2, 30.0, None), (0.2, -2.1, 1.5, 1.2, 1.4, -20.0, None)], base: -2.4, cap: turf(0.07, 0.5, 5.0, 0b01), cut: vec![], lean: (-1.0, 4.0), keep_out: None, prof: 1.1 }) }

/// Fallen blocks: big ones first (they collide), sizes fall off steeply. `ellipse` = round patch, else a strip with the wall at +Z.
fn rubble(seed: u32, half: Vec2, n: usize, big: (f32, f32), ellipse: bool) -> Built {
    let mut r = Rng::new(seed as u64); let mut sp: Vec<Spec> = vec![]; let mut tries = 0;
    while sp.len() < n && tries < 4000 { tries += 1; let u = sp.len() as f32 / n as f32; let s = (lerp(big.1, big.0, r.f() * 0.5) * (1.0 - u).powf(1.5) + 0.2).min(big.1); let q = if ellipse { Vec2::from_angle(r.f() * std::f32::consts::TAU) * r.f().sqrt() * half } else { vec2(r.range(-1.0, 1.0) * half.x, half.y * (0.75 - 1.75 * (r.f() * (0.45 + 0.75 * u)))) };
        if sp.iter().any(|o| vec2(o.0, o.1).distance(q) < (o.2 + s) * 0.40) || q.x.abs() > half.x - s * 0.4 { continue } sp.push((q.x, q.y, s * r.range(0.85, 1.2), s * r.range(0.45, 0.75), s * r.range(0.7, 1.0), r.range(0.0, 90.0), None)) }
    let solid = sp.iter().filter(|s| s.2.max(s.4) > 0.55).count().min(10); let ch = sp.iter().map(|s| { let k = s.2.min(s.4); chunk(&mut r, *s, &Style { k: 0.03 + 0.05 * k, lean: (-4.0, 18.0), facets: 1, tilt: (0.3, 0.7), slant: 1.0, tuck: 0.6, gain: (0.0, 0.0), diag: r_f(s), spall: 0.0, nick: 0, prof: 0.0 }) }).collect(); let st = Strata::new(&mut r, -0.9, 1.6, (0.5, 0.9), 0.0, 900.0, 0.0, 0.0, 0.1, 0.05);
    finish(Rock { ch, lean: Vec2::ZERO, join: 0.02, st, cut: vec![], cap: None, seed, nf: 1.6, base: -0.4, moss: 0.35 }, 0.04, &[(1480, 30.0), (600, 80.0), (190, 180.0), (60, 380.0)], Fit { upright: false, boxes: solid, solid, iters: 1500, keep_out: None, blades: 0.0 })
}
/// Each fallen block slants its own way.
fn r_f(s: &Spec) -> f32 { s.5 * 7.0 + s.0 * 3.0 }
fn rubble_a() -> Built { rubble(211, vec2(3.0, 1.25), 15, (0.7, 1.3), false) }
fn rubble_b() -> Built { rubble(223, vec2(3.0, 1.25), 10, (0.8, 1.3), false) }
fn rubble_c() -> Built { rubble(227, vec2(1.9, 1.9), 13, (0.55, 0.95), true) }

/// Turf fringe: a flat ragged mound whose border dips under the surface, hanging tufts toward -Z and standing ones behind.
fn lip(seed: u32, len: f32) -> Built {
    let make = |nx: usize, nz: usize, cards: usize, wide: f32| { let mut r = Rng::new(seed as u64); let mut m = MeshData::new(); let half = len * 0.5; let front = |x: f32| -0.42 - 0.20 * noise2(vec2(x * 1.3, 1.0), seed) - 0.09 * noise2(vec2(x * 4.0, 2.0), seed); let ends = |x: f32| 1.0 - (x / half).abs().powf(3.0);
        for j in 0..=nz { for i in 0..=nx { let x = (i as f32 / nx as f32 * 2.0 - 1.0) * half; let v = j as f32 / nz as f32; let z = lerp(front(x) * (0.35 + 0.65 * ends(x)), 0.62 + 0.18 * noise2(vec2(x * 0.9, 7.0), seed), v); let edge = (v * (1.0 - v) * 4.0).min(1.0) * ends(x); let y = -0.10 - 0.16 * (1.0 - v).powi(3) + 0.17 * edge.powf(0.6) + 0.025 * noise2(vec2(x, z) * 2.2, seed + 3); let c = mul_rgb(TURF, 0.95 + 0.07 * noise2(vec2(x, z) * 0.7 + 3.0, seed)); let mut q = Vertex::new(vec3(x, y, z), Vec3::Y, Vec2::ZERO); q.mat = Mat::Grass as u8; q.col = [c[0], c[1], c[2], 255]; m.verts.push(q) } }
        for j in 0..nz as u32 { for i in 0..nx as u32 { let a = j * (nx as u32 + 1) + i; let b = a + nx as u32 + 1; m.idx.extend([a, b, a + 1, a + 1, b, b + 1]) } } let mut m = box_uv(&m.smooth_normals(70.0)); for v in &mut m.verts { let n = v.n(); v.set_n(n + Vec3::Y * 0.8) }
        for i in 0..cards { let hang = i % 5 < 3; let u = (i as f32 + r.f()) / cards as f32 * 2.0 - 1.0; let x = u * half * 0.95; let f = front(x) * (0.35 + 0.65 * ends(x)); let l = r.range(0.28, 0.52) * (0.6 + 0.4 * ends(x)); let yaw = -std::f32::consts::FRAC_PI_2 + r.range(-0.7, 0.7); let d = hdir(yaw);
            let path = if hang { let p = vec3(x, -0.02, f + 0.16); [p, p + d * l * 0.45 + Vec3::Y * l * 0.18, p + d * l * 0.8 - Vec3::Y * l * r.range(0.2, 0.6)] } else { let p = vec3(x, -0.03, r.range(f * 0.4, 0.5)); [p, p + d * l * 0.12 + Vec3::Y * l * 0.42, p + d * l * 0.35 + Vec3::Y * l * 0.8] }; tuft(&mut m, &path, yaw, l * 0.6 * wide, r.range(0.88, 1.1)) }
        m };
    let n = (len * 3.0) as usize; Built { lods: vec![(make(n, 5, (len * 20.0) as usize, 1.0), 25.0), (make(n / 2 + 1, 3, (len * 9.0) as usize, 1.25), 60.0), (make(4, 2, (len * 1.5) as usize, 2.0), 140.0)], shapes: vec![] }
}
fn grass_lip_a() -> Built { lip(233, 4.0) }
fn grass_lip_b() -> Built { lip(239, 2.5) }

pub fn entries() -> Vec<Entry> {
    vec![("cliff_a", cliff_a), ("cliff_b", cliff_b), ("cliff_c", cliff_c), ("arch_a", arch_a), ("sea_stack_a", sea_stack_a), ("rock_l_a", rock_l_a), ("rock_l_b", rock_l_b), ("rock_l_a_bare", rock_l_a_bare), ("rock_l_b_bare", rock_l_b_bare), ("rock_m_a_bare", rock_m_a_bare), ("cliff_a_bare", cliff_a_bare), ("rock_snow_a", rock_snow_a), ("rock_m_a", rock_m_a), ("rock_m_b", rock_m_b), ("rock_s_a", rock_s_a), ("rock_s_b", rock_s_b),
        ("cliff_wall_a", cliff_wall_a), ("cliff_wall_b", cliff_wall_b), ("cliff_end_a", cliff_end_a), ("cliff_low_a", cliff_low_a), ("cliff_tall_a", cliff_tall_a), ("rubble_a", rubble_a), ("rubble_b", rubble_b), ("rubble_c", rubble_c), ("grass_lip_a", grass_lip_a), ("grass_lip_b", grass_lip_b)]
}

#[cfg(test)]
mod t {
    use super::*;
    /// The arch stays walkable: nothing solid in a 4 m x 4 m passage, and there is something to stand on above it.
    #[test]
    fn arch_is_open() {
        let b = arch_a(); let hit = |o: Vec3, d: Vec3| b.shapes.iter().any(|s| phys::ray_shape(s, o, d, 30.0).is_some()); let bvh = TriBvh::new(&b.lods[0].0);
        for i in 0..=8 { for j in 0..=8 { let o = vec3(i as f32 * 0.5 - 2.0, 0.1 + j as f32 * 0.4875, -12.0); assert!(!hit(o, Vec3::Z), "collider in the opening at {o}"); assert!(bvh.hit(o, Vec3::Z, 30.0).is_none(), "rock in the opening at {o}") } }
        assert!(hit(vec3(0.0, 20.0, 0.0), -Vec3::Y));
    }
    /// The bare stones can be swapped one for one.
    #[test]
    fn bare_twins() {
        for (n, a, b) in [("rock_m_a", rock_m_a as fn() -> Built, rock_m_a_bare as fn() -> Built), ("rock_l_a", rock_l_a, rock_l_a_bare), ("rock_l_b", rock_l_b, rock_l_b_bare), ("cliff_a", cliff_a, cliff_a_bare)] { let (a, b) = (a(), b()); let ((al, ah), (bl, bh)) = (a.lods[0].0.bounds(), b.lods[0].0.bounds()); println!("{n}: top {:.2} -> {:.2} m, width {:.2} -> {:.2}, boxes {} -> {}, tris {:?} -> {:?}", ah.y, bh.y, (ah - al).x, (bh - bl).x, a.shapes.len(), b.shapes.len(), a.lods.iter().map(|l| l.0.tris()).collect::<Vec<_>>(), b.lods.iter().map(|l| l.0.tris()).collect::<Vec<_>>());
            assert!(a.shapes.len() == b.shapes.len() && a.lods.iter().zip(&b.lods).all(|(a, b)| a.1 == b.1)); /* each is fitted to its own surface: together they must fill the same space */ let span = |b: &Built| b.shapes.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), s| if let Shape::Box { c, h: e, rot } = s { let r = (*rot * Vec3::X * e.x).abs() + (*rot * Vec3::Y * e.y).abs() + (*rot * Vec3::Z * e.z).abs(); (l.min(*c - r), h.max(*c + r)) } else { (l, h) }); let (p, q) = (span(&a), span(&b)); let off = (p.0 - q.0).abs().max((p.1 - q.1).abs()).max_element(); println!("   colliders differ by {off:.2} m"); assert!(off < 0.5, "{n}: colliders {off}"); assert!((ah.y - bh.y).abs() < 0.5) }
    }
    /// Every collider stays within 0.35 m of the bounds of its mesh, and every mesh within its triangle budget.
    #[test]
    fn colliders_and_budgets() {
        entries().par_iter().for_each(|(n, f)| { let b = f(); let (lo, hi) = b.lods[0].0.bounds();
            for s in &b.shapes { let Shape::Box { c, h, rot } = s else { continue }; let r = (*rot * Vec3::X * h.x).abs() + (*rot * Vec3::Y * h.y).abs() + (*rot * Vec3::Z * h.z).abs(); let out = (lo - (*c - r)).max(*c + r - hi).max_element(); assert!(out < 0.35, "{n}: collider {out:.2} m outside the mesh") }
            let (first, last, boxes) = if n.starts_with("grass_lip") { (500, 40, 0) } else if n.starts_with("rubble") { (1500, 60, 10) } else { (4500, 150, 14) };
            assert!(b.lods[0].0.tris() <= first && b.lods[b.lods.len() - 1].0.tris() <= last && b.shapes.len() <= boxes, "{n}: over budget") })
    }
}
