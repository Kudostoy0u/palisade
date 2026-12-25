//! What people hang on, lean against and paint onto the blank side walls of Lanternmouth. Registered as `lantern/wall_*`; placed by `pal_world` `r_lantern_walls.rs`.
//! Measures: the wall's face is the plane z = 0, the wall lies behind it (+Z), everything here comes towards you (-Z), +X runs to your left.
//! Origin: things that stand (`wall_pipe`, `wall_leanto`, `wall_baskets`, `wall_firewood`) on the ground; windows at the underside of the sill; washing and nets at
//! the line or rail they hang from; signs in the middle. No writing: a sign shows the thing itself.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const WOOD: S = s(Mat::WoodPainted, 0x5A4236);
const DECK: S = s(Mat::WoodRough, 0x8A6E56);
const LIME: S = s(Mat::Plaster, 0xE8E0CC);
const IRON: S = s(Mat::MetalPainted, 0x4A4C52);
const DARK_ROOM: S = s(Mat::Flat, 0x2B2A30);
const RUSTY: S = s(Mat::Plaster, 0xA98566);
const ROPE: S = s(Mat::Fabric, 0xCDBB95);
const CANE: S = s(Mat::Fabric, 0xD6B987);
const CLAY: S = s(Mat::RoofTile, 0xB06A48);
const STONE: S = s(Mat::Concrete, 0x8E8F8A);
/// Shutter paint: near white, so that the instance's tint gives the colour.
const LEAF: S = s(Mat::WoodPainted, 0xF4F1EA).tint();

// ---- paint on plaster ----

const PALE: S = s(Mat::Plaster, 0xF0E6CC);
const INKY: S = s(Mat::Plaster, 0x33424F);
/// Colour that old paint fades to, whatever the wall below it.
const FADED: [u8; 3] = [214, 200, 172];

/// A patch of old paint `out` metres in front of the plaster. `worn` 0..1: how far it has faded in the worst places.
fn paint(k: &mut K, outline: &[Vec2], out: f32, c: S, worn: f32) {
    let area: f32 = (0..outline.len()).map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()])).sum();
    let mut pts = outline.to_vec();
    if area < 0.0 { pts.reverse() }
    let mut m = MeshData::new();
    for q in &pts { m.verts.push(Vertex::new(q.extend(-out), Vec3::NEG_Z, vec2(q.x, -q.y))) }
    for t in triangulate(&pts).chunks(3) { m.idx.extend([t[0], t[2], t[1]]) }
    let near = k.lod == 0 && worn > 0.0;
    let m = if near { tess(m, 0.95) } else { m };
    k.raw(m.paint(c.m, c.c).map(|v| {
        let p = v.p();
        let age = if near { smoothstep(0.35, 0.8, noise2(vec2(p.x, p.y) * 1.7 + 9.0, 31) * 0.5 + 0.5) } else { 0.4 };
        let col = mix_rgb([v.col[0], v.col[1], v.col[2]], FADED, worn * age);
        v.col[..3].copy_from_slice(&col);
    }));
}
fn quad(c: Vec2, w: f32, h: f32) -> Vec<Vec2> { let (x, y) = (w * 0.5, h * 0.5); vec![c + vec2(-x, -y), c + vec2(x, -y), c + vec2(x, y), c + vec2(-x, y)] }
fn oval(c: Vec2, rx: f32, ry: f32, n: usize) -> Vec<Vec2> { circle(1.0, n).into_iter().map(|q| c + q * vec2(rx, ry)).collect() }
fn arc(c: Vec2, r: f32, a0: f32, a1: f32, n: usize) -> Vec<Vec2> { lin(a0, a1, n).into_iter().map(|a| c + vec2(a.cos(), a.sin()) * r).collect() }
/// Painted stroke along a line, `w` wide.
fn stroke(k: &mut K, p: &[Vec2], w: f32, out: f32, c: S) {
    let across = |i: usize| (p[(i + 1).min(p.len() - 1)] - p[i.max(1) - 1]).normalize_or(Vec2::X).perp() * w * 0.5;
    let mut o: Vec<Vec2> = (0..p.len()).map(|i| p[i] + across(i)).collect();
    o.extend((0..p.len()).rev().map(|i| p[i] - across(i)));
    paint(k, &o, out, c, 0.45);
}
/// One edge of old paint from `a` to `b`; `lost` lists where it has come off: (how far along, 0..1; half width; depth, to the left of the direction).
/// The middle distance takes every second point (`step` 2), so that the outline stays the same.
fn torn(o: &mut Vec<Vec2>, step: usize, a: Vec2, b: Vec2, lost: &[(f32, f32, f32)]) {
    let (len, along) = (a.distance(b), (b - a).normalize());
    o.push(a);
    for &(at, half, deep) in lost {
        for i in (0..9).step_by(step) {
            let j = |n: i32| hash2(i + 16 * n, (at * 971.0) as i32, 5);
            let x = if i == 0 || i == 8 { i as f32 / 4.0 - 1.0 } else { (i as f32 + 0.7 * (j(0) - 0.5)) / 4.0 - 1.0 };
            let d = (1.0 - x * x).max(0.0).sqrt() * (0.45 + 0.75 * j(1));
            o.push(a + along * (at * len + x * half) + along.perp() * d * deep);
        }
    }
}
/// How much larger the pictures are painted than they are drawn below.
const BIG: f32 = 1.22;
/// A field of old colour, 4.1 x 2.7 m, with a pale line inside its edge, and the picture on top of it. The field is laid in three upright
/// strips: where the paint is gone along a seam or an edge there is nothing, and the wall itself shows. `seed` moves the losses.
fn sign(k: &mut K, c: u32, seed: i32, picture: impl FnOnce(&mut K)) {
    let (w, h) = (2.05f32, 1.35f32);
    let r = |i: i32| hash2(i, seed, 11);
    let old = s(Mat::Plaster, c);
    let field = S { c: mix_rgb(old.c, FADED, 0.22), ..old };
    let seams = [-w, -1.6 + 0.1 * r(1), 1.5 + 0.1 * r(2), w];
    // along each seam: a large hole and a small one, the same for the strips on both sides of it
    let hole = |i: i32| [(0.16 + 0.2 * r(i), 0.17, 0.13 + 0.08 * r(i + 1)), (0.62 + 0.2 * r(i + 2), 0.28, 0.16 + 0.12 * r(i + 3))];
    let mut strips = vec![];
    for n in 0..3 {
        let (x0, x1) = (seams[n], seams[n + 1]);
        let e = 20 * n as i32;
        let mut o = vec![];
        let edge = |i: i32, wide: f32| (0.3 + 0.4 * r(e + i), wide.min((x1 - x0) * 0.25), 0.07 + 0.2 * r(e + i + 1));
        let long = [(0.16 + 0.1 * r(e + 5), 0.2, 0.06 + 0.06 * r(e + 6)), (0.6 + 0.2 * r(e + 7), 0.42, 0.1 + 0.16 * r(e + 8))];
        let (low, top) = if n == 1 { (long.to_vec(), long.iter().map(|q| (1.0 - q.0, q.1 * 0.8, q.2)).collect()) } else { (vec![edge(9, 0.2)], vec![edge(12, 0.2)]) };
        let side = |i: i32| vec![(0.2 + 0.1 * r(i), 0.13, 0.05), (0.6 + 0.2 * r(i + 1), 0.3, 0.1 + 0.16 * r(i + 2))];
        let up = if n == 2 { side(70) } else { hole(40 + 10 * n as i32).to_vec() };
        let down: Vec<_> = if n == 0 { side(80) } else { hole(30 + 10 * n as i32).iter().rev().map(|q| (1.0 - q.0, q.1, q.2 * 0.55)).collect() };
        if k.lod == 2 { strips.push(quad(vec2((x0 + x1) * 0.5, 0.0), x1 - x0, 2.0 * h)); continue }
        torn(&mut o, 1 + k.lod.min(1) as usize, vec2(x0, -h), vec2(x1, -h), &low);
        torn(&mut o, 1 + k.lod.min(1) as usize, vec2(x1, -h), vec2(x1, h), &up);
        torn(&mut o, 1 + k.lod.min(1) as usize, vec2(x1, h), vec2(x0, h), &top);
        torn(&mut o, 1 + k.lod.min(1) as usize, vec2(x0, h), vec2(x0, -h), &down);
        strips.push(o);
    }
    for o in &strips { paint(k, o, 0.006, field, 0.0) }
    // rain has thinned the colour in a few places, two tones one inside the other
    if k.lod < 2 { for i in 0..4 {
        let c = [vec2(-1.08, 0.62), vec2(1.05, -0.55), vec2(-0.95, -0.72), vec2(0.98, 0.66)][i as usize] + vec2(r(90 + i) - 0.5, r(95 + i) - 0.5) * 0.2;
        for (step, grow) in [(0, 1.0f32), (1, 0.55)] {
            if step == 1 && k.lod > 0 { continue }
            let blot: Vec<Vec2> = (0..11).map(|j| { let a = j as f32 / 11.0 * TAU; c + vec2(a.cos() * 0.4, a.sin() * 0.27) * grow * (0.65 + 0.5 * hash2(j, seed + 9 * i, 21 + step)) }).collect();
            paint(k, &blot, 0.008 + 0.002 * step as f32, S { c: mix_rgb(old.c, FADED, 0.36 + 0.16 * step as f32), ..old }, 0.0);
        }
    } }
    // the line only where there is still paint under it
    let inside = |q: Vec2| strips.iter().any(|o| (0..o.len()).filter(|&i| { let (a, b) = (o[i], o[(i + 1) % o.len()]); (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1);
    if k.lod < 2 { for (e, (a, b)) in [(vec2(-1.9, 1.2), vec2(1.9, 1.2)), (vec2(-1.9, -1.2), vec2(1.9, -1.2)), (vec2(1.88, -1.2), vec2(1.88, 1.2)), (vec2(-1.88, -1.2), vec2(-1.88, 1.2f32))].into_iter().enumerate() {
        let n = (a.distance(b) / 0.1) as i32;
        let at = |i: i32| a.lerp(b, i as f32 / n as f32);
        let mut from = None;
        for i in 0..=n {
            let there = i < n && inside(at(i)) && inside(at(i + 1)) && hash2(i / 2, e as i32 + 4 * seed, 12) > 0.12;
            match (there, from) {
                (true, None) => from = Some(i),
                (false, Some(f)) => { let (p, q) = (at(f), at(i)); paint(k, &quad((p + q) * 0.5, (q.x - p.x).max(0.045), (q.y - p.y).max(0.045)), 0.013, PALE, 0.7); from = None }
                _ => {}
            }
        }
    } }
    k.at(Mat4::from_scale(vec3(BIG, BIG, 1.0)), picture);
}
/// Where the picture has come off (x, y, radius) its ground `c` shows; laid last.
fn flakes(k: &mut K, c: u32, spots: &[(f32, f32, f32)]) {
    if k.lod == 2 { return }
    for (i, &(x, y, r)) in spots.iter().enumerate() {
        let p: Vec<Vec2> = (0..7).map(|j| { let a = j as f32 / 7.0 * TAU; vec2(x + a.cos() * r * (0.7 + 0.6 * hash2(j, i as i32, 8)), y + a.sin() * r * (0.5 + 0.5 * hash2(j, i as i32, 9))) }).collect();
        let old = s(Mat::Plaster, c);
        paint(k, &p, 0.022, S { c: mix_rgb(old.c, FADED, 0.35), ..old }, 0.0);
    }
}

/// Boat goods: a flat-bottomed boat under a lug sail, on two waves.
fn sign_boat(k: &mut K) {
    sign(k, 0x4F8C86, 1, |k| {
        paint(k, &[vec2(-1.05, -0.28), vec2(-0.72, -0.62), vec2(0.62, -0.62), vec2(1.12, -0.2), vec2(0.75, -0.33), vec2(-0.7, -0.36)], 0.014, INKY, 0.4);
        paint(k, &quad(vec2(0.08, 0.25), 0.06, 1.25), 0.014, INKY, 0.4);
        paint(k, &[vec2(-0.62, -0.2), vec2(0.62, -0.16), vec2(0.5, 0.86), vec2(-0.34, 0.58)], 0.016, PALE, 0.35);
        if k.lod < 2 { for (y, x0, x1) in [(-0.74f32, -1.15f32, 1.1f32), (-0.9, -0.85, 1.3)] { let p: Vec<Vec2> = lin(0.0, 1.0, 16).into_iter().map(|q| vec2(lerp(x0, x1, q), y + 0.035 * (q * PI * 6.0).sin())).collect(); stroke(k, &p, 0.055, 0.014, PALE) } }
        flakes(k, 0x4F8C86, &[(0.2, 0.1, 0.09), (-0.2, 0.42, 0.13), (0.5, -0.5, 0.07)]);
    });
}
/// Tea: a round pot with steam.
fn sign_teapot(k: &mut K) {
    sign(k, 0x5F8058, 2, |k| {
        let c = vec2(-0.05, -0.28);
        stroke(k, &arc(c + vec2(0.62, 0.04), 0.3, -1.9, 1.9, 10), 0.1, 0.014, PALE);
        paint(k, &[c + vec2(-0.5, -0.3), c + vec2(-0.55, 0.0), c + vec2(-0.92, 0.42), c + vec2(-1.04, 0.36), c + vec2(-0.78, -0.12)], 0.014, PALE, 0.3);
        paint(k, &oval(c, 0.72, 0.52, 22), 0.016, PALE, 0.3);
        paint(k, &quad(c + vec2(0.0, -0.52), 0.66, 0.09), 0.018, PALE, 0.3);
        paint(k, &oval(c + vec2(0.0, 0.5), 0.36, 0.085, 14), 0.018, INKY, 0.4);
        paint(k, &oval(c + vec2(0.0, 0.64), 0.09, 0.09, 10), 0.018, INKY, 0.4);
        if k.lod < 2 {
            stroke(k, &arc(c, 0.55, 3.5, 4.6, 8), 0.035, 0.020, s(Mat::Plaster, 0xCDB88E));
            for x in [-0.95f32, -0.72] { let p: Vec<Vec2> = lin(0.0, 1.0, 8).into_iter().map(|q| vec2(x + 0.06 * (q * 6.0).sin(), 0.32 + 0.5 * q)).collect(); stroke(k, &p, 0.045, 0.014, PALE) }
        }
        flakes(k, 0x5F8058, &[(0.3, -0.45, 0.1), (-0.35, -0.1, 0.12), (0.1, 0.3, 0.05)]);
    });
}
/// The lantern maker's: a ribbed paper lantern on its cord.
fn sign_lantern(k: &mut K) {
    sign(k, 0x3F5A6E, 3, |k| {
        let c = vec2(0.0, -0.02);
        paint(k, &quad(vec2(0.0, 0.86), 0.04, 0.3), 0.014, PALE, 0.4);
        paint(k, &oval(c, 0.72, 0.6, 22), 0.014, s(Mat::Plaster, 0xD9743C), 0.4);
        if k.lod < 2 { for r in [-0.5f32, -0.24, 0.24, 0.5] { let p: Vec<Vec2> = lin(-1.25, 1.25, 10).into_iter().map(|a| c + vec2(r * a.cos(), 0.58 * a.sin())).collect(); stroke(k, &p, 0.028, 0.018, PALE) } }
        for sg in [-1.0f32, 1.0] { paint(k, &quad(c + vec2(0.0, sg * 0.63), 0.5, 0.13), 0.018, PALE, 0.35) }
        paint(k, &quad(vec2(0.0, -0.84), 0.13, 0.24), 0.014, PALE, 0.4);
        flakes(k, 0x3F5A6E, &[(0.45, -0.28, 0.11), (-0.38, 0.3, 0.1), (0.05, -0.8, 0.06)]);
    });
}
/// The ice hall's: a fish.
fn sign_fish(k: &mut K) {
    sign(k, 0x6E94A6, 4, |k| {
        let back: Vec<Vec2> = lin(0.0, 1.0, 10).into_iter().map(|q| vec2(lerp(1.05, -0.62, q), 0.42 * (q.sqrt() * PI).sin().max(0.0) + 0.05)).collect();
        let body: Vec<Vec2> = back.iter().copied().chain(back.iter().rev().map(|q| vec2(q.x, -q.y * 0.9))).collect();
        paint(k, &[vec2(-0.52, 0.0), vec2(-1.12, 0.46), vec2(-0.96, 0.0), vec2(-1.12, -0.44)], 0.014, PALE, 0.35);
        paint(k, &body, 0.016, PALE, 0.35);
        paint(k, &oval(vec2(0.76, 0.12), 0.055, 0.055, 9), 0.020, INKY, 0.2);
        if k.lod < 2 {
            stroke(k, &arc(vec2(0.86, 0.0), 0.34, 2.5, 3.78, 7), 0.04, 0.020, INKY);
            for (x, r) in [(0.34f32, 0.2f32), (0.12, 0.2), (-0.1, 0.13)] { stroke(k, &arc(vec2(x, 0.0), r, 2.3, 3.98, 5), 0.03, 0.020, s(Mat::Plaster, 0x8FA9B2)) }
        }
        flakes(k, 0x6E94A6, &[(0.3, 0.18, 0.1), (-0.3, -0.05, 0.08), (-0.95, 0.25, 0.08)]);
    });
}

// ---- windows ----

/// Width and height of the opening; it starts 8 cm above the origin, on the sill.
const WIN: Vec2 = vec2(0.86, 1.12);
const SILL: f32 = 0.08;

/// One louvred leaf, hinge at x = 0, running to +X.
fn louvre(k: &mut K, w: f32, h: f32) {
    if k.lod > 0 { k.b(vec3(w * 0.5, h * 0.5, 0.0), vec3(w, h, 0.035), 0.0, LEAF.k(0.94)); return }
    for x in [0.03, w - 0.03] { k.b(vec3(x, h * 0.5, 0.0), vec3(0.06, h, 0.04), 0.0, LEAF) }
    for y in [0.035, h * 0.46, h - 0.035] { k.b(vec3(w * 0.5, y, 0.0), vec3(w - 0.12, 0.07, 0.036), 0.0, LEAF) }
    for y in lin(0.1, h - 0.1, 8) { if (y - h * 0.46).abs() > 0.05 { k.br(vec3(w * 0.5, y, 0.0), vec3(w - 0.12, 0.095, 0.012), 0.0, Quat::from_rotation_x(0.6), LEAF.k(0.9)) } }
}
/// Lime frame, sill and head round a dark opening.
fn opening(k: &mut K) {
    let (w, h) = (WIN.x, WIN.y);
    k.b(vec3(0.0, h * 0.5 + SILL, -0.012), vec3(w, h, 0.024), 0.0, DARK_ROOM);
    k.b(vec3(0.0, SILL * 0.5, -0.075), vec3(w + 0.3, SILL, 0.15), 0.012, LIME);
    k.b(vec3(0.0, h + 0.15, -0.055), vec3(w + 0.3, 0.13, 0.11), 0.012, LIME);
    for sg in [-1.0f32, 1.0] { k.b(vec3(sg * (w * 0.5 + 0.045), h * 0.5 + SILL, -0.04), vec3(0.09, h, 0.08), 0.0, LIME.k(0.96)) }
}
/// Lived in: one leaf folded back, the other half open, a curtain, bars, two pots of herbs on the sill.
fn win(k: &mut K) {
    opening(k);
    if k.lod < 2 {
        let n = if k.hi() { 12 } else { 4 };
        let m = grid(&lin(-0.42, 0.1, n), &[0.0, 1.0], 60.0, |x, v| vec3(x, lerp(1.18, 0.34, v), -0.032 + 0.007 * (x * 46.0).sin()));
        k.put(outward(m), s(Mat::Fabric, 0xC9B07A));
        for x in [-0.3f32, -0.1, 0.1, 0.3] { k.b(vec3(x, WIN.y * 0.5 + SILL, -0.055), vec3(0.026, WIN.y, 0.026), 0.0, WOOD) }
        k.b(vec3(0.0, 0.7, -0.05), vec3(WIN.x, 0.035, 0.02), 0.0, WOOD);
    }
    let hinge = WIN.x * 0.5 + 0.05;
    k.at(t(hinge, SILL, -0.105), |k| louvre(k, 0.45, WIN.y));
    k.at(t(-hinge, SILL, -0.09) * ry(PI + 0.95), |k| louvre(k, 0.45, WIN.y));
    for (x, r, c) in [(-0.2f32, 0.062f32, [98u8, 128, 70]), (0.16, 0.075, [116, 138, 78])] {
        k.lathe(vec3(x, SILL, -0.085), &[(r * 0.7, 0.0), (r, 0.1), (r * 1.12, 0.105), (r * 1.12, 0.13), (0.0, 0.125)], 9, CLAY);
        if k.lod < 2 { for i in 0..3 { k.raw(card(0.24, 0.24).card_paint(Mat::Leaves, c, 40).ry(i as f32 * PI / 3.0).at(vec3(x, 0.17, -0.085))) } }
    }
}
/// Closed for the day: both leaves shut, an iron bar across them.
fn win_shut(k: &mut K) {
    opening(k);
    let half = WIN.x * 0.5;
    k.at(t(-half, SILL, -0.06), |k| louvre(k, half - 0.006, WIN.y));
    k.at(t(0.006, SILL, -0.052), |k| louvre(k, half - 0.006, WIN.y));
    k.b(vec3(0.0, 0.66, -0.095), vec3(WIN.x + 0.06, 0.035, 0.016), 0.0, IRON);
    for x in [-0.38f32, 0.38] { k.bolt(vec3(x, 0.66, -0.103), Vec3::NEG_Z, 0.02, IRON) }
}
/// A sheet turned so that it faces away from the wall.
fn outward(mut m: MeshData) -> MeshData {
    let sum: f32 = m.verts.iter().map(|v| v.n().z).sum();
    if sum > 0.0 { for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for c in m.idx.chunks_mut(3) { c.swap(1, 2) } }
    m
}

// ---- rain ----

/// Rain pipe over two storeys: hopper under the eave, straps, shoe over a stone dish; below every strap the rust has run down the plaster.
fn pipe(k: &mut K) {
    const TOP: f32 = 7.35;
    let z = -0.115;
    k.pipe(&[vec3(0.0, TOP, z), vec3(0.0, 0.34, z), vec3(0.0, 0.2, z - 0.16)], 0.09, 0.052, 9, IRON);
    k.b(vec3(0.0, TOP + 0.17, z - 0.02), vec3(0.32, 0.24, 0.23), 0.015, IRON);
    k.cone(vec3(0.0, TOP - 0.06, z), vec3(0.0, TOP + 0.06, z), 0.06, 0.12, 8, IRON.k(0.92));
    k.lathe(vec3(0.0, 0.0, z - 0.28), &[(0.3, 0.0), (0.3, 0.08), (0.24, 0.1), (0.2, 0.06), (0.0, 0.05)], 12, STONE);
    for (i, y) in [1.35f32, 3.05, 5.05, 6.75].into_iter().enumerate() {
        k.b(vec3(0.0, y, -0.085), vec3(0.2, 0.055, 0.17), 0.0, IRON.k(0.78));
        if k.lod == 2 { continue }
        for (j, (x, w, l)) in [(-0.1f32, 0.05f32, 0.75f32), (0.09, 0.065, 1.05), (0.015, 0.1, 0.5)].into_iter().enumerate() {
            let l = l * (0.75 + 0.5 * hash2(i as i32, j as i32, 4));
            let edge = |q: f32, sg: f32| vec2(x + sg * w * 0.5 * (1.0 - q * 0.8) + 0.012 * (q * 9.0 + i as f32).sin(), y - 0.02 - l * q);
            let o: Vec<Vec2> = lin(0.0, 1.0, 5).into_iter().map(|q| edge(q, 1.0)).chain(lin(1.0, 0.0, 5).into_iter().map(|q| edge(q, -1.0))).collect();
            paint(k, &o, 0.005, RUSTY, 0.9);
        }
    }
}

// ---- what stands at the foot of a wall ----

/// Lean-to, 3.2 m wide and 1.4 m deep: boards on two posts, laths and stones that hold them down, one side closed. What is kept under it is placed separately.
fn leanto(k: &mut K) {
    const H: f32 = 1.6;
    k.jit = 0.12;
    let (a, b) = (vec3(0.0, 2.72, 0.0), vec3(0.0, 2.2, -1.42));
    let (mid, len) = ((a + b) * 0.5, a.distance(b));
    let tilt = Quat::from_rotation_x(-((a.y - b.y) / 1.42).atan());
    if k.lod == 2 { k.br(mid, vec3(2.0 * H, 0.05, len), 0.0, tilt, DECK) } else {
        let n = if k.hi() { 13 } else { 5 };
        let w = 2.0 * H / n as f32;
        for i in 0..n { let l = len + 0.09 * (hash2(i, 5, 2) - 0.5); k.br(vec3(w * (i as f32 + 0.5) - H, mid.y + 0.012 * (i % 2) as f32, mid.z), vec3(w - 0.008, 0.028, l), 0.0, tilt, DECK.k(0.82 + 0.4 * hash2(i, 9, 1))) }
        for q in [0.22f32, 0.8] { k.br(a.lerp(b, q) + Vec3::Y * 0.045, vec3(2.0 * H - 0.1, 0.035, 0.07), 0.0, tilt, WOOD) }
        for (x, q) in [(-1.1f32, 0.8f32), (0.15, 0.82), (1.2, 0.78), (0.7, 0.24)] { k.rbr(a.lerp(b, q) + vec3(x, 0.115, 0.0), vec3(0.26, 0.13, 0.19), 0.05, 1, Quat::from_rotation_y(x * 3.0) * tilt, STONE) }
    }
    k.b(vec3(0.0, 2.62, -0.05), vec3(2.0 * H, 0.12, 0.09), 0.008, WOOD);
    k.b(vec3(0.0, 2.17, -1.24), vec3(2.0 * H, 0.12, 0.1), 0.008, WOOD);
    for sg in [-1.0f32, 1.0] {
        let x = sg * (H - 0.12);
        k.b(vec3(x, 1.12, -1.24), vec3(0.11, 1.98, 0.11), 0.012, WOOD);
        k.b(vec3(x, 0.07, -1.24), vec3(0.24, 0.14, 0.24), 0.02, STONE);
        k.beam(vec3(x, 2.12, -1.24), vec3(x, 2.58, -0.04), 0.08, 0.09, 0.0, WOOD);
        if k.lod < 2 { k.beam(vec3(x, 1.75, -1.24), vec3(x - sg * 0.38, 2.12, -1.24), 0.06, 0.07, 0.0, WOOD) }
        k.sb(vec3(x, 1.1, -1.24), vec3(0.13, 2.2, 0.13));
    }
    let n = if k.hi() { 6 } else { 1 };
    let w = 1.12 / n as f32;
    for i in 0..n { let z = -0.06 - w * (i as f32 + 0.5); let h = 2.52 + 0.366 * z; k.b(vec3(H - 0.12, h * 0.5 + 0.03, z), vec3(0.028, h, w - 0.01), 0.0, DECK.k(0.8 + 0.35 * hash2(i, 3, 6))) }
    k.sb(vec3(H - 0.12, 1.15, -0.62), vec3(0.06, 2.3, 1.14));
    k.sramp(a + Vec3::Y * 0.03, b + Vec3::Y * 0.03, 2.0 * H, 0.07);
}
/// Baskets: a nested pile, a full-bellied one with a lid beside it, and the carrying pole against the wall.
fn baskets(k: &mut K) {
    let band = |k: &mut K, at: Vec3, r: f32| if k.hi() { let m = cyl(r, r + 0.006, 0.035, 14, 0.0, 0).at(at); k.put(m, CANE.k(0.6)) };
    for i in 0..5 {
        if k.lod == 2 && i % 4 != 0 { continue }
        let o = vec3(-0.3 + 0.02 * (i % 2) as f32, 0.15 * i as f32, -0.34);
        let c = CANE.k(1.0 - 0.07 * (i % 3) as f32);
        if i == 4 { k.lathe(o, &[(0.19, 0.0), (0.29, 0.34), (0.27, 0.34), (0.18, 0.05), (0.0, 0.05)], 14, c) } else { k.lathe(o, &[(0.19, 0.0), (0.29, 0.34)], 14, c) }
        band(k, o + Vec3::Y * 0.3, 0.287);
    }
    let o = vec3(0.42, 0.0, -0.38);
    k.lathe(o, &[(0.2, 0.0), (0.33, 0.2), (0.33, 0.36), (0.25, 0.5), (0.27, 0.51), (0.14, 0.58), (0.0, 0.6)], 14, CANE.k(0.84));
    band(k, o + Vec3::Y * 0.3, 0.332);
    k.rod(vec3(0.12, 0.0, -0.3), vec3(0.5, 2.0, -0.03), 0.02, 6, s(Mat::WoodRough, 0xC7AE74));
    // one block up to the wall: between jar, stack and plaster a player landing on the jar was pinched
    k.sb(vec3((o.x - 0.3) * 0.5, 0.46, -0.33), vec3(o.x + 0.3 + 0.6, 0.92, 0.66));
}
/// Split logs between two stakes, 1.7 m wide, 1 m high; the top rows have been begun from one side.
fn firewood(k: &mut K) {
    const FRONT: f32 = -0.42;
    let bark = s(Mat::WoodRough, 0x7A5F48);
    let cut = s(Mat::WoodRough, 0xD2AC78);
    k.jit = 0.16;
    k.b(vec3(0.0, 0.25, -0.2), vec3(1.6, 0.5, 0.34), 0.0, bark.k(0.7));
    k.b(vec3(-0.32, 0.62, -0.2), vec3(0.96, 0.3, 0.34), 0.0, bark.k(0.7));
    if k.lod == 2 { k.b(vec3(0.0, 0.26, -0.38), vec3(1.6, 0.52, 0.04), 0.0, cut.k(0.7)); k.b(vec3(-0.32, 0.64, -0.38), vec3(0.96, 0.28, 0.04), 0.0, cut.k(0.7)) } else {
        let (n, step, sides) = if k.hi() { (11, 0.142f32, 6u32) } else { (6, 0.26, 5) };
        let rows = (0.98 / step) as i32;
        for j in 0..rows { for i in 0..n {
            let x = -0.76 + step * (i as f32 + 0.5 * (j % 2) as f32);
            if x > 0.78 || j > rows - 3 && x > 0.15 { continue }
            let q = hash2(i, j, 7);
            let r = step * (0.47 + 0.05 * q);
            let o = vec3(x, step * 0.5 + 0.88 * step * j as f32, FRONT + 0.05 * hash2(j, i, 3));
            // a log lies along Z; its end is the cut face you see
            let log = cyl(r, r, 0.3, sides, 0.0, 2).ry(q * 6.0).rx(-PI * 0.5).at(o + Vec3::Z * 0.3);
            k.put(log, if q > 0.12 { cut.k(0.8 + 0.3 * q) } else { bark });
        } }
    }
    for sg in [-1.0f32, 1.0] { k.rod(vec3(sg * 0.86, 0.0, -0.3), vec3(sg * 0.88, 1.15, -0.27), 0.035, 6, DECK) }
    k.sb(vec3(0.0, 0.48, -0.22), vec3(1.72, 0.96, 0.44));
}

// ---- what hangs ----

/// The washing line at `x`: 3 m between two arms, sagging 10 cm.
fn line_at(x: f32) -> Vec3 { vec3(x, -0.10 * (1.0 - (x / 1.5) * (x / 1.5)), -0.62) }
/// Two iron arms with their stays, and the line between them.
fn arms(k: &mut K) {
    for x in [-1.5f32, 1.5] {
        k.b(vec3(x, -0.12, -0.012), vec3(0.09, 0.42, 0.024), 0.0, IRON);
        k.rod(vec3(x, 0.0, 0.0), vec3(x, 0.0, -0.68), 0.016, 5, IRON);
        k.rod(vec3(x, -0.28, 0.0), vec3(x, -0.01, -0.5), 0.012, 4, IRON);
    }
    if k.lod < 2 { let p: Vec<Vec3> = lin(-1.5, 1.5, 8).into_iter().map(line_at).collect(); k.tube(&p, &[0.009], 4, ROPE) }
}
/// One piece of cloth hanging from `top`: `w0` wide above, `w1` below, `h` long, moved a little by the wind.
fn cloth(k: &mut K, top: Vec3, w0: f32, w1: f32, h: f32, c: S) {
    let (nx, ny) = match k.lod { 0 => (5, 4), 1 => (3, 2), _ => (1, 1) };
    let turn = top.x * 5.0;
    let m = grid(&lin(-0.5, 0.5, nx), &lin(0.0, 1.0, ny), 70.0, |u, v| {
        let blown = v * (0.05 + 0.05 * (u * 9.0 + turn).sin()) + 0.012 * (u * 22.0 + turn).sin();
        vec3(top.x + u * lerp(w0, w1, v), top.y - h * v, top.z - blown)
    });
    k.put(two_sided(m), c);
}
fn shirt(k: &mut K, top: Vec3, size: f32, c: S) {
    cloth(k, top, 0.5 * size, 0.56 * size, 0.72 * size, c);
    for sg in [-1.0f32, 1.0] { k.at(t(top.x + sg * 0.33 * size, top.y - 0.015, top.z) * rz(sg * 0.28), |k| cloth(k, Vec3::ZERO, 0.26 * size, 0.2 * size, 0.46 * size, c.k(0.95))) }
}
fn trousers(k: &mut K, top: Vec3, size: f32, c: S) {
    cloth(k, top, 0.46 * size, 0.48 * size, 0.24 * size, c);
    for sg in [-1.0f32, 1.0] { cloth(k, top + vec3(sg * 0.125, -0.22, 0.0) * size, 0.225 * size, 0.2 * size, 0.7 * size, c.k(0.96)) }
}
/// A family's washing: two big shirts, a child's, trousers, a towel.
fn wash(k: &mut K) {
    arms(k);
    let f = |hex| s(Mat::Fabric, hex);
    shirt(k, line_at(-1.08), 1.0, f(0xEDE6D6));
    trousers(k, line_at(-0.42), 0.95, f(0x55697C));
    shirt(k, line_at(0.14), 0.62, f(0xC98F4A));
    shirt(k, line_at(0.68), 0.94, f(0x6F9A8C));
    cloth(k, line_at(1.18), 0.34, 0.34, 0.62, f(0xE4D3B4));
}
/// Long lengths of cloth, as a dyer hangs them; takes the tint.
fn wash_long(k: &mut K) {
    arms(k);
    for (x, w, h, tone) in [(-1.0f32, 0.72f32, 1.7f32, 1.0f32), (-0.18, 0.66, 1.45, 0.84), (0.62, 0.72, 1.62, 0.94), (1.2, 0.34, 1.1, 0.78)] { cloth(k, line_at(x), w, w, h, s(Mat::Fabric, 0xF4F1EA).tint().k(tone)) }
}
/// A net mender's wall: a net over a rail on three pegs, its corks along the edge, and two oars above it.
fn nets(k: &mut K) {
    for x in [-1.25f32, 0.0, 1.25] {
        k.b(vec3(x, 0.0, -0.09), vec3(0.06, 0.08, 0.2), 0.0, WOOD);
        k.b(vec3(x, 0.02, -0.012), vec3(0.14, 0.3, 0.024), 0.0, WOOD);
    }
    for x in [-0.8f32, 0.8] { k.b(vec3(x, 0.47, -0.08), vec3(0.05, 0.06, 0.18), 0.0, WOOD); k.b(vec3(x, 0.57, -0.08), vec3(0.05, 0.05, 0.18), 0.0, WOOD) }
    k.rod(vec3(-1.45, 0.05, -0.13), vec3(1.45, 0.05, -0.13), 0.035, 7, DECK);
    let (nx, ny) = match k.lod { 0 => (18, 5), 1 => (9, 4), _ => (5, 1) };
    let low = |x: f32| -1.2 - 0.26 * (x * 2.3 + 0.4).sin();
    let net = grid(&lin(-1.3, 1.3, nx), &lin(0.0, 1.0, ny), 60.0, |x, v| vec3(x * (1.0 - 0.09 * v), lerp(0.09, low(x), v), -0.16 - 0.05 * v * (x * 11.0).sin() - 0.07 * (v * PI).sin()));
    k.put(two_sided(net), s(Mat::Fabric, 0x7E5A44));
    if k.lod < 2 { for x in lin(-1.2, 1.2, 9) { k.b(vec3(x * 0.91, low(x), -0.17), vec3(0.075, 0.1, 0.075), 0.0, s(Mat::WoodRough, 0xE0B77C)) } }
    for (y, sg) in [(0.52f32, 1.0f32), (0.62, -1.0)] { // oars, blades to opposite sides
        k.rod(vec3(-1.55 * sg, y, -0.1), vec3(0.85 * sg, y, -0.1), 0.026, 6, DECK.k(1.25));
        k.b(vec3(1.25 * sg, y, -0.1), vec3(0.85, 0.15, 0.03), 0.01, DECK.k(1.15));
        k.b(vec3(1.62 * sg, y, -0.1), vec3(0.12, 0.152, 0.032), 0.0, s(Mat::WoodPainted, 0x3F8472));
    }
}

pub const PROPS: &[Prop] = &[
    px("wall_sign_boat", sign_boat, 2.6, 0.0, false, true), px("wall_sign_teapot", sign_teapot, 2.6, 0.0, false, true), px("wall_sign_lantern", sign_lantern, 2.6, 0.0, false, true), px("wall_sign_fish", sign_fish, 2.6, 0.0, false, true),
    px("wall_win", win, 1.0, 0.0, false, false), px("wall_win_shut", win_shut, 1.0, 0.0, false, false), px("wall_pipe", pipe, 2.0, 0.0, false, false),
    px("wall_leanto", leanto, 1.8, 0.0, true, false), px("wall_baskets", baskets, 0.9, 0.0, true, false), px("wall_firewood", firewood, 1.0, 0.0, true, false),
    px("wall_wash", wash, 1.6, 0.0, false, false), px("wall_wash_long", wash_long, 1.6, 0.0, false, false), px("wall_nets", nets, 1.5, 0.0, false, false),
];
