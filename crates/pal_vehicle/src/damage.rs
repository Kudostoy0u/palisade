//! What happens when things meet: crashes, people and builds in the way, fire and the blast at the end.
use crate::{drive::Touch, world::*};
use pal_core::{math::*, phys::*, sandbox::SANDBOX_PROP, *};
use pal_sim::*;

/// Below this closing speed nothing and nobody is hurt: more than anybody walks.
pub const SAFE: f32 = 5.0;
/// Damage to the vehicle, and to each person in it, for a crash at `v` m/s.
pub fn car(v: f32) -> f32 { let k = (v - SAFE).max(0.0); k * k * 0.85 }
pub fn person(v: f32) -> f32 { ((v - 10.0).max(0.0) * 3.4).min(95.0) }
/// Damage to somebody who is hit at `v` m/s.
pub fn hit(v: f32) -> f32 { ((v - SAFE).max(0.0) * 3.3).min(80.0) }
/// Things of the island weaker than this give way; walls of houses, trees and rocks stand.
pub const LIGHT: f32 = 125.0;
/// Seconds between the last hit point and the blast.
pub const FUSE: f32 = 5.0;
pub const BLAST: f32 = 6.5;
const BLAST_DAMAGE: f32 = 95.0;
/// The one who damaged a vehicle last keeps the credit this long.
const CREDIT: f32 = 15.0;
/// Somebody thrown ahead of a vehicle is not hit again until they have been apart this long, s
pub(crate) const MEETING: f32 = 1.4;

/// Stage of `VehicleEvent::Condition` for a share of health.
pub fn stage(k: f32) -> u8 { if k > 0.6 { 0 } else if k > 0.3 { 1 } else if k > 0.0 { 2 } else { 3 } }
pub(crate) fn hurt(sim: &mut Sim, c: &mut Car, d: f32, by: Option<ActorId>) {
    if c.wreck() || !(d > 0.0) || matches!(sim.phase, Phase::Lobby | Phase::Over) { return } if let Some(b) = by { c.by = Some((b, sim.time)) }
    // shooting a burning vehicle shortens the fuse, never below half a second
    if let Some(f) = &mut c.fuse { *f = f.min((*f - d * 0.01).max(0.5)); return }
    c.health = (c.health - d).max(0.0); let s = stage(c.health / c.spec().health); if s <= c.stage { return } c.stage = s; let pos = c.body.at(c.spec().bonnet); sim.events.push(GameEvent::Vehicle(VehicleEvent::Condition { vehicle: c.id, stage: s, pos }));
    if s == 3 { c.fuse = Some(FUSE); c.wake(); sim.events.push(GameEvent::Vehicle(VehicleEvent::FireWarning { vehicle: c.id, secs: FUSE, pos })) }
}
impl Vehicles {
    /// The vehicle hit something at `v`: it and everybody in it pay once.
    pub(crate) fn crash(&mut self, sim: &mut Sim, c: &mut Car, v: f32) {
        if c.cool > 0.0 { return } hurt(sim, c, car(v), None); let d = person(v); if d <= 0.0 { return }
        for a in c.seats.iter().flatten() { let p = sim.actors.get(*a as usize).map_or(c.body.pos, |a| a.center()); sim.harm(*a, None, d, p, None, false); }
        c.cool = 0.5;
    }
    /// Two vehicles met, `w` seen from `c`, which had the velocity `v0` before. Each suffers by how hard it is thrown, so the lighter one more. Whoever
    /// brought the speed gets the credit for what happens to the other one, and none for his own dents. The same from either side.
    pub(crate) fn collide(&mut self, sim: &mut Sim, c: &mut Car, w: &Touch, v0: Vec3) {
        let Some(o) = vehicle_of(w.owner).and_then(|v| self.cars.get_mut(v as usize)) else { return }; let mine = -v0.dot(w.n); let theirs = w.vn - mine; let (mc, mo) = (c.spec().mass, o.spec().mass); let (dc, d_o) = (c.driver(), o.driver());
        for (x, other, by) in [(&mut *c, mo, if theirs > mine { d_o } else { None }), (o, mc, if mine >= theirs { dc } else { None })] {
            if x.cool > 0.0 { continue } let dv = w.vn * 1.35 * other / (mc + mo); hurt(sim, x, car(dv), by); let d = person(dv); if d <= 0.0 { x.cool = 0.12; continue } x.cool = 0.5;
            for a in x.seats.iter().flatten() { let p = sim.actors.get(*a as usize).map_or(x.body.pos, |a| a.center()); sim.harm(*a, by, d, p, None, false); } }
    }
    /// Light things and builds in the way: broken if the blow is stronger than they are, else damaged. True when something vanished.
    pub(crate) fn smash(&mut self, sim: &mut Sim, c: &mut Car, touch: &[Touch]) -> bool {
        let mut gone = false; let mut done: [Option<Owner>; 6] = [None; 6]; let mut n = 0;
        for t in touch { if t.vn < 3.0 || t.n.y > 0.8 || n >= done.len() || done[..n].contains(&Some(t.owner)) || c.smash_cool > 0.0 && c.dented == Some(t.owner) { continue }
            if sim.spares(c.driver(), t.owner) { continue } // a mate's wall stands like a rock
            let hp = match t.owner { Owner::Piece(id) => match sim.build.pieces.get(&id) { Some(p) => p.hp, None => continue }, Owner::Object(o) => match (sim.world.objects.get(o as usize).and_then(|w| w.harvest), sim.objects.get(o as usize)) { (Some(h), Some(s)) if h.hp < LIGHT && s.alive => s.hp, _ => continue }, _ => continue };
            // the whole front counts, not the corner that happened to touch first
            let v = touch.iter().filter(|q| q.owner == t.owner).map(|q| q.vn).fold(0.0, f32::max).max(-c.body.vel.dot(t.n)); done[n] = Some(t.owner); n += 1; let blow = c.spec().ram * v * v; let surface = sim.surface_at(t.owner, t.p); let dir = c.body.vel.normalize_or(c.body.fwd());
            if blow >= hp { sim.harm_solid(t.owner, hp + 1.0, t.p); gone = true; let keep = (1.0 - 0.75 * hp / blow).max(0.05).sqrt(); c.body.vel -= t.n * c.body.vel.dot(t.n) * (1.0 - keep); sim.events.push(GameEvent::Vehicle(VehicleEvent::Smash { vehicle: c.id, pos: t.p, dir, speed: v, surface })); hurt(sim, c, car(v * (1.0 - keep)) + 2.0, None) }
            else if v > SAFE { sim.harm_solid(t.owner, blow, t.p); c.smash_cool = 0.3; c.dented = Some(t.owner) } }
        gone
    }
    /// People in the way are thrown aside; hurt only above walking speed, once per meeting.
    pub(crate) fn ram(&mut self, sim: &mut Sim, c: &mut Car) {
        let sp = c.body.vel.length(); if sp < 2.0 { return } let s = c.spec(); let r = s.size.length() * 0.5 + 1.2; let mid = c.middle(); let half = s.size * 0.5; let inv = c.body.rot.inverse();
        for i in 0..sim.actors.len() { let a = &sim.actors[i]; if !a.alive || self.riders.get(i).is_some_and(|r| r.car.is_some()) || !matches!(a.mv.mode, MoveMode::Ground | MoveMode::Glide) || a.mv.pos.distance_squared(mid) > r * r { continue }
            let Some((p, d)) = [0.4, 0.95, 1.5].iter().find_map(|y| { let p = a.mv.pos + Vec3::Y * *y; let q = inv * (p - mid); let d = q - q.clamp(-half, half); (d.length() < 0.38 + sp * DT).then_some((p, d)) }) else { continue };
            let out = c.body.rot * d; if out.normalize_or_zero().y > 0.8 { continue } let rel = c.body.vel_at(p) - a.mv.vel; let flat = vec3(rel.x, 0.0, rel.z); let dir = if vec2(out.x, out.z).length() > 0.02 { vec3(out.x, 0.0, out.z).normalize() } else { flat.normalize_or(c.body.fwd()) }; let v = flat.dot(dir); if v < 2.0 { continue }
            let id = a.id; if let Some(x) = c.rammed.iter_mut().find(|x| x.0 == id && x.1 > 0.0) { x.1 = MEETING; continue } if let Some(x) = c.rammed.iter_mut().min_by(|a, b| a.1.total_cmp(&b.1)) { *x = (id, MEETING) }
            let by = c.driver(); let push = (flat.normalize_or(dir) * 0.6 + dir * 0.6).normalize_or(dir) * v * 1.05; let a = &mut sim.actors[i]; a.mv.vel = a.mv.vel.clamp_length_max(8.0); a.mv.knock(push + Vec3::Y * (2.0 + v * 0.22).min(6.5));
            sim.events.push(GameEvent::Vehicle(VehicleEvent::Ram { vehicle: c.id, actor: id, by, pos: p, dir, speed: v })); let d = hit(v); if d > 0.0 { sim.harm(id, by, d, p, None, false); } }
    }
    /// Fire runs down to the blast.
    pub(crate) fn burn(&mut self, sim: &mut Sim, c: &mut Car) { let Some(f) = &mut c.fuse else { return }; *f -= DT; if *f <= 1e-4 { self.blow(sim, c) } }
    fn blow(&mut self, sim: &mut Sim, c: &mut Car) {
        c.fuse = None; c.stage = 4; c.health = 0.0; c.engine = false; let at = c.middle(); let by = c.by.filter(|b| sim.time - b.1 < CREDIT).map(|b| b.0); let me = c.owner();
        sim.events.push(GameEvent::Vehicle(VehicleEvent::Condition { vehicle: c.id, stage: 4, pos: at })); sim.events.push(GameEvent::Explosion { pos: at, radius: BLAST }); sim.events.push(GameEvent::Vehicle(VehicleEvent::WreckBlast { vehicle: c.id, kind: c.kind, pos: at }));
        let near = |d: f32| if d > BLAST { 0.0 } else { remap(d, 1.5, BLAST, BLAST_DAMAGE, 12.0) }; let inside = c.seats;
        for a in inside.into_iter().flatten() { self.leave(sim, c, a as usize, true); }
        for i in 0..sim.actors.len() { let a = &sim.actors[i]; if !a.alive || a.mv.pos.distance_squared(at) > (BLAST + 2.0).powi(2) { continue } let id = a.id; let m = a.center();
            let d = if inside.contains(&Some(id)) { BLAST_DAMAGE } else if [m, a.mv.eye()].iter().any(|q| sim.phys.line_clear(at, *q, |o| o == me)) { near((m.distance(at) - 0.3).max(0.0)) } else { 0.0 }; if d <= 0.0 { continue }
            if sim.harm(id, by, d, m, None, false) && sim.actors[i].alive && self.aboard(id).is_none() { let push = (m - at).normalize_or(Vec3::Y); sim.actors[i].mv.knock((push + Vec3::Y * 0.6) * 7.0 * d / BLAST_DAMAGE) } }
        for o in &mut self.cars { if o.id == c.id || o.cols.is_empty() { continue } let k = near((o.body.pos.distance(at) - 1.6).max(0.0)); if k > 0.0 && sim.phys.line_clear(at, o.body.pos, |w| vehicle_of(w).is_some()) { hurt(sim, o, k * 2.5, by); o.body.vel += ((o.body.pos - at).normalize_or(Vec3::Y) + Vec3::Y * 0.5) * 5.0 * k / BLAST_DAMAGE; o.wake() } }
        let r = BLAST * 0.65; for o in sim.phys.overlap_owners(at - r, at + r) { if matches!(o, Owner::Piece(_) | Owner::Object(_)) || matches!(o, Owner::Prop(p) if p >= SANDBOX_PROP && vehicle_of(o).is_none()) { sim.harm_solid(o, 260.0, at) } }
        c.body.vel += Vec3::Y * 4.5; c.body.ang += c.body.rot * vec3(1.1, 0.3, 0.9); c.wake();
    }
}
