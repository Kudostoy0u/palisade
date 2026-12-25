mod common;
use common::*;
use pal_core::{phys::Owner, *};
use pal_sim::*;
use pal_world::{building::*, out::Out};
use std::sync::Arc;

#[test]
fn last_wall_drops_storeys_in_order() {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::fill(&mut reg);
    for roof in [Roof::Gable, Roof::Flat] {
        let mut out = Out::new(&reg);
        let house = Bld::new("suburb", Use::House, 3, 2, 3, roof).at_y(Y).lined();
        let mut neighbour = house;
        neighbour.gx = 5;
        let info = assemble_info(&[house, neighbour], &mut out);
        let mut w = world(&reg, false);
        w.objects = out.objs;
        let w = Arc::new(w);
        let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 3, bots: 0, ground_start: true });
        let part = |i: usize| reg.asset(w.objects[i].mesh).name.rsplit('/').next().unwrap().split('.').next().unwrap();
        let level = |i: usize| w.objects[i].pos.y - Y;
        let mut walls = info[0].objs.clone().filter(|&i| {
            level(i).abs() < 0.05 && (part(i).starts_with("wall") || part(i).starts_with("inner_"))
        }).collect::<Vec<_>>();
        let last = walls.pop().unwrap();
        for i in walls { s.harm_solid(Owner::Object(i as u32), 10000., w.objects[i].pos); }
        run(&mut s, 30, |_, _, _| {});
        let floors = |height: f32| info[0].objs.clone().filter(move |&i| level(i) == height && matches!(part(i), "floor" | "floor_stairwell"));
        assert_eq!(floors(4.).count(), 6);
        assert!(floors(4.).all(|i| s.objects[i].alive));
        s.harm_solid(Owner::Object(last as u32), 10000., w.objects[last].pos);
        assert!(floors(4.).all(|i| s.objects[i].alive));
        run(&mut s, 6, |_, _, _| {});
        assert!(floors(4.).any(|i| !s.objects[i].alive));
        assert!(floors(8.).all(|i| s.objects[i].alive));
        run(&mut s, 90, |_, _, _| {});
        assert!(floors(0.).all(|i| s.objects[i].alive));
        assert!(info[1].objs.clone().all(|i| s.objects[i].alive));
        for i in info[0].objs.clone().filter(|&i| level(i) >= 4.) {
            assert!(!s.objects[i].alive && s.objects[i].colliders.is_empty(), "{} at {:?}", part(i), w.objects[i].pos);
        }
    }
}

#[test]
fn cutting_a_floor_bridge_drops_only_the_disconnected_side() {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::boxes_for(&mut reg);
    let mut out = Out::new(&reg);
    out.yaw("kit/suburb/wall", vec3(2.5, Y, 0.), 0., [255; 3]);
    for x in [2.5, 7.5, 12.5, 17.5] {
        out.yaw("kit/suburb/floor", vec3(x, Y + 4., 2.5), 0., [255; 3]);
    }
    let mut w = world(&reg, false);
    w.objects = out.objs;
    assert_eq!(w.objects.len(), 5);
    let mut s = Sim::new(Arc::new(w), &reg, &SimConfig { seed: 3, bots: 0, ground_start: true });
    s.harm_solid(Owner::Object(2), 10000., vec3(7.5, Y + 4., 2.5));
    let events = run(&mut s, 30, |_, _, _| {});
    assert!(s.objects[..2].iter().all(|o| o.alive));
    assert!(s.objects[2..].iter().all(|o| !o.alive && o.colliders.is_empty()));
    assert_eq!(count(&events, |e| matches!(e, GameEvent::ObjectDestroyed { .. })), 3);
}
