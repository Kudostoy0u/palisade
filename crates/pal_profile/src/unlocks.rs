//! What ranks give: colours for things the game already draws. Data only; docs in lib.rs say what each owner does with it.
//! Colours keep the art bible's rules: no greens that hide a player in grass, no violet, nothing darker than ink, shield cyan and danger coral stay meanings.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum UnlockKind { /// wing fabric
    Glider, /// the pack an outfit wears, if it wears one
    Pack, /// handle wrap and head band of the salvage pick
    Pick, /// survey stake: map pin, winner's stake, lobby
    Stake, /// second colourway of one outfit
    Outfit }
impl UnlockKind {
    pub const ALL: [UnlockKind; 5] = [UnlockKind::Glider, UnlockKind::Pack, UnlockKind::Pick, UnlockKind::Stake, UnlockKind::Outfit];
    /// Can the player see it in the game today? Pages promise nothing else. Whoever draws the next kind adds it here.
    pub fn drawn(self) -> bool { matches!(self, UnlockKind::Glider) }
    pub fn label(self) -> &'static str { ["Glider canvas", "Pack", "Salvage pick", "Stake paint", "Outfit colours"][self as usize] }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Unlock { pub id: &'static str, pub kind: UnlockKind, pub name: &'static str, /// sRGB: large areas
    pub main: [u8; 3], /// sRGB: panel, bands, trim
    pub accent: [u8; 3], /// index into pal_character::OUTFIT_NAMES
    pub outfit: Option<u8> }
const fn h(x: u32) -> [u8; 3] { [(x >> 16) as u8, (x >> 8) as u8, x as u8] }
const fn u(kind: UnlockKind, id: &'static str, name: &'static str, main: u32, accent: u32) -> Unlock { Unlock { id, kind, name, main: h(main), accent: h(accent), outfit: None } }
const fn o(n: u8, id: &'static str, name: &'static str, main: u32, accent: u32) -> Unlock { Unlock { id, kind: UnlockKind::Outfit, name, main: h(main), accent: h(accent), outfit: Some(n) } }
use UnlockKind::*;
/// `UNLOCKS[i]` comes with rank `i + 2`. Append or reorder freely (earned ids are saved); never rename an id.
pub static UNLOCKS: [Unlock; 39] = [
    u(Glider, "glider.harbour", "Harbour teal", 0x2B9A98, 0xF1E6CE), u(Stake, "stake.mustard", "Mustard bands", 0xD9993A, 0x26345A), u(Pick, "pick.cream", "Cream wrap", 0xF1E6CE, 0xEE6345),
    u(Pack, "pack.marigold", "Marigold", 0xF2A33A, 0x3B4152), o(0, "outfit.datum.harbour", "Datum, harbour issue", 0x2F6F86, 0xF1E6CE),
    u(Glider, "glider.marigold", "Marigold", 0xF2A33A, 0x26345A), u(Stake, "stake.teal", "Teal bands", 0x2B9A98, 0xF1E6CE), u(Pick, "pick.cobalt", "Cobalt wrap", 0x2F5FB3, 0xF3D65B),
    u(Pack, "pack.oxblood", "Oxblood", 0x8C3140, 0xE6D3A8), o(1, "outfit.tidewright.rust", "Tidewright, rust oilskin", 0xB65434, 0xF1E6CE),
    u(Glider, "glider.tomato", "Tomato", 0xD93F33, 0xF1E6CE), u(Stake, "stake.cobalt", "Cobalt bands", 0x2F5FB3, 0xF1E6CE), u(Pick, "pick.marigold", "Marigold wrap", 0xF2A33A, 0x26345A),
    u(Pack, "pack.cobalt", "Cobalt", 0x2F5FB3, 0xF3D65B), o(2, "outfit.kilnhand.slate", "Kilnhand, slate apron", 0x4A5568, 0xD9993A),
    u(Glider, "glider.cobalt", "Cobalt", 0x2F5FB3, 0xF3D65B), u(Stake, "stake.lemon", "Lemon bands", 0xF3D65B, 0x26345A), u(Pick, "pick.oxblood", "Oxblood wrap", 0x8C3140, 0xE6D3A8),
    u(Pack, "pack.straw", "Straw canvas", 0xE6D3A8, 0xA92F4B), o(3, "outfit.weatherglass.dawn", "Weatherglass, dawn watch", 0xD98A72, 0xF3D65B),
    u(Glider, "glider.straw", "Straw and cranberry", 0xE6D3A8, 0xA92F4B), u(Stake, "stake.plum", "Plum bands", 0x7A3F5E, 0xE6D3A8), u(Pick, "pick.ink", "Ink wrap", 0x26345A, 0xFFB547),
    u(Pack, "pack.ink", "Ink and brass", 0x26345A, 0xD9993A), u(Glider, "glider.rosehip", "Rosehip", 0xC46A7C, 0xF1E6CE),
    u(Glider, "glider.mint", "Snow mint", 0xCFEBDD, 0x26345A), u(Stake, "stake.zinc", "Zinc and tomato", 0x8D9BA3, 0xD93F33), u(Pick, "pick.zinc", "Bare zinc", 0x8D9BA3, 0xF1E6CE),
    u(Pack, "pack.mint", "Snow mint", 0xCFEBDD, 0xEE6345), u(Glider, "glider.salt", "Salt blue", 0xA9CBE0, 0x26345A),
    u(Glider, "glider.plum", "Plum and ochre", 0x7A3F5E, 0xD9993A), u(Stake, "stake.ink", "Ink and amber", 0x26345A, 0xFFB547), u(Pack, "pack.tomato", "Tomato", 0xD93F33, 0x1F2A48),
    u(Glider, "glider.sugar", "Burnt sugar", 0x8A5A12, 0xF3E3B0), u(Glider, "glider.chart", "Chart paper", 0xF4EDD8, 0x1F8A99), u(Pick, "pick.brass", "Brass and cream", 0xC58B35, 0xF1E6CE),
    u(Pack, "pack.chart", "Chart paper", 0xF4EDD8, 0x1F8A99), u(Glider, "glider.limewash", "Limewash", 0xE4E08A, 0x2F5FB3), u(Stake, "stake.chief", "Chief's stake", 0xF4EDD8, 0xEE6345),
];
/// An outfit that is not in the game: nothing can wear its colours.
const NOBODY: u8 = u8::MAX;
/// Colours of outfits that are not in the game yet. No rank gives them, but the ids may stand in a saved file, so they stay known.
/// When one of these outfits is there, give it its number and a rank.
static LATER: [Unlock; 4] = [
    o(NOBODY, "outfit.haywarden.mustard", "Haywarden, mustard drill", 0xC98F2E, 0x6B4A3A), o(NOBODY, "outfit.switchline.brick", "Switchline, brick line", 0xB4533C, 0xF1E6CE),
    o(NOBODY, "outfit.floe.ember", "Floe, ember parka", 0xE0814A, 0x26345A), o(NOBODY, "outfit.brightwork.cobalt", "Brightwork, cobalt lot", 0x2F5FB3, 0xF2A33A),
];
pub fn unlock(id: &str) -> Option<&'static Unlock> { UNLOCKS.iter().chain(&LATER).find(|u| u.id == id) }
/// The rank an unlock comes with.
pub fn unlock_rank(u: &Unlock) -> u32 { UNLOCKS.iter().position(|x| x.id == u.id).map_or(u32::MAX, |i| i as u32 + 2) }
/// What comes with `rank` (nothing for rank 1).
pub fn unlock_at(rank: u32) -> Option<&'static Unlock> { UNLOCKS.get((rank as usize).checked_sub(2)?) }

/// Chosen colours; None is the standard issue. Copy it and read it every frame if you like.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loadout { pub glider: Option<&'static Unlock>, pub pack: Option<&'static Unlock>, pub pick: Option<&'static Unlock>, pub stake: Option<&'static Unlock>, /// by outfit index
    pub outfit: [Option<&'static Unlock>; pal_core::colourway::OUTFITS] }
impl Loadout {
    pub(crate) fn slot(&mut self, kind: UnlockKind, outfit: u8) -> Option<&mut Option<&'static Unlock>> {
        match kind { Glider => Some(&mut self.glider), Pack => Some(&mut self.pack), Pick => Some(&mut self.pick), Stake => Some(&mut self.stake), Outfit => self.outfit.get_mut(outfit as usize) }
    }
    pub(crate) fn all(&self) -> impl Iterator<Item = &'static Unlock> + '_ { [self.glider, self.pack, self.pick, self.stake].into_iter().chain(self.outfit).flatten() }
}
