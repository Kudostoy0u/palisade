//! Places for films: from where a grappler shot ends on a high roof, from where a cast reaches the ripples, and how long every cargo line is.
//! Prints `tp X Z` and `face YAW PITCH` for scripts. `cargo run --release -p pal_sandbox --example edges [match seed] [world seed, 1]`
//! With a place behind them, `[X Z]`: every edge in reach from there, and how near the body comes to anything drawn on the way.
use glam::*;
use pal_core::*;
use pal_sandbox::{fish::*, *};
use pal_sim::*;
use std::sync::Arc;

fn main() {
    let arg = |k, d| std::env::args().nth(k).and_then(|s| s.parse().ok()).unwrap_or(d); let (seed, world): (u64, u64) = (arg(1, 7), arg(2, 1));
    let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_build::register(&mut r); pal_world::register(&mut r); pal_sandbox::register(&mut r); let w = Arc::new(pal_world::generate(world, &r));
    let mut s = Sim::new(w, &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.phase = Phase::Playing; let mut sb = Sandbox::new(&mut s, &r, seed);
    s.actors[1].mv = pal_move::MoveState::spawn(vec3(0.0, s.phys.ground(0.0, 0.0) + 0.1, 0.0), 0.0, MoveMode::Ground);
    if let (Some(x), Some(z)) = (std::env::args().nth(3).and_then(|v| v.parse::<f32>().ok()), std::env::args().nth(4).and_then(|v| v.parse::<f32>().ok())) { let q = vec2(x, z); let y = s.phys.ground(x, z);
        for k in 0..72 { let yaw = k as f32 * 5.0; s.actors[0].mv = pal_move::MoveState::spawn(vec3(x, y + 0.02, z), yaw.to_radians(), MoveMode::Ground); let bite = |p: f32| Sandbox::bite(&s, &s.actors[0], yaw.to_radians(), p.to_radians()).filter(|h| h.0.y > y + 3.0);
            // the highest point it still holds in this direction
            let Some(p) = (0..75).rev().map(|j| 4.0 + j as f32).find(|p| bite(*p).is_some()) else { continue }; println!("yaw {yaw:.0}, pitch {p:.0}"); through(&mut s, &mut sb, &r, q, yaw, p, 420) } return }
    // food: a place with three pieces or more within 2.5 m on open grass, seen from ten metres
    for food in [Food::Apple, Food::Tincap] { let v: Vec<Vec3> = sb.food.items.iter().filter(|m| m.food == food).map(|m| m.pos).collect(); let mut n = 0; for p in &v { if n > 5 { break } if v.iter().filter(|q| q.distance(*p) < 2.5).count() < 3 { continue }
        for k in 0..8 { let d = Quat::from_rotation_y(k as f32 * 0.785) * Vec3::NEG_Z; let q = *p + d * 10.0; let h = s.phys.ground(q.x, q.z); let eye = vec3(q.x, h + 1.7, q.z); let to = *p + Vec3::Y * 0.3 - eye; if s.phys.raycast(eye, to.normalize(), to.length() - 0.3, |_| false).is_some() { continue } let (y, t) = math::dir_to_yaw_pitch(to.normalize()); println!("{food:?} at {p:.1}: tp {:.1} {:.1}; face {:.0} {:.0}", q.x, q.z, y.to_degrees(), t.to_degrees()); n += 1; break } } }
    for (k, l) in sb.lines.lines.iter().enumerate() { println!("line {k}: {:.0} m, from height {:.0} to {:.0}", l.len, l.a.y, l.b.y) }
    ripples(&s, &sb); for (q, yaw, pitch) in roofs(&mut s, &mut sb) { through(&mut s, &mut sb, &r, q, yaw, pitch, 0) }
}

/// Dry places on the shore from which some power puts the lure into the ripples.
fn ripples(s: &Sim, sb: &Sandbox) {
    for spot in &sb.fish.spots { let mut best: Option<(f32, String)> = None;
        for a in 0..48 { for d in [8.0f32, 11.0, 14.0, 17.0] { let q = spot.pos + Quat::from_rotation_y(a as f32 * 0.1309) * Vec3::NEG_Z * d; let y = s.phys.ground(q.x, q.z);
            if y < spot.pos.y + 0.15 || y > spot.pos.y + 2.5 || s.phys.hf.normal(q.x, q.z).y < 0.9 { continue }
            let mv = pal_move::MoveState::spawn(vec3(q.x, y, q.z), 0.0, MoveMode::Ground); let yaw = math::dir_to_yaw_pitch((spot.pos - mv.pos).with_y(0.0).normalize_or(Vec3::X)).0;
            let near = (4..=40).map(|k| k as f32 / 40.0).map(|p| { let (e, wet) = flight(s, rod_tip(&mv, yaw), launch(yaw, 0.0, p), |_| {}); (if wet { e.distance(spot.pos) } else { 99.0 }, p) }).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((miss, p)) = near { if miss < 1.5 && best.as_ref().is_none_or(|b| miss < b.0) { best = Some((miss, format!("ripples: tp {:.1} {:.1}; face {:.1} 0; power {p:.2}, {miss:.1} m beside, {d} m out", q.x, q.z, yaw.to_degrees()))) } } } }
        if let Some((_, t)) = best { println!("{t}") } }
}

/// One shot from a place: how near the middle of the body comes to anything DRAWN on the way up (hips about 0.15 m thick to the front, so less than that looks like going through).
fn through(s: &mut Sim, sb: &mut Sandbox, reg: &MeshRegistry, q: Vec2, yaw: f32, pitch: f32, on: usize) {
    let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians()); let y = s.phys.ground(q.x, q.y); let me = &mut s.actors[0]; me.bot = false; me.alive = true; me.health = 100.0; me.mv = pal_move::MoveState::spawn(vec3(q.x, y + 0.02, q.y), yaw, MoveMode::Ground);
    let Some((hook, n)) = Sandbox::bite(s, &s.actors[0], yaw, pitch) else { println!("through: nothing in reach"); return }; println!("through: hook at {hook:.2}, normal {n:.2}");
    let mut tris: Vec<([Vec3; 3], String)> = vec![]; for o in s.world.objects.iter() { let m = &reg.meshes[o.mesh.0 as usize]; let mid = o.pos + o.rot * ((m.min + m.max) * 0.5 * o.scale); if mid.distance(hook) > (m.max - m.min).length() * 0.5 * o.scale + 6.0 { continue }
        let l = &m.lods[0]; for t in l.idx.chunks_exact(3) { let v = [t[0], t[1], t[2]].map(|i| o.pos + o.rot * (Vec3::from(l.verts[i as usize].pos) * o.scale)); if v.iter().any(|p| p.distance(hook) < 6.0) { tris.push((v, m.name.clone())) } } }
    // the shot before this one still holds the hand for a moment
    for _ in 0..40 { let mut i = [InputFrame { yaw, pitch, ..Default::default() }, InputFrame::default()]; sb.before(s, &mut i); s.step(&i); sb.after(s) }
    let me = &mut s.actors[0]; me.slots[0] = Some(Stack::new(ItemKind::Grappler, Rarity::Epic, 1)); me.selected = 1; let mut worst = (9.0f32, 0, Vec3::ZERO, 0.0, String::new()); let mut was = s.actors[0].mv.pos;
    let mut tight: Vec<(usize, f32, f32, String)> = vec![]; for t in 0..200.max(on) { let mut i = [InputFrame { yaw, pitch, fire: t == 4, fire_pressed: t == 4, ..Default::default() }, InputFrame::default()]; sb.before(s, &mut i); s.step(&i); sb.after(s); if on > 0 { for e in &s.events { if let GameEvent::Sandbox(e) = e { let e = format!("{e:?}"); if e.starts_with("Hook") { println!("through: tick {t}, {} charges left, {}", s.actors[0].slots[0].map_or(0, |k| k.mag), &e[..e.len().min(90)]) } } } } s.events.clear(); sb.changed.clear(); let now = s.actors[0].mv.pos; if t > 30 && on == 0 && s.actors[0].mv.grounded { println!("through: stands at {now:.1} after {:.2} s", t as f32 / 60.0); break }
        for k in 0..4 { let f = was.lerp(now, k as f32 * 0.25); for h in [0.35f32, 0.6, 0.9, 1.2, 1.5] { let c = f + Vec3::Y * h; for (v, name) in &tris { let d = near(c, *v); if d < 0.15 && tight.last().is_none_or(|l| l.0 < t) { tight.push((t, d, h, name.clone())) } if d < worst.0 { worst = (d, t, f, h, name.clone()) } } } } was = now }
    if on > 0 { println!("through: ends at {:.1}, on the ground {}; {} ticks under 15 cm: {:?}", s.actors[0].mv.pos, s.actors[0].mv.grounded, tight.len(), tight.iter().step_by(12).collect::<Vec<_>>()) }
    println!("through: {} triangles; nearest {:.2} m, {} at tick {}, feet {:.1}, {:.2} m above them", tris.len(), worst.0, worst.4, worst.1, worst.2, worst.3);
}
/// From a point to a triangle.
fn near(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let n = (b - a).cross(c - a); let edge = |a: Vec3, b: Vec3| { let d = b - a; let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0); p.distance(a + d * t) };
    if n.length_squared() > 1e-12 && (b - a).cross(p - a).dot(n) >= 0.0 && (c - b).cross(p - b).dot(n) >= 0.0 && (a - c).cross(p - c).dot(n) >= 0.0 { return ((p - a).dot(n) / n.length()).abs() } edge(a, b).min(edge(b, c)).min(edge(c, a))
}

/// Aims a little under the edge of whatever stands high, shoots, and keeps the shots that end on top.
fn roofs(s: &mut Sim, sb: &mut Sandbox) -> Vec<(Vec2, f32, f32)> {
    let mut rng = math::Rng::new(5); let mut found: Vec<(f32, String, (Vec2, f32, f32))> = vec![]; let pois: Vec<(String, Vec2, f32)> = s.world.pois.iter().filter(|p| p.named).map(|p| (p.name.to_string(), p.pos, p.radius)).collect();
    for (name, at, radius) in pois { let mut top: Option<(f32, String, (Vec2, f32, f32))> = None;
        for _ in 0..70 { let q = at + vec2(rng.range(-radius, radius), rng.range(-radius, radius)); let y = s.phys.ground(q.x, q.y); if s.water_level(q.x, q.y).is_some_and(|l| l > y - 0.3) { continue }
            if s.phys.raycast(vec3(q.x, y + 0.6, q.y), Vec3::Y, 12.0, |_| false).is_some() { continue } let mut c = vec![]; s.phys.capsule_contacts(vec3(q.x, y + 0.7, q.y), vec3(q.x, y + 1.5, q.y), 1.2, &mut c, |o| o == phys::Owner::Terrain); if !c.is_empty() { continue }
            for k in 0..24 { let yaw = k as f32 * 0.2618; let me = &mut s.actors[0]; me.bot = false; me.alive = true; me.health = 100.0; me.mv = pal_move::MoveState::spawn(vec3(q.x, y + 0.02, q.y), yaw, MoveMode::Ground);
                let high = |p: f32| Sandbox::bite(s, &s.actors[0], yaw, p).filter(|h| h.1.y.abs() < 0.3 && h.0.y > y + 8.0 && (16.0..42.0).contains(&h.0.distance(vec3(q.x, y, q.y))));
                let Some(p) = (0..70).rev().map(|j| (4.0 + j as f32 * 0.8).to_radians()).find(|p| high(*p).is_some()) else { continue }; let Some(h) = high(p) else { continue }; if top.as_ref().is_some_and(|t| t.0 > h.0.y - y) { continue }
                let me = &mut s.actors[0]; me.slots[0] = Some(Stack::new(ItemKind::Grappler, Rarity::Epic, 1)); me.selected = 1; let mut on = 0;
                for t in 0..300 { let mut i = [InputFrame { yaw, pitch: p, fire: t == 4, fire_pressed: t == 4, ..Default::default() }, InputFrame::default()]; sb.before(s, &mut i); s.step(&i); sb.after(s); s.events.clear(); sb.changed.clear(); if t > 30 && s.actors[0].mv.grounded { on = t; break } }
                let e = s.actors[0].mv.pos; if on > 0 && e.y > y + 8.0 { top = Some((h.0.y - y, format!("{name}: tp {:.1} {:.1}; face {:.1} {:.1}; {:.0} m up, hook {:.0} m away, on top after {:.1} s at {:.0}", q.x, q.y, yaw.to_degrees(), p.to_degrees(), e.y - y, h.0.distance(vec3(q.x, y, q.y)), on as f32 / 60.0, e), (q, yaw.to_degrees(), p.to_degrees()))) } } }
        if let Some(t) = top { found.push(t) } }
    found.sort_by(|a, b| b.0.total_cmp(&a.0)); for (_, t, _) in &found { println!("{t}") } found.into_iter().map(|f| f.2).collect()
}
