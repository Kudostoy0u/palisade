//! Where the game thinks a fallen player lies (pal_sim `Fallen`: his loot lands beside it) and where he is drawn (pal_character `Fall`).
use super::*;
use pal_core::{mesh::bbox, phys::{HeightField, Owner}, skeleton::J};
use pal_sim::{Sim, SimConfig};
use std::{f32::consts::TAU, sync::Arc};

const DT: f32 = 1.0 / 60.0;

/// A plain and two people on it; `wall`: 6 m long and 4 m high, its face 1.1 m from the middle towards -Z.
fn plain(wall: bool, steep: f32) -> Sim {
    let mut reg = MeshRegistry::new();
    reg.add("post", bbox(Vec3::ONE, 0.1, 1), vec![]);
    reg.add("block", bbox(vec3(6.0, 4.0, 1.0), 0.0, 1), vec![Shape::boxy(vec3(0.0, 2.0, 0.0), vec3(6.0, 4.0, 1.0))]);
    let block = WorldObject { mesh: reg.id("block"), pos: vec3(0.0, 5.0, -1.6), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Brick, solid: true };
    let place = |i: usize| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true };
    let mut hf = HeightField::flat(65, 32.0, 5.0);
    for k in 0..hf.h.len() {
        hf.h[k] += (hf.origin.x + (k % hf.n) as f32 * hf.spacing) * steep;
    }
    let terrain = Terrain { hf, splat_a: vec![], splat_b: vec![], tint: vec![] };
    let world = WorldData { terrain, objects: if wall { vec![block] } else { vec![] }, loot: vec![], pois: (0..5).map(place).collect(), water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, 5.0, 0.0) };
    let mut sim = Sim::new(Arc::new(world), &reg, &SimConfig { seed: 3, bots: 1, ground_start: true });
    sim.storm.active = false;
    sim
}

/// How far hips, chest and head lie from the line the game keeps clear, once he is down. `shot`: which way it flies.
fn apart(yaw: f32, shot: Vec3, run: Vec3) -> [f32; 3] {
    let mut s = plain(false, 0.0);
    for (i, p) in [shot * -30.0, Vec3::ZERO].into_iter().enumerate() {
        s.actors[i].mv = pal_move::MoveState::spawn(p + Vec3::Y * 5.0, yaw, MoveMode::Ground);
        s.actors[i].mv.grounded = true;
    }
    s.actors[1].mv.vel = run;
    let (mut anim, mut cue) = (Animator::new(), Cue::default());
    for _ in 0..60 {
        anim.update(&s.anim_input(1), DT, 0, &|_, _| 0.0);
    }
    s.harm(1, Some(0), 999.0, Vec3::Y * 6.0, None, true);
    cue.fall = Some(shot);
    for _ in 0..150 {
        cue.drive(&mut anim, yaw, None);
        anim.update(&s.anim_input(1), DT, 0, &|_, _| 0.0);
        let still: Vec<_> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, ..Default::default() }).collect();
        s.step(&still);
    }
    let body = s.actors[1].fallen.expect("he lies somewhere");
    let root = Mat4::from_translation(s.actors[1].mv.pos) * Mat4::from_rotation_y(yaw);
    [J::Hips, J::Chest, J::Head].map(|j| body.distance(root.transform_point3(anim.joints[j as usize].w_axis.truncate())))
}

#[test]
fn the_fallen_are_drawn_where_the_game_lays_them() {
    let flat = |a: f32| vec3(a.cos(), 0.0, a.sin());
    let mut all = vec![];
    for speed in [0.0, 3.0, 5.6, 7.8] {
        for k in 0..12 {
            for way in 0..if speed > 0.0 { 6 } else { 1 } {
                for yaw in [0.3, 2.0] {
                    let (shot, run) = (k as f32 / 12.0 * TAU, way as f32 / 6.0 * TAU);
                    all.push((apart(yaw, flat(shot), flat(run) * speed), format!("shot to {shot:.1}, run {speed} to {run:.1}, facing {yaw}")));
                }
            }
        }
    }
    // no further apart than with the falls of 24 December, 07:00
    for (n, (part, limit)) in [("hips", 0.02), ("chest", 0.02), ("head", 0.12)].into_iter().enumerate() {
        all.sort_by(|a, b| b.0[n].total_cmp(&a.0[n]));
        let mean = all.iter().map(|a| a.0[n]).sum::<f32>() / all.len() as f32;
        println!("fallen: {part} {:.2} m beside the line at most, {mean:.2} on average, {:.2} at the 95th of 100 ({})", all[0].0[n], all[all.len() / 20].0[n], all[0].1);
        assert!(all[0].0[n] < limit, "{part}: {:.2} m, {}", all[0].0[n], all[0].1);
    }
}

/// Hips, chest and head of somebody shot beside the wall or on a slope that rises towards +X, in the world, seen through the ground the game gives its figures. `looks`: does that see walls?
fn drawn(steep: Option<f32>, shot: Vec3, run: Vec3, looks: bool) -> ([Vec3; 3], [f32; 3]) {
    let mut s = plain(steep.is_none(), steep.unwrap_or(0.0));
    for (i, p) in [shot * -30.0, Vec3::ZERO].into_iter().enumerate() {
        s.actors[i].mv = pal_move::MoveState::spawn(p + Vec3::Y * (5.0 + p.x * steep.unwrap_or(0.0)), 0.3, MoveMode::Ground);
        s.actors[i].mv.grounded = true;
    }
    s.actors[1].mv.vel = run;
    let (mut anim, mut cue) = (Animator::new(), Cue::default());
    let root = |s: &Sim| Mat4::from_translation(s.actors[1].mv.pos) * Mat4::from_rotation_y(0.3);
    let mut step = |s: &Sim, anim: &mut Animator| {
        let (at, lying) = (root(s), looks && !s.actors[1].alive);
        anim.update(&s.anim_input(1), DT, 0, &|x, z| ground_at(&s.phys, at, at.inverse(), lying, x, z));
    };
    for _ in 0..60 {
        step(&s, &mut anim);
    }
    s.harm(1, Some(0), 999.0, Vec3::Y * 6.0, None, true);
    cue.fall = Some(shot);
    for _ in 0..150 {
        cue.drive(&mut anim, 0.3, None);
        step(&s, &mut anim);
        let still: Vec<_> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, ..Default::default() }).collect();
        s.step(&still);
    }
    let parts = [J::Hips, J::Chest, J::Head].map(|j| root(&s).transform_point3(anim.joints[j as usize].w_axis.truncate()));
    let body = s.actors[1].fallen.expect("he lies somewhere");
    (parts, parts.map(|p| body.distance(p)))
}

#[test]
fn nobody_falls_into_a_wall() {
    let flat = |a: f32| vec3(a.cos(), 0.0, a.sin());
    let deep = |p: &Vec3| if p.x.abs() < 3.0 && p.z > -2.1 { (-1.1 - p.z).max(0.0) } else { 0.0 };
    let mut worst = [0.0f32; 3];
    for looks in [false, true] {
        let (mut inside, mut off) = ([0; 3], (0.0f32, String::new()));
        worst = [0.0; 3];
        for speed in [0.0, 3.0, 6.5] {
            for k in 0..16 {
                for way in 0..3 {
                    let shot = k as f32 / 16.0 * TAU;
                    let run = shot + way as f32 / 3.0 * TAU;
                    let (parts, [beside, ..]) = drawn(None, flat(shot), flat(run) * speed, looks);
                    for n in 0..3 {
                        inside[n] += (deep(&parts[n]) > 0.02) as i32;
                        worst[n] = worst[n].max(deep(&parts[n]));
                    }
                    if beside > off.0 {
                        off = (beside, format!("shot to {shot:.1}, run {speed} to {run:.1}, hips {:.1}", parts[0]));
                    }
                }
            }
        }
        println!("fallen: wall seen {looks}: hips, chest, head inside it in {inside:?} of 144 falls, at most {worst:.2?} m; hips {:.2} m beside the line at most ({})", off.0, off.1);
    }
    assert!(worst.iter().all(|w| *w < 0.05), "inside the wall: {worst:.2?} m");
}

#[test]
fn on_a_slope_too_he_is_drawn_where_the_game_lays_him() {
    let flat = |a: f32| vec3(a.cos(), 0.0, a.sin());
    for steep in [0.2, 0.4] {
        let mut worst = [(0.0f32, String::new()), (0.0, String::new()), (0.0, String::new())];
        for speed in [0.0, 3.0, 6.5] {
            for k in 0..16 {
                for way in 0..3 {
                    let shot = k as f32 / 16.0 * TAU;
                    let run = shot + way as f32 / 3.0 * TAU;
                    let (_, off) = drawn(Some(steep), flat(shot), flat(run) * speed, true);
                    for n in 0..3 {
                        if off[n] > worst[n].0 {
                            worst[n] = (off[n], format!("shot to {shot:.1}, run {speed} to {run:.1}"));
                        }
                    }
                }
            }
        }
        println!("fallen: slope {steep}: hips, chest, head beside the line at most {worst:.2?}");
        assert!(worst[0].0 < 0.15, "slope {steep}: hips {:.2} m off, {}", worst[0].0, worst[0].1);
    }
}

/// A cellar: its floor lies 1 m below the terrain around it. He lies on that floor, not at the height of the grass.
#[test]
fn in_a_cellar_he_lies_on_its_floor() {
    let mut s = plain(false, 0.0);
    let floor = Shape::boxy(vec3(0.0, -0.2, 0.0), vec3(8.0, 0.4, 8.0));
    s.phys.add(&floor, Vec3::Y * 4.0, Quat::IDENTITY, 1.0, Owner::Object(0));
    let root = Mat4::from_translation(Vec3::Y * 4.0);
    let (mut anim, mut cue) = (Animator::new(), Cue::default());
    for i in 0..2 {
        s.actors[i].mv = pal_move::MoveState::spawn(vec3(0.0, 5.0, i as f32 * -30.0), 0.0, MoveMode::Ground);
        s.actors[i].mv.grounded = true;
    }
    for t in 0..210 {
        if t == 60 {
            s.harm(1, Some(0), 999.0, Vec3::Y * 6.0, None, true);
            cue.fall = Some(Vec3::X);
        }
        cue.drive(&mut anim, 0.0, None);
        let lying = !s.actors[1].alive;
        anim.update(&s.anim_input(1), DT, 0, &|x, z| ground_at(&s.phys, root, root.inverse(), lying, x, z));
    }
    assert!(!s.actors[1].alive);
    for j in [J::Hips, J::Chest, J::Head] {
        let y = anim.joints[j as usize].w_axis.y;
        assert!((0.0..0.45).contains(&y), "{j:?} lies {y:.2} m above the floor of the cellar");
    }
}
