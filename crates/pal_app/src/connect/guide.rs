//! Hints for a newcomer's first matches: one at a time, only for what the player has not done yet, gone once it is done.
//!
//! `Facts` is all this file wants to know about the match, read once a frame. `CASES` lists the situations, the most urgent first.
//! Until the first gun of a match one sentence stays instead, with a mark on the nearest closed locker (`Search`).
//! What was learnt is remembered in `guide.txt` beside the settings. After `MATCHES` matches the hints stop for good; switching them
//! off and on again in the settings starts from the beginning. Scripts and pictures see none unless they ask (`guide on`).
//! Owner: Settings. The rules come from Head of play (docs/PLAY.md); the drawing is `pal_ui/src/lesson.rs`.
use crate::play::{Match, ME};
use pal_core::options::{LessonPart, LootMark};
use pal_core::*;
use pal_input::{Act, Device, Input};
use std::path::{Path, PathBuf};

/// Matches in which hints appear.
const MATCHES: u32 = 3;
/// Seconds a hint stays when nobody does what it says.
const SHOWN: f32 = 8.0;
/// A hint stays at least this long, so that it can be read, unless the thing was done.
const LEAST: f32 = 2.0;
/// How often one hint may appear, all matches together.
const TIMES: u8 = 3;
/// Rest before the same hint comes again, and between two different ones.
const AGAIN: f32 = 40.0;
const PAUSE: f32 = 4.0;
/// Seconds after the last shot, hit or near miss in which a fight still counts as going on.
const CALM: f32 = 6.0;
/// A closed locker this near gets the mark, metres; beyond it only the way is shown.
const REACH: f32 = 80.0;
/// The mark moves to another locker only when that is nearer by this much, metres.
const STICK: f32 = 8.0;
/// A shot that lands this close to the player was meant for them, metres.
const NEAR_MISS: f32 = 3.5;
/// What one piece costs.
const PIECE: u32 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lesson { Squall, Wall, Heal, Gun, Choose, Locker, Pickaxe, Ramp, Sprint, Slide }
use Lesson::*;
impl Lesson {
    pub const ALL: [Lesson; 10] = [Squall, Wall, Heal, Gun, Choose, Locker, Pickaxe, Ramp, Sprint, Slide];
    fn name(self) -> String { format!("{self:?}").to_lowercase() }
    fn parse(s: &str) -> Option<Lesson> { Self::ALL.into_iter().find(|l| l.name().eq_ignore_ascii_case(s)) }
}

/// A cure in the pockets that would help now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cure { pub slot: u8, pub item: ItemKind }

/// The player's situation in this frame.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Facts {
    /// Alive, on their own feet, looking through their own eyes.
    pub on_foot: bool,
    /// The Courier has not left yet: nothing can happen to anybody.
    pub waiting: bool,
    /// Seconds on the ground since the first landing.
    pub ground: f32,
    pub no_build: bool, pub building: bool, pub material: u32,
    pub in_squall: bool,
    /// Outside the next circle while the Squall is about to move or moving.
    pub must_move: bool,
    /// Seconds since the player was shot at; seconds since anything of a fight, their own shots included.
    pub danger: f32, pub fight: f32,
    pub guns: u8, pub items: u8, pub gun_in_hand: bool, pub pickaxe_in_hand: bool,
    /// The magazine in hand is empty: the hint "Reload" has the place.
    pub empty: bool,
    pub cure: Option<Cure>, pub cure_in_hand: bool,
    pub running: bool, pub sprinting: bool, pub aiming: bool,
}
impl Facts {
    fn calm(&self) -> bool { self.fight > CALM }
    fn landed(&self) -> bool { !self.waiting && self.ground > 0.0 }
    fn can_build(&self) -> bool { !self.no_build && self.material >= PIECE }
}

/// One situation in which a lesson helps.
struct Case { lesson: Lesson, when: fn(&Facts) -> bool, /// it has to last this long, seconds
    after: f32, /// may replace another hint
    urgent: bool }
const fn case(lesson: Lesson, after: f32, urgent: bool, when: fn(&Facts) -> bool) -> Case { Case { lesson, when, after, urgent } }
/// The order is the rank. The wall stands here twice: under fire it is urgent, at the waiting place it follows the pickaxe.
const CASES: [Case; 10] = [
    case(Squall, 0.2, true, |f| f.landed() && (f.in_squall || f.must_move && f.calm())),
    case(Wall, 0.2, true, |f| f.landed() && f.danger < 3.0 && f.can_build()),
    case(Heal, 1.5, false, |f| f.landed() && f.calm() && f.cure.is_some()),
    case(Gun, 5.0, false, |f| f.landed() && f.calm() && f.gun_in_hand && !f.aiming),
    case(Choose, 3.0, false, |f| f.landed() && f.calm() && f.items >= 2),
    case(Pickaxe, 1.5, false, |f| f.calm() && !f.no_build && f.material < 3 * PIECE && (f.waiting || f.landed() && f.guns > 0)),
    case(Wall, 2.0, false, |f| f.calm() && f.can_build() && (f.waiting || f.landed() && f.guns > 0)),
    case(Ramp, 2.0, false, |f| f.calm() && f.can_build() && (f.waiting || f.landed() && f.guns > 0)),
    case(Sprint, 4.0, false, |f| f.landed() && f.calm() && f.running && !f.sprinting),
    case(Slide, 3.0, false, |f| f.landed() && f.calm() && f.sprinting),
];

/// What was learnt, across matches.
#[derive(Clone, PartialEq, Debug, Default)]
struct Learnt { matches: u32, done: [bool; 10], shown: [u8; 10] }
impl Learnt {
    fn read(text: &str) -> Learnt {
        let mut l = Learnt::default();
        for line in text.lines() {
            let mut w = line.split_whitespace();
            match (w.next(), w.next().unwrap_or(""), w.next()) {
                (Some("matches"), n, _) => l.matches = n.parse().unwrap_or(0),
                (Some("done"), what, _) => if let Some(x) = Lesson::parse(what) { l.done[x as usize] = true },
                (Some("shown"), what, n) => if let Some(x) = Lesson::parse(what) { l.shown[x as usize] = n.and_then(|n| n.parse().ok()).unwrap_or(0) },
                _ => {}
            }
        }
        l
    }
    fn write(&self) -> String {
        let mut s = format!("matches {}\n", self.matches);
        for l in Lesson::ALL {
            if self.done[l as usize] { s += &format!("done {}\n", l.name()) }
            if self.shown[l as usize] > 0 { s += &format!("shown {} {}\n", l.name(), self.shown[l as usize]) }
        }
        s
    }
}

/// The hint on show.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Now { case: usize, age: f32 }

/// The way to the first gun of this match.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Search { on: bool, armed: bool, /// the locker with the mark, by its place in the list
    target: Option<usize>, mark: Option<LootMark> }

pub struct Guide {
    file: PathBuf, learnt: Learnt, saved: Learnt,
    /// Only a person's own matches teach and count.
    live: bool, was_on: bool,
    now: Option<Now>, rest: f32, held: [f32; CASES.len()], again: [f32; 10],
    ground: f32, danger: f32, fight: f32, outside: bool, last_slot: u8, facts: Facts, search: Search,
    /// Weaker opponents at first; counts on its own, also without hints.
    pub first: crate::connect::first_matches::FirstMatches,
}
impl Guide {
    pub fn new(support: &Path, live: bool) -> Guide {
        let file = support.join("guide.txt");
        let learnt = if live { std::fs::read_to_string(&file).map(|t| Learnt::read(&t)).unwrap_or_default() } else { Learnt::default() };
        Guide { file, saved: learnt.clone(), learnt, live, was_on: true, now: None, rest: 0.0, held: [0.0; CASES.len()], again: [0.0; 10], ground: 0.0, danger: 99.0, fight: 99.0, outside: false, last_slot: 0, facts: Facts::default(), search: Search::default(), first: Default::default() }
    }
    /// For scripts: hints although nobody plays, from the beginning, nothing written.
    pub fn rehearse(&mut self, on: bool) { *self = Guide { live: on, file: PathBuf::new(), ..Guide::new(Path::new(""), false) } }
    fn active(&self) -> bool { self.live && self.learnt.matches < MATCHES }
    fn is_done(&self, l: Lesson) -> bool { self.learnt.done[l as usize] }
    fn learn(&mut self, l: Lesson) { self.learnt.done[l as usize] = true }

    /// Everything that happens in the match, before `update`.
    pub fn event(&mut self, e: &GameEvent, me: Vec3) {
        if !self.active() { return }
        match e {
            GameEvent::Damage { target: ME, by: Some(_), .. } => { self.danger = 0.0; self.fight = 0.0 }
            GameEvent::Tracer { actor, to, .. } if *actor != ME && to.distance(me) < NEAR_MISS => { self.danger = 0.0; self.fight = 0.0 }
            GameEvent::Shot { actor: ME, .. } => { self.fight = 0.0; self.learn(Gun) }
            GameEvent::HarvestHit { actor: ME, .. } => self.learn(Pickaxe),
            GameEvent::PiecePlaced { actor: ME, kind: PieceKind::Wall, .. } => self.learn(Wall),
            GameEvent::PiecePlaced { actor: ME, kind: PieceKind::Ramp, .. } => self.learn(Ramp),
            GameEvent::ConsumeEnd { actor: ME, .. } => self.learn(Heal),
            _ => {}
        }
    }
    /// Once a frame while the match runs.
    pub fn update(&mut self, m: &Match, on: bool, dt: f32) {
        if !self.first.touched() { let f = read(m); if f.on_foot && !f.waiting { self.first.touch() } }
        if on && !self.was_on { self.learnt = Learnt::default() }
        self.was_on = on;
        if !on || !self.active() { self.now = None; self.search = Search::default(); return }
        self.danger += dt; self.fight += dt;
        let mut f = read(m);
        if f.on_foot && !f.waiting { self.ground += dt }
        (f.ground, f.danger, f.fight) = (self.ground, self.danger, self.fight);
        let slot = m.me().selected;
        // the first gun comes into the hand by itself: only a change between two full pockets was the player's choice
        if slot != self.last_slot && slot > 0 && self.last_slot > 0 && f.items >= 2 { self.learn(Choose) }
        self.last_slot = slot;
        if m.me().mv.slide > 0.0 { self.learn(Slide) }
        self.step(f, dt);
        self.search.mark = None;
        if self.search.on {
            let storm = &m.sim.storm; let circle = (storm.active && storm.radius > 0.0).then_some(if f.must_move { (storm.next_center, storm.next_radius) } else { (storm.center, storm.radius) });
            self.search.target = nearest(m.sim.chests.iter().map(|c| (c.pos, !c.opened && !c.ammo)), m.me().mv.pos, circle, self.search.target);
            self.search.mark = self.search.target.and_then(|i| m.sim.chests.get(i)).map(|c| { let metres = c.pos.distance(m.me().mv.pos); LootMark { pos: c.pos, metres, near: metres <= REACH } });
        }
    }
    /// The rules alone, without a match.
    fn step(&mut self, f: Facts, dt: f32) {
        self.facts = f;
        if f.guns > 0 { self.search.armed = true }
        self.search.on = f.on_foot && f.landed() && !self.search.armed;
        if f.sprinting { self.learn(Sprint) }
        let out = f.in_squall || f.must_move;
        if self.outside && !out && f.on_foot { self.learn(Squall) }
        self.outside = out;
        self.rest -= dt;
        for t in &mut self.again { *t -= dt }
        for (t, c) in self.held.iter_mut().zip(&CASES) { *t = if f.on_foot && !f.empty && (c.when)(&f) { *t + dt } else { 0.0 } }
        if let Some(now) = &mut self.now {
            now.age += dt;
            let (c, age) = (&CASES[now.case], now.age);
            if self.is_done(c.lesson) || !f.on_foot || f.empty || age > SHOWN || age > LEAST && !(c.when)(&f) { self.close() }
        }
        // without a gun nothing else matters, except danger
        let next = (0..CASES.len()).find(|i| self.ready(*i) && (CASES[*i].urgent || !self.search.on));
        match (next, self.now) {
            (Some(i), None) if self.rest <= 0.0 || CASES[i].urgent => self.open(i),
            (Some(i), Some(now)) if CASES[i].urgent && i < now.case && CASES[i].lesson != CASES[now.case].lesson => { self.close(); self.open(i) }
            _ => {}
        }
    }
    fn ready(&self, i: usize) -> bool {
        let (c, l) = (&CASES[i], CASES[i].lesson as usize);
        !self.learnt.done[l] && self.learnt.shown[l] < TIMES && self.again[l] <= 0.0 && self.held[i] >= c.after
    }
    fn open(&mut self, i: usize) {
        let l = CASES[i].lesson as usize;
        self.learnt.shown[l] += 1;
        self.now = Some(Now { case: i, age: 0.0 });
    }
    fn close(&mut self) {
        if let Some(n) = self.now.take() { self.again[CASES[n.case].lesson as usize] = AGAIN; self.rest = PAUSE }
    }
    /// The hint on show, for scripts.
    pub fn showing(&self) -> Option<Lesson> { self.now.map(|n| CASES[n.case].lesson).or(self.search.on.then_some(Locker)) }
    /// Where the first gun may be.
    pub fn loot(&self) -> Option<LootMark> { self.search.mark }
    /// The hint on show, with the keys of the device in use. Empty = none.
    pub fn parts(&self, input: &Input) -> Vec<LessonPart> { self.showing().and_then(|l| words(l, &self.facts, input)).unwrap_or_default() }
    /// The match is over or left. One that ended before the landing does not count.
    pub fn leave(&mut self) {
        self.first.leave();
        if self.active() && self.ground > 0.0 { self.learnt.matches += 1 }
        self.search = Search::default();
        (self.now, self.ground, self.danger, self.fight, self.outside, self.last_slot) = (None, 0.0, 99.0, 99.0, false, 0);
        self.held = [0.0; CASES.len()]; self.again = [0.0; 10]; self.rest = 0.0;
        self.save();
    }
    /// Writes what is new. Not during play: a slow disk would hold up a frame.
    pub fn save(&mut self) {
        self.first.save();
        if self.file.as_os_str().is_empty() || !self.live || self.learnt == self.saved { return }
        match crate::paths::write_atomic(&self.file, self.learnt.write().as_bytes()) {
            Ok(()) => self.saved = self.learnt.clone(),
            Err(e) => crate::warn!("guide", "cannot write {}: {e}", self.file.display()),
        }
    }
}

/// The parts of the match that matter here. The three clocks belong to `Guide`.
fn read(m: &Match) -> Facts {
    let (sim, a) = (&m.sim, m.me());
    let held = a.held_stack();
    let useful = |k: ItemKind| pal_sim::consumable(k).is_some_and(|c| if c.shield { a.shield < c.cap - 1.0 } else { a.health < c.cap - 1.0 });
    // health first: what is lost there ends the match
    let cures = || a.slots.iter().enumerate().filter_map(|(i, s)| s.filter(|s| useful(s.item)).map(|s| Cure { slot: i as u8 + 1, item: s.item }));
    let cure = cures().find(|c| pal_sim::consumable(c.item).is_some_and(|c| !c.shield)).or_else(|| cures().next());
    let guns = a.slots.iter().flatten().filter(|s| s.item.is_gun()).count() as u8;
    let at = vec2(a.mv.pos.x, a.mv.pos.z);
    let storm = &sim.storm;
    let soon = storm.shrinking || storm.timer < 45.0;
    let speed = vec2(a.mv.vel.x, a.mv.vel.z).length();
    Facts {
        on_foot: a.alive && m.view_of == ME && a.mv.mode == MoveMode::Ground && !a.mv.swimming,
        waiting: sim.phase == pal_sim::Phase::Lobby,
        no_build: !m.cfg.mode.build, building: a.build_piece.is_some(), material: a.res.iter().copied().max().unwrap_or(0),
        in_squall: a.in_storm, must_move: storm.active && soon && at.distance(storm.next_center) > storm.next_radius,
        guns, items: a.slots.iter().flatten().count() as u8,
        gun_in_hand: held.is_some_and(|s| s.item.is_gun()), pickaxe_in_hand: a.selected == 0,
        empty: held.is_some_and(|s| s.item.is_gun() && s.mag == 0),
        cure, cure_in_hand: cure.is_some_and(|c| c.slot == a.selected),
        running: a.mv.grounded && speed > 3.0 && !a.mv.crouch, sprinting: a.mv.sprinting, aiming: a.ads > 0.5,
        ..Facts::default()
    }
}

/// The nearest closed locker, inside the circle if any is. The one that has the mark keeps it until another is clearly nearer.
fn nearest(lockers: impl Iterator<Item = (Vec3, bool)>, me: Vec3, circle: Option<(Vec2, f32)>, now: Option<usize>) -> Option<usize> {
    let cost = |i: usize, p: Vec3| {
        let outside = circle.is_some_and(|(c, r)| vec2(p.x, p.z).distance(c) > r);
        p.distance(me) - if now == Some(i) { STICK } else { 0.0 } + if outside { 1.0e6 } else { 0.0 }
    };
    lockers.enumerate().filter(|(_, (_, closed))| *closed).map(|(i, (p, _))| (i, cost(i, p))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0)
}

/// Keys and words of a lesson. None: a key it needs is not set, then it cannot help.
fn words(l: Lesson, f: &Facts, input: &Input) -> Option<Vec<LessonPart>> {
    let pad = input.using().device() == Device::Pad;
    let key = |a: Act| { let k = crate::hud::label(input, a); (k != "--").then_some(LessonPart::Key(k)) };
    let say = |t: &str| Some(LessonPart::Text(t.into()));
    // a piece key places at once on a controller, or when the player chose so; the controller has piece buttons only in build mode
    let piece = |a: Act, what: &str| match (pad, f.building, input.prefs().quick_place) {
        (true, false, _) => vec![key(Act::BuildMode), say("then"), key(a), say(what)],
        (true, true, _) | (false, _, true) => vec![key(a), say(what)],
        _ => vec![key(a), say("then"), key(Act::Fire), say(what)],
    };
    let parts = match l {
        Squall => vec![key(Act::Map), say("Map: get inside the next safe circle")],
        Wall => piece(Act::Wall, "Wall"),
        Ramp => piece(Act::Ramp, "Ramp"),
        Heal => {
            let c = f.cure?;
            let what = c.item.def().name;
            let slot = [Act::Slot1, Act::Slot2, Act::Slot3, Act::Slot4, Act::Slot5].get(c.slot as usize - 1).copied().and_then(key);
            match (f.cure_in_hand, slot) {
                (true, _) => vec![key(Act::Fire), say(what)],
                (false, Some(s)) if !pad => vec![Some(s), say("then"), key(Act::Fire), say(what)],
                _ => vec![key(Act::NextItem), say(&format!("to {what}, then")), key(Act::Fire)],
            }
        }
        Gun => vec![key(Act::Ads), say("Aim"), key(Act::Fire), say("Fire")],
        Choose if pad => vec![key(Act::PrevItem), key(Act::NextItem), say("Change item")],
        Choose => vec![key(Act::Slot1), say("to"), key(Act::Slot5), say("Change item")],
        Locker => vec![say("Find a weapon: houses and lockers")],
        Pickaxe if f.pickaxe_in_hand => vec![key(Act::Fire), say("Hit trees and rocks for material")],
        Pickaxe => vec![key(Act::Pickaxe), say("then"), key(Act::Fire), say("Hit trees and rocks for material")],
        Sprint => vec![key(Act::Sprint), say("Sprint")],
        Slide => vec![say("While sprinting:"), key(Act::Crouch), say("Slide")],
    };
    parts.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn guide() -> Guide { let mut g = Guide::new(Path::new(""), false); g.rehearse(true); g }
    fn calm() -> Facts { Facts { on_foot: true, ground: 60.0, danger: 99.0, fight: 99.0, ..Facts::default() } }
    /// Every lesson that came up, in order.
    fn run(g: &mut Guide, f: Facts, seconds: f32) -> Vec<Lesson> {
        let mut seen = vec![]; let mut was = g.now;
        for _ in 0..(seconds / DT) as usize { g.step(f, DT); if let Some(n) = g.now { if was.is_none_or(|w| w.case != n.case || n.age < w.age) { seen.push(CASES[n.case].lesson) } } was = g.now }
        seen
    }
    fn text(l: Lesson, f: Facts, input: &Input) -> String { words(l, &f, input).unwrap().iter().map(|p| match p { LessonPart::Key(k) => format!("[{k}]"), LessonPart::Text(t) => t.clone() }).collect::<Vec<_>>().join(" ") }

    #[test] fn a_hint_goes_when_it_is_done_and_never_returns() {
        let mut g = guide(); let f = Facts { waiting: true, ..calm() };
        assert_eq!(run(&mut g, f, 4.0), [Pickaxe]);
        g.event(&GameEvent::HarvestHit { actor: ME, pos: Vec3::ZERO, nrm: Vec3::Y, surface: Surface::Wood, res: Resource::Wood, amount: 5, crit: false }, Vec3::ZERO);
        g.step(f, DT); assert!(g.now.is_none());
        assert_eq!(run(&mut g, f, 300.0), []);
    }
    #[test] fn done_without_a_hint_counts_too() {
        let mut g = guide(); g.event(&GameEvent::PiecePlaced { actor: ME, piece: 1, kind: PieceKind::Wall, res: Resource::Wood, pos: Vec3::ZERO }, Vec3::ZERO);
        let f = Facts { material: 100, danger: 0.0, fight: 0.0, ..calm() }; assert_eq!(run(&mut g, f, 20.0), []);
    }
    #[test] fn three_times_at_most_eight_seconds_each() {
        let mut g = guide(); let f = Facts { waiting: true, ..calm() }; let mut on = 0.0;
        for _ in 0..(400.0 / DT) as usize { g.step(f, DT); if g.now.is_some() { on += DT } }
        assert_eq!(g.learnt.shown[Pickaxe as usize], TIMES); assert!((on - 24.0f32).abs() < 0.5, "{on}");
    }
    #[test] fn the_most_urgent_comes_first() {
        let cure = Some(Cure { slot: 2, item: ItemKind::Bandage });
        let all = Facts { in_squall: true, material: 20, danger: 1.0, cure, guns: 1, gun_in_hand: true, items: 2, running: true, ..calm() };
        let mut g = guide(); assert_eq!(run(&mut g, Facts { fight: 1.0, ..all }, 1.0), [Squall], "also in a fight");
        let mut g = guide(); assert_eq!(run(&mut g, Facts { in_squall: false, fight: 1.0, ..all }, 1.0), [Wall]);
        let mut g = guide();
        for want in [Heal, Gun, Choose, Pickaxe, Wall, Ramp, Sprint] {
            while g.now.is_none() { g.step(Facts { in_squall: false, danger: 99.0, ..all }, DT); assert!(g.rest > -30.0, "{want:?} never came") }
            assert_eq!(CASES[g.now.unwrap().case].lesson, want); g.learn(want); g.step(Facts { in_squall: false, danger: 99.0, ..all }, DT);
        }
    }
    #[test] fn danger_replaces_a_quiet_hint_at_once() {
        let mut g = guide(); let f = Facts { guns: 1, ..calm() };
        assert_eq!(run(&mut g, f, 3.5), [Pickaxe]); assert_eq!(run(&mut g, Facts { danger: 0.1, fight: 0.1, material: 50, ..f }, 0.5), [Wall]);
    }
    #[test] fn a_fight_is_left_alone() {
        let f = Facts { fight: 1.0, danger: 99.0, guns: 1, items: 3, gun_in_hand: true, running: true, must_move: true, cure: Some(Cure { slot: 1, item: ItemKind::Medkit }), ..calm() };
        assert_eq!(run(&mut guide(), f, 60.0), []);
    }
    #[test] fn nothing_about_building_in_no_build() {
        for f in [Facts { waiting: true, ..calm() }, Facts { danger: 0.0, fight: 0.0, material: 200, ..calm() }, Facts { guns: 1, items: 1, material: 200, ..calm() }] {
            let seen = run(&mut guide(), Facts { no_build: true, ..f }, 200.0); assert!(!seen.iter().any(|l| matches!(l, Wall | Ramp | Pickaxe)), "{seen:?}");
        }
    }
    #[test] fn a_player_without_a_gun_is_sent_searching() {
        let mut g = guide(); let i = Input::new();
        for _ in 0..4 * 3600 { g.step(calm(), DT); assert_eq!(g.showing(), Some(Locker), "for as long as it takes") }
        g.step(Facts { running: true, sprinting: true, items: 3, ..calm() }, 9.0); assert_eq!(g.showing(), Some(Locker), "nothing quiet in between");
        assert_eq!(g.parts(&i), [LessonPart::Text("Find a weapon: houses and lockers".into())]);
        g.step(Facts { in_squall: true, ..calm() }, 0.3); assert_eq!(g.showing(), Some(Squall), "danger goes first");
        let mut g = guide(); g.step(Facts { guns: 1, ..calm() }, DT); assert_eq!(g.showing(), None);
        g.step(calm(), DT); assert_eq!(g.showing(), None, "only until the first gun of a match"); g.leave(); g.step(calm(), DT); assert_eq!(g.showing(), Some(Locker));
        for f in [Facts { waiting: true, ..calm() }, Facts { on_foot: false, ..calm() }, Facts { ground: 0.0, ..calm() }] { let mut g = guide(); g.step(f, DT); assert_eq!(g.showing(), None) }
    }
    #[test] fn the_mark_stays_on_one_locker() {
        let at = |x: f32| vec3(x, 0.0, 0.0); let row = [(at(10.0), false), (at(30.0), true), (at(-34.0), true), (at(300.0), true)];
        let pick = |me: f32, circle, now| nearest(row.iter().copied(), at(me), circle, now);
        assert_eq!(pick(0.0, None, None), Some(1), "the open one does not count"); assert_eq!(pick(-4.0, None, Some(1)), Some(1), "not to and fro"); assert_eq!(pick(-12.0, None, Some(1)), Some(2));
        assert_eq!(pick(0.0, Some((vec2(300.0, 0.0), 50.0)), Some(1)), Some(3), "never out into the Squall"); assert_eq!(pick(0.0, Some((vec2(900.0, 0.0), 5.0)), None), Some(1)); assert_eq!(nearest([].into_iter(), Vec3::ZERO, None, Some(4)), None);
    }
    #[test] fn reload_and_empty_hands_have_the_place() { let f = Facts { empty: true, guns: 1, gun_in_hand: true, items: 2, ..calm() }; assert_eq!(run(&mut guide(), f, 60.0), []) }
    #[test] fn after_the_third_match_it_is_quiet() {
        let mut g = guide(); for n in 0..MATCHES { assert!(g.active(), "{n}"); g.ground = 30.0; g.leave() } assert!(!g.active());
    }
    #[test] fn what_was_learnt_survives() {
        let mut l = Learnt { matches: 2, ..Learnt::default() }; l.done[Heal as usize] = true; l.shown[Squall as usize] = 2;
        assert_eq!(Learnt::read(&l.write()), l); assert_eq!(Learnt::read("matches x\ndone nonsense\nshown\n\u{0}"), Learnt::default());
    }
    #[test] fn the_words_name_the_players_own_keys() {
        let mut i = Input::new(); let f = Facts { cure: Some(Cure { slot: 3, item: ItemKind::Bandage }), ..calm() };
        assert_eq!(text(Wall, f, &i), "[Q] then [LMB] Wall"); assert_eq!(text(Heal, f, &i), "[3] then [LMB] Bandages");
        assert_eq!(text(Choose, f, &i), "[1] to [5] Change item"); assert_eq!(text(Squall, f, &i), "[M] Map: get inside the next safe circle");
        i.pad_button(pal_input::PadBtn::South, true, std::time::Instant::now(), pal_input::Family::Letters); assert_eq!(i.using().device(), Device::Pad);
        assert_eq!(words(Wall, &f, &i).unwrap().len(), 4, "build mode, then the piece"); assert_eq!(words(Wall, &Facts { building: true, ..f }, &i).unwrap().len(), 2);
        assert!(!text(Heal, f, &i).contains("--")); assert!(!text(Choose, f, &i).contains("--"));
    }
}
