//! BRACK & DAUGHTERS "Keelhaul" pump gun: a very fat tube lying in a deep clinker-planked boat hull (the pump grip) that slides on a bright steel
//! action rod and two side bars; cartridges go in through a sliding companionway hatch on TOP of the receiver; the stock is a second hull with a
//! curved keel, closed by a riveted transom. Aim: porthole ring with a horizon wire, brass bead on a stem post.
//! The hull, rivet and rope helpers are shared with the sister gun in tac.rs.
use super::*;
use pal_core::mesh::{mix_rgb, mul_rgb, rgb};
use std::f32::consts::{FRAC_PI_2, PI};
const BORE: f32 = 0.092; const MUZZLE: f32 = 0.60; const UNDER: f32 = 0.009; const SIGHT: f32 = 0.152; const SIGHT_F: f32 = -0.050; const HW: f32 = 0.029; const R: f32 = 0.0280;
/// Top of the receiver and centre of the loading hatch.
const TOP: f32 = 0.130; const GATE_F: f32 = 0.072;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, 0.300), eject: g(HW + 0.0018, 0.097, 0.045), mag: g(0.0, TOP + 0.005, GATE_F), sight: g(0.0, SIGHT, SIGHT_F) };
/// Cream tarred line used for whippings (local colour).
pub(super) const ROPE: Pt = pt(Mat::Fabric, 0xE6D6B2, 0.2);

/// Teal paint with stronger rubbed edges than the shared TEAL_ST / TEAL_LO (same colours).
/// Oiled timber: a clear step lighter than the teal in greyscale. RUBBED is the same wood with the oil worn off, END the sawn end grain.
pub(super) const OILED: Pt = pt(Mat::WoodPainted, 0xB27A4B, 0.34); pub(super) const RUBBED: Pt = pt(Mat::WoodPainted, 0xD9AE7C, 0.0); pub(super) const END: Pt = pt(Mat::WoodPainted, 0xCB9C6B, 0.3);
pub(super) const GRIPWOOD: Pt = pt(Mat::WoodPainted, 0x7E5234, 0.34);
pub(super) const TEAL_A: Pt = Pt { wear: 0.55, ..TEAL_ST };
pub(super) const TEAL_B: Pt = Pt { wear: 0.48, ..TEAL_LO };

// ---------- Brack kit ----------
/// Boat hull along forward. Stations: (f, sheer height, keel height, half beam at the sheer, half width of the keel).
pub(super) struct Hull { pub st: Vec<[f32; 5]>, pub full: f32, pub crown: f32 }
impl Hull {
    /// Girth of plank seam k of n: a narrow sheer plank, wider ones round the bilge.
    fn seam(k: f32, n: usize) -> f32 { (k / n as f32).powf(1.3) }
    fn sec(&self, f: f32) -> [f32; 5] { let s = &self.st; let up = s[s.len() - 1][0] > s[0][0]; let i = (1..s.len() - 1).find(|&i| (s[i][0] > f) == up).unwrap_or(s.len() - 1); let (a, b) = (s[i - 1], s[i]); let t = saturate((f - a[0]) / (b[0] - a[0])); std::array::from_fn(|k| lerp(a[k], b[k], t)) }
    /// Skin point at girth t (0 sheer, 1 keel), pushed out by `o`, and its outward normal, for x > 0.
    pub fn at(&self, f: f32, t: f32, o: f32) -> (Vec3, Vec3) { self.on(self.sec(f), t, o) }
    fn on(&self, s: [f32; 5], t: f32, o: f32) -> (Vec3, Vec3) { let (sn, cs) = (t * FRAC_PI_2).sin_cos(); let d = s[1] - s[2]; let n = vec3(d * cs + 1e-4, -(s[3] - s[4]) * sn, 0.0).normalize(); (g(s[4] + (s[3] - s[4]) * cs.max(0.0).powf(self.full), s[1] - d * sn.powf(self.full), s[0]) + n * o, n) }
    /// Closed section with `n` lapped strakes per side; `lap` = plank step.
    fn ring(&self, s: [f32; 5], n: usize, lap: f32, o: f32) -> Vec<Vec3> {
        let mut r = vec![]; for k in 0..n { let t = |u: f32| Self::seam(k as f32 + u, n); r.push(self.on(s, t(0.0), o).0); if lap > 0.0 { r.push(self.on(s, t(0.55), o + lap * 0.6).0); r.push(self.on(s, t(1.0), o + lap).0) } } if lap == 0.0 { r.push(self.on(s, 1.0, o).0) }
        let l: Vec<Vec3> = r.iter().rev().map(|p| vec3(-p.x, p.y, p.z)).collect(); r.extend(l);
        if self.crown > 0.0 { let (b, c) = (s[3] + o, self.crown); for (x, y) in [(-0.90, 0.45), (-0.62, 0.86), (0.0, 1.0), (0.62, 0.86), (0.90, 0.45)] { r.push(g(b * x, s[1] + o + c * y, s[0])) } } r
    }
    /// Clinker planking, painted: every plank's lower edge stands proud and is rubbed light, the plank below starts in its shadow.
    pub fn planked(&self, n: usize, lap: f32, p: Pt) -> MeshData {
        let m = skin(&self.st.iter().map(|s| self.ring(*s, n, lap, 0.0)).collect::<Vec<_>>(), 32.0).pt(p); let mut lip = vec![]; let mut root = vec![];
        if plain() { return m }
        for s in &self.st { for k in 1..n { let t = Self::seam(k as f32, n); lip.push(self.on(*s, t, lap).0); root.push(self.on(*s, t, 0.0).0) } } let hot = mix_rgb(rgb(p.col), [255, 236, 200], p.wear);
        m.map(|v| { let q = v.p(); let q = vec3(q.x.abs(), q.y, q.z); let hit = |l: &[Vec3]| l.iter().any(|c| c.distance_squared(q) < 1e-9); if hit(&lip) { v.col[..3].copy_from_slice(&hot) } else if hit(&root) { v.col[..3].copy_from_slice(&mul_rgb(rgb(p.col), 0.42)) } })
    }
    /// Straight grain and scratches: ribbons that lie on plank k (of n, step `lap`) at height u within it, tapering to both ends. (f0, f1, k, u, width).
    pub fn grain(&self, n: usize, lap: f32, at: &[(f32, f32, usize, f32, f32)]) -> MeshData {
        let mut m = MeshData::new(); if plain() { return m } for &(f0, f1, k, u, w) in at { let o = m.verts.len() as u32; for i in 0..=4u32 { let q = i as f32 / 4.0; let hw = w * 0.5 * (0.15 + 0.85 * (q * PI).sin()); let off = lap * if u < 0.55 { u * 1.09 } else { 0.6 + (u - 0.55) * 0.89 } + 0.0007; let t = Self::seam(k as f32 + u, n);
                let (p, nn) = self.at(lerp(f0, f1, q), t, off); let up = vec3(-nn.y, nn.x, 0.0); for s in [1.0, -1.0] { m.verts.push(Vertex::new(p + up * hw * s, nn, vec2(s * hw, q * (f1 - f0)))) } if i > 0 { let b = o + i * 2 - 2; m.idx.extend([b, b + 1, b + 3, b, b + 3, b + 2]) } } }
        for t in m.idx.chunks_mut(3) { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize]); if (b.p() - a.p()).cross(c.p() - a.p()).dot(a.n()) < 0.0 { t.swap(1, 2) } } m.both()
    }
    /// Rope whipping of `n` turns between two stations.
    pub fn whip(&self, f0: f32, f1: f32, n: usize, out: f32) -> MeshData { let k = n * 2; skin(&(0..=k).map(|i| self.ring(self.sec(lerp(f0, f1, i as f32 / k as f32)), 3, 0.0, if i % 2 == 1 { out } else { out * 0.35 })).collect::<Vec<_>>(), 60.0) }
    /// Section outline (x, y), grown by `o`: transoms and butt pads.
    pub fn outline(&self, f: f32, o: f32) -> Vec<Vec2> { self.ring(self.sec(f), 5, 0.0, o).iter().map(|p| p.truncate()).collect() }
    /// Half-round strip along the girth line t (gunwales and rubbing strakes), one side.
    pub fn wale(&self, f0: f32, f1: f32, n: usize, t: f32, w: f32, h: f32) -> MeshData { strip(&(0..=n).map(|i| self.at(lerp(f0, f1, i as f32 / n as f32), t, 0.0).0).collect::<Vec<_>>(), w, h) }
    /// Copper boat nails at girth t.
    pub fn nails(&self, t: f32, o: f32, r: f32, at: &[f32]) -> MeshData { let mut m = MeshData::new(); for f in at { let (p, n) = self.at(*f, t, o); m.append(&nail(r).rz(-n.x.atan2(n.y)).at(p).both()); } m }
}
/// Weathering colours: soot at the muzzle, hand grease and tar in corners, cream undercoat and bare metal under chipped paint.
pub(super) const SOOT: u32 = 0x2C2A2E; pub(super) const GRIME: u32 = 0x3A3336;
pub(super) const UNDERCOAT: Pt = pt(Mat::MetalPainted, 0xBDB69C, 0.0); pub(super) const BARE: Pt = pt(Mat::MetalBare, 0xB4BEC4, 0.0); pub(super) const GREASE: Pt = pt(Mat::MetalPainted, 0x24373C, 0.0); pub(super) const DENT: Pt = pt(Mat::WoodPainted, 0x4E2D1C, 0.0);
thread_local! { static PLAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn plain() -> bool { PLAIN.with(|p| p.get()) }
/// Assemble with or without painted wear. `toned = false` is for pal_bake, which paints gradients, grime, chips and grain itself: every part then keeps one flat colour.
pub(super) fn with_tone(toned: bool, build: impl FnOnce(&mut Asm)) -> Asm { let old = PLAIN.with(|p| p.replace(!toned)); let mut a = Asm::default(); build(&mut a); PLAIN.with(|p| p.set(old)); a }
/// Painted value: `f(x, y, forward)` returns (brightness, dirt colour, dirt amount) per vertex. Subdivide large planes first.
pub(super) fn tone(m: MeshData, f: impl Fn(f32, f32, f32) -> (f32, u32, f32)) -> MeshData { if plain() { return m } m.map(|v| { let (k, d, a) = f(v.pos[0], v.pos[1], -v.pos[2]); let c = mul_rgb([v.col[0], v.col[1], v.col[2]], k); v.col[..3].copy_from_slice(&mix_rgb(c, rgb(d), a)); }) }
/// Chips and scratches lying on the flank x (sign picks the side): (forward, y, length, width, angle). Six triangles each, outer face only.
pub(super) fn flakes(x: f32, at: &[(f32, f32, f32, f32, f32)]) -> MeshData {
    let mut m = MeshData::new(); if plain() { return m } let s = x.signum();
    for (i, &(f, y, l, w, an)) in at.iter().enumerate() { let o = m.verts.len() as u32; let (sn, cs) = an.sin_cos(); let j = |k: usize| 0.72 + 0.28 * (((i * 7 + k * 5) % 11) as f32 / 10.0);
        for (k, (u, v)) in [(0.0f32, 0.0f32), (-0.5, 0.02), (-0.18, 0.5), (0.12, 0.24), (0.5, 0.0), (0.16, -0.5), (-0.14, -0.2)].into_iter().enumerate() { let (u, v) = (u * l * j(k), v * w * j(k + 3)); m.verts.push(Vertex::new(g(x, y + u * sn + v * cs, f + u * cs - v * sn), Vec3::X * s, vec2(u, v))); }
        for k in 0..6 { m.idx.extend([o, o + 1 + k, o + 1 + (k + 1) % 6]) } }
    for t in m.idx.chunks_mut(3) { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (b - a).cross(c - a).x * s < 0.0 { t.swap(1, 2) } } m
}
/// Brack's rarity mark: a round enamel boss (tint slot) in a brass bezel on both flanks, 2.2 cm across.
pub(super) fn enamel_boss(a: &mut Asm, x: f32, y: f32, f: f32) { a.add(turn(&[(0.0112, -0.002), (0.0112, 0.0022), (0.0088, 0.0030), (0.0086, 0.0008)], 0.0, 16).right().go(x, y, f).both().pt(DIAL)); a.add(turn(&[(0.0090, 0.0), (0.0088, 0.0016), (0.0055, 0.0027), (0.0, 0.0031)], 0.0, 16).right().go(x, y, f).both().pt(TAG)); }
/// Flat bar with softened edges along a path; `w` across x, `h` thick.
pub(super) fn strip(p: &[Vec3], w: f32, h: f32) -> MeshData { let n = p.len(); let r: Vec<Vec<Vec3>> = (0..n).map(|i| { let t = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Z); ring(p[i], Vec3::X * w * 0.5, t.cross(Vec3::X).normalize_or(Vec3::Y) * h * 0.5, 5.0, 8) }).collect(); skin(&r, 50.0) }
/// Big round-headed rivet facing +Y (40 triangles) and a small nail (18).
pub(super) fn rivet(r: f32) -> MeshData { turn(&[(r, -r * 0.3), (r, r * 0.22), (r * 0.70, r * 0.62), (0.0, r * 0.80)], 0.0, 8) }
pub(super) fn nail(r: f32) -> MeshData { turn(&[(r, -r * 0.4), (r * 0.86, r * 0.35), (0.0, r * 0.62)], 0.0, 6) }
/// Rivets on both flanks at (y, f): each one driven a little differently and sitting in its own ring of grime.
pub(super) fn studs(a: &mut Asm, x: f32, r: f32, at: &[(f32, f32)]) {
    let (mut m, mut d) = (MeshData::new(), MeshData::new());
    for (i, (y, f)) in at.iter().enumerate() { let k = i as f32 * 2.4; m.append(&rivet(r * (1.0 + 0.05 * k.sin())).ry(k).rx(0.10 * k.cos()).rz(0.08 * k.sin()).right().go(x, *y, *f).both()); d.append(&turn(&[(r * 1.55, 0.0), (r * 0.8, 0.0007)], 0.0, 9).right().go(x, y - r * 0.12, *f).both()); }
    a.add(m.pt(DIAL)); if !plain() { a.add(d.pt(GREASE)); }
}
/// Porthole ring with bolts facing the shooter and a horizon wire across the centre.
pub(super) fn porthole(a: &mut Asm, y: f32, f: f32, ri: f32, ro: f32, p: Pt) {
    a.add(hoop(ri, ro, 0.009, 0.0016, 18).fwd().go(0.0, y, f).pt(p)); let m = (ri + ro) * 0.5; for i in 0..6 { let (s, c) = ((i as f32 + 0.5) / 6.0 * 2.0 * PI).sin_cos(); a.add(nail((ro - ri) * 0.26).rx(FRAC_PI_2).go(m * c, y + m * s, f - 0.0044).pt(STEEL_DK)); }
    a.add(rod(0.0006, ri * 2.0 + 0.002, 0.0, 4).right().go(-ri - 0.001, y, f).pt(STEEL_DK));
}
/// Tiller-handle grip: curved timber with a bulbed heel in a metal shoe, brass pins and a back strap.
pub(super) fn tiller(a: &mut Asm, body: Pt, metal: Pt, top: f32, len: f32) {
    let v = vec3(0.0, 0.26, -1.0); let at = |t: f32| g(0.0, top - len * t, 0.012 - 0.074 * t + 0.026 * t * t);
    a.add(tone(grip(&[(at(0.0), 0.0165, 0.029), (at(0.14), 0.0168, 0.0250), (at(0.30), 0.0182, 0.0255), (at(0.46), 0.0192, 0.0262), (at(0.62), 0.0192, 0.0258), (at(0.78), 0.0184, 0.0256), (at(0.92), 0.0194, 0.0282)], v, 2.7, 14).pt(body), |_, y, _| (1.0, GRIME, 0.38 * saturate(1.0 - ((y - 0.004) / 0.040).powi(2)))));
    a.add(grip(&[(at(0.90), 0.0206, 0.0296), (at(1.0), 0.0218, 0.0318)], v, 2.9, 14).pt(metal)); a.add(rivet(0.0048).right().at(at(0.955) + vec3(0.0208, 0.0, 0.0)).both().pt(DIAL));
    for i in 0..5 { let c = at(0.30 + 0.105 * i as f32); a.add(plate(&slot(-c.z + 0.001, c.y, 0.026, 0.0052, 0.007, 0.0), &[], 0.0402, 0.0011).pt(OILED)); }
    a.add(strip(&(0..=6).map(|i| { let t = 0.06 + 0.84 * i as f32 / 6.0; at(t) - v.normalize() * 0.0255 }).collect::<Vec<_>>(), 0.014, 0.0045).pt(metal));
}

pub fn build() -> Built { finish(asm(true)) }
/// The unfinished parts. `asm(false)` leaves out all painted wear, for the bake.
pub fn asm(toned: bool) -> Asm { with_tone(toned, |a| {
    barrel(a); fore_end(a); receiver(a); hatch(a); sights(a); stock(a);
    tiller(a, GRIPWOOD, TEAL_B, 0.056, 0.118); trigger(a, 0.024, 0.074, 0.048, 0.037, TEAL_B, DIAL);
}) }
/// Plain tube along the barrel from f0 to f1, split only across its length (`n` pieces) so it can carry a soot gradient cheaply.
pub(super) fn gun_tube(r: f32, f0: f32, f1: f32, y: f32, n: usize) -> MeshData { let l = f1 - f0; let mut p = vec![(r * 0.8, 0.0)]; p.extend((0..=n).map(|i| (r, l * i as f32 / n as f32))); p.push((r * 0.8, l)); turn(&p, 0.0, 22).fwd().go(0.0, y, f0) }
fn barrel(a: &mut Asm) {
    let b = gun_tube(R, 0.150, 0.560, BORE, 5).pt(TEAL_B); a.add(tone(b, |_, y, f| (0.72 + 7.0 * (y - BORE), SOOT, 0.42 * smoothstep(0.44, 0.56, f))));
    // brass-bound muzzle ring, rubbed through to the steel
    a.add(tone(turn(&[(R - 0.001, 0.0), (R + 0.0024, 0.0), (R + 0.0044, 0.0024), (R + 0.0044, 0.0120), (R + 0.0052, 0.0190), (R + 0.0052, 0.0270), (R + 0.0030, 0.0300), (R - 0.001, 0.0300)], 0.0, 26).fwd().go(0.0, BORE, 0.5265).pt(DIAL), |x, y, f| (0.95, BARE.col, 0.90 * smoothstep(0.08, 0.20, blotch(x, y, f, 48.0, 14)))));
    // bollard muzzle: waisted collar with a deep, very wide bore and a brass lip
    let l = 0.044; a.add(tone(turn(&[(0.0, 0.0), (0.0298, 0.0), (0.0298, 0.008), (0.0345, 0.016), (0.0345, l - 0.008), (0.0312, l), (0.0192, l), (0.0192, 0.004), (0.0, 0.004)], 0.0018, 20).fwd().go(0.0, BORE, MUZZLE - l).pt(TEAL_B), |x, y, f| (0.90 + 6.0 * (y - BORE), SOOT, 0.70 * smoothstep(0.570, 0.598, f) * saturate(0.8 + blotch(x, y, f, 40.0, 3))))); a.add(hoop(0.0184, 0.0252, 0.006, 0.0, 20).fwd().go(0.0, BORE, MUZZLE - 0.0028).pt(DIAL));
    // its front edge is knocked back to steel in an uneven line
    if !plain() { a.add(tone(turn(&[(0.0353, l - 0.0085), (0.0322, l + 0.0004)], 0.0, 36).fwd().go(0.0, BORE, MUZZLE - l).pt(BARE), |x, y, f| (1.0, TEAL_B.col, if blotch(x, y, f, 60.0, 21) > -0.02 { 0.0 } else { 1.0 }))); }
    a.add(rod(0.0190, 0.002, 0.0, 16).fwd().go(0.0, BORE, MUZZLE - l + 0.0035).pt(VOID));
    // riveted batten along the top: the long plain tube is what the player looks down on
    a.add(plate(&rnd(&[(0.160, BORE + R - 0.002, 0.0), (0.468, BORE + R - 0.002, 0.0), (0.468, BORE + R + 0.0032, 0.0), (0.160, BORE + R + 0.0032, 0.0)], 1), &[], 0.0130, 0.0012).pt(TEAL_A)); for i in 0..3 { a.add(nail(0.0040).ry(i as f32).go(0.0, BORE + R + 0.0040, 0.205 + 0.105 * i as f32).pt(DIAL)); }
    // breech band and front lug that carries the action rod
    a.add(rod(0.0325, 0.014, 0.002, 20).fwd().go(0.0, BORE, 0.151).pt(DIAL)); a.add(rod(0.0320, 0.018, 0.002, 20).fwd().go(0.0, BORE, 0.465).pt(TEAL_A));
    a.add(plate(&rnd(&[(0.464, 0.068, 0.0), (0.464, 0.044, 0.005), (0.484, 0.044, 0.005), (0.484, 0.068, 0.0)], 2), &[], 0.022, 0.003).pt(TEAL_A)); a.add(hexnut(0.0, 0.0, 0.0, 0.0095, 0.008, DIAL).ry(FRAC_PI_2).go(0.0, 0.0525, 0.488));
}
fn blotch(x: f32, y: f32, f: f32, k: f32, seed: u32) -> f32 { pal_core::math::fbm3(vec3(x, y, f) * k, 2, seed) }
fn hull() -> Hull { let k = UNDER + 0.0078; Hull { crown: 0.0, full: 0.94, st: vec![[0.208, 0.0840, k + 0.0110, 0.0325, 0.006], [0.226, 0.0828, k + 0.0055, 0.0360, 0.005], [0.262, 0.0815, k + 0.0010, 0.0382, 0.0045], [0.300, 0.0815, k, 0.0385, 0.0045], [0.336, 0.0825, k + 0.0022, 0.0372, 0.004], [0.368, 0.0850, k + 0.0085, 0.0340, 0.0035], [0.396, 0.0885, k + 0.0195, 0.0280, 0.003], [0.418, 0.0925, k + 0.0340, 0.0190, 0.0025], [0.432, 0.0950, k + 0.0480, 0.0090, 0.002]] } }
fn fore_end(a: &mut Asm) {
    let h = hull(); a.add(tone(h.planked(4, 0.0034, OILED), |x, y, f| (1.0, GRIME, 0.46 * saturate(1.0 - ((f - 0.300) / 0.055).powi(2)) * saturate((0.078 - y) / 0.03) + 0.12 * saturate(blotch(x, y, f, 26.0, 4) * 2.0))));
    a.add(h.grain(4, 0.0034, &[(0.226, 0.330, 0, 0.62, 0.0011), (0.262, 0.392, 1, 0.30, 0.0012), (0.222, 0.306, 1, 0.62, 0.0009), (0.236, 0.352, 2, 0.35, 0.0012), (0.300, 0.384, 2, 0.66, 0.0010), (0.246, 0.340, 3, 0.40, 0.0010)]).pt(DENT)); a.add(h.grain(4, 0.0034, &[(0.320, 0.352, 1, 0.74, 0.0016), (0.250, 0.276, 2, 0.80, 0.0014)]).pt(RUBBED));
    a.add(h.wale(0.207, 0.412, 6, 0.0, 0.0066, 0.0076).both().pt(TIMBER_DK)); // gunwale
    let keel: Vec<Vec3> = h.st.iter().map(|s| g(0.0, s[2] - 0.0028, s[0])).chain([g(0.0, 0.076, 0.4405)]).collect(); a.add(strip(&keel, 0.0096, 0.0100).pt(DIAL));
    a.add(h.nails(0.085, 0.0014, 0.0030, &[0.262, 0.350]).pt(DIAL)); a.add(h.nails(0.56, 0.0018, 0.0030, &[0.300]).pt(DIAL));
    // steel transom, action rod and the two side bars running into the receiver
    a.add(slab(&h.outline(0.208, 0.0040), &[], 0.008, 0.002).go(0.0, 0.0, 0.2060).pt(TEAL_B)); a.add(rod(0.0078, 0.350, 0.001, 12).fwd().go(0.0, 0.0525, 0.135).pt(STEEL_LT));
    a.add(plate(&rrect(0.150, 0.0660, 0.130, 0.0120, 0.0, 1), &[], 0.0040, 0.0010).go(0.0290, 0.0, 0.0).both().pt(STEEL_LT)); a.add(plate(&slot(0.226, 0.0660, 0.032, 0.0160, 0.0, 0.004), &[], 0.0815, 0.0015).pt(TEAL_B)); studs(a, 0.0406, 0.0044, &[(0.0660, 0.226)]);
}
fn lean(p: Vec3) -> Vec3 { vec3(p.x * lerp(1.0, 0.76, smoothstep(0.106, 0.134, p.y)), p.y, p.z) }
fn receiver(a: &mut Asm) {
    let o = rnd(&[(-0.108, 0.060, 0.0), (-0.060, 0.050, 0.02), (0.060, 0.046, 0.01), (0.124, 0.046, 0.016), (0.152, 0.062, 0.006), (0.152, 0.112, 0.008), (0.134, TOP - 0.001, 0.012), (-0.062, TOP, 0.010), (-0.108, 0.106, 0.0)], 3);
    a.add(tone(tessellate(plate(&o, &[], HW * 2.0, 0.007), 0.065).warp(lean).pt(TEAL_A), |x, y, f| (0.50 + 4.2 * (y - 0.046), GRIME, 0.16 * saturate(blotch(x, y, f, 22.0, 2) * 2.2) + 0.25 * saturate((0.066 - y) / 0.02) * saturate(1.0 - f.abs() / 0.09))));
    // lapped lower plate with big rivets, one clipped corner
    let lap = plate(&rnd(&[(-0.104, 0.0615, 0.0), (-0.058, 0.053, 0.02), (0.068, 0.049, 0.004), (0.068, 0.082, 0.004), (-0.092, 0.082, 0.0), (-0.104, 0.072, 0.0)], 2), &[], HW * 2.0 + 0.0036, 0.0015);
    a.add(tone(tessellate(lap, 0.09).pt(TEAL_B), |x, y, f| (0.62 + 6.0 * (y - 0.050), GRIME, 0.30 * saturate(1.0 - (f + 0.005).abs() / 0.06) * saturate((0.075 - y) / 0.02) + 0.12 * saturate(blotch(x, y, f, 30.0, 6) * 2.0))));
    studs(a, HW + 0.0016, 0.0060, &[(0.0725, -0.084), (0.0705, -0.012), (0.0715, 0.056)]); studs(a, HW - 0.0002, 0.0054, &[(0.0960, 0.137)]);
    // enamel chipped to undercoat and steel: receiver corners, lap edge, and where the side bar and the thumb rub
    for s in [-1.0f32, 1.0] { a.add(flakes(s * (HW + 0.0007), &[(-0.097, 0.098, 0.022, 0.0090, 0.9), (0.145, 0.070, 0.017, 0.0078, 1.5), (0.1425, 0.1135, 0.020, 0.0074, -0.7), (0.090, 0.0800, 0.026, 0.0026, 0.0), (0.016, 0.0850, 0.014, 0.0026, 0.0)]).pt(UNDERCOAT));
        a.add(flakes(s * (HW + 0.0013), &[(-0.097, 0.0985, 0.015, 0.0056, 0.9), (0.1455, 0.0697, 0.011, 0.0048, 1.5), (0.1430, 0.1138, 0.013, 0.0044, -0.7), (0.092, 0.0800, 0.018, 0.0013, 0.0), (0.112, 0.0900, 0.030, 0.0009, 0.5), (0.118, 0.0860, 0.020, 0.0008, 0.42), (-0.020, 0.0900, 0.024, 0.0009, -0.3)]).pt(BARE));
        a.add(flakes(s * (HW + 0.0025), &[(0.062, 0.0790, 0.011, 0.0044, -0.7), (-0.088, 0.0800, 0.012, 0.0030, 0.1), (0.030, 0.0520, 0.018, 0.0030, -0.05), (-0.044, 0.0620, 0.028, 0.0009, 0.4)]).pt(BARE)); }
    // slot in which the side bar runs
    a.add(plate(&rrect(0.115, 0.0660, 0.078, 0.0165, 0.004, 2), &[], HW * 2.0 + 0.0014, 0.0).pt(VOID));
    // ejection port
    let p = S.eject; let (y, f) = (p.y, -p.z);
    a.add(plate(&clip_rect(f, y, 0.078, 0.025, 0.008), &[clip_rect(f, y, 0.067, 0.0155, 0.0055)], 0.0036, 0.0009).go(HW, 0.0, 0.0).pt(DIAL)); a.add(plate(&rrect(f, y, 0.069, 0.017, 0.0, 1), &[], 0.0012, 0.0).go(HW + 0.0001, 0.0, 0.0).pt(VOID)); a.add(plate(&rrect(f - 0.010, y, 0.045, 0.0125, 0.0025, 1), &[], 0.0024, 0.0008).go(HW + 0.0006, 0.0, 0.0).pt(STEEL_LT));
    // left flank: builder's plate
    a.add(plate(&clip_rect(0.045, 0.098, 0.078, 0.024, 0.008), &[], 0.0024, 0.0009).go(-HW, 0.0, 0.0).pt(DIAL)); stakes(a, -HW - 0.0012, 0.098, 0.045, 0.017, BAND[2]); for f in [0.014, 0.076] { a.add(nail(0.0026).rz(FRAC_PI_2).go(-HW - 0.0011, 0.095, f).pt(STEEL_DK)); }
    enamel_boss(a, HW, 0.0985, -0.0560);
    // hammer spur
    a.add(plate(&rnd(&[(-0.070, 0.112, 0.0), (-0.070, 0.127, 0.004), (-0.088, 0.134, 0.012), (-0.106, 0.139, 0.002), (-0.108, 0.134, 0.002), (-0.094, 0.124, 0.008), (-0.092, 0.108, 0.0)], 3), &[], 0.011, 0.002).pt(STEEL_LT)); for i in 0..3 { a.add(block(0.0125, 0.0022, 0.0022, 0.0).rx(0.3).go(0.0, 0.1372 - 0.0012 * i as f32, -0.1035 + 0.0045 * i as f32).pt(DIAL)); }
}
/// Loading hatch on top: brass coaming, a cartridge lying in the well, and a teal companionway slide half open behind it.
fn hatch(a: &mut Asm) {
    let f = GATE_F; a.add(deck(&rrect(0.0, f, 0.0385, 0.104, 0.009, 3), &[rrect(0.0, f, 0.0245, 0.088, 0.006, 2)], 0.010, 0.0018).go(0.0, TOP, 0.0).pt(DIAL)); a.add(deck(&rrect(0.0, f, 0.026, 0.090, 0.0, 1), &[], 0.002, 0.0).go(0.0, TOP + 0.0004, 0.0).pt(VOID));
    a.add(rod(0.0092, 0.046, 0.0016, 12).fwd().go(0.0, TOP + 0.0012, f - 0.006).pt(BAND[0])); a.add(turn(&[(0.0, 0.0), (0.0103, 0.0), (0.0103, 0.003), (0.0096, 0.003), (0.0096, 0.016), (0.0, 0.016)], 0.0008, 12).fwd().go(0.0, TOP + 0.0012, f - 0.021).pt(DIAL));
    a.add(deck(&rrect(0.0, f - 0.033, 0.0345, 0.044, 0.003, 1), &[], 0.0055, 0.0016).go(0.0, TOP + 0.0072, 0.0).pt(TEAL_A)); for i in 0..3 { a.add(block(0.0225, 0.0026, 0.0036, 0.0008).go(0.0, TOP + 0.0106, f - 0.045 + 0.0095 * i as f32).pt(DIAL)); }
}
fn sights(a: &mut Asm) {
    let (y, f) = (S.sight.y, -S.sight.z); porthole(a, y, f, 0.0112, 0.0178, DIAL);
    a.add(plate(&rnd(&[(f - 0.018, TOP - 0.004, 0.0), (f + 0.026, TOP - 0.004, 0.0), (f + 0.0075, y - 0.0085, 0.006), (f - 0.0075, y - 0.0085, 0.003)], 2), &[], 0.022, 0.003).pt(TEAL_B)); a.add(rivet(0.0036).right().go(0.0106, TOP + 0.0035, f + 0.002).both().pt(DIAL));
    // stem post and bead on the front lug
    a.add(plate(&rnd(&[(0.460, BORE + R - 0.002, 0.0), (0.486, BORE + R - 0.002, 0.0), (0.482, 0.128, 0.010), (0.486, y - 0.003, 0.0), (0.481, y - 0.003, 0.0), (0.472, 0.130, 0.012)], 2), &[], 0.0058, 0.0014).pt(TEAL_A)); a.add(pal_core::mesh::sphere(0.0036, 8).go(0.0, y - 0.0016, 0.4835).pt(DIAL));
}
fn keel_stock() -> Hull { Hull { crown: 0.0085, full: 0.86, st: vec![[-0.098, 0.0985, 0.0600, 0.0225, 0.006], [-0.118, 0.0955, 0.0520, 0.0195, 0.005], [-0.142, 0.0925, 0.0350, 0.0195, 0.005], [-0.168, 0.0912, 0.0115, 0.0222, 0.005], [-0.196, 0.0930, -0.0070, 0.0248, 0.005], [-0.228, 0.0972, -0.0160, 0.0260, 0.005], [-0.262, 0.1020, -0.0125, 0.0260, 0.005], [-0.297, 0.1070, 0.0040, 0.0245, 0.005]] } }
fn stock(a: &mut Asm) {
    let h = keel_stock(); a.add(tone(h.planked(4, 0.0032, OILED), |x, y, f| (1.0, GRIME, 0.40 * smoothstep(-0.175, -0.125, f) + 0.12 * saturate(blotch(x, y, f, 24.0, 9) * 2.0))));
    a.add(h.grain(4, 0.0032, &[(-0.150, -0.262, 0, 0.55, 0.0012), (-0.186, -0.290, 0, 0.85, 0.0010), (-0.160, -0.270, 1, 0.36, 0.0013), (-0.205, -0.288, 1, 0.66, 0.0010), (-0.168, -0.262, 2, 0.34, 0.0012), (-0.214, -0.290, 2, 0.62, 0.0011), (-0.196, -0.276, 3, 0.40, 0.0010)]).pt(DENT)); a.add(h.grain(4, 0.0032, &[(-0.252, -0.284, 1, 0.80, 0.0018), (-0.226, -0.250, 2, 0.84, 0.0015), (-0.268, -0.291, 0, 0.30, 0.0016)]).pt(RUBBED)); a.add(h.whip(-0.1085, -0.1330, 4, 0.0038).pt(ROPE));
    let keel: Vec<Vec3> = h.st.iter().skip(2).map(|s| g(0.0, s[2] - 0.0026, s[0])).collect(); a.add(strip(&keel, 0.0110, 0.0100).pt(DIAL));
    let comb: Vec<Vec3> = h.st.iter().skip(2).map(|s| g(0.0, s[1] + h.crown, s[0])).collect(); a.add(strip(&comb, 0.0170, 0.0046).pt(TEAL_B)); for f in [-0.155, -0.185] { a.add(rivet(0.0040).go(0.0, h.sec(f)[1] + h.crown + 0.0018, f).pt(DIAL)); }
    a.add(h.nails(0.085, 0.0014, 0.0030, &[-0.235]).pt(DIAL)); a.add(h.nails(0.56, 0.0018, 0.0030, &[-0.200, -0.272]).pt(DIAL));
    // butt: sawn end grain with its growth rings, bound by a thin steel band; a small bolted pad in the middle
    a.add(slab(&h.outline(-0.297, 0.0044), &[], 0.0070, 0.0020).go(0.0, 0.0, -0.2985).pt(TEAL_B)); a.add(tone(slab(&h.outline(-0.297, 0.0010), &[], 0.0160, 0.0036).go(0.0, 0.0, -0.3070).pt(END), |x, y, f| (1.0, GRIME, 0.10 + 0.25 * saturate(blotch(x, y, f, 50.0, 5) * 2.0))));
    for (i, rr) in [0.0080, 0.0150, 0.0225, 0.0310, 0.0400, 0.0500, 0.0600].into_iter().enumerate() { a.add(growth(&h, vec2(0.0035, 0.0500), rr, 0.0010 + 0.0002 * (i % 3) as f32)); }
    a.add(tone(slab(&rnd(&[(-0.0170, 0.0280, 0.008), (0.0170, 0.0280, 0.008), (0.0190, 0.0850, 0.008), (-0.0190, 0.0850, 0.008)], 3), &[], 0.0110, 0.0032).go(0.0, 0.0, -0.3172).pt(RUBBER), |x, y, f| (1.0, 0x8A8580, 0.22 * saturate(0.3 + blotch(x, y, f, 45.0, 11)))));
    for i in 0..3 { a.add(block(0.0270, 0.0056, 0.0030, 0.0).go(0.0, 0.0430 + 0.0135 * i as f32, -0.3228).pt(COAL)); }
}
/// One growth ring on the sawn butt, facing the shooter, kept inside the section.
fn growth(h: &Hull, c: Vec2, r: f32, w: f32) -> MeshData {
    let o = h.outline(-0.297, -0.0035); let inside = |p: Vec2| (0..o.len()).filter(|&i| { let (a, b) = (o[i], o[(i + 1) % o.len()]); (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x }).count() % 2 == 1;
    let mut m = MeshData::new(); if plain() { return m } let n = 22; for i in 0..n { let q = |k: usize, d: f32| { let (s, k) = (k as f32 / n as f32 * 2.0 * PI).sin_cos(); let e = r * (1.0 + 0.05 * (3.0 * s + r * 90.0).sin()) + d; c + vec2(k * e * 0.62, s * e) }; let v = [q(i, -w * 0.5), q(i + 1, -w * 0.5), q(i + 1, w * 0.5), q(i, w * 0.5)]; if !v.iter().all(|p| inside(*p)) || (v[0].y > 0.028 && v[0].y < 0.085 && v[0].x.abs() < 0.015) { continue }
        let b = m.verts.len() as u32; for p in v { m.verts.push(Vertex::new(p.extend(0.3157), Vec3::Z, p)) } m.idx.extend([b, b + 2, b + 1, b, b + 3, b + 2]); }
    for t in m.idx.chunks_mut(3) { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (b - a).cross(c - a).z < 0.0 { t.swap(1, 2) } } m.pt(DENT)
}

