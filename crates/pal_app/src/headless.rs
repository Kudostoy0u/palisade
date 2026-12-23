//! Runs the real game without a window: screenshots, scripts, AI soak runs and CPU benchmarks, at a fixed 1/60 s step.
use pal_input::Input;
use crate::{assets::*, autorun::*, bench::*, cli::*, config::*, game::*, paths::Paths};
use pal_core::*;
use crate::gfx::Renderer;
use std::{path::PathBuf, time::Instant};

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
    let (mut assets, gpu) = load(&o, &paths, &Progress::default())?; let (ui, art) = pal_ui::Ui::new(); let art = UiArt { font: art.font, icons: art.icons }; let (fx, atlas) = pal_fx::Fx::new();
    let mut renderer = match &runner { Some(r) if r.needs_renderer() => Some(make_renderer(&mut assets, &gpu, &art, &atlas)?), _ => None }; drop(gpu);
    let mut input = Input::new(); let cfg = Config { outfit: Config::load(&paths.settings()).outfit, ..Default::default() }; let mut g = Game::new(o.clone(), cfg, paths, assets, ui, fx);
    crate::info!("headless", "ready in {:.2}s", t0.elapsed().as_secs_f32());
    let size = vec2(o.size.0 as f32, o.size.1 as f32); let f = FrameIn { dt: 1.0 / 60.0, size, scale: if size.y >= 1400.0 { 2.0 } else { 1.0 }, gpu_ms: 0.0, fps: 60.0, realtime: false };
    if runner.is_none() { g.start_match(&mut input); g.poll_start(true, &mut input); if let Some(e) = &g.error { return Err(e.clone()) } }
    let (mut bench, start, mut sim_secs) = (Bench::default(), Instant::now(), 0.0f64); let mut over = 0.0;
    loop {
        if let Some(r) = &mut runner { r.step(&mut g, &mut input, f.dt) }
        if let Some(s) = runner.as_mut().and_then(|r| r.shot.take()) {
            // One more frame so the picture includes whatever the commands just before the shot changed.
            g.frame(&mut input, f); let path = single.clone().unwrap_or_else(|| o.out.clone().unwrap_or_else(|| "shots/pal_app".into()).join(format!("{s}.png")));
            if let Some(r) = &mut renderer { let t = Instant::now(); flush(&mut g, r); let img = r.capture(&g.scene, o.size.0, o.size.1); img.save_png(&path).map_err(|e| format!("cannot write {}: {e}", path.display()))?; let st = r.stats(); // Gate stills are judged twice: at the reference scale and at the lowest one a player sees.
                if o.shot.as_deref().is_some_and(|s| s.starts_with("gate:")) && !["strip_", "jump_", "drift_"].iter().any(|k| s.starts_with(k)) { let old = crate::gfx::set_scale(r, crate::gfx::PLAY_SCALE); let im = r.capture(&g.scene, o.size.0, o.size.1); crate::gfx::set_scale(r, old); let p = path.with_file_name(format!("{s}_play.png")); im.save_png(&p).map_err(|e| format!("cannot write {}: {e}", p.display()))? }
                if o.shot_mask { let im = crate::gfx::mask(r, &g.scene, o.size.0, o.size.1); let p = path.with_extension("mask.png"); im.save_png(&p).map_err(|e| format!("cannot write {}: {e}", p.display()))? }
                crate::info!("shot", "{} in {:.2}s: {} draws {} tris gpu {:.1} ms", path.display(), t.elapsed().as_secs_f32(), st.draws, st.tris, st.gpu_ms); if let Some(r) = &mut runner { r.shots.push(path.display().to_string()) } }
            continue
        }
        if runner.as_ref().is_some_and(|r| r.done) {
            let Some((name, script, path)) = queue.pop_front() else { break };
            if let Some(r) = &runner { failed += r.failures.len() } crate::info!("headless", "scenario {name}"); g.reset(&mut input); runner = Some(Runner::new(script)); single = Some(path);
        }
        let t = Instant::now(); g.frame(&mut input, f); g.poll_start(true, &mut input); if let Some(r) = &mut renderer { flush(&mut g, r) } else { g.cmds.clear() } let cost = t.elapsed().as_secs_f32() * 1e3; if g.quit { break }
        if let Some(m) = &g.m { sim_secs += g.timing.ticks as f64 / 60.0; if runner.is_none() { if m.sim.time > o.warmup.min(5.0) { bench.push(cost, cost, &g.timing, None) } over = if m.sim.winner.is_some() { over + f.dt } else { 0.0 } } }
        if let Some(e) = g.error.take() { return Err(e) }
        if runner.is_none() {
            if over > 3.0 && g.matches_played + 1 >= o.matches { break } if o.bench.is_some_and(|b| start.elapsed().as_secs_f32() >= b) { break }
        }
        if o.exit_after.is_some_and(|s| start.elapsed().as_secs_f32() >= s) { break }
    }
    let (alive, place, kills) = g.m.as_ref().map_or((0, 0, 0), |m| (m.sim.alive(), m.me().place, m.me().kills)); let winner = g.m.as_ref().and_then(|m| m.sim.winner).is_some();
    let done = g.matches_played + winner as u32; g.retire();
    if let Some(r) = runner { println!("{}", r.summary()); return Ok(if r.failures.is_empty() && failed == 0 { 0 } else { 1 }) }
    println!("{}", bench.json(1e3 / 60.0, &format!(",\"headless\":true,\"matches\":{done},\"sim_seconds\":{sim_secs:.1},\"alive\":{alive},\"place\":{place},\"kills\":{kills}"))); Ok(0)
}
/// Apply destroyed/restored world objects to the renderer.
pub fn flush(g: &mut Game, r: &mut Renderer) {
    if std::mem::take(&mut g.show_all) { r.show_all_objects() } for (i, v) in g.cmds.drain(..) { r.set_object_visible(i, v) }
    if let Some(e) = r.last_error.take() { crate::error!("render", "{e}") }
}
