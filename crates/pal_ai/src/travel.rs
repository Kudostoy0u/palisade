//! Getting from A to B on foot: path following, blocked/stuck recovery.
use crate::nav::*;
use pal_core::{math::*, phys::Owner, *};
use pal_sim::*;

/// What the legs should do this tick.
#[derive(Clone, Copy, Default, Debug)]
pub struct Walk { /// world XZ direction, length 0..1
    pub dir: Vec2, pub jump: bool, /// something breakable is in the way: hit it
    pub dig: Option<Dig>, /// nothing works: build up
    pub ramp: bool, pub arrived: bool, /// the goal cannot be reached (best effort ended somewhere else)
    pub failed: bool, /// still on the same spot after several ways out: only another goal helps
    pub lost: bool }
#[derive(Clone, Copy, Debug)]
pub struct Dig { pub at: Vec3, pub owner: Owner, /// edit mask of a piece when we started: a new opening counts as done
    pub mask: u16 }

pub struct Travel {
    who: u32,
    goal: Vec3, has: bool, /// long-range corridor
    coarse: Vec<NavPt>, ci: usize, path: Vec<NavPt>, pi: usize, partial: bool, /// the corridor is the way round to something close (up a stair, over a bridge): walk it to its end
    round: bool, /// request outstanding: (its end is the real goal)
    asked: Option<bool>, next_ask: f32, fails: u32,
    // blocked / stuck detection
    slow: f32, mark: Vec3, mark_t: f32, pub level: u32, side: f32, side_t: f32, dig: Option<Dig>, dig_t: f32, /// what is left of the thing in the way, to see whether digging helps
    dig_hp: f32, ramp_t: f32, detour: Option<(Vec2, f32)>, hop_t: f32, idle: f32, sealed: bool, swim: (Vec2, f32), /// where he could not get out of the water
    shut_shore: Option<Vec2>,
    rut: Rut,
    /// seconds spent stuck (statistics)
    pub stuck: f32,
}
fn h(v: Vec3) -> Vec2 { vec2(v.x, v.z) }

/// Somebody who wants to be elsewhere and stays within `RUT_SIZE` metres for `RUT` seconds is in a rut.
const RUT: f32 = 3.5;
const RUT_SIZE: f32 = 1.8;
/// A swimmer covers `RUT_SIZE` in less than this. A jump ashore lasts so long. Seconds.
const AT_THE_BANK: f32 = 1.2;
const HOP_ASHORE: f32 = 0.9;

/// One spot he does not get away from.
#[derive(Clone, Copy, Default)]
struct Rut {
    at: Vec3,
    /// since the last thing he tried (seconds), and how many things he has tried
    time: f32,
    tries: u32,
}

impl Travel {
    pub fn new(who: u32) -> Self { Travel { who, goal: Vec3::ZERO, has: false, coarse: vec![], ci: 0, path: vec![], pi: 0, partial: false, round: false, asked: None, next_ask: 0.0, fails: 0, slow: 0.0, mark: Vec3::ZERO, mark_t: 0.0, level: 0, side: 1.0, side_t: 0.0, dig: None, dig_t: 0.0, dig_hp: 0.0, ramp_t: 0.0, detour: None, hop_t: 0.0, idle: 0.0, sealed: false, swim: (Vec2::ZERO, 0.0), shut_shore: None, rut: Rut::default(), stuck: 0.0 } }
    pub fn stop(&mut self, me: u32, paths: &mut PathService) { if self.has { self.has = false; self.path.clear(); self.coarse.clear(); self.asked = None; paths.cancel(me); } self.slow = 0.0; self.mark_t = 0.0; self.dig = None; }
    fn clear(&mut self) { self.path.clear(); self.pi = 0; self.coarse.clear(); self.ci = 0; self.partial = false; self.asked = None; self.fails = 0; self.next_ask = 0.0; }
    fn clear_path(&mut self) { let f = self.fails; self.clear(); self.fails = f; }
    /// One line about what the legs are up to, for logs.
    pub fn debug(&self, now: f32) -> String { format!("goal {:.0} coarse {}/{} path {}/{} partial {} asked {:?} next_ask {:+.1} fails {} slow {:.1} idle {:.1} level {} detour {} dig {}", self.goal, self.ci, self.coarse.len(), self.pi, self.path.len(), self.partial, self.asked, self.next_ask - now, self.fails, self.slow, self.idle, self.level, self.detour.is_some(), self.dig.is_some()) }
    pub fn goal(&self) -> Vec3 { self.goal }
    /// Has he tried in vain to get away from this spot?
    pub fn shut_in(&self) -> bool { self.rut.tries > 1 }
    pub fn path_ahead(&self) -> Option<Vec3> { self.path.get(self.pi).map(|p| p.p) }

    /// One tick towards `goal`; `near` = arrival radius (horizontal).
    pub fn go(&mut self, sim: &Sim, nav: &NavGrid, paths: &mut PathService, rng: &mut Rng, a: &Actor, goal: Vec3, near: f32) -> Walk {
        let now = sim.time; let p = a.mv.pos; let me = a.id; let to = h(goal - p); let d = to.length();
        // whoever floats is not there yet, even right at the goal: he only swims to get out
        if !a.mv.swimming && d < near && (goal.y - p.y).abs() < 2.2 { self.slow = 0.0; self.mark_t = 0.0; self.level = 0; self.rut = Rut::default(); return Walk { arrived: true, ..Default::default() } }
        // a moving goal keeps the old path until it is really off
        if !self.has || self.goal.distance(goal) > (d * 0.12).max(1.5) { self.clear(); paths.cancel(me); self.has = true; self.goal = goal; self.mark = p; self.mark_t = 0.0; }
        let mut out = Walk::default();
        if a.mv.swimming { self.path.clear(); self.other_shore(p); if now > self.swim.1 || h(p).distance(self.swim.0) < 1.0 { self.swim = (nav.shore_except(&sim.phys, p, to.normalize_or_zero(), self.shut_shore).unwrap_or(h(goal)), now + 1.5) } out.dir = (self.swim.0 - h(p)).normalize_or_zero(); self.hop_ashore(out.dir, now); return self.recover(sim, nav, a, rng, paths, out) }
        // at a bank he floats and stands by turns: only somewhere else is he out of the water
        if p.distance(self.rut.at) > RUT_SIZE { self.shut_shore = None }
        if !a.mv.swimming { out.lost = self.climb_out(sim, nav, a, rng, paths) }
        self.plan(sim, nav, paths, p, d);
        // walled in (usually by our own box): open or break a wall on the side we want to leave by
        if self.sealed && self.dig.is_none() && a.mv.grounded { self.sealed = false; let g = to.normalize_or(Vec2::X); for an in [0.0, 1.571, -1.571, 3.142] { self.dig = None; self.dig_ahead(sim, nav, a, snap4(Vec2::from_angle(an).rotate(g))); if self.dig.is_some_and(|d| matches!(d.owner, Owner::Piece(_))) { break } self.dig = None } }
        // ---- follow
        while let Some(q) = self.path.get(self.pi) {
            let v = h(q.p - p); let l = v.length(); let last = self.pi + 1 == self.path.len();
            let passed = self.pi + 1 < self.path.len() && { let n = h(self.path[self.pi + 1].p - q.p); v.dot(n) < 0.0 && l < 1.2 && nav.line_walk(&sim.phys, p, self.path[self.pi + 1].p) }; // never cut the U-turn at the foot of a stair
            if (l < if last { near.min(0.7) } else { 0.55 } || passed) && (q.p.y - p.y).abs() < 1.6 { self.pi += 1; continue }
            // right above or below the point: off the path, start again from here
            if l < 0.9 && (q.p.y - p.y).abs() >= 1.6 && a.mv.grounded && now >= self.next_ask { self.clear_path(); self.fails += 1; break }
            out.dir = v / l.max(1e-3);
            if q.hop && a.mv.grounded && now > self.hop_t { let ahead = 0.55 + h(a.mv.vel).length() * 0.12; if blocked_low(sim, nav, p, out.dir, ahead + 0.5) { out.jump = true; self.hop_t = now + 0.45 } }
            break
        }
        if self.pi >= self.path.len() {
            let finished = !self.path.is_empty() && self.ci >= self.coarse.len() && self.asked.is_none();
            if finished && self.partial { out.failed = true; self.dig_ahead(sim, nav, a, to.normalize_or_zero()); if self.dig.is_none() { self.fails += 1; self.path.clear(); self.partial = false; self.next_ask = now + 1.0 } }
            else if finished { self.path.clear() }
            // no path yet: head that way if the first steps are safe
            let dir = self.coarse.get(self.ci).map_or(to, |c| h(c.p - p)).normalize_or_zero(); let t = p + vec3(dir.x, 0.0, dir.y) * 2.5;
            if nav.line_walk(&sim.phys, p, vec3(t.x, p.y, t.z)) || self.level > 0 { out.dir = dir }
        }
        out.failed |= self.fails > 2;
        let mut out = self.recover(sim, nav, a, rng, paths, out);
        out.ramp |= now < self.ramp_t && self.dig.is_none();
        out
    }

    /// A bank too steep to climb, or something in the way: swim to another one.
    fn other_shore(&mut self, p: Vec3) {
        if p.distance(self.rut.at) > RUT_SIZE {
            self.rut = Rut { at: p, ..Default::default() };
        }
        self.rut.time += DT;
        if self.rut.time > RUT {
            self.rut.time = 0.0;
            self.shut_shore = Some(self.swim.0);
            self.swim.1 = 0.0;
        }
    }

    /// Held up in the water: most likely by the edge of the bank. A jump gets him over it, if he keeps his direction in the air.
    fn hop_ashore(&mut self, dir: Vec2, now: f32) {
        if self.rut.time > AT_THE_BANK && self.detour.is_none() && now > self.hop_t {
            self.detour = Some((dir, now + HOP_ASHORE));
        }
    }

    /// Walking to and fro on one spot looks like moving to `recover`. Every [`RUT`] seconds of it he tries something else:
    /// a step anywhere, then to break what is beside him or build up. True from the third time on.
    fn climb_out(&mut self, sim: &Sim, nav: &NavGrid, a: &Actor, rng: &mut Rng, paths: &mut PathService) -> bool {
        let (now, p) = (sim.time, a.mv.pos);
        if p.distance(self.rut.at) > RUT_SIZE {
            self.rut = Rut { at: p, ..Default::default() };
        }
        // breaking a wall takes its time
        self.rut.time += if self.dig.is_none() { DT } else { DT * 0.5 };
        if self.rut.time < RUT {
            return false;
        }
        self.rut.time = 0.0;
        self.rut.tries += 1;
        let goal = h(self.goal - p).normalize_or(Vec2::X);
        paths.penalise(p + vec3(goal.x, 0.0, goal.y) * 0.7);
        self.clear();
        self.dig = None;
        if self.rut.tries % 2 == 0 || crate::build::boxed(sim, a) {
            for quarter in 0..4 {
                if self.dig.is_none() {
                    self.dig_ahead(sim, nav, a, Vec2::from_angle(quarter as f32 * std::f32::consts::FRAC_PI_2).rotate(goal));
                }
            }
            self.ramp_t = if self.dig.is_none() { now + 1.6 } else { self.ramp_t };
        } else {
            self.detour = Some((Vec2::from_angle(rng.range(-2.6, 2.6)).rotate(goal), now + rng.range(0.9, 1.6)));
        }
        self.rut.tries > 2
    }

    fn plan(&mut self, sim: &Sim, nav: &NavGrid, paths: &mut PathService, p: Vec3, d: f32) {
        let now = sim.time;
        if let Some(final_leg) = self.asked { if let Some((kind, r)) = paths.take(self.who) {
            self.asked = None;
            match kind {
                PathKind::Coarse => { if r.pts.is_empty() { self.fails += 1; self.next_ask = now + 1.5 } else { self.round = final_leg && d < 46.0; self.coarse = r.pts; self.ci = 0; self.next_ask = now } }
                PathKind::Fine => { if r.pts.is_empty() { self.fails += 1; self.next_ask = now + 1.0; if !final_leg { self.ci += 1 } } else { self.partial = !r.complete && final_leg; self.sealed = !r.complete && r.pts.last().map_or(true, |q| h(q.p - p).length() < 4.5); if !r.complete && !final_leg { self.fails += 1; self.ci += 1 } self.path = r.pts; self.pi = 0; self.next_ask = now + 0.6 } }
            }
        } }
        if self.asked.is_some() || now < self.next_ask { return }
        let left: f32 = if self.pi < self.path.len() { let mut l = h(self.path[self.pi].p - p).length(); for w in self.path[self.pi..].windows(2) { l += h(w[1].p - w[0].p).length(); if l > 14.0 { break } } l } else { 0.0 };
        // skip corridor points already behind us
        while self.ci + 1 < self.coarse.len() && h(self.coarse[self.ci].p - p).length() < 9.0 && (!self.round || (self.coarse[self.ci].p.y - p.y).abs() < 2.2) { self.ci += 1 }
        let corridor = self.ci < self.coarse.len();
        if left > 12.0 || (left > 0.0 && !corridor && !self.partial_end(d)) { return }
        if !corridor || (d < 38.0 && !self.round) {
            if d < 30.0 && nav.direct(&sim.phys, p, self.goal) { self.path = vec![NavPt { p: self.goal, hop: false }]; self.pi = 0; self.partial = false; self.coarse.clear(); self.next_ask = now + 0.8; return }
            if left > 0.0 && self.partial { return }
            self.coarse.clear(); paths.request(self.who, p, self.goal); self.asked = Some(true); self.next_ask = now + 0.4;
        } else {
            // farthest corridor point within reach of a fine search
            let mut k = self.ci; let mut l = h(self.coarse[k].p - p).length(); while k + 1 < self.coarse.len() && h(self.coarse[k + 1].p - p).length() < 36.0 { if self.round { l += h(self.coarse[k + 1].p - self.coarse[k].p).length(); if l > 30.0 || (self.coarse[k].p.y - p.y).abs() > 2.2 { break } } k += 1 }
            self.ci = k; let q = self.coarse[k].p;
            if h(q - p).length() < 30.0 && nav.direct(&sim.phys, p, q) { self.path = vec![NavPt { p: q, hop: false }]; self.pi = 0; self.ci = k + 1; self.next_ask = now + 0.3; if self.ci >= self.coarse.len() { self.coarse.clear() } return }
            paths.request(self.who, p, q); self.asked = Some(false); self.ci = k + 1; self.next_ask = now + 0.4;
        }
    }
    fn partial_end(&self, d: f32) -> bool { self.path.last().is_some_and(|q| h(q.p - self.goal).length() > 2.0) && !self.partial && d > 2.0 }

    fn dig_ahead(&mut self, sim: &Sim, nav: &NavGrid, a: &Actor, dir: Vec2) {
        let d3 = vec3(dir.x, 0.0, dir.y);
        for y in [1.1, 0.6, 1.6] {
            let Some(hit) = sim.phys.raycast(a.mv.pos + Vec3::Y * y, d3, 5.5, |o| nav.is_door(o)) else { continue };
            let ok = match hit.owner { Owner::Piece(_) => true, Owner::Object(i) => sim.world.objects[i as usize].harvest.is_some(), _ => false };
            if ok { let mask = if let Owner::Piece(i) = hit.owner { sim.build.pieces.get(&i).map_or(0, |p| p.mask) } else { 0 }; self.dig = Some(Dig { at: hit.pos, owner: hit.owner, mask }); self.dig_t = 3.5; self.dig_hp = f32::MAX; return }
        }
    }
    fn dig_alive(&self, sim: &Sim) -> bool { self.dig.is_some_and(|d| match d.owner { Owner::Piece(i) => sim.build.pieces.get(&i).is_some_and(|p| p.mask == d.mask), Owner::Object(i) => sim.objects[i as usize].alive, _ => false }) }

    fn dig_left(&self, sim: &Sim) -> f32 { self.dig.map_or(0.0, |d| match d.owner { Owner::Piece(i) => sim.build.pieces.get(&i).map_or(0.0, |p| p.hp), Owner::Object(i) => sim.objects.get(i as usize).map_or(0.0, |o| o.hp), _ => 0.0 }) }

    /// Notice being blocked quickly and being stuck reliably; escalate jump -> sidestep -> new path -> break or build a way out.
    fn recover(&mut self, sim: &Sim, nav: &NavGrid, a: &Actor, rng: &mut Rng, paths: &mut PathService, mut out: Walk) -> Walk {
        let now = sim.time; let p = a.mv.pos; let sp = h(a.mv.vel).length(); let want = out.dir.length() > 0.3 && a.mv.grounded || a.mv.swimming;
        if self.dig.is_some() {
            self.dig_t -= DT; let left = self.dig_left(sim); if left < self.dig_hp { if self.dig_hp < f32::MAX { self.dig_t = self.dig_t.max(2.0) } self.dig_hp = left } let at = self.dig.map_or(p, |d| d.at);
            if self.dig_t <= 0.0 || !self.dig_alive(sim) || h(at - p).length() > 6.5 { self.dig = None; self.path.clear(); self.partial = false; self.fails = 0; self.next_ask = now + 0.35; self.level = 0; self.mark = p; self.mark_t = 0.0; }
            else { let v = h(at - p); out.dig = self.dig; out.dir = if v.length() > 1.3 { v.normalize_or_zero() } else { Vec2::ZERO }; out.failed = false; return out }
        }
        if let Some((d, until)) = self.detour { if now < until { out.dir = d; if sp < 1.0 && a.mv.grounded && now > self.hop_t { out.jump = true; self.hop_t = now + 0.6 } self.stuck += DT; return out } self.detour = None; self.mark = p; self.mark_t = 0.0; self.path.clear(); self.next_ask = now }
        // going somewhere but with no idea how: count that as being stuck too
        if out.dir == Vec2::ZERO && a.mv.grounded { self.idle += DT; if self.idle > 1.4 { self.idle = 0.0; self.fails += 1; let g = h(self.goal - p).normalize_or(Vec2::X); let turn = rng.range(-1.2, 1.2) * self.fails.min(3) as f32; self.clear_path(); self.detour = Some((Vec2::from_angle(turn).rotate(g), now + rng.range(0.5, 1.0))) } } else { self.idle = (self.idle - DT).max(0.0) }
        if !want { return out }
        if sp < 1.3 { self.slow += DT } else { self.slow = (self.slow - 2.0 * DT).max(0.0) }
        if self.slow > 0.22 && now > self.hop_t { // feels something: hop over it if it is low, else slide around
            if blocked_low(sim, nav, p, out.dir, 1.0) { out.jump = true; self.hop_t = now + 0.55 }
            else if now > self.side_t { self.side = pick_side(sim, nav, p, out.dir).unwrap_or(if rng.chance(0.5) { 1.0 } else { -1.0 }); self.side_t = now + 0.55 }
        }
        if now < self.side_t { out.dir = (out.dir * 0.45 + out.dir.perp() * self.side).normalize_or_zero() }
        self.mark_t += DT;
        if self.mark_t > 1.1 {
            let moved = h(p - self.mark).length(); self.mark = p; self.mark_t = 0.0;
            if moved < 1.1 { self.level += 1 } else { self.level = self.level.saturating_sub(2) }
            match self.level { 0 => {}
                1 => { self.path.clear(); self.next_ask = now }
                2 if hop_out(sim, nav, p, h(self.goal - p)).is_some() => { self.clear(); self.detour = hop_out(sim, nav, p, h(self.goal - p)).map(|d| (d, now + 0.9)) }
                2 => { paths.penalise(p + vec3(out.dir.x, 0.0, out.dir.y) * 0.7); self.clear(); let a = rng.range(1.4, 2.6) * if rng.chance(0.5) { 1.0 } else { -1.0 }; self.detour = Some((Vec2::from_angle(a).rotate(out.dir), now + rng.range(0.5, 0.9))) }
                3 | 5 => { self.dig_ahead(sim, nav, a, h(self.goal - p).normalize_or_zero()); if self.dig.is_none() { self.dig_ahead(sim, nav, a, out.dir) } if self.dig.is_none() { self.ramp_t = now + 1.6 } }
                4 => { self.clear(); self.detour = Some((Vec2::from_angle(rng.f() * 6.28), now + rng.range(0.8, 1.5))) }
                _ => { out.failed = true; self.level = 2 } }
        }
        out.ramp = now < self.ramp_t;
        if self.level >= 2 { self.stuck += DT }
        out
    }
}
fn snap4(d: Vec2) -> Vec2 { if d.x.abs() > d.y.abs() { vec2(d.x.signum(), 0.0) } else { vec2(0.0, d.y.signum()) } }
/// Something at shin height but nothing at jump height?
fn blocked_low(sim: &Sim, nav: &NavGrid, p: Vec3, dir: Vec2, reach: f32) -> bool {
    let d = vec3(dir.x, 0.0, dir.y).normalize_or(Vec3::X); let r = |y: f32| sim.phys.raycast(p + Vec3::Y * y, d, reach, |o| nav.is_door(o)).is_some_and(|h| h.nrm.y < 0.6);
    (r(0.35) || r(0.6) || r(0.85)) && !r(1.4)
}
/// Wedged behind something low (a counter, a bench): the direction closest to the goal in which one can jump over it and stand on the other side.
fn hop_out(sim: &Sim, nav: &NavGrid, p: Vec3, to: Vec2) -> Option<Vec2> {
    let to = to.normalize_or(Vec2::X); let mut best: Option<(f32, Vec2)> = None;
    for k in 0..8 { let d = Vec2::from_angle(k as f32 * 0.7854).rotate(to); let s = d.dot(to); if best.is_none_or(|b| s > b.0 + 0.01) && blocked_low(sim, nav, p, d, 0.9) && [1.4, 1.9, 2.4].iter().any(|r| nav.walkable(&sim.phys, p + vec3(d.x, 0.0, d.y) * *r)) { best = Some((s, d)) } } best.map(|b| b.1)
}
fn pick_side(sim: &Sim, nav: &NavGrid, p: Vec3, dir: Vec2) -> Option<f32> {
    let r = |s: f32| { let d = (dir * 0.6 + dir.perp() * s).normalize_or_zero(); sim.phys.raycast(p + Vec3::Y * 0.9, vec3(d.x, 0.0, d.y), 2.5, |o| nav.is_door(o)).map_or(2.5, |h| h.t) };
    let (a, b) = (r(1.0), r(-1.0)); if (a - b).abs() < 0.2 { None } else { Some(if a > b { 1.0 } else { -1.0 }) }
}
