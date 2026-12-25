//! N5: the first picture of a match on the island. 50 people, 40 seeds.
mod common;
use common::*;
use pal_core::{scene::Camera, *};
use pal_move::{CamInput, CameraRig};
use pal_sim::*;
use std::{sync::Arc, time::Instant};

const SEEDS: u64 = 40;

/// The real camera rig behind the player, once it has settled.
fn camera(s: &Sim) -> Camera {
    let m = &s.actors[0].mv;
    let i = CamInput { pos: m.pos, yaw: m.yaw, pitch: m.pitch, mode: m.mode, crouch: false, sprint: false, ads: 0.0, scoped: false, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: Vec3::ZERO };
    let mut rig = CameraRig::default();
    (0..90).map(|_| rig.update(&i, &s.phys, DT)).last().unwrap()
}

#[test]
fn first_picture_on_the_island() {
    let mut r = MeshRegistry::new();
    pal_world::proxy::fill(&mut r);
    let w = Arc::new(pal_world::generate(1, &r));
    let (mut near, mut lens_near, mut spots, mut slow, mut far) = (f32::MAX, f32::MAX, vec![], 0.0f32, 0.0f32);
    for seed in 0..SEEDS {
        let t = Instant::now();
        let s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 49, ground_start: false });
        slow = slow.max(t.elapsed().as_secs_f32());
        let feet: Vec<Vec2> = s.actors.iter().map(|a| vec2(a.mv.pos.x, a.mv.pos.z)).collect();
        for i in 0..feet.len() {
            for j in 0..i {
                near = near.min(feet[i].distance(feet[j]));
            }
        }
        let cam = camera(&s);
        let me = &s.actors[0].mv;
        assert!(cam.pos.distance(me.pos + Vec3::Y * 1.76) > 4.3, "seed {seed}: something pushes the lens in");
        let mut hits = vec![];
        s.phys.capsule_contacts(cam.pos, cam.pos, 5.9, &mut hits, |_| false);
        assert!(hits.is_empty(), "seed {seed}: {:?} beside the lens", hits[0].owner);
        for a in &s.actors[1..] {
            lens_near = lens_near.min(a.mv.pos.with_y(0.0).distance(cam.pos.with_y(0.0)) - 0.35);
        }
        let (c, _) = s.waiting_courier().unwrap_or_else(|| panic!("seed {seed}: no Courier"));
        let p = cam.rot.inverse() * (c - cam.pos);
        let (x, y) = (p.x / -p.z / (0.5 * cam.fov_y).tan() / 1.6, p.y / -p.z / (0.5 * cam.fov_y).tan());
        assert!(p.z < 0.0 && x.abs() < 0.6 && y.abs() < 0.8, "seed {seed}: Courier at {x:.2}, {y:.2} of the picture");
        assert!(s.phys.line_clear(cam.pos, c, |_| false), "seed {seed}: Courier hidden");
        for k in -4..=4 {
            let hit = s.phys.raycast(cam.pos, math::yaw_dir(me.yaw + k as f32 * 0.1), 20.0, |_| false);
            assert!(hit.is_none(), "seed {seed}: {:?} in front of the view", hit.map(|h| (h.owner, h.t)));
        }
        let lobby = vec2(s.world.lobby.x, s.world.lobby.z);
        far = far.max(feet.iter().map(|f| f.distance(lobby)).fold(0.0, f32::max));
        spots.push(feet[0].round().as_ivec2().to_array());
    }
    spots.sort();
    spots.dedup();
    println!("closest pair {near:.2} m, closest person to the lens {lens_near:.2} m, {} places for {SEEDS} seeds, farthest person {far:.0} m from the start point, slowest start {slow:.2} s", spots.len());
    println!("places {spots:?}");
    assert!(near >= 2.5 && lens_near >= 8.5 && spots.len() >= 3);
}

/// Where the player waits changes nothing in the match: the generator stands where the old way of choosing spots leaves it.
#[test]
fn the_match_draws_the_same_numbers() {
    let r = reg();
    let w = Arc::new(world(&r, true));
    let new = || Sim::new(w.clone(), &r, &SimConfig { seed: 6, bots: 20, ground_start: false });
    let (mut a, b) = (new(), new());
    assert!(a.actors.iter().zip(&b.actors).all(|(x, y)| x.mv.pos == y.mv.pos && x.mv.yaw == y.mv.yaw) && a.waiting_courier() == b.waiting_courier());
    assert_eq!(LOBBY_SECS, 15.0);
    run(&mut a, (LOBBY_SECS * 60.0) as usize + 5, |_, _, _| {});
    assert!(a.phase == Phase::Transport && a.waiting_courier().is_none());
    let mut before = b.rng.clone();
    assert_eq!(a.rng.u32(), before.u32(), "the wait draws nothing from the match");
}
