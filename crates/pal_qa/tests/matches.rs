//! Full matches on the shipped island with the shipped AI. All ignored by default: minutes of CPU each.
use pal_core::*;
use pal_qa::*;
use pal_ai::*;
use pal_sim::*;
fn runs() -> u64 { std::env::var("PAL_QA_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(if BOX { 16 } else { 1 }) }
struct Played { bad: Option<String>, won: usize, places: Vec<u32>, winner: Option<u32>, over: bool, minutes: f32, step: (f32, f32, f32), think: (f32, f32, f32) }
/// One whole match, actor 0 mashing keys, the other 49 played by the shipped AI.
fn play(w: &std::sync::Arc<WorldData>, reg: &MeshRegistry, seed: u64) -> Played { let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut rng = math::Rng::new(seed); let (mut st, mut th) = (vec![], vec![]); let mut bad = None; let mut won = 0; while s.phase != Phase::Over && s.tick < 60 * 60 * 30 { let t = std::time::Instant::now(); ai.think(&s, &mut inp); th.push(t.elapsed().as_secs_f32() * 1e3); if s.phase == Phase::Transport && s.actors[0].mv.mode == MoveMode::Transport { release_edges(&mut inp[0]); inp[0].jump_pressed = rng.chance(0.01) } else { let y = inp[0].yaw; fuzz_input(&mut rng, &mut inp[0]); inp[0].yaw = y * 0.5 + inp[0].yaw * 0.5 } let t = std::time::Instant::now(); s.step(&inp); st.push(t.elapsed().as_secs_f32() * 1e3); won += s.events.iter().filter(|e| matches!(e, GameEvent::MatchWon { .. })).count(); s.events.clear(); if s.tick % 10 == 0 { if let Some(v) = violation(&s) { bad = Some(format!("tick {}: {v}", s.tick)); break } } }
    let q = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); (v.iter().sum::<f32>() / v.len() as f32, v[v.len() * 99 / 100], *v.last().unwrap()) }; Played { bad, won, places: { let mut p: Vec<u32> = s.actors.iter().map(|a| a.place).collect(); p.sort(); p }, winner: s.winner.map(|x| x as u32), over: s.phase == Phase::Over, minutes: s.time / 60.0, step: q(&mut st), think: q(&mut th) } }
/// Every match ends, with one winner. Nothing here depends on how busy the machine is; for the cost of a tick see `match_timing`.
#[test] #[ignore] fn full_matches() { let mut c = Checks::new(); let (w, reg) = real_world(); for (k, p) in seeds(1..runs() + 1, |seed| play(&w, reg, seed)).into_iter().enumerate() { let seed = k + 1;
    c.ok("ROB-02", &format!("seed {seed} invariants"), p.bad.is_none(), format!("{:?}", p.bad)); c.ok("FLO-07", &format!("seed {seed} ends with one winner and unique places"), p.over && p.won == 1 && p.places == (1..=50).collect::<Vec<_>>(), format!("won {}, winner {:?}, over {}", p.won, p.winner, p.over)); c.within("FLO-08", &format!("seed {seed} length min"), p.minutes, 14.0, 20.0) } c.done() }
/// Wall-clock limits, one match after the other: only means something when the test runs alone on a quiet machine.
#[test] #[ignore] fn match_timing() { let mut c = Checks::new(); let (w, reg) = real_world(); for seed in 1..=4 { let p = play(&w, reg, seed); let (a, b) = (p.step, p.think);
    c.ok("ROB-04", &format!("seed {seed} step ms mean/p99/max"), a.0 < 2.0 && a.1 < 5.0, format!("{:.2}/{:.2}/{:.2}", a.0, a.1, a.2)); c.ok("AI-01", &format!("seed {seed} think ms mean/p99/max"), b.0 < 1.0 && b.1 < 3.0, format!("{:.2}/{:.2}/{:.2}", b.0, b.1, b.2)) } c.done() }
#[test] #[ignore] fn match_determinism() { let mut c = Checks::new(); let (w, reg) = real_world(); let go = || { let mut s = Sim::new(w.clone(), reg, &SimConfig { seed: 9, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, 9); let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut h = vec![]; while s.phase != Phase::Over && s.tick < 60 * 600 { ai.think(&s, &mut inp); s.step(&inp); s.events.clear(); if s.tick % 60 == 0 { h.push(hash(&s)) } } h }; let (a, b) = (go(), go()); let d = a.iter().zip(&b).position(|(x, y)| x != y); c.ok("FLO-09", "10 min of a full AI match replayed", d.is_none() && a.len() == b.len(), format!("first divergence at second {d:?}")); c.done() }
/// For hunting a fault: the matches PAL_QA_LIST (seeds, commas) as in `full_matches`, but played on when the player gets under the ground. Prints how deep, how long, and whether he
/// comes out again: carried through a cliff is one thing, falling through the world another (QA-058).
#[test] #[ignore] fn under_the_ground() {
    let (w, reg) = real_world(); let list: Vec<u64> = std::env::var("PAL_QA_LIST").unwrap_or("2".into()).split(',').filter_map(|s| s.trim().parse().ok()).collect();
    let all = seeds(0..list.len() as u64, |k| { let seed = list[k as usize];
        let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut rng = math::Rng::new(seed);
        let mut out = vec![]; let mut under: Option<(u64, f32, Vec3)> = None; let deep = |s: &Sim| { let p = s.actors[0].mv.pos; s.phys.ground(p.x, p.z) - p.y };
        while s.phase != Phase::Over && s.tick < 60 * 60 * 30 { ai.think(&s, &mut inp);
            if s.phase == Phase::Transport && s.actors[0].mv.mode == MoveMode::Transport { release_edges(&mut inp[0]); inp[0].jump_pressed = rng.chance(0.01) } else { let y = inp[0].yaw; fuzz_input(&mut rng, &mut inp[0]); inp[0].yaw = y * 0.5 + inp[0].yaw * 0.5 }
            s.step(&inp); s.events.clear(); let d = deep(&s); let at = s.actors[0].mv.pos;
            under = match under { None if d > 0.5 => Some((s.tick, d, at)), Some((t, m, p)) if d > 0.05 => Some((t, m.max(d), p)), Some((t, m, p)) => { out.push(format!("seed {seed}: under the ground from tick {t} at {p:.1}, deepest {m:.2} m, out again after {} ticks at {at:.1}", s.tick - t)); None } None => None } }
        if let Some((t, m, p)) = under { out.push(format!("seed {seed}: NEVER OUT: under the ground from tick {t} at {p:.1}, deepest {m:.2} m, alive {}", s.actors[0].alive)) }
        out.push(format!("seed {seed}: match over at tick {}: {}", s.tick, s.phase == Phase::Over)); out });
    for l in all.into_iter().flatten() { println!("{l}") } }
/// Do bots get on where they want to go? Whole matches on the real island (the crates of the bots test on stand-ins). Every living bot is looked at in windows of 10 s: on foot, a wish to walk in
/// most ticks, and yet it ends within 1 m of where it began and never was further than 2 m away. Counted by the nearest named place, because a new region is where they get caught.
#[test] #[ignore] fn bots_get_on_everywhere() {
    const WINDOW: u32 = 600; #[derive(Clone, Copy, Default)] struct Seen { from: Vec3, wish: u32, far: f32, on_foot: bool, run: u32 }
    let mut c = Checks::new(); let (w, reg) = real_world(); let pois: Vec<_> = w.pois.iter().filter(|p| p.named).collect();
    let near = |q: Vec3| pois.iter().enumerate().min_by(|a, b| { let d = |p: &Poi| p.pos.distance(vec2(q.x, q.z)) - p.radius; d(a.1).total_cmp(&d(b.1)) }).map_or(0, |x| x.0);
    let all = seeds(1..runs() + 1, |seed| {
        let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); let mut inp = vec![InputFrame::default(); s.actors.len()];
        let mut seen = vec![Seen::default(); s.actors.len()]; let mut at = vec![(0u32, 0u32); pois.len()]; let mut long: Vec<(u32, String)> = vec![];
        while s.phase != Phase::Over && s.tick < 60 * 60 * 30 { ai.think(&s, &mut inp); inp[0] = InputFrame { jump_pressed: s.tick % 600 == 0, ..Default::default() }; s.step(&inp); s.events.clear();
            for (i, a) in s.actors.iter().enumerate().skip(1) { let v = &mut seen[i]; let p = a.mv.pos;
                if s.tick % WINDOW as u64 == 0 {
                    if v.on_foot { let k = near(p); at[k].0 += 1; if v.wish * 5 > WINDOW * 4 && v.far < 2.0 && v.from.distance(p) < 1.0 { at[k].1 += 1; v.run += 1; if v.run >= 3 { long.push((v.run * 10, format!("seed {seed} bot {i} at {p:.1}, {}, tick {}", pois[k].name, s.tick))) } } else { v.run = 0 } }
                    *v = Seen { from: p, on_foot: a.alive, run: v.run, ..Default::default() } }
                v.on_foot &= a.alive && a.mv.mode == MoveMode::Ground && !a.mv.swimming; v.wish += (inp[i].mv.length() > 0.5) as u32; v.far = v.far.max(v.from.distance(p)) } }
        (at, long) });
    let mut at = vec![(0u32, 0u32); pois.len()]; let mut long = vec![]; for (a, l) in all { for (x, y) in at.iter_mut().zip(a) { x.0 += y.0; x.1 += y.1 } long.extend(l) }
    let (n, bad) = at.iter().fold((0, 0), |s, x| (s.0 + x.0, s.1 + x.1)); let pc = |a: u32, n: u32| 100.0 * a as f32 / n.max(1) as f32; println!("BOT-04 {} matches, {n} windows of 10 s on foot, caught in {bad} ({:.2} %)", runs(), pc(bad, n));
    for (p, x) in pois.iter().zip(&at) { println!("  {:<24}{:>7} windows, caught {:>5} ({:.2} %)", p.name, x.0, x.1, pc(x.1, x.0)) }
    long.sort_by(|a, b| b.0.cmp(&a.0)); for (t, l) in long.iter().take(15) { println!("  caught for {t} s: {l}") }
    c.ok("BOT-04", "enough windows to judge", n > 5000 * runs() as u32 / 16, n); c.done() }
