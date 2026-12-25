//! Doors.
//!
//! A leaf has a collider only while it rests. While it swings it is "soft": it gives way to bodies (they push it, it never pushes them) and turns solid
//! again only when nobody touches it. That is why a door cannot trap, shove or shake anyone, whatever two players do around it.
//! Cost: resting doors cost nothing; bodies look up the doors in their 8 m cell.
use crate::{furnish::*, leaf::*};
use pal_core::phys::*;
use pal_core::{math::*, *};
use pal_sim::*;

/// Fastest swing (rad/s): opened by hand, run open, closed by hand.
const HAND: f32 = 7.5; const BURST: f32 = 17.0; const SHUT: f32 = 6.0;
/// Speed up and slow down, rad/s^2.
const ACC: f32 = 90.0; const BRAKE: f32 = 42.0;
/// A leaf held up by a body this long while closing opens again. While opening it waits: it is soft, so nobody is shut in or out meanwhile.
const PATIENCE: f32 = 0.8;
/// Clearance to every body before a leaf turns solid; more than the 0.02 at which pal_move thinks a body is caught.
const GAP: f32 = 0.025;
/// Sprinting at least this fast towards a closed leaf bursts it.
pub const BURST_SPEED: f32 = 6.2;
/// Seconds of flight before contact at which the latch gives.
const LEAD: f32 = 0.05;
/// The visible shudder after a stop.
const SETTLE: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorState { /// solid
    Rest, /// moving or held by a body: no collider
    Swing, /// shot, chopped or fallen with its wall
    Gone }
#[derive(Clone, Copy, Debug)]
pub struct Door {
    /// index into WorldData.objects, and the wall it hangs in
    pub object: u32, pub host: Option<u32>, pub hinge: Hinge, /// angle of the static copy in the world data
    pub home: f32, pub surface: Surface, pub state: DoorState, pub angle: f32, pub goal: f32,
    speed: f32, wait: f32, top: f32, loud: f32, /// angle one tick ago, for drawing between ticks
    prev: f32, /// visible shudder: size and age
    jolt: f32, age: f32, knock: f32, /// somebody leans on it: it goes where the body goes, between these angles, and stays where it is left
    push: bool, room: [f32; 2], /// tick of the last use: two hands on one handle in one tick count once
    used: u64, listed: bool, shown: bool, dirty: bool,
}
impl Door {
    pub fn closed(&self) -> bool { self.state == DoorState::Rest && self.angle == 0.0 }
    pub fn middle(&self) -> Vec3 { self.hinge.middle(self.angle) }
    /// What the use key does for a body with its middle at `c`; `pos` lies just in front of the leaf, on that side.
    pub fn offer(&self, c: Vec3) -> Option<UseOffer> {
        let l = self.hinge.local(c); if l.y < -0.6 || l.y > HEIGHT || self.state == DoorState::Gone { return None }
        // the leaf itself, or for an open door also the empty opening: whichever is closer to the body
        let front = |m: Vec3, n: Vec3| m + n * if (c - m).dot(n) >= 0.0 { 0.12 } else { -0.12 };
        let along = self.hinge.along(self.angle); let leaf = front(self.middle(), vec3(-along.z, 0.0, along.x)); let gap = front(self.hinge.middle(0.0), self.hinge.inward());
        let pos = if self.goal != 0.0 && gap.distance_squared(c) < leaf.distance_squared(c) { gap } else { leaf };
        Some(UseOffer { target: UseTarget { owner: UseOwner::Living, id: self.object }, pos, reach: USE_REACH, bias: 0.15, hold: 0.0, title: "Door", verb: if self.goal == 0.0 { "Open" } else { "Close" }, rarity: None, enabled: true })
    }
    /// Angle to draw, `alpha` 0..1 between the last two ticks.
    fn seen(&self, alpha: f32) -> f32 {
        let a = lerp(self.prev, self.angle, alpha); if self.age >= SETTLE { return a }
        let t = self.age + alpha * DT; let s = if self.angle == 0.0 { -self.jolt.signum() } else { self.angle.signum() };
        a - s * self.jolt.abs() * (-8.0 * t).exp() * (t * 34.0).sin().abs() * saturate((SETTLE - t) * 8.0)
    }
}

pub struct Doors { pub all: Vec<Door>, ids: Vec<u32>, /// object id -> door index + 1, for doors and for the walls they hang in
    of: Vec<u32>, hung: Vec<u32>, /// doors by 8 m cell: start of each cell in `list`
    start: Vec<u32>, list: Vec<u32>, /// swinging or still shuddering
    active: Vec<u32>, /// doors whose picture changed between static and moving since the app asked
    dirty: Vec<u32>, near: Vec<Near> }
const CELL: f32 = 8.0; const N: i32 = (2.0 * WORLD_HALF / CELL) as i32;
fn cell(x: f32, z: f32) -> (i32, i32) { let c = |v: f32| (((v + WORLD_HALF) / CELL).floor() as i32).clamp(0, N - 1); (c(x), c(z)) }

impl Doors {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Doors {
        let w = &sim.world; let frames = Frames::find(w, reg); let door: Vec<bool> = reg.meshes.iter().map(|m| is_door(&m.name)).collect();
        let mut all = vec![]; let mut of = vec![0u32; w.objects.len()]; let mut hung = vec![0u32; w.objects.len()];
        for (i, o) in w.objects.iter().enumerate() {
            if door.get(o.mesh.0 as usize) != Some(&true) || !o.solid { continue }
            let x = o.rot * Vec3::X; let yaw = (-x.z).atan2(x.x); let (host, hinge) = match frames.host(w, o.pos) { Some((k, h)) => (Some(k), h), None => (None, Hinge { pos: o.pos, yaw }) };
            let home = wrap_angle(yaw - hinge.yaw); let home = if home.abs() < 0.01 { 0.0 } else { home.clamp(-OPEN, OPEN) };
            all.push(Door { object: i as u32, host, hinge, home, surface: o.surface, state: DoorState::Rest, angle: home, goal: home, speed: 0.0, wait: 0.0, top: HAND, loud: 0.0, prev: home, jolt: 0.0, age: SETTLE, knock: 0.0, push: false, room: [-OPEN, OPEN], used: 0, listed: false, shown: true, dirty: false });
            of[i] = all.len() as u32; if let Some(k) = host { hung[k as usize] = all.len() as u32 }
        }
        let at = |d: &Door| { let c = cell(d.hinge.pos.x, d.hinge.pos.z); (c.1 * N + c.0) as usize }; let mut start = vec![0u32; (N * N) as usize + 1]; for d in &all { start[at(d) + 1] += 1 } for k in 1..start.len() { start[k] += start[k - 1] }
        let mut fill = start.clone(); let mut list = vec![0u32; all.len()]; for (k, d) in all.iter().enumerate() { let f = &mut fill[at(d)]; list[*f as usize] = k as u32; *f += 1 }
        let n = all.len(); Doors { ids: all.iter().map(|d| d.object).collect(), all, of, hung, start, list, active: Vec::with_capacity(64.min(n)), dirty: Vec::with_capacity(n), near: Vec::with_capacity(64) }
    }
    /// Object ids of every door, ascending.
    pub fn ids(&self) -> &[u32] { &self.ids }
    pub fn by_object(&self, object: u32) -> Option<&Door> { let k = *self.of.get(object as usize)?; self.all.get((k as usize).checked_sub(1)?) }
    /// Doors whose hinge is within `r` of `p` in plan, in a fixed order.
    pub fn near(&self, p: Vec3, r: f32, mut f: impl FnMut(usize, &Door)) {
        if !p.is_finite() { return } let (a, b) = (cell(p.x - r, p.z - r), cell(p.x + r, p.z + r));
        for z in a.1..=b.1 { for x in a.0..=b.0 { let k = (z * N + x) as usize; for &i in &self.list[self.start[k] as usize..self.start[k + 1] as usize] { let d = &self.all[i as usize]; let v = d.hinge.pos - p; if v.x * v.x + v.z * v.z <= r * r && d.state != DoorState::Gone { f(i as usize, d) } } } }
    }
    pub fn moving(&self) -> usize { self.active.len() }

    // ---------------- using a door ----------------
    /// What the use key could do for this actor. `pos` lies just in front of the leaf, on the actor's side.
    pub fn offers(&self, a: &Actor, mut f: impl FnMut(UseOffer)) {
        if !a.alive || a.mv.mode != MoveMode::Ground { return } let c = a.center();
        self.near(c, USE_REACH + WIDTH, |_, d| if let Some(o) = d.offer(c).filter(|_| d.goal == 0.0 || !a.mv.sprinting) { f(o) });
    }
    /// The use key was pressed on this door.
    pub fn toggle(&mut self, sim: &mut Sim, actor: ActorId, object: u32) {
        let Some(k) = self.of.get(object as usize).and_then(|k| (*k as usize).checked_sub(1)) else { return }; let Some(a) = sim.actors.get(actor as usize) else { return };
        let d = self.all[k]; if d.state == DoorState::Gone || !a.alive || (d.used == sim.tick && sim.tick > 0) { return } self.all[k].used = sim.tick; let quiet = if a.mv.crouch { 0.3 } else { 0.65 };
        if d.goal != 0.0 { // close it, if nothing solid was put in the way
            let to = self.sweep(sim, k, 0.0); if to != 0.0 { self.rattle(sim, k, actor); return }
            self.go(sim, k, 0.0, SHUT, quiet); let d = &self.all[k]; sim.events.push(GameEvent::Living(LivingEvent::DoorClose { door: object, actor: Some(actor), pos: d.middle(), surface: d.surface, loud: quiet }));
        } else { let side = if d.hinge.local(a.mv.pos).z >= 0.0 { 1.0 } else { -1.0 }; if !self.open(sim, k, side, Some(actor), false, quiet) { self.rattle(sim, k, actor) } }
    }
    fn rattle(&mut self, sim: &mut Sim, k: usize, actor: ActorId) { let d = &mut self.all[k]; if d.state == DoorState::Rest { d.jolt = 0.02; d.age = 0.0; self.list_active(k) } let d = &self.all[k]; sim.events.push(GameEvent::Living(LivingEvent::DoorRattle { door: d.object, actor, pos: d.middle(), surface: d.surface })) }
    /// Swing open towards `side` (+1 = out), or to the other side when that one has no room. False: held shut.
    pub fn open(&mut self, sim: &mut Sim, k: usize, side: f32, actor: Option<ActorId>, burst: bool, loud: f32) -> bool {
        let mut to = self.sweep(sim, k, side * OPEN); if to.abs() < MIN_OPEN || to.signum() != side { if burst { return false } to = self.sweep(sim, k, -side * OPEN); if to.abs() < MIN_OPEN || to.signum() == side { return false } }
        let pos = self.all[k].middle(); self.go(sim, k, to, if burst { BURST } else { HAND }, loud); if burst { self.all[k].speed = to.signum() * BURST * 0.7 }
        let d = &self.all[k]; sim.events.push(GameEvent::Living(LivingEvent::DoorOpen { door: d.object, actor, pos, surface: d.surface, burst, loud })); true
    }
    fn sweep(&mut self, sim: &Sim, k: usize, to: f32) -> f32 { let d = &self.all[k]; let (me, host) = (Owner::Object(d.object), d.host.map(Owner::Object)); let of = &self.of; let mut near = std::mem::take(&mut self.near);
        // other leaves are soft or will be passed; a swing never waits for them
        let r = d.hinge.sweep(d.angle, to, &sim.phys, &mut near, |o| o == me || Some(o) == host || matches!(o, Owner::Object(i) if of.get(i as usize).is_some_and(|v| *v > 0))); self.near = near; r }
    fn go(&mut self, sim: &mut Sim, k: usize, to: f32, top: f32, loud: f32) {
        let d = &mut self.all[k]; d.push = false; d.room = [-OPEN, OPEN]; d.goal = to; d.top = top; d.loud = loud; d.wait = 0.0; d.age = SETTLE; if d.state == DoorState::Rest { d.state = DoorState::Swing; d.speed = 0.0; free(sim, d.object) } self.list_active(k);
    }
    fn list_active(&mut self, k: usize) { let d = &mut self.all[k]; if !d.listed { d.listed = true; self.active.push(k as u32) } self.picture(k) }
    /// Note whether the static copy may be shown.
    fn picture(&mut self, k: usize) { let d = &mut self.all[k]; let s = d.state == DoorState::Rest && d.angle == d.home && d.age >= SETTLE; if s != d.shown { d.shown = s; if !d.dirty { d.dirty = true; self.dirty.push(k as u32) } } }

    // ---------------- each tick ----------------
    /// Before the sim moves anybody: runners burst doors, walkers knock.
    pub fn meet(&mut self, sim: &mut Sim, inputs: &[InputFrame]) {
        for i in 0..sim.actors.len() {
            let (a, Some(inp)) = (&sim.actors[i], inputs.get(i)) else { continue }; if !a.alive || a.mv.mode != MoveMode::Ground || !(inp.mv.length_squared() > 0.09) || !inp.yaw.is_finite() { continue }
            let (p, v, h) = (a.mv.pos, a.mv.vel, a.mv.height()); let wish = yaw_right(inp.yaw) * inp.mv.x + yaw_dir(inp.yaw) * inp.mv.y; let run = a.mv.sprinting && inp.sprint;
            // leaning on an open leaf moves it: an open door is never a plank in somebody's way; whoever is stuck beside it (between leaf and wall) moves it whichever way they press
            let lean_by = if vec2(v.x, v.z).length() < 0.3 { 2.0 } else { -0.45 };
            let mut lean = None; self.near(p, 1.8, |k, d| { if lean.is_some() || d.state != DoorState::Rest || d.angle == 0.0 || d.hinge.in_body(d.angle, a, 0.04) <= 0.0 { return }
                let l = d.hinge.along(d.angle); let n = vec3(-l.z, 0.0, l.x); let s = if (p - d.hinge.pos).dot(n) >= 0.0 { 1.0 } else { -1.0 }; if wish.dot(n) * s < lean_by * wish.length() { lean = Some((k, s)) } });
            // the normal points towards smaller angles: a body on that side pushes the leaf to larger ones
            if let Some((k, s)) = lean { let from = self.all[k].angle; let to = self.sweep(sim, k, s * WIDE); if (to - from) * s > 0.12 { let back = self.sweep(sim, k, -s * WIDE); let d = &mut self.all[k]; d.push = true; d.room = [to.min(back), to.max(back)]; d.goal = from; d.speed = 0.0; d.wait = 0.0; d.loud = 0.15; d.top = HAND; d.age = SETTLE; d.state = DoorState::Swing; let o = d.object; free(sim, o); self.list_active(k); continue } }
            let mut hit = None;
            self.near(p, 2.4, |k, d| { if hit.is_some() || !d.closed() { return }
                let l = d.hinge.local(p); if l.y > HEIGHT - 0.1 || l.y + h < 0.1 { return } let (n, x) = (d.hinge.inward(), d.hinge.along(0.0)); let vz = v.dot(n); let s = if l.z >= 0.0 { 1.0 } else { -1.0 }; let gap = l.z.abs() - pal_move::RADIUS - THICK * 0.5;
                if wish.dot(n) * s > -0.35 * wish.length() { return } // not heading into it
                let fast = run && vz * s < -BURST_SPEED * 0.55 && vec2(v.x, v.z).length() > BURST_SPEED; let t = if fast { gap.max(0.0) / -(vz * s) } else { 0.0 }; let at = l.x + v.dot(x) * t; if !(0.05..=WIDTH - 0.05).contains(&at) { return }
                if fast && t < LEAD + DT { hit = Some((k, s, true)) } else if gap < 0.03 && d.knock <= 0.0 { hit = Some((k, s, false)) } });
            let Some((k, side, fast)) = hit else { continue };
            if fast && self.open(sim, k, side, Some(i as u32), true, 1.0) { continue }
            let d = &mut self.all[k]; if d.knock <= 0.0 { d.knock = 1.5; let e = LivingEvent::DoorKnock { door: d.object, actor: i as u32, pos: d.middle(), surface: d.surface }; self.list_active(k); sim.events.push(GameEvent::Living(e)) }
        }
    }
    /// After the sim: what broke since the app took the events (seeing one twice does nothing; other crates may break things before or after the step), then the swings.
    pub fn step(&mut self, sim: &mut Sim) {
        let mut e = 0; while e < sim.events.len() { if let GameEvent::ObjectDestroyed { object, .. } = sim.events[e] { self.broken(sim, e, object) } e += 1 }
        self.run(sim);
    }
    /// The swings alone.
    fn run(&mut self, sim: &mut Sim) {
        let mut n = 0; while n < self.active.len() { let k = self.active[n] as usize; if self.swing(sim, k) { n += 1 } else { self.all[k].listed = false; self.active.remove(n); } self.picture(k) }
    }
    fn broken(&mut self, sim: &mut Sim, e: usize, object: u32) {
        let i = object as usize;
        if let Some(k) = self.of.get(i).and_then(|k| (*k as usize).checked_sub(1)) { let d = &mut self.all[k]; if d.state != DoorState::Gone { d.state = DoorState::Gone; let at = d.middle(); if let GameEvent::ObjectDestroyed { pos, .. } = &mut sim.events[e] { *pos = at } } }
        // a leaf cannot hang in the air
        else if let Some(k) = self.hung.get(i).and_then(|k| (*k as usize).checked_sub(1)) { let d = self.all[k]; if d.state != DoorState::Gone && sim.objects.get(d.object as usize).is_some_and(|o| o.alive) { shatter_at(sim, d.object, d.middle(), vec3(WIDTH * 0.5, HEIGHT * 0.5, 0.05), d.surface) } }
    }
    /// One tick of one leaf. False: it has come to rest and stopped shuddering.
    fn swing(&mut self, sim: &mut Sim, k: usize) -> bool {
        let d = &mut self.all[k]; d.prev = d.angle; d.knock = (d.knock - DT).max(0.0);
        if d.state == DoorState::Gone { return false } if d.state == DoorState::Rest { if d.age < SETTLE { d.age += DT } return d.age < SETTLE || d.knock > 0.0 }
        let h = d.hinge; let left = d.goal - d.angle; let dir = if left >= 0.0 { 1.0 } else { -1.0 };
        if d.speed * dir < 0.0 { d.speed = 0.0 } // turned round by a hand: it must not run on past what was swept free
        let want = dir * d.top.min((2.0 * BRAKE * left.abs()).sqrt() + 0.4); d.speed += (want - d.speed).clamp(-ACC * DT, ACC * DT);
        let mut next = d.angle + d.speed * DT; if (d.goal - next) * dir <= 0.0 || left.abs() < 1e-3 { next = d.goal }
        let depth = |ang: f32, m: f32| sim.actors.iter().filter(|a| h.near_body(a)).map(|a| h.in_body(ang, a, m)).fold(0.0f32, f32::max);
        let now = depth(d.angle, 0.0);
        if now > 0.0 { // a body walks into the soft leaf: it gives way, a little at a time, to whichever side helps
            d.speed = 0.0; let mut best = (now, d.angle);
            for s in [0.05f32, 0.1, 0.16, 0.24] { for q in [d.angle + s, d.angle - s] { let q = q.clamp(d.room[0], d.room[1]); let x = depth(q, 0.0); if x < best.0 - 1e-3 { best = (x, q) } } if best.0 == 0.0 { break } }
            d.angle = best.1; d.wait += DT; if d.push { d.goal = if best.1.abs() < 0.12 { 0.0 } else { best.1 } }
        } else if next != d.angle && depth(next, GAP) > 0.0 { d.speed = 0.0; d.wait += DT }
        else { let hit = d.speed.abs(); d.angle = next;
            if next == d.goal {
                if depth(next, GAP) > 0.0 { d.speed = 0.0; d.wait += DT }
                else { d.state = DoorState::Rest; d.speed = 0.0; d.wait = 0.0; d.age = 0.0; d.jolt = (0.012 + hit * 0.006 + if d.top > HAND { 0.1 } else { 0.0 }) * if d.prev >= 0.0 { 1.0 } else { -1.0 }; let (door, pos, surface, loud) = (d.object, d.middle(), d.surface, d.loud); let shut = d.goal == 0.0;
                    fix(sim, door, h.shape(next)); sim.events.push(GameEvent::Living(if shut { LivingEvent::DoorShut { door, pos, surface, loud } } else { LivingEvent::DoorStop { door, pos, surface, loud } })); return true }
            } }
        // closing on somebody who stays: be polite
        if d.goal == 0.0 && !d.push && d.wait > PATIENCE { let side = if d.angle >= 0.0 { 1.0 } else { -1.0 }; d.wait = 0.0; d.goal = 0.0; let to = self.sweep(sim, k, side * OPEN); let d = &mut self.all[k]; d.top = HAND; if to.abs() > d.angle.abs() { d.goal = to } }
        true
    }

    // ---------------- a client's copy (online play) ----------------
    /// Is it moving faster than a hand moves it?
    pub fn burst(&self, k: usize) -> bool { self.all.get(k).is_some_and(|d| d.top > HAND) }
    /// What `meet` does for one actor, ahead of the server. The doors that moved are added to `moved`.
    pub(crate) fn foresee(&mut self, sim: &mut Sim, id: ActorId, input: &InputFrame, moved: &mut Vec<u32>) {
        let Some(p) = sim.actors.get(id as usize).map(|a| a.mv.pos) else { return }; let mut was = vec![]; self.near(p, 2.5, |k, d| was.push((k, d.state, d.goal))); if was.is_empty() { return }
        let mut all = vec![InputFrame::default(); id as usize + 1]; all[id as usize] = *input; self.meet(sim, &all); moved.extend(was.iter().filter(|(k, s, g)| self.all[*k].state != *s || self.all[*k].goal != *g).map(|w| self.all[w.0].object));
    }
    /// As the server has it. A leaf that is on its way there finishes its own swing.
    pub(crate) fn set(&mut self, sim: &mut Sim, object: u32, goal: f32, angle: f32, burst: bool) {
        let Some(k) = self.of.get(object as usize).and_then(|k| (*k as usize).checked_sub(1)) else { return }; let d = &mut self.all[k]; if d.state == DoorState::Gone { return }
        let (goal, angle) = (goal.clamp(-WIDE, WIDE), angle.clamp(-WIDE, WIDE)); let same = (d.goal - goal).abs() < 2e-3; let still = (goal - angle).abs() < 2e-3;
        if same && d.state == DoorState::Rest || same && d.wait == 0.0 && (d.angle - angle).abs() < 0.6 { return }
        if still { let shape = d.hinge.shape(goal); d.push = false; d.goal = goal; d.angle = goal; d.prev = goal; d.speed = 0.0; d.wait = 0.0; d.age = SETTLE; d.state = DoorState::Rest; fix(sim, object, shape); self.list_active(k) }
        else { self.go(sim, k, goal, if burst { BURST } else if goal == 0.0 { SHUT } else { HAND }, 0.5) }
    }
    pub(crate) fn gone(&mut self, object: u32) { if let Some(k) = self.of.get(object as usize).and_then(|k| (*k as usize).checked_sub(1)) { self.all[k].state = DoorState::Gone } }
    pub(crate) fn coast(&mut self, sim: &mut Sim) { self.run(sim) }
    /// The Courier leaves: every leaf hangs as the island was built. The sim has put the colliders back.
    pub(crate) fn restore(&mut self) {
        self.active.clear();
        for k in 0..self.all.len() { self.hang(k) }
    }
    /// Client: this leaf was broken during the wait and hangs again.
    pub(crate) fn back(&mut self, object: u32) { if let Some(k) = self.of.get(object as usize).and_then(|k| (*k as usize).checked_sub(1)) { self.active.retain(|a| *a as usize != k); self.hang(k) } }
    fn hang(&mut self, k: usize) {
        if let Some(d) = self.all.get_mut(k) {
            let touched = d.state != DoorState::Rest || d.angle != d.home || d.listed || !d.shown;
            *d = Door { state: DoorState::Rest, angle: d.home, goal: d.home, speed: 0.0, wait: 0.0, top: HAND, loud: 0.0, prev: d.home, jolt: 0.0, age: SETTLE, knock: 0.0, push: false, room: [-OPEN, OPEN], used: 0, listed: false, shown: true, dirty: d.dirty, ..*d };
            if touched && !d.dirty { d.dirty = true; self.dirty.push(k as u32) }
        }
    }

    // ---------------- what the app reads ----------------
    /// (object, show the static copy?) since the last call.
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for k in self.dirty.drain(..) { let d = &mut self.all[k as usize]; d.dirty = false; if d.state != DoorState::Gone { f(d.object, d.shown) } } }
    /// Where to draw an object the static copy of which is hidden; None = draw the static copy.
    pub fn pose(&self, object: u32, alpha: f32) -> Option<(Vec3, Quat)> { let d = self.by_object(object)?; (d.state != DoorState::Gone && !d.shown).then(|| (d.hinge.pos, d.hinge.rot(d.seen(alpha)))) }
    /// Every door that needs drawing apart from the static world: (object, position, rotation).
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(u32, Vec3, Quat)) { self.near(eye, range, |_, d| if !d.shown { f(d.object, d.hinge.pos, d.hinge.rot(d.seen(alpha))) }) }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for (k, d) in self.all.iter().enumerate() { if d.state != DoorState::Rest || d.angle != d.home { u(k as u64); u(d.state as u64); u(d.angle.to_bits() as u64); u(d.goal.to_bits() as u64); u(d.speed.to_bits() as u64); u(d.wait.to_bits() as u64) } } }
}

/// Take the collider of an object out of the world, keeping its memory for later.
fn free(sim: &mut Sim, object: u32) { sim.take_colliders(object); }
/// Give an object one collider.
fn fix(sim: &mut Sim, object: u32, s: Shape) { free(sim, object); if let Some(o) = sim.objects.get_mut(object as usize) { if o.alive { o.colliders.push(sim.phys.add(&s, Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(object))) } } }
/// Break an object that nobody hit, as the sim would.
pub(crate) fn shatter_at(sim: &mut Sim, object: u32, pos: Vec3, half: Vec3, surface: Surface) {
    if !sim.take_down(object) { return }
    sim.events.push(GameEvent::ObjectDestroyed { object, pos, half, surface });
}
