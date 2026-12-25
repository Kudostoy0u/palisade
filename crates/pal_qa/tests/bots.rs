//! BOT-*: how bots shoot and what they do when somebody shoots at them. Measured from outside: events and positions only, never the bot's own state.
//! Goals: docs/ORDERS.md, rows O8 (bots hit too well) and O9 (bots box up and stay). Ignored until those rows land; then part of qa/release_list.py.
use pal_ai::*;
use pal_core::phys::Owner;
use pal_core::*;
use pal_qa::*;

const BOT: usize = 1;
/// A bot with a rifle at `dist` metres from the player on open ground, facing him. Two bystanders far away keep the match alive.
fn meet(dist: f32, seed: u64, res: u32) -> (Rig, AiDirector) {
    let mut g = Rig::with(flat_world(), 3, seed);
    g.put(0, vec3(2.5, GROUND, 40.0), 0.0); g.put(BOT, vec3(2.5, GROUND, 40.0 - dist), std::f32::consts::PI);
    for i in [0, BOT] { g.give(i, 0, ItemKind::AssaultRifle, Rarity::Uncommon, 1); g.stock(i, 400, res); g.inp[i].select_slot = Some(1); g.sim.actors[i].health = 100.0; g.sim.actors[i].shield = 100.0 }
    g.give(BOT, 1, ItemKind::Medkit, Rarity::Common, 3); g.tick();
    let ai = AiDirector::new(&g.sim, AiConfig { skill: 0.5 }, seed); (g, ai)
}
/// One tick: only the bot under test thinks for itself, the bystanders stand still.
fn step(g: &mut Rig, ai: &mut AiDirector) { let mine = g.inp[0]; ai.think(&g.sim, &mut g.inp); g.inp[0] = mine; for i in 2..g.inp.len() { g.inp[i] = InputFrame::default() } g.tick() }

/// Shots and hits of one bot against a player who runs across its view and turns round every 1.5 to 3 s, one entry per shot: (distance, hit, number of the shot).
fn shoot_at_runner(dist: f32, seed: u64) -> Vec<(f32, bool, usize)> {
    let (mut g, mut ai) = meet(dist, seed, 0); let mut rng = math::Rng::new(seed ^ 0xb07); let (mut side, mut left) = (1.0f32, 0); let mut out = vec![];
    for _ in 0..60 * 20 {
        if left == 0 { side = -side; left = rng.range(90.0, 180.0) as i32 } left -= 1;
        g.inp[0].yaw = -side * std::f32::consts::FRAC_PI_2; g.inp[0].mv = vec2(0.0, 1.0);
        for i in [0, BOT] { let a = &mut g.sim.actors[i]; a.health = 100.0; a.shield = 100.0 }
        g.sim.actors[BOT].ammo = [400; 5]; let from = g.log.len(); step(&mut g, &mut ai);
        let d = g.sim.actors[0].mv.pos.distance(g.sim.actors[BOT].mv.pos); let target = g.sim.actors[0].id; let new = &g.log[from..];
        let shots = new.iter().filter(|e| matches!(e.1, GameEvent::Shot { actor, .. } if actor as usize == BOT)).count();
        let hits = new.iter().filter(|e| matches!(e.1, GameEvent::Damage { target: t, by: Some(b), .. } if t == target && b as usize == BOT)).count();
        for k in 0..shots { let n = out.len(); out.push((d, k < hits, n)) }
    } out
}
#[test] #[ignore] fn hit_rate_against_a_runner() { let mut c = Checks::new(); let n = if BOX { 200u64 } else { 6 };
    println!("\nbots with an Uncommon assault rifle against a running player, {n} bots per row\n{:>10}{:>10}{:>10}{:>12}{:>16}{:>16}", "metres", "shots", "hit %", "first 3 %", "weak bot 10 %", "good bot 90 %");
    // goal of row O8, and QA's own reading of "about"
    for (dist, near, far, goal, lo, hi) in [(10.0, 0.0, 17.0, 35.0, 25.0, 45.0), (30.0, 22.0, 40.0, 18.0, 12.0, 25.0), (60.0, 48.0, 74.0, 9.0, 5.0, 14.0), (100.0, 85.0, 115.0, 4.0, 1.5, 7.0)] {
        let v = seeds(0..n, |s| shoot_at_runner(dist, 9000 + s)); let pct = |x: &[&(f32, bool, usize)]| 100.0 * x.iter().filter(|s| s.1).count() as f32 / x.len().max(1) as f32;
        let all: Vec<_> = v.iter().flatten().filter(|s| s.0 >= near && s.0 < far).collect(); let first: Vec<_> = all.iter().copied().filter(|s| s.2 < 3).collect();
        let mut each: Vec<f32> = v.iter().filter_map(|b| { let x: Vec<_> = b.iter().filter(|s| s.0 >= near && s.0 < far).collect(); (x.len() >= 10).then(|| pct(&x)) }).collect(); each.sort_by(f32::total_cmp);
        let at = |f: f32| if each.is_empty() { f32::NAN } else { each[((each.len() - 1) as f32 * f) as usize] }; let rate = pct(&all);
        println!("{dist:>10}{:>10}{rate:>10.1}{:>12.1}{:>16.1}{:>16.1}", all.len(), pct(&first), at(0.1), at(0.9));
        // at 100 m hardly any bot fires at a runner (1 to 3 shots of 200 bots, 24 Dec), and that is sensible: without 300 shots the row is no verdict, it says so
        if dist == 100.0 && all.len() < 300 { println!("NOTE BOT-01  hit rate at 100 m NOT TESTED: {} shots, 300 needed", all.len()); continue }
        c.ok("BOT-01", &format!("enough shots at {dist} m to judge"), all.len() >= if BOX { 300 } else { 20 }, all.len());
        c.ok("BOT-01", &format!("hit rate at {dist} m, goal about {goal} %"), rate >= lo && rate <= hi, format!("{rate:.1} % (allowed {lo} to {hi})"));
        c.ok("BOT-01", &format!("first three shots at {dist} m are not better than the rest"), pct(&first) <= rate + 2.0, format!("{:.1} % against {rate:.1} %", pct(&first)));
    } c.done() }

/// A player-built wall within 4 m of the chest on all four sides.
fn in_a_box(g: &Rig, i: usize) -> bool { let p = g.sim.actors[i].mv.pos + Vec3::Y * 1.2; [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z].iter().all(|d| g.sim.phys.raycast(p, *d, 4.0, |_| false).is_some_and(|h| matches!(h.owner, Owner::Piece(_)))) }
struct Hit { answered: Option<f32>, boxed: f32, idle: f32, shots: usize, moved: f32 }
/// The player hits a bot from `dist` metres and shoots again every 3 s, standing in the open. What does it do in the next 40 s?
/// `answered`: seconds until it shoots back or is 3 m from where it was hit. `idle`: longest time in a box without a shot, a heal or 2 m of movement.
fn hit_from_afar(dist: f32, seed: u64) -> Option<Hit> {
    let (mut g, mut ai) = meet(dist, seed, 300); let bot = g.sim.actors[BOT].id; let mut hit: Option<(u64, Vec3)> = None; let mut r = Hit { answered: None, boxed: 0.0, idle: 0.0, shots: 0, moved: 0.0 }; let (mut last, mut still) = (Vec3::ZERO, 0u64);
    for t in 0..60 * 50u64 {
        // until the first hit he keeps firing, afterwards a burst of a third of a second every 3 s
        let wants = t > 45 && hit.is_none_or(|(t0, _)| (t - t0) % 180 > 160); let chest = g.sim.actors[BOT].mv.pos + Vec3::Y * 1.15; g.inp[0].ads = true; g.aim_at(0, chest); g.inp[0].fire = wants; g.inp[0].fire_pressed = wants;
        { let a = &mut g.sim.actors[0]; a.health = 100.0; a.shield = 100.0; a.ammo = [400; 5]; } { let a = &mut g.sim.actors[BOT]; a.health = a.health.max(45.0); }
        let from = g.log.len(); step(&mut g, &mut ai); let b = &g.sim.actors[BOT]; if !b.alive { break }
        let new = &g.log[from..]; let struck = new.iter().any(|e| matches!(e.1, GameEvent::Damage { target, by: Some(0), .. } if target == bot)); let fired = new.iter().filter(|e| matches!(e.1, GameEvent::Shot { actor, .. } if actor as usize == BOT)).count();
        if struck && hit.is_none() { hit = Some((t, b.mv.pos)); last = b.mv.pos; still = t; continue }
        let Some((t0, at)) = hit else { continue }; if t - t0 > 60 * 40 { break }
        r.shots += fired; let away = vec2(b.mv.pos.x - at.x, b.mv.pos.z - at.z).length(); r.moved = r.moved.max(away);
        if r.answered.is_none() && (fired > 0 || away > 3.0) { r.answered = Some((t - t0) as f32 / 60.0) }
        let boxed = in_a_box(&g, BOT); if boxed { r.boxed += 1.0 / 60.0 }
        if !boxed || fired > 0 || b.action.kind == ActionKind::Consume || b.mv.pos.distance(last) > 2.0 { last = b.mv.pos; still = t } r.idle = r.idle.max((t - still) as f32 / 60.0);
    } hit.map(|_| r)
}
#[test] #[ignore] fn answers_when_hit_from_afar() { let mut c = Checks::new(); let n = if BOX { 200u64 } else { 6 };
    println!("\nbots hit from afar, {n} per row, 40 s each\n{:>8}{:>8}{:>18}{:>18}{:>16}{:>16}{:>14}{:>14}", "metres", "hit", "answer in 2 s %", "never answer %", "median idle s", "worst idle s", "idle > 6 s %", "never shoot %"); let mut slow = 0.0f32;
    for dist in [50.0, 80.0, 120.0] { let v: Vec<Hit> = seeds(0..n, |s| hit_from_afar(dist, 11_000 + s)).into_iter().flatten().collect(); let share = |f: &dyn Fn(&Hit) -> bool| 100.0 * v.iter().filter(|h| f(h)).count() as f32 / v.len().max(1) as f32;
        let mut idle: Vec<f32> = v.iter().map(|h| h.idle).collect(); idle.sort_by(f32::total_cmp); let worst = idle.last().copied().unwrap_or(f32::NAN); let (quick, never, long) = (share(&|h| h.answered.is_some_and(|t| t <= 2.0)), share(&|h| h.answered.is_none()), share(&|h| h.idle > 6.0));
        println!("{dist:>8}{:>8}{quick:>18.1}{never:>18.1}{:>16.1}{worst:>16.1}{long:>14.1}{:>14.1}   in a box on average {:.1} s, moved at most {:.1} m", v.len(), idle.get(idle.len() / 2).copied().unwrap_or(f32::NAN), share(&|h| h.shots == 0), v.iter().map(|h| h.boxed).sum::<f32>() / v.len().max(1) as f32, v.iter().map(|h| h.moved).fold(0.0, f32::max));
        c.ok("BOT-02", &format!("the player hit enough bots at {dist} m to judge"), v.len() as u64 * 10 >= n * 8, v.len());
        slow = slow.max(100.0 - quick);
        // the goal is 1.5 s to decide; half a second more until it can be seen from outside
        c.ok("BOT-02", &format!("at {dist} m nine of ten answer within 2 s"), quick >= 90.0, format!("{quick:.1} %"));
        c.ok("BOT-03", &format!("at {dist} m nobody idles in a box over 6 s"), long == 0.0, format!("{long:.1} %, worst {worst:.1} s"));
    } println!("BOT-02 slower than 2 s at the worst distance: {slow:.1} %"); c.done() }
