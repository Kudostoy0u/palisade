//! Wallpaper and pictures go with their wall, and only with theirs.
mod common;
use common::*;
use std::f32::consts::{FRAC_PI_2, PI};

fn thing(m: &str, p: Vec3, yaw: f32) -> WorldObject { WorldObject { harvest: None, solid: false, ..obj(m, p, yaw) } }
/// Something without a collider that hangs on walls: any lining will do for a picture as well.
fn paper(part: &str) -> String { format!("kit/suburb/lining_bed_{part}") }
/// Breaks an object the way the sim reports it, twice, and gives what has to vanish.
fn fell(t: &mut Set, object: u32) -> Vec<u32> { t.l.before(&mut t.s, &[InputFrame::default()]); t.s.objects[object as usize].alive = false; for _ in 0..2 { t.s.events.push(GameEvent::ObjectDestroyed { object, pos: Vec3::Y * Y, half: Vec3::ONE, surface: Surface::Wood }) } let n = t.s.events.len(); t.l.after(&mut t.s); assert_eq!(t.s.events.len(), n, "no event of their own"); t.s.events.clear(); let mut v = vec![]; t.l.drain_visible(|o, show| { assert!(!show); v.push(o) }); v.sort(); v }
#[test] fn they_go_with_their_own_wall() {
    // 0, 1: two panels of one wall. 2: round the corner. 3: an inner wall 0.3 m behind the first (a party wall). 4: the storey above
    let w = world(vec![obj("kit/suburb/wall", Vec3::ZERO, 0.0), obj("kit/suburb/wall_window", vec3(5.0, 0.0, 0.0), 0.0), obj("kit/suburb/wall", vec3(-2.5, 0.0, 2.5), FRAC_PI_2), obj("kit/suburb/inner_wall", vec3(0.0, 0.0, -0.3), 0.0), obj("kit/suburb/wall", vec3(0.0, 4.0, 0.0), 0.0),
        thing(&paper("wall"), Vec3::ZERO, 0.0), thing(&paper("inner_wall"), vec3(0.0, 0.0, -0.3), PI), thing(&paper("wall_window"), vec3(5.0, 0.0, 0.0), 0.0), thing(&paper("wall"), vec3(-2.5, 0.0, 2.5), FRAC_PI_2), thing(&paper("wall"), vec3(0.0, 4.0, 0.0), 0.0),
        thing(&paper("wall_half"), vec3(2.3, 1.7, 0.12), PI), thing(&paper("wall_half"), vec3(-2.38, 1.7, 0.3), FRAC_PI_2), thing(&paper("wall_half"), vec3(0.0, 1.5, 3.0), 0.0)]);
    let mut t = set(w, &[vec3(20.0, 0.0, 0.0)]); assert_eq!(fell(&mut t, 0), [5, 10]); assert_eq!(fell(&mut t, 0), [0u32; 0], "once"); assert_eq!(fell(&mut t, 3), [6]); assert_eq!(fell(&mut t, 2), [8, 11]); assert_eq!(fell(&mut t, 1), [7]); assert_eq!(fell(&mut t, 4), [9]); assert!(t.l.hung.all.iter().all(|x| x.1 != 12), "what stands in the room stays");
}
#[test] fn every_lining_and_curtain_of_the_island_has_its_wall() {
    let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); let a = hung::Hung::new(&w, reg()); let name = |i: u32| reg().asset(w.objects[i as usize].mesh).name.clone(); let all: Vec<u32> = (0..w.objects.len() as u32).filter(|i| { let n = name(*i); (n.contains("/lining_") || n.contains("/win_")) && reg().asset(w.objects[*i as usize].mesh).shapes.is_empty() }).collect();
    let on: std::collections::BTreeMap<u32, u32> = a.all.iter().map(|x| (x.1, x.0)).collect(); let lost: Vec<_> = all.iter().filter(|i| !on.contains_key(i)).collect(); let apart = all.iter().filter_map(|i| on.get(i).map(|k| w.objects[*k as usize].pos.distance(w.objects[*i as usize].pos))).fold(0.0, f32::max);
    println!("{} linings and curtains, {} without a wall, farthest from it {apart:.3} m, {} things in all", all.len(), lost.len(), a.all.len()); for i in lost.iter().take(5) { println!("  {} at {}", name(**i), w.objects[**i as usize].pos) } assert!(lost.is_empty()); assert_eq!(a.all, hung::Hung::new(&w, reg()).all);
}
#[test] fn inner_doors_have_leaves_of_their_own() {
    let mut r = fresh(); let leaf = r.asset(r.id("kit/suburb/door_panel")).clone(); let house = |r: &MeshRegistry| { let mut o = vec![]; for i in 0..12 { let p = vec3(i as f32 * 9.0 - 54.0, 0.0, 0.0); o.push(obj("kit/suburb/inner_door", p, 0.0)); o.push(obj("kit/suburb/wall_door", p + Vec3::Z * 30.0, 0.0)) } let mut w = world(o); let a = furnish(&mut w, r, 1); assert_eq!(a.hung, 24); let n = |r: &MeshRegistry| w.objects[24..].iter().map(|o| (o.pos.z < 10.0, r.asset(o.mesh).name.rsplit('/').next().unwrap().to_string())).collect::<Vec<_>>(); n(r) };
    let real = r.get("kit/suburb/door_inner").is_some(); if !real { assert!(house(&r).iter().all(|x| x.1 == "door_panel")) } for n in ["door_inner", "door_inner_b"] { if real { break } r.add_lods(&format!("kit/suburb/{n}"), leaf.lods.iter().map(|m| (m.clone(), 100.0)).collect(), leaf.shapes.clone()); } let l = house(&r); println!("{l:?}");
    assert_eq!(l, house(&r)); assert!(l.iter().all(|x| x.0 == x.1.starts_with("door_inner"))); assert!(l.iter().any(|x| x.1 == "door_inner") && l.iter().any(|x| x.1 == "door_inner_b")); assert!(is_door("kit/suburb/door_inner") && is_door("kit/brick/door_inner_b.c"));
}
#[test] fn they_hang_again_when_the_courier_leaves() {
    let mut t = set(world(vec![obj("kit/suburb/wall", Vec3::ZERO, 0.0), thing(&paper("wall"), Vec3::ZERO, 0.0)]), &[vec3(20.0, 0.0, 0.0)]); t.s.phase = Phase::Lobby; t.s.lobby_t = 1.0; t.s.harm_solid(Owner::Object(0), 1e6, Vec3::Y * Y); t.wait(5); let mut v = vec![]; t.l.drain_visible(|o, s| v.push((o, s))); assert_eq!(v, [(1, false)]);
    while t.s.phase == Phase::Lobby { t.wait(1) } t.wait(1); v.clear(); t.l.drain_visible(|o, s| v.push((o, s))); assert!(t.s.objects[0].alive); assert_eq!(v, [(1, true)]);
}
