//! Lobbed grenades: each one that could hurt the listener ticks, faster and faster, from where it is. The sim stops reporting a grenade that lies still, so its fuse is kept here.
use super::*;
#[derive(Clone, Copy)] pub(crate) struct Lob { actor: ActorId, pos: Vec3, vel: Vec3, born: f64, next: f64, /// thrown by the launcher: shorter fuse, and it bursts instead of exploding
    charge: bool }
/// Seconds from the hand to the blast
const FUSE: f32 = 2.4; const CHARGE_FUSE: f32 = 2.0; const REACH: f32 = 12.0;
impl Lob { fn fuse(&self) -> f32 { if self.charge { CHARGE_FUSE } else { FUSE } } }
impl Audio {
    pub(crate) fn lob(&mut self, actor: ActorId, pos: Vec3, vel: Vec3) { if !pos.is_finite() || !vel.is_finite() { return } if self.lobs.len() >= 48 { self.lobs.remove(0); } let c = self.clock; self.lobs.push(Lob { actor, pos, vel, born: c, next: c + 0.12, charge: false }) }
    /// The same for a charge of the launcher
    pub(crate) fn lob_charge(&mut self, actor: ActorId, pos: Vec3, vel: Vec3) { let n = self.lobs.len(); self.lob(actor, pos, vel); if self.lobs.len() > n || n >= 48 { if let Some(b) = self.lobs.last_mut() { b.charge = true } } }
    /// Is the thing that flies here one of the launcher's charges? They may be as fast as a rocket, but have no motor.
    pub(crate) fn is_charge(&self, pos: Vec3) -> bool { self.lobs.iter().any(|b| b.charge && b.pos.distance(pos) < 4.0) }
    /// a report of where one of them is: the one that is expected closest to it
    pub(crate) fn lob_seen(&mut self, pos: Vec3, vel: Vec3) { if let Some(b) = self.lobs.iter_mut().min_by(|a, b| a.pos.distance_squared(pos).total_cmp(&b.pos.distance_squared(pos))) { if b.pos.distance(pos) < 4.0 { b.pos = pos; b.vel = vel } } }
    /// It went off. Was it a launcher's charge?
    pub(crate) fn lob_gone(&mut self, pos: Vec3) -> bool { if let Some(k) = (0..self.lobs.len()).min_by(|a, b| self.lobs[*a].pos.distance_squared(pos).total_cmp(&self.lobs[*b].pos.distance_squared(pos))) { if self.lobs[k].pos.distance(pos) < 4.0 { return self.lobs.remove(k).charge } } false }
    /// How loud this one ticks for the listener now, None = it does not. The player's own is on its way out at first
    fn tick_gain(&self, b: &Lob, local: ActorId) -> Option<f32> { let age = (self.clock - b.born) as f32; let d = b.pos.distance(self.l.pos); (d <= REACH && age <= b.fuse() - 0.03 && (b.actor != local || (age >= 0.9 && d <= 7.0))).then(|| 0.35 + 0.65 * (1.0 - smooth(8.5, REACH + 1.0, d))) }
    /// Every grenade that warns the player at this moment: where it is, and how clearly it is heard, on the scale of [`audible`], but never below 0.03: a tick is short, and stands out by its pitch even where it is no louder than the background. For marks on the screen; read it after `update`.
    pub fn ticking(&self, mut f: impl FnMut(Vec3, f32)) { let def = Sfx::FuseTick.def(); for b in &self.lobs { if let Some(g) = self.tick_gain(b, self.me) { let d = b.pos.distance(self.l.pos); let k = ((def.loud + dsp::to_db(attenuation(d, def.near, def.far) * g) - BED) / 30.0).clamp(0.03, 1.0); f(b.pos, k) } } }
    pub(crate) fn fuses(&mut self, local: ActorId) {
        let c = self.clock; self.lobs.retain(|b| c - b.born < b.fuse() as f64 + 0.1); for k in 0..self.lobs.len() { let b = self.lobs[k]; if c < b.next { continue } let age = (c - b.born) as f32; let u = (age / b.fuse()).clamp(0.0, 1.0); self.lobs[k].next = c + (0.24 - 0.17 * u) as f64;
            let Some(gain) = self.tick_gain(&b, local) else { continue }; self.play(Sfx::FuseTick, Play { pos: Some(b.pos), gain: gain * (0.8 + 0.2 * u), rate: 0.94 + 0.16 * u, threat: 1.0, ..Play::default() }) }
    }
    /// The blast of a shockwave grenade: air alone, no fire and no pieces. Never plays the sounds of [`GameEvent::Explosion`].
    pub fn shockwave(&mut self, pos: Vec3, radius: f32) {
        if !pos.is_finite() { return } self.lob_gone(pos); let d = pos.distance(self.l.pos); let size = if radius.is_finite() { (radius / 5.0).clamp(0.6, 1.5) } else { 1.0 }; self.play(Sfx::AirPush, Play { pos: Some(pos), delay: travel(d), rate: 1.08 - 0.08 * size, ..Play::default() })
    }
}
