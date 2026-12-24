//! Sounds of a body that no event tells about; the game calls [`Audio::body`].
use super::*;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum BodySound { /// once, when it changes
    Crouch { down: bool }, /// once, when it changes; for the player being watched
    Aim { on: bool }, /// every frame while it lasts, m/s
    Slide { speed: f32 }, /// every frame while legs brush through leaves, m/s
    Foliage { speed: f32 }, /// every frame while somebody moves through standing wheat or maize, m/s: running it gives him away at 20 m, crouched at 6 m
    Crop { speed: f32 } }
#[derive(Clone, Copy, PartialEq)] enum Rub { Ground, Leaves, Crop }
#[derive(Clone, Copy)] pub(crate) struct Skid { actor: ActorId, rub: Rub, mine: bool, pos: Vec3, speed: f32, seen: f64 }
pub(crate) const SKIDS: usize = 8; const L_SKID: u8 = 220;
impl Audio {
    /// One sound of the body of `actor`. `Crouch` and `Aim` once per change; `Slide` and `Foliage` every frame while they last: 0.15 s without a call ends them.
    pub fn body(&mut self, actor: ActorId, what: BodySound, pos: Vec3, local: ActorId) {
        if !pos.is_finite() { return } let mine = actor == local; let (rub, speed) = match what {
            BodySound::Crouch { down } => return self.who(if down { Sfx::CrouchDown } else { Sfx::CrouchUp }, mine, pos, if mine { 0.7 } else { 1.0 }, 0.0),
            BodySound::Aim { on } => return self.who(if on { Sfx::AimOn } else { Sfx::AimOff }, mine, pos, 1.0, 0.0),
            BodySound::Slide { speed } => (Rub::Ground, speed), BodySound::Foliage { speed } => (Rub::Leaves, speed), BodySound::Crop { speed } => (Rub::Crop, speed) };
        if !speed.is_finite() || speed.abs() < 0.3 { return } let ear = self.l.pos; if !mine && pos.distance(ear) > 45.0 { return }
        let new = Skid { actor, rub, mine, pos, speed: speed.abs(), seen: self.clock }; if let Some(s) = self.skids.iter_mut().flatten().find(|s| s.actor == actor && s.rub == rub) { *s = new; return }
        // all taken: the furthest gives way, if it is further than the new one
        let far = |s: &Skid| if s.mine { 0.0 } else { s.pos.distance(ear) }; let k = match self.skids.iter().position(|s| s.is_none()) { Some(k) => k, None => { let Some((k, d)) = self.skids.iter().enumerate().map(|(k, s)| (k, s.as_ref().map_or(0.0, far))).max_by(|a, b| a.1.total_cmp(&b.1)) else { return }; if d <= far(&new) { return } k } }; self.skids[k] = Some(new);
    }
    pub(crate) fn skid_on(&mut self) {
        for k in 0..SKIDS { let Some(s) = self.skids[k] else { continue }; if self.clock - s.seen > 0.15 { self.skids[k] = None; self.send(Cmd::Stop { tag: LOOP_TAG | (L_SKID as u32 + k as u32), secs: 0.12 }); continue }
            // (what, speed it was made for, how fast it grows with speed): a crop is quiet for whoever takes his time
            let (id, full, grow, own) = match s.rub { Rub::Ground => (Sfx::LoopSkid, 8.0, 0.8, 0.5), Rub::Leaves => (Sfx::LoopBrush, 5.0, 0.8, 0.5), Rub::Crop => (Sfx::LoopCrop, 5.6, 1.5, 0.4) }; let u = (s.speed / full).clamp(0.0, 1.8);
            self.send(Cmd::Loop(LoopSet { slot: L_SKID + k as u8, id: id as u16, gain: u.powf(grow).min(1.35) * if s.mine { own } else { 1.0 }, rate: 0.72 + 0.28 * u, lp: 20_000.0, pos: (!s.mine).then_some(s.pos), occ: 0.0, wide: false, threat: if s.mine { 0.0 } else { 0.5 } })) }
    }
}
