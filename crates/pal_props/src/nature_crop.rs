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
struct Crop { seed: u64, h: f32, rows: usize, curtain: f32, body: [Rgb; 2], sheet: [Rgb; 2], wind: f32, near: fn(&mut Patch, Vec3), step: f32, scatter: f32, dist: [f32; 3], hero: Option<fn(&mut Patch, f32)> }
impl Crop {
    /// Reeds: nobody sowed them, so tops and edges are uneven, and no field flowers grow beside them.
    fn wild(&self) -> bool { WILD_REEDS && self.scatter > 0.45 && self.h > 0.9 }
    /// The crops people hide in: closed almost to the tips, and capped at `TIP`.
    fn tall(&self) -> bool { self.h > 1.05 }
    /// The hedges of the maze (`crop_maze_*`, the one crop above 1.3 m): higher than a man, sides clipped straight, so that its paths keep their width and nobody takes it for a field.
    fn hedge(&self) -> bool { self.h > 2.0 }
    /// No tip of a tall crop is higher than this.
    fn tip(&self) -> f32 { if self.hedge() { 2.42 } else { TIP } }
    /// Lowest point of the far canopy as a share of the height.
    fn cover(&self) -> f32 { if self.tall() { 0.97 } else { COVER } }
    /// Ridge of the far canopy, likewise.
    fn ridge(&self) -> f32 { if self.tall() { 1.0 } else { 0.965 } }
    /// Where a grass card is cut at the top: its longest blades end at nine tenths and few reach so far, so tall crops leave the thin rest out and are as high as their corners say.
    fn card_top(&self) -> f32 { if self.tall() { 0.13 } else { 0.0 } }
}
struct Patch { m: MeshData, r: Rng, k: Crop, lod: usize }

/// Lowest point of the canopy sheet as a share of crop height. A fairness rule, not a look: whoever crouches (1.25 m) stays hidden at every distance, whoever stands (1.82 m) shows from the chest up.
const COVER: f32 = 0.90;
/// No tip of a tall crop is higher: World adds up to 6 % and 1.3 m is the limit on the island (Director, S15).
const TIP: f32 = 1.22;
/// Reeds in clumps of different height with a torn, sloping border (`crop_reed_e`). Off: an even top and no border strips, as before BASICS 156; every other crop stays as it is.
pub const WILD_REEDS: bool = true;
/// Torn border strips along all tall crops (`crop_<kind>_e`, near and far). Off: the meshes are not made and World then lays none, so their triangles are gone and fields end straight, as before BASICS 156.
pub const TORN_EDGES: bool = true;
pub const OPAQUE: Vec2 = vec2(0.49, 0.45);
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
        let cut = self.k.card_top(); let f = d.cross(Vec3::Y); let i: Vec<u32> = [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(s, t)| self.v(p + d * *s * hw + (Vec3::Y * h + lean) * *t, Vec3::Y * 0.9 + f * 0.25 + d * *s * 0.2, vec2(s * 0.5 + 0.5, lerp(1.0, cut, *t)), Mat::Fern, if *t > 0.5 { c[1] } else { c[0] })).collect(); self.m.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }
    /// Narrow tuft: only the clean upright blades from the middle of the fern card, no fronds. `du` = share of the card's width used.
    fn tuft(&mut self, p: Vec3, d: Vec3, hw: f32, h: f32, lean: Vec3, du: f32, c: [Rgb; 2]) {
        let cut = self.k.card_top(); let u = 0.5 - du * 0.5 + self.r.range(-0.5, 0.5) * (0.20 - du).max(0.0); let f = d.cross(Vec3::Y); let i: Vec<u32> = [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(s, t)| self.v(p + d * *s * hw + (Vec3::Y * h + lean) * *t, Vec3::Y * 0.9 + f * 0.25 + d * *s * 0.2, vec2(u + du * (s * 0.5 + 0.5), lerp(1.0, cut, *t)), Mat::Fern, if *t > 0.5 { c[1] } else { c[0] })).collect(); self.m.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }
    /// Vertex of a really solid part: no cut-out test, drawn one-sided.
    fn hard(&mut self, p: Vec3, n: Vec3, c: Rgb) -> u32 { self.v(p, n, Vec2::ZERO, Mat::Flat, c) }
    /// Thin three-sided straw through `path`, `w` = radius at the root, still 6 mm thick where it enters the ear. (Flat strips vanished edge on, and their ears floated.)
    fn stalk(&mut self, path: &[Vec3], s: Vec3, w: f32, c: [Rgb; 2]) {
        let n = path.len(); let f = s.cross(Vec3::Y).normalize_or(Vec3::Z); let mut prev: Option<[u32; 3]> = None;
        for (i, q) in path.iter().enumerate() { let t = i as f32 / (n - 1) as f32; let c = mix_rgb(c[0], c[1], t); let r = w * (1.0 - 0.42 * t); let e = [0.0f32, 1.0, 2.0].map(|k| { let a = k * TAU / 3.0; let o = s * a.cos() + f * a.sin(); self.hard(*q + o * r, o + Vec3::Y * 0.6, c) });
            if let Some(b) = prev { for i in 0..3 { let j = (i + 1) % 3; self.m.idx.extend([b[i], e[i], b[j], b[j], e[i], e[j]]) } } prev = Some(e) }
    }
    /// Long folded leaf: a pale midrib with a half on either side, rising, arching over and hanging, edges a little wavy. Cut-out material (its opaque middle), so it is seen from
    /// both sides and the renderer can thin it out right before the camera. `c` = blade root, blade, midrib.
    fn blade(&mut self, o: Vec3, d: Vec3, l: f32, rise: f32, hw: f32, c: [Rgb; 3], at_eye: f32) {
        let s = d.cross(Vec3::Y).normalize_or(Vec3::X); let twist = self.r.range(-0.35, 0.35); let at = |t: f32| o + d * l * t * (1.0 - 0.18 * t * t) + Vec3::Y * l * rise * (t * 2.5 - t * t * 3.0); let mut prev: Option<[u32; 3]> = None;
        let rings: &[(f32, f32)] = if at_eye < 0.3 { &[(0.0, 0.42), (0.30, 1.0), (0.54, 0.95), (0.79, 0.60)] } else if at_eye > 0.45 && at_eye < 0.85 { &[(0.0, 0.42), (0.20, 0.88), (0.36, 1.0), (0.50, 1.0), (0.65, 0.86), (0.82, 0.54)] } else { &[(0.0, 0.42), (0.24, 0.94), (0.43, 1.0), (0.61, 0.90), (0.81, 0.56)] };
        for (k, (t, w)) in rings.iter().enumerate() { let q = at(*t); let s = (s + Vec3::Y * twist * *t).normalize(); let hw = hw * w; let wave = self.r.range(-0.10, 0.10) * hw; let n = Vec3::Y * 0.85 + d * (0.55 * t - 0.2); let fold = Vec3::Y * hw * (0.55 - 0.35 * t); let body = mix_rgb(c[0], c[1], saturate(t * 2.5));
            let e = [self.solid(q - s * hw + fold + Vec3::Y * wave, n + s * 0.45, body), self.solid(q, n, mix_rgb(body, c[2], 0.75)), self.solid(q + s * hw + fold - Vec3::Y * wave, n - s * 0.45, body)]; if let Some(b) = prev { for i in 0..2 { self.m.idx.extend([b[i], b[i + 1], e[i + 1], b[i], e[i + 1], e[i]]) } } prev = Some(e); if k == rings.len() - 1 { let z = self.solid(at(1.0), n, mul_rgb(c[1], 1.08)); self.m.idx.extend([e[0], e[1], z, e[1], e[2], z]) } }
    }
    /// Closed spindle from `a` to `e` through rings (t, radius, colour), `n` sides, facing outwards.
    fn spindle(&mut self, a: Vec3, e: Vec3, n: usize, rings: &[(f32, f32, Rgb)], tip: Rgb) {
        let d = (e - a).normalize_or(Vec3::Y); let x = d.any_orthonormal_vector(); let y = d.cross(x); let o = self.hard(a, -d + Vec3::Y * 0.4, rings[0].2); let mut prev: Vec<u32> = vec![];
        for (k, (t, r, c)) in rings.iter().enumerate() { let ring: Vec<u32> = (0..n).map(|i| { let g = i as f32 / n as f32 * TAU; let q = x * g.cos() + y * g.sin(); self.hard(a.lerp(e, *t) + q * *r, q + Vec3::Y * 0.5, *c) }).collect(); for i in 0..n { let j = (i + 1) % n; if k == 0 { self.m.idx.extend([o, ring[j], ring[i]]) } else { self.m.idx.extend([prev[i], prev[j], ring[i], prev[j], ring[j], ring[i]]) } } prev = ring; }
        let z = self.hard(e, d + Vec3::Y * 0.3, tip); for i in 0..n { self.m.idx.extend([prev[i], prev[(i + 1) % n], z]) }
    }
    fn any(&mut self) -> Vec3 { hdir(self.r.f() * TAU) }
}

/// Closed canopy: `n` ridges along Z between valley and ridge height, leaf texture on top, every point a little higher, lower, lighter or darker so that it never looks extruded;
/// cut into `cuts` pieces along the rows, with skirts to the ground when `walls`. The outline is ragged and reaches 2 to 22 cm past the patch, so neighbours knit together instead of
/// showing a straight seam; it never dips below `lo`.
fn sheet(p: &mut Patch, half: f32, n: usize, cuts: usize, lo: f32, hi: f32, tone: f32) {
    let w = half * 2.0 / n as f32; let [cl, ch] = p.k.sheet.map(|c| mul_rgb(c, tone)); let b = p.m.verts.len() as u32; let cols = n as u32 * 2 + 1;
    for z in 0..=cuts { for i in 0..cols { let edge = i == 0 || i == cols - 1; let e = p.r.range(-1.0, 1.0); let top = i % 2 == 1; let y = if top { hi + (hi - lo) * 0.5 * e } else if edge || z == 0 || z == cuts { lo + (hi - lo) * p.r.range(0.0, 0.6) } else { lo }; let c = mul_rgb(if top { ch } else { cl }, 1.0 + 0.13 * if edge { 0.0 } else { p.r.range(-1.0, 1.0) });
        let past = |at_lo: bool, at_hi: bool, r: f32| if at_lo { -r } else if at_hi { r } else { 0.0 }; let (rx, rz) = (p.r.range(0.02, 0.22), p.r.range(0.02, 0.22));
        let q = vec3(-half + i as f32 * w * 0.5 + if top { p.r.range(-0.12, 0.12) * w } else { 0.0 } + past(i == 0, i == cols - 1, rx), y, half - z as f32 * half * 2.0 / cuts as f32 + past(z == cuts, z == 0, rz)); /* one single point in the closed middle of the leaf card: anything wider reaches its gaps, and those punch the same grid of dark holes into every patch, a woven mat from the air */ let uv = OPAQUE; let nn = Vec3::Y * 0.9 + Vec3::X * if top { 0.35 * e } else { 0.0 } + Vec3::Z * 0.3 * p.r.range(-1.0, 1.0); p.v(q, nn, uv, Mat::Leaves, c); } }
    for z in 0..cuts as u32 { for i in 0..cols - 1 { let a = b + z * cols + i; p.m.idx.extend([a, a + 1, a + cols + 1, a, a + cols + 1, a + cols]) } }
}
/// What shows under the border of a far patch: shade, and in front of it the outer row, cut out. Both stay below the canopy: inside a field they must not draw a line every 4 m.
fn skirt(p: &mut Patch, half: f32, lo: f32) {
    let root = mul_rgb(p.k.body[0], 0.52); let cl = mul_rgb(p.k.body[0], 0.95); let inn = half - 0.26; for (a, b) in [(vec2(-1.0, 1.0), vec2(1.0, 1.0)), (vec2(1.0, 1.0), vec2(1.0, -1.0)), (vec2(1.0, -1.0), vec2(-1.0, -1.0)), (vec2(-1.0, -1.0), vec2(-1.0, 1.0))] { let (oa, ob) = (a * half, b * half); let (a, b) = (a * inn, b * inn); let o = (a + b).normalize(); let n = vec3(o.x, 0.6, o.y); let i = [p.solid(vec3(a.x, 0.0, a.y), n, root), p.solid(vec3(b.x, 0.0, b.y), n, root), p.solid(vec3(b.x, lo, b.y), n, cl), p.solid(vec3(a.x, lo, a.y), n, cl)]; p.m.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
        let k = if half > 1.2 { 3 } else { 2 }; let along = vec3(ob.x - oa.x, 0.0, ob.y - oa.y).normalize(); for j in 0..k { let q = oa.lerp(ob, (j as f32 + 0.5 + p.r.range(-0.12, 0.12)) / k as f32) + o * p.r.range(0.02, 0.16); let h = lo * p.r.range(0.94, 1.08); let t = p.r.range(0.86, 1.04); let c = [mul_rgb(p.k.body[0], 0.72 * t), mul_rgb(p.k.body[1], t)]; p.card(vec3(q.x, 0.0, q.y), along, half / k as f32 * 1.25, h, vec3(o.x, 0.0, o.y) * 0.05, c) } }
}
/// Canopy seen from afar and from the air: `n` rows that run on without a break from patch to patch, no dips or overlaps at the borders. `melt` = how far furrow and ridge
/// colour flow together, `broad` = rows with a flat top and a real gap between them (lavender).
fn roof(p: &mut Patch, half: f32, n: usize, cuts: usize, lo: f32, hi: f32, c: [Rgb; 2], melt: f32, broad: bool) {
    let w = half * 2.0 / n as f32; let loose = if p.k.scatter > 0.45 && p.k.h < 0.9 { 0.30 } else { 0.05 }; let wild = if p.k.wild() { p.k.h * 0.07 } else { 0.0 }; /* reeds: nobody sowed them, their tops go up and down; only up, so that whoever hides stays hidden */ let cl = mix_rgb(c[0], c[1], if p.k.wild() { 0.85 } else { melt }); let mut col: Vec<(f32, bool)> = vec![]; for i in 0..n { let x = -half + i as f32 * w; col.push((x, false)); if broad { col.push((x + w * 0.24, true)); col.push((x + w * 0.76, true)) } else { col.push((x + w * 0.5, true)) } } col.push((half, false));
    let b = p.m.verts.len() as u32; let m = col.len() as u32; for z in 0..=cuts { let end = z == 0 || z == cuts; for (i, (x, top)) in col.iter().enumerate() { let rim = i == 0 || i as u32 == m - 1; let e = if end || rim { 0.0 } else { p.r.range(-1.0, 1.0) };
        let out = p.r.range(0.05, loose + 0.001); let q = vec3(*x + x.signum() * if rim { out } else { 0.0 }, if *top { hi + (hi - lo) * if broad { 0.12 } else { 0.3 } * e } else { lo } + if wild > 0.0 { wild * p.r.f() } else { 0.0 }, half - z as f32 * half * 2.0 / cuts as f32 + if z == 0 { out } else if z == cuts { -out } else { half * 0.2 * e }); let tone = 1.0 + if wild > 0.0 { 0.16 } else if *top { 0.10 } else { 0.05 } * e; let q = if wild > 0.0 && !end && !rim { q + vec3(p.r.range(-0.42, 0.42) * w, 0.0, p.r.range(-0.25, 0.25) * half) } else { q }; /* no sown rows */ let uv = OPAQUE; p.v(q, Vec3::Y + Vec3::X * 0.12 * e, uv, Mat::Leaves, mul_rgb(if *top { c[1] } else { cl }, tone)); } }
    for z in 0..cuts as u32 { for i in 0..m - 1 { let a = b + z * m + i; p.m.idx.extend([a, a + 1, a + m + 1, a, a + m + 1, a + m]) } }
}
/// Loose bright blots lying on a green canopy, all facing up: a poppy field from afar.
fn blots(p: &mut Patch, half: f32, n: usize, r: [f32; 2], y: [f32; 2]) {
    let g = (n as f32).sqrt().ceil(); for i in 0..n { let c = vec3((i as f32 % g + p.r.f()) / g * 2.0 - 1.0, 0.0, ((i as f32 / g).floor() + p.r.f()) / (n as f32 / g).ceil() * 2.0 - 1.0) * (half + 0.16) + Vec3::Y * p.k.h * p.r.range(y[0], y[1]); let a = p.r.f() * TAU; let r = p.r.range(r[0], r[1]); let t = p.r.range(0.82, 1.08); let col = mul_rgb(p.k.sheet[1], t);
        let e: Vec<u32> = (0..4).map(|k| { let k0 = a - k as f32 * TAU / 4.0; let l = r * p.r.range(0.65, 1.2); let dy = p.r.range(-0.04, 0.04); p.solid(c + hdir(k0) * l + Vec3::Y * dy, Vec3::Y, col) }).collect(); p.m.idx.extend([e[0], e[1], e[2], e[0], e[2], e[3]]) }
}
/// Reeds grow in clumps: middles and heights, a little under to a little over the mean (much more would show whoever crouches there).
fn clumps(p: &mut Patch, half: f32) -> Vec<(Vec3, f32)> { let n = if half > 1.2 { 6 } else { 2 }; (0..n).map(|i| { let tall = (i as f32 + 0.5) / n as f32; (vec3(p.r.range(-1.0, 1.0), 0.0, p.r.range(-1.0, 1.0)) * half, lerp(0.92, 1.08, tall)) }).collect() }
/// Height at `q` as a share of the crop's: that of the nearest clump, lower towards its rim, so that gaps open between them.
fn height(clumps: &[(Vec3, f32)], q: Vec3) -> f32 { let (d, h) = clumps.iter().map(|(c, h)| (c.distance(q), *h)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, 1.0)); h * (1.0 - 0.08 * saturate(d / 0.9)) }
fn patch(k: Crop, half: f32) -> Built {
    let rows = (k.rows as f32 * half) as usize; let w = half * 2.0 / rows as f32; let x = |i: usize| -half + (i as f32 + 0.5) * w;
    let lods = (0..3).map(|lod| { let mut p = Patch { m: MeshData::new(), r: Rng::new(k.seed), k, lod };
        let low = k.h < 0.9; // nobody hides in lavender or poppies: their canopy may be rough and deep, instead of boards laid side by side
        // the top: rows of a tall crop close to a calm surface, lavender keeps its gaps, poppies are blots on green
        let cuts = if half > 1.2 { if k.wild() { 4 } else { 3 } } else { 2 }; let melt = if k.rows == 4 { [0.62, 0.80] } else { [0.30, 0.55] }; /* cereals stand so close that their rows hardly show; maize keeps them */ let top = |p: &mut Patch, far: bool| if k.scatter > 0.4 && low { roof(p, half, if far { 2 } else { rows / 2 }, 2, k.h * 0.40, k.h * 0.56, k.body.map(|c| mix_rgb(mul_rgb(c, 0.86), k.sheet[1], 0.14)), 0.5, false); let a = half * half * 4.0; if far { blots(p, half, (a * 3.3) as usize, [0.20, 0.36], [0.62, 0.92]) } else { blots(p, half, (a * 10.0) as usize, [0.10, 0.23], [0.66, 1.0]) } }
            else if low { roof(p, half, rows, if far { 2 } else { cuts }, k.h * 0.30, k.h * 0.86, k.sheet, 0.0, true) } else if far { roof(p, half, (rows / 2).max(1), 2, k.h * (k.cover() + 0.02), k.h * k.ridge(), k.sheet, melt[1], false) } else { roof(p, half, rows, cuts, k.h * (k.cover() + 0.01), k.h * k.ridge(), k.sheet, melt[0], false) };
        if lod == 2 { top(&mut p, true); skirt(&mut p, half, k.h * if low { 0.28 } else { k.cover() });
            // reeds end in a torn line against the water, also from the air: broad bunches of very different height all over the top and a little beyond its rim
            if k.wild() { let clump = clumps(&mut p, half); let n = if half > 1.2 { 14 } else { 4 }; for _ in 0..n { let q = vec3(p.r.range(-1.0, 1.0), 0.0, p.r.range(-1.0, 1.0)) * (half + 0.12); let d = hdir(p.r.range(-1.5, 1.5)); let h = k.h * height(&clump, q) * p.r.range(0.94, 1.08); let t = p.r.range(0.80, 1.06); let lean = p.any() * 0.08 * h; let hw = p.r.range(0.20, 0.40); p.tuft(q, d, hw, h, lean, 0.42, [mul_rgb(k.body[0], t), mul_rgb(mix_rgb(k.body[1], k.sheet[1], 0.4), t)]) } }
            return (p.m, k.dist[2]) }
        // curtains: fan-shaped bunches overlapping by half, turned a little left and right of the row so that looking along it is blocked too
        let slim = lod == 0 && NEAREST && k.hero.is_some() && !low; let straw = lod == 0 && k.rows == 4 && !low; let gap = if straw && k.tall() && !k.wild() { 0.16 } else if straw { 0.10 } else if slim { 0.24 } else { [0.34, 1.0][lod] }; let n = (half * 2.0 / gap).round().max(1.0) as usize; for i in 0..rows { for j in 0..n { let z = -half + (j as f32 + 0.5 + p.r.range(-0.2, 0.2)) * half * 2.0 / n as f32; let turn = (if (i + j) % 2 == 0 { 0.45 } else { -0.45 } + p.r.range(-0.2, 0.2)) * if lod == 1 && k.scatter < 0.4 && low { 0.25 } else { 1.0 }; let d = vec3(turn.sin(), 0.0, turn.cos()); let h = k.curtain * if lod == 0 && k.tall() { p.r.range(0.96, 1.03) } else if slim && !straw { p.r.range(0.38, 0.70) } else if lod == 0 { p.r.range(0.88, 1.06) } else { k.h / k.curtain * if low { p.r.range(0.28, 0.38) } else { p.r.range(if k.tall() { 0.94 } else { 0.88 }, 1.0) } }; let lean = p.any() * 0.06 * h; let t = p.r.range(0.92, 1.05); let c = k.body.map(|c| mul_rgb(c, t)); let side = if straw { p.r.range(-0.52, 0.52) } else { (if j % 2 == 0 { 0.2 } else { -0.2 }) + p.r.range(-0.08, 0.08) }; let at = vec3(x(i) + side * w, 0.0, z); if slim || straw { p.tuft(at, d, if slim && !straw { 0.17 } else if slim { 0.085 } else if k.tall() { 0.15 } else { 0.12 }, h, lean, 0.20, c) } else { p.card(at, d, [0.50, 0.86][lod], h, lean, c) } } }
        if k.hedge() { faces(&mut p, half) }
        if lod == 1 { top(&mut p, false);
            // upright bunches stand out of the closed top by up to a tenth: a field seen from 30 m has a ragged line against the sky, not a ruled one
            if !low { let clump = clumps(&mut p, half); let n = (half * half * 4.0 * 2.1) as usize; let g = (n as f32).sqrt().ceil(); for i in 0..n { let q = vec3((i as f32 % g + p.r.f()) / g * 2.0 - 1.0, 0.0, ((i as f32 / g).floor() + p.r.f()) / (n as f32 / g).ceil() * 2.0 - 1.0) * half; let d = hdir(p.r.range(-0.9, 0.9)); let h = k.h * if k.wild() { height(&clump, q) * p.r.range(0.94, 1.08) } else { p.r.range(1.06, 1.20) }; let t = p.r.range(0.88, 1.06); let lean = p.any() * 0.05 * h; let hw = p.r.range(0.10, 0.19) * if k.wild() { 1.5 } else { 1.0 }; let c = [mul_rgb(k.body[0], t), mul_rgb(mix_rgb(k.body[1], k.sheet[1], 0.4), t)]; p.tuft(q, d, hw, h, lean, 0.20, c) } }
            if k.scatter > 0.4 && low { return (p.m, k.dist[1]) } }
        // the bushes of a lavender row touch: without this grey-violet cushion the grass between the spikes made the near field green and the far one violet
        if lod == 0 && k.rows == 2 && low { roof(&mut p, half, rows, 2, k.h * 0.12, k.h * 0.52, k.sheet.map(|c| mul_rgb(c, 0.86)), 0.0, true) }
        // between real stalks one would look down on bare ground from the air: a low dark canopy closes it, out of sight at eye height
        if slim { let b = p.m.verts.len(); if straw { sheet(&mut p, half, rows, 3, k.h * 0.50, k.h * 0.60, 0.88) } else { sheet(&mut p, half, rows, 3, k.h * 0.28, k.h * 0.36, 0.55) } /* ripe corn is gold from the glider too, right up to the next level */
            // its border hangs down behind the outer plants: held level it showed from the lane as a smooth plank lying on the crop
            for v in &mut p.m.verts[b..] { let q = v.p(); if q.x.abs().max(q.z.abs()) > half - 0.01 { let q = vec3(q.x.clamp(-half, half), k.h * 0.06, q.z.clamp(-half, half)); v.pos = q.to_array(); v.wind = (k.wind * 0.06) as u8; for c in 0..3 { v.col[c] = (v.col[c] as f32 * 0.7) as u8 } } } }
        let step = k.step * [1.0, 3.6][lod]; let n = (half * 2.0 / step).round().max(1.0) as usize; for i in 0..rows { for j in 0..n { let q = vec3(x(i) + p.r.range(-1.0, 1.0) * k.scatter * w, 0.0, -half + (j as f32 + 0.5 + p.r.range(-0.4, 0.4)) * half * 2.0 / n as f32); (k.near)(&mut p, q) } }
        (p.m, k.dist[lod]) }).collect();
    let mut lods: Vec<(MeshData, f32)> = lods; if let Some(f) = k.hero.filter(|_| NEAREST) { let mut p = Patch { m: MeshData::new(), r: Rng::new(k.seed + 5), k, lod: 0 }; f(&mut p, half); lods.insert(0, (p.m, HERO)) }
    if k.tall() { for (m, _) in &mut lods { cap(m, k.tip()) } } if k.hedge() { for (m, _) in &mut lods { clip(m, half) } }
    Built { lods, shapes: vec![] }
}
/// Presses the tips back under `tip`; the closed canopy below them does not move.
fn cap(m: &mut MeshData, tip: f32) { let free = tip - 0.05; let top = m.verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max); if top > tip { let s = (tip - free) / (top - free); for v in &mut m.verts { if v.pos[1] > free { v.pos[1] = free + (v.pos[1] - free) * s } } } }
/// How far a clipped hedge may stand over its patch, metres: with it a path of 2 m stays 1.9 m wide.
const OVERHANG: f32 = 0.05;
/// Clips a hedge: whatever grows past the patch is folded back to within `OVERHANG`. Squeezed, not cut off flat, so that no two leaves lie in one plane and flicker, and neighbours still overlap.
fn clip(m: &mut MeshData, half: f32) { for v in &mut m.verts { for i in [0, 2] { let past = v.pos[i].abs() - half; if past > 0.0 { v.pos[i] = v.pos[i].signum() * (half + OVERHANG * past / (past + 0.1)) } } } }
/// Leafy bunches along all four sides of a hedge: the curtains run one way only, and from a path one looks at the side as often as along the row.
fn faces(p: &mut Patch, half: f32) {
    let n = if half > 1.2 { 4 } else { 2 }; for side in 0..4 { let o = hdir(side as f32 * TAU / 4.0); let d = o.cross(Vec3::Y); for i in 0..n { let along = (i as f32 + 0.5 + p.r.range(-0.12, 0.12)) / n as f32 * 2.0 - 1.0; let q = o * (half - p.r.range(0.03, 0.14)) + d * along * half; let h = p.k.curtain * p.r.range(0.94, 1.02); let t = p.r.range(0.88, 1.06); let c = p.k.body.map(|c| mul_rgb(c, t)); let lean = o * p.r.range(-0.04, 0.02); p.card(q, d, half / n as f32 * 1.3, h, lean, c) } }
}
/// Ragged border of a field, laid along its outline: 2 m along X (tiles there), 1.5 m deep, the open side towards -Z, origin in the middle of the side that touches the crop.
/// Made from the small patch: every plant shorter and rarer the farther out it stands. The two far levels run down to the ground instead of ending in a wall.
fn fringe(k: Crop, half: f32) -> Built {
    let mut b = patch(Crop { seed: k.seed + 90, ..k }, half); let far = b.lods.len() - 2; let mut r = Rng::new(k.seed + 91); use std::f32::consts::PI;
    for (i, (m, _)) in b.lods.iter_mut().enumerate() {
        if i >= far { *m = slope(k, half, i == far); continue }
        let out = |z: f32| saturate((half - z) / (half * 2.0)); let mut up: Vec<u32> = (0..m.verts.len() as u32).collect(); fn root(up: &mut [u32], mut a: u32) -> u32 { while up[a as usize] != a { up[a as usize] = up[up[a as usize] as usize]; a = up[a as usize] } a }
        for t in m.idx.chunks_exact(3) { let a = root(&mut up, t[0]); for q in &t[1..] { let b = root(&mut up, *q); up[b as usize] = a } }
        let n = m.verts.len(); let mut lo = vec![f32::MAX; n]; let mut hi = vec![f32::MIN; n]; for v in 0..n { let a = root(&mut up, v as u32) as usize; let z = m.verts[v].p().z; lo[a] = lo[a].min(z); hi[a] = hi[a].max(z) }
        let gone: Vec<bool> = (0..n).map(|a| { let c = r.f(); /* the low dark canopy would lie there like clods of earth */ hi[a] - lo[a] >= half * 1.2 || c < out((lo[a] + hi[a]) * 0.5).powf(1.2) * 0.88 }).collect();
        let keep: Vec<u32> = m.idx.chunks_exact(3).filter(|t| !gone[root(&mut up, t[0]) as usize]).flatten().copied().collect(); m.idx = keep;
        // waves repeat every 2 m, so neighbours meet
        // a plant is one connected piece: it keeps its own proportions and has its own size
        let mid: Vec<(Vec3, f32)> = { let mut c = vec![(Vec3::ZERO, 0.0f32); n]; for v in 0..n { let a = root(&mut up, v as u32) as usize; let q = m.verts[v].p(); c[a].0 += q; c[a].1 += 1.0 } c.into_iter().map(|(s, k)| (s / k.max(1.0), k)).collect() }; let size: Vec<f32> = (0..n).map(|_| r.range(0.58, 1.14)).collect(); let tall: Vec<f32> = { let mut c = vec![0.01f32; n]; for v in 0..n { let a = root(&mut up, v as u32) as usize; c[a] = c[a].max(m.verts[v].p().y) } c };
        for (i, v) in m.verts.iter_mut().enumerate() { let a = root(&mut up, i as u32); let mut q = v.p(); if hi[a as usize] - lo[a as usize] < 0.5 { let g = lerp(1.0, 0.55, out(mid[a as usize].0.z)) * size[a as usize] * /* tufts run to a point: standing alone, a straight strip of the card looked like a stake */ if v.mat == Mat::Fern as u8 { lerp(0.85, 0.22, q.y / tall[a as usize]) } else { 1.0 }; q.x = lerp(mid[a as usize].0.x, q.x, g); q.z = lerp(mid[a as usize].0.z, q.z, g) } let t = out(q.z); let g = q.x / half * PI; let wave = 0.55 * (g + 1.1 + t * 2.2).sin() + 0.45 * (g * 3.0 + 4.0 - t * 3.0).sin(); let f = lerp(0.92, 0.42, t.powf(1.15)) * (1.0 + 0.15 * wave) * size[a as usize]; let z = (q.z - half) * 0.75 + half * 0.16 * t * (g * 2.0 + 0.7).sin(); v.pos = [q.x, q.y * f, z]; let dark = 1.0 - 0.38 * smoothstep(0.55, 0.0, q.y / k.h) * smoothstep(0.1, 0.5, t); for c in 0..3 { v.col[c] = (v.col[c] as f32 * dark) as u8 } }
        *m = m.compact(); if k.rows == 4 && !k.wild() && i < 2 { weeds(m, k.seed + 92, half, i == 0) }
    }
    if k.tall() { for (m, _) in &mut b.lods { cap(m, k.tip()) } }
    b
}
/// The border from afar: a closed shoulder that laps over the edge of the canopy (its open edge showed as a dark band all round the field), then falls steeply to the ground.
/// `mid` adds upright bunches of very different height, so that the side stands up and ends in a torn line; the last level is the shoulder alone, a few pixels high by then.
fn slope(k: Crop, half: f32, mid: bool) -> MeshData {
    let mut p = Patch { m: MeshData::new(), r: Rng::new(k.seed + 95), k, lod: 1 }; let deep = half * 1.5; let foot = if k.wild() { k.body[0] } else { mix_rgb(k.body[0], k.sheet[0], 0.35) }; /* `body` is tuned for the grass card, `sheet` for the leaf card: the closed core may only use the second, or it turns green */ let soil = if k.wild() { mul_rgb(k.sheet[1], 0.92) } else { mul_rgb(k.sheet[0], 0.66) }; /* reeds stand pale down to the water, a dark core showed as a band */ let cereal = k.rows == 4; let crown = mix_rgb(k.sheet[0], k.sheet[1], if cereal { 0.82 } else { 0.62 }); /* the canopy's mean: brighter, it framed the field like a kerb */ let nx = if mid && cereal { 8usize } else { 5 };
    // height, distance out from the field (share of the depth), how far crown colour turns into foot colour. The first line lies under the canopy, the next two above it: World lets the strip overlap by 0.35 to 0.65 m, and a canopy edge that sticks out throws a hard shadow. The first two reach 2.3 m in, just below the canopy: the square patches end up to 2 m short of a slanting border, and that bare step showed
    let rings = [(k.cover() - 0.005, -1.55f32, 0.0f32), (k.cover() + 0.005, -0.60, 0.0), (1.00, -0.22, 0.0), (0.985, 0.30, 0.03), (0.72, 0.46, if cereal { 0.30 } else { 0.75 }), (0.0, 0.55, 1.0)];
    for (y, out, dark) in rings { for x in 0..=nx { // the wave ends as it begins, so that neighbours meet
        let g = x as f32 / nx as f32 * TAU; let e = if x == 0 || x == nx { 0.0 } else { p.r.range(-1.0, 1.0) }; let rough = if y > 0.9 { 0.045 } else { 0.0 }; let q = vec3((x as f32 / nx as f32 * 2.0 - 1.0) * half * 1.04, k.h * (y + rough * (e + (g + 0.8).sin())), -deep * (out + 0.05 * (g * 2.0 + y * 4.0).sin() + 0.02 * e)); let c = mul_rgb(mix_rgb(crown, soil, dark), 1.0 + 0.08 * e); p.v(q, vec3(0.0, 1.0, -0.45 * dark), OPAQUE, Mat::Leaves, c); } }
    let m = nx as u32 + 1; for z in 0..rings.len() as u32 - 1 { for x in 0..nx as u32 { let a = z * m + x; p.m.idx.extend([a, a + 1, a + m + 1, a, a + m + 1, a + m]) } }
    // bunches: how many, how far out, lowest and highest (the blades on the card end at about nine tenths of it)
    let bunches = if k.wild() { [(10, -0.05f32, 0.86f32, 1.06f32), (10, 0.22, 0.64, 1.04), (10, 0.46, 0.42, 0.88), (5, 0.70, 0.25, 0.60)] } else { [(10, 0.12, 1.08, 1.26), (10, 0.36, 0.98, 1.20), (10, 0.54, 0.66, 1.10), (5, 0.74, 0.30, 0.68)] };
    if mid { for (row, (n, z, lo, hi)) in bunches.into_iter().enumerate() { let n = if k.wild() { n - 3 } else { n }; for i in 0..n { let q = vec3(((i as f32 + 0.5 + p.r.range(-0.45, 0.45)) / n as f32 * 2.0 - 1.0) * half, 0.0, -deep * (z + p.r.range(-0.10, 0.10))); let h = k.h * p.r.range(lo, hi); let d = hdir(p.r.range(-0.7, 0.7)); let t = p.r.range(0.82, 1.06); let lean = vec3(p.r.range(-0.07, 0.07), 0.0, -0.05 * row as f32) * k.h; let hw = p.r.range(0.09, 0.17); let c = if k.wild() { [foot, k.body[1]].map(|c| mul_rgb(c, t)) } else { [mul_rgb(foot, 0.85 * t), mul_rgb(mix_rgb(k.body[1], crown, 0.5), t)] }; p.tuft(q, d, hw, h, lean, 0.20, c);
        if row < 3 && i % if cereal { 3 } else { 5 } == 0 { p.k.h = (h * 0.92).min(k.h * 1.06); (k.near)(&mut p, q); p.k.h = k.h } } } }
    p.m
}
/// Reach of the nearest level. The renderer measures to the patch centre and divides by the scale, so wheat scaled to 1.5 m keeps it to 10 m.
const HERO: f32 = 8.0;
/// The nearest level (single stalks with ears, up to 13,000 triangles a patch). Off until its frame time is measured.
const NEAREST: bool = false;

// ---------- the nearest level: what somebody standing inside the field sees ----------

/// Ripe cereal: thin bent straws with slim nodding ears and long awns, a flag leaf here and there, narrow tufts of straw between them. `ear` = ear length, `awn` = whisker length,
/// colours: root, straw, grain, shaded grain, whisker, leaf.
fn cereal(p: &mut Patch, half: f32, tufts: f32, stalks: f32, ear: f32, awn: f32, c: [Rgb; 6]) {
    let [root, straw, grain, shade, whisk, leaf] = c; let area = half * half * 4.0; let rows = (p.k.rows as f32 * half) as usize; let w = half * 2.0 / rows as f32;
    let spot = |p: &mut Patch, i: usize, n: usize, spread: f32| { let per = n.div_ceil(rows); let (r, j) = (i % rows, i / rows); vec3(-half + (r as f32 + 0.5 + p.r.range(-1.0, 1.0) * spread) * w, 0.0, -half + (j as f32 + p.r.f()) / per as f32 * half * 2.0) };
    // a blade on the card is 32 of 1024 pixels: 6 cm wide tufts keep it at 1 cm. Every third tuft is short, so the crop closes below 1 m and opens towards the ears
    let n = (area * tufts) as usize; for i in 0..n { let q = spot(p, i, n, 0.46); let d = p.any(); let h = p.k.h * if i % 5 < 2 { p.r.range(0.50, 0.74) } else { p.r.range(0.74, 0.98) }; let t = p.r.range(0.88, 1.06); let lean = d.cross(Vec3::Y) * 0.08 * h; let b = p.k.body; p.tuft(q, d, p.k.h * 0.025, h, lean, 0.20, [mul_rgb(b[0], t), mul_rgb(b[1], t)]) }
    let n = (area * stalks) as usize; for i in 0..n { let fine = i % 7 == 0; let q = spot(p, i, n, 0.40); let d = (p.any() + vec3(1.5, 0.0, 0.5)).normalize(); let s = p.any(); let h = p.k.h * p.r.range(0.88, 1.0) - ear * 0.35; let t = p.r.range(0.90, 1.08); let tone = |c: Rgb| mul_rgb(c, t); let bow = p.r.range(0.03, 0.12) * p.k.h;
        let neck = q + Vec3::Y * h + d * bow; let mid = q + Vec3::Y * h * 0.58 + d * bow * 0.28; let nod = if p.r.chance(0.28) { p.r.range(-1.3, -0.7) } else { p.r.range(0.75, 1.7) }; let dir = (d * p.r.range(0.45, 0.95) + Vec3::Y * nod).normalize(); let e = neck + dir * ear * p.r.range(0.88, 1.12); let fat = ear * 0.062;
        if fine { p.stalk(&[q, mid, neck + dir * ear * 0.12], s, 0.0055, [tone(root), tone(straw)]); let (g, h) = (tone(grain), tone(shade)); p.spindle(neck, e, 3, &[(0.10, fat * 0.95, g), (0.24, fat * 0.62, h), (0.36, fat * 1.12, g), (0.52, fat * 0.66, h), (0.64, fat, g), (0.82, fat * 0.45, h)], g) } else { p.stalk(&[q, neck + dir * ear * 0.12], s, 0.0055, [tone(root), tone(straw)]); let g = mix_rgb(grain, shade, p.r.f() * 0.75); p.spindle(neck, e, 3, &[(0.34, fat * 1.05, tone(g))], tone(shade)) }
        for k in 0..if fine { 4 } else { 2 } { let o = neck.lerp(e, 0.45 + 0.13 * k as f32); let a = (dir + p.r.on_sphere() * 0.20 + Vec3::Y * 0.06).normalize(); let side = a.cross(p.any()).normalize_or(Vec3::X); let l = awn * p.r.range(0.8, 1.1); p.sliver(o, o + a * l, side, 0.0022, [tone(grain), tone(whisk)]) }
        if i % 4 == 1 { let g = p.any(); let l = p.k.h * p.r.range(0.17, 0.26); let o = q.lerp(neck, p.r.range(0.40, 0.70)); let up = p.r.range(0.25, 0.55); p.arch(o, g, l, up, 0.0095, [tone(straw), tone(leaf), tone(whisk)]) } }
}
/// Maize in rows: jointed stems, eight or nine long leaves in two ranks, a cob in its husk, a loose tassel, and low weeds at the foot of the row.
fn maize_near(p: &mut Patch, half: f32) {
    let rows = (p.k.rows as f32 * half) as usize; let w = half * 2.0 / rows as f32; let n = (half * 2.0 / 0.42).round() as usize; let h0 = p.k.h;
    for i in 0..rows { for j in 0..n { let q = vec3(-half + (i as f32 + 0.5 + p.r.range(-0.10, 0.10)) * w, 0.0, -half + (j as f32 + 0.5 + p.r.range(-0.28, 0.28)) * half * 2.0 / n as f32); let h = h0 * p.r.range(0.80, 0.93); let t = p.r.range(0.90, 1.08); let tone = |c: Rgb| mul_rgb(c, t); let lean = p.any() * 0.05 * h; let at = |y: f32| q + lean * y * y + Vec3::Y * h * y;
        p.spindle(q, at(1.0), 3, &[(0.04, 0.025, tone([146, 158, 84])), (0.55, 0.020, tone([150, 182, 86])), (0.93, 0.010, tone([180, 198, 108]))], tone([196, 188, 110]));
        let a = p.r.range(-0.7, 0.7) + if p.r.chance(0.5) { 0.0 } else { std::f32::consts::PI }; let leaves = 8 + p.r.below(2); for k in 0..leaves { let y = lerp(0.10, 0.90, k as f32 / (leaves - 1) as f32); let d = hdir(a + (k % 2) as f32 * std::f32::consts::PI + p.r.range(-0.4, 0.4)); let l = h0 * lerp(0.36, 0.26, (y - 0.45).abs() * 2.0) * p.r.range(0.88, 1.12); let rise = lerp(0.42, 0.72, y) * p.r.range(0.85, 1.15); let dry = k == 0; let c = if dry { [[132, 126, 66], [178, 162, 88], [206, 192, 124]] } else { [[66, 108, 48], [96, 152, 56], [186, 206, 124]] }; p.blade(at(y), d, l, rise, 0.053, c.map(tone), y) }
        if (i + j) % 2 == 0 { let d = hdir(a + 1.4); let o = at(0.44); let e = o + d * 0.15 + Vec3::Y * 0.30; p.spindle(o + d * 0.014, e, 5, &[(0.14, 0.024, tone([126, 168, 78])), (0.42, 0.040, tone([150, 192, 88])), (0.70, 0.034, tone([188, 212, 112])), (0.80, 0.027, tone([252, 206, 84]))], tone([255, 214, 96])); for g in 0..4 { let s = hdir(a + g as f32 * 1.7); let l = p.r.range(0.05, 0.09); let up = p.r.range(-0.03, 0.04); p.sliver(e - (e - o) * 0.05, e + d * 0.04 + s * l + Vec3::Y * up, s.cross(Vec3::Y), 0.005, [tone([240, 196, 120]), tone([206, 140, 92])]) } }
        for k in 0..5 { let g = hdir(a + k as f32 * 1.26); let o = at(0.97); let sd = g.cross(Vec3::Y); let e = o + g * p.r.range(0.05, 0.13) + Vec3::Y * p.r.range(0.12, 0.20); p.sliver(o, e, sd, 0.006, [tone([190, 178, 104]), tone([228, 204, 140])]) } } }
    let n = (half * half * 4.0 * 18.0) as usize; for i in 0..n { let q = vec3(-half + ((i % rows) as f32 + 0.5 + p.r.range(-0.3, 0.3)) * w, 0.0, p.r.range(-half, half)); let d = p.any(); let h = h0 * p.r.range(0.16, 0.44); p.tuft(q, d, 0.10, h, Vec3::ZERO, 0.20, [[62, 92, 46], [106, 148, 62]]) }
}
fn wheat_near(p: &mut Patch, half: f32) { cereal(p, half, 112.0, 34.0, 0.130, 0.105, [[168, 134, 66], [240, 190, 104], [252, 204, 114], [226, 164, 84], [252, 226, 160], [226, 182, 96]]) }
fn barley_near(p: &mut Patch, half: f32) { cereal(p, half, 62.0, 29.0, 0.105, 0.17, [[168, 146, 88], [240, 212, 146], [248, 224, 160], [222, 188, 122], [254, 242, 202], [224, 200, 134]]) }

/// Field poppies: four broad crinkled petals in an open cup round a dark heart on a thin bent stem, a nodding bud here and there, loose blades and leaves at the foot.
fn poppy_near(p: &mut Patch, half: f32) {
    let area = half * half * 4.0; let h0 = p.k.h; let at = |p: &mut Patch, i: usize, n: usize| { let c = (n as f32).sqrt().ceil(); vec3((i as f32 % c + p.r.f()) / c * half * 2.0 - half, 0.0, ((i as f32 / c).floor() + p.r.f()) / (n as f32 / c).ceil() * half * 2.0 - half) };
    let n = (area * 46.0) as usize; for i in 0..n { let q = at(p, i, n); let d = p.any(); let h = h0 * p.r.range(0.34, 0.74); let t = p.r.range(0.88, 1.08); let lean = d.cross(Vec3::Y) * 0.16 * h; let c = p.k.body.map(|c| mul_rgb(c, t)); if i % 3 == 0 { p.card(q, d, 0.13, h * 0.75, lean, c) } else { p.tuft(q, d, 0.05, h, lean, 0.20, c) } }
    let n = (area * 16.0) as usize; for i in 0..n { let q = at(p, i, n); let d = p.any(); let h = h0 * p.r.range(0.72, 1.0); let t = p.r.range(0.90, 1.06); let s = d.cross(Vec3::Y); let c = q + d * 0.07 + Vec3::Y * h; p.stalk(&[q, q + d * 0.015 + Vec3::Y * h * 0.6, c], s, 0.004, [[86, 120, 60], [124, 146, 80]]);
        if i % 6 == 5 { p.spindle(c, c + d * 0.02 - Vec3::Y * 0.035, 4, &[(0.35, 0.011, [106, 136, 74])], [150, 96, 70]); continue }
        bloom(p, c, d, t) }
}
/// One open poppy at `c`, leaning towards `d`.
fn bloom(p: &mut Patch, c: Vec3, d: Vec3, t: f32) {
        let up = (Vec3::Y + d * p.r.range(0.15, 0.75)).normalize(); let x = up.any_orthonormal_vector(); let y = up.cross(x); let r = p.r.range(0.050, 0.070); let open = p.r.range(0.35, 0.75); let a0 = p.r.f() * TAU;
        for k in 0..4 { let a = a0 + k as f32 * TAU / 4.0; let r = r * if k % 2 == 0 { 1.0 } else { 0.90 }; let at = |g: f32, l: f32| c + (x * (a + g).cos() + y * (a + g).sin()) * r * l + up * r * open * l * l; let tone = |c: Rgb, p: &mut Patch| mul_rgb(c, t * p.r.range(0.94, 1.06)); let (heart, red, rim) = (tone([116, 26, 28], p), tone([218, 46, 38], p), tone([242, 84, 60], p));
            let o = p.solid(c, up, heart); let w = p.r.range(0.92, 1.08); let e = [p.solid(at(-0.95, 0.72), up, red), p.solid(at(-0.42, w), up, rim), p.solid(at(0.02, 0.93), up, red), p.solid(at(0.45, 2.0 - w), up, rim), p.solid(at(0.95, 0.72), up, red)]; for j in 0..4 { p.m.idx.extend([o, e[j], e[j + 1]]) } }
        p.spindle(c - up * 0.002, c + up * 0.017, 4, &[(0.6, 0.0085, [52, 58, 44])], [92, 104, 66])
}
/// Weeds of a corn field along its border: a few poppies and cornflowers. `near` draws petals, otherwise one small star each.
fn weeds(m: &mut MeshData, seed: u64, half: f32, near: bool) {
    let mut p = Patch { m: MeshData::new(), r: Rng::new(seed), k: POPPY, lod: if near { 0 } else { 1 } };
    for i in 0..5 { let q = vec3(p.r.range(-0.9, 0.9) * half, 0.0, -half * p.r.range(0.45, 1.45)); let d = p.any(); let h = p.r.range(0.40, 0.58); let t = p.r.range(0.92, 1.06); let c = q + d * 0.07 + Vec3::Y * h; let s = d.cross(Vec3::Y); let blue = i % 5 > 2;
        p.stalk(&[q, q + d * 0.015 + Vec3::Y * h * 0.6, c], s, if near { 0.004 } else { 0.006 }, [[86, 120, 60], [124, 146, 80]]); let up = (Vec3::Y + d * 0.4).normalize(); let x = up.any_orthonormal_vector(); let y = up.cross(x);
        if near && !blue { bloom(&mut p, c, d, t); continue }
        // cornflower: a ring of narrow trumpets round a violet heart
        let (n, r) = if near { (9, 0.036) } else { (5, 0.055) }; let col: [Rgb; 2] = if blue { [[70, 66, 190], [92, 122, 246]] } else { [[190, 44, 38], [236, 70, 52]] };
        for k in 0..n { let a = (k as f32 + p.r.range(-0.2, 0.2)) / n as f32 * TAU; let o = x * a.cos() + y * a.sin(); let w = o.cross(up); let l = r * p.r.range(0.88, 1.12); let i = [p.solid(c, up, col[0]), p.solid(c + o * l + w * l * 0.42 + up * 0.012, up, col[1]), p.solid(c + o * l - w * l * 0.42 + up * 0.012, up, col[1])]; p.m.idx.extend(i) }
        if near { p.spindle(c - Vec3::Y * 0.022, c + up * 0.012, 4, &[(0.45, 0.011, [96, 118, 74])], [104, 60, 160]) } }
    m.append(&p.m);
}
/// Lavender in cushions: grey-green foot, thin stems, slim flower spikes built from whorls.
fn lavender_near(p: &mut Patch, half: f32) {
    let rows = (p.k.rows as f32 * half) as usize; let w = half * 2.0 / rows as f32; let h0 = p.k.h; let n = (half * 2.0 / 0.085) as usize;
    for i in 0..rows { let x = -half + (i as f32 + 0.5) * w; for j in 0..n { let z = -half + (j as f32 + p.r.f()) / n as f32 * half * 2.0; let o = vec3(x + p.r.range(-0.12, 0.12), 0.0, z); let d = p.any(); let t = p.r.range(0.88, 1.08); let c = p.k.body.map(|c| mul_rgb(c, t));
        let g = h0 * p.r.range(0.42, 0.64); if j % 2 == 0 { p.card(o, d, 0.15, g, Vec3::ZERO, c) } else { p.tuft(o, d, 0.05, g, d.cross(Vec3::Y) * 0.08, 0.20, c) }
        for _ in 0..4 { let out = p.any(); let h = h0 * p.r.range(0.62, 0.84); let spread = p.r.range(0.05, 0.24); let neck = o + out * spread + Vec3::Y * h; let dir = (Vec3::Y + out * spread * 1.4).normalize(); let l = p.r.range(0.075, 0.115); let r = p.r.range(0.012, 0.016); let s = p.any(); let [a, b, e] = [[122, 92, 180], [156, 108, 224], [196, 152, 246]].map(|c| mul_rgb(c, t));
            let foot = p.solid(o + out * spread * 0.4 + Vec3::Y * h0 * 0.3, Vec3::Y, c[0]); let (u, v) = (p.solid(neck - s * 0.003, Vec3::Y, c[1]), p.solid(neck + s * 0.003, Vec3::Y, c[1])); p.m.idx.extend([foot, u, v]); p.spindle(neck, neck + dir * l, 3, &[(0.24, r, b), (0.60, r * 0.82, a)], e) } } }
}

// ---------- the plants on top of the curtains (lod 1 keeps only the part that shows from above) ----------

/// Straw with a nodding ear; `long` = ear length, `fat` = its half width.
fn ear(p: &mut Patch, q: Vec3, long: f32, fat: f32, c: [Rgb; 3]) {
    let d = p.any(); let s = hdir(p.r.f() * TAU); let y = p.k.h * p.r.range(0.88, 1.0) - long * 0.42; let g = if p.lod == 0 { 1.0 } else { 1.2 }; let neck = q + Vec3::Y * y + d * 0.06; let tip = neck + d * long * 0.55 + Vec3::Y * long * p.r.range(0.25, 0.75);
    if p.lod == 0 { p.sliver(q, neck, s, 0.012, [c[0], c[1]]) } p.kite(neck - Vec3::Y * 0.03, neck.lerp(tip, 0.42) + Vec3::Y * long * 0.10, tip, s, fat * g, [c[1], c[2], c[2]]);
}
fn wheat(p: &mut Patch, q: Vec3) { ear(p, q, 0.19, 0.017, [[168, 138, 62], [200, 148, 68], [230, 180, 92]]) }
fn barley(p: &mut Patch, q: Vec3) { ear(p, q, 0.24, 0.018, [[176, 160, 92], [214, 196, 122], [250, 236, 168]]) }
/// Tall green stem, broad arching leaves in two ranks, a cob and a pale tassel.
fn maize(p: &mut Patch, q: Vec3) {
    let h = p.k.h * p.r.range(0.84, 0.95); let a0 = p.r.f() * TAU; let t = p.r.range(0.92, 1.06); let c = [[62, 104, 50], [92, 146, 54], [150, 186, 78]].map(|c| mul_rgb(c, t)); let n = if p.lod == 0 { 7 } else { 2 };
    if p.lod == 0 { let s = hdir(a0); p.kite(q, q + Vec3::Y * h * 0.4, q + Vec3::Y * h, s, 0.026, [[96, 116, 60], [118, 146, 66], [160, 176, 92]]); let y = h * 0.46; let d = hdir(a0 + 0.8); if p.r.chance(0.6) { p.kite(q + Vec3::Y * y, q + Vec3::Y * (y + 0.14) + d * 0.07, q + Vec3::Y * (y + 0.30) + d * 0.10, d.cross(Vec3::Y), 0.045, [[120, 150, 70], [196, 190, 98], [214, 166, 96]]) } }
    for i in 0..n { let f = if p.lod == 0 { i as f32 / (n - 1) as f32 } else { 0.75 + 0.25 * i as f32 }; let d = hdir(a0 + (i % 2) as f32 * 3.14 + p.r.range(-0.45, 0.45)); let l = p.r.range(0.66, 0.86) * (1.0 - 0.35 * (f - 0.45).abs() * 2.0); let o = q + Vec3::Y * h * lerp(0.20, 0.86, f);
        if p.lod == 0 { let up = p.r.range(0.45, 0.75); p.arch(o, d, l, up, 0.062, c) } else { p.kite(o, o + d * l * 0.48 + Vec3::Y * l * 0.36, o + d * l, d.cross(Vec3::Y), 0.13, c) } }
    let top = q + Vec3::Y * h; for i in 0..if p.lod == 0 { 2 } else { 1 } { let s = hdir(a0 + 1.2 + i as f32 * 2.0); p.kite(top - Vec3::Y * 0.04, top + Vec3::Y * 0.10 + s * 0.02, top + Vec3::Y * (p.k.h - h).max(0.12) + s * 0.09, s.cross(Vec3::Y), if p.lod == 0 { 0.022 } else { 0.09 }, [[176, 170, 96], [216, 184, 104], [238, 206, 132]]) }
}
/// Heart leaves and one big tilted head: ring of petals around a dark seed disc.
fn sunflower(p: &mut Patch, q: Vec3) {
    let h = p.k.h * p.r.range(0.80, 0.92); let a = p.r.range(-0.6, 0.6); let up = (hdir(a) * 0.62 + Vec3::Y * 0.78).normalize(); let c = q + Vec3::Y * h; let rad = p.r.range(0.17, 0.225); let x = up.any_orthonormal_vector(); let y = up.cross(x); let n = if p.lod == 0 { 8 } else { 4 };
    if p.lod == 0 { p.kite(q, q + Vec3::Y * h * 0.5, c, hdir(a + 1.6), 0.022, [[92, 116, 60], [116, 146, 66], [136, 160, 74]]); for i in 0..4 { let d = hdir(a + i as f32 * 2.4 + p.r.range(-0.3, 0.3)); let l = p.r.range(0.30, 0.42); let o = q + Vec3::Y * h * lerp(0.25, 0.86, i as f32 / 3.0); p.arch(o, d, l, 0.45, 0.10, [[72, 110, 52], [98, 146, 58], [140, 176, 76]]) } }
    let mid = p.solid(c, up, [252, 196, 60]); let ring: Vec<u32> = (0..n * 2).map(|i| { let t = i as f32 / (n * 2) as f32 * TAU; let r = rad * if i % 2 == 0 { 1.0 } else { 0.66 }; p.solid(c + (x * t.cos() + y * t.sin()) * r - up * 0.02, up, if i % 2 == 0 { [255, 218, 74] } else { [244, 176, 48] }) }).collect(); for i in 0..n * 2 { p.m.idx.extend([mid, ring[i], ring[(i + 1) % (n * 2)]]) }
    if p.lod == 0 { let o = p.solid(c + up * 0.045, up, [120, 78, 48]); let e: Vec<u32> = (0..5).map(|i| { let t = i as f32 / 5.0 * TAU; p.solid(c + (x * t.cos() + y * t.sin()) * rad * 0.52 + up * 0.012, up, [88, 56, 40]) }).collect(); for i in 0..5 { p.m.idx.extend([o, e[i], e[(i + 1) % 5]]) } }
}
fn reed(p: &mut Patch, q: Vec3) { let h = p.k.h * p.r.range(0.70, 0.79); let d = p.any(); let s = hdir(p.r.f() * TAU); let top = q + Vec3::Y * h + d * 0.10; if p.lod == 0 { p.sliver(q, top, s, 0.018, [[122, 132, 72], [186, 176, 104]]) } p.kite(top - Vec3::Y * 0.05, top + d * 0.05 + Vec3::Y * 0.12, top + d * 0.15 + Vec3::Y * 0.27, s, if p.lod == 0 { 0.017 } else { 0.07 }, [[136, 98, 72], [178, 132, 96], [220, 184, 140]]) }
fn lavender(p: &mut Patch, q: Vec3) { let d = p.any(); let h = p.k.h * p.r.range(0.78, 1.0); let s = hdir(p.r.f() * TAU); let o = q + d * 0.06 + Vec3::Y * h * 0.52; let tip = q + d * 0.16 + Vec3::Y * h; let t = p.r.range(0.9, 1.08); p.kite(o, o.lerp(tip, 0.45), tip, s, if p.lod == 0 { 0.043 } else { 0.062 }, [[112, 92, 156], [124, 76, 200], [162, 110, 230]].map(|c| mul_rgb(c, t))) }
fn poppy(p: &mut Patch, q: Vec3) {
    let d = p.any(); let h = p.k.h * p.r.range(0.74, 0.98); let c = q + Vec3::Y * h + d * 0.05; let up = (Vec3::Y + d * 0.5).normalize(); let x = up.any_orthonormal_vector(); let y = up.cross(x); let r = p.r.range(0.055, 0.075) * if p.lod == 0 { 1.0 } else { 1.9 }; p.sliver(q, c, x, if p.lod == 0 { 0.010 } else { 0.022 }, [[84, 122, 58], [128, 156, 76]]);
    let mid = p.solid(c - up * r * 0.55, up, [58, 34, 40]); let n = if p.lod == 0 { 6 } else { 5 }; let e: Vec<u32> = (0..n).map(|i| { let t = i as f32 / n as f32 * TAU; let k = if i % 2 == 1 { 0.80 } else { 1.0 }; p.solid(c + (x * t.cos() + y * t.sin()) * r * k + up * r * if i % 2 == 1 { 0.05 } else { 0.42 }, up, if i % 2 == 0 { [240, 80, 56] } else { [212, 52, 46] }) }).collect(); for i in 0..n { p.m.idx.extend([mid, e[i], e[(i + 1) % n]]) }
}
fn stubble(p: &mut Patch, q: Vec3) { let d = p.any(); let s = hdir(p.r.f() * TAU); let h = p.k.h * p.r.range(0.6, 1.0); p.sliver(q, q + Vec3::Y * h + d * 0.04, s, if p.lod == 0 { 0.018 } else { 0.05 }, [[172, 138, 82], [240, 212, 142]]) }

const WHEAT: Crop = Crop { seed: 701, h: 1.2, rows: 4, curtain: 1.18, body: [[150, 122, 58], [226, 180, 84]], sheet: [[141, 110, 48], [189, 154, 74]], wind: 120.0, near: wheat, step: 0.25, scatter: 0.42, dist: [28.0, 75.0, 1100.0], hero: Some(wheat_near) };
const BARLEY: Crop = Crop { seed: 709, h: 1.2, curtain: 1.18, body: [[158, 132, 76], [246, 200, 128]], sheet: [[151, 122, 71], [188, 161, 105]], near: barley, step: 0.16, hero: Some(barley_near), ..WHEAT };
const MAIZE: Crop = Crop { seed: 719, h: 1.2, rows: 3, curtain: 1.18, body: [[56, 92, 48], [98, 150, 58]], sheet: [[55, 89, 40], [95, 130, 51]], wind: 130.0, near: maize, step: 0.66, scatter: 0.12, dist: [30.0, 80.0, 1100.0], hero: Some(maize_near) };
/// Blindman's Maze at the farm (Director, 24 Dec 08:15): the only crop a standing man disappears in.
const MAZE: Crop = Crop { seed: 757, h: 2.4, curtain: 2.32, hero: None, ..MAIZE };
const SUNFLOWER: Crop = Crop { seed: 727, h: 1.2, rows: 3, curtain: 1.18, body: [[58, 92, 48], [104, 148, 60]], sheet: [[86, 118, 52], [206, 178, 62]], wind: 110.0, near: sunflower, step: 0.80, scatter: 0.12, dist: [30.0, 80.0, 1100.0], hero: None };
const REED: Crop = Crop { seed: 733, h: 1.2, rows: 4, curtain: 1.18, body: [[96, 112, 62], [176, 182, 100]], sheet: [[90, 104, 52], [116, 125, 63]], wind: 150.0, near: reed, step: 0.36, scatter: 0.5, dist: [28.0, 75.0, 1100.0], hero: None };
const LAVENDER: Crop = Crop { seed: 739, h: 0.6, rows: 2, curtain: 0.36, body: [[88, 96, 92], [142, 104, 190]], sheet: [[84, 100, 76], [108, 80, 162]], wind: 60.0, near: lavender, step: 0.048, scatter: 0.26, dist: [24.0, 65.0, 1100.0], hero: Some(lavender_near) };
const POPPY: Crop = Crop { seed: 743, h: 0.6, rows: 4, curtain: 0.38, body: [[74, 108, 54], [128, 158, 72]], sheet: [[126, 46, 36], [224, 58, 46]], wind: 90.0, near: poppy, step: 0.17, scatter: 0.5, dist: [24.0, 65.0, 1100.0], hero: Some(poppy_near) };
// ---------- the rope round the maze ----------

/// A rope from post to post with pennants, 2 m along X with a post belonging at either end, y = 0 at the ground. It says "this is built, come in at the gap". As little solid as the stalks behind it.
fn maze_rope() -> Built {
    const UP: f32 = 0.98; const SAG: f32 = 0.13; const FLAGS: [Rgb; 3] = [[226, 96, 74], [48, 142, 138], [232, 178, 66]]; let at = |x: f32| vec3(x, UP - SAG * (1.0 - x * x), 0.0);
    let lods = [(6usize, 6usize, 40.0f32), (2, 3, 150.0)].into_iter().map(|(steps, flags, dist)| {
        let path: Vec<Vec3> = (0..=steps).map(|i| at(i as f32 / steps as f32 * 2.0 - 1.0)).collect(); let mut m = tube(&path, &[if steps > 2 { 0.012 } else { 0.018 }], if steps > 2 { 5 } else { 3 }).paint(Mat::Flat, [206, 180, 130]);
        let mut p = Patch { m: MeshData::new(), r: Rng::new(761), k: Crop { h: 1.1, wind: 0.0, ..MAZE }, lod: 0 };
        for i in 0..flags { let x = (i as f32 + 0.5) / flags as f32 * 2.0 - 1.0; let w = 0.52 / flags as f32; let drop = if steps > 2 { p.r.range(0.17, 0.21) } else { 0.20 }; let c = FLAGS[i % 3]; let n = vec3(0.0, 0.5, 1.0); let point = at(x) + vec3(0.0, -drop, p.r.range(-0.03, 0.03)); let e = [p.solid(at(x - w), n, c), p.solid(at(x + w), n, c), p.solid(point, n, mul_rgb(c, 0.92))]; p.m.verts[e[2] as usize].wind = 60; /* only the point flutters, the hem hangs on the rope */ p.m.idx.extend(e) }
        m.append(&p.m); (m, dist) }).collect(); Built { lods, shapes: vec![] }
}
/// Post of that rope: 1.06 m of round timber, sunk 25 cm so that it stands on a slope too.
fn maze_post() -> Built {
    let mut p = Patch { m: MeshData::new(), r: Rng::new(763), k: Crop { h: 1.1, wind: 0.0, ..MAZE }, lod: 0 };
    p.spindle(vec3(0.0, -0.25, 0.0), vec3(0.0, 1.06, 0.0), 6, &[(0.02, 0.042, [122, 92, 62]), (0.97, 0.036, [172, 134, 92])], [204, 170, 122]); Built { lods: vec![(p.m, 150.0)], shapes: vec![] }
}

const STUBBLE: Crop = Crop { seed: 751, h: 0.2, rows: 4, curtain: 0.15, body: [[160, 128, 78], [222, 190, 122]], sheet: [[176, 142, 88], [220, 188, 120]], wind: 10.0, near: stubble, step: 0.09, scatter: 0.2, dist: [20.0, 50.0, 1100.0], hero: None };

pub fn entries() -> Vec<Entry> { let mut all = FIELDS.to_vec(); if WILD_REEDS { all.push(("crop_reed_e", || fringe(REED, 1.0))) } if !TORN_EDGES { all.retain(|e| !e.0.ends_with("_e")) } all }
const FIELDS: &[Entry] = &[
    ("crop_wheat_a", || patch(WHEAT, 2.0)), ("crop_wheat_s", || patch(WHEAT, 1.0)), ("crop_maize_a", || patch(MAIZE, 2.0)), ("crop_maize_s", || patch(MAIZE, 1.0)),
    ("crop_maze_a", || patch(MAZE, 2.0)), ("crop_maze_s", || patch(MAZE, 1.0)), ("maze_rope", maze_rope), ("maze_post", maze_post),
    ("crop_sunflower_a", || patch(SUNFLOWER, 2.0)), ("crop_sunflower_s", || patch(SUNFLOWER, 1.0)), ("crop_barley_a", || patch(BARLEY, 2.0)), ("crop_barley_s", || patch(BARLEY, 1.0)),
    ("crop_reed_a", || patch(REED, 2.0)), ("crop_reed_s", || patch(REED, 1.0)), ("crop_lavender_a", || patch(LAVENDER, 2.0)), ("crop_lavender_s", || patch(LAVENDER, 1.0)),
    ("crop_wheat_e", || fringe(WHEAT, 1.0)), ("crop_barley_e", || fringe(BARLEY, 1.0)), ("crop_maize_e", || fringe(MAIZE, 1.0)), ("crop_sunflower_e", || fringe(SUNFLOWER, 1.0)),
    ("crop_poppy_a", || patch(POPPY, 2.0)), ("crop_poppy_s", || patch(POPPY, 1.0)), ("crop_stubble_a", || patch(STUBBLE, 2.0)), ("crop_stubble_s", || patch(STUBBLE, 1.0))];

#[cfg(test)]
mod t {
    use super::*;
    /// The maze: higher than a man at every distance, and no leaf reaches more than 5 cm into a path.
    #[test]
    fn the_maze_is_a_clipped_hedge() {
        for (n, half) in [("crop_maze_a", 2.0f32), ("crop_maze_s", 1.0)] { let b = entries().into_iter().find(|e| e.0 == n).unwrap().1(); assert!(b.shapes.is_empty(), "{n}: stalks are no wall");
            for (i, (m, _)) in b.lods.iter().enumerate() { let (lo, hi) = m.bounds(); let wide = lo.abs().max(hi.abs()); println!("{n} level {i}: {} tris, tip {:.3}, reach {:.3} x {:.3}", m.tris(), hi.y, wide.x, wide.z); assert!((2.39..=2.421).contains(&hi.y), "{n} level {i}: {} m high", hi.y); assert!(wide.x.max(wide.z) <= half + OVERHANG + 1e-3 && wide.x.min(wide.z) >= half, "{n} level {i}: {wide}, gaps between patches or leaves in the path") } }
        for (n, most) in [("maze_rope", 90), ("maze_post", 30)] { let b = entries().into_iter().find(|e| e.0 == n).unwrap().1(); println!("{n} {:?}", b.lods.iter().map(|l| l.0.tris()).collect::<Vec<_>>()); assert!(b.shapes.is_empty() && b.lods[0].0.tris() <= most && b.lods.iter().all(|(m, _)| m.verts.iter().all(|v| v.p().is_finite() && v.p().y < 1.1))) }
    }
    fn f_wind(n: &str) -> f32 { match n.split('_').nth(1).unwrap() { "wheat" => WHEAT, "maize" => MAIZE, "maze" => MAZE, "sunflower" => SUNFLOWER, "barley" => BARLEY, "reed" => REED, "lavender" => LAVENDER, "poppy" => POPPY, _ => STUBBLE }.wind }
    /// Budgets per 4 m patch, no colliders, height as World scales it, and nothing that would show a seam: foliage may overhang the edge a little, never by half a row or more.
    #[test]
    fn crops() {
        for (n, f) in entries().into_iter().filter(|e| e.0.starts_with("crop_")) { let mut b = f();
            if ["wheat", "barley", "maize", "sunflower", "reed"].iter().any(|k| n.contains(k)) { for (i, (m, _)) in b.lods.iter().enumerate() { let tip = m.verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max); println!("{n} level {i}: tip {tip:.3}"); assert!(tip <= TIP + 1e-3 && (i > 0 || n.ends_with("_e") || tip >= 1.2), "{n} level {i}: {tip} m, not between 1.2 (bots see whoever crouches in less) and 1.22 m") } }
            if n.ends_with("_e") { let half = 1.0; let tr: Vec<usize> = b.lods.iter().map(|l| l.0.tris()).collect(); println!("{n} edge {tr:?}"); assert!(b.shapes.is_empty() && tr.windows(2).all(|w| w[1] < w[0]) && tr[0] <= 2800);
                for (m, _) in &b.lods { let top = |a: f32, b: f32| m.verts.iter().filter(|v| (a..b).contains(&(v.p().z / half))).map(|v| v.p().y).fold(0.0, f32::max); let (inner, outer) = (top(-0.5, 0.2), top(-1.7, -1.25)); println!("   high at the field {inner:.2}, outside {outer:.2}"); assert!(outer < inner * if n.contains("reed") { 0.80 } else { 0.72 }); assert!(m.verts.iter().all(|v| { let p = v.p(); p.is_finite() && p.y >= -0.01 && p.x.abs() < half + 0.75 && p.z < 2.6 && p.z > -1.5 * half - 0.75 && (p.y > 0.02 || v.wind < 12) })) } continue } if b.lods.len() == 4 { let near = b.lods.remove(0); let (t, v) = (near.0.tris(), near.0.verts.len()); println!("{n} nearest {t} tris, {v} verts"); assert!(near.1 < b.lods[0].1 && t <= if n.ends_with("_a") { if n.contains("maize") { 13000 } else { 11800 } } else if n.contains("maize") { 3300 } else { 2950 }, "{n} nearest {t}"); assert!(near.0.verts.iter().all(|v| v.p().is_finite() && v.p().y >= -0.01 && v.p().x.abs().max(v.p().z.abs()) < if n.ends_with("_a") { 2.75 } else { 1.75 }), "{n} nearest bounds") } let tr: Vec<usize> = b.lods.iter().map(|l| l.0.tris()).collect(); let big = n.ends_with("_a"); println!("{n} {tr:?}");
            let low = ["lavender", "poppy", "stubble"].iter().any(|k| n.contains(k)); assert!(b.shapes.is_empty() && tr.len() == 3 && b.lods[2].1 >= 900.0); assert!(tr[0] <= if big { 1560 } else { 420 } && tr[1] <= if big { if low { 560 } else { 340 } } else { if low { 170 } else { 100 } } && tr[2] <= if low { 156 } else { 92 } && tr[2] < tr[1] && tr[1] < tr[0], "{n} {tr:?}");
            let full = match n.split('_').nth(1).unwrap() { "wheat" | "barley" | "maize" | "sunflower" | "reed" => 1.2, "maze" => 2.4, "lavender" | "poppy" => 0.6, _ => 0.2f32 }; let half = if big { 2.0 } else { 1.0 };
            let top = b.lods[0].0.verts.iter().map(|v| v.p().y).fold(0.0, f32::max); assert!((top / full - 1.0).abs() < 0.16, "{n} is {top} m tall, not {full}"); /* roof and the closed wall under it; the cut-out cards in front of that wall may be lower */ let lo = b.lods[2].0.verts.iter().filter(|v| v.mat == Mat::Flat as u8 || (Vec2::from(v.uv) - OPAQUE).length() < 0.08).map(|v| v.p().y).filter(|y| *y > 0.0).fold(f32::MAX, f32::min); assert!(low || lo >= full * if full > 1.05 { 0.96 } else { COVER } - 1e-3, "{n}: far canopy drops to {lo}, players would stick out");
            // whoever walks through a crop must show from outside at 40 m: every level carries the bending weight, full at the top and none at the root
            for (i, (m, _)) in f().lods.iter().enumerate() { let y = m.verts.iter().map(|v| v.p().y).fold(0.0, f32::max); let top = m.verts.iter().filter(|v| v.p().y > y * 0.85).map(|v| v.wind).min().unwrap(); let foot = m.verts.iter().filter(|v| v.p().y < 0.03).map(|v| v.wind).max().unwrap_or(0); let cells = m.verts.iter().filter(|v| v.p().y > y * 0.85).map(|v| ((v.p().x * 4.0).round() as i32, (v.p().z * 4.0).round() as i32)).collect::<std::collections::HashSet<_>>().len(); println!("{n} level {i}: bend top {top}, foot {foot}, {cells} separate points on top"); assert!(top > foot && (top as f32) + 1.0 /* stored rounded down to whole steps */ > 0.75 * f_wind(n));
                // the renderer fades solid parts right before the camera only when they move in the wind: no solid triangle may be still on all three corners
                assert!(m.idx.chunks_exact(3).all(|t| { let v = [0, 1, 2].map(|k| &m.verts[t[k] as usize]); v[0].mat != Mat::Flat as u8 || v.iter().any(|v| v.wind > 0) }), "{n} level {i}: a solid triangle that would never fade") }
            for (m, _) in &b.lods { assert!(m.verts.iter().all(|v| v.p().is_finite() && v.p().y >= -0.01 && v.p().x.abs().max(v.p().z.abs()) < half + 0.75), "{n} bounds") } }
    }
}
