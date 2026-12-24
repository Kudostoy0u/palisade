//! The item table (pal_core::items) must give the answers that the number ranges and match tables gave before it, for all kinds of that time.
use pal_core::*;
use pal_sim::*;
#[test] fn the_table_answers_as_the_old_ranges_did() {
    use ItemKind::*;
    let mesh = ["pickaxe", "ar", "pump", "tac", "smg", "pistol", "sniper", "launcher", "grenade", "bandage", "medkit", "shield_small", "shield_big", "ammo_light", "ammo_medium", "ammo_heavy", "ammo_shells", "ammo_rockets", "res_wood", "res_brick", "res_metal", "build_plan",
        "tide_rod", "fish_sprat", "fish_dab", "fish_bream", "fish_brass", "fish_wireling", "fish_char", "fish_perch"];
    for (i, m) in mesh.iter().enumerate() {
        let k = ItemKind::ALL[i]; let n = i as u8; let fish = (23..=29).contains(&n);
        assert_eq!(k.mesh_name(), format!("gear/{m}")); assert_eq!(k.is_gun(), (1..=7).contains(&n), "{k:?}"); assert_eq!(k.is_ammo_or_res(), (13..=20).contains(&n), "{k:?}"); assert_eq!(k.is_fish(), fish);
        assert_eq!(k.is_consumable(), matches!(k, Bandage | Medkit | ShieldSmall | ShieldBig) || fish);
        let stack = match k { Bandage => 15, Medkit => 3, ShieldSmall => 6, ShieldBig => 3, Grenade => 6, FishSprat => 6, FishDab => 4, _ if fish => 3, _ if (13..=20).contains(&n) => 500, _ => 1 }; assert_eq!(stack_max(k), stack, "{k:?}");
        assert_eq!(bulk_index(k), match n { 13..=17 => Some((true, (n - 13) as usize)), 18..=20 => Some((false, (n - 18) as usize)), _ => None }, "{k:?}");
        let hold = match k { Pickaxe | TideRod => Hold::Pickaxe, Grenade => Hold::Throwable, BuildPlan => Hold::BuildPlan, AssaultRifle => Hold::Rifle, PumpShotgun | TacShotgun => Hold::Shotgun, Smg => Hold::Smg, Pistol => Hold::Pistol, Sniper => Hold::Sniper, Launcher => Hold::Launcher, _ if k.is_consumable() => Hold::Consumable, _ => Hold::Empty };
        assert_eq!(hold_of(k), hold, "{k:?}"); if let Some(g) = gun(k, Rarity::Common) { let ammo = match k { Smg | Pistol => 0, AssaultRifle => 1, Sniper => 2, PumpShotgun | TacShotgun => 3, _ => 4 }; assert_eq!((g.ammo, g.hold), (ammo, hold), "{k:?}"); assert_eq!(ammo_item(g.ammo) as u8, 13 + ammo as u8) }
    }
}
