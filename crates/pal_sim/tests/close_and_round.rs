//! The double barrel (strong close by, never deadly to the body in one shot) and the drum launcher (round the corner). Rules of Head of play, 24 Dec.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;
use ItemKind::*;

const ALL: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];
/// First tick of a blast, and where.
fn blast_at(ev: &[E]) -> Option<Vec3> { ev.iter().find_map(|e| match e { E::Explosion { pos, .. } => Some(*pos), _ => None }) }
/// Fires once with the given view, then waits. Ticks from the shot to the blast, its place, and the damage to actor 1.
fn lob(s: &mut Sim, yaw: f32, pitch: f32) -> (usize, Vec3, f32) {
    let mut fired = None; let mut hurt = 0.0;
    for t in 0..60 * 4 {
        let ev = run(s, 1, |_, _, i| { i[0].yaw = yaw; i[0].pitch = pitch; i[0].fire = t == 40; });
        if fired.is_none() && ev.iter().any(|e| matches!(e, E::Shot { actor: 0, .. })) { fired = Some(t) }
        hurt += dealt(&ev, 1); if let (Some(p), Some(f)) = (blast_at(&ev), fired) { return (t - f, p, hurt) }
    }
    panic!("no blast (fired: {fired:?})")
}

#[test] fn no_single_shot_to_the_body_ends_full_health() {
    let (lo, hi) = SawnOff.def().rarity;
    for r in ALL.into_iter().filter(|r| (lo..=hi).contains(r)) {
        let g = gun(SawnOff, r).unwrap(); let shot = g.damage * g.pellets as f32; println!("{r:?}: {shot:.1} a shot, {:.1} both, head {:.1}, reload {:.2} s", shot * 2.0, shot * g.head_mul, g.reload);
        assert!(shot < 100.0 && 2.0 * shot < 200.0, "{r:?}: {shot}"); assert_eq!(g.mag, 2);
    }
    let g = gun(SawnOff, Rarity::Common).unwrap(); assert!((g.reload - 2.6).abs() < 1e-3 && (1.0 / g.rate - 0.4).abs() < 1e-3 && !g.shell_reload); assert!(g.falloff_mul(6.0) > 0.8 && g.falloff_mul(14.0) < 0.16);
}
/// Measured on a target that stands still, not read from the table.
#[test] fn two_barrels_then_a_long_reload_that_a_swap_throws_away() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -3.0)]); arm_r(&mut s, 0, SawnOff, Rarity::Epic); s.actors[1].health = 100.0; s.actors[1].shield = 100.0;
    let mut shots = vec![]; for t in 0..120 { let ev = run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = t >= 40 && t % 2 == 0; }); if ev.iter().any(|e| matches!(e, E::Shot { actor: 0, .. })) { shots.push(t) } }
    println!("shots at {shots:?}, health {} shield {}", s.actors[1].health, s.actors[1].shield);
    assert_eq!(shots.len(), 2, "two shots, then nothing before the reload is over"); assert!((23..=27).contains(&(shots[1] - shots[0])), "{shots:?}"); assert!(s.actors[1].alive, "both barrels together must leave full health and shield standing");
    // put away half way through: nothing is loaded
    s.actors[0].slots[1] = Some(Stack::new(Pistol, Rarity::Common, 1)); let before = s.actors[0].slots[0].unwrap().mag; run(&mut s, 60, |_, t, i| i[0].select_slot = (t == 0).then_some(2)); assert_eq!((before, s.actors[0].slots[0].unwrap().mag), (0, 0));
}
#[test] fn a_charge_goes_off_on_a_person_in_its_first_flight() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -8.0)]); arm_r(&mut s, 0, DrumLauncher, Rarity::Epic); s.actors[1].shield = 100.0; let (yaw, pitch) = aim_angles(&s.actors[0].mv, 0.0, s.actors[1].center() + Vec3::Y * 0.5);
    let (t, p, hurt) = lob(&mut s, yaw, pitch); println!("after {t} ticks at {p}, {hurt:.0} damage"); assert!(t < 40 && hurt > 60.0, "{t} ticks, {hurt}");
}
/// Bounced off the ground first: it passes the person by and waits for its fuse, two seconds from the shot.
#[test] fn after_a_bounce_only_the_fuse_counts() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -9.0)]); arm_r(&mut s, 0, DrumLauncher, Rarity::Epic);
    let (t, p, _) = lob(&mut s, 0.0, -0.45); println!("after {t} ticks at {p}"); assert!((118..=122).contains(&t), "{t} ticks"); assert!(p.z < -9.0, "it should have gone on past the person: {p}");
}
#[test] fn it_hurts_the_shooter_and_less_the_walls_than_the_rocket() {
    // somebody two metres in front: it goes off at once, and whoever fired stands in his own blast
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -2.0)]); arm_r(&mut s, 0, DrumLauncher, Rarity::Epic); s.actors[1].shield = 100.0; let full = s.actors[0].health; let (yaw, pitch) = aim_angles(&s.actors[0].mv, 0.0, s.actors[1].center());
    let (_, at, _) = lob(&mut s, yaw, pitch); println!("blast at {at}, own health {full} -> {}", s.actors[0].health); assert!(s.actors[0].health < full && s.actors[0].alive);
    for r in ALL { let [a, b, c] = [DrumLauncher, Launcher, Grenade].map(|k| blast(k, r).unwrap()); assert!(a.structure < 0.5 * b.structure && a.structure < c.structure && a.damage < b.damage && a.radius < b.radius, "{r:?}"); }
}
/// Six charges, loaded one at a time; firing breaks the loading off and keeps what is in.
#[test] fn the_drum_is_loaded_one_by_one() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, 300.0)]); arm_r(&mut s, 0, DrumLauncher, Rarity::Epic); assert_eq!(s.actors[0].slots[0].unwrap().mag, 6);
    let ev = run(&mut s, 60 * 7, |_, t, i| { i[0].pitch = 0.6; i[0].fire = t >= 40 && t % 2 == 0; }); let shots = count(&ev, |e| matches!(e, E::Shot { actor: 0, .. })); println!("{shots} shots in 6.3 s"); assert!((6..=8).contains(&shots), "{shots}");
    s.actors[0].slots[0].as_mut().unwrap().mag = 0; run(&mut s, 60, |_, _, _| {}); run(&mut s, 60, |_, t, i| i[0].reload_pressed = t == 0); let m = s.actors[0].slots[0].unwrap().mag; println!("{m} in the drum after about a second"); assert!((1..=4).contains(&m), "{m}");
}
