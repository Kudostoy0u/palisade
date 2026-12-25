//! One row per [`ItemKind`]: everything the crates have to agree on about an item. Numbers that only matter while firing are in `pal_sim::weapons`.
//!
//! **A new item:** 1. append the variant to `ItemKind` and raise `ITEM_KINDS`; 2. append its row here, `ready: false`; 3. guns: its `GunStats` in pal_sim;
//! 4. its mesh under `mesh`, pal_gear. It then works everywhere with the sound, effects, picture pose and camera of the item in `like`. Give it its own in
//! pal_audio, pal_fx, pal_app (`item_icons`, `feel`), then set `ready: true`: the completeness tests of those crates fail for a ready item that still
//! borrows, and loot tables only hand out ready items.
//! Order is data (icon sheet, saved games): append only, never sort.
use crate::game::{Hold, ItemKind, Rarity, ITEM_KINDS};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum ItemClass { /// pickaxe, fishing rod
    Tool, Gun, /// leaves the hand on `fire`; pal_sim throws it
    Throwable, /// carried thing with rules of its own in a feature crate: pal_sim does nothing on `fire`
    Gadget, Heal, /// caught, then eaten like a `Heal`
    Fish, Ammo, Material, Plan }
/// What a bot sees in an item. A second item of the same role is worth much less to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum BotRole { Close, Mid, Long, Blast, Shield, Health, /// movement, cover: not worth a gun's slot
    Escape, None }
/// `range` = distance at which it is best, metres. Worth of a stack = `worth` + `per_rarity` x step + `per_count` x count (counted up to `count_cap`).
#[derive(Clone, Copy, Debug)]
pub struct BotRule { pub role: BotRole, pub range: f32, pub worth: f32, pub per_rarity: f32, pub per_count: f32, pub count_cap: u32 }
#[derive(Clone, Copy, Debug)]
pub struct ItemDef {
    pub kind: ItemKind, /// what the player reads: the plain type, no maker and no model name
    pub name: &'static str, /// registered by pal_gear, origin at the right palm, muzzle towards -Z
    pub mesh: &'static str,
    pub class: ItemClass, pub hold: Hold, /// guns: index into `Actor::ammo` (light, medium, heavy, shells, rockets)
    pub ammo: Option<u8>, /// most of it in one slot (or in the bag for ammo and materials)
    pub stack: u32, /// lowest and highest rarity it is found in
    pub rarity: (Rarity, Rarity), /// relative share on the floor, in lockers and in supply crates, within its group: guns, or healing and thrown things. 0 = never
    pub odds: [f32; 3], /// how many lie together when found
    pub found: u32, /// gadgets: uses in it when found (`Stack::mag`); guns take theirs from `GunStats::mag`
    pub charges: u32, /// guns: rounds in a full magazine, the same as `GunStats::mag` (tested in pal_sim); others 0
    pub mag: u32, /// fed from a belt: never reloads; show magazine and reserve as one number
    pub belt: bool, pub bot: BotRule, /// whose sound, effects, picture pose and camera it uses where it has none of its own yet; itself when it is complete
    pub like: ItemKind, /// finished: may be handed out as loot
    pub ready: bool,
}
use {ItemClass::*, ItemKind as K, Rarity::*};
const NO_BOT: BotRule = BotRule { role: BotRole::None, range: 1.4, worth: 0.0, per_rarity: 0.0, per_count: 0.0, count_cap: 0 };
const fn bot(role: BotRole, range: f32, worth: f32, per_rarity: f32) -> BotRule { BotRule { role, range, worth, per_rarity, ..NO_BOT } }
const fn pile(role: BotRole, worth: f32, per_count: f32, count_cap: u32) -> BotRule { BotRule { role, worth, per_count, count_cap, ..NO_BOT } }
const fn def(kind: K, name: &'static str, mesh: &'static str, class: ItemClass, hold: Hold) -> ItemDef { ItemDef { kind, name, mesh, class, hold, ammo: None, stack: 1, rarity: (Common, Common), odds: [0.0; 3], found: 1, charges: 0, mag: 0, belt: false, bot: NO_BOT, like: kind, ready: true } }
const fn rounds(k: K) -> u32 { match k {
    K::AssaultRifle | K::BattleRifle | K::Smg | K::CompactSmg => 40,
    K::BurstRifle | K::BullpupRifle | K::Revolver => 30,
    K::Pistol | K::HeavyPistol => 18, K::PumpShotgun | K::HeavyShotgun => 5,
    K::TacShotgun | K::CombatShotgun => 8, K::Sniper | K::HeavySniper | K::Launcher => 1,
    K::Minigun => 100, K::SawnOff => 2, K::DrumLauncher => 6, _ => 0,
} }
#[allow(clippy::too_many_arguments)]
const fn gun(kind: K, name: &'static str, mesh: &'static str, hold: Hold, ammo: u8, rarity: (Rarity, Rarity), odds: [f32; 3], bot: BotRule) -> ItemDef { ItemDef { ammo: Some(ammo), rarity, odds, bot, mag: rounds(kind), belt: matches!(kind, K::Minigun), ..def(kind, name, mesh, Gun, hold) } }
#[allow(clippy::too_many_arguments)]
const fn some(kind: K, name: &'static str, mesh: &'static str, class: ItemClass, hold: Hold, stack: u32, found: u32, rarity: Rarity, odds: [f32; 3], bot: BotRule) -> ItemDef { ItemDef { stack, found, rarity: (rarity, rarity), odds, bot, ..def(kind, name, mesh, class, hold) } }
const fn bulk(kind: K, name: &'static str, mesh: &'static str, class: ItemClass) -> ItemDef { ItemDef { stack: 500, ..def(kind, name, mesh, class, Hold::Empty) } }
const fn fish(kind: K, name: &'static str, mesh: &'static str, stack: u32) -> ItemDef { ItemDef { stack, ..def(kind, name, mesh, Fish, Hold::Consumable) } }
/// Not finished: exists in the game and in cheats, but no loot table hands it out.
const fn wip(d: ItemDef, like: K) -> ItemDef { ItemDef { ready: false, like, ..d } }

const LOW: (Rarity, Rarity) = (Common, Rare);
const HIGH: (Rarity, Rarity) = (Epic, Legendary);
/// Indexed by `ItemKind as usize`.
pub const ITEMS: [ItemDef; ITEM_KINDS] = [
    def(K::Pickaxe, "Salvage Pick", "gear/pickaxe", Tool, Hold::Pickaxe),
    gun(K::AssaultRifle, "Assault Rifle", "gear/ar", Hold::Rifle, 1, LOW, [20.0, 20.0, 22.0], bot(BotRole::Mid, 24.0, 62.0, 8.0)),
    gun(K::PumpShotgun, "Pump Shotgun", "gear/pump", Hold::Shotgun, 3, LOW, [18.0, 18.0, 18.0], bot(BotRole::Close, 4.5, 58.0, 8.0)),
    // Keep the old index for saved data only.
    wip(gun(K::TacShotgun, "Combat Shotgun", "gear/tac", Hold::Shotgun, 3, HIGH, [0.0; 3], bot(BotRole::Close, 7.0, 58.0, 8.0)), K::CombatShotgun),
    gun(K::Smg, "SMG", "gear/smg", Hold::Smg, 0, LOW, [21.0, 21.0, 15.0], bot(BotRole::Mid, 9.0, 50.0, 8.0)),
    gun(K::Pistol, "Pistol", "gear/pistol", Hold::Pistol, 0, LOW, [14.0, 14.0, 0.0], bot(BotRole::Mid, 13.0, 24.0, 6.0)),
    gun(K::Sniper, "Bolt-Action Sniper", "gear/sniper", Hold::Sniper, 2, (Rare, Legendary), [7.0, 7.0, 18.0], bot(BotRole::Long, 75.0, 34.0, 6.0)),
    gun(K::Launcher, "Rocket Launcher", "gear/launcher", Hold::Launcher, 4, (Rare, Legendary), [3.0, 3.0, 14.0], bot(BotRole::Blast, 22.0, 26.0, 6.0)),
    some(K::Grenade, "Frag Grenade", "gear/grenade", Throwable, Hold::Throwable, 6, 3, Common, [14.0, 14.0, 0.0], pile(BotRole::Blast, 20.0, 4.0, 6)),
    some(K::Bandage, "Bandages", "gear/bandage", Heal, Hold::Consumable, 15, 5, Common, [27.0, 27.0, 0.0], pile(BotRole::Health, 13.0, 1.6, 15)),
    some(K::Medkit, "Medkit", "gear/medkit", Heal, Hold::Consumable, 3, 1, Uncommon, [14.0, 14.0, 0.0], pile(BotRole::Health, 30.0, 7.0, 500)),
    some(K::ShieldSmall, "Charge Cell", "gear/shield_small", Heal, Hold::Consumable, 6, 3, Uncommon, [28.0, 28.0, 0.0], pile(BotRole::Shield, 26.0, 6.0, 6)),
    some(K::ShieldBig, "Heavy Charge Cell", "gear/shield_big", Heal, Hold::Consumable, 3, 1, Rare, [17.0, 17.0, 0.0], pile(BotRole::Shield, 34.0, 9.0, 500)),
    bulk(K::AmmoLight, "Light Rounds", "gear/ammo_light", Ammo), bulk(K::AmmoMedium, "Medium Rounds", "gear/ammo_medium", Ammo), bulk(K::AmmoHeavy, "Heavy Rounds", "gear/ammo_heavy", Ammo),
    bulk(K::AmmoShells, "Shells", "gear/ammo_shells", Ammo), bulk(K::AmmoRockets, "Rockets", "gear/ammo_rockets", Ammo),
    bulk(K::Wood, "Timber", "gear/res_wood", Material), bulk(K::Brick, "Brick", "gear/res_brick", Material), bulk(K::Metal, "Metal", "gear/res_metal", Material),
    def(K::BuildPlan, "Building Plan", "gear/build_plan", Plan, Hold::BuildPlan),
    // fishing: pal_sandbox hands these out, no loot table does
    def(K::TideRod, "Tide Rod", "gear/tide_rod", Tool, Hold::Pickaxe),
    fish(K::FishSprat, "Tidy Sprat", "gear/fish_sprat", 6), fish(K::FishDab, "Lantern Dab", "gear/fish_dab", 4), fish(K::FishBream, "Saltback Bream", "gear/fish_bream", 3), fish(K::FishBrass, "Brasscheek", "gear/fish_brass", 3),
    fish(K::FishWireling, "Wireling", "gear/fish_wireling", 3), fish(K::FishChar, "Squall Char", "gear/fish_char", 3), fish(K::FishPerch, "Glass Perch", "gear/fish_perch", 3),
    // real gun types (docs/ART_BIBLE.md 7), appended group by group
    gun(K::BattleRifle, "Assault Rifle", "gear/battle_rifle", Hold::Rifle, 1, HIGH, [16.0, 16.0, 19.0], bot(BotRole::Mid, 24.0, 62.0, 8.0)),
    gun(K::Minigun, "Minigun", "gear/minigun", Hold::Hip, 0, HIGH, [12.0, 13.0, 15.0], bot(BotRole::Mid, 18.0, 44.0, 6.0)),
    gun(K::HeavyShotgun, "Pump Shotgun", "gear/heavy_shotgun", Hold::Shotgun, 3, HIGH, [4.5, 4.5, 11.5], bot(BotRole::Close, 4.5, 58.0, 8.0)),
    gun(K::BullpupRifle, "Burst Rifle", "gear/bullpup_rifle", Hold::Rifle, 1, HIGH, [3.3, 3.3, 13.0], bot(BotRole::Mid, 28.0, 58.0, 8.0)),
    gun(K::CompactSmg, "SMG", "gear/compact_smg", Hold::Smg, 0, HIGH, [3.8, 3.8, 13.0], bot(BotRole::Mid, 9.0, 50.0, 8.0)),
    gun(K::CombatShotgun, "Combat Shotgun", "gear/combat_shotgun", Hold::Shotgun, 3, HIGH, [6.0, 6.0, 14.0], bot(BotRole::Close, 7.0, 58.0, 8.0)),
    some(K::ShockwaveGrenade, "Shockwave Grenade", "gear/shockwave", Throwable, Hold::Throwable, 6, 2, Epic, [5.0, 6.0, 0.0], pile(BotRole::Escape, 14.0, 3.0, 6)),
    // rules in pal_sandbox: the grappler's `Stack::mag` counts down, pads stack in `count`
    ItemDef { rarity: HIGH, odds: [4.0, 5.0, 0.0], charges: 8, bot: bot(BotRole::Escape, 1.4, 20.0, 4.0), ..def(K::Grappler, "Grappler", "gear/grappler", Gadget, Hold::Rifle) },
    some(K::LaunchPad, "Launch Pad", "gear/launch_pad_folded", Gadget, Hold::Throwable, 2, 1, Epic, [3.0, 5.0, 0.0], pile(BotRole::Escape, 16.0, 3.0, 2)),
    gun(K::HeavyPistol, "Pistol", "gear/heavy_pistol", Hold::Pistol, 0, HIGH, [4.0, 4.0, 7.0], bot(BotRole::Mid, 13.0, 24.0, 6.0)),
    gun(K::HeavySniper, "Heavy Sniper Rifle", "gear/heavy_sniper", Hold::Sniper, 2, HIGH, [2.0, 2.0, 9.0], bot(BotRole::Long, 90.0, 38.0, 6.0)),
    gun(K::BurstRifle, "Burst Rifle", "gear/burst_rifle", Hold::Rifle, 1, LOW, [10.0, 10.0, 0.0], bot(BotRole::Mid, 28.0, 58.0, 8.0)),
    gun(K::Revolver, "Thermal AR", "gear/revolver", Hold::Rifle, 1, HIGH, [5.0, 5.0, 10.0], bot(BotRole::Mid, 50.0, 62.0, 8.0)),
    // shares are drafts. No rarity above Epic for the double barrel: one shot to the body stays under 100, both together under 200 (Head of play)
    wip(gun(K::SawnOff, "Double Barrel", "gear/sawn_off", Hold::Shotgun, 3, (Rare, Epic), [5.0, 5.0, 8.0], bot(BotRole::Close, 3.0, 50.0, 8.0)), K::PumpShotgun),
    wip(gun(K::DrumLauncher, "Grenade Launcher", "gear/drum_launcher", Hold::Launcher, 4, HIGH, [2.0, 2.0, 9.0], bot(BotRole::Blast, 18.0, 28.0, 6.0)), K::Launcher),
    some(K::SpikeTrap, "Spike Trap", "gear/spike_trap", Gadget, Hold::Throwable, 4, 2, Rare, [6.0, 7.0, 0.0], bot(BotRole::None, 0.0, 0.0, 0.0)),
];

impl ItemKind {
    pub fn def(self) -> &'static ItemDef { &ITEMS[self as usize] }
    pub fn class(self) -> ItemClass { self.def().class }
    /// The older item whose sound, effect, picture pose or camera this one borrows; `None` when it is complete.
    pub fn borrows(self) -> Option<ItemKind> { let l = self.def().like; (l != self).then_some(l) }
    pub fn is_shotgun(self) -> bool { self.def().hold == Hold::Shotgun }
}
impl Rarity { pub const ALL: [Rarity; 5] = [Common, Uncommon, Rare, Epic, Legendary]; }
impl ItemDef { pub fn worth(&self, r: Rarity, count: u32) -> f32 { let b = &self.bot; b.worth + b.per_rarity * r as u8 as f32 + b.per_count * count.min(b.count_cap) as f32 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rows_follow_the_enum_and_make_sense() {
        let mut meshes = std::collections::HashSet::new();
        for (i, d) in ITEMS.iter().enumerate() {
            assert_eq!(d.kind as usize, i, "row {i} is {:?}: rows stand in the order of ItemKind", d.kind); assert_eq!(ItemKind::ALL[i], d.kind);
            assert!(!d.name.is_empty() && d.name.len() <= 20 && d.mesh.starts_with("gear/") && meshes.insert(d.mesh), "{:?}: name, or mesh used twice", d.kind);
            assert!(d.rarity.0 <= d.rarity.1 && d.stack >= 1 && d.found <= d.stack && d.odds.iter().all(|o| *o >= 0.0), "{:?}", d.kind);
            assert_eq!(d.class == Gun, d.ammo.is_some(), "{:?}: guns and only guns have ammunition", d.kind);
            if d.class == Gun { assert!(d.bot.role != BotRole::None && d.bot.worth > 0.0 && d.stack == 1, "{:?}: a bot has to know what it is for", d.kind) }
            assert!(!d.ready || d.like == d.kind, "{:?} is ready but still borrows from {:?}", d.kind, d.like);
            assert!(d.like.def().ready, "{:?} borrows from something unfinished", d.kind);
        }
    }
}
