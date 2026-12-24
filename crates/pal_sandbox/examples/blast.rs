//! Blows up every pump of the island in turn with somebody standing beside it, and says what hurts them, when, and where it came from.
//! `cargo run --release -p pal_sandbox --example blast [distance, 11] [match seed, 7] [world seed, 1]`
use glam::*;
use pal_core::*;
use pal_sandbox::{fuel::*, *};
use pal_sim::*;
use std::sync::Arc;

fn main() {
    let arg = |k| std::env::args().nth(k).and_then(|s| s.parse::<f32>().ok()); let (far, seed, world) = (arg(1).unwrap_or(11.0), arg(2).unwrap_or(7.0) as u64, arg(3).unwrap_or(1.0) as u64); let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_build::register(&mut r); pal_world::register(&mut r); pal_sandbox::register(&mut r); let w = Arc::new(pal_world::generate(world, &r));
    let start = || { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.phase = Phase::Playing; s }; let sites = { let s = start(); Sites::plan(&s.world, &r, &s.phys, seed) }; let new = || { let mut s = start(); let sb = Sandbox::with_sites(&mut s, sites.clone(), seed); (s, sb) }; let n = sites.tanks.len(); let (mut tries, mut hurt) = (0, 0);
    for k in 0..n { if sites.tanks[k].kind != TankKind::Pump { continue }
        for a in (0..16).step_by(2) { let (mut s, mut sb) = new(); let p = sb.fuel.tanks[k].pos; let a = a as f32 * 0.3927; let q = p + vec3(a.cos(), 0.0, a.sin()) * far; let q = vec3(q.x, s.phys.ground(q.x, q.z), q.z); let mut c = vec![]; s.phys.capsule_contacts(q + Vec3::Y * 0.9, q + Vec3::Y * 1.5, 0.4, &mut c, |_| false); if !c.is_empty() || (q.y - p.y).abs() > 2.0 { continue }
            tries += 1; s.actors[1].mv.pos = vec3(0.0, 60.0, 0.0); let yaw = math::dir_to_yaw_pitch((p - q).with_y(0.0).normalize_or(Vec3::X)).0; let me = &mut s.actors[0]; me.mv = pal_move::MoveState::spawn(q, yaw, MoveMode::Ground); me.health = 100.0; me.shield = 0.0; me.bot = false; let mid = sb.fuel.tanks[k].mid(); sb.fuel.damage(&mut s, k, Some(0), 90.0, mid, Vec3::X);
            let mut say = vec![]; let mut boom = 0; let mut rang: Vec<(u32, usize)> = vec![]; for t in 0..780 { let mut v = [InputFrame { yaw, ..Default::default() }, InputFrame::default()]; sb.before(&mut s, &mut v); s.step(&v); sb.after(&mut s);
                for e in &s.events { match e { GameEvent::Sandbox(SandboxEvent::FuelAlarm { tank, .. }) => rang.push((*tank, t)), GameEvent::Sandbox(SandboxEvent::FuelBlast { tank, pos, .. }) => { if boom == 0 { boom = t } let since = rang.iter().rev().find(|r| r.0 == *tank).map_or(0, |r| t - r.1); say.push(format!("  tick {t}: {:?} {tank} blows up {:.1} m away, {:.1} s after its alarm", sb.fuel.tanks[*tank as usize].kind, pos.distance(q), since as f32 / 60.0)) }
                    GameEvent::Damage { target: 0, amount, .. } => { hurt += 1; let near = sb.fuel.fires.iter().map(|f| (f.pos.distance(q) - f.r, f.r)).min_by(|a, b| a.0.total_cmp(&b.0)); say.push(format!("  tick {t}: LOST {amount:.0}, health {:.0}; edge of the nearest fire {near:.1?} m away", s.actors[0].health)) } _ => {} } } s.events.clear(); sb.changed.clear() }
            if say.iter().any(|s| s.contains("LOST")) { println!("pump {k} at {p:.0}, standing at {q:.1}, direction {:.0} degrees, first blast at tick {boom}", a.to_degrees()); for l in &say { println!("{l}") } } } }
    println!("{tries} places at {far} m, {hurt} times somebody lost health");
}
