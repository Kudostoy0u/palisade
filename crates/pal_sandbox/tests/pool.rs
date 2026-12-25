mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{pool::*, *};
use pal_sim::*;

const FAR: Vec3 = vec3(0.0, 0.0, 400.0);
/// Actor 0 at `p` (metres from the middle of the works), without shield.
fn works(p: Vec3) -> (Sim, Sandbox) { let mut s = arena(&[p, FAR]); let sb = Sandbox::with_sites(&mut s, Sites { works: vec![(Vec3::Y * Y, 0.0)], ..Default::default() }, 1); for a in &mut s.actors { a.shield = 0.0; a.last_damage_time = -99.0 } (s, sb) }
fn n(e: &[GameEvent], f: impl Fn(&SandboxEvent) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
const IN: Vec3 = vec3(-10.0, 0.0, -2.0);

#[test]
fn standing_in_brine_restores_steadily_and_stops_at_full() {
    let (mut s, mut sb) = works(IN); let e = play(&mut sb, &mut s, 330, |_, _, _, _| {}); let v = s.actors[0].shield; assert!((v - 20.0).abs() < 0.6, "4 a second after half a second: {v}"); assert!(sb.hud(&s, 0).charging); assert_eq!((s.actors[1].shield, s.actors[0].health), (0.0, 100.0));
    assert_eq!(n(&e, |e| matches!(e, SandboxEvent::PoolEnter { .. })), 1); let sum: f32 = e.iter().map(|e| if let GameEvent::Sandbox(SandboxEvent::PoolPulse { amount, .. }) = e { *amount } else { 0.0 }).sum(); assert!((sum - v).abs() < 2.1, "pulses {sum} shield {v}");
    s.actors[0].shield = 97.0; let e = play(&mut sb, &mut s, 240, |_, _, _, _| {}); assert_eq!(s.actors[0].shield, 100.0); assert_eq!(n(&e, |e| matches!(e, SandboxEvent::PoolFull { .. })), 1); assert!(!sb.hud(&s, 0).charging);
}
#[test]
fn walk_in_over_the_rim_and_up_the_stairs_into_the_vat() {
    let (mut s, mut sb) = works(vec3(-10.0, 0.0, -8.0)); let e = play(&mut sb, &mut s, 120, |_, _, _, i| { i[0].yaw = std::f32::consts::PI; i[0].mv = vec2(0.0, 1.0) }); assert!(n(&e, |e| matches!(e, SandboxEvent::PoolEnter { .. })) == 1, "the rim must be a step, not a wall: {:?}", s.actors[0].mv.pos);
    let (mut s, mut sb) = works(vec3(8.6, 0.0, 8.9)); play(&mut sb, &mut s, 260, |s, _, _, i| { let x = s.actors[0].mv.pos.x; i[0].yaw = std::f32::consts::FRAC_PI_2; i[0].mv = if x > 1.0 { vec2(0.0, 1.0) } else { Vec2::ZERO } }); let p = s.actors[0].mv.pos - Vec3::Y * Y; assert!((p.y - DECK).abs() < 0.1, "on the deck: {p}"); assert_eq!(sb.pools.pool_at(s.actors[0].mv.pos), Some(3)); assert!(s.actors[0].shield > 5.0);
}
#[test]
fn damage_interrupts_and_the_squall_does_not_care() {
    let (mut s, mut sb) = works(IN); play(&mut sb, &mut s, 120, |_, _, _, _| {}); let v = s.actors[0].shield; assert!(v > 4.0); hook::harm(&mut s, 0, Some(1), 3.0, Vec3::ZERO); play(&mut sb, &mut s, 110, |_, _, _, _| {}); assert!((s.actors[0].shield - (v - 3.0)).abs() < 1e-3, "nothing for two seconds"); play(&mut sb, &mut s, 90, |_, _, _, _| {}); assert!(s.actors[0].shield > v);
    // in the Squall: health still falls, shield does not protect, and constant damage keeps the brine from working
    let (mut s, mut sb) = works(IN); s.storm.active = true; s.storm.center = vec2(5000.0, 5000.0); s.storm.radius = 10.0; s.storm.dps = 5.0; let e = play(&mut sb, &mut s, 360, |_, _, _, _| {});
    assert!(count(&e, |e| matches!(e, GameEvent::StormDamage { actor: 0 })) > 2, "the test did not reach the storm"); assert!(s.actors[0].health < 100.0); assert!(s.actors[0].shield < 6.0, "{}", s.actors[0].shield);
}
#[test]
fn a_broken_cell_helps_everybody_in_sight_once() {
    let (mut s, mut sb) = works(vec3(-14.5, 0.0, -6.8)); s.actors[1].mv = pal_move::MoveState::spawn(vec3(-14.5, Y, -11.0), 0.0, MoveMode::Ground); arm(&mut s, 0, ItemKind::Pistol); s.actors[0].shield = 90.0; let c = sb.pools.cells[2].pos + Vec3::Y * 0.5;
    let e = play(&mut sb, &mut s, 200, |s, _, t, i| { look_at(s, 0, c, &mut i[0]); i[0].fire = t % 20 < 4 && t > 20; i[0].fire_pressed = t % 20 == 0 && t > 20 }); assert_eq!(n(&e, |e| matches!(e, SandboxEvent::CellBurst { by: Some(0), .. })), 1); assert_eq!((s.actors[0].shield, s.actors[1].shield), (100.0, 20.0)); assert!(sb.pools.cells[2].dead);
}
#[test]
fn dying_or_leaving_ends_it() {
    let (mut s, mut sb) = works(IN); play(&mut sb, &mut s, 60, |_, _, _, _| {}); s.actors[0].alive = false; let e = play(&mut sb, &mut s, 5, |_, _, _, _| {}); assert_eq!(n(&e, |e| matches!(e, SandboxEvent::PoolLeave { .. })), 1); let v = s.actors[0].shield; play(&mut sb, &mut s, 60, |_, _, _, _| {}); assert_eq!(s.actors[0].shield, v);
}
#[test]
fn bots_bathe_when_nobody_watches() {
    let run = |enemy: Vec3| { let mut s = arena(&[vec3(500.0, 0.0, 500.0), vec3(-10.0, 0.0, -14.0), enemy]); let mut sb = Sandbox::with_sites(&mut s, Sites { works: vec![(Vec3::Y * Y, 0.0)], ..Default::default() }, 1); for a in &mut s.actors { a.shield = 0.0; a.last_damage_time = -99.0 } let mut a = bots::Assist::new(&s); play(&mut sb, &mut s, 1500, |s, sb, _, i| a.run(sb, s, i, &|_| true)); (s.actors[1].shield, a.soaked) };
    let (v, k) = run(vec3(300.0, 0.0, 0.0)); assert!(v > 40.0 && k >= 2, "{v} in {k} visits"); assert_eq!(run(vec3(-10.0, 0.0, -40.0)).0, 0.0);
}
#[test]
fn fuzz_and_determinism() {
    let run = |seed: u64| { let mut g = math::Rng::new(seed); let v: Vec<Vec3> = (0..30).map(|_| vec3(g.range(-19.0, 19.0), 0.0, g.range(-14.0, 14.0))).collect(); let mut s = arena(&v); let mut sb = Sandbox::with_sites(&mut s, Sites { works: vec![(Vec3::Y * Y, 0.0)], ..Default::default() }, seed); for a in &mut s.actors { a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1)); a.selected = 1; a.ammo = [300; 5]; a.shield = 0.0 }
        let mut a = bots::Assist::new(&s); let mut h = 0u64; let (mut i_n, mut o_n) = (0, 0); for _ in 0..1800 { let mut i = idle(&s); for f in &mut i { f.yaw += g.range(-0.3, 0.3); f.pitch = g.range(-0.5, 0.1); f.mv = vec2(g.range(-1.0, 1.0), g.range(-0.3, 1.0)); f.fire = g.chance(0.2); f.jump = g.chance(0.05) } a.run(&mut sb, &s, &mut i, &|_| true); tick(&mut sb, &mut s, &mut i); let e = std::mem::take(&mut s.events); i_n += n(&e, |e| matches!(e, SandboxEvent::PoolEnter { .. })); o_n += n(&e, |e| matches!(e, SandboxEvent::PoolLeave { .. })); h = h.rotate_left(5) ^ sb.hash(); for a in &s.actors { assert!((0.0..=100.0).contains(&a.shield)) } }
        let inside = s.actors.iter().filter(|a| a.alive && sb.pools.pool_at(a.mv.pos).is_some()).count(); assert_eq!(i_n, o_n + inside); (h, i_n) };
    for seed in [1, 2] { let v = run(seed); assert_eq!(v, run(seed)); assert!(v.1 > 10) }
}
#[test]
fn a_round_pool_of_the_island_charges_like_a_pan() {
    let mid = vec3(30.0, 0.0, 10.0); let mut s = arena(&[mid + vec3(0.0, 0.0, 2.1), FAR]); let mut sb = Sandbox::with_sites(&mut s, Sites { ponds: vec![mid + Vec3::Y * Y], ..Default::default() }, 1); for a in &mut s.actors { a.shield = 0.0; a.last_damage_time = -99.0 }
    let q = sb.pools.pools[0]; let at = |x: f32, y: f32, z: f32| q.holds(mid + vec3(x, Y + y, z)); assert!(at(0.0, 0.0, 0.0) && at(0.0, 0.0, 2.2) && !at(1.8, 0.0, 1.8) && !at(0.0, 0.5, 0.0), "round, and only for feet on its floor");
    let e = play(&mut sb, &mut s, 330, |_, _, _, _| {}); let v = s.actors[0].shield; assert!((v - 20.0).abs() < 0.6, "like a pan: {v}"); assert_eq!(n(&e, |e| matches!(e, SandboxEvent::PoolEnter { .. })), 1); assert!(sb.hud(&s, 0).charging);
}
