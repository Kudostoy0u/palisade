//! Add-ons that break up the box: bays, dormers, lean-tos, balconies, exterior stairs, downpipes, hoods, vents, aerials and ceiling lights.
//! All of them use the frame of the panel they belong to (see `assembly_notes`), so placing one never needs measuring.
use super::geo::*;
use super::misc::{beam, railing};
use super::style::*;
use super::wall::{self, tb, H, T};
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI};

const SIDES: u8 = NX | PX;
fn soft(st: St) -> bool { matches!(st, St::Suburb | St::Cabin | St::Barn) }
fn tube(g: &mut G, y0: f32, y1: f32, r: f32, at: Vec3, q: Paint) { let n = match g.lod { 0 => 8, 1 => 6, _ => 4 }; g.m.append(&mesh::cylinder(r, r, y1 - y0, n, 0.0).paint(q.mat, q.col).flag(q.flag).at(at + Vec3::Y * y0)); }
/// Frame of a vertical facet running between two plan points; its local -Z looks along the outward normal.
fn facet(a: Vec2, b: Vec2) -> (Mat4, f32, Quat) { let d = b - a; let l = d.length(); let c = (a + b) * 0.5; let mut n = vec2(d.y, -d.x) / l.max(1e-4); if n.y > 1e-3 || (n.y.abs() <= 1e-3 && n.x * c.x < 0.0) { n = -n } let q = Quat::from_rotation_y((-n.x).atan2(-n.y)); (Mat4::from_rotation_translation(q, vec3(c.x, 0.0, c.y)), l * 0.5, q) }
/// Pitched covering: `e0`, `e1` = eave ends, `r0`, `r1` = ridge or wall ends (same order). Courses run level, +V downslope.
fn cover(g: &mut G, st: St, p: &Pal, e0: Vec3, e1: Vec3, r0: Vec3, r1: Vec3, th: f32) {
    let ex = (e1 - e0).normalize_or(Vec3::X); let up0 = r0 - e0; let y = (up0 - ex * up0.dot(ex)).normalize_or(Vec3::Y); let mut x = ex; let mut n = x.cross(y); if n.y < 0.0 { n = -n; x = -x } // n = outward (up); frame wants X x Y = -outward
    let x = -x; let m = Mat4::from_cols(x.extend(0.0), y.extend(0.0), (-n).extend(0.0), e0.extend(1.0)); let loc = |p: Vec3| { let d = p - e0; vec2(d.dot(x), d.dot(y)) }; let q = [loc(e0), loc(e1), loc(r1), loc(r0)]; let l = q[2].y.max(q[3].y); let metal = matches!(st, St::Barn | St::Industrial | St::Modern);
    let r = if metal { p.roof.mat(Mat::MetalPainted) } else { p.roof }; let segs = if g.lod == 0 && !metal { laps(0.0, l, ((l / 0.42).round() as usize).max(2), 0.024, -0.003, r, 0.05, 51) } else { flat(0.0, l, if g.lod > 1 { p.roof_far } else { r }) };
    let (x0, x1) = q.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v.x), a.1.max(v.x))); let c = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    g.xf(m, |g| {
        // clip the courses against the two raking sides
        let side = |a: Vec2, b: Vec2| { let d = (b - a).normalize_or(Vec2::Y); let mut n = d.perp(); if n.dot(c - a) > 0.0 { n = -n } (n, n.dot(a)) }; let (s0, s1) = (side(q[0], q[3]), side(q[1], q[2]));
        let mut top = G::new(g.lod); top.sheet(&Sheet { side: -1.0, off: th, along_y: true, segs: &segs, c0: x0, c1: x1, holes: &[], cw: 0.0, clip: Some(s0), fit: vec2((x1 - x0).max(0.5), l.max(0.5)) }); if (s1.0 - s0.0).length() > 1e-3 { top.m = clip_mesh(&top.m, s1.0, s1.1) } g.m.append(&top.m);
        g.poly(&q.map(|v| v.extend(0.0)), Vec3::Z, p.trim); let edge = |g: &mut G, a: Vec2, b: Vec2, out: Vec2| g.quad([a.extend(0.0), b.extend(0.0), b.extend(-th), a.extend(-th)], out.extend(0.0), p.trim); edge(g, q[0], q[1], -Vec2::Y); edge(g, q[0], q[3], s0.0); edge(g, q[1], q[2], s1.0); });
}
/// Keep the part of a mesh with n.dot(p.xy) <= c.
fn clip_mesh(m: &MeshData, n: Vec2, c: f32) -> MeshData {
    let mut o = MeshData::new(); for t in m.idx.chunks(3) { let v = [0, 1, 2].map(|k| m.verts[t[k] as usize]); let d = v.map(|v| n.dot(vec2(v.pos[0], v.pos[1])) - c); let mut poly: Vec<Vertex> = vec![];
        for i in 0..3 { let j = (i + 1) % 3; if d[i] <= 1e-5 { poly.push(v[i]) } if (d[i] < -1e-5 && d[j] > 1e-5) || (d[i] > 1e-5 && d[j] < -1e-5) { let f = d[i] / (d[i] - d[j]); let mut w = v[i]; w.pos = v[i].p().lerp(v[j].p(), f).into(); w.uv = [math::lerp(v[i].uv[0], v[j].uv[0], f), math::lerp(v[i].uv[1], v[j].uv[1], f)]; w.set_n(v[i].n().lerp(v[j].n(), f).normalize_or(v[i].n())); poly.push(w) } }
        if poly.len() < 3 { continue } let b = o.verts.len() as u32; let k = poly.len() as u32; o.verts.extend(poly); for i in 1..k - 1 { o.idx.extend([b, b + i, b + i + 1]) } }
    o
}
fn boxed(a: Vec3, b: Vec3) -> Shape { Shape::boxy((a + b) * 0.5, (b - a).abs()) }
fn finish(g: G, d: f32) -> MeshData { if g.lod < 2 { g.bake(d, &MeshData::new()) } else { g.m } }

// ------------------------------------------------------------------ bay window (a complete wall panel)
pub const BAY: Rect = rect(-1.5, 1.5, 0.52, 2.72);
const BAY_OUT: f32 = 0.82;
fn bay_plan(st: St) -> [Vec2; 4] { let i = match st { St::Modern | St::Industrial | St::Brick => 0.0, _ => 0.5 }; let (z0, z1) = (-T, -T - BAY_OUT); [vec2(BAY.x0, z0), vec2(BAY.x0 + i, z1), vec2(BAY.x1 - i, z1), vec2(BAY.x1, z0)] }
pub fn bay(st: St, lod: u8) -> MeshData {
    let p = pal(st); let ops = [wall::Op { r: BAY, k: wall::K::Win, mx: 0, my: 0, shut: 0 }]; let mut o = wall::wall(st, lod, -2.5, 2.5, &ops, None); let mut g = G::new(lod); let pl = bay_plan(st); let (y0, y1) = (BAY.y0, BAY.y1); let low = -1.3;
    for k in 0..3 { let (a, b) = (pl[k], pl[k + 1]); let (m, w, _) = facet(a, b); let front = k == 1;
        g.xf(m, |g| { // apron, frame, glass, head
            let skin = if soft(st) { p.trim } else { p.far }; g.board(vec3(-w, low, -0.04), vec3(w, y0, 0.04), 0.0, SIDES | NY, 0, skin); if lod < 2 { let n = if front { 2 } else { 1 }; let d = 2.0 * w / n as f32; for i in 0..n { let x = -w + d * i as f32; tb(g, -1.0, rect(x + 0.1, x + d - 0.1, 0.06, y0 - 0.12), 0.04, 0.02, 0.01, 0, p.accent) } tb(g, -1.0, rect(-w, w, -0.12, -0.02), 0.04, 0.03, 0.01, SIDES, p.base) }
            g.board(vec3(-w - 0.03, y0 - 0.03, -0.1), vec3(w + 0.03, y0 + 0.03, 0.05), 0.012, 0, 0, p.trim); g.board(vec3(-w, y1 - 0.16, -0.05), vec3(w, y1 + 0.02, 0.05), 0.0, SIDES, 0, p.trim);
            let f = 0.055; for x in [-w, w - f] { g.board(vec3(x, y0 + 0.03, -0.03), vec3(x + f, y1 - 0.16, 0.03), 0.0, NY | PY, 0, p.frame) } g.board(vec3(-w + f, y0 + 0.03, -0.03), vec3(w - f, y0 + 0.03 + f, 0.03), 0.0, NY | SIDES, 0, p.frame); g.board(vec3(-w + f, y1 - 0.16 - f, -0.03), vec3(w - f, y1 - 0.16, 0.03), 0.0, PY | SIDES, 0, p.frame);
            if lod < 2 { if front { g.board(vec3(-0.025, y0 + 0.08, -0.025), vec3(0.025, y1 - 0.2, 0.025), 0.0, NY | PY, 0, p.frame) } if soft(st) || st == St::Brick { g.board(vec3(-w + f, 2.0, -0.02), vec3(w - f, 2.035, 0.02), 0.0, SIDES, 0, p.frame) } }
            g.glass(rect(-w + 0.03, w - 0.03, y0 + 0.05, y1 - 0.18), 0.0, p.glass) }) }
    for (i, q) in pl.iter().enumerate() { let s = 0.06; let z = if i == 0 || i == 3 { q.y - s } else { q.y }; g.board(vec3(q.x - s, low, z - s), vec3(q.x + s, y1 + 0.02, z + s), 0.014, NY | PY, 0, p.trim) }
    let ins = |y: f32| [vec3(BAY.x0, y, T), vec3(pl[1].x, y, pl[1].y), vec3(pl[2].x, y, pl[2].y), vec3(BAY.x1, y, T)]; let quad = |g: &mut G, y: f32, n: Vec3, q: Paint| { let v = ins(y); g.poly(&[v[0], vec3(v[0].x, y, -T), v[1], v[2], vec3(v[3].x, y, -T), v[3]], n, q) };
    quad(&mut g, y0 + 0.004, Vec3::Y, p.floor); quad(&mut g, y1 - 0.004, -Vec3::Y, p.ceil); quad(&mut g, y1 + 0.016, Vec3::Y, p.trim); /* lid under the little roof: faces the sun, so the shadow pass sees it */ if lod < 2 { g.board(vec3(BAY.x0, y0 - 0.05, T), vec3(BAY.x1, y0 + 0.012, T + 0.05), 0.012, NZ, 0, p.trim_in) } // window seat nosing
    let ov = 0.1; let ey = y1 + 0.02; let out = |v: Vec2, k: f32| vec3(v.x * (1.0 + k * 0.5), ey, v.y - k); let (e0, e1) = (out(pl[1], ov), out(pl[2], ov)); let rise = if matches!(st, St::Modern | St::Industrial) { 0.09 } else { 0.42 }; let inx = if rise < 0.2 { 0.0 } else { 0.42 };
    let (w0, w1) = (vec3(BAY.x0 - 0.1, ey, -T), vec3(BAY.x1 + 0.1, ey, -T)); let (r0, r1) = (vec3(BAY.x0 - 0.1 + inx, ey + rise, -T), vec3(BAY.x1 + 0.1 - inx, ey + rise, -T)); let (e0, e1) = if inx == 0.0 { (vec3(w0.x, ey, e0.z), vec3(w1.x, ey, e1.z)) } else { (e0, e1) };
    cover(&mut g, st, &p, e0, e1, r0, r1, 0.05); if inx > 0.0 { cover(&mut g, st, &p, w0, e0, r0, r0 + vec3(0.0, 0.0, -0.001), 0.05); cover(&mut g, st, &p, e1, w1, r1 + vec3(0.0, 0.0, -0.001), r1, 0.05) } else { for (x, s) in [(w0.x, -1.0f32), (w1.x, 1.0)] { g.quad([vec3(x, ey, -T), vec3(x, ey, e0.z), vec3(x, ey + 0.05, e0.z), vec3(x, ey + rise + 0.05, -T)], Vec3::X * s, p.trim) } }
    if lod < 2 { for (a, b) in [(w0, e0), (e0, e1), (e1, w1)] { beam(&mut g, a, b, 0.05, 0.09, 0.0, 0, p.trim) } }
    o.append(&finish(g, 0.5)); o
}
pub fn bay_shapes(st: St) -> Vec<Shape> {
    let mut o = wall::wall_shapes(-2.5, 2.5, H, T, &[wall::Op { r: BAY, k: wall::K::Win, mx: 0, my: 0, shut: 0 }]); let pl = bay_plan(st);
    for k in 0..3 { let (m, w, q) = facet(pl[k], pl[k + 1]); let c = m.transform_point3(Vec3::ZERO); for (a, b) in [(-1.3f32, BAY.y0 + 0.03), (BAY.y1 - 0.16, BAY.y1 + 0.06)] { o.push(Shape::Box { c: c + Vec3::Y * (a + b) * 0.5, h: vec3(w, (b - a) * 0.5, 0.05), rot: q }) } }
    let xi = pl[2].x; o.push(boxed(vec3(-xi, BAY.y0 - 0.12, -T - BAY_OUT), vec3(xi, BAY.y0, -T))); o.push(boxed(vec3(-xi, BAY.y1, -T - BAY_OUT), vec3(xi, BAY.y1 + 0.16, -T))); if xi < 1.49 { for s in [-1.0f32, 1.0] { o.push(boxed(vec3(s * xi, BAY.y0 - 0.12, -T - BAY_OUT * 0.5), vec3(s * 1.5, BAY.y0, -T))) } } o
}

// ------------------------------------------------------------------ dormer (same position and yaw as a roof_slope)
const DW: f32 = 0.85;
const DZ: f32 = -1.35;
const DE: f32 = 2.12;
const DR: f32 = 2.6;
fn roof_y(z: f32) -> f32 { (z + 2.5) * 0.5 + 0.268 }
fn roof_z(y: f32) -> f32 { (y - 0.268) * 2.0 - 2.5 }
pub fn dormer(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let b = roof_y(DZ) - 0.08; let win = rect(-0.46, 0.46, 1.06, 1.94); let face = if soft(st) || st == St::Brick { p.far } else { p.ext.mat(p.far.mat) };
    g.xf(Mat4::from_translation(vec3(0.0, 0.0, DZ)), |g| { let q = |g: &mut G, r: Rect| g.quad([vec3(r.x0, r.y0, 0.0), vec3(r.x1, r.y0, 0.0), vec3(r.x1, r.y1, 0.0), vec3(r.x0, r.y1, 0.0)], -Vec3::Z, face);
        q(g, rect(-DW, win.x0, b, DE)); q(g, rect(win.x1, DW, b, DE)); q(g, rect(win.x0, win.x1, b, win.y0)); q(g, rect(win.x0, win.x1, win.y1, DE)); g.poly(&[vec3(-DW, DE, 0.0), vec3(DW, DE, 0.0), vec3(0.0, DR, 0.0)], -Vec3::Z, face);
        g.quad([vec3(win.x0, win.y0, 0.09), vec3(win.x1, win.y0, 0.09), vec3(win.x1, win.y1, 0.09), vec3(win.x0, win.y1, 0.09)], -Vec3::Z, DARK.k(0.55)); // blind box behind the glass: the loft is not modelled
        let w = 0.1; let t = |g: &mut G, r: Rect, d: f32, c: Paint| g.board(vec3(r.x0, r.y0, 0.085), vec3(r.x1, r.y1, -d), 0.01, PZ, 0, c); for (a, c) in [(win.x0 - w, win.x0), (win.x1, win.x1 + w)] { t(g, rect(a, c, win.y0, win.y1), 0.04, p.trim) } t(g, rect(win.x0 - w - 0.02, win.x1 + w + 0.02, win.y1, win.y1 + w + 0.02), 0.05, p.trim); t(g, rect(win.x0 - w - 0.04, win.x1 + w + 0.04, win.y0 - 0.07, win.y0), 0.09, p.trim);
        if lod < 2 { let f = 0.045; for (a, c) in [(win.x0, win.x0 + f), (win.x1 - f, win.x1), (-0.02, 0.02)] { g.board(vec3(a, win.y0, 0.03), vec3(c, win.y1, -0.0), 0.0, NY | PY | PZ, 0, p.frame) } for (a, c) in [(win.y0, win.y0 + f), (win.y1 - f, win.y1), (1.48, 1.515)] { g.board(vec3(win.x0 + f, a, 0.03), vec3(win.x1 - f, c, 0.0), 0.0, SIDES | PZ, 0, p.frame) } }
        g.quad([vec3(win.x0, win.y0, 0.02), vec3(win.x1, win.y0, 0.02), vec3(win.x1, win.y1, 0.02), vec3(win.x0, win.y1, 0.02)], -Vec3::Z, p.glass);
        if lod < 2 { for s in [-1.0f32, 1.0] { let x = s * DW; g.board(vec3(x - s * 0.1, b, 0.0), vec3(x + s * 0.02, DE, -0.03), 0.01, PZ | NY | PY, 0, p.trim) } } });
    let ze = roof_z(DE) + 0.05; for s in [-1.0f32, 1.0] { let x = s * DW; g.poly(&[vec3(x, b, DZ), vec3(x, DE, DZ), vec3(x, DE, ze)], Vec3::X * s, face) }
    let (ox, oy, f) = (DW + 0.17, DE - 0.09, DZ - 0.2); let top = DR + 0.02; for s in [-1.0f32, 1.0] { let e0 = vec3(s * ox, oy, f); let e1 = vec3(s * ox, oy, roof_z(oy) + 0.12); let r0 = vec3(0.0, top, f); let r1 = vec3(0.0, top, roof_z(top) + 0.12); cover(&mut g, st, &p, e0, e1, r0, r1, 0.07); if lod < 2 { beam(&mut g, vec3(s * ox, oy + 0.02, f - 0.01), vec3(0.0, top + 0.02, f - 0.01), 0.04, 0.13, 0.0, 0, p.trim) } }
    if lod < 2 { g.board(vec3(-0.07, top + 0.05, f - 0.01), vec3(0.07, top + 0.12, roof_z(top) + 0.2), 0.02, NY, 0, p.ridge) } finish(g, 0.5)
}
pub fn dormer_shapes() -> Vec<Shape> {
    let n = 5; let ze = roof_z(DE); let d = (ze - DZ) / n as f32; let mut o: Vec<Shape> = (0..n).map(|i| { let z = DZ + i as f32 * d; boxed(vec3(-DW, roof_y(z) - 0.12, z), vec3(DW, DE, z + d)) }).collect();
    let (ox, oy, top) = (DW + 0.17, DE - 0.09, DR + 0.02); for s in [-1.0f32, 1.0] { let v = vec2(ox, top - oy); let a = v.y.atan2(v.x); let z1 = (roof_z(oy) + roof_z(top)) * 0.5; let z0 = DZ - 0.2; let nn = vec3(s * a.sin(), a.cos(), 0.0); o.push(Shape::Box { c: vec3(s * ox * 0.5, (oy + top) * 0.5, (z0 + z1) * 0.5) + nn * 0.035, h: vec3(v.length() * 0.5, 0.035, (z1 - z0) * 0.5), rot: Quat::from_rotation_z(-s * a) }) } o
}

// ------------------------------------------------------------------ lean-to store against a blank wall
const LW: f32 = 1.75;
const LD: f32 = 1.55;
pub fn leanto(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (yh, yl, low) = (2.62f32, 2.08f32, -1.3f32); let skin = if soft(st) { p.accent } else { p.far }; let z1 = -T - LD; let n = if lod == 0 { 9 } else { 1 };
    let rib = |x0: f32, x1: f32, k: usize| if lod == 0 { ribs(x0, x1, k, 0.05, 0.0, 0.016, skin, skin.k(1.05), 0.05, 61) } else { flat(x0, x1, skin) };
    g.xf(Mat4::from_translation(vec3(0.0, 0.0, z1)), |g| { g.sheet(&Sheet { side: -1.0, off: 0.0, along_y: false, segs: &rib(-LW, LW, n), c0: 0.0, c1: yl, holes: &[], cw: -1.0, clip: None, fit: vec2(4.0, 2.0) }); g.board(vec3(-LW - 0.03, low, 0.1), vec3(LW + 0.03, 0.02, -0.05), 0.02, NY | PZ, 0, p.found);
        // double doors with a clipped header and strap hinges
        let (dw, dh) = (0.72f32, 1.86f32); for s in [-1.0f32, 1.0] { let (a, b) = if s < 0.0 { (-dw, -0.01) } else { (0.01, dw) }; tb(g, -1.0, rect(a, b, 0.05, dh), 0.016, 0.03, 0.01, 0, p.door); if lod == 0 { for y in [0.35, 1.45] { let (q, r) = if s < 0.0 { (a - 0.02, a + 0.42) } else { (b - 0.42, b + 0.02) }; tb(g, -1.0, rect(q, r, y, y + 0.07), 0.046, 0.012, 0.004, 0, DARK) } tb(g, -1.0, rect(s * 0.1 - 0.02, s * 0.1 + 0.02, 0.9, 1.12), 0.046, 0.03, 0.006, 0, DARK) } }
        for x in [-dw - 0.12, dw] { tb(g, -1.0, rect(x, x + 0.12, 0.02, dh), 0.014, 0.04, 0.01, 0, p.trim) } g.plate(&[vec2(-dw - 0.16, dh), vec2(dw + 0.16, dh), vec2(dw + 0.16, dh + 0.15), vec2(-dw - 0.08, dh + 0.15), vec2(-dw - 0.16, dh + 0.07)], -1.0, 0.014, 0.05, 0.012, p.trim);
        for s in [-1.0f32, 1.0] { g.board(vec3(s * LW - 0.05, 0.02, 0.05), vec3(s * LW + 0.05, yl, -0.05), 0.012, NY | PY, 0, p.trim) } });
    for s in [-1.0f32, 1.0] { let q = Quat::from_rotation_y(-s * FRAC_PI_2); let m = Mat4::from_rotation_translation(q, vec3(s * LW, 0.0, (-T + z1) * 0.5)); g.xf(m, |g| { let h = LD * 0.5; let k = s * (yh - yl) / LD; let top = (yh + yl) * 0.5; g.sheet(&Sheet { side: -1.0, off: 0.0, along_y: false, segs: &rib(-h, h, 4), c0: 0.0, c1: yh, holes: &[], cw: -1.0, clip: Some((vec2(-k, 1.0), top)), fit: vec2(2.0, 2.0) }); g.board(vec3(-h, low, 0.1), vec3(h, 0.02, -0.05), 0.02, NY | PZ | SIDES, 0, p.found); if lod == 0 { tb(g, -1.0, rect(-0.22, 0.22, 1.35, 1.75), 0.016, 0.03, 0.008, 0, p.trim); for i in 0..4 { let y = 1.4 + i as f32 * 0.085; tb(g, -1.0, rect(-0.17, 0.17, y, y + 0.05), 0.046, 0.014, 0.004, 0, DARK) } } }) }
    let o = 0.14; cover(&mut g, st, &p, vec3(-LW - o, yl - 0.03, z1 - 0.2), vec3(LW + o, yl - 0.03, z1 - 0.2), vec3(-LW - o, yh + 0.04, -T), vec3(LW + o, yh + 0.04, -T), 0.08); if lod < 2 { g.board(vec3(-LW - o, yh + 0.06, -T), vec3(LW + o, yh + 0.17, -T - 0.07), 0.014, PZ, 0, p.trim) }
    finish(g, 0.6)
}
pub fn leanto_shapes() -> Vec<Shape> { let (yh, yl, z1) = (2.62f32, 2.08f32, -T - LD); let v = vec2(LD + 0.2, yh - yl + 0.07); let a = v.y.atan2(v.x); let n = vec3(0.0, a.cos(), -a.sin()); vec![boxed(vec3(-LW, -1.3, z1), vec3(LW, yl, -T)), Shape::Box { c: vec3(0.0, (yh + yl) * 0.5 + 0.005, (-T + z1 - 0.2) * 0.5) + n * 0.04, h: vec3(LW + 0.14, 0.04, v.length() * 0.5), rot: Quat::from_rotation_x(-a) }] }

// ------------------------------------------------------------------ balcony, stair landing, exterior stairs
/// (x0, x1, front z, rail on -X, rail on +X)
fn deck_dims(landing: bool) -> (f32, f32, f32) { if landing { (-2.45, 2.72, -2.3) } else { (-2.2, 2.2, -1.45) } }
pub fn balcony(st: St, lod: u8, landing: bool) -> MeshData {
    let p = pal(st); let (x0, x1, z) = deck_dims(landing); let mut g = G::new(lod); let steel = matches!(st, St::Modern | St::Industrial); let rim = if steel { DARK } else { p.trim }; let deck = match st { St::Suburb => fixed(Mat::WoodPlanks, 186, 196, 198), St::Industrial => fixed(Mat::MetalPanel, 170, 180, 186), St::Modern => p.accent, _ => p.floor };
    g.quad([vec3(x0, 0.0, -T), vec3(x1, 0.0, -T), vec3(x1, 0.0, z), vec3(x0, 0.0, z)], Vec3::Y, deck); g.quad([vec3(x0, -0.1, -T), vec3(x1, -0.1, -T), vec3(x1, -0.1, z), vec3(x0, -0.1, z)], -Vec3::Y, deck.k(0.8)); let rim = if st == St::Suburb { p.accent } else { rim }; g.board(vec3(x0, -0.17, z), vec3(x1, 0.012, z - 0.05), 0.012, PZ, 0, rim); for (x, s) in [(x0, -1.0f32), (x1, 1.0)] { g.board(vec3(x, -0.17, -T), vec3(x + s * 0.05, 0.012, z - 0.05), 0.012, if s > 0.0 { NX } else { PX } | PZ, 0, rim) }
    let post = if steel { DARK } else { p.trim }; if landing { for x in [x0 + 0.12, 0.0, x1 - 0.12] { let w = if steel { 0.05 } else { 0.07 }; g.board(vec3(x - w, -5.3, z + 0.1 - w), vec3(x + w, -0.12, z + 0.1 + w), 0.012, NY | PY, 0, post) } if lod < 2 { for (a, b) in [(x0 + 0.12, 0.0), (0.0, x1 - 0.12)] { beam(&mut g, vec3(a, -3.6, z + 0.1), vec3(b, -0.35, z + 0.1), 0.05, 0.09, 0.0, 0, post) } } }
    else if lod < 2 { for x in [x0 + 0.25, 0.0, x1 - 0.25] { beam(&mut g, vec3(x, -0.95, -T - 0.02), vec3(x, -0.16, z + 0.2), 0.08, 0.1, 0.012, 0, post); g.board(vec3(x - 0.05, -1.1, -T), vec3(x + 0.05, -0.1, -T - 0.07), 0.01, PZ, 0, post); g.board(vec3(x - 0.04, -0.17, -T), vec3(x + 0.04, -0.1, z), 0.0, PY, 0, post) } }
    let mut late = G::new(lod); let i = 0.06; railing(&mut late, st, vec3(x0 + i, 0.0, z + i), vec3(if landing { x1 - i } else { 0.0 }, 0.0, z + i), false); if !landing { railing(&mut late, st, vec3(0.0, 0.0, z + i), vec3(x1 - i, 0.0, z + i), false) } railing(&mut late, st, vec3(x0 + i, 0.0, z + i), vec3(x0 + i, 0.0, -T - 0.07), false); if !landing { railing(&mut late, st, vec3(x1 - i, 0.0, z + i), vec3(x1 - i, 0.0, -T - 0.07), false) }
    if st == St::Suburb { hand_rail(&mut late.m, &p) } finish(g, 0.5).with(late.m)
}
/// Outdoors a cream rail on a cream house cannot be read: the hand rail takes the colour of the shutters, posts and balusters stay cream.
fn hand_rail(m: &mut MeshData, p: &Pal) { for v in &mut m.verts { if v.flags >> 2 == p.trim_in.flag >> 2 { v.col[..3].copy_from_slice(&p.accent.col); v.flags = p.accent.flag; v.mat = p.accent.mat as u8 } } }
pub fn balcony_shapes(landing: bool) -> Vec<Shape> {
    let (x0, x1, z) = deck_dims(landing); let mut o = vec![boxed(vec3(x0, -0.17, z - 0.05), vec3(x1, 0.0, -T))]; let i = 0.06; for (a, b) in [(0.04, 0.14), (0.84, 0.98)] { o.push(boxed(vec3(x0, a, z + i - 0.04), vec3(x1, b, z + i + 0.04))); o.push(boxed(vec3(x0 + i - 0.04, a, z), vec3(x0 + i + 0.04, b, -T))); if !landing { o.push(boxed(vec3(x1 - i - 0.04, a, z), vec3(x1 - i + 0.04, b, -T))) } }
    if landing { for x in [x0 + 0.12, 0.0, x1 - 0.12] { o.push(boxed(vec3(x - 0.07, -5.3, z + 0.03), vec3(x + 0.07, -0.17, z + 0.17))) } } o
}
const EXT_Z: f32 = -T - 1.06;
/// Flight along the wall from local +X (bottom) to local -X (4 m up), 2 m wide, with stone steps down to the ground.
pub fn stairs_ext(st: St, lod: u8) -> MeshData {
    let p = pal(st); let m = Mat4::from_translation(vec3(0.0, 0.0, EXT_Z)) * Mat4::from_rotation_y(FRAC_PI_2); let mut o = super::misc::stairs(st, lod).transform(m); let mut g = G::new(lod); let q = if matches!(st, St::Modern | St::Industrial) { DARK } else { p.trim };
    for (x, y) in [(-2.2f32, 3.5f32), (0.1, 1.68)] { for z in [-0.92f32, 0.92] { g.board(vec3(x - 0.06, -1.4, EXT_Z + z - 0.06), vec3(x + 0.06, y, EXT_Z + z + 0.06), 0.012, NY | PY, 0, q) } if lod < 2 { beam(&mut g, vec3(x, y - 0.12, EXT_Z - 0.9), vec3(x, y - 0.12, EXT_Z + 0.9), 0.07, 0.12, 0.0, 0, q) } }
    for (x0, x1, y) in foot() { g.board(vec3(x0, -1.4, EXT_Z - 1.05), vec3(x1, y, EXT_Z + 1.0), 0.02, NY, 0, p.stone) } o.append(&finish(g, 0.4)); o
}
fn foot() -> [(f32, f32, f32); 3] { [(2.4, 3.0, 0.0), (3.0, 3.35, -0.2), (3.35, 3.7, -0.4)] }
pub fn stairs_ext_shapes() -> Vec<Shape> { let r = Quat::from_rotation_y(FRAC_PI_2); let t = vec3(0.0, 0.0, EXT_Z); let mut o: Vec<Shape> = super::misc::stairs_shapes().into_iter().map(|s| match s { Shape::Box { c, h, rot } => Shape::Box { c: r * c + t, h, rot: r * rot }, s => s }).collect(); for (x0, x1, y) in foot() { o.push(boxed(vec3(x0, -1.4, EXT_Z - 1.05), vec3(x1, y, EXT_Z + 1.0))) } o
}

// ------------------------------------------------------------------ rainwater, hoods, vents, aerials, lights
/// One storey of downpipe at local x = -2.24. `top`: 0 straight, 1 swan neck to an eaves gutter, 2 hopper under a parapet. `foot`: shoe at the bottom.
pub fn downpipe(st: St, lod: u8, top: u8, foot: bool) -> MeshData {
    let p = pal(st); let q = match st { St::Brick => p.frame, St::Industrial => CORAL, St::Modern | St::Barn => DARK, _ => CREAM.mat(Mat::MetalPainted) }; let mut g = G::new(lod); let (x, z, r) = (-2.24f32, -T - 0.1, 0.05f32); let y1 = match top { 0 => H, 1 => 3.3, _ => 3.35 }; let y0 = if foot { -0.32 } else { 0.0 }; tube(&mut g, y0, y1, r, vec3(x, 0.0, z), q);
    if top == 1 { let (a, b, c) = (vec3(x, 3.27, z), vec3(x, 3.6, -0.56), vec3(x, 3.95, -0.605)); beam(&mut g, a, b, r * 1.8, r * 1.8, 0.015, 0, q); beam(&mut g, b - Vec3::Y * 0.03, c, r * 1.9, r * 1.9, 0.015, 0, q) }
    if top == 2 { g.board(vec3(x - 0.15, 3.42, -T), vec3(x + 0.15, 3.68, z - 0.12), 0.02, PZ, 0, q); g.board(vec3(x - 0.09, 3.3, -T - 0.02), vec3(x + 0.09, 3.42, z - 0.07), 0.01, PZ | PY, 0, q); g.board(vec3(x - 0.1, 3.74, -T), vec3(x + 0.1, 3.84, z - 0.03), 0.008, PZ, 0, q) }
    if foot { beam(&mut g, vec3(x, -0.3, z), vec3(x, -0.4, z - 0.2), r * 1.9, r * 1.9, 0.015, 0, q) }
    if lod < 2 { for y in [0.5, 1.9, 3.1] { g.board(vec3(x - 0.085, y, -T), vec3(x + 0.085, y + 0.055, z - r - 0.012), 0.0, PZ, 0, if st == St::Suburb { q.k(0.9) } else { DARK }) } } g.m
}
/// Small hood over a door (`wide` false) or cloth awning over a window (`wide` true).
pub fn canopy(st: St, lod: u8, window: bool) -> MeshData {
    let p = pal(st); let mut g = G::new(lod);
    if window { let r = wall::window(st)[0].r; let (x0, x1) = (r.x0 - 0.16, r.x1 + 0.16); let (y0, y1, d) = (r.y1 - 0.18, r.y1 + 0.34, 0.72); let cloth = if matches!(st, St::Suburb | St::Brick | St::Cabin) { super::misc::CLOTH } else { prim(Mat::MetalPainted, 240, 241, 240) }; let (a, b) = (vec2(y1, -T), vec2(y0, -T - d)); let n = vec3(0.0, d, -(y1 - y0)).normalize();
        let fabric = cloth.mat == Mat::Fabric; let k = if fabric && lod < 2 { ((x1 - x0) / 0.3).round() as usize | 1 } else { 1 }; let w = (x1 - x0) / k as f32; for i in 0..k { let (u, v) = (x0 + w * i as f32, x0 + w * (i + 1) as f32); let c = if fabric && i % 2 == 1 { fixed(Mat::Fabric, 252, 244, 224) } else { cloth }; for s in [1.0f32, -1.0] { let o = n * s * 0.004; g.quad([vec3(u, a.x, a.y) + o, vec3(v, a.x, a.y) + o, vec3(v, b.x, b.y) + o, vec3(u, b.x, b.y) + o], n * s, if s < 0.0 { c.k(0.86) } else { c }) }
            if fabric { let m = (u + v) * 0.5; for s in [-1.0f32, 1.0] { let z = b.y + s * 0.003; g.poly(&[vec3(u, b.x, z), vec3(v, b.x, z), vec3(v, b.x - 0.1, z), vec3(m, b.x - 0.16, z), vec3(u, b.x - 0.1, z)], Vec3::Z * s, c) } } }
        for x in [x0, x1] { for s in [-1.0f32, 1.0] { g.poly(&[vec3(x, a.x, a.y), vec3(x, b.x, b.y), vec3(x, b.x, a.y)], Vec3::X * s, cloth.k(0.92)) } if lod < 2 { beam(&mut g, vec3(x, b.x, a.y), vec3(x, b.x, b.y), 0.024, 0.024, 0.0, 0, DARK) } } if lod < 2 { g.board(vec3(x0, y1 - 0.02, -T), vec3(x1, y1 + 0.05, -T - 0.05), 0.01, PZ, 0, CREAM) } return finish(g, 0.3) }
    let (w, y, d, r) = (1.02f32, 2.78f32, 0.95f32, 0.42f32); if matches!(st, St::Modern | St::Industrial) { g.board(vec3(-w, y, -T), vec3(w, y + 0.09, -T - d), 0.014, PZ, 0, DARK); if lod < 2 { g.board(vec3(-w + 0.08, y - 0.02, -T - 0.05), vec3(w - 0.08, y, -T - d + 0.08), 0.0, PY, 0, p.accent); for x in [-w + 0.1, w - 0.1] { beam(&mut g, vec3(x, y + 0.7, -T - 0.02), vec3(x, y + 0.08, -T - d + 0.12), 0.03, 0.03, 0.0, 0, DARK) } } return finish(g, 0.3) }
    for s in [-1.0f32, 1.0] { let f = -T - d; cover(&mut g, st, &p, vec3(s * (w + 0.1), y - 0.04, f), vec3(s * (w + 0.1), y - 0.04, -T), vec3(0.0, y + r, f), vec3(0.0, y + r, -T), 0.06); if lod < 2 { let x = s * (w - 0.1); g.board(vec3(x - 0.045, y - 0.75, -T), vec3(x + 0.045, y, -T - 0.07), 0.01, PZ, 0, p.trim); beam(&mut g, vec3(x, y - 0.62, -T - 0.04), vec3(x, y - 0.06, f + 0.2), 0.07, 0.08, 0.01, 0, p.trim); g.board(vec3(x - 0.045, y - 0.09, -T), vec3(x + 0.045, y, f + 0.04), 0.01, PZ, 0, p.trim) } }
    g.poly(&[vec3(-w, y - 0.0, -T - d + 0.06), vec3(w, y - 0.0, -T - d + 0.06), vec3(0.0, y + r - 0.02, -T - d + 0.06)], -Vec3::Z, p.trim); if lod < 2 { tb(&mut g, -1.0, rect(-w, w, y - 0.07, y + 0.03), T + d - 0.06, 0.03, 0.01, 0, p.trim); g.board(vec3(-0.06, y + r + 0.04, -T), vec3(0.06, y + r + 0.1, -T - d - 0.01), 0.015, NY | PZ, 0, p.ridge) } finish(g, 0.35)
}
pub fn canopy_shapes(st: St, window: bool) -> Vec<Shape> {
    if window { let r = wall::window(st)[0].r; let v = vec2(0.72, 0.52); let a = v.y.atan2(v.x); return vec![Shape::Box { c: vec3(r.cx(), r.y1 + 0.08, -T - 0.36), h: vec3(r.w() * 0.5 + 0.16, 0.015, v.length() * 0.5), rot: Quat::from_rotation_x(-a) }] }
    if matches!(st, St::Modern | St::Industrial) { return vec![boxed(vec3(-1.02, 2.78, -T - 0.95), vec3(1.02, 2.87, -T))] }
    [-1.0f32, 1.0].iter().map(|s| { let v = vec2(1.12, 0.46); let a = v.y.atan2(v.x); Shape::Box { c: vec3(s * 0.56, 2.97, -T - 0.475) + vec3(s * a.sin(), a.cos(), 0.0) * 0.03, h: vec3(v.length() * 0.5, 0.03, 0.475), rot: Quat::from_rotation_z(-s * a) } }).collect()
}
/// Louvred vent high on a wall, local (1.35, 3.12), with a rust-free drip line under it.
pub fn vent_wall(st: St, lod: u8) -> MeshData { let p = pal(st); let mut g = G::new(lod); let r = rect(1.07, 1.63, 2.92, 3.32); let q = if matches!(st, St::Modern | St::Industrial) { DARK } else { p.trim }; tb(&mut g, -1.0, r, T, 0.055, 0.012, 0, q); if lod < 2 { for i in 0..5 { let y = r.y0 + 0.05 + i as f32 * 0.064; tb(&mut g, -1.0, rect(r.x0 + 0.05, r.x1 - 0.05, y, y + 0.038), T + 0.055, 0.02, if lod == 0 { 0.006 } else { 0.0 }, 0, DARK.k(0.9 + 0.05 * i as f32)) } } g.m }
/// Cooler box on brackets, local (-1.3, 2.75).
pub fn cooler(st: St, lod: u8) -> MeshData {
    let _ = st; let mut g = G::new(lod); let (a, b) = (vec3(-1.74, 2.44, -T - 0.05), vec3(-0.86, 3.04, -T - 0.42)); let shell = fixed(Mat::MetalPainted, 226, 222, 208); g.board(a, b, 0.025, 0, 0, shell); let z = T + 0.42;
    if lod < 2 { g.m.append(&mesh::cylinder(0.22, 0.22, 0.012, if lod == 0 { 16 } else { 8 }, 0.0).paint(DARK.mat, DARK.col).flag(2).rx(-FRAC_PI_2).at(vec3(-1.46, 2.74, -z))); if lod == 0 { for i in 0..4 { let y = 2.56 + i as f32 * 0.12; tb(&mut g, -1.0, rect(-1.68, -1.24, y, y + 0.016), z + 0.012, 0.01, 0.0, 0, shell.k(0.9)) } } tb(&mut g, -1.0, rect(-1.12, -0.92, 2.54, 2.94), z, 0.01, 0.004, 0, shell.k(0.86)); tb(&mut g, -1.0, rect(-1.1, -0.94, 2.86, 2.92), z + 0.01, 0.006, 0.0, 0, CORAL); for x in [-1.62, -0.98] { g.board(vec3(x - 0.02, 2.36, -T), vec3(x + 0.02, 2.44, -T - 0.44), 0.0, PZ, 0, DARK); beam(&mut g, vec3(x, 2.1, -T - 0.01), vec3(x, 2.38, -T - 0.36), 0.03, 0.03, 0.0, 0, DARK) } tube(&mut g, 1.2, 2.5, 0.018, vec3(-0.8, 0.0, -T - 0.03), DARK) } finish(g, 0.2)
}
/// Cowl for flat roofs; origin on the roof surface.
pub fn vent_roof(st: St, lod: u8) -> MeshData { let p = pal(st); let mut g = G::new(lod); let q = fixed(Mat::MetalPainted, 176, 188, 192); g.board(vec3(-0.3, -0.03, -0.3), vec3(0.3, 0.16, 0.3), 0.02, NY, 0, p.stone); tube(&mut g, 0.14, 0.62, 0.17, Vec3::ZERO, q); let n = if lod == 0 { 12 } else { 6 }; g.m.append(&mesh::cylinder(0.3, 0.24, 0.09, n, 0.0).paint(q.mat, q.col).flag(2).at(Vec3::Y * 0.66)); g.m.append(&mesh::cylinder(0.24, 0.03, 0.11, n, 0.0).paint(q.mat, q.k(0.93).col).flag(2).at(Vec3::Y * 0.75)); if lod < 2 { for i in 0..4 { let a = i as f32 * FRAC_PI_2; g.board(vec3(a.cos() * 0.19 - 0.015, 0.55, a.sin() * 0.19 - 0.015), vec3(a.cos() * 0.19 + 0.015, 0.68, a.sin() * 0.19 + 0.015), 0.0, NY | PY, 0, DARK) } } finish(g, 0.3) }
/// Larger units for flat roofs, in the frame of `vent_roof`. They are its finishes `.b`, `.c`, `.d`, so every house with a painted finish gets its own without a new
/// rule or draw call: a rooflight, a cooling unit and a pair of cowls on a duct. False leaves the small cowl everywhere.
const ROOF_UNITS: bool = true;
pub fn roof_unit(st: St, kind: u8, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let zinc = fixed(Mat::MetalPainted, 176, 188, 192); let shell = fixed(Mat::MetalPainted, 214, 208, 190);
    match kind {
        1 => { let (hx, hz, y0, y1) = (1.0f32, 0.62f32, 0.3f32, 0.68f32); g.board(vec3(-hx, -0.03, -hz), vec3(hx, y0, hz), 0.02, NY, 0, p.stone); // two panes lean against a ridge
            for s in [-1.0f32, 1.0] { let at = |x: f32, v: f32, d: f32| { let n = vec3(0.0, hz, s * (y1 - y0)).normalize(); vec3(x, math::lerp(y0, y1, v), s * math::lerp(hz - 0.05, 0.0, v)) + n * d }; let n = vec3(0.0, hz, s * (y1 - y0)).normalize(); let e = hx - 0.06;
                g.quad([at(-e, 0.0, 0.0), at(e, 0.0, 0.0), at(e, 1.0, 0.0), at(-e, 1.0, 0.0)], n, DARK.k(0.6)); g.quad([at(-e, 0.0, 0.015), at(e, 0.0, 0.015), at(e, 1.0, 0.015), at(-e, 1.0, 0.015)], n, p.glass); g.poly(&[vec3(s * e, y0, -hz + 0.05), vec3(s * e, y0, hz - 0.05), vec3(s * e, y1, 0.0)], Vec3::X * s, zinc);
                if lod < 2 { for i in 0..5 { let x = -e + 2.0 * e * i as f32 / 4.0; beam(&mut g, at(x, 0.0, 0.02), at(x, 1.0, 0.02), 0.045, 0.035, 0.0, NZ | PZ, zinc) } } }
            g.board(vec3(-hx + 0.02, y1 - 0.01, -0.06), vec3(hx - 0.02, y1 + 0.05, 0.06), 0.01, 0, 0, zinc) }
        2 => { for z in [-0.38f32, 0.38] { g.board(vec3(-0.85, -0.03, z - 0.07), vec3(0.85, 0.13, z + 0.07), 0.01, NY, 0, p.stone) } g.board(vec3(-0.78, 0.13, -0.5), vec3(0.78, 0.98, 0.5), 0.03, NY, 0, shell);
            for (x, r) in [(-0.36f32, 0.31f32), (0.36, 0.31)] { let n = if lod == 0 { 16 } else { 8 }; g.m.append(&mesh::cylinder(r, r, 0.05, n, 0.0).paint(shell.mat, shell.k(0.9).col).flag(2).at(vec3(x, 0.98, 0.0))); g.m.append(&mesh::cylinder(r - 0.05, r - 0.05, 0.012, n, 0.0).paint(DARK.mat, DARK.k(0.7).col).flag(2).at(vec3(x, 1.03, 0.0))); if lod == 0 { for a in 0..2 { let m = Mat4::from_translation(vec3(x, 1.05, 0.0)) * Mat4::from_rotation_y(a as f32 * FRAC_PI_2 + x); g.xf(m, |g| g.board(vec3(-r + 0.04, -0.008, -0.025), vec3(r - 0.04, 0.008, 0.025), 0.0, NY, 0, zinc)) } } }
            if lod < 2 { for s in [-1.0f32, 1.0] { for i in 0..5 { let y = 0.26 + i as f32 * 0.12; g.board(vec3(-0.66, y, s * 0.5), vec3(0.3, y + 0.05, s * 0.52), 0.0, if s > 0.0 { NZ } else { PZ }, 0, DARK) } g.board(vec3(0.42, 0.24, s * 0.5), vec3(0.68, 0.82, s * 0.515), 0.0, if s > 0.0 { NZ } else { PZ }, 0, shell.k(0.9)) } tube(&mut g, 0.0, 0.42, 0.035, vec3(0.9, 0.0, 0.2), DARK); g.board(vec3(0.76, 0.38, 0.165), vec3(0.935, 0.45, 0.235), 0.0, NX, 0, DARK) } }
        _ => { for (x, h, r) in [(-0.55f32, 0.95f32, 0.17f32), (0.6, 0.62, 0.13)] { g.board(vec3(x - r - 0.1, -0.03, -r - 0.1), vec3(x + r + 0.1, 0.14, r + 0.1), 0.015, NY, 0, p.stone); tube(&mut g, 0.12, h, r, vec3(x, 0.0, 0.0), zinc); let n = if lod == 0 { 12 } else { 6 }; g.m.append(&mesh::cylinder(r + 0.12, r + 0.08, 0.08, n, 0.0).paint(zinc.mat, zinc.col).flag(2).at(vec3(x, h + 0.04, 0.0))); g.m.append(&mesh::cylinder(r + 0.08, 0.03, 0.1, n, 0.0).paint(zinc.mat, zinc.k(0.93).col).flag(2).at(vec3(x, h + 0.12, 0.0))); }
            g.board(vec3(-0.42, 0.2, -0.12), vec3(0.5, 0.42, 0.12), 0.015, NX | PX, 0, zinc.k(0.95)); if lod < 2 { for x in [-0.2f32, 0.25] { g.board(vec3(x, -0.03, -0.09), vec3(x + 0.05, 0.2, 0.09), 0.0, NY | PY, 0, DARK) } } }
    }
    finish(g, 0.35)
}
pub fn roof_unit_shapes(kind: u8) -> Vec<Shape> { match kind { 1 => vec![boxed(vec3(-1.0, 0.0, -0.62), vec3(1.0, 0.42, 0.62)), boxed(vec3(-0.98, 0.42, -0.24), vec3(0.98, 0.72, 0.24))], 2 => vec![boxed(vec3(-0.85, 0.0, -0.5), vec3(0.85, 1.03, 0.5))], _ => vec![boxed(vec3(-0.84, 0.0, -0.28), vec3(-0.26, 1.1, 0.28)), boxed(vec3(-0.26, 0.0, -0.13), vec3(0.36, 0.42, 0.13)), boxed(vec3(0.36, 0.0, -0.24), vec3(0.84, 0.76, 0.24))] } }
pub fn register_roof_units(reg: &mut MeshRegistry) { if !ROOF_UNITS { return } for (st, s) in STYLES { for k in 1..4u8 { let l = [(0u8, 30.0f32), (1, 90.0), (2, 700.0)].map(|(l, d)| { let mut m = roof_unit(st, k, l); strip_roles(&mut m); (m, d) }).to_vec(); reg.add_lods(&format!("kit/{s}/vent_roof.{}", ['a', 'b', 'c', 'd'][k as usize & 3]), l, roof_unit_shapes(k)); } } }
/// Roof-top marker: homes carry a tide-gauge vane, works and shops a wire aerial. Origin on the ridge or roof surface.
pub fn aerial(st: St, lod: u8) -> MeshData {
    let mut g = G::new(lod); let steel = fixed(Mat::MetalPainted, 150, 160, 168); g.board(vec3(-0.09, -0.12, -0.09), vec3(0.09, 0.14, 0.09), 0.015, NY, 0, DARK);
    if soft(st) { tube(&mut g, 0.1, 1.5, 0.022, Vec3::ZERO, INK); let m = Mat4::from_translation(vec3(0.0, 1.3, 0.0)) * Mat4::from_rotation_y(0.7); g.xf(m, |g| { // arrow with a tide board as its tail: 3:1:1 bands
            g.board(vec3(-0.42, -0.018, -0.018), vec3(0.5, 0.018, 0.018), 0.0, 0, 0, INK); for s in [-1.0f32, 1.0] { g.poly(&[vec3(0.68, 0.0, s * 0.012), vec3(0.46, 0.1, s * 0.012), vec3(0.46, -0.1, s * 0.012)], Vec3::Z * s, CORAL) } for (a, b, q) in [(-0.62f32, -0.38f32, CORAL), (-0.7, -0.62, CREAM), (-0.78, -0.7, INK)] { g.board(vec3(a, -0.14, -0.012), vec3(b, 0.14, 0.012), 0.0, 0, 0, q) } });
        if lod < 2 { for (i, y) in [0.55f32, 0.75, 0.95].iter().enumerate() { let w = 0.16 - i as f32 * 0.03; g.board(vec3(-w, *y, -0.012), vec3(w, y + 0.024, 0.012), 0.0, 0, 0, INK) } g.m.append(&mesh::cylinder(0.05, 0.05, 0.05, 8, 0.0).paint(Mat::MetalBare, [217, 168, 80]).flag(2).at(Vec3::Y * 1.5)); } }
    else { tube(&mut g, 0.1, 2.5, 0.024, Vec3::ZERO, steel); g.board(vec3(-0.7, 2.28, -0.012), vec3(0.75, 2.304, 0.012), 0.0, 0, 0, steel); if lod < 2 { for i in 0..6 { let x = -0.62 + i as f32 * 0.25; let w = 0.34 - i as f32 * 0.035; g.board(vec3(x - 0.008, 2.284, -w), vec3(x + 0.008, 2.3, w), 0.0, 0, 0, steel) } for a in 0..3 { let a = a as f32 * 2.094 + 0.4; beam(&mut g, vec3(0.0, 1.7, 0.0), vec3(a.cos() * 0.75, 0.0, a.sin() * 0.75), 0.008, 0.008, 0.0, 0, DARK) } tube(&mut g, 1.2, 1.42, 0.07, vec3(0.0, 0.0, -0.09), CREAM.mat(Mat::MetalPainted)) } }
    g.m
}
/// Ceiling fixture; origin on the ceiling, everything hangs below it. The glow is emissive only: the light itself is up to the app.
pub fn ceiling_light(st: St, lod: u8) -> MeshData {
    let mut g = G::new(lod); let mut glow = fixed(Mat::Emissive, 255, 226, 176); glow.emis = 34; let n = if lod == 0 { 28 } else { 14 }; let cyl = |g: &mut G, r0: f32, r1: f32, y: f32, h: f32, q: Paint| { let mut m = mesh::cylinder(r0, r1, h, n, 0.0).paint(q.mat, q.col).flag(q.flag).at(Vec3::Y * y); for v in &mut m.verts { v.emis = q.emis } g.m.append(&m); };
    match st { St::Modern => { cyl(&mut g, 0.3, 0.3, -0.07, 0.07, DARK); cyl(&mut g, 0.26, 0.26, -0.085, 0.02, glow) }
        St::Industrial | St::Barn => { cyl(&mut g, 0.012, 0.012, -0.34, 0.34, DARK); cyl(&mut g, 0.25, 0.07, -0.44, 0.14, if st == St::Barn { INK } else { CORAL }); cyl(&mut g, 0.2, 0.2, -0.452, 0.014, glow); cyl(&mut g, 0.06, 0.06, -0.03, 0.03, DARK) }
        _ => { let brass = fixed(Mat::MetalBare, 217, 168, 80); cyl(&mut g, 0.09, 0.07, -0.03, 0.03, brass); cyl(&mut g, 0.014, 0.014, -0.2, 0.18, brass); cyl(&mut g, 0.24, 0.13, -0.36, 0.17, if st == St::Cabin { fixed(Mat::Fabric, 226, 170, 74) } else { fixed(Mat::Fabric, 250, 240, 214) }); cyl(&mut g, 0.19, 0.19, -0.372, 0.014, glow) } }
    let _ = PI; g.m
}
