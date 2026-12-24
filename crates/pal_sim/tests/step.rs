mod common;
use common::*;
use pal_core::*;
use pal_sim::*;

/// A trunk of 0.4 m radius at the origin, a thin post at `post`, the player `gap` metres from the bark, looking at it.
fn at_trunk(gap: f32, post: Option<Vec3>) -> Sim {
    let mut r = reg(); r.add("post", pal_core::mesh::bbox(vec3(0.12, 2.0, 0.12), 0.0, 1).at(Vec3::Y), vec![Shape::boxy(vec3(0.0, 1.0, 0.0), vec3(0.12, 2.0, 0.12))]); let mut w = world(&r, false);
    let mut put = |m: &str, p: Vec3, hp: Option<f32>| w.objects.push(WorldObject { mesh: r.id(m), pos: p, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: hp.map(|hp| Harvest { res: Resource::Wood, hp, yield_: 40 }), surface: Surface::Wood, solid: true });
    put("tree", vec3(0., Y, 0.), Some(4000.0)); if let Some(p) = post { put("post", p, None) }
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(200., Y, 0.); s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 0.4 + gap), 0.0, MoveMode::Ground); s.actors[0].selected = 0; s.blow_steps = true; s
}
fn bark(s: &Sim) -> Vec3 { vec3(0., s.actors[0].mv.pos.y + 1.3, 0.) }
/// The body steps in when the bark is far, the hit shapes go with it, it ends at exactly zero, and the capsule never moves.
#[test] fn the_body_steps_into_the_blow() {
    for gap in [0.8f32, 1.2, 1.6, 1.9] { let mut s = at_trunk(gap, None); let start = s.actors[0].mv.pos; let (mut most, mut jump, mut last) = (Vec3::ZERO, 0.0f32, Vec3::ZERO);
        for t in 0..90 { run(&mut s, 1, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].fire = t < 60; }); let a = &s.actors[0]; assert!((hit_shapes(a).body[1].0 - (a.mv.pos + a.step) - Vec3::Y * 0.2).length() < 1e-4, "the shapes stand where the body is drawn"); assert!(a.step.y == 0.0 && a.step.length() <= 0.4501); if a.step.length() > most.length() { most = a.step } jump = jump.max(a.step.distance(last)); last = a.step; }
        println!("step: {gap} m from the bark: {:.2} m towards it, {:.3} m per tick at most", -most.z, jump); assert_eq!(s.actors[0].step, Vec3::ZERO); assert!(s.actors[0].mv.pos.distance(start) < 1e-3); assert!(jump < 0.12, "{jump}"); if gap >= 1.6 { assert!(most.z < -0.3, "{most}") } }
}
/// A post in between stops him, a knock-out and a jump end it at once, and somebody who never swings never steps.
#[test] fn posts_jumps_and_the_end_stop_it() {
    let mut s = at_trunk(1.9, Some(vec3(0.12, Y, 1.85))); let mut most = 0.0f32; run(&mut s, 60, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].fire = true; }); for _ in 0..60 { run(&mut s, 1, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].fire = true; }); most = most.max(s.actors[0].step.length()) } println!("step: with a post 0.45 m ahead {most:.2} m"); assert!(most < 0.16, "{most}");
    let mut s = at_trunk(1.9, None); run(&mut s, 12, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].fire = true; }); assert!(s.actors[0].step.length() > 0.2); let p = s.actors[0].mv.pos; s.harm(0, None, 999.0, p, None, true); run(&mut s, 1, |_, _, _| {}); assert_eq!(s.actors[0].step, Vec3::ZERO);
    let mut s = at_trunk(1.9, None); run(&mut s, 60, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); }); assert_eq!(s.actors[0].step, Vec3::ZERO); let mut s = at_trunk(9.0, None); run(&mut s, 60, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].fire = true; }); assert_eq!(s.actors[0].step, Vec3::ZERO, "no step at thin air");
}
/// Switched off, nobody steps, and the shapes bow as the plain swing is drawn: the same whether something is in reach or not.
#[test] fn without_the_step_the_body_still_bows() {
    let mut s = at_trunk(1.6, None); s.blow_steps = false; let up = hit_shapes(&s.actors[0]).head.y; let mut low = up; for _ in 0..60 { run(&mut s, 1, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].fire = true; }); assert_eq!(s.actors[0].step, Vec3::ZERO); low = low.min(hit_shapes(&s.actors[0]).head.y) }
    println!("step: off, the head goes down by {:.2} m", up - low); assert!(up - low > 0.12);
    let bow = |gap: f32| { let mut s = at_trunk(gap, None); s.blow_steps = false; let (mut v, mut struck) = (vec![], false); for _ in 0..40 { run(&mut s, 1, |s, _, i| { let b = bark(s); look_at(s, 0, b, &mut i[0]); i[0].pitch = -0.25; i[0].fire = true; }); let a = &s.actors[0]; struck |= a.strike.is_some(); v.push(a.mv.pos.y + 1.68 - hit_shapes(a).head.y) } assert_eq!(struck, gap < 2.0); v }; // the same angle of view: looking down leans him over by itself
    for (a, b) in bow(1.6).iter().zip(bow(9.0)) { assert!((a - b).abs() < 1e-3, "{a} at the trunk, {b} into the air") }
}
/// Standing still, blows at a trunk and at a wall land with the new blow wherever they land with the old one, up to where the blade ends.
#[test] fn standing_still_no_blow_is_lost() {
    let hit = |what: &str, half: f32, gap: f32, high: f32, steps: bool| { let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id(what), pos: vec3(0.0, Y, 0.0), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 9000.0, yield_: 40 }), surface: Surface::Wood, solid: true });
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(200.0, Y, 0.0); s.actors[0].mv = pal_move::MoveState::spawn(vec3(0.0, Y, half + gap), 0.0, MoveMode::Ground); s.actors[0].selected = 0; s.blow_steps = steps;
        let ev = run(&mut s, 60, |s, t, i| { look_at(s, 0, vec3(0.0, Y + high, half), &mut i[0]); i[0].fire = t < 2; }); count(&ev, |e| matches!(e, GameEvent::HarvestHit { .. })) > 0 };
    for (what, half) in [("tree", 0.4), ("block", 0.5)] { for high in [0.4f32, 1.0, 1.5, 2.2, 2.8] { let far = |steps: bool| (6..52).map(|k| k as f32 * 0.05).filter(|g| hit(what, half, *g, high, steps)).collect::<Vec<_>>(); let (old, new) = (far(false), far(true)); let lost: Vec<f32> = old.iter().copied().filter(|g| !new.contains(g)).collect();
        println!("step: standing at a {what}, aiming {high} m high: today up to {:.2} m from the feet, new {:.2} m, lost {lost:.2?}", old.last().unwrap_or(&0.0), new.last().unwrap_or(&0.0)); assert!(lost.len() <= 3 && lost.iter().all(|g| *g > new.last().unwrap_or(&0.0) - 1e-3), "{what} {high}: a gap in {lost:?}"); } }
}
/// With the new blow switched on, a blow at a player stays the plain swing: no step, the same shapes and the same hit as with it off.
#[test] fn a_blow_at_a_player_does_not_step() {
    for (gap, run_at) in [(1.6f32, false), (2.3, false), (2.6, true)] { let play = |steps: bool| { let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -gap)]); s.blow_steps = steps; s.actors[0].selected = 0; let (mut v, mut hits) = (vec![], 0);
            for t in 0..70 { let ev = run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = t < 40; if run_at { i[0].mv = vec2(0.0, 1.0) } }); hits += count(&ev, |e| matches!(e, GameEvent::Damage { target: 1, .. })); assert_eq!(s.actors[0].step, Vec3::ZERO, "tick {t}"); v.push(format!("{:?}", hit_shapes(&s.actors[0]))) } (v, hits) };
        let (off, on) = (play(false), play(true)); assert!(off.1 > 0, "{gap}: no blow landed"); assert_eq!(off, on, "{gap}"); }
}
