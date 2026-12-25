//! Film strips of loose hair: `cargo run --release -p pal_cloth --example hair -- [outfit ...]` -> shots/pal_cloth/hair_<outfit>.png
//! One row per clip and camera, time runs to the right; the lowest row is the same sprint with the ordinary mesh.
use glam::*;
use pal_character::{body, Animator};
use pal_cloth::{hair::*, rig::skinned, Wind};
use pal_core::{asset::Image, AnimInput, MoveMode};
use rayon::prelude::*;
use std::{f32::consts::PI, sync::Arc};

const DT: f32 = 1.0 / 60.0;
const CELL: u32 = 260;
const FRAMES: usize = 10;
/// Seconds between two pictures.
const STEP: f32 = 0.10;

type Moves = fn(f32) -> AnimInput;
fn ground(z: f32) -> AnimInput { AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, z), ..Default::default() } }
fn sprint(_: f32) -> AnimInput { AnimInput { sprint: true, ..ground(7.8) } }
fn stop(t: f32) -> AnimInput { AnimInput { sprint: t < 0.0, ..ground(7.8 * (1.0 - t.max(0.0) / 0.10).max(0.0)) } }
fn jump(t: f32) -> AnimInput { if !(0.0..0.667).contains(&t) { AnimInput { land_impact: if (0.667..0.69).contains(&t) { 8.0 } else { 0.0 }, ..ground(5.6) } } else { AnimInput { grounded: false, time_in_air: t, vel_local: vec3(0.0, 8.0 - 24.0 * t, 5.6), ..Default::default() } } }
fn slide(t: f32) -> AnimInput { if t < 0.0 { sprint(t) } else { AnimInput { crouch: true, slide: t + DT, ..ground(9.0 - 3.0 * t) } } }
fn dive(_: f32) -> AnimInput { AnimInput { mode: MoveMode::Skydive, time_in_air: 3.0, vel_local: vec3(0.0, -22.0, 26.0), ..Default::default() } }
fn turn(t: f32) -> AnimInput { AnimInput { yaw_rate: if (0.0..0.35).contains(&t) { PI / 0.35 } else { 0.0 }, ..ground(0.0) } }

const BEHIND: (f32, f32) = (PI + 0.35, 0.12);
const LEFT: (f32, f32) = (PI * 0.5, 0.06);
const ABOVE: (f32, f32) = (PI * 0.72, 0.9);
const ROWS: [(Moves, (f32, f32)); 9] = [(sprint, BEHIND), (sprint, LEFT), (stop, LEFT), (jump, BEHIND), (jump, LEFT), (slide, LEFT), (dive, ABOVE), (dive, LEFT), (turn, BEHIND)];

fn main() {
    let want: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    for outfit in if want.is_empty() { vec![2, 6, 7, 8] } else { want } {
        let lods = body::levels(outfit);
        let start = std::time::Instant::now();
        let Some(rig) = HairRig::new(&lods).map(Arc::new) else { println!("hair: outfit {outfit} has no loose hair"); continue };
        println!("hair: outfit {outfit}, {} clumps, bound in {:.0} ms", rig.clumps(), start.elapsed().as_secs_f32() * 1e3);
        let rows: Vec<(Moves, (f32, f32), bool)> = ROWS.iter().map(|(m, v)| (*m, *v, true)).chain([(sprint as Moves, BEHIND, false)]).collect();
        let pictures: Vec<Image> = rows.par_iter().flat_map(|(moves, view, ours)| {
            let (mut anim, mut hair, mut at, mut yaw, mut t) = (Animator::new(), Hair::new(rig.clone()), Vec3::ZERO, 0.0f32, -2.0f32);
            let mut shots = vec![];
            while shots.len() < FRAMES {
                let i = moves(t);
                yaw += i.yaw_rate * DT;
                let face = Quat::from_rotation_y(yaw);
                at += face * vec3(i.vel_local.x, i.vel_local.y, -i.vel_local.z) * DT;
                if i.grounded { at.y = 0.0 }
                anim.update(&AnimInput { yaw, ..i }, DT, 0, &|_, _| 0.0);
                hair.update(&Wearer { palette: &anim.palette, root: Mat4::from_rotation_translation(face, at), wind: Wind::default(), time: t + 20.0, detail: 1.0, worn: &[] }, DT);
                if t >= STEP * shots.len() as f32 {
                    let palette: Vec<Mat4> = anim.palette.iter().chain(hair.bones().0).copied().collect();
                    let mesh = if *ours { skinned(&rig.lods[0], &palette) } else { skinned(&lods[0], &anim.palette) };
                    shots.push((mesh.transform(Mat4::from_quat(face)), face * anim.joints[pal_core::skeleton::J::Head as usize].w_axis.truncate()));
                }
                t += DT;
            }
            shots.into_par_iter().map(|(mesh, head)| {
                let target = head + vec3(0.0, -0.12, 0.0);
                let (a, up) = *view;
                let eye = target + vec3(a.sin() * -1.0, up, -a.cos()) * 2.1;
                pal_preview::render(&[mesh], &pal_preview::Shot { eye, target, fov_deg: 30.0, size: (CELL, CELL), ground: false, transparent: false })
            }).collect::<Vec<_>>()
        }).collect();
        let mut sheet = Image::new(CELL * FRAMES as u32, CELL * rows.len() as u32);
        for (k, p) in pictures.iter().enumerate() { sheet.blit(p, (k % FRAMES) as u32 * CELL, (k / FRAMES) as u32 * CELL) }
        if let Err(e) = sheet.save_png(&format!("shots/pal_cloth/hair_{outfit}.png")) { eprintln!("hair: {e}") }
    }
}
