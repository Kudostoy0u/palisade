//! The Broken Freighter of region `east`: lines of the hull, plating, decks, house, bow, masts and rust. What lies inside it is in `region_east_wreck_inside.rs`.
//!
//! She is one ship in ship coordinates: x across (+ east), y above the sea, s from the stern (0) to the stem (131). She stands in the world at
//! z = s - 116. Every part takes its own stretch of s and has its origin at (0, sea level, middle of the stretch): place it with `Y::Abs(0.0)` and yaw 0.
//! The bow half is pitched and heeled about s = 72 inside the mesh, colliders included, so walkable floors there slope by about 6 degrees.
use super::*;

const KEEL: f32 = -3.5; pub(super) const HOLD: f32 = 0.9; pub(super) const TWEEN: f32 = 4.4; const MAIN: f32 = 7.9; const FORE: f32 = 10.4; const BEAM: f32 = 8.5;
/// Stem and stern outlines: where the plating ends at height y.
fn stem(y: f32) -> f32 { lerp(121.0, 131.0, ((y - KEEL) / 15.5).clamp(0.0, 1.2).powf(0.8)) }
fn tail(y: f32) -> f32 { lerp(9.0, 0.0, ((y - KEEL) / 7.5).clamp(0.0, 1.0)) }
/// Half breadth of the hull.
pub(super) fn half(s: f32, y: f32) -> f32 {
    let v = ((y - KEEL) / 12.5).clamp(0.0, 1.2); let q = ((stem(y) - s) / 26.0).clamp(0.0, 1.0); let bow = 1.0 - (1.0 - q).powf(lerp(1.7, 2.7, v));
    let q = ((s - tail(y)) / 12.0).clamp(0.0, 1.0); let aft = 1.0 - (1.0 - q).powf(2.4); let bilge = lerp(0.82, 1.0, ((y - KEEL) / 2.0).clamp(0.0, 1.0)); BEAM * bow * aft * bilge }
/// Top of the bulwark: main deck, then the raised forecastle climbing to the stem.
fn rail(s: f32) -> f32 { if s < 104.0 { 9.0 } else { 11.5 + 1.3 * ((s - 104.0) / 26.0).clamp(0.0, 1.0).powi(2) } }
/// Break in the plating: zigzag offset along s at height y, `k` = which half.
fn jag(y: f32, k: f32) -> f32 { let t = [0.4f32, -1.7, 0.9, -0.6, -2.4, 1.1, -1.0, 0.6, -2.0, 0.2]; let q = ((y - KEEL) / 1.45 + k).clamp(0.0, 8.99); let i = q as usize; lerp(t[i], t[i + 1], q - i as f32) }
fn bow_frame(c: f32) -> Mat4 { t(0.0, 0.0, 72.0 - c) * rz(-5f32.to_radians()) * rx(-3.5f32.to_radians()) * t(0.0, 0.0, -72.0) }
/// Where fore hold and bow meet, and the bow's step: both sides of the joint need the same rows.
const BOW_AT: f32 = 101.0; const BOW_STEP: f32 = 0.95;
/// Side plating of a stretch of the ship, both sides, outside and lining, with its colliders. `holes` = (s0, s1, y0, y1, side), side -1 west, +1 east, 0 both.
/// `torn`: s of a broken end; there the plating follows `jag`.
struct Side<'a> { a: f32, b: f32, holes: &'a [(f32, f32, f32, f32, i32)], torn: Option<f32>, step: f32 }
impl Side<'_> {
    fn at(&self, s: f32, y: f32) -> f32 { // the last metres follow the slope of stem and stern, a torn end its zigzag
        let mut q = s; if self.b > 130.0 && s > 115.5 { q = lerp(115.5, stem(y) - 0.02, (s - 115.5) / (self.b - 115.5)) } if self.a < 1.0 && s < 13.0 { q = lerp(tail(y) + 0.02, 13.0, s / 13.0) }
        if let Some(e) = self.torn { let d = (s - e).abs(); if d < 5.0 { q += jag(y, (e == 72.0) as i32 as f32) * (1.0 - d / 5.0) } } q }
    fn draw(&self, k: &mut K) {
        k.jit = 0.0; let ms: Vec<f32> = self.holes.iter().flat_map(|h| [h.0, h.1]).chain([104.0]).collect(); let mut my: Vec<f32> = self.holes.iter().flat_map(|h| [h.2, h.3]).collect(); let lod = k.lod; let st = self.step * [1.0, 2.6, 6.5][lod as usize];
        // two meshes meet at s 101: the fore hold takes the bow's rows (its door and its step), else a slit opens where the bilge bends
        let sy = if self.b == BOW_AT { my.extend([HOLD, 4.0]); BOW_STEP * st / self.step } else { st };
        let runs: Vec<f32> = RUNS.iter().copied().filter(|r| lod == 0 && *r > self.a + 0.6 && *r < self.b - 0.6).collect(); let us = cuts(self.a, self.b, st, &ms.iter().copied().chain(runs.iter().flat_map(|r| [r - 0.3, *r, r + 0.3])).collect::<Vec<_>>()); let ui = cuts(self.a, self.b, st * 2.0, &ms); /* the lining needs fewer rows than the plating */ let hole = |sd: i32| -> Vec<Hole> { self.holes.iter().filter(|h| h.4 == 0 || h.4 == sd).map(|h| (h.0, h.1, h.2, h.3)).collect() };
        for sd in [-1i32, 1] { let hs = hole(sd); let sg = sd as f32; let out = |p: Vec3| vec3(p.x.signum(), 0.0, if p.z > 116.0 { 0.35 } else if p.z < 8.0 { -0.6 } else { 0.0 });
            // painted belts: bottom paint, boot line, topsides
            for (y0, y1, p) in [(KEEL, 1.1, PINK), (1.1, 1.9, BOOT), (1.9, 99.0, HULL)] { let top = |s: f32| rail(s).min(y1); let ys: Vec<f32> = if y1 > 50.0 { cuts(y0, 9.0, sy * 0.9, &my).into_iter().chain([99.0]).collect() } else { cuts(y0, y1, sy, &my) };
                // above the deck line one more row follows the bulwark
                let f = |o: f32| move |s: f32, v: f32| { let y = if v > 50.0 { top(s) + 0.0 } else { v.min(top(s)) }; let q = self.at(s, y); vec3(sg * (half(q, y) - o - if o == 0.0 { dent(sg, q, y) } else { 0.0 }).max(0.02), y, q) }; let cut = |s: f32, v: f32| inside(&hs, s, v.min(9.5));
                let mut m = face(sheet(&us, &ys, cut, f(0.0)), out).smooth_normals(50.0).uv_box();
                for v in &mut m.verts { let q = v.p(); if q.y < 8.0 && [29.0, BOW_AT].iter().any(|e| (q.z - e).abs() < 0.001) { let w = |s: f32, y: f32| half(s, y) - dent(sg, s, y); let e = 0.2; v.set_n(vec3(sg, -(w(q.z, q.y + e) - w(q.z, q.y - e)) / (2.0 * e), -(w(q.z + e, q.y) - w(q.z - e, q.y)) / (2.0 * e)).normalize()) } }
                k.raw(weather(m, p));
                if lod < 2 { let m = face(sheet(if lod == 0 && self.torn.is_none() { &ui } else { &us }, &ys, cut, f(0.17)), |p| -out(p)).smooth_normals(50.0).uv_box(); k.put(m, if y0 < 0.0 { LINING.k(0.72) } else { LINING }) } }
            // laps of the plating and frames of the doors, seen near
            if lod == 0 { for y in [3.2f32, 5.0, 6.8] { let ys = [y - 0.07, y + 0.07]; let m = sheet(&us, &ys, |s, _| inside(&hs, s, y), |s, v| { let q = self.at(s, v); vec3(sg * (half(q, v) - dent(sg, q, v) + 0.035), v, q) }); k.put(face(m, out).smooth_normals(50.0).uv_box(), HULL.k(0.9)) } }
            if lod < 2 { // cap of the bulwark, ribs inside
                for w in us.windows(2) { let e = |s: f32| { let y = rail(s); let q = self.at(s, y); vec3(sg * (half(q, y) - 0.08), y + 0.05, q) }; if inside(&hs, (w[0] + w[1]) * 0.5, 8.7) || (w[1] - w[0]) < 0.01 { continue } k.beam(e(w[0]), e(w[1]), 0.34, 0.12, 0.0, BOOT) } }
            for h in &hs { if lod > 1 { continue } let e = |s: f32, y: f32| vec3(sg * (half(s, y) - 0.08), y, s); for (a, b) in [(e(h.0, h.2), e(h.0, h.3)), (e(h.1, h.2), e(h.1, h.3)), (e(h.0, h.3), e(h.1, h.3)), (e(h.0, h.2), e(h.1, h.2))] { k.beam(a, b, 0.3, 0.16, 0.0, BOOT.k(0.9)) } } }
        self.ribs(k);
        // stern post: closes the plating where both sides meet
        if self.a < 1.0 && lod < 2 { let e = |y: f32| vec3(0.0, y, tail(y) + 0.02); for (y0, y1, p) in [(KEEL, -1.2, PINK), (-1.2, 1.1, PINK), (1.1, 1.9, BOOT), (1.9, 4.0, HULL), (4.0, 9.0, HULL)] { k.beam(e(y0), e(y1 + 0.04), 0.2, 0.2, 0.0, p.k(0.94)) } }
        // colliders: straight boxes between breakpoints, in height bands
        if lod > 0 { return } for sd in [-1i32, 1] { let hs = hole(sd); let sg = sd as f32; let ss = cuts(self.a.max(2.0), self.b.min(128.0), if self.b > 104.0 || self.a < 13.0 { 3.2 } else { 7.5 }, &ms);
            for w in ss.windows(2) { let (a, b) = (w[0], w[1]); let mid = (a + b) * 0.5; let col: Vec<Hole> = hs.iter().filter(|h| mid > h.0 && mid < h.1).copied().collect(); let curved = b > 95.0 || a < 14.0; let mut ys: Vec<f32> = col.iter().flat_map(|h| [h.2, h.3]).collect(); if curved { ys.extend([0.6, TWEEN - 0.2, MAIN - 0.2]) } let ys = cuts(KEEL, rail(a).min(rail(b)), 99.0, &ys);
                for y in ys.windows(2) { let ym = (y[0] + y[1]) * 0.5; if inside(&col, mid, ym) { continue } let p = |s: f32| vec3(sg * (half(s, ym) - 0.1).max(0.1), ym, s); if self.torn.is_some_and(|e| (e - mid).abs() < 1.0) { continue }
                    let (p0, p1) = (p(a), p(b)); let d = p1 - p0; k.sbr((p0 + p1) * 0.5, vec3(0.26, y[1] - y[0], d.length() + 0.12), Quat::from_rotation_y(d.x.atan2(d.z))) } } }
    }
    fn ribs(&self, k: &mut K) { if k.lod > 0 { return } let n = ((self.b - self.a) / 2.4) as i32; for i in 1..n { let s = self.a + i as f32 * 2.4; if s > 116.0 || s < 12.0 { continue } for sg in [-1.0f32, 1.0] { let sd = sg as i32; if self.holes.iter().any(|h| (h.4 == 0 || h.4 == sd) && s > h.0 - 0.15 && s < h.1 + 0.15) { continue }
        for (a, b) in [(HOLD, TWEEN - 0.3), (TWEEN, MAIN - 0.3)] { let e = |y: f32| vec3(sg * (half(s, y) - 0.28), y, s); k.beam(e(a), e(b), 0.12, 0.24, 0.0, LINING.k(0.86)) } } } }
}
/// Where rust runs down the topsides (s): under scuppers and hawse pipes. The plating gets extra columns of vertices there.
/// Dents in the topsides, (side, s, y, radius, depth): the reef on the west bow, the quay on the east one.
fn dent(sg: f32, s: f32, y: f32) -> f32 { [(-1.0f32, 107.0f32, 4.2f32, 2.0f32, 0.24f32), (-1.0, 112.6, 2.9, 1.7, 0.2), (1.0, 105.4, 5.4, 1.9, 0.2), (1.0, 117.6, 3.6, 1.8, 0.18), (-1.0, 92.0, 4.0, 2.1, 0.22), (1.0, 86.0, 3.6, 1.9, 0.2), (1.0, 44.0, 4.4, 2.2, 0.22), (-1.0, 38.0, 3.4, 1.9, 0.2)].iter().filter(|d| d.0 == sg).map(|d| d.4 * (-(((s - d.1) / d.3).powi(2) + ((y - d.2) / d.3).powi(2)) * 2.0).exp()).sum() }
/// Streaks of rust that run down from a scupper or the anchor. Strips lying on the plating, so they cost the hull no extra rows.
fn streaks(k: &mut K, runs: &[(f32, f32, f32, f32, f32)]) { if k.lod > 1 { return } let on = |sg: f32, s: f32, y: f32, o: f32| { let s = if s < 13.0 { lerp(tail(y) + 0.02, 13.0, s / 13.0) } else { s }; vec3(sg * (half(s, y) - dent(sg, s, y) + o), y, s) }; let hull = [HULL.c[0], HULL.c[1], HULL.c[2]].map(|c| c as f32);
    for (sg, s0, top, len, w) in runs { let n = if k.lod == 0 { 5 } else { 2 }; let m = face(sheet(&[-1.0, 0.0, 1.0], &lin(0.0, 1.0, n), |_, _| false, |u, v| on(*sg, s0 + u * w * (1.0 - 0.72 * v) + 0.05 * (v * 6.0 + s0).sin(), top - v * len, if u == 0.0 { 0.055 } else { 0.03 })), |p| vec3(p.x, 0.0, 0.0)).smooth_normals(60.0).uv_box();
        k.raw(m.paint(HULL.m, HULL.c).map(|v| { let q = v.p(); let f = ((top - q.y) / len).clamp(0.0, 1.0); let r = [172.0f32, 98.0, 58.0]; for i in 0..3 { v.col[i] = lerp(r[i], hull[i] * 0.94, f.powf(0.8)) as u8 } })) } }
/// How far the weed hangs down at `s`: a beard of a hand's breadth at the stern, more than a metre at the bow, thick and thin places in between.
fn long(s: f32, sg: f32) -> f32 { lerp(0.26, 1.45, (s / 118.0).clamp(0.0, 1.0).powf(1.4)) * (0.35 + 1.25 * spots(s * 0.33 + 40.0, sg * 9.0 + 20.0, 61)) }
/// Weed at the old water line, s `a`..`b`: a mat that frays out at its lower edge and tufts that hang from it, long at the bow and a thin beard at the stern.
/// `torn` = the broken end, whose zigzag the weed follows; `doors` = (s0, s1, side) stay free. Transparent cards on the plating, no colliders.
pub(super) fn weed(k: &mut K, a: f32, b: f32, torn: Option<f32>, doors: &[(f32, f32, f32)]) { if k.lod > 1 { return }
    let on = |sg: f32, s: f32, y: f32, o: f32| { let mut q = if s < 13.0 { lerp(tail(y) + 0.02, 13.0, s / 13.0) } else { s }; if let Some(e) = torn { let d = (s - e).abs(); if d < 5.0 { q += jag(y, (e == 72.0) as i32 as f32) * (1.0 - d / 5.0) } } vec3(sg * (half(q, y) - dent(sg, q, y) + o), y, q) };
    let root = |s: f32, sg: f32| 1.16 + 0.14 * spots(s * 0.5, sg * 5.0, 62);
    let free = |s: f32, sg: f32| !doors.iter().any(|d| d.2 == sg && s > d.0 - 0.25 && s < d.1 + 0.25); let green = |i: i32| [[122u8, 134, 84], [88, 112, 78], [138, 138, 82]][(hash2(i, 3, 63) * 2.99) as usize];
    for sg in [-1.0f32, 1.0] { let out = |p: Vec3| vec3(p.x, 0.0, 0.0); let step = if k.lod == 0 { 1.1 } else { 2.6 }; let ms: Vec<f32> = doors.iter().filter(|d| d.2 == sg).flat_map(|d| [d.0 - 0.25, d.1 + 0.25]).collect();
        let mut m = sheet(&cuts(a, b, step, &ms), &[0.0, 1.0], |s, _| !free(s, sg), |s, v| on(sg, s, root(s, sg) - v * (long(s, sg) * 0.7 + 0.16), 0.03)); for v in &mut m.verts { v.uv = [v.pos[2] * 0.5, 0.0] } let w = m.verts.len() / 2; for v in &mut m.verts[w..] { v.uv[1] = 1.0 }
        k.raw(face(m, out).smooth_normals(60.0).card_paint(Mat::EdgeLitter, [100, 132, 86], 0));
        let gap = if k.lod > 0 { 1.7 } else if a > 100.0 { 0.5 } else { 0.62 }; let n = ((b - a) / gap) as i32; for i in 0..n { let id = i + if sg > 0.0 { 500 } else { 0 }; let h = |c: i32| hash2(id, c, 64); let s = a + (i as f32 + 0.2 + 0.6 * h(1)) * gap; if !free(s - 0.4, sg) || !free(s + 0.4, sg) || h(2) > lerp(0.45, 1.0, s / 90.0) * (0.5 + spots(s * 0.33 + 40.0, sg * 9.0 + 20.0, 61)) { continue }
            let l = long(s, sg) * (0.5 + 0.95 * h(4) * h(4)) + 0.12; let w = (0.26 + 0.34 * l + 0.2 * h(8)) * if k.lod == 0 { 1.0 } else { 1.9 }; let y = root(s, sg) - 0.35 * l * h(5) + 0.05; let lean = 0.3 * l * (h(6) - 0.5); let c = green(id);
            let mut m = sheet(&[-0.5, 0.5], &[1.0, 0.0], |_, _| false, |u, v| on(sg, s + u * w + lean * (1.0 - v), y - (1.0 - v) * l, 0.05 + 0.07 * (1.0 - v) * h(7))); for (j, v) in m.verts.iter_mut().enumerate() { v.uv = [(j % 2) as f32, if j < 2 { 1.0 } else { 0.0 }] } k.raw(face(m, out).smooth_normals(60.0).card_paint(Mat::Fern, c, 0)) } } }
const RUNS: &[f32] = &[6.0, 21.5, 34.2, 47.3, 54.0, 78.4, 90.0, 97.5, 107.2, 116.4, 122.4];
/// Weather on the hull: slow drift of tone from plate to plate, weed at the water line, sand-scoured foot, rust runs. Painted here because it varies per vertex.
fn weather(m: MeshData, p: S) -> MeshData { m.paint(p.m, p.c).map(|v| { let q = v.p(); let sd = if q.x > 0.0 { 1 } else { 7 }; let h = hash2((q.z / 4.8).floor() as i32, (q.y / 1.8).floor() as i32 + sd * 40, 5); let mut t = Vec3::splat(0.955 + 0.075 * h);
    let weed = smoothstep(-0.4, 0.7, q.y) * (1.0 - smoothstep(1.15, 1.9, q.y)); t *= Vec3::ONE.lerp(vec3(0.62, 0.74, 0.62), weed * (0.45 + 0.4 * h)); let scour = 1.0 - smoothstep(-2.6, -0.6, q.y); t *= Vec3::ONE.lerp(vec3(1.10, 1.16, 1.12), scour);
    // below the old waterline: the shade behind the hanging weed, weed in dark patches, pale crusts of barnacles, darker and wetter towards the sand
    { let l = long(q.z, q.x.signum()) + 0.25; let w = smoothstep(1.0 - 1.3 * l, 1.0, q.y) * (1.0 - smoothstep(1.1, 1.16, q.y)); t *= Vec3::ONE.lerp(vec3(0.50, 0.68, 0.44), w * 0.85) } let low = 1.0 - smoothstep(0.7, 1.15, q.y); if low > 0.0 { let sp = sd as f32 * 31.0; let (n, m) = (spots(q.z * 0.55 + sp, q.y * 1.1, 91), spots(q.z * 1.3 + sp, q.y * 2.1, 92)); t *= Vec3::ONE.lerp(vec3(0.60, 0.72, 0.58), low * smoothstep(0.52, 0.80, n)); t *= Vec3::ONE.lerp(vec3(1.10, 1.34, 1.38), low * smoothstep(0.66, 0.86, m) * 0.8); t *= 1.0 - 0.22 * low * smoothstep(0.2, -2.2, q.y) }
    for (i, r) in RUNS.iter().enumerate() { let len = 2.6 + 3.4 * hash2(i as i32, sd, 11); let w = (1.0 - (q.z - r).abs() / 0.29).max(0.0) * smoothstep(8.9 - len, 8.6, q.y) * (0.5 + 0.4 * hash2(i as i32, sd, 12)); t *= Vec3::ONE.lerp(vec3(0.80, 0.56, 0.40), w) }
    for i in 0..3 { v.col[i] = (v.col[i] as f32 * t[i]).clamp(0.0, 255.0) as u8 } }) }
/// Rust that ran down a white wall from `p`, `w` wide, `len` long.
fn drip(k: &mut K, p: Vec3, out: Vec3, w: f32, len: f32) { let al = Vec3::Y.cross(out); let n = if k.lod == 0 { 4 } else { 1 }; let sd = p.x * 3.1 + p.z * 1.7; let m = sheet(&[-1.0, 0.0, 1.0], &lin(0.0, 1.0, n), |_, _| false, |u, v| p + al * (u * w * 0.5 * (1.0 - 0.6 * v) + 0.03 * (v * 5.0 + sd).sin()) - Vec3::Y * len * v + out * if u == 0.0 { 0.012 } else { 0.005 }); let m = face(m, |_| out).uv_box().paint(WHITE.m, WHITE.c);
    let w0 = WHITE.c.map(|c| c as f32); k.raw(m.map(|v| { let f = ((p.y - v.p().y) / len).clamp(0.0, 1.0); let e = ((v.p() - p).dot(al).abs() / (w * 0.5)).min(1.0); let g = (1.0 - f).powf(1.2) * (1.0 - 0.65 * e) * 0.85; let r = [168.0f32, 98.0, 60.0]; v.nrm = Vertex::new(Vec3::ZERO, out, Vec2::ZERO).nrm; for i in 0..3 { v.col[i] = lerp(w0[i], r[i], g) as u8 } })) }
/// Rust under the windows of the deckhouse, from the corners of the sills and from under the decks above.
fn house_rust(k: &mut K) { if k.lod > 1 { return } let (l1, l2, l3) = (MAIN, 11.4f32, 14.9f32); let aft = -Vec3::Z;
    for (x, y, z, w, l) in [(1.12f32, l1 + 1.0, 8.0f32, 0.20f32, 0.95f32), (1.86, l1 + 1.0, 8.0, 0.30, 0.80), (-1.30, l2 + 1.0, 9.0, 0.32, 0.92), (-0.52, l2 + 1.0, 9.0, 0.18, 0.7), (4.7, l1 + 3.2, 8.0, 0.26, 2.3), (-5.3, l1 + 3.2, 8.0, 0.34, 2.8), (3.6, l2 + 3.2, 9.0, 0.36, 2.6), (-4.2, l2 + 3.2, 9.0, 0.22, 1.7), (3.1, l3 + 2.95, 11.0, 0.3, 1.9), (-3.4, l3 + 2.95, 11.0, 0.22, 2.4)] { drip(k, vec3(x, y, z - 0.085), aft, w, l) }
    for sg in [-1.0f32, 1.0] { for (x, l, z0, n) in [(6.0f32, l1, 9.6f32, 5i32), (5.4, l2, 10.6, 4)] { for i in 0..n { let h = |q: u32| hash2(i, sg as i32 * 3 + n, q); if h(81) < 0.18 { continue } let z = z0 + i as f32 * 2.7 + if h(82) < 0.5 { 0.14 } else { 0.86 }; drip(k, vec3(sg * (x + 0.085), l + 1.0, z), Vec3::X * sg, 0.18 + 0.2 * h(83), 0.55 + 0.42 * h(84)) } } }
}
/// The davit on the west side whose boat is gone; whoever lives here now dries the washing on it.
fn davit(k: &mut K) { let hi = k.lod == 0; let (n, sg) = if hi { (9, 8) } else { (4, 5) }; let arm = |z: f32| move |t: f32| { let a = t * 1.75; let r = 1.15; if t < 0.001 { vec3(-7.55, MAIN, z) } else { vec3(-7.55 - r * (1.0 - a.cos()), MAIN + 2.0 + r * a.sin(), z) } };
    for (i, z) in [15.2f32, 20.4].into_iter().enumerate() { let f = arm(z); let pts: Vec<Vec3> = std::iter::once(vec3(-7.55, MAIN, z)).chain((1..=n).map(|q| f(q as f32 / n as f32))).collect(); k.tube(&pts, &[0.085, 0.08, 0.075, 0.07, 0.065], sg, BOOT); k.c(vec3(-7.55, MAIN + 0.16, z), 0.17, 0.13, 0.32, sg, 0.0, BOOT.k(0.85)); if hi { k.sb(vec3(-7.55, MAIN + 1.1, z), vec3(0.2, 2.2, 0.2)) } let e = f(1.0);
        // block and fall; one hook still hangs at boat height, the other ran out
        k.b(e - Vec3::Y * 0.16, vec3(0.1, 0.24, 0.16), 0.0, TIMBER); let len = [1.7f32, 4.6][i]; k.tube(&[e - Vec3::Y * 0.2, e + vec3(0.05, -len * 0.5, 0.05), e + vec3(0.0, -len, 0.0)], &[0.022], 4, ROPE); if hi { k.ring(e + vec3(0.0, -len - 0.08, 0.0), 0.08, 0.02, 8, INK) } k.b(vec3(-7.35, MAIN + 0.17, z + if i == 0 { 1.0 } else { -1.0 }), vec3(1.0, 0.34, 0.14), 0.0, TIMBER_D) }
    // the line and what hangs on it
    let (a, b) = (vec3(-7.55, MAIN + 1.95, 15.2), vec3(-7.55, MAIN + 1.95, 20.4)); let on = |t: f32| a.lerp(b, t) - Vec3::Y * 0.22 * 4.0 * t * (1.0 - t); k.tube(&lin(0.0, 1.0, if hi { 8 } else { 3 }).iter().map(|t| on(*t)).collect::<Vec<_>>(), &[0.012], 3, ROPE);
    for (i, (t, w, h, p)) in [(0.10f32, 0.62f32, 0.78f32, CORAL), (0.27, 0.95, 1.12, CREAM), (0.47, 0.55, 0.62, AMBER), (0.62, 0.34, 0.40, WHITE), (0.70, 0.34, 0.42, WHITE), (0.86, 0.78, 0.95, BOOT)].into_iter().enumerate() { let p = s(Mat::Fabric, (p.c[0] as u32) << 16 | (p.c[1] as u32) << 8 | p.c[2] as u32); let nv = if hi { 4 } else { 1 }; let m = sheet(&lin(-0.5, 0.5, if hi { 3 } else { 1 }), &lin(0.0, 1.0, nv), |_, _| false, |u, v| { let q = on(t + u * w / 5.2); let blow = 0.30 * v * v + 0.05 * (u * 9.0 + i as f32 * 2.0 + v * 3.0).sin() * v; vec3(q.x - blow, q.y - h * v * (1.0 - 0.04 * u * u), q.z + 0.03 * (v * 4.0 + i as f32).sin()) }); k.put(thin(face(m, |_| -Vec3::X).smooth_normals(80.0).uv_box(), 0.012), p) }
}
const HATCH_A: Hole = (38.0, 50.0, -3.5, 3.5);
const HATCH_F: Hole = (84.0, 97.0, -4.2, 4.2);
/// Stern: s 0..29. Engine hold, knock room (24..33, shared with the next part), side doors to the beach, decks.
pub(super) fn wreck_stern(k: &mut K) { stern_hull(k); k.at(t(-9.2, 6.32, -24.0) * ry(0.4636), gangway) }
fn stern_hull(k: &mut K) { let c = 14.5; k.at(t(0.0, 0.0, -c), |k| {
    Side { a: 0.0, b: 29.0, holes: &[(16.0, 19.0, HOLD, 3.7, -1), (0.8, 3.4, MAIN, 9.01, -1)], torn: None, step: 1.1 }.draw(k); let hw = |y: f32| move |s: f32| half(s, y) - 0.14;
    floor(k, HOLD, 7.0, 29.0, &[], 3.0, hw(HOLD), PLATE.k(0.5)); plates(k, HOLD, 7.0, 29.0, 2, 2); floor(k, TWEEN, 4.0, 29.0, &[(9.0, 14.0, -5.0, -3.4)], 3.0, hw(TWEEN), PLATE.k(1.05)); floor(k, MAIN, 1.6, 29.0, &[(12.0, 17.0, 3.4, 5.0)], 3.0, hw(MAIN), DECK);
    if k.lod == 0 { engine(k) } streaks(k, &[(-1.0, 2.1, 7.7, 3.4, 0.34), (-1.0, 8.4, 8.8, 4.2, 0.3), (-1.0, 13.6, 8.8, 3.0, 0.24), (-1.0, 21.0, 8.8, 4.6, 0.34), (1.0, 5.2, 8.8, 4.4, 0.34), (1.0, 11.0, 8.8, 2.8, 0.24), (1.0, 18.4, 8.8, 5.0, 0.32), (1.0, 25.0, 8.8, 3.4, 0.26)]); weed(k, 0.6, 29.0, None, &[(16.0, 19.0, -1.0)]);
    davit(k);
    if k.lod > 1 { return } stair(k, -4.2, 9.0, HOLD, 14.0, TWEEN); stair(k, 4.2, 12.0, TWEEN, 17.0, MAIN);
    // bulkhead between the engine hold and the knock room. The one on the deck above stands 2 m aside: with both in one line, or one in the middle of an 8 m map cell (z a multiple of 8, plus 4), the bots' long-range map loses the hold
    wall(k, (-8.3, 22.6), (8.3, 22.6), HOLD, 3.28, &[(11.4, 12.8, 0.0, 2.3)], 0.14, LINING.k(0.94)); wall(k, (-8.3, 26.0), (8.3, 26.0), TWEEN, 3.28, &[(3.4, 5.0, 0.0, 2.3)], 0.14, LINING);
}) }
/// Aft hold: s 29..58, broken off at the fore end.
pub(super) fn wreck_aft(k: &mut K) { let c = 43.5; k.at(t(0.0, 0.0, -c), |k| {
    Side { a: 29.0, b: 58.0, holes: &[(29.6, 32.0, HOLD, 3.6, 1)], torn: Some(58.0), step: 1.1 }.draw(k); let hw = |y: f32| move |s: f32| half(s, y) - 0.14; let (st1, st2) = ((35.0, 40.0, -6.9, -5.5), (41.0, 46.0, 5.5, 6.9));
    floor(k, HOLD, 29.0, 55.0, &[], 6.0, hw(HOLD), PLATE.k(0.5)); plates(k, HOLD, 29.0, 55.0, 3, 3); floor(k, TWEEN, 29.0, 57.0, &[HATCH_A, st1], 6.0, hw(TWEEN), PLATE.k(1.05)); floor(k, MAIN, 29.0, 57.5, &[HATCH_A, st2], 6.0, hw(MAIN), DECK);
    weed(k, 29.0, 57.7, Some(58.0), &[(29.6, 32.0, 1.0)]);
    // hold floor bent down into the ford
    slope(k, 1.0, 5.6, 55.0, HOLD, 60.2, -0.75, PLATE.k(0.92)); coaming(k, HATCH_A);
    if k.lod > 1 { return } stair(k, -6.2, 35.0, HOLD, 40.0, TWEEN); stair(k, 6.2, 41.0, TWEEN, 46.0, MAIN); wall(k, (-8.3, 33.0), (8.3, 33.0), HOLD, 3.28, &[(3.4, 4.8, 0.0, 2.3)], 0.14, LINING.k(0.94));
}) }
/// Tilted plate you can walk on.
fn slope(k: &mut K, x0: f32, x1: f32, s0: f32, y0: f32, s1: f32, y1: f32, p: S) { prism(k, [vec3(x0, y0, s0), vec3(x0, y1, s1), vec3(x1, y1, s1), vec3(x1, y0, s0)], 0.16, p); if k.lod == 0 { k.sramp(vec3((x0 + x1) * 0.5, y0, s0), vec3((x0 + x1) * 0.5, y1, s1), x1 - x0, 0.16) } }
fn coaming(k: &mut K, h: Hole) { for (c, z) in [(vec3(h.2, 0.0, (h.0 + h.1) * 0.5), vec3(0.16, 0.8, h.1 - h.0)), (vec3(h.3, 0.0, (h.0 + h.1) * 0.5), vec3(0.16, 0.8, h.1 - h.0)), (vec3(0.0, 0.0, h.0), vec3(h.3 - h.2 + 0.16, 0.8, 0.16)), (vec3(0.0, 0.0, h.1), vec3(h.3 - h.2 + 0.16, 0.8, 0.16))] { let c = c.with_y(MAIN + 0.4); k.b(c, z, 0.03, BOOT); if k.lod == 0 { k.sb(c, z) } } }
/// Deckhouse: mess, cabins, wheelhouse, funnel. Origin at s 16, main deck level is y = 7.9 here as everywhere.
pub(super) fn wreck_house(k: &mut K) { k.at(t(0.0, 0.0, -16.0), |k| { let (l1, l2, l3) = (MAIN, 11.4, 14.9); let sl = |k: &mut K, y: f32, a: f32, b: f32, w: f32, h: &[Hole], p: S| floor(k, y, a, b, h, 30.0, |_| w, p);
    let win = |a: f32, n: i32, st: f32| -> Vec<Hole> { (0..n).map(|i| { let x = a + i as f32 * st; (x, x + 1.0, 1.05, 2.05) }).collect() }; let mut side = win(1.6, 5, 2.7);
    // mess: doors fore and aft
    wall(k, (-6.0, 8.0), (-6.0, 24.0), l1, 3.28, &side, 0.16, WHITE); wall(k, (6.0, 8.0), (6.0, 24.0), l1, 3.28, &side, 0.16, WHITE); wall(k, (-6.0, 8.0), (6.0, 8.0), l1, 3.28, &[(2.0, 3.3, 0.0, 2.3), (7.0, 8.0, 1.05, 2.05)], 0.16, WHITE); wall(k, (-6.0, 24.0), (6.0, 24.0), l1, 3.28, &[(1.6, 2.6, 1.05, 2.05), (5.4, 6.8, 0.0, 2.3), (9.4, 10.4, 1.05, 2.05)], 0.16, WHITE);
    sl(k, l2, 7.4, 27.0, 6.6, &[(12.0, 17.0, -5.0, -3.4)], DECK); side.truncate(4);
    // cabins, a walk round them, stair down to the main deck in front
    wall(k, (-5.4, 9.0), (-5.4, 22.0), l2, 3.28, &side, 0.16, WHITE); wall(k, (5.4, 9.0), (5.4, 22.0), l2, 3.28, &side, 0.16, WHITE); wall(k, (-5.4, 9.0), (5.4, 9.0), l2, 3.28, &[(4.0, 5.0, 1.05, 2.05)], 0.16, WHITE); wall(k, (-5.4, 22.0), (5.4, 22.0), l2, 3.28, &[(1.6, 2.6, 1.05, 2.05), (4.7, 6.1, 0.0, 2.3), (8.2, 9.2, 1.05, 2.05)], 0.16, WHITE);
    sl(k, l3, 8.4, 24.4, 6.0, &[(12.0, 17.0, 3.0, 4.6)], DECK);
    // wheelhouse with a band of windows, wings either side
    let band: Vec<Hole> = (0..5).map(|i| (0.5 + i as f32 * 1.62, 1.86 + i as f32 * 1.62, 1.0, 2.2)).collect(); wall(k, (-4.4, 23.0), (4.4, 23.0), l3, 3.0, &band, 0.16, WHITE); wall(k, (-4.4, 11.0), (4.4, 11.0), l3, 3.0, &[(3.2, 4.6, 0.0, 2.3)], 0.16, WHITE);
    for x in [-4.4f32, 4.4] { wall(k, (x, 11.0), (x, 23.0), l3, 3.0, &[(2.0, 3.2, 1.0, 2.0), (5.2, 6.6, 0.0, 2.3), (8.0, 10.9, 1.0, 2.2)], 0.16, WHITE) } sl(k, l3 + 3.2, 10.4, 24.0, 5.0, &[], WHITE.k(0.95));
    if k.lod < 2 { stair(k, -4.2, 12.0, l1, 17.0, l2); stair(k, 3.8, 12.0, l2, 17.0, l3); stair(k, -5.9, 32.0, l1, 27.0, l2) }
    for x in [-5.9f32, 5.9] { railing(k, &[vec3(x, l3, 8.5), vec3(x, l3, 24.3)], CREAM) } railing(k, &[vec3(-5.9, l3, 24.3), vec3(5.9, l3, 24.3)], CREAM); railing(k, &[vec3(-5.0, l2, 26.9), vec3(6.5, l2, 26.9), vec3(6.5, l2, 7.5), vec3(-6.5, l2, 7.5), vec3(-6.5, l2, 26.9)], CREAM);
    house_rust(k);
    // the crew's board in the mess: nine pegs, all empty
    if k.lod == 0 { k.b(vec3(-2.0, l1 + 1.72, 23.89), vec3(2.5, 0.3, 0.06), 0.01, TIMBER); for i in 0..9 { let x = -3.04 + i as f32 * 0.26; k.rod(vec3(x, l1 + 1.7, 23.87), vec3(x, l1 + 1.76, 23.7), 0.02, 6, AMBER) } }
    // helm in the middle of the wheelhouse
    if k.lod == 0 { k.b(vec3(0.0, l3 + 0.5, 20.9), vec3(0.42, 1.0, 0.42), 0.04, TIMBER); k.sb(vec3(0.0, l3 + 0.6, 20.8), vec3(0.6, 1.2, 0.6)); k.at(t(0.0, l3 + 1.12, 20.6) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.44, 0.035, 20, TIMBER); k.c(vec3(0.0, -0.06, 0.0), 0.09, 0.09, 0.12, 10, 0.01, AMBER); for i in 0..8 { let a = i as f32 * TAU / 8.0; let d = vec3(a.cos(), 0.0, a.sin()); k.rod(d * 0.05, d * 0.62, 0.022, 6, TIMBER) } }) }
    // funnel with the ranging bands, leaning aft
    k.at(t(0.0, l3 + 3.2, 14.0) * rx(-0.1), |k| { for (y0, y1, p) in [(-0.2, 2.9, CORAL), (2.9, 3.9, CREAM), (3.9, 4.9, INK)] { k.at(Mat4::from_scale(vec3(1.0, 1.0, 1.45)), |k| k.c(vec3(0.0, y0, 0.0), 1.45, 1.4, y1 - y0, 20, 0.03, p)) } k.sb(vec3(0.0, 2.4, 0.0), vec3(2.4, 4.9, 3.6)) });
    k.rod(vec3(0.0, l3 + 3.2, 20.5), vec3(0.0, l3 + 9.0, 20.5), 0.09, 8, CREAM); k.beam(vec3(-1.6, l3 + 7.4, 20.5), vec3(1.6, l3 + 7.4, 20.5), 0.08, 0.08, 0.0, CREAM);
}) }
/// Fore hold: s 72..101, broken at its aft end. The petal rack stands here.
pub(super) fn wreck_fore(k: &mut K) { let c = 86.5; k.at(bow_frame(c), |k| {
    Side { a: 72.0, b: BOW_AT, holes: &[], torn: Some(72.0), step: 1.1 }.draw(k); let hw = |y: f32| move |s: f32| half(s, y) - 0.14; let (st1, st2) = ((80.0, 85.0, -6.9, -5.5), (76.0, 81.0, 5.5, 6.9));
    floor(k, HOLD, 74.5, 101.0, &[], 6.0, hw(HOLD), PLATE.k(0.5)); plates(k, HOLD, 74.5, 101.0, 1, 1); floor(k, TWEEN, 73.0, 101.0, &[(85.0, 101.0, -4.6, 4.6), st1], 6.0, hw(TWEEN), PLATE.k(1.05)); floor(k, MAIN, 72.5, 101.0, &[HATCH_F, st2], 6.0, hw(MAIN), DECK); coaming(k, HATCH_F);
    if k.lod > 1 { return } stair(k, -6.2, 80.0, HOLD, 85.0, TWEEN); stair(k, 6.2, 76.0, TWEEN, 81.0, MAIN); railing(k, &[vec3(-4.6, TWEEN, 101.0), vec3(-4.6, TWEEN, 85.0), vec3(4.6, TWEEN, 85.0), vec3(4.6, TWEEN, 101.0)], CREAM);
    ballast(k, 84.0, 101.0);
    streaks(k, &[(1.0, 88.0, 7.8, 4.2, 0.24), (-1.0, 84.0, 7.8, 4.8, 0.26), (1.0, 95.5, 7.8, 3.0, 0.2), (-1.0, 98.6, 7.8, 5.0, 0.26)]); weed(k, 72.3, BOW_AT, Some(72.0), &[]);
    // rack: two long bearers with 24 slots, all empty
    for x in [-2.6f32, 2.6] { k.b(vec3(x, HOLD + 0.45, 93.0), vec3(0.3, 0.9, 11.4), 0.03, TIMBER); if k.lod == 0 { k.sb(vec3(x, HOLD + 0.45, 93.0), vec3(0.3, 0.9, 11.4)); for i in 0..25 { k.b(vec3(x, HOLD + 1.05, 87.4 + i as f32 * 0.466), vec3(0.26, 0.42, 0.08), 0.0, PINK) } } }
    fore_cargo(k);
}) }
/// Bow: s 101..131. Forecastle, store behind the collision bulkhead, the open side door, anchor.
pub(super) fn wreck_bow(k: &mut K) { bow_hull(k); k.at(t(15.1, 0.33, -4.1), wreck_ramp) }
fn bow_hull(k: &mut K) { let c = 116.0; k.at(bow_frame(c), |k| {
    Side { a: BOW_AT, b: 131.0, holes: &[(110.0, 114.0, HOLD, 4.0, 1)], torn: None, step: BOW_STEP }.draw(k); let hw = |y: f32| move |s: f32| half(s, y) - 0.14;
    floor(k, HOLD, 101.0, 118.0, &[], 4.3, hw(HOLD), PLATE.k(0.5)); plates(k, HOLD, 101.0, 118.0, 1, 1); floor(k, TWEEN, 101.0, 120.0, &[(101.0, 104.0, -4.6, 4.6)], 4.3, hw(TWEEN), PLATE.k(1.05)); floor(k, TWEEN, 120.0, 125.9, &[], 1.0, hw(TWEEN), PLATE.k(1.05)); /* up to the stem: nobody falls into the closed forepeak */ floor(k, MAIN, 101.0, 122.0, &[], 2.6, hw(MAIN), DECK); floor(k, FORE, 104.0, 128.5, &[], 2.2, hw(FORE), DECK);
    let w = half(104.0, MAIN) - 0.2; wall(k, (-w, 104.0), (w, 104.0), MAIN, 2.28, &[(3.2, 4.6, 0.0, 2.1), (7.0, 8.0, 0.9, 1.7)], 0.16, WHITE); for (y, h) in [(HOLD, 1.1f32), (HOLD + 1.1, 1.1), (HOLD + 2.2, 1.08)] { let w = half(118.1, y) - 0.12; wall(k, (-w, 118.0), (w, 118.0), y, h, &[], 0.14, LINING.k(0.9)) }
    if k.lod < 2 { stair(k, 6.0, 99.6, MAIN, 104.0, FORE) }
    // stem bar, hawse pipes, anchor on the east side
    let sp: Vec<Vec3> = (0..=8).map(|i| { let y = lerp(KEEL, rail(130.0) + 0.15, i as f32 / 8.0); vec3(0.0, y, stem(y) + 0.04) }).collect(); k.tube(&sp, &[0.2], 8, HULL.k(0.94)); if k.lod == 0 { for w in sp.windows(2) { k.beam(w[0], w[1], 0.3, 0.3, 0.0, HULL.k(0.94)); } }
    ballast(k, 101.0, 118.0); forepeak(k); bow_dress(k);
    streaks(k, &[(1.0, 121.9, 8.8, 5.6, 0.5), (1.0, 121.2, 6.2, 3.4, 0.28), (-1.0, 122.2, 8.7, 4.8, 0.42), (1.0, 105.6, 8.9, 4.4, 0.24), (1.0, 110.4, 8.9, 3.0, 0.2), (1.0, 112.8, 8.9, 5.0, 0.26), (-1.0, 105.6, 8.9, 3.4, 0.22), (-1.0, 108.0, 8.9, 5.2, 0.27), (-1.0, 112.8, 8.9, 3.6, 0.22), (1.0, 102.6, 7.7, 3.2, 0.2), (-1.0, 116.6, 7.7, 4.0, 0.24)]); weed(k, BOW_AT, 123.4, None, &[(110.0, 114.0, 1.0)]);
}) }
/// Solid under the hold floor: the hull rests on sand here, and a hollow would look like a place to stand to the bots' map.
fn ballast(k: &mut K, a: f32, b: f32) { if k.lod > 0 { return } let n = ((b - a) / 3.4).round() as i32; for i in 0..n { let l = (b - a) / n as f32; let s = a + (i as f32 + 0.5) * l; let w = half(s + l * 0.5, -1.2) - 0.25; if w > 0.3 { k.sb(vec3(0.0, HOLD - 0.22 - 1.35, s), vec3(w * 2.0, 2.7, l)) } } }
/// The closed forepeak between the last bulkhead and the stem, filled solid for bodies and bullets up to the 'tween deck: nobody sees into it, and nobody can stand or fall in it.
fn forepeak(k: &mut K) { if k.lod > 0 { return } for i in 0..8 { let (a, b) = (118.05 + i as f32, 119.05 + i as f32); for (y0, y1) in [(-3.4f32, -1.4f32), (-1.4, 0.6), (0.6, 2.5), (2.5, TWEEN - 0.24)] { let w = half((a + b) * 0.5, (y0 + y1) * 0.5) - 0.12; if w > 0.12 { k.sb(vec3(0.0, (y0 + y1) * 0.5, (a + b) * 0.5), vec3(w * 2.0, y1 - y0, b - a)) } } } }
fn bow_dress(k: &mut K) { let e = |s: f32, y: f32, o: f32| vec3(half(s, y) + o, y, s);
    for sg in [-1.0f32, 1.0] { k.at(Mat4::from_scale(vec3(sg, 1.0, 1.0)), |k| { let c = e(122.4, 9.3, 0.0); k.ball(c, 0.62, 12, BOOT); k.ball(c + vec3(0.32, -0.05, 0.16), 0.42, 10, DARK) }) }
    if k.lod == 0 { for sg in [-1.0f32, 1.0] { for s0 in [105.6f32, 108.0, 110.4, 112.8] { port(k, sg, s0, 9.25) } for i in 0..13 { let y = -0.2 + i as f32 * 0.6; let s0 = stem(y) - 2.3; let c = e(s0, y, 0.0); let d = (e(s0 + 0.5, y, 0.0) - c).normalize(); k.at(Mat4::from_scale(vec3(sg, 1.0, 1.0)), |k| k.beam(c - d * if i % 2 == 0 { 0.3 } else { 0.16 }, c + d * 0.16, 0.04, 0.12, 0.0, INK)) } } }
    // stockless anchor hanging from the east hawse
    let c = e(121.8, 7.3, 0.34); k.at(Mat4::from_translation(c) * ry(0.62) * Mat4::from_scale(Vec3::splat(1.35)), |k| { k.b(vec3(0.0, 0.2, 0.0), vec3(0.3, 2.2, 0.26), 0.05, INK); k.b(vec3(0.0, -0.95, 0.0), vec3(0.5, 0.45, 1.9), 0.08, INK); for z in [-0.85f32, 0.85] { k.beam(vec3(0.05, -0.95, z), vec3(0.35, 0.25, z * 1.15), 0.2, 0.36, 0.04, INK) } }); k.rod(c + vec3(0.0, 1.5, 0.0), e(122.4, 9.2, 0.3), 0.13, 6, DARK);
    // rails of the forecastle, bollards, windlass
    if k.lod < 2 { for x in [-1.9f32, 1.9] { for s in [107.0, 114.0] { k.c(vec3(x * 1.7, FORE, s), 0.2, 0.17, 0.62, 10, 0.03, INK); k.c(vec3(x * 1.7, FORE + 0.62, s), 0.27, 0.25, 0.12, 10, 0.03, CORAL) } }
        k.at(t(0.0, FORE, 118.0), |k| { k.b(vec3(0.0, 0.2, 0.0), vec3(3.0, 0.4, 1.4), 0.04, BOOT.k(0.85)); k.at(t(-1.2, 0.85, 0.0) * rz(-PI * 0.5), |k| { k.c(Vec3::ZERO, 0.42, 0.42, 2.4, 14, 0.03, PLATE); for y in [0.0f32, 1.1, 2.3] { k.c(vec3(0.0, y, 0.0), 0.66, 0.66, 0.12, 14, 0.02, CORAL) } }); k.sb(vec3(0.0, 0.75, 0.0), vec3(3.0, 1.5, 1.4)) });
        // jackstaff
        k.rod(vec3(0.0, FORE, 127.6), vec3(0.0, FORE + 5.2, 128.0), 0.07, 8, CREAM) }
}
/// Porthole on the plating: brass ring, dark glass.
fn port(k: &mut K, sg: f32, s0: f32, y: f32) { let c = vec3(sg * half(s0, y), y, s0); let d = vec3(sg * (half(s0 + 0.4, y) - half(s0 - 0.4, y)), 0.0, 0.8).normalize(); let up = vec3(sg * (half(s0, y + 0.4) - half(s0, y - 0.4)), 0.8, 0.0).normalize(); let n = d.cross(up).normalize(); let n = if n.x * sg < 0.0 { -n } else { n }; k.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, n), c), |k| { k.ring(vec3(0.0, 0.03, 0.0), 0.3, 0.055, 14, AMBER); k.c(vec3(0.0, -0.04, 0.0), 0.29, 0.29, 0.07, 14, 0.0, GLASS_D) }) }
/// Cargo ramp let down from the bow's side door: origin at its foot, climbs toward -X. Drops 2.6 m over 8 m.
fn wreck_ramp(k: &mut K) { let (a, b) = (vec3(-8.6, 2.75, 0.0), vec3(0.0, 0.0, 0.0)); k.beam(a - Vec3::Y * 0.1, b - Vec3::Y * 0.1, 3.4, 0.2, 0.02, PLATE); k.sramp(a, b, 3.4, 0.2); for i in 1..(if k.lod == 0 { 14 } else { 1 }) { let c = a.lerp(b, i as f32 / 14.0); k.b(c, vec3(0.1, 0.09, 3.2), 0.0, BOOT) } for z in [-1.7f32, 1.7] { k.beam(a.with_z(z), b.with_z(z), 0.12, 0.34, 0.02, CORAL) } }
/// Foremast lying across the break: from the aft main deck to the fore one. Origin at s 65.
pub(super) fn wreck_mast(k: &mut K) { k.at(t(0.0, 0.0, -65.0), |k| { let (a, b) = (vec3(1.6, 8.35, 52.0), vec3(3.4, 8.55, 80.0)); let d = b - a; let pl = |f: f32, y: f32| a + d * f + Vec3::Y * y; k.cone(pl(-0.03, -0.45), pl(1.05, -0.32), 0.5, 0.34, 14, CREAM); for (f, p) in [(0.72f32, CORAL), (0.8, INK)] { let r = lerp(0.5, 0.34, f) + 0.02; k.cone(pl(f, -0.45 + 0.13 * f), pl(f + 0.05, -0.45 + 0.13 * f), r, r, 14, p) }
    // somebody lashed boards along the top, with a rope to hold on to
    let l = a.lerp(b, 0.10); let r = a.lerp(b, 0.90); k.sramp(l + Vec3::Y * 0.06, r + Vec3::Y * 0.06, 1.15, 0.2); for (p, q, y) in [(a - d.normalize() * 0.1 - Vec3::Y * 0.42, l + Vec3::Y * 0.06, 0.0), (r + Vec3::Y * 0.06, b + d.normalize() * 0.6 - Vec3::Y * 0.35, 0.0f32)] { k.sramp(p + Vec3::Y * y, q, 1.15, 0.12); k.beam(p - Vec3::Y * 0.05, q - Vec3::Y * 0.05, 1.1, 0.08, 0.0, TIMBER) }
    if k.lod < 2 { let n = if k.lod == 0 { 60 } else { 1 }; for i in 0..n { let f = (i as f32 + 0.5) / n as f32; let c = l.lerp(r, f); let j = hash2(i, 3, 9); k.at(t(c.x, c.y + 0.02, c.z) * ry(d.x.atan2(d.z) + (j - 0.5) * 0.09), |k| k.b(Vec3::ZERO, vec3(1.15 + j * 0.14, 0.07, l.distance(r) / n as f32 - 0.05), 0.0, TIMBER_G)) } }
    if k.lod == 0 { for sx in [-0.66f32, 0.66] { let n = 8; let post = |i: i32| l.lerp(r, i as f32 / n as f32) + vec3(sx, 0.0, 0.0); for i in 0..=n { k.b(post(i) + Vec3::Y * 0.5, vec3(0.07, 1.0, 0.07), 0.0, TIMBER) } for i in 0..n { let (p, q) = (post(i) + Vec3::Y * 0.95, post(i + 1) + Vec3::Y * 0.95); k.tube(&[p, (p + q) * 0.5 - Vec3::Y * 0.16, q], &[0.025], 5, ROPE) } } }
}) }
/// Loose 'tween-deck plate that slid down into the bow half. Origin at s 65.
pub(super) fn wreck_plate(k: &mut K) { k.at(t(0.0, 0.0, -65.0), |k| { slope(k, -5.4, -1.6, 56.0, TWEEN + 0.02, 76.0, 1.42, PLATE.k(0.95)); for x in [-5.4f32, -1.6] { k.beam(vec3(x, TWEEN, 56.0), vec3(x, 1.4, 76.0), 0.14, 0.3, 0.0, RUST) }
    // torn floor of the fore hold, hanging into the ford
    slope(k, 1.0, 5.6, 66.0, -0.85, 75.8, 0.98, PLATE.k(0.9)) }) }
/// Gangway from the bank to the after deck: origin at the bank end, runs along +Z for 13 m and climbs 1.6 m.
fn gangway(k: &mut K) { let (a, b) = (vec3(0.0, 0.0, 0.0), vec3(0.0, 1.6, 13.0)); k.sramp(a, b, 1.6, 0.16); k.beam(a - Vec3::Y * 0.08, b - Vec3::Y * 0.08, 1.5, 0.08, 0.0, TIMBER); if k.lod == 0 { for i in 0..26 { let c = a.lerp(b, (i as f32 + 0.5) / 26.0); k.b(c, vec3(1.62, 0.06, 0.4), 0.0, TIMBER_G) } } for x in [-0.8f32, 0.8] { k.beam(a.with_x(x) - Vec3::Y * 0.1, b.with_x(x) - Vec3::Y * 0.1, 0.1, 0.28, 0.0, CORAL); railing(k, &[a.with_x(x), b.with_x(x)], CREAM) } }
