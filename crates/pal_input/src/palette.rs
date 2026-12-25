//! Interface colours per colour-vision setting. Every set is checked by simulating that kind of vision (Machado et al. 2009, full severity)
//! and measuring the distance between what the player would then see, in OKLab. Colour is never the only sign: rarity also differs by count.
use pal_core::{Rarity, Vision};
pub type Rgb = [u8; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette { /// outlines, damage arcs, map marks of opponents
    pub enemy: Rgb, /// Common .. Legendary
    pub rarity: [Rgb; 5], /// the Squall's edge on map, compass and in the world
    pub squall: Rgb, /// the next safe circle
    pub safe: Rgb, pub health: Rgb, pub shield: Rgb, /// team mates by place: amber (follows Legendary), the colour of the shield, violet, pink
    pub mates: [Rgb; 4] }
impl Palette { pub fn rarity(&self, r: Rarity) -> Rgb { self.rarity[r as usize] } }
const NORMAL: Palette = Palette { enemy: [0xFF, 0x6B, 0x4A], rarity: [[0x7F, 0x8A, 0x94], [0x62, 0xC2, 0x36], [0x3D, 0xAE, 0xEA], [0xAE, 0x5A, 0xE0], [0xF2, 0xA2, 0x33]], squall: [0xFF, 0x6B, 0x4A], safe: [0xFB, 0xFA, 0xF4], health: [0x9B, 0xD3, 0x6A], shield: [0x58, 0xD6, 0xE8], mates: [[0xFF, 0xB5, 0x47], [0x58, 0xD6, 0xE8], [0xB7, 0x9C, 0xFF], [0xF2, 0x9C, 0xC3]] };
const RED: Palette = Palette { enemy: [0xFE, 0x4F, 0x28], rarity: [[133, 143, 151], [17, 219, 157], [20, 170, 255], [158, 87, 222], [243, 153, 29]], squall: [0xFF, 0x4D, 0x14], health: [0x9E, 0xCF, 0x64], shield: [0x57, 0xD8, 0xE4], mates: [[255, 174, 53], [0x57, 0xD8, 0xE4], [165, 120, 255], [255, 135, 180]], ..NORMAL };
const GREEN: Palette = Palette { enemy: [0xBA, 0x34, 0x26], rarity: [[179, 192, 198], [71, 155, 46], [59, 156, 204], [127, 54, 207], [247, 165, 47]], squall: [0xC0, 0x29, 0x1C], health: [0xA4, 0xD1, 0x57], shield: [0x3C, 0xD6, 0xEB], mates: [[255, 186, 70], [0x3C, 0xD6, 0xEB], [180, 120, 255], [210, 105, 150]], ..NORMAL };
const BLUE: Palette = Palette { enemy: [0xFF, 0x55, 0x3C], rarity: [[183, 177, 151], [62, 231, 62], [66, 141, 236], [161, 86, 223], [250, 137, 33]], squall: [0xFF, 0x55, 0x3C], health: [0xAE, 0xCA, 0x58], shield: [0x37, 0xDF, 0xF0], mates: [[255, 159, 57], [0x37, 0xDF, 0xF0], [150, 135, 255], [195, 90, 180]], ..NORMAL };
pub fn palette(v: Vision) -> &'static Palette { match v { Vision::Normal => &NORMAL, Vision::Red => &RED, Vision::Green => &GREEN, Vision::Blue => &BLUE } }

fn linear(c: Rgb) -> [f32; 3] { c.map(|c| { let c = c as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }) }
/// How a colour looks to someone with that kind of vision: linear RGB, clamped.
pub fn simulate(c: Rgb, v: Vision) -> [f32; 3] {
    let m: [[f32; 3]; 3] = match v {
        Vision::Normal => return linear(c),
        Vision::Red => [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        Vision::Green => [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        Vision::Blue => [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]] };
    let l = linear(c); m.map(|r| (r[0] * l[0] + r[1] * l[1] + r[2] * l[2]).clamp(0.0, 1.0))
}
/// Perceived difference between two colours for that kind of vision (OKLab distance; 0.02 is just visible, 0.1 is easy).
pub fn difference(a: Rgb, b: Rgb, v: Vision) -> f32 {
    let lab = |c| { let [r, g, b] = simulate(c, v); let l = (0.41222147 * r + 0.53633254 * g + 0.05144599 * b).cbrt(); let m = (0.2119035 * r + 0.68069955 * g + 0.10739696 * b).cbrt(); let s = (0.08830246 * r + 0.28171884 * g + 0.6299787 * b).cbrt();
        [0.21045426 * l + 0.7936178 * m - 0.00407205 * s, 1.9779985 * l - 2.4285922 * m + 0.4505937 * s, 0.02590404 * l + 0.78277177 * m - 0.80867577 * s] };
    let (p, q) = (lab(a), lab(b)); p.iter().zip(q).map(|(x, y)| (x - y) * (x - y)).sum::<f32>().sqrt()
}
#[cfg(test)]
mod t { use super::*;
    const ALL: [Vision; 4] = [Vision::Normal, Vision::Red, Vision::Green, Vision::Blue];
    /// What marks are seen against: grass, meadow, rock, sand, road, sea, sky (DESIGN.md colour script).
    const GROUND: [Rgb; 9] = [[0x6F, 0xA8, 0x3A], [0x8F, 0xC2, 0x4A], [0xC2, 0xB2, 0x5A], [0x8E, 0x87, 0x91], [0xE3, 0xC9, 0x8F], [0x55, 0x56, 0x5E], [0x1F, 0xA3, 0xA8], [0x3E, 0x8F, 0xE0], [0xBF, 0xE0, 0xF2]];
    fn rar(p: &Palette, v: Vision) -> f32 { let mut m = 9f32; for i in 0..5 { for j in 0..i { m = m.min(difference(p.rarity[i], p.rarity[j], v)) } } m }
    fn ground(c: Rgb, v: Vision) -> f32 { GROUND.iter().map(|g| difference(c, *g, v)).fold(9.0, f32::min) }
    #[test] fn every_set_works_for_the_eyes_it_is_made_for() {
        for v in ALL { let p = palette(v); let r = [rar(p, v), ground(p.enemy, v), ground(p.squall, v), difference(p.squall, p.safe, v), difference(p.health, p.shield, v)]; println!("{v:?}: rarities {:.3} enemy {:.3} squall {:.3} squall/safe {:.3} health/shield {:.3}", r[0], r[1], r[2], r[3], r[4]);
            assert!(r[0] >= 0.11 && r[1] >= 0.12 && r[2] >= 0.12 && r[3] >= 0.12 && r[4] >= 0.12, "{v:?} {r:?}") }
    }
    /// Mates are told apart by their stakes first; the colours still have to differ from each other and from an opponent.
    #[test] fn mates_keep_apart_from_each_other_and_from_opponents() {
        let worst = |mates: &[Rgb; 4], v: Vision| { let mut m = 9f32; for i in 0..4 { for j in 0..i { m = m.min(difference(mates[i], mates[j], v)) } } m };
        for v in ALL {
            let p = palette(v); let foe = p.mates.iter().map(|c| difference(*c, p.enemy, v)).fold(9.0, f32::min); let pair = worst(&p.mates, v); println!("{v:?}: mates {pair:.3}, mate/opponent {foe:.3}");
            assert!(pair >= 0.12 && foe >= 0.115, "{v:?}: {pair} {foe}");
            if v != Vision::Normal { assert!(worst(&NORMAL.mates, v) < 0.1, "otherwise the extra colours are pointless") }
        }
    }
    #[test] fn the_normal_set_would_not_do() { for v in [Vision::Red, Vision::Green] { /* the bar every set has to pass above */ assert!(rar(&NORMAL, v) < 0.11, "otherwise the extra sets are pointless") } }
    #[test] fn normal_matches_the_rest_of_the_game() { for (i, r) in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary].into_iter().enumerate() { assert_eq!(NORMAL.rarity[i], r.color()) } }
}
