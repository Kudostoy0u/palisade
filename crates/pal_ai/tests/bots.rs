//! Whole-bot tests on the generated island (stand-in meshes): matches finish at a healthy pace, runs repeat exactly, generic use works.
use pal_ai::*;
use pal_core::{interact::*, *};
use pal_sim::*;
use std::sync::{Arc, OnceLock};

fn island() -> &'static (MeshRegistry, Arc<WorldData>) { static W: OnceLock<(MeshRegistry, Arc<WorldData>)> = OnceLock::new(); W.get_or_init(|| { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = pal_world::generate(1, &r); (r, Arc::new(w)) }) }
fn start(seed: u64, bots: usize, ground: bool) -> (Sim, AiDirector, Vec<InputFrame>) { let (r, w) = island(); let s = Sim::new(w.clone(), r, &SimConfig { seed, bots: bots as _, ground_start: ground }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); ai.drive(&s, 0, true); let n = s.actors.len(); (s, ai, vec![InputFrame::default(); n]) }

/// From the Courier to the last one standing. Limits are wide: they catch a broken pace, not a tuned one.
#[test] fn full_matches_have_a_healthy_pace() {
    for seed in [11, 12, 13] {
        let (mut s, mut ai, mut inp) = start(seed, 49, false); let (mut armed, mut early, mut landed) = (0, 50, 0.0f32);
        while s.phase != Phase::Over && s.time < 1200.0 { ai.think(&s, &mut inp); for i in &inp { assert!(i.yaw.is_finite() && i.pitch.is_finite() && i.mv.is_finite() && i.mv.length() < 1.5) } s.step(&inp); s.events.clear();
            if s.actors.iter().any(|a| a.alive && matches!(a.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide)) || s.phase == Phase::Lobby { landed = s.time } else if (s.time - landed - 45.0).abs() < DT { armed = s.actors.iter().filter(|a| a.alive && loot::armed(a)).count(); } else if (s.time - landed - 180.0).abs() < DT { early = s.alive() } }
        println!("seed {seed}: {:.1} min, armed 45 s after landing {armed}, alive after 3 min {early}", s.time / 60.0);
        assert!(s.phase == Phase::Over, "seed {seed} never ended"); assert!(s.time > 11.0 * 60.0, "over after {:.1} min", s.time / 60.0); assert!(armed >= 30, "only {armed} armed"); assert!((22..=45).contains(&early), "{early} alive after three minutes");
    }
}
#[test] fn same_seed_same_match() {
    let run = || { let (mut s, mut ai, mut inp) = start(5, 49, false); let mut h = 0xcbf2_9ce4_8422_2325u64; while s.time < 240.0 { ai.think(&s, &mut inp); s.step(&inp); s.events.clear(); if s.tick % 30 == 0 { for a in &s.actors { for v in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.health, a.mv.yaw] { h = (h ^ v.to_bits() as u64).wrapping_mul(0x100_0000_01b3) } } } } (h, s.alive()) };
    assert_eq!(run(), run());
}
/// A made-up machine gives shield after holding the key: a hurt bot walks there and completes it without any code for that machine.
#[test] fn uses_whatever_a_feature_offers() {
    for hold in [0.0, 0.8] {
        let (mut s, mut ai, mut inp) = start(3, 1, true); ai.drive(&s, 0, false); let p = s.actors[1].mv.pos; let t = UseTarget { owner: UseOwner::Sandbox, id: 7 };
        let g = (0..40).filter_map(|k| { let q = p + vec3((k as f32 * 2.4).cos(), 0.0, (k as f32 * 2.4).sin()) * 9.0; ai.nav().nearest(&s.phys, vec3(q.x, s.phys.ground(q.x, q.z), q.z), 2.0) }).find(|q| ai.nav().line_walk(&s.phys, p, *q)).expect("open ground"); let pos = g + Vec3::Y * 0.8;
        ai.uses = vec![UseSpot { target: t, pos, reach: USE_REACH, hold, loot: 400.0, health: 0.0, shield: 100.0 }]; let mut done = false;
        for _ in 0..60 * 25 { s.storm.active = false; ai.think(&s, &mut inp); inp[0] = InputFrame::default(); if s.actors[1].alive { s.offer(1, UseOffer { target: t, pos, reach: USE_REACH, bias: 0.0, hold, title: "Tank", verb: "Drink", rarity: None, enabled: true }) } s.step(&inp); if s.used.iter().any(|u| u.actor == 1 && u.target == t) { done = true; break } }
        assert!(done, "hold {hold}: never used it, last act {:?} {:.1} m away", ai.bot(1).map(|b| b.act), s.actors[1].mv.pos.distance(pos));
    }
}
#[test] fn calm_and_outside_noise() {
    let (s, mut ai, mut inp) = start(4, 3, true); assert!(!ai.is_calm(99)); ai.drive(&s, 0, false); assert!(!ai.is_calm(0)); ai.noise(0, vec3(f32::NAN, 0.0, 0.0), 10.0); ai.noise(0, s.actors[1].mv.pos, 20.0); ai.mark_dirty(vec3(-1.0, 0.0, -1.0), Vec3::ONE); ai.set_doors(&s, &[0, 5, u32::MAX]); ai.think(&s, &mut inp);
}
/// Dropped into deep water next to an enemy: swims to land without wasting a button on weapons, tools or building.
#[test] fn swims_out_and_nothing_else() {
    let (mut s, mut ai, mut inp) = start(6, 2, true); ai.drive(&s, 0, false); let h = pal_core::WORLD_HALF - 40.0;
    let spot = (0..4000).map(|k| { let a = k as f32 * 2.39996; let r = h * (k as f32 / 4000.0).sqrt(); vec2(a.cos(), a.sin()) * r }).find(|q| ai.nav().deep_water(&s.phys, q.x, q.y) && (0..8).any(|i| { let e = *q + Vec2::from_angle(i as f32 * 0.785) * 30.0; !ai.nav().deep_water(&s.phys, e.x, e.y) })).expect("deep water near a shore");
    for i in [1usize, 2] { let m = &mut s.actors[i].mv; m.pos = vec3(spot.x + i as f32 * 3.0, 0.0, spot.y); m.vel = Vec3::ZERO; m.mode = MoveMode::Ground }
    let mut swam = 0; for _ in 0..60 * 40 { ai.think(&s, &mut inp); inp[0] = InputFrame::default(); let was = s.actors[1].mv.swimming; if was { swam += 1; let i = &inp[1]; assert!(!i.fire && !i.fire_pressed && !i.use_held && !i.reload_pressed && !i.edit_pressed && i.build_piece.is_none() && i.select_slot.is_none(), "{i:?}") } s.step(&inp); if swam > 0 && s.actors[1].alive && s.actors[1].mv.grounded && !s.actors[1].mv.swimming { break } }
    println!("swam {:.1} s", swam as f32 / 60.0); assert!(swam > 10, "never in the water"); assert!(!s.actors[1].mv.swimming, "still swimming at {}", s.actors[1].mv.pos);
}
