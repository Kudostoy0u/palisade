//! How long is it quiet for somebody in a match? Plays whole matches of 50 bots and writes for everybody who lives long enough the longest stretch between his landing and minute 9 (and to the end)
//! without a shot within 120 m or an opponent in view. `cargo run --release -p pal_sandbox --example quiet [matches, 8] [first seed, 1]`
//! The measure for "then nothing happens" (docs/ORDERS.md, S2).
use glam::*; use pal_core::*; use pal_sandbox::*; use pal_sim::*; use rayon::prelude::*; use std::sync::Arc;
struct Out { me: Vec<f32>, early: Vec<f32>, whole: Vec<f32>, secs: f32, crates: [u32; 2], alive: [usize; 5] }
fn main() {
    let arg = |k, d| std::env::args().nth(k).and_then(|s| s.parse().ok()).unwrap_or(d); let (n, first): (u64, u64) = (arg(1, 8), arg(2, 1));
    let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_build::register(&mut r); pal_world::register(&mut r); pal_gear::register(&mut r); pal_sandbox::register(&mut r); let w = Arc::new(pal_world::generate(1, &r));
    let all: Vec<Out> = (first..first + n).into_par_iter().map(|seed| play(&w, &r, seed)).collect();
    let line = |name: &str, f: &dyn Fn(&Out) -> &Vec<f32>| { let mut v: Vec<f32> = all.iter().flat_map(|o| f(o).iter().copied()).collect(); v.sort_by(f32::total_cmp); if v.is_empty() { return } let q = |p: f32| v[((v.len() - 1) as f32 * p) as usize]; let over = |s: f32| v.iter().filter(|x| **x > s).count() as f32 / v.len() as f32 * 100.0; println!("{name}: {} people, longest quiet stretch median {:.0} s, nine in ten under {:.0} s, worst {:.0} s; over 90 s {:.0} %, over 120 s {:.0} %", v.len(), q(0.5), q(0.9), q(1.0), over(90.0), over(120.0)) };
    line("minute 2 to 9", &|o| &o.early); line("whole match  ", &|o| &o.whole); line("only the first of the fifty, minute 2 to 9", &|o| &o.me);
    for (k, o) in all.iter().enumerate() { println!("seed {}: {:.1} min, supply crates {}, opened {}, alive at 2 4 6 8 10 min {:?}", first + k as u64, o.secs / 60.0, o.crates[0], o.crates[1], o.alive) }
}
fn play(w: &Arc<WorldData>, r: &MeshRegistry, seed: u64) -> Out {
    let mut s = Sim::new(w.clone(), r, &SimConfig { seed, bots: 49, ground_start: false }); s.actors[0].bot = true; let mut sb = Sandbox::new(&mut s, r, seed); let mut help = bots::Assist::new(&s); let mut ai = pal_ai::AiDirector::new(&s, pal_ai::AiConfig { skill: 0.5 }, seed ^ 0xA1);
    let n = s.actors.len(); let mut i = vec![InputFrame::default(); n]; let (mut now, mut early, mut whole, mut t0) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![-1.0f32; n]); let mut o = Out { me: vec![], early: vec![], whole: vec![], secs: 0.0, crates: [0; 2], alive: [0; 5] }; let mut clock = 0.0;
    for t in 0..60 * 60 * 22 { ai.think(&s, &mut i); help.run(&mut sb, &s, &mut i, &|k| ai.is_calm(k)); sb.before(&mut s, &mut i); s.step(&i); sb.after(&mut s); for (lo, hi) in &sb.changed { ai.mark_dirty(*lo, *hi) } sb.changed.clear();
        if s.phase == Phase::Playing { clock += DT; let m = clock / 60.0; for (k, q) in o.alive.iter_mut().enumerate() { if (m - 2.0 * (k + 1) as f32).abs() < 0.01 { *q = s.alive() as usize } } }
        for e in &s.events { if let GameEvent::Shot { muzzle, .. } = e { for (q, a) in now.iter_mut().zip(&s.actors) { if a.mv.pos.distance_squared(*muzzle) < 120.0 * 120.0 { *q = 0.0 } } } } s.events.clear();
        // four times a second: does he see an opponent (within 150 m, in his picture, nothing between)?
        if t % 15 == 0 { for a in 0..n { let me = &s.actors[a]; if !me.alive { continue } if t0[a] < 0.0 { if me.mv.mode == MoveMode::Ground && me.mv.grounded && s.phase != Phase::Lobby { t0[a] = clock } else { continue } }
            let eye = me.mv.eye(); let look = math::look_dir(me.mv.yaw, me.mv.pitch); let sees = s.actors.iter().any(|b| b.alive && b.id != me.id && { let d = b.center() - eye; let l = d.length(); l < 150.0 && d.dot(look) > l * 0.7 && s.phys.line_clear(eye, b.center(), |_| false) });
            if sees { now[a] = 0.0 } else { now[a] += 0.25 } whole[a] = whole[a].max(now[a]); if (120.0..540.0).contains(&(clock - t0[a])) { early[a] = early[a].max(now[a].min(clock - t0[a] - 120.0 + 0.25)) }
        } }
        if s.phase == Phase::Over { break } if t % 600 == 0 { o.secs = clock } }
    o.secs = clock; o.crates[0] = s.supplies.len() as u32; o.crates[1] = s.supplies.iter().filter(|x| x.opened).count() as u32; if early[0] > 0.0 { o.me.push(early[0]) } for a in 0..n { if early[a] > 0.0 { o.early.push(early[a]); o.whole.push(whole[a]) } } o
}
