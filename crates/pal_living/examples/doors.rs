//! Doors on the real island: how many hang, which doorways are cramped, what a tick costs, and whether bots get through.
//! `cargo run --release -p pal_living --example doors -- [minutes of AI match] [seed]`
use pal_core::{phys::Owner, *};
use pal_living::*;
use pal_sim::*;
use std::{sync::Arc, time::Instant};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let mins = a.first().copied().unwrap_or(0.0); let seed = a.get(1).copied().unwrap_or(1.0) as u64;
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); let t = std::time::Instant::now(); pal_living::models::register(&mut reg); pal_living::shards::register(&mut reg); pal_living::trees::register(&mut reg); println!("models registered in {:.0} ms", t.elapsed().as_secs_f32() * 1e3); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg);
    let mut w = pal_world::generate(1, &reg); let t = Instant::now(); let r = furnish(&mut w, &reg, 1);
    println!("furnish {:.0} ms: {} doorways, {} doors, {} start open, {} one-way, {} cramped, {} without a mesh; {} objects", t.elapsed().as_secs_f32() * 1e3, r.doorways, r.hung, r.open, r.one_way, r.cramped.len(), r.no_mesh, w.objects.len());
    println!("small things: {:?}", r.stock);
    let mut by: std::collections::BTreeMap<String, u32> = Default::default(); let what = |o: Option<Owner>| match o { Some(Owner::Object(i)) => reg.asset(w.objects[i as usize].mesh).name.clone(), Some(Owner::Prop(_)) => "locker".into(), Some(Owner::Terrain) => "ground".into(), Some(_) => "other".into(), None => "nothing".into() };
    println!("cramped: {} inside, {} outside", r.cramped.iter().filter(|c| c.inner).count(), r.cramped.iter().filter(|c| !c.inner).count());
    for p in &r.cramped { let c = vec2(p.pos.x, p.pos.z); let poi = w.pois.iter().min_by(|a, b| a.pos.distance(c).total_cmp(&b.pos.distance(c))).map_or("", |p| p.name.as_str()); for o in p.by { *by.entry(what(o)).or_default() += 1 }
        println!("  ground {:.1}, floor {:.1}: cramped {:.1} yaw {:.2} {} {poi}: out {:.2} rad ({}), in {:.2} ({})", w.terrain.hf.height(p.pos.x, p.pos.z), p.pos.y, p.pos, p.yaw, if p.inner { "inner" } else { "OUTER" }, p.free[0], what(p.by[0]), p.free[1], what(p.by[1])) }
    println!("in the way: {by:?}");
    let w = Arc::new(w); let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed, bots: 49, ground_start: true }); let t = Instant::now(); let mut l = Living::new(&s, &reg);
    println!("Living::new {:.1} ms, {} doors, {} without a wall", t.elapsed().as_secs_f32() * 1e3, l.doors.all.len(), l.doors.all.iter().filter(|d| d.host.is_none()).count());
    // doors worth a picture: front doors that start closed, with open ground 6 m in front of them
    for poi in &w.pois { let mut c: Vec<_> = l.doors.all.iter().filter(|d| d.closed() && d.host.is_some_and(|h| reg.asset(w.objects[h as usize].mesh).name.contains("wall_door")) && vec2(d.hinge.pos.x, d.hinge.pos.z).distance(poi.pos) < poi.radius).filter(|d| { let m = d.hinge.middle(0.0); let e = m - d.hinge.inward() * 6.0; (s.phys.ground(e.x, e.z) - d.hinge.pos.y).abs() < 0.6 && s.phys.line_clear(e + Vec3::Y * 0.4, m - d.hinge.inward() * 0.2, |_| false) }).collect(); c.sort_by(|a, b| a.object.cmp(&b.object));
        if let Some(d) = c.first() { let m = d.hinge.middle(0.0); let e = m - d.hinge.inward() * 6.0; println!("picture: {} object {} door {:.1}, stand at ({:.1}, {:.1}) yaw {:.2}; {} such doors", poi.name, d.object, m, e.x, e.z, math::wrap_angle(d.hinge.yaw + std::f32::consts::PI), c.len()) } }
    // every door through its whole swing, in both directions, forty at a time
    let n = l.doors.all.len(); let idle: Vec<InputFrame> = s.actors.iter().map(|_| InputFrame::default()).collect(); let (mut worst, mut sum, mut ticks) = (0.0f32, 0.0f32, 0u32); let mut stuck = 0;
    for c in (0..n).collect::<Vec<_>>().chunks(40) { for side in [1.0, -1.0] { for &k in c { if l.doors.all[k].goal == 0.0 { l.doors.open(&mut s, k, side, None, false, 0.5); } } for _ in 0..70 { let t = Instant::now(); l.before(&mut s, &idle); l.after(&mut s); let e = t.elapsed().as_secs_f32() * 1e3; worst = worst.max(e); sum += e; ticks += 1; s.events.clear(); }
        stuck += c.iter().filter(|&&k| l.doors.all[k].state == DoorState::Swing).count(); for &k in c { let o = l.doors.all[k].object; if l.doors.all[k].goal != 0.0 { l.doors.toggle(&mut s, 0, o) } } for _ in 0..70 { l.before(&mut s, &idle); l.after(&mut s); s.events.clear() } } }
    println!("40 leaves swinging at once: {:.4} ms average, {worst:.3} ms worst; {stuck} still swinging after 1.2 s; {} not closed at the end", sum / ticks as f32, l.doors.all.iter().filter(|d| !d.closed()).count());
    let t = Instant::now(); for _ in 0..6000 { l.before(&mut s, &idle); l.after(&mut s) } println!("all at rest, 50 actors: {:.5} ms per tick", t.elapsed().as_secs_f32() * 1e3 / 6000.0);
    let _ = mins;
}
