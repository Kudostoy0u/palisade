//! KEDGE: brush-painted anchor arms, bare only where they strike and drag, oiled forged fittings, cord that is black from hands at the grip.
use super::*;
use pal_gear::wear::kedge as m;
/// Layer 0 red lead, layer 1 crane orange (`Instance.fx.y = -1`).
pub fn hero() -> Hero<'static> { let mut h = Hero::new("gear/pickaxe_kedge", 2048).ways(2); add(&mut h, "k", m::asm(&m::PLAIN), look, |p| match p.mat { Mat::Fabric => 1.2, Mat::MetalBare => 1.1, _ => 1.0 }, |_| Vec3::Y); h.without("gear/pickaxe_kedge_crane", &[]) }
/// 0 at the crown, 1 at the tip of the fluke or the bill.
fn out(p: Vec3) -> f32 { if p.z > 0.0 { p.z / 0.306 } else { -p.z / 0.340 } }
/// Dark forged steel with an oil film.
fn forged(col: u32) -> Look<'static> { Look::new(col, 0.46, 0.70).mottle(0.32, 0.04, 5).grain(0.0014, 0.8, 3).brushed(0.25, 7).light(0.75).chips(0x9BA0A2, 0.34, 1.0, 0.40, 6).dirt(0x1B1714, 0.85) }
/// Tarred ends, black in the palm, pale where nobody holds it.
fn cord() -> Look<'static> { handled(Look::new(0xC2B087, 0.90, 0.0).weave(Weave::Twill, 0.0024, 1.0).mottle(0.32, 0.03, 4).light(0.9).fade(0.35).dirt(0x3A2C1C, 0.95), vec![(vec3(0.0, 0.015, 0.0), 0.058), (vec3(0.0, -0.045, 0.0), 0.055), (vec3(0.0, -0.145, 0.0), 0.045)], 0x3A2B1B, 1.45) }
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        // the palm darkens the cord in the model, so it is known by its material
        _ if p.mat == Mat::Fabric => cord(),
        0x984126 => Look::new([0x984126, 0xC25C1D], 0.50, 0.0).mottle(0.20, 0.045, 4)
            // brush marks along the arm, a second coat that ends short of the crown
            .with(|s, o| { let b = noise2(vec2(s.q.x * 700.0, s.q.y * 26.0), 3) - 0.5; o.h += 0.00006 * b; o.col = tint(o.col, 0.07 * b); o.rough += 0.08 * b; let e = out(s.p) - 0.30 + 0.05 * (fbm3(s.p * 26.0, 3, 8) - 0.5); o.col = tint(o.col, -0.12 * smoothstep(0.0, -0.03, e)) })
            .light(0.85).chips(0x837E78, 0.66, 0.0, 0.26, 12).chips(0x8E9496, 0.36, 1.0, 0.13, 13).dirt(0x2A1A13, 0.85)
            // where it strikes the paint is gone: grey primer first, then steel scratched along the way of the blow
            .with(|s, o| { let k = out(s.p); if k < 0.55 { return } let n = fbm3(s.p * 52.0, 4, 21) - 0.5; let low = 0.12 * smoothstep(-0.2, -0.7, s.n.y) + 0.14 * s.edge.max(0.0); let e = k + low + 0.24 * n; let grey = smoothstep(0.86, 0.90, e); let bare = smoothstep(0.92, 0.97, e); let st = noise2(vec2(s.p.x * 900.0, s.p.y * 60.0), 5); over(o, grey * 0.9, 0x7D7973, 0.68, 0.0); over(o, bare, if st > 0.5 { 0xA3A7A8 } else { 0x8F9496 }, 0.34 + 0.16 * st, 1.0); o.h -= 0.00010 * bare }),
        0x404751 => handled(Look::new(0x505965, 0.48, 0.05).mottle(0.18, 0.05, 4).grain(0.0010, 0.4, 2).light(0.8).chips(0x8F9598, 0.38, 0.9, 0.30, 11).dirt(0x1D1B1A, 0.85), vec![(vec3(0.0, 0.14, 0.0), 0.06)], 0x343A42, 0.6),
        0xE3DAC2 => Look::new(0xDCD2B8, 0.46, 0.0).mottle(0.22, 0.03, 3).light(0.85).chips(0x6E716F, 0.42, 0.8, 0.30, 12).dirt(0x4B3B2A, 0.9),
        0x6F7375 => Look::new(0x6E7478, 0.42, 1.0).mottle(0.28, 0.025, 5).brushed(0.6, 4).light(0.65)
            // the ground rim: bright towards the point, dark oil on everything near the crown
            .with(|s, o| { let k = out(s.p); let n = fbm3(s.p * 60.0, 3, 9) - 0.5; let t = smoothstep(0.50, 0.92, k + 0.2 * n); o.col = o.col.lerp(hex(0xA7ACAE), 0.85 * t); o.rough = lerp(o.rough, 0.32, t) }).chips(0xB4B9BB, 0.28, 1.0, 0.42, 8).dirt(0x211B16, 0.85),
        0x23262B => Look::new(0x26292E, 0.62, 0.0).mottle(0.2, 0.02, 4).light(0.6).chips(0x505965, 0.5, 0.0, 0.30, 5),
        _ => forged(0x474D57),
    }
}
