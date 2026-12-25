//! Whoever presses the key gets out within two seconds, wherever the vehicle lies. A driver who cannot leave his seat holds back a release.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{tune::spec, *};
use std::sync::Arc;
use VehicleKind::*;

/// Two seconds, in ticks.
const SOON: usize = 120;
/// So far may a person touch into things, metres: the test's body is a little wider than the one that walks.
const INSIDE: f32 = 0.15;
/// Presses once; how many ticks until he is out, and how deep he sticks in things two seconds later, standing still. `keys`: what he goes on pressing.
fn leave(v: &mut Vehicles, s: &mut Sim, keys: Vec2) -> Option<(usize, f32, String)> {
    let deep = |s: &Sim| { let p = s.actors[0].mv.pos; let mut c = vec![]; s.phys.capsule_contacts(p + Vec3::Y * 0.43, p + Vec3::Y * 1.44, 0.36, &mut c, |_| false); c.iter().map(|c| (c.depth, c.owner)).max_by(|a, b| a.0.total_cmp(&b.0)) };
    for t in 0..=SOON { s.actors[0].health = 100.0; for c in &mut v.cars { c.health = 1e9 } play(v, s, 1, |_, _, _, k| { k[0].mv = keys; k[0].use_pressed = t == 0 }); if v.aboard(0).is_none() { assert!(s.actors[0].seat.is_none()); let from = s.actors[0].mv.pos; let at_once = deep(s); let mut soon = None; let mut last = None;
        for i in 0..120 { s.actors[0].health = 100.0; hold(v, s, 1, 0.0, 0.0, false); last = deep(s); if i == 30 { soon = last } }
        return Some((t, last.map_or(0.0, |l| l.0), format!("at once {at_once:.2?}, after 0.5 s {soon:.2?}, after 2 s {last:.2?}, from {from:.1} to {:.1}, vehicle at {:.1} with {:.1} m/s", s.actors[0].mv.pos, v.cars[0].body.pos, v.cars[0].body.vel.length()))) } } None
}
/// Every fifth moment of 1,920 random drives over the island: is there a way out? Where there is none, and at the end of every drive, he presses the key.
#[test] fn from_every_place_on_the_island() {
    let r = island_meshes(); let w = Arc::new(pal_world::generate(1, &r)); let (r, w) = (&r, &w);
    let all: Vec<_> = std::thread::scope(|q| { let h: Vec<_> = (0..16u64).map(|seed| q.spawn(move || {
        let new = || { let mut s = Sim::new(w.clone(), r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s.events.clear(); s }; let mut s = new(); let mut g = math::Rng::new(seed + 1); let (mut near, mut t) = (vec![], vec![]); let (mut looks, mut shut, mut most, mut deep, mut bad) = (0, 0, 0, 0.0f32, vec![]);
        for run in 0..120 { let k = [Truck, Buggy, Buggy, Skiff][run % 4]; let sp = spec(k);
            let at = (0..4000).find_map(|_| { let p = g.in_disc() * 900.0; let y = s.phys.ground(p.x, p.y); let l = s.water_level(p.x, p.y); let wet = l.map_or(0.0, |l| l - y); if k == Skiff { if wet < 1.5 { return None } } else if wet > 0.0 || s.phys.hf.normal(p.x, p.y).y < 0.9 { return None }
                let yaw = g.range(0.0, 6.28); let o = vec3(p.x, l.unwrap_or(y).max(y) + 0.35, p.y); let b = drive::Body::new(sp, o, Quat::from_rotation_arc(Vec3::Y, if wet > 0.0 { Vec3::Y } else { s.phys.hf.normal(p.x, p.y) }) * Quat::from_rotation_y(yaw)); s.phys.gather(b.pos - 4.0, b.pos + 4.0, &mut near); drive::touches(sp, &b, &s.phys.hf, &near, &mut t); t.is_empty().then_some(Spot { kind: k, pos: vec3(p.x, y, p.y), yaw }) });
            let Some(at) = at else { bad.push(format!("no room for {k:?}")); continue }; let mut v = Vehicles::new(&mut s, &[at]); s.actors[0].mv.mode = MoveMode::Ground; s.actors[0].health = 100.0; if !v.board(&mut s, 0, 0, Some(0)) { bad.push(format!("{seed}/{run} {k:?} at {:.0}: does not get in", at.pos)); v.remove_all(&mut s); continue }
            let (mut x, mut y) = (0.0, 1.0); for t in 0..400 { if t % 25 == 0 { x = [-1.0, 0.0, 0.0, 1.0][g.below(4)]; y = if g.chance(0.92) { 1.0 } else { -1.0 } } v.cars[0].health = 1e9; s.actors[0].health = 100.0; hold(&mut v, &mut s, 1, x, y, false); if v.aboard(0).is_none() { break } if t % 5 == 0 { looks += 1; if !v.way_out(&s, 0) { shut += 1; break } } }
            if v.aboard(0).is_some() { let b = v.cars[0].body; match leave(&mut v, &mut s, vec2(x, y)) { Some((t, d, how)) => { most = most.max(t); deep = deep.max(d); if d > INSIDE { bad.push(format!("{seed}/{run} {k:?} at {:.0}: out, but {how}", b.pos)) } } None => bad.push(format!("{seed}/{run} {k:?} at {} yaw {:.2} up {:.2}: still inside", b.pos, b.yaw(), b.up())) } }
            v.remove_all(&mut s); s.events.clear(); let a = &s.actors[0]; if !a.stands() { println!("  {seed}/{run} {k:?}: down after getting out, alive {}, at {:.0}, ground {:.0}, vehicle at {:.0}", a.alive, a.mv.pos, s.phys.ground(a.mv.pos.x, a.mv.pos.z), v.cars.first().map_or(Vec3::ZERO, |c| c.body.pos)); s = new() } } (looks, shut, most, deep, bad) })).collect(); h.into_iter().map(|h| h.join().expect("thread")).collect() });
    let bad: Vec<_> = all.iter().flat_map(|a| &a.4).collect(); println!("{} moments of 1,920 drives, {} without a place at once; longest wait {} ticks, deepest {:.2} m, {} faults", all.iter().map(|a| a.0).sum::<usize>(), all.iter().map(|a| a.1).sum::<usize>(), all.iter().map(|a| a.2).max().unwrap_or(0), all.iter().map(|a| a.3).fold(0.0, f32::max), bad.len()); for b in bad.iter().take(20) { println!("  {b}") } assert!(bad.is_empty());
}
/// Upright, on either side, on the roof, nose down; in the open, between two walls, in a box of four, under a low ceiling, in a box with a lid; on land and in water; from every seat.
#[test] fn from_tight_places() {
    let mut r = reg(); r.add("lid", mesh::bbox(vec3(16.0, 0.3, 16.0), 0.0, 1), vec![Shape::boxy(Vec3::ZERO, vec3(16.0, 0.3, 16.0))]); let turn = std::f32::consts::FRAC_PI_2; let (mut n, mut waits, mut cramped, mut bad) = (0, 0, 0, vec![]); let (mut near, mut t) = (vec![], vec![]);
    for k in VehicleKind::ALL { let sp = spec(k); for wet in [false, true] { for (what, walls, lid) in [("open", 0, false), ("two walls", 2, false), ("four walls", 4, false), ("lid", 0, true), ("walls and lid", 2, true), ("box with a lid", 4, true)] { for (lie, q) in [("upright", Quat::IDENTITY), ("left side", Quat::from_rotation_z(turn)), ("right side", Quat::from_rotation_z(-turn)), ("roof", Quat::from_rotation_z(2.0 * turn)), ("nose down", Quat::from_rotation_x(-0.9))] {
        let ext = |d: Vec3| [Vec3::X * sp.size.x, Vec3::Y * sp.size.y, Vec3::Z * sp.size.z].iter().map(|a| (q * *a).dot(d).abs()).sum::<f32>() * 0.5; let (w, l, h) = (ext(Vec3::X) + 0.62, ext(Vec3::Z) + 0.62, ext(Vec3::Y) * 2.0); let floor = if wet { -2.5 } else { Y };
        let mut th: Vec<Thing> = vec![]; if walls >= 2 { for z in [-6.0, 0.0, 6.0] { th.push(("block", vec3(-w, 0.0, z), turn, 0.0)); th.push(("block", vec3(w, 0.0, z), turn, 0.0)) } } if walls >= 4 { for x in [-6.0, 0.0, 6.0] { th.push(("block", vec3(x, 0.0, -l), 0.0, 0.0)); th.push(("block", vec3(x, 0.0, l), 0.0, 0.0)) } } if lid { th.push(("lid", vec3(0.0, h + 0.55, 0.0), 0.0, 0.0)) }
        for seat in 0..k.seats() { let mut s = arena_in(&r, world(&r, 4.0, |_, _| floor, true, &th), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); s.actors[0].mv.mode = MoveMode::Ground; let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); let up = v.cars[0].body; let name = format!("{k:?} {} {what}, {lie}, seat {seat}", if wet { "in water" } else { "on land" });
            v.cars[0].body = drive::Body::new(sp, vec3(0.0, floor + 0.1, 0.0), Quat::IDENTITY); if !v.board(&mut s, 0, 0, Some(seat as u8)) { bad.push(format!("{name}: does not get in")); continue } let mut b = up; b.rot = q; let mut free = false; for i in 0..60 { b.pos = q * (b.pos * 0.0) + vec3(0.0, floor + 0.05 * i as f32 + 0.3, 0.0) - q * (sp.mid - sp.com); s.phys.gather(b.pos - 5.0, b.pos + 5.0, &mut near); near.retain(|x| x.owner != v.cars[0].owner()); drive::touches(sp, &b, &s.phys.hf, &near, &mut t); if t.is_empty() { free = true; break } } if !free { continue }
            v.cars[0].body = b; v.cars[0].asleep = false; n += 1; hold(&mut v, &mut s, 20, 0.0, 0.0, false); if v.aboard(0).is_none() { continue } match leave(&mut v, &mut s, Vec2::ZERO) { None => bad.push(format!("{name}: still inside")), Some((t, d, how)) => { if t > 1 { waits += 1 } if d > INSIDE { if lid { cramped += 1 } else { bad.push(format!("{name}: out after {t} ticks, but {how}")) } } } } } } } } }
    println!("{n} tight places, {waits} had to wait, {cramped} under a lid too low for a person ended inside something, {} faults", bad.len()); for b in bad.iter().take(30) { println!("  {b}") } assert!(n > 400 && bad.is_empty());
}
/// While the vehicle is being righted, at every moment of it.
#[test] fn while_it_is_righted() {
    let mut most = 0; for k in [Truck, Buggy] { for when in 0..40 { let (mut s, mut v) = driving(k); let b = &mut v.cars[0].body; b.pos.y += 1.6; b.rot = Quat::from_rotation_z(3.1); hold(&mut v, &mut s, 60 + when * 8, 0.0, 0.0, true); if v.aboard(0).is_none() { continue } let o = leave(&mut v, &mut s, Vec2::ZERO); assert!(o.as_ref().is_some_and(|o| o.1 < INSIDE), "{k:?} at {when}: {o:?}"); most = most.max(o.map_or(0, |o| o.0)) } } println!("while it is righted: longest wait {most} ticks");
}
