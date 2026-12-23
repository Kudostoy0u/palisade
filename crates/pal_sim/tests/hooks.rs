//! What feature crates (fuel stops, vehicles, fish) use to act on the sim from outside.
mod common;
use common::*;
use pal_core::{phys::Owner, *};
use pal_sim::*;
use GameEvent as E;

const TANK: u32 = pal_core::sandbox::SANDBOX_PROP + 5;
/// Actor 0 at the origin, a metal tank 6 m in front of it.
fn tank(id: u32, z: f32) -> Sim { let mut s = arena(&[Vec3::ZERO, vec3(60., 0., 0.)]); s.phys.add(&Shape::boxy(vec3(0., 1., 0.), vec3(2., 2., 1.)), vec3(0., Y, z), Quat::IDENTITY, 1.0, Owner::Prop(id)); s }
/// Look at the tank's middle and fire once; every hit reported until `ticks` later.
fn shoot(s: &mut Sim, z: f32, ticks: usize) -> Vec<PropHit> { let mut v = vec![]; for t in 0..ticks { let mut i = idle(s); look_at(s, 0, vec3(0., Y + 1.0, z), &mut i[0]); i[0].fire = t == 0; s.step(&i); v.extend(s.prop_hits.iter().copied()); } v }

#[test] fn harm_follows_the_rules_of_the_sim() {
    let mut s = arena(&[Vec3::ZERO, vec3(9., 0., 0.), vec3(20., 0., 0.), vec3(30., 0., 0.)]); let p = s.actors[1].center(); s.actors[1].shield = 30.0;
    assert!(s.harm(1, Some(0), 50.0, p, None, false)); let a = &s.actors[1]; assert_eq!((a.shield, a.health, s.actors[0].damage_dealt), (0.0, 80.0, 50.0)); assert_eq!(count(&s.events, |e| matches!(e, E::ShieldBreak { actor: 1, .. })), 1);
    assert!(s.harm(1, None, 500.0, p, Some(ItemKind::Grenade), false)); assert!(!s.actors[1].alive && s.actors[0].kills == 1, "credit stays with the last one who hurt it"); assert_eq!(count(&s.events, |e| matches!(e, E::Eliminated { actor: 1, by: Some(0), item: Some(ItemKind::Grenade), .. })), 1);
    s.actors[2].shield = 50.0; assert!(s.harm(2, Some(2), 10.0, p, None, true)); assert_eq!((s.actors[2].shield, s.actors[2].health), (50.0, 90.0), "direct goes past the shield");
    for (t, by, x) in [(1, Some(0), 5.0), (77, None, 5.0), (2, None, f32::NAN), (2, None, -3.0), (2, None, 0.0)] { assert!(!s.harm(t, by, x, p, None, false), "{t} {x}") } assert!(s.harm(2, Some(999), 1.0, p, None, false), "an unknown culprit is nobody");
    s.phase = Phase::Lobby; assert!(!s.harm(2, None, 5.0, p, None, false)); s.phase = Phase::Playing; assert!(s.harm(2, None, f32::INFINITY, p, None, false) && s.harm(3, None, 999.0, p, None, false)); assert_eq!((s.phase, s.winner), (Phase::Over, Some(0)), "the last elimination ends the match");
}
#[test] fn props_report_who_hit_them_and_how_hard() {
    let g = |k| gun(k, Rarity::Common).unwrap();
    let mut s = tank(TANK, -6.0); arm(&mut s, 0, ItemKind::AssaultRifle); let v = shoot(&mut s, -6.0, 20); assert_eq!(v.len(), 1, "one shot, one entry, gone with the next step"); let h = v[0]; assert_eq!((h.prop, h.by, h.structure), (TANK, Some(0), g(ItemKind::AssaultRifle).structure)); assert!((h.dmg - g(ItemKind::AssaultRifle).damage).abs() < 0.01 && h.nrm.z > 0.99 && (h.pos.z - (-5.5)).abs() < 0.01, "{h:?}");
    let mut s = tank(TANK, -4.0); arm(&mut s, 0, ItemKind::PumpShotgun); s.actors[0].ads = 1.0; let v = shoot(&mut s, -4.0, 20); let p = g(ItemKind::PumpShotgun); assert_eq!(v.len(), 1); let n = v[0].structure / p.structure; assert!(n > 5.0 && (v[0].dmg / p.damage - n).abs() < 0.1 * n, "pellets add up: {:?}", v[0]);
    let mut s = tank(TANK, -14.0); arm(&mut s, 0, ItemKind::Sniper); let v = shoot(&mut s, -14.0, 40); assert_eq!((v.len(), v[0].by, v[0].dmg), (1, Some(0), g(ItemKind::Sniper).damage));
    let mut s = tank(TANK, -14.0); arm(&mut s, 0, ItemKind::Launcher); let v = shoot(&mut s, -14.0, 90); assert_eq!((v.len(), v[0].prop, v[0].by), (1, TANK, Some(0))); assert!(v[0].dmg > 50.0 && v[0].structure > 50.0);
    let mut s = tank(TANK, -2.0); s.actors[0].selected = 0; let v = shoot(&mut s, -2.0, 30); assert_eq!((v.len(), v[0].by), (1, Some(0)), "pickaxe");
    let mut s = tank(pal_core::vehicle::VEHICLE_PROP + 1, -6.0); arm(&mut s, 0, ItemKind::AssaultRifle); assert_eq!(shoot(&mut s, -6.0, 20).len(), 1, "vehicles too");
    let mut s = tank(3, -6.0); arm(&mut s, 0, ItemKind::AssaultRifle); assert!(shoot(&mut s, -6.0, 20).is_empty(), "lockers do not");
}
#[test] fn harm_solid_reaches_everything_static() {
    let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("tree"), pos: vec3(9., Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 100.0, yield_: 10 }), surface: Surface::Wood, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); let p = vec3(9., Y + 1., 0.);
    s.harm_solid(Owner::Object(0), 60.0, p); assert!(s.objects[0].alive); s.harm_solid(Owner::Object(0), f32::NAN, p); s.harm_solid(Owner::Object(0), 60.0, p); assert!(!s.objects[0].alive); for o in [Owner::Object(9999), Owner::Piece(9999), Owner::Prop(9999), Owner::Terrain] { s.harm_solid(o, 10.0, p) }
    let id = s.build.place(&pal_build::Placement { key: pal_build::SlotKey { kind: PieceKind::Wall, cell: ivec3(4, 1, 4), edge: 0 }, rot: 0, valid: true }, Resource::Wood, 0, &mut s.phys).expect("placed"); s.events.clear(); s.harm_solid(Owner::Piece(id), 9999.0, p); assert_eq!(count(&s.events, |e| matches!(e, E::PieceDestroyed { piece, .. } if *piece == id)), 1);
    s.harm_solid(Owner::Prop(TANK), 80.0, p); assert_eq!((s.prop_hits.len(), s.prop_hits[0].by, s.prop_hits[0].structure), (1, None, 80.0)); let i = idle(&s); s.step(&i); assert!(s.prop_hits.is_empty());
}
#[test] fn outside_effects_scale_speed_and_squall() {
    let far = |k: f32| { let mut s = arena(&[Vec3::ZERO, vec3(60., 0., 0.)]); s.actors[0].ext_speed = k; run(&mut s, 120, |_, _, i| i[0].mv = Vec2::Y); -s.actors[0].mv.pos.z }; let base = far(1.0); assert!((far(1.25) / base - 1.25).abs() < 0.03 && (far(0.5) / base - 0.5).abs() < 0.03, "{base}"); assert!((far(f32::NAN) - base).abs() < 1e-3 && far(1e9) < base * 3.2);
    let lost = |k: f32| { let mut s = arena(&[vec3(500., 0., 0.), Vec3::ZERO]); s.storm.active = true; s.storm.center = Vec2::ZERO; s.storm.radius = 100.0; s.storm.dps = 4.0; s.storm.timer = 500.0; s.actors[0].ext_storm = k; let ev = run(&mut s, 190, |_, _, _| {}); (100.0 - s.actors[0].health, count(&ev, |e| matches!(e, E::StormDamage { actor: 0 }))) };
    assert_eq!((lost(1.0), lost(0.5), lost(0.0), lost(f32::NAN)), ((12.0, 3), (6.0, 3), (0.0, 0), (12.0, 3)));
}
