//! Everything from the deciding hit until the next match: who did it, the camera's way to them, the way across the island, and the Survey Log
//! (pal_profile) that pays for it. `Game` calls the methods of [`Endings`] in the order they are written here; drawing is `pal_ui::ending`.
//!
//! The log is always kept, so scripted pictures show real numbers, but only a human's own matches are ever written to disk.
use crate::{assets::Assets, cli::Start, play::*};
use pal_audio::UiSound;
use pal_core::{math::*, phys::PhysWorld, scene::{Camera, FrameScene, Instance, PointLight}, *};
use pal_input::{Act, Input};
use pal_profile::{Ledger, LocalTick, MatchEnd, MatchInfo, Opened, Profile, Store};
use pal_sim::item_name;
use pal_ui::{Beats, Show};
use std::path::Path;
mod podium;

/// The fall is left alone this long; then the view turns to whoever did it.
const TURN: f32 = 0.8;
const TURN_SECS: f32 = 0.5;
/// The camera sets off.
const LEAVE: f32 = 1.3;
/// From here one key opens the recap.
const CONTINUE: f32 = 1.2;
/// The same for a team: first the words that it is over, then the place, then the key.
const CONTINUE_TEAM: f32 = 1.5;
/// Squall and falls: the view stays on the place this long before it looks for somebody to watch.
const HOLD: f32 = 3.5;
/// Autoplay and scripts that press nothing still reach the recap.
const AUTO_PAGE: f32 = 6.0;
/// The winner stands alone in the picture until here; from `WIN_SKIP` on one key goes on.
const VICTORY_PAGE: f32 = 7.2;
const WIN_SKIP: f32 = 3.0;
/// Real seconds the world holds its breath after the last hit, and the pace it does it at.
const BREATH: f32 = 0.55;
const PACE: f32 = 0.30;
/// The camera leaves the winner's shoulder for the staged picture.
const WIN_OUT: f32 = 0.75;
const WIN_ASIDE: f32 = 0.23;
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
    asked: bool, /// steps through the parts of the results page by key, and the names of the two keys
    leafed: i32, page_keys: [String; 2], /// the page is open, and how far the view has turned to make room for it
    open: bool, page_k: f32, still: bool, leaves: Leaves, sounds: Vec<UiSound>, show: Option<Show>, shown: Option<Mat4>, finishes: Vec<FinishView>, record: Option<(String, u32)>, stand: Option<Stand>, pace: Option<f32>, hidden: Vec<u32>, stood: f32, search: Option<Search>, held: Vec3, flags: Option<(Vec3, Vec3)>, lasted: Option<f32>, cheered: bool, /// who stands in the winner's picture
    star: Option<ActorId>, /// looking for the place where the winners stand together
    hunt: Option<podium::Hunt>, /// that is settled, one way or the other
    gathered: bool, /// the middle of their row, where the camera looks
    middle: Option<Vec3>, /// mates who have begun to cheer
    joined: usize, /// `stood` when the winner began to cheer
    cheer_at: f32, /// a match in teams
    in_team: bool, /// `age` when the team's result was known; grows with `age` as long as a mate plays on
    late: f32, /// survives the change of match: it times that too
    meter: Meter,
}
/// Longest time between two pictures in each part of an ending (ms); one line in the log when the next match runs.
#[derive(Default)]
struct Meter { prev: Option<std::time::Instant>, worst: [f32; 4], n: [u32; 4], after: f32 }
impl Meter {
    fn tick(&mut self, part: Option<usize>, dt: f32) {
        let now = std::time::Instant::now(); let Some(p) = self.prev.replace(now) else { return }; let part = if self.after > 0.0 { Some(3) } else { part }; let Some(i) = part else { return };
        let ms = now.duration_since(p).as_secs_f32() * 1e3; if ms < 5000.0 { self.worst[i] = self.worst[i].max(ms); self.n[i] += (ms > 20.0) as u32 }
        if self.after > 0.0 { self.after -= dt; if self.after <= 0.0 { let (w, n) = (self.worst, self.n); crate::info!("ending", "longest frame ms (frames over 20): last hit {:.1} ({}), picture {:.1} ({}), page {:.1} ({}), next match {:.1} ({})", w[0], n[0], w[1], n[1], w[2], n[2], w[3], n[3]); *self = Meter { prev: self.prev, ..Default::default() } } }
    }
}
fn unix_now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

/// How far the view turns aside for the page (radians).
const ASIDE: f32 = 0.36;
impl Endings {
    /// Once, after the world is loaded. `keep` = a human is playing: read and write the file in `support`.
    pub fn new(support: &Path, keep: bool, pois: &[Poi]) -> Endings {
        let (store, mut profile, notice) = if keep {
            let Opened { store, profile, note, recovered } = Store::open(support, unix_now() as u64);
            if recovered.is_some() { crate::info!("log", "an unfinished match was paid out") }
            (Some(store), profile, note.message().unwrap_or(""))
        // PALISADE_LOG: a folder with a played log, for pictures of the lobby. It is read, never written.
        } else { (None, std::env::var_os("PALISADE_LOG").map_or_else(|| Profile::new(1), |folder| Store::open(Path::new(&folder), unix_now() as u64).profile), "") };
        // Preview access is session-only. No purchases, awards or currency changes.
        profile.enable_beta_cosmetics();
        profile.set_places(pois); profile.set_regions(pal_world::places::region_of); profile.turn_quests(unix_now() as u64);
        Endings { store, profile, ledger: None, stale: true, notice, route: RouteView::default(), route_t: 0.0, landed: false, blow: None, age: 0.0, turn: None, sent: false, travel: None, last: Camera::default(), cut: false, asked: false, leafed: 0, page_keys: Default::default(), open: false, page_k: 0.0, still: false, leaves: Leaves::default(), sounds: vec![], show: None, shown: None, finishes: vec![], record: None, stand: None, pace: None, hidden: vec![], stood: 0.0, search: None, held: Vec3::ZERO, flags: None, lasted: None, cheered: false, star: None, hunt: None, gathered: false, middle: None, joined: 0, cheer_at: 0.0, in_team: false, late: 0.0, meter: Meter::default() }
    }
    /// A match is about to be shown.
    pub fn begin(&mut self, m: &Match) {
        self.wipe(); self.ledger = None; self.stale = true;
        self.profile.begin_mode(MatchInfo { local: ME, players: m.sim.actors.len() as u32, outfit: m.me().outfit, when: unix_now() as _, ground_start: m.cfg.start != Start::Transport }, m.sim.mode());
    }
    /// Clicks in the survey log.
    pub fn log_action(&mut self, a: UiAction) {
        let new = match a { UiAction::SwapCommission(i) => self.profile.set_aside(i as usize), UiAction::ToggleFinish(i) => self.profile.toggle_finish(i as usize), UiAction::FinishesSeen => { self.profile.mark_seen(); true } _ => false };
        if new { self.stale = true; self.save() }
    }
    /// Everything in the lobby that comes from the saved log: level, chits, the quests of the day, the pages Quests and Profile.
    /// `building`: the mode that is chosen has building; without it no quest of the day asks for it.
    pub fn lobby(&mut self, out: &mut LobbyView, name: &str, building: bool) {
        use crate::connect::lobby::{profile, quests};
        self.profile.without_building(!building);
        let now = unix_now() as u64; if quests::turn(&mut self.profile, now) { self.save() }
        let rank = self.profile.rank(); out.level = rank.rank; out.level_done = if rank.need > 0 { rank.into as f32 / rank.need as f32 } else { 1.0 }; out.level_marks = [rank.into, rank.need]; out.chits = Some(self.profile.chits());
        out.today = quests::today(&self.profile); out.quests = quests::view(&self.profile, now); out.profile = profile::view(&self.profile, name);
    }
    /// A press on the Quests page.
    pub fn quest(&mut self, act: QuestAct) { if crate::connect::lobby::quests::act(&mut self.profile, act) { self.sounds.push(UiSound::Confirm); self.stale = true; self.save() } }
    fn wipe(&mut self) {
        self.route = RouteView::default(); self.route_t = 0.0; self.landed = false; self.blow = None; self.age = 0.0; self.turn = None; self.sent = false; self.travel = None; self.cut = false; self.asked = false; self.leaves.reset(); self.record = None; self.stand = None; self.pace = None; self.hidden.clear(); self.stood = 0.0; self.search = None; self.held = Vec3::ZERO; self.flags = None; self.lasted = None; self.cheered = false; self.star = None; self.hunt = None; self.gathered = false; self.middle = None; self.joined = 0; self.late = 0.0; self.show = None; self.shown = None; self.sounds.clear();
    }
    /// Matches in the survey log.
    pub fn matches(&self) -> u32 { self.profile.matches() }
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
        if m.won_for.is_some() {
            // The team can win minutes after the player went down: then the win starts its own clock.
            if self.star.is_none() { self.star = Some(star(m)); self.late = 0.0; if self.blow.is_some() { self.age = 0.0; self.travel = None } }
            if alive { self.lasted.get_or_insert(m.sim.time); } self.age += dt; if self.ledger.is_none() && self.profile.watching() { if alive { self.stop(RouteStop::Won, xz(pos)) } self.pay(m) } self.win(m, dt); return
        }
        if m.dead_for.is_none() { return } self.age += dt; let mates = mates(&m.sim).count() > 0; if mates { self.late = self.age }
        // A rocket already in the air may still count: pay after the fall, long before anything shows the sum. A team is paid when its last member is out.
        if !mates && self.known() >= TURN { self.pay(m) }
        let killer = self.blow.as_ref().and_then(|b| b.by).filter(|b| *b != ME).filter(|b| m.sim.actors.get(*b as usize).is_some_and(|a| a.alive));
        if let (Some(k), ME, true) = (killer, m.view_of, self.age >= TURN) {
            let d = m.pose(k as usize).pos + Vec3::Y * 0.3 - m.pose(ME as usize).pos;
            if d.length() > 1.0 { let (y, p) = dir_to_yaw_pitch(d.normalize()); let (y0, p0) = *self.turn.get_or_insert((m.yaw, m.pitch)); let t = smoothstep(0.0, 1.0, (self.age - TURN) / TURN_SECS); m.yaw = wrap_angle(y0 + wrap_angle(y - y0) * t); m.pitch = lerp(p0, p.clamp(-0.5, 0.3), t) }
        }
        // Every change of subject is ours: `transition.rs` never sees it.
        let mut want = m.want_view.take();
        // As long as the team plays, the view stays in the team: nobody watches opponents for a mate who can still act on it.
        let near = nearest(m); if near.is_some() { want = want.and_then(|w| if m.sim.mates(ME, w) { Some(w) } else { near }) }
        let to = if !self.sent { match near.or(killer) { Some(k) => (self.age >= LEAVE).then_some(k), None => want.filter(|_| self.age >= HOLD) } } else { want };
        if let Some(id) = to.filter(|id| *id != m.view_of) { self.sent = true; m.set_view(id); if still { self.cut = true } else { self.travel = Some(Travel::new(self.last)) } }
    }
    /// The last hit has landed: a held breath, then the camera goes to a place from which the whole winner can be seen, and the winner turns to it.
    fn win(&mut self, m: &mut Match, dt: f32) {
        let base = *self.pace.get_or_insert(m.cfg.time_scale); m.cfg.time_scale = if self.still || self.age > BREATH + 0.35 { base } else { base * lerp(PACE, 1.0, smoothstep(BREATH, BREATH + 0.35, self.age)) };
        // the match starts the victory movement with the hit itself; it waits here until somebody can see it
        let star = self.star.unwrap_or(ME); if !self.cheered { let a = &mut m.sim.actors[star as usize].action; if a.kind == ActionKind::Celebrate { a.kind = ActionKind::None; a.t = 0.0 } }
        let ready = self.gather(m, star);
        if self.age < WIN_OUT { return } if m.view_of != star { m.set_view(star) } if !m.staged { m.staged = true; if star != ME { let p = m.pose(star as usize); (m.yaw, m.pitch) = (p.yaw, p.pitch) } } let feet = m.pose(star as usize).pos;
        if !ready { return }
        if self.stand.is_none() {
            // On their feet and standing still first (a win in the air lands before it is photographed), but never wait for ever.
            let still = feet.distance(self.held) < 0.004; self.held = feet; let ground = m.viewed().mv.mode == MoveMode::Ground; if self.search.is_none() && !(ground && still) && self.age < WIN_OUT + 4.0 { return }
            let s = self.search.get_or_insert_with(|| Search::new(feet, self.last.pos, &m.sim.phys, self.leaves.crowns.as_deref().unwrap_or(&[]), beside(self.leaves.sheer(feet), m, star))); let Some(st) = s.step(&m.sim.phys, 1.5) else { return };
            crate::info!("ending", "winner's picture: {} after {} places, {} plants hidden, longest slice {:.2} ms", if st.clear { "clear" } else { "NOT clear" }, st.tried, st.hide.len(), s.slowest); self.search = None;
            self.flags = Some((feet, st.pos)); self.hidden.extend(&st.hide); if self.still || !st.hide.is_empty() { self.cut = true } else { self.travel = Some(Travel::new(self.last)) } self.stand = Some(st);
        }
        let Some(st) = &self.stand else { return }; self.stood += dt; let d = st.pos - feet; let want = dir_to_yaw_pitch(vec3(d.x, 0.0, d.z).normalize_or(Vec3::NEG_Z)).0 + 0.22; let k = if self.still { 1.0 } else { 1.0 - (-6.0 * dt).exp() };
        m.yaw = wrap_angle(m.yaw + wrap_angle(want - m.yaw) * k); m.pitch += (0.0 - m.pitch) * k;
        // gun down, turned to the camera, camera nearly there: one round of the victory movement, then a calm stance
        self.join_in(m, star);
        if !self.cheered && self.stood > 0.85 && (wrap_angle(want - m.yaw).abs() < 0.25 || self.stood > 1.6) { self.cheered = true; self.cheer_at = self.stood; let a = &mut m.sim.actors[star as usize].action; a.kind = ActionKind::Celebrate; a.t = 0.0; a.dur = 3.15; a.seq = a.seq.wrapping_add(1) }
    }
    /// Bring the winners together where they make a picture (`ending/podium.rs`). True once that is settled; without a place, or online, where
    /// the server moves people, the winner is photographed where he stands.
    fn gather(&mut self, m: &mut Match, star: ActorId) -> bool {
        const PATIENCE: f32 = 1.5;
        let seated = |a: &pal_sim::Actor| a.mv.mode == MoveMode::Vehicle;
        if self.gathered { return true }
        let Some(hero) = m.sim.actors.get(star as usize).filter(|a| podium::TOGETHER && !seated(a) && m.cfg.join.is_none()) else { self.gathered = true; return true };
        let (from, on_foot) = (hero.mv.pos, hero.mv.mode == MoveMode::Ground && hero.mv.grounded);
        let mut row: Vec<ActorId> = m.sim.actors.iter().filter(|a| a.alive && a.id != star && !seated(a) && m.sim.mates(a.id, star)).map(|a| a.id).take(3).collect();
        row.insert(podium::hero(row.len() + 1), star);
        let hunt = self.hunt.get_or_insert_with(|| podium::Hunt::new(from, row.len()));
        let done = hunt.step(&m.sim.phys, &self.leaves, &m.sim.world.water, 1.5);
        if self.age < WIN_OUT || !done && self.age < WIN_OUT + PATIENCE { return false }
        self.gathered = true;
        let slowest = hunt.slowest;
        let Some(place) = self.hunt.take().and_then(podium::Hunt::best) else {
            crate::info!("ending", "no place for {} winners, longest slice {slowest:.2} ms", row.len());
            return true;
        };
        let moved = row.len() > 1 || !on_foot || place.places[0].distance(from) > 0.15;
        crate::info!("ending", "{} winners stand {:.0} m from the last hit, moved: {moved}, longest slice {slowest:.2} ms", row.len(), place.middle.distance(from));
        if moved {
            m.posed.clear();
            for (feet, id) in place.places.iter().zip(&row) {
                let to = (place.eye - *feet).with_y(0.0).normalize_or(Vec3::NEG_Z);
                let yaw = dir_to_yaw_pitch(to).0;
                let a = &mut m.sim.actors[*id as usize];
                a.mv = pal_move::MoveState::spawn(*feet, yaw, MoveMode::Ground);
                a.mv.grounded = true;
                (a.build_piece, a.edit) = (None, None);
                m.posed.push((*id, yaw));
                if *id == star { m.yaw = yaw; m.pitch = 0.0; self.held = *feet }
            }
            m.settle();
        }
        if moved || self.still { self.cut = true; self.travel = None } else { self.travel = Some(Travel::new(self.last)) }
        self.flags = Some((place.middle, place.eye));
        self.middle = Some(place.middle);
        self.stand = Some(Stand { pos: place.eye, clear: true, hide: vec![], tried: 0 });
        true
    }
    /// The mates cheer too, one after the other, once the winner has begun: three arms going up at once look drilled.
    fn join_in(&mut self, m: &mut Match, star: ActorId) {
        const FIRST: f32 = 0.3;
        const NEXT: f32 = 0.1;
        let mates: Vec<ActorId> = m.posed.iter().map(|p| p.0).filter(|id| *id != star).collect();
        for (i, id) in mates.into_iter().enumerate().skip(self.joined) {
            let begins = self.cheered && self.stood > self.cheer_at + FIRST + i as f32 * NEXT;
            if begins { self.joined = i + 1 }
            // one of them with a gesture, as far as it is finished; only gestures that stay upright, a crouch looks like sitting on nothing
            if let Some(gesture) = (i == 1 && begins).then_some(Emote::StakeIt).filter(|gesture| gesture.ready()) {
                m.sim.actors[id as usize].action.kind = ActionKind::None;
                m.sim.perform(id, gesture);
                continue;
            }
            let action = &mut m.sim.actors[id as usize].action;
            if begins {
                action.kind = ActionKind::Celebrate;
                action.t = 0.0;
                action.dur = 3.15;
                action.seq = action.seq.wrapping_add(1);
            } else if action.kind == ActionKind::Celebrate {
                action.kind = ActionKind::None;
                action.t = 0.0;
            }
        }
    }
    /// How long after the end of the player or his team one key opens the page.
    fn patience(&self) -> f32 { if self.in_team { CONTINUE_TEAM } else { CONTINUE } }
    /// Seconds since the place was known: since the player went down, or in a team since its last member did.
    fn known(&self) -> f32 { self.age - self.late }
    /// Once per win: the winner's feet and the place where the camera comes to rest, for `Fx::victory`.
    pub fn victory(&mut self) -> Option<(Vec3, Vec3)> { self.flags.take() }
    /// Plants that stand in front of the winner from everywhere; the app takes them out of the picture. The next match shows them again.
    pub fn hide(&mut self) -> std::vec::Drain<'_, u32> { self.hidden.drain(..) }
    /// Is the line free of tree crowns and bushes? (They have no colliders; walls and trunks are the caller's business.)
    pub fn clear(&self, eye: Vec3, head: Vec3) -> bool { self.leaves.crowns.as_ref().is_none_or(|c| { let i = c.partition_point(|k| k.0.x < head.x - 20.0); !c[i..].iter().take_while(|k| k.0.x < head.x + 20.0).any(|k| (k.0.z - head.z).abs() < 20.0 && k.blocks(head, eye)) }) }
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
    fn pay(&mut self, m: &Match) { if m.playback.is_some(){return}
        if !self.profile.watching() { return } let a = m.me(); let b = self.blow.clone().unwrap_or_default();
        let place = if m.won_for.is_some() { 1 } else if a.place > 0 { a.place } else { m.sim.teams_left() as u32 }; let alone = m.sim.mode().team == TeamSize::Solo;
        let old = self.profile.bests().clone(); let first = self.profile.matches() == 0;
        self.ledger = self.profile.finish(&MatchEnd { place, shots: a.shots as _, hits: a.hits as _, by: &b.name, with: b.item.map_or("", item_name) }); self.stale = true;
        // One thing worth a second line under the place, the rarest first. Nothing on a first match: everything would be a record.
        self.record = if first || self.ledger.is_none() { None } else if place > 1 && old.streak > 1 { Some(("Wins in a row before this".into(), old.streak)) } else if place == 1 && old.streak > 0 { Some(("Wins in a row".into(), old.streak + 1)) } else if alone && place < old.place && place > 1 { Some(("Best place yet, up from".into(), old.place)) } else if a.kills as u32 > old.elims && a.kills > 1 { Some(("Your most eliminations yet:".into(), a.kills as u32)) } else { None };
        if let Some(l) = &self.ledger { crate::info!("log", "place {place}: {} marks, rank {} -> {}", l.earned, l.before.rank, l.after.rank) } self.save();
    }
    fn save(&mut self) { if let Some(s) = &mut self.store { if let Err(e) = s.save_in_background(&self.profile) { crate::warn!("log", "cannot save the survey log: {e}") } } }
    /// The one key that belongs to the ending while the match is on screen, once per frame after the hotkeys. On the pages the UI's focus answers.
    pub fn keys(&mut self, input: &Input, screen: Screen) -> Option<UiAction> {
        self.open = matches!(screen, Screen::Defeat | Screen::Victory);
        if self.open {
            self.leafed += input.hit(Act::MenuNext) as i32 - input.hit(Act::MenuPrev) as i32;
            self.page_keys = [Act::MenuPrev, Act::MenuNext].map(|act| crate::hud::label(input, act));
        }
        let from = if self.stand.is_some() { WIN_SKIP } else if self.blow.is_some() { self.patience() } else { return None }; if screen != Screen::Playing || self.known() < from || !input.hit(Act::Jump) { return None } self.asked = true; Some(UiAction::Click)
    }
    /// The page that is due now, if any. `auto` = nobody is at the keys; `dismissed` = the player went back to watching.
    pub fn page(&mut self, screen: Screen, won: bool, auto: bool, dismissed: bool) -> Option<Screen> {
        let live = matches!(screen, Screen::Playing | Screen::Map | Screen::Inventory); if !live { return None }
        if won { return (std::mem::take(&mut self.asked) || self.age > VICTORY_PAGE && !dismissed).then_some(Screen::Victory) }
        if self.blow.is_none() { return None } let due = std::mem::take(&mut self.asked) || (auto && !dismissed && self.known() > AUTO_PAGE); due.then_some(Screen::Defeat)
    }
    /// The picture's camera, given the one the match would use.
    pub fn camera(&mut self, live: Camera, m: &Match, dt: f32) -> Camera {
        self.meter.tick(if self.open { Some(2) } else if self.age > 1.0 { Some(1) } else if self.age > 0.0 { Some(0) } else { None }, dt);
        let mut c = live; let head = m.pose(m.view_of as usize).pos + Vec3::Y * 1.4;
        if let Some(s) = &self.stand { let at = self.middle.unwrap_or_else(|| m.pose(m.view_of as usize).pos) + Vec3::Y * 1.12; let near = if self.still { 0.0 } else { (self.stood * 0.012).min(0.10) }; let pos = s.pos.lerp(at, near); /* a little above the middle of the body: the raised hand stays under the title */ let (y, p) = dir_to_yaw_pitch((at + Vec3::Y * 0.10 - pos).normalize_or(live.fwd())); c = Camera { pos, rot: look_rot(y, p), fov_y: live.fov_y.min(0.97), near: live.near } }
        else if m.view_of != ME || self.open || self.blow.is_some() {
            // The player's own fall: swing out of the leaves from where the camera is, no jump at the moment of the hit.
            if m.view_of == ME && self.leaves.who.is_none() { self.leaves.from_here(ME) } let still = self.still; c = self.leaves.clear_view(live, head, m.view_of, &m.sim.phys, if still { 0.0 } else { dt }) } let live = c;
        if let Some(t) = &mut self.travel {
            match t.step(&m.sim.phys, self.leaves.crowns.as_deref().unwrap_or(&[]), live, head, dt) { Some(q) => c = q, None => { self.cut |= t.cuts; self.travel = None } }
        }
        self.last = c;
        // The page fills the left: turn away so that the person in the picture stands clear on the right. A turn on the spot cannot meet a wall.
        let to = if self.open { 1.0 } else { 0.0 }; self.page_k = if self.still { to } else { let d = dt / 0.6; self.page_k + (to - self.page_k).clamp(-d, d) };
        if self.page_k > 0.0 { let k = smoothstep(0.0, 1.0, self.page_k); c.rot = (Quat::from_rotation_y(if self.stand.is_some() { WIN_ASIDE } else { ASIDE } * k) * c.rot).normalize() } c
    }
    /// Metres from this camera to the person in the picture, once the ending has moved it: the renderer clears leaves up to there. None = the match's own rig knows.
    pub fn reach(&self, cam: &Camera, m: &Match) -> Option<f32> { (self.stand.is_some() || self.blow.is_some()).then(|| (m.pose(m.view_of as usize).pos + Vec3::Y * 1.4 - cam.pos).dot(cam.fwd()).max(0.0)) }
    pub fn travelling(&self) -> bool { self.travel.is_some() }
    /// True once after a jump of the camera (no motion blur across it). Ask after `camera`.
    pub fn take_cut(&mut self) -> bool { std::mem::take(&mut self.cut) }
    /// After the scene is built: the thing the recap shows, turning close to the lens so that nothing of the world stands in front of it.
    pub fn dress(&mut self, a: &Assets, aspect: f32, s: &mut FrameScene) {
        self.leaves.learn(a);
        // The sun is behind the winner's shoulder: a warm reflector beside the camera brings the face up without taking the edge away.
        if let Some(st) = &self.stand { let k = (self.stood / 0.8).min(1.0); let head = self.held + Vec3::Y * 1.5; let d = (st.pos - head).normalize_or(Vec3::Y); let side = d.cross(Vec3::Y).normalize_or_zero(); s.lights.push(PointLight { pos: head + d * 1.9 + side * 0.7 + Vec3::Y * 0.5, radius: 4.2, color: vec3(1.0, 0.90, 0.76) * 1.5 * k }) }
        let (Some(w), Some(id)) = (self.show.filter(|_| self.open), a.ids.glider) else { self.shown = None; return }; let Some(f) = self.finishes.get(w.item) else { return };
        let b = a.reg.asset(id); let size = b.max - b.min; let cam = s.cam; let half = (cam.fov_y * 0.5).tan(); const D: f32 = 1.5;
        let k = if self.still { 1.0 } else { let t = (w.age / 0.35).clamp(0.0, 1.0); 1.0 - (1.0 - t).powi(3) }; let scale = w.size * 2.0 * D * half / (size.x.max(size.z) * 0.80).max(size.y).max(0.01) * k.max(0.01);
        let at = cam.pos + cam.rot * vec3((w.at.x * 2.0 - 1.0) * half * aspect * D, (1.0 - w.at.y * 2.0) * half * D, -D); let spin = if self.still { 0.6 } else { 0.6 + w.age * 0.9 };
        let x = Mat4::from_scale_rotation_translation(Vec3::splat(scale), cam.rot * Quat::from_rotation_x(0.42) * Quat::from_rotation_y(spin), at) * Mat4::from_translation(-(b.max + b.min) * 0.5);
        let mut i = Instance::new(x); i.prev = self.shown.unwrap_or(x); i.tint = lin(f.main).extend(1.0); i.tint2 = lin(f.accent).extend(1.0); s.instances.push((id, i)); self.shown = Some(x);
        s.lights.push(PointLight { pos: cam.pos + cam.rot * vec3(0.5, 0.9, -0.5), radius: 3.2, color: vec3(1.0, 0.93, 0.82) * 2.2 });
    }
    /// What the page asked for while it was drawn.
    pub fn beats(&mut self, b: Beats) {
        self.show = b.show; if b.place { self.sounds.push(UiSound::RecapPlace) } if b.tag { self.sounds.push(UiSound::RecapTag) } if let Some(n) = b.line { self.sounds.push(UiSound::RecapLine(n.min(255) as u8)) } if let Some(n) = b.rank_up { self.sounds.push(UiSound::RankUp(n.min(255) as u8)) } if b.done { self.sounds.push(UiSound::RecapDone) }
        if let Some(i) = b.wear { if self.profile.toggle_finish(i) { self.sounds.push(UiSound::Confirm); self.stale = true; self.save() } }
    }
    pub fn sounds(&mut self) -> std::vec::Drain<'_, UiSound> { self.sounds.drain(..) }
    /// He has put a canvas of his own on the stock glider.
    pub fn canvas_chosen(&self) -> bool { self.profile.loadout().glider.is_some() }
    /// Linear colours of the player's own glider: canvas, then the odd cell and the trim. The stock one is cream and coral.
    pub fn glider(&self) -> [Vec4; 2] { let (a, b) = self.profile.loadout().glider.map_or(([0xF2, 0xE6, 0xCC], [0xEE, 0x63, 0x45]), |u| (u.main, u.accent)); [lin(a).extend(1.0), lin(b).extend(1.0)] }
    /// The saved log, for the pages of the lobby. Whoever changes it: `fill` saves it in the same frame.
    pub fn profile(&self) -> &Profile { &self.profile }
    pub fn profile_mut(&mut self) -> &mut Profile { self.stale = true; &mut self.profile }
    /// Once per frame before the UI is drawn, with or without a match.
    pub fn fill(&mut self, h: &mut HudState, m: Option<&Match>) {
        self.profile.fill_earned(&mut h.earned);
        if std::mem::take(&mut self.stale) { h.log.notice = self.notice.into(); self.profile.fill_log(self.ledger.as_ref(), &mut h.log);
            // Only what can be seen in the game counts as a reward: today that is the glider's colour.
            for s in &mut h.log.steps { if !h.log.finishes.iter().any(|f| f.rank == s.rank + 1 && f.kind == GLIDER) { s.unlock.clear() } } self.finishes.clone_from(&h.log.finishes); h.route.clone_from(&self.route) }
        self.profile.fill_quest_done(&mut h.log.quest_done);
        if self.profile.take_dirty() { self.save() }
        let Some(m) = m else { h.ending = None; return }; let won = m.won_for.is_some(); if !won && self.blow.is_none() { h.ending = None; return }
        if h.ending.as_ref().is_some_and(|e| e.won != won) { h.ending = None } // out, and then the team has won after all
        // what the one being watched could pick up, and how far he has reloaded, is nobody's business here
        h.prompt = None; h.progress = None;
        // The match is decided: the Squall rolls back out to sea, and its dark edge does not stay around the picture.
        if m.decided_for.is_some() { h.in_storm = false }
        let e = h.ending.get_or_insert_with(|| { let b = self.blow.clone().unwrap_or_default(); Ending { won, by: b.name, item: b.item, distance: b.distance, health: b.health, shield: b.shield, cause: b.cause, rarity: b.rarity, players: m.sim.actors.len() as u32, teams: if m.sim.mode().team == TeamSize::Solo { 0 } else { m.sim.plan().teams() as u32 }, no_build: !m.sim.mode().build, ..Default::default() } });
        self.in_team = e.teams > 0;
        if e.teams > 0 { e.teams_left = m.sim.teams_left() as u32; e.mates = if won { 0 } else { mates(&m.sim).count() as u32 }; e.late = self.late }
        // The arc that says where the hit came from belongs to a fight that is over: it goes with the knockout itself.
        if !won { let t = self.age - 0.1; h.damage_dirs.retain(|d| d.1 < t); h.blows.retain(|b| b.age < t) }
        if e.record != self.record { e.record.clone_from(&self.record) } e.age = self.age; if let (true, Some(t)) = (won, self.lasted) { h.survived = t } e.can_continue = if won { self.stand.is_some() && self.age >= WIN_SKIP } else { e.mates == 0 && self.known() >= self.patience() }; e.watch_kills = m.viewed().kills; e.leafed = self.leafed; if e.page_keys != self.page_keys { e.page_keys.clone_from(&self.page_keys) }
        e.by_kills = self.blow.as_ref().and_then(|b| b.by).and_then(|b| m.sim.actors.get(b as usize)).map_or(0, |a| a.kills);
    }
    /// The match is being torn down, finished or not. Afterwards the log shows where things stand.
    pub fn leave(&mut self, m: &Match) { if self.age > 0.0 { self.meter.after = 2.0; self.meter.prev = None /* the loading screen in between has no pictures of a match */ } self.pay(m); self.wipe(); self.ledger = None; self.stale = true }
    /// The game quits: wait until everything is on disk.
    pub fn close(&mut self, m: Option<&Match>) { if let Some(m) = m { self.pay(m) } if let Some(s) = &mut self.store { if let Err(e) = s.save(&self.profile) { crate::warn!("log", "cannot save the survey log: {e}") } } }
}
/// The player's mates who are still playing. Nobody in a match alone.
fn mates(s: &pal_sim::Sim) -> impl Iterator<Item = &pal_sim::Actor> { s.actors.iter().filter(|a| a.alive && s.mates(ME, a.id)) }
/// The mate nearest to where the player is looking.
fn nearest(m: &Match) -> Option<ActorId> { let from = m.viewed().mv.pos; mates(&m.sim).min_by(|a, b| a.mv.pos.distance_squared(from).total_cmp(&b.mv.pos.distance_squared(from))).map(|a| a.id) }
/// Who stands for the winner's picture: the player if still up, else the mate being watched, else whoever won it.
fn star(m: &Match) -> ActorId { let up = |id: ActorId| m.sim.actors.get(id as usize).is_some_and(|a| a.alive); if up(ME) { ME } else if up(m.view_of) && m.sim.mates(ME, m.view_of) { m.view_of } else { m.sim.winner.filter(|w| up(*w)).unwrap_or(ME) } }
/// Mates who won too stand about: the picture is taken past them.
fn beside(mut s: Sheer, m: &Match, star: ActorId) -> Sheer {
    let at = m.pose(star as usize).pos; for a in m.sim.actors.iter().filter(|a| a.alive && a.id != star && m.sim.mates(a.id, star) && a.mv.pos.distance_squared(at) < 64.0) { s.boxes.push(Loose { pos: a.mv.pos, rot: Quat::IDENTITY, scale: 1.0, min: vec3(-0.45, 0.0, -0.45), max: vec3(0.45, 1.9, 0.45), pane: u32::MAX }) } s
}
fn xz(p: Vec3) -> Vec2 { vec2(p.x, p.z) }

const GLIDER: &str = "Glider canvas";
fn lin(c: [u8; 3]) -> Vec3 { Vec3::from(c.map(|v| (v as f32 / 255.0).powf(2.2))) }

/// Tree crowns have no colliders, so the camera rig cannot know them. While somebody else is watched, or the page is open, this swings the view
/// round them or closer to them until no crown is in between. (Leaves behind the person do no harm.)
#[derive(Default)]
struct Leaves { /// middle, radius, half height; None = not collected yet
    crowns: Option<Vec<Crown>>, loose: Vec<Loose>, panes: std::sync::Arc<Panes>, who: Option<ActorId>, /// those round the person being watched
    near: Vec<Crown>, /// world objects that are field crops: the renderer ducks them below the lens, so no view has to avoid them
    crops: std::collections::HashSet<u32>, /// reeds and tall grass: too thin to keep a moving camera away, but nobody poses behind them
    reeds: Vec<Crown>, next: f32, free: f32, want: (f32, f32), now: (f32, f32), /// how much closer than that, 0..0.6, while no free view is left
    pull: f32 }
/// A tree crown or a bush: middle, radius, half height, and which world object it belongs to.
#[derive(Clone, Copy, Debug)]
struct Crown(Vec3, f32, f32, u32);
impl Crown { fn blocks(&self, a: Vec3, b: Vec3) -> bool { let k = vec3(self.1 + 0.12, self.2 + 0.12, self.1 + 0.12); let (a, b) = ((a - self.0) / k, (b - self.0) / k); let d = b - a; let t = (-a.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (a + d * t).length_squared() < 1.0 }
    /// Is this point among the leaves, or so near that they fill the picture?
    fn holds(&self, p: Vec3) -> bool { self.crossed(p, p) }
    /// Would a camera on this line pass through the leaves?
    fn crossed(&self, a: Vec3, b: Vec3) -> bool { Crown(self.0, self.1 + 0.18, self.2 + 0.18, 0).blocks(a, b) } }

/// Where the camera stands for the winner's picture.
#[derive(Clone, Debug)]
struct Stand { pos: Vec3, /// nothing at all between it and any part of the winner
    clear: bool, /// plants to take out of the picture because no place was free of them
    hide: Vec<u32>, tried: u32 }
/// Parts of a person that must be seen: sideways, up.
const PARTS: [(f32, f32); 10] = [(0.0, 1.78), (0.0, 1.62), (0.34, 1.38), (-0.34, 1.38), (0.0, 1.2), (0.0, 0.9), (0.24, 0.8), (-0.24, 0.8), (0.17, 0.12), (-0.17, 0.12)];
impl Stand {
    fn eye(feet: Vec3, az: f32, d: f32, h: f32) -> Vec3 { feet + vec3(az.sin() * d, h, az.cos() * d) }
    fn parts(feet: Vec3, eye: Vec3) -> impl Iterator<Item = Vec3> { let side = (eye - feet).cross(Vec3::Y).normalize_or(Vec3::X); PARTS.into_iter().map(move |(x, y)| feet + side * x + Vec3::Y * y) }
    /// The whole figure, close enough together that no post or railing slips between: asked only of a place that is about to be taken.
    fn figure(feet: Vec3, eye: Vec3) -> impl Iterator<Item = Vec3> { let side = (eye - feet).cross(Vec3::Y).normalize_or(Vec3::X); (0..29).flat_map(move |j| (0..11).map(move |i| { let y = 0.09 + j as f32 * 0.061; feet + side * (i as f32 - 5.0) * 0.066 * if y > 1.5 { 0.45 } else { 1.0 } + Vec3::Y * y })) }
    /// Free of ground, walls, trunks and built pieces, with room for the lens.
    fn solid_free(phys: &PhysWorld, feet: Vec3, eye: Vec3) -> usize {
        if eye.y < phys.ground(eye.x, eye.z) + 0.35 || eye.y < 0.35 { return 0 } let see = Self::parts(feet, eye).filter(|p| { let d = eye - *p; let l = d.length().max(1e-3); phys.raycast(*p, d / l, l + ROOM, |_| false).is_none() }).count();
        if see == PARTS.len() { let q = (eye - feet).cross(Vec3::Y).normalize_or(Vec3::X); if [q, -q, Vec3::Y, Vec3::NEG_Y].into_iter().any(|d| phys.raycast(eye, d, ROOM, |_| false).is_some()) { return see - 1 } } see
    }
    #[cfg(test)] fn find(feet: Vec3, from: Vec3, phys: &PhysWorld, crowns: &[Crown]) -> Stand { let mut s = Search::new(feet, from, phys, crowns, Sheer::default()); loop { if let Some(st) = s.step(phys, f32::MAX) { return st } } }
}
/// Glass of a mesh, as triangles. Taken while the meshes are still in memory: after the upload only names, bounds and collision shapes stay.
pub type Panes = Vec<(MeshId, Vec<[Vec3; 3]>)>;
pub fn panes(reg: &MeshRegistry) -> Panes {
    let glass = Mat::Glass as u8;
    reg.meshes.iter().enumerate().filter_map(|(i, m)| { let l = m.lods.first()?; if !l.verts.iter().any(|v| v.mat == glass) { return None }
        let t: Vec<[Vec3; 3]> = l.idx.chunks_exact(3).filter_map(|t| { let v = [l.verts.get(t[0] as usize)?, l.verts.get(t[1] as usize)?, l.verts.get(t[2] as usize)?]; v.iter().all(|v| v.mat == glass).then(|| v.map(|v| Vec3::from(v.pos))) }).collect();
        let (a, b) = t.iter().flatten().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p))); ((b - a).length() > 0.6).then_some((MeshId(i as u32), t)) }).collect()
}
/// What is drawn but stops nobody: panes, curtains, lamps, signs. Collision cannot tell that it stands in the picture.
#[derive(Clone, Copy)]
struct Loose { pos: Vec3, rot: Quat, scale: f32, min: Vec3, max: Vec3, /// place in the list of panes; `u32::MAX` = the whole box counts
    pane: u32 }
#[derive(Default)]
struct Sheer { tris: Vec<[Vec3; 3]>, boxes: Vec<Loose> }
impl Sheer {
    fn blocks(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        self.tris.iter().any(|t| { let (e, f) = (t[1] - t[0], t[2] - t[0]); let p = d.cross(f); let det = e.dot(p); if det.abs() < 1e-9 { return false } let s = a - t[0]; let u = s.dot(p) / det; let q = s.cross(e); let (v, w) = (d.dot(q) / det, f.dot(q) / det); u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&w) })
            || self.boxes.iter().any(|o| { let i = o.rot.inverse(); let (p, q) = (i * (a - o.pos) / o.scale, i * d / o.scale); let (mut lo, mut hi) = (0.0f32, 1.0f32); (0..3).all(|k| { if q[k].abs() < 1e-7 { return p[k] >= o.min[k] && p[k] <= o.max[k] } let (x, y) = ((o.min[k] - p[k]) / q[k], (o.max[k] - p[k]) / q[k]); lo = lo.max(x.min(y)); hi = hi.min(x.max(y)); lo <= hi }) })
    }
}
/// The hunt for that place, a slice of it per frame so that nobody feels it.
struct Search { feet: Vec3, sheer: Sheer, /// the best place that only looks through glass
    dim: Option<Vec3>, near: Vec<Crown>, all: Vec<(f32, Vec3)>, tried: usize, green: Option<(Vec<u32>, Vec3)>, best: (usize, Vec3), slowest: f32 }
impl Search {
    fn new(feet: Vec3, from: Vec3, phys: &PhysWorld, crowns: &[Crown], sheer: Sheer) -> Search {
        let near: Vec<Crown> = crowns.iter().copied().filter(|c| xz(c.0 - feet).length() < c.1 + 6.0).collect(); let sun = xz(crate::scene::SUN).normalize_or_zero(); let home = xz(from - feet).normalize_or_zero(); let mut all = Vec::with_capacity(24 * 24);
        for i in 0..24 { let az = i as f32 * std::f32::consts::TAU / 24.0; let dir = vec2(az.sin(), az.cos()); // open country behind the winner, the sun behind a shoulder, not too far from where the camera was
            let back = phys.raycast(feet + Vec3::Y * 1.3, vec3(-dir.x, 0.0, -dir.y), 9.0, |_| false).map_or(9.0, |h| h.t); let face = (dir.dot(sun) + 0.35).abs() * 0.7 + (1.0 - back / 9.0) * 0.6 + (1.0 - dir.dot(home)) * 0.12 + Self::crowded(phys, feet, dir) * 0.9;
            for d in [3.3f32, 4.0, 4.8, 2.7, 2.2, 1.75] { for h in [1.15f32, 1.75, 2.6, 3.5] { all.push((face + (d - 3.3).abs() * 0.45 + (h - 1.15) * 0.42, Stand::eye(feet, az, d, h))) } } }
        all.sort_by(|a, b| a.0.total_cmp(&b.0)); let best = (0, all[0].1); Search { feet, sheer, dim: None, near, all, tried: 0, green: None, best, slowest: 0.0 }
    }
    /// How much of the picture's edges a near wall or door frame would fill, 0..1. The right edge counts double: the page leaves that side open.
    fn crowded(phys: &PhysWorld, feet: Vec3, dir: Vec2) -> f32 {
        let (f, eye) = (-dir, feet + vec3(dir.x * 3.3, 1.5, dir.y * 3.3)); let right = vec2(-f.y, f.x);
        [(0.22f32, 2.0f32), (0.40, 2.0), (0.58, 2.0), (-0.25, 1.0), (-0.45, 1.0), (-0.62, 1.0)].iter().map(|&(a, w)| { let d = f * a.cos() + right * a.sin(); phys.raycast(eye, vec3(d.x, 0.0, d.y), 4.5, |_| false).map_or(0.0, |h| w * (1.0 - h.t / 4.5)) }).sum::<f32>() / 9.0
    }
    /// Look for at most `ms` milliseconds; None = not finished.
    fn step(&mut self, phys: &PhysWorld, ms: f32) -> Option<Stand> {
        let (t, feet) = (std::time::Instant::now(), self.feet); let mut found = None;
        while let Some(&(_, eye)) = self.all.get(self.tried) { if t.elapsed().as_secs_f32() * 1e3 > ms { self.slowest = self.slowest.max(t.elapsed().as_secs_f32() * 1e3); return None }
            self.tried += 1; let n = Stand::solid_free(phys, feet, eye); if n > self.best.0 { self.best = (n, eye) } if n < PARTS.len() { continue }
            if Stand::parts(feet, eye).any(|p| self.sheer.blocks(p, eye)) { if self.dim.is_none() { self.dim = Some(eye) } continue }
            // Plants first: they are cheap once those beside the line are left out; the dense look at walls only for a place that would be taken.
            let (a, d) = (feet + Vec3::Y * 0.9, eye - feet - Vec3::Y * 0.9); let beside = |c: &Crown| { let t = ((c.0 - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (a + d * t).distance(c.0) > c.1.max(c.2) + 1.2 };
            let hide: Vec<u32> = self.near.iter().filter(|c| !beside(c) && Stand::figure(feet, eye).any(|p| c.blocks(p, eye))).map(|c| c.3).collect();
            if self.green.as_ref().is_some_and(|g| hide.len() >= g.0.len()) || Stand::figure(feet, eye).any(|p| !phys.line_clear(p, eye, |_| false)) { continue }
            if hide.is_empty() { found = Some(eye); break } self.green = Some((hide, eye)) }
        self.slowest = self.slowest.max(t.elapsed().as_secs_f32() * 1e3); let tried = self.tried as u32;
        Some(match (found, self.green.take()) { (Some(pos), _) => Stand { pos, clear: true, hide: vec![], tried }, (_, Some((hide, pos))) => Stand { pos, clear: true, hide, tried }, _ => Stand { pos: self.dim.unwrap_or(self.best.1), clear: false, hide: vec![], tried } })
    }
}
/// Swing (radians) and closeness, mildest first.
const VIEWS: [(f32, f32); 15] = [(0.0, 1.0), (0.0, 0.62), (0.6, 1.0), (-0.6, 1.0), (0.6, 0.62), (-0.6, 0.62), (1.2, 1.0), (-1.2, 1.0), (1.2, 0.62), (-1.2, 0.62), (1.9, 0.9), (-1.9, 0.9), (2.6, 0.9), (-2.6, 0.9), (0.0, 0.42)];
impl Leaves {
    fn reset(&mut self) { self.who = None; self.crowns = None; self.near.clear() }
    /// Begin at the view as it is instead of jumping to the best one.
    fn from_here(&mut self, who: ActorId) { self.who = Some(who); self.next = 0.0; self.free = 0.0; self.want = VIEWS[0]; self.now = VIEWS[0]; self.pull = 0.0 }
    fn learn(&mut self, a: &Assets) {
        if self.crowns.is_some() { return }
        let mut all: Vec<Crown> = a.world.objects.iter().enumerate().filter_map(|(i, o)| { let b = a.reg.asset(o.mesh); let n = b.name.as_str(); let h = (b.max.y - b.min.y) * o.scale; let low = h < 3.0; if !(n.starts_with("nature/") || ["tree", "hedge"].iter().any(|x| n.contains(x))) || h < 0.7 || low && !["bush", "shrub", "hedge", "fern", "crop"].iter().any(|x| n.contains(x)) || ["rock", "cliff", "boulder", "stone", "log", "stump"].iter().any(|x| n.contains(x)) { return None }
            let r = 0.5 * (b.max.x - b.min.x).max(b.max.z - b.min.z) * o.scale; let (mid, half) = if low || n.contains("pine") { (0.5, 0.5) } else { (0.64, 0.38) }; Some(Crown(o.pos + Vec3::Y * (b.min.y * o.scale + h * mid), r, h * half, i as u32)) }).collect(); all.sort_by(|a, b| a.0.x.total_cmp(&b.0.x)); self.crops = all.iter().map(|c| c.3).filter(|i| a.reg.asset(a.world.objects[*i as usize].mesh).name.contains("crop")).collect(); self.crowns = Some(all);
        let glass: std::collections::HashMap<MeshId, u32> = a.panes.iter().enumerate().map(|(i, p)| (p.0, i as u32)).collect(); self.panes = a.panes.clone();
        self.reeds = a.world.objects.iter().enumerate().filter_map(|(i, o)| {
            let b = a.reg.asset(o.mesh); let (size, tall) = ((b.max - b.min) * o.scale, ["nature/reeds", "nature/grass_tall"].iter().any(|n| b.name.starts_with(n)));
            (tall && size.y > 0.7).then(|| Crown(o.pos + Vec3::Y * (b.min.y * o.scale + size.y * 0.5), size.x.max(size.z) * 0.5, size.y * 0.5, i as u32))
        }).collect();
        self.reeds.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        self.loose = a.world.objects.iter().filter_map(|o| { let pane = glass.get(&o.mesh).copied(); if pane.is_none() && o.solid { return None } let b = a.reg.asset(o.mesh); let size = (b.max - b.min) * o.scale; if pane.is_none() && (b.name.starts_with("nature/") || size.max_element() < 0.35 || size.y < 0.12) { return None } Some(Loose { pos: o.pos, rot: o.rot, scale: o.scale.max(1e-3), min: b.min, max: b.max, pane: pane.unwrap_or(u32::MAX) }) }).collect(); self.loose.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
    }
    /// Panes and hanging things near enough to come between the winner and a camera.
    fn sheer(&self, feet: Vec3) -> Sheer {
        const R: f32 = 11.0; let v = &self.loose; let (a, b) = (v.partition_point(|o| o.pos.x < feet.x - R), v.partition_point(|o| o.pos.x <= feet.x + R)); let mut s = Sheer::default();
        for o in v[a..b].iter().filter(|o| o.pos.distance_squared(feet) < R * R) { match self.panes.get(o.pane as usize) { Some((_, t)) => s.tris.extend(t.iter().map(|t| t.map(|p| o.pos + o.rot * (p * o.scale)))), None => s.boxes.push(*o) } }
        s.tris.retain(|t| t.iter().any(|p| p.distance_squared(feet) < 64.0)); s
    }
    fn view(live: Camera, head: Vec3, (yaw, near): (f32, f32)) -> Camera { let q = Quat::from_rotation_y(yaw); Camera { pos: head + q * ((live.pos - head) * near), rot: (q * live.rot).normalize(), ..live } }
    /// Does a crown stand between the two, or round the camera? A plant the person stands in does not count: it cannot be avoided from anywhere, and the
    /// renderer clears its leaves out of the way.
    fn hidden(crowns: &[Crown], head: Vec3, pos: Vec3) -> bool {
        crowns.iter().filter(|c| !c.holds(head)).any(|&Crown(c, r, h, _)| { let k = vec3(r + 0.5, h + 0.5, r + 0.5); let (a, b) = ((head - c) / k, (pos - c) / k); let d = b - a; let t = (-a.dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (a + d * t.max(0.25)).length_squared() < 1.0 || (a + d * t).length_squared() < 1.0 && t > 0.25 })
    }
    /// Where the lens comes to rest with this view: something solid on the way holds it nearer to the person.
    fn rest(live: Camera, head: Vec3, view: (f32, f32), phys: &PhysWorld) -> Vec3 {
        let out = Self::view(live, head, view).pos - head;
        let far = out.length().max(1e-3);
        let hit = phys.raycast(head, out / far, far + ROOM, |_| false);
        head + out / far * hit.map_or(far, |h| (h.t - ROOM).max(0.4))
    }
    /// A wall on one side, branches on the others: none of `VIEWS` is any good. Look all the way round, in small steps, for a place where the
    /// lens comes to rest outside the leaves. `now` is kept if it is such a place, so the view does not wander.
    fn gap(live: Camera, head: Vec3, near: &[Crown], phys: &PhysWorld, now: (f32, f32)) -> Option<(f32, f32)> {
        const STEPS: i32 = 14;
        const NEAREST: f32 = 1.0;
        let free = |v: &(f32, f32)| {
            let p = Self::rest(live, head, *v, phys);
            p.distance(head) >= NEAREST && !near.iter().any(|c| c.holds(p) && !c.holds(head))
        };
        let round = (0..=STEPS).flat_map(|i| [i, -i]).map(|i| i as f32 * std::f32::consts::PI / STEPS as f32);
        let all = round.flat_map(|yaw| [1.0, 0.8, 0.62, 0.5, 0.42].map(|close| (yaw, close)));
        std::iter::once(now).chain(all).find(free)
    }
    fn clear_view(&mut self, live: Camera, head: Vec3, who: ActorId, phys: &PhysWorld, dt: f32) -> Camera {
        let Some(all) = &self.crowns else { return live }; self.next -= dt; let fresh = self.who != Some(who); let snap = fresh || dt <= 0.0;
        // somebody running through a wood meets the next tree sooner than the next look round: then look at once
        let lost = Self::hidden(&self.near, head, Self::view(live, head, self.want).pos);
        if self.next <= 0.0 || snap || lost {
            self.who = Some(who); self.next = 0.25; self.near.clear(); self.near.extend(all.iter().filter(|c| c.0.distance_squared(head) < (c.1 + 11.0) * (c.1 + 11.0) && !self.crops.contains(&c.3))); let near = &self.near;
            let ok = |v: (f32, f32)| { let p = Self::view(live, head, v).pos; (v == VIEWS[0] || Travel::open(phys, head, p)) && !Self::hidden(near, head, p) };
            self.free = if ok(VIEWS[0]) { self.free + 0.25 } else { 0.0 };
            // Stay with a view that works; go home only when home has been clear for a while, so the picture does not swing to and fro.
            if fresh || self.free >= 1.0 || self.want == VIEWS[0] && self.free == 0.0 || self.want != VIEWS[0] && !ok(self.want) { self.want = if self.free > 0.0 { VIEWS[0] } else { // between two trees no line is quite free: then at least the lens stands clear, and the renderer opens the rest
                let fair = |v: &(f32, f32)| { let p = Self::view(live, head, *v).pos; (*v == VIEWS[0] || Travel::open(phys, head, p)) && !near.iter().any(|c| c.holds(p) && !c.holds(head)) };
                VIEWS.into_iter().find(|v| ok(*v)).or_else(|| VIEWS.into_iter().find(fair)).or_else(|| Self::gap(live, head, near, phys, self.want)).unwrap_or(VIEWS[14]) } }
        }
        if snap { self.now = self.want } else { let k = 1.0 - (if Self::hidden(&self.near, head, Self::view(live, head, self.now).pos) { -11.0 } else { -4.0 } * dt).exp(); self.now.0 += (self.want.0 - self.now.0) * k; self.now.1 += (self.want.1 - self.now.1) * k }
        if self.now.0.abs() < 1e-3 && (self.now.1 - 1.0).abs() < 1e-3 && self.pull < 1e-3 && !self.near.iter().any(|c| c.holds(live.pos) && !c.holds(head)) { return live }
        // On the way round something solid may stand there: come closer instead of passing through it.
        let mut c = Self::view(live, head, self.now); let d = c.pos - head; let l = d.length().max(1e-3); if let Some(h) = phys.raycast(head, d / l, l + ROOM, |_| false) { c.pos = head + d / l * (h.t - ROOM).max(0.4) }
        // Still among leaves (on the way round, or in a thicket without a free place): come closer, gently, but never into the person's neck.
        let in_leaves = |p: Vec3| self.near.iter().any(|k| k.holds(p) && !k.holds(head)); let out = c.pos - head; let far = out.length();
        let need = if in_leaves(c.pos) { (1..=12).map(|i| i as f32 * 0.05).take_while(|p| far * (1.0 - p) > 1.4).find(|p| !in_leaves(head + out * (1.0 - p))).unwrap_or(0.0) } else { 0.0 };
        self.pull = if snap { need } else { self.pull + (need - self.pull) * (1.0 - (-9.0 * dt).exp()) }; c.pos = head + out * (1.0 - self.pull); c
    }
}

/// The camera's way from one subject to the next: straight at them, slower the nearer it gets, then round to behind their shoulder, looking at them
/// all the way. If no way is free of walls it leans towards them and cuts.
struct Travel { from: Camera, t: f32, dur: f32, /// how far round (radians, signed: which side) and how high over the direct line; None = lean and cut
    way: Option<(f32, f32)>, planned: bool, at: Vec3, cuts: bool, /// foliage on the way
    near: Vec<Crown> }
/// Seconds for the half turn round the subject.
const ROUND: f32 = 0.95;
impl Travel {
    fn new(from: Camera) -> Travel { Travel { from, t: 0.0, dur: 0.45, way: None, planned: false, at: from.pos, cuts: false, near: vec![] } }
    /// Where the camera is at `t` 0..1, around `head`.
    fn pos(&self, to: Vec3, head: Vec3, (turn, lift): (f32, f32), t: f32) -> Vec3 {
        let (a, b) = (self.from.pos - head, to - head); let (ra, rb) = (xz(a).length().max(0.5), xz(b).length().max(0.5)); let k = smoothstep(0.0, 1.0, t);
        let g = smoothstep((1.0 - ROUND / self.dur).max(0.0), 1.0, t); let r = ra.powf(1.0 - k) * rb.powf(k); let az = a.x.atan2(a.z) + turn * g;
        head + vec3(az.sin() * r, lerp(a.y, b.y, k) + lift * (std::f32::consts::PI * k).sin(), az.cos() * r)
    }
    fn open(phys: &PhysWorld, a: Vec3, b: Vec3) -> bool { let s = (b - a).cross(Vec3::Y).normalize_or_zero() * ROOM; [Vec3::ZERO, Vec3::Y * ROOM, Vec3::Y * -ROOM, s, -s].into_iter().all(|o| phys.line_clear(a + o, b + o, |_| false)) }
    fn plan(&mut self, phys: &PhysWorld, crowns: &[Crown], to: Vec3, head: Vec3) {
        // Among leaves already: nothing on the way out is worth seeing, so cut at once.
        let (a, d) = (self.from.pos, to - self.from.pos); let (lo, hi) = (a.x.min(to.x) - 24.0, a.x.max(to.x) + 24.0); let i = crowns.partition_point(|c| c.0.x < lo);
        if d.length() < FAR { self.near = crowns[i..].iter().take_while(|c| c.0.x < hi).filter(|c| { let t = ((c.0 - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (a + d * t).distance_squared(c.0) < (c.1 + 20.0) * (c.1 + 20.0) }).copied().collect() }
        if self.near.iter().any(|c| c.holds(a)) { self.planned = true; self.t = 1.0; return }
        const N: usize = 18; let d = self.from.pos.distance(to); self.planned = true; self.dur = (0.95 + 0.17 * (d / 3.0).max(1.0).ln()).min(1.6);
        let (a, b) = (self.from.pos - head, to - head); let short = wrap_angle(b.x.atan2(b.z) - a.x.atan2(a.z)); let long = short - std::f32::consts::TAU.copysign(short);
        let clear = |w: (f32, f32)| { let mut a = self.from.pos; (1..=N).all(|i| { let b = self.pos(to, head, w, i as f32 / N as f32); let ok = !self.near.iter().any(|c| c.crossed(a, b)) && Self::open(phys, a, b); a = b; ok }) };
        // The long way round only when the short one is nearly as long: otherwise it is a spin.
        let ways = [Some(short), (short.abs() > 2.4).then_some(long)];
        let way = if d < FAR { [0.0, 1.5, 4.0, 9.0, 18.0].into_iter().flat_map(|l| ways.into_iter().flatten().map(move |w| (w, l))).find(|w| clear(*w)) } else { None };
        self.way = way; if way.is_none() { self.dur = 0.45 }
    }
    /// None = arrived (or cut): use the live view from now on.
    fn step(&mut self, phys: &PhysWorld, crowns: &[Crown], to: Camera, head: Vec3, dt: f32) -> Option<Camera> {
        if !self.planned { self.plan(phys, crowns, to.pos, head) } self.t += dt / self.dur.max(0.05); if self.t >= 1.0 { self.cuts = self.way.is_none(); return None }
        let from = self.from; let look = |p: Vec3| { let (y, q) = dir_to_yaw_pitch((head - p).normalize_or(from.fwd())); look_rot(y, q) };
        let Some(way) = self.way else {
            let k = self.t * self.t; let d = (head - from.pos).normalize_or(from.fwd()); let free = phys.raycast(from.pos, d, 14.0, |_| false).map_or(14.0, |h| (h.t - 1.0).max(0.0)); let free = (0..=14).map(|i| i as f32).take_while(|t| *t <= free && !self.near.iter().any(|c| c.holds(from.pos + d * *t))).last().unwrap_or(0.0); let pos = from.pos + d * free * 0.7 * k;
            return Some(Camera { pos, rot: from.rot.slerp(look(pos), smoothstep(0.0, 0.6, self.t)), fov_y: from.fov_y * (1.0 - 0.35 * k), near: from.near })
        };
        let t = self.t; let pos = self.pos(to.pos, head, way, t);
        // The subject moves while we do: if something got in between after all, cut instead of passing through it.
        if !phys.line_clear(self.at, pos, |_| false) || self.near.iter().any(|c| c.crossed(self.at, pos)) { self.cuts = true; return None } self.at = pos;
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
        for _ in 0..200 { let Some(c) = t.step(w, &[], b, head, 1.0 / 60.0) else { if !t.cuts { hit |= !w.line_clear(p.pos, b.pos, |_| false); far = far.max(p.pos.distance(b.pos)); turn = turn.max(p.rot.angle_between(b.rot)) } return (far, turn, hit, t.cuts) };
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
    #[test] fn never_inside_foliage() {
        let mut w = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); w.add(&Shape::boxy(vec3(0., 2., 0.), vec3(0.3, 4., 12.)), vec3(2.2, 0., 0.), Quat::IDENTITY, 1.0, Owner::Piece(1));
        let head = vec3(0.0, 1.4, 0.0); let live = cam(vec3(0.0, 2.4, 3.4), head); let tree = Crown(vec3(0.0, 3.4, 4.2), 2.6, 2.2, 0);
        let mut l = Leaves { crowns: Some(vec![tree]), ..Default::default() }; assert!(Leaves::hidden(&[tree], head, live.pos)); let mut c = live; for _ in 0..180 { c = l.clear_view(live, head, 3, &w, 1.0 / 60.0); assert!(w.line_clear(head, c.pos, |_| false), "through the wall") } assert!(!Leaves::hidden(&[tree], head, c.pos), "{:?}", l.now);
        // The tree is gone: the view comes home, without a jump.
        l.crowns = Some(vec![]); for _ in 0..360 { let n = l.clear_view(live, head, 3, &w, 1.0 / 60.0); assert!(n.pos.distance(c.pos) < 0.25); c = n } assert!(c.pos.distance(live.pos) < 0.02);
    }
    /// Up to three crowns stand between here and there: flown over or cut around, the lens never among leaves. Without the crowns the same moves go through them.
    #[test] fn the_flight_keeps_out_of_the_leaves() {
        let w = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); let mut rng = Rng::new(5); let mut old = 0;
        for _ in 0..300 { let g = |r: &mut Rng, h: f32| r.f() * 2.0 * h - h; let far = 6.0 + rng.f() * 60.0; let (a, b, head) = duel(vec3(g(&mut rng, 3.0), 0.0, -far)); let mut crowns: Vec<Crown> = (0..3).map(|i| Crown(a.pos.lerp(b.pos, 0.2 + rng.f() * 0.6) + vec3(g(&mut rng, 3.0), 1.0 + rng.f() * 2.0, 0.0), 1.2 + rng.f() * 2.0, 1.0 + rng.f() * 1.5, i)).filter(|c| !c.holds(a.pos) && !c.holds(b.pos)).collect(); crowns.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
            for (list, new) in [(&crowns[..], true), (&[][..], false)] { let mut t = Travel::new(a); let mut bad = false; while let Some(c) = t.step(&w, list, b, head, 1.0 / 60.0) { bad |= crowns.iter().any(|k| k.holds(c.pos) && !k.holds(a.pos)) } if new { assert!(!bad, "{far} {crowns:?}") } else { old += bad as u32 } } }
        assert!(old > 60, "the test does not test: {old}");
    }
    /// The real island, frame by frame as in a match: the player falls beside trees, the view flies to somebody at another tree, who then runs on. Counts pictures
    /// taken from among leaves that the camera could have avoided (not: the person stands in the plant, or in a field, whose crops duck).
    #[test] #[ignore] fn no_picture_from_inside_a_tree() {
        const DT: f32 = 1.0 / 60.0; const FALL: u32 = 78; const WATCH: u32 = 300;
        let (a, _) = crate::assets::load(&crate::cli::Opts::default(), &crate::paths::Paths::resolve(), &Default::default()).expect("assets");
        let sim = pal_sim::Sim::new(a.world.clone(), &a.reg, &pal_sim::SimConfig { seed: 11, bots: 1, ground_start: true }); let phys = &sim.phys;
        let mut l = Leaves::default(); l.learn(&a); let (all, crops) = (l.crowns.clone().unwrap(), l.crops.clone());
        let trees: Vec<Crown> = all.iter().copied().filter(|c| c.1 > 1.0 && !crops.contains(&c.3)).collect(); let mut rng = Rng::new(78);
        let spot = |rng: &mut Rng| loop { let c = trees[(rng.f() * trees.len() as f32) as usize % trees.len()].0; let (az, d) = (rng.f() * 6.283, 0.9 + rng.f() * 4.0); let q = vec2(c.x + az.sin() * d, c.z + az.cos() * d); let y = phys.ground(q.x, q.y); if y > 0.6 { break vec3(q.x, y, q.y) } };
        // the shoulder camera of a match, held off by walls only
        let shot = |feet: Vec3, yaw: f32| { let head = feet + Vec3::Y * 1.4; let d = Quat::from_rotation_y(yaw) * vec3(0.55, 0.45, 3.2); let l = d.length(); let far = phys.raycast(head, d / l, l + ROOM, |_| false).map_or(l, |h| (h.t - ROOM).max(0.4)); (cam(head + d / l * far, head), head) };
        let inside = |p: Vec3, head: Vec3| { let i = all.partition_point(|c| c.0.x < p.x - 14.0); all[i..].iter().take_while(|c| c.0.x < p.x + 14.0).any(|c| Crown(c.0, c.1 - 0.3, c.2 - 0.3, 0).holds(p) && !c.holds(head) && !crops.contains(&c.3)) };
        let (mut n, mut raw, mut fall, mut fly, mut watch, mut cuts, mut slow, mut longest) = (0, 0, 0, 0, 0, 0, 0.0f32, 0);
        for _ in 0..200 {
            let me = spot(&mut rng); let foe = loop { let f = spot(&mut rng); if f.distance(me) < 90.0 { break f } }; let (y0, y1) = (rng.f() * 6.283, rng.f() * 6.283); let mut last = shot(me, y0).0; l.from_here(0); let mut row = 0;
            for _ in 0..FALL { let (live, head) = shot(me, y0); last = l.clear_view(live, head, 0, phys, DT); let b = inside(last.pos, head); n += 1; raw += inside(live.pos, head) as u32; fall += b as u32; row = if b { row + 1 } else { 0 }; longest = longest.max(row) }
            let mut t = Some(Travel::new(last)); let run = Quat::from_rotation_y(y1) * vec3(0.0, 0.0, -6.5 * DT); let mut feet = foe; row = 0;
            for _ in 0..WATCH {
                feet += run; feet.y = phys.ground(feet.x, feet.z).max(0.0); let (live, head) = shot(feet, y1); let at = std::time::Instant::now(); let mut c = l.clear_view(live, head, 1, phys, DT);
                let flown = t.as_mut().and_then(|x| { let q = x.step(phys, &all, c, head, DT); if q.is_none() { cuts += x.cuts as u32 } q }); if let Some(q) = flown { c = q } else { t = None } slow = slow.max(at.elapsed().as_secs_f32() * 1e3);
                let b = inside(c.pos, head); n += 1; raw += inside(live.pos, head) as u32; if flown.is_some() { fly += b as u32 } else { watch += b as u32 } row = if b { row + 1 } else { 0 }; longest = longest.max(row)
            }
        }
        println!("{n} pictures: {raw} from among leaves without the rule; with it {fall} of the own fall, {fly} in flight, {watch} watching; longest stretch {longest} pictures; {cuts} of 200 moves cut; slowest {slow:.2} ms");
        assert!(fly == 0 && (fall + watch) * 100 < n, "{fall} {fly} {watch} of {n}"); assert!(longest < 45, "{longest} pictures in a row"); // limit: 0.75 s, the renderer clears the leaves meanwhile
    }
    /// Denser than the search itself: 7 x 19 lines over the whole figure, none may meet anything.
    fn seen(w: &PhysWorld, crowns: &[Crown], sheer: &Sheer, feet: Vec3, st: &Stand) -> f32 {
        let q = (st.pos - feet).cross(Vec3::Y).normalize(); let mut ok = 0; for i in 0..7 { for j in 0..19 { let (x, y) = ((i as f32 - 3.0) * 0.1, 0.12 + j as f32 * 0.092); let p = feet + q * x * if y > 1.5 { 0.4 } else { 1.0 } + Vec3::Y * y;
            if w.line_clear(p, st.pos, |_| false) && !sheer.blocks(p, st.pos) && !crowns.iter().any(|c| !st.hide.contains(&c.3) && c.blocks(p, st.pos)) { ok += 1 } } } ok as f32 / 133.0
    }
    #[test] fn winner_is_seen_in_a_box_and_in_a_thicket() {
        let mut w = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); for (x, z, sx, sz) in [(0.0, 2.5, 5.0, 0.2), (0.0, -2.5, 5.0, 0.2), (2.5, 0.0, 0.2, 5.0), (-2.5, 0.0, 0.2, 5.0)] { w.add(&Shape::boxy(vec3(0., 2., 0.), vec3(sx, 4., sz)), vec3(x, 0., z), Quat::IDENTITY, 1.0, Owner::Piece(1)); } w.add(&Shape::boxy(vec3(0., 4., 0.), vec3(5., 0.2, 5.)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Piece(2));
        for feet in [Vec3::ZERO, vec3(1.6, 0.0, 1.6), vec3(-2.0, 0.0, 0.0)] { let st = Stand::find(feet, vec3(0.5, 2.0, 1.0), &w, &[]); assert!(st.clear && seen(&w, &[], &Sheer::default(), feet, &st) == 1.0, "{feet} {st:?}"); assert!(st.pos.x.abs() < 2.4 && st.pos.z.abs() < 2.4) }
        let open = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); let ring: Vec<Crown> = (0..12).map(|i| { let a = i as f32 * 0.5236; Crown(vec3(a.sin() * 2.2, 0.9, a.cos() * 2.2), 0.8, 0.9, i) }).collect(); let st = Stand::find(Vec3::ZERO, vec3(0.0, 2.0, 3.0), &open, &ring); assert!(st.clear && seen(&open, &ring, &Sheer::default(), Vec3::ZERO, &st) == 1.0, "{st:?}");
    }
    /// The real island: woods, houses, built walls and anywhere. Slow (it loads the world), so: `cargo test -p pal_app -- --ignored hundred`
    #[test] #[ignore] fn winner_is_seen_in_a_hundred_places() {
        let (a, _) = crate::assets::load(&crate::cli::Opts::default(), &crate::paths::Paths::resolve(), &Default::default()).expect("assets"); let mut sim = pal_sim::Sim::new(a.world.clone(), &a.reg, &pal_sim::SimConfig { seed: 11, bots: 1, ground_start: true }); let mut l = Leaves::default(); l.learn(&a); let crowns = l.crowns.take().unwrap(); println!("{} meshes with glass, {} things without collision", l.panes.len(), l.loose.len()); let mut rng = Rng::new(77);
        let trees: Vec<&Crown> = crowns.iter().filter(|c| c.2 > 1.2).collect(); let mut n = [0usize; 4]; let (mut full, mut plants, mut worst, mut slow) = ([0usize; 4], 0, 1.0f32, 0.0f32); let quota = [30, 30, 20, 20]; let (mut guard, mut most, mut moved, mut farthest) = (0, 0, 0, 0.0f32);
        while n != quota && guard < 400_000 { guard += 1; let kind = (0..4).find(|k| n[*k] < quota[*k]).unwrap(); let g = |r: &mut Rng, h: f32| r.f() * 2.0 * h - h;
            let q = match kind { 0 => { let c = trees[(rng.f() * trees.len() as f32) as usize % trees.len()].0; let a = rng.f() * 6.283; let d = 1.0 + rng.f() * 2.0; vec2(c.x + a.sin() * d, c.z + a.cos() * d) } 1 => { let p = &a.world.pois[(rng.f() * a.world.pois.len() as f32) as usize % a.world.pois.len()]; p.pos + vec2(g(&mut rng, p.radius), g(&mut rng, p.radius)) } _ => vec2(g(&mut rng, 700.0), g(&mut rng, 700.0)) };
            let y = sim.phys.ground(q.x, q.y); if y < 0.6 { continue } let top = vec3(q.x, y + 1.3, q.y); let floor = sim.phys.raycast(top, Vec3::NEG_Y, 3.0, |_| false).map_or(y, |h| top.y - h.t); let feet = vec3(q.x, floor + 0.01, q.y);
            let mut hit = vec![]; sim.phys.capsule_contacts(feet + Vec3::Y * 0.45, feet + Vec3::Y * 1.45, 0.34, &mut hit, |_| false); if !hit.is_empty() { continue }
            let roof = sim.phys.raycast(feet + Vec3::Y * 1.7, Vec3::Y, 6.0, |_| false).is_some(); if kind == 1 && !roof || kind > 1 && roof { continue }
            let mut own = vec![]; if kind == 2 { let sides = 1 + n[2] % 4; for i in 0..sides { let (o, z) = ([vec3(0., 0., 2.4), vec3(2.4, 0., 0.), vec3(0., 0., -2.4), vec3(-2.4, 0., 0.)][i], if i % 2 == 0 { vec3(5., 4., 0.2) } else { vec3(0.2, 4., 5.) }); own.push(sim.phys.add(&Shape::boxy(vec3(0., 1.5, 0.), z), feet + o, Quat::IDENTITY, 1.0, Owner::Piece(9000 + i as u32))); } if sides == 4 { own.push(sim.phys.add(&Shape::boxy(vec3(0., 3.6, 0.), vec3(5., 0.2, 5.)), feet, Quat::IDENTITY, 1.0, Owner::Piece(9009))) } }
            let t = std::time::Instant::now(); let mut s = Search::new(feet, feet + vec3(0.4, 2.2, 3.4), &sim.phys, &crowns, l.sheer(feet)); slow = slow.max(t.elapsed().as_secs_f32() * 1e3); let mut frames = 1; let st = loop { if let Some(st) = s.step(&sim.phys, 1.5) { break st } frames += 1 }; slow = slow.max(s.slowest); most = most.max(frames); let near: Vec<Crown> = crowns.iter().copied().filter(|c| xz(c.0 - feet).length() < 14.0).collect(); let s = seen(&sim.phys, &near, &l.sheer(feet), feet, &st);
            // somebody who stands in a window has its glass before him from every side: there only the place outside is a picture, and that is what the player sees
            let mut hunt = podium::Hunt::new(feet, 1); if s < 1.0 { while !hunt.step(&sim.phys, &l, &a.world.water, 1.5) {} } let outside = if s < 1.0 { hunt.best() } else { None };
            if let Some(place) = &outside { moved += 1; farthest = farthest.max(place.middle.distance(feet)); println!("{} at {feet}: {:.0} % seen where he stands, so {:.0} m away outside", ["wood", "house", "built", "open"][kind], s * 100.0, place.middle.distance(feet)) }
            if s == 1.0 || outside.is_some() { full[kind] += 1 } else { println!("{} at {feet}: {:.0} % seen from {:.1} m, clear {}", ["wood", "house", "built", "open"][kind], s * 100.0, st.pos.distance(feet), st.clear) } worst = worst.min(s); plants += !st.hide.is_empty() as usize; n[kind] += 1; for id in own { sim.phys.remove(id) }
        }
        println!("fully seen: wood {}/{}, house {}/{}, built {}/{}, open {}/{}; old view alone {} of 100, the others outside, at most {farthest:.0} m away; plants taken out in {plants}; worst {:.0} %; longest slice {slow:.1} ms, at most {most} frames", full[0], n[0], full[1], n[1], full[2], n[2], full[3], n[3], 100 - moved, worst * 100.0); assert_eq!(n, quota); assert_eq!(full.iter().sum::<usize>(), 100);
        assert!(100 - moved >= 95, "old view alone"); // limit: 9 of 670 fail (24 Dec), 95 of 100 stands clear of chance, still used online and in vehicles, QA yes
        assert!(farthest <= 40.0, "no longer the place of the win"); // 3 to 24 m measured
    }
    /// A match on an empty plain, everybody 20 m apart, bots standing still.
    fn plain(team: TeamSize, own: usize, players: u32) -> (Match, Endings) {
        let mut r = MeshRegistry::new(); r.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]); let pois: Vec<Poi> = (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect();
        let w = WorldData { terrain: Terrain { hf: HeightField::flat(65, 32.0, 5.0), splat_a: vec![], splat_b: vec![], tint: vec![] }, objects: vec![], loot: vec![], pois: pois.clone(), water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, 5.0, 0.0) }; let a = Assets2 { reg: r.into(), world: w.into() };
        let plan = TeamPlan::new(team, own, players); let bots = plan.actors() as u32 - 1; let lineup = crate::connect::teams::Lineup { plan: plan.clone(), outfits: vec![] }; let mode = MatchMode { team, build: true };
        let mut m = Match::new(&a, MatchCfg { seed: 3, lineup, mode, skill: 0.5, start: Start::Ground, autoplay: false, outfit: 0, time_scale: 1.0, realtime: false, join: None });
        m.sim = pal_sim::Sim::with_mode(a.world.clone(), &a.reg, &pal_sim::SimConfig { seed: 3, bots, ground_start: true }, &plan, mode); m.extra = Default::default(); m.frozen_ai = true; m.sim.storm.active = false; m.sim.events.clear();
        for (i, a) in m.sim.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(vec3(i as f32 * 20.0, 5.0, 0.0), 0.0, MoveMode::Ground); a.mv.grounded = true } m.settle();
        let mut e = Endings::new(Path::new("."), false, &pois); e.begin(&m); e.leaves.crowns = Some(vec![]); (m, e)
    }
    /// The last one falls while the winner stands in a box of planks and a mate is far away: both are in the picture, side by side, outside.
    #[test] fn the_team_stands_together_outside_the_box() {
        let (mut m, mut e) = plain(TeamSize::Duo, 2, 4);
        let mut h = HudState::default();
        play(&mut m, &mut e, &mut h, 0.3);
        let at = m.me().mv.pos;
        for turn in 0..4 {
            let q = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
            m.sim.phys.add(&Shape::boxy(vec3(0.0, 2.0, 2.0), vec3(4.2, 4.0, 0.2)), at, q, 1.0, Owner::Piece(9000 + turn));
        }
        let mate = m.sim.actors.iter().find(|a| m.sim.mates(ME, a.id)).unwrap().id;
        for id in (0..m.sim.actors.len() as u32).filter(|id| *id != ME && *id != mate) { down(&mut m, id, 0) }
        play(&mut m, &mut e, &mut h, 5.0);
        let (a, b) = (m.sim.actors[0].mv.pos, m.sim.actors[mate as usize].mv.pos);
        assert!(a.distance(b) < 1.5 && a.distance(at) > 2.5, "{a} {b}");
        let eye = e.stand.as_ref().unwrap().pos;
        for p in [a, b] { assert!(m.sim.phys.line_clear(p + Vec3::Y * 1.5, eye, |_| false)) }
        let mate = &m.sim.actors[mate as usize];
        assert!(e.cheered && e.joined == 1 && (mate.action.kind == ActionKind::Celebrate || mate.gesture.now.is_some()));
        // the next match knows nothing of it
        e.begin(&m);
        assert!(!e.gathered && e.middle.is_none());
    }
    #[test]
    fn nothing_of_the_rival_stands_over_an_ending() {
        let (mut m, mut e) = plain(TeamSize::Solo, 1, 4);
        let mut h = HudState::default();
        let prompt = WorldPrompt { pos: Vec3::ZERO, key: "E".into(), title: "Charge Cell".into(), sub: String::new(), item: None, rarity: None, progress: 0.0 };
        let labels = |h: &mut HudState| { h.prompt = Some(prompt.clone()); h.progress = Some(("Reloading".into(), 0.9)) };
        labels(&mut h); e.fill(&mut h, Some(&m));
        assert!(h.prompt.is_some() && h.progress.is_some(), "while one plays they are needed");
        play(&mut m, &mut e, &mut h, 0.5); down(&mut m, ME, 1); play(&mut m, &mut e, &mut h, 0.5);
        labels(&mut h); e.fill(&mut h, Some(&m));
        assert!(h.ending.is_some() && h.prompt.is_none() && h.progress.is_none());
    }
    /// What the game does in a frame, as far as an ending needs it. Returns the page that opened.
    fn play(m: &mut Match, e: &mut Endings, h: &mut HudState, secs: f32) -> Option<Screen> {
        let mut input = Input::new(); let s = Settings::default(); let mut page = None;
        for _ in 0..(secs * 60.0).round() as u32 { let mut ev = vec![]; m.advance(1.0 / 60.0, &mut input, pal_input::Gate::None, &s, &mut ev); for x in &ev { e.event(x, m) } e.update(m, 1.0 / 60.0, false); let c = m.camera(1.0 / 60.0, &s, &|_, _| true); e.camera(c, m, 1.0 / 60.0); e.fill(h, Some(m)); page = page.or(e.page(Screen::Playing, m.won_for.is_some(), true, false)) } page
    }
    /// Whole matches on the real island as they are played: places count down without a gap or a double, alone and in teams, and at every elimination of a match
    /// alone the place is one more than the number still standing.
    #[test] #[ignore] fn places_agree_in_real_matches() {
        let (a, _) = crate::assets::load(&crate::cli::Opts::default(), &crate::paths::Paths::resolve(), &Default::default()).expect("assets");
        for (seed, team) in [(21, TeamSize::Solo), (22, TeamSize::Solo), (23, TeamSize::Squad), (24, TeamSize::Duo)] {
            let plan = TeamPlan::new(team, team.people(), team.most_players().min(50)); let teams = plan.teams() as u32; let lineup = crate::connect::teams::Lineup { plan: plan.clone(), outfits: vec![] };
            let mut m = Match::new(&Assets2::from(&a), MatchCfg { seed, lineup, mode: MatchMode { team, build: true }, skill: 0.5, start: Start::Transport, autoplay: true, outfit: 0, time_scale: 1.0, realtime: false, join: None });
            let (mut input, s, mut seen) = (Input::new(), Settings::default(), 0);
            while m.sim.phase != pal_sim::Phase::Over && m.sim.time < 60.0 * 25.0 { let mut ev = vec![]; m.advance(1.0 / 30.0, &mut input, pal_input::Gate::None, &s, &mut ev);
                let out: Vec<ActorId> = ev.iter().filter_map(|e| if let GameEvent::Eliminated { actor, .. } = e { Some(*actor) } else { None }).collect();
                if team == TeamSize::Solo { for (k, id) in out.iter().rev().enumerate() { assert_eq!(m.sim.actors[*id as usize].place as usize, m.sim.alive() + 1 + k, "seed {seed} actor {id}") } } seen += out.len() }
            let mut places: Vec<u32> = (0..teams).map(|t| { let own: Vec<u32> = m.sim.actors.iter().filter(|a| plan.team(a.id) == Some(t)).map(|a| a.place).collect(); assert!(own.iter().all(|p| *p == own[0]), "one team, one place: {own:?}"); own[0] }).collect(); places.sort();
            println!("seed {seed} {team:?}: {seen} eliminations in {:.0} s, places 1 to {}", m.sim.time, places.len()); assert_eq!(places, (1..=teams).collect::<Vec<_>>(), "seed {seed} {team:?}");
        }
    }
    fn down(m: &mut Match, id: ActorId, by: ActorId) { assert!(m.sim.harm(id, Some(by), 1000.0, Vec3::ZERO, Some(ItemKind::Smg), true), "{id}") }
    #[test] fn out_alone_waits_for_the_team() {
        let (mut m, mut e) = plain(TeamSize::Squad, 4, 48); m.sim.downs = false; let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); down(&mut m, ME, 9);
        // a mate lives: nothing is paid, no page opens by itself, and the view goes to the nearest mate, not to the opponent
        assert_eq!(play(&mut m, &mut e, &mut h, 12.0), None); let x = h.ending.clone().unwrap(); assert!(e.profile.watching() && !x.can_continue && !x.won); assert_eq!((x.teams, x.teams_left, x.mates, m.view_of), (12, 12, 3, 1)); assert!(x.age - x.late < 0.05);
        down(&mut m, 1, 9); play(&mut m, &mut e, &mut h, 4.0); assert_eq!((m.view_of, h.ending.as_ref().map(|e| e.mates)), (2, Some(2)), "the next mate");
        // three teams fall first, then the last of mine: place 9 of 12, and only now the page
        for id in 4..16 { down(&mut m, id, 20) } down(&mut m, 2, 20); down(&mut m, 3, 20); assert_eq!(play(&mut m, &mut e, &mut h, 0.9), None); let x = h.ending.clone().unwrap(); assert_eq!((m.me().place, x.mates, x.teams_left, x.can_continue), (9, 0, 8, false)); assert!((x.age - x.late - 0.9).abs() < 0.05, "{} {}", x.age, x.late);
        let l = e.ledger.clone().expect("paid once the place is known"); assert_eq!((l.lines[0].to_string().as_str(), l.lines[0].marks), ("Finished 9th of 12 teams", pal_profile::placement(33, 48))); assert_eq!(play(&mut m, &mut e, &mut h, 6.0), Some(Screen::Defeat)); assert!(h.ending.as_ref().unwrap().can_continue);
    }
    #[test] fn out_and_the_team_wins() {
        let (mut m, mut e) = plain(TeamSize::Duo, 2, 8); m.sim.downs = false; let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); down(&mut m, ME, 5); play(&mut m, &mut e, &mut h, 5.0); for id in 2..8 { down(&mut m, id, 1) }
        play(&mut m, &mut e, &mut h, 0.1); let x = h.ending.clone().unwrap(); assert!(x.won && x.age < 0.2 && x.late == 0.0 && x.mates == 0 && x.teams == 4, "{x:?}"); assert!(m.won_for.is_some());
        let l = e.ledger.clone().unwrap(); assert_eq!((l.result.ending, l.result.place, l.lines[0].to_string().as_str()), (pal_profile::Fate::Won, 1, "Last team standing")); assert!(!e.route.stops.iter().any(|s| matches!(s.0, RouteStop::Won)), "the player's own way ended earlier");
        // the mate stands for the picture and turns to the camera
        play(&mut m, &mut e, &mut h, 4.0); assert!(m.staged && m.view_of == 1 && e.stand.is_some() && e.cheered); let st = e.stand.as_ref().unwrap(); assert!(st.clear); let d = st.pos - m.sim.actors[1].mv.pos; let (yaw, _) = dir_to_yaw_pitch(vec3(d.x, 0.0, d.z).normalize()); assert!(wrap_angle(yaw + 0.22 - m.sim.actors[1].mv.yaw).abs() < 0.1); assert_eq!(play(&mut m, &mut e, &mut h, 5.0), Some(Screen::Victory));
    }
    /// With people going down: on the ground there is no ending, out of the last strength there is, and it names who brought the player down.
    #[test] fn down_is_no_ending_and_out_is() {
        let (mut m, mut e) = plain(TeamSize::Squad, 4, 48); m.sim.downs = true; let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); down(&mut m, ME, 9);
        assert_eq!(play(&mut m, &mut e, &mut h, 5.0), None); assert!(h.ending.is_none() && m.dead_for.is_none() && m.view_of == ME && e.profile.watching());
        down(&mut m, ME, 20); play(&mut m, &mut e, &mut h, 1.0); let x = h.ending.clone().expect("now he is out"); assert_eq!((x.won, x.mates, x.can_continue), (false, 3, false)); assert_eq!(e.blow.as_ref().and_then(|b| b.by), Some(9));
    }
    /// The team wins while the player lies on the ground: he stands in the winners' picture, and so does a mate who lay there.
    #[test] fn whoever_lies_there_when_the_team_wins_stands_in_the_picture() {
        for fallen in [ME, 1] {
            let (mut m, mut e) = plain(TeamSize::Duo, 2, 8); m.sim.downs = true; let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); down(&mut m, fallen, 5); play(&mut m, &mut e, &mut h, 3.0);
            assert!(m.sim.actors[fallen as usize].down.is_some() && h.ending.is_none()); for id in 2..8 { m.sim.harm(id, Some(1 - fallen), 1000.0, Vec3::ZERO, Some(ItemKind::Smg), true); }
            play(&mut m, &mut e, &mut h, 5.0); let x = h.ending.clone().unwrap(); assert!(x.won && m.staged && m.view_of == ME && e.stand.is_some() && e.cheered);
            assert!(m.sim.actors[..2].iter().all(|a| a.stands() && !a.mv.auto_crouch && a.place == 1), "{fallen}: both on their feet"); assert_eq!(e.ledger.as_ref().unwrap().result.place, 1);
        }
    }
    #[test] fn leaving_a_team_that_plays_on_pays_by_the_teams_left() {
        let (mut m, mut e) = plain(TeamSize::Trio, 3, 48); m.sim.downs = false; let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); down(&mut m, ME, 9); for id in 3..9 { down(&mut m, id, 20) } play(&mut m, &mut e, &mut h, 2.0); assert!(e.profile.watching()); e.leave(&m); let r = e.profile.results().next().unwrap().clone(); assert_eq!((r.place, r.team, e.profile.wins()), (14, TeamSize::Trio, 0));
    }
    /// A match alone, out and won: the times and the lines of before there were teams.
    #[test] fn alone_nothing_waits() {
        let (mut m, mut e) = plain(TeamSize::Solo, 1, 10); let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); down(&mut m, ME, 3); play(&mut m, &mut e, &mut h, 0.75); assert!(e.profile.watching()); play(&mut m, &mut e, &mut h, 0.1); assert_eq!(e.ledger.as_ref().unwrap().lines[0].to_string(), "Finished 10th of 10"); let x = h.ending.clone().unwrap(); assert_eq!((x.teams, x.teams_left, x.mates, x.late), (0, 0, 0, 0.0)); play(&mut m, &mut e, &mut h, 0.6); assert_eq!(m.view_of, 3, "to whoever did it"); assert!(h.ending.as_ref().unwrap().can_continue);
        let (mut m, mut e) = plain(TeamSize::Solo, 1, 4); let mut h = HudState::default(); play(&mut m, &mut e, &mut h, 0.5); for id in 1..4 { down(&mut m, id, 0) } h.in_storm = true; play(&mut m, &mut e, &mut h, 4.0); assert!(!h.in_storm, "won inside the Squall: no edge around the winner"); assert!(m.staged && m.view_of == ME && e.cheered && e.route.stops.iter().any(|s| matches!(s.0, RouteStop::Won))); assert_eq!(e.ledger.as_ref().unwrap().lines[0].to_string(), "Last one standing");
    }
    #[test] fn very_far_cuts() { let w = PhysWorld::new(HeightField::flat(257, 4.0, 0.0)); let (a, b, h) = duel(vec3(0.0, 0.0, -300.0)); assert!(run(&w, a, b, h).3) }
}
