//! Pictures and cost of the glider's sail: `cargo run --release -p pal_cloth --example canopy` -> shots/pal_cloth/canopy_*.png
use glam::{vec3, Vec3};
use pal_cloth::canopy::{Canopy, Wing, BONES};
use pal_core::{asset::{Image, MeshRegistry}, mesh::*, Mat};
use rayon::prelude::*;
use std::{sync::Arc, time::Instant};

const HZ: f32 = 120.0;
const CELL: u32 = 300;

/// One picture: what the sail has been through, told by a function of the time since opening.
type Flight = fn(f32) -> (bool, Vec3, f32);

fn level(speed: f32) -> Vec3 { vec3(0.0, -5.0, speed) }

/// The sail as it looks at every one of `times`.
fn frames(wing: &Arc<Wing>, times: &[f32], flight: Flight) -> Vec<MeshData> {
    let mut canopy = Canopy::new(wing.clone());
    let (mut out, mut t) = (vec![], 0.0f32);
    while out.len() < times.len() {
        let (gliding, vel, yaw) = flight(t);
        canopy.update(if t == 0.0 { 0.0 } else { 1.0 / HZ }, gliding, vel, yaw, false);
        while out.len() < times.len() && t + 1e-4 >= times[out.len()] { out.push(if canopy.visible() { canopy.posed(0) } else { MeshData::default() }) }
        t += 1.0 / HZ;
    }
    out
}

/// Two rows: from behind and a little above, as the player's camera sees it, and from the side.
fn sheet(name: &str, meshes: &[MeshData]) {
    let views = [vec3(1.6, 1.5, 6.0), vec3(6.2, 0.4, 0.6)];
    let cells: Vec<(u32, u32, Image)> = (0..meshes.len() * 2).into_par_iter().map(|k| {
        let (i, row) = (k / 2, k % 2);
        let target = vec3(0.0, 0.55, 0.15);
        let shot = pal_preview::Shot { eye: target + views[row], target, fov_deg: 38.0, size: (CELL, CELL), ground: false, transparent: false };
        // a grey figure of a man's height shows the scale
        let man = bbox(vec3(0.42, 1.75, 0.28), 0.10, 2).at(vec3(0.0, -1.30, 0.0)).paint(Mat::Flat, [120, 120, 120]);
        (i as u32, row as u32, pal_preview::render(&[meshes[i].clone(), man], &shot))
    }).collect();
    let mut out = Image::new(CELL * meshes.len() as u32, CELL * 2);
    for (x, y, im) in cells { out.blit(&im, x * CELL, y * CELL) }
    if let Err(e) = out.save_png(&format!("shots/pal_cloth/canopy_{name}.png")) { eprintln!("{e}") }
}

/// Milliseconds per frame for `n` open gliders, the median of 600 frames.
fn cost(wing: &Arc<Wing>, n: usize, far: bool) -> f32 {
    let mut all: Vec<Canopy> = (0..n).map(|_| Canopy::new(wing.clone())).collect();
    let mut ms: Vec<f32> = (0..700).map(|k| {
        let start = Instant::now();
        for (i, c) in all.iter_mut().enumerate() { c.update(1.0 / 60.0, true, level(8.0 + (i % 17) as f32), ((k + i) as f32 * 0.02).sin(), far) }
        std::hint::black_box(&all);
        start.elapsed().as_secs_f32() * 1e3
    }).skip(100).collect();
    ms.sort_by(f32::total_cmp);
    ms[ms.len() / 2]
}

fn main() {
    let mut reg = MeshRegistry::default();
    pal_gear::register(&mut reg);
    let Some(id) = reg.get("gear/glider") else { return eprintln!("canopy: no gear/glider") };
    let asset = &reg.meshes[id.0 as usize];
    let start = Instant::now();
    let wing = Arc::new(Wing::new(&asset.lods));
    let tris: Vec<usize> = asset.lods.iter().map(|m| m.idx.len() / 3).collect();
    println!("canopy: bound in {:.1} ms, triangles {tris:?}, changes at {:?} m, {BONES} bones", start.elapsed().as_secs_f32() * 1e3, asset.lod_dist);

    sheet("opening", &frames(&wing, &[0.02, 0.06, 0.12, 0.17, 0.22, 0.28, 0.40, 0.60], |_| (true, level(12.0), 0.0)));
    sheet("folding", &frames(&wing, &[1.0, 1.04, 1.08, 1.12, 1.16, 1.20, 1.24, 1.28], |t| (t < 1.0, level(9.0), 0.0)));
    sheet("slow", &frames(&wing, &[1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2, 2.4], |_| (true, level(8.0), 0.0)));
    sheet("fast", &frames(&wing, &[2.0, 2.05, 2.10, 2.15, 2.20, 2.25, 2.30, 2.35], |_| (true, level(24.0), 0.0)));
    sheet("turn", &frames(&wing, &[1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2, 2.4], |t| (true, level(16.0), if t > 1.0 { -1.5 } else { 0.0 })));
    sheet("flare", &frames(&wing, &[1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7], |t| (true, vec3(0.0, if t > 1.0 { -2.0 } else { -6.0 }, 14.0 - 9.0 * (t - 1.0).clamp(0.0, 0.8)), 0.0)));
    println!("canopy: 1 open {:.4} ms, 100 open near {:.3} ms, 100 open far {:.3} ms", cost(&wing, 1, false), cost(&wing, 100, false), cost(&wing, 100, true));
}
