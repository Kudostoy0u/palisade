//! The game without a window: screens, match lifecycle, event routing and per-frame assembly. Hosts feed it input and draw `scene`.
use pal_input::{aim, rumble_for, Act, Device, Gate, Input, Rumble, Using};
use crate::{transition::*, assets::*, cli::*, config::*, hud::*, lobby::*, paths::Paths, play::*, scene::*, soundscape::*};
use pal_audio::{Audio, Listener};
use pal_core::{scene::*, *};
use pal_fx::Fx;
use pal_ui::Ui;
use std::sync::mpsc::TryRecvError;

/// What the host measured about the previous frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct FrameIn { pub dt: f32, pub size: Vec2, pub scale: f32, pub gpu_ms: f32, pub fps: f32, pub realtime: bool }
#[derive(Clone, Copy, Default, Debug)]
pub struct Timing { pub posed: u32, pub ai_ms: f32, pub sim_ms: f32, pub anim_ms: f32, pub scene_ms: f32, pub fx_ms: f32, pub ui_ms: f32, pub total_ms: f32, pub ticks: u32 }

pub struct Game { /// settings pages, sound marks and captions
    pub options: crate::connect::options::Options,
    pub ending: crate::ending::Endings, pub cfg: Config, paths: Paths, pub opts: Opts, pub assets: Assets, ui: Ui, fx: Fx, /// None when muted: no output device is opened
    pub(crate) audio: Option<Audio>, pub screen: Screen, back: Screen, pub m: Option<Match>, pub(crate) stage: Stage, feel: crate::feel::Feel, pub track: HudTrack, pub(crate) lobby: Lobby, /// the new lobby: its state, and its scene while it is switched on
    pub(crate) front: crate::connect::lobby::Front, pub(crate) hall: Option<crate::hall::Hall>, sound: Soundscape,
    pub scene: FrameScene, hud: HudState, /// (object, visible) changes for the renderer, drained by the host
    pub cmds: Vec<(u32, bool)>, /// a match ended: every world object is back
    pub show_all: bool, starting: Option<crate::next_match::Built>, upcoming: crate::next_match::NextMatch, pub quit: bool, /// ask the host to flip fullscreen
    pub toggle_fullscreen: bool, pub want_shot: bool, time: f32, events: Vec<GameEvent>, pub last_cam: Camera, seed_n: u64, pub timing: Timing, pub matches_played: u32, pub show_perf: bool, pub pace: crate::pace::Pace, pub over_t: f32, veil: Veil, fly: Fly, /// what happens once the veil is shut
    next: Option<Next>, ready: Option<Box<Match>>, /// scripts can take clean pictures
    pub no_hud: bool, dismissed: bool, pub error: Option<String>, cut: bool, /// automation may hold a screen that the flow would leave
    pub pinned: bool, /// scripted camera for screenshots
    pub cam_override: Option<Camera>, scripted: bool, /// the device the prompts show
    using: Option<Using>, /// controller vibration, drained by the host
    pub rumbles: Vec<Rumble>, vision: Vision, /// the window is the one being used
    pub focused: bool,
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
    fn begin(&mut self, m: Match, input: &mut Input) { self.stage = Stage::new(m.sim.actors.len()); m.extra.begin(&mut self.cmds); self.options.new_match(); self.ending.begin(&m); self.m = Some(m); self.cut = true; self.go(Screen::Playing, input) }
    pub fn new(opts: Opts, mut cfg: Config, paths: Paths, assets: Assets, mut ui: Ui, fx: Fx) -> Game {
        if let Some(mode) = opts.mode { cfg.mode = mode }
        if !crate::connect::home::TEAMS { cfg.mode.team = pal_core::TeamSize::Solo }
        ui.set_pois(&assets.world.pois); ui.build = crate::assets::preview_name().unwrap_or_default(); ui.moments = true; ui.keys = keys(&Input::with(cfg.prefs.clone())); ui.outfit = cfg.outfit as usize; ui.outfit_names = pal_character::OUTFIT_NAMES.iter().take(pal_character::OUTFITS_READY).map(|s| s.to_string()).collect();
        let (lobby, sound) = (Lobby::new(&assets), Soundscape::new(&assets)); let seed_n = opts.seed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1));
        let loud = !opts.mute && !opts.no_window; let tape = opts.sound.is_some() && opts.no_window;
        let ending = crate::ending::Endings::new(&paths.support, !(opts.autoplay || opts.script.is_some() || opts.bench.is_some() || opts.shot.is_some()), &assets.world.pois);
        let pictures = crate::pictures::Pictures::new(&paths, opts.no_window || opts.script.is_some());
        let front = crate::connect::lobby::Front::new(); let hall = front.on.then(|| { let (spot, yaw) = lobby.ground(); crate::hall::Hall::new(&assets, spot, yaw) });
        Game { front, hall, pictures, vision: Vision::Normal, focused: true, options: Default::default(), ending, cfg, paths, assets, ui, fx, audio: if tape { Some(Audio::offline()) } else { loud.then(Audio::new) }, screen: Screen::Menu, back: Screen::Menu, m: None, stage: Stage::new(0), feel: Default::default(), track: HudTrack::default(), lobby, sound, scene: FrameScene::default(), hud: HudState::default(), cmds: vec![], show_all: false, starting: None, upcoming: Default::default(), quit: false,
            toggle_fullscreen: false, want_shot: false, scripted: false, time: 0.0, events: vec![], last_cam: Camera::default(), seed_n, timing: Timing::default(), matches_played: 0, pace: Default::default(), show_perf: false, over_t: 0.0, veil: Veil::default(), fly: Fly::default(), next: None, ready: None, no_hud: false, dismissed: false, error: None, cut: true, pinned: false, cam_override: None, using: None, rumbles: vec![], opts }
    }
    /// Once a frame, before drawing: the loading screen gets its pictures.
    pub fn serve_pictures(&mut self, r: &mut crate::gfx::Renderer) {
        self.pictures.serve(&mut self.ui, r, self.screen == Screen::Loading);
    }
    pub fn wants_cursor_lock(&self) -> bool { self.screen == Screen::Playing && self.m.is_some() }
    pub fn automated(&self) -> bool { self.opts.autoplay || self.opts.script.is_some() || self.opts.bench.is_some() || self.opts.shot.is_some() }
    pub fn go(&mut self, s: Screen, input: &mut Input) { if s != self.screen { crate::info!("flow", "{:?} -> {s:?}", self.screen); self.screen = s; input.in_menu = s != Screen::Playing; input.drop_edges() } }

    /// Start the match that was prepared behind the results, or build one on a background thread; the loading screen shows until it is ready.
    pub fn start_match(&mut self, input: &mut Input) {
        if self.starting.is_some() { return }
        let cfg = self.next_cfg(); let prepared = self.upcoming.take(&cfg); self.retire_match(); self.seed_n = self.seed_n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let built = match prepared {
            Some(b) => match b.try_recv() { Ok(Ok(m)) => return self.begin(m, input), Ok(Err(e)) => { self.error = Some(e); return self.go(Screen::Menu, input) } Err(_) => Ok(b) },
            None => crate::next_match::build(Assets2::from(&self.assets), cfg) };
        match built { Ok(b) => { self.starting = Some(b); self.go(Screen::Loading, input) } Err(e) => self.error = Some(format!("Could not start the match: {e}")) }
    }
    /// The match that "play" would start now.
    fn next_cfg(&self) -> MatchCfg {
        // the player's own choice, unless the command line or a test says otherwise
        let (b, auto) = (&self.cfg.prefs.base, self.automated()); let bots = if auto || self.opts.bots_given { self.opts.bots } else { b.players.max(2) as u32 - 1 }; let skill = if auto || self.opts.skill_given { self.opts.skill } else { b.skill };
        let lineup = crate::connect::teams::Lineup::new(&crate::connect::home::view(&self.cfg), bots + 1);
        MatchCfg { seed: self.seed_n, lineup, mode: self.cfg.mode, skill, start: self.opts.start.clone(), autoplay: self.opts.autoplay, outfit: self.cfg.outfit, time_scale: self.opts.time_scale, realtime: !self.opts.no_window }
    }
    /// Drop everything belonging to the current match and put the island back as it was.
    fn retire_match(&mut self) {
        if let Some(m) = &self.m { self.ending.leave(m) }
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
            Ok(Err(e)) => { self.starting = None; crate::error!("match", "match failed to start: {e}"); self.error = Some(e); self.go(Screen::Menu, input) }
            Err(TryRecvError::Disconnected) => { self.starting = None; self.error = Some("match builder stopped".into()); self.go(Screen::Menu, input) }
            Err(TryRecvError::Empty) => {}
        }
    }
    fn hotkeys(&mut self, dt: f32, input: &mut Input) {
        input.configure(&self.cfg.prefs); input.in_menu = self.screen != Screen::Playing; let nav = input.menu(dt);
        if self.using != Some(input.using()) { self.using = Some(input.using()); self.ui.keys = keys(input) }
        self.ui.minimap_rotate = self.cfg.prefs.base.minimap_turns; self.ui.minimap_range = self.cfg.prefs.base.minimap_range;
        if self.vision != self.cfg.prefs.base.vision { self.vision = self.cfg.prefs.base.vision; self.ui.recolour = recolour(self.vision) }
        if input.hit(Act::Perf) { self.show_perf = !self.show_perf } if input.hit(Act::Fullscreen) { self.toggle_fullscreen = true } if input.hit(Act::Screenshot) { self.want_shot = true }
        let (menu, map, inv) = (input.hit(Act::Menu) || nav.back, input.hit(Act::Map), input.hit(Act::Inventory));
        match self.screen {
            Screen::Playing => { let dead = self.m.as_ref().is_some_and(|m| m.dead_for.is_some());
                if menu { self.go(Screen::Paused, input) } else if map { self.go(Screen::Map, input) } else if inv && !dead { self.go(Screen::Inventory, input) }
                else if dead { if let Some(m) = &mut self.m { if input.hit(Act::Fire) { m.cycle_spectate(1) } else if input.hit(Act::Ads) { m.cycle_spectate(-1) } } } }
            Screen::Paused => if menu { self.go(Screen::Playing, input) }, Screen::Map => if menu || map { self.go(Screen::Playing, input) }, Screen::Inventory => if menu || inv { self.go(Screen::Playing, input) },
            Screen::Settings => { self.options.listen(&mut self.cfg.prefs, input); self.options.update(dt, self.hud.fps, self.hud.gpu_ms, &mut self.cfg.prefs); if nav.tab != 0 { self.options.turn(nav.tab as i32, &mut self.cfg.prefs, input) }
                if nav.alt { if let Some((id, slot)) = self.ui.option_focus() { let a = if id >= 1000 { OptAction::Clear(id, slot) } else { OptAction::Reset(id) }; self.ui_action(UiAction::Opt(a), input) } }
                if menu && !self.options.close(&mut self.cfg.prefs, input) { self.leave_settings(input) } } Screen::Defeat => if menu { self.dismissed = true; self.go(Screen::Playing, input) },
            Screen::Menu if self.front.on => {
                let page = if menu { self.ui.lobby_back() } else if nav.tab != 0 { self.ui.lobby_step(nav.tab.signum() as i8) } else { None };
                if let Some(act) = page { self.ui_action(act, input) }
            }
            _ => {}
        }
        if self.screen == Screen::Loading && nav.accept { self.ui.next_tip() }
        if matches!(self.screen, Screen::Settings | Screen::Map) && nav.scroll != 0.0 { self.ui.scroll(nav.scroll * dt * 14.0) }
        if !matches!(self.screen, Screen::Playing | Screen::Loading) && input.capturing().is_none() { use pal_ui::Nav; for (on, n) in [(nav.nav.x < 0, Nav::Left), (nav.nav.x > 0, Nav::Right), (nav.nav.y < 0, Nav::Up), (nav.nav.y > 0, Nav::Down), (nav.accept, Nav::Accept)] { if on { self.ui.nav(n) } } }
    }
    fn leave_settings(&mut self, input: &mut Input) { self.options.close(&mut self.cfg.prefs, input); self.ui.keys = keys(input); self.save(); let b = self.back; self.go(b, input) }
    pub fn save(&self) { if !self.automated() { self.cfg.save(&self.paths.settings()) } }

    /// Advance by one rendered frame and rebuild `scene`.
    pub fn frame(&mut self, input: &mut Input, f: FrameIn) {
        let t0 = std::time::Instant::now(); self.timing = Timing::default(); self.time += f.dt; self.poll_start(false, input); self.transitions(f.dt, input); self.hotkeys(f.dt, input);
        if let Some(a) = self.ending.keys(input, self.screen) { self.ui_action(a, input) }
        if self.screen != Screen::Playing && self.screen != Screen::Map && self.screen != Screen::Inventory { input.take_look(); }
        // --- simulate ---
        let gate = match self.screen { Screen::Playing => Gate::Full, Screen::Map | Screen::Inventory => Gate::MoveOnly, _ => Gate::None };
        let running = !matches!(self.screen, Screen::Paused | Screen::Loading) && !(self.screen == Screen::Settings && self.back == Screen::Paused);
        if let Some(m) = &mut self.m {
            if self.screen == Screen::Playing { let slow = if m.live_view() && input.using().device() == Device::Pad && input.stick_turn() != Vec2::ZERO { let c = &self.last_cam; let (yaw, pitch) = math::dir_to_yaw_pitch(c.fwd());
                    let t: Vec<aim::Target> = m.sim.actors.iter().filter(|a| a.alive && a.id != ME && a.mv.mode != MoveMode::Transport && a.mv.pos.distance_squared(c.pos) < aim::RANGE * aim::RANGE).map(|a| aim::Target { feet: a.mv.pos, height: if a.mv.crouch { 1.25 } else { 1.8 }, radius: 0.4 }).collect();
                    aim::slowdown(&aim::AimView { eye: c.pos, yaw, pitch, fov_y: c.fov_y }, input.stick_turn(), &t, input.prefs().pad.aim_help, |a, b| m.sim.phys.line_clear(a, b, |_| false)) } else { 1.0 };
                let d = input.look(f.dt, &m.look_cx(slow)); m.look(d) } else { input.take_look(); }
            if running {
                m.advance(f.dt, input, gate, &self.cfg.prefs.base, &mut self.events); self.timing.ai_ms = m.cost.ai_ms; self.timing.sim_ms = m.cost.sim_ms; self.timing.ticks = m.cost.ticks;
                let pad = input.using().device() == Device::Pad; let local = m.view_of; let cam = self.last_cam; let mut rays = 10; let hear = self.cfg.prefs.base.sound_ring || self.cfg.prefs.base.captions;
                // The squall reports each bite twice (StormDamage and an ownerless Damage); only the first makes a sound.
                let blasts: Vec<Vec3> = self.events.iter().filter_map(|e| if let GameEvent::Explosion { pos, .. } = e { Some(*pos) } else { None }).collect();
                let stormed: Vec<ActorId> = self.events.iter().filter_map(|e| if let GameEvent::StormDamage { actor } = e { Some(*actor) } else { None }).collect();
                for mut e in self.events.drain(..) { self.stage.refine(&mut e, &self.assets); if self.stage.owns_step(&e) { continue } self.stage.event(&e, &mut self.cmds); if let GameEvent::TransportStart = e { self.stage.depart(&m.sim, &mut self.cmds); self.fx.clear() } self.track.event(&e, m); self.ending.event(&e, m); if let GameEvent::Living(l) = &e { self.fx.living(l, &cam) } if pad { self.rumbles.extend(rumble_for(&e, local, m.viewed().mv.pos)) } self.feel.event(&e, m, &mut self.stage); if let Some((s, c)) = self.stage.fragments(&e, &blasts, m, &self.assets) { self.fx.shatter(&s, &c, &cam) } else if !crate::connect::watch::veiled(m, &e) { self.fx.event(&e, &cam, local) } if let (GameEvent::ChestOpened { pos }, Some(a)) = (&e, &mut self.audio) {
                        // What jumped out is lying (or still flying) right beside it: the best of it decides the sound.
                        if let Some(r) = m.sim.pickups.iter().filter(|p| p.pos.distance_squared(*pos) < 9.0 && !p.stack.item.is_ammo_or_res()).map(|p| p.stack.rarity).max_by_key(|r| *r as u8) { a.chest_rarity(*pos, r) }
                    }
                    let twice = matches!(e, GameEvent::Damage { target, by: None, .. } if stormed.contains(&target)); let occ = if rays > 0 && (hear || self.audio.is_some()) { source(&e, local).filter(|p| p.distance_squared(cam.pos) < 8100.0).map_or(0.0, |p| { rays -= 1; if m.sim.phys.line_clear(cam.pos, p + Vec3::Y * 0.3, |_| false) { 0.0 } else { 0.8 } }) } else { 0.0 }; if hear { self.options.heard(&e, local, cam.pos, occ) } if let Some(a) = self.audio.as_mut().filter(|_| !twice) { a.event_occluded(&e, local, occ) } }
                if let Some(a) = &mut self.audio { self.feel.bodies(m, &mut |i, what, p| a.body(i, what, p, local)) }
                self.track.update(m, f.dt * m.cfg.time_scale.min(4.0)); self.ending.update(m, f.dt, self.cfg.prefs.base.reduced_motion);
            }
        }
        self.outcome(f.dt, input);
        // --- picture ---
        let t1 = std::time::Instant::now(); let s = &mut self.scene; let aspect = f.size.x / f.size.y.max(1.0);
        s.instances.clear(); s.skinned.clear(); s.bones.clear(); s.prev_bones.clear(); s.particles.clear(); s.decals.clear(); s.lights.clear(); s.storm = None; s.time = self.time; s.dt = f.dt; s.hurt = 0.0; s.heal = 0.0; s.scope = 0.0; s.clear = 0.0; s.saturation_loss = 0.0; s.blow = [0.0; 4]; s.cut = std::mem::take(&mut self.cut);
        let vdt = if running { f.dt } else { 0.0 };
        if let Some(m) = &mut self.m {
            if std::mem::take(&mut m.cut) { s.cut = true; m.rig.snap() }
            let mut cam = m.camera(vdt, &self.cfg.prefs.base, &|eye, head| self.ending.clear(eye, head)); cam = self.ending.camera(cam, m, vdt); self.cmds.extend(self.ending.hide().map(|i| (i, false))); if let Some((feet, cam)) = self.ending.victory() { self.fx.victory(feet, cam) } s.cut |= m.rig.cut && !self.fly.active() && !self.ending.travelling(); s.cut |= self.ending.take_cut(); if self.fly.active() { cam = self.fly.apply(cam, f.dt) } m.rig_view = self.cam_override.is_none() && !self.fly.active() && !self.ending.travelling(); if let Some(c) = self.cam_override { cam = c }
            // a scripted camera that appears, ends or jumps: the renderer must drop its history, once
            let (on, l) = (self.cam_override.is_some(), &self.last_cam); s.cut |= on != self.scripted || on && (l.pos.distance(cam.pos) > 1.0 || l.rot.angle_between(cam.rot) > 0.35); self.scripted = on;
            s.cam = cam; self.stage.canvas = self.ending.glider(); self.stage.build(m, &self.assets, &cam, aspect, vdt, self.time, &mut self.fx, s, &mut self.cmds); self.ending.dress(&self.assets, aspect, s); let body = m.rig_view.then(|| m.viewed().mv.pos); let own = m.live_view() && m.me().alive; if let Some(l) = &mut m.extra.sandbox { l.hands(&m.sim, &self.stage); if own { l.own(&m.sim, ME, m.yaw, m.pitch, s) } } m.extra.draw(&m.sim, &self.assets.world, &self.assets.reg, body, vdt, m.alpha, &cam, aspect, &self.stage.shaking, &mut self.fx, s, &mut self.cmds);
            let a = m.viewed(); s.hurt = self.track.hurt * 0.45; s.heal = self.track.heal; s.scope = m.rig.scope; s.clear = self.ending.reach(&cam, m).unwrap_or(m.rig.reach()); s.open = if m.rig.indoor { m.rig.open() } else { 0.0 }; s.saturation_loss = if !m.me().alive && m.view_of == ME { 0.0 } else { math::remap(a.health, 5.0, 35.0, 0.45, 0.0) };
            for (actor, pos, surface, loud) in self.stage.steps.drain(..) { let e = GameEvent::Footstep { actor, pos, surface, loud }; self.fx.event(&e, &cam, m.view_of); if self.cfg.prefs.base.sound_ring || self.cfg.prefs.base.captions { self.options.heard(&e, m.view_of, cam.pos, 0.0) } if let Some(a) = &mut self.audio { a.event(&e, m.view_of) } }
            self.fx.set_biome(Some(self.sound.biome(cam.pos))); let t2 = std::time::Instant::now(); let phys = &m.sim.phys; self.fx.update_with(vdt * m.cfg.time_scale.min(4.0), self.time, &|x, z| phys.ground(x, z), &|a, b| phys.line_clear(a, b, |_| false), s); self.timing.fx_ms = ms(t2);
        } else {
            let mouse = if f.size.x > 0.0 { (input.mouse / f.size * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE) } else { Vec2::ZERO }; let hf = &self.assets.world.terrain.hf;
            self.front.tick(f.dt);
            if let Some(hall) = &mut self.hall {
                let (guests, aspect) = (self.front.guests(), f.size.x / f.size.y.max(1.0));
                let (backdrop, part) = (self.hud.lobby.locker.backdrop, self.hud.lobby.locker.part);
                let wish = crate::hall::Wish { page: self.front.page(), part, outfit: self.cfg.outfit, backdrop, guests: &guests, pointer: mouse, aspect };
                s.cam = hall.draw(&self.assets, &wish, f.dt, self.time, s);
            } else {
            self.lobby.places.show(crate::connect::home::view(&self.cfg).places); self.lobby.aside = if self.screen == Screen::Settings { ((2.3 - f.size.x / f.size.y.max(1.0)) / 0.7).clamp(0.0, 1.0) } else { 0.0 }; s.cam = self.lobby.build(&self.assets, self.cfg.outfit, mouse, f.dt, self.time, s);
            }
            self.fx.update(f.dt, self.time, &|x, z| hf.height(x, z), s);
        }
        let cam = s.cam; self.last_cam = cam; self.timing.anim_ms = self.stage.anim_ms; self.timing.posed = self.stage.posed; self.timing.scene_ms = ms(t1) - self.timing.fx_ms - self.timing.anim_ms;
        // --- interface ---
        let t3 = std::time::Instant::now(); let h = &mut self.hud; h.screen = self.screen; h.size = f.size; h.scale = f.scale; h.time = self.time; h.dt = f.dt; h.fps = f.fps; h.gpu_ms = f.gpu_ms; h.show_perf = self.show_perf; h.frames = self.pace.stats; h.cam = cam; h.settings = self.cfg.prefs.base; h.mouse = input.mouse; h.mouse_down = input.ui_down; h.mouse_clicked = input.ui_clicked;
        if self.screen == Screen::Playing { h.mouse_down = false; h.mouse_clicked = false }
        if self.screen == Screen::Loading { h.loading = ("Boarding the Courier".into(), (h.loading.1 + f.dt * 0.6).min(0.95)) } else { h.loading.1 = 0.0 }
        if let Some(m) = &self.m { self.track.fill(h, m, &cam, input); self.scene.blow = crate::blows::Blows::light(&h.blows) } self.options.hud(&self.cfg.prefs.base, &cam, f.dt, h); if self.screen == Screen::Settings { h.options = self.options.view(&self.cfg.prefs, input) }
        self.ending.fill(h, self.m.as_ref());
        h.team = self.m.as_ref().map_or_else(Vec::new, |m| m.cfg.lineup.mates(crate::play::ME, &m.sim.actors, |i| m.pose(i).pos));
        if self.m.is_none() { h.home = self.front.home(&self.cfg); self.lobby.places.mark(&mut h.home.places) }
        h.social = if self.screen == Screen::Menu { self.front.social() } else { Default::default() };
        if let Some(hall) = self.hall.as_ref().filter(|_| self.m.is_none()) {
            h.lobby = self.front.view(&self.cfg, &h.home);
            self.ending.lobby(&mut h.lobby, &h.social.name);
            hall.mark(&self.front.guests(), &mut h.lobby.discs);
        }
        if let Some(g) = self.m.as_ref().and_then(crate::connect::scope::view) { self.ui.glass = g }
        let acts = self.ui.frame(h, &mut self.scene.ui); if self.no_hud { self.scene.ui.verts.clear(); self.scene.ui.cmds.clear() } self.veil.draw(f.size, &mut self.scene.ui); self.timing.ui_ms = ms(t3);
        self.ending.beats(self.ui.take_ending()); if let Some(a) = &mut self.audio { for x in self.ending.sounds() { a.ui_sound(x) } }
        if let Some(s) = &mut self.audio { s.screen(self.screen); for a in &acts { s.ui_action(a) } } for a in acts { self.ui_action(a, input) }
        // --- sound ---
        let hear = self.m.is_some() && (self.cfg.prefs.base.sound_ring || self.cfg.prefs.base.captions); let heard = (hear || self.audio.is_some()).then(|| match &self.m { Some(m) => self.sound.sample(m, &self.assets, &cam, f.dt), None => self.sound.menu() });
        if let (true, Some((_, amb))) = (hear, &heard) { self.options.hum(&amb.chests, cam.pos); if let Some((m, l)) = self.m.as_ref().and_then(|m| Some((m, m.extra.vehicle.as_ref()?))) { self.options.engines(&l.v.snapshots, l.v.aboard(m.view_of), cam.pos) } }
        if let (Some(audio), Some((mood, amb))) = (&mut self.audio, heard) {
            let (y, _) = math::dir_to_yaw_pitch(cam.fwd()); let vel = self.m.as_ref().map_or(Vec3::ZERO, |m| m.viewed().mv.vel); let mut st = self.cfg.prefs.base; let quiet = if self.focused { st.master } else { st.master * st.unfocused }; st.volume *= quiet; st.music *= quiet; if self.screen == Screen::Paused { st.volume *= 0.35 }
            if let Some(m) = &self.m { m.extra.sound(&m.sim, m.view_of, audio);
                // what stands around the player throws far shots back: one ray a frame
                let phys = &m.sim.phys; audio.look_around(|from, dir, max| phys.raycast(from, dir, max, |_| false).map(|h| (h.pos, !matches!(h.owner, pal_core::phys::Owner::Terrain)))) }
            audio.set_ambience(st.ambience); audio.set_interface(st.interface_volume); let ear = Listener { pos: cam.pos, yaw: y, vel }; if self.opts.sound.is_some() && self.opts.no_window { audio.update_dt(f.dt, &ear, &st, mood, amb) } else { audio.update(&ear, &st, mood, amb) } if hear { let o = &mut self.options; audio.ticking(|p, k| o.ticking(p, k)) }
        }
        input.end_frame(); self.timing.total_ms = ms(t0);
    }
    /// Defeat and victory timing, and hands-free restarts under automation.
    fn outcome(&mut self, dt: f32, input: &mut Input) {
        let Some(m) = &self.m else { return }; if self.pinned { return }
        if matches!(self.screen, Screen::Defeat | Screen::Victory) && !self.automated() && self.upcoming.due(dt) { let cfg = self.next_cfg(); self.upcoming.prepare(Assets2::from(&self.assets), cfg) }
        let (won, dead, decided) = (m.won_for, m.dead_for, m.decided_for.is_some_and(|t| t > 10.0)); let live = matches!(self.screen, Screen::Playing | Screen::Map | Screen::Inventory);
        let _ = (dead, live); let auto = self.automated(); if let Some(p) = self.ending.page(self.screen, won.is_some(), auto, self.dismissed) { self.go(p, input) }
        if self.opts.match_run.is_some() { if decided { self.quit = true } else if self.screen == Screen::Defeat { self.dismissed = true; self.go(Screen::Playing, input) } return }
        if self.opts.autoplay && matches!(self.screen, Screen::Victory | Screen::Defeat) { self.over_t += dt; if self.over_t > 4.0 && (decided || self.opts.bench.is_some() || !self.opts.no_window) { self.over_t = 0.0; self.request(Next::Match, input) } }
    }
    pub fn ui_action(&mut self, a: UiAction, input: &mut Input) {
        match a {
            UiAction::Play => { if let Some(hall) = &mut self.hall { hall.pulse() } self.request(Next::Match, input) } UiAction::OpenSettings => { self.back = self.screen; self.go(Screen::Settings, input) }
            UiAction::Back => match self.screen { Screen::Settings => self.leave_settings(input), Screen::Defeat => { self.dismissed = true; self.go(Screen::Playing, input) } Screen::Map | Screen::Inventory | Screen::Paused => self.go(Screen::Playing, input), _ => {} },
            UiAction::Resume => { if self.screen == Screen::Defeat { self.dismissed = true } if self.m.is_some() { self.go(Screen::Playing, input) } }
            UiAction::QuitToMenu => self.request(Next::Menu, input), UiAction::Quit => { self.save(); self.ending.close(self.m.as_ref()); self.quit = true }
            UiAction::SetSettings(s) => self.cfg.prefs.set_base(s), UiAction::Opt(o) => self.options.act(o, &mut self.cfg.prefs, input), UiAction::SwapCommission(_) | UiAction::ToggleFinish(_) | UiAction::FinishesSeen => self.ending.log_action(a),
            UiAction::SetMarker(p) => {
                let same = self.track.marker.is_some_and(|marker| marker.distance(p) < 12.0);
                self.track.marker = (!same).then_some(p);
                // the mates land there and go there
                if let Some(m) = &mut self.m { m.set_wish(self.track.marker) }
            }
            UiAction::SwapSlots(a, b) => if let Some(m) = &mut self.m { m.sim.swap_slots(ME, a, b) }, UiAction::DropSlot(i) => if let Some(m) = &mut self.m { m.sim.drop_slot(ME, i) },
            UiAction::NextOutfit(d) => { let n = pal_character::OUTFITS_READY as i32; self.cfg.outfit = (self.cfg.outfit as i32 + d as i32).rem_euclid(n) as u8; self.ui.outfit = self.cfg.outfit as usize; self.lobby.celebrate(); if let Some(hall) = &mut self.hall { hall.celebrate() } self.save() }
            UiAction::Home(act) => { crate::connect::home::act(&mut self.cfg, act); self.save() }
            UiAction::Social(act) => { self.front.social_act(act); }
            UiAction::Lobby(LobbyAct::Turn(angle)) => if let Some(hall) = &mut self.hall { hall.turn(angle) },
            UiAction::Lobby(LobbyAct::Quests(act)) => self.ending.quest(act),
            UiAction::Lobby(act) => {
                let worn = self.cfg.outfit;
                self.front.act(&mut self.cfg, act);
                self.ui.outfit = self.cfg.outfit as usize;
                if let Some(hall) = self.hall.as_mut().filter(|_| worn != self.cfg.outfit) { hall.celebrate() }
                self.save()
            }
            UiAction::Click | UiAction::Hover => {} // sound only: see where the actions are drained
           
        }
    }
    pub fn scroll_ui(&mut self, lines: f32) { self.ui.scroll(lines) }
    pub fn set_safe_area(&mut self, s: Option<[f32; 4]>) { self.ui.set_safe_area(s) }
    /// Hand the chosen graphics quality to the renderer and the effects. Cheap when nothing changed.
    pub fn show_quality(&mut self, r: &mut crate::gfx::Renderer) { let t = self.cfg.prefs.base.quality.tuning(); r.set_quality(&t); self.fx.set_detail(t.particles) }
    /// Focus lost: pause a human's game.
    pub fn focus_lost(&mut self, input: &mut Input) { input.release_all(); if !self.automated() && matches!(self.screen, Screen::Playing | Screen::Map | Screen::Inventory) { self.go(Screen::Paused, input) } }
    /// Back to a fresh title screen between scripted scenarios.
    pub fn reset(&mut self, input: &mut Input) { *input = Input::new(); self.pinned = false; self.no_hud = false; self.cam_override = None; self.starting = None; self.ready = None; self.next = None; self.veil.clear(); self.seed_n = self.opts.seed.unwrap_or(1); self.upcoming.forget(); self.retire_match(); self.go(Screen::Menu, input) }
    pub fn retire(&mut self) { self.retire_match() }
}
/// Colours of the interface to exchange for a kind of colour vision: the opponents' and the Squall's coral, health, shield and the five rarities.
pub(crate) fn recolour(v: Vision) -> Vec<([u8; 3], [u8; 3])> {
    if v == Vision::Normal { return vec![] } let (a, b) = (pal_input::palette::palette(Vision::Normal), pal_input::palette::palette(v)); let mut o = vec![(a.enemy, b.enemy), (a.health, b.health), (a.shield, b.shield)]; o.extend([2, 3].map(|i| (a.mates[i], b.mates[i])));
    // the slots use their own, stronger rarity colours for the same five steps
    let slot = [[0x7F, 0x8A, 0x94], [0x62, 0xC2, 0x36], [0x3D, 0xAE, 0xEA], [0xAE, 0x5A, 0xE0], [0xF2, 0xA2, 0x33]]; for i in 0..5 { o.push((a.rarity[i], b.rarity[i])); o.push((slot[i], b.rarity[i])) } o
}
/// Where a sound comes from, for events worth testing for walls in between.
fn source(e: &GameEvent, local: ActorId) -> Option<Vec3> {
    use GameEvent::*;
    match *e { Shot { actor, muzzle: pos, .. } | Footstep { actor, pos, .. } | ReloadStart { actor, pos, .. } | ConsumeStart { actor, pos, .. } | Swap { actor, pos, .. } | Land { actor, pos, .. } | Jump { actor, pos } | GrenadeThrown { actor, pos, .. } if actor != local => Some(pos), Explosion { pos, .. } | ChestOpened { pos } => Some(pos), _ => None }
}
fn ms(t: std::time::Instant) -> f32 { t.elapsed().as_secs_f32() * 1e3 }
