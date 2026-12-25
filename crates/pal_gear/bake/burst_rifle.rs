//! Surfaces of the bullpup burst rifle with the long carrying handle (x right, y up, forward), metres.
use super::finish::{dusty, of, scraped, soot};
use super::*;
/// Housing, handle and grip share one polymer: the grip a step darker and duller, the handle a step paler, so the gun does not close up to one black shape; the housing gets a lift (L* 13 measured in the sun, goal 21; the handle has 24).
fn stepped(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (f, y) = (-s.p.z, s.p.y); let grip = smoothstep(0.050, 0.044, y) * smoothstep(-0.048, -0.042, f) * smoothstep(0.044, 0.038, f); let handle = smoothstep(0.098, 0.106, y) * smoothstep(-0.074, -0.068, f);
    o.col = tint(o.col, 0.12 * handle - 0.24 * grip) * vec3(0.84, 0.87, 0.91) * (1.0 + 0.42 * (1.0 - grip) * (1.0 - handle)); o.rough = lerp(o.rough, 0.80, 0.7 * grip) }) }
/// Steel before any wear: magazine a step lighter than the folded legs, so the parts keep apart in the shade. Both carry little metal, or they go black in the engine.
fn coat(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (f, y) = (-s.p.z, s.p.y); let mag = y < 0.045 && f < -0.095; let legs = s.p.x.abs() > 0.0135 && y > 0.080 && f > -0.030; if mag { o.col = o.col.lerp(hex(0x565A5E), 0.75) } else if legs { o.col = o.col.lerp(hex(0x313438), 0.85) } if mag || legs { o.metal = 0.18 } }) }
/// Polymer rubbed dull and a little paler where it is set down, without an edge to the spot.
fn dulled(l: Look<'static>, spots: Vec<(Vec3, f32)>) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &spots { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } let t = g * smoothstep(0.15, 0.75, fb(s.p * 120.0, 4, 23)); o.col = tint(o.col, 0.26 * t); o.rough = lerp(o.rough, 0.86, t) }) }
/// Magazine edges where the well rubs them: a thin dull line that fades in and out, without torn borders.
fn rubbed(l: Look<'static>, v: Vec<(Vec3, Vec3)>) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (a, b) in &v { let e = *b - *a; let t = ((s.p - *a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); g = g.max((-(s.p.distance(*a + e * t) / 0.0013).powi(2)).exp()) } if g < 0.05 { return }
    let t = 0.85 * smoothstep(0.22, 0.70, g) * smoothstep(0.24, 0.56, fb(s.p * 38.0, 3, 29)); o.col = o.col.lerp(hex(0x7E8285), t); o.rough = lerp(o.rough, 0.56, t); o.metal = lerp(o.metal, 0.75, t) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.05, 0.16) else { return other(p) };
    match p.col {
        // polymer: polished by cheek, palm and the hand that carries it, rubbed dull where it is set down; dust in the seams and in the trough of the bipod
        0x303235 => dusty(dulled(stepped(l.hands(vec![(at(0.0, -0.020, 0.0), 0.040), (at(0.0, 0.106, -0.150), 0.036), (at(0.0, 0.106, -0.105), 0.034), (at(0.0, 0.158, 0.080), 0.060), (at(0.0, 0.156, 0.160), 0.050), (at(0.0, 0.042, 0.190), 0.050)], 0.45)),
            vec![(at(0.0170, 0.119, -0.318), 0.016), (at(-0.0170, 0.119, -0.318), 0.016), (at(0.0, -0.008, -0.310), 0.018), (at(0.0128, 0.158, -0.046), 0.012), (at(-0.0128, 0.158, -0.046), 0.012), (at(0.0128, 0.152, 0.280), 0.013), (at(-0.0128, 0.152, 0.280), 0.013), (at(0.0, 0.040, 0.268), 0.014), (at(0.0, -0.066, -0.010), 0.013)]),
            0x45423C, vec![(vec3(-0.03, 0.066, -0.060), vec3(0.03, 0.100, 0.282)), (vec3(-0.03, 0.020, -0.215), vec3(0.03, 0.108, -0.062)), (vec3(-0.03, -0.010, -0.325), vec3(0.03, 0.122, -0.290))], 0.24),
        // steel: the well scrapes the magazine, the slide of the cocking hook its slot, the legs rub at the fork only; the fingers polish hook and trigger
        0x42464B => soot(scraped(rubbed(coat(l).hands(vec![(at(0.0, 0.128, 0.112), 0.016), (at(0.0, 0.026, 0.052), 0.010), (at(0.0, 0.030, 0.076), 0.010)], 1.0),
            [1.0f32, -1.0].iter().flat_map(|k| [(at(k * 0.0104, 0.040, -0.1642), at(k * 0.0104, -0.075, -0.1642)), (at(k * 0.0104, 0.040, -0.1058), at(k * 0.0104, -0.064, -0.1058)), (at(k * 0.0120, -0.0908, -0.166), at(k * 0.0120, -0.0780, -0.104))]).collect()),
            vec![(at(0.0036, 0.1000, 0.105), at(0.0036, 0.1000, 0.150), 0.0022), (at(0.0262, 0.0900, 0.215), at(0.0262, 0.0960, 0.245), 0.0026), (at(-0.0262, 0.0900, 0.215), at(-0.0262, 0.0960, 0.245), 0.0026), (at(0.0, 0.0790, 0.4215), at(0.0106, 0.0684, 0.4215), 0.0022)], 0.5), 0.340, 0.424, 0.60),
        // rubber: the slots of the flash hider and of the claw are only dark
        0x282A2C => l.with(|s, o| if -s.p.z > 0.380 || (s.p.x > 0.0145 && s.p.y > 0.070) { o.col = hex(0x0C0D0E); o.rough = 0.90; o.metal = 1.0; o.ao *= 0.5 }),
        // the number on the flank is filled with pale paint
        0x7C7F82 => l.with(|s, o| if s.p.x > 0.0165 { o.col = hex(0x8B8D8C); o.rough = 0.70; o.metal = 0.0 }),
        _ => l,
    }
}
