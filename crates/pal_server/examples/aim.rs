//! Does a shot count for what the shooter saw? Two players on open ground: one strafes at full speed, the other holds the crosshair on the body as drawn on
//! their own screen. The share of hits must not depend on the delay. `aim [round trip ms ...]`
use glam::*;
use pal_core::*;
use pal_living::Living;
use pal_net::{client::Copy, *};
use pal_server::{host::Host, island, lab::*, room::Room};
use pal_sim::*;
use std::{cell::RefCell, rc::Rc};
fn main() {
    let mut rtts: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); if rtts.is_empty() { rtts = vec![0.0, 20.0, 60.0, 120.0, 180.0, 240.0] } let isl = island::build(1);
    for rewind in [true, false] { for (item, far) in [(ItemKind::AssaultRifle, 25.0f32), (ItemKind::AssaultRifle, 60.0), (ItemKind::Sniper, 90.0)] { for &rtt in &rtts {
        let mut host = Host::new(&isl, 3, 2, 0, 0.5, true); host.sim.storm.active = false; let c = open(&host.sim, far);
        for (i, p) in [c, c - Vec3::Z * far].into_iter().enumerate() { let a = &mut host.sim.actors[i]; let y = host.sim.phys.ground(p.x, p.z); a.mv = pal_move::MoveState::spawn(vec3(p.x, y + 0.05, p.z), 0.0, MoveMode::Ground); a.slots[0] = Some(Stack::new(item, Rarity::Rare, 1)); a.ammo = [999; 5] }
        let mut room = Room::new(host, 5); let mut ps: Vec<_> = (0..2u64).map(|k| { let (seat, w) = room.join(&Hello { protocol: PROTOCOL, build: 0, island: 0, key: 0, name: format!("P {k}"), outfit: 0 }).expect("a place"); let wire = |d| Rc::new(RefCell::new(Wire::new(k * 2 + d + 9, rtt * 0.5, if rtt > 0.0 { 5.0 } else { 0.0 }, if rtt > 0.0 { 0.02 } else { 0.0 })));
            let mut sim = Sim::new(isl.world.clone(), &isl.reg, &SimConfig { seed: 0, bots: 1, ground_start: false }); let living = Living::new(&sim, &isl.reg); let sites = pal_sandbox::Sites::plan_for(&sim.world, &isl.reg, &sim.phys, w.sites, None); let sandbox = pal_sandbox::Sandbox::with_sites(&mut sim, sites, 0); let cars = pal_vehicle::Vehicles::new(&mut sim, &[]); (seat, Client::new(&mut sim, w), sim, living, End { up: wire(0), down: wire(1), now: 0 }, 0.0f64, cars, sandbox) }).collect();
        for t in 0..60 * 60u64 { let now = t * 16_667; for a in &mut room.host.sim.actors { a.health = 100.0; a.shield = 100.0 }
            for p in &mut ps { p.4.now = now; while let Some(b) = p.4.up.borrow_mut().take(now) { room.packet(p.0, &b) } } if !rewind { for s in &mut room.seats { s.no_rewind = true } } room.tick(); for (k, b) in std::mem::take(&mut room.out) { ps[k].4.down.borrow_mut().put(now, b) }
            for (k, p) in ps.iter_mut().enumerate() { p.5 += p.1.rate(); while p.5 >= 1.0 { p.5 -= 1.0; let mut f = InputFrame::default(); let a = &p.2.actors[0]; let b = &p.2.actors[1];
                // sixty paces one way, back again, never standing still, turning at uneven moments
                if k == 1 { let s = ((t as f32 / 60.0) * 1.9 + (t as f32 / 60.0 * 0.7).sin()).sin(); f.mv = vec2(if s > 0.0 { 1.0 } else { -1.0 }, 0.0) }
                else { if a.selected != 1 { f.select_slot = Some(1) } let at = b.center(); let at = gun(item, Rarity::Rare).and_then(|g| g.projectile).filter(|x| x.0 > 1.0).map_or(at, |x| { let s = at.distance(a.mv.eye()) / x.0; at + b.mv.vel * s + Vec3::Y * 0.5 * x.1 * s * s }); let (y, q) = aim_angles_in(&a.mv, a.ads, at, &p.2.phys); f.yaw = y - a.recoil.y; f.pitch = q - a.recoil.x; f.ads = true; f.fire = t > 200 && t % 40 < 6 }
                p.1.tick(&mut Copy { sim: &mut p.2, living: &mut p.3, cars: &mut p.6, sandbox: &mut p.7 }, &f, None, &mut p.4); p.2.events.clear() } } }
        let a = &room.host.sim.actors[0]; println!("{:<13} at {far:3} m, round trip {rtt:3} ms, {}: {:3} hits of {:3} shots = {:.0} %", format!("{item:?}"), if rewind { "as seen      " } else { "not put back " }, a.hits, a.shots, a.hits as f32 / a.shots.max(1) as f32 * 100.0);
    } } }
}
/// Flat free ground: a lane `far` long and 24 m wide without anything in the way.
fn open(s: &Sim, far: f32) -> Vec3 {
    for i in 0..60_000 { let a = i as f32 * 2.399963; let r = (i as f32).sqrt() * 3.4; let (x, z) = (a.cos() * r, a.sin() * r); let h = |dx: f32, dz: f32| s.phys.ground(x + dx, z + dz); let y = h(0.0, 0.0); if y < 1.0 { continue }
        if (0..=6).all(|k| (0..5).all(|j| { let (dx, dz) = (j as f32 * 6.0 - 12.0, -far * k as f32 / 6.0); let g = h(dx, dz); (g - y).abs() < 1.2 && s.phys.raycast(vec3(x + dx, g + 1.0, z + dz), Vec3::X, 6.0, |_| false).is_none() && s.phys.raycast(vec3(x, y + 1.4, z), vec3(dx, g + 1.2 - y - 1.4, dz).normalize_or(Vec3::Y), vec2(dx, dz).length(), |_| false).is_none() })) { return vec3(x, y, z) } }
    println!("no open lane of {far} m found"); Vec3::ZERO
}
