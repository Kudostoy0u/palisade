//! Knocked down, helped up. The big cues are asked for by the screen on the exact frame ([`UiSound::Down`] and its kin); what others hear in the world comes from the events.
use super::*;
/// Slots of the loops of those who are being helped.
const L_HELP: u8 = 240; const HELPS: usize = 3;
/// How long helping takes (docs/ONLINE.md 11); a helper who stops loses it, so the time since the start is the share done.
const HELP_SECS: f64 = 6.0;
/// Longest time down without any news (60 s of last strength, plus being helped): after it an entry is forgotten.
const FORGET: f64 = 90.0;

#[derive(Clone, Copy)] struct Help { actor: ActorId, by: ActorId, start: f64, on: bool, env: f32, done: f32 }
/// Who is down, where he was last heard, and who is being helped.
#[derive(Default)] pub(crate) struct Downs { who: Vec<(ActorId, Vec3, f64)>, helps: [Option<Help>; HELPS] }

#[allow(dead_code)] // until the events of the rule (Down, ReviveStarted, ReviveStopped, Revived) are in pal_core
impl Audio {
    pub(crate) fn down_ui(&mut self, s: UiSound) {
        match s {
            UiSound::Down => { self.send(Cmd::Dip { depth: 0.8, secs: 1.4 }); self.ui(Sfx::DownCue, 1.0) }
            UiSound::DownLands => self.ui(Sfx::DownLand, 1.0),
            // the fewer stand, the higher and harder the next one breaks; the last three have a heart under them
            UiSound::StakeFalls(left) => { let u = 1.0 - (left.min(9) as f32) / 9.0; self.play(Sfx::StakeFall, Play { rate: 0.94 + 0.26 * u, gain: 0.75 + 0.35 * u, ..Play::default() }); if left < 3 { self.play(Sfx::StakeLow, Play { gain: 1.0 - 0.15 * left as f32, delay: 4800, ..Play::default() }) } }
            UiSound::RingCloses => self.ui(Sfx::RingClose, 1.0), UiSound::RingBreaks => self.ui(Sfx::RingBreak, 1.0),
            UiSound::BackUp => { self.send(Cmd::Dip { depth: 0.35, secs: 0.9 }); self.ui(Sfx::BackUp, 1.0) }
            UiSound::MateDown => self.ui(Sfx::MateDown, 1.0), _ => {}
        }
    }
    /// `actor` goes down: his hands are empty, his body meets the ground, and whoever did it gets one note. His own cue comes from the screen.
    pub(crate) fn goes_down(&mut self, actor: ActorId, by: Option<ActorId>, pos: Vec3, local: ActorId, occ: f32) {
        self.send(Cmd::Stop { tag: CONSUME_TAG | actor, secs: 0.05 }); self.send(Cmd::Stop { tag: GUN_TAG | actor, secs: 0.03 }); self.drop_gun(actor); self.helped(actor);
        self.downs.who.retain(|w| w.0 != actor); if self.downs.who.len() < 100 { self.downs.who.push((actor, pos, self.clock)) }
        if actor == local { return } self.play(Sfx::DownDrop, Play { pos: Some(pos), occ, ..Play::default() }); if by == Some(local) { self.ui(Sfx::DownHit, 1.0) }
    }
    /// `by` starts to help `actor`: a loop at the one who is down, or at the ear if the player is one of the two.
    pub(crate) fn helps(&mut self, actor: ActorId, by: ActorId) {
        let new = Some(Help { actor, by, start: self.clock, on: true, env: 0.0, done: 0.0 }); let h = &self.downs.helps; let me = self.me;
        // one slot for each who is down; with all taken the player's own help still gets one
        let k = h.iter().position(|h| h.is_some_and(|h| h.actor == actor)).or_else(|| h.iter().position(|h| h.is_none())).or_else(|| if actor == me || by == me { h.iter().position(|h| h.is_some_and(|h| h.actor != me && h.by != me)) } else { None }); if let Some(k) = k { self.downs.helps[k] = new }
    }
    /// nobody helps `actor` any more
    pub(crate) fn helped(&mut self, actor: ActorId) { for h in self.downs.helps.iter_mut().flatten() { if h.actor == actor { h.on = false } } }
    /// `actor` stands again. The two it concerns hear the screen's cue instead.
    pub(crate) fn stands_up(&mut self, actor: ActorId, by: ActorId, pos: Vec3, local: ActorId, occ: f32) { self.helped(actor); self.downs.who.retain(|w| w.0 != actor); if actor != local && by != local { self.play(Sfx::UpAgain, Play { pos: Some(pos), occ, ..Play::default() }) } }
    pub(crate) fn out_of_it(&mut self, actor: ActorId) { self.helped(actor); self.downs.who.retain(|w| w.0 != actor) }
    /// A step of somebody who is down is a pull along the ground. True = it has been played.
    pub(crate) fn crawls(&mut self, actor: ActorId, pos: Vec3, mine: bool, occ: f32) -> bool {
        let c = self.clock; let Some(w) = self.downs.who.iter_mut().find(|w| w.0 == actor) else { return false }; w.1 = pos; w.2 = c; self.who(Sfx::Crawl, mine, pos, if mine { 0.45 } else { 1.0 }, occ); true
    }
    pub(crate) fn run_downs(&mut self, dt: f32) {
        let (c, me) = (self.clock, self.me); if !self.downs.who.is_empty() { self.downs.who.retain(|w| c - w.2 < FORGET) }
        for k in 0..HELPS { let Some(mut h) = self.downs.helps[k] else { continue }; let slot = L_HELP + k as u8;
            // two seconds over the time and still no news: the event was lost
            if c - h.start > HELP_SECS + 2.0 { h.on = false } h.env = (h.env + if h.on { dt / 0.25 } else { -dt / 0.12 }).clamp(0.0, 1.0); if h.on { h.done = ((c - h.start) / HELP_SECS).clamp(0.0, 1.0) as f32 }
            if h.env <= 0.0 && !h.on { self.downs.helps[k] = None; self.send(Cmd::Stop { tag: LOOP_TAG | slot as u32, secs: 0.05 }); continue } self.downs.helps[k] = Some(h);
            let mine = h.actor == me || h.by == me; let pos = if mine { None } else { match self.downs.who.iter().find(|w| w.0 == h.actor) { Some(w) => Some(w.1), None => continue } };
            // seven half-tones from the first moment to the last
            self.send(Cmd::Loop(LoopSet { slot, id: Sfx::LoopHelp as u16, gain: h.env * (0.55 + 0.45 * h.done) * if mine { 0.7 } else { 1.0 }, rate: semis(7.0 * h.done), lp: 20_000.0, pos, occ: 0.0, wide: false, threat: 0.0 })) }
    }
}
