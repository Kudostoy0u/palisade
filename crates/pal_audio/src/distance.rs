//! Shots far away: late by the speed of sound, dull, and thrown back by the hills and houses that really stand there.
use super::*;

/// Metres per second in summer air.
const SOUND: f32 = 343.0;
/// Directions the surroundings are sampled in; one of them is refreshed per call of [`Audio::look_around`].
const RAYS: usize = 24;
/// How far a hill or a house can stand away and still answer.
const RANGE: f32 = 360.0;
/// An echo closer behind the shot than this melts into it and is left to the ordinary tail (seconds).
const APART: f32 = 0.11;

/// Samples until a sound from `d` metres away arrives. Beyond 650 m nothing is played.
pub(crate) fn travel(d: f32) -> u32 { if d.is_finite() { (d.clamp(0.0, 650.0) / SOUND * 48_000.0) as u32 } else { 0 } }
/// Air, grass and trees swallow the highs: from 100 m on a shot is a dull thump (5 kHz are left at 100 m, 900 Hz at 600 m).
/// Low-pass in Hz to hand to the mixer, which multiplies it by its own, much weaker air absorption; that share is taken out here.
pub(crate) fn haze(d: f32) -> f32 { if d < 60.0 { 20_000.0 } else { (520_000.0 / d * (1.0 + (d / 85.0).powf(1.15))).min(20_000.0) } }
/// The low end of a shot carries further than the plain distance law of the mixer, so that a fight 600 m away is still heard over wind and leaves.
pub(crate) fn carry(d: f32) -> f32 { (1.0 + 2.5 * smooth(90.0, 600.0, d)) * (1.0 - smooth(600.0, 760.0, d)) }
/// A gunshot across the street is louder than any footstep: lifts the near layer between 12 and 130 m; close up it stays as it was approved.
pub(crate) fn across(d: f32) -> f32 { 1.0 + 1.25 * smooth(12.0, 45.0, d) }

#[derive(Clone, Copy)] struct Wall { pos: Vec3, house: bool }
/// What stands around the listener, and who was answered when.
#[derive(Default)] pub(crate) struct Around { walls: [Option<Wall>; RAYS], next: usize, answered: Vec<(ActorId, f64)>, /// far shots of the last seconds, fading, and when it was last counted
    crowd: (f32, f64) }
impl Around {
    /// The two best echoes of a shot at `from`, heard at `ear`: where they come from, metres they travelled, share of the sound that comes back.
    fn answers(&self, from: Vec3, ear: Vec3) -> [Option<(Vec3, f32, f32)>; 2] {
        let direct = from.distance(ear); let mut best: [Option<(Vec3, f32, f32)>; 2] = [None; 2]; let score = |e: &(Vec3, f32, f32)| e.2 / e.1.max(1.0);
        for w in self.walls.iter().flatten() {
            let path = from.distance(w.pos) + w.pos.distance(ear); if path - direct < APART * SOUND { continue }
            let e = (w.pos, path, if w.house { 0.75 } else { 0.55 });
            // two answers at the same moment would only sound like one louder one
            if let Some(b) = best[0] { if (b.1 - path).abs() < APART * SOUND { if score(&e) > score(&b) { best[0] = Some(e) } continue } }
            if best[0].is_none_or(|b| score(&e) > score(&b)) { best[1] = best[0]; best[0] = Some(e) } else if best[1].is_none_or(|b| score(&e) > score(&b)) { best[1] = Some(e) }
        }
        best
    }
    fn due(&mut self, who: ActorId, now: f64) -> bool {
        self.answered.retain(|a| now - a.1 < 0.24 && now >= a.1); if self.answered.len() >= 16 || self.answered.iter().any(|a| a.0 == who) { return false } self.answered.push((who, now)); true
    }
    /// A lone duel far away is heard in full; in the first minutes, with shots from every side, each one steps back so that they do not run together into a rumble.
    fn share(&mut self, d: f32, now: f64) -> f32 {
        let (n, t) = self.crowd; let n = n * (-(now - t).clamp(0.0, 60.0) as f32 / 1.5).exp(); self.crowd = (n + smooth(100.0, 200.0, d), now); let less = (1.0 + (n - 5.0).max(0.0) / 4.0).powf(-0.5); 1.0 - (1.0 - less) * smooth(100.0, 260.0, d)
    }
    pub(crate) fn forget(&mut self) { *self = Around::default() }
}
impl Audio {
    /// Once a frame during a match: lets the game's ray caster find what stands around the player, so that far shots echo off it. One ray per call.
    /// `ray(from, direction, length)` returns the nearest hit and whether it is a building (true) or land (false). Never called: far shots have no echoes.
    pub fn look_around(&mut self, mut ray: impl FnMut(Vec3, Vec3, f32) -> Option<(Vec3, bool)>) {
        let k = self.around.next; self.around.next = (k + 1) % RAYS; let turn = (k as f32 + 0.5) / RAYS as f32 * std::f32::consts::TAU; let rise = if k % 2 == 0 { 0.02f32 } else { 0.07 };
        let from = self.l.pos + Vec3::Y * 3.0; let dir = vec3(turn.sin() * rise.cos(), rise.sin(), turn.cos() * rise.cos());
        // what is closer than 20 m is a wall of the same room or a tree trunk
        self.around.walls[k] = ray(from, dir, RANGE).filter(|h| h.0.is_finite() && h.0.distance(from) > 20.0).map(|(pos, house)| Wall { pos, house });
    }
    /// The far layer of somebody's shot and what the surroundings throw back of it.
    pub(crate) fn far_shot(&mut self, far: Sfx, pos: Vec3, gain: f32, occ: f32, who: ActorId) {
        let d = pos.distance(self.l.pos); let share = self.around.share(d, self.clock); self.play(far, Play { pos: Some(pos), gain: gain * carry(d) * share, delay: travel(d), occ: occ * 0.6, lp: haze(d), ..Play::default() });
        let open = (1.0 - 0.85 * self.indoors) * smooth(45.0, 120.0, d); if open < 0.05 || !self.around.due(who, self.clock) { return }
        let id = echo(far); let def = id.def();
        for (at, path, back) in self.around.answers(pos, self.l.pos).into_iter().flatten() {
            // the mixer only knows the way from the wall to the ear; the rest of the way is taken off here
            let near = attenuation(at.distance(self.l.pos), def.near, def.far).max(1e-3); let g = (attenuation(path.min(def.far - 1.0), def.near, def.far) / near).min(1.0) * carry(path) * back * open * share;
            self.play(id, Play { pos: Some(at), gain: g, delay: travel(path.min(650.0)), lp: haze(path) * 0.7, threat: -1.0, ..Play::default() });
        }
    }
}
/// Echo of each kind of gun: small, rifle, heavy.
fn echo(far: Sfx) -> Sfx { use Sfx::*; match far { FarLight | FarPistol | FarCompact | FarLobber => EchoSmall, FarShotgun | FarDouble | FarTac | FarSpas | FarCombat | FarLauncher | FarHeavySniper => EchoBoom, _ => EchoRifle } }
