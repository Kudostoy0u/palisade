mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
type E = SandboxEvent;

const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
const AR: ItemKind = ItemKind::AssaultRifle;
const ONE: Vec3 = vec3(0.0, Y, -1.2);
/// Caches 1.2 m in front of the origin, 200 m and 300 m further on, and one 60 m to the side.
fn rig(v: &[Vec3], seed: u64) -> (Sim, Sandbox) { let mut s = arena(v); let sb = Sandbox::with_sites(&mut s, Sites { caches: vec![(ONE, 0.4), (vec3(0.0, Y, -201.0), 0.0), (vec3(0.0, Y, -301.0), 2.0), (vec3(60.0, Y, 0.0), 0.0)], ..Default::default() }, seed); (s, sb) }
fn ev(e: &[GameEvent], f: impl Fn(&E) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
/// Actor `k` looks at a mound and swings for `n` ticks.
fn dig(sb: &mut Sandbox, s: &mut Sim, k: usize, at: Vec3, n: usize) -> Vec<GameEvent> { play(sb, s, n, |s, _, t, i| { let a = &s.actors[k]; i[k].pitch = math::dir_to_yaw_pitch(at + Vec3::Y * 0.15 - a.mv.eye()).1; if t == 0 { i[k].select_slot = Some(0) } i[k].fire = t > 5; i[k].fire_pressed = t == 6 }) }

#[test]
fn three_blows_bring_the_tin_up_with_good_things_and_a_chart() {
    let (mut kinds, mut fine) = (std::collections::BTreeSet::new(), 0); for seed in 0..40 { let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR], seed); s.pickups.clear(); let e = dig(&mut sb, &mut s, 0, ONE, 200);
        assert_eq!((ev(&e, |e| matches!(e, E::Dig { .. })), ev(&e, |e| matches!(e, E::CacheOpen { .. })), ev(&e, |e| matches!(e, E::ChartFound { .. }))), (3, 1, 1)); assert!(sb.caches.list[0].open());
        let all: Vec<Stack> = s.pickups.iter().map(|p| p.stack).collect(); let g = all.iter().find(|q| gun(q.item, q.rarity).is_some()).expect("a gun"); kinds.insert(format!("{:?}", g.item)); fine += (g.rarity >= Rarity::Rare) as u32; assert!(s.pickups.iter().all(|p| p.pos.distance(ONE) < 5.0));
        // 60 m away is not worth a chart; 200 m is
        assert_eq!(sb.hud(&s, 0).chart, Some(vec3(0.0, Y, -201.0))); assert_eq!(sb.hud(&s, 1).chart, None) }
    println!("{kinds:?}, {fine} of 40 rare or better"); assert!(kinds.len() >= 4 && fine > 25);
}
#[test]
fn the_hud_counts_the_blows_and_forgets() { let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR], 1); let mut seen = vec![]; for _ in 0..40 { dig(&mut sb, &mut s, 0, ONE, 8); if let Some((l, k)) = sb.hud(&s, 0).progress { assert_eq!(l, "Dig"); if seen.last() != Some(&k) { seen.push(k) } } } assert_eq!(seen.len(), 3, "{seen:?}"); play(&mut sb, &mut s, 90, |_, _, _, _| {}); assert!(sb.hud(&s, 0).progress.is_none()) }
#[test]
fn bullets_do_not_dig() {
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR], 1); arm(&mut s, 0, AR); let e = play(&mut sb, &mut s, 150, |s, _, t, i| { i[0].pitch = math::dir_to_yaw_pitch(ONE + Vec3::Y * 0.15 - s.actors[0].mv.eye()).1; i[0].fire = t > 10; i[0].fire_pressed = t == 11 }); assert!(count(&e, |e| matches!(e, GameEvent::Shot { .. })) > 5); assert_eq!(sb.caches.list[0].digs, 0);
}
#[test]
fn a_chart_ends_when_its_owner_falls_or_somebody_was_faster() {
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR], 1); dig(&mut sb, &mut s, 0, ONE, 200); assert!(sb.caches.chart(0).is_some()); s.harm(0, None, 500.0, Vec3::ZERO, None, false); play(&mut sb, &mut s, 40, |_, _, _, _| {}); assert!(sb.caches.chart(0).is_none());
    let two = vec3(0.0, Y, -201.0); let (mut s, mut sb) = rig(&[Vec3::ZERO, vec3(0.0, 0.0, -199.8)], 1); s.actors[1].bot = false; dig(&mut sb, &mut s, 0, ONE, 200); assert!(sb.caches.chart(0).is_some()); dig(&mut sb, &mut s, 1, two, 200); assert!(sb.caches.list[1].open()); assert!(sb.caches.chart(0).is_none()); assert!(sb.caches.chart(1).is_some());
}
#[test]
fn bots_dig_when_nobody_is_about() {
    let mut n = 0; for seed in 0..5 { let (mut s, mut sb) = rig(&[FAR, vec3(12.0, 0.0, 9.0)], seed); s.actors[1].last_damage_time = -100.0; let mut a = bots::Assist::new(&s); play(&mut sb, &mut s, 60 * 20, |s, sb, _, i| a.run(sb, s, i, &|_| true)); n += sb.caches.list[0].open() as u32; } assert!(n >= 4, "{n} of 5");
}
