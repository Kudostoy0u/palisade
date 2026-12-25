//! Lanternmouth's shops: cloth, dried fish, pots and baskets. One stand per shop, for the middle of the room, seen from the street and from the water through the open front.
//! They belong beside the eight stands in `region_lantern.rs` and share their measures: origin on the ground in the middle, front -Z, counter and goods 2.2 m wide and 0.72 m deep,
//! behind them a dark screen of 2.7 x 3.85 m that hides the bare back wall. Registered as `lantern/shop_*`. No writing anywhere: the only sign is the thing itself, on the headboard.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const WOOD: S = s(Mat::WoodPainted, 0x5A4236);
const SCREEN: S = s(Mat::WoodPainted, 0x4A3A32);
const DECK: S = s(Mat::WoodRough, 0x8A6E56);
const IRON: S = s(Mat::MetalPainted, 0x343B49);
const CLAY: S = s(Mat::Flat, 0xF0E6CE);
/// Cane and split bamboo: the weave of the cloth texture (the hay texture brings its own yellow).
const CANE: S = s(Mat::Fabric, 0xD6B987);
/// Top of the counter and where its goods stand.
const TOP: f32 = 0.815;

/// A hoop without lids round +Y: rims and bindings of baskets, paper bands. A tenth of the triangles of a round ring, and nobody sees the difference.
fn hoop(k: &mut K, at: Vec3, r0: f32, r1: f32, h: f32, segs: u32, c: S) { let m = cyl(r0, r1, h, k.segs(segs), 0.0, 0).at(at); k.put(m, c) }
/// Turns a sheet so that it faces the street (-Z).
fn to_street(mut m: MeshData) -> MeshData {
    let up: f32 = m.verts.iter().map(|v| v.n().z).sum(); if up > 0.0 { for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for c in m.idx.chunks_mut(3) { c.swap(1, 2) } } m
}
/// What all three have in common: screen, counter with a stepped back, headboard, lamp, colliders.
fn stand(k: &mut K, trade: u32, back: S) {
    k.jit = 0.04; let far = k.lod == 2; let paint = s(Mat::WoodPainted, trade);
    // the screen: boards in a frame, a lattice above the goods where one looks up through the door from a boat
    k.b(vec3(0.0, 1.925, 0.395), vec3(2.7, 3.85, 0.05), 0.0, SCREEN);
    if !far {
        for x in [-1.31f32, 1.31] { k.b(vec3(x, 1.925, 0.36), vec3(0.08, 3.85, 0.05), 0.0, WOOD.k(0.9)) } for y in [2.62f32, 3.8] { k.b(vec3(0.0, y, 0.36), vec3(2.54, 0.09, 0.05), 0.0, WOOD.k(0.9)) }
        for i in 0..5 { k.b(vec3(-0.88 + 0.44 * i as f32, 3.21, 0.362), vec3(0.028, 1.1, 0.022), 0.0, DECK.k(0.8)) } for y in [2.95f32, 3.47] { k.b(vec3(0.0, y, 0.358), vec3(2.54, 0.028, 0.022), 0.0, DECK.k(0.8)) }
    }
    // the counter
    k.b(vec3(0.0, 0.4, 0.02), vec3(2.12, 0.74, 0.62), 0.0, paint); k.b(vec3(0.0, 0.79, 0.0), vec3(2.2, 0.05, 0.72), 0.01, DECK); k.b(vec3(0.0, 0.05, 0.0), vec3(2.2, 0.1, 0.68), 0.0, WOOD); if !far { for x in [-0.7f32, 0.0, 0.7] { k.b(vec3(x, 0.42, -0.3), vec3(0.6, 0.5, 0.03), 0.0, paint.k(1.18)) } }
    // posts, light back boards behind the goods, headboard, plate
    for x in [-1.06f32, 1.06] { k.b(vec3(x, 1.22, 0.3), vec3(0.07, 2.44, 0.07), 0.0, WOOD) } k.b(vec3(0.0, 2.32, 0.29), vec3(2.2, 0.24, 0.05), 0.0, paint.k(0.9)); k.b(vec3(0.0, 1.5, 0.345), vec3(2.08, 1.4, 0.02), 0.0, back);
    // no plate: what stands on the headboard tells the trade (`shop_cloth`, `shop_fish`, `shop_pots`)
    // the lamp: a small paper float like those over the streets, on an iron arm
    if !far { k.rod(vec3(0.0, 3.17, 0.36), vec3(0.0, 3.17, -0.12), 0.011, 4, IRON); k.rod(vec3(0.0, 3.17, -0.1), vec3(0.0, 3.05, -0.1), 0.006, 3, IRON); for y in [2.74f32, 3.04] { hoop(k, vec3(0.0, y, -0.1), 0.075, 0.075, 0.025, 10, WOOD) } }
    k.lathe(vec3(0.0, 2.755, -0.1), &[(0.07, 0.0), (0.125, 0.06), (0.15, 0.145), (0.125, 0.23), (0.07, 0.29)], 12, s(Mat::Emissive, 0xFFD7A0).glow(70));
    k.sb(vec3(0.0, 0.41, 0.0), vec3(2.2, 0.82, 0.72)); k.sb(vec3(0.0, 1.925, 0.33), vec3(2.7, 3.85, 0.18));
}
fn shelf(k: &mut K, y: f32, d: f32) { k.b(vec3(0.0, y, 0.34 - d * 0.5), vec3(2.08, 0.035, d), 0.0, DECK.k(0.95)) }

/// CLOTH: bolts lying in six pigeonholes, bolts standing in a tub, a length pulled out over the counter, two more hung to the light above.
fn shop_cloth(k: &mut K) {
    let far = k.lod == 2; stand(k, 0x8C606C, DECK.k(0.95)); // light dyes: a shop is dim inside, darker ones turn black there
    let dye = |i: usize| s(Mat::Fabric, [0x6E80B2, 0xF0E6D0, 0x8CBCAC, 0xC8808E, 0xD8B878, 0xB4C4D0, 0x94789A, 0xA4B084][i % 8]);
    shelf(k, 1.26, 0.32); shelf(k, 1.70, 0.32); shelf(k, 2.13, 0.32); if !far { for x in [-0.35f32, 0.35] { k.b(vec3(x, 1.69, 0.18), vec3(0.03, 0.86, 0.3), 0.0, DECK.k(0.9)) } }
    for row in 0..2usize { for col in 0..3usize { let (x, y) = (-0.69 + 0.69 * col as f32, 1.278 + 0.44 * row as f32); for j in 0..3usize {
        // each pile leans back, so that all three bolts are seen; every second one still wears its paper band
        let (r, i) = (0.062, row * 5 + col * 3 + j * 2); let q = vec3(x + 0.012 * (i % 3) as f32 - 0.012, y + r + 0.115 * j as f32, 0.10 + 0.055 * j as f32); let h = 0.29 + 0.012 * (i % 2) as f32;
        if far { k.b(q, vec3(h * 2.0, 0.115, 0.1), 0.0, dye(i)); continue } let m = cyl(r, r, h * 2.0, k.segs(9), 0.0, 0).rz(-PI * 0.5).at(q - Vec3::X * h); k.put(m, dye(i)); if (i + j) % 2 == 0 { let m = cyl(r + 0.003, r + 0.003, 0.08, k.segs(9), 0.0, 0).rz(-PI * 0.5).at(q + Vec3::X * 0.06); k.put(m, CLAY) }
    } } }
    // the tub with standing bolts, each with its wooden core
    k.lathe(vec3(0.80, TOP, -0.06), &[(0.13, 0.0), (0.18, 0.21), (0.165, 0.21), (0.15, 0.12)], 12, CANE); for (i, (dx, dz, h)) in [(-0.07f32, 0.03f32, 0.52f32), (0.06, 0.05, 0.60), (0.0, -0.06, 0.45)].into_iter().enumerate() {
        let a = vec3(0.80 + dx * 0.7, TOP + 0.1, -0.06 + dz * 0.7); let b = vec3(0.80 + dx * 1.8, TOP + h, -0.06 + dz * 1.8); k.rod(a, b, 0.052, 9, dye(i * 3 + 2)); if !far { k.rod(b, b + (b - a) * 0.05, 0.016, 6, DECK.k(1.2)) } }
    // a pile of folded pieces
    for i in 0..5usize { let y = TOP + 0.028 + 0.054 * i as f32; k.b(vec3(-0.74 + 0.01 * (i % 2) as f32, y, -0.04), vec3(0.46 - 0.012 * i as f32, 0.052, 0.36), if i == 4 { 0.012 } else { 0.0 }, dye(i * 5 + 1)) }
    // the length being shown: from its bolt over the counter's edge; a border at its end
    let line = [vec2(0.13, 0.955), vec2(0.03, 0.845), vec2(-0.12, 0.826), vec2(-0.34, 0.824), vec2(-0.375, 0.79), vec2(-0.38, 0.45), vec2(-0.383, 0.41), vec2(-0.386, 0.36)]; k.rod(vec3(-0.19, 0.885, 0.13), vec3(0.42, 0.885, 0.13), 0.068, 10, dye(3));
    for (w, c) in line.windows(2).zip([dye(3), dye(3), dye(3), dye(3), dye(3), dye(1), dye(3)]) { let n = match k.lod { 0 => 6, 1 => 3, _ => 1 }; let m = grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, 1), 60.0, |u, v| { let p = w[0].lerp(w[1], v); let hang = saturate((0.80 - p.y) * 3.0); vec3(-0.16 + 0.55 * u, p.y, p.x - 0.018 * hang * (u * TAU * 1.5 + 0.7).sin().abs()) }); let m = if m.verts.iter().map(|v| v.n().y - v.n().z).sum::<f32>() < 0.0 { flip(m) } else { m }; k.put(m, c) }
    if !far { k.b(vec3(-0.30, TOP + 0.008, -0.15), vec3(0.025, 0.012, 0.36), 0.0, DECK.k(1.5)) }
    // two lengths on a pole in front of the lattice, plain with a border
    if !far { k.rod(vec3(-1.18, 3.60, 0.27), vec3(1.18, 3.60, 0.27), 0.016, 6, DECK.k(1.2)) } for (x, a, b) in [(-0.74f32, 0usize, 1usize), (0.74, 2, 1)] { for (v0, v1, c) in [(0.0f32, 0.74f32, a), (0.74, 0.80, b), (0.80, 0.86, a), (0.86, 1.0, b)] {
        let n = match k.lod { 0 => 9, 1 => 5, _ => 1 }; let m = grid(&lin(0.0, 1.0, n), &[v0, v1], 60.0, |u, v| vec3(x + (u - 0.5) * 0.62 * (1.0 - 0.05 * v), 3.62 - 0.92 * v, 0.245 - 0.028 * (0.35 + 0.65 * v) * (u * TAU * 2.5 + x).sin())); k.put(to_street(m), dye(c)) } }
    // on the headboard: three bolts of cloth
    for (x, y, c) in [(0.6f32, 2.505f32, 0xC86A7Au32), (0.6, 2.62, 0x6FB0A0)] { let z = 0.27; if y < 2.6 { for q in [-0.065f32, 0.065] { k.rod(vec3(x - 0.24, y, z + q), vec3(x + 0.24, y, z + q), 0.062, 9, s(Mat::Fabric, if q < 0.0 { c } else { 0xE8DCC0 })) } } else { k.rod(vec3(x - 0.24, y, z), vec3(x + 0.24, y, z), 0.062, 9, s(Mat::Fabric, c)) } }
    crate::region_lantern::lamplight(k, vec3(0.0, 2.75, -0.7));
}
fn flip(mut m: MeshData) -> MeshData { for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for c in m.idx.chunks_mut(3) { c.swap(1, 2) } m }

/// A dried fish, nose at the origin, tail along -Y, `l` long, flat in Z. `n` sides.
fn fish(k: &mut K, at: Mat4, l: f32, n: u32, c: S) {
    k.at(at, |k| {
        if k.lod > 0 { return k.ex(&[Vec2::ZERO, vec2(0.13 * l, -0.38 * l), vec2(0.05 * l, -0.95 * l), vec2(-0.05 * l, -0.95 * l), vec2(-0.13 * l, -0.38 * l)], 0.08 * l, 0.0, Mat4::IDENTITY, c) }
        let m = tube(&[Vec3::ZERO, vec3(0.0, -0.16 * l, 0.0), vec3(0.0, -0.42 * l, 0.0), vec3(0.0, -0.84 * l, 0.0)], &[0.02 * l, 0.115 * l, 0.14 * l, 0.03 * l], n).scaled(vec3(1.0, 1.0, 0.5)); k.put(m, c);
        k.ex(&[vec2(0.0, -0.78 * l), vec2(0.13 * l, -l), vec2(-0.13 * l, -l)], 0.008, 0.0, Mat4::IDENTITY, c.k(0.8)) })
}
/// DRIED FISH: whole fish and opened ones on two rails, small fry on three cane trays, a salt jar with its scoop.
fn shop_fish(k: &mut K) {
    let far = k.lod == 2; stand(k, 0x7D9696, DECK.k(0.75)); let hue = |i: usize| s(Mat::Flat, [0xD9C79A, 0xC7B288, 0xE3D4AE, 0xBFA77C][i % 4]);
    // upper rail: whole fish by the head
    k.rod(vec3(-1.03, 2.16, 0.12), vec3(1.03, 2.16, 0.12), 0.014, 6, DECK.k(1.1)); for i in 0..9usize { let x = -0.88 + 0.22 * i as f32; let l = 0.40 + 0.05 * hash2(i as i32, 5, 3); let a = 0.10 * (hash2(i as i32, 9, 3) - 0.5);
        if !far { k.rod(vec3(x, 2.15, 0.12), vec3(x, 2.08, 0.12), 0.005, 3, s(Mat::Fabric, 0xD8C6A0)) } fish(k, t(x, 2.09, 0.12) * rz(a) * ry(0.25 * (i % 3) as f32 - 0.25), l, 5, hue(i)) }
    // lower rail: opened and pressed flat, amber from the smoke
    k.rod(vec3(-1.03, 1.60, 0.17), vec3(1.03, 1.60, 0.17), 0.014, 6, DECK.k(1.1)); for i in 0..7usize { let x = -0.84 + 0.28 * i as f32; let c = s(Mat::Flat, [0xC58A4C, 0xB4743E, 0xD39C5C][i % 3]);
        let half = [vec2(0.0, 0.0), vec2(0.10, -0.10), vec2(0.085, -0.25), vec2(0.022, -0.335), vec2(0.06, -0.41)]; let mut p: Vec<Vec2> = half.to_vec(); p.push(vec2(0.0, -0.385)); p.extend(half[1..].iter().rev().map(|q| vec2(-q.x, q.y)));
        if far { k.ex(&[vec2(x, 1.61), vec2(x + 0.105, 1.48), vec2(x + 0.04, 1.21), vec2(x - 0.04, 1.21), vec2(x - 0.105, 1.48)], 0.015, 0.0, t(0.0, 0.0, 0.15), c); continue }
        k.at(t(x, 1.61, 0.15) * rx(0.05) * rz(0.12 * (hash2(i as i32, 2, 7) - 0.5)), |k| { k.ex(&p, 0.012, 0.0, Mat4::IDENTITY, c); if !far { k.b(vec3(0.0, -0.19, -0.012), vec3(0.012, 0.30, 0.012), 0.0, CLAY.k(0.95)); } }) }
    // three trays that lean towards the street
    for i in 0..3usize { let x = -0.74 + 0.60 * i as f32; k.at(t(x, 0.955, -0.05) * rx(-0.50), |k| { let m = cyl(0.27, 0.27, 0.025, k.segs(16), 0.0, 2).at(vec3(0.0, -0.02, 0.0)); k.put(m, CANE.k(0.9)); hoop(k, vec3(0.0, -0.025, 0.0), 0.275, 0.29, 0.05, 16, CANE.k(0.72));
        if far { k.c(vec3(0.0, 0.0, 0.0), 0.22, 0.22, 0.03, 8, 0.0, hue(i)); return }
        // rows of small fish, each tray another sort
        let c = [s(Mat::Flat, 0xB9C4C6), s(Mat::Flat, 0xE0B28A), s(Mat::Flat, 0xCDBE92)][i]; if !k.hi() { for r in 0..2 { k.b(vec3(0.0, 0.012, 0.10 - 0.21 * r as f32), vec3(0.34, 0.03, 0.13), 0.0, c.k(0.9)) } return } for r in 0..2 { for j in 0..4 { let u = (j as f32 - 1.5) * 0.10; let l = 0.19 - 0.03 * (j as f32 - 1.5).abs(); let a = 0.3 * (hash2(i as i32 * 9 + j, r, 4) - 0.5);
            k.at(t(u, 0.022, if r == 0 { 0.02 } else { -0.19 }) * rx(PI * 0.5) * rz(a), |k| { k.ex(&[vec2(0.0, 0.0), vec2(0.03, l * 0.36), vec2(0.006, l * 0.84), vec2(0.028, l), vec2(-0.028, l), vec2(-0.006, l * 0.84), vec2(-0.03, l * 0.36)], 0.016, 0.0, Mat4::IDENTITY, c.k(0.92 + 0.08 * ((j + r) % 3) as f32)) }) } } }); if !far { k.b(vec3(x, 0.90, 0.12), vec3(0.40, 0.17, 0.03), 0.0, DECK) } }
    // salt
    k.lathe(vec3(0.88, TOP, 0.0), &[(0.12, 0.0), (0.155, 0.10), (0.15, 0.22), (0.11, 0.29), (0.125, 0.32), (0.10, 0.32), (0.09, 0.29)], 12, s(Mat::Flat, 0x6E7F86)); if !far { k.lathe(vec3(0.88, TOP + 0.29, 0.0), &[(0.10, 0.0), (0.06, 0.035), (0.0, 0.05)], 12, s(Mat::Flat, 0xF4F1E8)); k.rod(vec3(0.89, TOP + 0.31, -0.02), vec3(0.99, TOP + 0.47, -0.08), 0.013, 5, DECK.k(1.3)) }
    // two strings of flat fish above, left and right of the lamp
    for x in [-0.78f32, 0.78] { if !far { k.rod(vec3(x, 3.66, 0.30), vec3(x, 2.80, 0.30), 0.007, 4, s(Mat::Fabric, 0xD8C6A0)) } for j in 0..3 { let y = 3.56 - 0.28 * j as f32; for sg in [-1.0f32, 1.0] { fish(k, t(x + sg * 0.02, y, 0.28) * rz(sg * 0.75), 0.34, 4, hue(j + 1)) } } }
    // on the headboard: one big fish on two pegs
    for x in [0.48f32, 0.72] { k.rod(vec3(x, 2.42, 0.27), vec3(x, 2.54, 0.27), 0.012, 5, IRON) } fish(k, Mat4::from_translation(vec3(0.31, 2.6, 0.27)) * Mat4::from_rotation_z(PI * 0.5), 0.58, 10, s(Mat::Flat, 0xE3D4AE));
    crate::region_lantern::lamplight(k, vec3(0.0, 2.75, -0.7));
}

/// POTS AND BASKETS: five jars of five shapes on the shelf, baskets hung by their rims, big ware and nested baskets on the counter.
fn shop_pots(k: &mut K) {
    let far = k.lod == 2; stand(k, 0x8E7058, s(Mat::WoodRough, 0xC4AA84)); let glaze = |i: usize| s(Mat::Flat, [0x46947F, 0xA46C48, 0xE6DCC4, 0x54709C, 0x84946E, 0xC09A66][i % 6]);
    let basket = |k: &mut K, at: Vec3, r0: f32, r1: f32, h: f32, c: S| { k.lathe(at, &[(r0, 0.0), (r1, h), (r1 - 0.018, h), (r0 * 0.9, h * 0.35), (0.0, h * 0.35)], 12, c); if k.hi() { hoop(k, at + Vec3::Y * (h * 0.45), lerp(r0, r1, 0.45) + 0.004, lerp(r0, r1, 0.55) + 0.004, h * 0.1, 12, c.k(0.72)); hoop(k, at + Vec3::Y * (h * 0.88), r1 + 0.002, r1 + 0.006, h * 0.14, 12, CANE.k(0.58)) } };
    shelf(k, 1.38, 0.30); let shapes: [&[(f32, f32)]; 5] = [&[(0.07, 0.0), (0.125, 0.10), (0.12, 0.19), (0.055, 0.26), (0.07, 0.30), (0.05, 0.30)], &[(0.10, 0.0), (0.115, 0.05), (0.10, 0.22), (0.105, 0.24), (0.085, 0.24)], &[(0.06, 0.0), (0.09, 0.09), (0.05, 0.21), (0.035, 0.31), (0.055, 0.36), (0.035, 0.36)],
        &[(0.09, 0.0), (0.14, 0.08), (0.135, 0.13), (0.09, 0.18), (0.095, 0.20), (0.075, 0.20)], &[(0.08, 0.0), (0.095, 0.13), (0.115, 0.24), (0.09, 0.30), (0.10, 0.32), (0.08, 0.32)]];
    for (i, p) in shapes.into_iter().enumerate() { let x = -0.82 + 0.41 * i as f32; k.lathe(vec3(x, 1.398, 0.18), p, 10, glaze(i * 2 + i / 3)); if !far { k.c(vec3(x, 1.398 + p[p.len() - 1].1 - 0.012, 0.18), p[p.len() - 1].0, p[p.len() - 1].0, 0.006, 8, 0.0, IRON.k(0.6)) } }
    // baskets on pegs, bottoms to the street
    for (i, (x, r)) in [(-0.76f32, 0.20f32), (-0.25, 0.17), (0.24, 0.21), (0.77, 0.175)].into_iter().enumerate() { k.at(t(x, 1.99 - 0.02 * (i % 2) as f32, 0.31) * rx(-PI * 0.5), |k| { let c = CANE.k([1.0, 0.82, 1.1, 0.92][i]); k.lathe(Vec3::ZERO, &[(r, 0.0), (r * 0.82, 0.09), (0.0, 0.125)], 13, c); if k.hi() { hoop(k, Vec3::ZERO, r + 0.008, r + 0.003, 0.03, 14, c.k(0.72)); hoop(k, Vec3::Y * 0.097, r * 0.70, r * 0.62, 0.014, 12, c.k(0.72)) } }) }
    // the counter: a tall jar with a lid, a wide bowl, bowls in a pile, nested baskets, a basket with a handle
    k.lathe(vec3(-0.86, TOP, 0.0), &[(0.12, 0.0), (0.185, 0.14), (0.18, 0.27), (0.12, 0.38), (0.13, 0.40), (0.0, 0.40)], 14, glaze(0)); k.lathe(vec3(-0.86, TOP + 0.395, 0.0), &[(0.145, 0.0), (0.12, 0.035), (0.03, 0.05), (0.035, 0.09)], 12, DECK.k(1.1)); if k.hi() { k.lathe(vec3(-0.86, TOP + 0.27, 0.0), &[(0.183, 0.0), (0.158, 0.05)], 14, glaze(2)) }
    k.lathe(vec3(-0.44, TOP, -0.12), &[(0.08, 0.0), (0.09, 0.02), (0.19, 0.12), (0.175, 0.12), (0.07, 0.035), (0.0, 0.03)], 14, glaze(3)); for i in 0..if far { 1 } else { 4 } { let y = TOP + 0.034 * i as f32; k.lathe(vec3(-0.06, y, -0.14), if i == 3 { &[(0.05, 0.0), (0.11, 0.07), (0.10, 0.07), (0.0, 0.04)] } else { &[(0.05, 0.0), (0.11, 0.07)] }, 10, if i == 1 { glaze(5) } else { glaze(2) }) }
    for i in 0..3 { let f = i as f32; let (at, c) = (vec3(0.34, TOP + 0.085 * f, -0.02), CANE.k(1.0 - 0.10 * f)); if i == 2 { basket(k, at, 0.13, 0.176, 0.17, c) } else { let r = 0.20 - 0.012 * f; k.lathe(at, &[(0.13, 0.0), (r, 0.17)], 12, c); if !far { hoop(k, at + Vec3::Y * 0.135, r + 0.004, r + 0.012, 0.035, 12, CANE.k(0.58)) } } }
    basket(k, vec3(0.83, TOP, -0.04), 0.15, 0.19, 0.15, CANE.k(0.86)); if !far { let v: Vec<Vec3> = (0..=6).map(|j| { let a = PI * j as f32 / 6.0; vec3(0.83 + 0.18 * a.cos(), TOP + 0.15 + 0.24 * a.sin(), -0.04) }).collect(); k.tube(&v, &[0.013], 4, CANE.k(0.7)) }
    // two flat drying baskets on the lattice, left and right of the lamp
    for (x, y) in [(-0.76f32, 3.18f32), (0.76, 3.26)] { k.at(t(x, y, 0.33) * rx(-PI * 0.5), |k| { k.lathe(Vec3::ZERO, &[(0.36, 0.0), (0.30, 0.05), (0.0, 0.06)], 16, CANE.k(0.9)); if !far { hoop(k, Vec3::ZERO, 0.37, 0.355, 0.03, 16, CANE.k(0.68)); hoop(k, Vec3::Y * 0.045, 0.315, 0.292, 0.012, 16, CANE.k(0.72)) } }) }
    // on the headboard: a jar with two ears
    k.lathe(vec3(0.6, 2.44, 0.27), &[(0.0, 0.0), (0.07, 0.0), (0.14, 0.12), (0.11, 0.22), (0.06, 0.26), (0.08, 0.31), (0.0, 0.31)], 14, s(Mat::Flat, 0x4FB096)); for q in [-1.0f32, 1.0] { k.rod(vec3(0.6 + q * 0.075, 2.7, 0.27), vec3(0.6 + q * 0.15, 2.6, 0.27), 0.014, 5, s(Mat::Flat, 0x4FB096)) }
    crate::region_lantern::lamplight(k, vec3(0.0, 2.75, -0.7));
}

pub const PROPS: &[Prop] = &[px("shop_cloth", shop_cloth, 1.5, 0.0, false, false), px("shop_fish", shop_fish, 1.5, 0.0, false, false), px("shop_pots", shop_pots, 1.5, 0.0, false, false)];
