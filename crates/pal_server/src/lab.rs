//! Laboratory: a wire with delay, jitter and loss, and players made of code. For tests and measurements only.
use glam::*;
use pal_core::*;
use pal_net::*;
use pal_sim::*;
use std::{cell::RefCell, collections::BinaryHeap, cmp::Reverse, rc::Rc};

/// One direction. Times in microseconds of simulated time.
pub struct Wire { q: BinaryHeap<Reverse<(u64, u64, Vec<u8>)>>, rng: math::Rng, pub delay: f32, pub jitter: f32, pub loss: f32, n: u64, pub sent: u64, pub dropped: u64 }
impl Wire {
    /// Milliseconds one way, share lost.
    pub fn new(seed: u64, delay: f32, jitter: f32, loss: f32) -> Wire { Wire { q: BinaryHeap::new(), rng: math::Rng::new(seed), delay, jitter, loss, n: 0, sent: 0, dropped: 0 } }
    pub fn put(&mut self, now: u64, p: Vec<u8>) { self.sent += 1; if self.rng.f() < self.loss { self.dropped += 1; return } let d = self.delay + self.rng.f() * self.jitter; self.n += 1; self.q.push(Reverse((now + (d * 1000.0) as u64, self.n, p))) }
    pub fn take(&mut self, now: u64) -> Option<Vec<u8>> { if self.q.peek()?.0.0 > now { return None } self.q.pop().map(|p| p.0.2) }
}
/// The client's end of two wires.
pub struct End { pub up: Rc<RefCell<Wire>>, pub down: Rc<RefCell<Wire>>, pub now: u64 }
impl Link for End { fn send(&mut self, p: &[u8]) { self.up.borrow_mut().put(self.now, p.to_vec()) } fn recv(&mut self) -> Option<Vec<u8>> { self.down.borrow_mut().take(self.now) } }

/// Plays by a list of habits: runs, jumps, builds up, edits, loots, performs gestures, shoots at whoever is near. Sees only its own client's copy.
pub struct Script { rng: math::Rng, t: u32, yaw: f32, plan: u32, until: u32 }
impl Script {
    pub fn new(seed: u64) -> Script { Script { rng: math::Rng::new(seed), t: 0, yaw: 0.0, plan: 0, until: 0 } }
    pub fn play(&mut self, sim: &Sim, me: ActorId) -> InputFrame {
        self.t += 1; let t = self.t; let mut f = InputFrame { yaw: self.yaw, ..Default::default() }; let Some(a) = sim.actors.get(me as usize) else { return f }; if !a.alive { return f }
        if a.mv.mode == MoveMode::Transport { f.jump_pressed = t % 60 == 0; return f }
        let foe = sim.actors.iter().filter(|b| b.alive && b.id != me && b.mv.mode == MoveMode::Ground && b.mv.pos.distance(a.mv.pos) < 90.0).min_by(|x, y| x.mv.pos.distance_squared(a.mv.pos).total_cmp(&y.mv.pos.distance_squared(a.mv.pos)));
        if t >= self.until { self.plan = if foe.is_some() && self.rng.chance(0.6) { 1 } else { [0, 2, 3, 4, 2, 2, 3, 5][self.rng.below(8)] }; self.until = t + 60 + self.rng.below(150) as u32; self.yaw += self.rng.range(-1.6, 1.6) } let left = self.until - t;
        f.mv = vec2(0.0, 1.0); f.sprint = true; f.jump = t % 140 < 4; f.yaw = self.yaw + (t as f32 * 0.05).sin() * 0.25; f.pitch = (t as f32 * 0.031).sin() * 0.2; let hands = a.build_piece.is_none() && a.edit.is_none();
        match self.plan {
            1 => if let Some(b) = foe { let gun = (1..=5u8).find(|s| a.slots[*s as usize - 1].is_some_and(|s| s.item.is_gun() && (s.mag > 0 || gun(s.item, s.rarity).is_some_and(|g| a.ammo[g.ammo] > 0)))).unwrap_or(0); if a.selected != gun || !hands { f.select_slot = Some(gun) }
                let (y, p) = aim_angles_in(&a.mv, a.ads, b.center() + Vec3::Y * 0.2, &sim.phys); f.yaw = y - a.recoil.y; f.pitch = p - a.recoil.x; f.ads = t % 200 > 90; f.fire = t % 47 > 9; f.mv = vec2(if t / 45 % 2 == 0 { 1.0 } else { -1.0 }, 0.2); f.sprint = false },
            2 => { let k = [PieceKind::Ramp, PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp][(left / 9 % 4) as usize]; if a.build_piece != Some(k) { f.build_piece = Some(k) } f.fire = t % 9 > 1; f.pitch = 0.1 }
            3 => { // build a wall, open it, close the edit, walk through
                if left > 90 { if a.build_piece != Some(PieceKind::Wall) { f.build_piece = Some(PieceKind::Wall) } f.fire = left % 20 > 10; f.mv = Vec2::ZERO } else { f.pitch = 0.0; f.mv = Vec2::ZERO; if a.edit.is_none() { if hands { f.edit_pressed = left % 30 == 0 } else { f.select_slot = Some(0) } } else { f.fire = left % 30 > 8 && left % 30 < 20; f.edit_pressed = left % 30 == 1 } } }
            4 => { // go for loot
                let p = sim.pickups.iter().map(|p| p.pos).chain(sim.chests.iter().filter(|c| !c.opened).map(|c| c.pos)).filter(|p| p.distance(a.mv.pos) < 45.0 && (p.y - a.mv.pos.y).abs() < 3.0).min_by(|x, y| x.distance_squared(a.mv.pos).total_cmp(&y.distance_squared(a.mv.pos)));
                if let Some(p) = p { let d = p + Vec3::Y * 0.3 - a.mv.eye(); let (y, q) = math::dir_to_yaw_pitch(d); f.yaw = y; f.pitch = q.clamp(-1.4, 1.0); let near = vec2(d.x, d.z).length() < 1.9; if near { f.mv = Vec2::ZERO; f.sprint = false } f.use_held = near && t % 50 > 4 } if !hands { f.select_slot = Some(0) } }
            5 => { // stand still and perform something; whoever still runs or holds a plan first comes to rest
                f.mv = Vec2::ZERO; f.sprint = false; f.jump = false; if !hands { f.select_slot = Some(0) }
                if hands && a.gesture.now.is_none() && left % 40 == 20 { f.emote = Emote::ALL.get(self.rng.below(EMOTES_READY)).copied() } }
            _ => { if a.selected != 0 || !hands { f.select_slot = Some(0) } f.fire = t % 100 > 60; if t % 170 == 0 { f.crouch_pressed = true } }
        }
        f
    }
}
