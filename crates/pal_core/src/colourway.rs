//! Colourways: one outfit in many colours, worn by many different people, without a second set of textures.
//!
//! The shader recognises the cloth of an outfit by its colour. Every outfit names four key colours ([`Cloth::from`]); a
//! pixel near a key is moved to the colour the [`Way`] puts there and keeps its own light, dark and weave. Skin and hair
//! are found by their material and take the tone of one of [`PEOPLE`]. Metal, wood, dirt and glass are never touched.
//!
//! One number carries the choice: [`code`], written to `Instance::fx.y` of a person. The renderer uploads [`table`] behind
//! its materials; `recolour()` in mesh.metal is the mirror of [`recolour`] here, which icons and CPU previews use.
use crate::material::Mat;
use glam::{vec3, Vec3};

pub const GROUPS: usize = 4;
/// Room in the table: outfits, and ways of one outfit with the original at 0.
pub const OUTFITS: usize = 16;
pub const WAYS: usize = 8;

pub struct Way { pub name: &'static str, pub to: [[u8; 3]; GROUPS] }
/// Key colours of an outfit in the order Main, Second, Trim, Accent, its skin and hair as made, and its ways.
/// `foot`: below this height of the standing figure Main goes to this colour in every way, and below 0.4 of it Second and Accent stay as made, so boots stay leather or neutral.
pub struct Cloth { pub outfit: u8, pub from: [[u8; 3]; GROUPS], pub skin: [u8; 3], pub hair: [u8; 3], pub foot: (f32, [u8; 3]), pub ways: &'static [Way] }

/// Skin and hair of the people who wear the outfits. 0 stands for the person the outfit was made with.
pub const PEOPLE: [([u8; 3], [u8; 3]); 8] = [
    ([0, 0, 0], [0, 0, 0]),
    ([0xE6, 0xB8, 0x98], [0xB0, 0x86, 0x50]), // fair, straw
    ([0xDD, 0xA8, 0x84], [0x8A, 0x4A, 0x2A]), // fair, red-brown
    ([0xCF, 0x9A, 0x70], [0x3A, 0x2A, 0x22]), // olive, dark brown
    ([0xBE, 0x86, 0x5A], [0x24, 0x20, 0x20]), // tan, black
    ([0xA2, 0x6C, 0x46], [0x2A, 0x20, 0x1C]), // brown, black
    ([0x82, 0x54, 0x38], [0x5E, 0x58, 0x56]), // dark brown, greying
    ([0x64, 0x40, 0x2C], [0x1E, 0x18, 0x18]), // deep brown, black
];

const NO_FOOT: (f32, [u8; 3]) = (0.0, [0; 3]);
pub const CLOTH: &[Cloth] = &[
    Cloth { outfit: 0, from: [[0xE9, 0xDC, 0xC2], [0x47, 0x54, 0x77], [0xEE, 0x63, 0x45], [0x6E, 0x5A, 0x44]], skin: [0xC9, 0x8F, 0x69], hair: [0x9C, 0x97, 0x92], foot: (0.50, [0xE9, 0xDC, 0xC2]), ways: DATUM },
    Cloth { outfit: 1, from: [[0x2B, 0x9A, 0x98], [0xF1, 0xE6, 0xCE], [0xB6, 0x54, 0x34], [0xB0, 0x7A, 0x48]], skin: [0xAB, 0x70, 0x49], hair: [0x33, 0x25, 0x1E], foot: (0.36, [0x4A, 0x3C, 0x34]), ways: TIDEWRIGHT },
    Cloth { outfit: 2, from: [[0x7A, 0x3F, 0x5E], [0xD9, 0x99, 0x3A], [0xC0, 0x71, 0x4E], [0x3A, 0x3B, 0x48]], skin: [0x7C, 0x4E, 0x33], hair: [0x1C, 0x14, 0x12], foot: NO_FOOT, ways: KILNHAND },
    Cloth { outfit: 3, from: [[0x2F, 0x5F, 0xB3], [0xF3, 0xD6, 0x5B], [0xEF, 0xEA, 0xE0], [0xB5, 0x86, 0x57]], skin: [0xE0, 0xB0, 0x8C], hair: [0x8E, 0x6A, 0x40], foot: NO_FOOT, ways: WEATHERGLASS },
    Cloth { outfit: 4, from: [[0x5A, 0x5E, 0x68], [0xE4, 0xDC, 0xC8], [0xD9, 0x60, 0x1E], [0x3A, 0x4A, 0x64]], skin: [0xC9, 0x8F, 0x69], hair: [0x3A, 0x2A, 0x20], foot: NO_FOOT, ways: DAVIT },
    Cloth { outfit: 7, from: [[0x3E, 0x7D, 0xBE], [0xEF, 0xEA, 0xE0], [0xC6, 0x40, 0x2E], [0x4B, 0x3A, 0x30]], skin: [0xD2, 0xA0, 0x7A], hair: [0x6A, 0x4A, 0x33], foot: NO_FOOT, ways: LEADLINE },
    Cloth { outfit: 8, from: [[0x2F, 0x8A, 0x62], [0x3E, 0x9A, 0x6C], [0x86, 0x23, 0x3F], [0x7A, 0x5A, 0xA6]], skin: [0xC0, 0x8C, 0x66], hair: [0xB3, 0x9A, 0x6B], foot: NO_FOOT, ways: DULSE },
];

// The colourways, chosen by the wardrobe.
// Order of the four groups: Main, Second, Trim, Accent. A colour equal to `from` stays as it is.
//
// Rules for a new way:
// * Main keeps away from grass, sand and snow: a colour must never be an advantage.
// * Datum is never green nor steel.
// * At most two strong colours in a way, beside leather and one neutral; boots are leather or neutral.
// * On swimwear Main keeps away from every complexion (no beige, tan, brown, salmon or blush): from afar cloth has to read
//   as cloth.
// * Main differs clearly from the original and from the other ways of the same outfit, also in lightness, so that
//   people who see few colours can tell them apart at 50 m.
// * Main darker than L* 28 needs a light field (L* 60 or more) seen from the front and from behind; two ways of one outfit
//   are at least 8 L* apart in Main or in another large zone. Judged in a group, in the engine (docs/ART_BIBLE.md, section 6).
// * Names say what somebody on the Shoals would call it, not what the colour is.

/// Main ivory cape and gaiters, Second the ink coat, Trim coral, Accent the breeches.
const DATUM: &[Way] = &[
    Way { name: "Signal", to: [[0xD4, 0x50, 0x3A], [0xE9, 0xDC, 0xC2], [0xC4, 0xB4, 0x98], [0x5A, 0x50, 0x48]] },
    Way { name: "Night Survey", to: [[0x41, 0x46, 0x6B], [0x70, 0x69, 0x82], [0xF3, 0xC6, 0x4E], [0x36, 0x33, 0x40]] },
    Way { name: "Heather", to: [[0x8E, 0x62, 0x9C], [0xAC, 0x9F, 0xB2], [0xEF, 0xE3, 0xCC], [0x40, 0x38, 0x45]] },
    Way { name: "Low Sun", to: [[0xF0, 0xB2, 0x3E], [0x6B, 0x46, 0x3A], [0xEF, 0xE3, 0xCC], [0x4A, 0x36, 0x30]] },
    Way { name: "Ferry", to: [[0x4F, 0x9F, 0xC4], [0x30, 0x3C, 0x58], [0xF1, 0xE6, 0xCE], [0x2C, 0x32, 0x42]] },
];

/// Main the teal oilskin, Second cream, Trim rust, Accent leather.
const TIDEWRIGHT: &[Way] = &[
    Way { name: "Red Lead", to: [[0xB4, 0x3E, 0x30], [0xF1, 0xE6, 0xCE], [0x2A, 0x39, 0x60], [0x6C, 0x45, 0x26]] },
    Way { name: "Deep Water", to: [[0x28, 0x46, 0x86], [0xE4, 0xE0, 0xDA], [0xF2, 0xA3, 0x3A], [0x7A, 0x4A, 0x2E]] },
    Way { name: "Foghorn", to: [[0xF2, 0xBC, 0x34], [0x34, 0x42, 0x60], [0xEF, 0xEA, 0xE0], [0x5A, 0x40, 0x34]] },
    Way { name: "Mussel", to: [[0x4A, 0x3C, 0x70], [0xCD, 0xC2, 0xE0], [0xEE, 0x7A, 0x5A], [0x8A, 0x5A, 0x3C]] },
    Way { name: "Shrimp", to: [[0xE8, 0x86, 0x7C], [0xF3, 0xED, 0xE0], [0x2B, 0x6F, 0x8A], [0x7A, 0x4A, 0x3A]] },
];

/// Main plum, Second the ochre straps, Trim clay, Accent charcoal.
const KILNHAND: &[Way] = &[
    Way { name: "Salt Glaze", to: [[0x3C, 0x6C, 0xA0], [0xEF, 0xE6, 0xD4], [0xC9, 0x7D, 0x5B], [0x2F, 0x34, 0x48]] },
    Way { name: "Red Heat", to: [[0xC4, 0x46, 0x2C], [0xF4, 0xC9, 0x5A], [0xEF, 0xE0, 0xC8], [0x34, 0x30, 0x3A]] },
    Way { name: "Cold Ash", to: [[0xA4, 0xA2, 0xAE], [0x3B, 0x3A, 0x46], [0xE0, 0x66, 0x3C], [0x55, 0x50, 0x5C]] },
    Way { name: "Majolica", to: [[0xE6, 0xA2, 0x2E], [0x2C, 0x5A, 0x8E], [0xF0, 0xE6, 0xD2], [0x30, 0x36, 0x48]] },
    Way { name: "Night Firing", to: [[0x42, 0x3F, 0x64], [0xE8, 0x6A, 0x4A], [0xB9, 0xA4, 0xC8], [0x28, 0x28, 0x32]] },
];

/// Main cobalt, Second lemon, Trim off-white, Accent tan.
const WEATHERGLASS: &[Way] = &[
    Way { name: "Red Sky", to: [[0xC6, 0x46, 0x4C], [0xEF, 0xE3, 0xCC], [0xD9, 0xC4, 0x9E], [0x7A, 0x50, 0x3A]] },
    Way { name: "Falling Glass", to: [[0x62, 0x4E, 0x92], [0xE8, 0xE2, 0xF0], [0xA5, 0x8B, 0xD0], [0x56, 0x4C, 0x60]] },
    Way { name: "Fair", to: [[0xF2, 0xC0, 0x46], [0xF5, 0xF0, 0xE4], [0xB4, 0xC4, 0xDA], [0x8B, 0x5E, 0x3C]] },
    Way { name: "Thunderhead", to: [[0x34, 0x3A, 0x52], [0xB7, 0xBE, 0xD0], [0xF0, 0xB0, 0x4A], [0x4B, 0x3D, 0x3A]] },
    Way { name: "Sun Halo", to: [[0xD8, 0x7C, 0xA0], [0xF3, 0xEC, 0xE0], [0xE8, 0xC4, 0xBE], [0x6C, 0x50, 0x5E]] },
];

/// Main the graphite frame (GRAPHITE), Second the bone plates (BONE), Trim crane orange (CRANE), Accent the navy ones (NAVY).
/// Navy is most of him: a way that leaves Accent dark looks like the original from 60 m.
/// Chrome, bare steel, hoses, rope and the amber lamps stay.
const DAVIT: &[Way] = &[
    Way { name: "Yard Blue", to: [[0x3E, 0x6E, 0xAA], [0xED, 0xE6, 0xD6], [0xF2, 0xA3, 0x3A], [0x2A, 0x33, 0x47]] },
    Way { name: "Red Oxide", to: [[0x7C, 0x2E, 0x26], [0xE4, 0xDC, 0xC8], [0xF0, 0xC0, 0x4A], [0x3A, 0x30, 0x36]] },
    Way { name: "Heavy Lift", to: [[0xE8, 0xA8, 0x2C], [0x3E, 0x40, 0x4A], [0xF1, 0xE6, 0xCE], [0x3A, 0x34, 0x3C]] },
    Way { name: "Night Shift", to: [[0x2B, 0x2E, 0x44], [0xAC, 0xA5, 0xC8], [0xFF, 0x8A, 0x2A], [0x3F, 0x3A, 0x58]] },
    // the original turned round (Head of look, 24 Dec): navy shell, off-white limbs, the boom stays crane orange
    Way { name: "Day Shift", to: [[0x5A, 0x5E, 0x68], [0x34, 0x47, 0x6A], [0xD9, 0x60, 0x1E], [0xD6, 0xCD, 0xBA]] },
];

/// Main the suit, Second its white edges, Trim the single red tag, Accent the tarred hank.
const LEADLINE: &[Way] = &[
    Way { name: "Channel Buoy", to: [[0xC2, 0x2C, 0x3C], [0xF4, 0xF0, 0xE8], [0x28, 0x46, 0x86], [0x3E, 0x30, 0x2C]] },
    Way { name: "Soundings", to: [[0x22, 0x2C, 0x54], [0xF3, 0xD6, 0x5B], [0xF3, 0xD6, 0x5B], [0x3E, 0x30, 0x2C]] },
    Way { name: "Violet Hour", to: [[0x6B, 0x4C, 0xA8], [0xF1, 0xEA, 0xF6], [0xF2, 0xA3, 0x3A], [0x40, 0x32, 0x3C]] },
    Way { name: "Shallows", to: [[0x12, 0x8A, 0x98], [0xF6, 0xF0, 0xDC], [0xEE, 0x63, 0x45], [0x3E, 0x30, 0x2C]] },
];

/// Main the sea lettuce of the suit, Second the ribbons on arm and leg, Trim the wine-red dulse, Accent the violet flowers.
const DULSE: &[Way] = &[
    Way { name: "Violet Wrack", to: [[0x64, 0x46, 0xA0], [0x7A, 0x60, 0xB4], [0xE0, 0x6A, 0x8C], [0xF4, 0xF0, 0xE2]] },
    Way { name: "Deep Kelp", to: [[0x14, 0x66, 0x7A], [0x22, 0x84, 0x92], [0xF0, 0xA0, 0x40], [0xF2, 0xEC, 0xE0]] },
    Way { name: "Laver", to: [[0x7E, 0x1E, 0x46], [0x9A, 0x30, 0x58], [0x2E, 0x7C, 0x6E], [0xF0, 0xD8, 0xE4]] },
    Way { name: "Moonlit", to: [[0x2C, 0x3C, 0x78], [0x40, 0x58, 0x9C], [0xB4, 0xA8, 0xE0], [0xF4, 0xF2, 0xE8]] },
];

pub fn cloth(outfit: u8) -> Option<&'static Cloth> { CLOTH.iter().find(|c| c.outfit == outfit) }
/// Names of the ways of an outfit, without the original.
pub fn ways(outfit: u8) -> &'static [Way] { cloth(outfit).map_or(&[], |c| c.ways) }

/// What goes into `Instance::fx.y` of a person: 0 as made, else negative. `way` None = the original colours.
pub fn code(outfit: u8, way: Option<u8>, person: u8) -> f32 {
    let Some(c) = cloth(outfit) else { return 0.0 }; let way = way.map_or(0, |w| w as usize + 1); let way = if way <= c.ways.len() && way < WAYS { way } else { 0 }; let person = if (person as usize) < PEOPLE.len() { person as usize } else { 0 };
    if way == 0 && person == 0 { 0.0 } else { -((outfit as usize * WAYS + way + person * OUTFITS * WAYS) as f32) }
}
/// Somebody of natural colouring for `seed`. Very light and very dark skin do not swap in one step: the painted shadows of the face would come out wrong.
pub fn person(seed: u64, outfit: u8) -> u8 {
    let Some(c) = cloth(outfit) else { return 0 }; let own = lin(c.skin).dot(LUMA); let fits = |i: usize| { let k = lin(PEOPLE[i].0).dot(LUMA) / own; k > 0.30 && k < 3.4 }; let n = 1 + (1..PEOPLE.len()).filter(|i| fits(*i)).count() as u64;
    let h = seed.wrapping_add(outfit as u64 * 31 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15); let k = ((h >> 32) % n) as usize; if k == 0 { 0 } else { (1..PEOPLE.len()).filter(|i| fits(*i)).nth(k - 1).unwrap_or(0) as u8 }
}

/// What one sees first of somebody: the colour on the chest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone { Blue, Teal, Plum, Red, Violet, Yellow, Grey, Pink, Slate, White }
/// What bots wear, by outfit: numbers as in [`crate::Wear::colours`] (0 = as made) with their tone. Only ways the Head of look has seen in the
/// engine. No tone belongs to two outfits, except that Datum and Weatherglass are both blue as made; [`crowd`] keeps those two apart.
const BOTS: &[&[(u8, Tone)]] = &[
    &[(0, Tone::Blue), (1, Tone::Red), (3, Tone::Violet)],
    &[(0, Tone::Teal), (3, Tone::Yellow)],
    &[(0, Tone::Plum), (3, Tone::Grey)],
    &[(0, Tone::Blue), (5, Tone::Pink)],
    &[(0, Tone::Slate), (5, Tone::White)],
];
fn worn_by_bots(outfit: u8) -> &'static [(u8, Tone)] { BOTS.get(outfit as usize).copied().unwrap_or(&[(0, Tone::Slate)]) }
/// Colours for everybody in `outfits`, in the order in which they stand; the first is the player and wears `own`. Everybody looks at the three before him: one
/// blue among four at most, and no tone twice side by side (two of one outfit may, if only blue were left). After that the original colours come first and the ways of an outfit take turns. Nobody gets the player's
/// outfit in the player's colours.
pub fn crowd(outfits: &[u8], own: u8, seed: u64) -> Vec<u8> {
    let mut rng = crate::math::Rng::new(seed ^ 0xC010); let mut worn = [[0u32; WAYS]; OUTFITS]; let mut tones: Vec<Option<Tone>> = vec![]; let mut out = vec![];
    for (place, &outfit) in outfits.iter().enumerate() {
        let all = worn_by_bots(outfit); let pick = if place == 0 { (own, all.iter().find(|l| l.0 == own).map(|l| l.1)) } else {
            let taken = |l: &(u8, Tone)| outfits[0] == outfit && l.0 == own; let near = &tones[tones.len().saturating_sub(3)..];
            let cost = |l: &(u8, Tone), dice: f32| { let blues = l.1 == Tone::Blue && near.contains(&Some(Tone::Blue)); let same = near.last() == Some(&Some(l.1)); let share = if l.0 == 0 { 2.0 * (all.len() as f32 - 1.0).max(1.0) } else { 1.0 }; let n = worn.get(outfit as usize).and_then(|w| w.get(l.0 as usize)).copied().unwrap_or(0) as f32; (n + dice) / share + if blues { 1e4 } else { 0.0 } + if same { 1e2 } else { 0.0 } + if taken(l) { 1e6 } else { 0.0 } };
            let mut best = (f32::MAX, (0, None)); for l in all { let c = cost(l, rng.range(0.0, 1.0)); if c < best.0 { best = (c, (l.0, Some(l.1))) } } best.1 };
        if let Some(n) = worn.get_mut(outfit as usize).and_then(|w| w.get_mut(pick.0 as usize)) { *n += 1 } tones.push(pick.1); out.push(pick.0)
    } out
}

/// Words of a table row: four keys and four targets, sRGB with red in the low byte; the high bytes of the first four are the height of the foot in cm and its colour. The rows of a way stand first, then skin and hair of every outfit as made, then the people.
pub fn table() -> Vec<[u32; 8]> {
    let word = |c: [u8; 3]| c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16; let mut t = vec![[0u32; 8]; OUTFITS * WAYS + OUTFITS + PEOPLE.len()];
    for c in CLOTH { let o = c.outfit as usize; if o >= OUTFITS { continue }
        for (w, row) in t[o * WAYS..(o + 1) * WAYS].iter_mut().enumerate() { let to = if w == 0 { c.from } else { c.ways.get(w - 1).map_or(c.from, |w| w.to) }; for g in 0..GROUPS { row[g] = word(c.from[g]); row[GROUPS + g] = word(to[g]) }
            let (y, foot) = if w == 0 { (0.0, [0; 3]) } else { c.foot }; row[0] |= ((y * 100.0).round() as u32).min(255) << 24; for i in 0..3 { row[1 + i] |= (foot[i] as u32) << 24 } }
        t[OUTFITS * WAYS + o][..2].copy_from_slice(&[word(c.skin), word(c.hair)]) }
    for (i, p) in PEOPLE.iter().enumerate() { t[OUTFITS * WAYS + OUTFITS + i][..2].copy_from_slice(&[word(p.0), word(p.1)]) } t
}

/// How the shader treats a material: 0 leaves it alone, 1 woven cloth, 2 skin, 3 hair, 4 leather and paint (only close to a key: belts and straps keep their own colour).
pub fn class(m: Mat) -> u32 { match m { Mat::Fabric | Mat::Knit => 1, Mat::Leather | Mat::MetalPainted => 4, Mat::Skin => 2, Mat::Hair => 3, _ => 0 } }

const LUMA: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);
/// sRGB to linear with the polynomial of the shader (`to_lin` in common.metal), so that both find the same distances.
fn lin(c: [u8; 3]) -> Vec3 { let f = |v: u8| { let c = v as f32 / 255.0; c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878) }; vec3(f(c[0]), f(c[1]), f(c[2])) }
/// By how much a pixel is nearer to the group of its vertex. Far less than two keys lie apart, so a painted edge still counts.
const HOME: f32 = 0.06;
/// Brown trim has the colour of mud: cloth known to be of another group never turns into it.
const ACCENT: usize = 3;
/// Distance `d` from the group a pixel was made in. Darker than its cloth means dirt or a fold, which belong to it whatever their hue; lighter may be a stitch.
fn at_home(d: f32, a: Vec3, f: Vec3) -> f32 { let (la, lf) = (a.dot(LUMA) + 0.004, f.dot(LUMA) + 0.004); let near = (d - HOME).max(0.0); near + (d * 0.015 - near) * ((1.0 - la / lf) * 4.0).clamp(0.0, 1.0) }
/// Squared distance of pixel `a` from key `f`. Hue is compared at equal brightness and counts much more than light and dark: folds, wear and a darker cut of the same cloth stay with their key.
fn apart(a: Vec3, f: Vec3) -> f32 { let (la, lf) = (a.dot(LUMA) + 0.004, f.dot(LUMA) + 0.004); let h = root(a * (lf / la).clamp(0.4, 2.5)) - root(f); 0.40 * (la.sqrt() - lf.sqrt()).powi(2) + 2.7 * h.length_squared() }
fn root(a: Vec3) -> Vec3 { vec3(a.x.max(0.0).sqrt(), a.y.max(0.0).sqrt(), a.z.max(0.0).sqrt()) }
/// Moves `a` from one colour to another and keeps its light and dark, but only a third of its own tint: faded coral on a mantle that is now ivory would read as a stain.
fn shift(a: Vec3, from: Vec3, to: Vec3) -> Vec3 { let r = ((a.dot(LUMA) + 0.004) / (from.dot(LUMA) + 0.004)).clamp(0.0, 2.2); (to * r + (a - from * r) * 0.35).clamp(Vec3::ZERO, Vec3::ONE) }

/// Where [`crate::mesh::Vertex::flags`] keeps the cloth group of a baked person: 0 unknown, else group + 1. These are bits 2 to 4; bits 0 and 1 are the tint slots.
/// On people `Instance.fx.y` holds a colourway ([`code`]), not a layer of the pack. Both are explained here and not beside the fields, because the names of
/// all packs hash the text of mesh.rs and hero.rs.
pub const GROUP_BITS: u32 = 2;
/// Leather and paint get one only where they are the main colour of the outfit (Tidewright's boots): belts and straps keep their own.
/// Writes the group of every cloth vertex of `baked` (whose vertices are white, the colour is in the texture) from the mesh as sculpted: the
/// colour of its nearest vertex of the same material. Returns how many vertices of each group; the last number is without one.
pub fn hint(outfit: u8, baked: &mut crate::mesh::MeshData, sculpted: &crate::mesh::MeshData) -> [usize; GROUPS + 1] {
    use std::collections::BTreeMap; const CELL: f32 = 0.02; let mut n = [0; GROUPS + 1]; let cell = |p: Vec3| (p / CELL).floor().as_ivec3(); let mut grid: BTreeMap<[i32; 3], Vec<u32>> = BTreeMap::new();
    for (i, v) in sculpted.verts.iter().enumerate() { if hinted(v.mat) { grid.entry(cell(v.p()).to_array()).or_default().push(i as u32) } }
    for v in &mut baked.verts { v.flags &= !(7 << GROUP_BITS); if !hinted(v.mat) { continue } let hard = class(Mat::from_u8(v.mat)) == 4; let p = v.p(); let c = cell(p); let mut best = (f32::MAX, None);
        for reach in 1..=3 { for z in -reach..=reach { for y in -reach..=reach { for x in -reach..=reach { if let Some(l) = grid.get(&[c.x + x, c.y + y, c.z + z]) { for i in l { let q = &sculpted.verts[*i as usize]; let d = q.p().distance_squared(p) + (1.0 - q.n().dot(v.n())) * 2e-5; if q.mat == v.mat && d < best.0 { best = (d, Some(q.col)) } } } } } } if best.1.is_some() { break } }
        let group = best.1.map(|k| nearest(outfit, lin([k[0], k[1], k[2]]))).filter(|g| g.1 < 0.03 && (!hard || g.0 == 0)).map(|g| g.0); n[group.unwrap_or(GROUPS)] += 1; if let Some(g) = group { v.flags |= (g as u8 + 1) << GROUP_BITS } }
    n
}
fn hinted(mat: u8) -> bool { matches!(class(Mat::from_u8(mat)), 1 | 4) }
/// The key nearest to a pixel and its squared distance: for checking a pack.
pub fn nearest(outfit: u8, a: Vec3) -> (usize, f32) { cloth(outfit).map_or((0, 9.0), |c| (0..GROUPS).map(|g| (g, apart(a, lin(c.from[g])))).fold((0, 9.0), |b, x| if x.1 < b.1 { x } else { b })) }

/// The colour (linear) of a pixel of `class` under `code`, `y` = its height on the standing figure in metres. Mirror of `recolour` in mesh.metal.
pub fn recolour(code: f32, class: u32, y: f32, a: Vec3) -> Vec3 { recolour_as(code, class, None, y, a) }

/// The same for a pixel whose vertex says which group it was made in ([`hint`]): dirt, sun and wear then stay in their group.
pub fn recolour_as(code: f32, class: u32, group: Option<usize>, y: f32, a: Vec3) -> Vec3 {
    let n = (-code + 0.5) as usize; if n == 0 || class == 0 { return a } let (row, person) = (n % (OUTFITS * WAYS), n / (OUTFITS * WAYS)); let Some(c) = cloth((row / WAYS) as u8) else { return a };
    if class == 2 || class == 3 { if person == 0 || person >= PEOPLE.len() { return a } let p = PEOPLE[person]; return if class == 2 { (a * lin(p.0) / lin(c.skin)).min(Vec3::ONE) } else { shift(a, lin(c.hair), lin(p.1)) } }
    let Some(way) = (row % WAYS).checked_sub(1).and_then(|w| c.ways.get(w)) else { return a };
    let (tight, reach) = if class == 4 { (110.0, 2.2) } else { (55.0, 3.0) }; // a baked cloth strays further from its key than a plain one: wear, dirt, sun
    let key = c.from.map(lin); let mut far = key.map(|f| apart(a, f)); if let Some(g) = group.filter(|g| *g < GROUPS) { far[g] = at_home(far[g], a, key[g]); if g != ACCENT { far[ACCENT] += 0.3 } } let best = far.iter().fold(f32::MAX, |m, d| m.min(*d)); let (mut sum, mut all) = (Vec3::ZERO, 0.0f32); // the nearest key decides, a pixel far from all keys stays
    for g in 0..GROUPS { let w = ((best - far[g]) * 300.0).exp(); let to = if g == 0 && y < c.foot.0 { c.foot.1 } else if g % 2 == 1 && y < c.foot.0 * 0.4 { c.from[g] } else { way.to[g] }; sum += shift(a, key[g], lin(to)) * w; all += w }
    a.lerp(sum / all, ((-best * tight).exp() * reach).min(1.0))
}

/// The same for the vertex colours of a plain mesh: icons and previews.
pub fn repaint(code: f32, mesh: &mut crate::mesh::MeshData) {
    let enc = |v: f32| (if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } * 255.0).round().clamp(0.0, 255.0) as u8;
    for v in &mut mesh.verts { let k = class(Mat::from_u8(v.mat)); let c = recolour_as(code, k, ((v.flags >> GROUP_BITS & 7) as usize).checked_sub(1), v.pos[1], lin([v.col[0], v.col[1], v.col[2]])); if k > 0 { v.col[..3].copy_from_slice(&[enc(c.x), enc(c.y), enc(c.z)]) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: [u8; 3], b: [u8; 3]) -> f32 { apart(lin(a), lin(b)).sqrt() }

    #[test]
    fn a_key_becomes_the_colour_of_the_way_and_no_other() {
        for c in CLOTH { for (w, way) in c.ways.iter().enumerate() { let k = code(c.outfit, Some(w as u8), 0); for g in 0..GROUPS {
            let d = (root(recolour(k, 1, 1.0, lin(c.from[g]))) - root(lin(way.to[g]))).abs().max_element(); assert!(d < 0.09, "outfit {} way {} group {g}: off by {d:.3}", c.outfit, way.name);
        } } }
    }
    #[test]
    fn nothing_changes_as_made_and_metal_wood_and_glass_never_do() {
        let a = vec3(0.3, 0.2, 0.1); for c in CLOTH { assert_eq!(code(c.outfit, None, 0), 0.0); assert_eq!(recolour(0.0, 1, 1.0, a), a); assert_eq!(recolour(code(c.outfit, Some(1), 3), 0, 1.0, a), a) }
        for m in [Mat::MetalBare, Mat::WoodPlanks, Mat::Glass, Mat::GunMetal] { assert_eq!(class(m), 0) }
    }
    #[test]
    fn a_code_survives_the_half_float_of_the_shader() { for c in CLOTH { for w in 0..c.ways.len() as u8 { for p in 0..PEOPLE.len() as u8 { let k = -code(c.outfit, Some(w), p); assert!(k <= 2048.0 && k.fract() == 0.0) } } } }
    /// A colourway must never hide its wearer.
    #[test]
    fn main_stays_away_from_grass_sand_and_snow() {
        for c in CLOTH { for w in c.ways { for (name, ground) in [("grass", [0x6F, 0x8E, 0x3C]), ("sand", [0xDC, 0xC4, 0x94]), ("snow", [0xF0, 0xF4, 0xF8])] { let d = near(w.to[0], ground); assert!(d > 0.12, "outfit {} {}: {d:.3} from {name}", c.outfit, w.name) } } }
    }
    /// From afar cloth has to read as cloth.
    #[test]
    fn swimwear_stays_away_from_every_skin() { for c in CLOTH.iter().filter(|c| matches!(c.outfit, 7 | 8)) { for w in c.ways { for (i, p) in PEOPLE.iter().enumerate().skip(1) { let d = near(w.to[0], p.0); assert!(d > 0.14, "outfit {} {}: {d:.3} from person {i}", c.outfit, w.name) } } } }
    /// At most two strong colours in one way; leather, neutrals and dark tones are free.
    #[test]
    fn no_way_is_a_clown() {
        let hue = |c: [u8; 3]| { let v = c.map(|x| x as f32 / 255.0); let (hi, lo) = (v[0].max(v[1]).max(v[2]), v[0].min(v[1]).min(v[2])); let d = hi - lo; if hi < 0.42 || d / hi < 0.42 || d < 0.26 { return None } let h = if hi == v[0] { (v[1] - v[2]) / d } else if hi == v[1] { 2.0 + (v[2] - v[0]) / d } else { 4.0 + (v[0] - v[1]) / d } * 60.0; let h = h.rem_euclid(360.0); if (12.0..40.0).contains(&h) && hi < 0.80 { None } else { Some(h) } };
        let mut bad = vec![]; for c in CLOTH { for w in c.ways { let mut seen: Vec<f32> = vec![]; for h in w.to.iter().filter_map(|t| hue(*t)) { if seen.iter().all(|s| { let d = (h - s).abs(); d.min(360.0 - d) > 24.0 }) { seen.push(h) } } if seen.len() > 2 { bad.push(format!("outfit {} {}: hues {seen:.0?}", c.outfit, w.name)) } } } assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Dark people must not vanish indoors, and two ways must differ for people who see few colours.
    #[test]
    fn light_and_dark_tell_the_ways_apart() {
        let l = |c: [u8; 3]| { let y = lin(c).dot(LUMA); if y > 0.008856 { 116.0 * y.cbrt() - 16.0 } else { 903.3 * y } };
        let mut bad = vec![]; for c in CLOTH.iter().filter(|c| c.outfit < 5) { for (i, w) in c.ways.iter().enumerate() { if l(w.to[0]) < 28.0 && l(w.to[1]).max(l(w.to[2])) < 60.0 { bad.push(format!("{}: dark without a light field", w.name)) }
            for v in &c.ways[..i] { let d = (0..3).map(|g| (l(w.to[g]) - l(v.to[g])).abs()).fold(0.0, f32::max); if d < 8.0 { bad.push(format!("{} and {}: only {d:.0} L* apart", w.name, v.name)) } } } } assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Mud on the ivory cape is closer to the brown breeches than to ivory; its vertex knows better.
    #[test]
    fn dirt_stays_on_its_own_cloth() {
        use crate::mesh::*; let c = &CLOTH[0]; let k = code(0, Some(0), 0); let mud = lin([0x90, 0x78, 0x60]); let red = |v: Vec3| v.x > v.y * 1.8; assert!(red(recolour_as(k, 1, Some(0), 1.0, mud))); let coat = lin(c.from[1]); assert!(recolour_as(k, 1, Some(0), 1.0, coat).distance(recolour(k, 1, 1.0, coat)) < 0.02);
        let ball = |col| sphere(0.1, 12).paint(Mat::Fabric, col); let mut baked = ball([255; 3]); let n = hint(0, &mut baked, &ball(c.from[2])); assert_eq!(n[2], baked.verts.len()); assert!(baked.verts.iter().all(|v| v.flags >> GROUP_BITS == 3));
    }
    /// 200 matches: neighbours in different main colours, one blue in four, the originals most often.
    #[test]
    fn neighbours_do_not_dress_alike() {
        let (mut made, mut twins, mut all) = (0, 0, 0); for seed in 0..200u64 { let mut rng = crate::math::Rng::new(seed ^ 0x77); let own = (seed % 4) as u8; let number = (seed % 3) as u8; let mut deck: Vec<u8> = (0..4).filter(|o| *o != own).collect(); let mut o = vec![own]; while o.len() < 50 { for i in (1..deck.len()).rev() { deck.swap(i, rng.below(i + 1)) } o.extend(&deck) } o.truncate(50);
            let c = crowd(&o, number, seed); assert_eq!(c, crowd(&o, number, seed)); let tone = |i: usize| worn_by_bots(o[i]).iter().find(|l| l.0 == c[i]).map(|l| l.1); let main = |i: usize| lin(if c[i] == 0 { cloth(o[i]).unwrap().from[0] } else { ways(o[i])[c[i] as usize - 1].to[0] });
            for i in 1..50 { assert!(!(o[i] == own && c[i] == number)); if i > 1 { twins += (tone(i) == tone(i - 1)) as u32; if o[i] != o[i - 1] { assert_ne!(tone(i), tone(i - 1), "match {seed} place {i}"); let d = apart(main(i), main(i - 1)).sqrt(); assert!(d > 0.10, "match {seed} place {i}: main colours only {d:.3} apart") } } if i >= 4 { assert!((i - 3..=i).filter(|k| tone(*k) == Some(Tone::Blue)).count() <= 1, "match {seed}: two blues near place {i}") } made += (c[i] == 0) as u32; all += 1 } }
        let share = made as f32 / all as f32; println!("as made {share:.2}, two of one outfit in one colour side by side: {twins} of {all}"); assert!(share >= 0.40 && twins * 50 < all, "{share:.2} in their own colours, {twins} twins");
        for (i, a) in BOTS.iter().enumerate() { for b in &BOTS[..i] { for x in *a { assert!(b.iter().all(|y| y.1 != x.1 || x.0 == 0 && y.0 == 0 && x.1 == Tone::Blue), "{x:?} twice") } } }
    }
    /// Several machines of one kind in a group must not look like one machine copied.
    #[test]
    fn davits_come_in_both_colours() {
        for seed in 0..100u64 { let outfits: Vec<u8> = (0..50).map(|i| if i == 0 { 0 } else { 1 + (i as u8 - 1) % 4 }).collect(); let worn = crowd(&outfits, 0, seed); let of = |n: u8| outfits.iter().zip(&worn).filter(|(o, w)| **o == 4 && **w == n).count();
            assert!(of(0) >= 3 && of(5) >= 3 && of(0) + of(5) == 12, "match {seed}: {} as made, {} Day Shift", of(0), of(5)) }
    }
    #[test]
    fn fifty_people_draw_different_faces() { for c in CLOTH { let mut n = [0; 8]; for s in 0..400 { n[person(s, c.outfit) as usize] += 1 } assert!(n.iter().filter(|k| **k > 20).count() >= 5, "outfit {}: {n:?}", c.outfit) } }
}
