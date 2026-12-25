//! Item data tables: guns, explosives, consumables, stack sizes and display names.
use pal_core::*;

#[derive(Clone, Copy, Debug)]
pub struct GunStats { pub name: &'static str, pub hold: Hold, /// index into Actor::ammo
    pub ammo: usize, pub mag: u32, /// per pellet, before falloff
    pub damage: f32, pub head_mul: f32, /// per pellet against player pieces and world objects
    pub structure: f32, /// shots per second
    pub rate: f32, /// true = keeps firing while held; false = one shot per press (presses are buffered)
    pub auto: bool, pub pellets: u32, /// half-angles, radians
    pub base_spread: f32, pub ads_spread_mul: f32, pub bloom_per_shot: f32, pub bloom_max: f32, /// radians/s while firing; recovers ~6x faster once the trigger rests
    pub bloom_decay: f32, pub move_spread: f32, pub air_spread: f32, pub crouch_mul: f32,
    /// view kick per shot (pitch up, max random yaw), radians
    pub recoil: Vec2, /// seconds; per shell when shell_reload
    pub reload: f32, /// per-shell reload
    pub shell_reload: bool, pub equip: f32, /// damage falloff start/end metres and multiplier at end
    pub falloff: (f32, f32, f32), /// Some((speed, gravity)) = travelling projectile
    pub projectile: Option<(f32, f32)>, pub scoped: bool, pub ads_fov_mul: f32, /// rounds per pull and rounds/s inside the burst; `rate` stays the average over burst and pause
    pub burst: (u32, f32), /// seconds until the barrels are fast enough to fire, 0 = no spin-up
    pub spin: f32, /// fed from the bag without a magazine: never reloads
    pub belt: bool }

const BASE: GunStats = GunStats { name: "", hold: Hold::Rifle, ammo: 1, mag: 30, damage: 30.0, head_mul: 1.6, structure: 28.0, rate: 5.5, auto: true, pellets: 1,
    base_spread: 0.011, ads_spread_mul: 0.35, bloom_per_shot: 0.006, bloom_max: 0.032, bloom_decay: 0.014, move_spread: 0.012, air_spread: 0.028, crouch_mul: 0.75,
    recoil: Vec2::new(0.0095, 0.0035), reload: 2.2, shell_reload: false, equip: 0.30, falloff: (55.0, 130.0, 0.6), projectile: None, scoped: false, ads_fov_mul: 0.78, burst: (1, 0.0), spin: 0.0, belt: false };
const RIFLE: GunStats = GunStats { name: "Assault Rifle", mag: 40, ..BASE };
const PUMP: GunStats = GunStats { name: "Pump Shotgun", hold: Hold::Shotgun, auto: false, ammo: 3, mag: 5, damage: 10.0, head_mul: 1.75, structure: 6.0, rate: 0.95, pellets: 10,
    base_spread: 0.037, ads_spread_mul: 0.76, bloom_per_shot: 0.0, bloom_max: 0.0, bloom_decay: 1.0, move_spread: 0.003, air_spread: 0.006, crouch_mul: 0.92,
    recoil: Vec2::new(0.045, 0.010), reload: 0.62, shell_reload: true, equip: 0.42, falloff: (7.5, 26.0, 0.2375), ads_fov_mul: 0.85, ..BASE };
const COMBAT_SHOTGUN: GunStats = GunStats { name: "Combat Shotgun", mag: 8, damage: 9.6, head_mul: 1.5, structure: 4.0, rate: 2.4, pellets: 8, base_spread: 0.018, ads_spread_mul: 0.65,
    recoil: Vec2::new(0.024, 0.008), reload: 0.46, equip: 0.34, falloff: (11.0, 30.0, 0.15), ..PUMP };
const SMG: GunStats = GunStats { name: "SMG", hold: Hold::Smg, ammo: 0, mag: 40, damage: 17.0, structure: 15.0, rate: 11.0, base_spread: 0.018, ads_spread_mul: 0.6,
    bloom_per_shot: 0.0034, bloom_max: 0.030, bloom_decay: 0.012, move_spread: 0.007, air_spread: 0.016, recoil: Vec2::new(0.0052, 0.0035), reload: 1.9, equip: 0.24,
    falloff: (22.0, 60.0, 0.5), ads_fov_mul: 0.85, ..BASE };
const PISTOL: GunStats = GunStats { name: "Pistol", hold: Hold::Pistol, ammo: 0, mag: 18, damage: 24.0, head_mul: 1.8, structure: 20.0, rate: 6.0, auto: false,
    base_spread: 0.012, ads_spread_mul: 0.45, bloom_per_shot: 0.008, bloom_max: 0.036, bloom_decay: 0.016, move_spread: 0.007, air_spread: 0.018,
    recoil: Vec2::new(0.011, 0.004), reload: 1.4, equip: 0.18, falloff: (28.0, 75.0, 0.5), ads_fov_mul: 0.85, ..BASE };
// The gravity is not the real 9.8: with that the scope marks for 100 to 300 m stood within 44 px of the cross and could not be read (24 Dec).
const SNIPER: GunStats = GunStats { name: "Bolt-Action Sniper", hold: Hold::Sniper, ammo: 2, mag: 1, damage: 105.0, head_mul: 2.2, structure: 105.0, rate: 0.62, auto: false,
    base_spread: 0.045, ads_spread_mul: 0.0, bloom_per_shot: 0.0, bloom_max: 0.0, bloom_decay: 1.0, move_spread: 0.004, air_spread: 0.03, recoil: Vec2::new(0.06, 0.012),
    reload: 2.7, equip: 0.45, falloff: (1000.0, 1001.0, 1.0), projectile: Some((400.0, 26.0)), scoped: true, ads_fov_mul: 0.28, ..BASE };
const LAUNCHER: GunStats = GunStats { name: "Rocket Launcher", hold: Hold::Launcher, ammo: 4, mag: 1, damage: 100.0, head_mul: 1.0, structure: 500.0, rate: 0.8, auto: false,
    base_spread: 0.010, ads_spread_mul: 0.2, bloom_per_shot: 0.0, bloom_max: 0.0, bloom_decay: 1.0, move_spread: 0.006, air_spread: 0.02, recoil: Vec2::new(0.05, 0.01),
    reload: 2.8, equip: 0.45, falloff: (1000.0, 1001.0, 1.0), projectile: Some((42.0, 0.0)), ads_fov_mul: 0.78, ..BASE };

// Real gun types (docs/ART_BIBLE.md 7). Values are for Common like all others, although some start at Rare or Epic: +5 % damage per step brings them there.
const MINIGUN: GunStats = GunStats { hold: Hold::Hip, ammo: 0, mag: 100, damage: 14.5, head_mul: 1.4, structure: 26.0, rate: 16.0, base_spread: 0.024, ads_spread_mul: 0.7, bloom_per_shot: 0.0008, bloom_max: 0.014,
    bloom_decay: 0.010, move_spread: 0.016, air_spread: 0.05, recoil: Vec2::new(0.0022, 0.0022), reload: 4.0, equip: 0.55, falloff: (28.0, 75.0, 0.45), ads_fov_mul: 0.88, spin: 0.9, belt: true, ..BASE };
const HEAVY_SNIPER: GunStats = GunStats { damage: 125.0, structure: 400.0, rate: 0.55, recoil: Vec2::new(0.085, 0.016), reload: 3.4, equip: 0.55, ..SNIPER };
const BURST_RIFLE: GunStats = GunStats { damage: 28.0, head_mul: 1.6, rate: 5.6, mag: 30, bloom_per_shot: 0.0045, recoil: Vec2::new(0.0080, 0.0030), falloff: (55.0, 125.0, 0.6), burst: (3, 15.0), ..BASE };
// The former revolver index keeps the wire format and icon sheet stable.
const THERMAL: GunStats = GunStats { scoped: true, ads_fov_mul: 0.45, ads_spread_mul: 0.12, damage: 32.0, rate: 4.2,
    bloom_per_shot: 0.004, recoil: Vec2::new(0.007, 0.0025), falloff: (80.0, 170.0, 0.7), ..BASE };
/// Two barrels, 0.4 s apart, then both at once anew. Strong under 6 m, next to nothing from 14 m on.
const SAWN_OFF: GunStats = GunStats { mag: 2, damage: 7.8, pellets: 11, head_mul: 1.5, rate: 2.5, base_spread: 0.065, shell_reload: false, reload: 2.6, equip: 0.34, falloff: (4.0, 14.0, 0.15), recoil: Vec2::new(0.055, 0.014), ..PUMP };
/// Lobs charges that bounce (`bounces`); its damage is in `blast`. Loaded one by one.
const DRUM_LAUNCHER: GunStats = GunStats { mag: 6, damage: 70.0, structure: 180.0, rate: 1.2, recoil: Vec2::new(0.030, 0.008), shell_reload: true, reload: 0.6, equip: 0.45, projectile: Some((28.0, 14.0)), ..LAUNCHER };
/// Seconds from the shot until a charge of the drum launcher goes off.
pub(crate) const CHARGE_FUSE: f32 = 2.0;

/// Damage gain, fire-rate gain and cone tightening per rarity step.
/// Pump: 100 body in two hits at every rarity, and a Legendary headshot (199.5) still leaves a full 200 HP player standing. The tighter cone loses
/// fewer pellets, so a third shot is needed less often at every step: damage alone does not make up for a lost pellet before Rare.
/// Combat: three body shots with about three pellets to spare. Gains cadence, hardly damage: a headshot plus a body shot stays below 200 (199.7 at Legendary).
fn rarity_step(k: ItemKind) -> (f32, f32, f32) { match k { ItemKind::PumpShotgun | ItemKind::HeavyShotgun => (0.035, 0.0, 0.045), ItemKind::TacShotgun | ItemKind::CombatShotgun => (0.01, 0.05, 0.0), _ => (0.05, 0.0, 0.0) } }
/// None for non-guns. Each rarity step above Common adds damage (see `rarity_step`), 5 % structure damage and cuts reload time by 5 %.
pub fn gun(k: ItemKind, r: Rarity) -> Option<GunStats> {
    let d = k.def();
    use ItemKind::*;
    let mut g = match k {
        AssaultRifle | BattleRifle => RIFLE, PumpShotgun | HeavyShotgun => PUMP, TacShotgun | CombatShotgun => COMBAT_SHOTGUN,
        Smg | CompactSmg => SMG, Pistol | HeavyPistol => PISTOL, BullpupRifle | BurstRifle => BURST_RIFLE,
        Sniper => SNIPER, HeavySniper => HEAVY_SNIPER, Revolver => THERMAL, Minigun => MINIGUN,
        Launcher => LAUNCHER, SawnOff => SAWN_OFF, DrumLauncher => DRUM_LAUNCHER, _ => return None,
    };
    g.name = d.name; g.hold = d.hold; g.ammo = d.ammo.map_or(g.ammo, |a| a as usize);
    let s = r as u32 as f32;
    let (dmg, rate, cone) = rarity_step(k); g.damage *= 1.0 + dmg * s; g.rate *= 1.0 + rate * s; g.base_spread *= 1.0 - cone * s; g.structure *= 1.0 + 0.05 * s; g.reload *= 1.0 - 0.05 * s;
    Some(g)
}
pub fn item_name(k: ItemKind) -> &'static str { k.def().name }
impl GunStats {
    /// Damage multiplier at a distance.
    pub fn falloff_mul(&self, dist: f32) -> f32 { math::remap(dist, self.falloff.0, self.falloff.1, 1.0, self.falloff.2) }
    /// Current cone half-angle. `speed` is horizontal m/s. Single-bullet guns are pinpoint on a rested first shot.
    pub fn spread(&self, bloom: f32, ads: f32, speed: f32, air: bool, crouch: bool) -> f32 {
        if self.pellets == 1 && self.projectile.is_none() && bloom < 5e-4 && speed < 0.4 && !air { return 0.0 }
        let k = if crouch && !air { self.crouch_mul } else { 1.0 };
        let stance = self.base_spread + self.move_spread * math::saturate(speed / 7.0) + if air { self.air_spread } else { 0.0 };
        (stance + bloom) * k * math::lerp(1.0, self.ads_spread_mul, ads)
    }
}

/// Rifle rounds that fly and fall. They start on the line of the crosshair, so that the scope's marks are true, and leave a tracer; rockets do neither.
pub(crate) fn is_flying_round(item: ItemKind) -> bool { matches!(item, ItemKind::Sniper | ItemKind::HeavySniper) }
/// Flies in an arc, bounces, and ends by its fuse: everything thrown, and the charges of the drum launcher.
pub(crate) fn bounces(item: ItemKind) -> bool { item == ItemKind::DrumLauncher || item.class() == ItemClass::Throwable }
/// How fast it falls, m/s^2.
pub(crate) fn fall(item: ItemKind) -> f32 { if item == ItemKind::DrumLauncher { DRUM_LAUNCHER.projectile.map_or(21.0, |p| p.1) } else { 21.0 } }

/// How far below the line of sight a shot of `item` is after `metres` along that line: 0 for bullets that arrive at once, for rockets and for what is no gun.
/// The one source for scope marks and for holding over a target: the mark for a distance stands `atan(drop / metres)` below the centre of the picture.
///
/// Line of sight = the ray through the crosshair, and distances count from the shoulder point it starts at (`pal_move::aim`), which is where the camera stands
/// in the scope. The sniper's bullet starts on that very line, not at the muzzle, so there is no near zero: it is on the line at 0 m and below it from then on.
/// (Only with cover between shoulder and crosshair line does it start at the shoulder and fly towards the point under the crosshair.)
/// The fall is straight down. On a slope the mark is too low by one minus the cosine of the slope: 1.5 % of the drop at 10 degrees.
///
/// The same sum as `Sim::step_projectile`: every tick gravity changes the speed first, then the bullet flies one straight piece with the new speed. After n
/// ticks it has fallen g DT^2 n (n + 1) / 2, a little more than the 1/2 g t^2 of the books (5 cm at 100 m, 16 cm at 300 m).
pub fn drop(item: ItemKind, metres: f32) -> f32 {
    let Some((speed, gravity)) = gun(item, Rarity::Common).filter(|_| is_flying_round(item)).and_then(|g| g.projectile) else { return 0.0 };
    let ticks = metres.max(0.0) / (speed * crate::DT); let whole = ticks.floor();
    gravity * crate::DT * crate::DT * (whole + 1.0) * (whole * 0.5 + (ticks - whole))
}

/// Radial explosion data. Damage is full inside `core` metres and falls linearly to `edge` at `radius`.
#[derive(Clone, Copy, Debug)]
pub struct Blast { pub radius: f32, pub core: f32, pub damage: f32, pub edge: f32, pub structure: f32, /// m/s given to a body at the centre
    pub push: f32 }
pub fn blast(k: ItemKind, r: Rarity) -> Option<Blast> {
    let m = 1.0 + 0.05 * r as u32 as f32;
    match k { ItemKind::Launcher => Some(Blast { radius: 4.6, core: 1.2, damage: 100.0 * m, edge: 30.0, structure: 500.0 * m, push: 7.0 }),
        ItemKind::DrumLauncher => Some(Blast { radius: 4.0, core: 1.0, damage: 70.0 * m, edge: 15.0, structure: 180.0 * m, push: 6.0 }),
        ItemKind::Grenade => Some(Blast { radius: 5.2, core: 1.4, damage: 95.0, edge: 20.0, structure: 375.0, push: 7.0 }),
        ItemKind::ShockwaveGrenade => Some(Blast { radius: 7.0, core: 3.0, damage: 0.0, edge: 0.0, structure: 0.0, push: 40.0 }), _ => None }
}
impl Blast { pub fn at(&self, d: f32) -> f32 { if d > self.radius { 0.0 } else { math::remap(d, self.core, self.radius, self.damage, self.edge) } } }

#[derive(Clone, Copy, Debug)]
pub struct Consumable { pub time: f32, pub amount: f32, /// cannot raise the vital above this
    pub cap: f32, pub shield: bool }
pub fn consumable(k: ItemKind) -> Option<Consumable> {
    let c = |time, amount, cap, shield| Some(Consumable { time, amount, cap, shield });
    match k { ItemKind::Bandage => c(3.0, 15.0, 75.0, false), ItemKind::Medkit => c(8.0, 100.0, 100.0, false), ItemKind::ShieldSmall => c(2.0, 25.0, 50.0, true), ItemKind::ShieldBig => c(4.5, 50.0, 100.0, true),
        ItemKind::FishSprat => c(1.0, 10.0, 100.0, false), ItemKind::FishDab => c(1.5, 20.0, 100.0, false), ItemKind::FishBream => c(2.0, 40.0, 100.0, false), ItemKind::FishBrass => c(1.5, 25.0, 100.0, true),
        ItemKind::FishWireling => c(1.0, 5.0, 100.0, false), ItemKind::FishChar => c(1.5, 15.0, 100.0, false), ItemKind::FishPerch => c(1.5, 15.0, 100.0, true), _ => None }
}
/// Eaten for the effect that pal_sandbox gives on `ConsumeEnd`, so also with full health or shield.
pub fn has_effect(k: ItemKind) -> bool { matches!(k, ItemKind::FishWireling | ItemKind::FishChar | ItemKind::FishPerch) }
pub fn stack_max(k: ItemKind) -> u32 { k.def().stack }
pub fn ammo_item(i: usize) -> ItemKind { use ItemKind::*; [AmmoLight, AmmoMedium, AmmoHeavy, AmmoShells, AmmoRockets][i.min(4)] }
pub fn res_item(r: Resource) -> ItemKind { [ItemKind::Wood, ItemKind::Brick, ItemKind::Metal][r as usize] }
/// Some((true, i)) = ammo[i]; Some((false, i)) = res[i].
pub fn bulk_index(k: ItemKind) -> Option<(bool, usize)> {
    match k.class() { ItemClass::Ammo => Some((true, (k as usize).wrapping_sub(ItemKind::AmmoLight as usize).min(4))), ItemClass::Material => Some((false, (k as usize).wrapping_sub(ItemKind::Wood as usize).min(2))), _ => None }
}
pub fn hold_of(k: ItemKind) -> Hold { k.def().hold }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn table_matches_design_targets() {
        let g = |k| gun(k, Rarity::Common).unwrap();
        // limit: magazine 40, was 30, QA yes
        assert_eq!((g(ItemKind::AssaultRifle).damage, g(ItemKind::AssaultRifle).rate, g(ItemKind::AssaultRifle).mag), (30.0, 5.5, 40));
        assert!((g(ItemKind::PumpShotgun).damage * g(ItemKind::PumpShotgun).pellets as f32 - 100.0).abs() < 0.01);
        // limit: magazine 40, was 30, QA yes
        assert_eq!((g(ItemKind::Smg).damage, g(ItemKind::Smg).rate, g(ItemKind::Smg).mag), (17.0, 11.0, 40));
        assert_eq!((g(ItemKind::Pistol).damage, g(ItemKind::Pistol).rate), (24.0, 6.0));
        assert!(g(ItemKind::Sniper).damage > 100.0 && g(ItemKind::Sniper).projectile.is_some());
        for k in ItemKind::ALL { assert_eq!(k.is_gun(), gun(k, Rarity::Common).is_some()); assert!(!item_name(k).is_empty()); assert_eq!(k.is_ammo_or_res(), bulk_index(k).is_some()); assert_eq!(k.is_consumable(), consumable(k).is_some()); }
    }
    #[test] fn rarity_scales_damage_and_reload() {
        let (a, b) = (gun(ItemKind::AssaultRifle, Rarity::Common).unwrap(), gun(ItemKind::AssaultRifle, Rarity::Legendary).unwrap());
        assert!((b.damage - 36.0).abs() < 1e-3 && b.reload < a.reload * 0.81);
    }
    #[test] fn shotgun_roles_and_falloff() {
        const ALL: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];
        for (s, r) in ALL.into_iter().enumerate() {
            let body = |k: ItemKind, d: f32| { let g = gun(k, r).unwrap(); g.damage * g.pellets as f32 * g.falloff_mul(d) }; let s = s as f32;
            assert!(body(ItemKind::PumpShotgun, 5.0) >= 99.99 && body(ItemKind::PumpShotgun, 5.0) * 1.75 < 200.0, "two body hits, never one headshot");
            let ttk = |k: ItemKind| { let g = gun(k, r).unwrap(); ((200.0 / body(k, 5.0)).ceil() - 1.0) / g.rate }; let (t, m) = (ttk(ItemKind::CombatShotgun), ttk(ItemKind::Smg)); assert!(t < m && t > m * 0.75, "{r:?} combat {t} smg {m}");
            let combat = gun(ItemKind::CombatShotgun, r).unwrap(); assert!(body(ItemKind::CombatShotgun, 5.0) * (1.0 + combat.head_mul) < 200.0 && body(ItemKind::CombatShotgun, 5.0) * 3.0 - 2.0 * combat.damage >= 200.0, "{r:?} combat: three shots, two lost pellets allowed");
            assert!(combat.base_spread < gun(ItemKind::PumpShotgun, r).unwrap().base_spread); if s > 0.0 { assert!(gun(ItemKind::PumpShotgun, r).unwrap().base_spread < gun(ItemKind::PumpShotgun, ALL[s as usize - 1]).unwrap().base_spread) }
            // The combat shotgun retains a useful mid-range pattern. Preserve its long-range floor.
            assert!(combat.falloff_mul(20.0) > 0.55 && combat.falloff_mul(30.0) <= 0.151);
            assert!(combat.spread(0.,1.,0.,false,false) * 20.0 < 0.34);
            for d in [15.0, 18.0, 22.0, 26.0, 40.0] { let old = |b: f32, rate: f32, a, z| b * (1.0 + 0.05 * s) * rate * math::remap(d, a, z, 1.0, 0.25); let now = |k| body(k, d) * gun(k, r).unwrap().rate;
                assert!(now(ItemKind::PumpShotgun) <= old(95.0, 0.95, 9.0, 26.0) + 0.05 && (d < 30.0 || now(ItemKind::CombatShotgun) <= old(68.0, 1.7, 8.0, 24.0) + 0.05), "{r:?} {d} m: pump {} combat {}", now(ItemKind::PumpShotgun), now(ItemKind::CombatShotgun)); }
        }
    }
    #[test] fn spread_modifiers() {
        let g = gun(ItemKind::AssaultRifle, Rarity::Common).unwrap();
        assert_eq!(g.spread(0.0, 0.0, 0.0, false, false), 0.0);
        let hip = g.spread(0.01, 0.0, 0.0, false, false);
        assert!(hip > 0.0 && g.spread(0.01, 1.0, 0.0, false, false) < hip && g.spread(0.01, 0.0, 0.0, false, true) < hip);
        assert!(g.spread(0.01, 0.0, 5.6, false, false) > hip && g.spread(0.01, 0.0, 0.0, true, false) > hip);
        assert!((g.falloff_mul(10.0) - 1.0).abs() < 1e-6 && (g.falloff_mul(500.0) - 0.6).abs() < 1e-6);
    }
    #[test] fn blast_falls_off() { let b = blast(ItemKind::Launcher, Rarity::Common).unwrap(); assert_eq!(b.at(0.0), 100.0); assert!(b.at(3.0) < 100.0 && b.at(3.0) > 30.0); assert_eq!(b.at(9.0), 0.0); }
}
