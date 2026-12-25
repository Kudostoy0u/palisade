//! Walls, openings, gables, corners, partitions and parapets.
use super::geo::*;
use super::style::*;
use super::closed::Fill;
use pal_core::*;

/// Half thickness of exterior walls.
pub const T: f32 = 0.125;
/// Half thickness of interior partitions.
pub const TI: f32 = 0.075;
/// Partitions stop just short of the storey line so the floor above covers them.
pub const HI: f32 = 3.985;
pub const H: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K { Win, Door, Wide }
#[derive(Clone, Copy, Debug)]
pub struct Op { pub r: Rect, pub k: K, pub mx: u32, pub my: u32, /// shutters: bit0 at -X, bit1 at +X
    pub shut: u8 }
const fn op(k: K, r: Rect, mx: u32, my: u32, shut: u8) -> Op { Op { r, k, mx, my, shut } }
pub const DOOR: Op = op(K::Door, rect(-0.65, 0.65, 0.0, 2.5), 0, 0, 0);
pub const WIDE: Op = op(K::Wide, rect(-1.6, 1.6, 0.0, 3.0), 0, 0, 0);
pub fn window(st: St) -> Vec<Op> {
    vec![match st { St::Suburb => op(K::Win, rect(-0.8, 0.8, 0.9, 2.65), 2, 2, 3), St::Brick => op(K::Win, rect(-0.75, 0.75, 0.8, 2.85), 2, 3, 0), St::Barn => op(K::Win, rect(-0.7, 0.7, 1.15, 2.55), 2, 2, 0),
        St::Modern => op(K::Win, rect(-1.7, 1.7, 0.7, 2.9), 2, 1, 0), St::Industrial => op(K::Win, rect(-1.8, 1.8, 1.75, 2.95), 4, 1, 0), St::Cabin => op(K::Win, rect(-0.7, 0.7, 1.0, 2.45), 2, 2, 3) }]
}
pub fn window2(st: St) -> Vec<Op> {
    let two = |c: f32, w: f32, a: f32, b: f32, mx, my, s: bool| vec![op(K::Win, rect(-c - w, -c + w, a, b), mx, my, s as u8), op(K::Win, rect(c - w, c + w, a, b), mx, my, s as u8 * 2)];
    match st { St::Suburb => two(1.2, 0.52, 0.9, 2.65, 1, 2, true), St::Brick => vec![op(K::Win, rect(-1.75, 1.75, 0.7, 2.75), 3, 1, 0)], St::Barn => two(1.25, 0.5, 1.15, 2.4, 2, 2, false),
        St::Modern => vec![op(K::Win, rect(-2.1, 2.1, 0.7, 3.2), 3, 1, 0)], St::Industrial => two(1.2, 0.8, 1.05, 3.05, 3, 4, false), St::Cabin => two(1.2, 0.5, 1.0, 2.3, 2, 2, false) }
}

/// Board lying on a wall face; back omitted, only the front survives at LOD2.
#[allow(clippy::too_many_arguments)]
pub fn tb(g: &mut G, side: f32, r: Rect, off: f32, depth: f32, bev: f32, square: u8, p: Paint) {
    if g.lod < 2 && bev > 0.0 && square & (NX | PX) == 0 { let h = math::hash2((r.x0 * 97.0) as i32, (r.y0 * 89.0) as i32 + 7, 5); g.plate(&[vec2(r.x0, r.y0), vec2(r.x1, r.y0), vec2(r.x1, r.y1), vec2(r.x0, r.y1)], side, off, depth, bev.min(depth * 0.6), p.k(1.0 + (h - 0.5) * 0.07)); return }
    let depth = if g.lod > 1 { depth * 0.5 } else { depth }; let back = if side < 0.0 { PZ } else { NZ }; let all = NX | PX | NY | PY; g.board(vec3(r.x0, r.y0, side * off), vec3(r.x1, r.y1, side * (off + depth)), bev, back | if g.lod > 1 { all } else { 0 }, square, p)
}
/// Joint between upper wall and frieze, hidden behind the picture rail.
pub(super) const FRIEZE: f32 = super::lining::RAIL + 0.03;
/// How far the interior frame of an opening reaches past it.
pub fn casing_gap(st: St) -> f32 { match st { St::Modern => 0.05, St::Industrial => 0.08, St::Cabin | St::Barn => 0.13, _ => 0.115 } }
/// Horizontal band across the panel, interrupted by openings (grown by `gap`), square at the panel seams.
#[allow(clippy::too_many_arguments)]
pub fn band(g: &mut G, side: f32, x0: f32, x1: f32, y0: f32, y1: f32, off: f32, depth: f32, bev: f32, ops: &[Op], gap: f32, p: Paint) {
    let y1 = if g.lod > 1 && (y1 - H).abs() < 1e-4 { y1 + 0.02 } else { y1 }; // far trim is a bare front face: overlap the storey joint
    let mut at = x0; let mut c: Vec<(f32, f32)> = ops.iter().filter(|o| o.r.y0 < y1 - 1e-3 && o.r.y1 > y0 + 1e-3).map(|o| (o.r.x0 - gap, o.r.x1 + gap)).collect(); c.sort_by(|a, b| a.0.total_cmp(&b.0)); c.push((x1, x1));
    for (a, b) in c { if a - at > 0.02 { let sq = (if at <= x0 + 1e-4 { NX } else { 0 }) | (if a >= x1 - 1e-4 { PX } else { 0 }) | if y0 <= 1e-4 { NY } else { 0 } | if (y1 - H).abs() < 1e-4 { PY } else { 0 }; tb(g, side, rect(at, a, y0, y1), off, depth, bev, sq, p) } at = b }
}
pub fn casing_w(st: St) -> f32 { match st { St::Suburb => 0.13, St::Brick => 0.02, St::Barn => 0.15, St::Modern => 0.06, St::Industrial => 0.09, St::Cabin => 0.16 } }

/// Sash, glazing bars and glass inside an opening.
pub(super) fn sash(g: &mut G, o: &Op, w: f32, p: &Pal) {
    let (r, z0, z1) = (o.r, -0.055, 0.01); let mut b = |a: Rect, om: u8, z0: f32, z1: f32, bev: f32| { let om = if g.lod > 1 { om | NX | PX | NY | PY } else { om }; g.board(vec3(a.x0, a.y0, z0), vec3(a.x1, a.y1, z1), bev, om, 0, p.frame) };
    b(rect(r.x0, r.x0 + w, r.y0, r.y1), NX | NY | PY, z0, z1, 0.0); b(rect(r.x1 - w, r.x1, r.y0, r.y1), PX | NY | PY, z0, z1, 0.0); b(rect(r.x0 + w, r.x1 - w, r.y0, r.y0 + w * 1.2), NX | PX | NY, z0, z1, 0.0); b(rect(r.x0 + w, r.x1 - w, r.y1 - w, r.y1), NX | PX | PY, z0, z1, 0.0);
    if g.lod < 2 || o.mx > 2 { let mut b = |a: Rect, om: u8| { let om = if g.lod > 0 { om | NX | PX | NY | PY } else { om }; g.board(vec3(a.x0, a.y0, -0.045), vec3(a.x1, a.y1, 0.0), 0.0, om, 0, p.frame) }; let m = if p.st == St::Modern { 0.03 } else { 0.019 };
        for i in 1..o.mx { let x = r.x0 + r.w() * i as f32 / o.mx as f32; b(rect(x - m, x + m, r.y0 + w, r.y1 - w), NY | PY) } for i in 1..o.my { let y = r.y0 + (r.y1 - r.y0) * i as f32 / o.my as f32; b(rect(r.x0 + w, r.x1 - w, y - m, y + m), NX | PX) } }
    g.glass(rect(r.x0 + w * 0.5, r.x1 - w * 0.5, r.y0 + w * 0.5, r.y1 - w * 0.5), -0.022, p.glass);
}
pub(super) fn shutter(g: &mut G, r: Rect, p: &Pal) {
    tb(g, -1.0, r, T, 0.045, 0.01, 0, p.accent); if g.lod > 0 { return }
    if p.st == St::Cabin { for y in [r.y0 + 0.2, r.y1 - 0.2] { tb(g, -1.0, rect(r.x0 + 0.03, r.x1 - 0.03, y - 0.05, y + 0.05), T + 0.045, 0.022, 0.008, 0, p.trim) } }
    else { let m = (r.y0 + r.y1) * 0.5; for (a, b) in [(r.y0 + 0.07, m - 0.035), (m + 0.035, r.y1 - 0.07)] { let s = laps(a, b, 3, 0.018, 0.001, p.accent.k(0.93), 0.0, 1); g.sheet(&Sheet { side: -1.0, off: T + 0.045, along_y: true, segs: &s, c0: r.x0 + 0.05, c1: r.x1 - 0.05, holes: &[], cw: 0.0, clip: None, fit: vec2(2.0, 2.0) }) } }
}
/// Exterior surround.
pub(super) fn casing_ext(g: &mut G, o: &Op, p: &Pal) {
    let r = o.r; let w = casing_w(p.st); let win = o.k == K::Win; let s = -1.0; let lod = g.lod; let foot = if win { 0 } else { NY };
    match p.st {
        St::Suburb => {
            for a in [rect(r.x0 - w, r.x0, r.y0, r.y1), rect(r.x1, r.x1 + w, r.y0, r.y1)] { tb(g, s, a, T, 0.036, if o.shut == 3 || !win { 0.012 } else { 0.0 }, foot, p.trim) }
            tb(g, s, rect(r.x0 - w - 0.02, r.x1 + w + 0.02, r.y1, r.y1 + 0.17), T, 0.042, 0.012, 0, p.trim); if lod < 2 { tb(g, s, rect(r.x0 - w - 0.07, r.x1 + w + 0.07, r.y1 + 0.17, r.y1 + 0.215), T, 0.08, if o.shut == 3 || !win { 0.014 } else { 0.0 }, 0, p.trim) }
            if win { tb(g, s, rect(r.x0 - w - 0.05, r.x1 + w + 0.05, r.y0 - 0.06, r.y0), T, 0.09, 0.014, 0, p.trim); if lod == 0 && o.shut == 3 { tb(g, s, rect(r.x0 - w + 0.02, r.x1 + w - 0.02, r.y0 - 0.17, r.y0 - 0.06), T, 0.03, 0.01, 0, p.trim) } }
            if o.shut > 0 { let sw = 0.44f32; for (i, x) in [r.x0 - w - 0.02 - sw, r.x1 + w + 0.02].into_iter().enumerate() { if o.shut >> i & 1 == 0 { continue } shutter(g, rect(x, x + sw, r.y0, r.y1), p) } }
            if o.k == K::Wide { for x in [r.x0 - w - 0.12, r.x1 + w + 0.12] { lantern(g, vec3(x, 2.35, -T)) } }
        }
        St::Brick if o.k == K::Wide || (win && o.mx == 3) => { // timber shopfront
            let (a, b) = (r.x0 - 0.24, r.x1 + 0.24); for q in [rect(a, r.x0, 0.0, r.y1), rect(r.x1, b, 0.0, r.y1)] { tb(g, s, q, T, 0.06, 0.014, NY, p.accent); if lod == 0 { tb(g, s, Rect { x0: q.x0 + 0.06, x1: q.x1 - 0.06, y0: 0.45, y1: r.y1 - 0.15 }, T + 0.06, 0.012, 0.006, 0, p.accent.k(0.9)); tb(g, s, rect(q.x0 - 0.02, q.x1 + 0.02, 0.0, 0.32), T, 0.082, 0.014, NY, p.accent) } }
            tb(g, s, rect(a, b, r.y1, r.y1 + 0.42), T, 0.07, 0.014, 0, p.accent); if lod < 2 { tb(g, s, rect(a - 0.07, b + 0.07, r.y1 + 0.42, r.y1 + 0.5), T, 0.15, 0.02, 0, p.trim) } if lod == 0 { tb(g, s, rect(a + 0.12, b - 0.12, r.y1 + 0.07, r.y1 + 0.35), T + 0.07, 0.012, 0.006, 0, CREAM) }
            if win { tb(g, s, rect(r.x0, r.x1, r.y0 - 0.07, r.y0), T, 0.1, 0.014, 0, p.trim); tb(g, s, rect(r.x0, r.x1, 0.0, r.y0 - 0.07), T, 0.045, 0.012, NY, p.accent); if lod == 0 { let n = 3; let d = r.w() / n as f32; for i in 0..n { tb(g, s, rect(r.x0 + d * i as f32 + 0.08, r.x0 + d * (i + 1) as f32 - 0.08, 0.14, r.y0 - 0.16), T + 0.045, 0.014, 0.008, 0, p.accent.k(0.9)) } } }
        }
        St::Brick => {
            let e = 0.16; let f = 0.12; let h = 0.36; g.plate(&[vec2(r.x0 - e, r.y1), vec2(r.x1 + e, r.y1), vec2(r.x1 + e + f, r.y1 + h), vec2(r.x0 - e - f, r.y1 + h)], s, T, 0.04, 0.012, p.trim);
            if lod < 2 { let c = r.cx(); g.plate(&[vec2(c - 0.11, r.y1 - 0.03), vec2(c + 0.11, r.y1 - 0.03), vec2(c + 0.17, r.y1 + h + 0.05), vec2(c - 0.17, r.y1 + h + 0.05)], s, T, 0.075, 0.014, p.trim) }
            if win { tb(g, s, rect(r.x0 - 0.14, r.x1 + 0.14, r.y0 - 0.12, r.y0), T, 0.1, 0.018, 0, p.trim) } else if lod < 2 { for x in [r.x0 - 0.18, r.x1] { tb(g, s, rect(x, x + 0.18, 0.0, 0.5), T, 0.045, 0.014, NY, p.trim) } }
        }
        St::Barn => {
            for a in [rect(r.x0 - w, r.x0, r.y0, r.y1), rect(r.x1, r.x1 + w, r.y0, r.y1)] { tb(g, s, a, T, 0.045, 0.012, foot, p.trim) } tb(g, s, rect(r.x0 - w - 0.05, r.x1 + w + 0.05, r.y1, r.y1 + 0.18), T, 0.055, 0.014, 0, p.trim);
            if win { tb(g, s, rect(r.x0 - w - 0.03, r.x1 + w + 0.03, r.y0 - 0.12, r.y0), T, 0.06, 0.014, 0, p.trim) }
            if o.k == K::Wide { let (y0, y1) = (0.12, r.y1); for (a, b) in [(-2.5 + 0.03, r.x0 - w - 0.02), (r.x1 + w + 0.02, 2.5 - 0.03)] { brace(g, rect(a, b, y0, y1), 0.1, 0.05, p.trim) }
                if lod < 2 { tb(g, s, rect(-2.42, 2.42, r.y1 + 0.24, r.y1 + 0.32), T, 0.09, 0.012, 0, DARK); for x in [-2.05, -0.8, 0.8, 2.05] { tb(g, s, rect(x - 0.04, x + 0.04, r.y1 + 0.1, r.y1 + 0.38), T + 0.03, 0.09, 0.01, 0, DARK) } } }
        }
        St::Modern => {
            let d = 0.1; tb(g, s, rect(r.x0 - w, r.x0, r.y0, r.y1), T, d, 0.01, foot, p.trim); tb(g, s, rect(r.x1, r.x1 + w, r.y0, r.y1), T, d, 0.01, foot, p.trim); tb(g, s, rect(r.x0 - w, r.x1 + w, r.y1, r.y1 + w), T, d, 0.01, 0, p.trim); if win { tb(g, s, rect(r.x0 - w, r.x1 + w, r.y0 - w, r.y0), T, d, 0.01, 0, p.trim) }
            if o.k == K::Door { g.board(vec3(-1.15, r.y1 + 0.22, -T), vec3(1.15, r.y1 + 0.32, -T - 0.95), 0.02, PZ, 0, p.trim); if lod < 2 { let n = 9; for i in 0..n { let x = 0.78 + i as f32 * 0.17; tb(g, s, rect(x, x + 0.1, 0.0, 3.62), T, 0.045, 0.01, NY, p.accent) } } }
        }
        St::Industrial => {
            for a in [rect(r.x0 - w, r.x0, r.y0, r.y1), rect(r.x1, r.x1 + w, r.y0, r.y1)] { tb(g, s, a, T, 0.06, 0.01, foot, p.trim) } tb(g, s, rect(r.x0 - w - 0.05, r.x1 + w + 0.05, r.y1, r.y1 + 0.11), T, 0.12, 0.012, 0, p.trim); if win { tb(g, s, rect(r.x0 - w, r.x1 + w, r.y0 - 0.08, r.y0), T, 0.09, 0.012, 0, p.trim) }
            if o.k == K::Wide && lod < 2 { for x in [r.x0 - 0.42, r.x1 + 0.42] { bollard(g, vec3(x, 0.0, -T - 0.32)) } }
        }
        St::Cabin => {
            let b = T - 0.03; for a in [rect(r.x0 - w, r.x0, r.y0, r.y1), rect(r.x1, r.x1 + w, r.y0, r.y1)] { tb(g, s, a, b, 0.095, 0.018, foot, p.trim) } tb(g, s, rect(r.x0 - w - 0.16, r.x1 + w + 0.16, r.y1, r.y1 + 0.24), b, 0.14, 0.035, 0, p.trim.k(0.94));
            if win { tb(g, s, rect(r.x0 - w - 0.1, r.x1 + w + 0.1, r.y0 - 0.14, r.y0), b, 0.14, 0.03, 0, p.trim.k(0.94)) } if o.shut > 0 { let sw = 0.52; for (i, x) in [r.x0 - w - 0.02 - sw, r.x1 + w + 0.02].into_iter().enumerate() { if o.shut >> i & 1 == 0 { continue } shutter(g, rect(x, x + sw, r.y0, r.y1), p) } }
        }
    }
    if o.k == K::Door { // lot plate: coral, one clipped corner, to the visitor's right
        if lod < 2 { let (x, y) = (r.x0 - w - if p.st == St::Brick { 0.42 } else { 0.36 }, 1.62); let c = 0.07; g.plate(&[vec2(x - 0.21, y - 0.14), vec2(x + 0.21, y - 0.14), vec2(x + 0.21, y + 0.14), vec2(x - 0.21 + c, y + 0.14), vec2(x - 0.21, y + 0.14 - c)], s, T + 0.02, 0.026, 0.006, CORAL);
            if lod == 0 { g.plate(&[vec2(x - 0.075, y - 0.085), vec2(x + 0.075, y - 0.085), vec2(x + 0.075, y + 0.01), vec2(x, y + 0.095), vec2(x - 0.075, y + 0.01)], s, T + 0.046, 0.004, 0.0, CREAM); tb(g, s, rect(x - 0.018, x + 0.022, y - 0.085, y - 0.015), T + 0.05, 0.002, 0.0, 0, CORAL) } } // a house, not numerals: every door shares this plate

        if matches!(p.st, St::Suburb | St::Brick | St::Cabin) { lantern(g, vec3(r.x1 + w + 0.34, 2.05, -T)) }
    }
}
/// Wall lamp: bracket, cap and a warm emissive body.
pub fn lantern(g: &mut G, p: Vec3) {
    if g.lod > 1 { return } let c = p + vec3(0.0, 0.0, -0.17); // back plate, arm, cap, warm glass in a cage, foot
    g.board(p + vec3(-0.075, -0.2, 0.0), p + vec3(0.075, 0.2, -0.03), 0.0, PZ, 0, DARK); g.board(p + vec3(-0.02, 0.12, -0.03), p + vec3(0.02, 0.16, -0.17), 0.0, NZ | PZ, 0, DARK);
    let mut slab = |r: f32, y0: f32, y1: f32, q: Paint, omit: u8| g.board(c + vec3(-r, y0, -r), c + vec3(r, y1, r), 0.0, omit, 0, q); slab(0.115, 0.085, 0.125, DARK, 0); slab(0.085, -0.17, -0.135, DARK, PY);
    let mut e = fixed(Mat::Emissive, 255, 186, 96); e.emis = 14; slab(0.062, -0.135, 0.085, e, NY | PY | PZ);
    if g.lod == 0 { for x in [-0.066f32, 0.066] { let q = c + vec3(x, 0.0, -0.066); g.board(q - vec3(0.011, 0.135, 0.011), q + vec3(0.011, 0.085, 0.011), 0.0, NY | PY | PZ, 0, DARK) } }
}
/// Guard post with coral / cream / ink 3:1:1 ranging bands.
fn bollard(g: &mut G, p: Vec3) { let seg = 8u32; for (a, b, q) in [(0.0, 0.54, CORAL), (0.54, 0.72, CREAM.mat(Mat::MetalPainted)), (0.72, 0.9, INK)] { let mut m = mesh::cylinder(0.085, 0.085, b - a, seg, 0.0).paint(q.mat, q.col).flag(q.flag).at(p + Vec3::Y * a); if b < 0.89 { m.idx.retain({ let v: Vec<f32> = m.verts.iter().map(|v| v.n().y).collect(); let mut k = 0; let mut keep = true; let idx = m.idx.clone(); move |_| { if k % 3 == 0 { keep = v[idx[k] as usize].abs() < 0.9 } k += 1; keep } }) } g.m.append(&m.compact()); } }
/// Framed X brace on the exterior face.
pub fn brace(g: &mut G, r: Rect, w: f32, depth: f32, p: Paint) {
    let s = -1.0; for a in [rect(r.x0, r.x0 + w, r.y0, r.y1), rect(r.x1 - w, r.x1, r.y0, r.y1)] { tb(g, s, a, T, depth + 0.014, 0.01, 0, p) } let m = (r.y0 + r.y1) * 0.5; let bars: &[(f32, f32)] = if r.y1 - r.y0 > 2.0 { &[(r.y0, m), (m, r.y1)] } else { &[(r.y0, r.y1)] };
    let mut ys = vec![r.y0, r.y1 - w]; if bars.len() > 1 { ys.push(m - w * 0.5) } for y in ys { tb(g, s, rect(r.x0 + w, r.x1 - w, y, y + w), T, depth + 0.012, 0.01, NX | PX, p) }
    for &(y0, y1) in bars { let (a, b, c, d) = (r.x0 + w * 0.5, r.x1 - w * 0.5, y0 + w * 0.5, y1 - w * 0.5); let dir = vec2(b - a, d - c).normalize(); let q = dir.perp() * w * 0.42; for (i, (p0, p1, q)) in [(vec2(a, c), vec2(b, d), q), (vec2(b, c), vec2(a, d), vec2(-q.x, q.y))].into_iter().enumerate() { g.plate(&[p0 - q, p1 - q, p1 + q, p0 + q], s, T, depth - 0.006 * i as f32, 0.008, p) } }
}
/// Interior surround on face `side` of a wall with half thickness t.
pub fn casing_int(g: &mut G, o: &Op, p: &Pal, side: f32, t: f32) {
    if g.lod > 0 { return } let r = o.r; let win = o.k == K::Win; let (w, d) = match p.st { St::Modern => (0.05, 0.02), St::Industrial => (0.08, 0.035), St::Cabin | St::Barn => (0.13, 0.035), _ => (0.115, 0.028) }; let bv = if r.w() < 1.1 && win { 0.0 } else { 0.01 }; let foot = if win { 0 } else { NY }; let q = p.trim_in;
    for a in [rect(r.x0 - w, r.x0, r.y0, r.y1), rect(r.x1, r.x1 + w, r.y0, r.y1)] { tb(g, side, a, t, d, bv, foot, q) } tb(g, side, rect(r.x0 - w - 0.02, r.x1 + w + 0.02, r.y1, r.y1 + w + 0.02), t, d + 0.008, bv, 0, q); if win { tb(g, side, rect(r.x0 - w - 0.04, r.x1 + w + 0.04, r.y0 - 0.045, r.y0), t, 0.09, bv * 1.2, 0, q) }
}
pub fn reveals(g: &mut G, o: &Op, t: f32, p: Paint) {
    let r = o.r; let z = [-t, t]; let mut v = |x: f32, n: f32| g.quad([vec3(x, r.y0, z[0]), vec3(x, r.y1, z[0]), vec3(x, r.y1, z[1]), vec3(x, r.y0, z[1])], Vec3::X * n, p); v(r.x0, 1.0); v(r.x1, -1.0);
    g.quad([vec3(r.x0, r.y1, z[0]), vec3(r.x1, r.y1, z[0]), vec3(r.x1, r.y1, z[1]), vec3(r.x0, r.y1, z[1])], -Vec3::Y, p); if o.k == K::Win { g.quad([vec3(r.x0, r.y0, z[0]), vec3(r.x1, r.y0, z[0]), vec3(r.x1, r.y0, z[1]), vec3(r.x0, r.y0, z[1])], Vec3::Y, p) }
}
/// Exterior relief profile of the main field: (profile runs along y?, segments).
pub fn cladding(p: &Pal, lod: u8, x0: f32, x1: f32) -> (bool, Vec<Seg>) {
    let n = ((x1 - x0) / 5.0 * 16.0).round() as usize; let e = p.ext;
    match (p.st, lod) {
        (St::Suburb, 0) => (true, laps(0.0, H, 20, 0.02, -0.003, e, 0.022, 3)), (St::Cabin, 0) => (true, logs(0.0, H, 12, 3, 0.075, -0.035, e, CHINK, 4)), (St::Cabin, 1) => (true, logs(0.0, H, 12, 2, 0.06, -0.03, e, CHINK, 4)),
        (St::Barn, 0) => (false, ribs(x0, x1, n * 3 / 4, 0.07, 0.0, 0.024, e, e.k(1.06), 0.05, 6)), (St::Industrial, 0 | 1) => { let e = e.mat(Mat::MetalPainted); (false, ribs(x0, x1, n, 0.11, 0.045, 0.034, e, e, 0.0, 7)) },
        (St::Modern, 0 | 1) => { let c = (x0 + x1) * 0.5; let j = |x: f32| vec![seg(x - 0.012, 0.0, x - 0.012, -0.02, DARK), seg(x - 0.012, -0.02, x + 0.012, -0.02, DARK), seg(x + 0.012, -0.02, x + 0.012, 0.0, DARK)]; let _ = c; let w = x1 - x0; let mut v = vec![]; let mut at = x0; let js: &[f32] = if w > 3.0 { &[-1.25 * 1.76, 1.25 * 1.76] } else { &[] }; for x in js { v.push(seg(at, 0.0, x - 0.012, 0.0, e)); v.extend(j(*x)); at = x + 0.012 } v.push(seg(at, 0.0, x1, 0.0, e)); (false, v) }
        _ => (true, flat(0.0, H, p.far)),
    }
}
pub(super) fn room_occluders() -> MeshData { occluder(-7.0, 7.0, 0.0, 4.0, 0.0).with(occluder(-7.0, 7.0, 0.0, 4.0, 3.75)) }

/// Off switch for what fills a panel without openings (closed window, louvre, hay hatch): false gives back the bare field.
const FILL_BLANKS: bool = true;
/// How far the bricked-up field lies behind the wall face. Shallow, because the collider stays flat.
const BLIND_DEPTH: f32 = 0.045;
/// A window somebody bricked up long ago: keystone lintel and sill of the real ones, the opening filled half a brick out of bond. Lines up with the windows
/// beside, above and below it, so a side wall without openings still has the rhythm of the front.
fn blind_window(g: &mut G, r: Rect, x0: f32, p: &Pal) {
    let (a, b) = (-T, -T + BLIND_DEPTH); let side = p.ext.k(0.78);
    for (x, n) in [(r.x0, 1.0), (r.x1, -1.0)] { g.quad([vec3(x, r.y0, a), vec3(x, r.y1, a), vec3(x, r.y1, b), vec3(x, r.y0, b)], Vec3::X * n, side) }
    for (y, n) in [(r.y0, 1.0), (r.y1, -1.0)] { g.quad([vec3(r.x0, y, a), vec3(r.x1, y, a), vec3(r.x1, y, b), vec3(r.x0, y, b)], Vec3::Y * n, side) }
    let n = g.m.verts.len(); g.quad([vec3(r.x0, r.y0, b), vec3(r.x1, r.y0, b), vec3(r.x1, r.y1, b), vec3(r.x0, r.y1, b)], -Vec3::Z, p.ext.k(0.95)); on_grid(g, n, x0 + 2.5 / 18.0);
    casing_ext(g, &op(K::Win, r, 2, 3, 0), p);
}

/// Ventilation louvre in a blank workshop panel, at window height and clear of the add-ons `vent_wall` and `cooler`.
fn louvre(g: &mut G, p: &Pal) {
    let r = rect(-0.62, 0.62, 1.55, 2.4); let w = 0.09; tb(g, -1.0, r, T, 0.05, 0.0, 0, DARK.k(0.55));
    for q in [rect(r.x0 - w, r.x0, r.y0 - w, r.y1 + w), rect(r.x1, r.x1 + w, r.y0 - w, r.y1 + w), rect(r.x0, r.x1, r.y1, r.y1 + w), rect(r.x0, r.x1, r.y0 - w, r.y0)] { tb(g, -1.0, q, T, 0.11, 0.01, 0, p.trim) }
    if g.lod < 2 { let n = 6; let d = (r.y1 - r.y0) / n as f32; for i in 0..n { let y = r.y0 + d * i as f32; g.quad([vec3(r.x0, y, -T - 0.1), vec3(r.x1, y, -T - 0.1), vec3(r.x1, y + d * 0.8, -T - 0.052), vec3(r.x0, y + d * 0.8, -T - 0.052)], vec3(0.0, 0.3, -0.95), p.trim.k(1.12)) } }
}
/// Closed hay hatch with a cross brace in a blank barn panel, level with the barn windows.
fn hatch(g: &mut G, p: &Pal) {
    let r = rect(-0.7, 0.7, 1.15, 2.55); tb(g, -1.0, r, T, 0.03, 0.0, 0, p.ext.k(0.86)); if g.lod < 2 { brace(g, r, 0.11, 0.045, p.trim) } else { for q in [rect(r.x0, r.x0 + 0.11, r.y0, r.y1), rect(r.x1 - 0.11, r.x1, r.y0, r.y1), rect(r.x0, r.x1, r.y0, r.y0 + 0.11), rect(r.x0, r.x1, r.y1 - 0.11, r.y1)] { tb(g, -1.0, q, T, 0.05, 0.0, 0, p.trim) } }
    if g.lod == 0 { for y in [r.y0 + 0.3, r.y1 - 0.38] { tb(g, -1.0, rect(r.x0 - 0.09, r.x0 + 0.2, y, y + 0.08), T + 0.05, 0.025, 0.0, 0, DARK) } }
}

/// Window of a room that stays dark: the frame of the real ones with both shutters closed over it.
fn shuttered(g: &mut G, p: &Pal) {
    let o = op(K::Win, window(St::Cabin)[0].r, 2, 2, 0); casing_ext(g, &o, p); let c = o.r.cx();
    for (a, b) in [(o.r.x0, c - 0.006), (c + 0.006, o.r.x1)] { shutter(g, rect(a, b, o.r.y0, o.r.y1), p) }
    if g.lod == 0 { let y = (o.r.y0 + o.r.y1) * 0.5; tb(g, -1.0, rect(c - 0.2, c + 0.2, y - 0.035, y + 0.035), T + 0.045, 0.03, 0.0, 0, DARK) }
}

/// Exterior wall panel, x0..x1. `rise`: Some(+-1) builds the triangular gable rising toward that X sign.
pub fn wall(st: St, lod: u8, x0: f32, x1: f32, ops: &[Op], rise: Option<f32>) -> MeshData { closed(st, lod, x0, x1, ops, rise, Fill::Shut) }
/// The same with a say in what stands where a brick panel without openings would have its window.
#[allow(clippy::too_many_arguments)]
pub(super) fn closed(st: St, lod: u8, x0: f32, x1: f32, ops: &[Op], rise: Option<f32>, fill: Fill) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let holes: Vec<Rect> = ops.iter().map(|o| o.r).collect(); let fit = vec2(x1 - x0, H); let cw = casing_w(st);
    // gable top line y = 1.25 + 0.5*s*x, lifted into the roof thickness so no light leaks
    let clip = rise.map(|s| (vec2(-0.5 * s, 1.0), 1.25 + 0.06));
    let (ay, segs) = cladding(&p, lod, x0, x1); let (c0, c1) = if ay { (x0, x1) } else { (0.0, H) };
    let blind = (FILL_BLANKS && fill != Fill::Plain && st == St::Brick && ops.is_empty() && rise.is_none() && x1 - x0 > 3.0).then(|| window(st)[0].r);
    g.sheet(&Sheet { side: -1.0, off: T, along_y: ay, segs: &segs, c0, c1, holes: if let Some(r) = &blind { std::slice::from_ref(r) } else { &holes }, cw, clip, fit });
    if let Some(r) = blind { if fill == Fill::Bricked { blind_window(&mut g, r, x0, &p) } else { super::closed::window(&mut g, r, &p, fill) } }
    let inn = if rise.is_none() && matches!(st, St::Suburb | St::Brick | St::Industrial) { let y = if st == St::Brick { 1.1 } else { 0.95 }; vec![seg(0.0, 0.0, y, 0.0, p.low_in), seg(y, 0.0, FRIEZE, 0.0, p.wall_in), seg(FRIEZE, 0.0, H, 0.0, if st == St::Industrial { p.wall_in } else { p.ceil.mat(Mat::Plaster) })] } else { flat(0.0, H, p.wall_in) };
    g.sheet(&Sheet { side: 1.0, off: T, along_y: true, segs: &inn, c0: x0, c1: x1, holes: &holes, cw: 0.12, clip, fit });
    // caps (slightly inside the storey line: never coplanar with a neighbour's visible faces)
    let hy = |x: f32| rise.map_or(H - 0.01, |s| 1.25 + 0.5 * s * x + 0.05); let e = 0.004;
    let zf = -T + if st == St::Cabin { 0.04 } else { 0.006 }; // stays behind recessed chinking and lap roots
    for (x, n) in [(x0 + e, -1.0), (x1 - e, 1.0)] { if hy(x) > 0.1 { g.quad([vec3(x, 0.0, zf), vec3(x, hy(x), zf), vec3(x, hy(x), T), vec3(x, 0.0, T)], Vec3::X * n, p.raw) } }
    g.quad([vec3(x0, hy(x0), -T), vec3(x1, hy(x1), -T), vec3(x1, hy(x1), T), vec3(x0, hy(x0), T)], Vec3::Y, p.raw); let mut c = vec![]; band_gaps(x0, x1, ops, &mut c); for (a, b) in c { g.quad([vec3(a, 0.01, -T), vec3(b, 0.01, -T), vec3(b, 0.01, T), vec3(a, 0.01, T)], -Vec3::Y, p.raw) }
    for o in ops { reveals(&mut g, o, T, if o.k == K::Win { p.frame } else if st == St::Brick { p.trim } else { p.trim_in }); casing_ext(&mut g, o, &p); casing_int(&mut g, o, &p, 1.0, T); if o.k == K::Win { sash(&mut g, o, if st == St::Industrial || st == St::Modern { 0.05 } else { 0.065 }, &p) }
        else if lod < 2 { g.board(vec3(o.r.x0, 0.0, -T - 0.05), vec3(o.r.x1, 0.018, T), 0.008, NY | NX | PX, 0, if o.k == K::Wide { p.base } else { p.trim_in.k(0.9) }) }
        if o.k == K::Wide && lod < 2 && matches!(st, St::Suburb | St::Industrial) { // door rolled up under the ceiling
            let q = if st == St::Suburb { CREAM } else { p.trim_in }; g.board(vec3(o.r.x0 - 0.1, o.r.y1 + 0.13, T), vec3(o.r.x1 + 0.1, o.r.y1 + 0.55, T + 0.36), 0.06, NZ, 0, q); for x in [o.r.x0 - 0.15, o.r.x1 + 0.07] { g.board(vec3(x, 0.0, T), vec3(x + 0.08, o.r.y1 + 0.13, T + 0.07), 0.008, NZ | NY, 0, DARK) } } }
    let gap = |k: f32| cw + k; let bands = |g: &mut G| match st {
        St::Suburb => { band(g, -1.0, x0, x1, 0.0, 0.2, T, 0.034, 0.012, ops, gap(0.0), p.base); band(g, -1.0, x0, x1, 3.76, H, T, 0.034, 0.012, ops, 0.0, p.trim); if lod == 0 { band(g, -1.0, x0, x1, 3.7, 3.76, T, 0.046, 0.012, ops, 0.0, p.trim) } }
        St::Brick => { let shop = ops.iter().any(|o| o.k == K::Wide || o.mx == 3); let gp = if shop { 0.26 } else if ops.iter().any(|o| o.k == K::Door) { 0.18 } else { 0.0 }; if !shop { band(g, -1.0, x0, x1, 0.0, 0.24, T, 0.036, 0.014, ops, gp, p.base) } band(g, -1.0, x0, x1, 3.78, H, T, 0.042, 0.014, ops, 0.0, p.trim); if lod == 0 { band(g, -1.0, x0, x1, 3.68, 3.78, T, 0.024, 0.01, ops, 0.0, p.ext.k(0.9)) } }
        St::Barn => { band(g, -1.0, x0, x1, 0.0, 0.16, T, 0.036, 0.012, ops, gap(0.0), p.base); band(g, -1.0, x0, x1, 3.82, H, T, 0.036, 0.012, ops, 0.0, p.trim); if FILL_BLANKS && ops.is_empty() && x1 - x0 > 3.0 { hatch(g, &p) } }
        St::Modern => { band(g, -1.0, x0, x1, 0.0, 0.12, T, 0.016, 0.006, ops, gap(0.0), p.base); band(g, -1.0, x0, x1, 3.7, H, T, 0.04, 0.012, ops, 0.0, p.trim); if ops.is_empty() { let (a, b) = if x1 - x0 > 3.0 { (0.55, 2.12) } else { (x0 + 0.3, x1 - 0.3) }; tb(g, -1.0, rect(a, b, 0.12, 3.7), T, 0.026, 0.008, 0, p.accent) } }
        St::Industrial => { band(g, -1.0, x0, x1, 0.0, 0.9, T, 0.04, 0.02, ops, gap(0.0), p.base); if lod < 2 { band(g, -1.0, x0, x1, 0.9, 0.96, T, 0.048, 0.008, ops, gap(0.0), p.trim) } band(g, -1.0, x0, x1, 3.82, H, T, 0.044, 0.01, ops, 0.0, p.trim);
            if FILL_BLANKS && ops.is_empty() && x1 - x0 > 3.0 { louvre(g, &p) } }
        St::Cabin => { if FILL_BLANKS && ops.is_empty() && x1 - x0 > 3.0 { shuttered(g, &p) } }
    };
    if rise.is_none() { bands(&mut g) }
    if let Some(s) = rise { // rake board following the slope under the roof edge
        let l = |x: f32, d: f32| vec2(x, 1.25 + 0.5 * s * x - d); let w = if st == St::Modern { 0.12 } else { 0.24 }; let lo = -2.5 * s; let hi = 2.5 * s; g.plate(&[vec2(lo, 0.03), l(hi, -0.03), l(hi, w), vec2(lo + s * (w + 0.0) * 2.0, 0.0), vec2(lo, 0.0)], -1.0, T - if st == St::Cabin { 0.03 } else { 0.0 }, if st == St::Cabin { 0.085 } else { 0.036 }, 0.01, if st == St::Barn { p.trim } else if st == St::Industrial { p.trim } else { p.trim }); }
    else if lod == 0 { interior_trim(&mut g, st, &p, x0, x1, ops, 1.0, T, true) }
    if lod > 1 { return g.m }
    let sills: Vec<Rect> = ops.iter().filter(|o| o.k == K::Win).map(|o| o.r).chain(blind).collect();
    let mut m = g.bake(0.6, &if rise.is_some() { MeshData::new() } else { room_occluders() });
    // courses between two windows only have vertices under the casings: same treatment, or the whole strip between them goes dark
    if ops.len() == 2 { for v in &mut m.verts { if v.pos[2] < -T + 0.06 && v.flags & 1 != 0 && ops.iter().any(|o| v.pos[1] > o.r.y0 - 0.4 && v.pos[1] < o.r.y1 + 0.4 && ((v.pos[0] - o.r.x0).abs() < 2e-3 || (v.pos[0] - o.r.x1).abs() < 2e-3)) { v.col[3] = v.col[3].max(222) } } }
    // the shallow bricked-up field would bake as dark as a hole
    if blind.is_some() && fill == Fill::Bricked { for v in &mut m.verts { if (v.pos[2] + T - BLIND_DEPTH).abs() < 1e-4 && v.nrm[2] < -100 { v.col[3] = if v.pos[1] > 2.0 { 205 } else { 236 } } } }
    // long ribs and boards only have vertices at their buried ends: keep those open so the whole strip does not go dark
    for v in &mut m.verts { if v.pos[2] < -T + 0.04 && v.nrm[1].unsigned_abs() < 60 && (v.pos[1] < 0.005 || v.pos[1] > H - 0.005) && v.flags & 1 != 0 { v.col[3] = v.col[3].max(228) } }
    even_seams(&mut m, T); if segs.len() <= 5 && rise.is_none() { even_front(&mut m) }
    if rise.is_none() { weather(&mut m, &sills, if st == St::Industrial { 0.9 } else { 0.1 }, H, 0.21) }
    m
}
/// Puts the front faces made since vertex `from` on the brick grid of the panel that starts at `x0` (18 bricks in 5 m, 32 courses in 4 m), so that courses run through from the wall behind.
pub(super) fn on_grid(g: &mut G, from: usize, x0: f32) { for v in g.m.verts.iter_mut().skip(from) { if v.n().z < -0.7 { v.uv = [-(v.pos[0] - x0) * 0.6, -v.pos[1] * 0.5] } } }
pub(super) fn band_gaps(x0: f32, x1: f32, ops: &[Op], out: &mut Vec<(f32, f32)>) { let mut at = x0; let mut d: Vec<Rect> = ops.iter().map(|o| o.r).filter(|r| r.y0 <= 0.0).collect(); d.sort_by(|a, b| a.x0.total_cmp(&b.x0)); for r in d { out.push((at, r.x0)); at = r.x1 } out.push((at, x1)) }
/// Framed panelling between skirting and chair rail: stiles on a 1.25 m rhythm that meets the next wall, one fielded panel per bay, shorter under windows.
#[allow(clippy::too_many_arguments)]
fn wainscot(g: &mut G, p: &Pal, x0: f32, x1: f32, ops: &[Op], side: f32, t: f32, y0: f32, y1: f32, gap: f32) {
    let n = ((x1 - x0) / 1.25).round().max(1.0) as i32; let d = (x1 - x0) / n as f32; let top = |a: f32, b: f32| ops.iter().filter(|o| o.r.y0 > 0.1 && a < o.r.x1 + gap + 0.04 && b > o.r.x0 - gap - 0.04).map(|o| o.r.y0 - 0.05).fold(y1, f32::min);
    let free = |a: f32, b: f32| ops.iter().filter(|o| o.r.y0 <= 0.1).fold((a, b), |(a, b), o| { let (l, r) = (o.r.x0 - gap, o.r.x1 + gap); if b <= l || a >= r { (a, b) } else if l - a > b - r { (a, l) } else { (r, b) } });
    for i in 0..=n { let x = x0 + i as f32 * d; let (a, b) = ((x - 0.055).max(x0), (x + 0.055).min(x1)); let (fa, fb) = free(a, b); if fb - fa < b - a - 1e-3 { continue } tb(g, side, rect(a, b, y0, top(a, b)), t, 0.018, 0.007, NY | PY | if i == 0 { NX } else { 0 } | if i == n { PX } else { 0 }, p.trim_in) }
    for i in 0..n { let (a, b) = free(x0 + i as f32 * d + 0.055, x0 + (i + 1) as f32 * d - 0.055); let y = top(a, b); let r = rect(a + 0.07, b - 0.07, y0 + 0.07, y - 0.07); if r.w() < 0.2 || r.y1 - r.y0 < 0.12 { continue } let (k, h) = (0.045, 0.02); let q = p.low_in.k(1.04);
        let o = [vec2(r.x0, r.y0), vec2(r.x1, r.y0), vec2(r.x1, r.y1), vec2(r.x0, r.y1)]; let s = [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0)]; let f = |i: usize| (o[i] + s[i] * k).extend(side * (t + h)); g.quad([f(0), f(1), f(2), f(3)], Vec3::Z * side, q);
        for i in 0..4 { let j = (i + 1) % 4; let e = -(o[j] - o[i]).normalize().perp(); g.quad([o[i].extend(side * t), o[j].extend(side * t), f(j), f(i)], (e * k * 0.6 + Vec2::ZERO).extend(side * h * 1.2).normalize(), q.k(0.94)) } }
}
#[allow(clippy::too_many_arguments)]
/// Moulding under the ceiling: the trim colour a little deeper and warmer, because skylight collects there and turns white paint lilac.
fn cove(q: Paint) -> Paint { let c = q.col; Paint { col: [(c[0] as f32 * 0.9) as u8, (c[1] as f32 * 0.87) as u8, (c[2] as f32 * 0.78) as u8], ..q } }
pub(super) fn interior_trim(g: &mut G, st: St, p: &Pal, x0: f32, x1: f32, ops: &[Op], side: f32, t: f32, ext: bool) {
    let q = p.trim_in; let gap = casing_gap(st); let rail = super::lining::RAIL;
    if matches!(st, St::Suburb | St::Brick | St::Cabin) { band(g, side, x0, x1, rail, rail + 0.06, t, 0.036, if ops.len() > 1 { 0.0 } else { 0.014 }, ops, gap, q) } else if st == St::Modern { band(g, side, x0, x1, rail, rail + 0.045, t, 0.02, 0.006, ops, gap, q) } // picture rail
    match st {
        St::Suburb | St::Brick => { let y = if st == St::Brick { 1.1 } else { 0.95 }; band(g, side, x0, x1, 0.0, 0.17, t, 0.026, 0.01, ops, gap, q); band(g, side, x0, x1, y - 0.03, y + 0.05, t, 0.034, if ops.len() > 1 { 0.0 } else { 0.01 }, ops, gap, q); band(g, side, x0, x1, 3.64, 3.75, t, 0.045, 0.016, ops, 0.0, cove(q));
            if g.lod == 0 { wainscot(g, p, x0, x1, ops, side, t, 0.17, y - 0.03, gap) } }
        St::Modern => band(g, side, x0, x1, 0.0, 0.08, t, 0.014, 0.004, ops, gap, q),
        St::Barn => { for y in [0.0, 1.0, 2.62] { let y1 = y + 0.14; band(g, side, x0, x1, y, y1, t, 0.05, 0.012, ops, gap, q) } let n = ((x1 - x0) / 2.5).round() as i32; for i in 0..n { let x = x0 + (i as f32 + 0.5) * 2.5; if ops.iter().all(|o| x + 0.1 < o.r.x0 - gap || x - 0.1 > o.r.x1 + gap) { tb(g, side, rect(x - 0.08, x + 0.08, 0.0, 3.75), t, 0.09, 0.014, NY | PY, q) } } }
        St::Industrial => { if ext { for y in [1.45, 3.15] { band(g, side, x0, x1, y, y + 0.1, t, 0.06, 0.008, ops, gap, p.beam) } } band(g, side, x0, x1, 0.9, 0.97, t, 0.03, 0.008, ops, gap, q) }
        St::Cabin => { band(g, side, x0, x1, 0.0, 0.18, t, 0.034, 0.014, ops, gap, q); band(g, side, x0, x1, 3.55, 3.75, t, 0.045, 0.014, ops, 0.0, cove(q)) }
    }
}
/// Interior partition, finished on both faces.
pub fn partition(st: St, lod: u8, door: bool) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let ops: Vec<Op> = if door { vec![DOOR] } else { vec![] }; let holes: Vec<Rect> = ops.iter().map(|o| o.r).collect(); let (x0, x1) = (-2.5, 2.5);
    for s in [-1.0, 1.0] { let inn = if matches!(st, St::Suburb | St::Brick) { let y = if st == St::Brick { 1.1 } else { 0.95 }; vec![seg(0.0, 0.0, y, 0.0, p.low_in), seg(y, 0.0, FRIEZE, 0.0, p.wall_in), seg(FRIEZE, 0.0, HI, 0.0, p.ceil.mat(Mat::Plaster))] } else { flat(0.0, HI, p.wall_in) }; g.sheet(&Sheet { side: s, off: TI, along_y: true, segs: &inn, c0: x0, c1: x1, holes: &holes, cw: 0.12, clip: None, fit: vec2(5.0, H) }); if lod == 0 { interior_trim(&mut g, st, &p, x0, x1, &ops, s, TI, false) } for o in &ops { casing_int(&mut g, o, &p, s, TI) } }
    for (x, n) in [(x0, -1.0), (x1, 1.0)] { g.quad([vec3(x, 0.0, -TI), vec3(x, HI, -TI), vec3(x, HI, TI), vec3(x, 0.0, TI)], Vec3::X * n, p.raw) } g.quad([vec3(x0, HI, -TI), vec3(x1, HI, -TI), vec3(x1, HI, TI), vec3(x0, HI, TI)], Vec3::Y, p.raw); for o in &ops { reveals(&mut g, o, TI, p.trim_in) }
    if lod < 2 { let oc = occluder(-7.0, 7.0, -4.0, 4.0, 0.0).with(occluder(-7.0, 7.0, -4.0, 4.0, 3.75)); let mut m = g.bake(0.8, &oc); even_seams(&mut m, TI); m } else { g.m }
}
/// Baked shade of the room side along both ends of a panel: the same on every panel. A window panel has points right under the rail there and a door panel has none, which showed as a hard edge between the two.
pub(super) fn even_seams(m: &mut MeshData, t: f32) {
    for v in &mut m.verts { if v.pos[0].abs() > 2.49 && (v.pos[2].abs() - t).abs() < 0.004 && v.nrm[2].unsigned_abs() > 118 && !(t == T && v.pos[2] < 0.0) { v.col[3] = if v.pos[1] < 0.02 || v.pos[1] > 3.7 { 205 } else { 238 } } }
}
/// The same for the outside of flat panels (brick, plaster). Boards, logs and ribs have the same rows on every panel and need nothing.
pub(super) fn even_front(m: &mut MeshData) {
    let ao = |y: f32| if y < 0.2 { 200.0 } else if y < 3.6 { 250.0 } else { 216.0 };
    for v in &mut m.verts { if v.pos[0].abs() > 2.49 && (v.pos[2] + T).abs() < 0.004 && v.nrm[2].unsigned_abs() > 118 { let (a, b, f) = edge_mix(v.pos[1]); v.col[3] = (ao(a) + (ao(b) - ao(a)) * f) as u8 } }
}
/// 0.35 m corner post, identical on all four faces so its rotation never matters.
pub fn corner(st: St, lod: u8) -> MeshData { post(st, lod, Post::Full) }
#[derive(Clone, Copy, PartialEq)]
pub enum Post { Full, /// outside corner that never reaches into the room (yaw 0: exterior toward -X and -Z)
    Ell, /// flat pilaster on the outside of a straight wall
    Half }
pub fn post(st: St, lod: u8, kind: Post) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let h = 0.175; let tb2 = NY | PY; let mut c = |y0: f32, y1: f32, k: f32, bev: f32, sq: u8, q: Paint| if kind == Post::Full { g.board(vec3(-h + k, y0, -h + k), vec3(h - k, y1, h - k), bev, 0, sq, q) } else { let m = -0.02; g.board(vec3(-h + k, y0, -h + k), vec3(h - k, y1, m), bev, PZ, sq, q); if kind == Post::Ell { g.board(vec3(-h + k, y0, m), vec3(m, y1, h - k), bev, PX | NZ, sq, q) } };
    match st {
        St::Suburb => { c(0.0, H, 0.0, 0.03, tb2, p.trim); if lod == 0 { c(0.0, 0.26, -0.016, 0.014, NY, p.trim); c(3.7, H, -0.016, 0.014, PY, p.trim) } }
        St::Brick => { if lod > 1 { c(0.0, H, 0.0, 0.0, tb2, p.trim) } else { for i in 0..10 { let (y, e) = (i as f32 * 0.4, if i % 2 == 0 { 0.0 } else { 0.02 }); c(y, y + 0.4, e, if e > 0.0 { 0.0 } else { 0.016 }, if i == 0 { NY } else if i == 9 { PY } else { 0 }, if i % 2 == 0 { p.trim } else { p.trim.k(0.97) }) } } }
        St::Barn => c(0.0, H, 0.0, 0.025, tb2, p.trim),
        St::Modern => c(0.0, H, 0.0, 0.02, tb2, p.trim),
        St::Industrial => { c(0.0, 0.96, -0.004, 0.04, NY, p.base); c(0.96, H, 0.0, 0.02, tb2, p.trim) }
        St::Cabin => { let n = 12; let d = H / n as f32; if lod > 1 { c(0.0, H, 0.0, 0.0, tb2, p.ext) } else { for i in 0..n { let y = i as f32 * d; c(y, y + d, if i % 2 == 0 { 0.0 } else { 0.022 }, 0.03, if i == 0 { NY } else if i == n - 1 { PY } else { 0 }, if i % 2 == 0 { p.raw } else { p.ext.k(0.92) }) } } }
    }
    if lod < 2 && matches!(st, St::Brick | St::Cabin) { g.bake(0.2, &MeshData::new()) } else { g.m }
}
/// Re-entrant corner: closes the notch on the ROOM side where two walls turn into the house (yaw 0: exterior toward -X and -Z, the walls run off to -X and -Z).
pub fn corner_re(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let o = T + 0.014; let q = if matches!(st, St::Barn | St::Cabin | St::Industrial) { p.beam } else { p.trim_in }; g.board(vec3(0.0, 0.0, 0.0), vec3(o, HI - 0.25, o), 0.012, NX | NZ | NY | PY, 0, q);
    let k = 0.05; g.board(vec3(-T - k, 0.0, -T - k), vec3(-T, H, -T), 0.012, PX | PZ | NY | PY, 0, if st == St::Cabin { p.raw } else { p.trim }); g.m
}
/// How far the parapet's crown stands out from the wall.
pub fn cornice(st: St) -> f32 { match st { St::Brick => 0.34, St::Suburb => 0.28, St::Industrial => 0.2, _ => 0.16 } }
/// Closes the outer notch where two parapets meet: a crown block as deep as the cornice.
pub fn parapet_corner(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (h, c) = (0.175, T + cornice(st) + 0.02); let q = if st == St::Cabin { p.ext } else { p.trim }; g.board(vec3(-h, 0.0, -h), vec3(h, 0.56, h), 0.02, NY | PY, 0, q); let m = (h + c) * 0.5; g.board(vec3(-m, 0.44, -m), vec3(m, 0.56, m), 0.015, PY, 0, p.trim); g.board(vec3(-c, 0.56, -c), vec3(c, 0.93, c), 0.028, 0, 0, p.trim); g.board(vec3(-c + 0.09, 0.93, -c + 0.09), vec3(c - 0.09, 1.02, c - 0.09), 0.025, NY, 0, p.trim); g.m
}
/// Low wall on top of the storey: stands on the wall line, 0.9 m high, coping included.
pub fn parapet(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (x0, x1, h) = (-2.5, 2.5, 0.78); let fit = vec2(5.0, H); let mut e = cladding(&p, lod, x0, x1); if e.0 { e.1.retain_mut(|s| { if s.t0 >= h - 1e-4 { return false } if s.t1 > h { let f = (h - s.t0) / (s.t1 - s.t0); s.d1 = s.d0 + (s.d1 - s.d0) * f; s.t1 = h } true }) }
    let (c0, c1) = if e.0 { (x0, x1) } else { (0.0, h) }; g.sheet(&Sheet { side: -1.0, off: T, along_y: e.0, segs: &e.1, c0, c1, holes: &[], cw: 0.0, clip: None, fit }); let mut inner = p.far; inner.h = p.ext.h; g.sheet(&Sheet { side: 1.0, off: T, along_y: true, segs: &flat(0.0, h, inner.k(0.96)), c0: x0, c1: x1, holes: &[], cw: 0.0, clip: None, fit });
    for (x, n) in [(x0, -1.0), (x1, 1.0)] { g.quad([vec3(x, 0.0, -T), vec3(x, h, -T), vec3(x, h, T), vec3(x, 0.0, T)], Vec3::X * n, p.raw) }
    // crown: separate stone blocks (or metal caps) with deep chamfers over a bed course; shops and houses carry it on brackets
    let (dep, q) = (cornice(st), p.trim); g.board(vec3(x0, h, -T), vec3(x1, 0.9, T + 0.05), 0.018, NZ, NX | PX, q); let n = if lod == 0 { if st == St::Modern { 2 } else { 4 } } else { 1 }; let w = 5.0 / n as f32;
    for i in 0..n { let x = x0 + i as f32 * w; g.board(vec3(x, 0.58, -T - dep), vec3(x + w, 0.9, -T), 0.026, PZ, 0, q.k(if i % 2 == 0 { 1.0 } else { 0.965 })) }
    if lod < 2 { g.board(vec3(x0, 0.47, -T - dep * 0.55), vec3(x1, 0.58, -T), 0.016, PZ | PY, NX | PX, q.k(0.96));
        if matches!(st, St::Brick | St::Suburb) { let d = dep * 0.86; let prof = [vec2(0.58, -T), vec2(0.2, -T), vec2(0.26, -T - d * 0.22), vec2(0.36, -T - d * 0.4), vec2(0.47, -T - d * 0.92), vec2(0.58, -T - d)]; for i in 0..8 { let x = x0 + (i as f32 + 0.5) * 0.625; g.sweep_x(&prof, x - 0.11, x + 0.11, q, false) } band(&mut g, -1.0, x0, x1, 0.08, 0.17, T, 0.045, 0.012, &[], 0.0, if st == St::Brick { p.accent } else { q }) }
        if st == St::Barn { band(&mut g, -1.0, x0, x1, 0.0, 0.14, T, 0.034, 0.012, &[], 0.0, q) } }
    if lod < 2 { g.bake(0.5, &MeshData::new()) } else { g.m }
}

/// Plain 2.5 m high wall that closes the tall side of a lean-to under `roof_slope`.
pub fn low(st: St, lod: u8) -> MeshData {
    let p = pal(st); let mut g = G::new(lod); let (x0, x1, h) = (-2.5, 2.5, 2.5); let fit = vec2(5.0, H); let (ay, segs) = cladding(&p, lod, x0, x1); let clip = Some((Vec2::Y, h + 0.03)); let (c0, c1) = if ay { (x0, x1) } else { (0.0, H) };
    g.sheet(&Sheet { side: -1.0, off: T, along_y: ay, segs: &segs, c0, c1, holes: &[], cw: 0.0, clip, fit }); g.sheet(&Sheet { side: 1.0, off: T, along_y: true, segs: &flat(0.0, h, p.wall_in), c0: x0, c1: x1, holes: &[], cw: 0.0, clip: None, fit });
    for (x, n) in [(x0, -1.0), (x1, 1.0)] { g.quad([vec3(x, 0.0, -T), vec3(x, h, -T), vec3(x, h, T), vec3(x, 0.0, T)], Vec3::X * n, p.raw) } g.quad([vec3(x0, h, -T), vec3(x1, h, -T), vec3(x1, h, T), vec3(x0, h, T)], Vec3::Y, p.raw); if lod < 2 { g.bake(0.6, &MeshData::new()) } else { g.m }
}

/// Exact boxes around the openings.
pub fn wall_shapes(x0: f32, x1: f32, h: f32, t: f32, ops: &[Op]) -> Vec<Shape> {
    let mut o = vec![]; let mut b = |r: Rect| if r.w() > 1e-3 && r.y1 - r.y0 > 1e-3 { o.push(Shape::boxy(vec3(r.cx(), (r.y0 + r.y1) * 0.5, 0.0), vec3(r.w(), r.y1 - r.y0, t * 2.0))) }; let mut at = x0; let mut r: Vec<Rect> = ops.iter().map(|o| o.r).collect(); r.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    for q in r { b(rect(at, q.x0, 0.0, h)); b(rect(q.x0, q.x1, 0.0, q.y0)); b(rect(q.x0, q.x1, q.y1, h)); at = q.x1 } b(rect(at, x1, 0.0, h)); o
}
/// Columns under the slope; the steps stay inside the roof thickness.
pub fn gable_shapes(rise: f32) -> Vec<Shape> { let n = 10; let w = 5.0 / n as f32; (0..n).map(|i| { let x = -2.5 + (i as f32 + 0.5) * w; let h = 1.25 + 0.5 * rise * x; Shape::boxy(vec3(x, h * 0.5, 0.0), vec3(w, h, T * 2.0)) }).collect() }
