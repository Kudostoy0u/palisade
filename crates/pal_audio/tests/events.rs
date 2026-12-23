//! Shared random event source (also used by examples/stress.rs).
#![allow(dead_code)]
use pal_core::*;
/// everything the game can throw at us
pub fn random_event(r: &mut math::Rng, c: Vec3) -> GameEvent {
    use GameEvent::*; let pos = c + vec3(r.range(-90.0, 90.0), r.range(-8.0, 12.0), r.range(-90.0, 90.0)); let actor = r.below(20) as u32; let nrm = Vec3::Y; let item = ItemKind::ALL[r.below(ITEM_KINDS)]; let gun = ItemKind::ALL[1 + r.below(7)];
    let surface = [Surface::Grass, Surface::Dirt, Surface::Sand, Surface::Rock, Surface::Snow, Surface::Wood, Surface::Brick, Surface::Metal, Surface::Concrete, Surface::Glass, Surface::Foliage, Surface::Fabric, Surface::Water, Surface::Flesh, Surface::Shield][r.below(15)];
    let res = [Resource::Wood, Resource::Brick, Resource::Metal][r.below(3)]; let kind = [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid][r.below(4)]; let half = Vec3::splat(r.range(0.3, 5.0));
    match r.below(52) {
        0..=5 => Shot { actor, item: gun, muzzle: pos, dir: Vec3::X }, 6 => Tracer { actor, item: gun, from: pos, to: c - (pos - c) }, 7..=9 => Impact { pos, nrm, surface }, 10 | 11 => Damage { target: r.below(3) as u32, by: Some(r.below(3) as u32), amount: r.range(5.0, 120.0), head: r.chance(0.3), shield: r.chance(0.5), pos },
        12 => ShieldBreak { actor: actor % 3, pos }, 13 => Eliminated { actor: actor % 4, by: Some(0), item: Some(gun), pos }, 14 => Swing { actor, pos }, 15 | 16 => HarvestHit { actor: actor % 2, pos, nrm, surface, res, amount: 5, crit: r.chance(0.5) }, 17 => ObjectDestroyed { object: 1, pos, half, surface },
        18 | 19 => PiecePlaced { actor, piece: 1, kind, res, pos }, 20 => PieceHit { piece: 1, pos, res }, 21 => PieceDestroyed { piece: 1, kind, res, pos, half }, 22 => EditStart { actor: 0 }, 23 => EditSelect { actor: 0 }, 24 => EditConfirm { actor, pos }, 25 => BuildDenied { actor: 0 },
        26..=28 => Footstep { actor, pos, surface, loud: r.f() }, 29 => Jump { actor, pos }, 30 => Land { actor, pos, speed: r.range(2.0, 25.0), surface }, 31 => ReloadStart { actor, item: gun, pos }, 32 => ReloadShell { actor, pos }, 33 => ReloadEnd { actor, item: gun, pos }, 34 => PumpAction { actor, pos },
        35 => Swap { actor, item, pos }, 36 => Pickup { actor: actor % 2, item, rarity: [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary][r.below(5)], pos }, 37 => ChestOpened { pos }, 38 => SupplySpawned { pos }, 39 => SupplyLanded { pos }, 40 => Explosion { pos, radius: r.range(2.0, 7.0) },
        41 => ProjectileTrail { pos, vel: Vec3::X * 40.0 }, 42 => ConsumeStart { actor, item, pos }, 43 => ConsumeEnd { actor, item, pos }, 44 => GliderOpen { actor, pos }, 45 => GrenadeThrown { actor, pos, vel: Vec3::X * 20.0 }, 46 => ConsumeCancelled { actor, item, pos }, 47..=50 => if r.chance(0.25) { let (door, loud, by) = (1, r.f(), Some(actor)); Living(match r.below(6) { 0 => LivingEvent::DoorOpen { door, actor: by, pos, surface, burst: r.chance(0.6), loud }, 1 => LivingEvent::DoorClose { door, actor: by, pos, surface, loud }, 2 => LivingEvent::DoorShut { door, pos, surface, loud }, 3 => LivingEvent::DoorStop { door, pos, surface, loud }, 4 => LivingEvent::DoorKnock { door, actor, pos, surface }, _ => LivingEvent::DoorRattle { door, actor, pos, surface } }) } else if r.chance(0.7) { Vehicle(vehicle_event(r, pos, actor, surface)) } else { use pal_core::sandbox::{SandboxEvent::*, *}; let (food, tank) = (Food::ALL[r.below(4)], 1); Sandbox(match r.below(6) { 0 => EatStart { actor, food, pos }, 1 => EatEnd { actor, food, amount: 5.0, shield: false, pos }, 2 => FuelHit { tank, by: None, pos, nrm: Vec3::Y }, 3 => FuelAlarm { tank, pos, secs: 2.2 }, 4 => FuelBlast { tank, by: None, pos, radius: 6.0, drum: r.chance(0.5) }, _ => FireOut { pos } }) }, _ => StormDamage { actor: 0 },
    }
}
/// anything a vehicle can report
pub fn vehicle_event(r: &mut math::Rng, pos: Vec3, actor: u32, surface: Surface) -> VehicleEvent {
    use VehicleEvent::*; let vehicle = r.below(6) as u32; let speed = r.range(0.0, 25.0); let (nrm, dir) = (Vec3::Y, Vec3::X);
    match r.below(17) { 0 => Enter { vehicle, actor, seat: 0, pos }, 1 => Exit { vehicle, actor, pos }, 2 => SeatChange { vehicle, actor, seat: 1 }, 3 => EngineStart { vehicle, pos }, 4 => EngineStop { vehicle, pos }, 5 => EngineStall { vehicle, pos }, 6 => Shift { vehicle, gear: 2, pos }, 7 => Horn { vehicle, on: r.chance(0.5), pos }, 8 => Impact { vehicle, pos, nrm, speed, surface }, 9 => Smash { vehicle, pos, dir, speed, surface },
        10 => Land { vehicle, pos, speed, air: r.f(), surface }, 11 => Splash { vehicle, pos, speed }, 12 => Ram { vehicle, actor, by: None, pos, dir, speed }, 13 => Condition { vehicle, stage: r.below(5) as u8, pos }, 14 => FireWarning { vehicle, secs: 4.0, pos }, 15 => WreckBlast { vehicle, kind: VehicleKind::ALL[r.below(3)], pos }, _ => Refuelled { vehicle, fuel: 1.0, pos } }
}
pub fn snapshot(id: u32, kind: VehicleKind, pos: Vec3) -> VehicleSnapshot {
    let w = WheelSnapshot { contact: pos, nrm: Vec3::Y, grounded: true, surface: Some(Surface::Dirt), skid: 0.0, load: 1.0 };
    VehicleSnapshot { id, kind, pos, rot: Quat::IDENTITY, vel: Vec3::ZERO, occupied: true, driver: None, engine: true, rpm: 0.0, load: 0.0, gear: 1, wheels: [w; 4], airborne: false, brake: false, horn: false, lights: false, wade: 0.0, plane: 0.0, health: 1.0, fuel: 1.0, stage: 0, fuse: None, exhaust: pos, bonnet: pos }
}
/// six busy vehicles around `c`: more than there are voices for
pub fn fleet(t: f32, c: Vec3) -> Vec<VehicleSnapshot> {
    (0..6u32).map(|i| { let a = t * 0.3 + i as f32; let mut v = snapshot(i, VehicleKind::ALL[i as usize % 3], c + vec3(a.cos(), 0.0, a.sin()) * (12.0 + 14.0 * i as f32)); v.vel = vec3(-a.sin(), 0.0, a.cos()) * 14.0; v.rpm = 0.5 + 0.5 * (t * 0.7 + i as f32).sin(); v.load = (t * 1.3 + i as f32).sin(); v.plane = v.rpm; for w in &mut v.wheels { w.skid = 0.6; w.surface = Some(if i % 2 == 0 { Surface::Concrete } else { Surface::Dirt }) } v.horn = i == 0 && t % 4.0 < 1.0; if i == 1 { v.stage = 3; v.fuse = Some(4.0 - t % 4.0) } v }).collect()
}
/// three people swimming around `c`, one of them the player
pub fn swimmers(t: f32, c: Vec3) -> Vec<pal_audio::Swimmer> { (0..3u32).map(|i| pal_audio::Swimmer { actor: i, pos: c + vec3(i as f32 * 6.0, -1.6, 0.0), water: pal_core::water::SwimState { phase: (t * (0.6 + 0.2 * i as f32)).fract(), effort: 0.5 * i as f32, depth: 1.1, under: 2.0, level: c.y - 0.5, afloat: true } }).collect() }
