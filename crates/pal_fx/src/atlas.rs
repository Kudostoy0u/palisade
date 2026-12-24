//! Procedural 2048x2048 sprite atlas: 8x8 cells of 256 px, RGBA8 straight alpha, RGB is **sRGB encoded**.
//! Every cell keeps ~8 px of empty padding, and colour is defined under alpha 0, so bilinear/mip sampling never fringes.
//! Orientation: the top of a cell (v = 0) is the HEAD of a stretched particle, i.e. it points along `Particle.stretch`.
use pal_core::math::{fbm2, hash2, lerp, noise2, saturate, smoothstep, worley2, Rng};
use pal_core::*;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

pub const ATLAS: u32 = 2048;
pub const CELL: u32 = 256;

/// Atlas indices (row * 8 + column).
pub mod spr {
    pub const GLOW: u32 = 0;
    pub const GLOW_CORE: u32 = 1;
    pub const SMOKE_A: u32 = 2;
    pub const SMOKE_B: u32 = 3;
    pub const SMOKE_C: u32 = 4;
    pub const SMOKE_D: u32 = 5;
    pub const WISP: u32 = 6;
    pub const DUST: u32 = 7;
    pub const STAR_A: u32 = 8;
    pub const STAR_B: u32 = 9;
    /// strip of thin air: the same along its whole length, so segments laid end to end are one smooth ribbon
    pub const VEIL: u32 = 10;
    /// third star: now the same cell as STAR_A (its cell became VEIL)
    pub const STAR_C: u32 = STAR_A;
    pub const JET: u32 = 11;
    pub const FLAME_A: u32 = 12;
    pub const FLAME_B: u32 = 13;
    pub const FIRE_A: u32 = 14;
    pub const FIRE_B: u32 = 15;
    pub const SPARK: u32 = 16;
    pub const STREAK: u32 = 17;
    pub const RING: u32 = 18;
    pub const DUST_RING: u32 = 19;
    pub const SPLINTER_A: u32 = 20;
    pub const SPLINTER_B: u32 = 21;
    pub const BRICK_CHIP_A: u32 = 22;
    pub const BRICK_CHIP_B: u32 = 23;
    pub const METAL_SHARD_A: u32 = 24;
    pub const METAL_SHARD_B: u32 = 25;
    pub const GLASS_SHARD: u32 = 26;
    pub const STONE_CHIP: u32 = 27;
    pub const LEAF_A: u32 = 28;
    pub const LEAF_B: u32 = 29;
    pub const GRASS_BIT: u32 = 30;
    pub const SEED: u32 = 31;
    pub const DROPLET: u32 = 32;
    pub const SPLASH: u32 = 33;
    /// rarity mark with the high side right, see `MARK`
    pub const MARK_R: u32 = 34;
    /// old name: this cell held a ring of ripples (they are drawn as strips now)
    pub const RIPPLE: u32 = 34;
    pub const SNOWFLAKE: u32 = 35;
    pub const SNOW_CLUMP: u32 = 36;
    pub const BEAM: u32 = 37;
    pub const PILLAR: u32 = 38;
    pub const SHIELD_SHARD_A: u32 = 39;
    pub const SHIELD_SHARD_B: u32 = 40;
    pub const SHIELD_WEB: u32 = 41;
    pub const ARC_A: u32 = 42;
    /// second arc: now the same cell as ARC_A (cell 43 became TONGUE)
    pub const ARC_B: u32 = 42;
    /// torn tongue of hot air, cream to plum; the tip is the head
    pub const TONGUE: u32 = 43;
    pub const HOLE_WOOD: u32 = 44;
    pub const HOLE_STONE: u32 = 45;
    pub const HOLE_METAL: u32 = 46;
    pub const HOLE_DIRT: u32 = 47;
    pub const HOLE_GLASS: u32 = 48;
    pub const SCORCH: u32 = 49;
    pub const FOOTPRINT: u32 = 50;
    /// rarity mark over loot: a stake with a cut top, high side left
    pub const MARK: u32 = 51;
    /// old name: this cell held a paper scrap
    pub const CONFETTI: u32 = 51;
    /// tyre mark; stamps tile along v
    pub const TREAD: u32 = 52;
    /// old name: this cell held a paper streamer
    pub const RIBBON: u32 = 52;
    pub const BIRD_UP: u32 = 53;
    pub const BIRD_DOWN: u32 = 54;
    pub const SPARKLE: u32 = 55;
    /// healing: a small rising stake with a rope lashing
    pub const STAKE: u32 = 56;
    /// old name of `STAKE`
    pub const PLUS: u32 = 56;
    pub const CASING: u32 = 57;
    pub const PLANK: u32 = 58;
    pub const BRICK: u32 = 59;
    pub const SCRAP: u32 = 60;
    pub const FABRIC: u32 = 61;
    /// harvest mark: chalked X on a stake
    pub const CHALK: u32 = 62;
    /// old name of `CHALK`
    pub const PING: u32 = 62;
    pub const EMBER: u32 = 63;
}

type Paint = Box<dyn Fn(Vec2) -> Vec4 + Sync + Send>;
/// Painted key light, upper left.
const L2: Vec2 = Vec2::new(-0.51, 0.86);

fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 { a + (b - a) * saturate(t) }
fn ramp(stops: &[(f32, Vec3)], t: f32) -> Vec3 {
    for w in stops.windows(2) { if t <= w[1].0 { return mix3(w[0].1, w[1].1, (t - w[0].0) / (w[1].0 - w[0].0)) } }
    stops[stops.len() - 1].1
}
fn rot2(p: Vec2, a: f32) -> Vec2 { let (s, c) = a.sin_cos(); vec2(p.x * c - p.y * s, p.x * s + p.y * c) }
/// Distance to segment and parameter along it.
fn seg(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) { let ab = b - a; let t = saturate((p - a).dot(ab) / ab.length_squared().max(1e-9)); ((p - a - ab * t).length(), t) }
/// Signed distance to a simple polygon (negative inside).
fn poly(p: Vec2, v: &[Vec2]) -> f32 {
    let mut d = (p - v[0]).length_squared(); let mut s = 1.0; let n = v.len(); let mut j = n - 1;
    for i in 0..n {
        let e = v[j] - v[i]; let w = p - v[i]; let b = w - e * saturate(w.dot(e) / e.length_squared().max(1e-9)); d = d.min(b.length_squared());
        let c = [p.y >= v[i].y, p.y < v[j].y, e.x * w.y > e.y * w.x]; if c.iter().all(|x| *x) || c.iter().all(|x| !*x) { s = -s } j = i;
    }
    s * d.sqrt()
}
fn edge(d: f32) -> f32 { smoothstep(0.012, -0.012, d) }
fn grey(v: f32, a: f32) -> Vec4 { vec4(v, v, v, a) }

/// Cauliflower of spheres. Returns (alpha sdf, normal, height 0..1).
struct Puff { s: Vec<(Vec2, f32, f32)>, seed: u32, warp: f32 }
impl Puff {
    fn new(seed: u32, lobes: usize, squash: f32) -> Puff {
        let mut r = Rng::new(seed as u64 * 977 + 5); let mut s = vec![(vec2(0.0, -0.05), 0.5, 0.12)]; let a0 = r.f() * TAU;
        for i in 0..lobes { let a = a0 + (i as f32 + r.range(-0.28, 0.28)) / lobes as f32 * TAU; let rad = r.range(0.2, 0.36); let d = (0.88 - rad) * r.range(0.84, 1.0); s.push((vec2(a.cos() * d, a.sin() * d * squash), rad, r.range(-0.12, 0.12))) }
        for _ in 0..lobes { let a = r.f() * TAU; let d = r.range(0.12, 0.5); s.push((vec2(a.cos() * d, a.sin() * d * squash), r.range(0.15, 0.26), r.range(0.16, 0.34))) }
        Puff { s, seed, warp: 0.05 }
    }
    fn eval(&self, p: Vec2) -> (f32, Vec3, f32) {
        let p = p + vec2(fbm2(p * 3.4, 3, self.seed), fbm2(p * 3.4 + 9.0, 3, self.seed + 3)) * self.warp;
        let (mut sd, mut n, mut wsum, mut top) = (9.0f32, Vec3::ZERO, 1e-6, 0.0f32);
        for &(c, r, z0) in &self.s {
            let q = p - c; let d2 = q.length_squared(); let d = d2.sqrt() - r; let k = 0.07; let h = (k - (sd - d).abs()).max(0.0) / k; sd = sd.min(d) - h * h * k * 0.25;
            let zz = r * r - d2; if zz > 0.0 { let z = zz.sqrt(); let w = ((z + z0) * 17.0).exp(); n += vec3(q.x, q.y, z) / r * w; wsum += w; top = top.max(z + z0) }
        }
        (sd, (n / wsum).normalize_or(Vec3::Z), saturate(top / 0.75))
    }
}
fn smoke(seed: u32, lobes: usize, squash: f32, soft: f32) -> Paint {
    let pf = Puff::new(seed, lobes, squash); let l = vec3(-0.48, 0.74, 0.47).normalize();
    Box::new(move |p| {
        let (sd, n, h) = pf.eval(p); let li = n.dot(l) * 0.5 + 0.5; let brush = fbm2(vec2(p.x * 5.0 + p.y * 2.0, p.y * 9.0), 3, seed + 40) * 0.07;
        // two soft painterly bands plus crease occlusion
        let band = 0.55 * smoothstep(0.34, 0.62, li + brush) + 0.45 * smoothstep(0.62, 0.9, li + brush); let ao = lerp(0.8, 1.0, smoothstep(0.1, 0.62, h));
        let c = mix3(vec3(0.60, 0.62, 0.70), vec3(1.0, 0.99, 0.965), band) * ao; let a = smoothstep(0.015, -soft, sd) * lerp(0.72, 1.0, smoothstep(0.0, -0.3, sd));
        c.extend(a * smoothstep(1.0, 0.93, p.length()))
    })
}
fn fire(seed: u32, lobes: usize) -> Paint {
    let pf = Puff::new(seed, lobes, 1.0);
    let g = [(0.0, vec3(0.30, 0.07, 0.04)), (0.24, vec3(0.74, 0.17, 0.05)), (0.46, vec3(0.98, 0.42, 0.09)), (0.68, vec3(1.0, 0.74, 0.24)), (0.9, vec3(1.0, 0.95, 0.72))];
    Box::new(move |p| {
        let (sd, n, h) = pf.eval(p); let nz = fbm2(p * 4.2, 3, seed + 9); let core = 1.0 - p.length();
        let t = h * 0.5 + core * 0.42 + n.z * 0.12 + nz * 0.2 - 0.12;
        ramp(&g, t).extend(smoothstep(0.01, -0.07, sd))
    })
}
fn star(seed: u32, n: usize, fat: f32, uneven: f32) -> Paint {
    let mut r = Rng::new(seed as u64); let a0 = r.f() * TAU;
    let sp: Vec<(Vec2, f32, f32)> = (0..n).map(|i| { let a = a0 + (i as f32 + r.range(-0.2, 0.2)) / n as f32 * TAU; let long = if i % 2 == 0 { 1.0 } else { 1.0 - uneven }; (vec2(a.cos(), a.sin()), 0.95 * long * r.range(0.84, 1.0), fat * r.range(0.8, 1.2)) }).collect();
    Box::new(move |p| {
        let mut d = 9.0f32; let mut hot = 0.0f32;
        for &(dir, len, w) in &sp { let t = p.dot(dir); if t < -0.05 { continue } let u = saturate(t / len); let half = w * (1.0 - u).powf(1.35); let q = p.perp_dot(dir).abs() - half; d = d.min(if t > len { 1.0 } else { q }); hot = hot.max(saturate(-q / w.max(0.01)) * (1.0 - u * 0.7)) }
        let r = p.length(); d = d.min(r - fat * 1.35); hot = hot.max(1.0 - r / (fat * 2.4));
        let body = smoothstep(0.02, -0.025, d); let halo = (1.0 - r).max(0.0).powf(3.0) * 0.4;
        mix3(vec3(1.0, 0.72, 0.36), vec3(1.0, 0.985, 0.92), hot * 1.5).extend((body + halo * (1.0 - body)).min(1.0))
    })
}
fn flame(seed: u32, lean: f32) -> Paint {
    let g = [(0.0, vec3(0.86, 0.22, 0.05)), (0.35, vec3(1.0, 0.5, 0.1)), (0.65, vec3(1.0, 0.8, 0.3)), (1.0, vec3(1.0, 0.97, 0.8))];
    Box::new(move |p| {
        let t = (p.y + 0.92) / 1.84; let sway = (noise2(vec2(p.y * 1.7, 0.3), seed) * 0.34 + lean * t) * t; let x = p.x - sway;
        let lick = noise2(vec2(x * 4.5, p.y * 2.6 - 1.0), seed + 2) * 0.17 * t; let w = 0.5 * (saturate(t) * PI).sin().max(0.0).powf(0.55) * (1.0 - t).max(0.0).powf(0.55) * 1.35 + lick;
        let d = x.abs() - w; let inside = saturate(-d / 0.36); let base = smoothstep(0.0, 0.16, t);
        ramp(&g, inside * 1.25 + (0.35 - t) * 0.35).extend(smoothstep(0.01, -0.09, d) * base * smoothstep(1.0, 0.92, t))
    })
}

/// Chunky faceted chip: a bevelled top facet and per-edge side facets lit from the upper left.
struct Chip { v: Vec<Vec2>, top: Vec<Vec2>, shade: Vec<f32> }
impl Chip {
    fn from(v: Vec<Vec2>, inset: f32, seed: u64) -> Chip {
        let mut r = Rng::new(seed); let c = v.iter().sum::<Vec2>() / v.len() as f32; let top = v.iter().map(|q| c + (*q - c) * (1.0 - inset * r.range(0.7, 1.3)) + L2 * 0.03).collect();
        let shade = (0..v.len()).map(|i| { let m = (v[i] + v[(i + 1) % v.len()]) * 0.5 - c; 0.72 + 0.25 * m.normalize_or_zero().dot(L2) + r.range(-0.04, 0.04) }).collect(); Chip { v, top, shade }
    }
    fn rand(seed: u64, n: usize, sx: f32, sy: f32, inset: f32) -> Chip {
        let mut r = Rng::new(seed); let a0 = r.f() * TAU; let v = (0..n).map(|i| { let a = a0 + (i as f32 + r.range(-0.3, 0.3)) / n as f32 * TAU; let k = r.range(0.78, 1.0); vec2(a.cos() * sx * k, a.sin() * sy * k) }).collect(); Chip::from(v, inset, seed + 1)
    }
    /// (sdf, brightness, is top)
    fn eval(&self, p: Vec2) -> (f32, f32, bool) {
        let d = poly(p, &self.v); let dt = poly(p, &self.top); if dt < 0.0 { let rim = smoothstep(-0.05, 0.0, dt); return (d, 0.86 + 0.14 * rim, true) }
        let n = self.v.len(); let mut best = (9.0, 0); for i in 0..n { let q = seg(p, self.v[i], self.v[(i + 1) % n]).0; if q < best.0 { best = (q, i) } } (d, self.shade[best.1], false)
    }
}
fn wood_col(p: Vec2, seed: u32) -> Vec3 { let g = noise2(vec2(p.x * 13.0 + noise2(p * 2.0, seed) * 1.2, p.y * 1.1), seed + 4); let k = 0.5 + 0.5 * g; mix3(vec3(0.55, 0.40, 0.27), vec3(0.89, 0.74, 0.54), smoothstep(0.15, 0.75, k)) }
fn splinter(seed: u32, w: f32, bend: f32) -> Paint {
    let mut r = Rng::new(seed as u64); let teeth: Vec<f32> = (0..9).map(|_| r.range(0.0, 0.24)).collect();
    let mut v = vec![]; for i in 0..=8 { let t = i as f32 / 8.0; let y = -0.88 + 1.76 * t; v.push(vec2(bend * (t - 0.5) * (t - 0.5) * 3.0 - w * (1.0 - t).powf(0.6) * (0.75 + teeth[i]), y)) }
    for i in (0..8).rev() { let t = i as f32 / 8.0; let y = -0.88 + 1.76 * t - if i == 0 { 0.14 } else { 0.0 }; v.push(vec2(bend * (t - 0.5) * (t - 0.5) * 3.0 + w * (1.0 - t).powf(0.7) * (0.8 + teeth[8 - i]), y + 0.04)) }
    v.iter_mut().for_each(|q| q.y = q.y.clamp(-0.93, 0.93));
    Box::new(move |p| { let d = poly(p, &v); let t = (p.y + 0.9) / 1.8; let c = bend * (t - 0.5) * (t - 0.5) * 3.0; let side = smoothstep(-0.05, 0.05, p.x - c); (wood_col(p, seed) * lerp(1.06, 0.68, side)).extend(edge(d)) })
}
fn blade(p: Vec2, w: f32, curve: f32) -> (f32, f32, f32) { let t = (p.y + 0.9) / 1.8; let x = p.x - curve * (t * t - 0.35); (if (0.0..1.0).contains(&t) { x.abs() - w * (t * PI).sin().max(0.0).powf(0.7) + 0.013 } else { 1.0 }, x, t) }
fn arc(seed: u32) -> Paint {
    let mut r = Rng::new(seed as u64); let mut pts = vec![vec2(0.0, -0.9), vec2(0.0, 0.9)]; let mut amp = 0.34;
    for _ in 0..4 { let mut o = vec![pts[0]]; for w in pts.windows(2) { o.push((w[0] + w[1]) * 0.5 + vec2(r.range(-amp, amp), r.range(-amp, amp) * 0.25)); o.push(w[1]) } pts = o; amp *= 0.55 }
    let mut segs: Vec<(Vec2, Vec2, f32)> = pts.windows(2).map(|w| (w[0], w[1], 1.0)).collect();
    for _ in 0..3 { let i = r.below(11) + 2; let mut a = pts[i]; let side = if r.chance(0.5) { 1.0 } else { -1.0 }; for k in 0..3 { let b = a + vec2(side * r.range(0.06, 0.2), r.range(0.06, 0.2)); segs.push((a, b, 0.6 - 0.17 * k as f32)); a = b } }
    Box::new(move |p| { let (mut core, mut halo) = (0.0f32, 0.0f32); for &(a, b, k) in &segs { let d = seg(p, a, b).0; core = core.max(smoothstep(0.034 * k, 0.008 * k, d) * (0.4 + 0.6 * k)); halo = halo.max((-d * d / (0.011 * k)).exp() * 0.45 * k) }
        let e = smoothstep(1.0, 0.86, p.y.abs().max(p.x.abs())); mix3(vec3(0.62, 0.72, 1.0), Vec3::ONE, core).extend((core + halo).min(1.0) * e) })
}
/// Angular crack lines from the centre: (angle, length, wobble seed).
fn cracks(p: Vec2, seed: u32, n: usize, width: f32) -> f32 {
    let r = p.length(); let mut m = 0.0f32; for i in 0..n { let h = hash2(i as i32, 1, seed); let a = (i as f32 + h * 0.7) / n as f32 * TAU; let len = 0.5 + 0.42 * hash2(i as i32, 2, seed);
        let w = noise2(vec2(r * 5.0, i as f32 * 3.7), seed) * 0.16; let q = rot2(p, -(a + w)); if q.x > 0.0 && q.x < len { m = m.max(smoothstep(width * (1.0 - q.x / len) + 0.004, 0.0, q.y.abs())) } } m
}
fn bird(up: bool) -> Paint {
    Box::new(move |p| {
        let x = p.x.abs(); let y = if up { 0.02 + 0.62 * (x * 1.25).sin().max(0.0) - 0.28 * smoothstep(0.55, 1.0, x) } else { 0.12 - 0.42 * x * x - 0.12 * smoothstep(0.5, 1.0, x) } - 0.08;
        let th = 0.105 * (1.0 - x / 0.94).max(0.0).powf(0.55); let wing = (p.y - y).abs() - th; let body = { let q = (p - vec2(0.0, -0.05)) / vec2(0.1, 0.21); (q.length() - 1.0) * 0.1 }; let tail = poly(p, &[vec2(-0.04, -0.15), vec2(0.04, -0.15), vec2(0.1, -0.36), vec2(-0.1, -0.36)]);
        let tip = smoothstep(0.62, 0.86, x); let c = mix3(vec3(0.9, 0.92, 0.95), vec3(0.22, 0.24, 0.3), tip.max(smoothstep(0.02, -0.06, p.y - y) * 0.5)); c.extend(edge(wing.min(body).min(tail)))
    })
}

fn painter(i: u32) -> Paint {
    match i {
        spr::GLOW => Box::new(|p| { let r = p.length(); grey(1.0, ((-r * r * 5.5).exp() * 0.8 + (-r * r * 26.0).exp() * 0.2) * smoothstep(1.0, 0.7, r)) }),
        // hot heart: brightest in the middle, uneven rim, no flat plateau
        spr::GLOW_CORE => Box::new(|p| { let r = p.length(); let q = p.normalize_or(Vec2::X); let e = 0.33 + 0.09 * fbm2(q * 2.6, 3, 5); let c = smoothstep(e, e - 0.13, r); let l = lerp(0.74, 1.0, smoothstep(0.32, 0.06, r)); grey(l, (c * lerp(0.82, 1.0, smoothstep(0.3, 0.0, r)) + (1.0 - c) * (-(r - 0.24).max(0.0) * 5.5).exp() * 0.42).min(1.0) * smoothstep(1.0, 0.7, r)) }),
        spr::SMOKE_A => smoke(11, 8, 0.96, 0.13),
        spr::SMOKE_B => smoke(23, 7, 0.88, 0.16),
        spr::SMOKE_C => smoke(38, 9, 1.0, 0.12),
        spr::SMOKE_D => smoke(57, 6, 0.8, 0.2),
        spr::WISP => Box::new(|p| {
            let t = (p.y + 0.92) / 1.84; let c = noise2(vec2(p.y * 1.5, 0.4), 71) * 0.5 * t; let x = p.x - c; let w = 0.08 + 0.32 * t; let n = fbm2(vec2(x * 3.5 / w.max(0.1) * 0.3 + p.y, p.y * 2.2), 4, 72);
            let strand = 0.55 + 0.45 * (x / w * 5.0 + n * 6.0).sin(); let a = smoothstep(1.0, 0.1, x.abs() / w) * smoothstep(0.0, 0.2, t) * smoothstep(1.0, 0.45, t) * (0.4 + 0.6 * strand); grey(0.92 + 0.08 * strand, a * 0.85) }),
        spr::DUST => { let pf = Puff::new(83, 9, 0.7); Box::new(move |p| { let (sd, n, h) = pf.eval(p); let g = fbm2(p * 5.0, 4, 84); let li = n.dot(vec3(-0.45, 0.7, 0.5)) * 0.5 + 0.5; let sp = noise2(p * 38.0, 85); let grain = smoothstep(0.55, 0.8, sp) * smoothstep(0.16, -0.3, sd);
            let c = lerp(0.78, 1.0, smoothstep(0.3, 0.85, li + g * 0.2)) - grain * 0.2; vec4(c, c * 0.985, c * 0.96, (smoothstep(0.05, -0.3, sd) * (0.78 + 0.42 * g + 0.2 * h) + grain * 0.35).clamp(0.0, 1.0) * smoothstep(1.0, 0.85, p.length())) }) }
        spr::STAR_A => star(101, 6, 0.15, 0.42),
        spr::STAR_B => star(117, 5, 0.18, 0.3),
        spr::VEIL => Box::new(|p| { let x = p.x.abs(); let strands = 0.8 + 0.2 * (p.x * 9.0 + 0.8).sin(); grey(1.0, smoothstep(1.0, 0.0, x).powf(1.4) * strands) }),
        spr::JET => Box::new(|p| {
            let t = (p.y + 0.94) / 1.88; let lobes = 0.06 * (t * 21.0).sin() * (1.0 - t); let w = (0.1 + 0.36 * (saturate(t * 1.25) * PI).sin().max(0.0).powf(0.8)) * (1.0 - t).max(0.0).powf(0.6) + lobes * smoothstep(0.1, 0.3, t); let n = noise2(p * vec2(6.0, 3.0), 140) * 0.05 * t; let d = p.x.abs() - w - n;
            let hot = saturate(-d / 0.16) * (1.1 - t * 0.7); mix3(vec3(1.0, 0.58, 0.2), vec3(1.0, 0.98, 0.88), hot * 1.3).extend(smoothstep(0.03, -0.05, d) * smoothstep(0.0, 0.05, t) * smoothstep(1.0, 0.93, t)) }),
        spr::FLAME_A => flame(151, 0.12),
        spr::FLAME_B => flame(167, -0.2),
        spr::FIRE_A => fire(186, 11),
        spr::FIRE_B => fire(204, 10),
        spr::SPARK => Box::new(|p| { let t = (p.y + 0.94) / 1.88; let w = 0.13 * saturate(t).powf(0.8) * smoothstep(1.0, 0.9, t).sqrt(); let x = p.x.abs(); let c = if w > 1e-3 { smoothstep(w, w * 0.35, x) } else { 0.0 }; let halo = (-(x / (0.1 + w)).powi(2)).exp() * 0.3 * t * smoothstep(1.0, 0.86, t); mix3(vec3(1.0, 0.82, 0.55), Vec3::ONE, c * t).extend(((c * saturate(t * 1.3)) + halo).clamp(0.0, 1.0) * smoothstep(0.0, 0.1, t)) }),
        spr::STREAK => Box::new(|p| { let t = (p.y + 0.96) / 1.92; let body = saturate(t).powf(1.6) * smoothstep(1.0, 0.95, t); let w = 0.05 + 0.17 * t * t; let x = p.x.abs(); let c = (-(x / w).powi(2)).exp(); let h = (-(x / (w * 2.8)).powi(2)).exp() * 0.32; mix3(vec3(1.0, 0.86, 0.66), Vec3::ONE, c * 1.2).extend(((c + h) * body).min(1.0) * smoothstep(1.0, 0.8, x)) }),
        // pressure ring: swells, thins and breaks around the circle, with the front edge crisp and streaks trailing inwards
        spr::RING => Box::new(|p| { let r = p.length(); let q = p.normalize_or(Vec2::X); let n = fbm2(q * 1.9 + 7.0, 3, 241); let fine = noise2(q * 9.0, 242); let edge0 = 0.86 + 0.035 * n; let th = 0.035 + 0.1 * smoothstep(-0.25, 0.45, n); let o = smoothstep(edge0 + 0.018, edge0 - 0.012, r); let band = smoothstep(edge0 - th, edge0 - th * 0.35, r); let streak = smoothstep(edge0 - th - 0.24, edge0, r).powf(2.0) * smoothstep(0.0, 0.5, fine) * 0.4; let gap = smoothstep(-0.34, -0.12, n); grey(1.0, o * (band * 0.85).max(streak) * gap) }),
        spr::DUST_RING => Box::new(|p| { let r = p.length(); let a = p.y.atan2(p.x); let q = vec2(a.cos(), a.sin()); let n = fbm2(q * 3.6 + r * 1.2, 4, 211); let b = worley2(q * 5.0 + vec2(r * 2.0, 0.0), 212).0; let c0 = 0.7 + 0.06 * n; let d = (r - c0).abs() / (0.2 + 0.08 * n); let v = 1.0 - d; let s = lerp(0.74, 1.0, saturate(0.5 + (p.normalize_or_zero().dot(L2) * (r - c0) * 5.0) + (0.5 - b) * 0.6)); vec4(s, s, s * 0.97, smoothstep(0.0, 0.7, v + n * 0.35 - 0.1) * smoothstep(0.98, 0.88, r) * 0.95) }),
        spr::SPLINTER_A => splinter(221, 0.17, 0.12),
        spr::SPLINTER_B => splinter(236, 0.27, -0.16),
        spr::BRICK_CHIP_A | spr::BRICK_CHIP_B => { let b = i == spr::BRICK_CHIP_B; let c = if b { Chip::rand(263, 5, 0.9, 0.62, 0.42) } else { Chip::rand(251, 7, 0.86, 0.8, 0.36) }; Box::new(move |p| { let (d, s, top) = c.eval(p); let n = fbm2(p * 9.0, 3, i) * 0.12 - smoothstep(0.5, 0.7, noise2(p * 17.0, i + 3)) * 0.12; let col = if top { vec3(0.76, 0.45, 0.37) } else { vec3(0.64, 0.35, 0.29) }; (col * (s + n) * 1.1).min(Vec3::ONE).extend(edge(d)) }) }
        spr::STONE_CHIP => { let c = Chip::rand(277, 7, 0.9, 0.6, 0.5); Box::new(move |p| { let (d, s, _) = c.eval(p); let n = fbm2(p * 6.0, 4, 272) * 0.12; (vec3(0.84, 0.82, 0.86) * (s + n) * 1.08).min(Vec3::ONE).extend(edge(d)) }) }
        spr::METAL_SHARD_A | spr::METAL_SHARD_B => {
            let v = if i == spr::METAL_SHARD_A { vec![vec2(-0.5, -0.84), vec2(0.18, -0.66), vec2(0.52, -0.1), vec2(0.3, 0.9), vec2(-0.12, 0.34), vec2(-0.58, 0.12)] } else { vec![vec2(-0.86, -0.3), vec2(-0.2, -0.52), vec2(0.88, -0.36), vec2(0.5, 0.06), vec2(0.62, 0.42), vec2(-0.1, 0.24), vec2(-0.66, 0.5)] };
            let c = Chip::from(v, 0.22, i as u64); Box::new(move |p| { let (d, s, top) = c.eval(p); let u = p.dot(vec2(0.8, 0.6)); let sheen = (-((u - 0.12) * 4.0).powi(2)).exp() * 0.34 + (-((u + 0.36) * 9.0).powi(2)).exp() * 0.2; let br = noise2(vec2(p.x * 3.0 - p.y * 2.0, p.y * 30.0 + p.x * 22.0), i) * 0.045; let k = if top { 0.55 + sheen + br } else { s * 0.8 }; vec3(k * 0.92, k * 0.98, (k * 1.06).min(1.0)).min(Vec3::ONE).extend(edge(d)) }) }
        spr::GLASS_SHARD => { let v = vec![vec2(-0.42, -0.8), vec2(0.34, -0.52), vec2(0.62, 0.2), vec2(0.08, 0.92), vec2(-0.3, 0.3)]; Box::new(move |p| { let d = poly(p, &v); let rim = smoothstep(-0.075, -0.015, d); let sh = smoothstep(0.1, 0.0, (p.x * 0.7 + p.y * 0.5 - 0.05).abs() - 0.06) * 0.5; mix3(vec3(0.68, 0.9, 0.95), Vec3::ONE, rim + sh).extend(edge(d) * (0.3 + rim * 0.65 + sh * 0.6).min(1.0)) }) }
        spr::LEAF_A => Box::new(|p| { let t = (p.y + 0.72) / 1.58; let lob = 1.0 + 0.24 * (t * TAU * 3.3 + 0.8).sin(); let w = 0.52 * (saturate(t) * PI).sin().max(0.0).powf(0.62) * lob * (1.12 - 0.45 * t); let bx = 0.1 * (p.y * 1.6).sin(); let x = p.x - bx; let mut d = x.abs() - w + 0.013; if !(0.0..=1.0).contains(&t) { d = 1.0 }
            let stem = if p.y < -0.6 { (x.abs() - 0.028).max(-0.93 - p.y) } else { 1.0 }; let rib = smoothstep(0.03, 0.012, x.abs()); let vein = smoothstep(0.14, 0.03, (((p.y - x.abs() * 0.85) * 4.2).rem_euclid(1.0) - 0.5).abs()) * 0.6; let side = if x < 0.0 { 0.98 } else { 0.76 }; let c = side + (rib + vein * 0.5) * 0.14 + noise2(p * 6.0, 281) * 0.04; let v = c.min(1.0); grey(if stem < 0.0 && d > 0.0 { 0.62 } else { v }, edge(d.min(stem))) }),
        spr::LEAF_B => Box::new(|p| { let (d, x, t) = blade(p, 0.4, 0.22); let rib = smoothstep(0.03, 0.01, x.abs()); let vein = smoothstep(0.16, 0.02, (((p.y - x.abs() * 1.3) * 5.0).rem_euclid(1.0) - 0.5).abs()); let c = (if x < 0.0 { 1.0 } else { 0.74 }) + rib * 0.12 - vein * 0.07 - t * 0.05; grey(c.min(1.0), edge(d)) }),
        spr::GRASS_BIT => Box::new(|p| { let (d, x, t) = blade(p, 0.13, 0.62); grey(if x < 0.0 { 1.0 } else { 0.72 } - (1.0 - t) * 0.14, edge(d)) }),
        spr::SEED => Box::new(|p| { let c = vec2(0.0, 0.26); let q = p - c; let r = q.length(); let a = q.y.atan2(q.x); let k = (a / TAU * 22.0).rem_euclid(1.0) - 0.5; let hair = smoothstep(0.05, 0.015, k.abs() * r * TAU / 22.0) * smoothstep(0.62, 0.5, r) * smoothstep(-0.25, 0.1, q.y + 0.14); let tip = smoothstep(0.075, 0.0, (k.abs() * r * TAU / 22.0).hypot((r - 0.57) * 0.8)) * smoothstep(-0.25, 0.1, q.y + 0.14) * 0.8; let st = seg(p, vec2(0.0, 0.24), vec2(0.03, -0.66)).0; let pod = ((p - vec2(0.03, -0.74)) / vec2(0.055, 0.14)).length() - 1.0; let g = (-r * r * 7.0).exp() * 0.22;
            let dark = smoothstep(0.1, -0.1, pod); mix3(Vec3::ONE, vec3(0.62, 0.46, 0.3), dark).extend(hair.max(tip).max(smoothstep(0.022, 0.008, st)).max(dark).max(g).min(1.0)) }),
        spr::DROPLET => Box::new(|p| { let t = (p.y + 0.9) / 1.8; let w = 0.42 * (saturate(t * 1.02)).powf(0.75) * (1.0 - saturate((t - 0.55) / 0.45).powi(2)).max(0.0).sqrt(); let d = if (0.0..1.0).contains(&t) { p.x.abs() - w + 0.013 } else { 1.0 }; let n = p.x / w.max(0.05); let hl = smoothstep(0.17, 0.09, (p - vec2(-0.13, 0.42)).length()); let rim = smoothstep(-0.12, 0.0, d); let c = mix3(vec3(0.62, 0.84, 0.92), Vec3::ONE, hl + rim * 0.55 + (-n * 0.3).max(0.0)); c.extend(edge(d) * (0.6 + 0.4 * (hl + rim)).min(1.0)) }),
        // a thrown sheet of water: thin film, bright uneven lip that runs out into a few thick fingers and lets go of drops
        spr::SPLASH => { let mut r = Rng::new(301); let tips: Vec<(f32, f32, f32)> = [(-0.62f32, 0.16f32, 0.09f32), (-0.36, 0.07, 0.12), (-0.05, 0.4, 0.075), (0.2, 0.12, 0.13), (0.4, 0.27, 0.07), (0.7, 0.06, 0.1)].iter().map(|t| (t.0 + r.range(-0.04, 0.04), t.1, t.2)).collect(); let dr: Vec<(Vec2, f32)> = (0..15).map(|k| { let t = tips[k % 6]; (vec2(t.0 + r.range(-0.12, 0.12), (-0.05 + t.1 * 1.3 + r.range(0.06, 0.5)).min(0.88)), r.range(0.01, 0.034)) }).collect();
            Box::new(move |p| { let u = p.x * (1.0 - 0.28 * (0.5 - p.y * 0.5)) / 0.93; let mut top = -0.34 + 0.5 * (1.0 - u * u) + 0.07 * noise2(vec2(u * 2.6, 0.0), 305); for t in &tips { let x = (u - t.0) / t.2; top += t.1 * (0.55 * (-(x * 0.55).powi(2)).exp() + 0.45 * (-(x * 1.7).powi(2)).exp()) } let d = top - p.y; let body = smoothstep(0.0, 0.05, d) * smoothstep(-0.96, -0.45, p.y + 0.12 * noise2(vec2(u * 3.0, 2.0), 307)) * smoothstep(1.0, 0.6, u.abs()); let wl = 0.05 + 0.045 * (0.5 + 0.5 * noise2(vec2(u * 4.0, 1.0), 308)); let lip = (-((d - wl) / wl).powi(2)).exp() * (0.55 + 0.45 * noise2(vec2(u * 7.0, 3.0), 309)); let run = 0.5 + 0.5 * noise2(vec2(u * 11.0, p.y * 1.6), 306); let film = 0.12 + 0.34 * run * run;
                let mut a = body * (film + 0.6 * lip).min(1.0); for t in &tips { if t.1 > 0.1 { let q = vec2(t.0 / (1.0 - 0.28 * 0.35), -0.34 + 0.5 * (1.0 - t.0 * t.0) + t.1 * 1.04); a = a.max(smoothstep(0.05, 0.03, (p - q).length()) * 0.95) } } for (c, w) in &dr { a = a.max(smoothstep(*w, w * 0.55, (p - *c).length())) } let c = mix3(vec3(0.70, 0.88, 0.93), vec3(1.0, 1.0, 1.0), saturate(lip + run * 0.4)); c.extend(a) }) }
        spr::SNOWFLAKE => Box::new(|p| { let r = p.length(); let a = p.y.atan2(p.x); let k = ((a / TAU * 6.0).rem_euclid(1.0) - 0.5).abs(); let arm = smoothstep(0.11, 0.03, k * r * 1.05) * smoothstep(0.86, 0.6, r); let bar = smoothstep(0.06, 0.02, (r + k * 0.5 - 0.56).abs()) * smoothstep(0.2, 0.1, k * r) * 0.8; grey(1.0, (arm.max(bar) * 0.9 + (-r * r * 9.0).exp() * 0.85).min(1.0)) }),
        spr::SNOW_CLUMP => { let pf = Puff::new(331, 7, 0.9); Box::new(move |p| { let (sd, n, h) = pf.eval(p); let li = n.dot(vec3(-0.45, 0.72, 0.5)) * 0.5 + 0.5; let c = mix3(vec3(0.66, 0.77, 0.93), vec3(1.0, 1.0, 1.0), smoothstep(0.35, 0.8, li)); let sp = smoothstep(0.62, 0.8, noise2(p * 22.0, 332)); c.extend((smoothstep(0.0, -0.1, sd) * (0.8 + 0.2 * h)).max(sp * smoothstep(0.18, 0.0, sd)) * smoothstep(1.0, 0.93, p.length())) }) }
        spr::BEAM => Box::new(|p| { let t = (p.y + 0.96) / 1.92; let x = p.x.abs(); let v = (1.0 - saturate(t)).powf(1.5) * smoothstep(0.0, 0.12, t); grey(1.0, ((-(x * 2.7).powi(2)).exp() * 0.6 + (-(x * 9.0).powi(2)).exp() * 0.4) * v * smoothstep(1.0, 0.75, x)) }),
        spr::PILLAR => Box::new(|p| { let t = (p.y + 0.9) / 1.8; let x = p.x.abs() / 0.8; let wall = smoothstep(1.12, 0.82, x) * (0.3 + 0.7 * x.min(1.0).powi(3)); let lines = 0.75 + 0.25 * noise2(vec2(p.x * 11.0, p.y * 0.6), 341); let e = vec2(p.x / 0.8, (p.y + 0.72) / 0.15); let base = (-((e.length() - 0.93) / 0.1).powi(2)).exp(); let up = (1.0 - saturate(t)).powf(1.8) * smoothstep(-0.8, -0.6, p.y + 0.12 * x * x); grey(1.0, (wall * lines * up * 0.85 + base * 0.85).min(1.0) * smoothstep(1.0, 0.94, p.x.abs())) }),
        spr::SHIELD_SHARD_A | spr::SHIELD_SHARD_B => { let v = if i == spr::SHIELD_SHARD_A { vec![vec2(-0.6, -0.5), vec2(0.1, -0.86), vec2(0.7, -0.05), vec2(0.18, 0.88), vec2(-0.34, 0.52)] } else { vec![vec2(-0.28, -0.88), vec2(0.4, -0.2), vec2(0.22, 0.9), vec2(-0.44, 0.22)] };
            Box::new(move |p| { let d = poly(p, &v); let rim = smoothstep(-0.1, -0.02, d); let sh = saturate(0.5 + p.dot(L2) * 0.6); mix3(vec3(0.5, 0.86, 1.0), Vec3::ONE, rim * 0.9 + sh * 0.25).extend((edge(d) * (0.22 + 0.25 * sh + rim * 0.75)).min(1.0) + (-(d.max(0.0) * 14.0)).exp() * 0.22 * (1.0 - edge(d)) * smoothstep(1.0, 0.85, p.length())) }) }
        spr::SHIELD_WEB => Box::new(|p| { let r = p.length(); let w = p + vec2(noise2(p * 2.0, 351), noise2(p * 2.0, 352)) * 0.08; let (f1, f2, id) = worley2(w * 3.6 + 20.0, 353); let e = smoothstep(0.11, 0.02, f2 - f1); let fade = smoothstep(0.98, 0.25, r + (id - 0.5) * 0.24); let gone = smoothstep(0.62, 0.45, id * (0.35 + r)); grey(1.0, ((e * 0.95 + 0.16 * id) * fade * (0.25 + 0.75 * gone)).min(1.0) * smoothstep(1.0, 0.92, r)) }),
        spr::ARC_A => arc(361),
        // torn tongue: ragged on the leading edge, split at the tip, cool plum rim around a hot core that sits low
        spr::TONGUE => { let g = [(0.0, vec3(0.27, 0.12, 0.30)), (0.2, vec3(0.62, 0.17, 0.27)), (0.42, vec3(0.98, 0.33, 0.17)), (0.66, vec3(1.0, 0.66, 0.24)), (0.9, vec3(1.0, 0.95, 0.78))]; Box::new(move |p| { let t = (p.y + 0.94) / 1.88; let x = p.x - 0.12 * (t * 2.6).sin() * t;
            let w = 0.5 * (saturate(t * 1.12 + 0.03)).powf(0.5) * (1.0 - saturate(t)).powf(0.72); let tear = (noise2(vec2(x * 7.0, p.y * 2.2), 377) * 0.16 + noise2(vec2(x * 15.0, p.y * 5.0), 378) * 0.07) * smoothstep(0.12, 0.7, t); let split = smoothstep(0.09, 0.0, (x - 0.05 - 0.05 * (t * 9.0).sin()).abs()) * smoothstep(0.52, 0.86, t) * 0.2;
            let d = x.abs() - w - tear + split; let h = saturate(-d / 0.27) * 1.12 - 0.62 * smoothstep(0.3, 1.0, t) + 0.1 * noise2(vec2(x * 10.0, p.y * 3.0), 379); ramp(&g, h).extend(smoothstep(0.012, -0.03, d) * smoothstep(0.0, 0.14, t) * smoothstep(1.0, 0.95, t)) }) }
        spr::HOLE_WOOD => Box::new(|p| { let q = vec2(p.x, p.y * 0.62); let r = q.length(); let a = p.y.atan2(p.x); let sp = lerp(noise2(vec2(p.x * 11.0, 3.0), 381), noise2(vec2(p.x * 11.0, -3.0), 381), smoothstep(-0.25, 0.25, p.y)) * 0.3; let len = 0.32 + sp + 0.2 * (a.sin().abs()).powi(3); let hole = smoothstep(0.2, 0.15, r + noise2(p * 7.0, 382) * 0.04); let raw = smoothstep(len, len - 0.1, r); let c = mix3(wood_col(p, 383) * 1.12, vec3(0.09, 0.05, 0.03), hole.max(smoothstep(0.32, 0.18, r) * 0.55)); let halo = smoothstep(0.62, 0.2, r) * 0.32; let col = mix3(vec3(0.16, 0.09, 0.05), c.min(Vec3::ONE), raw); col.extend(raw.max(halo).max(hole)) }),
        spr::HOLE_STONE => Box::new(|p| { let r = p.length(); let n = fbm2(p * 4.0, 3, 391) * 0.16; let hole = smoothstep(0.2, 0.13, r + n * 0.4); let chip = smoothstep(0.46, 0.42, r + n); let ck = cracks(p, 392, 7, 0.028) * smoothstep(0.2, 0.36, r); let lit = saturate(0.5 - p.normalize_or_zero().dot(L2) * 0.55); let c = mix3(vec3(0.5, 0.49, 0.53), vec3(0.93, 0.91, 0.9), lit) * lerp(0.6, 1.0, smoothstep(0.15, 0.36, r)); let c = mix3(c, vec3(0.08, 0.075, 0.085), hole); let c = if chip > 0.5 { c } else { vec3(0.13, 0.12, 0.14) }; c.extend(chip.max(ck * 0.85).max(smoothstep(0.66, 0.35, r) * 0.22)) }),
        spr::HOLE_METAL => Box::new(|p| { let r = p.length() * (1.0 + 0.05 * noise2(p * 4.0, 401)); let dir = p.normalize_or_zero().dot(L2); let hole = smoothstep(0.24, 0.2, r); let lip = smoothstep(0.21, 0.25, r) * smoothstep(0.4, 0.31, r); let dent = smoothstep(0.78, 0.36, r); let c = mix3(vec3(0.24, 0.26, 0.3), vec3(1.0, 1.0, 1.0), saturate(0.5 - dir * 0.8)); let d = if dir > 0.0 { vec3(0.05, 0.06, 0.08) } else { vec3(0.9, 0.94, 1.0) }; let col = mix3(mix3(d, c, lip), vec3(0.03, 0.03, 0.04), hole); col.extend(hole.max(lip).max(dent * dir.abs() * 0.42)) }),
        spr::HOLE_DIRT => Box::new(|p| { let r = p.length() + fbm2(p * 5.0, 3, 411) * 0.24; let (f1, _, id) = worley2(p * 6.0, 412); let clod = smoothstep(0.34, 0.24, f1) * smoothstep(0.95, 0.5, r) * step(0.45, id); let pit = smoothstep(0.62, 0.2, r); mix3(vec3(0.17, 0.11, 0.07), vec3(0.55, 0.4, 0.27) * (1.2 - f1), clod).extend((pit * 0.85).max(clod * 0.95)) }),
        spr::HOLE_GLASS => Box::new(|p| { let r = p.length(); let ck = cracks(p, 421, 11, 0.022); let a = (p.y.atan2(p.x) / TAU * 11.0).floor(); let rr = [0.3f32, 0.52].iter().map(|c| smoothstep(0.018, 0.005, (r - c - 0.05 * hash2(a as i32, 0, 422)).abs())).fold(0.0, f32::max) * step(0.3, hash2(a as i32, (r * 4.0) as i32, 423)); let hole = smoothstep(0.12, 0.09, r); mix3(vec3(0.94, 0.98, 1.0), vec3(0.05, 0.07, 0.09), hole).extend(ck.max(rr * 0.8).max(hole).max((-r * r * 14.0).exp() * 0.5)) }),
        spr::SCORCH => Box::new(|p| { let r = p.length(); let a = p.y.atan2(p.x); let q = vec2(a.cos(), a.sin()); let ray = fbm2(q * 4.5, 4, 431) * 0.55; let n = fbm2(p * 5.0, 4, 432); let m = smoothstep(0.95, 0.12, r - ray * r * 0.9 + n * 0.14); let ash = smoothstep(0.15, 0.6, n) * smoothstep(0.6, 0.1, r); mix3(vec3(0.075, 0.06, 0.055), vec3(0.38, 0.34, 0.32), ash * 0.6).extend((m * 0.95).powf(1.25) * smoothstep(1.0, 0.86, r)) }),
        spr::FOOTPRINT => Box::new(|p| { let sole = ((p - vec2(0.02, 0.32)) / vec2(0.36, 0.52)).length() - 1.0; let heel = ((p - vec2(-0.02, -0.56)) / vec2(0.27, 0.3)).length() - 1.0; let waist = (p.x.abs() - 0.18).max((p.y + 0.2).abs() - 0.28) * 3.0; let d = (sole.min(heel).min(waist)) * 0.3; let bars = smoothstep(0.1, 0.24, ((p.y * 5.6 + p.x.abs() * 1.3).rem_euclid(1.0) - 0.5).abs()); let rim = smoothstep(0.05, 0.0, d) * smoothstep(-0.03, 0.0, d); let c = mix3(vec3(0.12, 0.11, 0.12), vec3(0.95, 0.93, 0.9), rim * saturate(0.4 - p.dot(L2))); c.extend((smoothstep(0.01, -0.03, d) * lerp(0.45, 0.85, bars)).max(rim * 0.35)) }),
        // one rarity mark: foot at the bottom, 45 degree cut, high side on the engine's left. Drawn 1.7 x 4 widths, white field, near-black rim (the tint keeps it an ink of its own hue)
        spr::MARK | spr::MARK_R => { let m = if i == spr::MARK { 1.0 } else { -1.0 }; let v = vec![vec2(-0.5, -1.65), vec2(0.5, -1.65), vec2(0.5, 1.65), vec2(-0.5, 0.65)]; Box::new(move |p| { let d = poly(vec2(p.x * 0.85 * m, p.y * 2.0), &v); grey(lerp(0.035, 1.0, smoothstep(0.03, -0.03, d)), smoothstep(0.24, 0.18, d)) }) }
        // tyre mark: two rows of slanted lugs over a smear of rubber, three repeats per cell so stamps join up
        spr::TREAD => Box::new(|p| { let x = p.x.abs(); let w = 0.4 + 0.02 * noise2(p * 6.0, 471); let band = smoothstep(w + 0.02, w - 0.05, x); let lug = ((p.y * 1.5 + x * 0.9).rem_euclid(1.0) - 0.5).abs(); let bar = smoothstep(0.32, 0.24, lug) * smoothstep(0.03, 0.08, x) * smoothstep(w, w - 0.04, x); let worn = 0.72 + 0.28 * smoothstep(-0.4, 0.2, noise2(p * vec2(9.0, 4.0), 472)); let ends = smoothstep(1.0, 0.9, p.y.abs()); vec3(0.11, 0.105, 0.11).extend((band * 0.42).max(bar * 0.9) * worn * ends) }),
        spr::BIRD_UP => bird(true),
        spr::BIRD_DOWN => bird(false),
        spr::SPARKLE => Box::new(|p| { let a = p.abs(); let s = |x: f32, y: f32, l: f32, w: f32| (1.0 - x / l).max(0.0).powf(1.6) * (-(y / (w * (1.02 - x / l).max(0.05))).powi(2)).exp(); let d = rot2(p, PI / 4.0).abs(); let r = p.length(); grey(1.0, (s(a.x, a.y, 0.94, 0.05) + s(a.y, a.x, 0.94, 0.05) + 0.45 * (s(d.x, d.y, 0.42, 0.04) + s(d.y, d.x, 0.42, 0.04)) + (-r * r * 40.0).exp() * 0.9 + (-r * r * 7.0).exp() * 0.13).min(1.0) * smoothstep(1.0, 0.85, r)) }),
        // healing: one pointed survey stake with a clipped shoulder and a rope lashing (never a cross)
        spr::STAKE => { let v = vec![vec2(-0.13, -0.92), vec2(0.13, -0.92), vec2(0.13, 0.52), vec2(-0.13, 0.9)]; Box::new(move |p| { let d = poly(p, &v); let y = p.y + 0.22 * p.x; let rope = (p.x.abs() - 0.19).max((y - 0.02).abs() - 0.085) - 0.025; let turn = smoothstep(0.34, 0.14, ((y * 13.0).rem_euclid(1.0) - 0.5).abs()); let wood = mix3(vec3(0.70, 0.76, 0.66), Vec3::ONE, smoothstep(0.05, -0.04, p.x)) * if p.y > 0.38 - 1.46 * (p.x - 0.13) { 1.0 } else { 0.94 }; let c = if rope < 0.0 { vec3(1.0, 0.95, 0.84) * lerp(1.0, 0.72, turn) } else { wood * if rope < 0.04 { 0.5 } else { 1.0 } }; let q = d.min(rope); let core = edge(q); c.extend((core + (1.0 - core) * (-q.max(0.0) * 11.0).exp() * 0.22).min(1.0) * smoothstep(1.0, 0.85, p.x.abs().max(p.y.abs()))) }) }
        spr::CASING => Box::new(|p| { let w = if p.y < -0.62 { 0.3 } else if p.y < -0.52 { 0.22 } else if p.y > 0.55 { 0.22 } else { 0.28 }; let d = (p.x.abs() - w).max(p.y.abs() - 0.84); let u = p.x / w; let k = 0.42 + 0.5 * (-((u + 0.4) * 2.4).powi(2)).exp() + 0.18 * (-((u - 0.7) * 5.0).powi(2)).exp() + if p.y > 0.74 { -0.3 } else { 0.0 }; mix3(vec3(0.5, 0.3, 0.1), vec3(1.0, 0.92, 0.66), k).extend(edge(d)) }),
        spr::PLANK => { let v = vec![vec2(-0.3, -0.9), vec2(-0.12, -0.72), vec2(0.02, -0.92), vec2(0.16, -0.66), vec2(0.32, -0.82), vec2(0.33, 0.58), vec2(0.2, 0.9), vec2(0.08, 0.6), vec2(-0.06, 0.84), vec2(-0.2, 0.52), vec2(-0.31, 0.76)]; Box::new(move |p| { let d = poly(p, &v); let e = smoothstep(-0.07, -0.02, d); let li = if p.x < -0.22 { 0.16 } else if p.x > 0.23 { -0.24 } else { 0.0 }; let end = smoothstep(0.42, 0.8, p.y.abs()) * 0.14; let nail = smoothstep(0.045, 0.03, (p - vec2(0.02, 0.3)).length()); mix3(wood_col(p * vec2(0.8, 1.0), 451) * (0.96 + li + end - e * 0.08), vec3(0.25, 0.24, 0.26), nail).min(Vec3::ONE).extend(edge(d)) }) }
        spr::BRICK => { let v = vec![vec2(-0.86, -0.42), vec2(0.7, -0.46), vec2(0.88, -0.22), vec2(0.84, 0.4), vec2(-0.42, 0.46), vec2(-0.62, 0.28), vec2(-0.88, 0.24)]; let c = Chip::from(v, 0.17, 461); Box::new(move |p| { let (d, s, top) = c.eval(p); let n = fbm2(p * 7.0, 4, 462) * 0.14; let mort = smoothstep(0.1, 0.35, noise2(p * 3.0 + 4.0, 463)) * smoothstep(0.05, 0.3, p.y) * 0.7; let col = mix3(if top { vec3(0.73, 0.43, 0.35) } else { vec3(0.63, 0.36, 0.3) }, vec3(0.86, 0.82, 0.76), mort); (col * (s + n) * 1.1).min(Vec3::ONE).extend(edge(d)) }) }
        spr::SCRAP => { let v = vec![vec2(-0.78, -0.62), vec2(-0.1, -0.74), vec2(0.66, -0.56), vec2(0.84, 0.1), vec2(0.5, 0.36), vec2(0.62, 0.74), vec2(-0.16, 0.6), vec2(-0.6, 0.78), vec2(-0.88, 0.08)]; Box::new(move |p| { let d = poly(p, &v); let u = p.x + 0.18 * p.y; let cor = (u * 11.0).sin(); let fold = if p.y > 0.12 + 0.2 * p.x { 0.13 } else { -0.05 }; let e = smoothstep(-0.05, -0.01, d); let k = 0.56 + 0.085 * cor + fold * 0.9 + e * 0.2 + noise2(p * 14.0, 471) * 0.03; vec3(k * 0.88, k * 0.98, k * 1.1).clamp(Vec3::ZERO, Vec3::ONE).extend(edge(d)) }) }
        spr::FABRIC => Box::new(|p| { let q = p + vec2(noise2(p * 2.0, 481), noise2(p * 2.0, 482)) * 0.09; let fr = noise2(p * 13.0, 483) * 0.028; let d = (q.x.abs() - 0.6).max(q.y.abs() - 0.82).max(q.x + q.y - 1.22) + fr; let fold = 0.82 + 0.2 * ((q.x * 2.4 + q.y * 3.4).sin()); let w = 0.03 * ((p.x * 60.0).sin() * (p.y * 60.0).sin()); grey((fold + w).min(1.0), edge(d)) }),
        // harvest mark: an X on a stake, drawn by hand in chalk; the upper right arm is cut off square. The ink smudge keeps it readable on pale stone.
        spr::CHALK => Box::new(|p| {
            // a wide X with a short leaning stake below, kept apart by a gap: no second crossbar, nothing that reads as a cross or a figure
            let w = p + vec2(noise2(p * 2.6, 501), noise2(p * 2.6, 502)) * 0.045; let q = w - vec2(0.0, 0.24); let rough = |t: f32, k: f32| 1.0 + 0.22 * noise2(vec2(t * 9.0, k), 503);
            let (d1, t1) = seg(q, vec2(-0.6, -0.5), vec2(0.74, 0.62)); let (d2, t2) = seg(q, vec2(-0.58, 0.52), vec2(0.6, -0.5)); let (d3, t3) = seg(w, vec2(0.03, -0.44), vec2(-0.07, -0.9));
            let clip = if q.y > 0.0 { q.x + 0.1 * q.y - 0.55 } else { -1.0 }; let d = (d1 - 0.095 * rough(t1, 3.0)).max(clip).min(d2 - lerp(0.1, 0.075, t2) * rough(t2, 7.0)).min(d3 - lerp(0.085, 0.045, t3) * rough(t3, 11.0));
            // the stick skips over the grain of the surface
            let grain = smoothstep(-0.42, 0.06, noise2(p * 27.0, 504) + 0.45 * noise2(vec2(p.x * 9.0 - p.y * 9.0, (p.x + p.y) * 46.0), 505) - d * 3.0); let body = smoothstep(0.025, -0.03, d) * lerp(0.28, 1.0, grain); let dust = (-d.max(0.0) * 13.0).exp() * 0.2 * smoothstep(-0.2, 0.5, noise2(p * 19.0, 506)); let ink = smoothstep(0.13, 0.015, d) * 0.55;
            let a = body + (1.0 - body) * ink; mix3(vec3(0.10, 0.12, 0.20), vec3(1.0, 0.975, 0.915), (body + dust) / a.max(1e-3)).extend(a.max(dust) * smoothstep(1.0, 0.92, p.abs().max_element()))
        }),
        spr::EMBER => { let v: Vec<Vec2> = (0..7).map(|k| { let a = k as f32 / 7.0 * TAU; let r = 0.36 + 0.14 * hash2(k, 0, 491); vec2(a.cos(), a.sin()) * r }).collect(); Box::new(move |p| { let d = poly(p, &v); let r = p.length(); let c = smoothstep(0.03, -0.06, d); mix3(vec3(1.0, 0.45, 0.15), vec3(1.0, 0.93, 0.7), saturate(-d * 4.5)).extend((c + (1.0 - c) * (-(d.max(0.0)) * 6.5).exp() * 0.42).min(1.0) * smoothstep(1.0, 0.72, r)) }) }
        _ => Box::new(|_| Vec4::ZERO),
    }
}
fn step(e: f32, x: f32) -> f32 { if x >= e { 1.0 } else { 0.0 } }

/// Render one cell with 3x3 supersampling (premultiplied averaging, then back to straight alpha).
fn cell(i: u32) -> Vec<[u8; 4]> {
    let f = painter(i); let n = CELL as usize; let mut o = vec![[0u8; 4]; n * n]; const PAD: f32 = 8.0; let s = 2.0 / (CELL as f32 - 2.0 * PAD);
    for y in 0..n { for x in 0..n {
        let (mut pm, mut flat, mut a) = (Vec3::ZERO, Vec3::ZERO, 0.0);
        for sy in 0..3 { for sx in 0..3 {
            let p = vec2((x as f32 + (sx as f32 + 0.5) / 3.0 - CELL as f32 * 0.5) * s, (CELL as f32 * 0.5 - y as f32 - (sy as f32 + 0.5) / 3.0) * s);
            let c = f(p); let m = p.abs().max_element(); let ca = saturate(c.w) * smoothstep(1.0, 0.985, m); pm += c.truncate() * ca; flat += c.truncate(); a += ca
        } }
        let c = if a > 1e-3 { pm / a } else { flat / 9.0 }.clamp(Vec3::ZERO, Vec3::ONE) * 255.0 + 0.5; o[y * n + x] = [c.x as u8, c.y as u8, c.z as u8, (a / 9.0 * 255.0 + 0.5) as u8];
    } }
    o
}
pub fn build() -> Image {
    let cells: Vec<_> = (0..64u32).into_par_iter().map(cell).collect(); let mut im = Image::new(ATLAS, ATLAS);
    for (i, c) in cells.into_iter().enumerate() { im.blit(&Image { w: CELL, h: CELL, px: c }, i as u32 % 8 * CELL, i as u32 / 8 * CELL) }
    im
}
