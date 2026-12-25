//! Whoever crouches in a heap of leaves is not noticed from afar (`AiDirector::hide`).
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

/// Does the bot notice the person `gap` metres in front of it within three seconds?
fn notices(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, gap: f32, hidden: bool) -> Option<bool> {
    let mut sim = Sim::new(world.clone(), reg, &SimConfig { seed, bots: 1, ground_start: true });
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.8 }, seed);
    ai.drive(&sim, 0, false);
    let mut inputs = vec![InputFrame::default(); sim.actors.len()];
    let here = sim.actors[1].mv.pos;
    // open ground on the same level, seen from the eyes of the bot
    let clear = |p: &Vec3| (p.y - here.y).abs() < 0.5 && sim.phys.line_clear(here + Vec3::Y * 1.6, *p + Vec3::Y, |_| false);
    let spots = (0..16).map(|k| here + math::yaw_dir(k as f32 * 0.39) * gap);
    let spot = spots.map(|p| vec3(p.x, sim.phys.ground(p.x, p.z), p.z)).find(clear)?;
    for _ in 0..60 * 3 {
        sim.storm.active = false;
        // both stay where they are, the bot looks at the person
        sim.actors[0].mv.pos = spot;
        sim.actors[1].mv.pos = here;
        sim.actors[1].mv.yaw = math::dir_to_yaw_pitch(spot - here).0;
        if hidden {
            ai.hide(&[true]);
        }
        ai.think(&sim, &mut inputs);
        if ai.bot(1).is_some_and(|b| b.senses.get(0).is_some_and(|k| k.visible)) {
            return Some(true);
        }
        inputs[0] = InputFrame::default();
        sim.step(&inputs);
        sim.events.clear();
    }
    Some(false)
}

#[test]
fn leaves_hide_beyond_four_metres() {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let count = |gap: f32, hidden: bool| {
        let seen: Vec<bool> = (1..=20).filter_map(|seed| notices(&world, &reg, seed, gap, hidden)).collect();
        println!("{gap} m, hidden {hidden}: noticed by {} of {}", seen.iter().filter(|s| **s).count(), seen.len());
        (seen.iter().filter(|s| **s).count(), seen.len())
    };
    let (open, all) = count(10.0, false);
    assert!(all >= 10 && open * 10 >= all * 9, "in the open at 10 m only {open} of {all}");
    assert_eq!(count(10.0, true).0, 0, "noticed in the leaves at 10 m");
    let (near, all) = count(2.5, true);
    assert!(near * 10 >= all * 9, "at 2.5 m only {near} of {all}");
}
