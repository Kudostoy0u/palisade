//! Food, fuel stops: one-shots from `GameEvent::Sandbox`, lasting things from `pal_sandbox::Sandbox::ambience`.
use super::*;
use pal_core::sandbox::{Ambience, AmbienceKind, Food, SandboxEvent};
const SPOTS: usize = 8;
const L_SPOT: u8 = 200;
#[derive(Default)]
pub(crate) struct Spots { at: [Option<(u32, AmbienceKind)>; SPOTS], bell: [f64; SPOTS], seen: f64, live: bool }
impl Audio {
    /// Leaks, alarms, fires and hoses near the player: call every frame with what `Sandbox::ambience` reports. Things left out fade away.
    pub fn sandbox(&mut self, all: &[Ambience]) {
        let c = self.clock; self.spots.seen = c; self.spots.live = true; let ear = self.l.pos; let mut pick: [Option<(f32, usize)>; SPOTS] = [None; SPOTS];
        // an alarm outranks everything else nearby
        for (i, a) in all.iter().enumerate() { if !a.pos.is_finite() || !a.k.is_finite() || a.kind == AmbienceKind::Trolley { continue } let mut x = (a.pos.distance(ear) - if a.kind == AmbienceKind::FuelAlarm { 200.0 } else { 0.0 }, i); if x.0 > 120.0 { continue } for p in &mut pick { match p { Some(o) if o.0 <= x.0 => {} Some(o) => std::mem::swap(o, &mut x), None => { *p = Some(x); break } } } }
        for k in 0..SPOTS { if let Some(s) = self.spots.at[k] { if !pick.iter().flatten().any(|p| (all[p.1].key, all[p.1].kind) == s) { self.spots.at[k] = None; self.end_spot(k) } } }
        for &(_, i) in pick.iter().flatten() {
            let a = all[i]; let id = (a.key, a.kind); let k = match self.spots.at.iter().position(|s| *s == Some(id)) { Some(k) => k, None => match self.spots.at.iter().position(|s| s.is_none()) { Some(k) => { self.spots.at[k] = Some(id); self.spots.bell[k] = c; k } None => continue } }; let q = a.k.clamp(0.0, 1.0);
            let (id, gain, rate, thr) = match a.kind { AmbienceKind::FuelLeak => (Sfx::LoopLeak, 0.35 + 0.65 * q, 0.85 + 0.2 * q, 0.0), AmbienceKind::FuelAlarm => (Sfx::LoopBoil, 0.4 + 0.6 * q, 0.85 + 0.6 * q, 1.0), AmbienceKind::Fire => (Sfx::VehicleFire, (0.6 + 0.25 * a.size.clamp(0.0, 4.0)) * q.sqrt(), 0.92, 0.0), AmbienceKind::Hose => (Sfx::LoopHose, 1.0, 1.0, 0.0), AmbienceKind::Pool => (Sfx::LoopPool, (0.45 + 0.12 * a.size.clamp(0.0, 4.0)) * (0.4 + 0.6 * q), 1.12 - 0.06 * a.size.clamp(0.0, 4.0), 0.0), _ => continue };
            self.send(Cmd::Loop(LoopSet { slot: L_SPOT + k as u8, id: id as u16, gain, rate, lp: 20_000.0, pos: Some(a.pos), occ: 0.38 * self.indoors, wide: false, threat: thr }));
            // the bell strikes faster and faster until it blows
            if a.kind == AmbienceKind::FuelAlarm && c >= self.spots.bell[k] { self.spots.bell[k] = c + (0.30 - 0.20 * q) as f64; self.play(Sfx::FuelBell, Play { pos: Some(a.pos), gain: 0.8 + 0.2 * q, rate: 1.0 + 0.12 * q, threat: 1.6, ..Play::default() }) }
        }
    }
    fn end_spot(&mut self, k: usize) { self.send(Cmd::Stop { tag: LOOP_TAG | (L_SPOT as u32 + k as u32), secs: 0.15 }) }
    pub(crate) fn spots_lost(&mut self) { if self.spots.live && self.clock - self.spots.seen > 0.25 { self.spots.live = false; for k in 0..SPOTS { if self.spots.at[k].take().is_some() { self.end_spot(k) } } } }
    pub(crate) fn sandbox_event(&mut self, e: SandboxEvent, local: ActorId, occ: f32) {
        use SandboxEvent::*; let me = |a| a == local;
        match e {
            EatStart { actor, food, pos } => { self.end_consume(actor); let id = match food { Food::Apple => Sfx::EatApple, Food::Saltberry => Sfx::EatBerries, Food::Tincap => Sfx::EatMushroom, Food::Cabbage => Sfx::EatCabbage }; self.play(id, Play { pos: (!me(actor)).then_some(pos), occ, tag: CONSUME_TAG | actor, ..Play::default() }) }
            EatStop { actor, .. } => self.send(Cmd::Stop { tag: CONSUME_TAG | actor, secs: 0.06 }),
            EatEnd { actor, shield, .. } => if me(actor) { self.play(if shield { Sfx::ConsumeDoneSh } else { Sfx::ConsumeDoneHp }, Play { gain: 0.6, rate: semis(5.0), ..Play::default() }) },
            FuelHit { pos, .. } => self.play(Sfx::FuelHoled, Play { pos: Some(pos), occ, ..Play::default() }),
            // the first stroke comes with the event: a chain leaves only 0.3 s
            FuelAlarm { pos, .. } => self.play(Sfx::FuelBell, Play { pos: Some(pos), occ: occ * 0.5, threat: 1.6, ..Play::default() }),
            // the blow is GameEvent::Explosion of the same tick; this is the burning fuel and falling sheet metal
            FuelBlast { pos, drum, .. } => { let delay = travel(pos.distance(self.l.pos)); self.play(Sfx::Fireball, Play { pos: Some(pos), delay: delay + 2400, gain: if drum { 0.7 } else { 1.0 }, rate: if drum { 1.2 } else { 0.95 }, occ, ..Play::default() }); if !drum { self.play(Sfx::WreckFall, Play { pos: Some(pos), delay: delay + 17_000, occ, ..Play::default() }) } }
            FireOut { pos } => self.play(Sfx::FireOut, Play { pos: Some(pos), occ, ..Play::default() }),
            RefuelStart { pos, .. } => self.play(Sfx::Nozzle, Play { pos: Some(pos), occ, ..Play::default() }), RefuelStop { pos, .. } => self.play(Sfx::Nozzle, Play { pos: Some(pos), rate: 0.86, occ, ..Play::default() }),
            PoolEnter { actor, pos } => self.who(Sfx::PoolIn, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ), PoolLeave { actor, pos } => self.who(Sfx::PoolOut, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ),
            // charge coming back gives the bather away; for the bather it stays in the background
            PoolPulse { actor, pos, .. } => self.who(Sfx::PoolPulse, me(actor), pos, if me(actor) { 0.45 } else { 1.0 }, occ),
            PoolFull { actor, pos } => if me(actor) { self.ui(Sfx::ConsumeDoneSh, 0.8) } else { self.play(Sfx::PoolPulse, Play { pos: Some(pos), rate: semis(7.0), occ, ..Play::default() }) },
            CellBurst { pos, .. } => self.play(Sfx::CellBurst, Play { pos: Some(pos), occ, ..Play::default() }),
            // cargo lines: not sent yet
            _ => {}
        }
    }
}
