//! Small things that roll, tip over and crumble: balls, cones, buckets, sand castles.
//! Asleep they are ordinary objects of the world and cost nothing. When a body, a vehicle, a shot or a blast touches one, its static copy hides, its collider
//! goes, and it becomes one simple body with a place, a speed and a spin. It never blocks anybody from then on.
//! They belong to the match and are the same for all players: a cone that lies on its side tells that somebody came by.
use crate::{aim, Drawn};
use pal_core::{glam::Vec3Swizzles, phys::*, *};
use pal_sim::*;

/// How one kind behaves. Metres, seconds.
struct Spec { mesh: &'static str, kind: LooseKind, /// as a ball for the collisions, and how near a body's axis may come
    r: f32, touch: f32, /// middle above the origin of the mesh
    lift: f32, gravity: f32, /// loss of speed: per second in the air, m/s^2 on the ground
    air: f32, roll: f32, bounce: f32, /// a kick: share of the runner's speed that it gets, and how much of that goes up
    kick: f32, loft: f32, /// speed a bullet gives
    punch: f32, /// slower than this one passes without knocking it over
    from: f32, /// lies on its side in the end: sine of its axis against the ground. None: a ball
    lies: Option<f32> }
const fn spec(mesh: &'static str, kind: LooseKind) -> Spec { Spec { mesh, kind, r: 0.2, touch: 0.5, lift: 0.2, gravity: 16.0, air: 0.2, roll: 1.0, bounce: 0.5, kick: 1.3, loft: 0.3, punch: 8.0, from: 0.4, lies: None } }
const SPECS: [Spec; 7] = [
    Spec { r: 0.036, lift: 0.134, touch: 0.42, gravity: 17.0, air: 0.2, roll: 1.6, bounce: 0.42, kick: 1.0, loft: 0.3, punch: 4.2, from: 1.2, lies: Some(0.0), ..spec("clutter/bottle", LooseKind::Bottle) },
    Spec { r: 0.037, lift: 0.055, touch: 0.42, gravity: 17.0, air: 0.2, roll: 1.3, bounce: 0.46, kick: 1.2, loft: 0.35, punch: 6.0, from: 1.2, lies: Some(0.0), ..spec("clutter/tin", LooseKind::Tin) },
    Spec { r: 0.21, lift: 0.21, touch: 0.56, gravity: 7.0, air: 0.75, roll: 0.5, bounce: 0.72, kick: 2.0, loft: 0.62, punch: 9.0, ..spec("clutter/beach_ball", LooseKind::BeachBall) },
    Spec { r: 0.11, lift: 0.11, touch: 0.46, air: 0.12, roll: 1.1, bounce: 0.58, kick: 2.1, loft: 0.42, punch: 11.0, ..spec("clutter/football", LooseKind::Football) },
    Spec { r: 0.13, lift: 0.30, touch: 0.58, gravity: 18.0, air: 0.3, roll: 5.0, bounce: 0.22, kick: 1.15, loft: 0.35, punch: 5.5, from: 2.2, lies: Some(-0.24), ..spec("clutter/traffic_cone", LooseKind::Cone) },
    Spec { r: 0.13, lift: 0.13, touch: 0.48, gravity: 18.0, air: 0.3, roll: 2.4, bounce: 0.3, kick: 0.9, loft: 0.3, punch: 7.0, from: 1.5, lies: Some(0.15), ..spec("clutter/bucket", LooseKind::Bucket) },
    Spec { r: 0.35, lift: 0.2, touch: 0.55, ..spec("clutter/sand_castle", LooseKind::Castle) }];
/// What balls score in: open toward -Z, posts at 1.3 m to both sides, rope at 1.34 m.
/// Balls over a goal line ring the bell.
pub const GOALS: bool = true;
const GOAL: (&str, f32, f32) = ("clutter/oar_goal", 1.3, 1.34);
/// What is left of a castle.
pub const HEAP: &str = "clutter/sand_heap";
/// So many are awake at most; the one that has been rolling longest lies down for the next.
pub const MOST: usize = 48;
/// Longest time awake, rest before it sleeps, pause between two kicks, size and number of the grid's cells.
const LONGEST: f32 = 15.0; const STILL: f32 = 0.4; const AGAIN: f32 = 0.2; const CELL: f32 = 32.0; const SIDE: i32 = 64;
/// Half size of a vehicle, wheels to roof, and how far ahead it is felt: the thing must be loose before the bumper meets its collider.
const CAR: Vec3 = Vec3::new(1.0, 1.2, 2.4); const AHEAD: f32 = 0.12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State { /// where the world placed it, or where it came to rest
    Rest, Awake, /// a heap of sand
    Heap, /// destroyed
    Gone }
#[derive(Clone, Debug)]
pub struct Body { pub object: u32, pub kind: LooseKind, pub state: State, /// middle, now and one tick ago
    pub pos: Vec3, was: Vec3, pub rot: Quat, turned: Quat, pub vel: Vec3, spin: Vec3, spec: u8, scale: f32, /// away from its first place
    pub moved: bool, still: f32, age: f32, wait: f32, quiet: f32, /// rests on something that can be destroyed
    held: bool, /// who touched it last
    by: Option<ActorId> }
impl Body {
    fn spec(&self) -> &'static Spec { &SPECS[self.spec as usize % SPECS.len()] }
    fn r(&self) -> f32 { self.spec().r * self.scale }
    fn fixed(&self) -> bool { matches!(self.state, State::Heap | State::Gone) }
    fn origin(&self, pos: Vec3, rot: Quat) -> Vec3 { pos - rot * (Vec3::Y * self.spec().lift * self.scale) }
}
pub struct Loose { pub all: Vec<Body>, /// ids of `all` by first place; those that have moved are in `away`
    grid: Vec<Vec<u16>>, away: Vec<u16>, awake: Vec<u16>, seen: Vec<u32>, /// at their first place again, to be shown there
    back: Vec<u32>, cars: Vec<(Vec3, Quat, Vec3, Option<ActorId>)>, heap: Option<MeshId>, /// object, foot, turn back into its own frame, size
    goals: Vec<(u32, Vec3, Quat, f32)> }
/// Did the way `a`..`b` lead into this goal from its open side?
fn scored(g: &(u32, Vec3, Quat, f32), a: Vec3, b: Vec3) -> bool { let (a, b) = (g.2 * (a - g.1) / g.3, g.2 * (b - g.1) / g.3); if a.z > 0.0 || b.z <= 0.0 { return false } let q = a.lerp(b, a.z / (a.z - b.z)); q.x.abs() < GOAL.1 && (-0.3..GOAL.2).contains(&q.y) }

fn cell(p: Vec2) -> (i32, i32) { let q = (p / CELL).floor(); (q.x as i32 + SIDE / 2, q.y as i32 + SIDE / 2) }
/// Distance from `p` to the way `a`..`b`.
pub(crate) fn off(p: Vec3, a: Vec3, b: Vec3) -> f32 { let e = b - a; let t = ((p - a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); p.distance(a + e * t) }
/// Height of the water here, if there is any.
fn water(w: &WorldData, p: Vec3, bed: f32) -> Option<f32> { if let Some(b) = w.water.iter().find(|b| (p.xz() - b.center).abs().cmple(b.half).all() && bed < b.level) { return Some(b.level) } (bed < -0.05).then_some(0.0) }

impl Loose {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Loose {
        let ids: Vec<Option<MeshId>> = SPECS.iter().map(|s| reg.get(s.mesh)).collect(); let mut all = vec![]; let mut grid = vec![vec![]; (SIDE * SIDE) as usize];
        for (i, o) in sim.world.objects.iter().enumerate() { let Some(k) = ids.iter().position(|m| *m == Some(o.mesh)) else { continue }; if all.len() >= u16::MAX as usize { break } let c = cell(o.pos.xz()); if c.0 < 0 || c.1 < 0 || c.0 >= SIDE || c.1 >= SIDE { continue }
            grid[(c.1 * SIDE + c.0) as usize].push(all.len() as u16); let pos = o.pos + o.rot * (Vec3::Y * SPECS[k].lift * o.scale);
            all.push(Body { object: i as u32, kind: SPECS[k].kind, state: State::Rest, pos, was: pos, rot: o.rot, turned: o.rot, vel: Vec3::ZERO, spin: Vec3::ZERO, spec: k as u8, scale: o.scale, moved: false, still: 0.0, age: 0.0, wait: 0.0, quiet: 0.0, held: false, by: None }) }
        let net = reg.get(GOAL.0); let goals = sim.world.objects.iter().enumerate().filter(|(_, o)| GOALS && net == Some(o.mesh) && o.scale > 0.0).map(|(i, o)| (i as u32, o.pos, o.rot.inverse(), o.scale)).collect();
        let n = all.len(); Loose { goals, all, grid, away: Vec::with_capacity(n), awake: Vec::with_capacity(MOST + 1), seen: Vec::with_capacity(n), back: vec![], cars: Vec::with_capacity(32), heap: reg.get(HEAP) }
    }
    /// Where the vehicles are, before `step`.
    pub fn vehicles(&mut self, v: &[VehicleSnapshot]) { self.cars.clear(); self.cars.extend(v.iter().filter(|c| c.vel.length_squared() > 2.0 && c.pos.is_finite()).take(32).map(|c| (c.pos, c.rot, c.vel, c.driver))) }
    /// Everything whose first place is within two metres of `p` and that still stands there, and all that have moved.
    fn near(&self, p: Vec3, mut f: impl FnMut(u16)) {
        let (lo, hi) = (cell(p.xz() - 2.0), cell(p.xz() + 2.0)); for z in lo.1.max(0)..=hi.1.min(SIDE - 1) { for x in lo.0.max(0)..=hi.0.min(SIDE - 1) { for &k in &self.grid[(z * SIDE + x) as usize] { if !self.all[k as usize].moved { f(k) } } } }
        for &k in &self.away { f(k) }
    }
    /// Give it a new speed: wakes it, or lets a castle fall apart.
    fn knock(&mut self, sim: &mut Sim, k: u16, vel: Vec3, who: Option<ActorId>, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        let Some(b) = self.all.get_mut(k as usize) else { return }; if b.fixed() || !vel.is_finite() { return }
        let s = b.spec(); let (object, what, pos) = (b.object, b.kind, b.pos);
        if !b.moved { b.moved = true; self.away.push(k); self.seen.push(object); sim.take_colliders(object); }
        if what == LooseKind::Castle { b.state = State::Heap; sim.events.push(GameEvent::Living(LivingEvent::Crumbled { object, what, pos, actor: who })); return }
        let speed = vel.length(); b.vel = vel; b.by = who.or(b.by); b.wait = AGAIN; b.still = 0.0; b.age = 0.0; b.held = false; let roll = Vec3::Y.cross(vec3(vel.x, 0.0, vel.z)); b.spin = if s.lies.is_some() { roll * 2.2 } else { roll / b.r().max(0.05) * 0.6 };
        if b.state != State::Awake { b.state = State::Awake; b.was = b.pos; b.turned = b.rot; if self.awake.len() >= MOST { let old = &mut self.all[self.awake.remove(0) as usize]; old.state = State::Rest; old.vel = Vec3::ZERO; old.held = true } self.awake.push(k) }
        if speed > 1.0 { sim.events.push(GameEvent::Living(LivingEvent::Knocked { object, what, pos, speed, actor: who })); if let Some(a) = who { if heard.len() < 64 { heard.push((a, pos, if s.lies.is_some() { 14.0 } else { 8.0 })) } } }
    }
    /// After the sim's step. `from`: the first event of this tick.
    pub fn step(&mut self, sim: &mut Sim, from: usize, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        if self.all.is_empty() { return } let n = sim.events.len(); let lines = &aim::lines(sim, from);
        self.people(sim, heard); self.cars(sim, heard);
        for e in from.min(n)..n { match sim.events[e] {
            GameEvent::Tracer { actor, from, to, .. } => { let u = (to - from).normalize_or_zero(); if u == Vec3::ZERO { continue } let line = aim::of(lines, e); let mut best: Option<(f32, u16)> = None;
                for (k, b) in self.all.iter().enumerate() { if b.fixed() || b.wait > AGAIN - 0.04 || (off(b.pos, from, to) > b.r() + 0.05 && line.is_none_or(|l| l.on(&sim.phys, b.pos, b.r() + 0.05).is_none())) { continue } let t = (b.pos - from).dot(u); if best.is_none_or(|q| t < q.0) { best = Some((t, k as u16)) } }
                if let Some((_, k)) = best { let v = u * self.all[k as usize].spec().punch; self.knock(sim, k, vec3(v.x, v.y.max(0.0) * 0.5 + 2.2, v.z), Some(actor), heard) } }
            GameEvent::Explosion { pos, radius } => { let far = radius * 1.6; for k in 0..self.all.len() { let d = self.all[k].pos - pos; let l = d.length(); if l < far { let s = 15.0 * (1.0 - l / far) + 1.5; let v = (d.normalize_or(Vec3::Y) + Vec3::Y * 0.7).normalize_or(Vec3::Y) * s; self.knock(sim, k as u16, v, None, heard) } } }
            GameEvent::Swing { actor, .. } => { let Some(a) = sim.actors.get(actor as usize) else { continue }; let u = math::yaw_dir(a.mv.yaw); let c = a.mv.pos + Vec3::Y * 0.5 + u * 0.95; let mut hit = None;
                self.near(c, |k| { let b = &self.all[k as usize]; if hit.is_none() && !b.fixed() && b.pos.distance(c) < 0.75 + b.r() { hit = Some(k) } }); if let Some(k) = hit { self.knock(sim, k, u * 9.0 + Vec3::Y * 3.0, Some(actor), heard) } }
            GameEvent::ObjectDestroyed { object, pos, half, .. } => { if let Some(b) = self.all.iter_mut().find(|b| b.object == object && !b.moved) { b.state = State::Gone } self.wake(pos, half); self.drop_from(sim, pos, half, heard) }
            GameEvent::PieceDestroyed { pos, half, .. } => self.wake(pos, half), _ => {} } }
        let mut i = 0; while i < self.awake.len() { let b = &mut self.all[self.awake[i] as usize]; let hard = roll(b, &sim.phys, &sim.world);
            if hard > 1.2 && b.quiet <= 0.0 { b.quiet = 0.09; sim.events.push(GameEvent::Living(LivingEvent::Bounced { object: b.object, what: b.kind, pos: b.pos, speed: hard })) }
            if matches!(b.kind, LooseKind::Football | LooseKind::BeachBall) { if let Some(g) = self.goals.iter().find(|g| scored(g, b.was, b.pos) && sim.objects.get(g.0 as usize).is_some_and(|o| o.alive)) { b.vel *= 0.15; /* the net holds it */ sim.events.push(GameEvent::Living(LivingEvent::Goal { goal: g.0, ball: b.object, pos: b.pos, actor: b.by })) } }
            if b.state == State::Awake { i += 1 } else { self.awake.remove(i); } }
    }
    fn people(&mut self, sim: &mut Sim, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        for i in 0..sim.actors.len() { let a = &sim.actors[i]; if !a.alive || a.seat.is_some() || a.mv.mode != MoveMode::Ground { continue } let (id, feet, v) = (a.id, a.mv.pos, a.mv.vel.xz()); let (s, top) = (v.length(), if a.mv.crouch { 1.25 } else { 1.82 }); if s < 0.4 { continue }
            let mut hit: [Option<u16>; 6] = [None; 6]; let mut m = 0;
            self.near(feet, |k| { let b = &self.all[k as usize]; if m == hit.len() || b.wait > 0.0 || b.fixed() { return } let q = b.spec(); let d = (b.pos - feet).xz(); if s > q.from && d.length_squared() < (q.touch * b.scale).powi(2) && b.pos.y > feet.y - 0.25 && b.pos.y < feet.y + top && d.dot(v) > -0.05 * s { hit[m] = Some(k); m += 1 } });
            for k in hit.into_iter().flatten() { let b = &self.all[k as usize]; let q = b.spec(); let u = v / s; let away = (b.pos - feet).xz().normalize_or(u); let d = (u + away * 0.7).normalize_or(u) * s * q.kick; self.knock(sim, k, vec3(d.x, if s > 3.5 { s * q.loft } else { 0.0 }, d.y), Some(id), heard) } }
    }
    fn cars(&mut self, sim: &mut Sim, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        for c in 0..self.cars.len() { let (at, rot, v, driver) = self.cars[c]; let s = v.length(); let back = rot.inverse(); let ahead = (back * v) * AHEAD; let (lo, hi) = (ahead.min(Vec3::ZERO) - CAR, ahead.max(Vec3::ZERO) + CAR);
            let mut hit: [Option<u16>; 8] = [None; 8]; let mut m = 0; for p in [at, at + v / s * CAR.z] { self.near(p, |k| { let b = &self.all[k as usize]; if m == hit.len() || b.wait > 0.0 || b.fixed() || hit.contains(&Some(k)) { return } let (q, r) = (back * (b.pos - at), b.r()); if q.cmpgt(lo - r).all() && q.cmplt(hi + r).all() { hit[m] = Some(k); m += 1 } }) }
            for k in hit.into_iter().flatten() { let b = &self.all[k as usize]; let u = v / s; let d = (u + (b.pos - at).normalize_or(u) * 0.45).normalize_or(u); let y = (s * b.spec().loft).min(5.0); self.knock(sim, k, vec3(d.x, 0.0, d.z) * s * 1.1 + Vec3::Y * y, driver, heard) } }
    }
    /// A table is gone: what stood on it in its first place falls.
    fn drop_from(&mut self, sim: &mut Sim, pos: Vec3, half: Vec3, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        let mut hit: [Option<u16>; 8] = [None; 8]; let mut m = 0; let h = half.abs() + 0.35; self.near(pos, |k| { let b = &self.all[k as usize]; if m < hit.len() && !b.moved && !b.fixed() && (b.pos - pos).abs().cmplt(h).all() && b.pos.y > sim.phys.ground(b.pos.x, b.pos.z) + 0.4 { hit[m] = Some(k); m += 1 } });
        for k in hit.into_iter().flatten() { let d = (self.all[k as usize].pos - pos).xz().normalize_or(Vec2::X) * 1.1; self.knock(sim, k, vec3(d.x, 0.8, d.y), None, heard) }
    }
    /// What it lay on may be gone.
    fn wake(&mut self, pos: Vec3, half: Vec3) { for &k in &self.away { let b = &mut self.all[k as usize]; if b.state == State::Rest && b.held && self.awake.len() < MOST && (b.pos - pos).abs().cmplt(half.abs() + 1.0).all() { b.state = State::Awake; b.age = 0.0; b.still = 0.0; self.awake.push(k) } } }
    /// (object, show its static copy?) since the last call.
    /// The Courier leaves: everything lies at its first place, whole. The sim has put the colliders back.
    pub(crate) fn restore(&mut self, w: &WorldData) {
        self.awake.clear();
        for k in self.away.drain(..) {
            let Some(b) = self.all.get_mut(k as usize) else { continue };
            let Some(o) = w.objects.get(b.object as usize) else { continue };
            let pos = o.pos + o.rot * (Vec3::Y * b.spec().lift * o.scale);
            *b = Body { state: State::Rest, pos, was: pos, rot: o.rot, turned: o.rot, vel: Vec3::ZERO, spin: Vec3::ZERO, moved: false, still: 0.0, age: 0.0, wait: 0.0, quiet: 0.0, held: false, by: None, ..*b };
            self.back.push(b.object);
        }
    }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for o in self.seen.drain(..) { f(o, false) } for o in self.back.drain(..) { f(o, true) } }
    fn pose(&self, b: &Body, w: &WorldData, alpha: f32) -> Option<Drawn> {
        let o = w.objects.get(b.object as usize)?; match b.state { State::Gone => None, State::Heap => Some(Drawn::new(b.object, self.heap?, o.pos, o.rot)),
            State::Rest => Some(Drawn::new(b.object, o.mesh, b.origin(b.pos, b.rot), b.rot)),
            State::Awake => { let a = alpha.clamp(0.0, 1.0); let (p, q) = (b.was.lerp(b.pos, a), b.turned.slerp(b.rot, a)); Some(Drawn::new(b.object, o.mesh, b.origin(p, q), q)) } } }
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn)) { for &k in &self.away { let b = &self.all[k as usize]; if b.pos.distance_squared(eye) < range * range { if let Some(d) = self.pose(b, w, alpha) { f(d) } } } }
    /// How this object looks now, if it is one of ours and has moved.
    pub fn look(&self, w: &WorldData, object: u32, alpha: f32) -> Option<Drawn> { let b = self.away.iter().map(|k| &self.all[*k as usize]).find(|b| b.object == object)?; self.pose(b, w, alpha) }
    pub fn awake(&self) -> usize { self.awake.len() }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for &k in &self.away { let b = &self.all[k as usize]; u(k as u64 | (b.state as u64) << 32); for v in [b.pos, b.vel] { for c in v.to_array() { u(c.to_bits() as u64) } } } }
}
/// One tick of one body. Returns how hard it struck something, 0 = not at all.
fn roll(b: &mut Body, phys: &PhysWorld, w: &WorldData) -> f32 {
    let s = b.spec(); let r = b.r(); let mut hard = 0.0f32; b.was = b.pos; b.turned = b.rot; b.age += DT; b.wait = (b.wait - DT).max(0.0); b.quiet = (b.quiet - DT).max(0.0);
    b.vel.y -= s.gravity * DT; b.vel *= (1.0 - s.air * DT).max(0.0); b.vel = b.vel.clamp_length_max(35.0);
    let mut wet = false; if let Some(y) = water(w, b.pos, phys.ground(b.pos.x, b.pos.z)) { let deep = ((y - (b.pos.y - r)) / (2.0 * r)).clamp(0.0, 1.0); if deep > 0.0 { wet = true; b.vel.y += deep * 2.4 * s.gravity * DT; b.vel *= 1.0 - (3.0 * deep * DT).min(1.0) } }
    // ahead
    let v = vec3(b.vel.x, 0.0, b.vel.z); let l = v.length(); if l > 0.05 { let d = v / l;
        if let Some(h) = phys.raycast(b.pos, d, l * DT + r, |_| false).filter(|h| h.nrm.y < 0.6) { let n = vec3(h.nrm.x, 0.0, h.nrm.z).normalize_or(-d); let into = -b.vel.dot(n); if into > 0.0 { b.vel += n * into * (1.0 + s.bounce); hard = into } let p = h.pos - d * r; b.pos.x = p.x; b.pos.z = p.z }
        else { b.pos.x += b.vel.x * DT; b.pos.z += b.vel.z * DT } }
    // up and down
    let mut floor: Option<(f32, Vec3, bool)> = None;
    if b.vel.y > 0.0 { let up = b.vel.y * DT; if phys.raycast(b.pos, Vec3::Y, up + r, |_| false).is_some() { b.vel.y *= -s.bounce } else { b.pos.y += up } }
    else { let fall = -b.vel.y * DT; match phys.raycast(b.pos + Vec3::Y * 0.2, Vec3::NEG_Y, 0.2 + r + fall + 0.01, |_| false) { Some(h) if h.nrm.y > 0.3 => floor = Some((h.pos.y + r, h.nrm, h.owner != Owner::Terrain)), _ => b.pos.y -= fall } }
    let g = phys.ground(b.pos.x, b.pos.z) + r; if b.pos.y < g && floor.is_none_or(|f| f.0 < g) { floor = Some((g, phys.hf.normal(b.pos.x, b.pos.z), false)) }
    if let Some((y, n, held)) = floor { b.pos.y = y; b.held = held; let into = -b.vel.dot(n);
        if into > 1.0 { b.vel += n * into * (1.0 + s.bounce); hard = hard.max(into) } else { if into > 0.0 { b.vel += n * into } let q = b.vel.length(); if q > 0.0 { b.vel *= ((q - s.roll * DT) / q).max(0.0) } } }
    // turning
    let flat = vec3(b.vel.x, 0.0, b.vel.z); match (s.lies, floor.is_some() || wet) {
        (None, true) => b.spin = Vec3::Y.cross(flat) / r,
        (Some(tilt), true) => { let axis = b.rot * Vec3::Y; let d = vec3(axis.x, 0.0, axis.z).normalize_or(flat.normalize_or(Vec3::X)); let to = d * (1.0 - tilt * tilt).sqrt() + Vec3::Y * tilt; let turn = Quat::from_rotation_arc(axis.normalize_or(Vec3::Y), to); b.rot = (Quat::IDENTITY.slerp(turn, 1.0 - (-14.0 * DT).exp()) * b.rot).normalize(); b.spin = to * (flat.dot(d.cross(Vec3::Y)) / r) }
        _ => {} }
    b.rot = (Quat::from_scaled_axis(b.spin.clamp_length_max(60.0) * DT) * b.rot).normalize();
    let calm = (floor.is_some() || wet) && b.vel.length() < 0.25; b.still = if calm { b.still + DT } else { 0.0 }; let sound = b.pos.is_finite() && b.rot.is_finite();
    if b.still > STILL || b.age > LONGEST || !sound { if !sound { b.pos = b.was; b.rot = b.turned } b.vel = Vec3::ZERO; b.spin = Vec3::ZERO; b.state = State::Rest; b.was = b.pos; b.turned = b.rot; b.held |= floor.is_none() }
    hard
}
