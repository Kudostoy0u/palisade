//! Every bridge of the island, as the plan lists them: a bot's truck and buggy cross it both ways, and none goes a long way round.
mod common;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{bot::*, *};
use std::sync::Arc;

/// Metres before and behind the bridge between which a trip starts and ends: the first with room for a car.
const RUN_UP: std::ops::RangeInclusive<i32> = 14..=30;
/// The real meshes with PAL_REAL=1 (after `cargo run -p pal_world --features props --example cache_props`), otherwise stand-ins of the same size.
fn meshes() -> MeshRegistry { if std::env::var_os("PAL_REAL").is_some() { pal_world::proxy::dev_registry() } else { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); r } }
struct Crossing { ok: bool, way: f32, straight: f32, secs: f32, hits: Vec<String>, end: DriveState }

#[test] fn bots_cross_every_bridge() {
    let r = meshes(); let g = pal_world::generate_layout(1, &r, pal_world::places::NEW_ON); let list: Vec<(String, Vec2, Vec2)> = g.plan.roads.iter().flat_map(|q| q.bridges.iter().map(|b| (q.name.clone(), b.0, b.1))).collect(); let w = Arc::new(g.world);
    let new = || { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s.events.clear(); s }; let s = new(); let map = DriveMap::build(&s); assert!(!list.is_empty(), "the plan has no bridges");
    let foot = |end: Vec2, other: Vec2| { let d = (end - other).normalize_or(Vec2::X); RUN_UP.map(|k| end + d * k as f32).map(|p| vec3(p.x, s.phys.ground(p.x, p.y), p.y)).find(|p| map.room_at(*p) > 0) };
    let cross = |kind: VehicleKind, a: Vec3, b: Vec3| { let mut s = new(); let d = b - a; let mut v = Vehicles::new(&mut s, &[Spot { kind, pos: a, yaw: (-d.x).atan2(-d.z) }]); assert!(v.board(&mut s, 0, 0, Some(0))); let mut pl = Planner::new(); let mut dr = Driver::new(0, 1.0); dr.go(b, 6.0); let mut c = Crossing { ok: false, way: 0.0, straight: vec2(d.x, d.z).length(), secs: 0.0, hits: vec![], end: DriveState::Driving };
        for k in 0..7200 { pl.work(&map, 1500); let o = dr.tick(&s, &v.cars[0], &map, &mut pl); c.end = o.state; c.secs = k as f32 / 60.0; if o.state != DriveState::Driving { break } let mut i = common::idle(&s); i[0] = o.input; let was = v.cars[0].body.pos; common::tick(&mut v, &mut s, &mut i); let p = v.cars[0].body.pos; c.way += p.distance(was); if common::vehicle(&s.events, |e| matches!(e, VehicleEvent::Impact { speed, .. } if *speed > 3.0)) > 0 { c.hits.push(format!("[{:.0}, {:.0}]", p.x, p.z)) } s.events.clear(); for a in &mut s.actors { a.health = 100.0 } }
        c.ok = c.end == DriveState::Arrived && c.way < c.straight * 1.3 + 15.0; c };
    let mut bad = 0; for (name, a, b) in &list { let (Some(p), Some(q)) = (foot(*a, *b), foot(*b, *a)) else { println!("{name}, bridge {a:.0} to {b:.0}: no room for a car before it"); bad += 1; continue };
        let cross = &cross; let all: Vec<_> = std::thread::scope(|t| { let h: Vec<_> = [(VehicleKind::Truck, p, q), (VehicleKind::Truck, q, p), (VehicleKind::Buggy, p, q), (VehicleKind::Buggy, q, p)].into_iter().map(|(k, a, b)| t.spawn(move || (k, a, cross(k, a, b)))).collect(); h.into_iter().map(|h| h.join().expect("thread")).collect() });
        for (kind, from, c) in all { println!("{name}, bridge {a:.0} to {b:.0}, {kind:?} from {from:.0}: {:?} after {:.0} s, {:.0} m driven, {:.0} m straight, hits {:?}{}", c.end, c.secs, c.way, c.straight, c.hits, if c.ok { "" } else { "  <-- NO" }); if !c.ok { bad += 1 } } }
    println!("{} bridges", list.len()); assert_eq!(bad, 0, "crossings that fail or go a long way round");
}
