mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{fuel::*, *};
use pal_sim::*;

fn tank(kind: TankKind, x: f32, z: f32) -> TankSpot { TankSpot { kind, pos: vec3(x, Y, z), rot: Quat::IDENTITY, object: None } }
fn stop(spots: &[Vec3], tanks: Vec<TankSpot>) -> (Sim, Sandbox) { let mut s = arena(spots); for a in &mut s.actors { a.shield = 100.0 } let sb = Sandbox::with_sites(&mut s, Sites { tanks, ..Default::default() }, 1); (s, sb) }
const FAR: Vec3 = vec3(0.0, 0.0, 400.0);
fn sb_ev(e: &[GameEvent], f: impl Fn(&SandboxEvent) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
fn blasts(e: &[GameEvent]) -> usize { sb_ev(e, |e| matches!(e, SandboxEvent::FuelBlast { .. })) }
fn alight(sb: &mut Sandbox, s: &mut Sim, i: usize) { let p = sb.fuel.tanks[i].mid(); sb.fuel.damage(s, i, Some(1), 500.0, p + Vec3::Z * 0.23, Vec3::Z) }
fn wall(w: &mut WorldData, r: &MeshRegistry, p: Vec3) { w.objects.push(WorldObject { mesh: r.id("block"), pos: p, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true }) }
fn quiet(_: &Sim, _: &mut Sandbox, _: usize, _: &mut [InputFrame]) {}

#[test]
fn real_bullets_hole_it_then_it_warns_then_it_blows() {
    let (mut s, mut sb) = stop(&[Vec3::ZERO, FAR], vec![tank(TankKind::Pump, 0.0, -20.0)]); arm(&mut s, 0, ItemKind::AssaultRifle); let mut at = (0, 0, 0);
    for t in 0..600 { let e = play(&mut sb, &mut s, 1, |s, sb, _, i| if sb.fuel.tanks[0].fuse.is_none() && t < 400 { look_at(s, 0, vec3(0.0, Y + 1.0, -20.0), &mut i[0]); i[0].fire = t > 20; i[0].ads = true; i[0].fire_pressed = t == 21 });
        if at.0 == 0 && sb_ev(&e, |e| matches!(e, SandboxEvent::FuelHit { by: Some(0), .. })) > 0 { at.0 = t } if at.1 == 0 && sb_ev(&e, |e| matches!(e, SandboxEvent::FuelAlarm { .. })) > 0 { at.1 = t } if at.2 == 0 && blasts(&e) > 0 { at.2 = t; break } }
    assert!(at.0 > 0 && at.1 > at.0 + 5, "one bullet must not be enough: {at:?}"); assert!((at.2 - at.1) as f32 / 60.0 >= 1.9, "two seconds to run: {at:?}"); assert!(sb.fuel.tanks[0].dead && sb.fuel.fires.len() == 3);
}
#[test]
fn damage_falls_with_distance_and_a_full_player_survives() {
    let taken = |x: f32| { let (mut s, mut sb) = stop(&[vec3(x, 0.0, 0.0), FAR], vec![tank(TankKind::Pump, 0.0, 0.0)]); alight(&mut sb, &mut s, 0); let e = play(&mut sb, &mut s, 164, |s, sb, _, i| { quiet(s, sb, 0, i) }); assert_eq!(blasts(&e), 1); 200.0 - s.actors[0].health - s.actors[0].shield };
    let v = [1.5, 4.0, 6.0, 7.5, 12.0].map(taken); assert!(v.windows(2).all(|w| w[0] > w[1]), "{v:?}"); assert!(v[0] <= CAP && v[0] > 90.0, "{v:?}"); assert_eq!(v[4], 0.0);
}
#[test]
fn walls_stop_the_blast_and_half_cover_helps() {
    let run = |cover: Option<Vec3>| { let r = reg(); let mut w = world(&r, false); if let Some(c) = cover { wall(&mut w, &r, c + Vec3::Y * Y) }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; for (k, z) in [(0, 3.5), (1, 400.0)] { s.actors[k].mv = pal_move::MoveState::spawn(vec3(0.0, Y, z), 0.0, MoveMode::Ground); s.actors[k].shield = 100.0 }
        let mut sb = Sandbox::with_sites(&mut s, Sites { tanks: vec![tank(TankKind::Pump, 0.0, 0.0)], ..Default::default() }, 1); alight(&mut sb, &mut s, 0); let e = play(&mut sb, &mut s, 158, quiet); assert_eq!(blasts(&e), 1); dealt(&e, 0) };
    let (open, half, full) = (run(None), run(Some(vec3(0.0, -2.9, 1.8))), run(Some(vec3(0.0, 0.0, 1.8)))); assert_eq!(full, 0.0); assert!(open > half && half > 0.0, "open {open} half {half}");
}
#[test]
fn a_chain_takes_everything_near_but_only_so_much_from_one_person() {
    let (mut s, mut sb) = stop(&[vec3(2.5, 0.0, 1.5), FAR], vec![tank(TankKind::Pump, 0.0, 0.0), tank(TankKind::Pump, 4.8, 0.0), tank(TankKind::Drum, 2.0, 3.5), tank(TankKind::Drum, 2.7, 3.5), tank(TankKind::Drum, 60.0, 0.0)]);
    s.actors[0].shield = 100.0; alight(&mut sb, &mut s, 0); let mut when = vec![]; let mut all = vec![]; for t in 0..240 { let e = play(&mut sb, &mut s, 1, quiet); if blasts(&e) > 0 { when.push(t) } if when.last().is_some_and(|w| t < w + 25) { all.extend(e) } }
    assert!(when.len() >= 3, "one after another, not all at once: {when:?}"); assert_eq!(sb.fuel.tanks.iter().filter(|t| t.dead).count(), 4); let d = all.iter().filter(|e| matches!(e, GameEvent::Damage { amount, .. } if *amount > FIRE.1)).map(|e| if let GameEvent::Damage { amount, .. } = e { *amount } else { 0.0 }).sum::<f32>(); assert!(d <= CAP + 0.01, "{d}"); assert_eq!(s.actors[0].last_hit_by, Some(1), "the one who lit it is to blame");
}
#[test]
fn builds_fall_and_wood_burns() {
    let (mut s, mut sb) = stop(&[vec3(30.0, 0.0, 0.0), FAR], vec![tank(TankKind::Pump, 2.5, 2.5)]); let mut put = |c: IVec3, res| s.build.place(&pal_build::Placement { key: pal_build::SlotKey::wall(c, 0), rot: 0, valid: true }, res, 0, &mut s.phys);
    let (near, far) = (put(ivec3(0, 1, 0), Resource::Brick), put(ivec3(6, 1, 0), Resource::Wood)); assert!(near.is_some() && far.is_some()); alight(&mut sb, &mut s, 0); let e = play(&mut sb, &mut s, 164, quiet);
    assert!(count(&e, |e| matches!(e, GameEvent::PieceDestroyed { .. })) >= 1); assert!(s.build.pieces.contains_key(&far.unwrap())); assert!(!s.build.pieces.contains_key(&near.unwrap()));
}
#[test]
fn fire_hurts_in_doses_and_goes_out() {
    let (mut s, mut sb) = stop(&[vec3(40.0, 0.0, 0.0), FAR], vec![tank(TankKind::Pump, 0.0, 0.0)]); alight(&mut sb, &mut s, 0); play(&mut sb, &mut s, 164, quiet); assert!(sb.fuel.danger(vec3(1.0, Y, 0.0)).is_some());
    s.actors[0].mv = pal_move::MoveState::spawn(vec3(1.2, Y, 1.2), 0.0, MoveMode::Ground); let e = play(&mut sb, &mut s, 420, quiet); let d = dealt(&e, 0); assert!((40.0..=66.0).contains(&d), "{d}"); assert!(sb.fuel.fires.is_empty() && sb.fuel.danger(vec3(1.0, Y, 0.0)).is_none()); assert_eq!(sb_ev(&e, |e| matches!(e, SandboxEvent::FireOut { .. })), 3);
}
#[test]
fn a_grenade_sets_it_off() {
    let (mut s, mut sb) = stop(&[vec3(40.0, 0.0, 0.0), FAR], vec![tank(TankKind::Drum, 0.0, 0.0)]); let mut i = idle(&s); sb.before(&mut s, &mut i); s.step(&i); s.harm_solid(phys::Owner::Prop(SANDBOX_PROP), 60.0, vec3(2.0, Y + 0.5, 0.0)); sb.after(&mut s); assert!(sb.fuel.tanks[0].fuse.is_some());
}
#[test]
fn a_blast_eliminates_the_weak_and_credits_the_shooter() {
    let (mut s, mut sb) = stop(&[vec3(2.0, 0.0, 0.0), vec3(60.0, 0.0, 0.0), FAR], vec![tank(TankKind::Pump, 0.0, 0.0)]); s.actors[0].health = 30.0; s.actors[0].shield = 0.0; sb.fuel.damage(&mut s, 0, Some(1), 100.0, vec3(0.37, Y + 1.0, 0.0), Vec3::X);
    let e = play(&mut sb, &mut s, 164, quiet); assert!(!s.actors[0].alive); assert_eq!(count(&e, |e| matches!(e, GameEvent::Eliminated { actor: 0, by: Some(1), .. })), 1); assert_eq!(s.actors[1].kills, 1); assert!(s.actors[1].alive && s.actors[2].alive);
}
#[test]
fn a_tank_behind_a_wall_does_not_mind_a_grenade() {
    let hit = |wall: bool| { let (mut s, mut sb) = stop(&[vec3(40.0, 0.0, 0.0), FAR], vec![tank(TankKind::Drum, 0.0, 0.0)]); if wall { s.phys.add_all(&[Shape::boxy(vec3(1.0, 1.0, 0.0), vec3(0.2, 4.0, 6.0))], vec3(0.0, Y, 0.0), Quat::IDENTITY, 1.0, phys::Owner::Object(9999)); } let mut i = idle(&s); sb.before(&mut s, &mut i); s.step(&i); s.harm_solid(phys::Owner::Prop(SANDBOX_PROP), 60.0, vec3(2.0, Y + 0.5, 0.0)); sb.after(&mut s); sb.fuel.tanks[0].fuse.is_some() };
    assert!(hit(false) && !hit(true));
}
#[test]
fn vehicles_fill_up_slowly_and_are_pushed_by_the_blast() {
    let (mut s, mut sb) = stop(&[vec3(60.0, 0.0, 0.0), FAR], vec![tank(TankKind::Pump, 0.0, 0.0)]); let mut car = VehicleSnapshot { id: 7, kind: VehicleKind::Truck, pos: vec3(3.0, Y + 0.8, 0.0), rot: Quat::IDENTITY, vel: Vec3::ZERO, occupied: true, driver: Some(1), engine: true, rpm: 0.0, load: 0.0, gear: 0, wheels: Default::default(), airborne: false, brake: false, horn: false, lights: false, wade: 0.0, plane: 0.0, health: 1.0, fuel: 0.2, stage: 0, fuse: None, exhaust: Vec3::ZERO, bonnet: Vec3::ZERO };
    let mut ev = vec![]; let mut secs = 0; while car.fuel < 0.995 && secs < 1200 { sb.vehicles(&[car]); ev.extend(play(&mut sb, &mut s, 1, quiet)); for o in &sb.fuel.out { assert_eq!(o.vehicle, 7); car.fuel += o.fuel } secs += 1 }
    assert!((450..510).contains(&secs), "8 s for 80 %: {secs}"); sb.vehicles(&[car]); ev.extend(play(&mut sb, &mut s, 1, quiet)); assert_eq!((sb_ev(&ev, |e| matches!(e, SandboxEvent::RefuelStart { .. })), sb_ev(&ev, |e| matches!(e, SandboxEvent::RefuelStop { .. }))), (1, 1));
    car.fuel = 0.1; car.vel = Vec3::X * 8.0; sb.vehicles(&[car]); play(&mut sb, &mut s, 1, quiet); assert!(sb.fuel.out.is_empty(), "not while driving past");
    car.vel = Vec3::ZERO; alight(&mut sb, &mut s, 0); let mut hit = vec![]; for _ in 0..164 { sb.vehicles(&[car]); play(&mut sb, &mut s, 1, quiet); hit.extend(sb.fuel.out.iter().filter(|o| o.damage > 0.0).copied()) } assert_eq!(hit.len(), 1); assert!(hit[0].push.x > 0.0 && hit[0].damage > 100.0);
}
#[test]
fn the_worlds_pump_is_replaced_not_doubled() {
    let r = reg(); let mut w = world(&r, false); wall(&mut w, &r, vec3(0.0, Y, -10.0)); let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 0, ground_start: true }); let mut t = tank(TankKind::Pump, 0.0, -10.0); t.object = Some(0); let mut sb = Sandbox::with_sites(&mut s, Sites { tanks: vec![t], ..Default::default() }, 1);
    assert!(!s.objects[0].alive); let h = |s: &Sim| s.phys.raycast(vec3(0.0, Y + 1.0, 0.0), Vec3::NEG_Z, 30.0, |_| false).map(|h| h.owner); assert_eq!(h(&s), Some(phys::Owner::Prop(SANDBOX_PROP))); alight(&mut sb, &mut s, 0); play(&mut sb, &mut s, 164, quiet); assert_eq!(h(&s), None, "the stump is low"); assert_eq!(sb.changed.len(), 1);
}
#[test]
fn bots_run_from_an_alarm_and_shoot_pumps_beside_enemies() {
    let (mut s, mut sb) = stop(&[FAR, vec3(3.0, 0.0, 0.0)], vec![tank(TankKind::Pump, 0.0, 0.0)]); let mut a = bots::Assist::new(&s); alight(&mut sb, &mut s, 0); play(&mut sb, &mut s, 130, |s, sb, _, i| a.run(sb, s, i, &|_| true)); let d = s.actors[1].mv.pos.distance(vec3(0.0, Y, 0.0)); assert!(d > 8.0, "still {d} m away when it goes"); assert_eq!(a.fled, 1);
    let mut lit = 0; for seed in 0..6u32 { let (mut s, mut sb) = stop(&[vec3(1.5, 0.0, 0.0), vec3(seed as f32, 0.0, 30.0)], vec![tank(TankKind::Pump, 0.0, 0.0)]); arm(&mut s, 1, ItemKind::AssaultRifle); let mut a = bots::Assist::new(&s); play(&mut sb, &mut s, 900, |s, sb, _, i| a.run(sb, s, i, &|_| true)); lit += sb.fuel.tanks[0].dead as u32 } assert!(lit >= 4, "{lit} of 6");
}
#[test]
fn fuzz_and_determinism() {
    let run = |seed: u64| { let r = reg(); let mut s = Sim::new(std::sync::Arc::new(world(&r, true)), &r, &SimConfig { seed, bots: 29, ground_start: true }); let mut g = math::Rng::new(seed);
        for (k, a) in s.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(vec3((k % 6) as f32 * 9.0, Y, (k / 6) as f32 * 9.0), 0.0, MoveMode::Ground); a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1)); a.selected = 1; a.ammo = [300; 5]; a.res = [300; 3] }
        let tanks = (0..30).map(|_| { let p = vec3(g.range(0.0, 50.0), Y, g.range(0.0, 45.0)); TankSpot { kind: if g.chance(0.4) { TankKind::Pump } else { TankKind::Drum }, pos: p, rot: Quat::from_rotation_y(g.f() * 6.0), object: None } }).collect(); let mut sb = Sandbox::with_sites(&mut s, Sites { tanks, ..Default::default() }, seed); let mut a = bots::Assist::new(&s); let (mut h, mut b) = (0u64, 0);
        for t in 0..2400 { let mut i = idle(&s); for f in &mut i { f.yaw += g.range(-0.3, 0.3); f.pitch = g.range(-0.3, 0.1); f.mv = vec2(g.range(-1.0, 1.0), g.range(-0.3, 1.0)); f.fire = g.chance(0.5); if g.chance(0.01) { f.build_piece = Some(PieceKind::Wall) } } if t % 600 == 0 { sb.fuel.damage(&mut s, g.below(30), None, 200.0, Vec3::ZERO, Vec3::ZERO) }
            a.run(&mut sb, &s, &mut i, &|_| true); tick(&mut sb, &mut s, &mut i); let e = std::mem::take(&mut s.events); b += blasts(&e); h = h.rotate_left(5) ^ sb.hash(); assert!(sb.fuel.fires.len() <= 48); for a in &s.actors { assert!(a.mv.pos.is_finite() && a.health.is_finite() && a.health >= 0.0) } } (h, b, a.fled) };
    for seed in [1, 2] { let v = run(seed); assert_eq!(v, run(seed)); assert!(v.1 >= 3, "{v:?}") }
}
/// The roof over the pumps stays up in a blast, the wall beside it does not get that favour.
#[test]
fn a_blast_spares_the_canopy() {
    let r = reg(); let mut w = world(&r, false); let block = |x: f32| WorldObject { mesh: r.id("block"), pos: vec3(x, Y, -3.0), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Metal, hp: 60.0, yield_: 10 }), surface: Surface::Metal, solid: true }; w.objects = vec![block(-3.2), block(3.2)];
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; for a in &mut s.actors { a.mv = pal_move::MoveState::spawn(vec3(200.0, Y, 200.0), 0.0, MoveMode::Ground) }
    let mut sb = Sandbox::with_sites(&mut s, Sites { tanks: vec![TankSpot { kind: TankKind::Pump, pos: vec3(0.0, Y, 0.0), rot: Quat::IDENTITY, object: None }], spare: vec![0], ..Default::default() }, 1); sb.fuel.tanks[0].fuse = Some((0.1, 0.1)); play(&mut sb, &mut s, 60, |_, _, _, _| {}); assert!(sb.fuel.tanks[0].dead); assert_eq!((s.objects[0].alive, s.objects[1].alive), (true, false));
}
/// A roof over the origin, as pal_world puts it there, with a pump under one end.
fn station(spots: &[Vec3], x: f32) -> (Sim, Sandbox) {
    let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0.0, Y, 0.0), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Metal, solid: false }); let o = w.objects.len() as u32 - 1;
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true }); s.storm.active = false; for (k, p) in spots.iter().enumerate() { s.actors[k].mv = pal_move::MoveState::spawn(vec3(p.x, Y, p.z), 0.0, MoveMode::Ground); s.actors[k].shield = 100.0 }
    let sb = Sandbox::with_sites(&mut s, Sites { tanks: vec![tank(TankKind::Pump, x, 0.0)], spare: vec![o], falls: true, ..Default::default() }, 1); (s, sb)
}
#[test]
fn shooting_on_shortens_the_alarm_but_never_takes_it_away() {
    let (mut s, mut sb) = stop(&[vec3(40.0, 0.0, 0.0), FAR], vec![tank(TankKind::Pump, 0.0, 0.0)]); let mut n = 0; for t in 0..300 { let p = sb.fuel.tanks[0].mid(); sb.fuel.damage(&mut s, 0, Some(0), 60.0, p, Vec3::Z); if blasts(&play(&mut sb, &mut s, 1, quiet)) > 0 { n = t; break } } assert!((100..125).contains(&n), "{n} ticks");
}
#[test]
fn the_roof_comes_down_on_the_side_of_the_blast() {
    for x in [-2.0f32, 2.0] { let (mut s, mut sb) = station(&[vec3(x.signum() * 4.6, 0.0, 2.8), vec3(-x.signum() * 2.6, 0.0, 2.8), FAR], x); alight(&mut sb, &mut s, 0); let mut e = vec![]; let mut fell = 0.0; for _ in 0..420 { let v = play(&mut sb, &mut s, 1, quiet); if sb_ev(&v, |e| matches!(e, SandboxEvent::RoofBreak { .. })) > 0 { for (k, q) in [(0, vec3(x.signum() * 2.6, Y, 2.8)), (1, vec3(-x.signum() * 2.6, Y, 2.8))] { s.actors[k].mv = pal_move::MoveState::spawn(q, 0.0, MoveMode::Ground); s.actors[k].health = 100.0 } } if sb_ev(&v, |e| matches!(e, SandboxEvent::RoofDown { .. })) > 0 { fell = dealt(&v, 0); assert_eq!(dealt(&v, 1), 0.0, "there is room under the high end") } e.extend(v) }
        assert_eq!((sb_ev(&e, |e| matches!(e, SandboxEvent::RoofBreak { .. })), sb_ev(&e, |e| matches!(e, SandboxEvent::RoofDown { .. }))), (1, 1)); assert!(fell > 25.0 && fell <= roof::CRUSH, "{fell}"); assert!(sb.roofs.list[0].down()); assert!(!s.objects.last().unwrap().alive);
        let top = |x: f32| s.phys.raycast(vec3(x, Y + 9.0, 1.5), Vec3::NEG_Y, 12.0, |_| false).map_or(0.0, |h| h.pos.y - Y); let (low, high) = (top(x.signum() * 3.0), top(-x.signum() * 3.0)); assert!(low < 1.8 && high > 4.0, "low {low} high {high}");
        // nobody stays stuck under the slab: they can walk away
        let p = s.actors[0].mv.pos; if s.actors[0].alive { play(&mut sb, &mut s, 150, |_, _, _, i| { i[0].yaw = 3.1416; i[0].mv = vec2(0.0, 1.0) }); assert!(s.actors[0].mv.pos.distance(p) > 3.0, "stuck at {p}") } }
}
#[test]
fn a_blast_elsewhere_leaves_the_roof() { let (mut s, mut sb) = station(&[vec3(40.0, 0.0, 0.0), FAR], 9.0); alight(&mut sb, &mut s, 0); play(&mut sb, &mut s, 400, quiet); assert!(sb.roofs.list[0].t < 0.0) }
#[test]
fn a_sprint_from_the_pump_gets_clear_of_the_shortest_alarm() {
    for d in 0..8 { let yaw = d as f32 * 0.785; let p = vec3(-yaw.sin(), 0.0, -yaw.cos()) * 0.9; let (mut s, mut sb) = stop(&[p, FAR], vec![tank(TankKind::Pump, 0.0, 0.0)]); s.actors[0].shield = 100.0; let mut e = vec![]; let mut t0 = 0;
        // a quarter of a second to understand, then run; somebody keeps shooting into the pump
        for t in 0..200 { let q = sb.fuel.tanks[0].mid(); sb.fuel.damage(&mut s, 0, Some(1), 60.0, q, Vec3::Z); let v = play(&mut sb, &mut s, 1, |_, _, _, i| { i[0].yaw = yaw; if t > 15 { i[0].mv = vec2(0.0, 1.0); i[0].sprint = true } }); if blasts(&v) > 0 { t0 = t } e.extend(v); if t0 > 0 { break } }
        assert!(t0 > 100); assert_eq!(dealt(&e, 0), 0.0, "direction {d}: {} m away", s.actors[0].mv.pos.length()) }
}
#[test]
fn blast_and_roof_together_stay_under_the_limit() {
    let (mut s, mut sb) = station(&[vec3(2.6, 0.0, 1.2), FAR], 2.0); alight(&mut sb, &mut s, 0); let mut e = vec![]; for _ in 0..300 { s.actors[0].mv = pal_move::MoveState::spawn(vec3(2.6, Y, 1.2), 0.0, MoveMode::Ground); e.extend(play(&mut sb, &mut s, 1, quiet)) } let d: f32 = e.iter().filter_map(|e| if let GameEvent::Damage { target: 0, amount, .. } = e { Some(*amount) } else { None }).filter(|a| *a > FIRE.1 + 0.1).sum(); assert!(d > 80.0 && d <= CAP + 0.01, "{d}");
}
/// What a pump and a drum do to somebody in the open, by distance from the middle: the edge of the picture may be red only where this is more than nothing.
#[test]
fn outside_the_radius_nobody_is_hurt() {
    for (kind, r) in [(TankKind::Pump, 8.0f32), (TankKind::Drum, 5.0)] { let mut last = f32::MAX; for d in [2.0, 4.0, 6.0, 7.5, 8.5, 11.0f32] { let (mut s, mut sb) = stop(&[vec3(0.0, 0.0, d), FAR], vec![tank(kind, 0.0, 0.0)]); alight(&mut sb, &mut s, 0); let e = play(&mut sb, &mut s, 400, quiet); let got = dealt(&e, 0); println!("{kind:?} at {d} m: {got}"); assert!(got <= last); last = got; if d > r + 0.3 { assert_eq!(got, 0.0, "{kind:?} at {d}") } } }
}
