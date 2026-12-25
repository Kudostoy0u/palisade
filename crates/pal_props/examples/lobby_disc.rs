//! Pictures of the discs of the lobby: `cargo run --release -p pal_props --example lobby_disc`, then open shots/pal_props/lobby_disc_*.png.
use pal_core::{mesh::*, *};
use pal_preview::*;
use pal_props::{clutter::build, lobby_disc::PROPS};

/// A plain figure of 1.82 m, feet at `p`.
fn figure(p: Vec3) -> MeshData { let c = |r: f32, h: f32, y: f32, x: f32| cylinder(r, r * 0.85, h, 16, 0.02).at(p + vec3(x, y, 0.0)); c(0.09, 0.84, 0.0, -0.13).with(c(0.09, 0.84, 0.0, 0.13)).with(c(0.21, 0.66, 0.82, 0.0)).with(c(0.10, 0.28, 1.54, 0.0)).paint(Mat::Flat, [120, 128, 140]) }
/// Real textures baked into the vertices of a finely split mesh: the preview itself knows only one tone per material.
fn textured(m: &MeshData, edge: f32) -> MeshData {
    let mut m = pal_props::clutter::util::tess(m.clone(), edge); let mut t: std::collections::HashMap<u8, Vec<[f32; 4]>> = Default::default();
    for v in &mut m.verts { let t = t.entry(v.mat).or_insert_with(|| pal_textures::paint(Mat::from_u8(v.mat)).alb); let n = t.len().isqrt(); let at = |u: f32| (u.rem_euclid(1.0) * n as f32) as usize % n; let c = t[at(v.uv[1]) * n + at(v.uv[0])]; for i in 0..3 { v.col[i] = (v.col[i] as f32 * (c[i] / 0.8).min(1.25)).min(255.0) as u8 } } m
}
fn main() {
    let d: Vec<MeshData> = PROPS.iter().map(|q| build(q).0.remove(0).0).collect(); let (plain, own, ring, stage) = (textured(&d[0], 0.012), textured(&d[1], 0.012), d[2].clone(), textured(&d[3], 0.05));
    // places and scale as the lobby draws them (picture right is -X)
    let mut all = vec![stage]; for (i, (x, z)) in [(0.0f32, 0.0f32), (0.82, 3.55), (-0.96, 3.55), (-1.90, 6.1)].into_iter().enumerate() { let put = |m: &MeshData| m.clone().map(|v| for q in &mut v.pos { *q *= 0.78 }).at(vec3(x, 0.0, z)); if i == 1 { all.push(put(&plain)); continue } all.push(put(&own)); all.push(put(&ring)); all.push(figure(vec3(x, 0.0, z))) }
    let bare: Vec<MeshData> = std::iter::once(d[3].clone()).chain(all[1..].iter().cloned()).collect(); // deck without the baked texture, to judge its tones
    std::fs::create_dir_all("shots/pal_props").ok();
    for (tag, eye, target, fov) in [("scene", vec3(0.0, 0.9, -9.6), vec3(0.0, 0.75, 0.0), 24.0), ("wide", vec3(0.0, 1.0, -9.6), vec3(0.0, 0.6, 0.0), 62.0), ("above", vec3(-5.5, 4.2, -7.5), vec3(-0.3, 0.0, 0.8), 55.0), ("own", vec3(0.7, 1.1, -1.8), vec3(0.0, -0.05, 0.0), 46.0)] {
        if tag == "above" { render(&bare, &Shot { eye, target, fov_deg: fov, size: (1600, 1000), ground: false, ..Default::default() }).save_png("shots/pal_props/lobby_disc_bare.png").ok(); }
        if let Err(e) = render(&all, &Shot { eye, target, fov_deg: fov, size: (1600, 1000), ground: false, ..Default::default() }).save_png(format!("shots/pal_props/lobby_disc_{tag}.png")) { eprintln!("{tag}: {e}") } }
}
