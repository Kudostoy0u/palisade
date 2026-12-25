//! Where bullets go and when they arrive: the scope marks of the sniper are true (`drop`), and every other gun but the launcher hits in the tick of the shot.
mod common;
use common::*;
use pal_core::{mesh::bbox, *};
use pal_sim::*;
use std::sync::Arc;
use GameEvent as E;

/// Half the side of the square target plate: 20 x 20 cm.
const HALF: f32 = 0.1;
/// Player 0 with a sniper on the plain, and one plate `dist` metres down -Z whose middle is `rise` metres above the shoulder point.
fn plate(dist: f32, rise: f32) -> (Sim, Vec3) {
    let mut r = reg(); let s = vec3(HALF * 2.0, HALF * 2.0, 0.1); r.add("plate", bbox(s, 0.0, 1), vec![Shape::boxy(Vec3::ZERO, s)]);
    let at = vec3(pal_move::shoulder_offset(false).0, Y + pal_move::shoulder_offset(false).1 + rise, -dist);
    let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("plate"), pos: at, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Metal, solid: true });
    let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s.events.clear();
    for (a, z) in s.actors.iter_mut().zip([0.0, 60.0]) { a.mv = pal_move::MoveState::spawn(vec3(0.0, Y, z), 0.0, MoveMode::Ground); a.mv.grounded = true; }
    arm(&mut s, 0, ItemKind::Sniper); (s, at)
}
/// Puts the scope's mark for `mark` metres on the plate, as a player does, and fires once. Returns where the plate was hit.
fn shoot(dist: f32, rise: f32, mark: f32) -> Option<Vec3> {
    let (mut s, at) = plate(dist, rise); let below = (drop(ItemKind::Sniper, mark) / mark).atan();
    let ev = run(&mut s, 160, |s, t, i| { let (y, p) = aim_angles_in(&s.actors[0].mv, 1.0, at, &s.phys); let k = s.actors[0].recoil;
        i[0].yaw = y - k.y; i[0].pitch = p + below - k.x; i[0].ads = true; i[0].fire = t == 90; });
    assert_eq!(count(&ev, |e| matches!(e, E::Shot { actor: 0, .. })), 1);
    ev.iter().find_map(|e| match e { E::Impact { pos, .. } if pos.distance(at) < 0.25 => Some(*pos - at), _ => None })
}
#[test] fn scope_marks_are_true() {
    println!("| distance | mark below the centre | drop | impact beside the middle of the plate |\n|---|---|---|---|");
    for d in [100.0f32, 150.0, 200.0, 250.0, 300.0] {
        let fall = drop(ItemKind::Sniper, d); let hit = shoot(d, 0.0, d).unwrap_or_else(|| panic!("{d} m: the mark misses"));
        println!("| {d} m | {:.3} mrad | {fall:.3} m | {:.1} cm across, {:.1} cm up |", (fall / d).atan() * 1000.0, hit.x * 100.0, hit.y * 100.0);
        assert!(hit.x.abs() < 0.03 && hit.y.abs() < 0.03, "{d} m: {hit}");
        for wrong in [d - 50.0, d + 50.0] { assert!(shoot(d, 0.0, wrong).is_none(), "{d} m hit with the mark for {wrong} m: the plate proves nothing") }
    }
}
/// Uphill the mark is a little too low (see `drop`): still on the plate at 10 degrees and 200 m.
#[test] fn scope_marks_hold_on_a_slope() { let (len, a) = (200.0f32, 10f32.to_radians()); let hit = shoot(len * a.cos(), len * a.sin(), len).expect("missed uphill"); println!("10 degrees uphill, 200 m: {:.1} cm up", hit.y * 100.0); }
/// The same against somebody who stands there: the mark on the middle of the body, one shot, and the round arrives where the mark was.
#[test] fn marks_hit_a_standing_target() {
    for kind in [ItemKind::Sniper, ItemKind::HeavySniper] { for d in [100.0f32, 200.0, 300.0] {
        let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -d)]); arm(&mut s, 0, kind); let at = s.actors[1].center(); let below = (drop(kind, d) / d).atan();
        let ev = run(&mut s, 200, |s, t, i| { let (y, p) = aim_angles_in(&s.actors[0].mv, 1.0, at, &s.phys); let k = s.actors[0].recoil;
            i[0].yaw = y - k.y; i[0].pitch = p + below - k.x; i[0].ads = true; i[0].fire = t == 90; });
        assert_eq!(count(&ev, |e| matches!(e, E::Shot { actor: 0, .. })), 1);
        let hit = ev.iter().find_map(|e| match e { E::Damage { target: 1, by: Some(0), pos, .. } => Some(*pos - at), _ => None }).unwrap_or_else(|| panic!("{kind:?} {d} m: missed"));
        println!("{kind:?} {d} m: {:.1} cm across, {:.1} cm up from the mark", hit.x * 100.0, hit.y * 100.0);
        assert!(hit.with_z(0.0).length() <= 0.15, "{kind:?} {d} m: {hit}");
    } }
}
#[test] fn drop_is_zero_for_what_does_not_fall() {
    for k in ItemKind::ALL { for m in [0.0, 50.0, 300.0, -5.0, f32::NAN] { let d = drop(k, m); if matches!(k, ItemKind::Sniper | ItemKind::HeavySniper) && m > 0.0 { assert!(d > 0.0) } else { assert_eq!(d, 0.0, "{k:?} {m}") } } }
    let (v, g) = gun(ItemKind::Sniper, Rarity::Common).and_then(|g| g.projectile).expect("the sniper's round flies");
    // limit: g x d / v², the true value, plus 3 mm, QA yes
    let mut last = 0.0; for m in 1..=600 { let m = m as f32; let d = drop(ItemKind::Sniper, m); assert!(d > last && d - last < g * m / (v * v) + 0.003, "{m} m"); last = d }
}

/// One trigger pull at a still player. Returns (ticks from the tick of the shot to the first damage, the same to the first impact).
fn arrival(k: ItemKind, r: Rarity, dist: f32) -> (Option<usize>, Option<usize>) {
    let over = (drop(k, dist) / dist).atan(); // held over by the mark, for rounds that fall
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -dist), vec3(300.0, 0.0, 300.0)]); arm_r(&mut s, 0, k, r); run(&mut s, 60, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].pitch += over; i[0].ads = true });
    let (mut shot, mut hurt, mut mark) = (None, None, None);
    for t in 0..240 {
        // the barrels of the minigun turn first, so the trigger is held until the shot
        let ev = run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].pitch += over; i[0].ads = true; i[0].fire = shot.is_none(); i[0].fire_pressed = t == 0 });
        let from = if shot.is_none() { let at = ev.iter().position(|e| matches!(e, E::Shot { actor: 0, .. })); if at.is_some() { shot = Some(t) } at } else { Some(0) }; let (Some(from), Some(fired)) = (from, shot) else { continue };
        for e in &ev[from..] { match e { E::Damage { target: 1, by: Some(0), amount, .. } if *amount > 0.0 => { hurt.get_or_insert(t - fired); } E::Impact { .. } | E::Explosion { .. } => { mark.get_or_insert(t - fired); } _ => {} } }
        if hurt.is_some() && mark.is_some() { break }
    }
    assert!(shot.is_some(), "{k:?} never fired"); (hurt, mark)
}
/// The order of O11: everything but the snipers and the two launchers is hitscan. Measured on events, not read from the table.
#[test] fn every_gun_but_two_hits_in_the_tick_of_the_shot() {
    println!("| gun | rarity | distance | ticks to damage | ticks to impact |\n|---|---|---|---|---|"); let mut guns = 0;
    for d in ITEMS.iter().filter(|d| d.class == ItemClass::Gun) { guns += 1; for r in [d.rarity.0, d.rarity.1] { for dist in if d.kind == ItemKind::DrumLauncher { [4.0, 6.0] } else if d.kind == ItemKind::SawnOff { [6.0, 10.0] } else if d.kind.is_shotgun() { [10.0, 15.0] } else { [10.0, 120.0] } {
        let (hurt, mark) = arrival(d.kind, r, dist); println!("| {:?} | {r:?} | {dist} m | {hurt:?} | {mark:?} |", d.kind);
        let (hurt, mark) = (hurt.unwrap_or_else(|| panic!("{:?} at {dist} m does no damage", d.kind)), mark.unwrap_or_else(|| panic!("{:?} at {dist} m leaves no mark", d.kind)));
        if matches!(d.kind, ItemKind::Sniper | ItemKind::HeavySniper | ItemKind::Launcher | ItemKind::DrumLauncher) { assert!(hurt > 0 && mark > 0, "{:?} at {dist} m arrives at once", d.kind) } else { assert_eq!((hurt, mark), (0, 0), "{:?} at {dist} m", d.kind) }
    } } }
    assert!(guns >= 13, "{guns} guns");
}
