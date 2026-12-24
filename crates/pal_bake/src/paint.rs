//! Layered painter. A [`Look`] is a stack of layers run per texel, from big to small: base colour, painted light, panels, seams, dirt, wear, thread.
//! Colours are sRGB 0..1; roughness and metalness are linear; `h` is height in metres and becomes normal detail. Masks are signed: negative = inside.
use glam::*;
use pal_core::math::{hash2, lerp, saturate, smoothstep, worley2};
use std::collections::HashMap;


use crate::noise::*;

/// What a layer knows about its texel.
pub struct Surf {
    /// sculpt point and normal
    pub p: Vec3, pub n: Vec3, /// normal of the game mesh: slower than `n`, good for broad light
    pub gn: Vec3, /// metres on the cloth, +y along the grain
    pub q: Vec2, /// world directions of q.x and q.y
    pub x: Vec3, pub y: Vec3,
    /// 0 buried .. 1 open; edge > 0 on convex edges, < 0 in creases; form = the same over a wider radius; thick 0 thin .. 1 solid
    pub ao: f32, pub edge: f32, pub form: f32, pub thick: f32, pub way: usize, /// metres per texel
    pub px: f32, /// nearest seam: distance, metres along it, side, style index + 1 (0 = none)
    pub seam: SeamHit, /// vertex colour and material of the game mesh, for looks that keep them
    pub vc: Vec3, pub mat: u8 }
#[derive(Clone, Copy, Default)]
pub struct SeamHit { pub d: f32, pub s: f32, pub id: usize }
#[derive(Clone, Copy)]
pub struct Px { pub col: Vec3, pub rough: f32, pub metal: f32, pub ao: f32, pub h: f32, /// 0..1 how far the paint or dye is worn away, set by wear layers
    pub worn: f32 }

/// One colour per colourway; the last repeats.
#[derive(Clone)]
pub struct Tone(pub Vec<Vec3>);
impl Tone { pub fn at(&self, w: usize) -> Vec3 { self.0.get(w).or(self.0.last()).copied().unwrap_or(Vec3::splat(0.5)) } }
impl From<u32> for Tone { fn from(h: u32) -> Tone { Tone(vec![hex(h)]) } }
impl<const N: usize> From<[u32; N]> for Tone { fn from(h: [u32; N]) -> Tone { Tone(h.map(hex).to_vec()) } }
pub fn hex(h: u32) -> Vec3 { vec3((h >> 16 & 255) as f32, (h >> 8 & 255) as f32, (h & 255) as f32) / 255.0 }
/// Paint light: k < 0 deepens (cool colours towards violet blue, warm ones towards umber), k > 0 lifts towards warm cream. Never towards grey or black.
pub fn tint(c: Vec3, k: f32) -> Vec3 { if k < 0.0 { let k = (-k).min(1.0); let l = c.dot(vec3(0.3, 0.59, 0.11)); let s = (l + (c - l) * 1.12).max(Vec3::ZERO); let warm = smoothstep(0.0, 0.22, (c.x - c.z) / c.max_element().max(0.05)); c.lerp(s * vec3(0.50, 0.52, 0.66).lerp(vec3(0.60, 0.50, 0.45), warm), k) } else { let k = k.min(1.0); let w = Vec3::ONE - (Vec3::ONE - c) * vec3(0.62, 0.66, 0.74); let sat = (c.max_element() - c.min_element()) / c.max_element().max(0.05); let glow = c * 1.40f32.min(0.95 / c.max_element().max(0.05)).max(1.0); /* brighter, same hue: clipping one channel would shift it */ c.lerp(w.lerp(glow, smoothstep(0.15, 0.5, sat) * 0.75), k) } }
/// [`tint`] for the current material: metal darkens and lifts neutrally, everything else shifts hue.
fn shade(o: &mut Px, k: f32) { let c = tint(o.col, k); let n = if k < 0.0 { o.col * (1.0 - 0.46 * (-k).min(1.0)) } else { o.col.lerp(Vec3::splat(0.90), k.min(1.0) * 0.5) }; o.col = c.lerp(n, o.metal) }
/// Coverage of a signed mask, anti-aliased or feathered by `soft` metres.
pub fn cov(d: f32, soft: f32) -> f32 { smoothstep(soft, -soft, d) }
pub type Mask<'a> = Box<dyn Fn(Vec3) -> f32 + Sync + Send + 'a>;
type Layer<'a> = Box<dyn Fn(&Surf, &mut Px) + Sync + Send + 'a>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Weave { /// canvas: over one, under one
    Plain, /// diagonal ribs (denim, gabardine)
    Twill, /// ribbed stockinette
    Knit, /// strap and belt webbing
    Webbing }

#[derive(Default)]
pub struct Look<'a> { layers: Vec<Layer<'a>>, base: Option<(Tone, f32, f32)> }
impl<'a> Look<'a> {
    pub fn new(col: impl Into<Tone>, rough: f32, metal: f32) -> Self { Look { layers: vec![], base: Some((col.into(), rough, metal)) } }
    /// Escape hatch: any function of the texel.
    pub fn with(mut self, f: impl Fn(&Surf, &mut Px) + Sync + Send + 'a) -> Self { self.layers.push(Box::new(f)); self }
    /// Start from the mesh's own vertex colours. `swap`: (colour in the mesh, colours per way); the closest entry within reach wins, others stay.
    pub fn mesh(swap: Vec<(u32, Tone)>, rough: f32, metal: f32) -> Self { Look::new(0x808080, rough, metal).with(move |s, o| { o.col = s.vc; let mut b = (0.05, None); for (h, t) in &swap { let d = hex(*h).distance(s.vc); if d < b.0 { b = (d, Some(t)) } } if let Some(t) = b.1 { o.col = t.at(s.way) } }) }
    /// Like [`Look::mesh`], but every texel snaps to the nearest entry: crisp borders where the mesh blends two colours.
    pub fn pick(swap: Vec<(u32, Tone)>, rough: f32, metal: f32) -> Self { Look::new(0x808080, rough, metal).with(move |s, o| if let Some((_, t)) = swap.iter().min_by(|a, b| hex(a.0).distance(s.vc).total_cmp(&hex(b.0).distance(s.vc))) { o.col = t.at(s.way) }) }
    /// Run another stack only where the mesh has material `m` (its base colour is ignored, roughness and metalness are used).
    pub fn on(self, m: pal_core::Mat, l: Look<'a>) -> Self { self.with(move |s, o| if s.mat == m as u8 { if let Some((_, r, k)) = &l.base { o.rough = *r; o.metal = *k } for f in &l.layers { f(s, o) } }) }
    /// Big soft painted light: sky from above, bounce from below, forms lifted on their crowns and deepened in folds. 0.5-1.0.
    pub fn light(self, k: f32) -> Self { self.with(move |s, o| { let n = (s.gn * 0.55 + s.n * 0.45).normalize_or(s.gn); let up = n.y * 0.16 + 0.02; let form = (s.form * 1.1).clamp(-0.45, 0.32); let deep = -(1.0 - s.ao).powf(1.15) * 0.62; shade(o, (up + form + deep) * k) }) }
    /// Vertical gradient from `y0` (tinted) to `y1` (untouched).
    pub fn fall(self, col: impl Into<Tone>, y0: f32, y1: f32, k: f32) -> Self { let c = col.into(); self.with(move |s, o| { let t = (1.0 - smoothstep(y0, y1, s.p.y)) * k; o.col = o.col.lerp(c.at(s.way), t) }) }
    /// Slow uneven dye or sun fade, metres per blotch.
    pub fn mottle(self, k: f32, size: f32, seed: u32) -> Self { self.with(move |s, o| { let a = fbm3(s.p / size, 3, seed) - 0.5; shade(o, a * k * 2.0); o.rough += a * k * 0.25 }) }
    /// A panel of another colour and material with a crisp edge; `lift` metres thick (its rim is modelled and gets a contact shade).
    pub fn panel(self, mask: impl Fn(Vec3) -> f32 + Sync + Send + 'a, col: impl Into<Tone>, rough: f32, metal: f32, lift: f32) -> Self {
        let c = col.into(); self.with(move |s, o| { let d = mask(s.p); let w = (s.px * 0.9).max(lift.abs() * 0.5); let k = cov(d, s.px * 0.7); o.col = o.col.lerp(c.at(s.way), k); o.rough = lerp(o.rough, rough, k); o.metal = lerp(o.metal, metal, k); o.h += lift * smoothstep(w, -w, d); if lift > 0.0 && d > 0.0 { let sh = (-(d / (lift * 2.2)).powi(2)).exp() * 0.42; o.ao *= 1.0 - sh; o.col = tint(o.col, -sh * 0.8) } }) }
    /// Printed line of width `w` on the contour of a mask.
    pub fn line(self, mask: impl Fn(Vec3) -> f32 + Sync + Send + 'a, w: f32, col: impl Into<Tone>, k: f32) -> Self { let c = col.into(); self.with(move |s, o| { let d = mask(s.p).abs() - w * 0.5; o.col = o.col.lerp(c.at(s.way), cov(d, s.px * 0.7) * k) }) }
    /// Engraved or pressed groove along a mask contour, dirt settled in it.
    pub fn groove(self, mask: impl Fn(Vec3) -> f32 + Sync + Send + 'a, w: f32, depth: f32) -> Self { self.with(move |s, o| { let d = mask(s.p).abs(); let g = (-(d / (w * 0.55).max(s.px * 0.7)).powi(2)).exp(); o.h -= depth * g; o.col = tint(o.col, -0.75 * g); o.ao *= 1.0 - 0.5 * g; o.rough += 0.1 * g; let r = (-((d - w * 1.1) / (w * 0.5)).powi(2)).exp(); o.col = tint(o.col, 0.22 * r) }) }
    /// Soil in creases and low, sheltered places.
    pub fn dirt(self, col: impl Into<Tone>, k: f32) -> Self { let c = col.into(); self.with(move |s, o| { let a = saturate((1.0 - s.ao) * 1.5 - 0.12) + saturate(-s.edge * 1.6) * 0.8; let n = fbm3(s.p * 55.0, 3, 71); let t = saturate(a * (0.45 + n * 1.1)) * k; o.col = o.col.lerp(o.col * 0.35 + c.at(s.way) * 0.5, t); o.rough = lerp(o.rough, 0.92, t * 0.7); o.metal *= 1.0 - t * 0.75 }) }
    /// Dust or mud climbing from the ground, thinning upwards from `y0` to `y1`.
    pub fn dust(self, col: impl Into<Tone>, y0: f32, y1: f32, k: f32) -> Self { let c = col.into(); self.with(move |s, o| { let n = fbm3(s.p * 24.0, 4, 13); let g = 1.0 - smoothstep(y0, y1, s.p.y + (n - 0.5) * (y1 - y0) * 0.9); let t = saturate(g * (0.55 + 0.6 * n) * (0.75 + 0.25 * s.n.y)) * k; o.col = o.col.lerp(c.at(s.way), t); o.rough = lerp(o.rough, 0.95, t); o.metal *= 1.0 - t }) }
    /// Edge wear: exposes `col` on convex edges, broken up by noise so that only the exposed 5-10 % shows. `amt` 0..1.
    pub fn wear(self, col: impl Into<Tone>, rough: f32, metal: f32, amt: f32, seed: u32) -> Self { self.worn_on(0.8, col, rough, metal, amt, seed) }
    /// The same for sharp edges only: tubes, poles and small round parts, which are convex everywhere.
    pub fn chips(self, col: impl Into<Tone>, rough: f32, metal: f32, amt: f32, seed: u32) -> Self { self.worn_on(0.0, col, rough, metal, amt, seed) }
    fn worn_on(self, form: f32, col: impl Into<Tone>, rough: f32, metal: f32, amt: f32, seed: u32) -> Self { let c = col.into(); self.with(move |s, o| { let n = noise3(s.p * 46.0, seed) * 0.62 + noise3(s.p * 120.0, seed + 3) * 0.23 + noise3(s.p * 330.0, seed + 5) * 0.15; let big = fbm3(s.p * 9.0, 2, seed + 9); let gap = lerp(0.42, 1.12, smoothstep(0.36, 0.62, noise3(s.p * 24.0, seed + 11))); let e = s.edge.max(s.form * form) * (0.45 + 1.1 * big) * gap + (n - 0.5) * 0.42; let th = lerp(1.0, 0.24, amt); let t = smoothstep(th, th + 0.10, e); let halo = smoothstep(th - 0.22, th, e) * (1.0 - t); o.col = tint(o.col, halo * 0.35).lerp(c.at(s.way) * (0.86 + 0.28 * n), t); o.rough = lerp(o.rough, rough + (n - 0.5) * 0.14, t); o.metal = lerp(o.metal, metal, t); o.h -= 0.00012 * t; o.worn = o.worn.max(t) }) }
    /// Cloth rubbed pale on ridges and edges.
    pub fn fade(self, k: f32) -> Self { self.with(move |s, o| { let n = fbm3(s.p * 60.0, 2, 33); let t = saturate(s.edge * 1.3 + s.form * 0.6 - 0.12 + (n - 0.5) * 0.3) * k; o.col = tint(o.col, t * 0.75); o.worn = o.worn.max(t * 0.6) }) }
    /// [`fade`](Self::fade) only where `mask` says so (0..1): cuffs, elbows, pocket edges.
    pub fn fade_on(self, k: f32, mask: impl Fn(Vec3) -> f32 + Sync + Send + 'a) -> Self { self.with(move |s, o| { let m = mask(s.p); if m <= 0.0 { return } let n = fbm3(s.p * 60.0, 2, 33); let t = saturate(s.edge * 1.3 + s.form * 0.6 - 0.12 + (n - 0.5) * 0.3 + 0.22 * m) * k * m; o.col = tint(o.col, t * 0.6); o.rough -= 0.06 * t; o.worn = o.worn.max(t * 0.6) }) }
    /// Felted wool: no threads, a soft matted nap of short fibres that lies along the grain, with slow clumps.
    pub fn nap(self, k: f32, seed: u32) -> Self { self.with(move |s, o| { let q = s.q + (vec2(noise2(s.q * 210.0, seed), noise2(s.q * 210.0, seed + 1)) - 0.5) * 0.006; let f = fbm2(vec2(q.x * 620.0, q.y * 190.0), 3, seed + 2) - 0.5; let c = fbm3(s.p * 95.0, 2, seed + 4) - 0.5; let calm = 1.0 - 0.6 * o.worn; shade(o, (f * 0.16 + c * 0.10) * k * calm); o.h += (f * 0.00022 + c * 0.00018) * k * calm; o.rough += f * 0.05 * k }) }
    /// Thread structure along the grain. Pitch 2-4 mm; fades out by itself when texels get too coarse.
    pub fn weave(self, w: Weave, pitch: f32, k: f32) -> Self { self.with(move |s, o| { let k = k * saturate((pitch / s.px - 1.8) / 1.6); if k <= 0.0 { return } let q = s.q / pitch; let wob = noise2(s.q * 9.0, 3) * 0.6; let (h, slub) = match w {
        Weave::Plain => { let (a, b) = (q.x + wob, q.y + wob); let over = ((a.floor() + b.floor()).rem_euclid(2.0)) < 1.0; let (fx, fy) = (a.rem_euclid(1.0) - 0.5, b.rem_euclid(1.0) - 0.5); let v = if over { (1.0 - fx * fx * 3.4) * (1.0 - fy * fy * 1.4) } else { (1.0 - fy * fy * 3.4) * (1.0 - fx * fx * 1.4) }; (v, hash2(if over { a.floor() as i32 } else { b.floor() as i32 + 9000 }, 1, 7)) }
        Weave::Twill => { let a = q.x + q.y * 0.5 + wob; let f = a.rem_euclid(1.0) - 0.5; let b = (q.y * 1.0 + (a.floor() * 0.37)).rem_euclid(1.0) - 0.5; ((1.0 - f * f * 3.6) * (1.0 - b * b * 0.9), hash2(a.floor() as i32, 2, 7)) }
        Weave::Knit => { let a = q.x; let c = a.floor(); let f = (a - c - 0.5) * 2.0; let v = (q.y * 1.25 + f.abs() * 0.62).rem_euclid(1.0) - 0.5; ((1.0 - f.abs().powi(3)) * (1.0 - v * v * 2.6) * (0.55 + 0.45 * (f.abs() * std::f32::consts::PI).sin()), hash2(c as i32, (q.y * 1.25 + f.abs() * 0.62).floor() as i32, 7)) }
        Weave::Webbing => { let r = (q.x * 0.5).rem_euclid(1.0) - 0.5; let f = (q.y + r.abs() * 1.2).rem_euclid(1.0) - 0.5; ((1.0 - f * f * 3.2) * (1.0 - (r * r * 4.0).powi(3)), hash2((q.y + r.abs()).floor() as i32, 3, 7)) } };
        let calm = 1.0 - 0.75 * o.worn; o.h += (h - 0.6) * pitch * 0.16 * k * calm; o.col = tint(o.col, ((h - 0.62) * 0.55 + (slub - 0.5) * 0.14) * k * calm) }) }
    /// Grained hide: fine cells, deeper creases where it bends (concave places), burnished edges.
    pub fn hide(self, size: f32, k: f32) -> Self { self.with(move |s, o| { let q = s.q + (vec2(noise2(s.q * 90.0, 1), noise2(s.q * 90.0, 2)) - 0.5) * size * 0.8; let (a, b, _) = worley2(q / size, 21); let c = saturate((b - a) * 2.6); let bend = saturate(-s.form * 1.5 + 0.15); let cr = 1.0 - (fbm3(s.p * 26.0, 2, 5) * 2.0 - 1.0).abs(); let cr = smoothstep(0.93, 0.995, cr) * bend; o.h += ((c - 0.8) * size * 0.10 - cr * 0.0006) * k; o.col = tint(o.col, ((c - 0.85) * 0.22 - cr * 0.7) * k); o.rough += (0.07 * (1.0 - c) - 0.16 * saturate(s.edge)) * k; o.col = tint(o.col, saturate(s.edge * 1.2 - 0.1) * 0.5 * k) }) }
    /// Scuffs: patches of short parallel scrapes that lift the paint to `col`, about `size` metres across.
    pub fn scuffs(self, col: impl Into<Tone>, size: f32, k: f32, seed: u32) -> Self { let c = col.into(); self.with(move |s, o| { let (f1, _, id) = worley2(s.q / (size * 1.6), seed); let a = saturate(1.15 - f1 * 1.7) * (id > 0.45) as u32 as f32; let r = Vec2::from_angle((id - 0.7) * 2.2).rotate(s.q); let l = fbm2(vec2(r.x / (size * 0.045), r.y / (size * 0.9)), 2, seed + 2); let t = smoothstep(0.35, 0.75, a) * smoothstep(0.62, 0.72, l) * k; o.col = o.col.lerp(c.at(s.way), t); o.rough = lerp(o.rough, 0.7, t); o.h -= 0.00008 * t }) }
    /// Brushed or ground metal along q.y plus a few long scratches and dings.
    pub fn brushed(self, k: f32, seed: u32) -> Self { self.with(move |s, o| { let g = fbm2(vec2(s.q.x * 1600.0, s.q.y * 55.0), 3, seed) - 0.5; o.rough += g * 0.22 * k; shade(o, g * 0.24 * k); o.h += g * 0.00004 * k; let mut sc = 0.0f32; for i in 0..3 { let a = hash2(i, 1, seed) * 3.0; let r = Vec2::from_angle(a).rotate(s.q); let c = vec2(r.x * 70.0, r.y * 9.0); let id = c.floor(); let u = hash2(id.x as i32, id.y as i32 + i * 777, seed); if u > 0.62 { let f = c - id; let x = 0.2 + 0.6 * hash2(id.x as i32, id.y as i32, seed + 3) + (f.y - 0.5) * 0.3 * (u - 0.8); let w = (s.px * 70.0 * 0.6).max(0.012); sc = sc.max((-((f.x - x) / w).powi(2)).exp() * smoothstep(0.0, 0.3, f.y) * smoothstep(1.0, 0.6, f.y) * (u - 0.62) * 2.4) } } o.h -= sc * 0.00010 * k; shade(o, sc * 0.5 * k); o.rough -= sc * 0.10 * k }) }
    /// Hammered or cast surface: soft facets of `size` metres.
    pub fn hammered(self, size: f32, depth: f32, seed: u32) -> Self { self.with(move |s, o| { let q = s.q / size; let (a, _, id) = worley2(q, seed); let d = 1.0 - a * a; o.h -= d * depth; shade(o, (id - 0.5) * 0.5 - d * 0.18); o.rough += (id - 0.5) * 0.16 }) }
    /// Timber with growth lines along q.y, knots and end checks.
    pub fn timber(self, dark: impl Into<Tone>, k: f32, seed: u32) -> Self { let c = dark.into(); self.with(move |s, o| { let q = s.q; let warp = fbm2(vec2(q.x * 26.0, q.y * 4.5), 3, seed) * 2.6; let kn = { let c = vec2(q.x * 16.0, q.y * 5.0); let (d, _, id) = worley2(c, seed + 3); if id > 0.80 { smoothstep(0.34, 0.0, d) } else { 0.0 } }; let r = (q.x * 95.0 + warp + kn * 3.0).rem_euclid(1.0); let line = smoothstep(0.55, 0.95, r) * smoothstep(1.0, 0.95, r); let pore = noise2(vec2(q.x * 1300.0, q.y * 42.0), seed + 1); let t = saturate(line * 0.75 + (pore - 0.62).max(0.0) * 1.1 + kn * 0.75) * k; o.col = o.col.lerp(c.at(s.way), t); o.h -= (line * 0.00022 + (pore - 0.6).max(0.0) * 0.0002) * k; o.rough += t * 0.16; o.col = tint(o.col, (fbm2(q * vec2(9.0, 2.0), 2, seed + 7) - 0.5) * 0.35 * k) }) }
    /// Cast or painted grain: tiny soft pits.
    pub fn grain(self, size: f32, k: f32, seed: u32) -> Self { self.with(move |s, o| { let n = noise3(s.p / size, seed) - 0.5; let k = k * saturate(size / s.px - 0.8) * (1.0 - 0.9 * saturate(s.edge.max(s.form) * 2.5)) * (0.35 + 1.1 * smoothstep(0.35, 0.65, noise3(s.p * 14.0, seed + 1))); o.h += n * size * 0.12 * k; o.rough += n * 0.10 * k; o.col = tint(o.col, n * 0.12 * k) }) }
    /// Spilled drips or streaks running down from `y`.
    pub fn streaks(self, col: impl Into<Tone>, k: f32, seed: u32) -> Self { let c = col.into(); self.with(move |s, o| { let a = s.p.x * 60.0 + s.p.z * 47.0; let n = noise2(vec2(a, s.p.y * 4.0), seed) * noise2(vec2(a * 3.1, s.p.y * 9.0), seed + 1) * 1.4; let t = smoothstep(0.30, 0.62, n) * (1.0 - s.n.y.abs()) * k * saturate(s.ao); o.col = o.col.lerp(c.at(s.way), t) }) }
    /// Skin: warm blood in thin and rounded places, cool sockets, pores. Zones are (centre, radius, colour, strength).
    pub fn skin(self, zones: Vec<(Vec3, f32, u32, f32)>) -> Self { self.with(move |s, o| { let thin = 1.0 - s.thick; o.col = o.col.lerp(o.col * vec3(1.02, 0.80, 0.74), saturate(thin * 0.45 + (1.0 - s.ao) * 0.40)); for (c, r, h, k) in &zones { let d = s.p.distance(*c) / r; let n = 0.85 + 0.3 * noise3(s.p * 120.0, 4); o.col = o.col.lerp(hex(*h), (-d * d * 1.6).exp() * k * n) } let n = noise3(s.p * 900.0, 2) - 0.5; let m = fbm3(s.p * 95.0, 3, 8) - 0.5; o.h += n * 0.00005; o.rough += n * 0.06 + m * 0.08 - saturate(s.edge) * 0.06; o.col = tint(o.col, m * 0.12 + n * 0.03) }) }
    /// Short hairs (brows, stubble, lashes): strokes inside a mask that follow `dir`.
    pub fn hairs(self, mask: impl Fn(Vec3) -> f32 + Sync + Send + 'a, dir: impl Fn(Vec3) -> Vec3 + Sync + Send + 'a, col: impl Into<Tone>, w: f32, k: f32) -> Self { let c = col.into(); self.with(move |s, o| { let m = cov(mask(s.p), 0.0022); if m <= 0.0 { return } let f = dir(s.p); let f = (f - s.n * f.dot(s.n)).normalize_or(s.y); let b = s.n.cross(f); let u = s.p.dot(b) / w; let v = s.p.dot(f) / (w * 9.0); let i = u.floor(); let a = (v + hash2(i as i32, 3, 1)).rem_euclid(1.0); let st = (1.0 - ((u - i - 0.5) * 2.0).powi(2)) * smoothstep(0.0, 0.2, a) * smoothstep(1.0, 0.5, a); let t = saturate(m * (0.35 + st * 0.9)) * k; o.col = o.col.lerp(c.at(s.way), t); o.h += st * m * w * 0.25; o.rough = lerp(o.rough, 0.62, t) }) }
    /// Sewing lines given to the part: groove, pucker and thread. Without this layer the part's seams are ignored.
    pub fn sewn(self, styles: Vec<Stitch>) -> Self { self.with(move |s, o| { if let Some(t) = s.seam.id.checked_sub(1).and_then(|i| styles.get(i).or(styles.last())) { sew(s, o, t, s.seam.d, s.seam.s) } }) }
    /// Sewing line from a function instead of a path: `(signed distance, metres along the line)`, None where there is no seam.
    pub fn thread(self, f: impl Fn(Vec3) -> Option<(f32, f32)> + Sync + Send + 'a, t: Stitch) -> Self { self.with(move |s, o| if let Some((d, u)) = f(s.p) { if d.abs() < 0.03 { sew(s, o, &t, d, u) } }) }
    pub(crate) fn run(&self, s: &Surf) -> Px { let mut o = Px { col: Vec3::splat(0.5), rough: 0.8, metal: 0.0, ao: s.ao, h: 0.0, worn: 0.0 }; if let Some((c, r, m)) = &self.base { o.col = c.at(s.way); o.rough = *r; o.metal = *m } for l in &self.layers { l(s, &mut o) } o.col = o.col.clamp(Vec3::ZERO, Vec3::ONE); o.rough = o.rough.clamp(0.08, 1.0); o.metal = saturate(o.metal); o.ao = saturate(o.ao); o }
}

/// Groove, swell, bed and thread of one sewing line at signed distance `d`, `u` metres along it.
fn sew(s: &Surf, o: &mut Px, t: &Stitch, d: f32, u: f32) {
    if t.depth > 0.0 { let a = d.abs(); o.h += crate::sculpt::seam(d, u, t.depth, t.pitch * 3.0); let g = (-(a / 0.0022f32.max(s.px)).powi(2)).exp(); o.col = tint(o.col, -0.85 * g + 0.28 * (-((a - 0.0055) / 0.003).powi(2)).exp()); o.ao *= 1.0 - 0.45 * g }
        for r in 0..t.rows { let x = d.abs() - t.off - r as f32 * t.gap; if t.one_side && d < 0.0 { continue } let v = u / t.pitch; let f = (v.rem_euclid(1.0) - 0.5) * t.pitch; let l = vec2(x, (f.abs() - t.pitch * 0.33).max(0.0)); let e = l.length() - t.w; let k = cov(e, s.px * 0.6); let pit = (-(vec2(x, t.pitch * 0.5 - f.abs()) / (t.w * 1.5)).length_squared()).exp(); let bed = (-(x / (t.w * 2.6)).powi(2)).exp(); o.col = tint(o.col, -0.45 * bed * (1.0 - k) - 0.5 * pit); o.h += (1.0 - (l.length() / t.w).min(1.0).powi(2)).max(0.0).sqrt() * t.w * 0.9 - bed * t.w * 0.7 - pit * t.w; o.col = o.col.lerp(tint(t.col.at(s.way), (1.0 - (x / t.w).powi(2)).max(0.0) * 0.3 - 0.1), k); o.rough = lerp(o.rough, 0.7, k); o.metal *= 1.0 - k }
}

/// Thread style of a sewing line. Distances in metres.
#[derive(Clone)]
pub struct Stitch { pub col: Tone, /// thread half width
    pub w: f32, pub pitch: f32, /// first row from the line, then `rows` rows `gap` apart
    pub off: f32, pub rows: u32, pub gap: f32, /// groove between the panels, 0 = top-stitching only
    pub depth: f32, pub one_side: bool }
impl Stitch {
    /// Flat-felled seam: groove and a row on each side.
    pub fn felled(col: impl Into<Tone>) -> Self { Stitch { col: col.into(), w: 0.0007, pitch: 0.0042, off: 0.0050, rows: 1, gap: 0.004, depth: 0.0011, one_side: false } }
    /// Two rows of top-stitching inside an edge.
    pub fn double(col: impl Into<Tone>) -> Self { Stitch { off: 0.0045, rows: 2, gap: 0.0052, depth: 0.0008, one_side: true, ..Self::felled(col) } }
    /// Heavy saddle stitch for leather and canvas gear.
    pub fn saddle(col: impl Into<Tone>) -> Self { Stitch { w: 0.0010, pitch: 0.0068, off: 0.0045, rows: 1, gap: 0.0, depth: 0.0, one_side: true, ..Self::felled(col) } }
    /// Seam without visible thread.
    pub fn blind() -> Self { Stitch { rows: 0, ..Self::felled(0) } }
}
/// A sewing line on the surface and the index of its style in [`Look::sewn`].
#[derive(Clone)]
pub struct Seam { pub path: Vec<Vec3>, pub style: usize }
/// Nearest-segment lookup.
#[derive(Default)]
pub struct Seams { seg: Vec<(Vec3, Vec3, f32, usize)>, grid: HashMap<IVec3, Vec<u32>>, r: f32 }
impl Seams {
    pub fn new(v: &[Seam], r: f32) -> Self { let mut o = Seams { r, ..Default::default() }; for l in v { let mut s = 0.0; for w in l.path.windows(2) { let i = o.seg.len() as u32; o.seg.push((w[0], w[1], s, l.style)); s += w[0].distance(w[1]); let (a, b) = (((w[0].min(w[1]) - r) / r).floor().as_ivec3(), ((w[0].max(w[1]) + r) / r).floor().as_ivec3()); for z in a.z..=b.z { for y in a.y..=b.y { for x in a.x..=b.x { o.grid.entry(ivec3(x, y, z)).or_default().push(i) } } } } } o }
    /// Signed distance in the surface: positive on the right of the walking direction, seen from outside.
    /// Of two lines at the same distance the one at the height of the surface wins, not the one on the far side of a thin strap.
    pub fn at(&self, p: Vec3, n: Vec3) -> SeamHit { if self.seg.is_empty() { return SeamHit::default() } let mut b = SeamHit { d: self.r, s: 0.0, id: 0 }; let mut bd = self.r; if let Some(v) = self.grid.get(&(p / self.r).floor().as_ivec3()) { for &i in v { let (a, c, s, st) = self.seg[i as usize]; let e = c - a; let l = e.length().max(1e-9); let t = ((p - a).dot(e) / (l * l)).clamp(0.0, 1.0); let w = p - a - e * t; let up = w.dot(n); let w = w - n * up; let d = w.length(); let far = d + (up.abs() - 0.0015).max(0.0); if far < bd { bd = far; b = SeamHit { d: if e.cross(n).dot(w) >= 0.0 { d } else { -d }, s: s + l * t, id: st + 1 } } } } b }
}

/// Stroke lettering for lot numbers and stencils, one unit high. Returns signed distance in units.
pub fn stencil(text: &str, q: Vec2, w: f32) -> f32 {
    let mut d = f32::MAX; for (i, c) in text.chars().enumerate() { let o = q - vec2(i as f32 * 0.78, 0.0); if o.x < -0.4 || o.x > 1.0 { continue } for s in glyph(c) { let (a, b) = (vec2(s[0], s[1]), vec2(s[2], s[3])); let e = b - a; let t = ((o - a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); d = d.min((o - a - e * t).length() - w) } } d
}
fn glyph(c: char) -> &'static [[f32; 4]] { match c.to_ascii_uppercase() {
    '0' | 'O' => &[[0.0, 0.0, 0.0, 1.0], [0.5, 0.0, 0.5, 1.0], [0.0, 0.0, 0.5, 0.0], [0.0, 1.0, 0.5, 1.0]], '1' | 'I' => &[[0.25, 0.0, 0.25, 1.0]], '2' => &[[0.0, 1.0, 0.5, 1.0], [0.5, 1.0, 0.5, 0.5], [0.5, 0.5, 0.0, 0.5], [0.0, 0.5, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0]],
    '3' => &[[0.0, 1.0, 0.5, 1.0], [0.5, 1.0, 0.5, 0.0], [0.1, 0.5, 0.5, 0.5], [0.0, 0.0, 0.5, 0.0]], '4' => &[[0.0, 1.0, 0.0, 0.5], [0.0, 0.5, 0.5, 0.5], [0.5, 1.0, 0.5, 0.0]], '5' | 'S' => &[[0.5, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.0, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, 0.0], [0.5, 0.0, 0.0, 0.0]],
    '6' | 'G' => &[[0.5, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0], [0.5, 0.0, 0.5, 0.5], [0.5, 0.5, 0.15, 0.5]], '7' => &[[0.0, 1.0, 0.5, 1.0], [0.5, 1.0, 0.2, 0.0]], '8' | 'B' => &[[0.0, 0.0, 0.0, 1.0], [0.5, 0.0, 0.5, 1.0], [0.0, 0.0, 0.5, 0.0], [0.0, 1.0, 0.5, 1.0], [0.0, 0.5, 0.5, 0.5]], '9' => &[[0.5, 0.0, 0.5, 1.0], [0.5, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.0, 0.5, 0.5, 0.5]],
    'A' => &[[0.0, 0.0, 0.0, 0.8], [0.0, 0.8, 0.25, 1.0], [0.25, 1.0, 0.5, 0.8], [0.5, 0.8, 0.5, 0.0], [0.0, 0.45, 0.5, 0.45]], 'C' => &[[0.5, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0]], 'D' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.35, 1.0], [0.35, 1.0, 0.5, 0.8], [0.5, 0.8, 0.5, 0.2], [0.5, 0.2, 0.35, 0.0], [0.35, 0.0, 0.0, 0.0]],
    'E' => &[[0.5, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0], [0.0, 0.5, 0.4, 0.5]], 'F' => &[[0.5, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.5, 0.4, 0.5]], 'H' => &[[0.0, 0.0, 0.0, 1.0], [0.5, 0.0, 0.5, 1.0], [0.0, 0.5, 0.5, 0.5]], 'J' => &[[0.5, 1.0, 0.5, 0.0], [0.5, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.3]], 'K' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.45, 0.5, 1.0], [0.12, 0.55, 0.5, 0.0]],
    'L' => &[[0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0]], 'M' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.25, 0.55], [0.25, 0.55, 0.5, 1.0], [0.5, 1.0, 0.5, 0.0]], 'N' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.5, 0.0], [0.5, 0.0, 0.5, 1.0]], 'P' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.5, 1.0], [0.5, 1.0, 0.5, 0.5], [0.5, 0.5, 0.0, 0.5]], 'R' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.5, 1.0], [0.5, 1.0, 0.5, 0.5], [0.5, 0.5, 0.0, 0.5], [0.2, 0.5, 0.5, 0.0]],
    'T' => &[[0.0, 1.0, 0.5, 1.0], [0.25, 1.0, 0.25, 0.0]], 'U' => &[[0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0], [0.5, 0.0, 0.5, 1.0]], 'V' => &[[0.0, 1.0, 0.25, 0.0], [0.25, 0.0, 0.5, 1.0]], 'W' => &[[0.0, 1.0, 0.1, 0.0], [0.1, 0.0, 0.25, 0.5], [0.25, 0.5, 0.4, 0.0], [0.4, 0.0, 0.5, 1.0]], 'X' => &[[0.0, 0.0, 0.5, 1.0], [0.0, 1.0, 0.5, 0.0]], 'Y' => &[[0.0, 1.0, 0.25, 0.5], [0.5, 1.0, 0.25, 0.5], [0.25, 0.5, 0.25, 0.0]], 'Z' => &[[0.0, 1.0, 0.5, 1.0], [0.5, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0]],
    '-' => &[[0.1, 0.5, 0.4, 0.5]], '/' => &[[0.0, 0.0, 0.5, 1.0]], '.' => &[[0.2, 0.0, 0.25, 0.0]], _ => &[] } }
/// The Palisade mark: four stakes, heights 5:7:4:6, one rail. One unit high, centred.
pub fn mark(q: Vec2) -> f32 { let mut d = f32::MAX; for (i, h) in [5.0f32, 7.0, 4.0, 6.0].iter().enumerate() { let c = vec2(i as f32 * 0.24 - 0.36, 0.0); let h = h / 7.0; let p = q - c + vec2(0.0, 0.5); let tip = p.y - h + p.x.abs() * 0.9; d = d.min((p.x.abs() - 0.075).max(-p.y).max(tip)) } d.min((q.x.abs() - 0.5).max((q.y + 0.12).abs() - 0.055)) }
