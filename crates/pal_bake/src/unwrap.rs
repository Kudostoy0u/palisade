//! Automatic UV unwrap: charts from user labels, hard edges and distortion; tubes are slit along the cheapest hidden path instead of being chopped up;
//! LSCM start, as-rigid-as-possible finish (even texel density), bitmap packing. UVs are never mirrored, so B = N x T everywhere.
use glam::*;
use pal_core::math::Rng;
use pal_core::mesh::*;
use rayon::prelude::*;
use std::collections::{BinaryHeap, HashMap, HashSet};

pub type LabelFn<'a> = dyn Fn(Vec3, Vec3) -> u32 + Sync + Send + 'a;
pub type ScalarFn<'a> = dyn Fn(Vec3) -> f32 + Sync + Send + 'a;
/// One part to unwrap. Charts never cross `label` changes or edges sharper than `hard` degrees.
pub struct UnwrapPart<'a> {
    pub mesh: &'a MeshData, /// texel density multiplier
    pub density: f32, pub hard: f32, pub label: Option<&'a LabelFn<'a>>,
    /// cost multiplier for running a slit through this point (low = hidden, good place for a seam)
    pub cost: Option<&'a ScalarFn<'a>>,
    /// thread direction of cloth or grain: becomes +V of every chart (zero = free)
    pub grain: Vec3,
}
/// Placement of a chart: metres = inv * (uv - off), with +y along the grain.
#[derive(Clone, Copy, Debug)]
pub struct Chart { pub part: u32, pub inv: Mat2, pub off: Vec2 }
pub struct Unwrapped { pub mesh: MeshData, pub tri_chart: Vec<u32>, pub charts: Vec<Chart>, /// texels per metre at density 1
    pub ppm: f32, /// share of the atlas covered by charts
    pub fill: f32, /// area-weighted RMS stretch error, 0 = isometric
    pub stretch: f32 }

struct Topo { tv: Vec<[u32; 3]>, pos: Vec<Vec3>, nb: Vec<[(u32, u8); 3]>, n: Vec<Vec3>, area: Vec<f32>, cen: Vec<Vec3>, src: Vec<u32> }
const NONE: u32 = u32::MAX;

fn topo(m: &MeshData) -> Topo {
    let mut ids: HashMap<[i32; 3], u32> = HashMap::new(); let mut pos = vec![];
    let map: Vec<u32> = m.verts.iter().map(|v| *ids.entry(v.pos.map(|x| (x * 20000.0).round() as i32)).or_insert_with(|| { pos.push(v.p()); pos.len() as u32 - 1 })).collect();
    let mut t = Topo { tv: vec![], pos, nb: vec![], n: vec![], area: vec![], cen: vec![], src: vec![] };
    for (i, c) in m.idx.chunks(3).enumerate() {
        let v = [map[c[0] as usize], map[c[1] as usize], map[c[2] as usize]]; if v[0] == v[1] || v[1] == v[2] || v[0] == v[2] { continue }
        let p = v.map(|k| t.pos[k as usize]); let n = (p[1] - p[0]).cross(p[2] - p[0]); let a = n.length() * 0.5; if a < 1e-12 { continue }
        t.tv.push(v); t.n.push(n / (2.0 * a)); t.area.push(a); t.cen.push((p[0] + p[1] + p[2]) / 3.0); t.src.push(i as u32);
    }
    let mut e: HashMap<(u32, u32), (u32, u8, u8)> = HashMap::new();
    for (i, v) in t.tv.iter().enumerate() { for k in 0..3 { e.entry((v[k], v[(k + 1) % 3])).and_modify(|x| x.2 = 1).or_insert((i as u32, k as u8, 0)); } }
    t.nb = t.tv.iter().map(|v| std::array::from_fn(|k| { let (a, b) = (v[k], v[(k + 1) % 3]); if e.get(&(a, b)).is_some_and(|x| x.2 == 1) { return (NONE, 0) } match e.get(&(b, a)) { Some(&(j, q, 0)) => (j, q), _ => (NONE, 0) } })).collect();
    t
}

#[derive(Clone, Default)]
struct Work { tris: Vec<u32>, cuts: HashSet<(u32, u8)> }
struct Local { pos: Vec<Vec3>, f: Vec<[u32; 3]>, loops: Vec<Vec<u32>>, chi: i32 }

fn local(t: &Topo, w: &Work) -> Local {
    let at: HashMap<u32, u32> = w.tris.iter().enumerate().map(|(i, t)| (*t, i as u32)).collect(); let n = w.tris.len();
    let mut uf: Vec<u32> = (0..3 * n as u32).collect(); fn root(u: &mut [u32], mut i: u32) -> u32 { while u[i as usize] != i { u[i as usize] = u[u[i as usize] as usize]; i = u[i as usize] } i }
    let mut open = vec![];
    for (i, &g) in w.tris.iter().enumerate() { for k in 0..3u32 { let (j, q) = t.nb[g as usize][k as usize]; let inside = j != NONE && !w.cuts.contains(&(g, k as u8)); let lj = if inside { at.get(&j) } else { None };
        match lj { Some(&lj) => { for (a, b) in [(i as u32 * 3 + k, lj * 3 + (q as u32 + 1) % 3), (i as u32 * 3 + (k + 1) % 3, lj * 3 + q as u32)] { let (a, b) = (root(&mut uf, a), root(&mut uf, b)); if a != b { uf[a.max(b) as usize] = a.min(b) } } } None => open.push((i as u32 * 3 + k, i as u32 * 3 + (k + 1) % 3)) } } }
    let mut id = vec![NONE; 3 * n]; let mut pos = vec![]; let mut f = vec![[0u32; 3]; n];
    for i in 0..n { for k in 0..3 { let r = root(&mut uf, (i * 3 + k) as u32) as usize; if id[r] == NONE { id[r] = pos.len() as u32; pos.push(t.pos[t.tv[w.tris[i] as usize][k] as usize]) } f[i][k] = id[r] } }
    let next: HashMap<u32, u32> = open.iter().map(|&(a, b)| (f[a as usize / 3][a as usize % 3], f[b as usize / 3][b as usize % 3])).collect();
    let mut seen = HashSet::new(); let mut loops = vec![]; let mut starts: Vec<u32> = next.keys().copied().collect(); starts.sort_unstable();
    for s in starts { if seen.contains(&s) { continue } let mut l = vec![]; let mut c = s; while seen.insert(c) { l.push(c); match next.get(&c) { Some(&x) => c = x, None => break } } loops.push(l) }
    let e = (3 * n + open.len()) / 2; Local { chi: pos.len() as i32 - e as i32 + n as i32, pos, f, loops }
}

#[derive(PartialEq)] struct Hp(f32, u32);
impl Eq for Hp {}
impl PartialOrd for Hp { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Hp { fn cmp(&self, o: &Self) -> std::cmp::Ordering { o.0.total_cmp(&self.0).then(o.1.cmp(&self.1)) } }

/// Slit from the largest boundary loop to the cheapest other loop. False if impossible.
fn slit(w: &mut Work, l: &Local, cost: &ScalarFn) -> bool {
    let len = |lp: &Vec<u32>| -> f32 { (0..lp.len()).map(|i| l.pos[lp[i] as usize].distance(l.pos[lp[(i + 1) % lp.len()] as usize])).sum() };
    let Some(first) = (0..l.loops.len()).max_by(|&a, &b| len(&l.loops[a]).total_cmp(&len(&l.loops[b]))) else { return false };
    let mut lid = vec![NONE; l.pos.len()]; for (i, lp) in l.loops.iter().enumerate() { for v in lp { lid[*v as usize] = i as u32 } }
    let mut adj: Vec<Vec<(u32, u32, u8)>> = vec![vec![]; l.pos.len()]; for (i, f) in l.f.iter().enumerate() { for k in 0..3 { let (a, b) = (f[k], f[(k + 1) % 3]); adj[a as usize].push((b, i as u32, k as u8)); adj[b as usize].push((a, i as u32, k as u8)) } }
    let mut d = vec![f32::MAX; l.pos.len()]; let mut from = vec![NONE; l.pos.len()]; let mut h = BinaryHeap::new(); for v in &l.loops[first] { d[*v as usize] = 0.0; h.push(Hp(0.0, *v)) }
    let mut end = NONE;
    while let Some(Hp(x, v)) = h.pop() { if x > d[v as usize] { continue } let li = lid[v as usize]; if li != NONE && li != first as u32 { end = v; break }
        for &(b, _, _) in &adj[v as usize] { let (p, q) = (l.pos[v as usize], l.pos[b as usize]); let c = x + p.distance(q) * cost((p + q) * 0.5).max(1e-3) + 1e-6; if c < d[b as usize] { d[b as usize] = c; from[b as usize] = v; h.push(Hp(c, b)) } } }
    if end == NONE { return false } let mut v = end; let mut n = 0;
    while from[v as usize] != NONE { let u = from[v as usize]; for &(b, tri, k) in &adj[v as usize] { if b == u { w.cuts.insert((w.tris[tri as usize], k)); n += 1 } } v = u }
    n > 0
}

/// Balanced two-way split along sharp or concave dual edges.
fn split(t: &Topo, w: &Work, seed: u64) -> Vec<Work> {
    let at: HashMap<u32, u32> = w.tris.iter().enumerate().map(|(i, t)| (*t, i as u32)).collect(); let n = w.tris.len();
    let adj: Vec<Vec<(u32, f32)>> = w.tris.iter().map(|&g| (0..3u8).filter_map(|k| { let (j, _) = t.nb[g as usize][k as usize]; if j == NONE || w.cuts.contains(&(g, k)) { return None } let lj = *at.get(&j)?; let c = 1.0 - t.n[g as usize].dot(t.n[j as usize]); Some((lj, t.cen[g as usize].distance(t.cen[j as usize]) * (1.0 + 14.0 * c) + c * 0.01 + 1e-7)) }).collect()).collect();
    let dij = |s: &[u32]| -> (Vec<f32>, Vec<u32>) { let mut d = vec![f32::MAX; n]; let mut o = vec![NONE; n]; let mut h = BinaryHeap::new(); for (i, &x) in s.iter().enumerate() { d[x as usize] = 0.0; o[x as usize] = i as u32; h.push(Hp(0.0, x)) }
        while let Some(Hp(x, v)) = h.pop() { if x > d[v as usize] { continue } for &(b, c) in &adj[v as usize] { let y = x + c; if y < d[b as usize] { d[b as usize] = y; o[b as usize] = o[v as usize]; h.push(Hp(y, b)) } } } (d, o) };
    let far = |d: &[f32]| (0..n).filter(|i| d[*i] < f32::MAX).max_by(|&a, &b| d[a].total_cmp(&d[b])).unwrap_or(0) as u32;
    let s0 = Rng::new(seed).below(n) as u32; let a = far(&dij(&[s0]).0); let b = far(&dij(&[a]).0); let mut s = [a, b]; if a == b { s = [0, n as u32 - 1] }
    let mut own = dij(&s).1;
    for _ in 0..4 { // move seeds to the area centre of their half
        let mut c = [Vec3::ZERO; 2]; let mut ar = [1e-12f32; 2]; for i in 0..n { let o = own[i]; if o == NONE { continue } let g = w.tris[i] as usize; c[o as usize] += t.cen[g] * t.area[g]; ar[o as usize] += t.area[g] }
        let mut best = [(f32::MAX, 0u32); 2]; for i in 0..n { let o = own[i]; if o == NONE { continue } let d = t.cen[w.tris[i] as usize].distance_squared(c[o as usize] / ar[o as usize]); if d < best[o as usize].0 { best[o as usize] = (d, i as u32) } }
        let q = [best[0].1, best[1].1]; if q[0] == q[1] || q == s { break } s = q; own = dij(&s).1; }
    for _ in 0..3 { let old = own.clone(); for i in 0..n { let k = adj[i].iter().filter(|x| old[x.0 as usize] != old[i]).count(); if (k >= 2 && adj[i].len() == 3) || (k == 1 && adj[i].len() == 1) { own[i] = 1 - old[i].min(1) } } }
    let mut seen = vec![false; n]; let mut out = vec![];
    for i in 0..n { if seen[i] { continue } seen[i] = true; let mut st = vec![i]; let mut tr = vec![]; while let Some(x) = st.pop() { tr.push(w.tris[x]); for &(b, _) in &adj[x] { if !seen[b as usize] && own[b as usize] == own[i] { seen[b as usize] = true; st.push(b as usize) } } } let s: HashSet<u32> = tr.iter().copied().collect(); let cuts = w.cuts.iter().filter(|c| s.contains(&c.0)).copied().collect(); out.push(Work { tris: tr, cuts }) }
    if out.len() < 2 && n > 1 { let (a, b) = w.tris.split_at(n / 2); out = [a, b].iter().flat_map(|s| islands(t, s, &w.cuts, &|_, _| true)).collect() }
    out
}
fn islands(t: &Topo, tris: &[u32], cuts: &HashSet<(u32, u8)>, ok: &dyn Fn(u32, u32) -> bool) -> Vec<Work> {
    let set: HashSet<u32> = tris.iter().copied().collect(); let mut seen = HashSet::new(); let mut out = vec![];
    for &s in tris { if !seen.insert(s) { continue } let mut st = vec![s]; let mut tr = vec![]; while let Some(x) = st.pop() { tr.push(x); for k in 0..3u8 { let j = t.nb[x as usize][k as usize].0; if j != NONE && set.contains(&j) && !cuts.contains(&(x, k)) && ok(x, j) && seen.insert(j) { st.push(j) } } }
        let ts: HashSet<u32> = tr.iter().copied().collect(); let mut c: HashSet<(u32, u8)> = cuts.iter().filter(|c| ts.contains(&c.0)).copied().collect();
        for &x in &tr { for k in 0..3u8 { let (j, q) = t.nb[x as usize][k as usize]; if j != NONE && ts.contains(&j) && !ok(x, j) { c.insert((x, k)); c.insert((j, q)); } } }
        out.push(Work { tris: tr, cuts: c }) }
    out
}

fn cmul(a: Vec2, b: Vec2) -> Vec2 { vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x) }
fn conj(a: Vec2) -> Vec2 { vec2(a.x, -a.y) }
fn dot(a: &[Vec2], b: &[Vec2]) -> f64 { a.iter().zip(b).map(|(x, y)| (x.x * y.x + x.y * y.y) as f64).sum() }
struct Cg<'a> { diag: &'a [f32], fix: &'a [bool], it: usize, tol: f64 }
/// Preconditioned conjugate gradients for a symmetric operator; `fix` rows never move.
fn cg(x: &mut [Vec2], rhs: Option<&[Vec2]>, c: &Cg, op: &dyn Fn(&[Vec2], &mut [Vec2])) {
    let n = x.len(); let mut r = vec![Vec2::ZERO; n]; op(x, &mut r); for i in 0..n { r[i] = if c.fix[i] { Vec2::ZERO } else { rhs.map_or(Vec2::ZERO, |b| b[i]) - r[i] } }
    let mut z: Vec<Vec2> = r.iter().zip(c.diag).map(|(r, d)| *r / d.max(1e-12)).collect(); let mut p = z.clone(); let mut rz = dot(&r, &z); let r0 = rz; let mut q = vec![Vec2::ZERO; n];
    for _ in 0..c.it { if rz <= r0 * c.tol || rz < 1e-30 { break } op(&p, &mut q); for i in 0..n { if c.fix[i] { q[i] = Vec2::ZERO } } let pq = dot(&p, &q); if pq <= 0.0 { break } let a = (rz / pq) as f32;
        for i in 0..n { x[i] += p[i] * a; r[i] -= q[i] * a; z[i] = r[i] / c.diag[i].max(1e-12) } let n2 = dot(&r, &z); let b = (n2 / rz) as f32; rz = n2; for i in 0..n { p[i] = z[i] + p[i] * b } }
}

struct Flat { uv: Vec<Vec2>, bad: f32, stretch: f32 }
/// Flatten a chart in metres. `bad` = area share that is flipped, overlapping or too stretched.
fn flatten(l: &Local) -> Flat {
    let nv = l.pos.len();
    let tri: Vec<[Vec2; 3]> = l.f.iter().map(|f| { let p = f.map(|i| l.pos[i as usize]); let e = p[1] - p[0]; let x = e.normalize_or(Vec3::X); let n = e.cross(p[2] - p[0]).normalize_or(Vec3::Y); let y = n.cross(x); let q = p[2] - p[0]; [Vec2::ZERO, vec2(e.length(), 0.0), vec2(q.dot(x), q.dot(y))] }).collect();
    let area: Vec<f32> = tri.iter().map(|t| (t[1].perp_dot(t[2]) * 0.5).max(1e-14)).collect(); let tot: f32 = area.iter().sum();
    let mut mean = Vec3::ZERO; for f in &l.f { let p = f.map(|i| l.pos[i as usize]); mean += (p[1] - p[0]).cross(p[2] - p[0]) } let mean = mean.normalize_or(Vec3::Y); let bx = mean.any_orthonormal_vector(); let by = mean.cross(bx);
    let mut uv: Vec<Vec2> = l.pos.iter().map(|p| vec2(p.dot(bx), p.dot(by))).collect();
    let flat = l.f.iter().all(|f| { let p = f.map(|i| l.pos[i as usize]); (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(mean).dot(mean) > 0.999 });
    if !flat {
        // least-squares conformal map with two pinned boundary vertices
        let w: Vec<[Vec2; 3]> = tri.iter().zip(&area).map(|(t, a)| { let s = 1.0 / (2.0 * a).sqrt(); [(t[2] - t[1]) * s, (t[0] - t[2]) * s, (t[1] - t[0]) * s] }).collect();
        let mut dg = vec![0f32; nv]; for (f, w) in l.f.iter().zip(&w) { for k in 0..3 { dg[f[k] as usize] += w[k].length_squared() } }
        let op = |x: &[Vec2], o: &mut [Vec2]| { o.fill(Vec2::ZERO); for (f, w) in l.f.iter().zip(&w) { let r = cmul(w[0], x[f[0] as usize]) + cmul(w[1], x[f[1] as usize]) + cmul(w[2], x[f[2] as usize]); for k in 0..3 { o[f[k] as usize] += cmul(conj(w[k]), r) } } };
        let b: &[u32] = l.loops.iter().max_by_key(|l| l.len()).map_or(&[], |v| v); let far = |a: u32| b.iter().copied().max_by(|x, y| l.pos[*x as usize].distance(l.pos[a as usize]).total_cmp(&l.pos[*y as usize].distance(l.pos[a as usize]))).unwrap_or(0);
        let a = far(b.first().copied().unwrap_or(0)); let c = far(a); let mut fix = vec![false; nv]; fix[a as usize] = true; fix[c as usize] = true;
        let d = l.pos[a as usize].distance(l.pos[c as usize]); let ax = (uv[c as usize] - uv[a as usize]).normalize_or(Vec2::X); let o = uv[a as usize]; uv[c as usize] = o + ax * d;
        cg(&mut uv, None, &Cg { diag: &dg, fix: &fix, it: 3000, tol: 1e-9 }, &op);
        let s = { let a2: f32 = l.f.iter().map(|f| (uv[f[1] as usize] - uv[f[0] as usize]).perp_dot(uv[f[2] as usize] - uv[f[0] as usize]) * 0.5).sum(); (tot / a2.abs().max(1e-12)).sqrt() }; for u in &mut uv { *u *= s }
        // as rigid as possible
        let cot: Vec<[f32; 3]> = tri.iter().zip(&area).map(|(t, a)| std::array::from_fn(|k| { let (p, q, r) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]); ((p - r).dot(q - r) / (4.0 * a)).clamp(0.02, 20.0) })).collect();
        let mut dg = vec![0f32; nv]; for (f, c) in l.f.iter().zip(&cot) { for k in 0..3 { dg[f[k] as usize] += c[k]; dg[f[(k + 1) % 3] as usize] += c[k] } }
        let op = |x: &[Vec2], o: &mut [Vec2]| { o.fill(Vec2::ZERO); for (f, c) in l.f.iter().zip(&cot) { for k in 0..3 { let (i, j) = (f[k] as usize, f[(k + 1) % 3] as usize); let d = (x[i] - x[j]) * c[k]; o[i] += d; o[j] -= d } } };
        let mut fix = vec![false; nv]; fix[0] = true; let mut rhs = vec![Vec2::ZERO; nv];
        for _ in 0..24 { rhs.fill(Vec2::ZERO);
            for ((f, c), t) in l.f.iter().zip(&cot).zip(&tri) { let mut s = Vec2::ZERO; for k in 0..3 { let k2 = (k + 1) % 3; s += cmul(conj(t[k] - t[k2]), uv[f[k] as usize] - uv[f[k2] as usize]) * c[k] } let r = s.normalize_or(Vec2::X); for k in 0..3 { let k2 = (k + 1) % 3; let e = cmul(r, t[k] - t[k2]) * c[k]; rhs[f[k] as usize] += e; rhs[f[k2] as usize] -= e } }
            cg(&mut uv, Some(&rhs), &Cg { diag: &dg, fix: &fix, it: 60, tol: 1e-7 }, &op); }
    }
    let (mut bad, mut st) = (0.0, 0.0);
    for ((f, t), a) in l.f.iter().zip(&tri).zip(&area) { let u = f.map(|i| uv[i as usize]); let (d1, d2) = (u[1] - u[0], u[2] - u[0]); let inv = 1.0 / (t[1].x * t[2].y).max(1e-14); let jx = d1 * (t[2].y * inv); let jy = (d2 * t[1].x - d1 * t[2].x) * inv;
        let det = jx.perp_dot(jy); let q = jx.length_squared() + jy.length_squared(); let s = (q * q - 4.0 * det * det).max(0.0).sqrt(); let (s1, s2) = (((q + s) * 0.5).sqrt(), ((q - s) * 0.5).max(0.0).sqrt());
        if det <= 0.0 { bad += a * 4.0 } else if s1 > 1.55 || s2 < 0.62 { bad += a } st += a * ((s1 - 1.0).powi(2) + (s2 - 1.0).powi(2)); }
    let mut fl = Flat { bad: bad / tot, stretch: (st / tot).sqrt(), uv }; if fl.bad < 0.05 { fl.bad += overlap(l, &fl.uv) } fl
}
fn overlap(l: &Local, uv: &[Vec2]) -> f32 {
    let (lo, hi) = uv.iter().fold((Vec2::MAX, Vec2::MIN), |a, b| (a.0.min(*b), a.1.max(*b))); let k = 320.0 / (hi - lo).max_element().max(1e-9); let w = ((hi.x - lo.x) * k) as usize + 2; let h = ((hi.y - lo.y) * k) as usize + 2; let mut g = vec![0u8; w * h];
    for f in &l.f { let t = f.map(|i| (uv[i as usize] - lo) * k); let ar = (t[1] - t[0]).perp_dot(t[2] - t[0]); if ar.abs() < 1e-9 { continue } let (a, b) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
        for y in a.y as usize..=(b.y as usize).min(h - 1) { for x in a.x as usize..=(b.x as usize).min(w - 1) { let p = vec2(x as f32 + 0.5031, y as f32 + 0.4967); let (u, v) = ((t[1] - p).perp_dot(t[2] - p) / ar, (t[2] - p).perp_dot(t[0] - p) / ar); if u > 1e-4 && v > 1e-4 && u + v < 0.9999 { let c = &mut g[y * w + x]; *c = c.saturating_add(1) } } } }
    let (mut on, mut two) = (0, 0); for c in g { on += (c > 0) as u32; two += (c > 1) as u32 } two as f32 / on.max(1) as f32 * 6.0
}

struct Done { part: u32, tris: Vec<u32>, f: Vec<[u32; 3]>, uv: Vec<Vec2>, stretch: f32, area: f32 }
fn solve(t: &Topo, part: u32, mut w: Work, cost: &ScalarFn, depth: u32) -> Vec<Done> {
    let fin = |w: Work, l: Local, f: Flat| { let area = w.tris.iter().map(|x| t.area[*x as usize]).sum(); vec![Done { part, tris: w.tris, f: l.f, uv: f.uv, stretch: f.stretch, area }] };
    loop {
        let l = local(t, &w); let genus0 = 2 - l.chi - l.loops.len() as i32 == 0;
        if !l.loops.is_empty() && genus0 {
            let f = flatten(&l); let lim = if depth > 9 { 0.35 } else { 0.03 };
            if f.bad < lim || w.tris.len() <= 2 || depth > 13 { return fin(w, l, f) }
            if l.loops.len() > 1 && slit(&mut w, &l, cost) { continue }
        }
        let s = split(t, &w, depth as u64 * 7 + w.tris.len() as u64); if s.len() < 2 { let f = flatten(&l); return fin(w, l, f) }
        return s.into_par_iter().flat_map_iter(|w| solve(t, part, w, cost, depth + 1)).collect();
    }
}

/// Unwrap and pack all parts into one `size` x `size` atlas. `pad` = minimum gap in texels (rounded up to blocks of four).
pub fn unwrap(parts: &[UnwrapPart], size: u32, pad: u32) -> Unwrapped {
    let topos: Vec<Topo> = parts.par_iter().map(|p| topo(p.mesh)).collect(); let one = |_: Vec3| 1.0f32;
    let mut done: Vec<Done> = parts.par_iter().zip(&topos).enumerate().flat_map_iter(|(pi, (p, t))| {
        let lab: Vec<u32> = (0..t.tv.len()).map(|i| p.label.map_or(0, |f| f(t.cen[i], t.n[i]))).collect(); let hc = p.hard.to_radians().cos(); let all: Vec<u32> = (0..t.tv.len() as u32).collect(); let cost: &ScalarFn = p.cost.unwrap_or(&one);
        let w = islands(t, &all, &HashSet::new(), &|a, b| lab[a as usize] == lab[b as usize] && t.n[a as usize].dot(t.n[b as usize]) >= hc);
        w.into_par_iter().flat_map_iter(|w| solve(t, pi as u32, w, cost, 0)).collect::<Vec<_>>()
    }).collect();
    // orientation: grain down (+V), otherwise the long axis
    done.par_iter_mut().for_each(|d| { let t = &topos[d.part as usize]; let gr = parts[d.part as usize].grain; let mut dir = Vec2::ZERO;
        if gr != Vec3::ZERO { for (i, f) in d.tris.iter().zip(&d.f) { let p = t.tv[*i as usize].map(|k| t.pos[k as usize]); let u = f.map(|k| d.uv[k as usize]); let (e1, e2) = (p[1] - p[0], p[2] - p[0]); let n = e1.cross(e2); let tn = t.n[*i as usize]; let g = gr - tn * gr.dot(tn); let k = 1.0 / n.length_squared().max(1e-20); let a = g.cross(e2).dot(n) * k; let b = e1.cross(g).dot(n) * k; dir += ((u[1] - u[0]) * a + (u[2] - u[0]) * b) * t.area[*i as usize] } }
        if dir.length() < d.area * 0.15 { let c = d.uv.iter().sum::<Vec2>() / d.uv.len() as f32; let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0); for u in &d.uv { let q = *u - c; xx += q.x * q.x; xy += q.x * q.y; yy += q.y * q.y } let a = 0.5 * (2.0 * xy).atan2(xx - yy); dir = vec2(a.cos(), a.sin()) }
        let v = dir.normalize_or(Vec2::Y); let u = vec2(v.y, -v.x); for q in &mut d.uv { *q = vec2(q.dot(u), q.dot(v)) } let lo = d.uv.iter().fold(Vec2::MAX, |a, b| a.min(*b)); for q in &mut d.uv { *q -= lo } });
    let want = |d: &Done| d.area * parts[d.part as usize].density.powi(2);
    done.sort_by(|a, b| want(b).total_cmp(&want(a)).then(a.part.cmp(&b.part)).then(a.tris[0].cmp(&b.tris[0])));
    let tot: f32 = done.iter().map(want).sum(); let scales = |k: f32| -> Vec<f32> { done.iter().map(|d| parts[d.part as usize].density * k).collect() };
    let (mut lo, mut hi) = (0.0f32, size as f32 / tot.max(1e-12).sqrt()); let mut best: Option<(f32, Vec<(Vec2, bool)>)> = None; let mut k = hi * 0.80;
    for _ in 0..40 { match pack(&done, &scales(k), size, pad) { Some(p) => { best = Some((k, p)); lo = k } None => hi = k } if best.is_none() { k *= 0.85 } else { if hi - lo < hi * 0.008 { break } k = (lo + hi) * 0.5 } }
    let (ppm, place) = best.unwrap_or((1.0, vec![(Vec2::ZERO, false); done.len()]));
    // assemble
    let mut o = MeshData::new(); let skinned = parts.iter().any(|p| !p.mesh.skin.is_empty()); let (mut tc, mut charts) = (vec![], vec![]); let (mut fill, mut st, mut at) = (0.0, 0.0, 0.0);
    for (ci, (d, (off, rot))) in done.iter().zip(&place).enumerate() {
        let p = &parts[d.part as usize]; let t = &topos[d.part as usize]; let s = p.density * ppm / size as f32; let off = *off / size as f32; fill += d.area * (p.density * ppm).powi(2); st += d.stretch * d.stretch * d.area; at += d.area; let h = d.uv.iter().fold(0.0f32, |a, b| a.max(b.x));
        // quarter turn keeping handedness: (x, y) -> (y, h - x)
        let to = |q: Vec2| if *rot { vec2(q.y, h - q.x) * s + off } else { q * s + off };
        charts.push(if *rot { Chart { part: d.part, inv: Mat2::from_cols(vec2(0.0, 1.0), vec2(-1.0, 0.0)) * (1.0 / s), off: off + vec2(0.0, h * s) } } else { Chart { part: d.part, inv: Mat2::IDENTITY * (1.0 / s), off } });
        let mut seen: HashMap<(u32, u32, u32), u32> = HashMap::new();
        for (ti, f) in d.tris.iter().zip(&d.f) { let c = &p.mesh.idx[t.src[*ti as usize] as usize * 3..][..3]; for k in 0..3 { let v = &p.mesh.verts[c[k] as usize]; let key = u32::from_le_bytes([v.mat, v.emis, v.flags, v.wind]);
            let id = *seen.entry((f[k], key, u32::from_le_bytes([v.col[0], v.col[1], v.col[2], 0]))).or_insert_with(|| { let mut w = *v; w.uv = to(d.uv[f[k] as usize]).into(); o.verts.push(w); if skinned { o.skin.push(p.mesh.skin.get(c[k] as usize).copied().unwrap_or(SkinAttr { joints: [0; 4], weights: [255, 0, 0, 0] })) } o.verts.len() as u32 - 1 }); o.idx.push(id) } tc.push(ci as u32) }
    }
    Unwrapped { mesh: o, tri_chart: tc, charts, ppm, fill: fill / (size as f32).powi(2), stretch: (st / at.max(1e-12)).sqrt() }
}

struct Mask { w: usize, h: usize, words: usize, bits: Vec<u64> }
impl Mask {
    fn new(w: usize, h: usize) -> Mask { let words = w.div_ceil(64); Mask { w, h, words, bits: vec![0; words * h] } }
    fn set(&mut self, x: usize, y: usize) { self.bits[y * self.words + x / 64] |= 1 << (x % 64) }
    fn get(&self, x: usize, y: usize) -> bool { self.bits[y * self.words + x / 64] >> (x % 64) & 1 == 1 }
    fn grow(&self) -> Mask { let mut o = Mask::new(self.w, self.h); for y in 0..self.h { for x in 0..self.w { if self.get(x, y) { for j in y.saturating_sub(1)..=(y + 1).min(self.h - 1) { for i in x.saturating_sub(1)..=(x + 1).min(self.w - 1) { o.set(i, j) } } } } } o }
}
/// Four-texel cells touched by a chart, and the same grown by the gap `g`; both are offset by `g` cells.
fn cover(d: &Done, s: f32, rot: bool, g: u32) -> (Mask, Mask) {
    let h0 = d.uv.iter().fold(0.0f32, |a, b| a.max(b.x)); let q: Vec<Vec2> = d.uv.iter().map(|p| (if rot { vec2(p.y, h0 - p.x) } else { *p }) * s / 4.0 + g as f32).collect(); let hi = q.iter().fold(Vec2::ZERO, |a, b| a.max(*b)); let mut m = Mask::new(hi.x as usize + 1 + g as usize, hi.y as usize + 1 + g as usize);
    for f in &d.f { let t = f.map(|i| q[i as usize]); let (a, b) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])); let ax: [Vec2; 3] = std::array::from_fn(|k| (t[(k + 1) % 3] - t[k]).perp());
        for y in a.y as usize..=b.y as usize { for x in a.x as usize..=b.x as usize { let c = vec2(x as f32 + 0.5, y as f32 + 0.5); if ax.iter().all(|n| { let r = 0.5 * (n.x.abs() + n.y.abs()); let v = t.map(|p| (p - c).dot(*n)); v[0].min(v[1]).min(v[2]) <= r && v[0].max(v[1]).max(v[2]) >= -r }) { m.set(x, y) } } } }
    let mut w = m.grow(); for _ in 1..g { w = w.grow() } (m, w)
}
fn fits(o: &Mask, m: &Mask, x: usize, y: usize) -> bool {
    let (wd, sh) = (x / 64, x % 64);
    for j in 0..m.h { for k in 0..m.words { let b = m.bits[j * m.words + k]; if b == 0 { continue } let r = (y + j) * o.words + wd + k; if o.bits[r] & (b << sh) != 0 { return false } if sh > 0 { let c = b >> (64 - sh); if c != 0 && o.bits[r + 1] & c != 0 { return false } } } }
    true
}
/// Bottom-left first fit over a bitmap, both orientations.
fn pack(d: &[Done], s: &[f32], size: u32, pad: u32) -> Option<Vec<(Vec2, bool)>> {
    let n = size as usize / 4; let g = pad.div_ceil(4).max(1); let mut o = Mask::new(n + 64, n); let ms: Vec<[(Mask, Mask); 2]> = d.par_iter().zip(s).map(|(d, s)| [cover(d, *s, false, g), cover(d, *s, true, g)]).collect(); let mut out = vec![];
    for m in &ms {
        let place = |k: usize| -> Option<(usize, usize, usize)> { let w = &m[k].1; let (w0, h0) = (w.w, w.h); if w0 > n || h0 > n { return None } (0..=n - h0).into_par_iter().find_map_first(|y| (0..=n - w0).find(|&x| fits(&o, w, x, y)).map(|x| (y, x, k))) };
        let b = [place(0), place(1)].into_iter().flatten().min_by_key(|p| (p.0 + m[p.2].1.h, p.1))?; let w = &m[b.2].0;
        for j in 0..w.h { for i in 0..w.w { if w.get(i, j) { o.set(b.1 + i, b.0 + j) } } } out.push((vec2((b.1 + g as usize) as f32, (b.0 + g as usize) as f32) * 4.0, b.2 == 1));
    }
    Some(out)
}
