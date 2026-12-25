//! Paint layers that all gliders share. A change here means baking every glider again (pal_bake key.rs); `mod.rs` only lists the recipes and does not count.
use super::*;
/// Another material laid over by `k`.
pub fn over(o: &mut Px, k: f32, col: u32, rough: f32, metal: f32) { let k = saturate(k); o.col = o.col.lerp(hex(col), k); o.rough = lerp(o.rough, rough, k); o.metal = lerp(o.metal, metal, k) }
/// Rust in spots that start in creases and at edges.
#[allow(dead_code)]
pub fn rusty(l: Look<'static>, k: f32, seed: u32) -> Look<'static> { l.with(move |s, o| { let n = fbm3(s.p * 34.0, 4, seed); let t = k * smoothstep(0.56, 0.70, n + 0.35 * (1.0 - s.ao) + 0.20 * s.edge.max(0.0)); let f = fbm3(s.p * 160.0, 3, seed + 1); over(o, t, if f > 0.52 { 0x7A472B } else { 0x57331F }, 0.90, 0.0); o.h += 0.00015 * t * f }) }
/// Skin and hand dirt round the given places (centre, radius).
pub fn handled(l: Look<'static>, v: Vec<(Vec3, f32)>, col: u32, k: f32) -> Look<'static> { l.with(move |s, o| { let g = v.iter().map(|(c, r)| (-(s.p.distance(*c) / r).powi(2)).exp()).fold(0.0, f32::max); let n = fbm3(s.p * 48.0, 3, 31); let t = saturate(g * (0.45 + 1.1 * n) * k); o.col = o.col.lerp(hex(col), t); o.rough -= 0.12 * t }) }
/// Rope: three strands laid to the right, dirt between them.
pub fn rope(col: u32, dirt: u32) -> Look<'static> { Look::new(col, 0.92, 0.0).weave(Weave::Twill, 0.0060, 1.0).mottle(0.30, 0.05, 4).light(0.8).dirt(dirt, 0.9) }
/// Webbing strap.
pub fn webbing(col: u32) -> Look<'static> { Look::new(col, 0.90, 0.0).weave(Weave::Webbing, 0.010, 0.9).mottle(0.2, 0.05, 3).light(0.8).fade(0.5).dirt(0x1B2130, 0.7) }
/// Grip leather, darker and smoother where hands close on it.
pub fn leather(col: u32) -> Look<'static> { Look::new(col, 0.60, 0.0).mottle(0.35, 0.03, 7).hide(0.0070, 0.6).light(0.85).chips(0xA4775A, 0.62, 0.0, 0.36, 4).dirt(0x20140D, 0.85) }
pub fn brass() -> Look<'static> { Look::new(0xB98A38, 0.36, 0.95).mottle(0.35, 0.03, 8).light(0.8).with(|s, o| { let n = fbm3(s.p * 40.0, 4, 12); over(o, 0.55 * smoothstep(0.55, 0.75, n + 0.3 * (1.0 - s.ao)), 0x5F6B4E, 0.75, 0.2) }).dirt(0x2C1F10, 0.8) }
/// Cloth that has flown for years: weave, drift, light through single cloth from below, darker where it is doubled. `seam` gives the distance to the
/// nearest seam and metres along it; `double` 0..1 where two layers lie. Two rows of stitches run beside every seam, puckered between.
pub fn sailcloth(col: u32, thread: u32, glow: f32, seam: impl Fn(Vec3) -> (f32, f32) + Sync + Send + 'static, double: impl Fn(Vec3) -> f32 + Sync + Send + 'static) -> Look<'static> {
    Look::new(col, 0.80, 0.0).mottle(0.16, 0.25, 3).mottle(0.10, 0.04, 6).weave(Weave::Plain, 0.0065, 0.6).with(move |s, o| {
        let (d, along) = seam(s.p); let under = smoothstep(0.15, -0.25, s.gn.y); let two = double(s.p).max(1.0 - smoothstep(0.020, 0.024, d)); let base = o.col;
        o.col = base.lerp((base * vec3(1.45, 1.32, 1.08) + 0.05).min(Vec3::splat(0.93)), under * glow * smoothstep(0.0, 0.20, d)) * (1.0 - 0.10 * two - 0.14 * two * under);
        let row = |off: f32| cov((d - off).abs() - 0.0022, s.px * 0.6) * smoothstep(0.62, 0.40, ((along / 0.020).fract() - 0.5).abs() * 1.24); let st = row(0.007).max(row(0.016)); o.col = o.col.lerp(hex(thread), 0.85 * st); o.h += 0.0008 * st + 0.0009 * two;
        let lip = (-((d - 0.022) / 0.003).powi(2)).exp(); o.col = tint(o.col, -0.45 * lip); o.ao *= 1.0 - 0.3 * lip;
        // thread draws the cloth together: short puckers across the seam, dying off within a hand
        let p = (along * 95.0 + 3.0 * fbm3(s.p * 9.0, 2, 5)).sin(); let k = smoothstep(0.014, 0.028, d) * (-(d / 0.055)).exp(); o.h += 0.0022 * p * k; o.col = tint(o.col, 0.16 * p * k);
        // salt and handling: paler on top, tide marks in the hollows
        let n = fbm3(s.p * 6.0, 4, 9); o.col = tint(o.col, 0.10 * (1.0 - under) * (n - 0.45)); let ring = (-((n - 0.60) / 0.040).powi(2)).exp(); o.col = o.col.lerp(hex(0xD9D2C2), 0.07 * ring * (1.0 - under)); o.rough += 0.06 * (n - 0.5) })
}
/// Eroded edge of stencil paint.
pub fn stencil_on(o: &mut Px, k: f32, col: u32, p: Vec3) { let n = fbm3(p * 42.0, 4, 77); over(o, k * lerp(0.55, 1.0, smoothstep(0.30, 0.46, n)), col, o.rough, 0.0) }
