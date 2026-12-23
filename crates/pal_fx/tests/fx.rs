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
    use pal_fx::{Chunk, Shatter, MAX_CHUNKS}; let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; let half = vec3(0.6, 0.2, 0.04);
    let mk = |p: Vec3| Chunk { mesh: MeshId(3), pos: p, rot: Quat::from_rotation_y(0.4), half, mass: 1.0, tint: Vec4::ONE, tint2: Vec4::ONE }; let list: Vec<Chunk> = (0..12).map(|i| mk(vec3((i % 4) as f32 - 1.5, 0.6 + (i / 4) as f32, 0.0))).collect();
    let sh = Shatter { pos: vec3(0.0, 2.0, 0.0), half: vec3(2.0, 2.0, 0.1), surface: Surface::Wood, from: Some(vec3(0.0, 2.0, 9.0)), floor: None }; fx.shatter(&sh, &list, &c);
    let mut run = |fx: &mut Fx, n: usize| { for _ in 0..n { s.instances.clear(); step(fx, &mut s, DT, 0.0); for (_, i) in &s.instances { assert!(i.xform.is_finite() && i.prev.is_finite()) } } s.instances.clone() };
    let first = run(&mut fx, 1); assert_eq!(first.len(), 12); let still = run(&mut fx, 170); assert_eq!(still.len(), 12);
    for (_, i) in &still { let p = i.xform.w_axis; let g = ground(p.x, p.z); assert!((p.y - g - half.z).abs() < 0.03, "rests on the ground: {} over {g}", p.y); assert!(i.xform.z_axis.y.abs() > 0.99, "lies flat"); assert!(p.z < 0.5, "driven away from the blow") }
    assert!(run(&mut fx, 130).is_empty());
    // bad input, cap, floor
    let nan = Chunk { rot: Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0), ..mk(Vec3::ZERO) }; fx.shatter(&sh, &[nan, mk(Vec3::splat(f32::NAN))], &c); assert!(run(&mut fx, 1).is_empty()); for _ in 0..30 { fx.shatter(&Shatter { floor: Some(3.0), from: None, ..sh }, &list, &c) } assert_eq!(run(&mut fx, 1).len(), MAX_CHUNKS);
    for (_, i) in run(&mut fx, 170) { assert!((i.xform.w_axis.y - 3.0 - half.z).abs() < 0.03) } fx.clear(); assert!(run(&mut fx, 1).is_empty());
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
        for (k, e) in ev.iter().enumerate() { fx.event(&GameEvent::Vehicle(*e), &c, 0); let g = car(VehicleKind::ALL[k % 3], Vec3::ZERO, Vec3::X * 9.0, Surface::Water, 1.0, 1.0); fx.vehicle(&VehicleSnapshot { vel: p, stage: (k % 6) as u8, wade: x, ..g }); fx.vehicle(&VehicleSnapshot { id: 2, wade: 0.4, stage: (k % 6) as u8, ..g }); step(&mut fx, &mut s, DT, k as f32 * DT) } step(&mut fx, &mut s, 0.0, 5.0); fx.clear(); step(&mut fx, &mut s, DT, 5.0) }
}

#[test] fn people_in_the_water() {
    use pal_core::water::*; use pal_fx::Swimmer; let at = |x: f32, depth: f32, sp: f32| Swimmer { actor: 7, pos: vec3(x, 1.0 - depth, 0.0), vel: Vec3::X * sp, yaw: -1.57, hands: None, swim: SwimState { phase: 0.2, effort: 1.0, depth, under: 1.0, level: 1.0, afloat: depth > 1.05 } };
    let calm = || { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); (fx, scene()) };
    // the plunge is announced twice and drawn once, whichever comes first
    let enter = GameEvent::Water(WaterEvent::Enter { actor: 7, pos: Vec3::Y, speed: 12.0 }); let land = GameEvent::Land { actor: 7, pos: Vec3::Y, speed: 12.0, surface: Surface::Water };
    let alive = |ev: &[&GameEvent]| { let (mut fx, mut s) = calm(); let c = s.cam; for e in ev { fx.event(e, &c, 0) } step(&mut fx, &mut s, DT, 1.0); fx.stats().alive }; let one = alive(&[&enter]); assert!(one > 20 && alive(&[&enter, &land]) == one && alive(&[&land, &enter]) == one);
    // wake while swimming; wet prints and drops after leaving; dry and forgotten in the end
    let (mut fx, mut s) = calm(); let c = s.cam; for i in 0..60 { fx.swimmer(&at(-2.0 + i as f32 * 0.05, 1.1, 3.0)); step(&mut fx, &mut s, DT, i as f32 * DT) } assert!(s.particles.iter().filter(|p| p.sprite == pal_fx::spr::VEIL).count() > 20, "two arms of a wake");
    fx.swimmer(&at(1.0, 0.0, 3.0)); fx.event(&GameEvent::Footstep { actor: 7, pos: vec3(1.0, 0.0, 0.0), surface: Surface::Concrete, loud: 0.5 }, &c, 0); step(&mut fx, &mut s, DT, 1.0); assert_eq!(s.decals.len(), 1, "a wet print");
    for i in 0..900 { fx.swimmer(&at(1.0, 0.0, 0.0)); step(&mut fx, &mut s, DT, 1.0 + i as f32 * DT) } fx.event(&GameEvent::Footstep { actor: 7, pos: vec3(1.0, 0.0, 0.0), surface: Surface::Concrete, loud: 0.5 }, &c, 0); step(&mut fx, &mut s, DT, 17.0); assert!(s.decals.is_empty(), "dry again");
    // bad numbers never reach the renderer
    let mut bad = at(0.0, 1.1, 3.0); bad.swim.level = f32::NAN; fx.swimmer(&bad); fx.event(&GameEvent::Water(WaterEvent::Stroke { actor: 7, pos: Vec3::splat(f32::INFINITY), left: true, effort: 1.0 }), &c, 0); step(&mut fx, &mut s, DT, 18.0);
}

#[test] fn sandbox_things_live_as_long_as_they_are_sent() {
    use pal_core::sandbox::*; use AmbienceKind::*; let all: Vec<Ambience> = [FuelLeak, FuelAlarm, Fire, Hose, Pool, Trolley].into_iter().enumerate().map(|(i, kind)| Ambience { key: i as u32, kind, pos: vec3(i as f32 * 2.0 - 5.0, 1.0, 0.0), dir: Vec3::X, size: 2.0, k: 0.8 }).collect();
    let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })); let mut s = scene(); for i in 0..90 { fx.sandbox(&all); step(&mut fx, &mut s, DT, i as f32 * DT) } assert!(s.particles.len() > 60 && s.lights.len() == 3, "one light each for fire, alarm and pool: {}", s.lights.len());
    for i in 0..400 { step(&mut fx, &mut s, DT, 1.5 + i as f32 * DT) } assert!(s.lights.is_empty());
    let c = s.cam; for p in [Vec3::Y, Vec3::splat(f32::NAN), Vec3::splat(1e9)] { use SandboxEvent::*; for e in [FuelHit { tank: 0, by: None, pos: p, nrm: Vec3::X }, FuelBlast { tank: 0, by: None, pos: p, radius: 8.0, drum: false }, FireOut { pos: p }, EatEnd { actor: 1, food: Food::Apple, amount: 5.0, shield: false, pos: p }, PoolPulse { actor: 1, pos: p, amount: 5.0 }, CellBurst { by: None, pos: p, radius: 4.0, amount: 20.0 }, LineSnap { line: 0, pos: p }] { fx.event(&GameEvent::Sandbox(e), &c, 0) } fx.sandbox(&[Ambience { key: 9, kind: Fire, pos: p, dir: p, size: p.x, k: 1.0 }]); step(&mut fx, &mut s, DT, 9.0) }
}

#[test] fn only_the_winner_gets_confetti() {
    let alive = |winner| { let mut fx = Fx::without_atlas(); let mut s = scene(); let c = s.cam; fx.event(&GameEvent::MatchWon { actor: winner }, &c, 0); for i in 0..30 { step(&mut fx, &mut s, DT, i as f32 * DT) } fx.stats().alive };
    assert!(alive(0) > alive(3) + 20, "{} for the winner, {} for the others", alive(0), alive(3));
}

#[test] fn no_leaves_under_a_roof() {
    let leaves = |roof: bool| { let mut fx = Fx::without_atlas(); fx.set_biome(Some(Biome { forest: 1.0, meadow: 0.0, snow: 0.0, autumn: 0.5 })); let mut s = scene(); let mut n = 0; for i in 0..240 { s.particles.clear(); s.lights.clear(); s.decals.clear(); s.instances.clear(); fx.update_with(DT, i as f32 * DT, &|_, _| 0.0, &|_, b| !(roof && b.y > 9.0), &mut s); n += s.particles.iter().filter(|p| p.sprite == pal_fx::spr::LEAF_A || p.sprite == pal_fx::spr::LEAF_B).count() } n };
    assert!(leaves(false) > 100 && leaves(true) == 0, "{} {}", leaves(false), leaves(true));
}
#[test] fn the_weak_point_is_a_mark_on_the_surface() {
    let mut fx = Fx::without_atlas(); let mut s = scene(); for i in 0..60 { fx.emitter(1, Emitter::WeakPoint, vec3(0.0, 2.0, 6.0)); s.decals.clear(); step(&mut fx, &mut s, if i < 30 { DT } else { 0.0 }, i as f32 * DT); }
    assert!(s.decals.iter().filter(|d| d.sprite == pal_fx::spr::CHALK).count() == 1 && s.decals.iter().all(|d| d.size.is_finite()));
}
