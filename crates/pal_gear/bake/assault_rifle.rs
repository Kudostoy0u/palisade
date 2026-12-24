//! Surfaces of the carbine with the collapsible stock (x right, y up, forward), metres. Places in the modeller's photo units, `k` turns them into metres.
use super::finish::{blued, blunt, dusty, of, soot, worn};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let k = 0.905; let at = move |x: f32, y: f32, f: f32| vec3(x, y, -f) * k; let v = move |r: f32| r * k;
    match (p.mat, p.col) {
        // steel: barrel, gas block, trigger, pins; powder on the flash hider
        (Mat::MetalPainted, 0x42464C) => soot(worn(blued(0.05, 0.11), vec![(at(0.0, 0.1440, 0.420), v(0.006)), (at(0.0, 0.103, 0.602), v(0.004)), (at(0.011, 0.092, 0.602), v(0.004)), (at(-0.011, 0.092, 0.602), v(0.004))], 0.50), v(0.560), v(0.610), 0.60),
        // aluminium receivers, carrying handle, magazine: rubbed at the mouth of the well, the top of the handle, the charging handle and the port cover
        (Mat::MetalPainted, 0x42464B) => dusty(worn(of(p, -0.02, 0.13).unwrap_or_else(|| other(p)), vec![(at(0.013, 0.038, 0.098), v(0.007)), (at(-0.013, 0.038, 0.098), v(0.007)), (at(0.013, 0.030, 0.168), v(0.007)), (at(-0.013, 0.030, 0.168), v(0.007)), (at(0.006, 0.154, 0.150), v(0.010)), (at(-0.006, 0.154, 0.090), v(0.009)), (at(0.016, 0.121, -0.030), v(0.007)), (at(-0.016, 0.121, -0.030), v(0.008)), (at(0.014, -0.090, 0.186), v(0.006)), (at(-0.014, -0.108, 0.122), v(0.006))], 0.48), 0x5C564B, vec![(at(-0.02, 0.112, 0.0) * vec3(1.0, 1.0, -1.0), at(0.02, 0.128, 0.205) * vec3(1.0, 1.0, -1.0))], 0.45)
            .hands(vec![(at(-0.016, 0.055, 0.120), v(0.022)), (at(0.0, 0.154, 0.100), v(0.030))], 1.0)
            // the magazine is bare grey aluminium, one step lighter than the receivers above it, those one step lighter than the black hand guard
            .with(move |s, o| { let (y, f) = (s.p.y / k, -s.p.z / k); let mag = (0.090..0.185).contains(&f) && y < 0.0376 - 0.114 * (f - 0.098); o.col = o.col.lerp(hex(if mag { 0x6A6E72 } else { 0x4E5358 }), if mag { 0.62 } else { 0.50 }); if mag { o.metal = 0.80; o.rough = lerp(o.rough, 0.48, 0.6) } }),
        // polymer: grip, hand guard and cheek polished, butt and lever dull where it is set down
        (Mat::GunPolymer, 0x303235) => blunt(of(p, -0.03, 0.11).unwrap_or_else(|| other(p)), vec![(at(0.0, -0.024, -0.292), v(0.014)), (at(0.020, 0.100, -0.315), v(0.010)), (at(-0.020, 0.100, -0.315), v(0.010)), (at(0.0, 0.058, 0.375), v(0.012))], 0x54575A)
            .hands(vec![(at(0.0, 0.0, 0.0), v(0.036)), (at(0.0, 0.060, 0.290), v(0.045)), (at(0.0, 0.112, -0.260), v(0.034))], 1.3),
        _ => of(p, 0.0, 0.11).unwrap_or_else(|| other(p)),
    }
}
