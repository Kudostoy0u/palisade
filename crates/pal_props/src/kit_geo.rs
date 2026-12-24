//! Low-poly architectural geometry: chamfered boards that share normals (cheap soft edges), relief sheets with holes
//! (lap siding, logs, ribs, battens), convex plates, and an occluder-aware AO bake.
use pal_core::material::Mat;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use rayon::prelude::*;

pub const NX: u8 = 1;
pub const PX: u8 = 2;
pub const NY: u8 = 4;
pub const PY: u8 = 8;
pub const NZ: u8 = 16;
pub const PZ: u8 = 32;

/// Surface finish. `h` = grain/courses run horizontally even though the texture runs along V.
#[derive(Clone, Copy, Debug)]
pub struct Paint { pub mat: Mat, pub col: [u8; 3], pub flag: u8, pub h: bool, pub emis: u8 }
/// Fixed-colour finish (flag bit1, so WorldObject.tint never touches it).
pub const fn fixed(mat: Mat, r: u8, g: u8, b: u8) -> Paint { Paint { mat, col: [r, g, b], flag: 2, h: false, emis: 0 } }
/// Primary finish, recoloured by WorldObject.tint.
pub const fn prim(mat: Mat, r: u8, g: u8, b: u8) -> Paint { Paint { mat, col: [r, g, b], flag: 1, h: false, emis: 0 } }
impl Paint {
    pub const fn horiz(mut self) -> Self { self.h = true; self }
    pub fn k(mut self, k: f32) -> Self { self.col = mul_rgb(self.col, k); self }
    pub const fn mat(mut self, m: Mat) -> Self { self.mat = m; self }
}

#[derive(Clone, Copy, Debug)]
pub struct Rect { pub x0: f32, pub x1: f32, pub y0: f32, pub y1: f32 }
pub const fn rect(x0: f32, x1: f32, y0: f32, y1: f32) -> Rect { Rect { x0, x1, y0, y1 } }
impl Rect {
    pub fn grow(self, x: f32, y: f32) -> Rect { rect(self.x0 - x, self.x1 + x, self.y0 - y, self.y1 + y) }
    pub fn w(&self) -> f32 { self.x1 - self.x0 }
    pub fn cx(&self) -> f32 { (self.x0 + self.x1) * 0.5 }
}

/// One straight piece of a relief profile: position t along the profile axis, outward depth d, normal (along t, outward).
#[derive(Clone, Copy, Debug)]
pub struct Seg { pub t0: f32, pub d0: f32, pub t1: f32, pub d1: f32, pub n0: Vec2, pub n1: Vec2, pub paint: Paint }
pub fn seg(t0: f32, d0: f32, t1: f32, d1: f32, paint: Paint) -> Seg {
    let n = vec2(-(d1 - d0), t1 - t0).normalize_or(Vec2::Y); Seg { t0, d0, t1, d1, n0: n, n1: n, paint }
}
fn jit(i: usize, seed: u32, amt: f32) -> f32 { 1.0 + (hash2(i as i32, seed as i32, 91) - 0.5) * 2.0 * amt }

/// Overlapping laps (siding, shingles) climbing along +t. Lower edge proud, upper edge tucked in; lips overlap so no cracks can open.
pub fn laps(t0: f32, t1: f32, n: usize, out: f32, inn: f32, p: Paint, var: f32, seed: u32) -> Vec<Seg> {
    let h = (t1 - t0) / n as f32; let mut v = vec![];
    for i in 0..n { let (a, b) = (t0 + i as f32 * h, t0 + (i + 1) as f32 * h); let q = p.k(jit(i, seed, var));
        v.push(Seg { n0: vec2(-1.0, 0.25).normalize(), n1: vec2(-1.0, 0.25).normalize(), ..seg(a, inn - 0.004, a, out, q.k(0.78)) });
        v.push(seg(a, out, b, inn, q)); }
    v
}
/// Flat field at depth 0 with raised ribs/battens: rib width w, slope run s (0 = square), height h, one centred in each of n bays.
pub fn ribs(t0: f32, t1: f32, n: usize, w: f32, s: f32, h: f32, field: Paint, rib: Paint, var: f32, seed: u32) -> Vec<Seg> {
    let per = (t1 - t0) / n as f32; let mut v = vec![]; let mut at = t0;
    for i in 0..n { let c = t0 + (i as f32 + 0.5) * per; let (a, b) = (c - w * 0.5, c + w * 0.5); let f = field.k(jit(i, seed, var)); let r = rib.k(jit(i, seed + 5, var));
        v.push(seg(at, 0.0, a - s, 0.0, f)); v.push(seg(a - s, 0.0, a, h, r)); v.push(seg(a, h, b, h, r)); v.push(seg(b, h, b + s, 0.0, r)); at = b + s; }
    v.push(seg(at, 0.0, t1, 0.0, field.k(jit(0, seed, var)))); v
}
/// Stacked round logs with recessed chinking.
pub fn logs(t0: f32, t1: f32, n: usize, arc: usize, bulge: f32, back: f32, p: Paint, chink: Paint, seed: u32) -> Vec<Seg> {
    let h = (t1 - t0) / n as f32; let g = 0.022; let mut v = vec![]; let mut prev = t0;
    for i in 0..n { let (a, b) = (t0 + i as f32 * h + g, t0 + (i + 1) as f32 * h - g); v.push(seg(prev, back, a, back, chink)); let q = p.k(jit(i, seed, 0.09));
        let pt = |k: usize| { let f = k as f32 / arc as f32; let ang = (f - 0.5) * 2.5; let m = 1.25f32; (a + (b - a) * (ang.sin() / m.sin() * 0.5 + 0.5), back + bulge * (ang.cos() - m.cos()) / (1.0 - m.cos()), vec2(ang.sin(), ang.cos())) };
        for k in 0..arc { let (p0, p1) = (pt(k), pt(k + 1)); v.push(Seg { t0: p0.0, d0: p0.1, t1: p1.0, d1: p1.1, n0: p0.2, n1: p1.2, paint: q }) } prev = b; }
    v.push(seg(prev, back, t1, back, chink)); v
}
pub fn flat(t0: f32, t1: f32, p: Paint) -> Vec<Seg> { vec![seg(t0, 0.0, t1, 0.0, p)] }

/// Painted wood textures show n boards side by side. Trim up to 0.62 m wide is fitted inside ONE painted board so no stray seam runs along it.
/// Returns (u per metre, centre u) for a face `w` metres across; `h` in 0..1 picks the board.
fn one_board(m: Mat, w: f32, h: f32) -> Option<(f32, f32)> {
    let n = match m { Mat::WoodPainted | Mat::WoodPlanks => 8.0f32, Mat::WoodRough => 6.0, _ => return None }; if !(1e-4..=0.62).contains(&w) { return None }
    let f = (w * n / m.info().tile_m).min(0.86) / n; Some((f / w, ((h * n).floor().min(n - 1.0) + 0.5) / n))
}

/// Placement of a relief sheet. Outward = side * Z; the surface sits at |z| = off + d.
pub struct Sheet<'a> {
    pub side: f32, pub off: f32,
    /// true: profile runs along Y (laps, logs); false: along X (ribs, battens)
    pub along_y: bool,
    pub segs: &'a [Seg],
    /// extent on the other axis
    pub c0: f32, pub c1: f32,
    pub holes: &'a [Rect],
    /// trim width around holes; AO support loops are placed outside it. Negative: no support loops at all
    pub cw: f32,
    /// keep points with n.dot(p) <= c
    pub clip: Option<(Vec2, f32)>,
    /// full panel size used to snap texture repeats so neighbours line up
    pub fit: Vec2,
}

#[derive(Default)]
pub struct G { pub m: MeshData, pub lod: u8, /// extra vertex rows (heights) in outside sheets, for shading that fades upward
    pub rows: Vec<f32> }
#[derive(Clone, Copy)]
struct Pv { p: Vec2, d: f32, n: Vec3 }

impl G {
    pub fn new(lod: u8) -> Self { G { m: MeshData::new(), lod, rows: vec![] } }
    fn push(&mut self, p: Vec3, n: Vec3, uv: Vec2, pt: Paint) -> u32 {
        let mut v = Vertex::new(p, n, uv); v.mat = pt.mat as u8; v.col = [pt.col[0], pt.col[1], pt.col[2], 255]; v.flags = pt.flag; v.emis = pt.emis; self.m.verts.push(v); self.m.verts.len() as u32 - 1
    }
    /// Convex fan, flipped to agree with the supplied normals. uv already in texture tiles.
    pub fn fan(&mut self, pts: &[(Vec3, Vec3, Vec2)], pt: Paint) {
        if pts.len() < 3 { return } let id: Vec<u32> = pts.iter().map(|q| self.push(q.0, q.1, q.2, pt)).collect(); self.wind(&id);
    }
    fn wind(&mut self, id: &[u32]) {
        let vs: Vec<(Vec3, Vec3)> = id.iter().map(|i| { let v = self.m.verts[*i as usize]; (v.p(), v.n()) }).collect(); let cr = |k: usize| (vs[k].0 - vs[0].0).cross(vs[k + 1].0 - vs[0].0);
        let g: Vec3 = (1..id.len() - 1).map(cr).sum(); let n: Vec3 = vs.iter().map(|v| v.1).sum(); if g.length_squared() < 1e-14 { return } let f = g.dot(n) < 0.0;
        for k in 1..id.len() - 1 { if cr(k).length_squared() < 1e-14 { continue } if f { self.m.idx.extend([id[0], id[k + 1], id[k]]) } else { self.m.idx.extend([id[0], id[k], id[k + 1]]) } }
    }
    /// Planar quad with metre-projected UVs.
    pub fn quad(&mut self, p: [Vec3; 4], n: Vec3, pt: Paint) { self.poly(&p, n, pt) }
    pub fn poly(&mut self, p: &[Vec3], n: Vec3, pt: Paint) {
        let k = 1.0 / pt.mat.info().tile_m; let a = n.abs();
        let q: Vec<_> = p.iter().map(|&p| { let mut uv = if a.y > a.x && a.y > a.z { vec2(p.x, p.z) } else if a.x > a.z { vec2(p.z * -n.x.signum(), -p.y) } else { vec2(p.x * n.z.signum(), -p.y) }; if pt.h { uv = vec2(uv.y, uv.x) } (p, n, uv * k) }).collect(); let mut q = q; let (a, b) = q.iter().fold((f32::MAX, f32::MIN), |a, v: &(Vec3, Vec3, Vec2)| (a.0.min(v.2.x), a.1.max(v.2.x))); if let Some((s, c)) = one_board(pt.mat, (b - a) / k, 0.4) { for v in &mut q { v.2.x = c + (v.2.x - (a + b) * 0.5) / k * s } } self.fan(&q, pt)
    }
    /// Chamfered board. `omit`: faces not emitted (hidden against something); `square`: faces emitted without chamfer (panel seams).
    /// 44 tris for a full board, 26 when one side is hidden. LOD1+ drops chamfers. Grain follows the longest side.
    pub fn board(&mut self, a: Vec3, b: Vec3, bev: f32, omit: u8, square: u8, pt: Paint) {
        let (lo, hi) = (a.min(b), a.max(b)); let e = hi - lo; if e.min_element() < 1e-5 { return }
        let bev = if self.lod > 0 { 0.0 } else { (bev * 1.6).min(e.min_element() * 0.45) }; let h = hash2((lo.x * 97.0) as i32 + (lo.z * 31.0) as i32, (lo.y * 89.0) as i32, 5); let pt = pt.k(1.0 + (h - 0.5) * 0.07);
        let g = if e.x >= e.y && e.x >= e.z { 0 } else if e.y >= e.z { 1 } else { 2 }; let tile = 1.0 / pt.mat.info().tile_m; let uo = vec2(h * 3.7, h * 7.3);
        let bit = |ax: usize, s: usize| 1u8 << (ax * 2 + s); let no = omit | square; let ch = |ax: usize, s: usize| bev > 0.0 && no & bit(ax, s) == 0;
        let bound = |ax: usize, s: usize| if s == 0 { lo[ax] } else { hi[ax] }; let sg = |s: usize| if s == 0 { -1.0f32 } else { 1.0 };
        let mut vid = [[u32::MAX; 4]; 6];
        for ax in 0..3 { let (u, v) = ((ax + 1) % 3, (ax + 2) % 3); for s in 0..2 { if omit & bit(ax, s) != 0 { continue }
            for k in 0..4 { let (su, sv) = (k & 1, k >> 1); let mut p = Vec3::ZERO; p[ax] = bound(ax, s); p[u] = bound(u, su) - if ch(ax, s) && ch(u, su) { sg(su) * bev } else { 0.0 }; p[v] = bound(v, sv) - if ch(ax, s) && ch(v, sv) { sg(sv) * bev } else { 0.0 };
                let mut n = Vec3::ZERO; n[ax] = sg(s); let uv = if ax == g { vec2(p[u], p[v]) } else { vec2(p[if u == g { v } else { u }], -p[g]) }; vid[ax * 2 + s][k] = self.push(p, n, { let ac = if u == g { v } else { u }; match one_board(pt.mat, e[ac], h) { Some((s, c)) if ax != g => vec2(c + (p[ac] - (lo[ac] + hi[ac]) * 0.5) * s, -p[g] * tile + uo.y), _ => uv * tile + uo } }, pt); }
            let q = vid[ax * 2 + s]; self.wind(&[q[0], q[1], q[3], q[2]]); } }
        // vertex of face (ax,s) at the corner whose sign on axis o1 is s1 and on the remaining axis is s2
        let at = |ax: usize, s: usize, o1: usize, s1: usize, s2: usize| { let u = (ax + 1) % 3; let (su, sv) = if o1 == u { (s1, s2) } else { (s2, s1) }; vid[ax * 2 + s][su + sv * 2] };
        for (x, y) in [(0usize, 1usize), (1, 2), (0, 2)] { for s in 0..2 { for t in 0..2 { if !(ch(x, s) && ch(y, t)) { continue }
            let q = [at(x, s, y, t, 0), at(x, s, y, t, 1), at(y, t, x, s, 1), at(y, t, x, s, 0)]; if bev > 0.015 { self.edge(&q) } else { self.wind(&q) } } } }
        for s in 0..8usize { let (i, j, k) = (s & 1, s >> 1 & 1, s >> 2); if ch(0, i) && ch(1, j) && ch(2, k) { let q = [at(0, i, 1, j, k), at(1, j, 0, i, k), at(2, k, 0, i, j)]; if bev > 0.015 { self.edge(&q) } else { self.wind(&q) } } }
    }
    /// A chamfer face of its own: worn a little lighter than the board, so the edge draws a line in any light.
    fn edge(&mut self, q: &[u32]) { let c: Vec3 = q.iter().map(|i| self.m.verts[*i as usize].n()).sum::<Vec3>().normalize_or(Vec3::Y); let id: Vec<u32> = q.iter().map(|i| { let mut v = self.m.verts[*i as usize]; let n = v.n().lerp(c, 0.8).normalize_or(c); v.set_n(n); for k in 0..3 { v.col[k] = (v.col[k] as f32 * 1.1 + 6.0).min(255.0) as u8 } self.m.verts.push(v); self.m.verts.len() as u32 - 1 }).collect(); self.wind(&id) }
    /// Convex plate standing proud of a wall face: polygon in XY, from |z| = off to off + depth on `side`, chamfered front, no back.
    pub fn plate(&mut self, poly: &[Vec2], side: f32, off: f32, depth: f32, bev: f32, pt: Paint) {
        let n = poly.len(); let bev = if self.lod > 0 { 0.0 } else { bev }; let c = poly.iter().copied().sum::<Vec2>() / n as f32; let mut p = poly.to_vec(); let ar: f32 = (0..n).map(|i| p[i].perp_dot(p[(i + 1) % n])).sum(); if ar < 0.0 { p.reverse() }
        let k = 1.0 / pt.mat.info().tile_m; let dir = { let mut best = Vec2::X; let mut l = 0.0; for i in 0..n { let d = p[(i + 1) % n] - p[i]; if d.length() > l { l = d.length(); best = d.normalize() } } best }; let hh = hash2((c.x * 97.0) as i32, (c.y * 89.0) as i32, 7); let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |a, q| { let d = (*q - c).dot(dir.perp()); (a.0.min(d), a.1.max(d)) }); let fit = one_board(pt.mat, hi - lo, hh); let edge = one_board(pt.mat, depth, hh);
        let uv = |q: Vec2| { let d = vec2((q - c).dot(dir.perp()), (q - c).dot(dir)); match fit { Some((s, m)) => vec2(m + (d.x - (lo + hi) * 0.5) * s, d.y * k + hh * 3.7), None => d * k + c * 0.37 } };
        let en: Vec<Vec2> = (0..n).map(|i| -(p[(i + 1) % n] - p[i]).normalize_or_zero().perp()).collect();
        let ins: Vec<Vec2> = (0..n).map(|i| { let (a, b) = (en[(i + n - 1) % n], en[i]); let m = (a + b).normalize_or(a); p[i] - m * (bev / m.dot(a).max(0.4)) }).collect();
        let z = |d: f32| side * (off + d); let f: Vec<_> = ins.iter().map(|q| (q.extend(z(depth)), Vec3::Z * side, uv(*q))).collect(); self.fan(&f, pt);
        for i in 0..n { let j = (i + 1) % n; let e = en[i].extend(0.0); let l = p[i].distance(p[j]); let s = |t: f32, w: f32| match edge { Some((q, m)) => vec2(m + (w - depth * 0.5) * q, t * k + hh * 3.7), None => vec2(w, t) * k };
            self.fan(&[(p[i].extend(z(0.0)), e, s(0.0, 0.0)), (p[j].extend(z(0.0)), e, s(l, 0.0)), (p[j].extend(z(depth - bev)), e, s(l, depth)), (p[i].extend(z(depth - bev)), e, s(0.0, depth))], pt);
            if bev > 0.0 { let f = Vec3::Z * side; self.fan(&[(p[i].extend(z(depth - bev)), e, s(0.0, 0.0)), (p[j].extend(z(depth - bev)), e, s(l, 0.0)), (ins[j].extend(z(depth)), f, s(l, bev)), (ins[i].extend(z(depth)), f, s(0.0, bev))], pt) } }
    }
    pub fn sheet(&mut self, s: &Sheet) {
        let full = s.segs.len() <= 5; let ax = |r: &Rect| if s.along_y { (r.y0, r.y1, r.x0, r.x1) } else { (r.x0, r.x1, r.y0, r.y1) };
        let ao = 0.28; let sup = |r: &Rect, v: &mut Vec<f32>, t: bool| { let q = ax(r); let (a, b) = if t { (q.0, q.1) } else { (q.2, q.3) }; v.extend([a - s.cw - ao, b + s.cw + ao]); if full && s.holes.len() == 1 && self.lod == 0 { v.extend([a - s.cw * 0.9, b + s.cw * 0.9]) } }; let sup_on = s.cw >= 0.0 && self.lod < 2; let relief_sup = self.lod == 0 && s.holes.len() == 1;
        let mut tc: Vec<f32> = vec![]; let mut cc: Vec<f32> = vec![]; for h in s.holes { let q = ax(h); tc.extend([q.0, q.1]); cc.extend([q.2, q.3]); if sup_on { if full { sup(h, &mut tc, true) } if full || relief_sup { sup(h, &mut cc, false) } } }
        // support loops along the panel border keep contact shadows from smearing over the whole field
        if full && sup_on { if let (Some(f), Some(l)) = (s.segs.first(), s.segs.last()) { if l.t1 - f.t0 > 3.0 { tc.extend([f.t0 + 0.4, l.t1 - 0.65]); if s.segs.len() == 2 { tc.extend([f.t1 - 0.2, f.t1 + 0.25]) } } if s.c1 - s.c0 > 2.0 { cc.extend([s.c0 + 0.55, s.c1 - 0.55]) } } }
        // shade hidden behind a rail or dado must not spread over the field next to it
        if full && sup_on && self.lod == 0 && s.side > 0.0 && s.segs.len() > 2 { for w in s.segs.windows(2) { tc.push(w[0].t1 + 0.14) } }
        let rows = s.side < 0.0 && !self.rows.is_empty(); if rows { if s.along_y { tc.extend(&self.rows) } else { cc.extend(&self.rows) } }
        let cut = |a: f32, b: f32, c: &[f32]| -> Vec<f32> { let mut v = vec![a]; let mut c: Vec<f32> = c.iter().copied().filter(|x| *x > a + 1e-3 && *x < b - 1e-3).collect(); c.sort_by(f32::total_cmp); let keep: Vec<f32> = s.holes.iter().map(ax).flat_map(|q| [q.0, q.1, q.2, q.3]).collect(); let hard = |x: f32| keep.iter().any(|k| (k - x).abs() < 1e-4); c.dedup_by(|a, b| (*a - *b).abs() < 1e-3); let mut o: Vec<f32> = vec![]; for x in c { if !hard(x) && (x - a < 0.12 || b - x < 0.12 || o.last().is_some_and(|l| x - l < 0.12)) { continue } if hard(x) { while o.last().is_some_and(|l| !hard(*l) && x - l < 0.12) { o.pop(); } } o.push(x) } v.extend(o); v.push(b); v };
        // texture origin at the sheet corner, so relief steps land on the painted board and course lines
        let t_first = s.segs.first().map_or(0.0, |g| g.t0); let org = if s.along_y { vec2(s.c0, t_first) } else { vec2(t_first, s.c0) };
        for g in s.segs { let lip = (g.t1 - g.t0).abs() < 1e-5; let ts = if lip { vec![g.t0, g.t1] } else { cut(g.t0, g.t1, &tc) };
            for w in ts.windows(2) { let mid = (w[0] + w[1]) * 0.5; let act: Vec<(f32, f32)> = s.holes.iter().map(ax).filter(|q| mid > q.0 && mid < q.1).map(|q| (q.2, q.3)).collect(); let drip = self.lod == 0 && s.along_y && s.cw >= 0.0 && s.holes.iter().any(|h| mid < h.y0 && mid > h.y0 - if s.holes.len() > 1 { 0.22 } else { 0.62 }); // streaks need vertices
                let cs = if full || rows && !s.along_y { cut(s.c0, s.c1, &cc) } else if act.is_empty() && !drip { vec![s.c0, s.c1] } else { cut(s.c0, s.c1, &cc) };
                for c in cs.windows(2) { let cm = (c[0] + c[1]) * 0.5; if act.iter().any(|q| cm > q.0 && cm < q.1) { continue }
                    let pv = |t: f32, e: usize, c: f32| { let f = if lip { e as f32 } else { (t - g.t0) / (g.t1 - g.t0) }; let (d, n) = (lerp(g.d0, g.d1, f), g.n0.lerp(g.n1, f)); if s.along_y { Pv { p: vec2(c, t), d, n: vec3(0.0, n.x, n.y * s.side) } } else { Pv { p: vec2(t, c), d, n: vec3(n.x, 0.0, n.y * s.side) } } };
                    let mut poly = vec![pv(w[0], 0, c[0]), pv(w[0], 0, c[1]), pv(w[1], 1, c[1]), pv(w[1], 1, c[0])];
                    if let Some((cn, cd)) = s.clip { let mut o = vec![]; for i in 0..poly.len() { let (a, b) = (poly[i], poly[(i + 1) % poly.len()]); let (da, db) = (cn.dot(a.p) - cd, cn.dot(b.p) - cd); if da <= 0.0 { o.push(a) } if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) { let f = da / (da - db); o.push(Pv { p: a.p.lerp(b.p, f), d: lerp(a.d, b.d, f), n: a.n.lerp(b.n, f) }) } } poly = o; }
                    if poly.len() < 3 { continue } let ti = g.paint.mat.info().tile_m; let rep = |len: f32| (len / ti).round().max(1.0) / len; let (ku, kv) = (rep(s.fit.x), rep(s.fit.y));
                    let q: Vec<_> = poly.iter().map(|v| { let (u, w) = ((v.p.x - org.x) * s.side * ku, -(v.p.y - org.y + if lip { v.d } else { 0.0 }) * kv); (v.p.extend(s.side * (s.off + v.d)), v.n.normalize_or(Vec3::Z * s.side), if g.paint.h { vec2(-w, u) } else { vec2(u, w) }) }).collect(); self.fan(&q, g.paint);
                } } }
    }
    /// Build with `f` in a local frame, then transform.
    pub fn xf(&mut self, m: Mat4, f: impl FnOnce(&mut G)) { let mut g = G::new(self.lod); f(&mut g); self.m.append(&g.m.transform(m)); }
    /// Closed convex profile (points are (y, z)) swept along X.
    pub fn sweep_x(&mut self, prof: &[Vec2], x0: f32, x1: f32, pt: Paint, smooth: bool) {
        let n = prof.len(); let ar: f32 = (0..n).map(|i| prof[i].perp_dot(prof[(i + 1) % n])).sum(); let sg = if ar > 0.0 { 1.0 } else { -1.0 }; let k = 1.0 / pt.mat.info().tile_m;
        let en: Vec<Vec2> = (0..n).map(|i| -(prof[(i + 1) % n] - prof[i]).normalize_or_zero().perp() * sg).collect(); let mut l = 0.0;
        for i in 0..n { let j = (i + 1) % n; let (n0, n1) = if smooth { ((en[(i + n - 1) % n] + en[i]).normalize_or(en[i]), (en[i] + en[j]).normalize_or(en[i])) } else { (en[i], en[i]) }; let d = prof[i].distance(prof[j]);
            let v = |x: f32, q: Vec2, n: Vec2, u: f32| (vec3(x, q.x, q.y), vec3(0.0, n.x, n.y), vec2(u, -x) * k); self.fan(&[v(x0, prof[i], n0, l), v(x1, prof[i], n0, l), v(x1, prof[j], n1, l + d), v(x0, prof[j], n1, l + d)], pt); l += d; }
        for (x, s) in [(x0, -1.0), (x1, 1.0)] { let q: Vec<_> = prof.iter().map(|q| (vec3(x, q.x, q.y), Vec3::X * s, *q * k)).collect(); self.fan(&q, pt) }
    }
    /// Glass pane in an XY rectangle (both faces; one at LOD2).
    pub fn glass(&mut self, r: Rect, z: f32, pt: Paint) { let n = if self.lod > 1 { 1 } else { 2 }; for s in [-1.0f32, 1.0].into_iter().take(n) { let z = z + s * 0.004; self.quad([vec3(r.x0, r.y0, z), vec3(r.x1, r.y0, z), vec3(r.x1, r.y1, z), vec3(r.x0, r.y1, z)], Vec3::Z * s, pt) } }

    /// Ray-traced AO using this mesh plus extra occluders (the room the panel will sit in). Glass neither occludes nor is occluded.
    pub fn bake(mut self, dist: f32, occ: &MeshData) -> MeshData {
        let gl = Mat::Glass as u8; let mut o = self.m.clone(); o.idx = self.m.idx.chunks(3).filter(|t| self.m.verts[t[0] as usize].mat != gl).flatten().copied().collect(); o.append(occ);
        let bvh = TriBvh::new(&o); let (a, b) = self.m.bounds(); let c = (a + b) * 0.5; let mut rng = Rng::new(7); let rays = if self.lod == 0 { 64 } else { 32 }; let dirs: Vec<Vec3> = (0..rays).map(|_| rng.on_sphere()).collect();
        self.m.verts.par_iter_mut().for_each(|v| { if v.mat == gl || v.emis > 0 { return } let n = v.n(); let p = v.p(); let o = p + n * 0.012 + (c - p).clamp_length_max(0.008); let mut s = 0.0;
            for d in &dirs { let d = (*d * 0.98 + n).normalize_or(n); if let Some(t) = bvh.hit(o, d, dist) { s += 1.0 - (t / dist).powf(0.7) } }
            let ao = (1.0 - s / rays as f32 * 0.8).clamp(0.45, 1.0); v.col[3] = (255.0 * ao) as u8; });
        self.m
    }
}
/// Weather on exterior cladding: splash above the base, a damp shade under the eave and streaks below each sill.
/// At the ends of a panel dirt follows the same line on every panel (`edge_mix`), so two neighbours meet without a seam.
pub fn weather(m: &mut MeshData, sills: &[Rect], y0: f32, y1: f32, base: f32) {
    let tone = |x: f32, y: f32, edge: bool| -> [f32; 3] {
        let n = if edge { 0.5 } else { noise2p(vec2(x * 1.3, y * 0.7), 0, 41) * 0.5 + noise2p(vec2(x * 4.1, 3.0), 0, 43) * 0.5 }; let lo = 1.0 - smoothstep(0.0, 0.62 + n * 0.18, y - y0); let hi = smoothstep(y1 - 0.55, y1 - 0.1, y) * 0.09;
        let drip = sills.iter().map(|r| { let d = r.y0 - y; if !(0.0..0.7).contains(&d) { return 0.0 } let e = smoothstep(r.x0 - 0.22, r.x0 + 0.02, x) * (1.0 - smoothstep(r.x1 - 0.02, r.x1 + 0.22, x)); let c = (1.0 - ((x - r.x0).abs().min((x - r.x1).abs()) / 0.3).min(1.0)) * 0.9; /* water leaves a sill at its ends */ e * (1.0 - d / 0.7) * (0.6 + n * 0.4 + c) }).fold(0.0f32, f32::max);
        let dirt = (lo * base + drip * 0.17).min(0.4); [1.0 - dirt * 0.85 - hi, 1.0 - dirt - hi, 1.0 - dirt * 1.3 - hi * 0.85] };
    for v in &mut m.verts { let role = v.flags >> 2; if role != 1 && role != 2 || v.pos[2] > 0.0 { continue } let (x, y) = (v.pos[0], v.pos[1]); let edge = x.abs() > 2.49;
        let k = if edge && y0 < 0.5 { let (a, b, f) = edge_mix(y); let up = |r: f32| if r == 0.4 { 0.6 } else { r }; /* splash dirt ends at 0.7: taken at 0.4 it would run up the whole joint */ let (p, q) = (tone(x, up(a), true), tone(x, up(b), true)); [0, 1, 2].map(|c| lerp(p[c], q[c], f)) } else { tone(x, y, edge) }; for c in 0..3 { v.col[c] = (v.col[c] as f32 * k[c]).clamp(0.0, 255.0) as u8 } }
}
/// The rows of points every flat 4 m panel has at its ends (`sheet` puts them there). A panel with an opening has more; what is baked at those has to lie on the straight line between these four.
/// Returns the row below `y`, the row above and the share of the upper one.
pub fn edge_mix(y: f32) -> (f32, f32, f32) { const ROWS: [f32; 4] = [0.0, 0.4, 3.35, 4.0]; let i = ROWS[1..3].iter().filter(|r| y >= **r).count(); (ROWS[i], ROWS[i + 1], ((y - ROWS[i]) / (ROWS[i + 1] - ROWS[i])).clamp(0.0, 1.0)) }
/// Horizontal occluder rectangle for bakes.
pub fn occluder(x0: f32, x1: f32, z0: f32, z1: f32, y: f32) -> MeshData { let mut g = G::new(0); g.quad([vec3(x0, y, z0), vec3(x1, y, z0), vec3(x1, y, z1), vec3(x0, y, z1)], Vec3::Y, fixed(Mat::Flat, 255, 255, 255)); g.m }
