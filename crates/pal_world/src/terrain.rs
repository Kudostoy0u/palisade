//! Island terrain: silhouette, landforms, erosion, pads, roads, water, ground materials.
//!
//! Two scales. COARSE (4 m, 513^2): coast distance -> directed base heights -> stream-power erosion -> screened-Poisson "pull" of the land
//! toward pads, lakes and road profiles, so authored levels sit in the landform. FINE (1 m, 2049^2): cubic B-spline upsample, shore and
//! cliff profiles, rock detail, water carving, then exact pads and roads. Materials come last.
use crate::biome::{biome_with, gfb, gn};
use crate::plan::*;
use pal_core::math::*;
use pal_core::phys::HeightField;
use pal_core::*;
use rayon::prelude::*;

pub const NV: usize = 2049;
/// Shaped ground plus the rasters other passes need.
pub struct Ground { pub t: Terrain, pub water: Vec<WaterBody>, /// NV x NV, 0..255 coverage of roads and paved areas
    pub road: Vec<u8>, /// NV x NV signed distance to the coast in metres, + inland (approximate, for shore effects)
    pub coast: Vec<f32> }
impl Ground { pub fn h(&self, p: Vec2) -> f32 { self.t.hf.height(p.x, p.y) } pub fn n(&self, p: Vec2) -> Vec3 { self.t.hf.normal(p.x, p.y) }
    pub fn idx(p: Vec2) -> usize { let i = (p.x + WORLD_HALF).round().clamp(0.0, 2048.0) as usize; let j = (p.y + WORLD_HALF).round().clamp(0.0, 2048.0) as usize; j * NV + i }
    /// Water surface over a point if any (sea or lake).
    pub fn water_at(&self, p: Vec2) -> Option<f32> { let h = self.h(p); if let Some(w) = self.water.iter().find(|w| (p - w.center).abs().cmple(w.half).all() && h < w.level) { return Some(w.level) } (h < 0.0).then_some(0.0) } }

/// Coast outline, clockwise from the west side of the north headland.
pub const COAST: &[(f32, f32)] = &[
    (-150., -850.), (-95., -905.), (-30., -945.), (15., -900.), (40., -820.), (110., -775.), (180., -712.), (235., -735.), (250., -800.), (300., -850.), (380., -830.), (450., -785.), (530., -800.), (600., -850.), (665., -905.), (700., -880.), (672., -800.), (660., -715.), (708., -628.), (770., -590.), (850., -560.), (890., -480.), (855., -400.), (868., -320.), (905., -285.), (948., -262.), (952., -215.), (908., -175.), (850., -145.), (775., -95.), (700., -38.), (640., -22.), (560., -16.), (490., 10.), (442., 60.), (427., 130.), (445., 200.), (470., 252.), (532., 284.), (604., 246.), (705., 280.), (770., 238.),
    (805., 185.), (812., 120.), (790., 75.), (762., 50.), (768., 22.), (815., 15.), (865., 55.), (895., 125.), (905., 210.), (888., 300.), (905., 380.), (930., 450.), (900., 520.), (840., 560.), (825., 620.), (850., 690.), (820., 750.), (745., 770.), (680., 745.), (600., 742.), (530., 762.), (470., 815.), (400., 832.), (345., 780.), (310., 700.), (285., 630.), (250., 565.), (205., 520.), (150., 560.), (120., 620.), (95., 700.), (70., 770.), (20., 810.), (-20., 870.), (-45., 945.), (-110., 955.), (-165., 905.), (-225., 860.), (-300., 850.), (-370., 795.), (-400., 720.), (-440., 660.), (-515., 590.), (-600., 548.), (-680., 520.),
    (-770., 500.), (-850., 450.), (-905., 370.), (-930., 290.), (-890., 220.), (-880., 150.), (-830., 95.), (-760., 80.), (-705., 50.), (-688., -10.), (-692., -70.), (-750., -115.), (-830., -140.), (-872., -196.), (-838., -262.), (-868., -300.), (-935., -318.), (-956., -392.), (-908., -452.), (-835., -468.), (-812., -500.), (-852., -540.), (-846., -598.), (-906., -652.), (-862., -718.), (-778., -690.), (-742., -722.), (-690., -778.), (-655., -712.), (-622., -716.), (-612., -806.), (-540., -862.), (-452., -838.), (-428., -760.), (-398., -768.), (-352., -838.),  (-250., -770.), (-195., -795.)];
/// Per COAST vertex: cliff height (0 = beach), terracing 0..1, raggedness 0..1.
const SHORE: &[(f32, f32, f32)] = &[
    (15., 0., 0.6), (18., 0., 0.7), (19., 0., 0.7), (15., 0., 0.6), (8., 0.5, 0.3), (0., 0., 0.1), (0., 0., 0.), (0., 0., 0.1), (9., 0.3, 0.4), (15., 0.8, 0.5), (15., 1., 0.4), (13., 1., 0.4), (16., 0.3, 0.5), (18., 0., 0.8), (18., 0., 0.9), (15., 0., 0.8), (13., 0., 0.6), (8., 0., 0.4), (0., 0., 0.1), (11., 0., 0.4), (17., 0., 0.6), (20., 0., 0.6), (20., 0.8, 0.4), (18., 1., 0.4), (20., 0.3, 0.6), (20., 0., 0.8), (18., 0., 0.8), (14., 0.6, 0.5), (9., 1., 0.3), (3., 0.5, 0.1), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.05), (0., 0., 0.05), (0., 0., 0.05), (0., 0., 0.05), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.),
    (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.05), (3., 0., 0.2), (6., 0.5, 0.3), (10., 1., 0.4), (12., 1., 0.5), (14., 0.5, 0.6), (9., 0., 0.5), (0., 0., 0.1), (0., 0., 0.1), (10., 0., 0.5), (12., 0.5, 0.5), (7., 0.5, 0.3), (0., 0., 0.), (0., 0., 0.), (5., 0.5, 0.2), (12., 1., 0.4), (13., 1., 0.5), (7., 1., 0.3), (0., 0., 0.05), (0., 0., 0.05), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.05), (0., 0., 0.1), (10., 0., 0.4), (16., 0., 0.7), (20., 0., 0.8), (20., 0., 0.8), (18., 0.3, 0.6), (12., 1., 0.4), (9., 1., 0.3), (0., 0., 0.1), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.05),
    (7., 0.5, 0.3), (12., 1., 0.4), (14., 1., 0.5), (14., 1., 0.5), (9., 0.5, 0.4), (12., 0., 0.6), (9., 0., 0.4), (0., 0., 0.1), (0., 0., 0.), (0., 0., 0.), (0., 0., 0.), (6., 0., 0.4), (14., 0., 0.9), (16., 0., 1.), (13., 0., 1.), (12., 0., 0.8), (18., 0., 1.), (19., 0., 1.), (17., 0., 1.), (12., 0., 0.8), (18., 0., 1.), (19., 0., 1.), (17., 0., 1.), (12., 0., 0.8), (18., 0., 1.), (18., 0., 1.), (12., 0., 0.8), (2., 0., 0.4), (16., 0., 0.9), (20., 0., 1.), (19., 0., 1.), (15., 0., 0.8), (17., 0., 0.8), (20., 0., 0.9), (20., 0., 0.8), (13., 0., 0.6), (0., 0., 0.1), (8., 0., 0.4)];
/// Off-shore islets (x, z, radius).
pub const ISLETS: &[(f32, f32, f32)] = &[(-715., 775., 54.), (-790., 735., 25.), (-655., 835., 21.), (765., -855., 30.), (808., -806., 19.), (735., -935., 15.), (930., -50., 25.), (940., 2., 12.), (-905., -705., 32.), (-952., -652., 15.), (-862., -765., 14.), (62., -935., 14.), (-215., 938., 15.), (960., 330., 13.)];
/// Sand spits and bars: chains of (x, z, half-width).
const SPITS: &[&[(f32, f32, f32)]] = &[&[(-690., 505., 42.), (-668., 590., 30.), (-608., 668., 23.), (-535., 716., 18.), (-478., 728., 14.)], &[(262., -782., 24.), (222., -790., 13.)], &[(345., 745., 30.), (285., 775., 17.), (236., 780., 11.)]];
/// Directed land heights between the places (x, z, height).
const LAND: &[(f32, f32, f32)] = &[
    (-60., -870., 20.), (-180., -720., 15.), (110., -640., 17.), (235., -650., 15.), (420., -760., 20.), (600., -740., 22.), (560., -470., 27.), (780., -500., 28.), (620., -300., 24.), (800., -290., 22.), (850., -215., 19.), (930., -235., 20.), (420., -270., 32.), (330., -160., 24.), (430., -440., 30.), (235., -490., 36.), (150., -400., 22.), (325., -390., 34.), (300., -300., 28.), (140., -290., 18.), (60., -380., 26.), (40., -480., 22.),
    (240., 40., 26.), (330., 110., 15.), (210., 250., 24.), (300., 170., 27.), (430., 300., 12.), (170., 90., 21.), (170., 330., 11.), (500., 500., 22.), (410., 600., 17.), (500., 680., 10.), (260., 470., 14.), (790., 330., 9.), (850., 200., 6.), (880., 440., 14.), (770., 600., 9.), (800., 700., 11.),
    (-330., 420., 9.), (-300., 640., 14.), (-90., 640., 12.), (-120., 760., 17.), (-90., 890., 20.), (-440., 580., 7.), (-60., 430., 7.), (30., 560., 11.), (-560., 220., 18.), (-800., 240., 14.), (-820., 380., 13.), (-340., 230., 17.), (-240., 180., 12.), (-300., -30., 28.), (-380., -110., 34.), (-190., -160., 30.), (0., -170., 26.), (-20., -330., 31.), (-10., -110., 19.), (-190., -60., 21.),
    (-610., -130., 17.), (-540., -200., 33.), (-740., -330., 17.), (-730., -520., 20.), (-760., -640., 20.), (-560., -760., 22.), (-360., -810., 22.), (-240., -640., 24.), (-150., -560., 24.), (385., 90., 5.), (392., 185., 6.), (430., 0., 4.), (-20., 200., 4.), (60., 330., 4.), (-120., 330., 4.)];
/// Mountain ridge lines: (from, to, uplift at both ends, reach).
const RIDGES: &[(f32, f32, f32, f32, f32, f32, f32)] = &[(-655., -590., -565., -505., 0.42, 0.78, 118.), (-565., -505., -452., -432., 0.78, 1.0, 150.), (-452., -432., -412., -345., 1.0, 0.72, 140.), (-412., -345., -455., -235., 0.72, 0.34, 120.), (-452., -432., -375., -520., 0.95, 0.90, 135.), (-375., -520., -330., -590., 0.90, 0.72, 125.), (-330., -590., -240., -590., 0.72, 0.42, 110.), (-330., -500., -255., -500., 0.80, 0.55, 105.), (-540., -480., -505., -640., 0.68, 0.36, 108.), (-520., -440., -640., -400., 0.66, 0.36, 100.)];

/// Distance from `p` to segment ab and the parameter of the closest point.
pub fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) { let e = b - a; let t = ((p - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0); ((p - a - e * t).length(), t) }
fn catmull(a: Vec2, b: Vec2, d: Vec2, e: Vec2, t: f32) -> Vec2 { 0.5 * (2.0 * b + (d - a) * t + (2.0 * a - 5.0 * b + 4.0 * d - e) * t * t + (3.0 * b - a - 3.0 * d + e) * t * t * t) }
/// Road centre line resampled at about 2 m (Catmull-Rom for country roads, straight for streets and bridges).
pub fn road_line(r: &Road) -> Vec<Vec2> { let n = r.pts.len(); if n < 2 { return r.pts.clone() } let g = |i: i32| r.pts[i.clamp(0, n as i32 - 1) as usize]; let mut o = vec![];
    for i in 0..n as i32 - 1 { let (a, b, d, e) = (g(i - 1), g(i), g(i + 1), g(i + 2)); let m = ((d - b).length() / 2.0).ceil().max(1.0) as i32; let straight = r.street || r.bridges.iter().any(|q| seg_dist((b + d) * 0.5, q.0, q.1).0 < 2.0);
        for s in 0..m { let t = s as f32 / m as f32; o.push(if straight { b.lerp(d, t) } else { catmull(a, b, d, e, t) }) } } o.push(r.pts[n - 1]); o }

// ------------------------------------------------------------------------------------------------ coarse grid
const NC: usize = 513;
const CC: f32 = 4.0;
fn cpos(k: usize) -> Vec2 { vec2((k % NC) as f32 * CC - WORLD_HALF, (k / NC) as f32 * CC - WORLD_HALF) }
fn cgrid<T: Send>(f: impl Fn(Vec2) -> T + Sync) -> Vec<T> { (0..NC * NC).into_par_iter().with_min_len(NC).map(|k| f(cpos(k))).collect() }
/// Bilinear sample of a coarse field.
fn csamp(f: &[f32], p: Vec2) -> f32 { let q = ((p + WORLD_HALF) / CC).clamp(Vec2::ZERO, Vec2::splat(NC as f32 - 1.001)); let i = q.floor(); let t = q - i; let k = i.y as usize * NC + i.x as usize; lerp(lerp(f[k], f[k + 1], t.x), lerp(f[k + NC], f[k + NC + 1], t.x), t.y) }
/// Separable box blur, `r` cells, edges clamped.
fn blur(f: &[f32], r: usize) -> Vec<f32> { let pass = |f: &[f32]| -> Vec<f32> { let mut o = vec![0.0; NC * NC]; o.par_chunks_mut(NC).enumerate().for_each(|(j, row)| { let s = &f[j * NC..(j + 1) * NC]; let at = |i: i32| s[i.clamp(0, NC as i32 - 1) as usize]; let r = r as i32; let mut a: f32 = (-r..=r).map(at).sum(); for (i, v) in row.iter_mut().enumerate() { *v = a / (2 * r + 1) as f32; a += at(i as i32 + r + 1) - at(i as i32 - r) } });
        let mut t = vec![0.0; NC * NC]; t.par_chunks_mut(NC).enumerate().for_each(|(i, row)| for (j, v) in row.iter_mut().enumerate() { *v = o[j * NC + i] }); t }; pass(&pass(f)) }

/// Outline edges: start, edge vector, edge / length^2; shore kind per start point.
struct Shape2 { pts: Vec<Vec2>, edge: Vec<(Vec2, Vec2, Vec2)>, kind: Vec<Vec3> }
fn coast_poly() -> Shape2 { debug_assert_eq!(COAST.len(), SHORE.len()); let n = COAST.len(); let c = |i: usize| vec2(COAST[i % n].0, COAST[i % n].1); let k = |i: usize| { let s = SHORE[i % n.min(SHORE.len())]; vec3(s.0, s.1, s.2) }; let mut o = Shape2 { pts: vec![], edge: vec![], kind: vec![] };
    for i in 0..n { for s in 0..4 { let t = s as f32 / 4.0; o.pts.push(catmull(c(i + n - 1), c(i), c(i + 1), c(i + 2), t)); o.kind.push(k(i).lerp(k(i + 1), t)) } } let m = o.pts.len(); o.edge = (0..m).map(|i| { let e = o.pts[(i + 1) % m] - o.pts[i]; (o.pts[i], e, e / e.length_squared().max(1e-6)) }).collect(); o }
/// Signed distance (+ inside) and shore kind of the nearest outline point.
fn coast_at(p: Vec2, s: &Shape2) -> (f32, Vec3) { let n = s.pts.len(); let (mut d, mut ins, mut kind) = (f32::MAX, false, Vec3::ZERO);
    let (mut bi, mut bt) = (0, 0.0); for (i, (a, e, g)) in s.edge.iter().enumerate() { let w = p - *a; let t = w.dot(*g).clamp(0.0, 1.0); let q = (w - *e * t).length_squared(); if q < d { d = q; bi = i; bt = t } if (w.y < 0.0) != (w.y < e.y) && (w.x * e.y < e.x * w.y) == (e.y > 0.0) { ins = !ins } }
    kind += s.kind[bi].lerp(s.kind[(bi + 1) % n], bt);
    let mut d = if ins { d.sqrt() } else { -d.sqrt() };
    for c in SPITS { for w in c.windows(2) { let (e, t) = seg_dist(p, vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let v = lerp(w[0].2, w[1].2, t) - e; if v > d { kind = Vec3::ZERO } let h = (18.0 - (d - v).abs()).max(0.0) / 18.0; d = d.max(v) + h * h * 4.5 } }
    for i in ISLETS { let q = p - vec2(i.0, i.1); let v = i.2 - (q * vec2(1.0, 1.15)).length(); if v > d { d = v; kind = if i.2 > 40.0 { vec3(5.0, 0.3, 0.5) } else { vec3(i.2 * 0.32 + 1.0, 0.0, 0.7) } } } (d, kind) }

/// One resolution level of implicit stream-power incision with uplift and a slope cap. `fixed` cells are base level (0).
fn erode(h: &mut [f32], n: usize, cell: f32, up: &[f32], cap: &[f32], fixed: &[bool], iters: usize, dt: f32, seed: u32) {
    let nb: [(i32, i32, f32); 8] = [(-1, 0, 1.0), (1, 0, 1.0), (0, -1, 1.0), (0, 1, 1.0), (-1, -1, std::f32::consts::SQRT_2), (1, -1, std::f32::consts::SQRT_2), (-1, 1, std::f32::consts::SQRT_2), (1, 1, std::f32::consts::SQRT_2)];
    let mut rcv: Vec<(u32, f32)> = vec![(0, 1.0); n * n]; let mut area = vec![0.0f32; n * n]; let mut ord: Vec<u64> = vec![0; n * n];
    for it in 0..iters {
        { let hh = &*h; rcv.par_chunks_mut(n).enumerate().for_each(|(j, row)| for (i, r) in row.iter_mut().enumerate() { let k = j * n + i; *r = (k as u32, 1.0); if fixed[k] { continue } let mut best = 0.0; for (q, (dx, dy, l)) in nb.iter().enumerate() { let (x, y) = (i as i32 + dx, j as i32 + dy); if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { continue } let m = y as usize * n + x as usize; let s = (hh[k] - hh[m]) / l * (0.72 + 0.56 * hash2(k as i32, q as i32, seed + it as u32 % 3)); if s > best { best = s; *r = (m as u32, l * cell) } } });
          ord.par_iter_mut().enumerate().for_each(|(k, o)| *o = ((hh[k].max(0.0).to_bits() as u64) << 32) | k as u64); ord.par_sort_unstable(); }
        area.fill(cell * cell); for o in ord.iter().rev() { let k = *o as u32 as usize; let r = rcv[k].0 as usize; if r != k { area[r] += area[k] } }
        for o in &ord { let k = *o as u32 as usize; if fixed[k] { h[k] = 0.0; continue } let (r, l) = rcv[k]; let u = h[k] + up[k] * dt; if r as usize == k { h[k] = u; continue } let f = dt * area[k].sqrt() / l; let hr = h[r as usize]; h[k] = ((u + f * hr) / (1.0 + f)).min(hr + cap[k] * l).max(hr) }
    }
}
/// 8 m grid to the 4 m grid with a cubic B-spline.
fn up2(e: &[f32]) -> Vec<f32> { let n = (NC - 1) / 2 + 1; let w = |o: usize| if o == 0 { [1.0 / 6.0, 4.0 / 6.0, 1.0 / 6.0, 0.0] } else { [1.0 / 48.0, 23.0 / 48.0, 23.0 / 48.0, 1.0 / 48.0] };
    (0..NC * NC).into_par_iter().with_min_len(NC).map(|k| { let (i, j) = (k % NC, k / NC); let (wi, wj) = (w(i & 1), w(j & 1)); let mut s = 0.0; for (b, y) in wj.iter().enumerate() { for (a, x) in wi.iter().enumerate() { s += x * y * e[(j / 2 + b).saturating_sub(1).min(n - 1) * n + (i / 2 + a).saturating_sub(1).min(n - 1)] } } s }).collect() }
/// Smoothly extends sparse corrections: solves (laplacian - 1/len^2) c = 0 with `fix` cells held. Coarse-to-fine Jacobi.
fn spread(fix: &[Option<f32>], len: f32) -> Vec<f32> {
    let mut prev: Vec<f32> = vec![]; let mut pn = 0;
    for st in [16usize, 8, 4, 2, 1] { let n = (NC - 1) / st + 1; let cell = CC * st as f32;
        let fx: Vec<f32> = (0..n * n).into_par_iter().with_min_len(n).map(|k| { let (ci, cj) = ((k % n * st) as i32, (k / n * st) as i32); let r = st as i32 / 2; let (mut s, mut c) = (0.0, 0); for j in (cj - r).max(0)..=(cj + r).min(NC as i32 - 1) { for i in (ci - r).max(0)..=(ci + r).min(NC as i32 - 1) { if let Some(v) = fix[j as usize * NC + i as usize] { s += v; c += 1 } } } if c > 0 { s / c as f32 } else { f32::NAN } }).collect();
        let mut a: Vec<f32> = if prev.is_empty() { vec![0.0; n * n] } else { (0..n * n).into_par_iter().with_min_len(n).map(|k| { let (i, j) = (k % n, k / n); let (a, b) = (i / 2, j / 2); let (c, d) = ((a + (i & 1)).min(pn - 1), (b + (j & 1)).min(pn - 1)); 0.25 * (prev[b * pn + a] + prev[b * pn + c] + prev[d * pn + a] + prev[d * pn + c]) }).collect() };
        let q = 1.0 / (4.0 + (cell / len).powi(2)); let mut b = a.clone();
        for _ in 0..if st == 1 { 26 } else { 40 } { b.par_chunks_mut(n).enumerate().for_each(|(j, row)| for (i, v) in row.iter_mut().enumerate() { let k = j * n + i; *v = if fx[k].is_nan() { let u = a[if j > 0 { k - n } else { k }]; let d = a[if j + 1 < n { k + n } else { k }]; let l = a[if i > 0 { k - 1 } else { k }]; let r = a[if i + 1 < n { k + 1 } else { k }]; (u + d + l + r) * q } else { fx[k] } }); std::mem::swap(&mut a, &mut b) }
        prev = a; pn = n; }
    prev }

// ------------------------------------------------------------------------------------------------ authored shapes shared by both scales
/// Signed distance outside the shoreline of a lake (negative = water). Widened to a straight shore along the dam when they touch.
struct LakeShape { l: Lake, dam: Option<Dam>, c: Vec2, half: Vec2 }
impl LakeShape {
    fn new(l: &Lake, dam: Option<Dam>) -> Self { let dam = dam.filter(|d| l.c.x > d.x0 && l.c.x < d.x1 && l.c.y < d.z && l.c.y + l.r.y > d.z - 30.0); let (mut lo, mut hi) = (l.c - l.r - 9.0, l.c + l.r + 9.0); if let Some(d) = dam { hi.y = d.z - 5.0; lo.x = lo.x.min(d.x0 + 2.0); hi.x = hi.x.max(d.x1 - 2.0) } LakeShape { l: *l, dam, c: (lo + hi) * 0.5, half: (hi - lo) * 0.5 } }
    fn sd(&self, p: Vec2) -> f32 { let q = p - self.l.c; let k = (q / self.l.r).length(); let g = (q / (self.l.r * self.l.r)).length().max(1e-4); let mut e = if k < 0.05 { -self.l.r.min_element() } else { k * (k - 1.0) / g };
        if let Some(d) = self.dam { let (lo, hi) = (vec2(d.x0 + 20.0, self.l.c.y), vec2(d.x1 - 20.0, d.z - 11.0)); let c = (lo + hi) * 0.5; let b = (p - c).abs() - (hi - lo) * 0.5 + 16.0; let s = b.max(Vec2::ZERO).length() + b.max_element().min(0.0) - 16.0; e = sdf::su(e, s, 30.0); }
        let r = self.l.r.min_element(); let mut n = 1.0 + (r * 0.14).min(6.0) * (0.35 + gfb(p / (r * 0.7), 3, 611)); if let Some(d) = self.dam { n *= smoothstep(12.0, 40.0, d.z - p.y); return (e + n).max(p.y - (d.z - 11.5)) } e + n } }
fn pad_dist(a: &Pad, p: Vec2) -> f32 { ((p - a.c).abs() - a.half).max(Vec2::ZERO).length() }
/// How much further than authored the ground around a pad may run out.
const BANK: f32 = 26.0;
/// Pads above this keep the mountain as steep as it is, and its banks stay rock.
const HIGH: f32 = 42.0;
fn quarry_h(q: &Quarry, p: Vec2) -> f32 { let d = p - q.c; let r = d.length() + 7.0 * gn(p / 34.0, 71) * smoothstep(q.floor_r * 0.6, q.floor_r + 8.0, d.length()) + 0.7 * gn(p / 6.0, 72); let k = (r - q.floor_r) / q.bench; if k <= 0.0 { return q.floor_y } let n = k.floor().min(q.steps as f32 - 1.0); let f = (k - n) * q.bench; q.floor_y + 4.0 * n + 4.0 * saturate(f / 2.6) + if k > q.steps as f32 { (k - q.steps as f32) * q.bench * 0.9 } else { 0.0 } }

/// Tiles of 32 m listing which items may touch them.
struct Bins(Vec<Vec<u32>>);
impl Bins { fn new(it: impl Iterator<Item = (Vec2, Vec2)>) -> Self { let mut t = vec![vec![]; 65 * 65]; let q = |v: f32| ((v + WORLD_HALF) / 32.0).clamp(0.0, 64.0) as usize; for (k, (lo, hi)) in it.enumerate() { for j in q(lo.y)..=q(hi.y) { for i in q(lo.x)..=q(hi.x) { t[j * 65 + i].push(k as u32) } } } Bins(t) } fn at(&self, i: usize, j: usize) -> &[u32] { &self.0[(j / 32) * 65 + i / 32] } }

struct Seg { a: Vec2, b: Vec2, ya: f32, yb: f32, half: f32, cover: Cover, /// distance to the nearest open end of the road, scaled so that a fade is always 24 long
    fa: f32, fb: f32, /// what lies beyond that end: 0 nothing, 1 a dirt road or yard, 2 a gravel one
    to: u8, /// where the tar breaks off near that end
    cut: Option<Break>, /// metres of tar painted beyond the side of the road, under its gravel strip or its kerb; none on a lane, which has neither
    side: f32 }
/// The ground shader shows tar only where at least about `TAR_SHOWS` of 255 of the ground is tar. What is painted thinner looks like earth with dark stains, so the soft edge has to lie under something: this many metres of it.
const TAR_UNDER: f32 = 0.45;
/// The same at the broken end of a road, whose band is wider.
const BREAK_UNDER: f32 = 1.0;
/// Share of tar at `e` metres beyond the painted edge. One even slope, 1.7 m from all to nothing: the ground has one value a metre, and only a slope wider than that keeps its line straight on a road that runs askew. A soft step half as wide drew teeth.
fn tar_share(e: f32) -> f32 { saturate(0.68 - 0.6 * e) }
pub const TAR_SHOWS: u8 = 204;
fn rank(c: Cover) -> i32 { match c { Cover::Asphalt => 2, Cover::Gravel => 1, _ => 0 } }
/// Road ends that meet neither a road, bridge nor paving at least as hard as themselves: (road, end point, true at the start, hardness of the softer surface it runs into: 0 nothing, 1 dirt, 2 gravel). The surface fades out there.
pub fn open_ends(plan: &Plan) -> Vec<(usize, Vec2, bool, u8)> { let lines: Vec<Vec<Vec2>> = plan.roads.iter().map(road_line).collect(); let mut o = vec![];
    for (i, r) in plan.roads.iter().enumerate() { if r.half < 1.3 || lines[i].len() < 2 { continue } for start in [true, false] { let p = if start { lines[i][0] } else { lines[i][lines[i].len() - 1] };
        let joined = r.bridges.iter().any(|b| b.0.distance(p) < 4.0 || b.1.distance(p) < 4.0) || plan.paves.iter().any(|v| rank(v.cover) >= rank(r.cover) && !matches!(v.cover, Cover::Field | Cover::Lawn | Cover::Sand) && p.cmpge(v.lo - 1.0).all() && p.cmple(v.hi + 1.0).all())
            || lines.iter().enumerate().any(|(j, l)| j != i && plan.roads[j].half >= 1.3 && rank(plan.roads[j].cover) >= rank(r.cover) && l.windows(2).any(|w| seg_dist(p, w[0], w[1]).0 < plan.roads[j].half + 1.5));
        let beyond = plan.paves.iter().filter(|v| matches!(v.cover, Cover::Gravel | Cover::Dirt) && p.cmpge(v.lo - 1.0).all() && p.cmple(v.hi + 1.0).all()).map(|v| rank(v.cover) as u8 + 1).chain(lines.iter().enumerate().filter(|(j, l)| *j != i && plan.roads[*j].half >= 1.3 && l.windows(2).any(|w| seg_dist(p, w[0], w[1]).0 < plan.roads[*j].half + 1.5)).map(|(j, _)| rank(plan.roads[j].cover) as u8 + 1)).max().unwrap_or(0).min(2);
        if !joined { o.push((i, p, start, beyond)) } } } o }
/// Where the tar of a road breaks off, 15 m short of an open end: road, at its start?, middle of the break, direction outward, half width, one of `BREAKS` outlines, hardness beyond.
#[derive(Clone, Copy, Debug)]
pub struct Break { pub road: usize, pub start: bool, pub c: Vec2, pub u: Vec2, pub half: f32, pub shape: u32, pub beyond: u8 }
pub const BREAKS: u32 = 8;
/// Outline of a break for a road 7.2 m wide: how far the tar reaches at `t` (-1 left .. 1 right of the way out). Never steeper than 35 degrees, so the stones of the strip keep their shape.
pub fn break_curve(shape: u32, t: f32) -> f32 { let s = if shape & 1 == 0 { 1.0 } else { -1.0 }; let ph = [0.4f32, 2.1, 3.6, 5.2][(shape >> 1) as usize & 3]; let (tilt, amp, f) = if shape & 2 == 0 { (1.4, 0.40, 2.7) } else { (0.75, 0.70, 2.4) }; s * tilt * t + amp * ((f * t + ph).sin() - ph.sin()) }
impl Break { /// Metres beyond the broken edge (negative: still on tar).
    pub fn past(&self, p: Vec2) -> f32 { let d = p - self.c; d.dot(self.u) - break_curve(self.shape, (d.dot(self.u.perp()) / self.half).clamp(-1.3, 1.3)) * self.half / 3.6 } }
pub fn breaks(plan: &Plan) -> Vec<Break> { let mut o = vec![]; for (road, _, start, beyond) in open_ends(plan) { let r = &plan.roads[road]; if r.cover != Cover::Asphalt || r.half < 2.0 { continue } let mut l = road_line(r); if !start { l.reverse() } let total: f32 = l.windows(2).map(|w| w[0].distance(w[1])).sum(); let mut left = 15.0 * (total * 0.45).clamp(1.0, 24.0) / 24.0;
        for w in l.windows(2) { let d = w[0].distance(w[1]); if d < 1e-3 { continue } if left <= d { let u = (w[0] - w[1]) / d; o.push(Break { road, start, c: w[0] - u * left, u, half: r.half, shape: o.len() as u32 % BREAKS, beyond }); break } left -= d } } o }
/// Heights along every road: terrain following, grade limited, exact at pins, pads, bridge ends and junctions.
fn road_profiles(plan: &Plan, h: &[f32]) -> Vec<Seg> { let open = open_ends(plan); let cuts = breaks(plan);
    let mut ord: Vec<usize> = (0..plan.roads.len()).collect(); // footpaths last: they climb to the road they end on, never the road down to them
    ord.sort_by_key(|i| { let r = &plan.roads[*i]; let foot = r.street && r.cover != Cover::Asphalt && r.half < 2.0; (foot, !r.street, match r.cover { Cover::Asphalt => 0, Cover::Gravel => 1, _ => 2 }) });
    let mut done: Vec<(Vec2, f32)> = vec![]; let mut ends: Vec<(Vec2, f32)> = vec![]; let mut segs = vec![];
    for i in ord { let i0 = i; let r = &plan.roads[i]; let v = road_line(r); let n = v.len(); if n < 2 { continue } let mut s = vec![0.0f32; n]; for i in 1..n { s[i] = s[i - 1] + v[i].distance(v[i - 1]) }
        let span = |p: Vec2| r.bridges.iter().find(|b| { let (d, t) = seg_dist(p, b.0, b.1); d < 1.5 && t > 0.001 && t < 0.999 });
        let near = |p: Vec2| (0..n).min_by(|a, b| v[*a].distance_squared(p).total_cmp(&v[*b].distance_squared(p))).unwrap_or(0);
        // what lies under a bridge has no say in the height of the road above it
        let mut pin: Vec<f32> = v.iter().map(|p| if span(*p).is_some() { f32::NAN } else { plan.pads.iter().filter(|a| pad_dist(a, *p) <= 0.5).min_by(|a, b| (a.half.x * a.half.y).total_cmp(&(b.half.x * b.half.y))).map_or(f32::NAN, |a| a.y) }).collect();
        if let Some(d) = plan.dam { for (p, q) in v.iter().zip(&mut pin) { if p.x > d.x0 - 4.0 && p.x < d.x1 + 4.0 && p.y > d.z - 11.0 && p.y < d.z { *q = d.crest } } }
        for (p, y) in &r.pins { let k = near(*p); if v[k].distance(*p) < 6.0 { pin[k] = *y } } for b in &r.bridges { for e in [b.0, b.1] { let k = near(e); pin[k] = b.2 - 0.05 } }
        for k in [0, n - 1] { if pin[k].is_nan() { if let Some(q) = done.iter().filter(|q| q.0.distance(v[k]) < 7.0).min_by(|a, b| a.0.distance_squared(v[k]).total_cmp(&b.0.distance_squared(v[k]))) { pin[k] = q.1 } } }
        for (p, y) in &ends { let k = near(*p); if v[k].distance(*p) < 5.0 && pin[k].is_nan() { pin[k] = *y } }
        let mut y: Vec<f32> = v.iter().map(|p| if let Some(b) = span(*p) { b.2 - 0.05 } else { csamp(h, *p).max(1.4) }).collect();
        let pins: Vec<usize> = (0..n).filter(|k| !pin[*k].is_nan()).collect(); let (lo, hi) = y.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v))); let mut g: f32 = if hi - lo > 45.0 { 0.155 } else { 0.115 };
        // two pins close together (a junction beside a town) make a step of their own, not a steep road from end to end
        for w in pins.windows(2).filter(|w| s[w[1]] - s[w[0]] > 14.0) { g = g.max((pin[w[0]] - pin[w[1]]).abs() / (s[w[1]] - s[w[0]]).max(1.0) * 1.003) }
        // grade limit: mean of the largest g-Lipschitz function below and the smallest above, then smooth and restore the pins; repeat
        for _ in 0..3 { for &k in &pins { for i in 0..n { let e = g * (s[i] - s[k]).abs(); y[i] = y[i].clamp(pin[k] - e, pin[k] + e) } } for &k in &pins { y[k] = pin[k] }
            let (mut a, mut b) = (y.clone(), y); for i in 1..n { let e = g * (s[i] - s[i - 1]); a[i] = a[i].min(a[i - 1] + e); b[i] = b[i].max(b[i - 1] - e) } for i in (0..n - 1).rev() { let e = g * (s[i + 1] - s[i]); a[i] = a[i].min(a[i + 1] + e); b[i] = b[i].max(b[i + 1] - e) }
            y = a.iter().zip(&b).map(|(a, b)| (a + b) * 0.5).collect(); for _ in 0..16 { let o = y.clone(); for i in 1..n - 1 { if pin[i].is_nan() { y[i] = o[i] * 0.5 + (o[i - 1] + o[i + 1]) * 0.25 } } } }
        let (o0, o1) = (open.iter().any(|e| e.0 == i && e.2), open.iter().any(|e| e.0 == i && !e.2)); let to = (open.iter().find(|e| e.0 == i && e.2).map_or(0, |e| e.3), open.iter().find(|e| e.0 == i && !e.2).map_or(0, |e| e.3)); let total = s[n - 1]; let k = 24.0 / (total * 0.45).clamp(1.0, 24.0); let fade = |s: f32| (if o0 { s * k } else { 1e3 }).min(if o1 { (total - s) * k } else { 1e3 });
        for i in 1..n { if span((v[i] + v[i - 1]) * 0.5).is_none() { segs.push(Seg { a: v[i - 1], b: v[i], ya: y[i - 1], yb: y[i], half: r.half + if r.street && r.cover == Cover::Asphalt { 0.45 } else { 0.0 } /* the tar runs under the kerb */, cover: r.cover, fa: fade(s[i - 1]), fb: fade(s[i]), to: if s[i] * 2.0 < total { to.0 } else { to.1 }, side: if r.half <= 2.0 { 0.0 } else if r.street { 0.6 } else { TAR_UNDER }, cut: cuts.iter().find(|b| b.road == i0 && b.start == (s[i] * 2.0 < total)).copied() }) } }
        ends.push((v[0], y[0])); ends.push((v[n - 1], y[n - 1])); done.extend(v.iter().zip(&y).map(|(a, b)| (*a, *b))); }
    segs }

const K: usize = 9;
/// Coarse fields carried to 1 m: height, coast distance, cliff height, terracing, river edge distance, river half-width, mountain mask, wetland, raggedness.
type F = [f32; K];
struct Coarse { f: Vec<F>, segs: Vec<Seg>, lakes: Vec<LakeShape>, ms: Vec<(&'static str, f32)> }
fn mountain(p: Vec2, sd: u32) -> f32 { let q = p + vec2(gfb(p / 110.0, 3, sd + 21), gfb(p / 110.0, 3, sd + 22)) * 34.0; let mut m = 0.0f32; for r in RIDGES { let (d, t) = seg_dist(q, vec2(r.0, r.1), vec2(r.2, r.3)); if d < r.6 { let k = 1.0 - d / r.6; m = m.max(lerp(r.4, r.5, t) * k * (2.0 - k)) } } m }
/// Farmland plain between Windsock Field and Barrowmead.
fn plain(p: Vec2) -> f32 { let q = (p - vec2(-330., 440.)) / vec2(300., 170.); 1.0 - smoothstep(0.6, 1.2, q.length()) }
fn wet_mask(p: Vec2) -> f32 { let q = (p + vec2(gn(p / 60.0, 41), gn(p / 60.0, 42)) * 18.0 - vec2(-25., 275.)) / vec2(125., 108.); 1.0 - smoothstep(0.72, 1.06, q.length()) }

fn coarse(sd: u32, plan: &Plan) -> Coarse {
    let mut ms = vec![]; let mut t0 = std::time::Instant::now(); let mut lap = |n: &'static str| { ms.push((n, t0.elapsed().as_secs_f32() * 1000.0)); t0 = std::time::Instant::now() };
    let poly = coast_poly(); let lakes: Vec<LakeShape> = plan.lakes.iter().map(|l| LakeShape::new(l, plan.dam)).collect();
    // coast distance and shore kind
    const RN: usize = 129; let rg: Vec<f32> = (0..RN * RN).into_par_iter().map(|k| coast_at(vec2((k % RN) as f32, (k / RN) as f32) * 16.0 - WORLD_HALF, &poly).1.z).collect();
    let rough_at = |p: Vec2| { let q = ((p + WORLD_HALF) / 16.0).clamp(Vec2::ZERO, Vec2::splat(RN as f32 - 1.001)); let i = q.floor(); let t = q - i; let k = i.y as usize * RN + i.x as usize; lerp(lerp(rg[k], rg[k + 1], t.x), lerp(rg[k + RN], rg[k + RN + 1], t.x), t.y) };
    let c0 = cgrid(|p| { let rough = rough_at(p); let q = p + vec2(gfb(p / 120.0, 3, sd + 1), gfb(p / 120.0, 3, sd + 2)) * 13.0 + vec2(gfb(p / 52.0, 4, sd + 3), gfb(p / 52.0, 4, sd + 4)) * (3.0 + 21.0 * rough); coast_at(q, &poly) });
    let d: Vec<f32> = c0.iter().map(|c| c.0).collect(); let cliff = blur(&blur(&c0.iter().map(|c| c.1.x).collect::<Vec<_>>(), 3), 3); let terr = blur(&c0.iter().map(|c| c.1.y).collect::<Vec<_>>(), 4); lap("coast");
    // river: distance to the water edge, and half-width
    let rp: Vec<(Vec2, f32)> = { let r = &plan.river; let n = r.len() as i32; let g = |i: i32| r[i.clamp(0, n - 1) as usize]; let mut o = vec![]; for i in 0..n - 1 { for s in 0..6 { let t = s as f32 / 6.0; o.push((catmull(g(i - 1).0, g(i).0, g(i + 1).0, g(i + 2).0, t), lerp(g(i).1, g(i + 1).1, t))) } } o.extend(r.last().copied()); o };
    let riv = cgrid(|p| { let q = p + vec2(gfb(p / 45.0, 3, sd + 6), gfb(p / 45.0, 3, sd + 7)) * 5.0; let mut b = (900.0f32, 20.0f32); for w in rp.windows(2) { let (e, t) = seg_dist(q, w[0].0, w[1].0); let rw = lerp(w[0].1, w[1].1, t); if e - rw < b.0 { b = (e - rw, rw) } } b });
    let mm = cgrid(|p| mountain(p, sd)); let wet = cgrid(wet_mask); lap("masks");
    // directed base heights: normalised inverse-distance blend of place levels and authored spot heights
    let mut spots: Vec<(Vec2, f32, f32)> = LAND.iter().map(|l| (vec2(l.0, l.1), l.2, 1.0)).collect(); spots.extend(plan.pads.iter().filter(|a| a.y < 60.0 && a.half.min_element() > 12.0).map(|a| (a.c, a.y, 0.7)));
    let base = cgrid(|p| { let (mut s, mut w) = (0.0, 0.0); for q in &spots { let k = q.2 / (p.distance_squared(q.0) + 2400.0).powi(2); s += k * q.1; w += k } s / w }); lap("base");
    // stream-power landscape, two resolutions (16 m, 8 m): gullies stay broad and readable
    let mut e: Vec<f32> = vec![]; for (st, it, dt) in [(4usize, 46, 0.30f32), (2, 30, 0.14)] { let n = (NC - 1) / st + 1; let ix = |k: usize| (k / n * st) * NC + (k % n) * st;
        let up: Vec<f32> = (0..n * n).into_par_iter().map(|k| { let q = ix(k); let p = cpos(q); let m = mm[q]; 4.2 * (1.0 + 0.7 * gfb(p / 170.0, 2, sd + 12)) + 62.0 * m.powf(1.25) * (1.0 + 0.45 * gfb(p / 75.0, 3, sd + 13)) }).collect();
        let cap: Vec<f32> = (0..n * n).into_par_iter().map(|k| { let q = ix(k); let p = cpos(q); lerp(0.42, 0.86 + 0.3 * gfb(p / 48.0, 2, sd + 14), smoothstep(0.06, 0.32, mm[q])) }).collect();
        let fixed: Vec<bool> = (0..n * n).into_par_iter().map(|k| { let q = ix(k); d[q] < 3.0 || riv[q].0 < 3.0 || lakes.iter().any(|l| (cpos(q) - l.c).abs().cmple(l.half).all() && l.sd(cpos(q)) < 2.0 && l.l.level < 40.0) }).collect();
        let pn = (NC - 1) / (st * 2) + 1; let mut h: Vec<f32> = if e.is_empty() { (0..n * n).map(|k| hash2(k as i32, 5, sd) * 2.0).collect() } else { (0..n * n).into_par_iter().map(|k| { let (i, j) = (k % n, k / n); let (a, b) = (i / 2, j / 2); let (c, d) = ((a + (i & 1)).min(pn - 1), (b + (j & 1)).min(pn - 1)); 0.25 * (e[b * pn + a] + e[b * pn + c] + e[d * pn + a] + e[d * pn + c]) + 0.3 * hash2(k as i32, 9, sd) }).collect() };
        erode(&mut h, n, CC * st as f32, &up, &cap, &fixed, it, dt, sd); e = h }
    // resample through a gentle warp so no divide or valley keeps the grid's compass directions
    let e = up2(&e); let e = cgrid(|p| csamp(&e, p + vec2(gfb(p / 64.0, 2, sd + 17), gfb(p / 64.0, 2, sd + 18)) * 15.0)); let pk = (0..NC * NC).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap_or(0); let k = (152.0 - base[pk] * (1.0 - 0.3 * mm[pk])) / e[pk].max(1.0); if std::env::var_os("PAL_TERRAIN").is_some() { eprintln!("raw peak {:.1} at {:?}, scale {k:.2}", e[pk], cpos(pk)) }  lap("erosion");
    let soft = blur(&blur(&e, 2), 2);
    let mut h: Vec<f32> = (0..NC * NC).into_par_iter().map(|q| { let p = cpos(q); let m = smoothstep(0.03, 0.30, mm[q]); let low = base[q] + ((soft[q] - 7.0) * 0.85 + 5.5 * gfb(p / 135.0, 3, sd + 15)) * (1.0 - 0.8 * wet[q]) * (1.0 - 0.55 * plain(p)); let mut v = lerp(low, base[q] * (1.0 - 0.3 * mm[q]) + e[q] * k, m);
        let c = cliff[q]; if c > 2.0 { let t = c * (1.0 + 0.16 * gn(p / 60.0, sd + 16)); let w = 1.0 - smoothstep(28.0, 120.0, d[q]); v = lerp(v, v.max(t), w) } if c < 5.0 && d[q] < 260.0 { let x = (d[q] - 22.0).max(0.0); v = lerp(sdf::su(v, 3.0 + 0.085 * x + 0.0006 * x * x, 5.0), v, smoothstep(1.5, 5.0, c)) } v = v.max(1.6);
        // river valley: gorge below the dam, wide flats downstream
        let r = riv[q].0; if r < 220.0 { let g = 1.0 - smoothstep(-190.0, -40.0, p.y); let x = r.max(0.0); let wide = 0.9 + 0.045 * x + 0.0021 * (x - 22.0).max(0.0).powi(2); let tight = 1.2 + 0.95 * x + 0.004 * x * x; v = sdf::su(v, lerp(wide, tight, g), 0.01 + 5.0 * (1.0 - g)); }
        { let l = ((p - vec2(-25., 275.)) / vec2(125., 108.)).length(); if l < 2.6 { v = sdf::su(v, 0.7 + (l - 0.8).max(0.0) * 14.0, 2.5) } } v }).collect(); lap("landform");
    // pull the land toward pads, lake rims and the dam
    let mut fix: Vec<Option<f32>> = vec![None; NC * NC]; let cells = |lo: Vec2, hi: Vec2| { let q = |v: f32| ((v + WORLD_HALF) / CC).round().clamp(0.0, NC as f32 - 1.0) as usize; let (a, b, c, e) = (q(lo.x), q(hi.x), q(lo.y), q(hi.y)); (c..=e).flat_map(move |j| (a..=b).map(move |i| j * NC + i)) };
    for l in &lakes { for k in cells(l.c - l.half - 10.0, l.c + l.half + 10.0) { if l.dam.is_some_and(|m| cpos(k).y > m.z - 2.0) { continue } let s = l.sd(cpos(k)); if s < 0.0 { fix[k] = Some((l.l.level + 0.5 - h[k]).clamp(-40.0, 0.0)) } else if h[k] < l.l.level + 1.6 { fix[k] = Some(l.l.level + 1.6 + 0.02 * s - h[k]) } else if s < 8.0 { fix[k] = Some((l.l.level + 2.0 + 0.5 * s - h[k]).min(0.0)) } } }
    if let Some(dm) = plan.dam { for k in cells(vec2(dm.x0 - 12.0, dm.z - 12.0), vec2(dm.x1 + 12.0, dm.z - 2.0)) { fix[k] = Some(dm.crest - h[k]) } }
    let mut order: Vec<&Pad> = plan.pads.iter().collect(); order.sort_by(|a, b| (b.half.x * b.half.y).total_cmp(&(a.half.x * a.half.y)));
    for a in &order { let g = if a.blend < 8.0 { 0.0 } else { 2.0 }; for k in cells(a.c - a.half - g, a.c + a.half + g) { fix[k] = Some(a.y - h[k]) } }
    let c = spread(&fix, 62.0); h.par_iter_mut().zip(&c).for_each(|(h, c)| *h += c); lap("pads");
    // roads: profile on the corrected land, then pull the land to the road
    let segs = road_profiles(plan, &h); let mut best = vec![f32::MAX; NC * NC]; let mut f2: Vec<Option<f32>> = vec![None; NC * NC];
    for s in &segs { for k in cells(s.a.min(s.b) - s.half - 3.0, s.a.max(s.b) + s.half + 3.0) { let (e, t) = seg_dist(cpos(k), s.a, s.b); if e < s.half + 2.6 && e < best[k] { best[k] = e; f2[k] = Some(lerp(s.ya, s.yb, t) - h[k]) } } }
    for (k, f) in fix.iter().enumerate() { if f.is_some() { f2[k] = Some(0.0) } }
    let c = spread(&f2, 32.0); h.par_iter_mut().zip(&c).for_each(|(h, c)| *h += c); lap("roads");
    let f = (0..NC * NC).into_par_iter().map(|q| [h[q], d[q], cliff[q], terr[q], riv[q].0, riv[q].1, mm[q], wet[q], c0[q].1.z]).collect(); Coarse { f, segs, lakes, ms }
}

/// Cubic B-spline basis and derivative at the four sub-positions of a 4 m cell.
fn bspline() -> [([f32; 4], [f32; 4]); 4] { std::array::from_fn(|q| { let t = q as f32 * 0.25; let u = 1.0 - t; ([u * u * u / 6.0, (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0, (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0, t * t * t / 6.0], [-0.5 * u * u, 1.5 * t * t - 2.0 * t, 0.5 + t - 1.5 * t * t, 0.5 * t * t]) }) }

/// Per-vertex results of the 1 m pass besides height.
#[derive(Clone, Copy, Default)]
struct Cell { road: u8, /// layer weights 0..255: dirt, gravel, asphalt, field, lawn, sand
    cov: [u8; 6], /// grass allowed by nearby roads and yards: 0 none, 255 full height
    verge: u8, /// extra rock: 0..200 on steep parts only (cliffs), 200..255 bare rock whatever the slope (quarry)
    rock: u8, /// how much of the ground here was shaped by people: 0 natural .. 255 beside a pad or road
    made: u8, coast: f32 }

/// Sea bed below a shore at distance `e` seaward.
fn sea_bed(e: f32, c: f32, p: Vec2) -> f32 { let x = 0.05 * e + 0.00042 * e * e; let q = 27.0 * (1.0 - (-(x + 4.5 * c * (1.0 - (-e / 7.0).exp())) / 27.0).exp()); -q + 0.7 * gfb(p / 38.0, 2, 51) * smoothstep(6.0, 60.0, e) }

pub fn build(seed: u64, plan: &Plan) -> Ground { build_timed(seed, plan).0 }
/// As `build`, with stage timings in milliseconds.
pub fn build_timed(seed: u64, plan: &Plan) -> (Ground, Vec<(&'static str, f32)>) {
    let _ = seed; /* the land is the same for every seed: regions are built by hand on exactly this ground */ let sd = crate::ISLAND_SEED as u32; let mut co = coarse(sd, plan); let mut ms = std::mem::take(&mut co.ms); let t0 = std::time::Instant::now();
    let seg_bins = Bins::new(co.segs.iter().map(|s| { let m = if s.half < 1.2 { 5.0 } else { 24.0 }; (s.a.min(s.b) - m, s.a.max(s.b) + m) })); let pad_bins = Bins::new(plan.pads.iter().map(|a| { let m = (a.blend + BANK) * 1.6 + 1.0; (a.c - a.half - m, a.c + a.half + m) })); let pave_bins = Bins::new(plan.paves.iter().map(|a| (a.lo - 8.0, a.hi + 8.0)));
    let form_segs: Vec<(usize, Vec2, Vec2, f32, f32)> = plan.forms.iter().enumerate().flat_map(|(k, f)| { let total: f32 = f.pts.windows(2).map(|w| w[0].distance(w[1])).sum(); let mut a = 0.0; f.pts.windows(2).map(|w| { let d = w[0].distance(w[1]); a += d; (k, w[0], w[1], a - d, total) }).collect::<Vec<_>>() }).collect(); let form_bins = Bins::new(form_segs.iter().map(|s| { let m = plan.forms[s.0].half + plan.forms[s.0].run + 1.0; (s.1.min(s.2) - m, s.1.max(s.2) + m) }));
    let lake_bins = Bins::new(co.lakes.iter().map(|l| (l.c - l.half - 24.0, l.c + l.half + 24.0)));
    let bs = bspline(); let mut hv = vec![0.0f32; NV * NV]; let mut cells = vec![Cell::default(); NV * NV]; let co = &co;
    hv.par_chunks_mut(NV).zip(cells.par_chunks_mut(NV)).enumerate().for_each(|(j, (hr, cr))| {
        let (cj, wj) = (j / 4, &bs[j % 4]); let mut row = vec![[0.0f32; K]; NC]; let mut dz = vec![0.0f32; NC]; for q in 0..4 { let r = (cj + q).saturating_sub(1).min(NC - 1); let src = &co.f[r * NC..(r + 1) * NC]; let (w, g) = (wj.0[q], wj.1[q] / CC); for i in 0..NC { for f in 0..K { row[i][f] += w * src[i][f] } dz[i] += g * src[i][0] } }
        for i in 0..NV {
            let (ci, wi) = (i / 4, &bs[i % 4]); let mut f = [0.0f32; K]; let (mut gx, mut gz) = (0.0, 0.0); for q in 0..4 { let r = (ci + q).saturating_sub(1).min(NC - 1); let w = wi.0[q]; for z in 0..K { f[z] += w * row[r][z] } gx += wi.1[q] / CC * row[r][0]; gz += w * dz[r] }
            let p = vec2(i as f32 - WORLD_HALF, j as f32 - WORLD_HALF); let (h, c) = fine(p, i, j, f, vec2(gx, gz).length(), sd, plan, co, &seg_bins, &pad_bins, &pave_bins, &lake_bins, (&form_bins, &form_segs)); hr[i] = h; cr[i] = c } });
    ms.push(("fine", t0.elapsed().as_secs_f32() * 1000.0)); let t0 = std::time::Instant::now();
    let mut under = vec![0u8; NV * NV]; for b in &plan.blds { let (lo, hi) = b.rect(); let q = |v: f32| (v + WORLD_HALF).clamp(0.0, 2048.0); let hard = matches!(b.style, "brick" | "modern" | "industrial") as usize;
        // skirt: bare ground along every wall, so no blade of grass ever meets a building
        for z in q(lo.y - 3.0).ceil() as usize..=q(hi.y + 3.0).floor() as usize { for x in q(lo.x - 3.0).ceil() as usize..=q(hi.x + 3.0).floor() as usize { let p = vec2(x as f32, z as f32) - WORLD_HALF; let e = ((p - (lo + hi) * 0.5).abs() - (hi - lo) * 0.5).max(Vec2::ZERO).length(); let w = 1.0 - smoothstep(1.25, 2.5, e + 0.7 * gn(p / 2.3, sd + 70)); if e <= 1.6 { under[z * NV + x] = 1 } let c = &mut cells[z * NV + x]; let w = w * (1.0 - c.road as f32 / 255.0); if w > 0.0 { for (k, v) in c.cov[..5].iter_mut().enumerate() { if k != hard { *v = (*v as f32 * (1.0 - w)) as u8 } } c.cov[hard] = c.cov[hard].max((w * if hard == 1 { 235.0 } else { 215.0 }) as u8) } } }
        for z in q(lo.y - 0.5).ceil() as usize..=q(hi.y + 0.5).floor() as usize { for x in q(lo.x - 0.5).ceil() as usize..=q(hi.x + 0.5).floor() as usize { under[z * NV + x] = 1 } } }
    let hf = HeightField { n: NV, spacing: 1.0, origin: vec2(-WORLD_HALF, -WORLD_HALF), h: hv }; let water: Vec<WaterBody> = co.lakes.iter().map(|l| WaterBody { center: l.c, half: l.half, level: l.l.level }).collect();
    let mut a = vec![[0u8; 4]; NV * NV]; let mut b = vec![[0u8; 4]; NV * NV]; let mut t = vec![[0u8; 4]; NV * NV];
    a.par_chunks_mut(NV).zip(b.par_chunks_mut(NV)).zip(t.par_chunks_mut(NV)).enumerate().for_each(|(j, ((a, b), t))| for i in 0..NV { (a[i], b[i], t[i]) = material(i, j, &hf, &cells[j * NV + i], under[j * NV + i] != 0, &water, &plan.snowlines, sd) });
    dressed(plan, &cells, sd, &mut a, &mut b, &mut t);
    let (mut road, mut coast) = (vec![0u8; NV * NV], vec![0.0f32; NV * NV]); road.par_iter_mut().zip(coast.par_iter_mut()).zip(&cells).for_each(|((r, c), s)| { *r = s.road; *c = s.coast }); ms.push(("materials", t0.elapsed().as_secs_f32() * 1000.0));
    (Ground { t: Terrain { hf, splat_a: a, splat_b: b, tint: t }, water, road, coast }, ms)
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn fine(p: Vec2, i: usize, j: usize, f: F, slope: f32, sd: u32, plan: &Plan, co: &Coarse, sb: &Bins, pb: &Bins, vb: &Bins, lb: &Bins, (fb, fs): (&Bins, &[(usize, Vec2, Vec2, f32, f32)])) -> (f32, Cell) {
    let [l, d0, cliff, terr, rd, rw, mm, wet, _rough] = f; let mut c = Cell { coast: d0, verge: 255, ..Default::default() }; let mut rock = 0.0f32; let mut bare = 0.0f32;
    let ck = smoothstep(1.5, 7.0, cliff); let d = d0 + 1.6 * gn(p / 13.0, sd + 31) + if ck > 0.0 { ck * (8.0 * gfb(p / 34.0, 3, sd + 32) + 2.2 * (0.45 - gn(p / 14.0, sd + 33).abs())) } else { 0.0 };
    // open land with small-scale relief
    let mut h = l;
    if d > -4.0 { let steep = smoothstep(0.42, 0.85, slope); h += 0.22 * gfb(p / 17.0, 3, sd + 30) * (1.0 - steep);
        if steep > 0.0 || mm > 0.12 { let k = steep.max(0.35 * smoothstep(0.12, 0.4, mm)); h += k * (2.4 * (0.4 - gn(p / 31.0, sd + 53).abs()) + 2.0 * (0.42 - gn(p / 17.0 + gn(p / 40.0, 3) * 0.7, sd + 34).abs()) + 0.8 * (0.4 - gn(p / 7.0, sd + 35).abs())); let pt = smoothstep(-0.05, 0.45, gn(p / 58.0, sd + 41)); let k = steep * steep; if pt * k > 0.0 { let w = (h + 7.0 * gn(p / 80.0, sd + 36) + 1.2 * gn(p / 15.0, sd + 42)) / 9.5; let q = w + 0.23 * (w * 2.3).sin(); let fr = q - q.floor(); h += k * pt * 0.32 * 9.5 * (smoothstep(0.35, 0.90, fr) - fr) } } }
    // shore
    if d < 150.0 {
        let bw = 26.0 + 13.0 * gn(p / 130.0, sd + 37); let beach = if d < 0.0 { sea_bed(-d, 0.0, p) } else { let hb = 0.055 * d + 0.35 * smoothstep(0.0, 6.0, d); let dune = 0.8 * (gn(p / 24.0, sd + 38) * 0.5 + 0.5) * smoothstep(bw * 0.7, bw * 1.3, d) * (1.0 - smoothstep(bw * 2.0, bw * 3.0, d)); let q = smoothstep(bw * 0.75, bw * 2.6, d); lerp(hb.min(3.2), h, q) + dune };
        h = if ck <= 0.0 { beach } else {
            let foot = if d < 0.0 { sea_bed(-d, 1.0, p) - 0.6 } else { 0.4 }; let top = h.max(1.0); let wd = 3.0 + 0.27 * top; let q = saturate((d - 1.0) / wd); let n = 2.0 + smoothstep(-0.3, 0.3, gn(p / 70.0, sd + 54)) * (top / 9.0); let st = { let f = |x: f32| x.floor() + smoothstep(0.35, 1.0, x.fract()); f(q * n) / f(n) }; let sheer = lerp(foot, top, lerp(q, st, 0.6)) + if d > -7.0 && d < 1.0 { 0.9 * smoothstep(-7.0, -1.0, d) * (0.5 + gn(p / 6.0, sd + 39)) } else { 0.0 };
            let face = q * (1.0 - q) * 4.0; let step = if terr > 0.02 { let bench = 11.0 + 2.5 * gn(p / 90.0, sd + 40); let x = (d - 7.0) / bench; if d < 0.0 { sea_bed(-d, 0.3, p) } else if x < 0.0 { 0.08 * d + 0.2 } else { let n = x.floor(); let fr = (x - n) * bench; let s = 0.8 + 4.0 * n + 4.0 * smoothstep(0.0, 2.8, fr) + 0.12 * (n + 1.0) + 0.02 * fr; if fr < 3.0 && s < h + 1.0 { rock = rock.max(ck * terr) } s.min(h) } } else { sheer };
            let t = smoothstep(0.35, 0.6, terr); rock = rock.max(ck * (1.0 - t) * smoothstep(0.05, 0.5, face)).max(ck * (1.0 - smoothstep(0.0, 3.0, d)) * smoothstep(-20.0, -4.0, d)); lerp(beach, lerp(sheer, step, t), ck) };
    }
    let rim = p.x.abs().max(p.y.abs()); if rim > 940.0 && h < 0.0 { h = lerp(h, -26.0, smoothstep(940.0, 1020.0, rim)) }
    // wetland: low hummocks, creeks and pools at sea level
    if wet > 0.0 { let n = gfb(p / 15.0, 3, sd + 43); let ch = gn(p / 46.0 + gn(p / 30.0, sd + 45) * 0.35, sd + 44).abs(); let po = gn(p / 27.0, sd + 46); let mut w = 0.78 + 0.42 * n; w = lerp(-1.05, w, smoothstep(0.05, 0.16, ch)); w = lerp(w, -0.95, smoothstep(0.36, 0.55, po)); h = lerp(h, w, smoothstep(0.15, 0.75, wet)) }
    // tidal flats at the river mouth
    let em = { let q = (p - vec2(205., 690.)) / vec2(125., 165.); 1.0 - smoothstep(0.6, 1.0, q.length() + 0.18 * gn(p / 45.0, sd + 47)) }; let rw2 = lerp(rw, 21.0, smoothstep(520.0, 650.0, p.y)); let rd2 = rd + rw - rw2;
    if em > 0.0 && (rd < 18.0 || d < 34.0) { let fl = vec2((p.x - 208.0) / (0.75 + 0.0022 * (p.y - 560.0).max(0.0)) / 25.0 + 0.9 * gn(p / 55.0, sd + 48), p.y / 105.0); let ch = gn(fl, sd + 49).abs(); let mut w = 0.14 + 0.62 * gfb(vec2(p.x / 26.0, p.y / 48.0), 3, sd + 50); w = lerp(-1.1, w, smoothstep(0.03, 0.20, ch)); let k = em * (1.0 - smoothstep(4.0, 20.0, rd)).max(1.0 - smoothstep(8.0, 34.0, d)); h = lerp(h, w, k); c.cov[5] = (k * 235.0) as u8 }
    // river
    if rd2 < 40.0 && d > -135.0 { let g = 1.0 - smoothstep(-190.0, -40.0, p.y); let r = rd2 + 1.2 * gn(p / 9.0, sd + 52) + 11.0 * smoothstep(540.0, 640.0, p.y) * gn(p / 52.0, sd + 59); let fade = smoothstep(-135.0, -70.0, d); if r < 0.0 { let bed = -(0.25 + 3.1 * (1.0 - (r / 9.0).exp())); h = lerp(h, h.min(bed), fade) } else { let k = lerp(0.62, 1.6, g); h = h.min(r * k + 0.12 + 900.0 * (1.0 - fade)) } if g > 0.0 && r > 0.0 && r < 22.0 { rock = rock.max(g * 0.6 * (1.0 - r / 22.0)) } }
    // lakes and the dam
    for &q in lb.at(i, j) { let k = &co.lakes[q as usize]; if k.dam.is_some_and(|m| p.y > m.z - 0.5) { continue } let lv = k.l.level; let s = k.sd(p); if s < 0.0 { let mut dp = k.l.depth * (1.0 - (s / 11.0).exp()); if let Some(dm) = k.dam { dp = dp.max(((dm.z - 11.5 - p.y) * 1.9).clamp(0.0, k.l.depth) * smoothstep(-20.0, 4.0, p.y - (dm.z - 24.0))) } h = h.min(lv - 0.08 - dp) } else { h = h.min(lv + 0.25 + s * 0.85 + 0.01 * s * s); let e = ((p - k.c).abs() - k.half).max(Vec2::ZERO).length(); let up = lv + 0.1 + (0.16 * s).min(1.1); h = h.max(lerp(up, h, smoothstep(3.0, 22.0, e))) } }
    if let Some(dm) = plan.dam { if p.x >= dm.x0 - 14.0 && p.x <= dm.x1 + 14.0 && p.y >= dm.z - 14.0 && p.y < dm.z + 46.0 { let e = (dm.x0 - p.x).max(p.x - dm.x1).max(0.0) / 14.0;
        if p.y < dm.z - 0.5 { let u = ((dm.z - 12.0 - p.y) * 1.9).max(0.0); if e <= 0.0 && u < 3.0 { c.cov[1] = 255 } if u <= 0.0 { h = lerp(dm.crest, h.max(dm.crest), smoothstep(0.0, 1.0, e)) } else if p.y > dm.z - 13.0 { h = h.max(dm.crest - u) } }
        else { let rx = plan.river.first().map_or((dm.x0 + dm.x1) * 0.5, |r| r.0.x); let w = plan.river.first().map_or(12.0, |r| r.1); let side = if p.x < rx { rx - dm.x0 } else { dm.x1 - rx }; let x = ((p.x - rx).abs() - w).max(0.0) / (side - w).max(1.0); let lim = 0.6 + (dm.crest - 0.3) * x.powf(1.25) + (p.y - dm.z) * 1.1; if e <= 0.0 && x > 0.0 { h = h.min(lim) } if p.y < dm.z + 6.0 { rock = rock.max(0.7) } } } }
    if let Some(q) = &plan.quarry { let r = p.distance(q.c); if r < q.floor_r + q.bench * q.steps as f32 + 40.0 { let v = quarry_h(q, p); let cut = h - v; if cut > 0.0 { h = lerp(h, v, smoothstep(0.0, 1.5, cut)); let k = smoothstep(0.3, 1.8, cut); bare = k; if r < q.floor_r + q.bench * q.steps as f32 { c.cov[0] = (k * 255.0 * (0.30 + 0.5 * gn(p / 13.0, 73) + 0.25 * gn(p / 4.0, 74)).clamp(0.05, 0.7)) as u8 } } } }
    // pads: exact inside, warped falloff outside
    let (mut inside, mut ia, mut yw, mut ws, mut keep) = (f32::NAN, f32::MAX, 0.0f32, 0.0f32, 1.0f32); let mut wn = f32::NAN;
    for &q in pb.at(i, j) { let a = &plan.pads[q as usize]; let e = pad_dist(a, p); if e <= 0.0 { let s = a.half.x * a.half.y; if s <= ia { ia = s; inside = a.y } continue } if !inside.is_nan() { continue } if wn.is_nan() { wn = gfb(p / 18.0, 2, sd + 55) } let ee = e * (1.0 + 0.55 * wn); /* the higher the ground stands above or below the pad, the further out it runs, so a bank stays under 35 degrees where there is room */ let blend = if h > 1.0 && a.y < HIGH { let dh = (h - a.y).abs(); /* what stands higher than a bank is a hillside and stays */ a.blend + ((2.3 * dh).min(a.blend + BANK) - a.blend).max(0.0) * (1.0 - smoothstep(9.0, 14.0, dh)) } else { a.blend }; if ee < blend { keep *= smoothstep(0.0, blend, ee) } /* between two levels the slope is even over the whole gap */ let far = if a.y < HIGH { a.blend + BANK } else { a.blend }; if e < far { let k = (1.0 - smoothstep(0.6 * far, far, e)) / (e + 0.02); yw += k * a.y; ws += k } }
    c.made = ((1.0 - keep) * 255.0) as u8; if !inside.is_nan() { h = inside; rock = 0.0; c.cov[5] = 0; c.verge = 165 } else if ws > 0.0 { let y = yw / ws; h = lerp(y, h, keep); rock *= keep.max(smoothstep(1.5, 5.0, (h - y).abs())) }
    // roads
    let (mut wy, mut wt) = (0.0f32, 0.0f32); let mut edge = [99.0f32; 3]; let mut mid = 99.0f32; let mut thin = 1.0f32; /* like edge[2], for the paint alone: the road itself gets no wider, so plants, props and loot keep their places */ let mut paint = 99.0f32;
    for &q in sb.at(i, j) { let s = &co.segs[q as usize]; let (e, t) = seg_dist(p, s.a, s.b); if e > 22.0 { continue } let w = 1.0 / (e * e + 0.4).powi(4); wy += w * lerp(s.ya, s.yb, t); wt += w; let k = rank(s.cover) as usize; let f = lerp(s.fa, s.fb, t);
        // an open end: broken edge, gravel, then ruts that close up
        if f < 32.0 { let x = f + 6.5 * gn(p / 4.4, sd + 60) + 2.0 * gn(p / 1.5, sd + 61); let own = e - s.half; let gone = |a: f32, b: f32| (s.half + 2.0) * (1.0 - smoothstep(a, b, x)); if k == 2 { let tar = match &s.cut { Some(b) => own.max(b.past(p) - 8.5 + 1.2 * gn(p / 2.1, sd + 60)), None => own + gone(13.0, 17.0) }; if let Some(b) = &s.cut { paint = paint.min((own - s.side).max(b.past(p) - BREAK_UNDER)) } if tar < edge[2] { edge[2] = tar; thin = match &s.cut { /* the tar is whole up to the broken edge (`paint`); beyond it lies gravel stained with what is left of the tar, less and less of it */ Some(b) => (lerp(0.70, 0.36, smoothstep(0.0, 9.0, b.past(p))) + 0.16 * gn(p / 2.3, sd + 62)).clamp(0.2, 0.76), None => lerp(0.42, 1.0, smoothstep(15.0, 27.0, f + 1.6 * gn(p / 2.1, sd + 62))) } } edge[1] = edge[1].min(own + 0.2 + if s.to == 2 { 0.0 } else { gone(5.0, 11.0) }) } else if k == 1 { edge[1] = edge[1].min(own + gone(7.0, 14.0)) } let d = own + 0.2 + if s.to > 0 { 0.0 } else { gone(-3.0, 5.0) }; if d < edge[0] { edge[0] = d; mid = if s.half < 2.0 { 99.0 } else { e } } continue }
        if k == 2 { paint = paint.min(e - s.half - s.side) } if e - s.half < edge[k] { edge[k] = e - s.half; if k == 2 { thin = 1.0 } if k == 0 { mid = if s.half < 2.0 { 99.0 } else { e } } } }
    if wt > 0.0 { let bd = edge[0].min(edge[1]).min(edge[2]); let y = wy / wt; let sh = (2.5 + 1.9 * (h - y).abs()).min(20.0); let k = 1.0 - smoothstep(0.7, 0.7 + sh, bd); if inside.is_nan() { h = lerp(h, y, k) } rock *= 1.0 - k; c.made = c.made.max((k * 255.0) as u8); let en = gn(p / 2.6, sd + 56); let en2 = gn(p / 7.0, sd + 57); let mut road = 0.0f32;
        for (q, (soft, amp)) in [(0.8f32, 0.85f32), (0.5, 0.45), (0.5, 0.12)].into_iter().enumerate() { let mut w = 1.0 - smoothstep(-soft, soft, edge[q] + amp * (0.6 * en + 0.6 * en2)); if q == 0 && w > 0.0 { road = road.max(w); /* a track is bare earth on a third of its length and thin in between: the ruts are laid on top */ if mid < 90.0 { w *= 0.42 + 0.58 * smoothstep(-0.05, 0.4, gn(p / 11.0, sd + 63) + 0.35 * gn(p / 3.0, sd + 64)) } w *= 1.0 - 0.72 * (1.0 - smoothstep(0.22, 0.62, mid + 0.25 * en)) } if w > 0.0 { for z in &mut c.cov[..5] { *z = (*z as f32 * (1.0 - w)) as u8 } c.cov[q] = (w * 255.0) as u8; road = road.max(w); if q == 2 && thin < 1.0 { c.cov[2] = (w * thin * 255.0) as u8; c.cov[1] = c.cov[1].max((w * 255.0) as u8) } } if q == 2 { let w = tar_share(paint + amp * (0.6 * en + 0.6 * en2)); if w > 0.0 { c.cov[2] = c.cov[2].max((w * 255.0) as u8) } } }
        c.road = (road * 255.0) as u8; c.verge = c.verge.min((255.0 * (0.30 * smoothstep(0.7, 1.7, bd + 0.6 * en) + 0.70 * smoothstep(2.4, 7.0, bd + 1.6 * en2))) as u8); if bd > 0.0 && bd < 2.6 { let w = 0.62 * (1.0 - smoothstep(0.0, 2.2, bd + 0.9 * en2)); let o = c.cov[0] as f32 / 255.0; if c.road < 128 { c.cov[0] = (o.max(w * (1.0 - road)) * 255.0) as u8 } } }
    // banks and trenches: roads, yards, houses and lakes keep their ground
    if !fb.at(i, j).is_empty() { let (mut up, mut down, mut soil) = (0.0f32, 0.0f32, 0.0f32); let wob = 0.35 * gn(p / 2.6, sd + 81) + 0.5 * gn(p / 7.0, sd + 82); for &q in fb.at(i, j) { let (k, a, b, s0, total) = &fs[q as usize]; let f = &plan.forms[*k]; let (e, t) = seg_dist(p, *a, *b);
            if !f.prof.is_empty() { // only the nearest stretch of a bent line counts
                if e > f.half || fb.at(i, j).iter().any(|&o| { let z = &fs[o as usize]; z.0 == *k && o != q && { let d = seg_dist(p, z.1, z.2).0; d < e || (d == e && o < q) } }) { continue }
                let u = (*b - *a).normalize_or_zero(); let s = s0 + a.distance(*b) * t; let w = smoothstep(0.0, f.taper, s) * smoothstep(0.0, f.taper, total - s); let y = f.section(e * (p - *a).dot(u.perp()).signum()) * w; if y > 0.0 { up = up.max(y) } else { down = down.min(y) } if f.h != 0.0 { soil = soil.max(f.bare * smoothstep(0.55, 0.95, (y / f.h).max(0.0) + 0.15 * wob)) } continue }
            let w = 1.0 - smoothstep(f.half, f.half + f.run, e + wob * (f.run * 0.4).min(1.0)); if w <= 0.0 { continue } let s = s0 + a.distance(*b) * t; let w = w * smoothstep(0.0, f.taper, s) * smoothstep(0.0, f.taper, total - s); if f.h > 0.0 { up = up.max(f.h * w) } else { down = down.min(f.h * w) } soil = soil.max(f.bare * smoothstep(0.55, 0.95, w + 0.15 * wob)) }
        if up > 0.0 || down < 0.0 { let mut free = smoothstep(0.7, 3.5, edge[0].min(edge[1]).min(edge[2])); for &q in vb.at(i, j) { let v = &plan.paves[q as usize]; if !matches!(v.cover, Cover::Field | Cover::Lawn | Cover::Sand) { free *= smoothstep(0.3, 2.5, -(p - v.lo).min(v.hi - p).min_element()) } } for b in &plan.blds { let (lo, hi) = b.rect(); let e = (lo - p).max(p - hi).max(Vec2::ZERO).length(); if e < 4.5 { free *= smoothstep(1.5, 4.5, e) } } for &q in lb.at(i, j) { free *= smoothstep(1.0, 5.0, co.lakes[q as usize].sd(p)) }
            h += (up + down) * free; soil *= free; if soil > 0.0 { for z in &mut c.cov[..5] { *z = (*z as f32 * (1.0 - soil)) as u8 } c.cov[0] = c.cov[0].max((soil * 255.0) as u8) } } }
    for &q in vb.at(i, j) { let v = &plan.paves[q as usize]; let m = (p - v.lo).min(v.hi - p).min_element(); let (soft, amp, k) = match v.cover { Cover::Asphalt => (0.3, 0.1, 2), Cover::Gravel => (0.5, 0.35, 1), Cover::Dirt => (0.7, 0.6, 0), Cover::Field => (0.7, 0.5, 3), Cover::Lawn => (0.6, 0.4, 4), Cover::Sand => (0.7, 0.6, 5) };
        if m < 0.0 && matches!(v.cover, Cover::Asphalt | Cover::Gravel | Cover::Dirt) { let (d, n) = (-m, gn(p / 5.0, sd + 74)); c.verge = c.verge.min((255.0 * (0.25 * smoothstep(0.3, 1.3, d + 0.6 * n) + 0.75 * smoothstep(1.6, 6.5, d + 1.5 * n))) as u8); let o = c.cov[0] as f32 / 255.0; let k = 0.55 * (1.0 - smoothstep(0.0, 2.0, d + 1.1 * n)); if c.road < 128 && k > o { c.cov[0] = (k * 255.0) as u8 } }
        let w = smoothstep(-soft, soft, m + amp * gn(p / 3.0, sd + 58)) * (1.0 - if v.cover == Cover::Dirt { (c.cov[1] as f32 + c.cov[2] as f32).min(255.0) } else { c.road as f32 } / 255.0); if w > 0.0 { for (z, o) in c.cov.iter_mut().enumerate() { if z != k { *o = (*o as f32 * (1.0 - w)) as u8 } } c.cov[k] = c.cov[k].max((w * 255.0) as u8); if !matches!(v.cover, Cover::Field | Cover::Lawn) { c.road = c.road.max((w * 255.0) as u8) } rock *= 1.0 - w } }
    if c.road > 60 || !inside.is_nan() { bare = 0.0 } /* the cutting below the dam is blasted rock, not a bank of earth */ if plan.dam.is_some_and(|d| p.x > d.x0 - 14.0 && p.x < d.x1 + 14.0 && p.y > d.z - 2.0 && p.y < d.z + 60.0) { c.made = 0 } c.rock = if bare > 0.05 { 200 + (bare * 55.0) as u8 } else { (saturate(rock) * 200.0) as u8 }; (h, c)
}

/// No blade grows under a footway: `slabs` are (middle, direction, half size). One metre further on all sides, because density blends between the grid points.
pub fn under_flags(g: &mut Ground, slabs: &[(Vec2, Vec2, Vec2)]) { for (m, u, e) in slabs { let r = e.length() + 1.0; let q = |v: f32| (v + WORLD_HALF).clamp(0.0, NV as f32 - 1.0) as usize; for j in q(m.y - r)..=q((m.y + r).ceil()) { for i in q(m.x - r)..=q((m.x + r).ceil()) { let d = vec2(i as f32 - WORLD_HALF, j as f32 - WORLD_HALF) - *m; if d.dot(*u).abs() < e.x + 1.0 && d.dot(u.perp()).abs() < e.y + 1.0 { g.t.tint[j * NV + i][3] = 0 } } } } }

/// Where people and roots wear the grass: along walls and under trees it is short and thin, with bare soil at the foot. `trees`: (trunk, radius of the worn ring).
pub fn worn(g: &mut Ground, walls: &[(Vec2, Vec2)], trees: &[(Vec2, f32)]) {
    let road = &g.road; let t = &mut g.t; let mut at = |lo: Vec2, hi: Vec2, d: &dyn Fn(Vec2) -> f32, bare: f32, r: f32, thin: f32| { let q = |v: f32| (v + WORLD_HALF).clamp(0.0, NV as f32 - 1.0) as usize;
        for j in q(lo.y)..=q(hi.y.ceil()) { for i in q(lo.x)..=q(hi.x.ceil()) { let k = j * NV + i; let p = vec2(i as f32 - WORLD_HALF, j as f32 - WORLD_HALF); let e = d(p); if !(0.0..r).contains(&e) || road[k] > 100 { continue } let n = gn(p / 1.9, 881); let (a, b) = (&mut t.splat_a[k], &mut t.splat_b[k]); if (a[0] as u32 + a[1] as u32) < 90 { continue }
            let w = bare * (1.0 - smoothstep(0.0, r * 0.62, e + 0.35 * r * n)); if w > 0.02 { for z in a.iter_mut().chain(b.iter_mut()) { *z = (*z as f32 * (1.0 - w)) as u8 } a[2] = a[2].saturating_add((w * 255.0) as u8) }
            let g = &mut t.tint[k][3]; *g = (*g as f32 * lerp(thin, 1.0, smoothstep(r * 0.25, r, e + 0.25 * r * n))) as u8 } } };
    for (lo, hi) in walls { let (lo, hi) = (*lo, *hi); at(lo - 5.0, hi + 5.0, &|p| (lo - p).max(p - hi).max(Vec2::ZERO).length(), 0.55, 4.0, 0.10) }
    for (c, r) in trees { let c = *c; at(c - *r, c + *r, &|p| p.distance(c), 0.50, *r, 0.05) }
}

/// Tilled soil under standing crops, then the looks a region asks for.
fn dressed(plan: &Plan, cells: &[Cell], sd: u32, a: &mut [[u8; 4]], b: &mut [[u8; 4]], t: &mut [[u8; 4]]) {
    let span = |lo: Vec2, hi: Vec2| { let q = |v: f32| (v + WORLD_HALF).clamp(0.0, NV as f32 - 1.0) as usize; (q(lo.x), q(hi.x.ceil()), q(lo.y), q(hi.y.ceil())) };
    for f in &plan.crops { if f.poly.len() < 3 || matches!(f.kind, Crop::Reed | Crop::Poppy) { continue } let (lo, hi) = f.bounds(); let (x0, x1, y0, y1) = span(lo - 2.0, hi + 2.0);
        let col = match f.kind { Crop::Maize | Crop::Maze | Crop::Sunflower => vec3(0.92, 0.94, 0.78), Crop::Lavender => vec3(0.96, 0.88, 0.98), _ => vec3(1.30, 1.12, 0.74) };
        for j in y0..=y1 { for i in x0..=x1 { let k = j * NV + i; let p = vec2(i as f32, j as f32) - WORLD_HALF; let w = smoothstep(-0.7, 0.7, f.depth(p) + 0.5 * gn(p / 3.0, sd + 70)) * (1.0 - cells[k].road as f32 / 255.0); if w <= 0.0 { continue }
            for v in a[k].iter_mut().chain(&mut b[k]) { *v = (*v as f32 * (1.0 - w)) as u8 } b[k][3] = b[k][3].saturating_add((w * 255.0) as u8); for (c, m) in col.to_array().into_iter().enumerate() { t[k][c] = lerp(t[k][c] as f32, 128.0 * m, w).clamp(40.0, 230.0) as u8 } t[k][3] = (t[k][3] as f32 * (1.0 - w)) as u8 } } }
    for l in &plan.looks { let m = l.fade.max(0.5); let (x0, x1, y0, y1) = span(l.lo - m, l.hi + m); for j in y0..=y1 { for i in x0..=x1 { let k = j * NV + i; let p = vec2(i as f32, j as f32) - WORLD_HALF; let d = (l.lo - p).max(p - l.hi).max(Vec2::ZERO).length(); let w = 1.0 - smoothstep(0.0, m, d * (1.0 + 0.5 * gn(p / 9.0, sd + 71))); if w <= 0.0 { continue }
        for c in 0..3 { t[k][c] = (t[k][c] as f32 * lerp(1.0, l.tint[c], w)).clamp(40.0, 230.0) as u8 } t[k][3] = (t[k][3] as f32 * lerp(1.0, l.grass, w)).clamp(0.0, 255.0) as u8 } } }
}
/// Tint of grass along the patch scale 0 (straw) .. 1 (cool). Solved from engine captures of 23 Dec 16:04, where a tint near (1.10, 1.02, 0.86) gave L* 74-83, hue 121-127.
const GRASS_HUES: [[f32; 3]; 5] = [[1.16, 0.71, 0.50], [1.04, 0.70, 0.46], [0.90, 0.69, 0.46], [0.68, 0.68, 0.52], [0.54, 0.65, 0.78]];
fn grass_hue(s: f32) -> Vec3 { let x = saturate(s) * 4.0; let i = (x as usize).min(3); Vec3::from(GRASS_HUES[i]).lerp(Vec3::from(GRASS_HUES[i + 1]), smoothstep(0.0, 1.0, x - i as f32)) }
/// Tint of the dirt layer where the ground is frozen, and of the snow layer where feet and wheels have been.
/// Tint of bare rock in the lowlands, and in pine country and snow. The rock layer is a cool grey by itself and the sky colours its shaded side, so both take blue away.
const ROCK_HOME: Vec3 = vec3(0.97, 0.985, 0.79);
const ROCK_HIGH: Vec3 = vec3(0.86, 0.92, 0.78);
/// How much of the ground at a vertex the eye takes for rock. The shader (terrain.metal) draws rock on every wall from 55 degrees on, whatever this map says, and
/// between other layers the high spots of the rock win early; there it kept the tint of the grass and stood violet in the shade (BASICS 122).
fn rock_seen(share: f32, slope: f32) -> f32 { let steep = 1.0 - 1.0 / (1.0 + slope * slope).sqrt(); let early = 1.3 + (ROCK_EARLY - 1.3) * smoothstep(0.05, 0.16, steep); /* on a gentle slope it bleached the grass in streaks */ saturate(share * early).max(if ROCK_EARLY > 1.3 { smoothstep(0.38, 0.52, steep) } else { 0.0 }) }
/// Off: 1.3.
const ROCK_EARLY: f32 = 2.4;
const FROZEN_EARTH: Vec3 = vec3(0.58, 0.62, 0.86);
const SLUSH: Vec3 = vec3(0.76, 0.79, 0.84);
/// Ground layers, macro tint and grass density at a vertex.
fn material(i: usize, j: usize, hf: &HeightField, c: &Cell, under: bool, water: &[WaterBody], lines: &[crate::plan::Snowline], sd: u32) -> ([u8; 4], [u8; 4], [u8; 4]) {
    let p = vec2(i as f32 - WORLD_HALF, j as f32 - WORLD_HALF); let h = hf.h[j * NV + i]; if h < -6.0 { let s = 0.5 + 0.5 * gn(p / 30.0, 61); let r = (smoothstep(0.62, 0.8, s) * 160.0) as u8; return ([0, 0, 0, 255 - r], [r, 0, 0, 0], [118, 124, 128, 0]) }
    let (x, z) = (i as i32, j as i32); let g = vec2(hf.at(x + 1, z) - hf.at(x - 1, z), hf.at(x, z + 1) - hf.at(x, z - 1)) * 0.5; let sl = g.length(); let curv = hf.at(x + 3, z) + hf.at(x - 3, z) + hf.at(x, z + 3) + hf.at(x, z - 3) - 4.0 * h;
    let b = biome_with(lines, p, h); let n1 = gfb(p / 22.0, 3, sd + 62); let n2 = gn(p / 6.0, sd + 63); let mut w = [0.0f32; 8]; let mut rest = 1.0f32; let mut put = |w: &mut [f32; 8], k: usize, x: f32| { let x = saturate(x) * rest; w[k] += x; rest -= x };
    let alt = 0.24 * smoothstep(45.0, 85.0, h); let n3 = gn(p / 2.4, sd + 68); /* a bank made for a town or a road shows earth, never bare rock: full earth from 35 degrees, its edge torn */ let made = (1.0 - smoothstep(HIGH - 6.0, HIGH + 6.0, h)) * smoothstep(0.15, 0.4, c.made as f32 / 255.0) * (1.0 - (c.rock as f32 / 80.0).min(1.0)); let bank = made * smoothstep(0.64, 0.80, sl + 0.10 * n2 + 0.10 * n3);
    let rock = (1.0 - made) * smoothstep(0.80 - alt, 1.02 - alt, sl + 0.13 * n2 + 0.09 * n3 + 0.05 * n1).max(if c.rock > 200 { (c.rock - 200) as f32 / 55.0 } else { c.rock as f32 / 200.0 * smoothstep(0.1, 0.5, sl + 0.25 + 0.2 * n2) }); let wat = water.iter().find(|w| (p - w.center).abs().cmple(w.half).all()).map_or(h, |w| h - w.level);
    put(&mut w, 5, b.snow * (1.0 - smoothstep(0.72, 1.02, sl + 0.15 * n2 + 0.06 * n3)) + smoothstep(100.0, 112.0, h) * (1.0 - smoothstep(0.85, 1.28, sl + 0.2 * n2 + 0.06 * n3))); put(&mut w, 4, rock); put(&mut w, 2, bank);
    let sandy = if c.coast < 170.0 { 1.0 - smoothstep(1.9, 3.1, h + 0.55 * n1 + 0.3 * n2 + 0.02 * (c.coast - 20.0).max(0.0) + 3.0 * b.wet) } else { 0.0 }; let rim = 1.0 - smoothstep(0.12, 0.75, wat + 0.25 * n2); put(&mut w, 3, sandy.max(rim * if b.wet > 0.3 { 0.25 } else { 1.0 }).max(c.cov[5] as f32 / 255.0));
    if b.wet > 0.0 { put(&mut w, 2, b.wet * (1.0 - smoothstep(0.1, 0.9, h + 0.3 * n2)) * 0.9) }
    let forest = b.pine.max(b.broad).max(b.autumn); put(&mut w, 2, 0.62 * forest * smoothstep(-0.12, 0.42, n1) * (1.0 - b.meadow * 0.5) + smoothstep(0.7, 2.6, curv) * 0.45 + smoothstep(0.50, 0.95, sl + 0.12 * n3) * 0.75 * (0.62 + 0.8 * n2 + 0.5 * n3).max(0.0)); put(&mut w, 1, (0.72 * b.meadow * smoothstep(-0.42, 0.30, n1) + 0.35 * b.farm * smoothstep(0.0, 0.5, n1) + 0.4 * smoothstep(0.18, 0.5, gfb(p / 60.0, 2, sd + 64)) + 0.5 * b.wet * smoothstep(-0.2, 0.4, n1) + 0.35 * (1.0 - smoothstep(3.0, 7.0, h)) * (1.0 - smoothstep(60.0, 140.0, c.coast))) * (1.0 - 0.6 * forest)); put(&mut w, 0, 1.0);
    let (mut hard, mut lawn, mut stone) = (0.0f32, 0.0f32, 0.0f32); for (k, v) in c.cov[..5].iter().enumerate() { if *v == 0 { continue } let mut r = *v as f32 / 255.0; /* quarry dust lies on the benches, not on the walls */ if k == 0 && c.rock > 200 { r *= 1.0 - smoothstep(0.30, 0.65, sl) } for x in &mut w { *x *= 1.0 - r } match k { 0 => w[2] += r, 1 => { w[2] += r; stone += r } 2 => { w[6] += r; if c.cov[1] as u16 + c.cov[2] as u16 > 256 { stone *= 1.0 - r } /* gravel under worn tar */ } 3 => w[7] += r, _ => { w[0] += r; lawn = r } } if k < 4 { hard += r } }
    // where snow lies, a yard or a track is trodden snow: grey slush, and in spots the frozen earth looks through
    let frost = smoothstep(0.25, 0.60, b.snow) * (c.cov[0].max(c.cov[1]) as f32 / 255.0); let earth = smoothstep(0.30, 0.62, 0.55 * n2 + 0.60 * n3); let slush = w[2] * frost * (1.0 - 0.9 * earth); w[2] -= slush; w[5] += slush;
    let cold = (b.snow * (1.0 - hard)).min(1.0); let mut gr = (w[0] + 0.85 * w[1]) * (1.0 - 0.35 * lawn) * (1.0 - 0.55 * forest * (1.0 - lawn)); if c.road > 8 || c.cov[3] > 60 || c.cov[1] > 60 || c.cov[2] > 60 || under || wat < 0.05 || h < 0.05 || w[3] > 0.45 || w[4] > 0.45 || cold > 0.5 || w[5] > 0.4 { gr = 0.0 } else { gr *= smoothstep(0.25, 0.7, w[0] + w[1]) * c.verge as f32 / 255.0 }
    // macro tint after the art bible's biome table, relative to the home-meadow grass
    let mut t = Vec3::ONE; let mix = |t: Vec3, k: f32, c: [f32; 3]| t.lerp(t * Vec3::from(c), k); t = mix(t, b.pine, [0.86, 0.90, 1.16]); t = mix(t, b.broad * (1.0 - b.pine), [0.92, 0.94, 0.98]); t = mix(t, b.meadow, [1.10, 1.02, 0.86]); t = mix(t, b.autumn, [1.24, 0.95, 0.78]); t = mix(t, b.wet, [0.92, 0.95, 0.88]); t = mix(t, b.farm, [1.06, 1.0, 0.90]); t = mix(t, w[5].min(1.0), [0.98, 1.0, 1.03]);
    // grass has its own scale: broad patches of hue from straw to cool, all near one lightness (sunlit L* 64-69 in the engine, see docs/ORDERS.md row 5)
    let g_share = saturate(w[0] + w[1]); if g_share > 0.0 { let s = 0.46 + 0.62 * gfb(p / 190.0, 2, sd + 66) + 0.30 * gfb(p / 48.0, 2, sd + 67) - 0.20 * b.meadow - 0.30 * b.autumn - 0.16 * b.farm + 0.26 * b.pine + 0.14 * b.broad + 0.10 * b.wet; t = t.lerp(grass_hue(s), g_share) }
    t = t.lerp(ROCK_HOME.lerp(ROCK_HIGH, b.pine.max(b.snow).min(1.0)), rock_seen(w[4], sl));
    // roads and yards keep their own colour whatever the biome: the pine tint turned asphalt violet
    t = t.lerp(vec3(1.04, 1.0, 0.92), 0.85 * hard.min(1.0)).lerp(vec3(1.10, 1.0, 0.84), saturate(w[6] * 2.0));
    // gravel is the dirt layer in stone grey: mixed with the tar layer it showed dark stains that looked like scraps of road
    t = t.lerp(vec3(0.80, 0.93, 1.42), 0.6 * stone.min(1.0));
    if frost > 0.0 { t = t.lerp(FROZEN_EARTH, frost).lerp(SLUSH * (1.0 + 0.10 * n3), slush.min(1.0)) }
    if wat < 0.35 && h > -6.0 { t *= lerp(0.80, 1.0, smoothstep(-0.2, 0.35, wat)) } t *= 1.0 + 0.075 * gfb(p / 75.0, 3, sd + 65) + 0.045 * n2 - 0.05 * smoothstep(0.2, 2.0, curv) + 0.04 * smoothstep(0.2, 2.0, -curv);
    let q = |x: f32| (x * 255.0 + 0.5).clamp(0.0, 255.0) as u8; let s: f32 = 1.0 / w.iter().sum::<f32>().max(1e-3); for x in &mut w { *x *= s } let u = |x: f32| (x * 128.0).clamp(40.0, 230.0) as u8; ([q(w[0]), q(w[1]), q(w[2]), q(w[3])], [q(w[4]), q(w[5]), q(w[6]), q(w[7])], [u(t.x), u(t.y), u(t.z), q(gr)])
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A bank stands up and a trench goes down by what was asked for, both taper out, and a road or a house keeps its ground.
    #[test] fn forms_shape_the_ground() { let base = |f: bool| { let mut p = Plan { pads: vec![pad(0., 0., 150., 150., 20., 20.)], ..Default::default() }; p.roads = vec![Road { pts: vec![vec2(-100., 40.), vec2(100., 40.)], half: 3.0, cover: Cover::Gravel, pins: vec![], bridges: vec![], street: true, name: "t".into() }]; if f { p.form(&[(-60., 0.), (60., 0.)], 1.5, 2.5, 4.0, 0.0); p.form(&[(-60., -30.), (0., -40.), (60., -30.)], 1.0, -1.8, 1.5, 1.0); p.form(&[(0., 20.), (0., 60.)], 2.0, 3.0, 4.0, 0.0) } build(7, &p) };
        let (a, b) = (base(false), base(true)); let d = |x: f32, z: f32| b.h(vec2(x, z)) - a.h(vec2(x, z)); assert!((d(0., 0.) - 2.5).abs() < 0.05, "crest {}", d(0., 0.)); assert!(d(0., 9.).abs() < 0.05); assert!((d(0., -40.) + 1.8).abs() < 0.2, "trench {}", d(0., -40.)); assert!(d(-62., 0.).abs() < 0.05 && d(30., 40.).abs() < 0.02); assert!(d(0., 40.).abs() < 0.05, "road {}", d(0., 40.)); assert!(d(0., 29.) > 2.0, "beside the road {}", d(0., 29.)); }
    /// A bank with a step: raised on the left, dug out on the right, as the shelters of the plain need it.
    #[test] fn one_sided_forms() { let base = |f: bool| { let mut p = Plan { pads: vec![pad(0., 0., 150., 150., 20., 20.)], ..Default::default() }; if f { p.form_profile(&[(0., 40.), (0., -40.)], &[(-10., 0.), (-3., 0.82), (-1.45, 0.82), (-1.35, -0.68), (2., -0.68), (8., 0.)], 4.0, 0.0) } build(7, &p) };
        let (a, b) = (base(false), base(true)); let d = |x: f32, z: f32| b.h(vec2(x, z)) - a.h(vec2(x, z)); for (x, y) in [(-11., 0.), (-3., 0.82), (-2., 0.82), (-1., -0.68), (0., -0.68), (2., -0.68), (5., -0.34), (9., 0.)] { assert!((d(x, 0.) - y).abs() < 0.03, "at {x}: {} instead of {y}", d(x, 0.)) } assert!(d(-2., 41.).abs() < 0.01 && d(-2., 38.) < 0.6 && d(-2., 35.) > 0.8); }
    fn pad(x: f32, z: f32, hx: f32, hz: f32, y: f32, blend: f32) -> Pad { Pad { c: vec2(x, z), half: vec2(hx, hz), y, blend } }
    fn plan() -> Plan { let mut p = Plan { river: vec![(vec2(-95., -292.), 13.), (vec2(-95., -110.), 15.), (vec2(-70., 90.), 17.), (vec2(110., 385.), 25.), (vec2(210., 800.), 95.)], ..Default::default() };
        p.pads = vec![pad(300., 0., 60., 40., 16., 30.), pad(330., 10., 15., 15., 20., 3.), pad(420., 0., 60., 40., 12., 20.), pad(600., 725., 70., 25., 3.9, 2.0), pad(-330., -520., 60., 45., 92., 40.), pad(101.5, 100.5, 7.25, 9.75, 14., 0.0)];
        p.lakes = vec![Lake { c: vec2(-95., -400.), r: vec2(62., 92.), level: 20.6, depth: 9.0 }, Lake { c: vec2(-585., -335.), r: vec2(34., 26.), level: 60.4, depth: 5.0 }]; p.dam = Some(Dam { x0: -165., x1: -25., z: -300., crest: 23.9 });
        p.roads = vec![Road { pts: vec![vec2(200., 0.), vec2(100., -40.), vec2(-55., -20.), vec2(-135., -20.), vec2(-260., 40.)], half: 3.4, cover: Cover::Asphalt, pins: vec![], bridges: vec![(vec2(-55., -20.), vec2(-135., -20.), 14.)], street: false, name: "t".into() }]; p }
    #[test]
    fn authored_levels_hold() { let p = plan(); let g = build(3, &p); assert!(g.t.hf.h.iter().all(|h| h.is_finite()));
        for (k, a) in p.pads.iter().enumerate() { for z in (a.c.y - a.half.y).ceil() as i32..=(a.c.y + a.half.y).floor() as i32 { for x in (a.c.x - a.half.x).ceil() as i32..=(a.c.x + a.half.x).floor() as i32 { let q = vec2(x as f32, z as f32); if p.pads.iter().enumerate().any(|(o, b)| o != k && b.half.x * b.half.y <= a.half.x * a.half.y && (q - b.c).abs().cmple(b.half).all()) { continue } assert!((g.h(q) - a.y).abs() < 0.02, "pad {k} at {q}: {}", g.h(q)) } } }
        for w in &g.water { for i in 0..=200 { let t = i as f32 / 100.0 - 1.0; for e in [vec2(t, -1.), vec2(t, 1.), vec2(-1., t), vec2(1., t)] { assert!(g.h(w.center + e * w.half) > w.level + 0.3, "lake rim {e}") } } assert!(g.h(w.center) < w.level - 2.0) }
        for x in [-150, -120, -95, -60, -30] { assert!((g.h(vec2(x as f32, -305.)) - 23.9).abs() < 0.02 && (g.h(vec2(x as f32, -301.)) - 23.9).abs() < 0.02, "crest at {x}") } assert!(g.h(vec2(-95., -299.5)) < 0.0 && g.h(vec2(-95., -298.)) < 0.0);
        let b = &p.roads[0].bridges[0]; assert!((g.h(b.0) - 13.95).abs() < 0.02 && (g.h(b.1) - 13.95).abs() < 0.02 && g.h((b.0 + b.1) * 0.5) < 0.0);
        for (k, r) in g.road.iter().enumerate() { if *r > 100 { assert_eq!(g.t.tint[k][3], 0) } } }
    #[test]
    fn deterministic() { let p = plan(); let (a, b) = (build(5, &p), build(5, &p)); assert!(a.t.hf.h == b.t.hf.h && a.t.splat_a == b.t.splat_a && a.t.splat_b == b.t.splat_b && a.t.tint == b.t.tint && a.road == b.road) }
}
