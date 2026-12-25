//! Native window host: event loop, cursor capture, fullscreen, presentation pacing, loading screen.
use pal_input::{Btn, Input, Key, PadNotice, Pads};
use crate::{assets::*, autorun::*, bench::*, cli::*, config::*, game::*, headless::flush, paths::Paths};
use pal_core::*;
use crate::gfx::Renderer;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{sync::{mpsc, Arc}, time::{Duration, Instant}};
use winit::{application::ApplicationHandler, dpi::{LogicalSize, PhysicalPosition, PhysicalSize}, event::*, event_loop::*, keyboard::{ModifiersState, PhysicalKey}, window::*};

struct Ready { assets: Assets, fx: pal_fx::Fx, renderer: Renderer }
type LoadResult = Result<Moved<Ready>, String>;
enum Stage { /// loading screen drawn by a tiny renderer while worker threads generate content
    Boot { r: Renderer, ui: pal_ui::Ui, prog: Arc<Progress>, rx: mpsc::Receiver<LoadResult>, t: f32, pics: crate::pictures::Pictures }, Run { r: Renderer, g: Box<Game> }, Empty }
struct Host { /// how smooth the frames are, for the log
    frames: crate::frames::Frames,
    opts: Opts, paths: Paths, cfg: Config, win: Option<Window>, stage: Stage, input: Input, pads: Pads, mods: ModifiersState, locked: bool, focused: bool, occluded: bool, last: Instant, start: Instant, fps: f32, bench: Option<Bench>, bench_t: f32, runner: Option<Runner>, code: i32, refresh_ms: f32, last_cursor: Vec2, started: bool, run: Option<crate::perf::MatchRun>, wake: winit::event_loop::EventLoopProxy<()>, /// window and display as last set from the settings
    shown: (bool, u8), in_settings: bool, best: Level, /// when old files leave the cache: a minute after the game became playable, only in a person's own game
    clean_at: Option<Instant>,
}
pub fn run(opts: Opts, paths: Paths) -> i32 {
    let mut cfg = Config::load(&paths.settings()); let auto = opts.bench.is_some() || opts.script.is_some() || opts.autoplay; if auto { cfg = cfg.for_automation(); if let Some(l) = opts.level { cfg.prefs.base.set_level(l) } }
    let best = if auto { Level::High } else { best_level() }; if cfg.first { cfg.prefs.base.set_level(best); crate::info!("window", "first start: graphics level {}", best.label()) }
    let runner = match &opts.script { Some(f) => match std::fs::read_to_string(f) { Ok(s) => Some(Runner::new(&s)), Err(e) => { crate::error!("window", "cannot read {}: {e}", f.display()); return 2 } }, None => None };
    let el = match EventLoop::new() { Ok(e) => e, Err(e) => { crate::error!("window", "no event loop: {e}"); return 1 } }; el.set_control_flow(ControlFlow::Poll);
    let bench = opts.bench.map(|_| Bench::default());
    let wake = el.create_proxy(); let mut h = Host { frames: Default::default(), run: None, wake, opts, paths, cfg, win: None, stage: Stage::Empty, input: Input::new(), pads: Pads::system(), mods: ModifiersState::empty(), locked: false, focused: true, occluded: false, last: Instant::now(), start: Instant::now(), fps: 60.0, bench, bench_t: 0.0, runner, code: 0, refresh_ms: 16.667, last_cursor: Vec2::ZERO, started: false, shown: (false, 0), in_settings: false, best, clean_at: None };
    if let Err(e) = el.run_app(&mut h) { crate::error!("window", "event loop: {e}"); return 1 } h.code
}
/// Make the renderer's CAMetalLayer the view's backing layer; AppKit then keeps its frame in step with the window.
fn attach(w: &Window, r: &Renderer) -> Result<(), String> {
    use objc2::{msg_send, runtime::AnyObject};
    let RawWindowHandle::AppKit(h) = w.window_handle().map_err(|e| e.to_string())?.as_raw() else { return Err("not an AppKit window".into()) };
    let (view, layer) = (h.ns_view.as_ptr() as *mut AnyObject, r.layer() as *mut AnyObject); if layer.is_null() { return Err("renderer has no layer".into()) }
    // SAFETY: main thread; `view` is winit's live NSView, `layer` a live CAMetalLayer that the view retains.
    unsafe { let _: () = msg_send![layer, setContentsScale: w.scale_factor()]; let _: () = msg_send![view, setLayer: layer]; let _: () = msg_send![view, setWantsLayer: true]; }
    Ok(())
}
/// Camera-housing insets of the window's screen in pixels, when the window covers that area.
fn safe_area(w: &Window) -> Option<[f32; 4]> {
    use objc2::{encode::{Encode, Encoding}, msg_send, runtime::AnyObject};
    #[repr(C)] #[derive(Clone, Copy)] struct Insets { top: f64, left: f64, bottom: f64, right: f64 }
    // SAFETY: matches AppKit's NSEdgeInsets layout.
    unsafe impl Encode for Insets { const ENCODING: Encoding = Encoding::Struct("NSEdgeInsets", &[f64::ENCODING, f64::ENCODING, f64::ENCODING, f64::ENCODING]); }
    let mon = w.current_monitor()?; let covers = w.inner_size().height + 2 >= mon.size().height; if !covers { return Some([0.0; 4]) }
    let RawWindowHandle::AppKit(h) = w.window_handle().ok()?.as_raw() else { return None };
    // SAFETY: main thread, messages to live AppKit objects; nil is checked.
    let i = unsafe { let win: *mut AnyObject = msg_send![h.ns_view.as_ptr() as *mut AnyObject, window]; if win.is_null() { return None } let scr: *mut AnyObject = msg_send![win, screen]; if scr.is_null() { return None } let i: Insets = msg_send![scr, safeAreaInsets]; i };
    let k = w.scale_factor(); Some([i.left, i.top, i.right, i.bottom].map(|v| (v * k) as f32))
}
fn screen_name(s: Screen) -> &'static str { use Screen::*; match s { Menu => "Menu", Settings => "Settings", Loading => "Loading", Playing => "Playing", Paused => "Paused", Map => "Map", Inventory => "Inventory", Defeat => "Defeat", Victory => "Victory" } }
impl Host {
    fn fatal(&mut self, el: &ActiveEventLoop, m: &str) {
        crate::error!("window", "{m}"); self.code = 1; self.unlock();
        if self.opts.bench.is_none() && self.opts.script.is_none() && self.opts.exit_after.is_none() { use crate::system::{Here, System}; Here::alert("PALISADE", &format!("PALISADE could not continue. {m}")); }
        el.exit()
    }
    fn unlock(&mut self) { if self.locked { if let Some(w) = &self.win { let _ = w.set_cursor_grab(CursorGrabMode::None); w.set_cursor_visible(true) } self.locked = false } }
    fn sync_cursor(&mut self, want: bool) {
        let Some(w) = &self.win else { return };
        if want && self.focused && !self.locked { if w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined)).is_ok() { w.set_cursor_visible(false); self.locked = true; self.input.take_look(); } }
        else if self.locked && !(want && self.focused) { self.unlock() }
    }
    fn toggle_fullscreen(&mut self) { let Some(w) = &self.win else { return }; let on = w.fullscreen().is_none(); w.set_fullscreen(on.then_some(Fullscreen::Borderless(None))); self.cfg.prefs.base.fullscreen = on; self.shown.0 = on; if let Stage::Run { g, .. } = &mut self.stage { g.cfg.prefs.base.fullscreen = on; g.save() } }
    /// Bring the window in line with the settings: full screen or not, and on which display. 0 stays where it is.
    fn show_as(&mut self, want: (bool, u8)) {
        let Some(w) = &self.win else { return }; let to = (want.1 as usize).checked_sub(1).and_then(|n| w.available_monitors().nth(n)); if want.0 { w.set_fullscreen(Some(Fullscreen::Borderless(to))) } else { w.set_fullscreen(None); if let Some(m) = to { let (p, s, o) = (m.position(), m.size(), w.outer_size()); w.set_outer_position(PhysicalPosition::new(p.x + (s.width.saturating_sub(o.width) / 2) as i32, p.y + (s.height.saturating_sub(o.height) / 2) as i32)) } } self.shown = want; self.measure();
    }
    /// How often the display in use can show a picture, and how many there are.
    fn measure(&mut self) {
        let Some(w) = &self.win else { return }; if let Some(hz) = w.current_monitor().and_then(|m| m.refresh_rate_millihertz()) { self.refresh_ms = 1e6 / hz.max(1000) as f32 } let n = w.available_monitors().count(); if let Stage::Run { g, .. } = &mut self.stage { g.options.displays = n; g.options.refresh = 1e3 / self.refresh_ms; g.options.best = self.best }
    }
    fn resized(&mut self, s: PhysicalSize<u32>) {
        if s.width < 16 || s.height < 16 { return } let Some(w) = &self.win else { return }; let safe = safe_area(w);
        match &mut self.stage { Stage::Boot { r, ui, .. } => { r.resize(s.width, s.height); ui.set_safe_area(safe) } Stage::Run { r, g } => { r.resize(s.width, s.height); g.set_safe_area(safe); if w.fullscreen().is_none() { let l = s.to_logical::<f64>(w.scale_factor()); g.cfg.window = (l.width as u32, l.height as u32) } } _ => {} }
    }
    fn frame(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now(); let dt = (now - self.last).as_secs_f32().min(0.5); self.last = now; self.fps += (1.0 / dt.max(1e-4) - self.fps) * (dt * 3.0).min(1.0);
        let Some(w) = &self.win else { return }; let sz = w.inner_size(); let size = vec2(sz.width as f32, sz.height as f32); let scale = w.scale_factor() as f32;
        match std::mem::replace(&mut self.stage, Stage::Empty) {
            Stage::Boot { mut r, mut ui, prog, rx, t, mut pics } => {
                match rx.try_recv() {
                    Ok(Ok(Moved(ready))) => {
                        let mut g = Box::new(Game::new(self.opts.clone(), self.cfg.clone(), self.paths.clone(), ready.assets, ui, ready.fx)); let mut nr = ready.renderer; nr.resize(sz.width, sz.height); nr.track_shown(); if let Some(d) = &self.opts.match_run { let px = std::sync::Mutex::new(self.wake.clone()); let px = Arc::new(px); match crate::perf::MatchRun::new(&mut nr, d, move || { let _ = px.lock().unwrap_or_else(|e| e.into_inner()).send_event(()); }) { Ok(m) => self.run = Some(m), Err(e) => return self.fatal(el, &e) } } if let Err(e) = attach(w, &nr) { return self.fatal(el, &e) } g.set_safe_area(safe_area(w));
                        crate::info!("window", "playable after {:.2}s", self.start.elapsed().as_secs_f32()); if self.opts.play && self.runner.is_none() { g.start_match(&mut self.input) } self.started = true; self.clean_at = (!self.opts.automated()).then(|| Instant::now() + std::time::Duration::from_secs(60)); self.stage = Stage::Run { r: nr, g }; self.measure(); self.last = Instant::now(); return
                    }
                    Ok(Err(e)) => return self.fatal(el, &e), Err(mpsc::TryRecvError::Disconnected) => return self.fatal(el, "Loading stopped unexpectedly"), Err(_) => {}
                }
                pics.serve(&mut ui, &mut r, true);
                let mut s = scene::FrameScene { time: t, dt, ..Default::default() }; let hud = HudState { screen: Screen::Loading, size, scale, time: t, dt, loading: prog.get(), settings: self.cfg.prefs.base, ..Default::default() }; ui.frame(&hud, &mut s.ui); r.render(&s);
                self.stage = Stage::Boot { r, ui, prog, rx, t: t + dt, pics };
            }
            Stage::Run { mut r, mut g } => {
                { let st = r.stats(); self.frames.next(crate::frames::Did { screen: screen_name(g.screen), away: self.occluded || !self.focused, timing: g.timing, render_ms: st.cpu_ms, gpu_ms: st.gpu_ms, scale: st.scale, tris: st.tris, at: g.last_cam.pos, refresh_ms: self.refresh_ms }) }
                for n in self.pads.update(&mut self.input, dt) { match n { PadNotice::Connected(n) => crate::info!("input", "controller connected: {n}"), PadNotice::Disconnected { name, in_use } => { crate::info!("input", "controller gone: {name}"); if in_use { g.focus_lost(&mut self.input) } } } }
                if let Some(rn) = &mut self.runner { rn.step(&mut g, &mut self.input, dt) }
                if self.run.is_none() { self.frames.presented(r.take_shown()) }
                let a0 = crate::perf::allocs(); if let Some(m) = &mut self.run { let sh = r.take_shown(); if !m.begin(&mut r, &sh, g.screen == Screen::Playing, dt) { m.end = "hidden"; println!("HIDDEN: the window is covered, run stopped"); self.code = 3; g.quit = true } if let Some(why) = crate::perf::due(self.start.elapsed().as_secs_f32()) { m.end = why; g.quit = true } }
                let st = r.stats(); g.pace.push(dt * 1e3); if g.screen == Screen::Playing { g.options.drawn(dt, st.scale, &g.cfg.prefs) } g.frame(&mut self.input, FrameIn { dt, size, scale, gpu_ms: st.gpu_ms, fps: self.fps, realtime: true }); g.focused = self.focused; flush(&mut g, &mut r); for x in g.rumbles.drain(..) { self.pads.rumble(x, &self.input) }
                { let c = g.cfg.prefs.base; let s = r.settings(); s.scale = if g.opts.performance { c.render_scale.min(0.66) } else { c.render_scale }; s.dynamic = c.dynamic_res; g.show_quality(&mut r); r.set_pacing(c.vsync, c.frame_limit as f32, 1e3 / self.refresh_ms) }
                let a1 = crate::perf::allocs(); r.render(&g.scene); if let Some(m) = &mut self.run { m.done(&g, &r, dt * 1e3, [a0, a1, crate::perf::allocs()], self.focused, self.occluded) } let st = r.stats(); let cpu = g.timing.total_ms + st.cpu_ms;
                if self.opts.verbose && dt > 0.034 { crate::warn!("perf", "slow frame {:.1} ms: {:?} render {:.1} gpu {:.1}", dt * 1e3, g.timing, st.cpu_ms, st.gpu_ms) }
                let shot = self.runner.as_mut().and_then(|r| r.shot.take()).map(|n| self.opts.out.clone().unwrap_or_else(|| "shots/pal_app".into()).join(format!("{n}.png"))).or_else(|| std::mem::take(&mut g.want_shot).then(|| self.paths.support.join(format!("screenshots/palisade_{}.png", crate::log::epoch()))));
                if let Some(p) = shot { let img = r.capture(&g.scene, sz.width, sz.height); match crate::stamp::save(&img, &p, "window", None) { Ok(_) => crate::info!("shot", "{}", p.display()), Err(e) => crate::warn!("shot", "{e}") } if let Some(rn) = &mut self.runner { rn.shots.push(p.display().to_string()) } r.resize(sz.width, sz.height); self.last = Instant::now() }
                // --- benchmark bookkeeping ---
                if let (Some(b), Some(secs)) = (&mut self.bench, self.opts.bench) { if g.screen == Screen::Playing || self.bench_t > self.opts.warmup { self.bench_t += dt; if self.bench_t > self.opts.warmup { b.push(dt * 1e3, cpu, &g.timing, Some(st)) } if b.secs >= secs {
                    let m = g.m.as_ref(); println!("{}", b.json(self.refresh_ms, &format!(",\"headless\":false,\"width\":{},\"height\":{},\"dropped_ticks\":{},\"alive\":{},\"sim_seconds\":{:.1},\"focused\":{}", sz.width, sz.height, m.map_or(0, |m| m.dropped_ticks), m.map_or(0, |m| m.sim.alive()), m.map_or(0.0, |m| m.sim.time), self.focused))); g.quit = true } } }
                if let Some(rn) = &self.runner { if rn.done { println!("{}", rn.summary()); self.code = if rn.failures.is_empty() { 0 } else { 1 }; g.quit = true } }
                if self.opts.exit_after.is_some_and(|s| self.start.elapsed().as_secs_f32() > s) { g.quit = true }
                if self.clean_at.is_some_and(|t| now >= t) { self.clean_at = None; self.paths.prune_cache_later(crate::assets::content_files(self.opts.world_seed)) }
                if let Some(e) = g.error.take() { crate::error!("game", "{e}") }
                let (want, quit, fs) = (g.wants_cursor_lock() && !(g.automated()), g.quit, std::mem::take(&mut g.toggle_fullscreen));
                if quit { if let Some(m) = self.run.as_mut().filter(|m| m.end.is_empty()) { m.end = "match over" } }
                // the window's own button may have changed it since: the page shows what is
                let open = g.screen == Screen::Settings; if open && !self.in_settings && !g.automated() { let on = w.fullscreen().is_some(); g.cfg.prefs.base.fullscreen = on; self.shown = (on, g.cfg.prefs.base.display) } let to = (g.cfg.prefs.base.fullscreen, g.cfg.prefs.base.display); let change = !g.automated() && self.opts.fullscreen.is_none_or(|_| open) && to != self.shown; let look = open && !self.in_settings; self.in_settings = open;
                if !quit { r.wait_ready() } self.stage = Stage::Run { r, g }; if look { self.measure() } if change { self.show_as(to) }
                self.sync_cursor(want); if fs { self.toggle_fullscreen() } if quit { self.unlock(); if let Stage::Run { g, .. } = &mut self.stage { g.save() } el.exit() }
            }
            Stage::Empty => {}
        }
    }
}
impl ApplicationHandler for Host {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.win.is_some() { return } let auto = self.opts.bench.is_some() || self.opts.script.is_some(); let base = self.cfg.prefs.base; let fs = self.opts.fullscreen.unwrap_or(base.fullscreen && !auto); self.shown = (base.fullscreen, base.display); let on = (base.display as usize).checked_sub(1).and_then(|n| el.available_monitors().nth(n));
        let mut at = Window::default_attributes().with_title(crate::assets::preview_name().map_or("PALISADE".into(), |n| format!("PALISADE {n}"))).with_min_inner_size(LogicalSize::new(960.0, 600.0)).with_fullscreen(fs.then_some(Fullscreen::Borderless(on)));
        at = if auto { at.with_inner_size(PhysicalSize::new(self.opts.size.0, self.opts.size.1)) } else { at.with_inner_size(LogicalSize::new(self.cfg.window.0, self.cfg.window.1)) };
        let w = match el.create_window(at) { Ok(w) => w, Err(e) => return self.fatal(el, &format!("Could not open a window: {e}")) };
        if let Some(hz) = w.current_monitor().and_then(|m| m.refresh_rate_millihertz()) { self.refresh_ms = 1e6 / hz.max(1000) as f32 }
        let (ui, art) = pal_ui::Ui::new(); let art = UiArt { font: art.font, icons: art.icons };
        let mut r = match boot_renderer(&art) { Ok(r) => r, Err(e) => return self.fatal(el, &format!("This Mac's graphics are not supported: {e}")) }; let s = w.inner_size(); r.resize(s.width, s.height); if let Err(e) = attach(&w, &r) { return self.fatal(el, &e) }
        crate::info!("window", "{}x{} px, scale {}, refresh {:.2} ms, first frame after {:.2}s", s.width, s.height, w.scale_factor(), self.refresh_ms, self.start.elapsed().as_secs_f32());
        let prog = Arc::new(Progress::default()); let (tx, rx) = mpsc::channel(); let (p2, o2, pa2) = (prog.clone(), self.opts.clone(), self.paths.clone()); let tune = self.cfg.prefs.base.quality.tuning();
        let th = std::thread::Builder::new().name("loader".into()).stack_size(16 << 20).spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> LoadResult { let (mut assets, gpu) = load(&o2, &pa2, &p2)?; p2.set("Warming up the engines", 0.88); let (mut fx, atlas) = pal_fx::Fx::new(); fx.set_drift(Some(pal_fx::DriftMap::new(&assets.reg, &assets.world))); fx.set_cloth(&assets.reg); let renderer = make_renderer_at(&mut assets, &gpu, &art, &atlas, &tune)?; p2.set("", 1.0); Ok(Moved(Ready { assets, fx, renderer })) })).unwrap_or_else(|e| Err(crate::crash::payload(&*e)));
            let _ = tx.send(r);
        });
        if let Err(e) = th { return self.fatal(el, &format!("Could not start loading: {e}")) }
        self.win = Some(w); let pics = crate::pictures::Pictures::new(&self.paths, auto); self.stage = Stage::Boot { r, ui, prog, rx, t: 0.0, pics }; self.last = Instant::now(); let s = self.win.as_ref().map(|w| w.inner_size()); if let Some(s) = s { self.resized(s) }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => { if let Stage::Run { g, .. } = &mut self.stage { g.save(); g.ending.close(g.m.as_ref()) } self.unlock(); el.exit() }
            WindowEvent::Resized(s) => self.resized(s),
            WindowEvent::ScaleFactorChanged { .. } => { if let (Some(w), Stage::Boot { r, .. } | Stage::Run { r, .. }) = (&self.win, &self.stage) { let _ = attach(w, r); } if let Some(s) = self.win.as_ref().map(|w| w.inner_size()) { self.resized(s) } }
            WindowEvent::Focused(f) => { self.focused = f; if !f { self.unlock(); if let Stage::Run { g, .. } = &mut self.stage { g.focus_lost(&mut self.input) } } }
            WindowEvent::Occluded(o) => self.occluded = o, WindowEvent::ModifiersChanged(m) => self.mods = m.state(),
            // Whoever sits at the Mac can end a recorded match at any time; nothing else they press reaches it.
            WindowEvent::KeyboardInput { event, .. } if self.opts.match_run.is_some() => { use winit::keyboard::KeyCode as K; if event.state == ElementState::Pressed && (event.physical_key == PhysicalKey::Code(K::Escape) || event.physical_key == PhysicalKey::Code(K::KeyQ) && self.mods.super_key()) { if let Some(m) = &mut self.run { m.end = "stopped by hand" } el.exit() } }
            WindowEvent::KeyboardInput { event, .. } => if let PhysicalKey::Code(k) = event.physical_key {
                let down = event.state == ElementState::Pressed; if self.mods.super_key() && down { if k == winit::keyboard::KeyCode::KeyF && !event.repeat { self.toggle_fullscreen() } if k == winit::keyboard::KeyCode::KeyV && !event.repeat { if let Stage::Run { g, .. } = &mut self.stage { if g.screen == Screen::Menu { g.social.paste() } } } return }
                if down { if let Stage::Run{g,..}=&mut self.stage {if g.reel_key(k,event.repeat,&mut self.input){return}} }
                // the search field takes letters; arrows, Enter and Esc still belong to the menu
                if let Stage::Run { g, .. } = &mut self.stage { if down && g.screen == Screen::Settings && g.options.typing() { use winit::keyboard::KeyCode as K; if k == K::Backspace { g.options.typed("\u{8}"); return } if let Some(t) = event.text.as_ref().filter(|t| t.chars().all(|c| !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(&c))) { g.options.typed(t); return } } }
                // Submit only the active field. A focused menu button must not start a match.
                if down && matches!(k, winit::keyboard::KeyCode::Enter | winit::keyboard::KeyCode::NumpadEnter) {
                    if let Stage::Run { g, .. } = &mut self.stage {
                        if g.screen == Screen::Menu && g.social.typing() {
                            if !event.repeat { g.social.act(pal_core::SocialAct::Enter) }
                            return;
                        }
                    }
                }
                if let Stage::Run { g, .. } = &mut self.stage { if down && g.screen == Screen::Menu && g.social.typing() { if k == winit::keyboard::KeyCode::Backspace { g.social.typed("\u{8}"); return } if let Some(t) = event.text.as_ref().filter(|t| t.chars().all(|c| !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(&c))) { g.social.typed(t); return } } }
                if let Stage::Run { g, .. } = &mut self.stage { if down && !event.repeat && g.screen == Screen::Menu && k == winit::keyboard::KeyCode::KeyT && g.social.open_chat() { return } }
                if !event.repeat { if let Some(k) = Key::parse(&format!("{k:?}")) { self.input.button(Btn::Key(k), down) } } },
            WindowEvent::MouseInput { state, button, .. } => { let n = match button { MouseButton::Left => 1, MouseButton::Right => 2, MouseButton::Middle => 3, MouseButton::Back => 4, MouseButton::Forward => 5, MouseButton::Other(n) => n.min(250) as u8 + 1 }; self.input.button(Btn::Mouse(n), state == ElementState::Pressed) }
            WindowEvent::MouseWheel { delta, .. } => { let l = match delta { MouseScrollDelta::LineDelta(_, y) => y.clamp(-3.0, 3.0), MouseScrollDelta::PixelDelta(p) => (p.y / 40.0) as f32 }; if let Stage::Run { g, .. } = &mut self.stage { if g.screen == Screen::Playing || self.input.capturing().is_some() { self.input.wheel(l) } else { g.scroll_ui(l) } } }
            WindowEvent::CursorMoved { position, .. } => { self.last_cursor = vec2(position.x as f32, position.y as f32); if !self.locked { self.input.mouse = self.last_cursor } }
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) { if let DeviceEvent::MouseMotion { delta } = e { if self.locked { self.input.motion(delta.0, delta.1) } } }
    /// Only the latency probes send these.
    fn user_event(&mut self, _: &ActiveEventLoop, _: ()) { if let Some(m) = &mut self.run { m.arrived() } }
    /// Every way out ends here, also Cmd-Q through the menu.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        crate::crash::end(&self.paths);
        if let Stage::Run { g, .. } = &mut self.stage { g.guide.save() }
        let Some(mut m) = self.run.take() else { return }; if m.end.is_empty() { m.end = "stopped by hand" } let s = self.win.as_ref().map_or((0, 0), |w| { let s = w.inner_size(); (s.width, s.height) });
        if let Stage::Run { r, .. } = &mut self.stage { match m.save(r, self.refresh_ms, s) { Ok(p) => println!("MEASURED {}", p.display()), Err(e) => crate::error!("perf", "{e}") } }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // The limit also holds while the window is covered or still loading, when no frame asks for it.
        if self.opts.match_run.is_some() { if let Some(why) = crate::perf::due(self.start.elapsed().as_secs_f32()) { if let Some(m) = self.run.as_mut().filter(|m| m.end.is_empty()) { m.end = why } el.exit(); return } }
        // Nothing to show while hidden: sleep instead of burning battery. Automation keeps running regardless.
        let idle = (self.occluded || self.win.as_ref().is_some_and(|w| w.is_minimized() == Some(true))) && self.bench.is_none() && self.runner.is_none() && self.started;
        if idle { if let Stage::Run { g, .. } = &mut self.stage { g.focus_lost(&mut self.input) } if self.opts.exit_after.is_some_and(|s| self.start.elapsed().as_secs_f32() > s) { el.exit(); return } el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100))); self.last = Instant::now(); return }
        el.set_control_flow(ControlFlow::Poll); self.frame(el);
    }
}
