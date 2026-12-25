//! Skin weights as a continuous function of bind position, limb-aligned UV charts, AO and the LOD chain.
use super::sculpt::*;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::*;
use pal_core::*;
use rayon::prelude::*;
use std::collections::HashMap;

/// Arm axis (right side): shoulder joint, direction to the hand, outward/up perpendicular. The A-pose arm is straight.
pub const SH: Vec3 = Vec3::new(0.19, 1.44, 0.01);
pub const AD: Vec3 = Vec3::new(0.7642, -0.6449, 0.0);
pub const AP: Vec3 = Vec3::new(0.6449, 0.7642, 0.0);
pub const ELBOW: f32 = 0.275;
pub const WRIST: f32 = 0.536;
/// (along arm, perpendicular up/out, forward) for a right-side point.
pub fn arm_co(q: Vec3) -> Vec3 { let d = q - SH; vec3(d.dot(AD), d.dot(AP), -(q.z - 0.008)) }
pub fn arm_pt(s: f32, v: f32, fwd: f32) -> Vec3 { SH + AD * s + AP * v + vec3(0.0, 0.0, -0.002 - fwd) }
/// Leg centre x at height y.
pub fn leg_x(y: f32) -> f32 { 0.102 + (0.94 - y) * 0.015 }

/// Thumb axis in arm coordinates (along, perp, forward), shared by the hand sculpt and the weights.
pub const TH0: Vec3 = Vec3::new(WRIST + 0.030, -0.006, 0.030);
pub const TH1: Vec3 = Vec3::new(WRIST + 0.066, -0.015, 0.058);
pub const TH2: Vec3 = Vec3::new(WRIST + 0.106, -0.022, 0.066);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mask { /// automatic by position
    Body, /// sleeves: never pulled by the torso
    Arm, Hand, /// head-locked
    Head, /// neck skin
    Neck, /// collars, hoods lying on the shoulders
    Collar, /// jackets, belts: hem follows the hips more than the thighs
    Torso, Leg, Boot, /// long coat skirts and tails
    Coat, /// whole coat: sleeves + body + moving skirt
    Coat2 }

fn ss(a: f32, b: f32, x: f32) -> f32 { smoothstep(a, b, x) }

/// Raw weights (sum 1) for every joint.
pub fn weigh(p: Vec3, mask: Mask) -> [f32; JN] {
    let mut w = [0.0f32; JN]; let q = ax(p); let y = q.y; let right = p.x >= 0.0;
    let (arm, leg) = if right { (J::ClavR as usize, J::ThighR as usize) } else { (J::ClavL as usize, J::ThighL as usize) };
    let mut rest = 1.0;
    if mask == Mask::Head { w[J::Head as usize] = 1.0; return w }
    // ---- arm
    if !matches!(mask, Mask::Neck | Mask::Leg | Mask::Boot | Mask::Coat) {
        let c = arm_co(q); let (s, v) = (c.x, c.y); let far = (s - 0.06).max(0.0);
        let mut a = ss(-0.07, 0.075, s) * ss(-0.125 - 0.25 * far, -0.05 - 0.35 * far, v);
        if matches!(mask, Mask::Arm) { a = ss(-0.07, 0.07, s).max(ss(0.09, 0.13, s)) } if mask == Mask::Hand { a = 1.0 }
        if mask == Mask::Collar { a *= 0.25 }
        let fore = ss(ELBOW - 0.06, ELBOW + 0.06, s); let hand = if mask == Mask::Hand { ss(WRIST - 0.05, WRIST + 0.005, s) } else { ss(WRIST - 0.04, WRIST + 0.03, s) };
        let (mut f1, mut f2, mut th) = (ss(WRIST + 0.083, WRIST + 0.105, s), ss(WRIST + 0.121, WRIST + 0.141, s), 0.0);
        if mask == Mask::Hand {
            let seg = |a: Vec3, b: Vec3| { let ab = b - a; let t = ((c - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0); (c - a - ab * t).length() };
            let dt = seg(TH0, TH1).min(seg(TH1, TH2)); let di = seg(vec3(WRIST + 0.055, 0.0, 0.028), vec3(WRIST + 0.18, -0.03, 0.031));
            th = ss(0.010, -0.008, dt - di) * ss(-0.012, 0.022, (c - TH0).dot((TH1 - TH0).normalize()));
        }
        // one joint curls the fingers: the index takes less of it and lies straighter (at a trigger, along a handle), the others close one after the other
        let mut idx = 0.0; // part of the right index finger: it hangs on joints of its own alone (a trigger finger), at the same pivots as the others; the animator decides how far it curls
        if mask == Mask::Hand { let z = c.z / 1.18; idx = if right { ss(0.0198, 0.0222, z - 0.037 * (s / 1.18 - WRIST / 1.18 - 0.090).max(0.0)) } else { 0.0 }; let own = 1.0 - (0.36 * ss(0.017, 0.025, z) + 0.07 * ss(-0.005, 0.004, z)) * (1.0 - idx); f1 *= own; f2 *= own }
        f1 *= 1.0 - th; f2 *= 1.0 - th;
        w[arm + 1] = a * (1.0 - fore); w[arm + 2] = a * fore * (1.0 - hand);
        let h = a * hand; w[arm + 6] = h * th; w[arm + 3] = h * (1.0 - th) * (1.0 - f1); w[arm + 4] = h * f1 * (1.0 - f2) ; w[arm + 5] = h * f1 * f2;
        let sum = w[arm + 6] + w[arm + 3] + w[arm + 4] + w[arm + 5]; if sum > 1e-6 && h > 0.0 { let k = h / sum; for j in 3..7 { w[arm + j] *= k } }
        if idx > 0.0 { for (from, to) in [(J::FingersR, J::IndexR), (J::Fingers2R, J::Index2R)] { let m = w[from as usize] * idx; w[from as usize] -= m; w[to as usize] += m } }
        rest = 1.0 - a;
        let cl = rest * ss(0.05, 0.14, q.x) * ss(1.32, 1.42, y) * 0.75; w[arm] = cl; rest -= cl;
    }
    // ---- leg
    if !matches!(mask, Mask::Neck | Mask::Collar | Mask::Arm | Mask::Hand) && y < 1.0 {
        let mut l = 1.0 - ss(0.80, 0.985, y); if mask == Mask::Torso { l *= 0.62 }
        if matches!(mask, Mask::Coat | Mask::Coat2) { l = (1.0 - ss(0.80, 0.98, y)) * 0.9 }
        let mut l = l * rest; rest -= l;
        if matches!(mask, Mask::Coat | Mask::Coat2) { // tails: hand over to the dangle chain at the back
            let b = ss(-0.01, 0.10, p.z) * ss(1.00, 0.86, y) * 0.62; let k = b * (l + rest); l *= 1.0 - b; rest *= 1.0 - b;
            let t3 = ss(0.92, 0.66, y); w[J::Back2 as usize] += k * (1.0 - t3); w[J::Back3 as usize] += k * t3; }
        let sw = if matches!(mask, Mask::Coat | Mask::Coat2) { 0.07 } else { lerp(0.005, 0.03, ss(0.75, 0.85, y)) }; let side = ss(-sw, sw, q.x * if right { 1.0 } else { -1.0 }); let o = if right { J::ThighL as usize } else { J::ThighR as usize };
        let own = if right { side } else { 1.0 - side }; let (lo, lx) = (l * own, l * (1.0 - own));
        let shin = 1.0 - ss(0.445, 0.575, y); let foot = if matches!(mask, Mask::Coat | Mask::Coat2) { 0.0 } else { 1.0 - ss(0.085, 0.155, y) };
        let toe = ss(0.085, 0.145, -p.z) * (1.0 - ss(0.10, 0.13, y));
        for (b, l) in [(leg, lo), (o, lx)] { w[b] += l * (1.0 - shin); w[b + 1] += l * shin * (1.0 - foot); w[b + 2] += l * shin * foot * (1.0 - toe); w[b + 3] += l * shin * foot * toe; }
    }
    // ---- spine
    let (a, b) = (ss(0.985, 1.11, y), ss(1.13, 1.29, y));
    let r = (p.x * p.x + (p.z - 0.01) * (p.z - 0.01)).sqrt();
    let n = match mask { Mask::Neck => ss(1.455, 1.52, y), Mask::Collar => ss(1.44, 1.56, y) * 0.55, Mask::Arm | Mask::Hand => 0.0, _ => ss(1.47, 1.54, y) * (1.0 - ss(0.075, 0.12, r)) };
    let h = match mask { Mask::Neck => ss(1.545, 1.615, y), Mask::Collar => 0.0, _ => ss(1.56, 1.62, y) };
    w[J::Hips as usize] += rest * (1.0 - a); w[J::Spine as usize] += rest * a * (1.0 - b); w[J::Chest as usize] += rest * a * b * (1.0 - n);
    w[J::Neck as usize] += rest * a * b * n * (1.0 - h); w[J::Head as usize] += rest * a * b * n * h;
    w
}
/// Four strongest influences, normalised to exactly 255.
pub fn pack(w: &[f32; JN]) -> SkinAttr {
    let mut o: Vec<usize> = (0..JN).filter(|i| w[*i] > 0.004).collect(); o.sort_by(|a, b| w[*b].total_cmp(&w[*a])); o.truncate(4);
    if o.is_empty() { return SkinAttr { joints: [J::Hips as u8, 0, 0, 0], weights: [255, 0, 0, 0] } }
    let s: f32 = o.iter().map(|i| w[*i]).sum(); let mut a = SkinAttr::default(); let mut t = 0i32;
    for (k, i) in o.iter().enumerate() { a.joints[k] = *i as u8; a.weights[k] = (w[*i] / s * 255.0).round() as u8; t += a.weights[k] as i32 }
    a.weights[0] = (a.weights[0] as i32 + 255 - t) as u8; a
}
pub fn attr(p: Vec3, mask: Mask) -> SkinAttr { pack(&weigh(p, mask)) }

/// Form of a part before it was reduced, as a distance function, with the name of the part: the baker takes the fine relief from it.
pub type Relief = (&'static str, std::sync::Arc<dyn Fn(Vec3) -> f32 + Send + Sync>);
#[derive(Clone)]
pub struct Part { pub m: MeshData, /// set with `Kit::tag`; empty for most parts
    pub name: &'static str, /// triangle share multiplier in LODs
    pub imp: f32, /// last LOD this part appears in
    pub last: u8, /// UVs come from charts and may be recomputed
    pub chart: bool }
/// Triangles that stay when skin deeper than `depth` inside a cover `f` is left out, with a rim of 22 mm kept along every edge of the cover:
/// the bake shades the border of a cut black, and a reduced cover is notched, so a cut near its edge shows.
pub fn deep_cut(m: &MeshData, f: &(dyn Fn(Vec3) -> f32 + Sync), depth: f32) -> Vec<u32> {
    let bare: Vec<bool> = m.verts.iter().map(|v| f(v.p()) >= -depth).collect(); let edge: Vec<Vec3> = m.verts.iter().zip(&bare).filter(|(_, b)| **b).map(|(v, _)| v.p()).collect();
    let deep: Vec<bool> = m.verts.iter().zip(&bare).map(|(v, b)| !b && edge.iter().all(|e| e.distance_squared(v.p()) > 0.022 * 0.022)).collect();
    m.idx.chunks_exact(3).filter(|t| !t.iter().all(|&i| deep[i as usize])).flatten().copied().collect()
}
#[derive(Clone, Default)]
pub struct Kit { pub parts: Vec<Part> }
impl Kit {
    /// Sculpted (SDF) surface: smooth weights, limb-aligned UVs. Paint first.
    pub fn cloth(&mut self, m: MeshData, mask: Mask, imp: f32, last: u8) { if m.idx.is_empty() { return } let mut m = charts(m); m.skin = m.verts.par_iter().map(|v| attr(v.p(), mask)).collect(); self.parts.push(Part { m, name: "", imp, last, chart: true }) }
    /// Laid-on gear with its own UVs; bends with the surface below.
    pub fn gear(&mut self, mut m: MeshData, mask: Mask, imp: f32, last: u8) { if m.idx.is_empty() { return } m.skin = m.verts.par_iter().map(|v| attr(v.p(), mask)).collect(); self.parts.push(Part { m, name: "", imp, last, chart: false }) }
    /// Stiff item that follows the surface at `anchor` without bending.
    pub fn stiff(&mut self, mut m: MeshData, anchor: Vec3, mask: Mask, imp: f32, last: u8) { if m.idx.is_empty() { return } m.skin = vec![attr(anchor, mask); m.verts.len()]; self.parts.push(Part { m, name: "", imp, last, chart: false }) }
    pub fn bone(&mut self, m: MeshData, j: J, imp: f32, last: u8) { if m.idx.is_empty() { return } self.parts.push(Part { m: m.bind(j as u8), name: "", imp, last, chart: false }) }
    /// Custom weights per position.
    pub fn custom(&mut self, mut m: MeshData, chart: bool, f: impl Fn(Vec3) -> [f32; JN], imp: f32, last: u8) { if m.idx.is_empty() { return } if chart { m = charts(m) } m.skin = m.verts.iter().map(|v| pack(&f(v.p()))).collect(); self.parts.push(Part { m, name: "", imp, last, chart }) }
    /// Names the part added last, so variants and the baker can find it.
    pub fn tag(&mut self, name: &'static str) { if let Some(p) = self.parts.last_mut() { p.name = name } }
    /// Names every part that has no name yet.
    pub fn name_rest(&mut self, name: &'static str) { for p in self.parts.iter_mut().filter(|p| p.name.is_empty()) { p.name = name } }
    /// Names every part from index `from` on.
    pub fn tag_from(&mut self, from: usize, name: &'static str) { for p in self.parts.iter_mut().skip(from) { p.name = name } }
    /// Leaves out skin of the first part (the head) deeper than `depth` inside `f`, but only further than 22 mm in from every edge of the cover: the bake shades the rim of a cut black, and a reduced cover is notched.
    pub fn hide_under(&mut self, f: &(dyn Fn(Vec3) -> f32 + Sync), depth: f32) { if let Some(p) = self.parts.first_mut() { p.m.idx = deep_cut(&p.m, f, depth) } }
    /// The same outfit without the named parts.
    pub fn less(&self, names: &[&str]) -> Kit { Kit { parts: self.parts.iter().filter(|p| p.name.is_empty() || !names.contains(&p.name)).cloned().collect() } }
    pub fn tris(&self) -> usize { self.parts.iter().map(|p| p.m.tris()).sum() }
    pub fn merged(&self) -> MeshData { let mut o = MeshData::new(); for p in &self.parts { o.append(&p.m); } o }

    /// Bake AO across all parts, then derive the LOD chain.
    pub fn finish(mut self, targets: &[usize]) -> Vec<MeshData> {
        // world-scale weave reads as sacking on a body: tighten cloth, knit and hide
        for p in &mut self.parts { for v in &mut p.m.verts { let k = match Mat::from_u8(v.mat) { Mat::Fabric => 2.6, Mat::Knit => 1.6, Mat::Leather => 1.7, _ => 1.0 }; v.uv = [v.uv[0] * k, v.uv[1] * k]; } }
        let all = self.merged(); let skin = all.skin.clone(); let mut b = all.bake_ao(40, 0.16, false); b.skin = skin;
        let mut at = 0; for p in &mut self.parts { let n = p.m.verts.len(); p.m.verts.copy_from_slice(&b.verts[at..at + n]); at += n; }
        // open up AO slightly: A-pose occlusion must not look dirty once arms move
        for p in &mut self.parts { for v in &mut p.m.verts { let a = v.col[3] as f32 / 255.0; v.col[3] = ((0.22 + 0.78 * a.powf(0.9)) * 255.0) as u8 } }
        let mut out = vec![self.merged()];
        if let Some(t) = targets.first() { out.push(self.lod(1, *t)) }
        // far LODs: a single wrapped skin (parts marked last < 2 are too small to matter there)
        if targets.len() > 1 { let mut far = MeshData::new(); for p in self.parts.iter().filter(|p| p.last >= 2) { far.append(&p.m); } let w = super::shell::wrap(&far, 0.0165); for t in &targets[1..] { out.push(super::shell::shell_lod(&w, *t)) } }
        out
    }
    fn lod(&self, lod: u8, target: usize) -> MeshData {
        let ps: Vec<&Part> = self.parts.iter().filter(|p| p.last >= lod).collect();
        let sh: Vec<f32> = ps.iter().map(|p| area(&p.m).powf(0.8) * p.imp).collect(); let tot: f32 = sh.iter().sum();
        let ms: Vec<MeshData> = ps.par_iter().zip(&sh).map(|(p, s)| {
            let t = ((target as f32 * s / tot) as usize).max(if lod >= 3 { 6 } else { 10 }); if p.m.tris() <= t { return p.m.clone() }
            let r = reduce_skinned(&p.m, t); let mut r = if r.tris() < t * 3 / 2 { r } else { weld_reduce(&p.m, t, p.chart) };
            if !p.chart && area(&p.m) > 0.003 { for v in &mut r.verts { v.pos = (v.p() + v.n() * 0.0035).into() } } // cloth below loses its hollows: keep straps on top
            r
        }).collect();
        let mut o = MeshData::new(); for m in ms { o.append(&m); } o
    }
}
fn reduce_skinned(m: &MeshData, t: usize) -> MeshData {
    let Ok(ad) = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&m.verts), 32, 0) else { return m.clone() };
    let at: Vec<f32> = m.verts.iter().flat_map(|v| { let n = v.n() * 0.35; [n.x, n.y, n.z] }).collect();
    let idx = meshopt::simplify_with_attributes_and_locks(&m.idx, &ad, &at, &[1.0; 3], 12, &vec![false; m.verts.len()], t * 3, 1.0, meshopt::SimplifyOptions::None, None);
    MeshData { verts: m.verts.clone(), idx, skin: m.skin.clone() }.compact()
}
/// Collapse ignoring paint/UV seams, then give each triangle the paint its corners agree on.
fn weld_reduce(m: &MeshData, t: usize, chart: bool) -> MeshData {
    let mut ids: HashMap<[i32; 3], u32> = HashMap::new(); let mut groups: Vec<Vec<u32>> = vec![]; let mut pos: Vec<Vertex> = vec![];
    let map: Vec<u32> = m.verts.iter().enumerate().map(|(i, v)| { let k = v.pos.map(|x| (x * 4000.0).round() as i32); let id = *ids.entry(k).or_insert_with(|| { groups.push(vec![]); pos.push(*v); groups.len() as u32 - 1 }); groups[id as usize].push(i as u32); id }).collect();
    let idx: Vec<u32> = m.idx.chunks(3).map(|c| [map[c[0] as usize], map[c[1] as usize], map[c[2] as usize]]).filter(|c| c[0] != c[1] && c[1] != c[2] && c[0] != c[2]).flatten().collect();
    let Ok(ad) = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&pos), 32, 0) else { return m.clone() };
    let mut r = meshopt::simplify(&idx, &ad, t * 3, 1.0, meshopt::SimplifyOptions::None, None);
    if r.len() > t * 9 / 2 { r = meshopt::simplify_sloppy(&idx, &ad, t * 3, 1.0, None) }
    let mut o = MeshData::new(); let mut seen: HashMap<(u32, u32), u32> = HashMap::new();
    let key = |v: &Vertex| (v.mat, v.col[0] >> 2, v.col[1] >> 2, v.col[2] >> 2, v.emis, v.flags);
    for c in r.chunks(3) {
        let mut best = (0, groups[c[0] as usize][0]);
        for k in 0..3 { for g in &groups[c[k] as usize] { let kk = key(&m.verts[*g as usize]); let n = (0..3).filter(|j| groups[c[*j] as usize].iter().any(|h| key(&m.verts[*h as usize]) == kk)).count(); if n > best.0 { best = (n, *g) } } }
        let pv = m.verts[best.1 as usize];
        for k in 0..3 { let g = &groups[c[k] as usize]; let src = g.iter().copied().find(|h| key(&m.verts[*h as usize]) == key(&pv)).unwrap_or(g[0]);
            let id = *seen.entry((src, best.1 * (key(&m.verts[src as usize]) != key(&pv)) as u32)).or_insert_with(|| { let mut v = m.verts[src as usize]; v.mat = pv.mat; v.col = [pv.col[0], pv.col[1], pv.col[2], v.col[3]]; v.emis = pv.emis; v.flags = pv.flags; o.verts.push(v); o.skin.push(m.skin[src as usize]); o.verts.len() as u32 - 1 }); o.idx.push(id); }
    }
    let _ = chart; o
}

/// Limb-aligned UVs: cylinders around arms, legs and torso, box projection on caps, hands and feet. Splits vertices at chart seams.
pub fn charts(m: MeshData) -> MeshData {
    use std::f32::consts::{PI, TAU};
    let mut o = MeshData::new(); let mut seen: HashMap<(u32, u8, i8), u32> = HashMap::with_capacity(m.verts.len());
    for t in m.idx.chunks(3) {
        let v = [0, 1, 2].map(|k| m.verts[t[k] as usize]); let c = (v[0].p() + v[1].p() + v[2].p()) / 3.0; let n = (v[0].n() + v[1].n() + v[2].n()).normalize_or(Vec3::Y);
        let q = ax(c); let a = arm_co(q); let sx = if c.x < 0.0 { -1.0 } else { 1.0 };
        let arm = a.x > 0.02 && a.y > -0.11 - 0.2 * (a.x - 0.06).max(0.0) && c.y > 0.9 && q.x > 0.17; let leg = c.y < 0.90 && q.x < 0.3;
        // chart: 0 torso cyl, 1 arm cyl, 2 leg cyl, 3..5 box x/y/z, 6..8 arm box
        let (mut ch, axis, r0) = if arm && a.x < WRIST { (1u8, vec3(AD.x * sx, AD.y, 0.0), 0.055) } else if arm { (6, Vec3::Y, 0.0) } else if leg && c.y > 0.15 { (2, Vec3::Y, 0.08) } else if c.y > 0.15 { (0, Vec3::Y, 0.15) } else { (3, Vec3::Y, 0.0) };
        if ch < 3 && n.dot(axis).abs() > 0.72 { ch = 3 }
        if ch == 3 { let k = n.abs(); ch = if k.x > k.y && k.x > k.z { 3 } else if k.y > k.z { 4 } else { 5 } }
        if ch == 6 { let l = vec3(n.dot(vec3(AD.x * sx, AD.y, 0.0)), n.dot(vec3(AP.x * sx, AP.y, 0.0)), n.z).abs(); ch = if l.y > l.z { 6 } else { 7 } }
        let cyl = |p: Vec3| -> (f32, f32) { match ch { 1 => { let l = arm_co(vec3(p.x * sx, p.y, p.z)); (l.z.atan2(l.y), l.x) } 2 => ((p.x - leg_x(p.y) * sx).atan2(-p.z), -p.y), _ => (p.x.atan2(-p.z + 0.0), -p.y) } };
        let ca = if ch < 3 { cyl(c).0 } else { 0.0 };
        for k in 0..3 { let p = v[k].p(); let mut wrap = 0i8;
            let uv = match ch { 0..=2 => { let (mut a, l) = cyl(p); if a - ca > PI { a -= TAU; wrap = -1 } else if a - ca < -PI { a += TAU; wrap = 1 } vec2(a * r0, l) } 3 => vec2(p.z, -p.y), 4 => vec2(p.x, p.z), 5 => vec2(p.x, -p.y), _ => { let l = arm_co(vec3(p.x * sx, p.y, p.z)); if ch == 6 { vec2(l.z, l.x) } else { vec2(l.y, l.x) } } };
            let id = *seen.entry((t[k], ch, wrap)).or_insert_with(|| { let mut w = v[k]; let s = 1.0 / Mat::from_u8(w.mat).info().tile_m; w.uv = [uv.x * s, uv.y * s]; o.verts.push(w); if !m.skin.is_empty() { o.skin.push(m.skin[t[k] as usize]) } o.verts.len() as u32 - 1 });
            o.idx.push(id); }
    }
    o
}
