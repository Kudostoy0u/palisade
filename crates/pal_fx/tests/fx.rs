//! Contract tests: every event is safe, caps hold, output is finite and deterministic, nothing leaks.
use pal_core::{scene::*, *};
use pal_fx::{sim::*, Biome, Emitter, Fx};
const DT: f32 = 1.0 / 60.0;
fn ground(x: f32, _: f32) -> f32 { (x * 0.1).sin() }
fn scene() -> FrameScene { FrameScene { cam: Camera { pos: vec3(0.0, 3.0, 12.0), ..Default::default() }, ..Default::default() } }
fn step(fx: &mut Fx, s: &mut FrameScene, dt: f32, t: f32) {
    s.particles.clear(); s.lights.clear(); s.decals.clear(); fx.update(dt, t, &ground, s);
    assert!(s.particles.len() <= MAX_PARTICLES && s.lights.len() <= MAX_LIGHTS && fx.stats().alive <= MAX_PARTICLES, "caps");
    for p in &s.particles { assert!(p.pos.iter().chain(&p.color).chain(&p.stretch).chain([&p.size, &p.rot, &p.soft]).all(|x| x.is_finite()) && p.sprite < 64 && p.size >= 0.0 && (0.0..=1.0).contains(&p.additive), "{p:?}") }
    for d in &s.decals { assert!(d.pos.is_finite() && d.nrm.is_finite() && d.size.is_finite() && d.color.is_finite() && d.sprite < 64) } for l in &s.lights { assert!(l.pos.is_finite() && l.color.is_finite() && l.radius > 0.0) }
}
fn events(p: Vec3) -> Vec<GameEvent> {
    use GameEvent::*; let (a, i, nrm, half) = (1, ItemKind::AssaultRifle, Vec3::Y, vec3(2.5, 2.0, 0.1)); let mut v = vec![];
    for item in [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::Pistol, ItemKind::PumpShotgun, ItemKind::TacShotgun, ItemKind::Sniper, ItemKind::Launcher, ItemKind::Medkit, ItemKind::ShieldSmall] { v.extend([Shot { actor: a, item, muzzle: p, dir: Vec3::X }, Tracer { actor: a, item, from: p, to: p + Vec3::X * 30.0 }, ConsumeStart { actor: a, item, pos: p }, ConsumeEnd { actor: a, item, pos: p }, ReloadStart { actor: a, item, pos: p }, ReloadEnd { actor: a, item, pos: p }, Swap { actor: a, item, pos: p }]) }
    use pal_core::Surface as S; for surface in [S::Grass, S::Dirt, S::Sand, S::Snow, S::Rock, S::Concrete, S::Brick, S::Wood, S::Metal, S::Glass, S::Foliage, S::Fabric, S::Water, S::Flesh, S::Shield] { v.extend([Impact { pos: p, nrm, surface }, Footstep { actor: a, pos: p, surface, loud: 1.0 }, Land { actor: a, pos: p, speed: 14.0, surface }, ObjectDestroyed { object: 0, pos: p, half, surface }]) }
    for res in [Resource::Wood, Resource::Brick, Resource::Metal] { v.push(PieceHit { piece: 0, pos: p, res }); for crit in [false, true] { v.push(HarvestHit { actor: a, pos: p, nrm, surface: S::Wood, res, amount: 5, crit }) } for kind in [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp] { v.extend([PiecePlaced { actor: a, piece: 0, kind, res, pos: p }, PieceDestroyed { piece: 0, kind, res, pos: p, half }]) } }
    for (head, shield) in [(false, false), (true, false), (false, true)] { v.push(Damage { target: 2, by: None, amount: 30.0, head, shield, pos: p }) }
    v.extend([ShieldBreak { actor: a, pos: p }, Eliminated { actor: a, by: None, item: None, pos: p }, Swing { actor: a, pos: p }, EditStart { actor: a }, EditSelect { actor: a }, EditConfirm { actor: a, pos: p }, BuildDenied { actor: a }, Jump { actor: a, pos: p }, ReloadShell { actor: a, pos: p }, PumpAction { actor: a, pos: p }, DryFire { actor: a }, Pickup { actor: a, item: i, rarity: Rarity::Legendary, pos: p }, Dropped { pos: p }, ChestOpened { pos: p }, SupplySpawned { pos: p }, SupplyLanded { pos: p },
        Explosion { pos: p, radius: 5.0 }, ProjectileTrail { pos: p, vel: Vec3::X * 40.0 }, ProjectileTrail { pos: p, vel: Vec3::X * 200.0 }, ProjectileTrail { pos: p, vel: Vec3::X * 9.0 }, GrenadeBounce { pos: p }, GrenadeThrown { actor: a, pos: p, vel: vec3(20.0, 6.0, 0.0) }, GrenadeThrown { actor: a, pos: Vec3::Y, vel: p }, ConsumeCancelled { actor: a, item: ItemKind::Medkit, pos: p }, ConsumeCancelled { actor: a, item: ItemKind::ShieldBig, pos: p }, TransportStart, TransportJump { actor: a, pos: p }, GliderOpen { actor: a, pos: p }, GliderClose { actor: a, pos: p }, StormWarning { secs: 5.0 }, StormMoving, StormDamage { actor: a }, MatchWon { actor: a }, MatchLost { place: 3 }, UiClick, UiHover]); v
}
#[test] fn every_event_is_safe_even_with_bad_input() {
    for p in [vec3(0.0, 1.0, 0.0), Vec3::splat(f32::NAN), Vec3::splat(f32::INFINITY), Vec3::splat(1e9)] { let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let ev = events(p); for (k, e) in ev.iter().enumerate() { fx.event(e, &c, (k % 3) as u32); fx.emitter(9, Emitter::Supply, p); fx.emitter(10, Emitter::LightShaft { half: p }, Vec3::Y); fx.emitter(11, Emitter::Rotor(p.x), Vec3::Y * 4.0); fx.emitter(12, Emitter::Building { half: p, res: Resource::Wood }, p); fx.set_dusk(p.x); step(&mut fx, &mut s, DT, k as f32 * DT) } for k in 0..60 { step(&mut fx, &mut s, DT, 5.0 + k as f32 * DT) } }
}
#[test] fn caps_hold_and_flashes_survive_a_full_pool() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; for i in 0..90 { for k in 0..60 { fx.event(&GameEvent::Explosion { pos: vec3(k as f32 - 30.0, 1.0, -8.0), radius: 5.0 }, &c, 0) } step(&mut fx, &mut s, DT, i as f32 * DT) }
    let near = |s: &FrameScene| s.particles.iter().filter(|p| Vec3::from(p.pos).distance(vec3(0.0, 2.5, 8.0)) < 0.6 && p.additive > 0.9).count(); let a = near(&s); fx.event(&GameEvent::Shot { actor: 1, item: ItemKind::AssaultRifle, muzzle: vec3(0.0, 2.5, 8.0), dir: Vec3::X }, &c, 0); step(&mut fx, &mut s, DT, 2.0); assert!(near(&s) > a, "a muzzle flash must show even when the pool is full");
}
#[test] fn emitters_fade_out_and_clear_empties() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); let kinds = [Emitter::Pickup(Rarity::Epic), Emitter::Chest, Emitter::Supply, Emitter::Rotor(5.0), Emitter::Glider { vel: vec3(15.0, -3.0, 0.0), yaw: 0.0 }, Emitter::Heal(true), Emitter::WeakPoint, Emitter::Campfire, Emitter::Chimney, Emitter::LightShaft { half: vec3(1.0, 1.0, 1.0) }, Emitter::Building { half: vec3(2.5, 2.0, 0.1), res: Resource::Metal }];
    for i in 0..60 { for (k, e) in kinds.iter().enumerate() { fx.emitter(k as u64, *e, vec3(k as f32 - 4.0, 1.0, 0.0)) } step(&mut fx, &mut s, DT, i as f32 * DT) } assert_eq!(fx.stats().emitters, kinds.len());
    for i in 0..240 { step(&mut fx, &mut s, DT, 1.0 + i as f32 * DT) } assert_eq!(fx.stats().emitters, 0); fx.event(&GameEvent::Explosion { pos: Vec3::ZERO, radius: 5.0 }, &s.cam.clone(), 0); fx.clear(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); step(&mut fx, &mut s, 0.0, 5.0); assert!(fx.stats().alive == 0 && s.decals.is_empty() && s.lights.is_empty());
}
#[test] fn pausing_freezes_and_long_frames_are_safe() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; fx.event(&GameEvent::Explosion { pos: Vec3::Y, radius: 5.0 }, &c, 0); for i in 0..10 { step(&mut fx, &mut s, DT, i as f32 * DT) } step(&mut fx, &mut s, 0.0, 1.0); let a: Vec<Particle> = s.particles.clone(); step(&mut fx, &mut s, 0.0, 1.0); assert!(!a.is_empty() && a.len() == s.particles.len() && a.iter().zip(&s.particles).all(|(x, y)| x.pos == y.pos)); step(&mut fx, &mut s, 2.0, 3.0); step(&mut fx, &mut s, DT, 3.1);
}
/// Particles alive right after an event, weighted by area and opacity: a stand-in for how loud it looks.
fn loudness(e: GameEvent) -> f32 { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); let c = s.cam; let mut m = 0.0f32; fx.event(&e, &c, 0); for i in 0..12 { step(&mut fx, &mut s, DT, i as f32 * DT); let near = |p: &&Particle| Vec3::from(p.pos).length() < 8.0; m = m.max(s.particles.iter().filter(near).map(|p| p.size * (p.size + Vec3::from(p.stretch).length()) * p.color[3]).sum()) } m }
#[test] fn effects_scale_with_importance() {
    use GameEvent::*; let p = vec3(0.0, 1.0, 0.0); let step = loudness(Footstep { actor: 1, pos: p, surface: Surface::Grass, loud: 1.0 }); let hit = loudness(Impact { pos: p, nrm: Vec3::Z, surface: Surface::Wood }); let elim = loudness(Eliminated { actor: 1, by: None, item: None, pos: Vec3::ZERO }); let brk = loudness(ShieldBreak { actor: 1, pos: p }); let shield = loudness(Damage { target: 1, by: None, amount: 30.0, head: false, shield: true, pos: p });
    println!("step {step:.3} hit {hit:.3} shield {shield:.3} break {brk:.3} elimination {elim:.3}"); assert!(step < hit && hit < brk && shield * 3.0 < brk && brk < elim);
}
#[test] fn same_input_same_output() { let run = || { let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let mut h = 0u64; for (k, e) in events(vec3(0.0, 1.0, 0.0)).iter().enumerate() { fx.event(e, &c, 0); for q in 0..5 { fx.emitter(q * 977, Emitter::Chest, vec3(q as f32, 0.0, 0.0)) } step(&mut fx, &mut s, DT, k as f32 * DT); for w in bytemuck::cast_slice::<Particle, u32>(&s.particles) { h = h.rotate_left(5) ^ *w as u64 } } h }; assert_eq!(run(), run()) }

#[test] fn chunks_land_flat_and_leave() {
    use pal_fx::{Chunk, Shatter, MAX_CHUNKS}; let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let half = vec3(0.4, 0.2, 0.04); // short enough to stay whole
    let mk = |p: Vec3| Chunk { mesh: MeshId(3), pos: p, rot: Quat::from_rotation_y(0.4), half, mass: 1.0, tint: Vec4::ONE, tint2: Vec4::ONE }; let list: Vec<Chunk> = (0..12).map(|i| mk(vec3((i % 4) as f32 - 1.5, 0.6 + (i / 4) as f32, 0.0))).collect();
    let sh = Shatter { pos: vec3(0.0, 2.0, 0.0), half: vec3(2.0, 2.0, 0.1), surface: Surface::Wood, from: Some(vec3(0.0, 2.0, 9.0)), floor: None }; fx.shatter(&sh, &list, &c);
    let mut run = |fx: &mut Fx, n: usize| { for _ in 0..n { s.instances.clear(); step(fx, &mut s, DT, 0.0); for (_, i) in &s.instances { assert!(i.xform.is_finite() && i.prev.is_finite()) } } s.instances.clone() };
    let first = run(&mut fx, 1); // the twelve given ones, whole, and small copies of them in the holes between
    let whole = |v: &[(MeshId, Instance)]| v.iter().filter(|(_, i)| i.xform.z_axis.truncate().length() > 0.99).count(); assert_eq!(whole(&first), 12); let copies = first.len() - 12; println!("small copies in the holes: {copies}");
    // limit: 12 measured on 23 Dec with this fixed seed; three either way for other random numbers before it, more would mean that the holes are found wrongly. QA yes 23 Dec
    assert!((copies as i32 - 12).abs() <= 3, "{copies}"); let still = run(&mut fx, 170); assert_eq!((still.len(), whole(&still)), (first.len(), 12));
    for (_, i) in &still { let p = i.xform.w_axis; let g = ground(p.x, p.z); let k = i.xform.z_axis.truncate().length(); assert!((p.y - g - half.z * k).abs() < 0.03, "rests on the ground: {} over {g}", p.y); assert!(i.xform.z_axis.y.abs() > 0.99 * k, "lies flat"); assert!(p.z < 0.5, "driven away from the blow") }
    assert!(run(&mut fx, 130).is_empty());
    // bad input, cap, floor
    // 240 = `CROWDED` in chunks.rs. It was 180 until 23 Dec: the Art director asked for smaller and more pieces instead of big plates, so one wall gives more of them
    let nan = Chunk { rot: Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0), ..mk(Vec3::ZERO) }; fx.shatter(&sh, &[nan, mk(Vec3::splat(f32::NAN))], &c); assert!(run(&mut fx, 1).is_empty()); for _ in 0..30 { fx.shatter(&Shatter { floor: Some(3.0), from: None, ..sh }, &list, &c) } assert_eq!(run(&mut fx, 1).len(), MAX_CHUNKS); let left = run(&mut fx, 40).len(); println!("crowd after 40 steps: {left}"); assert!(left <= 240, "the crowd thins out by itself: {left} left after 40 steps, 240 was the count on 23 Dec");
    for (_, i) in run(&mut fx, 170) { assert!((i.xform.w_axis.y - 3.0 - half.z * i.xform.z_axis.truncate().length()).abs() < 0.03) } fx.clear(); assert!(run(&mut fx, 1).is_empty());
}

#[test] fn worn_piece_sheds_less_than_a_break() {
    let half = vec3(2.5, 2.0, 0.1); let p = vec3(0.0, 2.0, 0.0); let alive = |f: &dyn Fn(&mut Fx, &Camera)| { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); let c = s.cam; f(&mut fx, &c); step(&mut fx, &mut s, DT, 0.0); fx.stats().alive };
    for res in [Resource::Wood, Resource::Brick, Resource::Metal] { let one = alive(&|fx, c| fx.piece_worn(res, p, half, 1, c)); let brk = alive(&|fx, c| fx.event(&GameEvent::PieceDestroyed { piece: 0, kind: PieceKind::Wall, res, pos: p, half }, c, 0)); assert!(one > 4 && one * 2 < brk, "{res:?} {one} {brk}"); for bad in [f32::NAN, f32::INFINITY, 1e9] { alive(&|fx, c| { fx.piece_worn(res, Vec3::splat(bad), half, 2, c); fx.piece_worn(res, p, Vec3::splat(bad), 2, c) }); } }
}

#[test] fn fast_grenade_never_looks_like_a_rocket() {
    // a rocket trail carries its own light, a grenade's does not
    let lit = |thrown: bool| { let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let mut p = vec3(-6.0, 1.5, 0.0); let mut v = vec3(27.0, 5.0, 0.0); let mut n = 0; if thrown { fx.event(&GameEvent::GrenadeThrown { actor: 1, pos: p, vel: v }, &c, 0) } for i in 0..20 { v.y -= 0.3; p += v * DT; fx.event(&GameEvent::ProjectileTrail { pos: p, vel: v }, &c, 0); step(&mut fx, &mut s, DT, i as f32 * DT); n += s.lights.len() } n };
    assert_eq!(lit(true), 0); assert!(lit(false) > 0);
}

fn car(kind: VehicleKind, pos: Vec3, vel: Vec3, sf: Surface, skid: f32, load: f32) -> VehicleSnapshot {
    let rot = Quat::from_rotation_y((-vel.x).atan2(-vel.z)); let w = |x: f32, z: f32| { let c = pos + rot * vec3(x, 0.0, z); WheelSnapshot { contact: vec3(c.x, 0.0, c.z), nrm: Vec3::Y, grounded: true, surface: Some(sf), skid, load: 1.0 } };
    VehicleSnapshot { id: 1, kind, pos: pos + Vec3::Y * 0.8, rot, vel, occupied: true, driver: Some(1), engine: true, rpm: 0.7, load, gear: 2, wheels: [w(-0.8, -1.3), w(0.8, -1.3), w(-0.8, 1.3), w(0.8, 1.3)], airborne: false, brake: false, horn: false, lights: false, wade: 0.0, plane: 0.0, health: 1.0, fuel: 1.0, stage: 0, fuse: None, exhaust: pos + rot * vec3(0.5, 0.4, 2.0), bonnet: pos + rot * vec3(0.0, 1.1, -1.4) }
}
#[test] fn vehicles_emit_scale_and_stop() {
    use VehicleKind::*; let step = |fx: &mut Fx, s: &mut FrameScene, dt: f32, t: f32| { s.particles.clear(); s.lights.clear(); s.decals.clear(); fx.update(dt, t, &|_, _| 0.0, s) }; let run = |f: &dyn Fn(usize) -> VehicleSnapshot, n: usize| { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); s.cam.pos.y = 5.0; let mut peak = 0; for i in 0..n { fx.vehicle(&f(i)); step(&mut fx, &mut s, DT, i as f32 * DT); peak = peak.max(fx.stats().alive) } let marks = s.decals.len(); for i in 0..300 { step(&mut fx, &mut s, DT, 9.0 + i as f32 * DT) } (peak, marks, fx.stats().alive) };
    let go = |kind, v: f32, sf, skid| move |i: usize| car(kind, vec3(-8.0 + v * i as f32 * DT, 0.0, -4.0), Vec3::X * v, sf, skid, 0.5); let base = run(&|_| VehicleSnapshot { engine: false, ..car(Truck, Vec3::ZERO, Vec3::ZERO, Surface::Dirt, 0.0, 0.0) }, 60);
    let slow = run(&go(Truck, 3.0, Surface::Concrete, 0.0), 60); let sand = run(&go(Buggy, 18.0, Surface::Sand, 0.0), 60); let drift = run(&go(Buggy, 12.0, Surface::Concrete, 1.0), 60); let boat = run(&|i| VehicleSnapshot { plane: 0.8, ..go(Skiff, 14.0, Surface::Water, 0.0)(i) }, 60); let fire = run(&|_| VehicleSnapshot { stage: 3, fuse: Some(2.0), ..car(Truck, Vec3::ZERO, Vec3::ZERO, Surface::Dirt, 0.0, 0.0) }, 60);
    println!("{base:?} slow {slow:?} sand {sand:?} drift {drift:?} boat {boat:?} fire {fire:?}"); assert!(base.0 < 12 && slow.0 < sand.0 / 2 && drift.1 > 20 && slow.1 == 0 && boat.0 > 40 && fire.0 > 20 && [base, slow, sand, drift, boat, fire].iter().all(|x| x.0 < 400 && x.2 < 12), "effects end when the snapshots end");
}
#[test] fn vehicle_input_is_checked() {
    use VehicleEvent as V; for p in [Vec3::Y, Vec3::ZERO, Vec3::splat(f32::NAN), Vec3::splat(1e9), Vec3::splat(f32::INFINITY)] { let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let x = p.x; let (vehicle, actor) = (1, 1); let mut ev = vec![V::Enter { vehicle, actor, seat: 0, pos: p }, V::Exit { vehicle, actor, pos: p }, V::SeatChange { vehicle, actor, seat: 1 }, V::EngineStart { vehicle, pos: p }, V::EngineStop { vehicle, pos: p }, V::EngineStall { vehicle, pos: p }, V::Shift { vehicle, gear: 1, pos: p }, V::Horn { vehicle, on: true, pos: p }, V::Splash { vehicle, pos: p, speed: 9.0 }, V::Splash { vehicle, pos: Vec3::Y, speed: x }, V::Ram { vehicle, actor, by: None, pos: p, dir: p, speed: 9.0 }, V::FireWarning { vehicle, secs: 3.0, pos: p }, V::Recover { vehicle, pos: p }, V::Refuelled { vehicle, fuel: 1.0, pos: p }];
        for surface in [Surface::Rock, Surface::Metal, Surface::Water, Surface::Grass, Surface::Flesh] { ev.extend([V::Impact { vehicle, pos: p, nrm: p, speed: 15.0, surface }, V::Impact { vehicle, pos: Vec3::Y, nrm: Vec3::X, speed: x, surface }, V::Smash { vehicle, pos: p, dir: p, speed: 12.0, surface }, V::Land { vehicle, pos: p, speed: 8.0, air: x, surface }]) } for stage in 0..6 { ev.push(V::Condition { vehicle, stage, pos: p }) } for kind in VehicleKind::ALL { ev.push(V::WreckBlast { vehicle, kind, pos: p }) }
        for (k, e) in ev.iter().enumerate() { fx.event(&GameEvent::Vehicle(*e), &c, 0); let g = car(VehicleKind::ALL[k % VehicleKind::ALL.len()], Vec3::ZERO, Vec3::X * 9.0, Surface::Water, 1.0, 1.0); fx.vehicle(&VehicleSnapshot { vel: p, stage: (k % 6) as u8, wade: x, ..g }); fx.vehicle(&VehicleSnapshot { id: 2, wade: 0.4, stage: (k % 6) as u8, ..g }); step(&mut fx, &mut s, DT, k as f32 * DT) } step(&mut fx, &mut s, 0.0, 5.0); fx.clear(); step(&mut fx, &mut s, DT, 5.0) }
}

#[test] fn people_in_the_water() {
    use pal_core::water::*; use pal_fx::Swimmer; let at = |x: f32, depth: f32, sp: f32| Swimmer { actor: 7, pos: vec3(x, 1.0 - depth, 0.0), vel: Vec3::X * sp, yaw: -1.57, hands: None, swim: SwimState { phase: 0.2, effort: 1.0, depth, under: 1.0, level: 1.0, afloat: depth > 1.05 } };
    let calm = || { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); (fx, scene()) };
    // the plunge is announced twice and drawn once, whichever comes first
    let enter = GameEvent::Water(WaterEvent::Enter { actor: 7, pos: Vec3::Y, speed: 12.0 }); let land = GameEvent::Land { actor: 7, pos: Vec3::Y, speed: 12.0, surface: Surface::Water };
    let alive = |ev: &[&GameEvent]| { let (mut fx, mut s) = calm(); let c = s.cam; for e in ev { fx.event(e, &c, 0) } step(&mut fx, &mut s, DT, 1.0); fx.stats().alive }; let one = alive(&[&enter]); assert!(one > 20 && alive(&[&enter, &land]) == one && alive(&[&land, &enter]) == one);
    // wake while swimming; wet prints and drops after leaving; dry and forgotten in the end
    let (mut fx, mut s) = calm(); let c = s.cam; for i in 0..60 { fx.swimmer(&at(-2.0 + i as f32 * 0.05, 1.1, 3.0)); step(&mut fx, &mut s, DT, i as f32 * DT) } 
    // the arms are broken crests with gaps since 23 Dec (they were unbroken strips of VEIL, more than 20 of them, and looked ruled), so fewer are seen at a time; both sides must have some, and there must be gaps (without any it would be about 50). Counted on 23 Dec: 15 and 13
    let arm = |m: f32| s.particles.iter().filter(|p| p.sprite == pal_fx::spr::GLOW && p.color[3] > 0.02 && p.pos[2] * m > 0.1).count(); let (l, r) = (arm(1.0), arm(-1.0)); println!("wake crests: {l} and {r}"); assert!(l >= 9 && r >= 9 && l + r < 40, "two broken arms of a wake: {l} and {r} crests");
    fx.swimmer(&at(1.0, 0.0, 3.0)); fx.event(&GameEvent::Footstep { actor: 7, pos: vec3(1.0, 0.0, 0.0), surface: Surface::Concrete, loud: 0.5 }, &c, 0); step(&mut fx, &mut s, DT, 1.0); assert_eq!(s.decals.len(), 1, "a wet print");
    for i in 0..900 { fx.swimmer(&at(1.0, 0.0, 0.0)); step(&mut fx, &mut s, DT, 1.0 + i as f32 * DT) } fx.event(&GameEvent::Footstep { actor: 7, pos: vec3(1.0, 0.0, 0.0), surface: Surface::Concrete, loud: 0.5 }, &c, 0); step(&mut fx, &mut s, DT, 17.0); assert!(s.decals.is_empty(), "dry again");
    // bad numbers never reach the renderer
    let mut bad = at(0.0, 1.1, 3.0); bad.swim.level = f32::NAN; fx.swimmer(&bad); fx.event(&GameEvent::Water(WaterEvent::Stroke { actor: 7, pos: Vec3::splat(f32::INFINITY), left: true, effort: 1.0 }), &c, 0); step(&mut fx, &mut s, DT, 18.0);
}

#[test] fn sandbox_things_live_as_long_as_they_are_sent() {
    use pal_core::sandbox::*; use AmbienceKind::*; let all: Vec<Ambience> = [FuelLeak, FuelAlarm, Fire, Hose, Pool, Trolley, Ripple, Reel].into_iter().enumerate().map(|(i, kind)| Ambience { key: i as u32, kind, pos: vec3(i as f32 * 2.0 - 5.0, 1.0, 0.0), dir: Vec3::X, size: 2.0, k: 0.8 }).collect();
    let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); for i in 0..90 { fx.sandbox(&all); step(&mut fx, &mut s, DT, i as f32 * DT) } assert!(s.particles.len() > 60 && s.lights.len() == 3, "one light each for fire, alarm and pool: {}", s.lights.len());
    for i in 0..400 { step(&mut fx, &mut s, DT, 1.5 + i as f32 * DT) } assert!(s.lights.is_empty());
    let c = s.cam; for p in [Vec3::Y, Vec3::splat(f32::NAN), Vec3::splat(1e9)] { use SandboxEvent::*; for e in [FuelHit { tank: 0, by: None, pos: p, nrm: Vec3::X }, FuelBlast { tank: 0, by: None, pos: p, radius: 8.0, drum: false }, FireOut { pos: p }, LureDown { actor: 1, pos: p, water: true }, LureDown { actor: 1, pos: p, water: false }, FishNibble { actor: 1, pos: p }, FishBite { actor: 1, pos: p }, FishHook { actor: 1, pos: p }, FishPull { actor: 1, pos: p }, FishLost { actor: 1, pos: p, snapped: true }, FishLanded { actor: 1, item: ItemKind::Medkit, pos: p }, EatEnd { actor: 1, food: Food::Apple, amount: 5.0, shield: false, pos: p }, PoolPulse { actor: 1, pos: p, amount: 5.0 }, CellBurst { by: None, pos: p, radius: 4.0, amount: 20.0 }, LineSnap { line: 0, pos: p }, RoofBreak { pos: p, half: vec3(5.0, 0.3, 3.5), rot: Quat::IDENTITY, secs: 1.85 }, RoofDown { pos: p, half: p, rot: Quat::from_rotation_z(0.4) }, HookShot { actor: 1, pos: p, vel: p }, HookBite { actor: 1, pos: p, nrm: p }, HookMiss { actor: 1, pos: p }, HookOff { actor: 1, pos: p, vel: p }, Launched { actor: 1, pos: p, vel: Vec3::Y * 20.0, pad: true }, PadPlaced { actor: 1, pos: p }, PadBroken { pos: p }, Blowhole { pos: p, jet: true, secs: f32::NAN }, Blowhole { pos: p, jet: false, secs: 1.4 }, Dig { actor: 1, pos: p, left: 0 }, CacheOpen { actor: 1, pos: p }] { fx.event(&GameEvent::Sandbox(e), &c, 0) } fx.sandbox(&[Ambience { key: 9, kind: Fire, pos: p, dir: p, size: p.x, k: 1.0 }]); step(&mut fx, &mut s, DT, 9.0) }
}


#[test] fn no_leaves_under_a_roof() {
    let leaves = |roof: bool| { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 1.0, meadow: 0.0, snow: 0.0, autumn: 0.5 })); let mut s = scene(); let mut n = 0; for i in 0..240 { s.particles.clear(); s.lights.clear(); s.decals.clear(); s.instances.clear(); fx.update_with(DT, i as f32 * DT, &|_, _| 0.0, &|_, b| !(roof && b.y > 9.0), &mut s); n += s.particles.iter().filter(|p| p.sprite == pal_fx::spr::LEAF_A || p.sprite == pal_fx::spr::LEAF_B).count() } n };
    assert!(leaves(false) > 100 && leaves(true) == 0, "{} {}", leaves(false), leaves(true));
}
#[test] fn the_weak_point_is_a_mark_on_the_surface() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); for i in 0..60 { fx.emitter(1, Emitter::WeakPoint, vec3(0.0, 2.0, 6.0)); s.decals.clear(); step(&mut fx, &mut s, if i < 30 { DT } else { 0.0 }, i as f32 * DT); }
    assert!(s.particles.iter().filter(|d| d.sprite == pal_fx::spr::CHALK).count() == 1 && s.decals.iter().all(|d| d.size.is_finite()));
}

#[test] fn loot_shows_its_rarity_as_a_count() {
    use pal_fx::spr::{MARK, MARK_R};
    for (q, r) in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary].into_iter().enumerate() { for (d, want) in [(4.0, q + 1), (12.0, q + 1), (18.0, 0)] {
        let mut fx = Fx::without_atlas(); let mut s = scene(); let p = s.cam.pos + s.cam.fwd() * d; for i in 0..70 { fx.emitter(1, Emitter::Pickup(r), p); step(&mut fx, &mut s, DT, i as f32 * DT) }
        let mut m: Vec<_> = s.particles.iter().filter(|x| x.sprite == MARK || x.sprite == MARK_R).collect(); m.sort_by(|a, b| a.pos[0].total_cmp(&b.pos[0])); assert_eq!(m.len(), want, "{r:?} at {d} m");
        for (i, x) in m.iter().enumerate() { assert!(x.sprite == if i % 2 == 0 { MARK } else { MARK_R } && x.stretch == m[0].stretch && x.pos[1] == m[0].pos[1], "one height, tops alternate") }
    } }
}
#[test] fn pickaxe_chips_stay_smaller_than_a_hand() {
    use pal_fx::spr::*; let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let p = c.pos + c.fwd() * 5.0;
    for crit in [false, true] { fx.event(&GameEvent::HarvestHit { actor: 1, pos: p, nrm: -c.fwd(), surface: pal_core::Surface::Wood, res: Resource::Wood, crit, amount: 5 }, &c, 1); step(&mut fx, &mut s, DT, 0.0);
        let z: Vec<f32> = s.particles.iter().filter(|x| [SPLINTER_A, SPLINTER_B, PLANK].contains(&x.sprite)).map(|x| x.size).collect(); assert!(z.len() > 10 && z.iter().all(|x| *x < 0.125), "{z:?}") }
}
#[test] fn a_glider_touchdown_raises_dust_a_hop_does_not() {
    let n = |glide: bool| { let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let p = c.pos + c.fwd() * 7.0; if glide { fx.event(&GameEvent::GliderClose { actor: 1, pos: p }, &c, 1) } fx.event(&GameEvent::Land { actor: 1, pos: p, speed: 4.0, surface: pal_core::Surface::Grass }, &c, 1); step(&mut fx, &mut s, DT, 0.0); fx.stats().alive };
    assert!(n(true) > n(false) + 12, "{} {}", n(true), n(false));
}
#[test] fn the_chalk_mark_goes_with_its_tree() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let p = c.pos + c.fwd() * 4.0; let marks = |s: &FrameScene| s.particles.iter().filter(|d| d.sprite == pal_fx::spr::CHALK).count();
    for i in 0..30 { fx.emitter(7, Emitter::WeakPoint, p); step(&mut fx, &mut s, DT, i as f32 * DT) } assert_eq!(marks(&s), 1);
    fx.event(&GameEvent::ObjectDestroyed { object: 0, pos: p + vec3(0.3, 2.0, 0.0), half: vec3(2.0, 4.0, 2.0), surface: pal_core::Surface::Wood }, &c, 1);
    fx.emitter(7, Emitter::WeakPoint, p); step(&mut fx, &mut s, DT, 0.6); assert_eq!(marks(&s), 0);
    for i in 0..30 { fx.emitter(7, Emitter::WeakPoint, p + Vec3::X * 6.0); step(&mut fx, &mut s, DT, 0.7 + i as f32 * DT) } assert_eq!(marks(&s), 1, "the next tree gets its mark");
}
#[test] fn broken_furniture_is_safe_and_leaves_nothing() {
    use pal_core::living::{BreakKind::*, LivingEvent}; let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam;
    for what in [Timber, Crockery, Books, Goods, Cushion, Screen, Plumbing, Appliance, Lamp, Tin, Straw] { for (pos, half) in [(vec3(0.0, 1.0, 6.0), Vec3::splat(0.5)), (Vec3::splat(f32::NAN), Vec3::ONE), (Vec3::ZERO, Vec3::splat(1e9))] { fx.living(&LivingEvent::Broke { object: 1, what, pos, half }, &c) } step(&mut fx, &mut s, DT, 0.0) }
    assert!(fx.stats().alive > 60); for i in 0..600 { step(&mut fx, &mut s, DT, i as f32 * DT) } assert!(s.lights.is_empty(), "{} lights", s.lights.len()); assert!(!s.particles.iter().any(|p| p.sprite == pal_fx::spr::FABRIC), "pages still in the air after ten seconds");
}

/// The crown goes from the outside in over about a second, and half of its leaves are still there, flat on the ground, three seconds later.
#[test] fn the_crown_sheds_from_the_outside_in() {
    use pal_core::living::LivingEvent as L; let mut fx = Fx::without_atlas(); let mut s = scene(); let cam = s.cam; let mid = vec3(5.5, 0.0, 0.0); let leaf = |p: &Particle| p.sprite == pal_fx::spr::LEAF_A || p.sprite == pal_fx::spr::LEAF_B;
    fx.living(&L::TreeBreak { object: 7, from: Vec3::ZERO, to: vec3(8.0, 0.0, 0.0), crown: 2.5, leaf: Some([70, 106, 37]) }, &cam); let mut seen = vec![]; let mut near = vec![];
    for i in 0..210 { s.particles.clear(); step(&mut fx, &mut s, DT, i as f32 * DT); let v: Vec<f32> = s.particles.iter().filter(|p| leaf(p)).map(|p| (Vec3::from(p.pos) - mid).with_y(0.0).length()).collect(); seen.push(v.len()); near.push(v.iter().filter(|d| **d < 0.9).count()) }
    println!("leaves in the air or down: {:?}, within 0.9 m of the middle {:?}", [seen[3], seen[12], seen[24], seen[40], seen[180]], [near[3], near[12], near[24], near[40]]);
    assert!(seen[12] > seen[3] && seen[40] > seen[12] + 20 && near[12] * 6 < seen[12] && near[40] > near[12]); assert!(seen[180] * 3 > seen[40], "{} of {}", seen[180], seen[40]);
    // the leaves on the ground, not those that drift by anyway; a stretch over 0.1 mm is what the renderer takes as a direction, below it the leaf would face the camera
    let down: Vec<&Particle> = s.particles.iter().filter(|p| leaf(p) && p.pos[1] - ground(p.pos[0], p.pos[2]) < 0.15).collect(); let flat = down.iter().filter(|p| Vec3::from(p.stretch).length() > 1e-4 && p.stretch[1].abs() < 1e-3).count(); assert!(down.len() > 60 && flat == down.len(), "{flat} of {} lie", down.len());
}
/// The fire of a shot stays on the drawn muzzle in every picture, also while the gun is still coming up; without the call it stays where the event put it.
#[test] fn fire_stays_on_the_drawn_muzzle() {
    let cam = Camera { pos: vec3(0.0, 1.6, 6.0), ..scene().cam }; let shot = |item| GameEvent::Shot { actor: 1, item, muzzle: vec3(0.0, 1.0, 0.0), dir: Vec3::X };
    for item in [ItemKind::AssaultRifle, ItemKind::PumpShotgun, ItemKind::Sniper] { for told in [true, false] {
        let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam = cam; let mut seen = 0; let mut worst = 0.0f32; fx.event(&shot(item), &cam, 0);
        for i in 0..5 { let m = vec3(0.1, 1.0 + 0.12 * i as f32, 0.0); let dir = vec3(1.0, 0.1 * i as f32, 0.0).normalize(); if told { fx.gun(1, m, dir, None) } step(&mut fx, &mut s, DT, i as f32 * DT);
            let at = if told { m } else { vec3(0.0, 1.0, 0.0) }; for p in s.particles.iter().filter(|p| p.sprite == pal_fx::spr::STAR_A || p.sprite == pal_fx::spr::STAR_A + 1) { seen += 1; worst = worst.max(Vec3::from(p.pos).distance(at)) } }
        println!("{item:?}, told {told}: flash in {seen} pictures, at most {worst:.3} m from the muzzle"); assert!(seen >= 2 && worst < 0.08, "{item:?} {told}: {seen} {worst}");
    } }
    let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam = cam; for v in [Vec3::splat(f32::NAN), Vec3::ZERO] { fx.event(&shot(ItemKind::Smg), &cam, 0); fx.gun(1, v, v, Some(v)); step(&mut fx, &mut s, DT, 0.0) }
    // cases leave the port they are told, to the right; those of the compact SMG drop out of the underside
    for (item, down) in [(ItemKind::AssaultRifle, false), (ItemKind::CompactSmg, true)] {
        let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam = cam; let port = vec3(-0.3, 1.1, 0.05); fx.event(&shot(item), &cam, 0); let mut at = vec![];
        for i in 0..6 { fx.gun(1, vec3(0.0, 1.0, 0.0), Vec3::X, Some(port)); step(&mut fx, &mut s, DT, i as f32 * DT); at.extend(s.particles.iter().filter(|p| p.sprite == pal_fx::spr::CASING).map(|p| Vec3::from(p.pos))) }
        println!("{item:?}: case {at:?}"); assert!(at.len() >= 5 && at[0].distance(port) < 0.1, "{item:?}"); let e = at[at.len() - 1] - port; assert!(if down { e.y < -0.03 && e.z.abs() < 0.06 } else { e.z > 0.08 && e.y > 0.03 }, "{item:?} {e}");
    }
    // an empty magazine falls and lies on the ground
    use pal_fx::Chunk; let half = vec3(0.03, 0.1, 0.015); let c = Chunk { mesh: MeshId(9), pos: vec3(0.0, 1.2, 0.0), rot: Quat::IDENTITY, half, mass: 1.0, tint: Vec4::ONE, tint2: Vec4::ONE }; fx.drop_part(c, vec3(0.3, -0.4, 0.0), vec3(1.0, 0.0, 2.0), None); fx.drop_part(Chunk { pos: Vec3::splat(f32::NAN), ..c }, Vec3::ZERO, Vec3::ZERO, None);
    for i in 0..150 { s.instances.clear(); step(&mut fx, &mut s, DT, i as f32 * DT) } assert_eq!(s.instances.len(), 1); let p = s.instances[0].1.xform.w_axis; assert!((p.y - ground(p.x, p.z) - half.z).abs() < 0.03, "{p}");
}
#[test] fn a_cut_tree_bursts_once_and_late() {
    use pal_core::living::LivingEvent as L; let cam = scene().cam; let alive = |e: &[(bool, L)]| { let mut fx = Fx::without_atlas(); let mut s = scene(); for (plain, l) in e { fx.living(l, &cam); if *plain { fx.event(&GameEvent::ObjectDestroyed { object: 7, pos: vec3(0.0, 4.0, 0.0), half: vec3(1.5, 4.0, 1.5), surface: Surface::Wood }, &cam, 0) } } step(&mut fx, &mut s, DT, 0.0); fx.stats().alive };
    let crack = |object| L::TreeCrack { object, pos: vec3(0.0, 0.5, 0.0), dir: Vec3::X, height: 8.0, radius: 0.4 };
    let (one, two) = (alive(&[(true, crack(7))]), alive(&[(true, crack(8))])); assert!(one > 10 && two > one + 40, "cut {one}, another tree's burst {two}");
    let (from, to) = (Vec3::ZERO, vec3(8.0, 0.0, 0.0)); let leafy = alive(&[(false, L::TreeBreak { object: 7, from, to, crown: 2.5, leaf: Some([90, 130, 40]) })]); let bare = alive(&[(false, L::TreeBreak { object: 7, from, to, crown: 2.5, leaf: None })]); assert!(leafy > bare + 60, "{leafy} {bare}");
    let nan = Vec3::splat(f32::NAN); for l in [L::TreeDown { object: 1, from: nan, to, crown: 1.0, speed: 30.0, surface: Surface::Grass, leaf: None }, L::TreeDown { object: 1, from, to: from, crown: 1e9, speed: 1e9, surface: Surface::Water, leaf: Some([0; 3]) }, L::TreeFall { object: 1, pos: Vec3::ZERO, dir: Vec3::ZERO, height: 1e9 }] { alive(&[(false, l)]); }
}
#[test] fn flag_cloth_settles_stays_and_leaves_the_view_free() {
    let mut reg = pal_core::asset::MeshRegistry::new(); pal_fx::register(&mut reg); let (feet, eye) = (vec3(0.0, 0.0, 0.0), vec3(0.0, 1.2, 4.0)); let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam = Camera { pos: eye, ..s.cam };
    fx.victory(feet, eye); fx.update(DT, 0.0, &|_, _| 0.0, &mut s); assert!(s.instances.is_empty(), "no meshes, no cloth"); fx.set_cloth(&reg); fx.victory(feet, eye);
    // a flat roof at 3 m over everything west of x = -2
    let roof = |a: Vec3, b: Vec3| !(a.x < -2.0 && a.y.max(b.y) > 3.0 && a.y.min(b.y) < 3.0); let (mut first, mut last, mut most) = (99.0f32, 0.0, 0);
    for i in 0..60 * 40 { let t = i as f32 * DT; s.instances.clear(); fx.update_with(DT, t, &|_, _| 0.0, &roof, &mut s); most = most.max(s.instances.len());
        for (_, x) in &s.instances { let q = x.xform.w_axis.truncate(); assert!(x.xform.is_finite() && q.y > 0.0 && !(q.x.abs() < 1.0 && (0.0..4.5).contains(&q.z)), "in the line of sight: {q}"); if q.y < 1.8 { first = first.min(t) } if x.xform != x.prev { last = t } } }
    println!("cloth: at head height after {first:.1} s, last one still after {last:.1} s, {most} in view at once"); assert!(last < 14.0 && first > 0.8 && s.instances.len() > 12);
    for (_, x) in &s.instances { let q = x.xform.w_axis; let y = if q.x < -2.0 { 3.0 } else { 0.0 }; assert!((q.y - y).abs() < 0.02, "{q}") }
    fx.clear(); s.instances.clear(); fx.update(DT, 41.0, &|_, _| 0.0, &mut s); assert!(s.instances.is_empty());
}

#[test] fn a_short_tracer_is_seen_and_an_edit_has_the_shape_of_the_part() {
    let cam = scene().cam; let mut fx = Fx::without_atlas(); let mut s = scene(); step(&mut fx, &mut s, DT, 0.0); let mut seen = 0;
    fx.event(&GameEvent::Tracer { actor: 1, item: ItemKind::AssaultRifle, from: vec3(-2.0, 1.0, 0.0), to: vec3(2.0, 1.0, 0.0) }, &cam, 0); for i in 0..12 { step(&mut fx, &mut s, DT, i as f32 * DT); if s.particles.iter().any(|p| p.sprite == pal_fx::spr::STREAK && p.additive > 0.9) { seen += 1 } } println!("tracer over 4 m: {seen} frames"); assert!(seen >= 3, "{seen}");
    let high = |k: PieceKind| { let mut fx = Fx::without_atlas(); let mut s = scene(); let pos = vec3(0.0, 0.0, 0.0); fx.event(&GameEvent::PiecePlaced { actor: 1, piece: 3, kind: k, res: Resource::Wood, pos }, &cam, 0); for i in 0..200 { step(&mut fx, &mut s, DT, i as f32 * DT) } fx.event(&GameEvent::EditConfirm { actor: 1, pos }, &cam, 0); for i in 0..9 { step(&mut fx, &mut s, DT, 4.0 + i as f32 * DT) } s.particles.iter().filter(|p| p.sprite == pal_fx::spr::SPARKLE).map(|p| p.pos[1]).fold(0.0, f32::max) };
    let (w, f) = (high(PieceKind::Wall), high(PieceKind::Floor)); assert!(f < 0.6 && w > f, "wall {w} floor {f}");
}

#[test] fn only_a_fast_tool_draws_a_trace() {
    let run = |speed: f32, walk: f32| { let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam.pos = vec3(0.0, 1.6, 4.0); fx.update(DT, 0.0, &ground, &mut s); let mut n = 0; for i in 0..20 { let a = i as f32 * DT * speed / 0.9; let feet = vec3(i as f32 * DT * walk, 0.0, 0.0); fx.tool_head(0, feet, feet + vec3(0.9 * a.sin(), 1.2 + 0.9 * a.cos(), -0.4)); step(&mut fx, &mut s, DT, i as f32 * DT); n += s.particles.iter().filter(|p| p.sprite == pal_fx::spr::VEIL).count() } for i in 0..12 { step(&mut fx, &mut s, DT, 1.0 + i as f32 * DT) } assert!(!s.particles.iter().any(|p| p.sprite == pal_fx::spr::VEIL), "it must be gone"); n };
    let (fast, slow, walking) = (run(14.0, 0.0), run(3.0, 0.0), run(0.0, 7.0)); assert!(fast > 60 && slow == 0 && walking == 0, "{fast} {slow} {walking}");
}

/// A pickaxe blow as it is drawn: from the hip up behind the shoulder, over it, down in front. The trace belongs to the last part only and stays clear of the body.
#[test] fn a_blow_leaves_its_trace_in_front_of_the_body() {
    // seen from the side: x = forward, y = height above the feet
    let way = [(0.25, 0.95), (0.0, 1.1), (-0.3, 1.5), (-0.42, 1.9), (-0.38, 2.1), (-0.1, 2.25), (0.25, 2.2), (0.6, 2.0), (0.9, 1.65), (0.95, 1.6), (0.95, 1.6), (0.95, 1.6)]; let mut n = [0; 2];
    let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam.pos = vec3(0.0, 1.6, 4.0); step(&mut fx, &mut s, DT, 0.0);
    for (i, (x, y)) in way.into_iter().enumerate() { fx.tool_head(0, Vec3::ZERO, vec3(x, y, 0.0)); step(&mut fx, &mut s, DT, i as f32 * DT); for p in s.particles.iter().filter(|p| p.sprite == pal_fx::spr::VEIL) { n[(i > 6) as usize] += 1; assert!(p.pos[0] > 0.2, "picture {i}: trace at {:?}", p.pos) } }
    println!("trace pieces: {} before the blow, {} in it", n[0], n[1]); assert!(n[0] == 0 && n[1] >= 4, "{n:?}");
}

/// The same blow as the game really draws it at 60 Hz: three pictures from the back to the bark. The piece that jumps from behind the shoulder to the front must not be drawn.
#[test] fn a_blow_in_three_pictures_draws_nothing_past_the_head() {
    let way = [(0.2, 0.9), (-0.3, 0.8), (-0.75, 1.3), (-0.8, 1.9), (0.1, 2.05), (0.75, 1.95), (0.95, 1.5), (0.95, 1.45)]; let mut n = 0; let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam.pos = vec3(0.0, 1.6, 4.0); step(&mut fx, &mut s, DT, 0.0);
    for (i, (x, y)) in way.into_iter().enumerate() { fx.tool_head(0, Vec3::ZERO, vec3(x, y, 0.35)); step(&mut fx, &mut s, DT, i as f32 * DT); for p in s.particles.iter().filter(|p| p.sprite == pal_fx::spr::VEIL) { n += 1; assert!(p.pos[0] > 0.05, "picture {i}: trace at {:?}", p.pos) } }
    println!("trace pieces in a fast blow: {n}"); assert!(n > 0);
}

/// A sweep round his side, as the game swings: he looks along +X, the tool comes from behind on his right. The trace begins in front of him.
#[test] fn a_sideways_blow_is_traced_in_front_only() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); s.cam.pos = vec3(0.0, 1.6, 5.0); step(&mut fx, &mut s, DT, 0.0); let mut n = 0; let look = pal_fx::Swimmer { actor: 0, pos: Vec3::ZERO, vel: Vec3::ZERO, yaw: -std::f32::consts::FRAC_PI_2, swim: Default::default(), hands: None };
    for i in 0..9 { let a = (150.0 - 25.0 * i.min(6) as f32).to_radians(); fx.swimmer(&look); fx.tool_head(0, Vec3::ZERO, vec3(1.15 * a.cos(), 1.7 - 0.05 * i as f32, 0.85 * a.sin())); step(&mut fx, &mut s, DT, i as f32 * DT); for p in s.particles.iter().filter(|p| p.sprite == pal_fx::spr::VEIL) { n += 1; assert!(p.pos[0] > 0.6, "picture {i}: trace beside or behind him at {:?}", p.pos) } }
    println!("trace pieces of a sideways blow: {n}"); assert!(n > 0);
}

#[test] fn a_broken_wall_clears_the_view() {
    use pal_fx::{Chunk, Shatter};
    // a wall 4 m wide and high, struck from 2 and from 5 m; the camera is 3.4 m behind and 0.6 m beside the player
    for d in [2.0f32, 5.0] {
        let mut fx = Fx::without_atlas(); let mut s = scene(); let me = vec3(0.0, 0.0, d); s.cam = Camera { pos: me + vec3(0.6, 1.9, 3.4), ..s.cam }; let cam = s.cam;
        let list: Vec<Chunk> = (0..16).map(|i| Chunk { mesh: pal_core::MeshId(1), pos: vec3((i % 4) as f32 - 1.5, (i / 4) as f32 + 0.5, 0.0), rot: Quat::IDENTITY, half: vec3(0.5, 0.5, 0.06), mass: 2.0, tint: Vec4::ONE, tint2: Vec4::ONE }).collect();
        fx.shatter(&Shatter { pos: vec3(0.0, 2.0, 0.0), half: vec3(2.0, 2.0, 0.1), surface: Surface::Brick, from: Some(me + Vec3::Y * 1.2), floor: None }, &list, &cam); let (mut big, mut least, mut most) = (0.0f32, 99.0f32, 0); let mut last = vec![];
        for i in 0..90 { s.instances.clear(); step(&mut fx, &mut s, DT, i as f32 * DT); most = most.max(s.instances.len()); let mut mid = 0;
            for (_, x) in &s.instances { let q = x.xform.w_axis.truncate(); let k = x.xform.x_axis.truncate().length(); big = big.max(0.5 * k); let v = q - cam.pos; if k > 0.05 { least = least.min(v.length()) } let z = -v.z; if z > 0.0 && (v.y / z).abs() < 0.12 && (v.x / z).abs() < 0.12 { mid += 1 } } last.push(mid); }
        println!("wall from {d} m: {most} pieces, largest half {big:.2} m, nearest to the lens {least:.2} m, in the middle: at once {}, after 0.3 s {}, after 0.45 s {}; per tick from 0.25 s {:?}", last[0], last[18], last[27], &last[15..28]);
        assert!(most > 60 && big < 0.3 && least > 1.2, "{most} {big} {least}"); assert!(last[27] <= 2, "{last:?}");
    }
}

#[test] fn fragments_never_reach_the_lens() {
    // an explosion behind the wall drives the pieces at the player and the camera behind him; each must fade over several frames, never blink out
    use pal_fx::{Chunk, Shatter}; let mut fx = Fx::without_atlas(); let mut s = scene(); let me = vec3(0.0, 0.0, 1.2); s.cam = Camera { pos: me + vec3(0.5, 1.8, 2.6), ..s.cam }; let cam = s.cam;
    let list: Vec<Chunk> = (0..36).map(|i| Chunk { mesh: MeshId(1), pos: vec3((i % 6) as f32 * 0.6 - 1.5, (i / 6) as f32 * 0.6 + 0.3, 0.0), rot: Quat::IDENTITY, half: vec3(0.3, 0.3, 0.05), mass: 0.8, tint: Vec4::ONE, tint2: Vec4::ONE }).collect();
    fx.shatter(&Shatter { pos: vec3(0.0, 2.0, 0.0), half: vec3(2.0, 2.0, 0.1), surface: Surface::Brick, from: Some(vec3(0.0, 1.5, -2.0)), floor: None }, &list, &cam); let (mut least, mut gone, mut drop, mut blink) = (99.0f32, 36, 0.0f32, 0.0f32); let mut old: Vec<(Vec3, f32)> = vec![];
    for i in 0..120 { s.instances.clear(); step(&mut fx, &mut s, DT, i as f32 * DT); let now: Vec<(Vec3, f32)> = s.instances.iter().map(|(_, x)| (x.xform.w_axis.truncate(), x.xform.x_axis.truncate().length())).collect(); gone = gone.min(now.len());
        // every piece against itself: its instance carries where and how large it was one frame ago. Neighbours that cross must not be taken for one another
        for (_, x) in &s.instances { drop = drop.max(x.prev.x_axis.truncate().length() - x.xform.x_axis.truncate().length()) }
        for o in &old { if !s.instances.iter().any(|(_, x)| x.prev.w_axis.truncate().distance(o.0) < 1e-4) { blink = blink.max(o.1) } }
        for &(q, k) in &now { if k > 0.25 { least = least.min(q.distance(cam.pos)) } } old = now; }
    println!("towards the lens: nearest at more than a quarter size {least:.2} m, {} of 36 gave way, largest loss of size in one frame {drop:.2}, largest that vanished {blink:.2}", 36 - gone);
    assert!(least > 0.9 && gone < 36 && drop < 0.25 && blink < 0.25, "{least} {gone} {drop} {blink}");
}

#[test] fn loot_lands_with_its_weight() {
    let run = |item, speed: f32, surface| { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); let c = s.cam; fx.event(&GameEvent::ItemLanded { id: 1, item, pos: vec3(0.0, 0.0, 0.0), nrm: Vec3::Y, speed, surface }, &c, 0); step(&mut fx, &mut s, DT, 0.0); fx.stats().alive };
    let (gun, bounce, ammo) = (run(ItemKind::AssaultRifle, 5.0, Surface::Grass), run(ItemKind::AssaultRifle, 1.5, Surface::Grass), run(ItemKind::AmmoLight, 5.0, Surface::Grass)); assert!(gun > bounce && gun > ammo && bounce > 0, "{gun} {bounce} {ammo}");
    for s in [Surface::Water, Surface::Metal, Surface::Snow, Surface::Sand] { assert!(run(ItemKind::AssaultRifle, 5.0, s) > 0, "{s:?}") } run(ItemKind::Medkit, f32::NAN, Surface::Grass);
}

/// The dust of a fallen roof comes from the end that hit the ground, whichever end that is, and stays low.
#[test] fn a_roof_lands_on_its_low_end() {
    use pal_core::sandbox::*; for (tilt, side) in [(0.45f32, -1.0f32), (-0.45, 1.0)] {
        let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); let c = s.cam; let far = c.pos + c.fwd() * 16.0; let y = ground(far.x, far.z); let pos = vec3(far.x, y + 2.4, far.z);
        fx.event(&GameEvent::Sandbox(SandboxEvent::RoofDown { pos, half: vec3(5.0, 0.28, 3.5), rot: Quat::from_rotation_z(tilt) }), &c, 0); step(&mut fx, &mut s, DT, 0.0); step(&mut fx, &mut s, DT, DT);
        let v: Vec<Vec3> = s.particles.iter().map(|p| Vec3::from(p.pos)).filter(|q| q.distance(pos) < 12.0).collect(); assert!(v.len() > 60, "{}", v.len()); let mean = v.iter().copied().sum::<Vec3>() / v.len() as f32; assert!((mean.x - pos.x) * side > 3.5, "{tilt}: {mean} {pos}"); assert!(mean.y < y + 0.8, "{mean}");
    }
}

#[test] fn a_grenade_at_rest_smokes_until_it_goes_off() {
    let run = |bang: bool| { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); let c = s.cam; let (p, far) = (vec3(0.0, 0.1, 4.0), vec3(0.0, 0.1, 90.0)); let mut seen = [0usize; 3]; fx.event(&GameEvent::GrenadeThrown { actor: 1, pos: p, vel: Vec3::ZERO }, &c, 0);
        for i in 0..260 { if i == 60 && bang { fx.event(&GameEvent::Explosion { pos: p, radius: 0.1 }, &c, 0) } if i == 200 { fx.event(&GameEvent::ProjectileTrail { pos: far, vel: Vec3::X }, &c, 0) } step(&mut fx, &mut s, DT, i as f32 * DT); let coral = s.particles.iter().filter(|q| q.additive > 0.9 && (Vec3::from(q.pos) - p - Vec3::Y * 0.3).length() < 0.01).count(); seen[if i < 60 { 0 } else if i < 147 { 1 } else { 2 }] += coral } seen };
    let (a, b) = (run(false), run(true)); assert!(a[0] > 80 && a[1] > 150 && a[2] < 4, "burns until its time is up: {a:?}"); assert!(b[0] > 80 && b[1] == 0 && b[2] == 0, "gone with the bang: {b:?}")
}
