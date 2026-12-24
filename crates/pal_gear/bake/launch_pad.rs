//! Surfaces of the launch pad (x, y up, z), metres. Painted for a texel of about 1.1 mm: nothing here is finer than 3 mm.
use super::grappler::{enamel, strand};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        // deck: dusty enamel, chipped at the rim, lettered on the side one walks up to
        0x2F6463 => ground(enamel(0x2F6463, 0x1D4140, 0.125, 0.150).mottle(0.16, 0.30, 8), 0.55).with(|s, o| { if s.gn.y < 0.8 { return } for (t, x, z, k) in [("LIFT", 0.085f32, 0.640f32, 1.0f32), ("LOT 07", 0.085, -0.640, -1.0)] { let h = 0.050; let u = vec2((s.p.x * k - x) / h, (z - s.p.z) * k / h); if u.y < -0.3 || u.y > 1.3 || u.x < -0.5 { continue } let n = fb(s.p * 34.0, 4, 77); let c = cov(stencil(t, u, 0.090) * h, s.px * 0.7) * lerp(0.35, 0.92, smoothstep(0.22, 0.45, n)); o.col = o.col.lerp(hex(0xCFC3A6), c); o.rough = lerp(o.rough, 0.6, c) } }).coat(0.30).landing(1.0).dirt(0x221C14, 0.8),
        // target field, and the dark bands of bottles and pole
        0x26345A => ground(enamel(0x26345A, 0x161E36, 0.060, 0.120), 0.60).coat(0.46).landing(1.0).dirt(0x14161C, 0.7),
        // bottles, target ring and disc, ticks
        0xE9DDC3 => ground(enamel(0xDED2B8, 0x9C8A6B, 0.045, 0.130), 0.35).with(|s, o| { if s.p.x.abs() < 0.63 { return } let f = s.p.z; let n = fb(s.p * 22.0, 3, 15); let len = if s.p.x > 0.0 { (0.66, 0.96) } else { (0.64, 1.12) }; let d = [len.0 - 0.16, len.0 - len.1 + 0.18].iter().map(|c| ((f - c).abs() - 0.018).max(0.0)).fold(f32::MAX, f32::min); let t = (-(d / 0.010).powi(2)).exp() * saturate(n * 1.7 - 0.25) * 0.65; o.col = o.col.lerp(hex(0x5B5040), t); o.rough += 0.15 * t }).coat(0.50).landing(1.0).dirt(0x3A2E20, 0.8),
        // coral: disc in the middle of the target, worn through where every jump starts
        0xEE6345 => ground(enamel(0xD9583C, 0x96381F, 0.050, 0.120), 0.35).rub(vec![(vec3(0.012, 0.195, -0.008), 0.042)], 0x6C6A62, 0.58, 0.4, 0.42).coat(0.50).landing(0.8).dirt(0x2E1710, 0.8),
        // base plate, cradles, fittings
        0x42464B => ground(Look::new(0x42464B, 0.56, 0.55).mottle(0.20, 0.14, 6).mottle(0.12, 0.03, 5).light(0.60).sheen(0.35), 0.70).coat(0.36).with(|s, o| { let n = fb(s.p * 16.0, 4, 51); let t = saturate((1.0 - s.ao) * 1.4 - 0.15) * smoothstep(0.50, 0.75, n) * 0.55; o.col = o.col.lerp(hex(0x6A4226), t); o.metal *= 1.0 - t; o.rough = lerp(o.rough, 0.9, t) }).dirt(0x241C13, 0.8),
        0xDCCFB2 => canvas(),
        0xE8D3A4 => Look::new(0xB9A67C, 0.88, 0.0).mottle(0.26, 0.04, 4).light(0.75).with(|s, o| strand(s, o, s.p.x, (s.n.y * 0.8 + s.n.z * 0.5).clamp(-1.0, 1.0), 0.022)).dirt(0x2A2116, 0.7),
        _ if p.mat == Mat::Rubber => Look::new(0x26282A, 0.85, 0.0).mottle(0.20, 0.08, 4).light(0.6).dirt(0x6A5A46, 0.5),
        _ => other(p),
    }
}
trait Pad: Sized { fn coat(self, th: f32) -> Self; fn landing(self, k: f32) -> Self; }
impl Pad for Look<'static> {
    /// Enamel chipped off edges in flakes of 5 to 20 mm. Not on the thin ranging pole: there everything is edge, and its bands have to be read from afar.
    fn coat(self, th: f32) -> Self { self.with(move |s, o| { if s.edge < 0.05 || vec2(s.p.x - 0.500, s.p.z + 0.620).length() < 0.030 { return } let n = fb(s.p * 42.0, 5, 21); let big = fb(s.p * 6.0, 2, 30); bare(o, s.edge * (0.30 + 1.1 * big) + (n - 0.5) * 0.50, th, 0x4C5053, 0.52, 0.7, n) }) }
    /// Where people land and push off: boot soles dragged over the target in every direction. The same marks cross every colour. Dark rubber on pale
    /// paint, dust and dulled enamel on dark paint; in the thick of it the paint is thin.
    fn landing(self, k: f32) -> Self { let mut r = Rng::new(97); let marks: Vec<(Vec2, Vec2, f32, f32, f32)> = (0..46).map(|_| { let a = r.range(0.0, std::f32::consts::TAU); let d = 0.50 * r.range(0.0, 1.0f32).powf(0.75); let t = a + r.range(-0.9, 0.9); (vec2(a.cos(), a.sin()) * d, vec2(t.cos(), t.sin()), r.range(0.045, 0.120), r.range(0.014, 0.034), r.range(0.35, 1.0)) }).collect();
        self.with(move |s, o| { if s.gn.y < 0.8 || s.p.y < 0.155 || s.p.x.abs() > 0.6 { return } let q = vec2(s.p.x, s.p.z); let mut m = 0.0f32; for (i, (c, d, l, w, a)) in marks.iter().enumerate() { let e = q - *c; let u = e.dot(*d) / l; let bend = 0.25 * w * u * u; let v = (e.perp_dot(*d) + bend) / w; if u.abs() >= 1.0 || v.abs() >= 1.0 { continue } let body = smoothstep(1.0, 0.35, u.abs()) * smoothstep(1.0, 0.55, v.abs()); let lines = fb(vec3(v * w * 210.0, u * l * 16.0, i as f32 * 3.1), 3, 91); m = m.max(a * body * smoothstep(0.36, 0.66, lines + 0.12 * body)) }
            let pale = smoothstep(0.30, 0.60, o.col.dot(vec3(0.3, 0.59, 0.11))); let t = m * k; o.col = o.col.lerp(hex(0x8C8674), 0.42 * t * (1.0 - pale)).lerp(hex(0x3E3A35), 0.60 * t * pale); o.rough = lerp(o.rough, 0.74, 0.7 * t); o.h -= 0.00010 * t;
            let mid = (-(q.length() / 0.30).powi(2)).exp(); let n = fb(s.p * 11.0, 4, 93); let g = mid * smoothstep(0.42, 0.78, n) * k; o.col = o.col.lerp(hex(0x7A705C), 0.26 * g); o.rough += 0.12 * g }) }
}
/// Dust and sand: a film on what faces up, thicker in the lee of edges and near the ground.
fn ground(l: Look<'static>, k: f32) -> Look<'static> { l.with(move |s, o| { let n = fb(s.p * 7.0, 4, 57); let f = fb(s.p * 60.0, 2, 58); let up = smoothstep(0.35, 0.95, s.n.y); let deep = saturate((1.0 - s.ao) * 1.7 - 0.20); let low = 1.0 - smoothstep(0.0, 0.050, s.p.y); let t = saturate((0.22 * up + 0.80 * deep + 0.40 * low) * (0.10 + 1.25 * smoothstep(0.30, 0.80, n)) * (0.8 + 0.4 * f)) * k; o.col = o.col.lerp(hex(0x9C8A68), t); o.rough = lerp(o.rough, 0.93, t); o.metal *= 1.0 - t }) }
/// Folds of the air cushion: proofed canvas, sewn along the middle of each fold, puckered at the seam, dirty towards the ground.
fn canvas() -> Look<'static> {
    let seam = |p: Vec3| { let i = ((p.y - 0.046) / 0.036).round().clamp(0.0, 2.0); let along = if p.x.abs() / 0.575 > p.z.abs() / 0.725 { p.z } else { p.x }; Some((p.y - 0.046 - 0.036 * i, along)) };
    Look::new(0xC6B893, 0.86, 0.0).mottle(0.24, 0.09, 4).weave(Weave::Plain, 0.0060, 0.7).light(0.8).with(move |s, o| { let Some((d, u)) = seam(s.p) else { return }; let n = fb(vec3(u * 4.0, 0.3, s.p.y * 6.0), 2, 5); let w = (u * 175.0 + 5.0 * n).sin(); let k = (-(d / 0.011).powi(2)).exp(); o.h += 0.0010 * w * k; o.col = tint(o.col, 0.20 * w * k) }).thread(seam, Stitch { w: 0.0016, pitch: 0.013, off: 0.0040, rows: 1, gap: 0.0, depth: 0.0012, one_side: false, ..Stitch::felled(0xE9DDC3) })
        .dust(0x8E7A58, 0.02, 0.12, 0.55).dirt(0x3B2E1E, 1.0)
}
