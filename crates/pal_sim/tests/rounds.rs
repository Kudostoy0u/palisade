//! How much a gun holds and what lies beside it when it is found.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use ItemKind::*;

/// Magazine by type. A new gun belongs in here too.
const MAGS: [(ItemKind, u32); 19] = [(SawnOff, 2), (DrumLauncher, 6), (Revolver, 30), (HeavyPistol, 18), (HeavySniper, 1), (BurstRifle, 30), (AssaultRifle, 40), (BattleRifle, 40), (BullpupRifle, 30), (Smg, 40), (CompactSmg, 40), (Pistol, 18), (Minigun, 100), (PumpShotgun, 5), (TacShotgun, 8), (HeavyShotgun, 5), (CombatShotgun, 8), (Sniper, 1), (Launcher, 1)];

#[test] fn magazines_by_type() {
    println!("| gun | magazine | s of fire | body damage per magazine | reload s |\n|---|---|---|---|---|");
    for d in ITEMS.iter().filter(|d| d.class == ItemClass::Gun) {
        let g = gun(d.kind, d.rarity.0).unwrap(); let want = MAGS.iter().find(|m| m.0 == d.kind).unwrap_or_else(|| panic!("{:?} has no magazine in MAGS", d.kind)).1; assert_eq!((g.mag, d.mag), (want, want), "{:?}", d.kind);
        let c = gun(d.kind, Rarity::Common).unwrap(); let full = if c.shell_reload { c.reload * c.mag as f32 } else { c.reload };
        println!("| {:?} | {} | {:.1} | {:.0} | {} |", d.kind, c.mag, (c.mag - 1) as f32 / c.rate, c.mag as f32 * c.pellets as f32 * c.damage, if c.belt { "belt, none".into() } else { format!("{full:.1}") });
        assert_eq!(c.mag % c.burst.0.max(1), 0, "{:?}: the last burst of a magazine is cut short", d.kind);
    }
}
/// On the floor: a full magazine in the gun, two or three more beside it. Loose piles: light 60, medium 40, heavy 8, shells 10, rockets 2.
#[test] fn guns_on_the_floor_bring_their_ammunition() {
    let r = reg(); let mut w = world(&r, false); for k in 0..3000 { w.loot.push(LootSpot { pos: vec3((k % 60) as f32 * 8.0, Y, (k / 60) as f32 * 8.0), yaw: 0.0, kind: LootKind::Floor }) }
    let s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 5, bots: 1, ground_start: true }); let (mut guns, mut piles) = (0, [0; 5]); let mut beside = false;
    for (k, p) in s.pickups.iter().enumerate() {
        if let Some(g) = gun(p.stack.item, p.stack.rarity) { let a = s.pickups[k + 1].stack; guns += 1; beside = true; assert_eq!((p.stack.mag, a.item), (g.mag, ammo_item(g.ammo))); assert!(a.count == 2 * g.mag || a.count == 3 * g.mag, "{}: {}", g.name, a.count); continue }
        if let (Some((true, i)), false) = (bulk_index(p.stack.item), beside) { piles[i] += 1; assert_eq!(p.stack.count, [60, 40, 8, 10, 2][i], "{:?}", p.stack.item) }
        beside = false;
    }
    println!("{guns} guns with ammunition, loose piles {piles:?}"); assert!(guns > 1000 && piles.iter().all(|n| *n > 5), "{guns} {piles:?}");
}
#[test] fn a_bag_holds_about_six_magazines_of_each_kind() {
    let mut s = arena(&[Vec3::ZERO]);
    for k in 0..5 {
        s.actors[0].ammo[k] = AMMO_CAP[k] - 1; let left = s.give(0, Stack::new(ammo_item(k), Rarity::Common, 5));
        assert_eq!((s.actors[0].ammo[k], left.map(|l| l.count)), (AMMO_CAP[k], Some(4)), "{:?}", ammo_item(k));
    }
}

#[test]
fn rarity_changes_the_model_at_epic() {
    use Rarity::*;
    for (low, high) in [(Smg, CompactSmg), (PumpShotgun, HeavyShotgun), (AssaultRifle, BattleRifle), (Pistol, HeavyPistol), (BurstRifle, BullpupRifle)] {
        assert_eq!(low.def().rarity, (Common, Rare));
        assert_eq!(high.def().rarity, (Epic, Legendary));
        assert_ne!(low.mesh_name(), high.mesh_name());
        let a = gun(low, Rare).unwrap();
        let b = gun(high, Epic).unwrap();
        assert_eq!((a.name, a.auto, a.ammo, a.mag, a.burst), (b.name, b.auto, b.ammo, b.mag, b.burst));
        assert!(b.damage > a.damage && b.reload < a.reload);
    }
    assert!(!TacShotgun.def().ready);
    for k in [CombatShotgun, HeavySniper, Revolver] {
        assert!(k.def().ready);
        assert_eq!(k.def().rarity, (Epic, Legendary));
    }
    let thermal = gun(Revolver, Epic).unwrap();
    assert!(thermal.scoped && thermal.auto && thermal.ammo == 1 && thermal.hold == Hold::Rifle);
}

#[test]
fn snipers_reload_one_round_after_each_shot() {
    let mut times = Vec::new();
    for k in [Sniper, HeavySniper] {
        let mut s = arena(&[Vec3::ZERO, vec3(0., 0., 200.)]);
        arm_r(&mut s, 0, k, Rarity::Epic);
        run(&mut s, 60, |_, _, _| {});
        let reserve = s.actors[0].ammo[2];
        let ev = run(&mut s, 360, |_, t, i| {
            i[0].fire = true;
            i[0].fire_pressed = t == 0;
        });
        assert_eq!(count(&ev, |e| matches!(e, GameEvent::Shot { actor: 0, .. })), 1);
        assert_eq!(count(&ev, |e| matches!(e, GameEvent::ReloadEnd { actor: 0, .. })), 1);
        assert_eq!((s.actors[0].slots[0].unwrap().mag, s.actors[0].ammo[2]), (1, reserve - 1));
        times.push(gun(k, Rarity::Epic).unwrap().reload);
    }
    assert!(times[1] > times[0]);
}
