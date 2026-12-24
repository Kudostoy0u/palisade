//! Surfaces of the folded launch pad (x along the pack, y up, z through it), metres. The colours of launch_pad.rs, painted for a texel of about 0.6 mm.
use super::grappler::{enamel, grease, strand};
use super::*;
/// Height of the clipped corner's lower end and of the fold: what stands on the ground gets the dirt.
const LOW: (f32, f32) = (-0.46, -0.30);
pub fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        // covers: chipped where they knock against things, boots have worn them near the target
        0x2F6463 => soles(enamel(0x2F6463, 0x1D4140, LOW.0, LOW.1).mottle(0.14, 0.12, 8)).with(lettering).with(|s, o| flakes(s, o, 0.44)).dust(0x9C8A68, LOW.0, LOW.1, 0.50).dirt(0x221C14, 0.9),
        0x26345A => soles(enamel(0x26345A, 0x161E36, LOW.0, LOW.1)).with(|s, o| flakes(s, o, 0.62)).dust(0x9C8A68, LOW.0, LOW.1, 0.45).dirt(0x14161C, 0.7),
        0xE9DDC3 => soles(enamel(0xDED2B8, 0x9C8A6B, LOW.0, LOW.1)).with(|s, o| flakes(s, o, 0.60)).dirt(0x3A2E20, 0.8),
        0xEE6345 => enamel(0xD9583C, 0x96381F, LOW.0, LOW.1).dirt(0x2E1710, 0.8),
        // hinge greased at both ends, fittings
        0x42464B => grease(Look::new(0x42464B, 0.54, 0.55).mottle(0.20, 0.06, 6).light(0.60).sheen(0.35).chip(0x767A7D, 0.38, 1.0, 0.46, 25), vec![(vec3(0.20, -0.448, 0.056), 0.022), (vec3(-0.20, -0.448, 0.056), 0.022), (vec3(0.20, -0.448, -0.056), 0.022), (vec3(-0.20, -0.448, -0.056), 0.022)], 0.8).dirt(0x241C13, 0.8),
        // cushion folds and webbing
        0xDCCFB2 => Look::new(0xC6B893, 0.86, 0.0).mottle(0.22, 0.05, 4).weave(Weave::Plain, 0.0024, 0.8).light(0.8).dust(0x8E7A58, LOW.0, LOW.1, 0.50).dirt(0x3B2E1E, 1.0),
        0xE8D3A4 => Look::new(0xB9A67C, 0.88, 0.0).with(|s, o| strand(s, o, s.p.x, s.n.y, 0.010)),
        _ if p.mat == Mat::Rubber => Look::new(0x26282A, 0.82, 0.0).mottle(0.20, 0.05, 4).light(0.6).dirt(0x6A5A46, 0.5),
        _ => other(p),
    }
}
/// Enamel chipped off the edges of the big plates. The thin pole on the end keeps its paint: there everything is edge, and its bands have to be read.
/// The short mark above the target is worn at its lower end only. The rims are so narrow that all of them counts as edge: they need a higher limit, or they turn grey.
fn flakes(s: &Surf, o: &mut Px, th: f32) { let mark = s.p.x.abs() < 0.012 && (-0.299..-0.240).contains(&s.p.y); if s.edge < 0.05 || s.p.x.abs() > 0.243 || (mark && s.p.y > -0.285) { return } let th = if s.gn.z.abs() < 0.5 { th + 0.18 } else { th }; let n = fb(s.p * 60.0, 5, 21); let big = fb(s.p * 9.0, 2, 30); bare(o, s.edge * (0.30 + 1.1 * big) + (n - 0.5) * 0.50, th, 0x4C5053, 0.52, 0.7, n) }
/// Name in the free corner of each cover, read from outside with the handle up.
fn lettering(s: &Surf, o: &mut Px) {
    if s.gn.z.abs() < 0.8 { return }
    let h = 0.024; let u = vec2((s.p.x * s.gn.z.signum() + 0.125) / h, (s.p.y + 0.166) / h);
    if u.y < -0.3 || u.y > 1.3 || u.x < -0.5 { return }
    let worn = fb(s.p * 60.0, 4, 77); let c = cov(stencil("LIFT", u, 0.090) * h, s.px * 0.7) * lerp(0.72, 0.92, smoothstep(0.22, 0.45, worn)); o.col = o.col.lerp(hex(0xCFC3A6), c); o.rough = lerp(o.rough, 0.6, c)
}
/// Scuffs of boots round the middle of the target, which now lies on the fold: single strokes of uneven length, most of them along the way one walks
/// over the pad, a few across. Dark on pale paint, dusty on dark paint.
fn soles(l: Look<'static>) -> Look<'static> {
    let mut r = Rng::new(131); let marks: Vec<(Vec2, Vec2, f32, f32, f32, f32)> = (0..22).map(|i| { let a = if i % 5 == 4 { r.range(1.0, 2.0) } else { 0.35 + r.range(-0.30, 0.30) }; let d = r.range(0.0, 1.0f32); (vec2(r.range(-0.17, 0.17), 0.175 * d * d), vec2(a.cos(), a.sin()), r.range(0.018, 0.060), r.range(0.004, 0.009), r.range(0.35, 1.0), if i % 2 == 0 { 1.0 } else { -1.0 }) }).collect();
    l.with(move |s, o| {
        if s.gn.z.abs() < 0.8 { return } let q = vec2(s.p.x, s.p.y + 0.444); let mut m = 0.0f32;
        for (i, (c, d, len, w, k, side)) in marks.iter().enumerate() { if *side != s.gn.z.signum() { continue } let e = q - *c; let u = e.dot(*d) / len; let v = (e.perp_dot(*d) + 0.20 * w * u * u) / w; if u.abs() >= 1.0 || v.abs() >= 1.0 { continue }
            let body = smoothstep(1.0, 0.35, u.abs()) * smoothstep(1.0, 0.50, v.abs()); let lines = fb(vec3(v * w * 420.0, u * len * 22.0, i as f32 * 3.1), 3, 91); m = m.max(k * body * smoothstep(0.34, 0.62, lines + 0.12 * body)) }
        let pale = smoothstep(0.30, 0.60, o.col.dot(vec3(0.3, 0.59, 0.11))); o.col = o.col.lerp(hex(0x8C8674), 0.38 * m * (1.0 - pale)).lerp(hex(0x3E3A35), 0.50 * m * pale); o.rough = lerp(o.rough, 0.74, 0.7 * m) })
}
