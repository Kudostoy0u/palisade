//! The bells in the city's tower: whatever strikes one makes it ring and swing. When all four have rung within a minute, the door of the strong-room goes open, once a match.
use crate::{movers::Movers, Drawn};
use pal_core::*;
use pal_sim::*;

/// The one switch. false: bells are silent iron and the strong-room stays as the world built it, without loot.
pub const RING: bool = true;
const BELL: &str = "city/bell"; pub const DOOR: &str = "city/strongroom_door";
/// The bells of a tower hang this close to one of them that has all the others around it (the outer two of the city's are 27.5 m apart). One bell on its own rings, but counts for nothing.
const TOGETHER: f32 = 25.0; const FULL: usize = 4;
/// All of them within this time
pub const WITHIN: f32 = 60.0;
/// One blow is one stroke, however many pellets it has
const STROKE: f32 = 0.35; /// so long it swings after a blow
const RINGS: f32 = 9.0;
/// What lies in the strong-room, from the door's hinge (`r_city::STRONGROOM_LOOT`): place, turn, an ammunition box?
const LOOT: [(Vec3, f32, bool); 3] = [(Vec3::new(3.0, 0.25, -3.62), 0.0, false), (Vec3::new(-0.4, 0.25, -3.82), 0.0, false), (Vec3::new(-0.5, 0.25, -1.62), std::f32::consts::FRAC_PI_2, true)];

/// All that a match knows about a bell, for the network: the tick of the last blow (0: none yet), how far it hung out then (radians) and how fast it swung after it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct BellState { pub struck: u32, pub lean: f32, pub push: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Bell { pub state: BellState, pub object: u32, pub tower: bool, /// seconds since it was struck last, and how hard it swings
    pub since: f32, swing: f32, was: f32, a: f32, v: f32 }
#[derive(Default)]
pub struct Bells { pub all: Vec<Bell>, mesh: Option<MeshId>, door: Option<u32>, pub opened: bool, /// bells of the tower that a script wants struck in the next tick
    pub ask: usize, seen: Vec<(u32, bool)> }
impl Bell {
    /// One tick; true when it has come to rest.
    fn go_on(&mut self) -> bool { if self.since < f32::MAX { self.since += DT } self.was = self.a; if self.swing <= 0.0 { return false } self.v += (-9.0 * self.a - 0.35 * self.v) * DT; self.a += self.v * DT; self.swing -= DT; if self.swing > 0.0 { return false } self.a = 0.0; self.was = 0.0; self.v = 0.0; true }
}
impl Bells {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Bells {
        let Some(mesh) = reg.get(BELL).filter(|_| RING) else { return Bells::default() }; let at: Vec<(u32, Vec3)> = sim.world.objects.iter().enumerate().filter(|(_, o)| o.mesh == mesh).map(|(i, o)| (i as u32, o.pos)).collect();
        let near = |a: Vec3, b: Vec3| a.distance(b) < TOGETHER; let heart: Vec<Vec3> = at.iter().filter(|b| at.iter().filter(|c| near(c.1, b.1)).count() >= FULL).map(|b| b.1).collect();
        let all: Vec<Bell> = at.iter().map(|b| Bell { state: BellState::default(), object: b.0, tower: heart.iter().any(|h| near(*h, b.1)), since: f32::MAX, swing: 0.0, was: 0.0, a: 0.0, v: 0.0 }).collect();
        let door = reg.get(DOOR).and_then(|d| sim.world.objects.iter().position(|o| o.mesh == d)).map(|i| i as u32); Bells { seen: Vec::with_capacity(all.len() * 2), all, mesh: Some(mesh), door, opened: false, ask: 0 }
    }
    /// How many bells of the tower have rung within the last minute.
    pub fn rung(&self) -> usize { self.all.iter().filter(|b| b.tower && b.since <= WITHIN).count() }
    /// Bell `k` is struck: `push` is how hard and to which side.
    fn strike(&mut self, sim: &mut Sim, k: usize, push: f32, by: Option<ActorId>, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        let Some(b) = self.all.get_mut(k) else { return }; let Some(o) = sim.world.objects.get(b.object as usize) else { return }; if b.swing <= 0.0 { self.seen.push((b.object, false)) } b.since = 0.0; b.swing = RINGS; b.v = (b.v + push).clamp(-1.0, 1.0); b.state = BellState { struck: (sim.tick as u32).max(1), lean: b.a, push: b.v };
        let (object, pos, tower) = (b.object, o.pos + o.rot * (Vec3::NEG_Y * 2.0), b.tower); let count = if tower { self.rung() as u8 } else { 0 }; sim.events.push(GameEvent::Living(LivingEvent::BellRung { object, pos, count, actor: by })); if let Some(a) = by { if heard.len() < 64 { heard.push((a, pos, 60.0)) } }
    }
    /// One tick of swinging. Server and client both.
    pub fn swing(&mut self) { for b in &mut self.all { if b.go_on() { self.seen.push((b.object, true)) } } }
    /// Client: bell `k` of `all` as the server has it. No events.
    pub fn set_state(&mut self, k: usize, s: BellState, tick: u64) {
        let Some(b) = self.all.get_mut(k) else { return }; if b.state == s || !(s.lean + s.push).is_finite() { return } b.state = s; let swung = b.swing > 0.0; let age = if s.struck == 0 { u64::MAX } else { tick.saturating_sub(s.struck as u64) };
        b.since = if s.struck == 0 { f32::MAX } else { 0.0 }; b.swing = 0.0; b.a = 0.0; b.was = 0.0; b.v = 0.0; if age < (RINGS / DT) as u64 { b.swing = RINGS; b.a = s.lean; b.was = s.lean; b.v = s.push; for _ in 0..age { b.go_on(); } } else if s.struck > 0 { b.since = age as f32 * DT }
        if swung != (b.swing > 0.0) { self.seen.push((b.object, swung)) }
    }
    /// Client: the strong-room is open. Its lockers stand in it, in the same order and with the same numbers as on the server. The door itself is a machine with a state of its own.
    pub fn set_opened(&mut self, sim: &mut Sim) { if self.opened { return } self.opened = true; if let Some(p) = self.door.and_then(|d| sim.world.objects.get(d as usize)).map(|o| o.pos) { for (at, yaw, ammo) in LOOT { sim.add_chest(p + at, yaw, ammo); } } }
    /// After the sim's step. `from`: the first event of this tick.
    pub fn step(&mut self, sim: &mut Sim, from: usize, movers: &mut Movers, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        if self.all.is_empty() { return }
        self.swing();
        let n = sim.events.len(); let mut by = None; for e in from.min(n)..n { let (p, more, hard) = match sim.events[e] { GameEvent::Tracer { actor, .. } | GameEvent::Swing { actor, .. } => { by = Some(actor); continue } GameEvent::Impact { pos, .. } => (pos, 0.25, 0.35), GameEvent::HarvestHit { pos, actor, .. } => { by = Some(actor); (pos, 0.25, 0.5) } GameEvent::Explosion { pos, radius } => (pos, radius * 0.7, 1.0), _ => continue };
            for k in 0..self.all.len() { let b = &mut self.all[k]; let Some(o) = sim.world.objects.get(b.object as usize) else { continue }; let q = o.rot.inverse() * (p - o.pos) / o.scale; if vec2(q.x, q.z).length() > 1.65 + more || q.y > 0.9 + more || q.y < -3.1 - more || b.since < STROKE { continue }
                self.strike(sim, k, hard * if q.x > 0.0 { -1.0 } else { 1.0 }, by, heard) } }
        if self.ask > 0 { let mut left = std::mem::take(&mut self.ask); for k in 0..self.all.len() { if left > 0 && self.all[k].tower && self.all[k].since > WITHIN { self.strike(sim, k, 0.5, None, heard); left -= 1 } } }
        if !self.opened && sim.phase != Phase::Lobby && self.rung() >= FULL { if let Some(d) = self.door.filter(|d| movers.by_object(*d).is_some() && sim.objects.get(*d as usize).is_some_and(|o| o.alive)) { movers.signal(sim, d); self.set_opened(sim) } }
    }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for (o, s) in self.seen.drain(..) { f(o, s) } }
    /// They swing about their beam, which runs along Z.
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn)) { let Some(mesh) = self.mesh else { return }; for b in self.all.iter().filter(|b| b.swing > 0.0) { if let Some(o) = w.objects.get(b.object as usize).filter(|o| o.pos.distance_squared(eye) < range * range) { f(Drawn::new(b.object, mesh, o.pos, o.rot * Quat::from_rotation_z(b.was + (b.a - b.was) * alpha))) } } }
    /// The Courier leaves: silence again.
    pub fn restore(&mut self) { for b in &mut self.all { if b.swing > 0.0 { self.seen.push((b.object, true)) } b.since = f32::MAX; b.swing = 0.0; b.a = 0.0; b.was = 0.0; b.v = 0.0; b.state = BellState::default() } self.ask = 0 }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for b in &self.all { u(b.since.to_bits() as u64 ^ (b.a.to_bits() as u64) << 32) } u(self.opened as u64) }
}
