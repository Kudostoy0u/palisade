//! The log itself: watches one match, prices it, and adds it up.
use crate::{commissions::*, rules::*, unlocks::*};
use pal_core::{math, *};
use glam::*;
use std::{collections::VecDeque, sync::Arc};

/// Results kept.
pub const HISTORY: usize = 20;
const PLACES_MAX: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Fate { Won, /// by another salvager, see `by` and `with`
    Beaten, Squall, Fall, /// left while still standing
    #[default] Left, /// the game stopped mid-match; the marks earned until the last save were kept
    Interrupted }
impl Fate {
    const KEYS: [(Fate, &'static str); 6] = [(Fate::Won, "won"), (Fate::Beaten, "beaten"), (Fate::Squall, "squall"), (Fate::Fall, "fall"), (Fate::Left, "left"), (Fate::Interrupted, "interrupted")];
    pub(crate) fn key(self) -> &'static str { Self::KEYS.iter().find(|k| k.0 == self).map_or("left", |k| k.1) }
    pub(crate) fn from_key(s: &str) -> Fate { Self::KEYS.iter().find(|k| k.1 == s).map_or(Fate::Left, |k| k.0) }
}
/// One finished match, newest first in [`Profile::results`].
#[derive(Clone, PartialEq, Debug, Default)]
pub struct MatchResult { /// Unix seconds, as given to `begin`
    pub when: u64, /// 0 = unknown (interrupted)
    pub place: u32, pub players: u32, pub secs: u32, pub elims: u32, pub damage: u32, pub places: u32, pub lockers: u32, pub pieces: u32, pub shots: u32, pub hits: u32, pub marks: u32, pub outfit: u8, pub ending: Fate,
    /// in Duo, Trio and Squad `place` is the team's
    pub team: TeamSize, /// a match without building
    pub no_build: bool, /// where the player first touched ground, "" for open country
    pub landed: String, pub by: String, pub with: String }
/// Given when a match starts.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchInfo { /// the human's actor id; events of everybody else are ignored
    pub local: ActorId, /// actors in the match, the player included
    pub players: u32, pub outfit: u8, /// Unix seconds, for the history page only
    pub when: u64, /// no Courier flight in this match, so counting starts at once
    pub ground_start: bool }
/// The local player, once per frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalTick { /// seconds of match time since the last call; 0 while paused
    pub dt: f32, /// feet
    pub pos: Vec3, pub mode: MoveMode, /// circles completely closed so far: `sim.storm.phase`
    pub circle: u32 }
/// Given when a match ends for the player.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchEnd<'a> { /// final place, the team's in a team mode; the number still standing (players or teams) if the player leaves early
    pub place: u32, /// trigger pulls and trigger pulls that hit
    pub shots: u32, pub hits: u32, /// display names of who and what ended it, "" if nobody
    pub by: &'a str, pub with: &'a str }

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Bests { /// 0 = none yet
    pub place: u32, pub elims: u32, pub damage: u32, pub places: u32, /// metres, longest elimination
    pub reach: u32, /// marks in one match
    pub marks: u32, /// wins in a row now, and the longest run
    pub streak: u32, pub best_streak: u32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RankView { /// 1..=RANKS
    pub rank: u32, pub title: &'static str, /// marks into this rank, and what the whole rank takes
    pub into: u32, pub need: u32, /// service bars past the top rank
    pub bars: u32, /// what the next rank brings
    pub next: Option<&'static Unlock> }
impl RankView { pub fn fraction(&self) -> f32 { math::saturate(self.into as f32 / self.need.max(1) as f32) } }
#[derive(Clone, PartialEq, Debug)]
pub struct OpenCommission { pub title: Arc<str>, pub note: &'static str, pub progress: u32, pub target: u32, pub marks: u32, pub done: bool, /// must be finished within one match
    pub single: bool }
/// Everything the end-of-match page shows. The `marks` of `lines` add up to `earned`.
#[derive(Clone, Debug)]
pub struct Ledger { pub lines: Vec<Line>, pub earned: u32, /// for the shop, paid with the marks
    pub chits: u32, pub result: MatchResult, pub before: RankView, pub after: RankView, pub unlocked: Vec<&'static Unlock>,
    /// the three commissions as they stood when the match ended; finished ones have `done`
    pub commissions: Vec<OpenCommission>, /// what replaced the finished ones, and any that stood untouched for three matches
    pub fresh: Vec<OpenCommission>, pub new_places: Vec<Arc<str>>, /// personal bests, worded: "Best finish yet: 7th"
    pub records: Vec<String>, /// quests this match counted for, the finished ones first
    pub moved: Vec<pal_core::QuestMove> }

#[derive(Clone, Debug)]
struct Place { name: Arc<str>, pos: Vec2, radius: f32 }
#[derive(Clone, Debug)]
pub(crate) struct Live { pub info: MatchInfo, pub team: TeamSize, pub no_build: bool, pub n: Tally, pub charted: Vec<Arc<str>>, pub landed: Option<Arc<str>>, pub reach: u32, /// left the Courier: from here on the match counts
    pub counted: bool, pub secs: f32, pub metres: f32, pub damage: f32,
    started: bool, down: bool, over: bool, grounded: bool, dwell: (usize, f32), last: Option<Vec3>, head_armed: bool, bitten: bool, ending: Option<Fate>, told: [bool; SLOTS], /// the same tally for each region, see quests.rs
    pub regional: crate::quests::Regional, pub guns: [u32; ITEM_KINDS] }
impl Live {
    pub(crate) fn new(info: MatchInfo) -> Live {
        Live { info, team: TeamSize::Solo, no_build: false, n: [0; METRICS], charted: Vec::with_capacity(PLACES_MAX), landed: None, reach: 0, counted: info.ground_start, secs: 0.0, metres: 0.0, damage: 0.0, started: info.ground_start, down: false, over: false,
            grounded: false, dwell: (usize::MAX, 0.0), last: None, head_armed: false, bitten: false, ending: None, told: [false; SLOTS], regional: Default::default(), guns: [0; ITEM_KINDS] }
    }
    pub(crate) fn get(&self, m: Metric) -> u32 { self.n[m as usize] }
    /// What this match adds to a commission.
    fn gained(&self, s: &Slot) -> u32 { if s.def.metric == Metric::NamedPlace { s.place.as_ref().is_some_and(|p| self.charted.contains(p)) as u32 } else { self.get(s.def.metric) } }
    /// Whole minutes played: three seconds on the island are not a minute.
    fn minutes(&self) -> u32 { (self.secs / 60.0).max(0.0).round() as u32 }
}

/// The player's whole Survey Log. See the crate docs for the call order.
#[derive(Clone, Debug)]
pub struct Profile {
    pub(crate) beta_cosmetics: bool,
    pub(crate) seed: u64, pub(crate) marks: u64, /// highest rank reached: a retuned curve never takes a rank away
    pub(crate) rank_floor: u32, pub(crate) matches: u32, pub(crate) wins: u32, pub(crate) totals: [u64; METRICS], pub(crate) secs: u64, pub(crate) shots: u64, pub(crate) hits: u64, pub(crate) bests: Bests,
    pub(crate) charted: Vec<Arc<str>>, pub(crate) results: VecDeque<MatchResult>, pub(crate) slots: Vec<Slot>, pub(crate) draws: u32, pub(crate) recent: Vec<String>, pub(crate) swap_left: bool,
    pub(crate) earned: Vec<&'static Unlock>, pub(crate) unseen: Vec<&'static Unlock>, pub(crate) loadout: Loadout, /// lines of a newer version, kept and written back
    pub(crate) extras: Vec<String>, pub(crate) live: Option<Live>, places: Arc<[Place]>, names: Vec<Arc<str>>, pub(crate) notices: Notices, dirty: bool, /// chits and what was bought with them, see chits.rs
    pub(crate) purse: crate::chits::Purse, /// quest rewards, see claims.rs
    pub(crate) claims: crate::claims::Claims, /// quests of the day, the week and the regions, see quests.rs
    pub(crate) quests: crate::quests::QuestLog, /// eliminations with each item, by its number
    pub(crate) guns: [u32; ITEM_KINDS],
}
impl Profile {
    /// An empty log. `seed` decides the commissions; any number will do (the clock is fine).
    pub fn new(seed: u64) -> Profile { let mut p = Profile::blank(seed); p.refill(); p }
    pub(crate) fn blank(seed: u64) -> Profile {
        Profile { beta_cosmetics: false, seed, marks: 0, rank_floor: 1, matches: 0, wins: 0, totals: [0; METRICS], secs: 0, shots: 0, hits: 0, bests: Bests::default(), charted: vec![], results: VecDeque::with_capacity(HISTORY + 1), slots: vec![], draws: 0, recent: vec![],
            swap_left: true, earned: vec![], unseen: vec![], loadout: Loadout::default(), extras: vec![], live: None, places: Arc::new([]), names: vec![], notices: Notices::default(), dirty: false, purse: Default::default(), claims: Default::default(), quests: Default::default(), guns: [0; ITEM_KINDS] }
    }
    /// Tell the log which places exist: once after loading the world. A commission for a place that is gone gets replaced.
    pub fn set_places(&mut self, pois: &[Poi]) {
        self.places = pois.iter().filter(|p| p.named).take(PLACES_MAX).map(|p| Place { name: p.name.as_str().into(), pos: p.pos, radius: p.radius }).collect();
        self.names = self.places.iter().map(|p| p.name.clone()).collect();
        for i in 0..self.slots.len() { if !self.possible(i) { let s = self.draw(); self.slots[i] = s; self.dirty = true } }
        self.refill();
    }
    /// Can commission `i` still be done on this island?
    fn possible(&self, i: usize) -> bool {
        let s = &self.slots[i]; if self.names.is_empty() { return true }
        match s.def.metric { Metric::NamedPlace => s.place.as_ref().is_some_and(|p| self.names.contains(p)), Metric::NewPlaces => self.names.iter().any(|n| !self.charted.contains(n)), _ => true }
    }
    fn average(&self, m: Metric) -> f32 { self.total(m) as f32 / self.matches.max(1) as f32 }
    pub(crate) fn refill(&mut self) { while self.slots.len() < SLOTS { let s = self.draw(); self.slots.push(s) } }
    fn draw(&mut self) -> Slot {
        let unseen: Vec<Arc<str>> = self.names.iter().filter(|n| !self.charted.contains(n)).cloned().collect();
        let s = draw(&Facts { seed: self.seed, draw: self.draws, matches: self.matches, average: &|m| self.average(m), places: &self.names, unseen: &unseen, open: &self.slots, recent: &self.recent });
        self.draws = self.draws.wrapping_add(1); self.recent.push(s.def.id.into()); if self.recent.len() > 8 { self.recent.remove(0); } s
    }

    // ------------------------------------------------ during a match
    /// Start watching a match. Do not call it for demos, benchmarks, autoplay or practice: without `begin` every other call does nothing.
    pub fn begin(&mut self, info: MatchInfo) { self.begin_mode(info, MatchMode::default()) }
    /// The same for a match in any mode. In a team mode the match ends with the team, not with the player: call `finish` then.
    pub fn begin_mode(&mut self, info: MatchInfo, mode: MatchMode) { self.end_returns(); self.live = Some(Live { team: mode.team, no_build: !mode.build, ..Live::new(info) }); self.notices.reset(); }
    /// Forget the match under way (cheats were used, for example). Nothing is earned.
    pub fn abandon(&mut self) { if self.live.take().is_some_and(|l| l.counted) { self.dirty = true } self.notices.reset(); }
    /// True between `begin` and `finish`.
    pub fn watching(&self) -> bool { self.live.is_some() }
    /// Every GameEvent of the match, in order. Cheap; never allocates.
    pub fn event(&mut self, e: &GameEvent) {
        use {GameEvent as E, Metric as M};
        let Some(l) = &mut self.live else { return }; let me = l.info.local;
        // every member of the winning team gets this event, in the order of their ids: a mate's may come first, and the player may be out by then
        if let (E::MatchWon { actor }, true) = (e, l.started) { l.over = true; if *actor == me { l.ending = Some(Fate::Won) } return }
        if l.over { return }
        if let E::TransportStart = e { l.started = true; return }
        if !l.started { return }
        match *e {
            E::Eliminated { actor, by, .. } if actor == me => { if !l.down { l.down = true; l.ending = Some(if l.bitten { Fate::Squall } else if by.is_some_and(|b| b != me) { Fate::Beaten } else { Fate::Fall }) } return }
            // a rocket may still land after its owner is out
            E::Eliminated { by: Some(b), item, pos, .. } if b == me => {
                if let Some(n) = item.and_then(|item| l.guns.get_mut(item as usize)) { *n = n.saturating_add(1) }
                let d = l.last.map_or(0.0, |p| p.distance(pos)); l.reach = l.reach.max(d as u32); if d < CLOSE_M { self.add(M::CloseElims, 1) } else if d > FAR_M { self.add(M::FarElims, 1) }
                self.add(M::Elims, 1); self.notices.push(Line::new(LineKind::Elimination, 1, ELIM));
            }
            E::Damage { target, by, amount, head, .. } => {
                if target == me { if by.is_some_and(|b| b != me) { l.bitten = false } return }
                if by != Some(me) || !amount.is_finite() { return }
                l.damage += amount.max(0.0); let whole = (l.damage as u32).saturating_sub(l.get(M::Damage)); let head = head && std::mem::take(&mut l.head_armed); self.add(M::Damage, whole); if head { self.add(M::HeadHits, 1) }
            }
            _ if l.down => return,
            E::Opened { actor, what, .. } if actor == me => { self.opened(match what { Container::Locker | Container::Bonded => Found::Locker, Container::AmmoCase => Found::AmmoCase, Container::SupplyCrate => Found::SupplyCrate }); return }
            E::TransportJump { actor, .. } if actor == me && !l.counted => { l.counted = true; self.notices.push(Line::new(LineKind::Crossing, 1, CROSSING)); self.dirty = true }
            E::StormDamage { actor } if actor == me => l.bitten = true,
            E::Shot { actor, .. } if actor == me => l.head_armed = true,
            E::HarvestHit { actor, res, amount, crit, .. } if actor == me => {
                let before = salvage(&l.n); self.add([M::Timber, M::Brick, M::Metal][res as usize], amount as u32); if crit { self.add(M::WeakPoints, 1) }
                self.milestone(LineKind::Salvage, &SALVAGE, before, before + amount as u32);
            }
            E::PiecePlaced { actor, kind, res, .. } if actor == me => {
                let n = l.get(M::Pieces); self.add(M::Pieces, 1); match kind { PieceKind::Ramp => self.add(M::Ramps, 1), PieceKind::Wall => self.add(M::Walls, 1), _ => {} }
                match res { Resource::Brick => self.add(M::BrickPieces, 1), Resource::Metal => self.add(M::MetalPieces, 1), Resource::Wood => {} }
                self.milestone(LineKind::Building, &BUILDING, n, n + 1);
            }
            E::EditConfirm { actor, .. } if actor == me => self.add(M::Edits, 1),
            E::ConsumeEnd { actor, item, .. } if actor == me => match item { ItemKind::Bandage | ItemKind::Medkit => self.add(M::Heals, 1), ItemKind::ShieldSmall | ItemKind::ShieldBig => self.add(M::Cells, 1), _ => return },
            _ => return,
        }
        self.check();
    }
    /// The local player opened something. `event` calls this for `GameEvent::Opened`; call it by hand only where that event does not exist.
    pub fn opened(&mut self, what: Found) {
        let Some(l) = &self.live else { return }; if !l.started || l.down || l.over { return }
        match what {
            Found::Locker => { let n = l.get(Metric::Lockers); self.add(Metric::Lockers, 1); if n < LOCKERS_PAID { self.notices.push(Line::new(LineKind::Locker, 1, LOCKER)) } }
            Found::AmmoCase => self.add(Metric::AmmoCases, 1),
            Found::SupplyCrate => { self.add(Metric::Crates, 1); self.notices.push(Line::new(LineKind::Crate, 1, CRATE)) }
        }
        self.check();
    }
    /// Once per rendered frame after the frame's events. Charts places, counts circles, distance and time, and ages the on-screen lines. Never allocates.
    pub fn tick(&mut self, t: &LocalTick) {
        let dt = if t.dt.is_finite() { t.dt.max(0.0) } else { 0.0 }; self.notices.update(dt);
        let region = self.story_at(vec2(t.pos.x, t.pos.z));
        let Some(l) = &mut self.live else { return }; if !l.started || l.down || l.over || dt == 0.0 || !t.pos.is_finite() { return }
        l.regional.stay(region.filter(|_| l.counted && t.mode != MoveMode::Transport), dt);
        l.secs += dt; l.bitten = false; let circles = t.circle.min(8);
        let on_foot = t.mode == MoveMode::Ground && l.counted; let from = l.last.replace(t.pos); let q = vec2(t.pos.x, t.pos.z);
        if let (true, Some(p)) = (on_foot && l.grounded, from) { let d = vec2(p.x, p.z).distance(q); if d < 12.0 * dt + 0.5 { l.metres += d } }
        let (metres, touched) = ((l.metres as u32).saturating_sub(l.get(Metric::Metres)), on_foot && !l.grounded); l.grounded |= on_foot;
        if metres > 0 { self.add(Metric::Metres, metres) }
        let here = if on_foot { self.places.iter().position(|p| p.pos.distance_squared(q) < p.radius * p.radius) } else { None };
        if touched { if let (Some(i), Some(l)) = (here, &mut self.live) { l.landed = Some(self.places[i].name.clone()); self.add(Metric::Landings, 1) } }
        self.survey(here, dt);
        let Some(l) = &self.live else { return };
        if l.counted { for c in l.get(Metric::Circles)..circles { self.add(Metric::Circles, 1); self.notices.push(Line::new(LineKind::CircleClosed, c + 1, CIRCLE)); self.dirty = true } }
        self.check();
    }
    fn survey(&mut self, here: Option<usize>, dt: f32) {
        let Some(l) = &mut self.live else { return }; let Some(i) = here else { l.dwell = (usize::MAX, 0.0); return };
        if l.dwell.0 != i { l.dwell = (i, 0.0) } let before = l.dwell.1; l.dwell.1 += dt;
        if before >= CHART_SECS || l.dwell.1 < CHART_SECS { return }
        let name = &self.places[i].name; if l.charted.contains(name) || l.charted.len() >= PLACES_MAX { return }
        l.charted.push(name.clone()); let new = !self.charted.contains(name);
        self.notices.push(Line::named(if new { LineKind::NewPlace } else { LineKind::Place }, name.clone(), PLACE + if new { NEW_PLACE } else { 0 }));
        self.add(Metric::Places, 1); if new { self.add(Metric::NewPlaces, 1) } self.dirty = true;
    }
    fn add(&mut self, m: Metric, n: u32) { if let Some(l) = &mut self.live { let v = &mut l.n[m as usize]; *v = v.saturating_add(n); l.regional.add(m, n) } }
    fn milestone(&mut self, kind: LineKind, steps: &[(u32, u32)], before: u32, after: u32) { for s in steps { if before < s.0 && after >= s.0 { self.notices.push(Line::new(kind, s.0, s.1)) } } }
    /// Announce commissions the moment they are done.
    fn check(&mut self) {
        let Some(l) = &mut self.live else { return }; if !l.counted { return }
        for (i, s) in self.slots.iter().enumerate().take(SLOTS) {
            if !l.told[i] && s.progress.saturating_add(l.gained(s)) >= s.def.target { l.told[i] = true; self.notices.push(Line::named(LineKind::Commission, s.title.clone(), s.def.marks)) }
        }
        self.announce_quests();
    }
    /// Named places on the island; 0 before `set_places`.
    pub fn places_known(&self) -> u32 { self.names.len() as u32 }
    /// The line to show in the match right now.
    pub fn notice(&self) -> Option<&Notice> { self.notices.shown.as_ref() }
    /// Marks earned so far in this match (without placement), for a pause page. Allocates: not for every frame.
    pub fn earned_so_far(&self) -> u32 { self.live.as_ref().filter(|l| l.counted).map_or(0, |l| self.price(l, None).iter().map(|x| x.marks).sum()) }

    // ------------------------------------------------ after a match
    /// Close the match and get the ledger. Call it once the result is known: win, elimination, or leaving. None if the player never left the Courier
    /// (or `begin` was not called): then the match is not counted at all.
    pub fn finish(&mut self, end: &MatchEnd) -> Option<Ledger> {
        let mut l = self.live.take()?; self.notices.reset(); if !l.counted { return None }
        let ending = l.ending.unwrap_or_default(); let won = ending == Fate::Won; let place = if won { 1 } else { end.place };
        let standing = Standing::new(place, l.info.players, l.team); let Standing { paid, players, .. } = standing;
        l.n[Metric::Minutes as usize] = l.minutes();
        if place > 0 { l.n[Metric::Halves as usize] = (paid * 2 <= players) as u32; l.n[Metric::Tens as usize] = (paid <= 10 && players > 10) as u32; }
        let lines = self.price(&l, Some(standing)); let earned: u32 = lines.iter().map(|x| x.marks).sum(); let before = self.rank(); let who = |s: &str| if won { String::new() } else { s.to_string() };
        let result = MatchResult { when: l.info.when, place, players, secs: l.secs as u32, elims: l.get(Metric::Elims), damage: l.get(Metric::Damage), places: l.get(Metric::Places), lockers: l.get(Metric::Lockers), pieces: l.get(Metric::Pieces),
            shots: end.shots, hits: end.hits.min(end.shots), marks: earned, outfit: l.info.outfit, ending, team: l.team, no_build: l.no_build, landed: l.landed.as_deref().unwrap_or("").into(), by: who(end.by), with: who(end.with) };
        Some(self.bank(l, result, lines, before))
    }
    /// Pay out a match that the game never finished (found in the file at the next start).
    pub(crate) fn bank_interrupted(&mut self) -> Option<Ledger> { self.live.as_mut()?.ending = Some(Fate::Interrupted); self.finish(&MatchEnd::default()) }
    fn bank(&mut self, l: Live, result: MatchResult, lines: Vec<Line>, before: RankView) -> Ledger {
        let (mut commissions, mut fresh) = (vec![], vec![]); let had = self.chits();
        for s in self.slots.iter_mut().take(SLOTS) {
            let shown = Slot { progress: s.progress.saturating_add(l.gained(s)).min(s.def.target), ..s.clone() }; s.progress = if s.def.single && shown.progress < s.def.target { 0 } else { shown.progress }; commissions.push(view(&shown));
        }
        self.matches += 1; self.wins += (result.ending == Fate::Won) as u32; self.secs += result.secs as u64; self.shots += result.shots as u64; self.hits += result.hits as u64; self.marks += result.marks as u64;
        for (t, n) in self.totals.iter_mut().zip(l.n) { *t += n as u64 }
        for (t, n) in self.guns.iter_mut().zip(l.guns) { *t = t.saturating_add(n) }
        let moved = self.count_quests(&l);
        let new_places: Vec<Arc<str>> = l.charted.iter().filter(|c| !self.charted.contains(c)).cloned().collect(); self.charted.extend(new_places.iter().cloned());
        let records = self.records(&l, &result); let unlocked = self.promote(); self.unseen.extend(unlocked.iter());
        self.results.push_front(result.clone()); self.results.truncate(HISTORY); self.swap_left = true;
        // new commissions see the updated averages and chart; a finished one keeps its row until its replacement is drawn, so it is not drawn again at once
        for i in 0..self.slots.len().min(SLOTS) { self.slots[i].age += 1; let o = &self.slots[i]; if o.progress >= o.def.target || o.progress == 0 && o.age >= STALE || !self.possible(i) { let s = self.draw(); fresh.push(view(&s)); self.slots[i] = s } }
        self.dirty = true;
        Ledger { chits: self.chits().saturating_sub(had), earned: result.marks, lines, before, after: self.rank(), unlocked, commissions, fresh, new_places, records, moved, result }
    }
    /// Raise the stored rank to what the marks say and hand out everything up to it.
    pub(crate) fn promote(&mut self) -> Vec<&'static Unlock> {
        self.rank_floor = rank_of(self.marks).max(self.rank_floor).min(RANKS);
        let new: Vec<_> = (2..=self.rank_floor).filter_map(unlock_at).filter(|u| !self.earned.contains(u)).collect(); self.earned.extend(new.iter()); new
    }
    fn records(&mut self, l: &Live, r: &MatchResult) -> Vec<String> {
        let b = &mut self.bests; let mut out = vec![]; let first = self.matches == 1;
        // a place among teams says something else than one among players: only a match alone sets this record
        if r.team == TeamSize::Solo && r.place > 0 && (b.place == 0 || r.place < b.place) { b.place = r.place; if !first && r.place > 1 { out.push(format!("Best finish yet: {}", Ordinal(r.place))) } }
        if r.elims > b.elims { b.elims = r.elims; if !first && r.elims > 1 { out.push(format!("Most eliminations in a match: {}", r.elims)) } }
        if r.places > b.places { b.places = r.places; if !first && r.places > 1 { out.push(format!("Most places visited in a match: {}", r.places)) } }
        if l.reach > b.reach { b.reach = l.reach; if !first && l.reach > 60 { out.push(format!("Longest elimination: {} m", l.reach)) } }
        b.damage = b.damage.max(r.damage); b.marks = b.marks.max(r.marks);
        b.streak = if r.ending == Fate::Won { b.streak + 1 } else { 0 }; if b.streak > b.best_streak { b.best_streak = b.streak; if b.streak > 1 { out.push(format!("{} wins in a row", b.streak)) } }
        out
    }
    /// The only place where a match turns into marks.
    fn price(&self, l: &Live, end: Option<Standing>) -> Vec<Line> {
        use {LineKind as K, Metric as M}; let mut v = Vec::with_capacity(16); let g = |m| l.get(m);
        { let mut put = |k, n: u32, marks: u32| if n > 0 && marks > 0 { v.push(Line::new(k, n, marks)) };
        // the place and the eliminations first: a rank-up stops the count for a moment, and these two are what the player is waiting for
        if let Some(s) = end { put(if l.team == TeamSize::Solo { K::Placement } else { K::TeamPlacement }, s.place + 1, placement(s.paid, s.players)) }
        put(K::Elimination, g(M::Elims), g(M::Elims).saturating_mul(ELIM));
        if self.matches == 0 { put(K::FirstEntry, 1, FIRST_ENTRY) }
        if !l.info.ground_start { put(K::Crossing, 1, CROSSING) }
        put(K::Place, g(M::Places), g(M::Places) * PLACE); put(K::NewPlace, g(M::NewPlaces), g(M::NewPlaces) * NEW_PLACE);
        put(K::Locker, g(M::Lockers), g(M::Lockers).min(LOCKERS_PAID) * LOCKER); put(K::Crate, g(M::Crates), g(M::Crates).saturating_mul(CRATE)); put(K::Circle, g(M::Circles), g(M::Circles) * CIRCLE);
        put(K::Building, g(M::Pieces), steps_paid(&BUILDING, g(M::Pieces))); put(K::Salvage, salvage(&l.n), steps_paid(&SALVAGE, salvage(&l.n)));
        put(K::FieldTime, l.minutes(), l.minutes() * MINUTE); }
        for x in &mut v { match x.kind {
            // place 0 means unknown, which `put` would have skipped
            K::Placement | K::TeamPlacement => { x.n -= 1; x.of = end.map_or(0, |s| s.of) }
            K::Place if x.n == 1 => x.name = l.charted.first().cloned(), K::NewPlace if x.n == 1 => x.name = l.charted.iter().find(|c| !self.charted.contains(c)).cloned(), _ => {} } }
        for s in self.slots.iter().take(SLOTS) { if s.progress.saturating_add(l.gained(s)) >= s.def.target { v.push(Line::named(K::Commission, s.title.clone(), s.def.marks)) } }
        v
    }

    // ------------------------------------------------ pages
    pub fn rank(&self) -> RankView {
        let rank = self.rank_floor.clamp(1, RANKS); let over = self.marks.saturating_sub(rank_start(rank));
        if rank == RANKS { return RankView { rank, title: rank_title(rank), into: (over % BAR as u64) as u32, need: BAR, bars: (over / BAR as u64) as u32, next: None } }
        let need = rank_cost(rank); RankView { rank, title: rank_title(rank), into: over.min(need as u64) as u32, need, bars: 0, next: unlock_at(rank + 1) }
    }
    /// Lifetime marks.
    pub fn marks(&self) -> u64 { self.marks }
    /// The three open commissions. During a match the numbers include what has been done so far.
    pub fn commissions(&self) -> [OpenCommission; SLOTS] {
        std::array::from_fn(|i| match self.slots.get(i) { Some(s) => { let g = self.live.as_ref().map_or(0, |l| l.gained(s)); view(&Slot { progress: s.progress.saturating_add(g).min(s.def.target), ..s.clone() }) } None => view(&Slot::new(&POOL[0], 0, None)) })
    }
    /// Swap one commission for another: once per finished match, and not during one. False if it is not possible now.
    pub fn set_aside(&mut self, i: usize) -> bool {
        if !self.can_set_aside() || i >= self.slots.len() { return false }
        let s = self.draw(); self.slots[i] = s; self.swap_left = false; self.dirty = true; true
    }
    pub fn can_set_aside(&self) -> bool { self.swap_left && self.live.is_none() }
    pub fn total(&self, m: Metric) -> u64 { self.totals[m as usize] }
    pub fn matches(&self) -> u32 { self.matches }
    pub fn wins(&self) -> u32 { self.wins }
    pub fn bests(&self) -> &Bests { &self.bests }
    /// Newest first, at most [`HISTORY`].
    pub fn results(&self) -> impl ExactSizeIterator<Item = &MatchResult> { self.results.iter() }
    /// Names of every place ever charted, in the order they were charted.
    pub fn charted(&self) -> &[Arc<str>] { &self.charted }
    /// Lifetime numbers, worded and formatted for a page.
    pub fn stat_rows(&self) -> Vec<(&'static str, String)> {
        use Metric::*; let t = |m| group(self.total(m)); let b = &self.bests; let per = |a: u64, n: u64| if n > 0 { a as f32 / n as f32 } else { 0.0 }; let m = self.matches as u64;
        vec![("Matches", group(m)), ("Last one standing", group(self.wins as u64)), ("Best finish", if b.place > 0 { Ordinal(b.place).to_string() } else { "-".into() }), ("Among the last ten", t(Tens)), ("Players eliminated", t(Elims)),
            ("Eliminations per match", format!("{:.1}", per(self.total(Elims), m))), ("Accuracy", format!("{:.0}%", per(self.hits, self.shots) * 100.0)), ("Damage dealt", t(Damage)), ("Longest elimination", format!("{} m", b.reach)),
            ("Places visited", if self.names.is_empty() { group(self.charted.len() as u64) } else { format!("{} of {}", self.names.iter().filter(|n| self.charted.contains(n)).count(), self.names.len()) }),
            ("Salvage lockers", t(Lockers)), ("Supply crates", t(Crates)), ("Circles survived", t(Circles)), ("Pieces built", t(Pieces)), ("Edits made", t(Edits)), ("Materials gathered", group(self.total(Timber) + self.total(Brick) + self.total(Metal))),
            ("Distance on foot", format!("{:.1} km", self.total(Metres) as f32 / 1000.0)), ("Time played", format!("{} h {:02} min", self.secs / 3600, self.secs / 60 % 60))]
    }

    // ------------------------------------------------ unlocks
    pub fn has(&self, id: &str) -> bool { self.earned.iter().any(|u| u.id == id) || self.has_bought(id) || self.claims.has_ware(id) }
    pub(crate) fn touch(&mut self) { self.dirty = true }
    /// Unlocks not looked at yet, for a badge. Clear them with `mark_seen` when the page has been opened.
    pub fn unseen(&self) -> &[&'static Unlock] { &self.unseen }
    pub fn mark_seen(&mut self) { if !self.unseen.is_empty() { self.unseen.clear(); self.dirty = true } }
    pub fn loadout(&self) -> &Loadout { &self.loadout }
    /// Wear an unlock. False if it is unknown or not earned.
    pub fn equip(&mut self, id: &str) -> bool {
        let Some(u) = crate::stock::finish(id).filter(|u| self.owns(u.id)) else { return false };
        if let Some(s) = self.loadout.slot(u.kind, u.outfit.unwrap_or(0)) { *s = Some(u); self.dirty = true; true } else { false }
    }
    /// Back to standard issue. `outfit` matters only for `UnlockKind::Outfit`.
    pub fn unequip(&mut self, kind: UnlockKind, outfit: u8) { if let Some(s) = self.loadout.slot(kind, outfit) { *s = None; self.dirty = true } }
    /// True once after something worth saving happened. Check it every frame; it fires about ten times in a full match.
    pub fn take_dirty(&mut self) -> bool { std::mem::take(&mut self.dirty) && !self.is_staged() }
}
/// What the player opened.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Found { Locker, AmmoCase, SupplyCrate }
fn salvage(n: &Tally) -> u32 { n[Metric::Timber as usize].saturating_add(n[Metric::Brick as usize]).saturating_add(n[Metric::Metal as usize]) }
fn view(s: &Slot) -> OpenCommission { OpenCommission { title: s.title.clone(), note: s.def.note, progress: s.progress, target: s.def.target, marks: s.def.marks, done: s.progress >= s.def.target, single: s.def.single } }
/// 12345 -> "12,345"
fn group(n: u64) -> String { let d = n.to_string(); let mut o = String::new(); for (i, c) in d.chars().enumerate() { if i > 0 && (d.len() - i) % 3 == 0 { o.push(',') } o.push(c) } o }
