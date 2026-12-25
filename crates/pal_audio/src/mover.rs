//! Machines that drive or turn by themselves: Old Patience in the wheat, the drum in the east.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum MoverVoice { Harvester, Drum, /// two wagons on one rope
    Wagon }
impl From<MoverKind> for MoverVoice { fn from(k: MoverKind) -> Self { #[allow(unreachable_patterns)] match k { MoverKind::Harvester => MoverVoice::Harvester, MoverKind::Drum => MoverVoice::Drum, MoverKind::Wagon => MoverVoice::Wagon, _ => MoverVoice::Drum } } }
/// `share` of its full speed 0..1; `held`: it waits for somebody, the engine idles
#[derive(Clone, Copy, PartialEq, Debug)] pub struct MoverSound { pub object: u32, pub kind: MoverVoice, pub pos: Vec3, pub vel: Vec3, pub share: f32, pub held: bool }
#[derive(Clone, Copy)] pub(crate) struct Mover { m: MoverSound, seen: f64, env: f32, rev: f32 }
pub(crate) const MOVERS: usize = 3; const L_MOVER: u8 = 232;
impl Audio {
    /// Running sounds. Call every frame with everything that moves or waits; what is not named any more runs down by itself.
    pub fn movers(&mut self, all: &[MoverSound]) {
        let (c, ear) = (self.clock, self.l.pos); for m in all { if !m.pos.is_finite() || !m.share.is_finite() || m.pos.distance(ear) > 170.0 { continue }
            if let Some(x) = self.movers.iter_mut().flatten().find(|x| x.m.object == m.object) { x.m = *m; x.seen = c } else if let Some(k) = self.movers.iter().position(|x| x.is_none()) { self.movers[k] = Some(Mover { m: *m, seen: c, env: 0.0, rev: 0.0 }) } }
    }
    pub(crate) fn run_movers(&mut self, dt: f32) {
        for k in 0..MOVERS { let Some(mut x) = self.movers[k] else { continue }; let on = self.clock - x.seen < 0.15; let slot = L_MOVER + 2 * k as u8;
            x.env = (x.env + if on { dt / 0.8 } else { -dt / 1.5 }).clamp(0.0, 1.0); let want = if on && !x.m.held { x.m.share.clamp(0.0, 1.0) } else { 0.0 }; x.rev += (want - x.rev).clamp(-dt / 1.6, dt / 1.1);
            if x.env <= 0.0 && !on { self.movers[k] = None; for s in [slot, slot + 1] { self.send(Cmd::Stop { tag: LOOP_TAG | s as u32, secs: 0.2 }) } continue } self.movers[k] = Some(x);
            let mut put = |slot: u8, id: Sfx, gain: f32, rate: f32| self.send(Cmd::Loop(LoopSet { slot, id: id as u16, gain: gain * x.env, rate, lp: 20_000.0, pos: Some(x.m.pos + Vec3::Y * 1.5), occ: 0.38 * self.indoors, wide: false, threat: 0.0 })); let u = x.rev;
            match x.m.kind { MoverVoice::Harvester => { put(slot, Sfx::LoopDiesel, 0.62 + 0.38 * u, 0.70 + 0.30 * u); put(slot + 1, Sfx::LoopReelWheat, u, 0.45 + 0.55 * u) } MoverVoice::Drum => put(slot, Sfx::LoopDrum, u, 0.6 + 0.4 * u), MoverVoice::Wagon => { put(slot, Sfx::LoopWagon, u, 0.55 + 0.45 * u); put(slot + 1, Sfx::LoopRope, 0.25 * (u > 0.0) as u8 as f32 + 0.75 * u, 0.6 + 0.4 * u) } } }
    }
    /// It begins to move, or goes on after waiting
    pub fn mover_start(&mut self, object: u32, kind: MoverVoice, pos: Vec3) { self.hoots.retain(|h| h.0 != object); self.at(if kind == MoverVoice::Wagon { Sfx::WagonStart } else { Sfx::MoverEngage }, pos, 1.0) }
    /// Somebody is in the way: the horn or the hand bell, softer from the third time on. The drum has none.
    pub fn mover_hold(&mut self, object: u32, kind: MoverVoice, pos: Vec3) {
        if kind == MoverVoice::Drum { return } let n = match self.hoots.iter_mut().find(|h| h.0 == object) { Some(h) => { h.1 = h.1.saturating_add(1); h.1 } None => { if self.hoots.len() >= 16 { self.hoots.remove(0); } self.hoots.push((object, 1)); 1 } }; self.at(if kind == MoverVoice::Wagon { Sfx::WagonBell } else { Sfx::MoverHorn }, pos, if n >= 3 { 0.63 } else { 1.0 })
    }
    pub fn mover_rest(&mut self, object: u32, kind: MoverVoice, pos: Vec3) { self.hoots.retain(|h| h.0 != object); self.at(if kind == MoverVoice::Wagon { Sfx::WagonStop } else { Sfx::MoverSettle }, pos, 1.0) }
    /// A bell of the city tower is struck. `count` 1 to 4: how many of the four have rung within the minute, each a step higher; 0: the single one in the water tank.
    pub fn bell(&mut self, pos: Vec3, count: u8) {
        if !pos.is_finite() { return }
        let (id, rate) = if count == 0 { (Sfx::TankBell, 1.0) } else { (Sfx::TowerBell, semis([0.0, 2.0, 4.0, 7.0][(count as usize - 1).min(3)])) };
        self.play(id, Play { pos: Some(pos), rate, delay: travel(pos.distance(self.l.pos)), ..Play::default() })
    }
}
