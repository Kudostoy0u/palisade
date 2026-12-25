//! Runs the real game without a window: screenshots, scripts, AI soak runs and CPU benchmarks, at a fixed 1/60 s step.
use pal_input::Input;
use crate::{assets::*, autorun::*, bench::*, cli::*, config::*, game::*, paths::Paths};
use pal_core::*;
use crate::gfx::Renderer;
use std::time::Instant;

pub fn run(o: Opts, paths: Paths) -> i32 { match go(o, paths) { Ok(c) => c, Err(e) => { crate::error!("headless", "{e}"); 1 } } }

/// Fill the cache and stop.
pub fn bake(o: Opts, paths: Paths) -> i32 { let t = Instant::now(); match load(&o, &paths, &Progress::default()) { Ok((a, _)) => { println!("{{\"baked\":true,\"secs\":{:.1},\"meshes\":{},\"objects\":{},\"pois\":{}}}", t.elapsed().as_secs_f32(), a.reg.meshes.len(), a.world.objects.len(), a.world.pois.len()); 0 } Err(e) => { crate::error!("bake", "{e}"); 1 } } }

fn go(o: Opts, paths: Paths) -> Result<i32, String> {
    let t0 = Instant::now(); let mut runner = None; let mut single = None;
    let mut queue: std::collections::VecDeque<_> = Default::default(); let mut failed = 0;
    if let Some(item) = o.shot.as_deref().and_then(|s| s.strip_prefix("gate:")) { runner = Some(Runner::new(&crate::gate::script(item)?)) }
    else if let Some(spec) = &o.shot {
        let v = select(spec)?; let out = o.out.clone().unwrap_or_else(|| "shots/pal_app".into());
        // One scenario may name its file; several share a folder.
        let one = v.len() == 1 && out.extension().is_some(); queue.extend(v.into_iter().map(|s| (s.0, s.2, if one { out.clone() } else { out.join(format!("{}.png", s.0)) })));
        if let Some((_, script, path)) = queue.pop_front() { runner = Some(Runner::new(script)); single = Some(path) }
    }
    else if let Some(f) = &o.script { runner = Some(Runner::new(&std::fs::read_to_string(f).map_err(|e| format!("cannot read {}: {e}", f.display()))?)) }
    let (mut assets, gpu) = load(&o, &paths, &Progress::default())?; let (ui, art) = pal_ui::Ui::new(); let art = UiArt { font: art.font, icons: art.icons }; let (mut fx, atlas) = pal_fx::Fx::new(); fx.set_drift(Some(pal_fx::DriftMap::new(&assets.reg, &assets.world))); fx.set_cloth(&assets.reg);
    let tune = o.level.map_or(Quality::default(), |l| l.quality()).tuning(); let mut renderer = match &runner { Some(r) if r.needs_renderer() => Some(make_renderer_at(&mut assets, &gpu, &art, &atlas, &tune)?), None if o.gpu || o.match_run.is_some() => Some(make_renderer_at(&mut assets, &gpu, &art, &atlas, &tune)?), _ => None }; drop(gpu); if let (Some(r), Some(l)) = (&mut renderer, o.level) { crate::gfx::set_scale(r, l.scale()); }
    let mut input = Input::new(); let cfg = Config { outfit: Config::load(&paths.settings()).outfit, ..Default::default() }; let mut cfg = cfg; if let Some(l) = o.level { cfg.prefs.base.set_level(l) } let mut g = Game::new(o.clone(), cfg, paths, assets, ui, fx);
    crate::info!("headless", "ready in {:.2}s", t0.elapsed().as_secs_f32());
    let size = vec2(o.size.0 as f32, o.size.1 as f32); let f = FrameIn { dt: 1.0 / 60.0, size, scale: if size.y >= 1400.0 { 2.0 } else { 1.0 }, gpu_ms: 0.0, fps: 60.0, realtime: false };
    if runner.is_none() { g.start_match(&mut input); g.poll_start(true, &mut input); if let Some(e) = &g.error { return Err(e.clone()) } }
    let mut rec: Option<crate::perf::Rec> = None; let csv = o.out.clone().unwrap_or_else(|| "shots/pal_app/perf".into()); let mut beat = Instant::now(); let mut drawn_at = Instant::now(); let (mut bench, start, mut sim_secs) = (Bench::default(), Instant::now(), 0.0f64); let wakes = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0)); let mut run = None;
    if let (Some(d), Some(r)) = (&o.match_run, &mut renderer) { crate::gfx::open_layer(r, o.size.0, o.size.1); let w = wakes.clone(); run = Some(crate::perf::MatchRun::new(r, d, move || { w.fetch_add(1, std::sync::atomic::Ordering::Relaxed); })?) }
    let mut over = 0.0;
    let mut tape = match &o.sound { Some(p) => Some(crate::connect::tape::Tape::new(p)?), None => None };
    loop {
        // a server keeps real time, so a match on one cannot run faster than that
        if g.social.live() || g.m.as_ref().is_some_and(|m| m.net.as_ref().is_some_and(|n| !n.is_shown())) { beat += std::time::Duration::from_nanos(16_666_667); let now = Instant::now(); if beat > now { std::thread::sleep(beat - now) } else if (now - beat).as_secs_f32() > 0.1 { beat = now } } else { beat = Instant::now() }
        if let Some(r) = &mut runner { r.step(&mut g, &mut input, f.dt); if r.shot.is_none() { r.shot = r.film_next() } }
        if let (Some(j), Some(r)) = (runner.as_mut().and_then(|r| r.job.take()), &mut renderer) { g.frame(&mut input, f); flush(&mut g, r); crate::perf::compare(r, &g.scene, o.size, o.scale, &j); continue }
        if let (Some(n), Some(r)) = (runner.as_mut().and_then(|r| r.geo.take()), &mut renderer) {
            // Shadow maps take turns: eight frames show each of them at least once, and the fullest turn counts.
            let mut best = String::new(); let mut most = 0; for _ in 0..16 { g.frame(&mut input, f); flush(&mut g, r); crate::gfx::draw_fixed(r, &g.scene, o.size.0, o.size.1, o.scale); let s = crate::gfx::geometry(r, &|m| g.assets.reg.asset(MeshId(m as _)).name.clone(), o.size.1 as f32 * o.scale, &g.last_cam); if s.len() > most { most = s.len(); best = s } }
            std::fs::create_dir_all(&csv).map_err(|e| e.to_string())?; let p = csv.join(format!("{n}.geo.csv")); std::fs::write(&p, best).map_err(|e| format!("cannot write {}: {e}", p.display()))?; continue }
        let want = runner.as_ref().and_then(|r| r.measure.as_ref().map(|m| m.0.clone())); if let (Some(r), true) = (&mut renderer, rec.as_ref().map(|r| &r.name) != want.as_ref()) {
            if let Some(x) = rec.take() { let p = x.save(r)?; println!("MEASURED {}", p.display()) } if let Some(n) = &want { rec = Some(crate::perf::Rec::new(n, r, o.match_run.as_deref().unwrap_or(&csv), crate::perf::SETTLE)?) } drawn_at = Instant::now() }
        if let Some(s) = runner.as_mut().and_then(|r| r.shot.take()) {
            // One more frame so the picture includes whatever the commands just before the shot changed.
            g.frame(&mut input, f); if let Some(t) = &mut tape { t.frame(g.audio.as_mut(), true)? } let path = single.clone().unwrap_or_else(|| o.out.clone().unwrap_or_else(|| "shots/pal_app".into()).join(format!("{s}.png")));
            if let Some(r) = &mut renderer { let t = Instant::now(); flush(&mut g, r); g.show_quality(r); let img = if o.film { crate::gfx::film_shot(r, &g.scene, o.size.0, o.size.1, o.scale) } else { r.capture(&g.scene, o.size.0, o.size.1) }; let img = crate::gfx::checked(r, img)?; crate::stamp::save(&img, &path, &s, o.seed)?; let st = r.stats(); // Gate stills are judged twice: at the reference scale and at the lowest one a player sees.
                if o.shot.as_deref().is_some_and(|s| s.starts_with("gate:")) && !["strip_", "jump_", "drift_"].iter().any(|k| s.starts_with(k)) { let old = crate::gfx::set_scale(r, crate::gfx::PLAY_SCALE); let im = r.capture(&g.scene, o.size.0, o.size.1); crate::gfx::set_scale(r, old); let p = path.with_file_name(format!("{s}_play.png")); crate::stamp::save(&im, &p, &s, o.seed)? }
                if o.shot_mask { let im = crate::gfx::mask(r, &g.scene, o.size.0, o.size.1); let p = path.with_extension("mask.png"); im.save_png(&p).map_err(|e| format!("cannot write {}: {e}", p.display()))? }
                crate::info!("shot", "{} in {:.2}s: {} draws {} tris gpu {:.1} ms", path.display(), t.elapsed().as_secs_f32(), st.draws, st.tris, st.gpu_ms); if let Some(r) = &mut runner { r.shots.push(path.display().to_string()) } }
            continue
        }
        if runner.as_ref().is_some_and(|r| r.done) {
            let Some((name, script, path)) = queue.pop_front() else { break };
            if let Some(r) = &runner { failed += r.failures.len() } crate::info!("headless", "scenario {name}"); g.reset(&mut input); runner = Some(Runner::new(script)); single = Some(path);
        }
        if let (Some(m), Some(r)) = (&mut run, &mut renderer) {
            // The rehearsal of the run in a window: same order of steps, same settings, only no window and no display.
            crate::gfx::layer_wait(r); if wakes.swap(0, std::sync::atomic::Ordering::Relaxed) > 0 { m.arrived() } let sh = crate::gfx::layer_shown(r); let ms = drawn_at.elapsed().as_secs_f32() * 1e3; drawn_at = Instant::now(); m.begin(r, &sh, g.screen == Screen::Playing, f.dt);
            let a0 = crate::perf::allocs(); g.frame(&mut input, f); g.poll_start(true, &mut input); flush(&mut g, r); g.show_quality(r); let c = g.cfg.prefs.base; let a1 = crate::perf::allocs(); crate::gfx::draw_layer(r, &g.scene, c.render_scale, c.dynamic_res); m.done(&g, r, ms, [a0, a1, crate::perf::allocs()], false, true);
            if let Some(e) = g.error.take() { return Err(e) } if g.m.as_ref().is_some_and(|m| m.sim.winner.is_some()) { over += f.dt } if over > 3.0 || g.quit { m.end = "match over" } else if let Some(why) = crate::perf::due(start.elapsed().as_secs_f32()) { m.end = why } else { continue } break }
        let a0 = crate::perf::allocs(); let t = Instant::now(); g.frame(&mut input, f); if let Some(t) = &mut tape { t.frame(g.audio.as_mut(), false)? } g.poll_start(true, &mut input); if let Some(r) = &mut renderer { flush(&mut g, r); g.show_quality(r); if o.film && !runner.as_ref().is_some_and(|r| r.blind) { crate::gfx::film(r, &g.scene, o.size.0, o.size.1, o.scale) } } else { g.cmds.clear() } if let (Some(x), Some(r)) = (&mut rec, &mut renderer) { let a1 = crate::perf::allocs(); let c = g.cfg.prefs.base.render_scale; let c = if c == pal_core::Settings::default().render_scale { o.scale } else { c }; crate::gfx::draw_fixed(r, &g.scene, o.size.0, o.size.1, c); let a2 = crate::perf::allocs(); let ms = drawn_at.elapsed().as_secs_f32() * 1e3; drawn_at = Instant::now(); x.push(&g, r, ms, [a0, a1, a2], Default::default()); if x.len() % 3600 == 0 { x.flush(r) } } let cost = t.elapsed().as_secs_f32() * 1e3; if g.quit { break }
        if let Some(m) = &g.m { sim_secs += g.timing.ticks as f64 / 60.0; if runner.is_none() { if m.sim.time > o.warmup.min(5.0) {
                // `--gpu`: bursts spread over the match. The first frames of each burst fill the history of the previous ones and stay out of the figures.
                let k = (sim_secs * 60.0) as u64 % 600; let mut drawn = None;
                if let (Some(r), true) = (&mut renderer, o.gpu && k < 90) {
                    crate::gfx::draw(r, &g.scene, o.size.0, o.size.1, g.cfg.prefs.base.render_scale); let ms = drawn_at.elapsed().as_secs_f32() * 1e3; drawn_at = Instant::now(); // the call waits until the GPU has room, so this is its pace
                    if k >= 15 { let st = r.stats(); bench.crowd(m.sim.time, ms, g.stage.people(g.last_cam.pos), &st); drawn = Some(st) }
                }
                bench.push(cost, cost, &g.timing, drawn) } over = if m.sim.winner.is_some() { over + f.dt } else { 0.0 } } }
        if let Some(e) = g.error.take() { return Err(e) }
        if runner.is_none() {
            if over > 3.0 && g.matches_played + 1 >= o.matches { break } if o.bench.is_some_and(|b| start.elapsed().as_secs_f32() >= b) { break }
        }
        if o.exit_after.is_some_and(|s| start.elapsed().as_secs_f32() >= s) { break }
    }
    if let (Some(m), Some(r)) = (run.take(), &mut renderer) { let p = m.save(r, 1e3 / 60.0, o.size)?; println!("MEASURED {}", p.display()) }
    if let (Some(x), Some(r)) = (rec.take(), &mut renderer) { let p = x.save(r)?; println!("MEASURED {}", p.display()) }
    if let Some(t) = tape { t.finish()? }
    let (alive, place, kills) = g.m.as_ref().map_or((0, 0, 0), |m| (m.sim.alive(), m.me().place, m.me().kills)); let winner = g.m.as_ref().and_then(|m| m.sim.winner).is_some();
    let done = g.matches_played + winner as u32; g.retire();
    if let Some(r) = runner { println!("{}", r.summary()); return Ok(if r.failures.is_empty() && failed == 0 { 0 } else { 1 }) }
    if let (true, Some(d)) = (o.gpu, &o.out) { let f = d.join("gpu_frames.csv"); let _ = std::fs::create_dir_all(d); std::fs::write(&f, &bench.table).map_err(|e| format!("cannot write {}: {e}", f.display()))? }
    println!("{}", bench.json(1e3 / 60.0, &format!(",\"headless\":true,\"matches\":{done},\"sim_seconds\":{sim_secs:.1},\"alive\":{alive},\"place\":{place},\"kills\":{kills}"))); Ok(0)
}
/// Apply destroyed/restored world objects to the renderer.
pub fn flush(g: &mut Game, r: &mut Renderer) {
    if std::mem::take(&mut g.show_all) { r.show_all_objects() } for (i, v) in g.cmds.drain(..) { r.set_object_visible(i, v) }
    g.serve_pictures(r);
    g.dress_in_full(r);
    if let Some(e) = r.last_error.take() { crate::error!("render", "{e}") }
}
