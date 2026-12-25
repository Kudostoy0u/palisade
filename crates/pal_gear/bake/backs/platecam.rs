//! PLATE CAMERA: red-brown varnish rubbed off at the corners, slate bellows with worn folds, lens brass kept matt so that it never gives its bearer away.
use super::*;
use pal_gear::backs::platecam as m;
pub fn recipe() -> Recipe { Recipe { back: &m::BACK, look, density, grain } }
fn density(p: &PaintPart) -> f32 { if is(p, m::GLASS) || is(p, m::BRASS) || is(p, m::CASE) { 1.2 } else if is(p, m::PAD) || is(p, m::STRAP) { 0.8 } else { 1.0 } }
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::POLE) { Vec3::X } else { Vec3::Y } }
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::WOOD) => Look::new(0x97542F, 0.36, 0.0).timber(0x4E2614, 0.75, 31).mottle(0.22, 0.07, 5).light(0.85).chips(0xC99B66, 0.75, 0.0, 0.26, 6).dirt(0x24130C, 0.9),
        _ if is(p, m::INK) => Look::new(0x2A3862, 0.42, 0.0).mottle(0.2, 0.04, 4).light(0.85).chips(0xB98A5A, 0.75, 0.0, 0.34, 5).dirt(0x141A30, 0.8),
        // folds are the edges of the mesh: worn pale outside, black inside
        _ if is(p, m::BELLOWS) => Look::new(0x53606E, 0.66, 0.0).mottle(0.28, 0.03, 7).hide(0.0050, 0.5).light(0.95).chips(0xA9A494, 0.72, 0.0, 0.40, 4).dirt(0x14181E, 1.0),
        _ if is(p, m::BRASS) => brass().with(|s, o| { o.rough = o.rough.max(0.52); let e = saturate(s.edge * 1.2); o.col = o.col.lerp(hex(0xD8B670), 0.4 * e); let q = vec2(s.p.x, s.p.y - m::LENS); let (r, a) = (q.length(), q.x.atan2(q.y));
            // engraved scale round the lens barrel, filled with black
            if s.p.z > 0.149 && s.p.z < 0.160 && r > 0.034 && r < 0.040 { let k = (a / 0.1745).fract().abs() - 0.5; over(o, 0.8 * cov(k.abs() * 0.1745 * 0.036 - 0.0006, s.px * 0.6), 0x241A12, 0.8, 0.0) } }),
        // coated glass: dark, a violet and an amber zone, dull enough to throw no flash
        _ if is(p, m::GLASS) => Look::new(0x1B2330, 0.30, 0.0).with(|s, o| { let r = vec2(s.p.x, s.p.y - m::LENS); let d = r.length() / 0.025; o.col = o.col.lerp(hex(0x4A3F72), 0.55 * smoothstep(0.75, 0.25, (r - vec2(-0.007, 0.008)).length() / 0.016)); o.col = o.col.lerp(hex(0x8A6A3C), 0.5 * smoothstep(0.35, 0.05, (r - vec2(0.008, -0.009)).length() / 0.014)); o.col *= 1.0 - 0.5 * smoothstep(0.8, 1.0, d) }),
        // focusing cloth: black velvet that turned ink, sand binding along the hem
        _ if is(p, m::CLOTH) => Look::new(0x313A50, 0.94, 0.0).weave(Weave::Twill, 0.0050, 0.6).mottle(0.35, 0.06, 4).light(1.0).nap(0.5, 6).fade(0.6).dirt(0x10131C, 0.8),
        // sand canvas and leather of the plate case, with its number
        _ if is(p, m::CASE) => Look::new(0xC79C62, 0.68, 0.0).mottle(0.30, 0.04, 7).hide(0.0060, 0.5).light(0.85).with(|s, o| { let q = s.p - m::CASE_AT; let e = 0.031 - q.x.abs(); if s.gn.z > 0.5 { let st = cov((e - 0.0045).abs() - 0.0007, s.px * 0.6) * smoothstep(0.32, 0.22, ((s.p.y / 0.0055).fract() - 0.5).abs()); o.col = o.col.lerp(hex(0xF0E2C2), 0.8 * st); let h = 0.026; stencil_on(o, 0.85 * cov(stencil("7", vec2(q.x + 0.25 * h, q.y + 0.056) / h, 0.11) * h, s.px * 0.7), 0x2A3966, s.p) } }).chips(0xE4C797, 0.70, 0.0, 0.34, 4).dirt(0x4A3018, 0.85),
        // ranging pole: a hand of ink, a hand of white
        _ if is(p, m::POLE) => Look::new(0xEBE1CB, 0.44, 0.0).mottle(0.12, 0.06, 3).with(|s, o| { let k = cov((((s.p.x + 1.0) / 0.150).fract() - 0.5).abs() * 0.150 - 0.0375, s.px * 0.8); over(o, k, 0x31457E, 0.44, 0.0) }).light(0.8).chips(0xB28E60, 0.78, 0.0, 0.36, 7).dirt(0x2A211C, 0.8),
        _ if is(p, m::CORD) => rope(0xE0D0A8, 0x5F4C30), _ if is(p, m::CAP) => leather(0x46332A), _ if is(p, m::PAD) => webbing(0x4F5D68), _ if p.mat == Mat::Leather => leather(0x6B452F),
        _ => rusty(Look::new(0x747E88, 0.42, 0.8).mottle(0.3, 0.03, 5).brushed(0.5, 4).light(0.7).dirt(0x1C1815, 0.8), 0.25, 13),
    }
}
