//! Stairs, railings, porch, chimney, awning, door leaf and sign board.
use super::geo::*;
use super::style::*;
use super::wall::{tb, T};
use pal_core::*;

/// Board of the given section running from a to b (any slope), `up` = world up projected.
pub fn beam(g: &mut G, a: Vec3, b: Vec3, w: f32, h: f32, bev: f32, square: u8, p: Paint) {
    let d = b - a; let l = d.length(); if l < 1e-4 { return } let z = d / l; let x = Vec3::Y.cross(z).normalize_or(Vec3::X); let y = z.cross(x); let m = Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), a.extend(1.0));
    let butt = if g.lod > 0 { square & (NZ | PZ) } else { 0 }; // ends that meet a post are not built from 32 m on
    g.xf(m, |g| g.board(vec3(-w * 0.5, -h * 0.5, 0.0), vec3(w * 0.5, h * 0.5, l), bev, butt, square, p));
}
/// Post, hand rail and infill colours of a style's railing, and the width of its posts.
fn rail_paints(st: St) -> (Paint, Paint, Paint, f32) {
    let p = pal(st); let (post, rail, bal) = match st { St::Suburb => (CREAM, p.trim_in, CREAM), St::Brick => (p.trim_in, p.beam, p.trim_in), St::Barn => (p.trim_in, p.trim_in, p.trim_in), St::Modern => (DARK, p.accent, DARK), St::Industrial => (p.trim_in, p.trim_in, p.trim_in), St::Cabin => (p.trim, p.trim_in, p.trim) };
    (post, rail, bal, match st { St::Cabin => 0.13, St::Barn => 0.11, St::Modern | St::Industrial => 0.05, _ => 0.095 })
}
/// Level guard rail along a line of points as it reads from 32 m on: one post per point, the hand rail and one low rail, no balusters.
pub fn rail_plain(g: &mut G, st: St, pts: &[Vec3]) {
    let (post, rail, _, pw) = rail_paints(st); let h = 0.92;
    for q in pts { g.board(*q - vec3(pw * 0.5, 0.0, pw * 0.5), *q + vec3(pw * 0.5, h + 0.09, pw * 0.5), 0.0, NY, 0, post) }
    for w in pts.windows(2) { for (y, t) in [(h, 0.085), (0.4, 0.05)] { beam(g, w[0] + Vec3::Y * y, w[1] + Vec3::Y * y, t, 0.06, 0.0, NZ | PZ, rail) } }
}
/// 0.95 m guard rail from a to b following the slope. `fine`: use thin LOD-friendly balusters.
pub fn railing(g: &mut G, st: St, a: Vec3, b: Vec3, _fine: bool) {
    let p = pal(st); let l = vec2(b.x - a.x, b.z - a.z).length(); let up = Vec3::Y; let at = |f: f32, y: f32| a.lerp(b, f) + up * y; let lod = g.lod; let h = 0.92; let (post, rail, bal, pw) = rail_paints(st);
    for f in [0.0, 1.0] { let q = at(f, 0.0); g.board(q - vec3(pw * 0.5, 0.0, pw * 0.5), q + vec3(pw * 0.5, h + 0.09, pw * 0.5), if l > 4.0 { 0.012 } else { 0.0 }, NY, 0, post) } beam(g, at(0.0, h), at(1.0, h), if st == St::Modern { 0.07 } else { 0.085 }, 0.06, 0.016, NZ | PZ, rail); if lod > 1 { return }
    match st {
        St::Modern => { let m = 3; for i in 1..m { let q = at(i as f32 / m as f32, 0.0); g.board(q - vec3(0.02, 0.0, 0.02), q + vec3(0.02, h, 0.02), 0.0, NY | PY, 0, post) } let n = (b - a).cross(up).normalize_or(Vec3::X); for s in [-1.0f32, 1.0] { let o = n * s * 0.006; g.quad([at(0.02, 0.1) + o, at(0.98, 0.1) + o, at(0.98, h - 0.06) + o, at(0.02, h - 0.06) + o], n * s, p.glass) } }
        St::Industrial => { for y in [0.12, 0.5] { beam(g, at(0.0, y), at(1.0, y), 0.04, 0.04, 0.0, NZ | PZ, rail) } let m = (l / 1.3).ceil() as i32; for i in 1..m { let q = at(i as f32 / m as f32, 0.0); g.board(q - vec3(0.022, 0.0, 0.022), q + vec3(0.022, h, 0.022), 0.0, NY | PY, 0, post) } }
        St::Barn => { for y in [0.3, 0.6] { beam(g, at(0.0, y), at(1.0, y), 0.04, 0.13, 0.01, NZ | PZ, rail) } if l > 2.0 { let q = at(0.5, 0.0); g.board(q - vec3(0.045, 0.0, 0.045), q + vec3(0.045, h, 0.045), 0.0, NY | PY, 0, post) } }
        _ => { beam(g, at(0.0, 0.1), at(1.0, 0.1), 0.05, 0.05, 0.0, NZ | PZ, rail); let step = if st == St::Cabin { 0.32 } else { 0.28 } * if lod == 0 { 1.0 } else { 3.0 }; let n = (l / step).round() as i32; let w = if st == St::Cabin { 0.035 } else { 0.021 }; for i in 1..n { let q = at(i as f32 / n as f32, 0.0); g.board(q + vec3(-w, 0.1, -w), q + vec3(w, h - 0.02, w), 0.0, NY | PY, 0, bal) } }
    }
}

pub fn stairs(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let n = 20; let (rise, run) = (0.2, 0.25); let w = 0.94; let tread = match st { St::Modern => p.accent, St::Industrial => fixed(Mat::MetalPanel, 150, 162, 170), _ => p.floor }.horiz(); let riser = match st { St::Suburb => p.trim_in, St::Modern => DARK, St::Industrial => p.beam, _ => p.floor.k(0.82) }.horiz();
    if lod > 1 { let nn = vec3(0.0, 5.0, 4.0).normalize(); g.quad([vec3(-1.0, 0.1, 2.5), vec3(1.0, 0.1, 2.5), vec3(1.0, 3.98, -2.35), vec3(-1.0, 3.98, -2.35)], nn, tread) } else {
        for i in 0..n { let y = (i + 1) as f32 * rise - if i == n - 1 { 0.015 } else { 0.0 }; let z0 = 2.5 - i as f32 * run; let z1 = z0 - run; let x = [-w, w]; let mut q = |a: (f32, f32), b: (f32, f32), n: Vec3, c: Paint| g.quad([vec3(x[0], a.0, a.1), vec3(x[1], a.0, a.1), vec3(x[1], b.0, b.1), vec3(x[0], b.0, b.1)], n, c); let k = 1.0 + (math::hash2(i, 7, 2) - 0.5) * 0.1;
            if lod == 0 { let (o, t, c) = (0.03, 0.045, 0.012); q((y, z0 + o - c), (y, z1), Vec3::Y, tread.k(k)); q((y - c, z0 + o), (y, z0 + o - c), vec3(0.0, 1.0, 1.0).normalize(), tread.k(k * 1.08)); q((y - t, z0 + o), (y - c, z0 + o), Vec3::Z, tread.k(k)); q((y - t, z0), (y - t, z0 + o), -Vec3::Y, tread.k(k * 0.8)); q((y - rise, z0), (y - t, z0), Vec3::Z, riser) } else { q((y, z0), (y, z1), Vec3::Y, tread.k(k)); q((y - rise, z0), (y, z0), Vec3::Z, riser) } }
        let nn = -vec3(0.0, 5.0, 4.0).normalize(); let u = 0.16; g.quad([vec3(-w, -u, 2.42), vec3(w, -u, 2.42), vec3(w, 3.98 - u, -2.5), vec3(-w, 3.98 - u, -2.5)], nn, if st == St::Industrial { p.beam } else { p.ceil });
    }
    let (a, b) = (vec3(0.0, 0.03, 2.5), vec3(0.0, 3.84, -2.29)); for s in [-1.0f32, 1.0] { let x = Vec3::X * s * 0.97; beam(&mut g, a + x, b + x, 0.06, 0.36, 0.014, 0, if st == St::Suburb { p.trim_in } else if st == St::Industrial { p.beam } else if st == St::Modern { DARK } else { p.trim_in }) }
    if lod > 1 { return g.m }
    let mut r = G::new(lod); for s in [-1.0f32, 1.0] { let x = s * 0.95; railing(&mut r, st, vec3(x, 0.2, 2.4), vec3(x, 3.3, -1.475), true) } g.bake(0.5, &occluder(-3.0, 3.0, -2.5, 4.0, 0.0)).with(r.m)
}
/// Single ramp from the foot of the stairs to the edge of the stairwell landing, running through the mean tread height.
pub fn stairs_shapes() -> Vec<Shape> { let (p0, p1) = (vec3(0.0, 0.06, 2.55), vec3(0.0, 4.0, -2.3)); let d = p1 - p0; let a = d.y.atan2(-d.z); let n = vec3(0.0, a.cos(), a.sin()); vec![Shape::Box { c: (p0 + p1) * 0.5 - n * 0.125, h: vec3(1.0, 0.125, d.length() * 0.5), rot: Quat::from_rotation_x(a) }] }

/// Porch geometry limits shared by mesh and colliders.
const PZ0: f32 = -2.5;
pub fn porch(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let deck = match st { St::Modern | St::Industrial => p.floor, St::Suburb => fixed(Mat::WoodPlanks, 176, 186, 190), _ => p.floor }; let solid = matches!(st, St::Modern | St::Industrial | St::Brick);
    g.quad([vec3(-2.5, -0.003, -T), vec3(2.5, -0.003, -T), vec3(2.5, -0.003, PZ0), vec3(-2.5, -0.003, PZ0)], Vec3::Y, if st == St::Brick { p.stone } else { deck });
    let rim = if solid { p.found } else { p.trim }; g.board(vec3(-2.5, -0.2, PZ0), vec3(2.5, 0.0, PZ0 - 0.05), 0.014, PZ, NX | PX, rim); for s in [-1.0f32, 1.0] { g.board(vec3(s * 2.5, -0.2, -T), vec3(s * 2.54, 0.0, PZ0 - 0.045), 0.014, if s > 0.0 { NX } else { PX }, 0, rim) }
    let sk = if solid { p.found } else { p.found }; g.quad([vec3(-2.44, -1.3, PZ0 + 0.06), vec3(2.44, -1.3, PZ0 + 0.06), vec3(2.44, -0.2, PZ0 + 0.06), vec3(-2.44, -0.2, PZ0 + 0.06)], -Vec3::Z, sk.k(0.88)); for s in [-1.0f32, 1.0] { g.quad([vec3(s * 2.44, -1.3, -T), vec3(s * 2.44, -0.2, -T), vec3(s * 2.44, -0.2, PZ0 + 0.06), vec3(s * 2.44, -1.3, PZ0 + 0.06)], Vec3::X * s, sk.k(0.88)) }
    for i in 0..3 { let y = -0.2 * (i + 1) as f32; let z = PZ0 - 0.05 - i as f32 * 0.3; g.board(vec3(-0.95, y - if i == 2 { 0.7 } else { 0.2 }, PZ0), vec3(0.95, y, z - 0.3), 0.018, PZ | NY, 0, if solid { p.stone } else { deck.horiz() }) }
    // posts and beam
    let pw = match st { St::Cabin => 0.11, St::Modern | St::Industrial => 0.05, St::Brick => 0.12, _ => 0.085 }; let post = match st { St::Suburb | St::Barn => CREAM, St::Brick => p.accent, St::Cabin => p.ext, _ => DARK }; let top = 2.74;
    let mut late = G::new(lod); for s in [-1.0f32, 1.0] { let g = &mut late; let (x, z) = (s * 2.32, PZ0 + 0.18); g.board(vec3(x - pw, 0.0, z - pw), vec3(x + pw, top, z + pw), 0.018, NY | PY, 0, post); if lod == 0 && !matches!(st, St::Modern | St::Industrial) { for (y0, y1, k) in [(0.0, 0.2, 0.03), (top - 0.12, top, 0.03)] { g.board(vec3(x - pw - k, y0, z - pw - k), vec3(x + pw + k, y1, z + pw + k), 0.0, 0, 0, post) }
            if st == St::Cabin || st == St::Barn { beam(g, vec3(x, top - 0.6, z), vec3(x - s * 0.55, top + 0.03, z), 0.08, 0.1, 0.012, 0, post) } } }
    let bz = PZ0 + 0.18; g.board(vec3(-2.5, top, bz - 0.09), vec3(2.5, top + 0.2, bz + 0.09), 0.014, 0, NX | PX, if st == St::Cabin { p.trim } else if solid { DARK } else { p.trim });
    // roof
    let (y0, y1, z0, z1) = if solid { (2.98, 3.05, -2.72, -T) } else { (2.86, 3.5, -2.78, -T) }; let d = vec2(z1 - z0, y1 - y0); let a = d.y.atan2(d.x); let l = d.length(); let th = 0.13; let m = Mat4::from_translation(vec3(0.0, y0, z0)) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2 - a);
    g.xf(m, |g| { let r = p.roof; let (ay, segs) = match (st, lod) { (St::Suburb | St::Cabin, 0) => (true, laps(0.0, l, 4, 0.028, -0.003, r, 0.05, 31)), (St::Barn | St::Industrial, 0) => (false, ribs(-2.5, 2.5, 16, 0.1, 0.045, 0.03, r.mat(Mat::MetalPainted), r.mat(Mat::MetalPainted), 0.0, 32)), _ => (true, flat(0.0, l, if solid { DARK.k(1.15) } else { p.roof_far })) }; let (c0, c1) = if ay { (-2.5, 2.5) } else { (0.0, l) };
        g.sheet(&Sheet { side: -1.0, off: th, along_y: ay, segs: &segs, c0, c1, holes: &[], cw: 0.0, clip: None, fit: vec2(5.0, l) }); g.sheet(&Sheet { side: 1.0, off: 0.0, along_y: true, segs: &flat(0.0, l, if st == St::Modern { p.accent } else { p.ceil }), c0: -2.5, c1: 2.5, holes: &[], cw: 0.0, clip: None, fit: vec2(5.0, l) });
        for s in [-1.0f32, 1.0] { g.board(vec3(s * 2.5, -0.01, -th - 0.02), vec3(s * 2.54, l - 0.02, 0.015), 0.01, if s > 0.0 { NX } else { PX }, 0, if solid { DARK } else { p.trim }) } g.board(vec3(-2.5, 0.0, -th - 0.0), vec3(2.5, -0.035, 0.02), 0.01, PY, NX | PX, if solid { DARK } else { p.trim }) });
    if !solid { g.board(vec3(-2.5, y1 + th - 0.02, -T), vec3(2.5, y1 + th + 0.05, -T - 0.09), 0.012, PZ, NX | PX, p.trim) }
    if lod < 2 && st != St::Brick { let z = PZ0 + 0.18; for s in [-1.0f32, 1.0] { railing(&mut late, st, vec3(s * 1.05, 0.0, z), vec3(s * 2.24, 0.0, z), false); railing(&mut late, st, vec3(s * 2.32, 0.0, z + 0.09), vec3(s * 2.32, 0.0, -T - 0.06), false) } }
    if lod < 2 { g.bake(0.5, &MeshData::new()).with(late.m) } else { g.m.with(late.m) }
}
pub fn porch_shapes(st: St) -> Vec<Shape> {
    let b = |a: Vec3, c: Vec3| Shape::boxy((a + c) * 0.5, (c - a).abs()); let solid = matches!(st, St::Modern | St::Industrial | St::Brick); let mut o = vec![b(vec3(-2.5, -1.3, PZ0), vec3(2.5, 0.0, 0.0))]; for i in 0..3 { let y = -0.2 * (i + 1) as f32; let z = PZ0 - i as f32 * 0.3; o.push(b(vec3(-0.95, -1.3, z - 0.35), vec3(0.95, y, z))) }
    let z = PZ0 + 0.18; for s in [-1.0f32, 1.0] { o.push(b(vec3(s * 2.32 - 0.09, 0.0, z - 0.09), vec3(s * 2.32 + 0.09, 2.9, z + 0.09))); if st != St::Brick { for (y0, y1) in [(0.04, 0.14), (0.84, 0.96)] { o.push(b(vec3(s * 1.0, y0, z - 0.04), vec3(s * 2.24, y1, z + 0.04))); o.push(b(vec3(s * 2.28, y0, z), vec3(s * 2.36, y1, -T))) } } }
    let (y0, y1, z0, z1) = if solid { (2.98f32, 3.05f32, -2.72f32, -T) } else { (2.86, 3.5, -2.78, -T) }; let d = vec2(z1 - z0, y1 - y0); let a = d.y.atan2(d.x); let n = vec3(0.0, a.cos(), -a.sin()); o.push(Shape::Box { c: vec3(0.0, (y0 + y1) * 0.5, (z0 + z1) * 0.5) + n * 0.065, h: vec3(2.5, 0.065, d.length() * 0.5), rot: Quat::from_rotation_x(-a) }); o
}
pub fn chimney(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod);
    match st {
        St::Industrial | St::Modern | St::Barn => { let segs = if lod == 0 { 14 } else { 8 }; let r = if st == St::Industrial { 0.3 } else { 0.2 }; let h = if st == St::Industrial { 3.0 } else { 1.5 }; let base = if st == St::Industrial { DARK } else { p.ridge }; let cyl = |g: &mut G, y0: f32, y1: f32, r: f32, q: Paint| { g.m.append(&mesh::cylinder(r, r, y1 - y0, segs, if g.lod == 0 { 0.015 } else { 0.0 }).paint(q.mat, q.col).flag(q.flag).at(Vec3::Y * y0)); };
            g.board(vec3(-r - 0.12, if st == St::Industrial { -0.2 } else { -0.16 }, -r - 0.12), vec3(r + 0.12, 0.22, r + 0.12), 0.02, NY, 0, base); if st == St::Industrial { let u = (h - 0.2) / 5.0; cyl(&mut g, 0.2, 0.2 + u * 3.0, r, CORAL); cyl(&mut g, 0.2 + u * 3.0, 0.2 + u * 4.0, r, CREAM.mat(Mat::MetalPainted)); cyl(&mut g, 0.2 + u * 4.0, h, r, INK) } else { cyl(&mut g, 0.2, h, r, fixed(Mat::MetalPainted, 176, 186, 190)) }
            if lod < 2 { cyl(&mut g, h - 0.1, h - 0.03, r + 0.035, DARK); for i in 0..3 { let a = i as f32 * 2.094; let q = vec3(a.cos() * r * 0.8, h, a.sin() * r * 0.8); g.board(q - vec3(0.02, 0.05, 0.02), q + vec3(0.02, 0.16, 0.02), 0.0, NY | PY, 0, DARK) } g.m.append(&mesh::cylinder(r + 0.12, 0.05, 0.14, segs, 0.0).paint(DARK.mat, DARK.col).flag(2).at(Vec3::Y * (h + 0.14))); } }
        _ => { let body = match st { St::Cabin => p.found, _ => fixed(Mat::Brick, 255, 246, 238) }; let (w, d) = (0.45, 0.35); g.board(vec3(-w, -0.24, -d), vec3(w, 1.5, d), 0.025, 0, PY | NY, body); if lod < 2 { g.board(vec3(-w - 0.05, 0.95, -d - 0.05), vec3(w + 0.05, 1.07, d + 0.05), 0.016, 0, 0, body.k(0.92)); g.board(vec3(-w - 0.06, 1.36, -d - 0.06), vec3(w + 0.06, 1.47, d + 0.06), 0.016, 0, 0, body.k(0.92)) } g.board(vec3(-w - 0.11, 1.47, -d - 0.11), vec3(w + 0.11, 1.6, d + 0.11), 0.025, 0, 0, p.stone);
            if lod < 2 { let hs = if st == St::Brick { [0.55f32, 0.75] } else { [0.38, 0.38] }; for (x, h) in [(-0.2, hs[0]), (0.2, hs[1])] { if h > 0.5 && lod == 0 { for (y, r) in [(1.58 + h - 0.07, 0.118), (1.6, 0.135)] { g.m.append(&mesh::cylinder(r, r, 0.05, 12, 0.01).paint(Mat::RoofTile, [190, 98, 68]).flag(2).at(vec3(x, y, 0.0))); } } g.m.append(&mesh::cylinder(0.12, 0.095, h, if lod == 0 { 12 } else { 7 }, if lod == 0 { 0.015 } else { 0.0 }).paint(Mat::RoofTile, [206, 112, 78]).flag(2).at(vec3(x, 1.58, 0.0))); } g.board(vec3(-w - 0.06, -0.1, -d - 0.06), vec3(w + 0.06, 0.05, d + 0.06), 0.012, NY, 0, DARK) } }
    }
    if lod < 2 { g.bake(0.5, &MeshData::new()) } else { g.m }
}
pub fn chimney_shapes(st: St) -> Vec<Shape> { match st { St::Industrial => vec![Shape::Cyl { c: vec3(0.0, -0.2, 0.0), r: 0.32, h: 3.3 }], St::Modern | St::Barn => vec![Shape::Cyl { c: vec3(0.0, -0.2, 0.0), r: 0.24, h: 1.8 }], _ => vec![Shape::boxy(vec3(0.0, 0.73, 0.0), vec3(1.0, 1.9, 0.8))] } }

/// Awning cloth before tinting. A colour here would be multiplied with the accent and go black.
pub const CLOTH: Paint = prim(Mat::Fabric, 250, 247, 240);
const AW: (f32, f32, f32, f32) = (3.5, 2.78, -0.14, -1.5);
pub fn awning(st: St, lod: u8) -> MeshData {
    let mut g = G::new(lod); let _ = st; let q = CLOTH; /* near white: World tints it with the accent of the house */ let cr = CREAM.mat(Mat::Fabric); let (y0, y1, z0, z1) = AW; let (n0, n1) = (vec3(0.0, z0 - z1, y1 - y0).normalize(), 0.018);
    let u = 4.6 / 15.0; let mut x = -2.3; let sag = |f: f32| -0.05 * (f * std::f32::consts::PI).sin(); let steps = match lod { 0 => 4, 1 => 2, _ => 1 }; // unequal 3:1:1 stripes
    for i in 0..9 { let (w, pt) = match i % 3 { 0 => (3.0, q), 1 => (1.0, cr), _ => (1.0, q.k(0.72)) }; let xe = x + w * u; let pos = |f: f32, x: f32, o: f32| vec3(x, y0 + (y1 - y0) * f + sag(f), z0 + (z1 - z0) * f) + n0 * o;
        for k in 0..steps { let (a, b) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32); let nn = (pos(b, 0.0, 0.0) - pos(a, 0.0, 0.0)).cross(Vec3::X).normalize(); let nn = if nn.y < 0.0 { -nn } else { nn }; g.quad([pos(a, x, n1), pos(a, xe, n1), pos(b, xe, n1), pos(b, x, n1)], nn, pt); g.quad([pos(a, x, 0.0), pos(a, xe, 0.0), pos(b, xe, 0.0), pos(b, x, 0.0)], -nn, pt.k(0.8)) }
        let z = z1; let (t, d) = (y1 + n1 * 0.8, 0.24); let cx = 0.08; for s in [-1.0f32, 1.0] { let z = z + s * 0.006 - 0.006; let v = [vec3(x, t, z), vec3(xe, t, z), vec3(xe, t - d + cx, z), vec3(xe - cx, t - d, z), vec3(x, t - d, z)]; g.poly(&v, Vec3::Z * s, if s < 0.0 { pt } else { pt.k(0.8) }) } x = xe }
    for s in [-1.0f32, 1.0] { let x = s * 2.3; for (sd, o) in [(s, 0.0), (-s, -0.01)] { let x = x + s * o; g.poly(&[vec3(x, y0, z0), vec3(x, y1, z1), vec3(x, y1 - 0.16, z1), vec3(x, y1 - 0.16, z0)], Vec3::X * sd, if sd == s { q.k(0.9) } else { q.k(0.72) }) } }
    g.board(vec3(-2.36, y0 - 0.02, -T), vec3(2.36, y0 + 0.09, -T - 0.12), 0.016, PZ, 0, DARK); if lod < 2 { g.board(vec3(-2.28, y1 - 0.03, z1 + 0.05), vec3(2.28, y1 + 0.005, z1 + 0.015), 0.0, 0, 0, DARK); for x in [-2.27, 2.27] { beam(&mut g, vec3(x, y1 - 0.012, -T), vec3(x, y1 - 0.012, z1 + 0.04), 0.016, 0.016, 0.0, 0, DARK) } /* slim arms along the cheeks only: a strut in the middle fills the view of anyone standing below */ }
    if lod < 2 { g.bake(0.5, &MeshData::new()) } else { g.m }
}
pub fn awning_shapes() -> Vec<Shape> { let (y0, y1, z0, z1) = AW; let a = (y0 - y1).atan2(z0 - z1); vec![Shape::Box { c: vec3(0.0, (y0 + y1) * 0.5 - 0.02, (z0 + z1) * 0.5), h: vec3(2.3, 0.03, vec2(y0 - y1, z0 - z1).length() * 0.5), rot: Quat::from_rotation_x(-a) }] }

pub const DW: f32 = 1.26;
pub const DH: f32 = 2.46;
pub fn door_panel(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (w, h, t) = (DW, DH, 0.026); let (y0, c) = (0.025, p.door);
    let glazed = matches!(st, St::Brick | St::Suburb); let gy = if st == St::Brick { 0.95 } else { 1.75 };
    if glazed { for (a, b) in [(vec2(0.0, y0), vec2(w, gy)), (vec2(0.0, gy), vec2(0.17, h)), (vec2(w - 0.17, gy), vec2(w, h)), (vec2(0.17, h - 0.17), vec2(w - 0.17, h))] { g.board(a.extend(-t), b.extend(t), if a.x == 0.0 && b.x == w { 0.008 } else { 0.0 }, 0, 0, c) } let r = rect(0.17, w - 0.17, gy, h - 0.17); g.glass(r, 0.0, p.glass); if lod < 2 { let m = r.cx(); g.board(vec3(m - 0.02, gy, -0.018), vec3(m + 0.02, h - 0.17, 0.018), 0.0, NY | PY, 0, c); if st == St::Brick { g.board(vec3(0.17, 1.6, -0.018), vec3(w - 0.17, 1.64, 0.018), 0.0, NX | PX, 0, c) } } } else { g.board(vec3(0.0, y0, -t), vec3(w, h, t), 0.01, 0, 0, c) }
    if lod < 2 { for s in [-1.0f32, 1.0] { let d = 0.016; match st {
        St::Suburb => for (a, b) in [(0.2, 0.86), (0.98, 1.62)] { for x in [0.15, w * 0.5 + 0.045] { tb(&mut g, s, rect(x, x + w * 0.5 - 0.195, a, b), t, d, 0.012, 0, c.k(1.04)) } }, St::Brick => tb(&mut g, s, rect(0.17, w - 0.17, 0.2, 0.8), t, d, 0.012, 0, c.k(1.04)),
        St::Barn => { for r in [rect(0.0, 0.12, y0, h), rect(w - 0.12, w, y0, h), rect(0.12, w - 0.12, y0, y0 + 0.14), rect(0.12, w - 0.12, h - 0.14, h), rect(0.12, w - 0.12, 1.17, 1.3)] { tb(&mut g, s, r, t, 0.022, 0.008, 0, CREAM) } for (a, b) in [(0.16, 1.18), (1.29, h - 0.13)] { let (l, r) = (0.1, w - 0.1); let q = (vec2(r, b) - vec2(l, a)).normalize().perp() * 0.05; g.plate(&[vec2(l, a) - q, vec2(r, b) - q, vec2(r, b) + q, vec2(l, a) + q], s, t, 0.016, 0.006, CREAM) } }
        St::Modern => { tb(&mut g, s, rect(0.0, 0.05, y0, h), t, 0.01, 0.004, 0, DARK); tb(&mut g, s, rect(w - 0.05, w, y0, h), t, 0.01, 0.004, 0, DARK) }
        St::Industrial => { tb(&mut g, s, rect(0.1, w - 0.1, 0.15, 0.4), t, 0.01, 0.004, 0, fixed(Mat::MetalBare, 170, 180, 186)); for (a, b, q) in [(1.35, 1.59, CORAL), (1.59, 1.67, CREAM), (1.67, 1.75, INK)] { tb(&mut g, s, rect(0.0, w, a, b), t, 0.004, 0.0, 0, q) } }
        St::Cabin => for y in [0.35, 1.9] { tb(&mut g, s, rect(0.0, w - 0.18, y, y + 0.1), t, 0.012, 0.005, 0, DARK) } }
        if s > 0.0 { hinges(&mut g, st, t) }
        let k = if st == St::Modern { fixed(Mat::MetalBare, 214, 170, 92) } else { fixed(Mat::MetalBare, 217, 168, 80) }; tb(&mut g, s, rect(w - 0.12, w - 0.05, 0.98, 1.2), t + 0.016, 0.01, 0.004, 0, k); g.board(vec3(w - 0.105, 1.06, s * (t + 0.02)), vec3(w - 0.065, 1.1, s * (t + 0.075)), 0.0, 0, 0, k); if st == St::Modern { g.board(vec3(w - 0.105, 0.7, s * (t + 0.055)), vec3(w - 0.065, 1.7, s * (t + 0.085)), 0.01, 0, 0, k) } else { g.board(vec3(w - 0.21, 1.06, s * (t + 0.055)), vec3(w - 0.065, 1.1, s * (t + 0.08)), 0.008, 0, 0, k) } } }
    if lod < 2 { g.bake(0.2, &MeshData::new()) } else { g.m }
}
/// Off = rooms get the front door's leaf again.
pub const INNER_DOORS: bool = true;
/// Leaves for the doors inside a house: `door_inner` and `door_inner_b` of every style, same size, hinge edge (x = 0) and collider as [`door_panel`].
pub fn register_inner_doors(reg: &mut MeshRegistry) { if !INNER_DOORS { return } for (st, s) in STYLES { for (n, second) in [("door_inner", false), ("door_inner_b", true)] { let l = [(0u8, 14.0f32), (1, 32.0), (2, 60.0)].map(|(l, d)| { let mut m = door_inner(st, second, l); strip_roles(&mut m); (m, d) }).to_vec(); reg.add_lods(&format!("kit/{s}/{n}"), l, door_shapes()); } } }
pub fn door_inner(st: St, second: bool, lod: u8) -> MeshData {
    let mut g = G::new(lod); let (w, h, t) = (DW, DH, 0.022); let y0 = 0.025; let wood = |r: u8, gr: u8, b: u8| fixed(Mat::WoodPainted, r, gr, b); let raw = |r: u8, gr: u8, b: u8| fixed(Mat::WoodRough, r, gr, b);
    let c = match (st, second) { (St::Suburb, false) => wood(240, 230, 208), (St::Suburb, true) => wood(150, 178, 160), (St::Brick, false) => raw(136, 90, 60), (St::Brick, true) => wood(92, 122, 128), (St::Barn, false) => raw(186, 142, 92), (St::Barn, true) => wood(168, 74, 58), (St::Modern, false) => raw(206, 168, 116), (St::Modern, true) => wood(232, 228, 216), (St::Industrial, false) => fixed(Mat::MetalPainted, 116, 138, 142), (St::Industrial, true) => fixed(Mat::MetalPainted, 212, 164, 76), (St::Cabin, false) => raw(170, 122, 78), (St::Cabin, true) => wood(112, 132, 104) };
    // glazed leaves: frame, bars and a pane; the rest is one slab with what is fixed on it
    let pane: Option<Rect> = match (st, second) { (St::Brick, true) => Some(rect(0.16, w - 0.16, 1.0, h - 0.16)), (St::Suburb, true) => Some(rect(0.2, w - 0.2, 1.72, h - 0.16)), (St::Industrial, _) => Some(rect(0.42, w - 0.2, 1.4, 2.0)), (St::Modern, true) => Some(rect(w - 0.42, w - 0.24, 0.5, 2.1)), _ => None };
    if let Some(r) = pane { for (a, b) in [(vec2(0.0, y0), vec2(w, r.y0)), (vec2(0.0, r.y0), vec2(r.x0, h)), (vec2(r.x1, r.y0), vec2(w, h)), (vec2(r.x0, r.y1), vec2(r.x1, h))] { g.board(a.extend(-t), b.extend(t), 0.0, 0, 0, c) } g.glass(r, 0.0, pal(st).glass); if lod < 2 && matches!(st, St::Brick | St::Suburb) { let n = if st == St::Brick { 3 } else { 4 }; for i in 1..n { let x = math::lerp(r.x0, r.x1, i as f32 / n as f32); g.board(vec3(x - 0.013, r.y0, -0.015), vec3(x + 0.013, r.y1, 0.015), 0.0, NY | PY, 0, c) } } } else { g.board(vec3(0.0, y0, -t), vec3(w, h, t), 0.006, 0, 0, c) }
    if lod < 2 { let hi = c.k(1.08); let lo = c.k(0.8); for s in [-1.0f32, 1.0] { let mut on = |a: f32, b: f32, y: f32, z: f32, d: f32, p: Paint| tb(&mut g, s, rect(a, b, y, z), t, d, d * 0.5, 0, p); let m = w * 0.5; match (st, second) {
            (St::Suburb, false) => for (a, b) in [(0.2, 0.92), (1.06, 1.72), (1.86, h - 0.16)] { on(0.16, m - 0.05, a, b, 0.012, hi); on(m + 0.05, w - 0.16, a, b, 0.012, hi) }, (St::Suburb, true) => { on(0.2, m - 0.05, 0.24, 1.56, 0.012, hi); on(m + 0.05, w - 0.2, 0.24, 1.56, 0.012, hi) }
            (St::Brick, false) => for (a, b) in [(0.22, 1.02), (1.2, h - 0.2)] { on(0.18, w - 0.18, a, b, 0.014, hi); on(0.27, w - 0.27, a + 0.09, b - 0.09, 0.024, hi) }, (St::Brick, true) => on(0.18, w - 0.18, 0.2, 0.86, 0.012, hi),
            (St::Barn | St::Cabin, _) => { for i in 1..6 { let x = i as f32 * w / 6.0; on(x - 0.006, x + 0.006, y0, h, 0.002, lo) } for y in [0.32f32, 1.24, 2.1] { on(0.04, w - 0.04, y, y + 0.13, 0.02, hi) } if second { on(0.0, 0.09, y0, h, 0.016, hi); on(w - 0.09, w, y0, h, 0.016, hi) } }
            (St::Modern, false) => for i in 1..5 { let y = i as f32 * h / 5.0; on(0.0, w, y - 0.004, y + 0.004, 0.002, lo) }, (St::Modern, true) => on(0.06, 0.1, 0.1, h - 0.08, 0.008, lo),
            (St::Industrial, _) => { on(0.06, w - 0.06, 0.08, 0.36, 0.006, fixed(Mat::MetalBare, 170, 180, 186)); on(0.0, 0.06, y0, h, 0.006, hi); on(w - 0.06, w, y0, h, 0.006, hi) } }
        let k = match (st, second) { (St::Modern | St::Industrial, _) => fixed(Mat::MetalBare, 196, 200, 204), (St::Barn | St::Cabin, _) => fixed(Mat::MetalBare, 78, 82, 88), _ => fixed(Mat::MetalBare, 210, 166, 88) }; on(w - 0.115, w - 0.055, 0.96, 1.2, 0.008, k);
        g.board(vec3(w - 0.1, 1.07, s * (t + 0.006)), vec3(w - 0.068, 1.1, s * (t + 0.066)), 0.0, 0, 0, k); if second { g.board(vec3(w - 0.118, 1.05, s * (t + 0.05)), vec3(w - 0.05, 1.12, s * (t + 0.09)), 0.014, 0, 0, k) } else { g.board(vec3(w - 0.21, 1.07, s * (t + 0.046)), vec3(w - 0.068, 1.1, s * (t + 0.068)), 0.007, 0, 0, k) } }
        hinges(&mut g, st, t) }
    if lod < 2 { g.bake(0.2, &MeshData::new()) } else { g.m }
}
/// Three knuckles on the hinge edge with their leaves; long straps on barn and cabin doors.
fn hinges(g: &mut G, st: St, t: f32) { let k = if matches!(st, St::Barn | St::Cabin | St::Suburb) { fixed(Mat::MetalBare, 78, 82, 88) } else { fixed(Mat::MetalBare, 190, 172, 130) }; let long = matches!(st, St::Barn | St::Cabin); for y in [0.3f32, 1.25, 2.12] { for s in [-1.0f32, 1.0] { g.board(vec3(-0.012, y - 0.055, s * t), vec3(0.018, y + 0.055, s * (t + 0.024)), 0.005, 0, 0, k); g.board(vec3(0.012, y - if long { 0.02 } else { 0.045 }, s * t), vec3(if long { 0.62 } else { 0.07 }, y + if long { 0.02 } else { 0.045 }, s * (t + if long { 0.026 } else { 0.01 })), 0.0, 0, 0, k) } } }
pub fn door_shapes() -> Vec<Shape> { vec![Shape::boxy(vec3(DW * 0.5, DH * 0.5 + 0.0125, 0.0), vec3(DW, DH - 0.025, 0.06))] }
/// Raised pictogram of a sign: key (suburb), tied parcel (brick), cart wheel (barn), flask (modern), cog (industrial), sailing boat (cabin), between two pairs of stripes.
fn emblem(g: &mut G, st: St) {
    let ink = CREAM; let on = 0.097; let mut p = |v: &[Vec2]| g.plate(v, -1.0, on, 0.016, 0.004, ink); let bx = |x0: f32, y0: f32, x1: f32, y1: f32| [vec2(x0, y0), vec2(x1, y0), vec2(x1, y1), vec2(x0, y1)];
    let ring = |p: &mut dyn FnMut(&[Vec2]), c: Vec2, r0: f32, r1: f32, n: i32| for i in 0..n { let a = |i: i32| Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU); let (u, v) = (a(i), a(i + 1)); p(&[c + u * r0, c + u * r1, c + v * r1, c + v * r0]) };
    let spoke = |p: &mut dyn FnMut(&[Vec2]), a: f32, r0: f32, r1: f32, w: f32| { let d = Vec2::from_angle(a); let s = d.perp() * w * 0.5; p(&[d * r0 - s, d * r1 - s, d * r1 + s, d * r0 + s]) }; let tau = std::f32::consts::TAU;
    match st {
        St::Suburb => { ring(&mut p, vec2(-0.22, 0.0), 0.075, 0.16, 10); p(&bx(-0.07, -0.035, 0.38, 0.035)); p(&bx(0.18, -0.15, 0.24, -0.035)); p(&bx(0.3, -0.18, 0.36, -0.035)) }
        St::Brick => { for (x, y) in [(-0.27, -0.23), (0.03, -0.23), (-0.27, 0.0), (0.03, 0.0)] { p(&bx(x, y, x + 0.24, y + 0.17)) } p(&[vec2(-0.015, 0.19), vec2(-0.16, 0.29), vec2(-0.17, 0.19)]); p(&[vec2(0.015, 0.19), vec2(0.17, 0.19), vec2(0.16, 0.29)]) }
        St::Barn => { ring(&mut p, Vec2::ZERO, 0.215, 0.285, 14); ring(&mut p, Vec2::ZERO, 0.02, 0.075, 8); for i in 0..6 { spoke(&mut p, i as f32 / 6.0 * tau + 0.26, 0.08, 0.21, 0.042) } }
        St::Modern => { p(&bx(-0.1, 0.23, 0.1, 0.28)); p(&bx(-0.055, 0.07, 0.055, 0.215)); p(&[vec2(-0.055, 0.055), vec2(-0.13, -0.06), vec2(0.13, -0.06), vec2(0.055, 0.055)]); p(&[vec2(-0.145, -0.085), vec2(-0.245, -0.25), vec2(0.245, -0.25), vec2(0.145, -0.085)]) }
        St::Industrial => { ring(&mut p, Vec2::ZERO, 0.09, 0.2, 12); for i in 0..8 { spoke(&mut p, i as f32 / 8.0 * tau, 0.195, 0.285, 0.085) } }
        St::Cabin => { p(&[vec2(-0.33, -0.12), vec2(-0.22, -0.26), vec2(0.22, -0.26), vec2(0.33, -0.12)]); p(&[vec2(0.02, -0.08), vec2(0.27, -0.08), vec2(0.02, 0.29)]); p(&[vec2(-0.02, -0.08), vec2(-0.02, 0.2), vec2(-0.2, -0.08)]) }
    }
    for s in [-1.0f32, 1.0] { let c = s * 0.86; p(&[vec2(c - 0.36, 0.0), vec2(c, -0.035), vec2(c + 0.36, 0.0), vec2(c, 0.035)]); for d in [-0.16f32, 0.16] { let q = vec2(c, d); p(&[q - Vec2::X * 0.045, q - Vec2::Y * 0.045, q + Vec2::X * 0.045, q + Vec2::Y * 0.045]) } } // ornament, nothing that looks like a missing word
   
}
/// 3 x 0.8 m sign board, back at z = 0, facing -Z, centred on the origin, one clipped corner (viewer's top right).
pub fn sign(st: St, lod: u8) -> MeshData {
    let mut g = G::new(lod); let shape = |i: f32| { let (w, h, c) = (1.5 - i, 0.4 - i, 0.17 - i * 0.4); [vec2(w, -h), vec2(w, h), vec2(-w + c, h), vec2(-w, h - c), vec2(-w, -h)] };
    g.plate(&shape(0.0), -1.0, 0.0, 0.085, 0.016, CREAM); g.plate(&shape(0.065), -1.0, 0.085, 0.012, 0.005, prim(Mat::WoodPainted, 250, 247, 240)); g.poly(&shape(0.0).map(|v| v.extend(0.0)), Vec3::Z, DARK); if lod < 2 { emblem(&mut g, st) } if lod == 0 { for x in [-1.1f32, 1.1] { g.board(vec3(x - 0.04, 0.36, 0.0), vec3(x + 0.04, 0.5, -0.05), 0.008, 0, 0, DARK) } } if lod < 2 { g.bake(0.2, &MeshData::new()) } else { g.m }
}
