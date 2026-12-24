//! Surfaces of the bolt-action sniper rifle (x right, y up, forward), metres; places measured on the mesh.
use super::finish::{bare_steel, dots, dusty, moulded, of, scraped, soot, worn};
use super::*;
/// Height above which black belongs to the scope, and the axis of its turrets (forward, height of the scope's middle).
const SCOPE_FROM: f32 = 0.1130; const TURRET: Vec2 = vec2(0.1663, 0.1387);
/// Black anodised tube of the scope: closer grain and a little smoother than polymer, white marks round the top turret (ours).
fn scope(s: &Surf, o: &mut Px) {
    o.rough -= 0.12; let q = vec2(s.p.x, -s.p.z - TURRET.x); let r = q.length();
    if (0.0125..0.0142).contains(&r) && (0.1600..0.1680).contains(&s.p.y) { let a = q.y.atan2(q.x) / std::f32::consts::TAU * 40.0; let i = a.round(); let long = (i as i32).rem_euclid(5) == 0; let w = (a - i).abs() * std::f32::consts::TAU * r / 40.0; let top = 0.1672; let len = if long { 0.0036 } else { 0.0020 };
        let k = cov(w - 0.00022, s.px * 0.6) * cov(s.p.y - top, s.px * 0.6) * cov(top - len - s.p.y, s.px * 0.6); o.col = o.col.lerp(hex(0xB9B7AE), 0.75 * k) }
}
/// Dark steel of the table with the metal value of real steel, before wear and soot.
pub fn steel(p: &PaintPart, y0: f32, y1: f32) -> Look<'static> { of(p, y0, y1).unwrap_or_else(|| other(p)).with(|_, o| o.metal = o.metal.max(0.85)) }
/// Set down and leant on: matt and a little paler, in soft clouds without any chips.
pub fn matt(l: Look<'static>, spots: Vec<(Vec3, f32)>, col: u32, k: f32) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &spots { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } let t = saturate(g * (0.25 + 1.0 * fb(s.p * 60.0, 3, 61))) * k; o.col = o.col.lerp(hex(col), t); o.rough = lerp(o.rough, 0.84, t) }) }
/// Anodised aluminium of a scope: neutral black, finer than polymer.
pub fn scope_black() -> Look<'static> { Look::new(0x2B2D30, 0.58, 0.20).mottle(0.12, 0.030, 5).grain(0.0005, 0.6, 5).light(0.60).sheen(0.20).dirt(0x141414, 0.5).with(|_, o| { let l = o.col.dot(vec3(0.30, 0.59, 0.11)); o.col = vec3(0.95, 1.0, 1.07) * l * 0.86 }) }
/// Bare steel in small places, greyed so that it never shines white.
pub fn dull_bare() -> Look<'static> { bare_steel().with(|_, o| { o.col *= 0.55; o.rough = o.rough.max(0.48) }) }
/// Coated lens: nearly black, a faint grey-blue where it faces the sky.
pub fn lens() -> Look<'static> { glass().with(|s, o| { let t = saturate(s.n.y * 0.5 + 0.5); o.col = hex(0x070B0E).lerp(hex(0x2B3A42), t * t) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let two = |x: f32, y: f32, f: f32, r: f32| [(at(x, y, f), r), (at(-x, y, f), r)]; let line = |a: (f32, f32, f32), b: (f32, f32, f32), r: f32| (at(a.0, a.1, a.2), at(b.0, b.1, b.2), r);
    match p.col {
        // stock: dull at the front of the fore-end, at the grip and under the guard, dark and smooth where hands lie, dust in the corners
        0x454B34 => { let mut dull = vec![(at(0.0, 0.0477, 0.400), 0.018), (at(0.0, -0.0530, -0.0050), 0.012), (at(0.0, -0.0496, -0.0404), 0.012), (at(0.0, -0.0007, 0.0610), 0.012)]; dull.extend(two(0.0208, 0.0834, 0.4817, 0.014)); dull.extend(two(0.0200, 0.0495, 0.4823, 0.014));
            let mut hold = vec![(at(0.0, -0.0190, 0.0158), 0.018), (at(0.0, 0.0476, 0.262), 0.045)]; hold.extend(two(0.0175, 0.0, 0.0, 0.034)); hold.extend(two(0.0155, 0.0436, -0.0406, 0.016));
            dusty(matt(moulded(p.col, 0.68, 0x32372A, -0.054, 0.085), dull, 0x626848, 0.55).hands(hold, 1.2), 0x7A745C, vec![(vec3(-0.03, -0.060, -0.262), vec3(0.03, 0.050, -0.080)), (vec3(-0.03, 0.040, 0.300), vec3(0.03, 0.086, 0.490))], 0.22) }
        // steel: bare only at the root and round the ring of the handle and along the edges of the magazine, soot at the brake
        0x42464B => { let bare = vec![(at(0.0110, 0.0874, 0.0604), 0.007)];
            let l = scraped(worn(steel(p, -0.010, 0.120), bare, 0.42), vec![line((0.0145, -0.0040, 0.112), (0.0145, 0.0040, 0.184), 0.0022), line((-0.0145, -0.0040, 0.112), (-0.0145, 0.0040, 0.184), 0.0022), line((0.0181, 0.0925, 0.1083), (0.0181, 0.1000, 0.1083), 0.0024), line((-0.0198, 0.0905, 0.092), (-0.0198, 0.0965, 0.092), 0.0022),
                line((0.0213, 0.0350, 0.3750), (0.0213, 0.0440, 0.3750), 0.0024), line((-0.0213, 0.0350, 0.3750), (-0.0213, 0.0440, 0.3750), 0.0024)], 0.40);
            dots(soot(l, 0.795, 0.820, 0.55).text("1174", vec2(0.2100, 0.0948), 0.0045, -1.0, 0x8E9092), -1.0, vec![(0.0480, 0.0980, 0.0015, 0xB03A2A)]) }
        0x303235 => of(p, -0.045, 0.093).unwrap_or_else(|| other(p)).hands(vec![(at(0.0660, 0.0250, 0.0725), 0.010)], 1.0)
            .with(|s, o| if s.p.y > SCOPE_FROM { o.col = hex(0x2B2D30) * (0.88 + 0.24 * fb(s.p * 40.0, 3, 5)) * (0.72 + 0.28 * s.ao); o.metal = 0.20; o.rough = 0.70; scope(s, o) } else { let l = o.col.dot(vec3(0.30, 0.59, 0.11)); o.col = o.col.lerp(vec3(0.97, 1.0, 1.04) * l, 0.75) * 0.90; if s.p.y > 0.066 && (0.0830..0.2440).contains(&s.p.z) { o.rough = o.rough.max(0.80) } }),
        0x7C7F82 => dull_bare(), 0x0C0D0E => Look::new(p.col, 0.90, 0.0), 0x27425C => lens(),
        _ => of(p, 0.0, 0.10).unwrap_or_else(|| other(p)),
    }
}
