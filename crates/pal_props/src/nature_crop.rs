//! Standing crops tall enough to hide in: `crop_<kind>_a` (4 x 4 m) and `crop_<kind>_s` (2 x 2 m), rows along Z, y = 0 at the ground, never solid.
//! Patches tile in every direction and after a half turn: rows sit symmetric about x = 0, half a row from the edge, and no lean is baked in.
//! Near: cut-out curtains along each row hide people, ears / leaves / heads on top are real triangles. Middle and far: a closed ridged canopy sheet,
//! so a field reads solid from the glider and never blinks out. Everything uses cut-out materials (drawn two-sided), solid parts sample the opaque middle of the leaf card.
use super::{util::*, Entry};
use glam::*;
use pal_core::{math::*, mesh::*, Mat};
use std::f32::consts::TAU;

/// One kind. `h` full height, `rows` per 2 m, `curtain` = height of the leafy mass, `body` its root and tip colour, `sheet` valley and ridge colour of the canopy.
#[derive(Clone, Copy)]
struct Crop { seed: u64, h: f32, rows: usize, curtain: f32, body: [Rgb; 2], sheet: [Rgb; 2], wind: f32, near: fn(&mut Patch, Vec3), step: f32, scatter: f32, dist: [f32; 3] }
struct Patch { m: MeshData, r: Rng, k: Crop, lod: usize }

/// Lowest point of the canopy sheet as a share of crop height. A fairness rule, not a look: a crouching player (1.25 m) in 1.4 m wheat must stay hidden at every distance.
const COVER: f32 = 0.90;
const OPAQUE: Vec2 = vec2(0.49, 0.45);
impl Patch {
    fn v(&mut self, p: Vec3, n: Vec3, uv: Vec2, mat: Mat, c: Rgb) -> u32 {
        let t = saturate(p.y / self.k.h); let mut v = Vertex::new(p, n.normalize_or(Vec3::Y), uv); v.mat = mat as u8; v.col = [c[0], c[1], c[2], (255.0 * lerp(0.46, 1.0, t.sqrt())) as u8]; v.wind = (self.k.wind * t) as u8; self.m.verts.push(v); self.m.verts.len() as u32 - 1
    }
    fn solid(&mut self, p: Vec3, n: Vec3, c: Rgb) -> u32 { let uv = OPAQUE + vec2(p.x + p.z, p.y).fract() * 0.05; self.v(p, n, uv, Mat::Leaves, c) }
    /// Pointed blade: root, widest line at `mid`, tip. Two triangles.
    fn kite(&mut self, a: Vec3, mid: Vec3, tip: Vec3, side: Vec3, hw: f32, c: [Rgb; 3]) {
        let n = Vec3::Y * 0.9 + (tip - a).with_y(0.0).normalize_or_zero() * 0.35; let i = [self.solid(a, n, c[0]), self.solid(mid - side * hw, n - side * 0.3, c[1]), self.solid(mid + side * hw, n + side * 0.3, c[1]), self.solid(tip, n, c[2])];
        self.m.idx.extend([i[0], i[2], i[1], i[1], i[2], i[3]]);
    }
    /// Long leaf arching over: root, two widths, tip. Four triangles.
    fn arch(&mut self, o: Vec3, d: Vec3, l: f32, rise: f32, hw: f32, c: [Rgb; 3]) {
        let s = d.cross(Vec3::Y); let at = |t: f32| o + d * l * t + Vec3::Y * l * rise * (t * 2.6 - t * t * 2.9); let n = Vec3::Y * 0.9 + d * 0.3; let (a, b, e) = (at(0.30), at(0.68), at(1.0));
        let i = [self.solid(o, n, c[0]), self.solid(a - s * hw, n - s * 0.4, c[1]), self.solid(a + s * hw, n + s * 0.4, c[1]), self.solid(b - s * hw * 0.8, n - s * 0.4, c[1]), self.solid(b + s * hw * 0.8, n + s * 0.4, c[2]), self.solid(e, n, c[2])]; self.m.idx.extend([i[0], i[2], i[1], i[1], i[2], i[4], i[1], i[4], i[3], i[3], i[4], i[5]]);
    }
    fn sliver(&mut self, a: Vec3, tip: Vec3, side: Vec3, hw: f32, c: [Rgb; 2]) { let i = [self.solid(a - side * hw, Vec3::Y, c[0]), self.solid(a + side * hw, Vec3::Y, c[0]), self.solid(tip, Vec3::Y, c[1])]; self.m.idx.extend(i) }
    /// Upright cut-out bunch of blades, `d` = horizontal direction of its width.
    fn card(&mut self, p: Vec3, d: Vec3, hw: f32, h: f32, lean: Vec3, c: [Rgb; 2]) {
        let f = d.cross(Vec3::Y); let i: Vec<u32> = [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(s, t)| self.v(p + d * *s * hw + (Vec3::Y * h + lean) * *t, Vec3::Y * 0.9 + f * 0.25 + d * *s * 0.2, vec2(s * 0.5 + 0.5, 1.0 - t), Mat::Fern, if *t > 0.5 { c[1] } else { c[0] })).collect(); self.m.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }
    fn any(&mut self) -> Vec3 { hdir(self.r.f() * TAU) }
}

/// Closed canopy: `n` ridges along Z between valley and ridge height, leaf texture on top, every point a little higher, lower, lighter or darker so that it never looks extruded;
/// cut into `cuts` pieces along the rows, with skirts to the ground when `walls`.
fn sheet(p: &mut Patch, half: f32, n: usize, cuts: usize, lo: f32, hi: f32, walls: bool) {
    let w = half * 2.0 / n as f32; let [cl, ch] = p.k.sheet; let b = p.m.verts.len() as u32; let cols = n as u32 * 2 + 1;
    for z in 0..=cuts { for i in 0..cols { let top = i % 2 == 1; let edge = i == 0 || i == cols - 1; let e = p.r.range(-1.0, 1.0); let y = if top { hi + (hi - lo) * 0.5 * e } else { lo }; let c = mul_rgb(if top { ch } else { cl }, 1.0 + 0.10 * if edge { 0.0 } else { p.r.range(-1.0, 1.0) });
        let q = vec3(-half + i as f32 * w * 0.5 + if top { p.r.range(-0.12, 0.12) * w } else { 0.0 }, y, half - z as f32 * half * 2.0 / cuts as f32); let uv = vec2(0.22 + 0.54 * if (i / 2) % 2 == 0 { (i % 2) as f32 } else { 1.0 - (i % 2) as f32 }, 0.20 + 0.52 * (z % 2) as f32); let nn = Vec3::Y * 0.9 + Vec3::X * if top { 0.35 * e } else { 0.0 } + Vec3::Z * 0.3 * p.r.range(-1.0, 1.0); p.v(q, nn, uv, Mat::Leaves, c); } }
    for z in 0..cuts as u32 { for i in 0..cols - 1 { let a = b + z * cols + i; p.m.idx.extend([a, a + 1, a + cols + 1, a, a + cols + 1, a + cols]) } }
    if walls { let root = mul_rgb(p.k.body[0], 0.9); for (a, b) in [(vec2(-1.0, 1.0), vec2(1.0, 1.0)), (vec2(1.0, 1.0), vec2(1.0, -1.0)), (vec2(1.0, -1.0), vec2(-1.0, -1.0)), (vec2(-1.0, -1.0), vec2(-1.0, 1.0))] { let (a, b) = (a * half, b * half); let o = (a + b).normalize(); let n = vec3(o.x, 0.6, o.y); let i = [p.solid(vec3(a.x, 0.0, a.y), n, root), p.solid(vec3(b.x, 0.0, b.y), n, root), p.solid(vec3(b.x, lo, b.y), n, cl), p.solid(vec3(a.x, lo, a.y), n, cl)]; p.m.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]) } }
}

fn patch(k: Crop, half: f32) -> Built {
    let rows = (k.rows as f32 * half) as usize; let w = half * 2.0 / rows as f32; let x = |i: usize| -half + (i as f32 + 0.5) * w;
    let lods = (0..3).map(|lod| { let mut p = Patch { m: MeshData::new(), r: Rng::new(k.seed), k, lod };
        if lod == 2 { sheet(&mut p, half, (rows / 2).max(1), 1, k.h * COVER, k.h * 0.99, true); return (p.m, k.dist[2]) }
        // curtains: fan-shaped bunches overlapping by half, turned a little left and right of the row so that looking along it is blocked too
        let gap = [0.34, 1.0][lod]; let n = (half * 2.0 / gap).round().max(1.0) as usize; for i in 0..rows { for j in 0..n { let z = -half + (j as f32 + 0.5 + p.r.range(-0.2, 0.2)) * half * 2.0 / n as f32; let turn = if (i + j) % 2 == 0 { 0.45 } else { -0.45 } + p.r.range(-0.2, 0.2); let d = vec3(turn.sin(), 0.0, turn.cos()); let h = k.curtain * p.r.range(0.88, 1.06); let lean = p.any() * 0.06 * h; let t = p.r.range(0.92, 1.05); let c = k.body.map(|c| mul_rgb(c, t)); let at = vec3(x(i) + (if j % 2 == 0 { 0.2 } else { -0.2 } + p.r.range(-0.08, 0.08)) * w, 0.0, z); p.card(at, d, [0.50, 0.86][lod], h, lean, c) } }
        if lod == 1 { sheet(&mut p, half, rows, half as usize, k.h * COVER, k.h * 0.98, false) }
        let step = k.step * [1.0, 3.6][lod]; let n = (half * 2.0 / step).round().max(1.0) as usize; for i in 0..rows { for j in 0..n { let q = vec3(x(i) + p.r.range(-1.0, 1.0) * k.scatter * w, 0.0, -half + (j as f32 + 0.5 + p.r.range(-0.4, 0.4)) * half * 2.0 / n as f32); (k.near)(&mut p, q) } }
        (p.m, k.dist[lod]) }).collect();
    Built { lods, shapes: vec![] }
}

// ---------- the plants on top of the curtains (lod 1 keeps only the part that shows from above) ----------

/// Straw with a small nodding ear: a slim blade and a second narrow one across it, dark where it sits on the straw, light at the tip, every ear in its own tone.
/// `long` = ear length, `fat` = its half width; `up` keeps the tips as high as before the ears became small (the crop's height is read by the fade and by `CropMap`).
fn ear(p: &mut Patch, q: Vec3, long: f32, fat: f32, up: f32, c: [Rgb; 4]) {
    let d = p.any(); let s = hdir(p.r.f() * TAU); let y = p.k.h * p.r.range(0.88, 1.0) + up - long * 0.42; let g = if p.lod == 0 { 1.0 } else { 2.0 }; let neck = q + Vec3::Y * y + d * 0.06; let tip = neck + d * long * 0.55 + Vec3::Y * long * p.r.range(0.25, 0.75); let t = p.r.range(0.82, 1.08); let c = c.map(|c| mul_rgb(c, t));
    p.kite(neck - Vec3::Y * 0.01, neck.lerp(tip, 0.42) + Vec3::Y * long * 0.06, tip, s, fat * g, [c[1], c[2], c[3]]);
    if p.lod == 0 { /* widest at the ear, so no ear floats */ p.sliver(neck, q, s, 0.005, [c[1], c[0]]); p.sliver(neck, tip, s.cross((tip - neck).normalize_or(Vec3::Y)), fat * 0.9, [c[1], c[3]]) }
}
fn wheat(p: &mut Patch, q: Vec3) { ear(p, q, 0.13, 0.009, 0.036, [[168, 138, 62], [146, 104, 46], [204, 154, 68], [236, 190, 98]]) }
fn barley(p: &mut Patch, q: Vec3) { ear(p, q, 0.15, 0.009, 0.056, [[176, 160, 92], [160, 138, 80], [212, 190, 118], [242, 224, 160]]) }
/// Tall green stem, broad arching leaves in two ranks, a cob and a pale tassel.
fn maize(p: &mut Patch, q: Vec3) {
    let h = p.k.h * p.r.range(0.84, 0.95); let a0 = p.r.f() * TAU; let t = p.r.range(0.92, 1.06); let c = [[62, 104, 50], [92, 146, 54], [150, 186, 78]].map(|c| mul_rgb(c, t)); let n = if p.lod == 0 { 6 } else { 2 };
    if p.lod == 0 { let s = hdir(a0); p.kite(q, q + Vec3::Y * h * 0.4, q + Vec3::Y * h, s, 0.026, [[96, 116, 60], [118, 146, 66], [160, 176, 92]]); let y = h * 0.52; let d = hdir(a0 + 0.8); p.kite(q + Vec3::Y * y, q + Vec3::Y * (y + 0.14) + d * 0.07, q + Vec3::Y * (y + 0.30) + d * 0.10, d.cross(Vec3::Y), 0.045, [[120, 150, 70], [196, 190, 98], [214, 166, 96]]) }
    for i in 0..n { let f = if p.lod == 0 { i as f32 / (n - 1) as f32 } else { 0.75 + 0.25 * i as f32 }; let d = hdir(a0 + (i % 2) as f32 * 3.14 + p.r.range(-0.45, 0.45)); let l = p.r.range(0.66, 0.86) * (1.0 - 0.35 * (f - 0.45).abs() * 2.0); let o = q + Vec3::Y * h * lerp(0.20, 0.86, f);
        if p.lod == 0 { let up = p.r.range(0.45, 0.75); p.arch(o, d, l, up, 0.052, c) } else { p.kite(o, o + d * l * 0.48 + Vec3::Y * l * 0.36, o + d * l, d.cross(Vec3::Y), 0.13, c) } }
    let top = q + Vec3::Y * h; for i in 0..if p.lod == 0 { 2 } else { 1 } { let s = hdir(a0 + 1.2 + i as f32 * 2.0); p.kite(top - Vec3::Y * 0.04, top + Vec3::Y * 0.10 + s * 0.02, top + Vec3::Y * (p.k.h - h).max(0.12) + s * 0.09, s.cross(Vec3::Y), if p.lod == 0 { 0.022 } else { 0.09 }, [[176, 170, 96], [216, 184, 104], [238, 206, 132]]) }
}
/// Heart leaves and one big tilted head: ring of petals around a dark seed disc.
fn sunflower(p: &mut Patch, q: Vec3) {
    let h = p.k.h * p.r.range(0.82, 0.96); let a = p.r.range(-0.6, 0.6); let up = (hdir(a) * 0.62 + Vec3::Y * 0.78).normalize(); let c = q + Vec3::Y * h; let rad = p.r.range(0.17, 0.225); let x = up.any_orthonormal_vector(); let y = up.cross(x); let n = if p.lod == 0 { 8 } else { 4 };
    if p.lod == 0 { p.kite(q, q + Vec3::Y * h * 0.5, c, hdir(a + 1.6), 0.022, [[92, 116, 60], [116, 146, 66], [136, 160, 74]]); for i in 0..4 { let d = hdir(a + i as f32 * 2.4 + p.r.range(-0.3, 0.3)); let l = p.r.range(0.30, 0.42); let o = q + Vec3::Y * h * lerp(0.25, 0.86, i as f32 / 3.0); p.arch(o, d, l, 0.45, 0.10, [[72, 110, 52], [98, 146, 58], [140, 176, 76]]) } }
    let mid = p.solid(c, up, [252, 196, 60]); let ring: Vec<u32> = (0..n * 2).map(|i| { let t = i as f32 / (n * 2) as f32 * TAU; let r = rad * if i % 2 == 0 { 1.0 } else { 0.66 }; p.solid(c + (x * t.cos() + y * t.sin()) * r - up * 0.02, up, if i % 2 == 0 { [255, 218, 74] } else { [244, 176, 48] }) }).collect(); for i in 0..n * 2 { p.m.idx.extend([mid, ring[i], ring[(i + 1) % (n * 2)]]) }
    if p.lod == 0 { let o = p.solid(c + up * 0.045, up, [120, 78, 48]); let e: Vec<u32> = (0..5).map(|i| { let t = i as f32 / 5.0 * TAU; p.solid(c + (x * t.cos() + y * t.sin()) * rad * 0.52 + up * 0.012, up, [88, 56, 40]) }).collect(); for i in 0..5 { p.m.idx.extend([o, e[i], e[(i + 1) % 5]]) } }
}
fn reed(p: &mut Patch, q: Vec3) { let h = p.k.h * p.r.range(0.72, 0.92); let d = p.any(); let s = hdir(p.r.f() * TAU); let top = q + Vec3::Y * h + d * 0.10; if p.lod == 0 { p.sliver(q, top, s, 0.018, [[122, 132, 72], [186, 176, 104]]) } p.kite(top - Vec3::Y * 0.05, top + d * 0.05 + Vec3::Y * 0.12, top + d * 0.15 + Vec3::Y * 0.27, s, if p.lod == 0 { 0.030 } else { 0.08 }, [[136, 98, 72], [178, 132, 96], [220, 184, 140]]) }
fn lavender(p: &mut Patch, q: Vec3) { let d = p.any(); let h = p.k.h * p.r.range(0.78, 1.0); let s = hdir(p.r.f() * TAU); let o = q + d * 0.05 + Vec3::Y * h * 0.5; let tip = q + d * 0.16 + Vec3::Y * h; let t = p.r.range(0.9, 1.08); p.kite(o, o.lerp(tip, 0.45), tip, s, if p.lod == 0 { 0.032 } else { 0.075 }, [[108, 100, 132], [122, 76, 196], [164, 114, 228]].map(|c| mul_rgb(c, t))) }
fn poppy(p: &mut Patch, q: Vec3) {
    let d = p.any(); let h = p.k.h * p.r.range(0.74, 0.98); let c = q + Vec3::Y * h + d * 0.05; let up = (Vec3::Y + d * 0.5).normalize(); let x = up.any_orthonormal_vector(); let y = up.cross(x); let r = p.r.range(0.060, 0.085) * if p.lod == 0 { 1.0 } else { 2.0 }; if p.lod == 0 { p.sliver(q, c, x, 0.010, [[84, 122, 58], [128, 156, 76]]) }
    let mid = p.solid(c - up * r * 0.35, up, [92, 44, 52]); let e: Vec<u32> = (0..4).map(|i| { let t = i as f32 / 4.0 * TAU; p.solid(c + (x * t.cos() + y * t.sin()) * r, up, if i % 2 == 0 { [238, 78, 56] } else { [214, 54, 48] }) }).collect(); for i in 0..4 { p.m.idx.extend([mid, e[i], e[(i + 1) % 4]]) }
}
fn stubble(p: &mut Patch, q: Vec3) { let d = p.any(); let s = hdir(p.r.f() * TAU); let h = p.k.h * p.r.range(0.6, 1.0); p.sliver(q, q + Vec3::Y * h + d * 0.04, s, if p.lod == 0 { 0.018 } else { 0.05 }, [[172, 138, 82], [240, 212, 142]]) }

const WHEAT: Crop = Crop { seed: 701, h: 1.2, rows: 4, curtain: 1.18, body: [[150, 122, 58], [226, 180, 84]], sheet: [[176, 138, 60], [236, 192, 92]], wind: 120.0, near: wheat, step: 0.34, scatter: 0.42, dist: [28.0, 75.0, 1100.0] };
const BARLEY: Crop = Crop { seed: 709, h: 1.0, curtain: 0.99, body: [[160, 146, 82], [224, 208, 134]], sheet: [[184, 166, 96], [234, 218, 146]], near: barley, ..WHEAT };
const MAIZE: Crop = Crop { seed: 719, h: 2.2, rows: 3, curtain: 2.12, body: [[56, 92, 48], [98, 150, 58]], sheet: [[70, 112, 50], [122, 164, 66]], wind: 130.0, near: maize, step: 0.66, scatter: 0.12, dist: [30.0, 80.0, 1100.0] };
const SUNFLOWER: Crop = Crop { seed: 727, h: 1.9, rows: 3, curtain: 1.72, body: [[58, 92, 48], [104, 148, 60]], sheet: [[86, 118, 52], [206, 178, 62]], wind: 110.0, near: sunflower, step: 0.80, scatter: 0.12, dist: [30.0, 80.0, 1100.0] };
const REED: Crop = Crop { seed: 733, h: 2.0, rows: 4, curtain: 1.95, body: [[96, 112, 62], [176, 182, 100]], sheet: [[122, 128, 70], [182, 172, 104]], wind: 150.0, near: reed, step: 0.36, scatter: 0.5, dist: [28.0, 75.0, 1100.0] };
const LAVENDER: Crop = Crop { seed: 739, h: 0.6, rows: 2, curtain: 0.36, body: [[84, 104, 84], [134, 144, 128]], sheet: [[96, 98, 104], [128, 82, 200]], wind: 60.0, near: lavender, step: 0.060, scatter: 0.26, dist: [24.0, 65.0, 1100.0] };
const POPPY: Crop = Crop { seed: 743, h: 0.6, rows: 4, curtain: 0.42, body: [[74, 108, 54], [134, 164, 74]], sheet: [[88, 118, 56], [150, 140, 68]], wind: 90.0, near: poppy, step: 0.26, scatter: 0.5, dist: [24.0, 65.0, 1100.0] };
const STUBBLE: Crop = Crop { seed: 751, h: 0.2, rows: 4, curtain: 0.15, body: [[160, 128, 78], [222, 190, 122]], sheet: [[176, 142, 88], [220, 188, 120]], wind: 10.0, near: stubble, step: 0.09, scatter: 0.2, dist: [20.0, 50.0, 1100.0] };

pub fn entries() -> Vec<Entry> { vec![
    ("crop_wheat_a", || patch(WHEAT, 2.0)), ("crop_wheat_s", || patch(WHEAT, 1.0)), ("crop_maize_a", || patch(MAIZE, 2.0)), ("crop_maize_s", || patch(MAIZE, 1.0)),
    ("crop_sunflower_a", || patch(SUNFLOWER, 2.0)), ("crop_sunflower_s", || patch(SUNFLOWER, 1.0)), ("crop_barley_a", || patch(BARLEY, 2.0)), ("crop_barley_s", || patch(BARLEY, 1.0)),
    ("crop_reed_a", || patch(REED, 2.0)), ("crop_reed_s", || patch(REED, 1.0)), ("crop_lavender_a", || patch(LAVENDER, 2.0)), ("crop_lavender_s", || patch(LAVENDER, 1.0)),
    ("crop_poppy_a", || patch(POPPY, 2.0)), ("crop_poppy_s", || patch(POPPY, 1.0)), ("crop_stubble_a", || patch(STUBBLE, 2.0)), ("crop_stubble_s", || patch(STUBBLE, 1.0))] }

#[cfg(test)]
mod t {
    use super::*;
    /// Budgets per 4 m patch, no colliders, height as World scales it, and nothing that would show a seam: foliage may overhang the edge a little, never by half a row or more.
    #[test]
    fn crops() {
        for (n, f) in entries() { let b = f(); let tr: Vec<usize> = b.lods.iter().map(|l| l.0.tris()).collect(); let big = n.ends_with("_a"); println!("{n} {tr:?}, {} m high", b.lods[0].0.verts.iter().map(|v| v.p().y).fold(0.0, f32::max));
            assert!(b.shapes.is_empty() && tr.len() == 3 && b.lods[2].1 >= 900.0); assert!(tr[0] <= if big { 1350 } else { 420 } && tr[1] <= if big { 300 } else { 80 } && tr[2] <= 24 && tr[2] < tr[1] && tr[1] < tr[0], "{n} {tr:?}");
            let full = match n.split('_').nth(1).unwrap() { "wheat" => 1.2, "maize" => 2.2, "sunflower" => 1.9, "barley" => 1.0, "reed" => 2.0, "lavender" | "poppy" => 0.6, _ => 0.2f32 }; let half = if big { 2.0 } else { 1.0 };
            let top = b.lods[0].0.verts.iter().map(|v| v.p().y).fold(0.0, f32::max); assert!((top / full - 1.0).abs() < 0.16, "{n} is {top} m tall, not {full}"); let lo = b.lods[2].0.verts.iter().map(|v| v.p().y).filter(|y| *y > 0.0).fold(f32::MAX, f32::min); assert!(lo >= full * COVER - 1e-3, "{n}: far canopy drops to {lo}, players would stick out");
            for (m, _) in &b.lods { assert!(m.verts.iter().all(|v| v.p().is_finite() && v.p().y >= -0.01 && v.p().x.abs().max(v.p().z.abs()) < half + 0.75), "{n} bounds") } }
    }
}
