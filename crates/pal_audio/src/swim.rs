//! Water around people, driven by the one stroke phase in `pal_core::water`: what is heard is what the arms do.
use super::*;
use pal_core::water::{SwimState, WaterEvent};

/// Somebody who may be in the water this frame. `pos` = feet.
#[derive(Clone, Copy, Debug)]
pub struct Swimmer { pub actor: ActorId, pub pos: Vec3, pub water: SwimState }
#[derive(Clone, Copy)]
struct Wet { actor: ActorId, phase: f32, afloat: bool, depth: f32, soaked: f64, next: f64, seen: f64 }
#[derive(Default)]
pub(crate) struct Pool { wet: Vec<Wet>, /// falls into water already answered
    splash: Vec<(ActorId, f64)>, /// the player's head goes under after a high dive
    dive: f32, under: f32, wash: f32, pub(crate) seen: f64 }
/// beyond this nobody hears a swimmer
const FAR: f32 = 70.0;
const DRIPS: f64 = 9.0;
fn passed(a: f32, b: f32, at: f32) -> bool { let (x, y) = ((at - a).rem_euclid(1.0), (b - a).rem_euclid(1.0)); y > 0.0 && y < 0.5 && x > 0.0 && x <= y }
fn sound(v: f32) -> f32 { if v.is_finite() { v } else { 0.0 } }

impl Audio {
    /// Everybody in or near water, every frame (people on dry land may be left out). Plays the end of each pull, treading, drips and the muffling of the
    /// camera at the surface. Hands going in, entering and leaving come as `GameEvent::Water`.
    pub fn swimmers(&mut self, all: &[Swimmer], local: ActorId) {
        let c = self.clock; let dt = ((c - self.pool.seen) as f32).clamp(0.0, 0.1); self.pool.seen = c; let ear = self.l.pos; let mut own: Option<SwimState> = None;
        for s in all {
            if !s.pos.is_finite() { continue } let mine = s.actor == local; let w = SwimState { phase: sound(s.water.phase).rem_euclid(1.0), effort: sound(s.water.effort).clamp(0.0, 1.0), depth: sound(s.water.depth).max(0.0), level: sound(s.water.level), ..s.water }; if mine { own = Some(w) }
            let known = self.pool.wet.iter().position(|x| x.actor == s.actor); if known.is_none() && (w.depth <= 0.0 || self.pool.wet.len() >= 64 || (!mine && s.pos.distance(ear) > FAR)) { continue }
            let i = known.unwrap_or_else(|| { self.pool.wet.push(Wet { actor: s.actor, phase: w.phase, afloat: w.afloat, depth: w.depth, soaked: -99.0, next: 0.0, seen: c }); self.pool.wet.len() - 1 }); let old = self.pool.wet[i]; let top = vec3(s.pos.x, w.level, s.pos.z);
            if w.afloat && old.afloat {
                // a hand comes out 0.45 after it went in; slow circles instead while staying in place
                for at in [0.45, 0.95] { if w.effort > 0.15 && passed(old.phase, w.phase, at) { let side = if at < 0.5 { -0.3 } else { 0.3 }; self.wet(Sfx::SwimHandOut, mine, top, 0.35 + 0.65 * w.effort, 0.94 + 0.12 * w.effort, side) } }
                for at in [0.2, 0.7] { if w.effort <= 0.15 && passed(old.phase, w.phase, at) { self.wet(Sfx::SwimTread, mine, top, 1.0, 1.0, if at < 0.5 { -0.25 } else { 0.25 }) } }
            }
            // wet clothes drip, less and less
            let soaked = if w.depth > 0.7 { c } else { old.soaked }; let mut next = old.next; let dry = c - soaked;
            if w.depth < 0.05 && dry < DRIPS && c >= next { next = c + self.rng.range(0.10, 0.34) as f64 * (1.0 + dry * 0.45); if dry > 0.25 { let g = 1.0 - (dry / DRIPS) as f32; let pan = self.rng.range(-0.4, 0.4); self.wet(Sfx::Drip, mine, s.pos, g, 1.0, pan) } }
            self.pool.wet[i] = Wet { actor: s.actor, phase: w.phase, afloat: w.afloat, depth: w.depth, soaked, next, seen: c };
        }
        self.pool.wet.retain(|x| c - x.seen < 0.5); self.pool.splash.retain(|x| c - x.1 < 0.2);
        // own body: water runs past it in time with the pull, strongest 0.30 after each hand
        let o = own.unwrap_or_default(); let pull = if o.afloat { let u = (o.phase * 2.0).fract(); let k = 0.5 + 0.5 * ((u - 0.6) * std::f32::consts::TAU).cos(); o.effort * (0.35 + 0.65 * k) } else { 0.0 }; self.pool.wash += (pull - self.pool.wash) * (dt * 9.0).min(1.0);
        // camera at the surface: waves lick over it, then it closes
        self.pool.dive = (self.pool.dive - dt * 1.15).max(0.0); let over = ear.y - o.level; let lap = 0.06 * (c as f32 % 1000.0 * 2.1).sin(); let cam = if o.depth > 0.0 && over > -6.0 { 1.0 - smooth(-0.05, 0.60, over + lap) } else { 0.0 };
        let want = cam.max(smooth(0.0, 0.5, self.pool.dive)); let was = self.pool.under; self.pool.under += (want - was) * (dt * if want > was { 16.0 } else { 7.0 }).min(1.0); if was > 0.6 && self.pool.under <= 0.6 { self.ui(Sfx::SwimSurface, 1.0) }
        self.water_loops();
    }
    fn water_loops(&mut self) {
        let (u, w) = (self.pool.under, self.pool.wash); self.send(Cmd::Water { k: u });
        self.send(Cmd::Loop(LoopSet { slot: L_WASH, id: Sfx::LoopWash as u16, gain: w, rate: 0.9 + 0.25 * w, lp: 1400.0 + 6000.0 * w, pos: None, occ: 0.0, wide: true, threat: 0.0 })); self.send(Cmd::Loop(LoopSet { slot: L_BELOW, id: Sfx::LoopBelow as u16, gain: u, rate: 1.0, lp: 20_000.0, pos: None, occ: 0.0, wide: true, threat: 0.0 }));
    }
    /// nobody reported any more (menu, end of match): dry out
    pub(crate) fn water_lost(&mut self) { if self.pool.seen > 0.0 && self.clock - self.pool.seen > 0.25 { self.pool = Pool::default(); self.water_loops() } }
    fn wet(&mut self, id: Sfx, mine: bool, pos: Vec3, gain: f32, rate: f32, pan: f32) { if mine { self.play(id, Play { gain: gain * 0.62, rate, pan, ..Play::default() }) } else { self.play(id, Play { pos: Some(pos), gain, rate, ..Play::default() }) } }
    /// Entering, leaving, and every hand that goes in. `occ` as in [`Audio::event_occluded`].
    pub fn water_event(&mut self, e: &WaterEvent, local: ActorId, occ: f32) {
        match *e {
            // both hands are needed now: whatever they were doing to a gun is over, and nothing else says so
            WaterEvent::Enter { actor, pos, speed } => { self.end_consume(actor); self.send(Cmd::Stop { tag: GUN_TAG | actor, secs: 0.04 }); for r in self.reloads.iter_mut().filter(|r| r.actor == actor) { r.live = false } self.fell_in(actor, actor == local, pos, speed, true, occ) }
            WaterEvent::Exit { actor, pos, jumped } => { let m = actor == local; self.play(Sfx::SwimExit, Play { pos: (!m).then_some(pos), gain: if m { 0.75 } else { 1.0 } * if jumped { 1.0 } else { 0.85 }, rate: if jumped { 1.1 } else { 0.97 }, occ, ..Play::default() }) }
            WaterEvent::Stroke { actor, pos, left, effort } => { let m = actor == local; let k = sound(effort).clamp(0.0, 1.0); let fast = k > 0.72; let pan = if left { -0.38 } else { 0.38 };
                self.play(if fast { Sfx::SwimCrawl } else { Sfx::SwimStroke }, Play { pos: (!m).then_some(pos), gain: (0.55 + 0.45 * k) * if m { 0.62 } else { 1.0 }, rate: 0.95 + 0.10 * k, pan, occ, ..Play::default() }) }
        }
    }
    /// One fall, one splash: the landing and the water event both arrive here in the same tick, in either order.
    pub(crate) fn fell_in(&mut self, actor: ActorId, mine: bool, pos: Vec3, speed: f32, floats: bool, occ: f32) {
        let sp = sound(speed).max(0.0); let c = self.clock; if mine && floats && sp > 6.0 { self.pool.dive = self.pool.dive.max(0.55 + 0.75 * smooth(6.0, 26.0, sp)) }
        if self.pool.splash.iter().any(|x| x.0 == actor && c - x.1 < 0.05) { return } if self.pool.splash.len() < 64 { self.pool.splash.push((actor, c)) } let k = smooth(1.5, 24.0, sp); let own = if mine { 0.8 } else { 1.0 };
        if sp > 2.5 { self.play(Sfx::SwimPlunge, Play { pos: (!mine).then_some(pos), gain: own * (0.38 + 0.72 * k), rate: 1.22 - 0.30 * k, occ, ..Play::default() }) } else { self.play(Sfx::SwimEnter, Play { pos: (!mine).then_some(pos), gain: own, occ, ..Play::default() }) }
    }
    /// Which step a foot makes in water, or None while afloat (the strokes speak then).
    pub(crate) fn wade_step(&self, actor: ActorId) -> Option<Sfx> { match self.pool.wet.iter().find(|x| x.actor == actor) { Some(x) if x.afloat => None, Some(x) if x.depth > 0.70 => Some(Sfx::WadeWaist), Some(x) if x.depth > 0.24 => Some(Sfx::WadeKnee), Some(_) => Some(Sfx::WadeAnkle), None => Some(Sfx::StepWater) } }
}
