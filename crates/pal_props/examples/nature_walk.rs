//! Do bodies sink into the colliders of rocks and logs (QA-019)? One mesh on flat ground, walkers that keep running and jumping at it; counts how often a
//! slightly shrunken body is more than 12 cm inside, the measure of `pal_qa` roam.
//!   cargo run --release -p pal_props --example nature_walk -- rock_m_a log_a ...
use pal_core::{math::*, phys::*, *};
use pal_move::*;
use rayon::prelude::*;

const WALKERS: u64 = 1500;
fn main() {
    let names: Vec<String> = std::env::args().skip(1).collect(); let mut reg = MeshRegistry::new(); pal_props::nature::register(&mut reg);
    println!("{:<16} boxes  sunk of {WALKERS}, level  sunk of {WALKERS}, tilted 5 to 20 degrees  deepest m", "mesh");
    for n in names { let Some(id) = reg.get(&format!("nature/{n}")) else { println!("{n}: no such mesh"); continue }; let a = reg.asset(id); let size = (a.max - a.min).max_element();
        let run = |tilt: bool| -> (usize, f32) { let d: Vec<f32> = (0..WALKERS).into_par_iter().map(|k| { let mut r = Rng::new(k * 7 + 5); let mut p = PhysWorld::new(HeightField::flat(33, 2.0, 0.0)); let scale = r.range(0.8, 1.4);
            let lean = if tilt { Quat::from_scaled_axis(hdir(r.range(0.0, 6.28)) * r.range(0.09, 0.35)) } else { Quat::IDENTITY }; p.add_all(&a.shapes, Vec3::ZERO, lean * Quat::from_rotation_y(r.range(0.0, 6.28)), scale, Owner::Object(0));
            let mut s = MoveState::default(); s.pos = hdir(r.range(0.0, 6.28)) * (size * scale * 0.7 + 1.2); s.grounded = true; s.ground_nrm = Vec3::Y; let (mut ev, mut buf, mut deep) = (vec![], vec![], 0.0f32);
            let mut i = InputFrame { mv: vec2(0.0, 1.0), sprint: true, ..Default::default() };
            for t in 0..1500 { i.jump_pressed = false; i.jump = false; if r.chance(0.02) { i.jump_pressed = true; i.jump = true } i.sprint = t / 300 % 2 == 0;
                // turn back to the thing now and then, otherwise wander
                if t % 40 == 0 { let to = -s.pos; i.yaw = (-to.x).atan2(-to.z) + r.range(-0.9, 0.9) } else if r.chance(0.03) { i.yaw += r.range(-1.6, 1.6) }
                step(&mut s, &i, &p, &MoveMods::default(), 1.0 / 60.0, &mut ev); ev.clear(); let h = if s.crouch { CROUCH_HEIGHT } else { HEIGHT };
                p.capsule_contacts(s.pos + Vec3::Y * (RADIUS + 0.12), s.pos + Vec3::Y * (h - RADIUS), RADIUS * 0.8, &mut buf, |_| false); deep = buf.iter().fold(deep, |a, c| a.max(c.depth)); }
            deep }).collect(); (d.iter().filter(|d| **d > 0.12).count(), d.iter().fold(0.0, |a, b| a.max(*b))) };
        let (l, t) = (run(false), run(true)); println!("{n:<16} {:>5}  {:>6}  {:>6}  {:.2}", a.shapes.len(), l.0, t.0, l.1.max(t.1)); }
}
fn hdir(a: f32) -> Vec3 { vec3(a.cos(), 0.0, a.sin()) }
