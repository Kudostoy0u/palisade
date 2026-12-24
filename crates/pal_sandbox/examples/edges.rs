//! Places for films: from where a grappler shot ends on a high roof, from where a cast reaches the ripples, and how long every cargo line is.
//! Prints `tp X Z` and `face YAW PITCH` for scripts. `cargo run --release -p pal_sandbox --example edges [match seed] [world seed, 1]`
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
    for (k, l) in sb.lines.lines.iter().enumerate() { println!("line {k}: {:.0} m, from height {:.0} to {:.0}", l.len, l.a.y, l.b.y) }
    ripples(&s, &sb); roofs(&mut s, &mut sb);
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

/// Aims a little under the edge of whatever stands high, shoots, and keeps the shots that end on top.
fn roofs(s: &mut Sim, sb: &mut Sandbox) {
    let mut rng = math::Rng::new(5); let mut found: Vec<(f32, String)> = vec![]; let pois: Vec<(String, Vec2, f32)> = s.world.pois.iter().filter(|p| p.named).map(|p| (p.name.to_string(), p.pos, p.radius)).collect();
    for (name, at, radius) in pois { let mut top: Option<(f32, String)> = None;
        for _ in 0..70 { let q = at + vec2(rng.range(-radius, radius), rng.range(-radius, radius)); let y = s.phys.ground(q.x, q.y); if s.water_level(q.x, q.y).is_some_and(|l| l > y - 0.3) { continue }
            if s.phys.raycast(vec3(q.x, y + 0.6, q.y), Vec3::Y, 12.0, |_| false).is_some() { continue } let mut c = vec![]; s.phys.capsule_contacts(vec3(q.x, y + 0.7, q.y), vec3(q.x, y + 1.5, q.y), 1.2, &mut c, |o| o == phys::Owner::Terrain); if !c.is_empty() { continue }
            for k in 0..24 { let yaw = k as f32 * 0.2618; let me = &mut s.actors[0]; me.bot = false; me.alive = true; me.health = 100.0; me.mv = pal_move::MoveState::spawn(vec3(q.x, y + 0.02, q.y), yaw, MoveMode::Ground);
                let high = |p: f32| Sandbox::bite(s, &s.actors[0], yaw, p).filter(|h| h.1.y.abs() < 0.3 && h.0.y > y + 8.0 && (16.0..42.0).contains(&h.0.distance(vec3(q.x, y, q.y))));
                let Some(p) = (0..70).rev().map(|j| (4.0 + j as f32 * 0.8).to_radians()).find(|p| high(*p).is_some()) else { continue }; let Some(h) = high(p) else { continue }; if top.as_ref().is_some_and(|t| t.0 > h.0.y - y) { continue }
                let me = &mut s.actors[0]; me.slots[0] = Some(Stack::new(ItemKind::Grappler, Rarity::Epic, 1)); me.selected = 1; let mut on = 0;
                for t in 0..300 { let mut i = [InputFrame { yaw, pitch: p, fire: t == 4, fire_pressed: t == 4, ..Default::default() }, InputFrame::default()]; sb.before(s, &mut i); s.step(&i); sb.after(s); s.events.clear(); sb.changed.clear(); if t > 30 && s.actors[0].mv.grounded { on = t; break } }
                let e = s.actors[0].mv.pos; if on > 0 && e.y > y + 8.0 { top = Some((h.0.y - y, format!("{name}: tp {:.1} {:.1}; face {:.1} {:.1}; {:.0} m up, hook {:.0} m away, on top after {:.1} s at {:.0}", q.x, q.y, yaw.to_degrees(), p.to_degrees(), e.y - y, h.0.distance(vec3(q.x, y, q.y)), on as f32 / 60.0, e))) } } }
        if let Some(t) = top { found.push(t) } }
    found.sort_by(|a, b| b.0.total_cmp(&a.0)); for (_, t) in found { println!("{t}") }
}
