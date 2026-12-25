//! BIRD BOX: silvered boards with rain runs under every nail, one new board in coral, slates with lichen, and a small brown bird.
use super::*;
use pal_gear::backs::birdbox as m;
pub fn recipe() -> Recipe { Recipe { back: &m::BACK, look, density, grain } }
fn density(p: &PaintPart) -> f32 { if is(p, m::DOWN) || is(p, m::THROAT) || is(p, m::EYE) || is(p, m::BEAK) { 2.0 } else if is(p, m::PLATE) { 2.2 } else if is(p, m::DARK) { 0.4 } else if p.mat == Mat::Leather || is(p, m::PAD) { 0.8 } else { 1.0 } }
/// Boards lie across the front and run back along the sides; the batten stands.
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::BOARD) || is(p, m::MEND) { Vec3::X } else if is(p, m::CHEEK) { Vec3::Z } else { Vec3::Y } }
/// Rust that the rain drew down from the nails.
fn runs(l: Look<'static>) -> Look<'static> { l.with(|s, o| { if s.p.z < 0.12 { return } for (x, y) in m::NAILS { let d = y - s.p.y; if !(0.0..0.060).contains(&d) { continue } let w = 0.0022 + 0.02 * d; let e = (s.p.x - m::X - x + 0.002 * (d * 160.0).sin()).abs(); over(o, 0.50 * smoothstep(w, w * 0.3, e) * smoothstep(0.060, 0.010, d), 0x5E3A24, 0.9, 0.0) } }) }
/// Lichen: round pale spots with a darker rim, in groups.
fn lichen(l: Look<'static>, k: f32) -> Look<'static> { l.with(move |s, o| { let g = fbm3(s.p * 14.0, 3, 45); let n = fbm3(s.p * 110.0, 3, 46); let t = smoothstep(0.52, 0.62, g) * smoothstep(0.50, 0.56, n) * k; over(o, 0.8 * t, if fbm3(s.p * 9.0, 2, 47) > 0.5 { 0xBDB58E } else { 0xB6B7A6 }, 0.95, 0.0); o.h += 0.0004 * t }) }
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::BOARD) || is(p, m::CHEEK) => lichen(runs(Look::new(0x9D8A6E, 0.86, 0.0).timber(0x55442F, 0.85, 14).mottle(0.30, 0.09, 5).light(0.9).with(|s, o| {
            // silver where sun and rain reached it, warm wood left under the eaves
            let n = fbm3(s.p * 22.0, 3, 41); let open = smoothstep(-0.02, -0.12, s.p.y) * (0.5 + n) * s.ao; o.col = o.col.lerp(hex(0xA9A69B), 0.50 * saturate(open));
            // thousand landings: scratched pale below the hole
            let q = s.p - m::HOLE; let r = (-((q.x / 0.022).powi(2) + ((q.y + 0.038) / 0.014).powi(2))).exp(); let f = noise2(vec2(s.p.x * 900.0, s.p.y * 160.0), 42); if s.p.z > 0.12 { over(o, 0.8 * r * smoothstep(0.55, 0.8, f), 0xD6C29C, 0.9, 0.0); o.h -= 0.0004 * r * smoothstep(0.55, 0.8, f) }
        }).chips(0xC4B08C, 0.85, 0.0, 0.10, 6).dirt(0x2A2018, 0.9)), 0.8),
        // painted by hand, two coats, and already bumped once
        _ if is(p, m::MEND) => runs(Look::new(0xDA6A50, 0.52, 0.0).with(|s, o| { let b = noise2(vec2(s.p.x * 14.0, s.p.y * 420.0), 43) - 0.5; o.h += 0.0003 * b; o.rough += 0.12 * b; o.col = tint(o.col, 0.14 * b) }).mottle(0.18, 0.05, 4).light(0.8).chips(0xCDA876, 0.8, 0.0, 0.42, 8).dirt(0x40201A, 0.8)),
        _ if is(p, m::POST) => lichen(Look::new(0x74614B, 0.88, 0.0).timber(0x3A2C1F, 0.9, 15).mottle(0.3, 0.06, 5).light(0.9).chips(0xA9906C, 0.9, 0.0, 0.16, 9).dirt(0x211813, 0.9), 1.0),
        // every slate split from another block: own shade, thin layers, pale broken edges
        _ if is(p, m::SLATE) => lichen(Look::new(0x5A6573, 0.62, 0.0).with(|s, o| { let n = fbm3(s.p * 20.0, 2, 48); o.col = o.col.lerp(hex(if n > 0.5 { 0x71707F } else { 0x46566A }), 0.55 * smoothstep(0.02, 0.10, (n - 0.5).abs())); let l = fbm3(vec3(s.p.x * 30.0, s.p.y * 160.0, s.p.z * 160.0), 3, 49); o.h += 0.0007 * smoothstep(0.50, 0.53, l); o.col = tint(o.col, 0.20 * (l - 0.5)) }).mottle(0.25, 0.03, 7).light(0.9).chips(0x98A2AC, 0.75, 0.0, 0.42, 3).dirt(0x1E2228, 0.8), 0.7),
        _ if is(p, m::LEAD) => Look::new(0x8F969C, 0.58, 0.35).mottle(0.35, 0.04, 6).hammered(0.012, 0.0006, 9).light(0.8).with(|s, o| { let n = fbm3(s.p * vec3(60.0, 14.0, 14.0), 3, 50); over(o, 0.45 * smoothstep(0.55, 0.72, n), 0xC6CACB, 0.8, 0.1) }).dirt(0x2B2E31, 0.8),
        // zinc, scratched bright where feet hold on
        _ if is(p, m::ZINC) => Look::new(0xA3AAAE, 0.42, 0.85).mottle(0.3, 0.02, 6).brushed(0.8, 5).light(0.7).with(|s, o| { let q = s.p - m::HOLE; if q.length() < 0.05 { let f = noise2(vec2(q.y.atan2(q.x) * 60.0, q.length() * 260.0), 51); over(o, 0.7 * smoothstep(0.60, 0.80, f), 0xE3E6E6, 0.26, 0.9) } }).dirt(0x2A2A2A, 0.8),
        _ if is(p, m::PLATE) => Look::new(0xF0E9D8, 0.28, 0.0).mottle(0.08, 0.03, 3).light(0.6).with(|s, o| {
            // house number 5 with a thin frame; the plate hangs a little askew
            let q = Vec2::from_angle(0.07).rotate((s.p - m::NUMBER).truncate()); let f = (q.x.abs() - 0.0142).max(q.y.abs() - 0.0122).abs() - 0.0007; stencil_on(o, 0.95 * cov(f, s.px * 0.7), 0x263A6E, s.p); if s.gn.z < 0.5 { return } let h = 0.0165; stencil_on(o, 0.95 * cov(stencil("5", vec2(q.x + 0.25 * h, q.y + 0.5 * h) / h, 0.10) * h, s.px * 0.7), 0x263A6E, s.p)
        }).chips(0x5A3A26, 0.85, 0.2, 0.36, 6).dirt(0x3A2A20, 0.6),
        _ if is(p, m::HAY) => Look::new(0xD9B966, 0.90, 0.0).mottle(0.5, 0.015, 4).light(0.9).dirt(0x5A4220, 0.8),
        _ if is(p, m::DARK) => Look::new(0x2A211B, 0.95, 0.0),
        // plumage: rows of small soft feathers, dark cap, rusty towards the breast, a pale ring round the eye
        _ if is(p, m::DOWN) => Look::new(0x8E623D, 0.92, 0.0).with(|s, o| {
            let q = s.p - m::HEAD; let cap = smoothstep(0.004, 0.010, q.y); o.col = o.col.lerp(hex(0x5E3F28), 0.65 * cap); o.col = o.col.lerp(hex(0xB9713B), 0.60 * smoothstep(-0.010, -0.022, q.y)); let a = q.x.atan2(q.z + 0.012); let row = q.y * 420.0; let i = row.floor(); let u = (a * 7.0 + 0.5 * (i.rem_euclid(2.0))).fract() - 0.5; let v = row - i; let e = (u.abs() * 1.5).powi(2) + (1.0 - v) * 0.9; let f = smoothstep(0.55, 0.95, e); o.h += 0.00035 * (1.0 - f); o.col = tint(o.col, 0.16 - 0.36 * f);
            for x in [-1.0f32, 1.0] { let d = q.distance(vec3(x * 0.0112, 0.0046, 0.0098)); o.col = o.col.lerp(hex(0xF1E2C2), 0.9 * smoothstep(0.0066, 0.0056, d)); let brow = (q - vec3(x * 0.0085, 0.0092, 0.0085)).length(); o.col = o.col.lerp(hex(0xE9D6B0), 0.6 * smoothstep(0.0050, 0.0030, brow)) }
        }).light(0.8),
        _ if is(p, m::THROAT) => Look::new(0xEFDFC0, 0.92, 0.0).with(|s, o| { let f = fbm3(s.p * vec3(500.0, 160.0, 500.0), 3, 53); o.col = tint(o.col, 0.25 * (f - 0.6)); o.h += 0.0002 * f }).light(0.7),
        _ if is(p, m::BEAK) => Look::new(0x35302E, 0.34, 0.0).mottle(0.2, 0.004, 3), _ if is(p, m::EYE) => Look::new(0x100C0B, 0.10, 0.0),
        _ if is(p, m::PAD) => webbing(0x414A5C), _ if p.mat == Mat::Leather => leather(0x74482F),
        _ => rusty(Look::new(0x5E5F62, 0.50, 0.75).mottle(0.3, 0.02, 5).light(0.7).dirt(0x1C1815, 0.8), 0.9, 13),
    }
}
