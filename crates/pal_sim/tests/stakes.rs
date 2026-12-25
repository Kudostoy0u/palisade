mod common;
use common::*;
use pal_core::{phys::Owner, *};
use pal_sim::*;
use std::sync::Arc;

#[test]
fn carillon_walkways_and_local_failures() {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::fill(&mut reg);
    let w = Arc::new(pal_world::generate(7, &reg));
    let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 3, bots: 1, ground_start: true });
    let find = |name: &str| w.objects.iter().enumerate()
        .filter(|(_, o)| reg.asset(o.mesh).name == name).collect::<Vec<_>>();
    let hit = |s: &mut Sim, i: usize| {
        s.harm_solid(Owner::Object(i as u32), 10000., w.objects[i].pos);
        assert!(!s.objects[i].alive && s.objects[i].colliders.is_empty());
    };
    let floor = |s: &Sim, p: Vec3| {
        let ray = s.phys.raycast(p + Vec3::Y, Vec3::NEG_Y, 1.1, |_| false).expect("missing deck");
        assert!((ray.pos.y - p.y).abs() < 0.02, "{p:?} {ray:?}");
    };
    assert_eq!(find("city/stakes").len(), 4);
    assert_eq!(find("city/stake_span").len(), 12);
    for name in ["city/stake_floor", "city/stake_deck", "city/stake_span", "city/stake_landing"] {
        for (_, o) in find(name) { floor(&s, o.pos); }
    }
    let flights = find("city/stake_flight");
    assert_eq!(flights.len(), 10);
    for (_, o) in flights {
        floor(&s, o.pos + o.rot * vec3(0., 2., -1.58));
        floor(&s, o.pos + Vec3::Y);
    }
    // A falling player must come to rest on the visible planks. A ray
    // alone would miss a movement solver that tunnels through thin floors.
    let (span, deck) = find("city/stake_span").into_iter().find(|(_, o)| o.pos.z == -31.25).unwrap();
    s.actors[0].mv = pal_move::MoveState::spawn(deck.pos + Vec3::Y * 8., 0., MoveMode::Ground);
    run(&mut s, 65, |_, _, _| {});
    let feet = &s.actors[0].mv;
    assert!(feet.grounded && (feet.pos.y - deck.pos.y).abs() < 0.02, "{feet:?}");
    assert_eq!(feet.on, Some(Owner::Object(span as u32)));
    hit(&mut s, span);
    run(&mut s, 15, |_, _, _| {});
    assert!(s.actors[0].mv.pos.y < deck.pos.y - 0.3);
    let (panel, wall) = find("city/shaft").into_iter().find(|(_, o)| o.pos.y == 24. && o.pos.z == -50.).unwrap();
    hit(&mut s, panel);
    run(&mut s, 20, |_, _, _| {});
    assert!(find("city/stake_cap").iter().all(|(i, _)| s.objects[*i].alive));
    let (base, _) = find("city/stakes").into_iter().find(|(_, o)| o.pos.z == wall.pos.z).unwrap();
    hit(&mut s, base);
    run(&mut s, 120, |_, _, _| {});
    for (i, o) in find("city/stake_cap") {
        assert_eq!(s.objects[i].alive, o.pos.z != wall.pos.z);
    }
    // The beam still has one attached end. Only its own bell falls with it.
    let (beam, b) = find("city/stake_beam")[0];
    hit(&mut s, beam);
    run(&mut s, 10, |_, _, _| {});
    for (i, o) in find("city/bell") {
        assert_eq!(s.objects[i].alive, (o.pos - b.pos).length() > 1.);
    }
    for (i, _) in find("city/stakes") {
        if i != base { hit(&mut s, i); }
    }
    run(&mut s, 120, |_, _, _| {});
    for (i, o) in w.objects.iter().enumerate() {
        let n = &reg.asset(o.mesh).name;
        if n.starts_with("city/stake") || n == "city/shaft" || n == "city/bell" && o.pos.x == 110. {
            assert!(!s.objects[i].alive && s.objects[i].colliders.is_empty(), "{n} at {:?}", o.pos);
        }
    }
}
