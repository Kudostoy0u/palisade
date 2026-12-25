//! The game without a window: screens, match lifecycle, event routing and per-frame assembly. Hosts feed it input and draw `scene`.
use pal_input::{aim, rumble_for, Act, Device, Gate, Input, Rumble, Using};
use crate::{transition::*, assets::*, cli::*, config::*, hud::*, lobby::*, paths::Paths, play::*, scene::*, soundscape::*};
use pal_audio::{Audio, Listener};
use pal_core::{scene::*, *};
use pal_fx::Fx;
use pal_ui::Ui;
use std::sync::mpsc::TryRecvError;

mod actions;
mod interface;
mod picture;
mod simulate;
mod theatre;

/// What the host measured about the previous frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct FrameIn { pub dt: f32, pub size: Vec2, pub scale: f32, pub gpu_ms: f32, pub fps: f32, pub realtime: bool }
#[derive(Clone, Copy, Default, Debug)]
pub struct Timing { pub posed: u32, pub ai_ms: f32, pub sim_ms: f32, pub anim_ms: f32, pub scene_ms: f32, pub fx_ms: f32, pub ui_ms: f32, pub total_ms: f32, pub ticks: u32 }

pub struct Game {
    theatre: theatre::Theatre, /// settings pages, sound marks and captions
    pub options: crate::connect::options::Options,
    pub ending: crate::ending::Endings, pub cfg: Config, paths: Paths, pub opts: Opts, pub assets: Assets, pub(crate) ui: Ui, fx: Fx, /// None when muted: no output device is opened
    ui_sounds: crate::connect::ui_sounds::UiSounds, pub(crate) audio: Option<Audio>, pub screen: Screen, back: Screen, pub m: Option<Match>, pub(crate) stage: Stage, feel: crate::feel::Feel, pub track: HudTrack, pub(crate) lobby: Lobby, /// the new lobby: its state, and its scene while it is switched on
    pub(crate) front: crate::connect::lobby::Front, /// hints of the first matches
    pub(crate) guide: crate::connect::guide::Guide, told_unsaved: bool, pub(crate) hall: Option<crate::hall::Hall>, sound: Soundscape,
    pub scene: FrameScene, hud: HudState, /// (object, visible) changes for the renderer, drained by the host
    pub cmds: Vec<(u32, bool)>, /// a match ended: every world object is back
    pub show_all: bool, starting: Option<crate::next_match::Built>, upcoming: crate::next_match::NextMatch, pub quit: bool, /// ask the host to flip fullscreen
    pub toggle_fullscreen: bool, pub want_shot: bool, time: f32, events: Vec<GameEvent>, pub last_cam: Camera, seed_n: u64, pub timing: Timing, pub matches_played: u32, pub show_perf: bool, pub pace: crate::pace::Pace, pub over_t: f32, veil: Veil, fly: Fly, /// what happens once the veil is shut
    next: Option<Next>, ready: Option<Box<Match>>, /// scripts can take clean pictures
    pub no_hud: bool, /// how the latest frame was made, as the renderer says
    pub drawn: Option<crate::gfx::InUse>, dismissed: bool, pub error: Option<String>, cut: bool, /// automation may hold a screen that the flow would leave
    pub pinned: bool, /// scripted camera for screenshots
    pub cam_override: Option<Camera>, scripted: bool, /// the device the prompts show
    using: Option<Using>, /// controller vibration, drained by the host
    pub rumbles: Vec<Rumble>, vision: Vision, /// the window is the one being used
    pub focused: bool, /// party and friends
    pub social: crate::connect::social::Social, /// the match on a server to enter next
    going: Option<crate::connect::online::Join>,
    /// pictures of the loading screen, see pictures.rs
    pictures: crate::pictures::Pictures,
}
enum Next { Match, Menu, View(ActorId) }
/// Beyond this a flying camera would be a blur: dip instead.
const FLY_MAX: f32 = 130.0;
impl Game {
    /// Scripts and headless runs want states now, not after a fade.
    fn instant(&self) -> bool { self.opts.no_window || self.opts.script.is_some() }
    /// Leave the current picture behind the veil, then do `n`.
    fn request(&mut self, n: Next, input: &mut Input) { if self.instant() { self.perform(n, input) } else if self.next.is_none() { self.next = Some(n); self.veil.close() } }
    fn perform(&mut self, n: Next, input: &mut Input) {
        match n { Next::Match => self.start_match(input), Next::Menu => { self.upcoming.forget(); self.retire_match(); self.go(Screen::Menu, input) } Next::View(id) => if let Some(m) = &mut self.m { m.set_view(id); m.cut = true } }
    }
    fn transitions(&mut self, dt: f32, input: &mut Input) {
        self.veil.update(dt);
        if self.veil.shut() { if let Some(n) = self.next.take() { self.perform(n, input) } else if let Some(m) = self.ready.take() { self.begin(*m, input) } self.veil.open() }
        let Some(id) = self.m.as_mut().and_then(|m| m.want_view.take()) else { return }; let from = self.last_cam; let Some(m) = &mut self.m else { return }; let Some(to) = m.sim.actors.get(id as usize) else { return }; let d = to.mv.pos.distance(from.pos);
        if d < FLY_MAX && !self.opts.no_window { m.set_view(id); self.fly.start(from, d) } else { self.request(Next::View(id), input) }
    }
    fn begin(&mut self, mut m: Match, input: &mut Input) { m.playback=self.theatre.pending.take();
        let own=m.playback.as_ref().map_or_else(||if self.opts.skill_fixed(){m.cfg.skill}else{self.cfg.prefs.base.skill},|r|r.own);
        if m.cfg.join.is_none() { crate::connect::first_matches::keep_mates(&mut m, own) } if let Some(me) = m.sim.actors.get_mut(ME as usize) { me.wear = m.playback.as_ref().and_then(|r|r.wear).unwrap_or_else(||crate::connect::wardrobe::wear(&self.cfg)) } if m.cfg.join.is_none() { crate::connect::colours::dress_bots(&mut m.sim.actors, m.cfg.lineup.outfits.len(), m.cfg.seed) } self.stage = Stage::new(m.sim.actors.len()); m.extra.begin(&mut self.cmds); self.options.new_match(); if m.playback.is_none(){
            self.ending.begin(&m);
            if self.should_record() {
                if m.net.is_none() {
                    if let Some(p)=crate::reels::destination(&self.paths.support,false){
                        m.record=crate::reels::Journal::create(&p,&m,own).map_err(|e|crate::warn!("replay","{e}")).ok();
                    }
                }
                crate::reels::trim(&self.paths.support);
            }
        } self.m = Some(m); self.cut = true; self.go(Screen::Playing, input) }
    pub fn new(opts: Opts, mut cfg: Config, paths: Paths, assets: Assets, mut ui: Ui, fx: Fx) -> Game {
        if let Some(mode) = opts.mode { cfg.mode = mode }
        if !crate::connect::home::TEAMS { cfg.mode.team = pal_core::TeamSize::Solo }
        ui.set_pois(&assets.world.pois); ui.build = crate::version::line(); ui.moments = true; ui.keys = keys(&Input::with(cfg.prefs.clone())); ui.outfit = cfg.outfit as usize; ui.outfit_names = pal_character::OUTFIT_NAMES.iter().take(pal_character::OUTFITS_READY).map(|s| s.to_string()).collect();
        let (lobby, sound) = (Lobby::new(&assets), Soundscape::new(&assets)); let seed_n = opts.seed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1));
        let loud = !opts.mute && !opts.no_window; let tape = opts.sound.is_some() && opts.no_window;
        let ending = crate::ending::Endings::new(&paths.support, !(opts.autoplay || opts.script.is_some() || opts.bench.is_some() || opts.shot.is_some()), &assets.world.pois);
        let keep = std::env::var_os("PALISADE_HOME").is_some() || !(opts.autoplay || opts.script.is_some() || opts.bench.is_some() || opts.shot.is_some()); let social = if let Some(scene) = &opts.friends_demo { crate::connect::social::Social::rehearsal(opts.name.as_deref(), scene) } else { crate::connect::social::Social::new(opts.lobby.clone(), opts.name.as_deref(), opts.line, keep.then(|| paths.support.join("friends.cfg"))) };
        let pictures = crate::pictures::Pictures::new(&paths, opts.no_window || opts.script.is_some());
        let front = crate::connect::lobby::Front::new(); let hall = front.on.then(|| { let (spot, yaw) = lobby.ground(); crate::hall::Hall::new(&assets, spot, yaw) });
        let mut guide = crate::connect::guide::Guide::new(&paths.support, opts.person()); guide.first = crate::connect::first_matches::FirstMatches::new(&paths.support, opts.person() && opts.seed.is_none(), ending.matches());
        ui.media[0] = 0;
        if let Ok(bytes) = std::fs::read(paths.support.join("locker.media")) {
            if bytes.len() == 2 && bytes[0] < 4 && bytes[1] < 4 { ui.media.copy_from_slice(&bytes); }
        }
        let kept = crate::paths::can_write(&paths.support); if let Err(e) = &kept { crate::warn!("paths", "nothing can be saved: {e}") }
        ui.note = kept.err().map(|e| pal_ui::Note::not_saved(crate::paths::is_full(&e))).or_else(|| crate::crash::take_last().map(|f| pal_ui::Note::after_crash(&f.display().to_string())));
        // the sounds of places stand at real spots of this island
        let audio = if tape { Some(Audio::offline()) } else { loud.then(Audio::new) }.map(|mut a| { a.survey(&assets.world, &assets.reg); a });
        Game { theatre: Default::default(), front, hall, guide, told_unsaved: false, pictures, social, going: None, vision: Vision::Normal, focused: true, options: Default::default(), ui_sounds: Default::default(), ending, cfg, paths, assets, ui, fx, audio, screen: Screen::Menu, back: Screen::Menu, m: None, stage: Stage::new(0), feel: Default::default(), track: HudTrack::default(), lobby, sound, scene: FrameScene::default(), hud: HudState::default(), cmds: vec![], show_all: false, starting: None, upcoming: Default::default(), quit: false,
            toggle_fullscreen: false, want_shot: false, scripted: false, time: 0.0, events: vec![], last_cam: Camera::default(), seed_n, timing: Timing::default(), matches_played: 0, pace: Default::default(), show_perf: false, over_t: 0.0, veil: Veil::default(), fly: Fly::default(), next: None, ready: None, no_hud: false, drawn: None, dismissed: false, error: None, cut: true, pinned: false, cam_override: None, using: None, rumbles: vec![], opts }
    }
    /// Once a frame, before drawing: the loading screen gets its pictures.
    pub fn serve_pictures(&mut self, r: &mut crate::gfx::Renderer) {
        if self.ui.media_changed {
            self.ui.media_changed = false;
            if let Err(e) = crate::paths::write_atomic(&self.paths.support.join("locker.media"), &self.ui.media) { crate::warn!("locker", "media: {e}") }
        }
        if let Some(audio) = &self.audio { audio.bank().lobby_choice.store(self.ui.media[0] as usize, std::sync::atomic::Ordering::Relaxed); }
        self.pictures.serve(&mut self.ui, r, self.screen == Screen::Loading);
    }
    pub fn wants_cursor_lock(&self) -> bool { self.screen == Screen::Playing && self.m.is_some() }
    pub fn automated(&self) -> bool { self.opts.automated() }
    pub fn go(&mut self, s: Screen, input: &mut Input) { if s != self.screen { crate::info!("flow", "{:?} -> {s:?}", self.screen); self.screen = s; input.in_menu = s != Screen::Playing; input.drop_edges() } }

    /// Start the match that was prepared behind the results, or build one on a background thread; the loading screen shows until it is ready.
    pub fn start_match(&mut self, input: &mut Input) {
        if self.starting.is_some() { return }
        self.theatre.open=false;
        let mut cfg = self.next_cfg(); self.going = None;
        if self.should_record(){
            if let Some(j)=&mut cfg.join {
                if matches!(j.replay,crate::connect::replay::Replay::No) {
                    if let Some(p)=crate::reels::destination(&self.paths.support,true){j.replay=crate::connect::replay::Replay::Keep(p);}
                }
            }
        } let prepared = self.upcoming.take(&cfg); self.retire_match(); self.seed_n = self.seed_n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let built = match prepared {
            Some(b) => match b.try_recv() { Ok(Ok(m)) => return self.begin(m, input), Ok(Err(e)) => { self.error = Some(e); return self.go(Screen::Menu, input) } Err(_) => Ok(b) },
            None => crate::next_match::build(Assets2::from(&self.assets), cfg) };
        match built { Ok(b) => { self.starting = Some(b); self.go(Screen::Loading, input) } Err(e) => self.error = Some(format!("Could not start the match: {e}")) }
    }
    /// The match that "play" would start now.
    fn next_cfg(&self) -> MatchCfg {
        // the player's own choice, unless the command line or a test says otherwise
        let (b, auto) = (&self.cfg.prefs.base, self.automated()); let bots = if auto || self.opts.bots_given { self.opts.bots } else { b.players.max(2) as u32 - 1 }; let join = self.going.clone().or_else(|| self.opts.join.clone());
        // weaker opponents for a newcomer, never against other people
        let skill = if self.opts.skill_fixed() { self.opts.skill } else if join.is_some() { b.skill } else { self.guide.first.skill(b.skill) };
        let lineup = crate::connect::teams::Lineup::new(&crate::connect::home::view(&self.cfg), bots + 1);
        MatchCfg { seed: self.seed_n, lineup, mode: self.cfg.mode, skill, start: self.opts.start.clone(), autoplay: self.opts.autoplay, outfit: self.cfg.outfit, time_scale: self.opts.time_scale, realtime: !self.opts.no_window, join }
    }
    /// Drop everything belonging to the current match and put the island back as it was.
    fn retire_match(&mut self) {
        if let Some(m) = &mut self.m {
            m.record=None; if let Some(n)=&mut m.net {n.finish_recording()}
            if m.playback.is_none(){ self.ending.leave(m); self.guide.leave() }
        }
        self.feel = Default::default();
        self.cmds.clear(); self.show_all = true;
        self.fly = Fly::default(); self.fx.clear(); self.track = HudTrack::default(); self.stage = Stage::new(0); self.over_t = 0.0; self.dismissed = false; self.cut = true; self.events.clear();
        // Tearing down a few hundred thousand small allocations is slow: not on the frame thread.
        if let Some(m) = self.m.take() { self.matches_played += 1; crate::info!("match", "ended: place {} kills {} time {:.0}s dropped ticks {} memory {:.0} MB", m.me().place, m.me().kills, m.sim.time, m.dropped_ticks, crate::threads::rss_mb()); let _ = std::thread::Builder::new().name("match-drop".into()).spawn(move || drop(m)); }
    }
    pub fn poll_start(&mut self, block: bool, input: &mut Input) {
        let Some(rx) = &self.starting else { return };
        let r = if block { rx.recv().map_err(|_| TryRecvError::Disconnected) } else { rx.try_recv() };
        match r {
            Ok(Ok(m)) => { self.starting = None; if block || self.instant() { self.begin(m, input) } else { self.ready = Some(Box::new(m)); self.veil.close() } }
            Ok(Err(e)) => { self.starting = None; self.theatre.pending=None; crate::error!("match", "match failed to start: {e}"); self.social.failed(&e); self.error = Some(e); self.go(Screen::Menu, input) }
            Err(TryRecvError::Disconnected) => { self.starting = None; self.theatre.pending=None;self.error = Some("match builder stopped".into()); self.go(Screen::Menu, input) }
            Err(TryRecvError::Empty) => {}
        }
    }
    /// On Home, while nothing lies over the figure and nobody writes a name or a code.
    fn gestures_at_home(&self) -> bool {
        let clear = self.hall.is_none() || self.front.page() == LobbyPage::Play && !self.social.is_open();
        self.screen == Screen::Menu && clear && !self.social.typing()
    }
    fn leave_settings(&mut self, input: &mut Input) { self.options.close(&mut self.cfg.prefs, input); self.ui.keys = keys(input); self.save(); let b = self.back; self.go(b, input) }
    pub fn save(&mut self) {
        if self.automated() && !self.opts.as_player { return }
        if let Err(e) = self.cfg.try_save(&self.paths.settings()) { if !std::mem::replace(&mut self.told_unsaved, true) { self.ui.note = Some(pal_ui::Note::not_saved(crate::paths::is_full(&e))) } }
    }

    /// Advance by one rendered frame and rebuild `scene`.
    pub fn frame(&mut self, input: &mut Input, f: FrameIn) {
        let t0 = std::time::Instant::now(); self.timing = Timing::default(); self.time += f.dt; self.poll_start(false, input); let free = !self.theatre.open && self.m.is_none() && self.starting.is_none() && self.next.is_none(); self.social.choice = self.cfg.mode; if let Some(j) = self.social.tick(f.dt, self.cfg.outfit, free) { self.going = Some(j); self.request(Next::Match, input) } if self.screen == Screen::Menu { self.front.hear(self.social.view()) } self.transitions(f.dt, input); self.hotkeys(f.dt, input);
        if let Some(a) = self.ending.keys(input, self.screen) { self.ui_action(a, input) }
        if self.screen != Screen::Playing && self.screen != Screen::Map && self.screen != Screen::Inventory { input.take_look(); }
        let running = self.simulate(input, f);
        let cam = self.picture(input, f, running);
        self.interface(input, f, cam);
        self.hear(f, cam);
        input.end_frame(); self.timing.total_ms = ms(t0);
    }
    /// Defeat and victory timing, and hands-free restarts under automation.
    fn outcome(&mut self, dt: f32, input: &mut Input) {
        let Some(m) = &self.m else { return }; if self.pinned || m.playback.is_some() { return }
        if matches!(self.screen, Screen::Defeat | Screen::Victory) && !self.automated() && self.upcoming.due(dt) { let cfg = self.next_cfg(); if cfg.join.is_none() && !self.social.live() { self.upcoming.prepare(Assets2::from(&self.assets), cfg) } } // never one on a server
        let (won, dead, decided) = (m.won_for, m.dead_for, m.decided_for.is_some_and(|t| t > 10.0)); let live = matches!(self.screen, Screen::Playing | Screen::Map | Screen::Inventory);
        let _ = (dead, live); let auto = self.automated(); if let Some(p) = self.ending.page(self.screen, won.is_some(), auto, self.dismissed) { self.go(p, input) }
        if self.opts.match_run.is_some() { if decided { self.quit = true } else if self.screen == Screen::Defeat { self.dismissed = true; self.go(Screen::Playing, input) } return }
        if self.opts.autoplay && matches!(self.screen, Screen::Victory | Screen::Defeat) { self.over_t += dt; if self.over_t > 4.0 && (decided || self.opts.bench.is_some() || !self.opts.no_window) { self.over_t = 0.0; self.request(Next::Match, input) } }
    }
    pub fn scroll_ui(&mut self, lines: f32) { self.ui.scroll(lines) }
    pub fn set_safe_area(&mut self, s: Option<[f32; 4]>) { self.ui.set_safe_area(s) }
    /// The textures of what the player wears, in full. Cheap when nothing changed.
    pub fn dress_in_full(&mut self, r: &mut crate::gfx::Renderer) {
        use crate::connect::{closet, wardrobe};
        let wear = wardrobe::wear(&self.cfg);
        let mut worn = self.assets.ids.racks.worn(self.cfg.outfit, &wear);
        let flier = crate::wings::Flier { choice: wear.glider, outfit: self.cfg.outfit, bot: None, canvas: self.ending.canvas_chosen() };
        worn.extend(closet::glider(&self.assets.wings, &self.assets.reg, flier));
        self.assets.closet.show(&worn, &self.assets.reg, r);
    }
    /// Hand the chosen graphics quality to the renderer and the effects. Cheap when nothing changed.
    pub fn show_quality(&mut self, r: &mut crate::gfx::Renderer) { self.drawn = r.in_use(); let mut t = self.cfg.prefs.base.quality.tuning();
        if self.opts.performance {
            t.shadow_taps = 4;
            t.shadow_res = 1024;
            t.ao = [1, 4];
            t.glow = false;
            t.blades = t.blades.min(0.7);
        }
        r.set_quality(&t); self.fx.set_detail(t.particles) }
    /// Focus lost: pause a human's game.
    pub fn focus_lost(&mut self, input: &mut Input) { input.release_all(); if let Some(r)=self.m.as_mut().and_then(|m|m.playback.as_mut()){r.target=0;r.paused=true;return} if !self.automated() && matches!(self.screen, Screen::Playing | Screen::Map | Screen::Inventory) { self.go(Screen::Paused, input) } }
    /// Back to a fresh title screen between scripted scenarios.
    pub fn reset(&mut self, input: &mut Input) { *input = Input::new(); self.pinned = false; self.no_hud = false; self.cam_override = None; self.starting = None; self.ready = None; self.next = None; self.veil.clear(); self.seed_n = self.opts.seed.unwrap_or(1); self.upcoming.forget(); self.retire_match(); self.go(Screen::Menu, input) }
    pub fn retire(&mut self) { self.retire_match() }
}
/// Colours of the interface to exchange for a kind of colour vision: the opponents' and the Squall's coral, health, shield and the five rarities.
pub(crate) fn recolour(v: Vision) -> Vec<([u8; 3], [u8; 3])> {
    if v == Vision::Normal { return vec![] } let (a, b) = (pal_input::palette::palette(Vision::Normal), pal_input::palette::palette(v)); let mut o = vec![(a.enemy, b.enemy), (a.health, b.health), (a.shield, b.shield)]; o.extend([2, 3].map(|i| (a.mates[i], b.mates[i])));
    for i in 0..5 { o.push((a.rarity[i], b.rarity[i])) } o
}
/// Where a sound comes from, for events worth testing for walls in between.
fn source(e: &GameEvent, local: ActorId) -> Option<Vec3> {
    use GameEvent::*;
    match *e { Shot { actor, muzzle: pos, .. } | Footstep { actor, pos, .. } | ReloadStart { actor, pos, .. } | ConsumeStart { actor, pos, .. } | Swap { actor, pos, .. } | Land { actor, pos, .. } | Jump { actor, pos } | GrenadeThrown { actor, pos, .. } if actor != local => Some(pos), Explosion { pos, .. } | ChestOpened { pos } => Some(pos), _ => None }
}
fn ms(t: std::time::Instant) -> f32 { t.elapsed().as_secs_f32() * 1e3 }
#[cfg(test)]
#[path = "play_button_tests.rs"]
mod play_button;
