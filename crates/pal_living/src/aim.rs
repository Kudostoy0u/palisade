//! What lies under the crosshair when a shot leaves.
//!
//! The rules send a bullet from the shoulder to the solid thing the crosshair meets. Small things that are no solid bodies (a bird, the glass of a lamp, a
//! bottle) are not met that way: the crosshair looks past them at something far off, and the bullet passes half a metre beside them or ends on an eave.
//! So everything small asks here too: whoever has it under the crosshair, with nothing solid in between, has hit it.
use pal_core::{phys::{Owner, PhysWorld}, *};
use pal_sim::*;

const REACH: f32 = 280.0; /// a thing may stand this close behind or inside something solid, such as a lamp around its post
const SLACK: f32 = 0.3; /// a tracer that starts farther from its shooter is a round already in flight
const HAND: f32 = 3.0;

/// The crosshair line of one shot. Of a shotgun only the first pellet has one.
pub(crate) struct Line { event: usize, eye: Vec3, dir: Vec3, muzzle: Vec3, own: Option<Owner> }

/// The crosshair lines of all shots since event `from`.
pub(crate) fn lines(sim: &Sim, from: usize) -> Vec<Line> {
    let mut v: Vec<Line> = vec![]; let mut shots: Vec<(ActorId, Vec3)> = vec![];
    for (event, e) in sim.events.iter().enumerate().skip(from) { match *e {
        GameEvent::Shot { actor, dir, .. } => shots.push((actor, dir)),
        GameEvent::Tracer { actor, from: muzzle, .. } => { let Some(k) = shots.iter().position(|s| s.0 == actor) else { continue }; let dir = shots.swap_remove(k).1; let Some(a) = sim.actors.get(actor as usize) else { continue };
            if muzzle.distance(a.mv.pos + Vec3::Y * 1.4) > HAND { continue } let mut mv = a.mv.clone(); mv.yaw = (-dir.x).atan2(-dir.z); mv.pitch = dir.y.clamp(-1.0, 1.0).asin();
            let eye = pal_move::aim(&mv, a.ads, &sim.phys, 0.1).0; let eye = eye + dir * (muzzle - eye).dot(dir).max(0.0); v.push(Line { event, eye, dir, muzzle, own: a.mv.aboard }) }
        _ => {} } }
    v
}
/// The line that belongs to the tracer of event `e`.
pub(crate) fn of(v: &[Line], e: usize) -> Option<&Line> { v.iter().find(|l| l.event == e) }
impl Line {
    pub fn far(&self) -> (Vec3, Vec3) { (self.eye, self.eye + self.dir * REACH) }
    /// How far beside the crosshair `c` lies, if that is less than `r` and neither the view nor the bullet's way to it is blocked.
    pub fn on(&self, phys: &PhysWorld, c: Vec3, r: f32) -> Option<f32> {
        let t = (c - self.eye).dot(self.dir); if !(0.0..REACH).contains(&t) { return None } let beside = c.distance(self.eye + self.dir * t); if beside > r { return None }
        let free = |a: Vec3| { let d = c - a; let l = d.length(); let need = l - r - SLACK; need <= 0.0 || phys.raycast(a, d / l, need, |w| self.own == Some(w)).is_none() }; (free(self.eye) && free(self.muzzle)).then_some(beside)
    }
}
