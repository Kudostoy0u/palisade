//! Kiln country (regions north and quill). Brick panels that take the place of the standard ones, same openings and sizes:
//! `shell_*` = a house the movers emptied: frame, glass and door torn out, ragged brick jambs, plaster coming off; `door_glazed` = doorway in a surround of glazed bricks.
//! Finishes: "" rose brick with bottle green glaze, .b limewashed with amber glaze. Everything else comes from kit/brick, walls and roofs in any combination.
use super::geo::*;
use super::style::{pal_finish, Pal, St};
use super::wall::{self, band, tb, Op, H, K, T};
use pal_core::material::Mat;
use pal_core::math::{self, *};
use pal_core::*;
use std::f32::consts::TAU;

pub const PARTS: [&str; 4] = ["shell_window", "shell_door", "shell_wide", "door_glazed"];
pub const FINISHES: u8 = 2;
/// Limewash once more with the damage on the other side and the single bricks elsewhere, mesh suffix `.c`, only for the `shell_*` parts.
const TURNED: u8 = 2;
/// Mesh for a place in a street: limewashed shells take one of two arrangements by `place`, so equal walls do not repeat their bare bricks.
pub fn name(part: &str, lime: bool, place: IVec3) -> String {
    let turned = part.starts_with("shell") && math::hash2(place.x + place.y * 7, place.z, 89) > 0.5; format!("kit/kilnhouse/{part}{}", match (lime, turned) { (false, _) => "", (true, false) => ".b", (true, true) => ".c" })
}
const RAW: Paint = fixed(Mat::Brick, 226, 206, 192);
const GLAZE: [[u8; 3]; 2] = [[44, 104, 88], [204, 136, 56]];
fn ops(part: &str) -> Vec<Op> { match part { "shell_window" => wall::window(St::Brick), "shell_wide" => vec![wall::WIDE], _ => vec![wall::DOOR] } }
fn r01(a: i32, b: i32, s: u32) -> f32 { math::hash2(a, b, s) }

/// Everything a brick panel has except what stands in and around its opening.
fn base(p: &Pal, lod: u8, ops: &[Op], reveal: Paint, gap: f32) -> G {
    let mut g = G::new(lod); let holes: Vec<Rect> = ops.iter().map(|o| o.r).collect(); let fit = vec2(5.0, H); let (x0, x1) = (-2.5, 2.5);
    let (ay, segs) = wall::cladding(p, lod, x0, x1); g.sheet(&Sheet { side: -1.0, off: T, along_y: ay, segs: &segs, c0: x0, c1: x1, holes: &holes, cw: 0.2, clip: None, fit });
    let inn = [seg(0.0, 0.0, 1.1, 0.0, p.low_in), seg(1.1, 0.0, wall::FRIEZE, 0.0, p.wall_in), seg(wall::FRIEZE, 0.0, H, 0.0, p.ceil.mat(Mat::Plaster))]; g.sheet(&Sheet { side: 1.0, off: T, along_y: true, segs: &inn, c0: x0, c1: x1, holes: &holes, cw: 0.12, clip: None, fit });
    let e = 0.004; for (x, n) in [(x0 + e, -1.0), (x1 - e, 1.0)] { g.quad([vec3(x, 0.0, -T + 0.006), vec3(x, H - 0.01, -T + 0.006), vec3(x, H - 0.01, T), vec3(x, 0.0, T)], Vec3::X * n, p.raw) }
    g.quad([vec3(x0, H - 0.01, -T), vec3(x1, H - 0.01, -T), vec3(x1, H - 0.01, T), vec3(x0, H - 0.01, T)], Vec3::Y, p.raw); let mut c = vec![]; wall::band_gaps(x0, x1, ops, &mut c); for (a, b) in c { g.quad([vec3(a, 0.01, -T), vec3(b, 0.01, -T), vec3(b, 0.01, T), vec3(a, 0.01, T)], -Vec3::Y, p.raw) }
    for o in ops { wall::reveals(&mut g, o, T, reveal); if o.k != K::Win && lod < 2 { g.board(vec3(o.r.x0, 0.0, -T - 0.05), vec3(o.r.x1, 0.018, T), 0.008, NY | NX | PX, 0, p.stone.k(0.8)) } }
    band(&mut g, -1.0, x0, x1, 0.0, 0.24, T, 0.036, 0.014, ops, gap, p.base); band(&mut g, -1.0, x0, x1, 3.78, H, T, 0.042, 0.014, ops, 0.0, p.trim);
    if lod == 0 { band(&mut g, -1.0, x0, x1, 3.68, 3.78, T, 0.024, 0.01, ops, 0.0, p.ext.k(0.9)); wall::interior_trim(&mut g, St::Brick, p, x0, x1, ops, 1.0, T, true) }
    g
}
fn finish(g: G, ops: &[Op]) -> MeshData { if g.lod > 1 { return g.m } let sills: Vec<Rect> = ops.iter().filter(|o| o.k == K::Win).map(|o| o.r).collect(); let mut m = g.bake(0.6, &wall::room_occluders()); wall::even_seams(&mut m, T); wall::even_front(&mut m); weather(&mut m, &sills, 0.1, H, 0.24); m }
/// Bricks on end over an opening, a few of them gone.
fn soldiers(g: &mut G, r: Rect, reach: f32, h: f32, depth: f32, lost: f32, q: Paint) {
    let (a, b) = (r.x0 - reach, r.x1 + reach); if g.lod > 0 { tb(g, -1.0, rect(a, b, r.y1, r.y1 + h), T, depth, 0.0, 0, q.k(0.94)); return }
    let n = ((b - a) / 0.125).round() as i32; let w = (b - a) / n as f32; for i in 0..n { let x = a + i as f32 * w; let k = r01(i, 1, 73); if k < lost || lost > 0.15 && i == n / 3 { continue } tb(g, -1.0, rect(x + 0.006, x + w - 0.006, r.y1, r.y1 + h - if i % 2 == 0 { 0.0 } else { 0.012 }), T, depth, 0.0, 0, q.k(0.86 + k * 0.24)) }
}
/// Where the coat has come off: a broken edge of the coat, a dark line under it, and the brick 1 cm further back.
#[allow(clippy::too_many_arguments)]
pub(super) fn bare(g: &mut G, side: f32, r: Rect, c: Vec2, h: Vec2, seed: u32, q: Paint, coat: Paint) {
    let keep = |p: Vec2| vec2(if c.x > r.x1 { p.x.clamp(r.x1, 2.48) } else { p.x.clamp(-2.48, r.x0) }, p.y); let n = if g.lod == 0 { 9 } else { 6 }; let z = |p: Vec2, d: f32| p.extend(side * (T + d));
    let ring = |grow: f32| -> Vec<Vec2> { (0..n).map(|i| { let a = (i as f32 + (r01(i, 3, seed) - 0.5) * 0.7) / n as f32 * TAU; let d = vec2(a.cos(), a.sin()); keep(c + d * h * (0.74 + r01(i, 5, seed) * 0.46) + d * grow * (0.6 + r01(i, 6, seed) * 0.8)) }).collect() }; let (p, o) = (ring(0.0), ring(0.034));
    for i in 0..n as usize { let j = (i + 1) % n as usize; let (a, b) = (p[i], p[j]); if (a - b).length() < 0.004 { continue }
        g.poly(&[z(c, 0.002), z(a, 0.002), z(b, 0.002)], Vec3::Z * side, q); let m = g.m.verts.len(); if m >= 3 { for (k, e) in [(2, a), (1, b)] { let s = if e.y > c.y { 0.6 } else { 0.86 }; for x in &mut g.m.verts[m - k].col[..3] { *x = (*x as f32 * s) as u8 } } } // the lip above throws its shadow on the brick
        if g.lod > 0 || (a.x == b.x && (a.x == r.x0 || a.x == r.x1)) { continue } let out = ((a + b) * 0.5 - c).normalize_or(Vec2::Y);
        g.quad([z(o[i], 0.001), z(o[j], 0.001), z(b, 0.012), z(a, 0.012)], (out * 0.35).extend(side).normalize(), coat); g.quad([z(a, 0.012), z(b, 0.012), z(b, 0.002), z(a, 0.002)], (-out).extend(0.0), q.k(0.4)) }
}

/// Limewash worn off along the joints: whole bricks, course by course from `j0` upward, on the grid of the wall behind (courses 0.125 m, bricks 5/18 m, every other course half a brick on),
/// with a thin rubbed border. A span that starts or ends at the opening stays flush with it. In long spans a brick keeps its lime here and there, or the patches would read as stairs.
fn worn(g: &mut G, j0: i32, spans: &[(f32, f32)], open: Rect, q: Paint, rub: Paint) {
    let at_open = |x: f32| (x - open.x0).abs() < 1e-4 || (x - open.x1).abs() < 1e-4; const BRICK: f32 = 5.0 / 18.0;
    for (i, &(a, b)) in spans.iter().enumerate() {
        let j = j0 + i as i32; let o = if j % 2 == 0 { 0.5 } else { 0.0 }; let snap = |x: f32| if at_open(x) { x } else { (((x + 2.5) * 3.6 - o).round() + o) / 3.6 - 2.5 };
        let (a, b) = (snap(a).max(-2.45), snap(b).min(2.45)); if b - a < 0.1 { continue }
        let kept = (g.lod == 0 && b - a > 2.3 * BRICK).then(|| { let c = snap(lerp(a + BRICK, b - BRICK, 0.25 + r01(i as i32, spans.len() as i32, 87) * 0.5)); (c - BRICK * 0.5, c + BRICK * 0.5) }).map(|(l, _)| { let l = snap(l + 0.01); (l, l + BRICK) }).filter(|k| r01(j, spans.len() as i32, 86) < 0.8 && k.0 > a + 0.1 && k.1 < b - 0.1);
        match kept { Some((l, r)) => { course(g, j, a, l, &at_open, q, rub); course(g, j, r, b, &at_open, q, rub) } None => course(g, j, a, b, &at_open, q, rub) }
    }
}
/// One run of bare bricks in course `j`, from `a` to `b`: the rubbed border first, the brick 2.5 mm in front of it.
fn course(g: &mut G, j: i32, a: f32, b: f32, at_open: &dyn Fn(f32) -> bool, q: Paint, rub: Paint) {
    let (y0, y1) = (j as f32 * 0.125, j as f32 * 0.125 + 0.125);
    for (e, d, c) in [(0.016, 0.0025, rub), (0.0, 0.005, q.k(0.95 + r01(j, 7, 88) * 0.1))] { if g.lod > 0 && e > 0.0 { continue }
        let (x0, x1, z) = (if at_open(a) { a } else { a - e }, if at_open(b) { b } else { b + e }, -T - d); let n = g.m.verts.len(); g.quad([vec3(x0, y0 - e, z), vec3(x1, y0 - e, z), vec3(x1, y1 + e, z), vec3(x0, y1 + e, z)], Vec3::NEG_Z, c); wall::on_grid(g, n, -2.5) }
}

fn shell(part: &str, lod: u8, look: u8) -> MeshData {
    let turned = look == TURNED; let f = look.min(1); let p = pal_finish(St::Brick, f); let ops = ops(part); let mut g = base(&p, lod, &ops, RAW.k(0.9), 0.06);
    for o in &ops { let r = o.r; let win = o.k == K::Win; let w = 0.115;
        // toothed jambs: the frame was built in and took the edge of the brickwork along
        if lod == 0 { let n = ((r.y1 - r.y0) / 0.125) as i32; for (s, x) in [(1.0f32, r.x0), (-1.0, r.x1)] { for i in 0..n { let k = r01(i, s as i32 + 4, 71); if k < 0.3 { continue } let y = r.y0 + i as f32 * 0.125; let d = if i % 2 == 0 { 0.03 } else { 0.012 } + k * 0.035; let (a, b) = if s > 0.0 { (x, x + d) } else { (x - d, x) };
            g.board(vec3(a, y + 0.006, -T + 0.012 + k * 0.03), vec3(b, y + 0.119, T - 0.1 + k * 0.08), 0.0, if s > 0.0 { NX } else { PX } | if y > 1.7 { PY } else { NY }, /* the side nobody can see from standing height */ 0, RAW.k(0.78 + k * 0.3)) } } }
        soldiers(&mut g, r, 0.12, 0.25, 0.022, if f == 1 { 0.2 } else if o.k == K::Wide { 0.1 } else { 0.06 }, RAW);
        // the sill broke when the frame came out: the right part hangs a little
        if win { let cut = if lod < 2 { r.x0 + 0.62 } else { r.x1 + 0.14 }; tb(&mut g, -1.0, rect(r.x0 - 0.14, cut, r.y0 - 0.12, r.y0), T, 0.1, 0.018, 0, p.trim); if lod < 2 { g.xf(Mat4::from_translation(vec3(0.0, -0.012, 0.0)) * Mat4::from_rotation_z(-0.012), |g| tb(g, -1.0, rect(cut + 0.02, r.x1 + 0.14, r.y0 - 0.12, r.y0), T, 0.092, 0.018, 0, p.trim.k(0.95))) } }
        if lod < 2 { let q = RAW.k(0.92); for a in [rect(r.x0 - w, r.x0, r.y0, r.y1 + w), rect(r.x1, r.x1 + w, r.y0, r.y1 + w), rect(r.x0, r.x1, r.y1, r.y1 + w)] { tb(&mut g, 1.0, a, T, 0.004, 0.0, 0, q) } if win { tb(&mut g, 1.0, rect(r.x0 - w, r.x1 + w, r.y0 - 0.05, r.y0), T, 0.004, 0.0, 0, q) } } // bare strip where the inner frame sat
    }
    if lod < 2 { let r = ops[0].r; let c = (r.x1 + 2.5) * 0.5; let w = (2.5 - r.x1) * 0.3; let k = part.len() as u32; let ri = rect(r.x0 - 0.115, r.x1 + 0.115, r.y0, r.y1 + 0.115); // plaster off inside, limewash off outside, starting at the corners of the opening
        bare(&mut g, 1.0, ri, vec2(r.x0 - 0.2, 2.1), vec2(w.min(0.3), 0.34), 81 + k, RAW.k(0.96), p.wall_in); bare(&mut g, 1.0, ri, vec2(c + 0.1, 1.5), vec2(w * 0.7, 0.2), 92 + k, RAW.k(0.9), p.wall_in);
        if f == 1 { // low down where rain splashes, under the sill, and beside the opening where the frame was torn out
            let mut rub = p.ext; rub.col = [(rub.col[0] as f32 * 0.93) as u8, (rub.col[1] as f32 * 0.80) as u8, (rub.col[2] as f32 * 0.73) as u8]; let (l, h) = (r.x0, r.x1); let top = (r.y1 / 0.125) as i32; let sill = ((r.y0 - 0.12) / 0.125) as i32;
            let marks: Vec<(i32, Vec<(f32, f32)>)> = match part {
                "shell_door" => vec![(2, vec![(h, h + 1.3), (h, h + 0.95), (h, h + 0.7), (h, h + 0.3), (h, h + 0.3)]), (2, vec![(l - 0.62, l), (l - 0.3, l)]), (top - 3, vec![(l - 0.3, l), (l - 0.5, l), (l - 0.3, l)])],
                "shell_wide" => vec![(2, vec![(l - 0.8, l), (l - 0.8, l), (l - 0.55, l), (l - 0.55, l), (l - 0.3, l), (l - 0.3, l), (l - 0.14, l)]), (2, vec![(h, h + 0.6), (h, h + 0.3)])],
                _ => vec![(sill - 4, vec![(h - 0.6, h - 0.05), (h - 0.75, h - 0.05), (h - 0.6, h + 0.2), (h - 0.9, h + 0.3), (h - 1.1, h + 0.3)]), (2, vec![(l - 1.3, l + 0.1), (l - 1.0, l - 0.3), (l - 0.7, l - 0.4)]), (top - 4, vec![(h, h + 0.3), (h, h + 0.3), (h, h + 0.55), (h, h + 0.3)])] };
            let turn = |(a, b): (f32, f32)| if turned { (l + h - b, l + h - a) } else { (a, b) }; for (j, s) in marks { let s: Vec<_> = s.into_iter().map(turn).collect(); worn(&mut g, j, &s, r, RAW, rub) }
            // single bricks that lost their lime out in the wall: course and place
            let lone: [(i32, f32); 2] = match (part, turned) { ("shell_door", false) => [(17, 1.95), (24, -1.45)], ("shell_door", true) => [(21, 1.2), (12, 2.1)], ("shell_wide", false) => [(27, -0.35), (13, -2.0)], ("shell_wide", true) => [(19, 2.05), (28, 1.3)], (_, false) => [(25, 1.75), (13, -1.9)], (_, true) => [(28, -0.9), (17, 1.6)] };
            for (j, x) in lone { worn(&mut g, j, &[(x - 0.13, x + 0.13)], r, RAW.k(1.03), rub) } } }
    finish(g, &ops)
}

fn door_glazed(lod: u8, f: u8) -> MeshData {
    let p = pal_finish(St::Brick, f); let ops = ops("door_glazed"); let r = ops[0].r; let c = GLAZE[f as usize % 2]; let q = fixed(Mat::Plastic, c[0], c[1], c[2]); let mut g = base(&p, lod, &ops, q.k(0.82), 0.3);
    // long and short glazed bricks up both sides, a flat arch, a stone cap that throws the rain off
    let n = 10; let h = r.y1 / n as f32;
    for (s, x) in [(-1.0f32, r.x0), (1.0, r.x1)] { let span = |w: f32| if s < 0.0 { (x - w, x) } else { (x, x + w) }; if lod == 2 { let (a, b) = span(0.3); tb(&mut g, -1.0, rect(a, b, 0.0, r.y1), T, 0.05, 0.0, NY, q); continue }
        for i in 0..n { let (a, b) = span(if i % 2 == 0 { 0.36 } else { 0.22 }); let k = r01(i, s as i32 + 9, 91); let y = i as f32 * h; tb(&mut g, -1.0, rect(a, b, y + if i == 0 { 0.0 } else { 0.005 }, y + h - 0.005), T, 0.05, 0.014, if i == 0 { NY } else { 0 }, q.k(0.88 + k * 0.24)) } }
    let (y0, y1) = (r.y1, r.y1 + 0.38); if lod == 2 { tb(&mut g, -1.0, rect(r.x0 - 0.3, r.x1 + 0.3, y0, y1), T, 0.05, 0.0, 0, q) } else { let m = 9; let t = |i: i32| { let f = i as f32 / m as f32; (lerp(r.x0 - 0.1, r.x1 + 0.1, f), lerp(r.x0 - 0.34, r.x1 + 0.34, f)) };
        for i in 0..m { let ((l0, l1), (r0, r1)) = (t(i), t(i + 1)); let key = i == m / 2; let top = y1 + if key { 0.05 } else { 0.0 }; let e = 0.005; g.plate(&[vec2(l0 + e, y0), vec2(r0 - e, y0), vec2(r1 - e, top), vec2(l1 + e, top)], -1.0, T, if key { 0.075 } else { 0.05 }, 0.012, if key { p.trim } else { q.k(0.88 + r01(i, 5, 93) * 0.24) }) } }
    tb(&mut g, -1.0, rect(r.x0 - 0.42, r.x1 + 0.42, y1 + 0.05, y1 + 0.14), T, 0.13, 0.02, 0, p.trim);
    wall::casing_int(&mut g, &ops[0], &p, 1.0, T); if lod < 2 { wall::lantern(&mut g, vec3(r.x1 + 0.62, 2.05, -T)) }
    finish(g, &ops)
}
pub fn mesh(part: &str, lod: u8, f: u8) -> Option<MeshData> { Some(match part { "shell_window" | "shell_door" | "shell_wide" => shell(part, lod, f), "door_glazed" => door_glazed(lod, f), _ => return None }) }
pub fn shapes(part: &str) -> Vec<Shape> { if PARTS.contains(&part) { wall::wall_shapes(-2.5, 2.5, H, T, &ops(part)) } else { vec![] } }
pub fn register(reg: &mut MeshRegistry) { for p in PARTS { for f in 0..FINISHES + p.starts_with("shell") as u8 { let l: Vec<(MeshData, f32)> = [(0u8, 32.0f32), (1, 95.0), (2, 1600.0)].into_iter().filter_map(|(k, d)| mesh(p, k, f).map(|mut m| { super::style::strip_roles(&mut m); (m, d) })).collect(); reg.add_lods(&format!("kit/kilnhouse/{p}{}", ["", ".b", ".c"][f as usize % 3]), l, shapes(p)); } } }
