//! Bots, doors and small things to search. Runs between `AiDirector::think` and `Living::before`: a bot that walks towards a closed leaf reaches for it.
use crate::{leaf::*, *};
use pal_core::math::*;

/// The closed door this actor is about to walk into, by object id.
pub fn door_ahead(l: &Living, a: &Actor, inp: &InputFrame, reach: f32) -> Option<u32> {
    if !a.alive || a.mv.mode != MoveMode::Ground || inp.mv.length_squared() < 0.04 { return None }
    let wish = (yaw_right(inp.yaw) * inp.mv.x + yaw_dir(inp.yaw) * inp.mv.y).normalize_or_zero(); let p = a.mv.pos; let mut best: Option<(f32, u32)> = None;
    l.doors.near(p, reach + WIDTH, |_, d| { if !d.closed() { return }
        let q = d.hinge.local(p); if q.y < -0.7 || q.y > HEIGHT - 0.3 { return } let vz = -wish.dot(d.hinge.inward()) * if q.z >= 0.0 { 1.0 } else { -1.0 }; let gap = q.z.abs() - pal_move::RADIUS; if gap > reach || vz < 0.2 { return }
        let x = q.x + wish.dot(d.hinge.along(0.0)) * (q.z.abs() / vz).min(2.0); if x < -0.25 || x > WIDTH + 0.25 { return } if best.is_none_or(|b| gap < b.0) { best = Some((gap, d.object)) } });
    best.map(|b| b.1)
}

/// A door a bot came through and means to close.
#[derive(Clone, Copy, Debug)]
pub struct Behind { door: u32, side: f32, until: u64 }
/// Reach at which a bot takes the handle. Near enough that it need not look at the door.
const HAND: f32 = 0.75;

impl Living {
    /// Between `AiDirector::think` and `before`: bots open the doors in their way. One in six closes the door behind itself, the same ones every time.
    pub fn assist(&mut self, sim: &Sim, inputs: &mut [InputFrame], driven: impl Fn(ActorId) -> bool) {
        for (i, a) in sim.actors.iter().enumerate().take(self.claim.len()) {
            if !a.alive || a.mv.mode != MoveMode::Ground || !driven(a.id) { continue } let Some(inp) = inputs.get_mut(i) else { continue };
            // the harvester sounds her horn at it
            if let Some(d) = self.movers.aside(sim, a) { inp.mv = vec2(d.dot(math::yaw_right(inp.yaw)), d.dot(math::yaw_dir(inp.yaw))).normalize_or(Vec2::X) }
            if inp.use_held || inp.use_pressed { continue }
            let mut want = None;
            // a finger needs a moment between two presses; bots do not all press on the same tick
            if (sim.tick + i as u64) % 8 == 0 { want = door_ahead(self, a, inp, HAND); if let Some(door) = want { let h = (door as u64 ^ (i as u64) << 20).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
                if h % 6 == 0 { if let Some(d) = self.doors.by_object(door) { self.behind[i] = Some(Behind { door, side: d.hinge.local(a.mv.pos).z, until: sim.tick + 150 }) } } } }
            if let (None, Some(b)) = (want, self.behind[i]) {
                // pressed but not open yet, or opened and later closed by somebody else: give up when the time is over
                let Some(d) = self.doors.by_object(b.door).filter(|_| sim.tick < b.until) else { self.behind[i] = None; continue }; let z = d.hinge.local(a.mv.pos).z;
                if d.goal != 0.0 && z * b.side < 0.0 && z.abs() > 0.75 && !a.mv.sprinting { want = Some(b.door); self.behind[i] = None }
            }
            if let Some(door) = want { inp.use_pressed = true; inp.use_held = true; if let Some(c) = self.claim.get_mut(i) { *c = Some(door) } }
        }
    }
    /// A calm bot next to something unsearched stops for a second, in half of the cases, the same ones every time.
    /// Call it after `assist`. `ready` = driven by a bot, and not fighting, fleeing or healing (`AiDirector::is_calm`).
    pub fn assist_search(&mut self, sim: &Sim, inputs: &mut [InputFrame], ready: impl Fn(ActorId) -> bool) {
        for (i, a) in sim.actors.iter().enumerate().take(self.hunt.len()) {
            let Some(inp) = inputs.get_mut(i) else { continue }; let mut h = self.hunt[i];
            if h.at.is_none() { if (sim.tick + i as u64) % 16 != 0 || !a.alive || a.mv.mode != MoveMode::Ground || !a.mv.grounded || a.action.kind != ActionKind::None || inp.use_held || inp.fire || inp.mv.length_squared() < 0.01 || !ready(a.id) { continue }
                let c = a.center(); let mut best: Option<(f32, u32)> = None; self.stores.near(c, 1.9, |s| { let d = s.pos.distance(c); let coin = (s.object as u64 ^ (i as u64) << 20).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40; if !s.done && h.tried != Some(s.object) && coin % 2 == 0 && (s.pos.y - c.y).abs() < 1.1 && best.is_none_or(|b| d < b.0) { best = Some((d, s.object)) } });
                let Some((_, o)) = best else { continue }; h = Hunt { at: Some(o), tried: Some(o), until: sim.tick + 80 } }
            let s = h.at.and_then(|o| self.stores.by_object(o)).copied(); match s {
                Some(s) if !s.done && !s.gone && sim.tick < h.until && a.alive && ready(a.id) && s.pos.distance(a.center()) < USE_REACH => { let d = s.pos - a.mv.eye(); inp.yaw = (-d.x).atan2(-d.z); inp.pitch = d.y.atan2(vec2(d.x, d.z).length()); inp.mv = Vec2::ZERO; inp.sprint = false; inp.jump = false; inp.jump_pressed = false; inp.use_pressed = sim.tick + 80 == h.until; inp.use_held = true; if let Some(c) = self.claim.get_mut(i) { *c = Some(s.object) } }
                _ => h.at = None }
            self.hunt[i] = h;
        }
    }
}
/// What a bot is searching, and the last thing it tried: never twice in a row.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hunt { at: Option<u32>, tried: Option<u32>, until: u64 }
