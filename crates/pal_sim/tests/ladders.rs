mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

#[test]
fn cable_tower_up_pause_across_and_back_down() {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::fill(&mut reg);
    let mut w = world(&reg, false);
    let yaw = 1.17;
    let rot = Quat::from_rotation_y(yaw);
    let base = vec3(-402., Y + 0.4, -481.);
    w.objects.push(WorldObject { mesh: reg.id("high/cable_tower"), pos: base, rot, scale: 1., tint: [255; 4], harvest: None, surface: Surface::Metal, solid: true });
    let mut s = Sim::new(Arc::new(w), &reg, &SimConfig { seed: 3, bots: 1, ground_start: true });
    s.storm.active = false;
    s.actors[0].mv = pal_move::MoveState::spawn(base + rot * vec3(0.22, -0.4, 4.), yaw, MoveMode::Ground);
    let walk = |s: &mut Sim, ticks, dir| { run(s, ticks, |_, _, inputs| inputs[0].mv.y = dir); };
    walk(&mut s, 80, 1.);
    let pause = s.actors[0].mv.pos;
    assert!((3.0..4.5).contains(&(pause.y - base.y)), "{pause}");
    walk(&mut s, 120, 0.);
    assert!(s.actors[0].mv.pos.distance(pause) < 0.02);
    for _ in 0..150 {
        walk(&mut s, 1, 1.);
        if !s.actors[0].mv.on_ladder { break }
    }
    walk(&mut s, 20, 0.);
    let deck = &s.actors[0].mv;
    assert!(deck.grounded && (deck.pos.y - base.y - 9.45).abs() < 0.02, "{deck:?}");
    walk(&mut s, 215, -1.);
    let ground = &s.actors[0].mv;
    assert!(ground.grounded && (ground.pos.y - Y).abs() < 0.01, "{ground:?}");
    assert_eq!(s.actors[0].health, 100.);
}
