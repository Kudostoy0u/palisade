//! S11: how long two living people stand closer than 0.8 m, over whole squad matches.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

/// Longer runs: `PAL_CROWD_MATCHES` matches of `PAL_CROWD_SECS` seconds.
fn number(name: &str, usual: u64) -> u64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual) }

#[test]
fn people_keep_out_of_one_another() {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let (matches, secs) = (number("PAL_CROWD_MATCHES", 2), number("PAL_CROWD_SECS", 90));
    let (mut kinds, mut early) = ([0u64; 4], 0u64);
    // who stands in something solid, and how often with somebody next to him: a push into a wall would show here
    let (mut stuck, mut stuck_together, mut hits) = (0u64, 0u64, vec![]);
    let (mut people, mut near, mut own, mut others, mut by_player, mut longest) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u32);
    for seed in 0..matches {
        let plan = TeamPlan::new(TeamSize::Squad, 4, 50);
        let config = SimConfig { seed: 700 + seed, bots: plan.actors() as u32 - 1, ground_start: true };
        let mut sim = Sim::with_mode(world.clone(), &reg, &config, &plan, MatchMode { team: plan.size, build: true });
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_teams(&plan);
        let n = sim.actors.len();
        let mut inputs = vec![InputFrame::default(); n];
        let mut held = vec![0u32; n * n];
        for tick in 0..secs * 60 {
            ai.think(&sim, &mut inputs);
            // the person runs in wide circles, so that his mates follow him
            inputs[0] = InputFrame { mv: Vec2::Y, sprint: tick % 1200 < 700, yaw: tick as f32 * 0.002, ..Default::default() };
            sim.step(&inputs);
            sim.events.clear();
            let on_foot = |a: &Actor| a.alive && a.down.is_none() && a.mv.mode == MoveMode::Ground && a.mv.grounded && !a.mv.swimming;
            people += sim.actors.iter().filter(|a| on_foot(a)).count() as u64;
            let mut beside = vec![false; n];
            for i in 0..n {
                for j in i + 1..n {
                    let (a, b) = (&sim.actors[i], &sim.actors[j]);
                    let d = a.mv.pos - b.mv.pos;
                    let close = on_foot(a) && on_foot(b) && d.y.abs() < 1.5 && d.with_y(0.0).length() < 0.8;
                    beside[i] |= d.length() < 1.3;
                    beside[j] |= d.length() < 1.3;
                    let run = &mut held[i * n + j];
                    *run = if close { *run + 1 } else { 0 };
                    if !close { continue }
                    near += 2;
                    longest = longest.max(*run);
                    by_player += (i == 0) as u64;
                    let (u, v) = (a.mv.vel.with_y(0.0), b.mv.vel.with_y(0.0));
                    let kind = if u.length() < 0.5 && v.length() < 0.5 { 0 } else if u.length() < 0.5 || v.length() < 0.5 { 1 } else if u.normalize().dot(v.normalize()) > 0.7 { 2 } else { 3 };
                    kinds[kind] += 2;
                    early += (tick < 1200) as u64 * 2;
                    if sim.mates(i as u32, j as u32) { own += 2 } else { others += 2 }
                }
            }
            for (a, beside) in sim.actors.iter().zip(&beside).filter(|(a, _)| on_foot(a)) {
                hits.clear();
                sim.phys.capsule_contacts(a.mv.pos + Vec3::Y * 0.9, a.mv.pos + Vec3::Y * 1.2, 0.3, &mut hits, |_| false);
                if hits.iter().any(|h| h.depth > 0.12) {
                    stuck += 1;
                    stuck_together += *beside as u64;
                }
            }
        }
    }
    let share = |k: u64| 100.0 * k as f64 / people.max(1) as f64;
    println!("CROWD {matches} squad matches of {secs} s: under 0.8 m for {:.3} % of the time on foot (mates {:.3} %, opponents {:.3} %), with the player {:.1} s, longest {:.1} s",
        share(near), share(own), share(others), by_player as f64 / 60.0, longest as f64 / 60.0);
    println!("CROWD   more than 12 cm inside something solid: {:.4} % of the time, with somebody beside {:.4} %", share(stuck), share(stuck_together));
    println!("CROWD   both standing {:.3} %, one standing {:.3} %, running the same way {:.3} %, crossing {:.3} %; in the first 20 s {:.3} %", share(kinds[0]), share(kinds[1]), share(kinds[2]), share(kinds[3]), share(early));
    // 20 matches of 300 s: 0.17 %, nobody in a wall with somebody beside him; without the push see docs/ORDERS.md S11
    assert!(share(near) < 0.6 || !pal_move::APART, "under 0.8 m for {:.3} % of the time", share(near));
    assert!(share(stuck_together) < 0.01, "in something solid beside somebody: {:.4} %", share(stuck_together));
}
