//! Food, fuel stops, pools, cargo lines, fishing: one-shots from `GameEvent::Sandbox`, lasting things from `pal_sandbox::Sandbox::ambience`.
use super::*;
use pal_core::sandbox::{Ambience, AmbienceKind, Food, SandboxEvent};
const SPOTS: usize = 8;
const L_SPOT: u8 = 200;
#[derive(Default)]
pub(crate) struct Spots { at: [Option<(u32, AmbienceKind)>; SPOTS], bell: [f64; SPOTS], /// trolleys: smoothed speed, and whether this stop has been announced
    speed: [(f32, bool); SPOTS], seen: f64, live: bool }
/// What hangs on a player's own hands. `pal_sandbox` puts the actor's number into the lower half of these keys; distance alone does not tell, because the ear is the camera, metres behind the body.
fn holder(a: &Ambience) -> Option<ActorId> { (matches!(a.kind, AmbienceKind::Trolley | AmbienceKind::Reel | AmbienceKind::Winch) && matches!(a.key >> 16, 0x6000 | 0x7100 | 0x7200)).then_some(a.key & 0xffff) }
impl Audio {
    fn own(&self, a: &Ambience) -> bool { holder(a).map_or(a.pos.distance(self.l.pos) < 3.2, |h| h == self.me) }
    /// Leaks, alarms, fires and hoses near the player: call every frame with what `Sandbox::ambience` reports. Things left out fade away.
    pub fn sandbox(&mut self, all: &[Ambience]) {
        let c = self.clock; self.spots.seen = c; self.spots.live = true; let ear = self.l.pos; let mut pick: [Option<(f32, usize)>; SPOTS] = [None; SPOTS];
        // an alarm outranks everything else nearby
        for (i, a) in all.iter().enumerate() { if !a.pos.is_finite() || !a.k.is_finite() { continue } let mut x = (a.pos.distance(ear) - if a.kind == AmbienceKind::FuelAlarm { 200.0 } else { 0.0 }, i); if x.0 > 120.0 { continue } for p in &mut pick { match p { Some(o) if o.0 <= x.0 => {} Some(o) => std::mem::swap(o, &mut x), None => { *p = Some(x); break } } } }
        for k in 0..SPOTS { if let Some(s) = self.spots.at[k] { if !pick.iter().flatten().any(|p| (all[p.1].key, all[p.1].kind) == s) { self.spots.at[k] = None; self.end_spot(k) } } }
        for &(_, i) in pick.iter().flatten() {
            let a = all[i]; let id = (a.key, a.kind); let k = match self.spots.at.iter().position(|s| *s == Some(id)) { Some(k) => k, None => match self.spots.at.iter().position(|s| s.is_none()) { Some(k) => { self.spots.at[k] = Some(id); self.spots.bell[k] = c + if a.kind == AmbienceKind::FuelAlarm { 0.13 } else { 0.0 }; self.spots.speed[k] = (a.k.clamp(0.0, 1.0), false); k } None => continue } }; let q = a.k.clamp(0.0, 1.0);
            if a.kind == AmbienceKind::Trolley {
                // brakes squeal once per slowing down
                let s = &mut self.spots.speed[k]; let slow = s.0 - q; s.0 += (q - s.0) * 0.06; if slow < 0.02 { s.1 = false } let brake = slow > 0.09 && !s.1; if brake { s.1 = true; self.play(Sfx::LineBrake, Play { pos: Some(a.pos), gain: 0.6 + 0.5 * q, ..Play::default() }) }
            }
            // from three quarters of what the line bears it creaks, faster and faster: let go now
            if a.kind == AmbienceKind::Reel && q > 0.72 && c >= self.spots.bell[k] { let u = (q - 0.72) / 0.28; self.spots.bell[k] = c + (0.34 - 0.22 * u) as f64; let own = self.own(&a); self.play(Sfx::LineStrain, Play { pos: (!own).then_some(a.pos), gain: 0.55 + 0.45 * u, rate: 0.95 + 0.35 * u, ..Play::default() }) }
            let (id, gain, rate, thr) = match a.kind { // under one's own trolley the cable is an arm's length away and must not drown the world
                AmbienceKind::Trolley => { let own = self.own(&a); (Sfx::LoopTrolley, (0.25 + 0.75 * q.powf(0.7)) * if own { 0.24 } else { 1.0 }, 0.55 + 0.75 * q, if own { 0.0 } else { 0.6 }) } AmbienceKind::FuelLeak => (Sfx::LoopLeak, 0.35 + 0.65 * q, 0.85 + 0.2 * q, 0.0), AmbienceKind::FuelAlarm => (Sfx::LoopBoil, 0.4 + 0.6 * q, 0.85 + 0.6 * q, 1.0), AmbienceKind::Fire => (Sfx::VehicleFire, (0.6 + 0.25 * a.size.clamp(0.0, 4.0)) * q.sqrt(), 0.92, 0.0), AmbienceKind::Hose => (Sfx::LoopHose, 1.0, 1.0, 0.0), AmbienceKind::Pool => (Sfx::LoopPool, (0.45 + 0.12 * a.size.clamp(0.0, 4.0)) * (0.4 + 0.6 * q), 1.12 - 0.06 * a.size.clamp(0.0, 4.0), 0.0), AmbienceKind::Reel => (Sfx::LoopReel, 0.5 + 0.5 * q, 0.55 + 1.15 * q.powf(1.4), 0.0), AmbienceKind::Ripple => (Sfx::LoopRipple, 0.5 + 0.5 * q, 1.0, 0.0), 
                // one's own motor is a hand's breadth away and stays under steps and shots; somebody else's says that a player is flying in
                AmbienceKind::Winch => if self.own(&a) { (Sfx::LoopWinch, 0.20 + 0.10 * q, 0.62 + 0.50 * q, 0.0) } else { (Sfx::LoopWinch, 0.70 + 0.30 * q, 0.62 + 0.50 * q, 0.6) },
                // a barrel instead of an open fire: the size tells
                AmbienceKind::Campfire if a.size > 0.0 && a.size < 0.35 => (Sfx::LoopDrumFire, q.sqrt() * if self.in_storm { 0.5 } else { 1.0 }, if self.in_storm { 0.92 } else { 1.0 }, 0.0),
                // rain beats it down: duller, half as loud, a hiss instead of a crackle
                AmbienceKind::Campfire => (Sfx::LoopCampfire, q.sqrt() * if self.in_storm { 0.5 } else { 1.0 }, if self.in_storm { 0.88 } else { 1.0 }, 0.0),
                #[allow(unreachable_patterns)] _ => continue };
            self.send(Cmd::Loop(LoopSet { slot: L_SPOT + k as u8, id: id as u16, gain, rate, lp: 20_000.0, pos: Some(a.pos), occ: 0.38 * self.indoors, wide: false, threat: thr }));
            // the bell strikes faster and faster until it blows; the event has struck it once already, and two strokes at once would only be louder
            if a.kind == AmbienceKind::FuelAlarm && c >= self.spots.bell[k] { self.spots.bell[k] = c + (0.30 - 0.20 * q) as f64; self.play(Sfx::FuelBell, Play { pos: Some(a.pos), gain: 0.85, rate: 1.0 + 0.12 * q, threat: 1.6, ..Play::default() }) }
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
            RoofBreak { pos, secs, .. } => { if !pos.is_finite() { return } let n = if secs.is_finite() { secs.clamp(0.3, 6.0) } else { 1.5 }; let d = travel(pos.distance(self.l.pos)); let mut at = 0.0; while at < n - 0.25 { self.play(Sfx::RoofGroan, Play { pos: Some(pos), delay: d + (at * 48_000.0) as u32, gain: 0.75 + 0.25 * at / n, occ, threat: 0.8, ..Play::default() }); at += 1.1 } self.play(Sfx::RoofTear, Play { pos: Some(pos), delay: d + ((n - 0.45).max(0.05) * 48_000.0) as u32, occ, threat: 0.8, ..Play::default() }) }
            RoofDown { pos, .. } => { if !pos.is_finite() { return } let delay = travel(pos.distance(self.l.pos)); self.play(Sfx::RoofSlab, Play { pos: Some(pos), delay, occ: occ * 0.6, ..Play::default() }); self.play(Sfx::Debris, Play { pos: Some(pos), delay: delay + 20_000, occ, ..Play::default() }) }
            FuelAlarm { pos, .. } => self.play(Sfx::FuelBell, Play { pos: Some(pos), occ: occ * 0.5, threat: 1.6, ..Play::default() }),
            // the blow is GameEvent::Explosion of the same tick; this is the burning fuel and falling sheet metal
            FuelBlast { pos, drum, .. } => { let delay = travel(pos.distance(self.l.pos)); self.play(Sfx::Fireball, Play { pos: Some(pos), delay: delay + 2400, gain: if drum { 0.7 } else { 1.0 }, rate: if drum { 1.2 } else { 0.95 }, occ, ..Play::default() }); if !drum { self.play(Sfx::WreckFall, Play { pos: Some(pos), delay: delay + 17_000, occ, ..Play::default() }) } }
            FireOut { pos } => self.play(Sfx::FireOut, Play { pos: Some(pos), occ, ..Play::default() }),
            FireLit { actor, pos } => self.play(Sfx::FireLight, Play { pos: Some(pos), gain: if me(actor) { 1.2 } else { 1.0 }, occ, ..Play::default() }), FireDown { pos } => self.play(Sfx::FireOut, Play { pos: Some(pos), gain: 0.6, rate: 1.1, occ, ..Play::default() }),
            RefuelStart { pos, .. } => self.play(Sfx::Nozzle, Play { pos: Some(pos), occ, ..Play::default() }), RefuelStop { pos, .. } => self.play(Sfx::Nozzle, Play { pos: Some(pos), rate: 0.86, occ, ..Play::default() }),
            PoolEnter { actor, pos } => self.who(Sfx::PoolIn, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ), PoolLeave { actor, pos } => self.who(Sfx::PoolOut, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ),
            // charge coming back gives the bather away; for the bather it stays in the background
            PoolPulse { actor, pos, .. } => self.who(Sfx::PoolPulse, me(actor), pos, if me(actor) { 0.20 } else { 1.0 }, occ),
            PoolFull { actor, pos } => if me(actor) { self.ui(Sfx::ConsumeDoneSh, 0.8) } else { self.play(Sfx::PoolPulse, Play { pos: Some(pos), rate: semis(7.0), occ, ..Play::default() }) },
            CellBurst { pos, .. } => self.play(Sfx::CellBurst, Play { pos: Some(pos), occ, ..Play::default() }),
            LineAttach { actor, pos, .. } => self.who(Sfx::LineOn, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ),
            LineRelease { actor, pos, vel, .. } => { self.who(Sfx::LineOff, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ); if vel.y > 4.0 { self.who(Sfx::JumpOff, me(actor), pos, 0.9, occ) } }
            LineBlocked { actor, pos, .. } => self.who(Sfx::LineHit, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ),
            LineSnap { pos, .. } => { let delay = travel(pos.distance(self.l.pos)); self.play(Sfx::LineSnap, Play { pos: Some(pos), delay, occ: occ * 0.6, ..Play::default() }) }
            CastWind { actor, pos } => self.play(Sfx::RodWind, Play { pos: (!me(actor)).then_some(pos), occ, tag: CONSUME_TAG | actor, ..Play::default() }),
            Dig { actor, pos, left } => self.who(if left == 0 { Sfx::DigTin } else { Sfx::DigEarth }, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ),
            CacheOpen { actor, pos } => self.who(Sfx::CacheOpen, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ), ChartFound { actor, .. } => if me(actor) { self.ui(Sfx::ChartFound, 1.0) },
            CastOut { actor, pos, .. } => { self.send(Cmd::Stop { tag: CONSUME_TAG | actor, secs: 0.04 }); self.who(Sfx::RodCast, me(actor), pos, if me(actor) { 0.42 } else { 1.0 }, occ) } LureBack { actor, pos } => self.who(Sfx::LureBack, me(actor), pos, if me(actor) { 0.7 } else { 1.0 }, occ),
            // the float is 5 to 20 m out; its owner listens for it
            LureDown { actor, pos, water } => self.play(if water { Sfx::LurePlop } else { Sfx::LureTap }, Play { pos: Some(pos), gain: if me(actor) { 1.25 } else { 1.0 }, occ, ..Play::default() }),
            // tap on the cane, or bell: for the angler the rod is in the hands; others only hear them close by
            FishNibble { actor, pos } => self.who(Sfx::FishNibble, me(actor), pos, 1.0, occ), FishBite { actor, pos } => self.who(Sfx::FishBite, me(actor), pos, if me(actor) { 1.0 } else { 0.5 }, occ),
            FishHook { actor, pos } => self.who(Sfx::FishHook, me(actor), pos, if me(actor) { 0.85 } else { 1.0 }, occ), FishPull { actor, pos } => self.who(Sfx::FishPull, me(actor), pos, 1.0, occ),
            FishLost { actor, pos, snapped } => self.who(if snapped { Sfx::FishSnap } else { Sfx::FishAway }, me(actor), pos, 1.0, occ),
            FishLanded { actor, pos, .. } => { self.play(Sfx::FishLeap, Play { pos: Some(pos), occ, ..Play::default() }); self.play(Sfx::FishCatch, Play { pos: (!me(actor)).then_some(pos), delay: 24_000, occ, ..Play::default() }); if me(actor) { self.play(Sfx::FishShow, Play { delay: 31_000, ..Play::default() }) } }
            RodTaken { actor, pos } => self.who(Sfx::RodTaken, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ), FishEffect { actor, .. } => if me(actor) { self.ui(Sfx::FishBonus, 1.0) },
            HookShot { actor, pos, .. } => self.who(Sfx::HookShot, me(actor), pos, if me(actor) { 0.75 } else { 1.0 }, occ), HookBite { actor, pos, .. } => { if !pos.is_finite() { return } let delay = travel(pos.distance(self.l.pos)); self.play(Sfx::HookBite, Play { pos: Some(pos), delay, gain: if me(actor) { 1.3 } else { 1.0 }, occ, ..Play::default() }) }
            HookMiss { actor, pos } => self.who(Sfx::HookMiss, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ), HookOff { actor, pos, .. } => self.who(Sfx::HookOff, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ),
            // one event for every body on it, one thump for the pad
            Launched { actor, pos, pad, .. } => { if !pos.is_finite() || (self.clock - self.thrown.0 < 0.10 && self.thrown.1.distance(pos) < 4.0) { return } self.thrown = (self.clock, pos); self.who(if pad { Sfx::PadThrow } else { Sfx::Trampoline }, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ) }
            PadPlaced { actor, pos } => self.who(Sfx::PadSet, me(actor), pos, if me(actor) { 0.8 } else { 1.0 }, occ), PadBroken { pos } => self.play(Sfx::PadBreak, Play { pos: Some(pos), occ, ..Play::default() }),
            Blowhole { pos, jet, .. } => { if pos.is_finite() { let delay = travel(pos.distance(self.l.pos)); self.play(if jet { Sfx::HoleJet } else { Sfx::HoleGurgle }, Play { pos: Some(pos), delay, occ, ..Play::default() }) } }
            // only for the one who read it; nobody else learns that he knows
            SquallSeen { actor, .. } => if me(actor) { self.ui(Sfx::SquallRead, 1.0) },
            #[allow(unreachable_patterns)] _ => {}
        }
    }
}
