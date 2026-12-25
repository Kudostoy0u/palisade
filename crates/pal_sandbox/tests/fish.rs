mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{fish::*, *};
use pal_sim::*;
use std::sync::Arc;
use FishStage::*;
use ItemKind::*;
type E = SandboxEvent;

const SPOT: Vec3 = vec3(0.0, Y + 0.9, -13.0);
/// A pond 0.9 m deep from z = -8 to -38, ripples 13 m ahead, a rack beside the first person.
fn rig(v: &[Vec3]) -> (Sim, Sandbox) { rig_seed(v, 1) }
fn rig_seed(v: &[Vec3], seed: u64) -> (Sim, Sandbox) {
    let mut s = arena(v); Arc::get_mut(&mut s.world).expect("nobody else holds the world").water.push(WaterBody { center: vec2(0.0, -23.0), half: vec2(40.0, 15.0), level: Y + 0.9 });
    let sb = Sandbox::with_sites(&mut s, Sites { ripples: vec![SPOT], racks: vec![(vec3(4.0, Y, 2.0), 0.0)], ..Default::default() }, seed); (s, sb)
}
fn rod(s: &mut Sim, i: usize) { arm(s, i, TideRod) }
fn ev(e: &[GameEvent], f: impl Fn(&E) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
/// Power that reaches the ripples from the origin.
fn power(s: &Sim) -> f32 { let d = |p: f32| { let (q, _) = flight(s, rod_tip(&s.actors[0].mv, 0.0), launch(0.0, 0.0, p), |_| {}); vec2(q.x - SPOT.x, q.z - SPOT.z).length() }; (1..=40).map(|k| k as f32 / 40.0).min_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap() }
/// Plays the first person like somebody who knows how: cast, wait, strike, ease off when it pulls.
fn skilled(sb: &Sandbox, p: f32, was: &mut bool, i: &mut InputFrame) { angler(sb, 0, p, was, i) }
fn angler(sb: &Sandbox, who: ActorId, p: f32, was: &mut bool, i: &mut InputFrame) {
    i.pitch = 0.0; i.yaw = 0.0; i.fire = match sb.cast(who) { None => !*was, Some(c) => match c.stage { Charge => c.power < p, Bite => c.t > 0.3, Reel => c.strain < if c.pulling() { 0.35 } else { 0.7 }, _ => false } }; i.fire_pressed = i.fire && !*was; *was = i.fire;
}
fn catch(s: &mut Sim, sb: &mut Sandbox) -> (Vec<GameEvent>, usize) {
    let p = power(s); let mut was = false; let mut all = vec![]; for t in 0..3000 { let e = play(sb, s, 1, |_, sb, _, i| if t < 5 || sb.cast(0).is_some() { skilled(sb, p, &mut was, &mut i[0]) }); all.extend(e); if t > 30 && sb.cast(0).is_none() { return (all, t) } } panic!("no end")
}
fn hold(s: &Sim, i: usize) -> Vec<(ItemKind, u32)> { s.actors[i].slots.iter().flatten().map(|q| (q.item, q.count)).collect() }

#[test]
fn a_rack_gives_two_rods_and_one_each() {
    let (mut s, mut sb) = rig(&[vec3(4.0, 0.0, 0.8), vec3(4.6, 0.0, 0.8), vec3(3.4, 0.0, 0.8), FAR]); for a in &mut s.actors { a.mv.yaw = std::f32::consts::PI; a.bot = false }
    let e = play(&mut sb, &mut s, 120, |_, _, t, i| for k in 0..3 { i[k].use_pressed = t % 30 == 3 && t / 30 >= k; i[k].use_held = i[k].use_pressed });
    assert_eq!(ev(&e, |e| matches!(e, E::RodTaken { .. })), 2); assert_eq!((hold(&s, 0), hold(&s, 1), hold(&s, 2)), (vec![(TideRod, 1)], vec![(TideRod, 1)], vec![])); assert_eq!(sb.fish.racks[0].left, 0);
}
#[test]
fn a_full_bag_swaps_for_the_rod_like_any_pickup() {
    let (mut s, mut sb) = rig(&[vec3(4.0, 0.0, 0.8), FAR]); s.actors[0].mv.yaw = std::f32::consts::PI; for k in 0..5 { s.actors[0].slots[k] = Some(Stack::new(Medkit, Rarity::Uncommon, 3)) } s.actors[0].selected = 2; let n = s.pickups.len();
    play(&mut sb, &mut s, 20, |_, _, t, i| { i[0].use_pressed = t == 3; i[0].use_held = t == 3 }); assert_eq!(s.actors[0].slots[1].map(|q| q.item), Some(TideRod)); assert_eq!(s.pickups.len(), n + 1); assert_eq!(s.pickups.last().unwrap().stack.item, Medkit);
}
#[test]
fn the_lure_lands_where_the_marks_say() {
    for (p, yaw, pitch) in [(0.3f32, 0.0f32, 0.0f32), (0.7, 0.3, 0.2), (1.0, -0.2, -0.3), (0.9, 0.1, 0.7)] { let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); let mut said = Vec3::ZERO; let mut down = None;
        for t in 0..400 { let e = play(&mut sb, &mut s, 1, |s, sb, _, i| { i[0].yaw = yaw; i[0].pitch = pitch; i[0].fire = t < 2 || sb.cast(0).is_some_and(|c| c.stage == Charge && c.power < p); i[0].fire_pressed = t == 0;
                if sb.cast(0).is_some_and(|c| c.stage == Charge) { let mut n = 0; sb.draw_own(s, 0, yaw, pitch, |k, q, _, _| { n += 1; if k == models::RING || k == models::RING_NO { said = q } }); assert!(n > 3) } });
            for x in &e { if let GameEvent::Sandbox(E::LureDown { pos, .. }) = x { down = Some(*pos) } } if down.is_some() { break } }
        let d = down.expect("it came down"); assert!(d.distance(said) < 0.45, "{p} {yaw} {pitch}: said {said}, came {d}"); assert!(vec2(d.x, d.z).length() < REACH) }
}
#[test]
fn on_dry_ground_the_line_comes_straight_back() {
    let (mut s, mut sb) = rig(&[vec3(0.0, 0.0, 30.0), FAR]); rod(&mut s, 0); let e = play(&mut sb, &mut s, 260, |_, _, t, i| { i[0].fire = t < 40; i[0].fire_pressed = t == 0 }); assert_eq!((ev(&e, |e| matches!(e, E::CastOut { .. })), ev(&e, |e| matches!(e, E::LureDown { water: false, .. })), ev(&e, |e| matches!(e, E::LureBack { .. }))), (1, 1, 1)); assert!(sb.cast(0).is_none());
}
#[test]
fn a_patient_angler_gets_fish_from_the_ripples() {
    let (mut n, mut time) = (0, vec![]); let mut kinds = std::collections::BTreeMap::new();
    for seed in 0..60 { let (mut s, mut sb) = rig_seed(&[Vec3::ZERO, FAR], seed); rod(&mut s, 0); let (e, t) = catch(&mut s, &mut sb); assert_eq!(ev(&e, |e| matches!(e, E::LureDown { water: true, .. })), 1);
        for x in &e { if let GameEvent::Sandbox(E::FishLanded { item, .. }) = x { n += 1; time.push(t as f32 / 60.0); *kinds.entry(format!("{item:?}")).or_insert(0) += 1; let h = hold(&s, 0); assert!(h.contains(&(TideRod, 1)) && h.iter().any(|q| q.0 == *item), "{h:?}"); assert_eq!(sb.fish.spots[0].left, STOCK - 1) } }
        assert!(e.iter().all(|e| !matches!(e, GameEvent::Shot { .. } | GameEvent::Swing { .. } | GameEvent::DryFire { .. })), "the rod is no weapon") }
    let mean = time.iter().sum::<f32>() / time.len() as f32; println!("{n}/60 landed, {mean:.1} s each, {kinds:?}"); assert!(n >= 54, "{n} of 60"); assert!((5.0..13.0).contains(&mean), "{mean}"); assert!(kinds.len() >= 6, "{kinds:?}");
}
#[test]
fn open_water_takes_longer() {
    let wait = |spot: bool| { let mut v = 0.0; for seed in 0..12 { let (mut s, mut sb) = rig_seed(&[Vec3::ZERO, FAR], seed); if !spot { sb.fish.spots.clear() } rod(&mut s, 0); let p = power(&s); let mut was = false; let mut t = 0; while sb.cast(0).map_or(true, |c| c.stage != Bite) && t < 2000 { play(&mut sb, &mut s, 1, |_, sb, _, i| skilled(sb, p, &mut was, &mut i[0])); t += 1 } v += t as f32 / 60.0 / 12.0 } v }; let (a, b) = (wait(true), wait(false)); println!("bite after {a:.1} s in ripples, {b:.1} s elsewhere"); assert!(a + 3.0 < b);
}
#[test]
fn striking_too_early_or_never_catches_nothing() {
    // too early: half a second into the wait
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); let p = power(&s); let (mut was, mut cast) = (false, false); let e = play(&mut sb, &mut s, 420, |_, sb, _, i| { if sb.cast(0).is_none() && cast { return } cast |= sb.cast(0).is_some(); if let Some(c) = sb.cast(0).filter(|c| c.stage == Wait) { i[0].fire = c.t > 0.5; i[0].fire_pressed = i[0].fire && !was; was = i[0].fire } else { skilled(sb, p, &mut was, &mut i[0]) } });
    assert_eq!((ev(&e, |e| matches!(e, E::LureBack { .. })), ev(&e, |e| matches!(e, E::FishLanded { .. }))), (1, 0));
    // asleep: three bites pass, then the line is drawn in
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); let (mut was, mut cast) = (false, false); let e = play(&mut sb, &mut s, 2400, |_, sb, _, i| { if sb.cast(0).is_none() && cast { return } cast |= sb.cast(0).is_some(); if sb.cast(0).map_or(true, |c| c.stage == Charge) { skilled(sb, p, &mut was, &mut i[0]) } });
    assert_eq!((ev(&e, |e| matches!(e, E::FishBite { .. })), ev(&e, |e| matches!(e, E::FishLost { snapped: false, .. })), ev(&e, |e| matches!(e, E::LureBack { .. }))), (3, 3, 1)); assert_eq!(sb.fish.spots[0].left, STOCK, "nobody took a fish");
}
#[test]
fn brute_force_snaps_the_line_and_a_slack_one_loses_the_fish() {
    let go = |hold: bool| { let (mut snap, mut slip, mut land) = (0, 0, 0); for seed in 0..30 { let (mut s, mut sb) = rig_seed(&[Vec3::ZERO, FAR], seed); rod(&mut s, 0); let p = power(&s); let mut was = false; let mut t = 0; let mut ev = vec![]; loop { ev.extend(play(&mut sb, &mut s, 1, |_, sb, _, i| if sb.cast(0).is_some_and(|c| c.stage == Reel) { i[0].fire = hold } else if t < 5 || sb.cast(0).is_some() { skilled(sb, p, &mut was, &mut i[0]) })); t += 1; if t > 30 && sb.cast(0).is_none() || t > 2500 { break } }
            for e in ev { match e { GameEvent::Sandbox(E::FishLost { snapped: true, .. }) => snap += 1, GameEvent::Sandbox(E::FishLost { .. }) => slip += 1, GameEvent::Sandbox(E::FishLanded { .. }) => land += 1, _ => {} } } } (snap, slip, land) };
    let (snap, _, land) = go(true); println!("always winding: {snap} snap, {land} land"); assert!(snap >= 20, "{snap} {land}"); let (_, slip, land) = go(false); assert_eq!((slip, land), (30, 0));
}
#[test]
fn a_full_bag_puts_the_fish_at_the_feet() {
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); for k in 1..5 { s.actors[0].slots[k] = Some(Stack::new(Medkit, Rarity::Uncommon, 3)) } let mut got = 0;
    for _ in 0..6 { let n = s.pickups.len(); let (e, _) = catch(&mut s, &mut sb); if ev(&e, |e| matches!(e, E::FishLanded { .. })) == 0 { continue } got += 1; assert_eq!(s.pickups.len(), n + 1); let p = s.pickups.last().unwrap().pos; assert!(p.distance(s.actors[0].mv.pos) < 2.0, "{p}"); s.pickups.clear(); assert_eq!(s.actors[0].held(), Some(TideRod)); assert!(s.actors[0].slots[1..].iter().all(|q| q.is_some_and(|q| q.item == Medkit))) } assert!(got >= 2);
}
#[test]
fn a_catch_in_the_air_is_not_lost_when_its_owner_falls() {
    for at in [Wait, Reel, Land] { let mut seen = false; for seed in 0..8 { let (mut s, mut sb) = rig_seed(&[Vec3::ZERO, FAR, vec3(200.0, 0.0, 0.0)], seed); rod(&mut s, 0); let p = power(&s); let mut was = false; let mut t = 0; while t < 1500 && !sb.cast(0).is_some_and(|c| c.stage == at) { play(&mut sb, &mut s, 1, |_, sb, _, i| if t < 5 || sb.cast(0).is_some() { skilled(sb, p, &mut was, &mut i[0]) }); t += 1 } if t >= 1500 { continue } seen = true;
            let c = s.actors[0].center(); s.harm(0, Some(1), 500.0, c, None, false); play(&mut sb, &mut s, 3, |_, _, _, _| {}); assert!(!s.actors[0].alive && sb.cast(0).is_none()); let rest = s.pickups.iter().filter(|p| p.stack.item != TideRod && !p.stack.item.is_ammo_or_res()).count(); assert_eq!(rest, (at == Land) as usize, "{at:?}"); break } assert!(seen, "{at:?}") }
}
#[test]
fn anything_the_hands_are_needed_for_brings_the_line_in() {
    let cases: [(&str, fn(&mut InputFrame)); 5] = [("other slot", |i| i.select_slot = Some(2)), ("pickaxe", |i| i.select_slot = Some(0)), ("build", |i| i.build_toggle = true), ("drop", |i| i.drop_pressed = true), ("walk away", |i| i.mv = vec2(0.0, -1.0))];
    for (name, f) in cases { let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); s.actors[0].slots[1] = Some(Stack::new(Medkit, Rarity::Uncommon, 1)); let p = power(&s); let mut was = false; while !sb.cast(0).is_some_and(|c| c.stage == Wait) { play(&mut sb, &mut s, 1, |_, sb, _, i| skilled(sb, p, &mut was, &mut i[0])); }
        let e = play(&mut sb, &mut s, 160, |_, _, t, i| if name == "walk away" || t == 0 { f(&mut i[0]) }); assert!(sb.cast(0).is_none(), "{name}"); assert_eq!(ev(&e, |e| matches!(e, E::LureBack { .. })), 1, "{name}") }
}
/// Surprised with a fish on the hook: the gun is up as fast as from any other item, in every stage.
#[test]
fn a_surprised_angler_shoots_as_fast_as_anybody() {
    let shot = |at: Option<FishStage>| { let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); if at.is_none() { s.actors[0].slots[0] = Some(Stack::new(Medkit, Rarity::Uncommon, 1)) } s.actors[0].slots[1] = Some(Stack::new(AssaultRifle, Rarity::Rare, 1)); s.actors[0].slots[1].as_mut().unwrap().mag = 30; s.actors[0].ammo = [90; 5]; let p = power(&s); let mut was = false; let mut n = 0;
        if let Some(at) = at { while !sb.cast(0).is_some_and(|c| c.stage == at) && n < 2000 { play(&mut sb, &mut s, 1, |_, sb, _, i| skilled(sb, p, &mut was, &mut i[0])); n += 1 } assert!(n < 2000, "{at:?}") } else { play(&mut sb, &mut s, 60, |_, _, _, _| {}); }
        for t in 0..120 { let e = play(&mut sb, &mut s, 1, |_, _, _, i| { if t == 0 { i[0].select_slot = Some(2) } i[0].fire = t > 0; i[0].fire_pressed = t == 1 }); if e.iter().any(|e| matches!(e, GameEvent::Shot { actor: 0, .. })) { return t } } 999 };
    let plain = shot(None); assert!(plain < 60, "{plain}"); for at in [Charge, Fly, Wait, Bite, Reel, Land, Show] { let t = shot(Some(at)); assert!(t <= plain + 1, "{at:?}: {t} ticks, else {plain}") } println!("first shot after {plain} ticks, fishing or not");
}
#[test]
fn the_catch_is_held_up_and_already_safe() {
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); let p = power(&s); let mut was = false; while !sb.cast(0).is_some_and(|c| c.stage == Show) { play(&mut sb, &mut s, 1, |_, sb, _, i| skilled(sb, p, &mut was, &mut i[0])); }
    assert_eq!(hold(&s, 0).len(), 2); assert!(matches!(sb.pose(0, 0.0), BodyPose::Fish { stage: Show, .. })); let z = s.actors[0].mv.pos.z; let (at, q) = (vec3(1.0, Y + 1.9, 0.5), Quat::from_rotation_y(0.4)); play(&mut sb, &mut s, 30, |_, _, _, i| i[0].mv = vec2(0.0, -1.0)); assert!(s.actors[0].mv.pos.z > z + 1.5, "free to walk"); sb.set_hand(0, at, q); let mut seen = 0; sb.draw(at, 40.0, |k, p, r, _| if p == at && r == q { seen = k }); assert!(models::NAMES[seen].starts_with("gear/"), "{}", models::NAMES[seen]);
    let e = play(&mut sb, &mut s, 60, |_, _, _, _| {}); assert!(sb.cast(0).is_none()); assert_eq!(hold(&s, 0).len(), 2); assert_eq!(ev(&e, |e| matches!(e, E::LureBack { .. })), 0);
    for n in &models::NAMES[35..40] { assert!(ItemKind::ALL.iter().any(|k| k.mesh_name() == *n), "{n}") }
}
#[test]
fn a_wall_across_the_line_cuts_it() {
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); let p = power(&s); let mut was = false; while !sb.cast(0).is_some_and(|c| c.stage == Wait) { play(&mut sb, &mut s, 1, |_, sb, _, i| skilled(sb, p, &mut was, &mut i[0])); }
    s.phys.add_all(&[Shape::boxy(Vec3::ZERO, vec3(8.0, 8.0, 0.3))], vec3(0.0, Y, -4.0), Quat::IDENTITY, 1.0, phys::Owner::Object(9000)); play(&mut sb, &mut s, 14, |_, _, _, _| {}); assert!(sb.cast(0).is_none());
}
#[test]
fn a_spot_is_fished_out_and_comes_back() {
    let (mut s, mut sb) = rig(&[Vec3::ZERO, FAR]); rod(&mut s, 0); for k in 0..STOCK { catch(&mut s, &mut sb); assert_eq!(sb.fish.spots[0].left, STOCK - 1 - k); s.actors[0].slots[1..].fill(None) } assert!(sb.fish.spot(SPOT).is_none()); play(&mut sb, &mut s, 76 * 60, |_, _, _, _| {}); assert_eq!(sb.fish.spot(SPOT), Some(0));
}
#[test]
fn fish_effects_run_out_and_end_with_their_owner() {
    let eat = |k: ItemKind| { let (mut s, mut sb) = rig(&[vec3(60.0, 0.0, 60.0), FAR]); arm(&mut s, 0, k); let e = play(&mut sb, &mut s, 110, |_, _, t, i| { i[0].fire = t > 2 && t < 10; i[0].fire_pressed = t == 3 }); assert_eq!(ev(&e, |e| matches!(e, E::FishEffect { .. })), 1, "{k:?} at full health"); (s, sb) };
    let (mut s, mut sb) = eat(FishWireling); assert_eq!((s.actors[0].ext_speed, s.actors[0].ext_storm), (1.2, 1.0)); assert!(sb.hud(&s, 0).effects[0].is_some_and(|e| e.0 == FishWireling && (8.0..10.0).contains(&e.1))); play(&mut sb, &mut s, 600, |_, _, _, _| {}); assert_eq!(s.actors[0].ext_speed, 1.0); assert_eq!(sb.hud(&s, 0).effects, [None; 3]);
    let (mut s, mut sb) = eat(FishChar); assert_eq!(s.actors[0].ext_storm, 0.5); s.harm(0, None, 500.0, Vec3::ZERO, None, false); play(&mut sb, &mut s, 3, |_, _, _, _| {}); assert_eq!((s.actors[0].ext_storm, sb.bodies[0].effect), (1.0, [0.0; 3]));
    let (mut s, mut sb) = eat(FishPerch); let p = s.actors[0].mv.pos; s.chests.clear(); for (k, d) in [10.0f32, 39.0, 41.0].iter().enumerate() { s.chests.push(Chest { id: k as u32, pos: p + Vec3::X * *d, yaw: 0.0, ammo: false, opened: false, bonded: false }) } let n = |s: &Sim, sb: &Sandbox| { let mut n = 0; sb.sighted(s, 0, |_| n += 1); n }; assert_eq!(n(&s, &sb), 2); let l = sb.hud(&s, 0).lockers; assert!(l[0].unwrap().distance(p) < l[1].unwrap().distance(p) && l[2..].iter().all(|x| x.is_none())); assert_eq!(sb.hud(&s, 1).lockers, [None; 12], "nobody else sees them"); let few = s.chests.clone();
    for k in 0..30 { s.chests.push(Chest { id: 50 + k, pos: p + Vec3::Z * (39.5 - k as f32), yaw: 0.0, ammo: false, opened: false, bonded: false }) } let l = sb.hud(&s, 0).lockers; assert!(l.windows(2).all(|w| w[0].unwrap().distance(p) <= w[1].unwrap().distance(p)) && l[11].unwrap().distance(p) < 21.5, "the twelve nearest");
    s.chests = [(9, Vec3::X), (4, Vec3::Z), (7, Vec3::NEG_X)].map(|(id, v)| Chest { id, pos: p + v * 10.0, yaw: 0.0, ammo: false, opened: false, bonded: false }).to_vec(); let l = sb.hud(&s, 0).lockers; s.chests.reverse(); assert_eq!(l, sb.hud(&s, 0).lockers, "equal distance: by id, whatever the order of the list"); s.chests = few; s.chests[0].opened = true; assert_eq!(n(&s, &sb), 1); play(&mut sb, &mut s, 720, |_, _, _, _| {}); assert_eq!(n(&s, &sb), 0);
}
#[test]
fn bots_fish_when_it_is_quiet_and_leave_the_rod() {
    let (mut fish, mut rods) = (0, 0); for seed in 0..6 { let (mut s, mut sb) = rig_seed(&[FAR, vec3(9.0, 0.0, 3.0)], seed); arm(&mut s, 1, AssaultRifle); s.actors[1].last_damage_time = -100.0; let mut a = bots::Assist::new(&s); let e = play(&mut sb, &mut s, 60 * 90, |s, sb, _, i| a.run(sb, s, i, &|_| true)); fish += ev(&e, |e| matches!(e, E::FishLanded { actor: 1, .. })); rods += ev(&e, |e| matches!(e, E::RodTaken { actor: 1, .. })); assert!(sb.cast(1).is_none()); assert!(hold(&s, 1).iter().all(|q| q.0 != TideRod), "it keeps the rod: {:?}", hold(&s, 1)) }
    println!("six bots, 90 s: {rods} rods, {fish} fish"); assert!(rods >= 4 && fish >= 3, "{rods} rods, {fish} fish");
}
#[test]
fn a_bot_called_away_leaves_the_rod_and_goes() {
    let mut n = 0; for seed in 0..6 { let (mut s, mut sb) = rig_seed(&[FAR, vec3(9.0, 0.0, 3.0)], seed); arm(&mut s, 1, AssaultRifle); s.actors[1].last_damage_time = -100.0; let mut a = bots::Assist::new(&s); let mut busy = 0; let mut late = 0; let mut longest = 0;
        play(&mut sb, &mut s, 60 * 90, |s, sb, _, i| { a.run(sb, s, i, &|_| busy < 200); if sb.cast(1).is_some() { busy += 1; if busy >= 200 { late += 1 } } else if busy > 0 { busy += 1 } longest = longest.max(busy) });
        if busy < 200 { continue } n += 1; assert!(late < 40, "{late} ticks later it still fishes"); assert!(hold(&s, 1).iter().all(|q| q.0 != TideRod)); assert!(hold(&s, 1).iter().any(|q| q.0 == AssaultRifle)) } assert!(n >= 4, "{n}");
}
/// Half of them fish properly and slip now and then, the others press random things beside the pond, for five minutes. Nothing breaks, and the same inputs give the same match.
#[test]
fn random_hands_break_nothing_and_repeat_exactly() {
    let go = |seed: u64| { let spots: Vec<Vec3> = (0..12).map(|k| vec3(k as f32 * 1.4 - 7.0, 0.0, (k % 3) as f32)).collect(); let (mut s, mut sb) = rig_seed(&spots, seed); for a in &mut s.actors { a.bot = false } for i in 0..12 { rod(&mut s, i) } let mut g = math::Rng::new(seed + 5); let mut fire = [false; 12];
        let e = play(&mut sb, &mut s, 18000, |_, sb, _, i| for (k, i) in i.iter_mut().enumerate().take(12) { if k % 2 == 0 && !g.chance(0.004) { let mut was = fire[k]; angler(sb, k as ActorId, 0.75, &mut was, i); fire[k] = was; if g.chance(0.01) { i.select_slot = Some(1) } continue } if g.chance(0.03) { fire[k] = !fire[k] } i.fire = fire[k]; i.yaw = g.range(-0.6, 0.6); i.pitch = g.range(-0.4, 0.4); if g.chance(0.02) { i.mv = vec2(g.range(-1.0, 1.0), g.range(-1.0, 1.0)) } i.use_pressed = g.chance(0.01); i.drop_pressed = g.chance(0.0004); if g.chance(0.002) { i.select_slot = Some(g.below(6) as u8) } if g.chance(0.02) { i.select_slot = Some(1) } i.jump_pressed = g.chance(0.004) });
        assert!(s.actors.iter().all(|a| a.mv.pos.is_finite() && a.slots.iter().flatten().all(|q| q.count > 0 && q.count <= stack_max(q.item)))); (sb.hash(), sb.fish.landed, e.len(), s.pickups.len()) };
    let (a, b) = (go(3), go(3)); println!("{a:?}"); assert_eq!(a, b); assert_ne!(a.0, go(4).0); assert!(a.1 > 3, "{} landed", a.1);
}
/// The shore is 5 m before the last bit of the way: lure and fish stay in the water until the fish jumps.
#[test]
fn the_fish_is_never_reeled_in_over_the_land() {
    let (mut n, mut nearest) = (0, f32::MIN); let shore = -8.0;
    for seed in 0..12 { let (mut s, mut sb) = rig_seed(&[Vec3::ZERO, FAR], seed); rod(&mut s, 0); let p = power(&s); let mut was = false;
        for t in 0..3000 { let e = play(&mut sb, &mut s, 1, |_, sb, _, i| if t < 5 || sb.cast(0).is_some() { skilled(sb, p, &mut was, &mut i[0]) }); if let Some(c) = sb.cast(0).filter(|c| c.stage == Reel) { assert!(c.pos.z < shore + 0.01, "{:?}", c.pos); nearest = nearest.max(c.pos.z) }
            for x in &e { if let GameEvent::Sandbox(E::FishLanded { pos, .. }) = x { n += 1; assert!(pos.z < shore + 0.01 && (pos.y - Y - 0.9).abs() < 0.2, "{pos:?}") } } if t > 30 && sb.cast(0).is_none() { break } } }
    assert!(n >= 8, "{n}"); assert!(nearest > shore - 1.0, "it comes up to the edge: {nearest}");
}
