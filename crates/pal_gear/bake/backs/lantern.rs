//! STORM LANTERN: turned brass gone brown in the grooves, opal glass smoked at the top, cream enamel chipped where the wires cross, copper wound over a break.
use super::*;
use pal_gear::backs::lantern as m;
pub fn recipe() -> Recipe { Recipe { back: &m::BACK, look, density, grain } }
fn density(p: &PaintPart) -> f32 { if is(p, m::OPAL) { 1.5 } else if is(p, m::FLASK) { 1.4 } else if is(p, m::PLATE) || is(p, m::PAD) || p.mat == Mat::Leather { 0.8 } else { 1.0 } }
fn grain(_: &PaintPart) -> Vec3 { Vec3::Y }
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::PLATE) => Look::new(0x33405F, 0.40, 0.0).mottle(0.22, 0.06, 4).light(0.85).with(|s, o| { let n = fbm3(vec3(s.p.x * 60.0, s.p.y * 6.0, s.p.z * 60.0), 3, 21); o.col = tint(o.col, 0.22 * smoothstep(0.55, 0.75, n)); o.rough += 0.15 * n }).chips(0x8A9098, 0.42, 0.7, 0.40, 5).dirt(0x14182A, 0.8),
        // enamel: knocked off down to rust, a rust run below each knock
        _ if is(p, m::CAGE) => Look::new(0xEFE6D0, 0.32, 0.0).mottle(0.14, 0.05, 3).light(0.8).with(|s, o| { let k = smoothstep(0.735, 0.765, fbm3(s.p * 90.0, 3, 22) + 0.16 * smoothstep(0.75, 0.45, s.ao) + 0.06 * s.edge.max(0.0)); over(o, k, 0x6E432B, 0.9, 0.1); o.h -= 0.0004 * k; let r = smoothstep(0.55, 0.75, fbm3(vec3(s.p.x * 60.0, s.p.y * 9.0, s.p.z * 60.0), 3, 23)); over(o, 0.35 * r * (1.0 - k), 0xC08A5A, 0.6, 0.0) }).dirt(0x4A3524, 0.8),
        _ if is(p, m::COPPER) => Look::new(0xC07A50, 0.30, 0.95).mottle(0.4, 0.01, 4).light(0.7).dirt(0x2F4A44, 0.8),
        // opal glass over a quiet flame: painted warmth, no light of its own; soot under the cap, one hair crack
        _ if is(p, m::OPAL) => Look::new(0xF0DDB4, 0.16, 0.0).with(|s, o| {
            let y = s.p.y; let q = vec2(s.p.x - m::HOOK.x, s.p.z - m::HOOK.z); let a = q.y.atan2(q.x); let glow = (-((y + 0.136) / 0.026).powi(2)).exp(); o.col = o.col.lerp(hex(0xFFC46A), 0.75 * glow); o.col = o.col.lerp(hex(0xFFF0C4), 0.65 * (-((y + 0.140) / 0.011).powi(2)).exp());
            let n = fbm3(s.p * 70.0, 3, 24); let soot = smoothstep(-0.112 + 0.030 * (n - 0.5), -0.082, y); over(o, 0.72 * soot, 0x4A3A2C, 0.5, 0.0); let foot = smoothstep(-0.156, -0.168, y); o.col = tint(o.col, -0.25 * foot);
            let c = a - 1.15 - 0.10 * (y * 260.0).sin() - 3.0 * (y + 0.14); let k = smoothstep(0.022, 0.006, c.abs()) * smoothstep(-0.160, -0.150, y) * smoothstep(-0.116, -0.124, y); o.col = o.col.lerp(hex(0x8E7048), 0.6 * k)
        }),
        _ if is(p, m::BRASS) => brass().with(|s, o| { let n = fbm3(vec3(s.p.x * 8.0, s.p.y * 90.0, s.p.z * 8.0), 3, 25); o.col = tint(o.col, 0.25 * (n - 0.5)); o.rough += 0.12 * (n - 0.5); let e = saturate(s.edge * 1.4); o.col = o.col.lerp(hex(0xE7C67E), 0.5 * e); o.rough -= 0.12 * e }),
        // oil tin in coral with a stencil and the oil that ran down
        _ if is(p, m::FLASK) => Look::new(0xDA6A50, 0.46, 0.0).mottle(0.18, 0.05, 4).light(0.8).with(|s, o| { let q = vec2(s.p.x - m::FLASK_AT.x, s.p.z - m::FLASK_AT.z); let a = q.x.atan2(q.y) * 0.034; let h = 0.019; if q.y > 0.0 { stencil_on(o, 0.9 * cov(stencil("OIL", vec2(a + 0.95 * h, s.p.y + 0.1960) / h, 0.10) * h, s.px * 0.7), 0xF4E9D6, s.p) } let r = smoothstep(0.58, 0.74, noise2(vec2(a * 110.0, s.p.y * 7.0), 26)) * smoothstep(-0.235, -0.140, s.p.y); o.col = o.col.lerp(hex(0x7A3426), 0.45 * r); o.rough -= 0.25 * r }).chips(0x8D9298, 0.40, 0.75, 0.44, 7).dirt(0x40201A, 0.8),
        _ if is(p, m::CORK) => Look::new(0xBF9766, 0.92, 0.0).mottle(0.6, 0.005, 5).light(0.8).dirt(0x40301F, 0.8),
        _ if is(p, m::PAD) => webbing(0x414A5C), _ if p.mat == Mat::Leather => leather(0x74482F),
        _ => rusty(Look::new(0x737B85, 0.40, 0.8).mottle(0.3, 0.03, 5).brushed(0.5, 4).light(0.7).dirt(0x1C1815, 0.8), 0.4, 13),
    }
}
