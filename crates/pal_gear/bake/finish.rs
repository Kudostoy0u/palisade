//! The nine service finishes of the real gun types (docs/ART_BIBLE.md 7, "Finish values"). Hex, roughness and metalness come from that table and are
//! settled by the L* measured in the engine, so they are changed here, once, for every gun. Wear is a layer on top, only where a hand, the bolt, the
//! magazine or a holster touches (at most about 3 % of the surface); no gun gets a pale line along all its edges.
use super::*;

/// Bare metal under every coat, dull: a bright one turns small spots into white stars.
pub fn worn(l: Look<'static>, spots: Vec<(Vec3, f32)>, k: f32) -> Look<'static> { l.rub(spots, 0x7E8285, 0.42, 1.0, k) }
/// A rim scraped by what slides along it: thin broken strokes on the lines (from, to, reach), never a row of dots.
pub fn scraped(l: Look<'static>, v: Vec<(Vec3, Vec3, f32)>, k: f32) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (a, b, r) in &v { let e = *b - *a; let t = ((s.p - *a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); g = g.max((-(s.p.distance(*a + e * t) / r).powi(2)).exp()) } if g < 0.08 { return } let n = fb(s.p * 130.0, 4, 29); let big = fb(s.p * 30.0, 2, 30); bare(o, g * (0.34 + 0.42 * saturate(s.edge * 2.2)) + (n - 0.5) * 0.60 + (big - 0.5) * 1.10, 1.0 - 0.55 * k, 0x6A6E71, 0.56, 0.7, n) }) }
/// A few long shallow strokes, all roughly along the gun: one cell in seven holds one, 25 to 55 mm long and half a millimetre wide.
fn strokes(l: Look<'static>, col: u32, k: f32, seed: u32) -> Look<'static> { l.with(move |s, o| { let f = -s.p.z; let (v, side) = if s.gn.y.abs() > 0.8 { (s.p.x, 2) } else { (s.p.y, (s.gn.x > 0.0) as u32) }; if s.gn.z.abs() > 0.8 { return }
    let c = vec2(f / 0.075, v / 0.016); let id = c.floor(); let r = |n: u32| hash2(id.x as i32, id.y as i32, seed + side * 31 + n); if r(0) > 0.15 { return } let q = c - id - 0.5; let half = 0.17 + 0.20 * r(1); let u = q.x / half; if u.abs() >= 1.0 { return }
    let d = (q.y - (r(2) - 0.5) * 0.4 - q.x * (r(3) - 0.35) * 0.5) * 0.016; let w = 0.00022f32.max(s.px * 0.6); let t = k * (-(d / w).powi(2)).exp() * (1.0 - u * u) * smoothstep(0.30, 0.60, fb(s.p * 160.0, 2, seed + 7)); o.col = o.col.lerp(hex(col), t); o.rough = lerp(o.rough, 0.7, t); o.h -= 0.00006 * t }) }
/// Use: corners a shade paler where they are handled, broken up; a grey-brown film in broad clouds that hands leave; a few dull scuffs.
fn used(l: Look<'static>, pale: f32, film: u32, scuff: u32, seed: u32) -> Look<'static> { strokes(l, scuff, 0.42, seed).with(move |s, o| { let e = smoothstep(0.16, 0.55, s.edge) * smoothstep(0.35, 0.75, fb(s.p * 34.0, 3, seed + 1)); o.col = tint(o.col, pale * e); o.rough -= 0.06 * e; let c = smoothstep(0.45, 0.85, fb(s.p * 13.0, 4, seed + 2)); o.col = o.col.lerp(hex(film), 0.13 * c * (1.0 - e)); o.rough += 0.05 * c }) }
/// Polymer rubbed dull and pale where it is set down.
pub fn blunt(l: Look<'static>, spots: Vec<(Vec3, f32)>, col: u32) -> Look<'static> { l.rub(spots, col, 0.82, 0.0, 0.50) }
/// 1 Dark steel, phosphated: dull, very fine grain, a cool light from the sky.
pub fn parkerised(y0: f32, y1: f32) -> Look<'static> { Look::new(0x42464B, 0.55, 0.60).mottle(0.20, 0.030, 6).grain(0.0007, 0.6, 5).fall(0x32353A, y0, y1, 0.45).light(0.55).sheen(0.40).dirt(0x17150F, 0.55) }
/// 1 Dark steel, blued: smoother and deeper.
pub fn blued(y0: f32, y1: f32) -> Look<'static> { Look::new(0x42464B, 0.36, 0.60).mottle(0.16, 0.040, 5).brushed(0.35, 9).fall(0x31353B, y0, y1, 0.45).light(0.55).sheen(0.55).dirt(0x17150F, 0.5) }
/// 2 Grey steel: large housings only.
pub fn grey_steel(y0: f32, y1: f32) -> Look<'static> { Look::new(0x54585C, 0.50, 0.60).mottle(0.20, 0.035, 7).grain(0.0008, 0.5, 5).fall(0x3F4347, y0, y1, 0.45).light(0.55).sheen(0.45).dirt(0x1A1712, 0.6) }
/// 3 Bare steel: only what slides. Scratched along its way, oil in the corners.
pub fn bare_steel() -> Look<'static> { Look::new(0x7C7F82, 0.38, 1.0).mottle(0.18, 0.020, 8).brushed(0.8, 4).light(0.55).sheen(0.60).dirt(0x1A150E, 0.8) }
/// 4 Black polymer, 5 tan polymer, 6 olive: moulded, even, without any mirror light.
pub fn moulded(col: u32, rough: f32, low: u32, y0: f32, y1: f32) -> Look<'static> { let dark = hex(col).element_sum() < 0.9; used(Look::new(col, rough, 0.0).mottle(0.12, 0.050, 3).grain(0.0008, 0.9, 2).fall(low, y0, y1, 0.45).light(0.60), if dark { 0.16 } else { 0.24 }, if dark { 0x3C3D3E } else { 0x5E4F39 }, if dark { 0x4E5154 } else { 0xC0AA84 }, 43).dirt(if dark { 0x191A1B } else { 0x2A241C }, 0.55) }
pub fn black_polymer(y0: f32, y1: f32) -> Look<'static> { moulded(0x303235, 0.68, 0x222426, y0, y1) }
/// 5 Tan receiver metal: hard anodised, thin and even, slightly glossier than the polymer beside it.
pub fn anodised(col: u32, low: u32, y0: f32, y1: f32) -> Look<'static> { used(Look::new(col, 0.50, 0.30).mottle(0.12, 0.060, 5).grain(0.0005, 0.4, 4).fall(low, y0, y1, 0.42).light(0.60).sheen(0.18), 0.26, 0x5E4F39, 0xC4B08C, 53).dirt(0x2F271D, 0.75) }
/// 7 Walnut, oiled.
pub fn oiled_walnut(y0: f32, y1: f32) -> Look<'static> { walnut(y0, y1, 0.85) }
/// The same with a chosen strength of the grain: a round sleeve shows it as stripes sooner than a flat stock.
pub fn walnut(y0: f32, y1: f32, grain: f32) -> Look<'static> { Look::new(0x70452B, 0.45, 0.0).timber(0x3A2014, grain, 6).fall(0x4A2B1A, y0, y1, 0.45).light(0.65).dirt(0x1E120B, 0.8) }
/// 8 Rubber.
pub fn pad() -> Look<'static> { Look::new(0x282A2C, 0.85, 0.0).mottle(0.22, 0.030, 4).grain(0.0011, 1.0, 7).light(0.6).dirt(0x6A5A46, 0.35) }
/// 10 Hull of a shotgun shell.
pub fn hull() -> Look<'static> { Look::new(0x9A2A24, 0.50, 0.0).mottle(0.12, 0.012, 4).light(0.6).dirt(0x2A120E, 0.5) }
/// 9 Brass, cartridges only.
pub fn cartridge(col: u32) -> Look<'static> { Look::new(col, 0.35, 1.0).mottle(0.22, 0.010, 8).light(0.5).sheen(0.7).dirt(0x2C1F10, 0.7) }

/// Dust lying on what faces up inside the given boxes (min, max in x, height, forward), and in their corners.
pub fn dusty(l: Look<'static>, col: u32, boxes: Vec<(Vec3, Vec3)>, k: f32) -> Look<'static> { l.with(move |s, o| { let q = vec3(s.p.x, s.p.y, -s.p.z); if !boxes.iter().any(|(a, b)| q.cmpge(*a).all() && q.cmple(*b).all()) { return } let n = fb(s.p * 48.0, 4, 57); let up = smoothstep(0.35, 0.95, s.n.y); let deep = saturate((1.0 - s.ao) * 1.7 - 0.25); let t = saturate((0.45 * up + 0.85 * deep) * (0.35 + 1.1 * n)) * k; o.col = o.col.lerp(hex(col), t); o.rough = lerp(o.rough, 0.92, t); o.metal *= 1.0 - t }) }
/// Powder residue from `f0`, complete at `f1`, breaking up in clouds.
pub fn soot(l: Look<'static>, f0: f32, f1: f32, k: f32) -> Look<'static> { l.with(move |s, o| { let t = k * smoothstep(f0, f1, -s.p.z + 0.35 * (f1 - f0) * (fb(s.p * 45.0, 3, 6) - 0.5)); o.col = o.col.lerp(hex(0x17181A), t); o.metal *= 1.0 - 0.7 * t; o.rough = lerp(o.rough, 0.82, t) }) }
/// Round paint dots on one flank: (forward, height, radius, colour).
pub fn dots(l: Look<'static>, side: f32, v: Vec<(f32, f32, f32, u32)>) -> Look<'static> { l.with(move |s, o| { if s.gn.x * side < 0.6 { return } for (f, y, r, c) in &v { let k = cov(fy(s.p).distance(vec2(*f, *y)) - r, s.px * 0.7); o.col = o.col.lerp(hex(*c), 0.9 * k); o.h -= 0.00015 * k } }) }
/// The plain finish that belongs to a paint of the table, falling from height `y1` to `y0`; None for a colour that is not in it.
pub fn of(p: &PaintPart, y0: f32, y1: f32) -> Option<Look<'static>> { Some(match p.col { 0x42464B => parkerised(y0, y1), 0x54585C => grey_steel(y0, y1), 0x7C7F82 => bare_steel(), 0x303235 => black_polymer(y0, y1), 0xA8906A if p.mat == Mat::GunPolymer => moulded(p.col, 0.72, 0x8A7552, y0, y1), 0xA8906A => anodised(p.col, 0x8E7856, y0, y1), 0x5A5F3C => moulded(p.col, 0.60, 0x43472C, y0, y1), 0x70452B => oiled_walnut(y0, y1), 0x282A2C => pad(), 0xB08A4A => cartridge(p.col), 0x9A2A24 => hull(), _ => return None }) }
