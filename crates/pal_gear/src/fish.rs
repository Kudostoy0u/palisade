//! Fishing: the tide rod and the catch. All species are inventions of the Shoals.
//!
//! A fish is drawn in side view, in units of its own length: `s` runs from the nose (0) to the end of the tail fin (1), `y` up. `Hull` gives the
//! body surface for any (s, y); gill covers, plates, stripes, eyes and crust are laid ON that surface, so they fit every body.
//! Mesh space: palm at the origin just ahead of the tail, head towards -Z, back +Y. +X is the show side (both eyes of the Lantern Dab are there).
use crate::{style::*, tk::*, Built, Entry};
use pal_core::math::{fbm3, hash2, lerp, saturate, smoothstep, Rng};
use pal_core::mesh::rgb;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub fn list() -> Vec<Entry> {
    vec![("gear/tide_rod", tide_rod as fn() -> Built), ("gear/fish_sprat", sprat), ("gear/fish_dab", dab), ("gear/fish_bream", bream), ("gear/fish_brass", brasscheek),
        ("gear/fish_wireling", wireling), ("gear/fish_char", squall_char), ("gear/fish_perch", glass_perch)]
}

/// How each fish lies on the ground: (mesh, height of the mesh origin above the ground, shift along Z that centres it).
pub const FISH_REST: [(&str, f32, f32); 7] = [("gear/fish_sprat", 0.0159, 0.0418), ("gear/fish_dab", 0.0242, 0.0777), ("gear/fish_bream", 0.0549, 0.1057), ("gear/fish_brass", 0.0492, 0.0828), ("gear/fish_wireling", 0.0401, 0.1716), ("gear/fish_char", 0.0389, 0.1233), ("gear/fish_perch", 0.0304, 0.0779)];
/// Transform that lays a fish on its left side at y = 0 (show side up, head still towards -Z, centred on the origin). Turn it about Y afterwards.
pub fn fish_rest(name: &str) -> Option<Mat4> { FISH_REST.iter().find(|r| r.0 == name).map(|r| Mat4::from_translation(vec3(0.0, r.1, r.2)) * Mat4::from_rotation_z(FRAC_PI_2)) }

// ---------- body surface ----------
fn hx(c: u32) -> Vec3 { let [r, g, b] = rgb(c); vec3(r as f32, g as f32, b as f32) / 255.0 }
fn tone(v: &mut Vertex, c: Vec3) { let c = c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0; v.col = [c.x as u8, c.y as u8, c.z as u8, 255]; }
/// Smooth curve through (position, value) keys, flat outside them.
fn key(k: &[(f32, f32)], t: f32) -> f32 {
    let n = k.len(); if n == 0 { return 0.0 } if t <= k[0].0 { return k[0].1 } if t >= k[n - 1].0 { return k[n - 1].1 }
    let i = k.iter().rposition(|q| q.0 <= t).unwrap_or(0).min(n - 2); let sl = |a: usize, b: usize| (k[b].1 - k[a].1) / (k[b].0 - k[a].0).max(1e-6); let m = |j: usize| sl(j.saturating_sub(1), (j + 1).min(n - 1));
    let d = k[i + 1].0 - k[i].0; let u = (t - k[i].0) / d.max(1e-6); let (u2, u3) = (u * u, u * u * u);
    k[i].1 * (2.0 * u3 - 3.0 * u2 + 1.0) + m(i) * d * (u3 - 2.0 * u2 + u) + k[i + 1].1 * (3.0 * u2 - 2.0 * u3) + m(i + 1) * d * (u3 - u2)
}
/// Superellipse body between a top and a bottom outline. `mouth` = (corner s, corner y, front y): ahead of the corner the lower jaw is a hull of its own.
struct Hull { top: Vec<(f32, f32)>, bot: Vec<(f32, f32)>, wid: Vec<(f32, f32)>, e: f32, mid: f32, mouth: Option<(f32, f32, f32)> }
/// Where a painter is: along the body, height, 0 belly .. 1 back, side, scale checker.
struct Q { s: f32, y: f32, up: f32, x: f32, par: bool }
impl Hull {
    fn new(top: &[(f32, f32)], bot: &[(f32, f32)], wid: &[(f32, f32)], e: f32, mid: f32, mouth: Option<(f32, f32, f32)>) -> Hull { Hull { top: top.to_vec(), bot: bot.to_vec(), wid: wid.to_vec(), e, mid, mouth } }
    fn t(&self, s: f32) -> f32 { key(&self.top, s) }
    fn b(&self, s: f32) -> f32 { let b = key(&self.bot, s); match self.mouth { Some((c, yc, y0)) if s < c + 0.016 => { let l = lerp(y0, yc, saturate(s / c)); lerp(l, b, smoothstep(c, c + 0.016, s)) } _ => b } }
    fn m(&self, s: f32) -> f32 { lerp(self.b(s), self.t(s), self.mid) }
    /// Half width at a point of the side view (0 on the outline).
    fn x(&self, s: f32, y: f32) -> f32 { let m = self.m(s); let h = if y > m { self.t(s) - m } else { m - self.b(s) }; let v = ((y - m) / h.max(1e-5)).abs().min(1.0); key(&self.wid, s) * (1.0 - v.powf(self.e)).max(0.0).powf(1.0 / self.e) }
    /// Point on the skin and its outward normal.
    fn at(&self, s: f32, y: f32, side: f32) -> (Vec3, Vec3) {
        let e = 0.006; let p = |s: f32, y: f32| vec3(self.x(s, y) * side, y, s); let n = (p(s, y + e) - p(s, y - e)).cross(p(s + e, y) - p(s - e, y)).normalize_or(Vec3::X); (p(s, y), if n.x * side < 0.0 { -n } else { n })
    }
    fn mesh(&self, st: &[f32], n: usize, mat: Mat, col: &dyn Fn(&Q) -> Vec3) -> MeshData {
        let mut m = MeshData::new(); let w = n as u32 + 1; let q = |c: f32| c.signum() * c.abs().powf(2.0 / self.e);
        for (j, &s) in st.iter().enumerate() { let (t, b, mid, wx) = (self.t(s), self.b(s), self.m(s), key(&self.wid, s)); let mut l = 0.0; let mut last = Vec3::ZERO;
            for i in 0..=n { let a = (i % n) as f32 / n as f32 * TAU; let (c, k) = (q(a.cos()), q(a.sin())); let p = vec3(k * wx, mid + c * if c > 0.0 { t - mid } else { mid - b }, s); if i > 0 { l += p.distance(last) } last = p;
                let mut v = Vertex::new(p, Vec3::Y, vec2(l, s)); tone(&mut v, col(&Q { s, y: p.y, up: (p.y - b) / (t - b).max(1e-5), x: p.x, par: (i + j) % 2 == 0 })); m.verts.push(v) } }
        for j in 0..st.len() as u32 - 1 { for i in 0..n as u32 { let a = j * w + i; if (i + j) % 2 == 0 { m.idx.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]) } else { m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]) } } }
        for (j, d) in [(0usize, -1.0f32), (st.len() - 1, 1.0)] { let s = st[j]; let r = key(&self.wid, s).min((self.t(s) - self.b(s)) * 0.5); let c = m.verts.len() as u32; let mut v = Vertex::new(vec3(0.0, self.m(s), s + d * r * 0.45), Vec3::Y, vec2(0.0, s));
            tone(&mut v, col(&Q { s, y: self.m(s), up: 0.5, x: 0.0, par: false })); m.verts.push(v); for i in 0..n as u32 { let a = j as u32 * w + i; if d < 0.0 { m.idx.extend([c, a + 1, a]) } else { m.idx.extend([c, a, a + 1]) } } }
        closed(m, mat)
    }
    /// Lower jaw under the mouth line: reaches `fwd` past the nose, hangs open by `open`, lips `gap` apart.
    fn jaw(&self, fwd: f32, open: f32, gap: f32) -> Hull {
        let (c, yc, y0) = self.mouth.unwrap_or((0.05, 0.0, 0.0)); let line = |s: f32| lerp(y0, yc, s / c); let (mut t, mut b, mut w) = (vec![], vec![], vec![]); let end = c + 0.075;
        for i in 0..=9 { let k = i as f32 / 9.0; let s = lerp(-fwd, end, k); let d = (c - s).max(0.0); let y = line(s.min(c)) - gap * saturate(d / c * 3.0) - open * d - (s - c).max(0.0) * 0.12; let r = saturate((s + fwd) / (c * 0.55)).sqrt(); let back = saturate((s - c) / 0.05);
            t.push((s, y)); b.push((s, lerp(y - gap.max(0.007), (key(&self.bot, s.max(0.0)) - open * d).min(y - 0.008), 0.45 + 0.55 * r) + 0.022 * back)); w.push((s, key(&self.wid, s.max(0.004)) * lerp(0.62, 0.97, r) * (1.0 - 0.32 * back))); }
        Hull { top: t, bot: b, wid: w, e: self.e, mid: 0.62, mouth: None }
    }
}
/// Outward winding for a closed part, and its material.
fn closed(mut m: MeshData, mat: Mat) -> MeshData {
    let c = m.verts.first().map_or(Vec3::ZERO, |v| v.p()); let vol: f32 = m.idx.chunks(3).map(|t| { let [a, b, d] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p() - c); a.dot(b.cross(d)) }).sum();
    if vol < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } for v in &mut m.verts { v.mat = mat as u8 } m
}
/// Outward winding for a piece laid on one flank.
fn facing(mut m: MeshData, dir: Vec3, mat: Mat) -> MeshData {
    let n: Vec3 = m.idx.chunks(3).map(|t| { let [a, b, d] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (b - a).cross(d - a) }).sum();
    if n.dot(dir) < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } for v in &mut m.verts { v.mat = mat as u8 } m
}
/// Station list: tight round the mouth corner, then even with a slight crowding towards the head.
fn stations(c: f32, end: f32, n: usize) -> Vec<f32> { let mut v = vec![0.0, c * 0.3, c * 0.65, c * 0.98]; for i in 0..n { let k = i as f32 / (n - 1) as f32; v.push(lerp(c + 0.016, end, lerp(k, k * k, 0.22))) } v }
/// Body and lower jaw with lips; the last stretch takes the colour of the tail root so that flesh runs into fin.
fn body(h: &Hull, st: &[f32], n: usize, jaw: (f32, f32, f32), mat: Mat, inner: u32, (lip, thick): (u32, f32), root: u32, col: &dyn Fn(&Q) -> Vec3) -> MeshData {
    let end = st.last().copied().unwrap_or(0.84); let col = |q: &Q| col(q).lerp(hx(root), smoothstep(end - 0.050, end - 0.004, q.s) * 0.9);
    let c = h.mouth.map_or(0.05, |m| m.0); let dark = hx(inner); let j = h.jaw(jaw.0, jaw.1, jaw.2); let js: Vec<f32> = [0.0, 0.12, 0.3, 0.52, 0.72, 1.0].iter().map(|k| lerp(-jaw.0, c + 0.075, *k)).collect();
    // the painter sees the jaw as part of the whole head: height measured on the full outline
    let up = |s: f32, y: f32| { let (b, t) = (key(&h.bot, s.max(0.0)), h.t(s)); saturate((y - b) / (t - b).max(1e-4)) };
    let m = h.mesh(st, n, mat, &|q| if q.s < c && q.up < 0.06 { dark } else { col(&Q { up: up(q.s, q.y), ..*q }) });
    let mut m = m; for sd in [1.0f32, -1.0] { let row = |k: &Hull, f: f32, u: f32| (0..=5).map(|i| { let s = lerp(-f * 0.8, c, i as f32 / 5.0); vec2(s, lerp(k.b(s), k.t(s), u)) }).collect::<Vec<_>>();
        m.append(&line(h, &row(h, 0.0, 0.16), sd, thick, thick * 0.55, mat, &|_| hx(lip) * 0.8, hx(lip))); m.append(&line(&j, &row(&j, jaw.0, 0.86), sd, thick, thick * 0.55, mat, &|_| hx(lip) * 0.8, hx(lip))); }
    m.with(j.mesh(&js, (n / 2).max(10) & !1, mat, &|q| if q.s < c + 0.01 && q.up > 0.90 { dark } else { col(&Q { up: up(q.s, q.y), ..*q }) }))
}

// ---------- pieces laid on the body ----------
/// Raised cover on the skin with a crisp rounded edge. `lift` = height; colour by (0 centre .. 1 edge, position).
fn cover(h: &Hull, o: &[Vec2], side: f32, lift: f32, mat: Mat, col: &dyn Fn(f32, Vec2) -> Vec3) -> MeshData {
    let c = o.iter().copied().sum::<Vec2>() / o.len() as f32; let n = o.len() as u32; let mut m = MeshData::new();
    for (r, k) in [(1.0f32, -0.5f32), (0.965, 0.75), (0.86, 1.0), (0.45, 1.12)] { for p in o { let q = c + (*p - c) * r; let (s, nn) = h.at(q.x, q.y, side); let mut v = Vertex::new(s + nn * lift * k, nn, vec2(q.x, q.y)); tone(&mut v, col(r, q)); m.verts.push(v) } }
    let (s, nn) = h.at(c.x, c.y, side); let mut v = Vertex::new(s + nn * lift * 1.15, nn, c); tone(&mut v, col(0.0, c)); m.verts.push(v);
    for r in 0..3 { for i in 0..n { let (a, b) = (r * n + i, r * n + (i + 1) % n); m.idx.extend([a, b, b + n, a, b + n, a + n]) } } for i in 0..n { m.idx.extend([3 * n + i, 3 * n + (i + 1) % n, 4 * n]) }
    facing(m, Vec3::X * side, mat)
}
/// Gill cover: grows out of the cheek, stands proud at its rear edge over a dark slit, and keeps the body's own shading. `tint` pulls it towards a colour.
fn gill(h: &Hull, o: &[(f32, f32)], side: f32, lift: f32, slit: u32, tint: (u32, f32), body: &dyn Fn(&Q) -> Vec3) -> MeshData {
    let (lo, hi) = o.iter().fold((9.0f32, -9.0f32), |a, p| (a.0.min(p.0), a.1.max(p.0))); let o = loopy(o, 3); let c = o.iter().copied().sum::<Vec2>() / o.len() as f32; let n = o.len() as u32; let mut m = MeshData::new();
    let paint = |p: Vec2| { let (b, t) = (key(&h.bot, p.x), h.t(p.x)); body(&Q { s: p.x, y: p.y, up: saturate((p.y - b) / (t - b).max(1e-4)), x: side * 0.05, par: false }) };
    let mut slab = |dx: f32, rings: &[(f32, f32)], col: &dyn Fn(f32, Vec2) -> Vec3| { let b = m.verts.len() as u32; let k = rings.len() as u32; for (r, l) in rings { for p in &o { let q = c + (*p - c) * *r + vec2(dx * smoothstep(lo, hi, p.x), 0.0); let (s, nn) = h.at(q.x, q.y, side); let w = smoothstep(lo + (hi - lo) * 0.05, lo + (hi - lo) * 0.70, q.x); let mut v = Vertex::new(s + nn * lift * if *l < 0.0 { *l } else { lerp(0.02, *l, w) }, nn, q); tone(&mut v, col(*r, q)); m.verts.push(v) } }
        let (s, nn) = h.at(c.x, c.y, side); let mut v = Vertex::new(s + nn * lift * rings[rings.len() - 1].1 * 0.75, nn, c); tone(&mut v, col(0.0, c)); m.verts.push(v); for r in 0..k - 1 { for i in 0..n { let (a, d) = (b + r * n + i, b + r * n + (i + 1) % n); m.idx.extend([a, d, d + n, a, d + n, a + n]) } } for i in 0..n { m.idx.extend([b + (k - 1) * n + i, b + (k - 1) * n + (i + 1) % n, b + k * n]) } };
    slab(0.012, &[(1.0, 0.12)], &|r, q| paint(q).lerp(hx(slit), smoothstep(0.5, 1.0, r) * smoothstep(lo, lerp(lo, hi, 0.6), q.x)));
    slab(0.0, &[(1.0, -0.5), (0.97, 0.80), (0.84, 1.0)], &|r, q| { let rear = smoothstep(lerp(lo, hi, 0.25), lerp(lo, hi, 0.7), q.x); let c = paint(q).lerp(hx(tint.0), tint.1); c.lerp(hx(slit), smoothstep(0.90, 1.0, r) * rear * 0.6) * (1.0 + 0.10 * rear * smoothstep(0.6, 0.84, r) * smoothstep(0.97, 0.90, r)) });
    facing(m, Vec3::X * side, Mat::Plastic)
}
/// Domed spot with `n` corners: 3n triangles, or n when `flat`.
#[allow(clippy::too_many_arguments)]
fn spot(h: &Hull, c: Vec2, rx: f32, ry: f32, n: u32, side: f32, lift: f32, flat: bool, mid: u32, rim: u32) -> MeshData {
    let mut m = MeshData::new(); let rings: &[(f32, f32)] = if flat { &[(1.0, 0.0)] } else { &[(1.0, 0.0), (0.62, 0.9)] }; for (r, l) in rings { for i in 0..n { let a = (i as f32 + 0.3) / n as f32 * TAU; let q = c + vec2(a.cos() * rx, a.sin() * ry) * *r; let (p, nn) = h.at(q.x, q.y, side); let mut v = Vertex::new(p + nn * lift * *l, nn, q); tone(&mut v, hx(if *r > 0.9 { rim } else { mid })); m.verts.push(v) } }
    let (p, nn) = h.at(c.x, c.y, side); let mut v = Vertex::new(p + nn * lift * 1.1, nn, c); tone(&mut v, hx(mid)); m.verts.push(v); let k = rings.len() as u32; if k > 1 { for i in 0..n { let (a, b) = (i, (i + 1) % n); m.idx.extend([a, b, b + n, a, b + n, a + n]) } } for i in 0..n { m.idx.extend([(k - 1) * n + i, (k - 1) * n + (i + 1) % n, k * n]) } facing(m, Vec3::X * side, Mat::Plastic)
}
/// Soft raised line on the skin: edges take the body colour, the crest its own.
fn line(h: &Hull, p: &[Vec2], side: f32, half: f32, lift: f32, mat: Mat, edge: &dyn Fn(Vec2) -> Vec3, crest: Vec3) -> MeshData {
    let mut m = MeshData::new(); let k = p.len(); for (i, q) in p.iter().enumerate() { let d = (p[(i + 1).min(k - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec2::X).perp(); let t = i as f32 / (k - 1).max(1) as f32; let w = half * (4.0 * t * (1.0 - t)).clamp(0.25, 1.0).sqrt();
        for (o, l, c) in [(d * w, -0.4, edge(*q)), (Vec2::ZERO, 1.0, crest), (-d * w, -0.4, edge(*q))] { let r = *q + o; let (s, n) = h.at(r.x, r.y, side); let mut v = Vertex::new(s + n * lift * l, n, r); tone(&mut v, c); m.verts.push(v) } }
    for i in 0..k as u32 - 1 { for j in 0..2 { let a = i * 3 + j; m.idx.extend([a, a + 1, a + 4, a, a + 4, a + 3]) } } facing(m, Vec3::X * side, mat)
}
/// Eye: dark socket rim, domed iris, black pupil, one highlight up and ahead.
fn eye(h: &Hull, s: f32, y: f32, r: f32, side: f32, n: u32, iris: (u32, u32), rim: u32) -> MeshData {
    let (p, nn) = h.at(s, y, side); let ax = (nn * 0.45 + Vec3::X * side * 0.55).normalize_or(Vec3::X * side); let u = (Vec3::Y - ax * ax.y).normalize_or(Vec3::Y); let w = ax.cross(u); let mut m = MeshData::new(); let (i0, i1, rim, ink) = (hx(iris.0), hx(iris.1), hx(rim), hx(0x10131C));
    let rings = [(1.34f32, -0.35f32, rim), (1.20, 0.10, rim), (1.02, 0.12, ink), (0.94, 0.22, i1), (0.62, 0.40, i0), (0.58, 0.42, ink), (0.30, 0.52, ink)];
    let mut dome = |c: Vec3, rings: &[(f32, f32, Vec3)], n: u32, em: u8| { let o = m.verts.len() as u32; let k = rings.len() as u32; let mut put = |q: Vec3, c: Vec3| { let mut v = Vertex::new(q, ax, vec2(q.z, q.y)); tone(&mut v, c); v.emis = em; m.verts.push(v) };
        for (a, z, c1) in rings { for i in 0..n { let (sn, cs) = ((i as f32 + 0.5) / n as f32 * TAU).sin_cos(); put(c + (u * sn + w * cs) * *a * r + ax * *z * r, *c1) } } let l = rings[k as usize - 1]; put(c + ax * (l.1 + l.0 * 0.12) * r, l.2);
        for j in 0..k - 1 { for i in 0..n { let (a, b) = (o + j * n + i, o + j * n + (i + 1) % n); m.idx.extend([a, b, b + n, a, b + n, a + n]) } } for i in 0..n { m.idx.extend([o + (k - 1) * n + i, o + (k - 1) * n + (i + 1) % n, o + k * n]) } };
    dome(p, &rings, n, 0); dome(p + (u * 0.34 + vec3(0.0, 0.0, -0.32)) * r, &[(0.27, 0.36, Vec3::ONE), (0.20, 0.60, Vec3::ONE)], 6, 24); facing(m, ax, Mat::Plastic)
}
/// Fin membrane: thick rays, thinner web between them, a notched edge. Roots and tips are keyed as (u, s, y).
struct Fin { rays: usize, rows: usize, root: f32, tip: f32, notch: f32, sweep: f32 }
fn fin(f: &Fin, root: &[(f32, f32, f32)], tip: &[(f32, f32, f32)], map: &dyn Fn(Vec2) -> Vec3, nrm: Vec3, col: &dyn Fn(f32, f32, bool) -> Vec3) -> MeshData {
    let at = |k: &[(f32, f32, f32)], u: f32| { let a: Vec<(f32, f32)> = k.iter().map(|q| (q.0, q.1)).collect(); let b: Vec<(f32, f32)> = k.iter().map(|q| (q.0, q.2)).collect(); vec2(key(&a, u), key(&b, u)) };
    let ray = |i: usize, w: f32| { let u = i as f32 / (f.rays - 1) as f32; let (a, c) = (at(root, u), at(tip, u)); let b = (a + c) * 0.5 + (c - a).perp() * f.sweep; a.lerp(b, w).lerp(b.lerp(c, w), w) };
    let (nc, nr) = (f.rays * 2 - 1, f.rows + 1); let mut m = MeshData::new();
    for sd in [1.0f32, -1.0] { for c in 0..nc { for r in 0..nr { let w = r as f32 / f.rows as f32; let is = c % 2 == 0; let q = if is { ray(c / 2, w) } else { let k = w * (1.0 - f.notch); (ray(c / 2, k) + ray(c / 2 + 1, k)) * 0.5 };
        let t = lerp(f.root, f.tip, w) * if is { 1.0 } else { 0.55 }; let mut v = Vertex::new(map(q) + nrm * t * sd, nrm * sd, q); tone(&mut v, col(c as f32 / (nc - 1) as f32, w, is)); m.verts.push(v) } } }
    let (nr, half) = (nr as u32, (nc * nr) as u32); let id = |c: u32, r: u32| c * nr + r;
    for c in 0..nc as u32 - 1 { for r in 0..nr - 1 { let (a, b, d, e) = (id(c, r), id(c + 1, r), id(c + 1, r + 1), id(c, r + 1)); m.idx.extend([a, b, d, a, d, e, a + half, d + half, b + half, a + half, e + half, d + half]) } let (a, b) = (id(c, nr - 1), id(c + 1, nr - 1)); m.idx.extend([a, b, b + half, a, b + half, a + half]) }
    for (c, fl) in [(0u32, false), (nc as u32 - 1, true)] { for r in 0..nr - 1 { let (a, b) = (id(c, r), id(c, r + 1)); if fl { m.idx.extend([b, a, a + half, b, a + half, b + half]) } else { m.idx.extend([a, b, b + half, a, b + half, a + half]) } } }
    closed(m, Mat::Skin)
}
/// Fin in the middle plane, with a slow wave so that it is not a flat card.
fn mid_fin(f: Fin, root: &[(f32, f32, f32)], tip: &[(f32, f32, f32)], wave: f32, col: &dyn Fn(f32, f32, bool) -> Vec3) -> MeshData { let r0 = root[0]; fin(&f, root, tip, &|q| { let d = saturate((q - vec2(r0.1, r0.2)).length() * 4.0); vec3(wave * (q.x * 21.0 + q.y * 9.0).sin() * d, q.y, q.x) }, Vec3::X, col) }
/// Pair of side fins: rooted on the skin at (s, y), folded back and down by `drop`, spread by `ang` (the left one is tucked in so that the fish can lie on it).
#[allow(clippy::too_many_arguments)]
fn side_fins(h: &Hull, s: f32, y: f32, ang: f32, drop: f32, half: f32, f: Fin, tip: &[(f32, f32, f32)], col: &dyn Fn(f32, f32, bool) -> Vec3) -> MeshData {
    let mut m = MeshData::new(); for side in [1.0f32, -1.0] { let (o, on) = h.at(s, y, side); let o = o + on * 0.006; let a = if side > 0.0 { ang } else { ang * 0.35 }; let d = vec3(side * a.sin(), -drop.sin() * a.cos(), drop.cos() * a.cos()); let u = vec3(0.0, drop.cos(), drop.sin()); let n = d.cross(u).normalize_or(Vec3::X);
        m.append(&fin(&f, &[(0.0, -0.012, half), (1.0, -0.012, -half)], tip, &|q| o + d * q.x + u * q.y + n * (side * n.x.signum() * q.x * q.x * 0.5), n, col)); } m
}
/// Bend, scale to life size, light, and put the palm at the origin. `flex` returns the sideways and upward shift along the body.
fn catch(m: MeshData, h: &Hull, len: f32, palm: f32, flex: &dyn Fn(f32) -> Vec2) -> Built {
    let (f0, y0) = (flex(palm), h.m(palm)); let m = m.map(|v| { let p = v.p(); let d = flex(p.z) - f0; let q = vec3(p.x + d.x, p.y - y0 + d.y, p.z - palm) * len; v.pos = q.into(); let k = len / Mat::from_u8(v.mat).info().tile_m; v.uv = [v.uv[0] * k, v.uv[1] * k];
        if v.emis < 9 { let g = 1.0 + 0.07 * fbm3(q * 26.0, 2, 17); for c in 0..3 { v.col[c] = (v.col[c] as f32 * g).clamp(0.0, 255.0) as u8 } } });
    (bake(m.smooth_normals(52.0), 72, len * 0.16, false), vec![])
}
/// Counter-shading: belly, flank, back with soft borders at `lo` and `hi`, broken by noise, plus a scale checker.
fn shade(q: &Q, belly: u32, flank: u32, back: u32, lo: f32, hi: f32, rough: f32, scale: f32) -> Vec3 {
    let n = fbm3(vec3(q.x * 8.0, q.y * 14.0, q.s * 11.0), 3, 23) * rough; let u = q.up + n; let c = hx(belly).lerp(hx(flank), smoothstep(lo - 0.10, lo + 0.10, u)).lerp(hx(back), smoothstep(hi - 0.11, hi + 0.11, u));
    c * if q.par { 1.0 + scale } else { 1.0 - scale }
}
fn blob(cx: f32, cy: f32, rx: f32, ry: f32, n: u32) -> Vec<Vec2> { (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; vec2(cx + a.cos() * rx, cy + a.sin() * ry) }).collect() }
/// Closed smooth outline through a few points.
fn loopy(p: &[(f32, f32)], sub: usize) -> Vec<Vec2> { let n = p.len(); let at = |i: usize| vec2(p[i % n].0, p[i % n].1); let mut o = vec![]; for i in 0..n { let (a, b, c, d) = (at(i + n - 1), at(i), at(i + 1), at(i + 2)); for k in 0..sub { let t = k as f32 / sub as f32; o.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)) } } o }
fn poly(p: &[(f32, f32)], sub: u32) -> Vec<Vec2> { let q: Vec<Vec3> = p.iter().map(|a| vec3(a.0, a.1, 0.0)).collect(); spline(&q, sub).iter().map(|v| v.truncate()).collect() }

// ---------- the catch ----------
/// Slim silver shoal fish: big eye, upturned mouth, deep forked tail.
fn sprat() -> Built {
    let h = Hull::new(&[(0.0, 0.027), (0.04, 0.046), (0.12, 0.067), (0.26, 0.088), (0.42, 0.092), (0.60, 0.068), (0.74, 0.037), (0.83, 0.032)], &[(0.0, -0.006), (0.04, -0.030), (0.12, -0.064), (0.28, -0.100), (0.44, -0.104), (0.60, -0.074), (0.74, -0.036), (0.83, -0.030)],
        &[(0.0, 0.014), (0.05, 0.031), (0.15, 0.047), (0.34, 0.056), (0.55, 0.044), (0.74, 0.020), (0.83, 0.006), (0.85, 0.003)], 2.0, 0.52, Some((0.060, -0.014, 0.010)));
    let paint = |q: &Q| { let c = shade(q, 0xFAF7EA, 0xA9BFCB, 0x1D4C66, 0.36, 0.72, 0.04, 0.06); c.lerp(hx(0xE9F3F4), 0.75 * smoothstep(0.075, 0.0, (q.up - 0.56).abs())) };
    let mut m = body(&h, &stations(0.060, 0.848, 25), 18, (0.010, 0.05, 0.004), Mat::Plastic, 0x4A2F38, (0x8FA9B4, 0.0050), 0xA9C4C8, &paint);
    let web = |u: f32, w: f32, r: bool| { let c = hx(0xB9CFCB).lerp(hx(0xE9DFA0), smoothstep(0.2, 0.8, w)); let _ = u; if r { c * 0.80 } else { c } };
    let tail = |u: f32, w: f32, r: bool| { let c = hx(0xA9C4C8).lerp(hx(0xF0D66E), smoothstep(0.15, 0.7, w)).lerp(hx(0xD8B443), smoothstep(0.80, 0.96, w)); let _ = u; if r { c * 0.86 } else { c } };
    m.append(&mid_fin(Fin { rays: 9, rows: 4, root: 0.0065, tip: 0.0024, notch: 0.05, sweep: 0.05 }, &[(0.0, 0.80, 0.030), (0.5, 0.815, 0.0), (1.0, 0.80, -0.029)], &[(0.0, 0.985, 0.150), (0.25, 0.945, 0.070), (0.5, 0.885, 0.0), (0.75, 0.948, -0.074), (1.0, 1.0, -0.158)], 0.006, &tail));
    m.append(&mid_fin(Fin { rays: 6, rows: 3, root: 0.005, tip: 0.0022, notch: 0.08, sweep: -0.06 }, &[(0.0, 0.42, 0.082), (1.0, 0.56, 0.066)], &[(0.0, 0.475, 0.178), (0.4, 0.540, 0.140), (1.0, 0.615, 0.094)], 0.004, &web));
    m.append(&mid_fin(Fin { rays: 5, rows: 2, root: 0.005, tip: 0.0022, notch: 0.08, sweep: 0.06 }, &[(0.0, 0.58, -0.070), (1.0, 0.70, -0.036)], &[(0.0, 0.625, -0.132), (0.5, 0.675, -0.096), (1.0, 0.740, -0.062)], 0.004, &web));
    m.append(&side_fins(&h, 0.255, -0.040, 0.42, 0.42, 0.016, Fin { rays: 5, rows: 2, root: 0.004, tip: 0.002, notch: 0.06, sweep: 0.05 }, &[(0.0, 0.125, 0.020), (0.5, 0.110, -0.010), (1.0, 0.060, -0.030)], &web));
    let gold = poly(&[(0.225, 0.040), (0.36, 0.044), (0.55, 0.036), (0.70, 0.018), (0.80, 0.006)], 3);
    for sd in [1.0, -1.0] {
        m.append(&gill(&h, &[(0.115, 0.046), (0.175, 0.046), (0.206, 0.022), (0.220, -0.012), (0.200, -0.050), (0.150, -0.066), (0.115, -0.040), (0.105, 0.004)], sd, 0.0050, 0x2E4654, (0xF4F7F4, 0.35), &paint));
        for i in 0..6 { let s = 0.262 + 0.074 * i as f32; m.append(&spot(&h, vec2(s, 0.018 - 0.010 * i as f32 / 6.0), 0.0105, 0.0095, 7, sd, 0.0012, true, 0x26465A, 0x4C7286)); }
        m.append(&line(&h, &gold, sd, 0.010, 0.0022, Mat::Plastic, &|_| hx(0x9DB9BE), hx(0xF2DA7C)));
        m.append(&eye(&h, 0.082, 0.020, 0.0235, sd, 11, (0xF7EFC8, 0xD2B45C), 0x35586A));
    }
    catch(m, &h, 0.16, 0.755, &|s| vec2(0.050 * ((s - 0.42) / 0.58).powi(2), 0.02 * (s - 0.42).powi(2)))
}
/// Flat, round, two eyes on the show side and a small lantern in a dark ring.
fn dab() -> Built {
    let h = Hull::new(&[(0.0, 0.022), (0.03, 0.050), (0.10, 0.106), (0.22, 0.176), (0.38, 0.216), (0.54, 0.194), (0.68, 0.118), (0.78, 0.050), (0.86, 0.042)], &[(0.0, -0.024), (0.03, -0.046), (0.10, -0.094), (0.22, -0.168), (0.38, -0.212), (0.54, -0.190), (0.68, -0.116), (0.78, -0.050), (0.86, -0.042)],
        &[(0.0, 0.014), (0.08, 0.034), (0.22, 0.050), (0.42, 0.054), (0.62, 0.038), (0.78, 0.022), (0.85, 0.008), (0.875, 0.003)], 2.2, 0.5, Some((0.045, -0.012, -0.002)));
    let lamp = vec2(0.455, 0.024);
    let paint = |q: &Q| { let d = (vec2(q.s, q.y) - vec2(0.40, 0.0)).length(); let halo = smoothstep(0.125, 0.045, (vec2(q.s, q.y) - lamp).length()); let n = fbm3(vec3(q.s, q.y, 0.0) * 7.0, 2, 41) * 0.05; let sc = if q.par { 1.05 } else { 0.95 };
        let top = hx(0xB98A52).lerp(hx(0x7C5B39), smoothstep(0.06, 0.20, d + n)).lerp(hx(0x4E3A29), smoothstep(0.18, 0.25, d + n) * 0.6).lerp(hx(0xF2B45C), halo * 0.8); let under = hx(0xF6E8D2).lerp(hx(0xE3B296), smoothstep(0.12, 0.25, d) * 0.7).lerp(hx(0xFFD08A), halo * 0.7);
        under.lerp(top, smoothstep(-0.012, 0.012, q.x)) * sc };
    let mut m = body(&h, &stations(0.045, 0.872, 25), 22, (0.004, 0.05, 0.003), Mat::Plastic, 0x5A3230, (0x6B4B34, 0.0060), 0x8A6A42, &paint);
    let frill = |u: f32, w: f32, r: bool| { let c = hx(0x8A6A42).lerp(hx(0xE0A35E), smoothstep(0.1, 0.75, w)).lerp(hx(0xF4E2BC), smoothstep(0.80, 1.0, w)); let _ = u; if r { c * 0.78 } else { c } };
    for sg in [1.0f32, -1.0] { let r: Vec<(f32, f32, f32)> = (0..=8).map(|i| { let k = i as f32 / 8.0; let s = lerp(if sg > 0.0 { 0.115 } else { 0.170 }, 0.775, k); (k, s, sg * (h.t(s) - 0.014)) }).collect();
        let t: Vec<(f32, f32, f32)> = r.iter().map(|q| { let l = 0.026 + 0.074 * (PI * q.0.powf(1.2)).sin().max(0.0).powf(0.8); (q.0, q.1 + 0.030 + 0.045 * q.0, q.2 + sg * l) }).collect(); m.append(&mid_fin(Fin { rays: 17, rows: 2, root: 0.0055, tip: 0.0022, notch: 0.14, sweep: -0.05 * sg }, &r, &t, 0.009, &frill)); }
    m.append(&mid_fin(Fin { rays: 8, rows: 3, root: 0.008, tip: 0.0024, notch: 0.07, sweep: 0.03 }, &[(0.0, 0.835, 0.040), (1.0, 0.835, -0.040)], &[(0.0, 0.945, 0.092), (0.25, 0.988, 0.056), (0.5, 1.0, 0.0), (0.75, 0.988, -0.056), (1.0, 0.945, -0.092)], 0.006, &frill));
    m.append(&side_fins(&h, 0.245, -0.030, 0.40, 0.30, 0.014, Fin { rays: 5, rows: 2, root: 0.004, tip: 0.002, notch: 0.08, sweep: 0.05 }, &[(0.0, 0.110, 0.030), (0.5, 0.118, 0.0), (1.0, 0.075, -0.026)], &frill));
    let side_line = poly(&[(0.250, 0.052), (0.300, 0.098), (0.380, 0.104), (0.455, 0.092), (0.530, 0.046), (0.620, 0.014), (0.780, 0.0)], 3); let mut rng = Rng::new(9);
    let marks: Vec<(Vec2, f32)> = [(0.300, 0.034), (0.330, -0.060), (0.425, -0.092), (0.525, -0.050), (0.520, 0.112), (0.400, 0.158), (0.605, 0.062), (0.625, -0.062), (0.285, 0.138), (0.330, -0.140), (0.490, -0.142)].iter().map(|p| (vec2(p.0, p.1), 0.0150 + 0.0100 * rng.f())).collect();
    for sd in [1.0f32, -1.0] { let show = sd > 0.0; let (a, d) = if show { (0x9A7346, 0x33251B) } else { (0xEBCDB4, 0xB07A64) };
        m.append(&gill(&h, &[(0.128, 0.040), (0.190, 0.046), (0.226, 0.020), (0.240, -0.022), (0.222, -0.074), (0.170, -0.108), (0.128, -0.070), (0.116, -0.010)], sd, 0.0060, d, (if show { 0xC79A5E } else { 0xF6E8D2 }, 0.30), &paint));
        if show { for (c, r) in &marks { m.append(&spot(&h, *c, *r, *r * 0.95, 10, sd, 0.0010, false, 0xCF9D5C, 0x7D5A37)); } }
        m.append(&cover(&h, &blob(lamp.x, lamp.y, 0.050, 0.047, 14), sd, 0.0045, Mat::Plastic, &|k, _| hx(if show { 0x2A1D16 } else { 0xB9785A }).lerp(hx(if show { 0x6E4A2C } else { 0xE4B9A0 }), smoothstep(0.88, 1.0, k))));
        m.append(&cover(&h, &blob(lamp.x, lamp.y, 0.029, 0.027, 12), sd, 0.0120, Mat::Emissive, &|k, _| hx(0xFFD98A).lerp(hx(0xFF9A2E), smoothstep(0.2, 0.9, k))).map(|v| v.emis = 60));
        m.append(&line(&h, &side_line, sd, 0.0060, 0.0016, Mat::Plastic, &|_| hx(a), hx(d))); }
    m.append(&eye(&h, 0.076, 0.030, 0.0235, 1.0, 12, (0xF6C65A, 0xC07A28), 0x3B2A1E)); m.append(&eye(&h, 0.140, 0.082, 0.0255, 1.0, 12, (0xF6C65A, 0xC07A28), 0x3B2A1E));
    catch(m, &h, 0.26, 0.795, &|s| vec2(0.030 * ((s - 0.45) / 0.55).powi(2), 0.0))
}
/// Salt shard: squat six-sided crystal standing on `p`.
fn shard(p: Vec3, n: Vec3, r: f32, tall: f32, rng: &mut Rng) -> MeshData {
    let u = n.any_orthonormal_vector(); let w = n.cross(u); let mut m = MeshData::new(); let lean = (u * (rng.f() - 0.5) + w * (rng.f() - 0.5)) * r * 1.1; let ph = rng.f() * TAU; let k: Vec<f32> = (0..5).map(|_| 0.72 + 0.5 * rng.f()).collect();
    for (h, s, c) in [(-0.4f32, 1.0f32, 0xC9D3D6), (0.55, 0.86, 0xEDEFEA), (1.0, 0.42, 0xFFFDF6)] { for (i, k) in k.iter().enumerate() { let (sn, cs) = (ph + i as f32 / 5.0 * TAU).sin_cos(); let q = p + n * tall * h + lean * h.max(0.0) + (u * cs + w * sn) * r * s * *k; let mut v = Vertex::new(q, n, vec2(q.z, q.y)); tone(&mut v, hx(c)); m.verts.push(v) } }
    for j in 0..2u32 { for i in 0..5u32 { let (a, b) = (j * 5 + i, j * 5 + (i + 1) % 5); m.idx.extend([a, b, b + 5, a, b + 5, a + 5]) } } m.idx.extend([10, 11, 12, 10, 12, 13, 10, 13, 14]); facing(m, n, Mat::Plaster)
}
/// High-backed, steep-browed, with a pale crust of salt on its back.
fn bream() -> Built {
    let h = Hull::new(&[(0.0, 0.016), (0.03, 0.054), (0.09, 0.122), (0.18, 0.206), (0.30, 0.258), (0.42, 0.250), (0.56, 0.186), (0.68, 0.104), (0.77, 0.056), (0.84, 0.050)], &[(0.0, -0.028), (0.04, -0.056), (0.12, -0.092), (0.26, -0.126), (0.42, -0.132), (0.56, -0.108), (0.68, -0.066), (0.77, -0.036), (0.84, -0.034)],
        &[(0.0, 0.020), (0.06, 0.044), (0.18, 0.074), (0.34, 0.084), (0.52, 0.066), (0.70, 0.032), (0.83, 0.008), (0.855, 0.003)], 2.05, 0.42, Some((0.060, -0.026, -0.012)));
    let paint = |q: &Q| { let c = shade(q, 0xF6E7DA, 0xBE8E9A, 0x473950, 0.24, 0.60, 0.07, 0.065); let face = smoothstep(0.20, 0.10, q.s); c.lerp(hx(0x8A5C78), face * 0.45 * smoothstep(0.3, 0.6, q.up)) };
    let mut m = body(&h, &stations(0.060, 0.852, 28), 22, (0.0, 0.03, 0.004), Mat::Plastic, 0x4C2436, (0xC98F98, 0.0065), 0x8A5776, &paint);
    let web = |u: f32, w: f32, r: bool| { let c = hx(0x77486C).lerp(hx(0xD98C93), smoothstep(0.1, 0.9, w)); let _ = u; if r { c.lerp(hx(0xF4DCCB), 0.55) } else { c } };
    let tail = |u: f32, w: f32, r: bool| { let c = hx(0x8A5776).lerp(hx(0xDB8E92), smoothstep(0.1, 0.7, w)).lerp(hx(0x4A3154), smoothstep(0.84, 0.97, w)); let _ = u; if r { c * 0.84 } else { c } };
    m.append(&mid_fin(Fin { rays: 10, rows: 3, root: 0.007, tip: 0.0024, notch: 0.05, sweep: 0.04 }, &[(0.0, 0.815, 0.050), (1.0, 0.815, -0.033)], &[(0.0, 0.990, 0.168), (0.3, 0.955, 0.080), (0.5, 0.925, 0.008), (0.7, 0.955, -0.066), (1.0, 1.0, -0.148)], 0.006, &tail));
    let dr: Vec<(f32, f32, f32)> = (0..=6).map(|i| { let k = i as f32 / 6.0; let s = lerp(0.265, 0.700, k); (k, s, h.t(s) - 0.012) }).collect(); let dt: Vec<(f32, f32, f32)> = dr.iter().map(|q| { let l = key(&[(0.0, 0.070), (0.16, 0.128), (0.40, 0.106), (0.62, 0.082), (0.80, 0.098), (1.0, 0.050)], q.0); (q.0, q.1 + l * 0.62, q.2 + l * 0.86) }).collect();
    m.append(&mid_fin(Fin { rays: 12, rows: 3, root: 0.0075, tip: 0.0020, notch: 0.24, sweep: -0.06 }, &dr, &dt, 0.004, &web));
    m.append(&mid_fin(Fin { rays: 7, rows: 2, root: 0.006, tip: 0.0022, notch: 0.14, sweep: 0.06 }, &[(0.0, 0.550, -0.098), (1.0, 0.710, -0.048)], &[(0.0, 0.610, -0.196), (0.5, 0.690, -0.148), (1.0, 0.765, -0.086)], 0.004, &web));
    m.append(&side_fins(&h, 0.262, -0.018, 0.40, 0.30, 0.018, Fin { rays: 7, rows: 3, root: 0.005, tip: 0.002, notch: 0.05, sweep: 0.08 }, &[(0.0, 0.190, 0.014), (0.4, 0.168, -0.016), (1.0, 0.070, -0.036)], &web));
    m.append(&side_fins(&h, 0.300, -0.108, 0.30, 0.75, 0.014, Fin { rays: 4, rows: 2, root: 0.005, tip: 0.002, notch: 0.08, sweep: 0.05 }, &[(0.0, 0.120, 0.012), (0.5, 0.100, -0.010), (1.0, 0.050, -0.024)], &web));
    for sd in [1.0f32, -1.0] {
        m.append(&gill(&h, &[(0.150, 0.072), (0.205, 0.086), (0.238, 0.054), (0.262, 0.010), (0.232, -0.050), (0.180, -0.092), (0.142, -0.062), (0.132, 0.010)], sd, 0.0070, 0x33203A, (0xE2B2AC, 0.45), &paint));
        m.append(&line(&h, &poly(&[(0.168, 0.044), (0.186, 0.006), (0.176, -0.044), (0.140, -0.066)], 2), sd, 0.0060, 0.0050, Mat::Plastic, &|_| hx(0xA9788A), hx(0x7A5068)));
        m.append(&line(&h, &poly(&[(0.255, 0.085), (0.40, 0.096), (0.56, 0.066), (0.70, 0.024), (0.82, 0.010)], 4), sd, 0.007, 0.002, Mat::Plastic, &|_| hx(0xA87A88), hx(0x5C4058))); m.append(&eye(&h, 0.112, 0.050, 0.0235, sd, 12, (0xF8E3A2, 0xD59A4E), 0x4B3050));
        // crust: flat scabs on the shoulder, then crystals crowding towards the ridge
        for (i, (s, d, r)) in [(0.205f32, 0.060f32, 0.030f32), (0.285, 0.056, 0.040), (0.372, 0.062, 0.036), (0.455, 0.052, 0.034), (0.545, 0.046, 0.026)].iter().enumerate() { let c = vec2(*s, h.t(*s) - *d); let o: Vec<Vec2> = (0..9).map(|k| { let a = k as f32 / 9.0 * TAU; let j = 0.72 + 0.55 * hash2(k, i as i32, if sd > 0.0 { 5 } else { 6 }); c + vec2(a.cos() * r * 1.15, a.sin() * r * 0.80) * j }).collect(); m.append(&cover(&h, &o, sd, 0.0062, Mat::Plaster, &|k, _| hx([0xE9E3D6, 0xDDD9D0, 0xF1EBDD][i % 3]).lerp(hx(0xA9B1BC), smoothstep(0.88, 1.0, k)))); }
    }
    let mut rng = Rng::new(77); for i in 0..28 { let s = 0.115 + 0.50 * (i as f32 + rng.f() * 0.8) / 28.0; let sd = if i % 2 == 0 { 1.0 } else { -1.0 }; let d = 0.010 + 0.075 * rng.f() * rng.f(); let (p, n) = h.at(s, h.t(s) - d, sd); let big = 1.0 - d * 7.0; m.append(&shard(p, (n + Vec3::Y * 0.5).normalize_or(Vec3::Y), 0.010 + 0.015 * big * rng.f(), 0.013 + 0.017 * big * rng.f(), &mut rng)); }
    catch(m, &h, 0.38, 0.775, &|s| vec2(0.036 * ((s - 0.42) / 0.58).powi(2), 0.0))
}
/// Blunt, heavy-headed, three overlapping brass plates on each cheek, round tail.
fn brasscheek() -> Built {
    let h = Hull::new(&[(0.0, 0.034), (0.025, 0.072), (0.08, 0.118), (0.18, 0.152), (0.32, 0.162), (0.48, 0.138), (0.64, 0.094), (0.76, 0.064), (0.84, 0.060)], &[(0.0, -0.050), (0.03, -0.078), (0.10, -0.112), (0.24, -0.134), (0.42, -0.128), (0.60, -0.088), (0.76, -0.052), (0.84, -0.048)],
        &[(0.0, 0.048), (0.04, 0.076), (0.14, 0.100), (0.28, 0.104), (0.46, 0.080), (0.66, 0.044), (0.82, 0.014), (0.86, 0.004)], 2.25, 0.46, Some((0.085, -0.046, -0.020)));
    let bars = |s: f32, y: f32| { let mut k = 0.0f32; for c in [0.395f32, 0.515, 0.630, 0.740] { let d = (s - c - y * 0.22).abs(); k = k.max(smoothstep(0.036, 0.014, d)) } k };
    let paint = |q: &Q| { let c = shade(q, 0xE9DDA8, 0x7E9A62, 0x2F5148, 0.24, 0.66, 0.07, 0.055); c.lerp(hx(0x233A38), bars(q.s, q.y) * 0.80 * smoothstep(0.16, 0.36, q.up)) };
    let mut m = body(&h, &stations(0.085, 0.858, 29), 22, (0.006, 0.06, 0.006), Mat::Plastic, 0x5C2A28, (0xA3AE6C, 0.0100), 0x3C5E4C, &paint);
    let web = |u: f32, w: f32, r: bool| { let c = hx(0x3C5E4C).lerp(hx(0xC9A24A), smoothstep(0.25, 0.85, w)); let _ = u; if r { c * 0.76 } else { c } };
    m.append(&mid_fin(Fin { rays: 9, rows: 4, root: 0.009, tip: 0.0026, notch: 0.06, sweep: 0.0 }, &[(0.0, 0.815, 0.058), (1.0, 0.815, -0.046)], &[(0.0, 0.915, 0.140), (0.25, 0.982, 0.088), (0.5, 1.0, 0.006), (0.75, 0.982, -0.076), (1.0, 0.915, -0.128)], 0.006, &web));
    let dr: Vec<(f32, f32, f32)> = (0..=6).map(|i| { let k = i as f32 / 6.0; let s = lerp(0.300, 0.735, k); (k, s, h.t(s) - 0.012) }).collect(); let dt: Vec<(f32, f32, f32)> = dr.iter().map(|q| { let l = key(&[(0.0, 0.034), (0.22, 0.062), (0.42, 0.056), (0.52, 0.066), (0.78, 0.118), (1.0, 0.070)], q.0); (q.0, q.1 + l * 0.75, q.2 + l * 0.80) }).collect();
    m.append(&mid_fin(Fin { rays: 12, rows: 3, root: 0.008, tip: 0.0024, notch: 0.12, sweep: -0.05 }, &dr, &dt, 0.004, &web));
    m.append(&mid_fin(Fin { rays: 6, rows: 3, root: 0.007, tip: 0.0024, notch: 0.08, sweep: 0.05 }, &[(0.0, 0.570, -0.086), (1.0, 0.715, -0.050)], &[(0.0, 0.640, -0.172), (0.5, 0.730, -0.150), (1.0, 0.790, -0.086)], 0.004, &web));
    m.append(&side_fins(&h, 0.345, -0.030, 0.55, 0.22, 0.026, Fin { rays: 7, rows: 3, root: 0.006, tip: 0.0022, notch: 0.07, sweep: 0.0 }, &[(0.0, 0.120, 0.064), (0.35, 0.166, 0.026), (0.7, 0.150, -0.030), (1.0, 0.090, -0.056)], &web));
    m.append(&side_fins(&h, 0.330, -0.112, 0.30, 0.80, 0.014, Fin { rays: 4, rows: 2, root: 0.006, tip: 0.0024, notch: 0.08, sweep: 0.04 }, &[(0.0, 0.110, 0.016), (0.5, 0.104, -0.008), (1.0, 0.060, -0.024)], &web));
    let plates = [loopy(&[(0.215, 0.090), (0.290, 0.092), (0.318, 0.050), (0.350, 0.006), (0.316, -0.050), (0.262, -0.102), (0.205, -0.074), (0.196, 0.010)], 3), loopy(&[(0.176, 0.062), (0.226, 0.062), (0.248, 0.030), (0.272, -0.006), (0.246, -0.052), (0.200, -0.088), (0.158, -0.060), (0.150, 0.006)], 3), loopy(&[(0.140, 0.024), (0.172, 0.024), (0.188, 0.004), (0.202, -0.020), (0.184, -0.050), (0.150, -0.070), (0.122, -0.048), (0.118, -0.006)], 2)];
    for sd in [1.0f32, -1.0] {
        m.append(&cover(&h, &plates[0].iter().map(|p| *p + vec2(0.012, -0.002)).collect::<Vec<_>>(), sd, 0.002, Mat::Plastic, &|_, _| hx(0x14201F)));
        for (i, o) in plates.iter().enumerate() { let b = [0x9C5F18, 0xBF7D22, 0xDC9C34][i]; m.append(&cover(&h, o, sd, 0.0080 + 0.0065 * i as f32, Mat::MetalBare, &|k, p| hx(b).lerp(hx(0xFFDF94), smoothstep(0.84, 0.965, k) * 0.75).lerp(hx(0x4A2E12), smoothstep(0.966, 1.0, k)) * lerp(0.78, 1.08, smoothstep(-0.08, 0.07, p.y)))); }
        for (x, y) in [(0.300, 0.058), (0.318, 0.006), (0.296, -0.046)] { let mut v = spot(&h, vec2(x, y), 0.0072, 0.0072, 7, sd, 0.0020, true, 0x4A2E12, 0x4A2E12); for v in &mut v.verts { v.pos[0] += sd * 0.0096 } m.append(&v); }
        m.append(&eye(&h, 0.112, 0.062, 0.0265, sd, 12, (0xFFD774, 0xD2872C), 0x24382F));
    }
    catch(m, &h, 0.30, 0.770, &|s| vec2(0.042 * ((s - 0.40) / 0.60).powi(2), 0.0))
}
/// Thin as cable: ink back, one bright copper line, feelers like stripped wire ends, a ribbon fin that runs into the tail.
fn wireling() -> Built {
    let h = Hull::new(&[(0.0, 0.009), (0.02, 0.018), (0.06, 0.030), (0.10, 0.034), (0.15, 0.031), (0.30, 0.034), (0.60, 0.030), (0.80, 0.020), (0.93, 0.009), (0.98, 0.003)], &[(0.0, -0.007), (0.02, -0.015), (0.06, -0.026), (0.10, -0.030), (0.15, -0.028), (0.30, -0.033), (0.60, -0.029), (0.80, -0.019), (0.93, -0.009), (0.98, -0.003)],
        &[(0.0, 0.009), (0.03, 0.018), (0.09, 0.025), (0.15, 0.023), (0.30, 0.025), (0.60, 0.021), (0.80, 0.013), (0.93, 0.005), (0.98, 0.002)], 2.0, 0.5, Some((0.044, -0.008, -0.001)));
    let paint = |q: &Q| { let c = shade(q, 0xE7E3BE, 0x3F6E86, 0x1C2F4E, 0.26, 0.60, 0.03, 0.05); let b = ((q.s * 11.5).fract() - 0.5).abs(); c.lerp(hx(0x5FA0B4), smoothstep(0.32, 0.46, b) * 0.75 * smoothstep(0.55, 0.72, q.up)) };
    let mut m = body(&h, &stations(0.044, 0.980, 46), 14, (0.004, 0.05, 0.0018), Mat::Plastic, 0x5A2A2A, (0xD8C9A0, 0.0034), 0x2A5070, &paint);
    let web = |u: f32, w: f32, r: bool| { let c = hx(0x2A5070).lerp(hx(0xE08A4A), smoothstep(0.35, 0.95, w)); let _ = u; if r { c * 0.80 } else { c } };
    for (sg, s0) in [(1.0f32, 0.20f32), (-1.0, 0.36)] { let r: Vec<(f32, f32, f32)> = (0..=8).map(|i| { let k = i as f32 / 8.0; let s = lerp(s0, 0.972, k); (k, s, if sg > 0.0 { h.t(s) } else { h.b(s) } - sg * 0.004) }).collect();
        let t: Vec<(f32, f32, f32)> = r.iter().map(|q| { let l = key(&[(0.0, 0.006), (0.12, 0.026), (0.5, 0.028), (0.85, 0.032), (0.95, 0.022), (1.0, 0.001)], q.0); (q.0, q.1 + 0.014 * (1.0 - q.0.powi(6)) + 0.028 * q.0.powi(3), q.2 + sg * l) }).collect(); m.append(&mid_fin(Fin { rays: 23, rows: 2, root: 0.0022, tip: 0.0010, notch: 0.12, sweep: -0.04 * sg }, &r, &t, 0.003, &web)); }
    m.append(&side_fins(&h, 0.118, -0.004, 0.55, 0.15, 0.007, Fin { rays: 5, rows: 2, root: 0.002, tip: 0.0010, notch: 0.08, sweep: 0.0 }, &[(0.0, 0.034, 0.013), (0.5, 0.043, 0.0), (1.0, 0.030, -0.011)], &web));
    let mid: Vec<Vec2> = (0..=34).map(|i| { let s = lerp(0.115, 0.95, i as f32 / 34.0); vec2(s, h.m(s) + 0.001) }).collect();
    for sd in [1.0f32, -1.0] {
        m.append(&line(&h, &mid, sd, 0.0080, 0.0026, Mat::MetalPainted, &|_| hx(0x8A4624), hx(0xF7A65C))); m.append(&gill(&h, &[(0.082, 0.018), (0.104, 0.018), (0.116, 0.006), (0.118, -0.008), (0.106, -0.020), (0.084, -0.022), (0.076, -0.002)], sd, 0.0024, 0x0E1A30, (0x5C97AE, 0.40), &paint)); m.append(&eye(&h, 0.052, 0.0100, 0.0095, sd, 10, (0xFFE08A, 0xE09A3C), 0x14223A));
        for (a, b) in [(vec3(0.0085 * sd, 0.006, 0.008), [vec3(0.026 * sd, 0.022, -0.012), vec3(0.046 * sd, 0.020, -0.022), vec3(0.060 * sd, 0.004, -0.012)]), (vec3(0.009 * sd, -0.013, 0.016), [vec3(0.016 * sd, -0.032, 0.004), vec3(0.022 * sd, -0.046, 0.012), vec3(0.024 * sd, -0.056, 0.030)])] { let p = spline(&[a, b[0], b[1], b[2]], 3); let r: Vec<f32> = (0..p.len()).map(|i| lerp(0.0032, 0.0013, i as f32 / (p.len() - 1) as f32)).collect();
            m.append(&closed(pal_core::mesh::tube(&p, &r, 5).map(|v| tone(v, hx(0x24405C).lerp(hx(0xF2A05A), smoothstep(0.020, 0.044, v.pos[0].abs()).max(smoothstep(-0.02, -0.045, v.pos[1]))))), Mat::Plastic)); }
    }
    catch(m, &h, 0.55, 0.800, &|s| vec2(0.010 * ((s - 0.45) * 5.6).sin() + 0.03 * (s - 0.45).powi(2), 0.040 * ((s - 0.05) * 7.4).sin()))
}
/// Storm-dark back breaking like a cloud edge over a coral belly; hooked jaw; white leading edges.
fn squall_char() -> Built {
    let h = Hull::new(&[(0.0, 0.016), (0.03, 0.035), (0.10, 0.061), (0.22, 0.088), (0.38, 0.104), (0.55, 0.090), (0.70, 0.056), (0.79, 0.040), (0.86, 0.046)], &[(0.0, -0.022), (0.03, -0.040), (0.10, -0.066), (0.24, -0.096), (0.40, -0.108), (0.56, -0.088), (0.70, -0.052), (0.79, -0.036), (0.86, -0.042)],
        &[(0.0, 0.016), (0.05, 0.034), (0.15, 0.052), (0.34, 0.064), (0.55, 0.052), (0.72, 0.028), (0.84, 0.010), (0.872, 0.003)], 2.0, 0.5, Some((0.115, -0.028, -0.004)));
    let paint = |q: &Q| { let u = q.up + 0.06 * fbm3(vec3(q.x.signum() * 2.0, q.y * 13.0, q.s * 9.0), 3, 61); let c = hx(0xFBE3CE).lerp(hx(0xEE5F42), smoothstep(0.04, 0.24, q.up)).lerp(hx(0xD98A78), smoothstep(0.36, 0.46, u) * 0.6).lerp(hx(0x3E4C66), smoothstep(0.48, 0.57, u)).lerp(hx(0x161F36), smoothstep(0.66, 0.92, u)); c * if q.par { 1.05 } else { 0.95 } };
    let mut m = body(&h, &stations(0.115, 0.870, 30), 22, (0.014, 0.02, 0.004), Mat::Plastic, 0x4A1E28, (0xD9785F, 0.0050), 0x34435E, &paint);
    // hooked chin, grown out of the jaw tip
    let j = h.jaw(0.014, 0.02, 0.004); m.append(&cover_knob(vec3(0.0, j.t(-0.010) - 0.010, -0.006), vec3(0.0, 0.028, -0.007), 0.0090, 0xF2B79A, 0xD9705A));
    let lead = |u: f32, w: f32, r: bool| { let c = hx(0xC94F3E).lerp(hx(0xF28A5E), smoothstep(0.1, 0.9, w)); let c = if u < 0.09 { hx(0xFFF6EA) } else if u < 0.2 { hx(0x2A2436) } else { c }; if r { c * 0.90 } else { c } };
    let dusk = |u: f32, w: f32, r: bool| { let c = hx(0x2A3652).lerp(hx(0x6E7F9C), smoothstep(0.1, 0.9, w)); let _ = u; if r { c * 0.76 } else { c } };
    let tail = |u: f32, w: f32, r: bool| { let c = hx(0x34435E).lerp(hx(0x8291AC), smoothstep(0.1, 0.8, w)).lerp(hx(0xE4714F), smoothstep(0.55, 0.95, u) * 0.85); if r { c * 0.80 } else { c } };
    m.append(&mid_fin(Fin { rays: 11, rows: 4, root: 0.007, tip: 0.0024, notch: 0.04, sweep: 0.0 }, &[(0.0, 0.835, 0.044), (1.0, 0.835, -0.040)], &[(0.0, 0.985, 0.138), (0.25, 0.974, 0.070), (0.5, 0.955, 0.0), (0.75, 0.978, -0.070), (1.0, 1.0, -0.138)], 0.006, &tail));
    m.append(&mid_fin(Fin { rays: 9, rows: 3, root: 0.006, tip: 0.0022, notch: 0.06, sweep: -0.05 }, &[(0.0, 0.395, 0.092), (1.0, 0.540, 0.078)], &[(0.0, 0.450, 0.206), (0.5, 0.535, 0.172), (1.0, 0.610, 0.110)], 0.005, &dusk));
    m.append(&mid_fin(Fin { rays: 3, rows: 3, root: 0.007, tip: 0.0030, notch: 0.0, sweep: -0.10 }, &[(0.0, 0.690, 0.052), (1.0, 0.725, 0.044)], &[(0.0, 0.742, 0.092), (1.0, 0.762, 0.070)], 0.0, &dusk));
    m.append(&mid_fin(Fin { rays: 8, rows: 3, root: 0.006, tip: 0.0022, notch: 0.06, sweep: 0.05 }, &[(0.0, 0.620, -0.066), (1.0, 0.735, -0.038)], &[(0.0, 0.675, -0.168), (0.5, 0.735, -0.126), (1.0, 0.785, -0.074)], 0.004, &lead));
    m.append(&side_fins(&h, 0.245, -0.056, 0.45, 0.42, 0.016, Fin { rays: 7, rows: 3, root: 0.005, tip: 0.0020, notch: 0.05, sweep: 0.05 }, &[(0.0, 0.155, 0.012), (0.5, 0.130, -0.018), (1.0, 0.062, -0.034)], &lead));
    m.append(&side_fins(&h, 0.485, -0.090, 0.35, 0.62, 0.014, Fin { rays: 5, rows: 2, root: 0.005, tip: 0.0020, notch: 0.05, sweep: 0.05 }, &[(0.0, 0.115, 0.010), (0.5, 0.098, -0.014), (1.0, 0.052, -0.026)], &lead));
    let mut rng = Rng::new(31);
    let flecks: Vec<(f32, f32, f32)> = (0..18).map(|i| { let s = 0.27 + 0.48 * (i as f32 + 0.7 * rng.f()) / 18.0; let k = rng.f(); (s, lerp(0.66, 0.90, if i % 2 == 0 { rng.f() * 0.4 } else { 0.55 + 0.45 * rng.f() }), 0.0038 + 0.0050 * k * k) }).collect();
    // cloud lobes hanging from the dark back into the coral
    let lobes: Vec<(f32, f32, f32)> = [0.30f32, 0.365, 0.415, 0.485, 0.545, 0.595, 0.660, 0.715].iter().enumerate().map(|(i, s)| { let k = [1.0f32, 0.55, 0.85, 0.60, 0.95, 0.5, 0.75, 0.5][i]; (*s, 0.53 - 0.06 * k, 0.026 + 0.024 * k) }).collect();
    for sd in [1.0f32, -1.0] {
        m.append(&gill(&h, &[(0.160, 0.050), (0.204, 0.052), (0.228, 0.022), (0.244, -0.012), (0.222, -0.052), (0.180, -0.074), (0.152, -0.046), (0.144, 0.004)], sd, 0.0078, 0x10131F, (0x7C86A0, 0.12), &paint));
        for (s, u, r) in &lobes { m.append(&spot(&h, vec2(*s, lerp(h.b(*s), h.t(*s), *u)), *r * 1.10, *r * 0.62, 10, sd, 0.0006, false, 0x394761, 0x414F69)); }
        for (s, u, r) in &flecks { let y = lerp(h.b(*s), h.t(*s), *u); m.append(&spot(&h, vec2(*s, y), *r * 1.3, *r, 6, sd, *r * 0.22, true, 0xE9C3A6, 0xB99C98)); }
        m.append(&eye(&h, 0.096, 0.018, 0.0170, sd, 12, (0xF6E6B8, 0xC98F45), 0x161C30));
    }
    catch(m, &h, 0.42, 0.785, &|s| vec2(0.036 * ((s - 0.45) / 0.55).powi(2) + 0.012 * (s * 7.0).sin(), 0.02 * (s - 0.45).powi(2)))
}
/// Rounded hook from `p` along `d`.
fn cover_knob(p: Vec3, d: Vec3, r: f32, a: u32, b: u32) -> MeshData { let c = [p, p + d * 0.35, p + d * 0.7, p + d * 0.92, p + d]; let l = d.y.abs().max(1e-4); closed(pal_core::mesh::tube(&c, &[r, r * 0.92, r * 0.70, r * 0.40, r * 0.10], 8).map(|v| { let k = saturate((v.pos[1] - p.y) / l); tone(v, hx(a).lerp(hx(b), k)) }), Mat::Plastic) }
/// Reads as clear flesh: bright rim, darker watery core, faint warm bones, a silver sac behind the gills.
fn glass_perch() -> Built {
    let h = Hull::new(&[(0.0, 0.016), (0.03, 0.042), (0.10, 0.085), (0.20, 0.136), (0.32, 0.154), (0.48, 0.130), (0.64, 0.082), (0.76, 0.048), (0.84, 0.046)], &[(0.0, -0.020), (0.03, -0.042), (0.10, -0.078), (0.22, -0.116), (0.36, -0.126), (0.50, -0.108), (0.64, -0.066), (0.76, -0.038), (0.84, -0.038)],
        &[(0.0, 0.014), (0.05, 0.030), (0.15, 0.048), (0.32, 0.058), (0.52, 0.046), (0.70, 0.026), (0.83, 0.008), (0.855, 0.003)], 2.0, 0.5, Some((0.066, -0.018, -0.004)));
    let flesh = |s: f32, up: f32| { let rim = (up * 2.0 - 1.0).abs(); let c = hx(0x3F8C94).lerp(hx(0x74B9B8), smoothstep(0.10, 0.50, rim)).lerp(hx(0xC4EDE4), smoothstep(0.50, 0.80, rim)).lerp(hx(0xF2FFF8), smoothstep(0.80, 0.97, rim)); c.lerp(hx(0xBFE8E0), smoothstep(0.60, 0.82, s) * 0.55).lerp(hx(0x9AD3CE), smoothstep(0.14, 0.04, s) * 0.6) };
    let up = |p: Vec2| (p.y - h.b(p.x)) / (h.t(p.x) - h.b(p.x)).max(1e-4);
    let mut m = body(&h, &stations(0.066, 0.852, 27), 22, (0.004, 0.04, 0.004), Mat::Skin, 0x7C5A62, (0x8CC8C6, 0.0055), 0xA8D8D2, &|q| flesh(q.s, q.up) * if q.par { 1.02 } else { 0.98 });
    let web = |u: f32, w: f32, r: bool| { let c = hx(0xA8D8D2).lerp(hx(0xE9FBF4), smoothstep(0.2, 0.9, w)); let _ = u; if r { hx(0x5E9EA2).lerp(hx(0x9CCAC6), w) } else { c } };
    m.append(&mid_fin(Fin { rays: 9, rows: 3, root: 0.007, tip: 0.0024, notch: 0.06, sweep: 0.03 }, &[(0.0, 0.815, 0.045), (1.0, 0.815, -0.037)], &[(0.0, 0.990, 0.132), (0.3, 0.962, 0.066), (0.5, 0.945, 0.004), (0.7, 0.962, -0.060), (1.0, 1.0, -0.126)], 0.006, &web));
    let sail: Vec<(f32, f32, f32)> = (0..=4).map(|i| { let k = i as f32 / 4.0; let s = lerp(0.240, 0.430, k); (k, s, h.t(s) - 0.010) }).collect(); let st: Vec<(f32, f32, f32)> = sail.iter().map(|q| { let l = key(&[(0.0, 0.090), (0.25, 0.150), (0.6, 0.100), (1.0, 0.034)], q.0); (q.0, q.1 + l * 0.45, q.2 + l) }).collect();
    m.append(&mid_fin(Fin { rays: 7, rows: 3, root: 0.007, tip: 0.0018, notch: 0.30, sweep: -0.06 }, &sail, &st, 0.004, &web));
    m.append(&mid_fin(Fin { rays: 8, rows: 2, root: 0.006, tip: 0.0022, notch: 0.06, sweep: -0.04 }, &[(0.0, 0.490, 0.116), (1.0, 0.680, 0.062)], &[(0.0, 0.550, 0.206), (0.5, 0.645, 0.164), (1.0, 0.740, 0.098)], 0.004, &web));
    m.append(&mid_fin(Fin { rays: 7, rows: 2, root: 0.006, tip: 0.0022, notch: 0.06, sweep: 0.04 }, &[(0.0, 0.530, -0.090), (1.0, 0.690, -0.046)], &[(0.0, 0.590, -0.176), (0.5, 0.670, -0.136), (1.0, 0.745, -0.080)], 0.004, &web));
    m.append(&side_fins(&h, 0.265, -0.028, 0.45, 0.30, 0.016, Fin { rays: 5, rows: 2, root: 0.005, tip: 0.0020, notch: 0.06, sweep: 0.04 }, &[(0.0, 0.140, 0.022), (0.5, 0.130, -0.012), (1.0, 0.070, -0.032)], &web));
    let bone = hx(0xF6D9C4); let c = |p: Vec2| flesh(p.x, up(p));
    let spine = poly(&[(0.215, 0.030), (0.34, 0.034), (0.50, 0.026), (0.66, 0.014), (0.83, 0.004)], 4); let sy = |s: f32| key(&[(0.215, 0.030), (0.34, 0.034), (0.50, 0.026), (0.66, 0.014), (0.83, 0.004)], s);
    for sd in [1.0f32, -1.0] {
        m.append(&cover(&h, &loopy(&[(0.215, 0.012), (0.300, 0.010), (0.380, -0.016), (0.390, -0.046), (0.320, -0.078), (0.240, -0.074)], 2), sd, 0.0016, Mat::Plastic, &|k, p| hx(0xEE9F8C).lerp(hx(0xC9656A), smoothstep(-0.02, -0.07, p.y)).lerp(c(p), smoothstep(0.80, 1.0, k))));
        m.append(&line(&h, &spine, sd, 0.0110, 0.0012, Mat::Skin, &c, bone * 0.97));
        for i in 0..9 { let s = 0.275 + 0.056 * i as f32; let (a, k) = (sy(s), 1.0 - i as f32 * 0.085); let (t, b) = (h.t(s) - a, a - h.b(s)); m.append(&line(&h, &poly(&[(s, a), (s + 0.020, a + t * 0.40 * k), (s + 0.050, a + t * 0.74 * k)], 2), sd, 0.0070, 0.0009, Mat::Skin, &c, bone * (0.98 - 0.02 * i as f32))); if i > 1 { m.append(&line(&h, &poly(&[(s, a), (s + 0.018, a - b * 0.40 * k), (s + 0.046, a - b * 0.74 * k)], 2), sd, 0.0070, 0.0009, Mat::Skin, &c, bone * (0.98 - 0.02 * i as f32))); } }
        m.append(&gill(&h, &[(0.140, 0.050), (0.190, 0.056), (0.216, 0.026), (0.232, -0.010), (0.210, -0.050), (0.166, -0.078), (0.134, -0.050), (0.124, 0.002)], sd, 0.0052, 0x2C6F78, (0xDDF5EC, 0.35), &|q| flesh(q.s, q.up)));
        m.append(&eye(&h, 0.098, 0.020, 0.0225, sd, 12, (0xF4FBF2, 0x7CCBC4), 0x2C6F78));
    }
    // a little light from inside keeps the shaded side watery
    for v in &mut m.verts { if v.mat == Mat::Skin as u8 { v.emis = 3 } }
    catch(m, &h, 0.28, 0.775, &|s| vec2(0.040 * ((s - 0.42) / 0.58).powi(2), 0.0))
}

// ---------- the rod ----------
/// Centre of the end ring: the line leaves here.
pub const ROD_TIP: Vec3 = g(0.0, 0.119, 1.585);
/// Left palm, on the underside of the fore grip.
pub const ROD_LEFT: Vec3 = g(0.0, -0.0165, 0.300);
/// Forward positions: foot, end ring; start and height of the upward sweep.
const FOOT: f32 = -0.310; const TIP: f32 = 1.585; const RISE: (f32, f32) = (0.36, 0.105);
fn sweep(f: f32) -> f32 { let k = saturate((f - RISE.0) / (TIP - RISE.0)); RISE.1 * k.powf(1.7) }
fn blank(f: f32) -> f32 { lerp(0.0142, 0.0056, saturate((f - 0.38) / (TIP - 0.38)).powf(0.85)) }
/// SKERROW "Tidestaff": a ranging pole turned into a rod. Banded blank, cork grips, a tape-drum reel with a fathom counter.
fn tide_rod() -> Built {
    let mut a = Asm::default();
    let coral = BAND[0]; let cream = BAND[1]; let ink = BAND[2];
    let ferr = |p: &[(f32, f32)], b: f32, n: u32| turn(p, b, n).fwd();
    // foot: rubber button in a brass cup
    a.add(ferr(&[(0.0, FOOT), (0.013, FOOT), (0.0195, FOOT + 0.010), (0.0195, FOOT + 0.024)], 0.0, 12).pt(RUBBER)); a.add(ferr(&[(0.0190, FOOT + 0.021), (0.0215, FOOT + 0.0225), (0.0215, FOOT + 0.0325), (0.0180, FOOT + 0.0345)], 0.0, 12).pt(BRS));
    // cork grips: stacked discs, two burnt rings, swell for the palm
    let cork = |a: &mut Asm, f0: f32, f1: f32, n: usize, r: &dyn Fn(f32) -> f32| for i in 0..n { let (p, q) = (lerp(f0, f1, i as f32 / n as f32), lerp(f0, f1, (i + 1) as f32 / n as f32)); let c = match i % 4 { 0 => 0xB98656, 1 => 0xA97747, 2 => 0xC29262, _ => 0xAF7E4F }; let (x, y) = (r(p), r(q)); a.add(ferr(&[(x + 0.0002, p), (y - 0.0003, q)], 0.0, 14).pt(CORK.hue(c))); };
    cork(&mut a, FOOT + 0.034, 0.080, 10, &|f| 0.0178 + 0.0028 * (-((f - 0.0) / 0.055).powi(2)).exp() + 0.0024 * smoothstep(-0.20, -0.275, f)); cork(&mut a, 0.232, 0.368, 5, &|f| lerp(0.0188, 0.0150, smoothstep(0.232, 0.368, f)) - 0.0012 * ((f - 0.29) * 60.0).cos());
    // waxed cord whipped over the rear grip
    let cord: Vec<(f32, f32)> = (0..=8).map(|i| (if i % 2 == 0 { 0.0190 } else { 0.0224 }, -0.2145 + 0.0670 * i as f32 / 8.0)).collect(); a.add(ferr(&cord, 0.0, 12).pt(CANVAS.hue(0xD9583F)));
    for f in [-0.218, -0.144] { a.add(ferr(&[(0.015, f - 0.0035), (0.0206, f - 0.0035), (0.0206, f + 0.0035), (0.015, f + 0.0035)], 0.0, 12).pt(CANVAS.hue(0xE9DDC2))); }
    // reel seat: ink tube, brass hoods, knurled lock ring
    a.add(ferr(&[(0.0165, 0.080), (0.0165, 0.232)], 0.0, 14).pt(INK)); for (f, l) in [(0.079, 0.014), (0.210, 0.022)] { a.add(ferr(&[(0.0160, f), (0.0205, f + 0.0020), (0.0205, f + l - 0.0020), (0.0160, f + l)], 0.0, 14).pt(BRS)); } a.add(slab(&ngon(0.0, 0.0, 0.0228, 10, 0.5), &[], 0.013, 0.0022).go(0.0, 0.0, 0.2025).pt(ZINC));
    reel(&mut a);
    // blank (coral bands stand 0.2 mm proud, so that the LODs neither mix them into the cream nor drop the short ones): one ranging band low down, a long coral end that shows a bite
    a.add(ferr(&[(0.0140, 0.366), (0.0172, 0.367), (0.0160, 0.384), (0.0160, 0.395), (0.0085, 0.396)], 0.0, 12).pt(BRS));
    let bands: [(f32, Pt); 8] = [(0.385, cream), (0.630, coral), (0.676, cream), (0.690, ink), (0.708, cream), (1.182, ink), (1.204, cream), (1.240, coral)];
    for (i, (f, p)) in bands.iter().enumerate() { let e = bands.get(i + 1).map_or(TIP - 0.012, |b| b.0); let n = ((e - f) / 0.110).ceil().max(1.0) as usize; let pr: Vec<(f32, f32)> = (0..=n).map(|k| { let q = lerp(*f, e, k as f32 / n as f32); (blank(q) + if p.col == coral.col { 0.0002 } else { 0.0 }, q) }).collect(); a.add(turn(&pr, 0.0, 9).fwd().pt(p.hue(if p.col == cream.col { 0xEDE0C4 } else { p.col }))); }
    // guides: brass ring, pale liner, two feet under thread whippings
    let guides = [(0.560f32, 0.0290f32), (0.780, 0.0230), (0.965, 0.0185), (1.125, 0.0155), (1.265, 0.0132), (1.385, 0.0116), (1.490, 0.0104)]; let mut path = vec![g(0.0, REEL.0 + 0.030, REEL.1 + 0.030), g(0.0, REEL.0 + 0.026, REEL.1 + 0.062)];
    for (f, r) in guides { let c = blank(f) + r + 0.009; path.push(g(0.0, c, f)); let n = if r > 0.020 { 14 } else if r > 0.014 { 12 } else { 9 }; a.add(turn(&[(r * 0.76, -0.0038), (r * 1.02, -0.0024), (r * 1.02, 0.0024), (r * 0.76, 0.0038)], 0.0, n).fwd().go(0.0, c, f).pt(BRS)); a.add(turn(&[(r * 0.76, 0.0038), (r * 0.76, -0.0038)], 0.0, n).fwd().go(0.0, c, f).pt(CHALK));
        for (d, x) in [(-1.0f32, 0.0f32), (1.0, 0.0)] { let l = r * 1.15 + 0.012; let t = r * 0.11 + 0.0016; a.add(pal_core::mesh::tube(&[g(x * r, c - r * 0.95, f), g(0.0, blank(f) + 0.005, f + d * l * 0.55), g(0.0, blank(f) + 0.0010, f + d * l)], &[t], 4).pt(BRS)); }
        for d in [-1.0f32, 1.0] { let m = f + d * (r * 1.15 + 0.012); let w = 0.009 + r * 0.22; let q = blank(m) + 0.0026; a.add(ferr(&[(q - 0.0022, m - w), (q, m - w * 0.6), (q, m + w * 0.6), (q - 0.0022, m + w)], 0.0, 9).pt(CANVAS.hue(0x26345A))); } }
    // end ring on a sleeve, hook keeper, and the line itself
    let c = blank(TIP) + 0.0098; a.add(ferr(&[(0.0040, TIP - 0.034), (0.0068, TIP - 0.032), (0.0060, TIP), (0.0, TIP + 0.004)], 0.0, 8).pt(BRS)); a.add(hoop(0.0046, 0.0092, 0.0062, 0.0, 9).fwd().go(0.0, c, TIP).pt(BRS)); path.push(g(0.0, c, TIP));
    a.add(pal_core::mesh::tube(&[g(0.0, -0.0125, 0.408), g(0.0, -0.0215, 0.413), g(0.0, -0.0215, 0.424), g(0.0, -0.0118, 0.430)], &[0.0014], 4).pt(ZINC)); a.add(pal_core::mesh::tube(&path, &[0.0013], 3).pt(CHALK.hue(0xBFE3DC)));
    let mut m = a.0; m = tessellate(m, 0.30); for v in &mut m.verts { let f = -v.pos[2]; let d = (sweep(f + 0.002) - sweep(f - 0.002)) / 0.004; v.pos[1] += sweep(f); let n = v.n(); v.set_n(vec3(n.x, n.y, n.z + n.y * d)); } (bake(m, 72, 0.05, false), vec![])
}
/// Drum centre (height, forward) and side-plate radius.
const REEL: (f32, f32, f32) = (0.0860, 0.150, 0.0550);
/// Aged brass: darker than the dial brass, so that rims stand off the ivory.
const BRS: Pt = pt(Mat::MetalBare, 0xB97B26, 0.45);
/// Tape drum on top of the seat: windowed ivory cheeks, brass pillars, crank on the right, tension dial on the left, fathom counter facing the angler.
fn reel(a: &mut Asm) {
    let (y, f, r) = REEL; let hw = 0.0265; let across = |m: MeshData| m.right();
    a.add(plate(&rnd(&[(f - 0.062, 0.0145, 0.0), (f + 0.062, 0.0145, 0.0), (f + 0.040, 0.0215, 0.004), (f + 0.016, 0.034, 0.006), (f - 0.016, 0.034, 0.006), (f - 0.040, 0.0215, 0.004)], 1), &[], 0.017, 0.0022).pt(BRS));
    // wound line with a slight crown, and the drum flanges
    a.add(across(turn(&[(0.034, -0.022), (0.0364, -0.008), (0.0364, 0.008), (0.034, 0.022)], 0.0, 16)).go(0.0, y, f).pt(CANVAS.hue(0x2B9A98)));
    for s in [-1.0f32, 1.0] { a.add(across(turn(&[(0.016, -0.0012), (0.0470, -0.0012), (0.0470, 0.0012), (0.016, 0.0012)], 0.0, 18)).go(s * 0.0205, y, f).pt(INK)); }
    for s in [-1.0f32, 1.0] { let mut holes = vec![]; for i in 0..5 { let k = (i as f32 + 0.25) / 5.0 * TAU; holes.push(ngon(f + k.cos() * r * 0.66, y + k.sin() * r * 0.66, r * 0.190, 7, 0.0)) } let o: Vec<Vec2> = ngon(f, y, r, 22, 0.5);
        a.add(plate(&o, &holes, 0.0056, 0.0).go(s * hw, 0.0, 0.0).pt(IVORY)); a.add(across(turn(&[(r - 0.0030, -0.0046), (r + 0.0030, -0.0032), (r + 0.0030, 0.0032), (r - 0.0030, 0.0046)], 0.0, 22)).go(s * hw, y, f).pt(BRS)); }
    for i in 0..4 { let k = (i as f32 + 0.5) / 4.0 * TAU + 0.35; a.add(turn(&[(0.0034, 0.0), (0.0034, hw * 2.0)], 0.0, 6).right().go(-hw, y + k.sin() * (r - 0.0045), f + k.cos() * (r - 0.0045)).pt(BRS)); }
    // level-wind bar with its travelling eye
    for d in [0.0f32, 0.0075] { a.add(turn(&[(0.0022, 0.0), (0.0022, hw * 2.0)], 0.0, 4).right().go(-hw, y + 0.006 + d, f + r + 0.0100).pt(ZINC)); } for s in [-1.0f32, 1.0] { a.add(block(0.0056, 0.020, 0.020, 0.0).go(s * hw, y + 0.0095, f + r + 0.0060).pt(IVORY)); } a.add(hoop(0.0032, 0.0076, 0.0110, 0.0, 8).fwd().go(0.0, y + 0.0190, f + r + 0.0110).pt(BRS)); a.add(block(0.0100, 0.0150, 0.0090, 0.0).go(0.0, y + 0.0085, f + r + 0.0110).pt(BRS));
    // right: gear case, clutch wheel, crank with counterweight and knob
    let x = hw + 0.0028; a.add(across(turn(&[(0.0250, 0.0), (0.0240, 0.0060), (0.0215, 0.0085), (0.0, 0.0085)], 0.0, 16)).go(x, y, f).pt(IVORY_DK)); a.add(slab(&knurl(0.0150, 0.0185, 6), &[], 0.0050, 0.0014).ry(FRAC_PI_2).go(x + 0.0120, y, f).pt(BRS)); a.add(across(rod(0.0062, 0.0130, 0.0, 8)).go(x + 0.0120, y, f).pt(STEEL));
    let (sa, ca) = (-0.55f32).sin_cos(); let at = |u: f32, v: f32| vec2(f + ca * u - sa * v, y + sa * u + ca * v); let arm = [(-0.030, -0.0100), (-0.016, -0.0125), (0.004, -0.0090), (0.056, -0.0062), (0.0640, -0.0036), (0.0640, 0.0036), (0.056, 0.0062), (0.004, 0.0090), (-0.016, 0.0125), (-0.030, 0.0100)].map(|p| at(p.0, p.1));
    a.add(plate(&arm, &[], 0.0052, 0.0014).go(x + 0.0215, 0.0, 0.0).pt(STEEL_LT)); a.add(screw(0.0056).right().go(x + 0.0245, y, f).pt(BRS)); let k = at(0.0565, 0.0);
    a.add(across(turn(&[(0.0, 0.0), (0.0052, 0.0), (0.0056, 0.004), (0.0104, 0.0070), (0.0134, 0.0150), (0.0134, 0.0220), (0.0096, 0.0280), (0.0, 0.0290)], 0.0, 12)).go(x + 0.0240, k.y, k.x).pt(CORAL)); a.add(across(turn(&[(0.0, 0.0), (0.0042, 0.0), (0.0036, 0.0016), (0.0, 0.0016)], 0.0, 10)).go(x + 0.0526, k.y, k.x).pt(BRS));
    // left: tension dial, click lever
    a.add(slab(&knurl(0.0195, 0.0230, 7), &[], 0.0090, 0.0).ry(FRAC_PI_2).go(-hw - 0.0070, y, f).pt(BRS)); a.add(across(turn(&[(0.0, -0.0050), (0.0100, -0.0050), (0.0125, 0.0), (0.0125, 0.0050)], 0.0, 12)).go(-hw - 0.0125, y, f).pt(INK)); a.add(across(turn(&[(0.0, -0.0025), (0.0042, -0.0025), (0.0042, 0.0025)], 0.0, 6)).go(-hw - 0.0170, y, f).pt(STEEL_LT)); a.add(plate(&slot(f - 0.026, y - 0.026, 0.0075, 0.020, 0.006, 0.002), &[], 0.0050, 0.0).go(-hw - 0.0050, 0.0, 0.0).pt(CORAL));
    // fathom counter: hooded box behind the drum, three number wheels
    let (cy, cf) = (y + 0.030, f - r - 0.0040); a.add(plate(&rnd(&[(cf - 0.012, cy - 0.013, 0.002), (cf + 0.016, cy - 0.013, 0.0), (cf + 0.020, cy + 0.012, 0.003), (cf - 0.008, cy + 0.012, 0.0), (cf - 0.0150, cy + 0.0060, 0.0)], 2), &[], 0.044, 0.0024).pt(INK)); for (i, c) in [0xF1E6CE, 0xF1E6CE, 0xEE6345].iter().enumerate() { let q = (i as f32 - 1.0) * 0.0115; a.add(rod(0.0068, 0.0092, 0.0, 10).right().go(q - 0.0046, cy - 0.0025, cf - 0.0095).pt(CHALK.hue(*c))); a.add(block(0.0016, 0.0068, 0.0016, 0.0).go(q, cy - 0.0020, cf - 0.0162).pt(INK_DK)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Distance to the surface, sampled inside every triangle.
    fn near(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (0..=8).flat_map(|i| (0..=8 - i).map(move |j| (i as f32 / 8.0, j as f32 / 8.0))).map(|(u, v)| (a * u + b * v + c * (1.0 - u - v)).distance(p)).fold(9.0, f32::min) }).fold(9.0, f32::min) }
    #[test]
    fn rod_points_lie_on_the_mesh() {
        let m = tide_rod().0; let (a, b) = m.bounds(); println!("rod {} tris, {:?}, tip {:.4}, left {:.4}, length {:.3}", m.tris(), (a, b), near(&m, ROD_TIP), near(&m, ROD_LEFT), b.z - a.z);
        assert!(near(&m, ROD_TIP) < 0.005, "tip"); assert!(near(&m, ROD_LEFT) < 0.005, "left palm"); assert!((4_000..=6_000).contains(&m.tris()), "{} triangles", m.tris()); assert!((b.z - a.z - 1.9).abs() < 0.02 && ROD_TIP.y > 0.05);
    }
    #[test]
    fn fish_sizes_budgets_and_rest() {
        let mut bad = vec![]; let size = [0.16f32, 0.26, 0.38, 0.30, 0.55, 0.42, 0.28];
        for ((name, _, _), len) in FISH_REST.iter().zip(size) { let Some(e) = list().into_iter().find(|e| e.0 == *name) else { bad.push(format!("{name} missing")); continue }; let m = e.1().0; let (a, b) = m.bounds(); let lay = m.clone().transform(fish_rest(name).unwrap_or(Mat4::IDENTITY)); let (la, lb) = lay.bounds();
            println!("(\"{name}\", {:.4}, {:.4})  {} tris, {:.3} m long, {:.3} high, {:.3} wide; at rest y {:.4}, z mid {:.4}", -a.x, -(a.z + b.z) * 0.5, m.tris(), b.z - a.z, b.y - a.y, b.x - a.x, la.y, (la.z + lb.z) * 0.5);
            if !(2_000..=5_000).contains(&m.tris()) { bad.push(format!("{name}: {} triangles", m.tris())) } if (b.z - a.z - len).abs() > len * 0.05 { bad.push(format!("{name}: {:.3} m long", b.z - a.z)) } if la.y.abs() > 0.002 || (la.z + lb.z).abs() > 0.004 { bad.push(format!("{name}: rest is off")) }
            if m.verts.iter().any(|v| !v.p().is_finite()) { bad.push(format!("{name}: not finite")) } }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
