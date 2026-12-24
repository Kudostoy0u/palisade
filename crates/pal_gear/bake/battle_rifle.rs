//! Surfaces of the tan 7.62 mm battle rifle. Places come from the modeller's table (x right, y up, forward), metres.
use super::finish::{anodised, bare_steel, black_polymer, blunt, cartridge, dots, dusty, moulded, pad, parkerised, scraped, soot, worn};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    let signs = || vec![(0.0635, 0.0668, 0.0013, 0xE4E2DC), (0.0560, 0.0790, 0.0013, 0xB03A2A)];
    match (p.mat, p.col) {
        // receiver with its rail: the handle rubs its slot on the left, cases strike the rim of the port on the right
        (Mat::MetalPainted, 0xA8906A) => { let w = vec![(at(-0.0208, 0.1232, 0.150), at(-0.0208, 0.1232, 0.236), 0.0014), (at(0.0208, 0.0935, 0.110), at(0.0208, 0.0935, 0.203), 0.0014), (at(0.0208, 0.1085, 0.108), at(0.0208, 0.1085, 0.140), 0.0012), (at(0.0208, 0.0935, 0.1075), at(0.0208, 0.1085, 0.1075), 0.0014)];
            dusty(scraped(anodised(p.col, 0x8E7856, 0.084, 0.135), w, 0.8), 0xBDA57E, vec![(vec3(-0.02, 0.1420, -0.036), vec3(0.02, 0.1520, 0.404))], 0.95).seams(vec![l(-0.035, 0.0868, 0.403, 0.0868)], 0.0006).text("S 0853", vec2(0.062, 0.1108), 0.0050, -1.0, 0x4B3F2C) }
        // moulded stock, lower with grip: dull, polished where cheek and palm lie, never worn to metal
        (Mat::GunPolymer, 0xA18A66) => blunt(moulded(p.col, 0.72, 0x87734F, -0.02, 0.120), vec![(at(0.015, -0.018, -0.236), 0.012), (at(-0.015, -0.018, -0.236), 0.012), (at(0.017, 0.060, -0.172), 0.010), (at(-0.017, 0.060, -0.172), 0.010)], 0xBBA680).hands(vec![(at(0.0, 0.143, -0.070), 0.030), (at(0.0, 0.140, -0.110), 0.030), (at(0.0, 0.137, -0.148), 0.024)], 1.3),
        (Mat::GunPolymer, 0x9C8562) => dots(dots(blunt(moulded(p.col, 0.72, 0x7F6B4B, -0.050, 0.070), vec![(at(0.018, 0.022, 0.198), 0.012), (at(-0.018, 0.022, 0.198), 0.012), (at(0.018, 0.012, 0.106), 0.010), (at(-0.018, 0.012, 0.106), 0.010), (at(0.0, -0.052, -0.012), 0.014), (at(0.0, 0.010, 0.066), 0.012)], 0xB8A27C).hands(vec![(at(0.0, 0.0, 0.0), 0.036), (at(0.0, -0.010, -0.022), 0.026), (at(0.0, 0.060, 0.165), 0.022)], 1.4).text("7.62 X 51", vec2(0.1525, 0.0520), 0.0046, 1.0, 0x43382A), 1.0, signs()), -1.0, signs()),
        // painted steel magazine: the well has rubbed its lips and front, dust lies in the pressed grooves and in the foot
        (Mat::MetalPainted, 0x958161) => { let w = vec![(at(0.0100, 0.0780, 0.113), at(0.0100, 0.0780, 0.186), 0.0030), (at(-0.0100, 0.0780, 0.113), at(-0.0100, 0.0780, 0.186), 0.0030), (at(0.0136, 0.006, 0.112), at(0.0136, -0.050, 0.112), 0.0011), (at(-0.0136, 0.006, 0.112), at(-0.0136, -0.050, 0.112), 0.0011), (at(0.0150, -0.0675, 0.108), at(0.0150, -0.0700, 0.192), 0.0016), (at(-0.0150, -0.0675, 0.108), at(-0.0150, -0.0700, 0.192), 0.0016)];
            dusty(scraped(anodised(p.col, 0x7A6849, -0.066, 0.030).hands(vec![(at(-0.0136, -0.030, 0.140), 0.026)], 0.7), w, 0.8), 0xB8A27C, vec![(vec3(-0.016, -0.066, 0.107), vec3(0.016, 0.050, 0.195))], 0.55) }
        // barrel group: only the prongs of the flash hider are bright, powder darkens them
        (Mat::MetalPainted, 0x42464B) => soot(worn(parkerised(0.088, 0.114), vec![(at(0.0, 0.1155, 0.698), 0.005), (at(0.0142, 0.1015, 0.698), 0.005), (at(-0.0142, 0.1015, 0.698), 0.005), (at(0.0, 0.0875, 0.698), 0.005)], 0.45), 0.655, 0.705, 0.55),
        (Mat::MetalPainted, 0x3F4348) => dusty(parkerised(0.074, 0.190), 0x8F7E62, vec![(vec3(-0.04, 0.0735, 0.205), vec3(0.04, 0.0870, 0.403))], 0.35),
        (Mat::MetalBare, 0x7E8184) => bare_steel(),
        (Mat::MetalPainted, 0x45494E | 0x43474C) => finish_pins(),
        (Mat::GunPolymer, 0x303235) => worn(black_polymer(0.020, 0.150).hands(vec![(at(0.0, 0.031, 0.079), 0.010), (at(0.021, 0.067, 0.056), 0.010), (at(-0.021, 0.067, 0.056), 0.010), (at(0.021, 0.062, 0.110), 0.012)], 1.0), vec![(at(-0.0410, 0.1335, 0.239), 0.0045), (at(-0.0410, 0.1205, 0.239), 0.0045)], 0.75),
        (Mat::Rubber, _) => pad(),
        (Mat::MetalBare, 0xB08A4A) | (Mat::MetalBare, 0x9A5E3C) => cartridge(p.col),
        _ => other(p),
    }
}
fn finish_pins() -> Look<'static> { super::finish::blued(0.0, 0.01) }
