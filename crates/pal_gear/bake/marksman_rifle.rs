//! Surfaces of the marksman rifle with the walnut stock (x right, y up, forward), metres; places read off the model's own outlines.
use super::bolt_sniper::{dull_bare, lens, matt, scope_black, steel};
use super::finish::{dots, of, scraped, soot, worn};
use super::*;
/// Oiled walnut as one solid block: year rings and dark figure run through the whole stock, so no seam of the texture shows. Fine pores lie along the gun.
fn walnut() -> Look<'static> {
    Look::new(0x70452B, 0.52, 0.0).with(|s, o| { let p = s.p; let bend = fbm3(vec3(p.x * 9.0, p.y * 9.0, p.z * 2.4), 3, 71); let d = vec2(p.x + 0.070, p.y + 0.150 - p.z * 0.09).length() + bend * 0.020; let r = (d / 0.0062).rem_euclid(1.0); let line = smoothstep(0.40, 0.90, r) * smoothstep(1.0, 0.91, r);
        let fig = fb(vec3(p.x * 16.0, p.y * 16.0, p.z * 4.0), 4, 72); let fine = fb(vec3(p.x * 420.0, p.y * 420.0, p.z * 14.0), 3, 73); let pore = smoothstep(0.60, 0.82, fb(vec3(p.x * 1100.0, p.y * 1100.0, p.z * 46.0), 2, 74)) * saturate(0.0011 / s.px - 0.4);
        let calm = 0.30 + 0.75 * smoothstep(0.32, 0.68, fb(vec3(p.x * 14.0, p.y * 14.0, p.z * 6.0 + 3.0), 3, 75)); // the grain comes and goes along the stock
        o.col = hex(0x4C311F).lerp(hex(0x83593A), saturate(0.12 + 0.95 * fig)); o.col = o.col.lerp(hex(0x3E2616), 0.30 * calm * line * (0.35 + 0.8 * fig)); o.col = tint(o.col, (fine - 0.5) * 0.22 * calm).lerp(hex(0x2C1A10), 0.27 * calm * pore); o.rough += 0.10 * pore + 0.05 * line; o.h -= 0.00010 * pore })
        .fall(0x4A2F1D, -0.26, 0.06, 0.35).light(0.55).dirt(0x1E120B, 0.8)
}
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let two = |x: f32, y: f32, f: f32, r: f32| [(at(x, y, f), r), (at(-x, y, f), r)]; let line = |a: (f32, f32, f32), b: (f32, f32, f32), r: f32| (at(a.0, a.1, a.2), at(b.0, b.1, b.2), r);
    match p.col {
        // oiled walnut: dark and smooth at the wrist and under the fore-end, bruised at the toe, below the comb and behind the front band
        0x70452B | 0x4A2E1D => { let mut d = vec![(at(0.0, -0.0960, -0.236), 0.010), (at(0.0, 0.0200, -0.250), 0.008), (at(0.0, 0.0085, 0.552), 0.007)]; d.extend(two(0.0225, 0.0100, 0.545, 0.009)); d.extend(two(0.0265, -0.0060, 0.120, 0.008));
            matt(walnut(), d, 0x8A6446, 0.55).hands(vec![(at(0.0, 0.0, 0.0), 0.045), (at(0.0, 0.0090, 0.300), 0.060), (at(0.0, 0.0200, -0.110), 0.045)], 0.8).with(|_, o| o.rough = o.rough.max(0.42)) }
        // steel: the operating rod shows a bright line where it runs, the hook, the magazine's corners and the paddle are rubbed, powder at the slots
        0x42464B => { let bare = vec![(at(0.0385, 0.0490, 0.1740), 0.008)];
            let l = scraped(worn(steel(p, -0.090, 0.080), bare, 0.42), vec![line((0.0256, 0.0432, 0.235), (0.0256, 0.0432, 0.345), 0.0016), line((0.0192, 0.0388, 0.080), (0.0192, 0.0388, 0.175), 0.0016), line((0.0, -0.0270, 0.1285), (0.0, -0.0140, 0.1300), 0.0030)], 0.42);
            dots(soot(l, 0.785, 0.8553, 0.55).text("5163", vec2(0.0990, 0.0445), 0.0045, -1.0, 0x8E9092), 1.0, vec![(0.0400, 0.0325, 0.0014, 0xB03A2A)]) }
        // scope: closer grain, a little smoother than polymer
        0x303235 => scope_black(), 0x7C7F82 => dull_bare(),
        0x0C0D0E => Look::new(p.col, 0.90, 0.0), 0x1A262E => lens(),
        _ => of(p, 0.0, 0.10).unwrap_or_else(|| other(p)),
    }
}
