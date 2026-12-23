//! Everything from the deciding hit until the next match: who did it, the camera's way to them, the way across the island, and the Survey Log
//! (pal_profile) that pays for it. `Game` calls the methods of [`Endings`] in the order they are written here; drawing is `pal_ui::ending`.
//!
//! The log is always kept, so scripted pictures show real numbers, but only a human's own matches are ever written to disk.
use crate::{cli::Start, play::*};
use pal_core::{math::*, phys::PhysWorld, scene::Camera, *};
use pal_input::{Act, Input};
use pal_profile::{Ledger, LocalTick, MatchEnd, MatchInfo, Opened, Profile, Store};
use pal_sim::item_name;
use std::path::Path;

/// The fall is left alone this long; then the view turns to whoever did it.
const TURN: f32 = 0.8;
const TURN_SECS: f32 = 0.5;
/// The camera sets off.
const LEAVE: f32 = 1.3;
/// From here one key opens the recap.
const CONTINUE: f32 = 1.2;
/// Squall and falls: the view stays on the place this long before it looks for somebody to watch.
const HOLD: f32 = 3.5;
/// Autoplay and scripts that press nothing still reach the recap.
const AUTO_PAGE: f32 = 6.0;
const VICTORY_PAGE: f32 = 6.0;
/// Beyond this the camera leans in and cuts: a flight would be a blur.
const FAR: f32 = 170.0;
/// Free space kept around a moving camera.
const ROOM: f32 = 0.3;
const PATH_MAX: usize = 512;

/// Facts about the deciding hit, taken on the tick it happened.
#[derive(Clone, Default)]
struct Blow { by: Option<ActorId>, name: String, item: Option<ItemKind>, rarity: Option<Rarity>, distance: f32, health: f32, shield: f32, cause: EndCause }

pub struct Endings {
    store: Option<Store>, profile: Profile, ledger: Option<Ledger>, /// `HudState::log` is out of date
    stale: bool, notice: &'static str, route: RouteView, route_t: f32, landed: bool,
    blow: Option<Blow>, age: f32, turn: Option<(f32, f32)>, sent: bool, travel: Option<Travel>, last: Camera, cut: bool,
    asked: bool, /// the page is open, and how far the view has turned to make room for it
    open: bool, page_k: f32, still: bool,
}
fn unix_now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

/// How far the view turns aside for the page (radians).
const ASIDE: f32 = 0.30;
impl Endings {
    /// Once, after the world is loaded. `keep` = a human is playing: read and write the file in `support`.
    pub fn new(support: &Path, keep: bool, pois: &[Poi]) -> Endings {
        let (store, mut profile, notice) = if keep {
            let Opened { store, profile, note, recovered } = Store::open(support, unix_now() as u64);
            if recovered.is_some() { crate::info!("log", "an unfinished match was paid out") }
            (Some(store), profile, note.message().unwrap_or(""))
        } else { (None, Profile::new(1), "") };
        profile.set_places(pois);
        Endings { store, profile, ledger: None, stale: true, notice, route: RouteView::default(), route_t: 0.0, landed: false, blow: None, age: 0.0, turn: None, sent: false, travel: None, last: Camera::default(), cut: false, asked: false, open: false, page_k: 0.0, still: false }
    }
    /// A match is about to be shown.
    pub fn begin(&mut self, m: &Match) {
        self.clear(); self.ledger = None; self.stale = true;
        self.profile.begin(MatchInfo { local: ME, players: m.sim.actors.len() as u32, outfit: m.me().outfit, when: unix_now() as _, ground_start: m.cfg.start != Start::Transport });
    }
    fn clear(&mut self) {
        self.route = RouteView::default(); self.route_t = 0.0; self.landed = false; self.blow = None; self.age = 0.0; self.turn = None; self.sent = false; self.travel = None; self.cut = false; self.asked = false;
    }
    /// Cheats were used: this match earns nothing. Scripts keep their (never saved) numbers.
    pub fn abandon(&mut self) { if self.store.is_some() { self.profile.abandon() } }
    /// Every event of the frame, in order.
    pub fn event(&mut self, e: &GameEvent, m: &Match) {
        self.profile.event(e);
        let GameEvent::Eliminated { actor, by, item, pos } = *e else { return };
        if by == Some(ME) && actor != ME && self.blow.is_none() { self.stop(RouteStop::Fought, xz(m.me().mv.pos)) }
        if actor != ME || self.blow.is_some() { return }
        self.stop(RouteStop::Fell, xz(pos));
        let me = m.me(); let rival = by.filter(|b| *b != ME).and_then(|b| m.sim.actors.get(b as usize));
        self.blow = Some(match rival {
            Some(k) => {
                let item = item.or_else(|| k.held()); let rarity = item.and_then(|i| k.slots.iter().flatten().find(|s| s.item == i)).map(|s| s.rarity);
                Blow { by, name: k.name.clone(), item, rarity, distance: k.mv.pos.distance(pos), health: k.health, shield: k.shield, cause: if me.in_storm && item.is_none() { EndCause::Squall } else { EndCause::Rival } }
            }
            None => Blow { item, cause: if me.in_storm { EndCause::Squall } else if item.is_some() { EndCause::Own } else { EndCause::Fall }, ..Default::default() },
        });
    }
    fn stop(&mut self, s: RouteStop, p: Vec2) { if self.route.path.last().is_none_or(|q| q.distance(p) > 0.5) { self.route.path.push(p) } if self.route.stops.len() < 48 { self.route.stops.push((s, p, self.route.path.len() as u32 - 1)) } }
    /// Once per frame while the match runs, after its events. `dt` = real seconds; `still` = the player asked for less motion: cut instead of flying.
    pub fn update(&mut self, m: &mut Match, dt: f32, still: bool) {
        self.still = still;
        let a = m.me(); let (pos, mode, alive) = (a.mv.pos, a.mv.mode, a.alive); let secs = dt * m.cfg.time_scale.clamp(0.0, 64.0);
        self.profile.tick(&LocalTick { dt: secs, pos, mode, circle: m.sim.storm.phase as _ });
        if alive { self.follow(pos, mode, secs) }
        if m.won_for.is_some() { self.age += dt; if self.ledger.is_none() && self.profile.watching() { self.stop(RouteStop::Won, xz(pos)); self.pay(m) } return }
        if m.dead_for.is_none() { return } self.age += dt;
        // A rocket already in the air may still count: pay after the fall, long before anything shows the sum.
        if self.age >= TURN { self.pay(m) }
        let killer = self.blow.as_ref().and_then(|b| b.by).filter(|b| *b != ME).filter(|b| m.sim.actors.get(*b as usize).is_some_and(|a| a.alive));
        if let (Some(k), ME, true) = (killer, m.view_of, self.age >= TURN) {
            let d = m.pose(k as usize).pos + Vec3::Y * 0.3 - m.pose(ME as usize).pos;
            if d.length() > 1.0 { let (y, p) = dir_to_yaw_pitch(d.normalize()); let (y0, p0) = *self.turn.get_or_insert((m.yaw, m.pitch)); let t = smoothstep(0.0, 1.0, (self.age - TURN) / TURN_SECS); m.yaw = wrap_angle(y0 + wrap_angle(y - y0) * t); m.pitch = lerp(p0, p.clamp(-0.5, 0.3), t) }
        }
        // Every change of subject is ours: `transition.rs` never sees it.
        let want = m.want_view.take();
        let to = if !self.sent { match killer { Some(k) => (self.age >= LEAVE).then_some(k), None => want.filter(|_| self.age >= HOLD) } } else { want };
        if let Some(id) = to.filter(|id| *id != m.view_of) { self.sent = true; m.set_view(id); if still { self.cut = true } else { self.travel = Some(Travel::new(self.last)) } }
    }
    /// Remember the way: a point every few metres, thinned out when it gets long.
    fn follow(&mut self, pos: Vec3, mode: MoveMode, dt: f32) {
        if mode == MoveMode::Transport { return } let p = xz(pos); self.route_t -= dt;
        if mode == MoveMode::Ground && !self.landed { self.landed = true; self.stop(RouteStop::Landed, p) }
        if self.route_t <= 0.0 && self.route.path.last().is_none_or(|q| q.distance(p) > 5.0) {
            self.route_t = 0.5; self.route.path.push(p);
            if self.route.path.len() > PATH_MAX { let mut i = 0; self.route.path.retain(|_| { i += 1; i % 2 == 1 }); for s in &mut self.route.stops { s.2 /= 2 } }
        }
    }
    /// The result is known: add it up and write it down before anybody sees it. Safe to call again.
    fn pay(&mut self, m: &Match) {
        if !self.profile.watching() { return } let a = m.me(); let b = self.blow.clone().unwrap_or_default();
        let place = if m.won_for.is_some() { 1 } else if a.place > 0 { a.place } else { m.sim.alive() as u32 };
        self.ledger = self.profile.finish(&MatchEnd { place, shots: a.shots as _, hits: a.hits as _, by: &b.name, with: b.item.map_or("", item_name) }); self.stale = true;
        if let Some(l) = &self.ledger { crate::info!("log", "place {place}: {} marks, rank {} -> {}", l.earned, l.before.rank, l.after.rank) } self.save();
    }
    fn save(&mut self) { if let Some(s) = &mut self.store { if let Err(e) = s.save_in_background(&self.profile) { crate::warn!("log", "cannot save the survey log: {e}") } } }
    /// The one key that belongs to the ending while the match is on screen, once per frame after the hotkeys. On the pages the UI's focus answers.
    pub fn keys(&mut self, input: &Input, screen: Screen) -> Option<UiAction> {
        self.open = matches!(screen, Screen::Defeat | Screen::Victory);
        if screen != Screen::Playing || self.blow.is_none() || self.age < CONTINUE || !input.hit(Act::Jump) { return None } self.asked = true; Some(UiAction::Click)
    }
    /// The page that is due now, if any. `auto` = nobody is at the keys; `dismissed` = the player went back to watching.
    pub fn page(&mut self, screen: Screen, won: bool, auto: bool, dismissed: bool) -> Option<Screen> {
        let live = matches!(screen, Screen::Playing | Screen::Map | Screen::Inventory); if !live { return None }
        if won { return (self.age > VICTORY_PAGE && !dismissed).then_some(Screen::Victory) }
        if self.blow.is_none() { return None } let due = std::mem::take(&mut self.asked) || (auto && !dismissed && self.age > AUTO_PAGE); due.then_some(Screen::Defeat)
    }
    /// The picture's camera, given the one the match would use.
    pub fn camera(&mut self, live: Camera, m: &Match, dt: f32) -> Camera {
        let mut c = live;
        if let Some(t) = &mut self.travel {
            let p = m.pose(m.view_of as usize); let head = p.pos + Vec3::Y * 1.4;
            match t.step(&m.sim.phys, live, head, dt) { Some(q) => c = q, None => { self.cut |= t.cuts; self.travel = None } }
        }
        self.last = c;
        // The page fills the left: turn away so that the person in the picture stands clear on the right. A turn on the spot cannot meet a wall.
        let to = if self.open { 1.0 } else { 0.0 }; self.page_k = if self.still { to } else { let d = dt / 0.6; self.page_k + (to - self.page_k).clamp(-d, d) };
        if self.page_k > 0.0 { let k = smoothstep(0.0, 1.0, self.page_k); c.rot = (Quat::from_rotation_y(ASIDE * k) * c.rot).normalize() } c
    }
    pub fn travelling(&self) -> bool { self.travel.is_some() }
    /// True once after a jump of the camera (no motion blur across it). Ask after `camera`.
    pub fn take_cut(&mut self) -> bool { std::mem::take(&mut self.cut) }
    /// Once per frame before the UI is drawn, with or without a match.
    pub fn fill(&mut self, h: &mut HudState, m: Option<&Match>) {
        self.profile.fill_earned(&mut h.earned);
        if std::mem::take(&mut self.stale) { h.log.notice = self.notice.into(); self.profile.fill_log(self.ledger.as_ref(), &mut h.log); h.route.clone_from(&self.route) }
        if self.profile.take_dirty() { self.save() }
        let Some(m) = m else { h.ending = None; return }; let won = m.won_for.is_some(); if !won && self.blow.is_none() { h.ending = None; return }
        let e = h.ending.get_or_insert_with(|| { let b = self.blow.clone().unwrap_or_default(); Ending { won, by: b.name, item: b.item, distance: b.distance, health: b.health, shield: b.shield, cause: b.cause, rarity: b.rarity, players: m.sim.actors.len() as u32, ..Default::default() } });
        // The arc that says where the hit came from has done its work once the view starts to turn there.
        if !won && self.age > TURN { let t = self.age - 0.1; h.damage_dirs.retain(|d| d.1 < t) }
        e.age = self.age; e.can_continue = !won && self.age >= CONTINUE; e.watch_kills = m.viewed().kills;
        e.by_kills = self.blow.as_ref().and_then(|b| b.by).and_then(|b| m.sim.actors.get(b as usize)).map_or(0, |a| a.kills);
    }
    /// The match is being torn down, finished or not. Afterwards the log shows where things stand.
    pub fn leave(&mut self, m: &Match) { self.pay(m); self.clear(); self.ledger = None; self.stale = true }
    /// The game quits: wait until everything is on disk.
    pub fn close(&mut self, m: Option<&Match>) { if let Some(m) = m { self.pay(m) } if let Some(s) = &mut self.store { if let Err(e) = s.save(&self.profile) { crate::warn!("log", "cannot save the survey log: {e}") } } }
}
fn xz(p: Vec3) -> Vec2 { vec2(p.x, p.z) }

/// The camera's way from one subject to the next: straight at them, slower the nearer it gets, then round to behind their shoulder, looking at them
/// all the way. If no way is free of walls it leans towards them and cuts.
struct Travel { from: Camera, t: f32, dur: f32, /// how far round (radians, signed: which side) and how high over the direct line; None = lean and cut
    way: Option<(f32, f32)>, planned: bool, at: Vec3, cuts: bool }
/// Seconds for the half turn round the subject.
const ROUND: f32 = 0.95;
impl Travel {
    fn new(from: Camera) -> Travel { Travel { from, t: 0.0, dur: 0.45, way: None, planned: false, at: from.pos, cuts: false } }
    /// Where the camera is at `t` 0..1, around `head`.
    fn pos(&self, to: Vec3, head: Vec3, (turn, lift): (f32, f32), t: f32) -> Vec3 {
        let (a, b) = (self.from.pos - head, to - head); let (ra, rb) = (xz(a).length().max(0.5), xz(b).length().max(0.5)); let k = smoothstep(0.0, 1.0, t);
        let g = smoothstep((1.0 - ROUND / self.dur).max(0.0), 1.0, t); let r = ra.powf(1.0 - k) * rb.powf(k); let az = a.x.atan2(a.z) + turn * g;
        head + vec3(az.sin() * r, lerp(a.y, b.y, k) + lift * (std::f32::consts::PI * k).sin(), az.cos() * r)
    }
    fn open(phys: &PhysWorld, a: Vec3, b: Vec3) -> bool { let s = (b - a).cross(Vec3::Y).normalize_or_zero() * ROOM; [Vec3::ZERO, Vec3::Y * ROOM, Vec3::Y * -ROOM, s, -s].into_iter().all(|o| phys.line_clear(a + o, b + o, |_| false)) }
    fn plan(&mut self, phys: &PhysWorld, to: Vec3, head: Vec3) {
        const N: usize = 18; let d = self.from.pos.distance(to); self.planned = true; self.dur = (0.95 + 0.17 * (d / 3.0).max(1.0).ln()).min(1.6);
        let (a, b) = (self.from.pos - head, to - head); let short = wrap_angle(b.x.atan2(b.z) - a.x.atan2(a.z)); let long = short - std::f32::consts::TAU.copysign(short);
        let clear = |w: (f32, f32)| { let mut a = self.from.pos; (1..=N).all(|i| { let b = self.pos(to, head, w, i as f32 / N as f32); let ok = Self::open(phys, a, b); a = b; ok }) };
        // The long way round only when the short one is nearly as long: otherwise it is a spin.
        let ways = [Some(short), (short.abs() > 2.4).then_some(long)];
        let way = if d < FAR { [0.0, 1.5, 4.0, 9.0, 18.0].into_iter().flat_map(|l| ways.into_iter().flatten().map(move |w| (w, l))).find(|w| clear(*w)) } else { None };
        self.way = way; if way.is_none() { self.dur = 0.45 }
    }
    /// None = arrived (or cut): use the live view from now on.
    fn step(&mut self, phys: &PhysWorld, to: Camera, head: Vec3, dt: f32) -> Option<Camera> {
        if !self.planned { self.plan(phys, to.pos, head) } self.t += dt / self.dur.max(0.05); if self.t >= 1.0 { self.cuts = self.way.is_none(); return None }
        let from = self.from; let look = |p: Vec3| { let (y, q) = dir_to_yaw_pitch((head - p).normalize_or(from.fwd())); look_rot(y, q) };
        let Some(way) = self.way else {
            let k = self.t * self.t; let d = (head - from.pos).normalize_or(from.fwd()); let free = phys.raycast(from.pos, d, 14.0, |_| false).map_or(14.0, |h| (h.t - 1.0).max(0.0)); let pos = from.pos + d * free * 0.7 * k;
            return Some(Camera { pos, rot: from.rot.slerp(look(pos), smoothstep(0.0, 0.6, self.t)), fov_y: from.fov_y * (1.0 - 0.35 * k), near: from.near })
        };
        let t = self.t; let pos = self.pos(to.pos, head, way, t);
        // The subject moves while we do: if something got in between after all, cut instead of passing through it.
        if !phys.line_clear(self.at, pos, |_| false) { self.cuts = true; return None } self.at = pos;
        let rot = from.rot.slerp(look(pos), smoothstep(0.0, 0.35, t)).slerp(to.rot, smoothstep(0.55, 1.0, t));
        Some(Camera { pos, rot, fov_y: lerp(from.fov_y, to.fov_y, smoothstep(0.0, 1.0, t)), near: from.near.min(to.near) })
    }
}

#[cfg(test)]
mod t { use super::*; use pal_core::{asset::Shape, phys::{HeightField, Owner}};
    fn cam(p: Vec3, at: Vec3) -> Camera { let (y, q) = dir_to_yaw_pitch((at - p).normalize()); Camera { pos: p, rot: look_rot(y, q), ..Default::default() } }
    /// Runs a whole move and returns (longest step, turn of the biggest step, passed a wall, cut).
    fn run(w: &PhysWorld, a: Camera, b: Camera, head: Vec3) -> (f32, f32, bool, bool) {
        let mut t = Travel::new(a); let mut p = a; let (mut far, mut turn, mut hit) = (0.0f32, 0.0f32, false);
        for _ in 0..200 { let Some(c) = t.step(w, b, head, 1.0 / 60.0) else { if !t.cuts { hit |= !w.line_clear(p.pos, b.pos, |_| false); far = far.max(p.pos.distance(b.pos)); turn = turn.max(p.rot.angle_between(b.rot)) } return (far, turn, hit, t.cuts) };
            hit |= !w.line_clear(p.pos, c.pos, |_| false); far = far.max(p.pos.distance(c.pos)); turn = turn.max(p.rot.angle_between(c.rot)); p = c }
        panic!("never arrives")
    }
    /// The one watched stands at `at`, looking back at us; their live camera is behind them.
    fn duel(at: Vec3) -> (Camera, Camera, Vec3) { let head = at + Vec3::Y * 1.4; let us = vec3(0.0, 2.0, 3.0); let back = (at - us).with_y(0.0).normalize(); let live = at + back * 3.0 + Vec3::Y * 2.0; (cam(us, head), cam(live, us), head) }
    #[test] fn open_ground_is_one_smooth_move() { let w = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); for d in [5.0, 20.0, 100.0] { let (a, b, h) = duel(vec3(0.0, 0.0, -d)); let (far, turn, hit, cut) = run(&w, a, b, h); assert!(!hit && !cut, "{d}"); assert!(far < 0.4 + d * 0.05, "{d}: {far} m in one frame"); assert!(turn < 0.13, "{d}: {turn} rad in one frame") } }
    #[test] fn walls_are_flown_over_or_cut_never_passed() {
        let mut w = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); w.add(&Shape::boxy(vec3(0., 2., 0.), vec3(40., 4., 0.3)), vec3(0., 0., -10.), Quat::IDENTITY, 1.0, Owner::Piece(1));
        let (a, b, h) = duel(vec3(0.0, 0.0, -20.0)); let (_, _, hit, cut) = run(&w, a, b, h); assert!(!hit && !cut, "a low wall is flown over");
        w.add(&Shape::boxy(vec3(0., 30., 0.), vec3(200., 60., 0.3)), vec3(0., 0., -12.), Quat::IDENTITY, 1.0, Owner::Piece(2)); let (_, _, hit, cut) = run(&w, a, b, h); assert!(!hit && cut, "a tower is cut around")
    }
    #[test] fn very_far_cuts() { let w = PhysWorld::new(HeightField::flat(257, 4.0, 0.0)); let (a, b, h) = duel(vec3(0.0, 0.0, -300.0)); assert!(run(&w, a, b, h).3) }
}
