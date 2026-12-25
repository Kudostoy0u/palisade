//! Props that only region `kerf` uses (Kerfwood, The Slipway, the lobby). Registered as `kerf/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
//! Long things run along X. `deck`, `house`, `bridge_*` have their walking surface at y = 0 and hang from a tree; everything else stands on the ground.
//! Tint (bit0): the needles of the larches (keep it pale), the painted board ends and the canvas of the stacks.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const HONEY: S = s(Mat::WoodRough, 0xBB8450);
const HONEY_D: S = s(Mat::WoodRough, 0x8E6340);
const SAWN: S = s(Mat::WoodRough, 0xEBCB98);
const SAWN_D: S = s(Mat::WoodRough, 0xD3AA70);
const SHAKE: S = s(Mat::Shingle, 0x93806F);
const BARK: S = s(Mat::Bark, 0x9A705A);
const ROPE: S = s(Mat::Fabric, 0xDCC79E);
const CANVAS: S = s(Mat::Fabric, 0xE0A83A);
const CLOTH: S = s(Mat::Fabric, 0xF4F1EA).tint();
const IRON: S = s(Mat::MetalPainted, 0x4A5162);
const BLADE: S = s(Mat::MetalBare, 0xD5DBDF);
/// The blade in the gable: painted, or it mirrors the sky and turns blue.
const SIGN: S = s(Mat::MetalPainted, 0xDCE2E4);
/// Cut ends of logs: no plank joints there.
const CUT: S = s(Mat::Flat, 0xE8C690);
const CUT_D: S = s(Mat::Flat, 0xD0A66E);
const STONE: S = s(Mat::StoneBlock, 0xC9C6BC);

// ---------------------------------------------------------------- larches
const DARK_N: [u8; 3] = [170, 102, 38];
const MID_N: [u8; 3] = [214, 138, 44];
const LITE_N: [u8; 3] = [242, 186, 78];
/// Opaque middle of the leaf card, for solid far crowns.
const SOLID: Vec2 = Vec2::new(0.49, 0.45);

/// Larches with small twigs. `false` brings back the boughs that were one big needle card each.
const TWIGS: bool = true;
/// Spacing of the needles or small twigs in a comb against their length, and how much longer the hanging ones are.
const PITCH: f32 = 0.28;
const HANG: f32 = 2.1;
/// Length of a needle bundle on the young trees, for a tree of 1 m; grows with the root of the height.
const NEEDLE: f32 = 0.066;

/// A golden larch: straight stem, level airy boughs with hanging twigs, tips lifting. `y0` = lowest living bough, `snag` = dead limbs below it.
struct Larch { seed: i32, h: f32, r: f32, y0: f32, tiers: usize, n: usize, reach: f32, snag: usize, flare: f32 }
struct Bough { o: Vec3, d: Vec3, len: f32, up: f32, sag: f32, t: f32, j: f32 }
impl Bough {
    fn at(&self, s: f32) -> Vec3 { self.o + self.d * self.len * s + Vec3::Y * self.len * (self.up * s - self.sag * s * s + 0.75 * self.sag * s.powi(4)) }
    fn side(&self) -> Vec3 { self.d.cross(Vec3::Y) }
    /// Side branch leaving at `s`, turned by `a`, as long as `k` of what is left of the bough.
    fn child(&self, s: f32, a: f32, k: f32) -> Bough { Bough { o: self.at(s), d: Quat::from_rotation_y(a) * self.d, len: self.len * (1.0 - s) * k, up: self.up * 0.3 - 0.02, sag: self.sag * 0.9, t: self.t, j: (self.j * 7.3 + a).fract() * 0.5 } }
}
fn hd(a: f32) -> Vec3 { vec3(a.cos(), 0.0, a.sin()) }
impl Larch {
    fn axis(&self, y: f32) -> Vec3 { let t = (y / self.h).max(0.0); vec3(0.045 * self.h * t.powf(1.8) + self.r * 0.22 * (y * 0.33 + self.seed as f32).sin() * t, y, self.r * 0.22 * (y * 0.27 + self.seed as f32 * 2.0).cos() * t) }
    fn rad(&self, y: f32) -> f32 { self.r * (1.0 - 0.95 * saturate(y / self.h)).max(0.02).powf(0.95) }
    fn boughs(&self, tiers: usize, n: usize) -> Vec<Bough> {
        let mut o = vec![]; for i in 0..tiers { let t = i as f32 / (tiers - 1) as f32; let y = lerp(self.y0, self.h * 0.965, t.powf(0.88)); let prof = (0.62 + 1.7 * t).min(1.0) * (1.0 - t).powf(0.72) + 0.07;
            let m = ((n as f32) * lerp(1.0, 0.62, t)).round().max(3.0) as usize; for b in 0..m { let q = i as i32 * 37 + b as i32; let h = |c: i32| hash2(q, c, self.seed as u32); let a = i as f32 * 2.4 + (b as f32 + (h(1) - 0.5) * 0.6) / m as f32 * TAU;
                let y = y + (h(2) - 0.5) * (self.h - self.y0) / tiers as f32 * 0.9; let len = self.reach * prof * lerp(0.74, 1.14, h(3)) * if h(4) > 0.92 && t < 0.6 { 0.5 } else { 1.0 };
                o.push(Bough { o: self.axis(y), d: hd(a), len, up: lerp(0.10, 0.62, t * t) + (h(5) - 0.5) * 0.14, sag: lerp(0.40, 0.18, t), t, j: h(6) - 0.5 }) } }
        o }
    fn col(&self, x: f32) -> [u8; 3] { if x < 0.5 { mix_rgb(DARK_N, MID_N, x * 2.0) } else { mix_rgb(MID_N, LITE_N, x * 2.0 - 1.0) } }
    fn wind(&self, y: f32, s: f32) -> u8 { let h = saturate(y / self.h); (80.0 * h * h + 85.0 * s * s * h.sqrt()).min(200.0) as u8 }
    /// Needle card strip along `path`; `lit` = colour at root and tip.
    fn strip(&self, m: &mut MeshData, b: &Bough, path: &[Vec3], side: Vec3, hw: f32, lit: (f32, f32), cols: u32) {
        let n = path.len(); let k0 = m.verts.len() as u32; let mut sd = side; for i in 0..n { let tn = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y); sd = (sd - tn * sd.dot(tn)).normalize_or(tn.any_orthonormal_vector()); let c = sd.cross(tn); let nn = if c.y < 0.0 { -c } else { c }; let f = i as f32 / (n - 1) as f32;
            for c in 0..=cols { let e = c as f32 / cols as f32 * 2.0 - 1.0; let q = if cols > 1 { e.abs() } else { 0.0 }; let w = hw * (0.75 + 0.35 * (f * PI).sin() - 0.35 * f); let p = path[i] + sd * e * w - nn * w * 0.42 * q; let x = saturate(lerp(lit.0, lit.1, f) + 0.14 * b.t + 0.26 * b.j);
                let col = self.col(x); let mut v = Vertex::new(p, b.d * 0.5 + Vec3::Y * 0.66 + nn * 0.6 + sd * e * 0.3, vec2(e * 0.5 + 0.5, 1.0 - f)); v.mat = Mat::Needles as u8; v.col = [col[0], col[1], col[2], 255]; v.wind = self.wind(p.y, 0.3 + 0.7 * f); v.flags = 1; m.verts.push(v) } }
        let w = cols + 1; for i in 0..n as u32 - 1 { for c in 0..cols { let a = k0 + i * w + c; m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]) } } }
    /// A comb of small twigs along one side of `path`: the needle card stands across the path and repeats once per `pitch` metres, so the size of a needle does not depend on the size of the bough.
    /// `out(f)` = from the path to the twig tips at `f` of its length, `lean` = how far the tips point ahead. Two triangles per step of the path, however many twigs there are.
    fn comb(&self, m: &mut MeshData, b: &Bough, path: &[Vec3], out: impl Fn(f32) -> Vec3, lean: f32, pitch: f32, lit: (f32, f32)) {
        let n = path.len(); let k0 = m.verts.len() as u32; let whole: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum(); let reps = (whole / pitch).round().max(1.0); let u0 = (b.j * 7.0 + path[0].y).fract(); let mut run = 0.0;
        for i in 0..n { if i > 0 { run += path[i].distance(path[i - 1]) } let f = run / whole.max(1e-3); let along = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(b.d); let o = out(f); let nn = { let c = along.cross(o).normalize_or(Vec3::Y); if c.y < 0.0 { -c } else { c } };
            for e in [0.0f32, 1.0] { let p = path[i] + (o + along * o.length() * lean) * e; let c = self.col(saturate(lerp(lit.0, lit.1, 0.45 * f + 0.55 * e) + 0.14 * b.t + 0.26 * b.j)); let mut v = Vertex::new(p, b.d * 0.35 + Vec3::Y * 0.66 + nn * 0.45 + o.normalize_or(Vec3::Y) * 0.45 * e, vec2(u0 + (f + 0.05 * (f * 8.0 + b.j * 9.0).sin()) * reps, 1.0 - e));
                v.mat = Mat::Needles as u8; v.col = [c[0], c[1], c[2], (255.0 * lerp(0.62, 1.0, (0.3 + 0.7 * f) * (0.4 + 0.6 * e))) as u8]; v.wind = self.wind(p.y, 0.25 + 0.55 * f + 0.2 * e); v.flags = 1; m.verts.push(v) } }
        for i in 0..n as u32 - 1 { let a = k0 + i * 2; m.idx.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]) } }
    /// One bough with its twigs: a comb to the left and to the right, falling a little, and a curtain of long hanging twigs below. `n` = points along the bough, `hang` - 1 = pieces of the curtain, `w` = length of the twigs, `pitch` = their spacing.
    fn bough(&self, m: &mut MeshData, b: &Bough, n: usize, hang: usize, w: f32, pitch: f32) {
        let pts = |n: usize, a: f32, z: f32| -> Vec<Vec3> { (0..n).map(|i| b.at(lerp(a, z, i as f32 / (n - 1) as f32))).collect() }; let sd = b.side(); let shape = |f: f32| w * (0.55 + 1.6 * f).min(1.0) * (1.0 - f * f * 0.55);
        for sg in [-1.0f32, 1.0] { let tilt = 0.30 + 0.5 * sg * b.j; self.comb(m, b, &pts(n, 0.05, 1.0), |f| (sd * sg - Vec3::Y * tilt) * shape(f) * (1.0 + 0.28 * (f * 9.0 + sg + b.j * 20.0).sin()), 0.80, pitch, (0.24, 1.0)) }
        // every piece of the curtain hangs at its own angle and gets shorter or longer on its way out: no straight hem
        for q in 0..hang - 1 { let h = |c: i32| hash2((b.j * 9973.0) as i32 + q as i32 * 17, c, self.seed as u32); let step = 0.80 / (hang - 1) as f32; let s0 = 0.12 + step * q as f32; let tail = 1.0 - 0.45 * (s0 + step); let l = [w * HANG * lerp(0.45, 1.25, h(1)), w * HANG * lerp(0.40, 1.15, h(2)) * tail]; let sway = [(h(3) - 0.5) * 1.5, (h(4) - 0.5) * 1.5]; let fwd = [lerp(-0.35, 0.25, h(5)), lerp(0.05, 0.75, h(6))];
            let o = [0, 1].map(|e| (b.d * fwd[e] + sd * sway[e] - Vec3::Y).normalize_or(Vec3::NEG_Y) * l[e]); self.comb(m, b, &[b.at(s0), b.at((s0 + step * 1.2).min(1.0))], |f| o[0].lerp(o[1], f), 0.0, pitch, (0.20 + 0.10 * h(7), 0.66 + 0.24 * h(8))) } }
    /// A twig set with needles of length `nl` on two sides, in a flat V.
    fn brush(&self, m: &mut MeshData, b: &Bough, path: &[Vec3], sd: Vec3, nl: f32) { for sg in [-1.0f32, 1.0] { self.comb(m, b, path, |f| (sd * sg - Vec3::Y * (0.35 + 0.4 * sg * b.j)) * nl * (0.75 + 0.9 * f).min(1.0) * (1.0 - 0.45 * f * f), 0.85, nl * PITCH, (0.26, 0.98)) } }
    /// Thin wood of a young bough, three sides, running out to a point. 9 triangles.
    fn stick(&self, m: &mut MeshData, b: &Bough, r: f32) {
        let k0 = m.verts.len() as u32; let sd = b.side(); for (i, (s, r)) in [(0.0f32, r), (0.45, r * 0.6), (0.95, 0.0)].into_iter().enumerate() { let c = b.at(s); for q in 0..if i < 2 { 3 } else { 1 } { let a = q as f32 * TAU / 3.0 + 0.5; let n = sd * a.cos() + Vec3::Y * a.sin(); let mut v = Vertex::new(c + n * r, n, vec2(q as f32 * 0.1, s * b.len)); v.mat = Mat::Bark as u8; v.col = [128, 84, 50, 255]; v.wind = self.wind(c.y, 0.25 + 0.55 * s); m.verts.push(v) } }
        for q in 0..3u32 { let (a, b) = (k0 + q, k0 + (q + 1) % 3); m.idx.extend([a, b, a + 3, b, b + 3, a + 3, a + 3, b + 3, k0 + 6]) } }
    /// Crown of small twigs, drawn with the same budget for the big trees as the old one; a tree under 10 m gets its own layout.
    fn twigs(&self, k: &mut K, m: &mut MeshData) {
        let hi = k.lod == 0; let young = self.h < 10.0;
        for b in if young { self.boughs(self.tiers + 1, if self.h > 5.0 { self.n - 1 } else { self.n }) } else { self.boughs(self.tiers, if hi { self.n } else { self.n * 3 / 4 }) } {
            if !young { let w = b.len * 0.17 + 0.16; let p = w * PITCH; let n = if hi { 5 } else { 2 }; self.bough(m, &b, n, if hi { 5 } else { 4 }, w * if hi { 1.0 } else { 1.12 }, p);
                if hi { for (i, sg) in [(0, 1.0f32), (1, -1.0), (2, 1.0)] { if b.len < 0.7 { break } let q = b.child(0.24 + 0.2 * i as f32 + 0.06 * b.j, sg * (0.75 + b.j * 0.4), 0.74); let sd = q.side(); let w = q.len * 0.2 + 0.12; for sg in [-1.0f32, 1.0] { self.comb(m, &q, &[q.at(0.0), q.at(0.5), q.at(1.0)], |f| (sd * sg - Vec3::Y * 0.4) * w * (0.6 + 0.9 * f).min(1.0) * (1.0 - 0.6 * f * f), 0.75, w * PITCH, (0.26, 0.96)) } }
                    if b.t < 0.5 { k.cone(b.at(0.0), b.at(0.5), self.r * 0.10, self.r * 0.03, 4, BARK.k(0.85)) } }
                continue }
            let w = 0.105 * b.len + 0.030 * self.h.sqrt() * (0.5 + 0.5 * b.len / self.reach); let pitch = w * 0.19;
            if hi { self.stick(m, &b, self.r * 0.13); let sd = b.side(); let nl = NEEDLE * self.h.sqrt() * lerp(1.0, 0.8, b.t); let h = |i: usize, c: i32| hash2((b.j * 9973.0) as i32 + i as i32 * 17, c, self.seed as u32);
                self.bough(m, &b, 3, 3, w * 0.92, pitch); let side = if b.t > 0.75 { 2 } else { 3 };
                for i in 0..side { let q = b.child(0.20 + 0.19 * i as f32 + 0.08 * h(i, 1), if i % 2 == 0 { 1.0 } else { -1.0 } * lerp(0.60, 1.05, h(i, 2)), lerp(0.62, 0.86, h(i, 3))); self.brush(m, &q, &[q.at(0.0), q.at(1.0)], q.side(), nl) }
                // hanging twigs, each at its own angle: what makes a larch airy
                for i in 0..side { let o = b.at(0.30 + 0.27 * i as f32 + 0.12 * h(i, 4)) + sd * (h(i, 5) - 0.5) * b.len * 0.16; let l = (0.20 * b.len + 0.06 * self.h.sqrt()) * lerp(0.75, 1.40, h(i, 6)); let e = o - Vec3::Y * l + (b.d * lerp(-0.1, 0.55, h(i, 7)) + sd * (h(i, 8) - 0.5) * 0.8) * l; self.brush(m, &b, &[o, e], hd(h(i, 9) * TAU), nl * 0.92) } }
            else { self.bough(m, &b, 2, 3, w * 1.35, pitch) } }
        // leader: the same twigs around the top of the stem, pointing up; a young stem has some all the way down
        let l = self.h * 0.055 + 0.35; let y = self.h * 0.93; let b = Bough { o: self.axis(y), d: Vec3::Y, len: 1.0, up: 0.0, sag: 0.0, t: 1.0, j: 0.2 }; let w = if young { 0.055 * self.h.sqrt() } else { l * 0.3 };
        let at = |t: f32| self.axis(y) + Vec3::Y * (l - w * 0.66) * t; for i in 0..4 { let d = hd(i as f32 * 1.57 + 0.4); self.comb(m, &b, &if hi && young { vec![at(-0.2), at(0.4), at(1.0)] } else { vec![at(0.0), at(1.0)] }, |f| d * w * (1.15 - 0.70 * f) * (1.0 + 0.3 * (i as f32 * 2.0 + f * 5.0).sin()), 1.2, w * PITCH, (0.4, 1.0)) }
        if young { let n = if hi { 20 } else { 8 }; for i in 0..n { let t = (i as f32 + 0.5) / n as f32; let y = lerp(self.y0 * 0.55, self.h * 0.90, t); let d = hd(i as f32 * 2.4 + 0.9); let w = 0.075 * self.h.sqrt() * (1.0 - 0.4 * t) * if hi { 1.0 } else { 1.5 }; let q = Bough { o: self.axis(y), d, len: w, up: 0.5, sag: 0.2, t, j: hash2(i, 5, self.seed as u32) - 0.5 };
            let p = [self.axis(y), self.axis(y + w * 0.9)]; self.comb(m, &q, &p, |_| d * w * 1.8, 0.35, w * 0.22, (0.2, 0.85)) } }
    }
    fn draw(&self, k: &mut K) {
        let hi = k.lod == 0; let slim = TWIGS && self.h < 10.0; let segs = [if slim { 9usize } else { 14 }, if slim { 6 } else { 8 }, 5][k.lod as usize]; let rows = [if slim { 12usize } else { 16 }, 7, 3][k.lod as usize]; let us = lin(0.0, TAU, segs); let vs: Vec<f32> = lin(0.0, 1.0, rows).iter().map(|t| lerp(-0.5, self.h * 0.99, t.powf(1.7))).collect(); let fl = self.flare;
        let trunk = grid(&us, &vs, 70.0, |u, y| { let a = -u; let e = (-(y.max(-0.3)) / (self.r * 1.9)).exp() * fl; let rr = self.rad(y) * (1.0 + e * (0.35 + 0.65 * (0.5 + 0.5 * (a * 5.0 + self.seed as f32).cos()).powf(1.4)) + 0.03 * (a * 7.0 + y).sin()); self.axis(y) * vec3(1.0, 0.0, 1.0) + vec3(a.cos() * rr, y, a.sin() * rr) }); k.put(trunk, BARK);
        if k.lod < 2 { for i in 0..self.snag { let y = lerp(self.y0 * 0.62, self.y0 * 1.02, i as f32 / self.snag as f32); if self.h > 20.0 && y < 11.9 { continue } /* a room may hang there */ let d = hd(i as f32 * 2.4 + 1.0); let o = self.axis(y); let l = self.r * (1.0 + 1.6 * hash2(i as i32, 9, self.seed as u32)); k.cone(o + d * self.rad(y) * 0.7, o + d * (self.rad(y) + l) - Vec3::Y * l * 0.22, self.r * 0.085, self.r * 0.03, 5, BARK.k(0.92)) } }
        let mut m = MeshData::new();
        if TWIGS && (k.lod < 2 || self.h < 20.0) { if k.lod < 2 { self.twigs(k, &mut m) } else { let tiers = (self.tiers * 7 / 10).max(5); for b in self.boughs(tiers, if self.h < 10.0 { 5 } else { 4 }) { let w = b.len * 0.24 + 0.095 * self.h.sqrt(); let sd = b.side(); let p = [b.at(0.02), b.at(1.0)]; for sg in [-1.0f32, 1.0] { self.comb(&mut m, &b, &p, |f| (sd * sg * 0.75 - Vec3::Y) * w * (1.25 - 0.5 * f), 0.35, w * PITCH, (0.22, 0.86)) } } } }
        else if k.lod < 2 { for b in self.boughs(self.tiers, if hi { self.n } else { self.n * 3 / 4 }) { let sd = b.side(); let hw = b.len * 0.20 + 0.16;
            if hi { let p: Vec<Vec3> = (0..5).map(|i| b.at(0.06 + 0.94 * i as f32 / 4.0)).collect(); self.strip(&mut m, &b, &p, sd, hw, (0.05, 0.86), 2);
                for (i, sg) in [(0, 1.0f32), (1, -1.0), (2, 1.0)] { if b.len < 0.7 { break } let s0 = 0.24 + 0.2 * i as f32 + 0.06 * b.j; let o = b.at(s0); let d = Quat::from_rotation_y(sg * (0.75 + b.j * 0.4)) * b.d; let l = b.len * (1.0 - s0) * 0.74; let q = Bough { o, d, len: l, up: b.up * 0.3 - 0.02, sag: b.sag * 0.9, t: b.t, j: b.j }; let p = [q.at(0.0), q.at(0.5), q.at(1.0)]; self.strip(&mut m, &q, &p, q.side(), l * 0.24 + 0.12, (0.2, 0.92), 2) }
                // twigs hang from the bough: what makes a larch airy instead of solid
                for i in 0..2 { let o = b.at(0.42 + 0.34 * i as f32); let l = 0.16 * b.len + 0.28; self.strip(&mut m, &b, &[o, o - Vec3::Y * l * 0.6 + b.d * l * 0.16, o - Vec3::Y * l * 1.1 + b.d * l * 0.42], sd, l * 0.36, (0.10, 0.56), 1) }
                if b.t < 0.5 { k.cone(b.at(0.0), b.at(0.5), self.r * 0.10, self.r * 0.03, 4, BARK.k(0.85)) } }
            else { self.strip(&mut m, &b, &[b.at(0.04), b.at(0.55), b.at(1.0)], sd, hw * 1.75, (0.06, 0.86), 2); let o = b.at(0.6); let l = 0.2 * b.len + 0.3; self.strip(&mut m, &b, &[o, o - Vec3::Y * l + b.d * l * 0.3], sd, l * 0.6, (0.1, 0.5), 1) } } }
        else { // far: every bough a solid tooth, gold at the point, brown in the notch
            let tiers = (self.tiers * 6 / 10).max(5); for b in self.boughs(tiers, 6) { let c = |x: f32| self.col(saturate(x + 0.12 * b.t + 0.2 * b.j)); let half = 0.52; let top = self.axis(b.o.y + b.len * 0.42 + 0.3); let nt = |sg: f32| self.axis(b.o.y) + Quat::from_rotation_y(sg * half) * b.d * b.len * 0.55 - Vec3::Y * b.len * 0.16; let k0 = m.verts.len() as u32;
                for (p, c) in [(top, c(0.45)), (nt(-1.0), c(0.16)), (b.at(1.02), c(0.78)), (nt(1.0), c(0.16))] { let mut v = Vertex::new(p, b.d * 0.9 + Vec3::Y * 0.6, SOLID); v.mat = Mat::Leaves as u8; v.col = [c[0], c[1], c[2], 255]; v.wind = self.wind(p.y, 0.6); v.flags = 1; m.verts.push(v) }
                m.idx.extend([k0, k0 + 1, k0 + 2, k0, k0 + 2, k0 + 3, k0, k0 + 2, k0 + 1, k0, k0 + 3, k0 + 2]) } }
        // leader
        let y = self.h * 0.93; for i in 0..if TWIGS && k.lod < 2 { 0 } else { 2 } { let b = Bough { o: self.axis(y), d: hd(i as f32 * 1.57), len: 1.0, up: 1.0, sag: 0.0, t: 1.0, j: 0.2 }; let l = self.h * 0.055 + 0.35; self.strip(&mut m, &b, &[self.axis(y), self.axis(y) + Vec3::Y * l * 0.5, self.axis(y) + Vec3::Y * l], b.side(), l * 0.3, (0.6, 1.0), 1) }
        k.raw(m);
        let top = self.h * 0.55; let mut y = -0.3; while y < top { let h = (self.h * 0.11).min(top - y).max(0.4); let a = self.axis(y + h * 0.5); k.sc(vec3(a.x, y, a.z), self.rad(y.max(0.0)) * 1.06, h); y += h } }
}
fn elder(k: &mut K) { let l = Larch { seed: 7, h: 27.0, r: 1.12, y0: 12.6, tiers: 13, n: 8, reach: 7.4, snag: 7, flare: 0.62 }; l.draw(k);
    // lot plate and the climbing irons that the first crew drove in
    let z = -(l.rad(1.7) * 1.42); k.board(vec3(0.0, 1.75, z), 0.46, 0.30, 0.03, CORAL, Some(CREAM)); k.text(vec3(0.0, 1.75, z - 0.02), "K 7", 0.15, 0.01, CREAM);
    if k.lod == 0 { for i in 0..9 { let y = 2.4 + i as f32 * 0.5; let a = 2.2 + if i % 2 == 0 { 0.16 } else { -0.16 }; let d = hd(a); let r = l.rad(y); k.rod(l.axis(y) + d * r * 0.8, l.axis(y) + d * (r + 0.26), 0.022, 5, IRON) } } }
fn larch_a(k: &mut K) { Larch { seed: 3, h: 16.5, r: 0.33, y0: 4.6, tiers: 13, n: 7, reach: 3.9, snag: 5, flare: 0.5 }.draw(k) }
fn larch_b(k: &mut K) { Larch { seed: 11, h: 9.2, r: 0.17, y0: 1.5, tiers: 11, n: 6, reach: 2.6, snag: 0, flare: 0.4 }.draw(k) }
fn larch_c(k: &mut K) { Larch { seed: 19, h: 2.5, r: 0.045, y0: 0.35, tiers: 6, n: 5, reach: 0.95, snag: 0, flare: 0.2 }.draw(k) }

// ---------------------------------------------------------------- carpentry
/// Wall of horizontal boards along X, exterior -Z, foot at y = 0, with openings (x0, x1, y0, y1) that are real gaps between the colliders.
fn boards(k: &mut K, len: f32, h: f32, open: &[(f32, f32, f32, f32)], p: S) {
    let row = [0.29f32, 0.29, 0.9][k.lod as usize]; let n = (h / row).round() as i32; let row = h / n as f32; let hl = len * 0.5;
    for i in 0..n { let (y0, y1) = (i as f32 * row, (i + 1) as f32 * row); let ym = (y0 + y1) * 0.5; let mut x = -hl; let mut cut: Vec<(f32, f32)> = open.iter().filter(|o| ym > o.2 && ym < o.3).map(|o| (o.0, o.1)).collect(); cut.sort_by(|a, b| a.0.total_cmp(&b.0)); cut.push((hl, hl));
        for c in cut { if c.0 - x > 0.05 { let j = hash2(i, (x * 10.0) as i32, 3) - 0.5; k.br(vec3((x + c.0) * 0.5, ym, j * 0.025), vec3(c.0 - x, row - 0.012, 0.085), 0.012, Quat::from_rotation_x(-0.05), if hash2(i, 5, 2) > 0.84 { SAWN_D } else { p }) } x = c.1 } }
    for o in open { let w = 0.13; let (a, b, c, d) = *o; for x in [a - w * 0.3, b + w * 0.3] { k.b(vec3(x, (c + d) * 0.5, 0.0), vec3(w, d - c + w, 0.2), 0.012, SAWN) } k.b(vec3((a + b) * 0.5, d + w * 0.3, 0.0), vec3(b - a + w * 2.6, w * 1.1, 0.22), 0.012, SAWN); if c > 0.1 { k.b(vec3((a + b) * 0.5, c - w * 0.2, -0.03), vec3(b - a + w * 2.6, w * 0.8, 0.3), 0.012, SAWN) } }
    // colliders: full-height pieces between the openings, then what stands below and above each
    let mut v = open.to_vec(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut x = -hl; for o in v { if o.0 - x > 0.03 { k.sb(vec3((x + o.0) * 0.5, h * 0.5, 0.0), vec3(o.0 - x, h, 0.16)) } if o.2 > 0.05 { k.sb(vec3((o.0 + o.1) * 0.5, o.2 * 0.5, 0.0), vec3(o.1 - o.0, o.2, 0.16)) } if h - o.3 > 0.05 { k.sb(vec3((o.0 + o.1) * 0.5, (h + o.3) * 0.5, 0.0), vec3(o.1 - o.0, h - o.3, 0.16)) } x = o.1 } if hl - x > 0.03 { k.sb(vec3((x + hl) * 0.5, h * 0.5, 0.0), vec3(hl - x, h, 0.16)) }
}
/// Roof slope in courses, X long, from the eave `a` (z, y) up to `b`, with a collider slab.
fn slope(k: &mut K, len: f32, a: (f32, f32), b: (f32, f32), n: i32, p: S, patch: f32) {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let d = b - a; let l = d.length(); let u = d / l; let ang = (-u.y).atan2(u.x); let n = if k.lod == 2 { 1 } else { n }; let c = l / n as f32; let parts = if k.lod == 0 { (len / 1.3).round().max(1.0) as i32 } else { 1 };
    for i in 0..n { let m = a + u * (i as f32 + 0.5) * c; for j in 0..parts { let w = len / parts as f32; let x = -len * 0.5 + (j as f32 + 0.5) * w; let h = hash2(i * 13 + j, 7, (len * 3.0) as u32 + (a.y * 7.0) as u32); let q = if h < patch { SAWN_D } else { p.k(0.90 + 0.2 * hash2(j, i, 21)) };
        k.br(vec3(x, m.y + 0.02 * (h - 0.5), m.x), vec3(w - 0.015, 0.07, c + 0.10 + 0.05 * h), 0.015, Quat::from_rotation_x(ang + if d.x > 0.0 { 0.06 } else { -0.06 }), q) } }
    let m = (a + b) * 0.5; k.sbr(vec3(0.0, m.y - 0.04, m.x), vec3(len, 0.16, l), Quat::from_rotation_x(ang)) }
/// Railing between two points of a deck: posts, a hand rail and two boards that stop bullets up to 0.62 m.
fn rail(k: &mut K, a: Vec3, b: Vec3) { let d = b - a; let l = d.length(); if l < 0.3 { return } let n = (l / 1.7).ceil() as i32; for i in 0..=n { let p = a + d * i as f32 / n as f32; k.b(p + Vec3::Y * 0.5, vec3(0.12, 1.04, 0.12), 0.012, HONEY_D) } let u = Vec3::Y; k.beam(a + u * 1.06, b + u * 1.06, 0.16, 0.07, 0.015, SAWN_D); for y in [0.19f32, 0.47] { k.beam(a + u * y, b + u * y, 0.05, 0.24, 0.01, HONEY.k(0.94 + y * 0.2)) }
    let q = Quat::from_rotation_arc(Vec3::X, d / l); k.sbr((a + b) * 0.5 + u * 0.33, vec3(l, 0.66, 0.12), q) }

const DECK: f32 = 5.2;
/// Platform round a tree, 10.4 m square, one corner cut. Openings in the rail: both ends of X for the bridges, and a gap over the yard (+Z) to drop from.
fn deck(k: &mut K) { deck_with(k, false) }
/// The same platform with a gate in the rail towards the hill (-Z).
fn deck_gate(k: &mut K) { deck_with(k, true) }
fn deck_with(k: &mut K, gate: bool) {
    let (hl, cl, hole) = (DECK, 1.6f32, 1.2f32); if k.lod == 2 { for (c, q) in [(vec3(0.0, -0.05, -3.2), vec3(10.4, 0.1, 4.0)), (vec3(0.0, -0.05, 3.2), vec3(10.4, 0.1, 4.0)), (vec3(-3.2, -0.05, 0.0), vec3(4.0, 0.1, 2.4)), (vec3(3.2, -0.05, 0.0), vec3(4.0, 0.1, 2.4))] { k.b(c, q, 0.0, HONEY) } }
    else { let n = 26; let w = hl * 2.0 / n as f32; for i in 0..n { let z = -hl + (i as f32 + 0.5) * w; let j = hash2(i, 4, 8); let x1 = hl - (z - (hl - cl)).max(0.0) + 0.06 * j; let x0 = -hl - 0.06 * hash2(i, 5, 8); let p = if j > 0.86 { SAWN } else { HONEY.k(0.9 + 0.22 * hash2(i, 6, 8)) }; let mut one = |a: f32, b: f32| k.b(vec3((a + b) * 0.5, -0.035 - 0.012 * j, z), vec3(b - a, 0.07, w - 0.03), 0.012, p); if z.abs() < hole { one(x0, -hole); one(hole, x1) } else { one(x0, x1) } } }
    for x in [-5.0f32, -3.3, -1.36, 1.36, 3.3, 5.0] { let z1 = if x > 4.0 { 3.6 } else { 5.1 }; k.beam(vec3(x, -0.22, -5.1), vec3(x, -0.22, z1), 0.15, 0.28, 0.02, HONEY_D) }
    for z in [-1.42f32, 1.42] { k.beam(vec3(-5.0, -0.55, z), vec3(5.0, -0.55, z), 0.26, 0.38, 0.03, HONEY_D) }
    for sx in [-1.0f32, 1.0] { for sz in [-1.0f32, 1.0] { k.beam(vec3(sx * 0.62, -3.6, sz * 0.62), vec3(sx * 4.3, -0.7, sz * 1.42), 0.22, 0.22, 0.02, HONEY_D); k.beam(vec3(sx * 0.62, -3.3, sz * 0.62), vec3(sx * 1.36, -0.36, sz * 4.4), 0.2, 0.2, 0.02, HONEY_D) } }
    k.ring(vec3(0.0, -3.5, 0.0), 1.0, 0.09, 18, IRON); k.ring(vec3(0.0, -0.62, 0.0), 1.0, 0.07, 18, IRON); if k.lod < 2 { k.ring(vec3(0.0, 0.05, 0.0), 1.12, 0.10, 20, ROPE) }
    let e = hl - 0.1; let r = |k: &mut K, a: (f32, f32), b: (f32, f32)| rail(k, vec3(a.0, 0.0, a.1), vec3(b.0, 0.0, b.1)); if gate { r(k, (-e, -e), (-0.95, -e)); r(k, (0.95, -e), (e, -e)) } else { r(k, (-e, -e), (e, -e)) } r(k, (e, -e), (e, -1.0)); r(k, (e, 1.0), (e, e - cl)); r(k, (e, e - cl), (e - cl, e)); r(k, (e - cl, e), (-2.9, e)); r(k, (-4.3, e), (-e, e)); r(k, (-e, e), (-e, 1.0)); r(k, (-e, -1.0), (-e, -e));
    // a hoist over the gap: loads came up where people jump down
    k.beam(vec3(-2.7, 0.0, 4.95), vec3(-2.7, 2.6, 4.95), 0.16, 0.16, 0.015, HONEY_D); k.beam(vec3(-2.35, 2.5, 4.45), vec3(-3.7, 2.72, 6.4), 0.14, 0.18, 0.015, HONEY_D); if k.lod < 2 { k.ring(vec3(-3.6, 2.42, 6.2), 0.13, 0.04, 10, AMBER); k.rod(vec3(-3.6, 2.4, 6.2), vec3(-3.6, -2.4, 6.2), 0.022, 5, ROPE); k.bands(vec3(-2.7, 0.5, 4.95), vec3(-2.7, 1.5, 4.95), 0.125, 8) }
    for (c, q) in [(vec3(0.0, -0.16, -(hl + hole) * 0.5), vec3(hl * 2.0, 0.32, hl - hole)), (vec3(-(hl + hole) * 0.5, -0.16, 0.0), vec3(hl - hole, 0.32, hole * 2.0)), ((vec3((hl + hole) * 0.5, -0.16, 0.0)), vec3(hl - hole, 0.32, hole * 2.0)), (vec3(-0.4, -0.16, (hl + hole) * 0.5), vec3(hl * 2.0 - 0.8, 0.32, hl - hole))] { k.sb(c, q) } }
/// One room round the trunk, 6.2 m square: doors at both ends of X, a wide hatch over the yard (+Z). The tree goes out through the ridge.
fn house(k: &mut K) {
    let (h, t) = (2.75f32, 3.1f32); let door = (-0.75f32, 0.75f32, 0.0f32, 2.3f32);
    k.at(t_(0.0, 0.0, -t), |k| boards(k, 6.2, h, &[(-0.7, 0.7, 1.0, 2.0)], HONEY)); k.at(t_(0.0, 0.0, t) * ry(PI), |k| boards(k, 6.2, h, &[(-2.3, 2.3, 1.0, 2.15)], HONEY)); k.at(t_(-t, 0.0, 0.0) * ry(PI * 0.5), |k| boards(k, 6.2, h, &[door], HONEY)); k.at(t_(t, 0.0, 0.0) * ry(-PI * 0.5), |k| boards(k, 6.2, h, &[door], HONEY));
    for x in [-t, t] { for z in [-t, t] { k.b(vec3(x, h * 0.5 + 0.02, z), vec3(0.24, h + 0.06, 0.24), 0.02, HONEY_D) } }
    // gables, ridge along X
    let (rise, over) = (1.75f32, 0.75f32); let gable = [vec2(-t, 0.0), vec2(t, 0.0), vec2(0.0, rise * 0.98)]; for sx in [-1.0f32, 1.0] { k.ex(&gable, 0.09, 0.0, t_(sx * t, h, 0.0) * ry(PI * 0.5), HONEY.k(0.92)); let x = sx * (t + over - 0.06); for sz in [-1.0f32, 1.0] { k.beam(vec3(x, h - 0.44, sz * (t + over)), vec3(x, h + rise + 0.06, 0.0), 0.06, 0.24, 0.012, SAWN) } }
    let ez = t + over; let ey = h - rise * over / t; for sz in [-1.0f32, 1.0] { slope(k, (t + over) * 2.0, (sz * ez, ey + 0.08), (0.0, h + rise + 0.08), 8, SHAKE, 0.10) }
    k.cone(vec3(0.0, h + rise - 0.5, 0.0), vec3(0.0, h + rise + 0.62, 0.0), 1.5, 0.96, 14, CANVAS); if k.lod < 2 { k.ring(vec3(0.0, h + rise + 0.6, 0.0), 0.97, 0.05, 14, ROPE) }
    // hatch shutter held up by two sticks, stove pipe, lamp at each door
    k.br(vec3(0.0, 2.36, t + 0.62), vec3(4.7, 0.06, 1.2), 0.012, Quat::from_rotation_x(0.32), CANVAS); for x in [-2.1f32, 2.1] { k.beam(vec3(x, 1.06, t + 0.12), vec3(x, 2.2, t + 1.1), 0.05, 0.05, 0.0, SAWN_D) }
    k.pipe(&[vec3(-2.2, 1.9, -t + 0.1), vec3(-2.2, 1.9, -t - 0.35), vec3(-2.2, h + rise + 0.5, -t - 0.35)], 0.2, 0.10, 9, IRON); k.cone(vec3(-2.2, h + rise + 0.55, -t - 0.35), vec3(-2.2, h + rise + 0.78, -t - 0.35), 0.24, 0.03, 9, IRON);
    for sx in [-1.0f32, 1.0] { let p = vec3(sx * (t + 0.32), 1.95, 1.15); k.b(p + Vec3::Y * 0.19, vec3(0.26, 0.05, 0.26), 0.01, INK); k.b(p, vec3(0.18, 0.3, 0.18), 0.02, LAMP); k.b(p - Vec3::Y * 0.17, vec3(0.24, 0.05, 0.24), 0.01, INK); k.beam(p + vec3(-sx * 0.3, 0.24, 0.0), p + vec3(0.0, 0.24, 0.0), 0.04, 0.04, 0.0, IRON) } }
fn t_(x: f32, y: f32, z: f32) -> Mat4 { t(x, y, z) }

/// Rope bridge along X; its ends lie level with the decks and reach 0.5 m onto them.
fn bridge(k: &mut K, len: f32) {
    let sag = len * 0.032; let l = len + 1.0; let y = move |x: f32| { let q = saturate(x / len + 0.5); -4.0 * sag * q * (1.0 - q) }; let hy = move |x: f32| { let q = saturate(x / len + 0.5); 1.02 - 5.4 * sag * q * (1.0 - q) };
    let n = (l / if k.lod == 2 { 1.6 } else { 0.35 }).round() as i32; let pitch = l / n as f32; for i in 0..n { let x = -l * 0.5 + (i as f32 + 0.5) * pitch; let j = hash2(i, 3, 5); if k.lod < 2 && j > 0.94 { continue } k.br(vec3(x, y(x) - 0.03 + 0.012 * j, 0.03 * (j - 0.5)), vec3(pitch * 0.82, 0.055, 1.55 + 0.12 * j), 0.01, Quat::from_rotation_z((y(x + 0.2) - y(x - 0.2)) / 0.4) * Quat::from_rotation_y((j - 0.5) * 0.06), if j > 0.8 { SAWN } else { HONEY.k(0.86 + 0.25 * hash2(i, 8, 5)) }) }
    let pts = if k.lod == 0 { 13 } else { 5 }; for sz in [-1.0f32, 1.0] { let low: Vec<Vec3> = (0..pts).map(|i| { let x = lerp(-len * 0.5, len * 0.5, i as f32 / (pts - 1) as f32); vec3(x, y(x) - 0.09, sz * 0.62) }).collect(); let top: Vec<Vec3> = low.iter().map(|p| vec3(p.x, hy(p.x), sz * 0.80)).collect(); k.tube(&low, &[0.05], 6, ROPE.k(0.85)); k.tube(&top, &[0.045], 6, ROPE);
        if k.lod < 2 { let m = (len / 0.95) as i32; for i in 1..m { let x = -len * 0.5 + len * i as f32 / m as f32; k.rod(vec3(x, y(x) - 0.08, sz * 0.66), vec3(x, hy(x), sz * 0.80), 0.016, 4, ROPE) } }
        for sx in [-1.0f32, 1.0] { let b = vec3(sx * len * 0.5, -0.1, sz * 0.84); k.b(b + Vec3::Y * 0.68, vec3(0.18, 1.45, 0.18), 0.02, HONEY_D); k.b(b + Vec3::Y * 1.44, vec3(0.22, 0.07, 0.22), 0.015, CORAL); k.sb(b + Vec3::Y * 0.68, vec3(0.18, 1.45, 0.18)) } }
    let m = 6; for i in 0..m { let at = |i: i32| { let x = lerp(-l * 0.5, l * 0.5, i as f32 / m as f32); vec3(x, y(x), 0.0) }; k.sramp(at(i), at(i + 1), 1.6, 0.16) } }
/// Plank stair from a deck (top step at the origin, y = 0) down along -X: 7.2 m deep, 10.6 m long, a post pair every third of the way.
fn stair(k: &mut K) { let (run, drop) = (10.6f32, 7.2f32); let n = if k.lod == 2 { 9 } else { 28 }; for i in 0..n { let q = (i as f32 + 0.5) / n as f32; let j = hash2(i, 6, 12); k.b(vec3(-q * run, -q * drop - 0.02, 0.02 * (j - 0.5)), vec3(run / n as f32 * 0.94, 0.07, 1.74 + 0.08 * j), 0.012, if j > 0.82 { SAWN } else { HONEY.k(0.88 + 0.22 * hash2(i, 7, 12)) }) }
    for sz in [-1.0f32, 1.0] { k.beam(vec3(0.3, -0.12, sz * 0.8), vec3(-run - 0.1, -drop - 0.25, sz * 0.8), 0.12, 0.30, 0.015, HONEY_D); k.beam(vec3(0.0, 1.0, sz * 0.9), vec3(-run, -drop + 1.0, sz * 0.9), 0.09, 0.07, 0.012, SAWN_D); for i in 0..5 { let q = i as f32 / 4.0; let p = vec3(-q * run, -q * drop, sz * 0.9); k.b(p + Vec3::Y * 0.46, vec3(0.10, 1.12, 0.10), 0.012, HONEY_D) } for q in [0.33f32, 0.68] { k.b(vec3(-q * run, (-q * drop - 7.4) * 0.5 - 0.1, sz * 0.8), vec3(0.2, 7.4 - q * drop, 0.2), 0.02, HONEY_D) } } if k.lod < 2 { for q in [0.33f32, 0.68] { k.beam(vec3(-q * run, -7.0, -0.8), vec3(-q * run, -q * drop - 0.5, 0.8), 0.07, 0.14, 0.0, HONEY_D) } }
    k.sramp(vec3(0.4, 0.0, 0.0), vec3(0.0, 0.0, 0.0), 1.8, 0.16); k.sramp(Vec3::ZERO, vec3(-run - 0.35, -drop - 0.24, 0.0), 1.8, 0.16) }
/// Guard rail for the edge of a bank, 4.8 m along X, chest high; the posts go 1.2 m into the ground.
fn guard(k: &mut K) { for i in 0..4 { let x = -2.3 + 4.6 * i as f32 / 3.0; k.b(vec3(x, 0.1, 0.0), vec3(0.17, 2.6, 0.17), 0.02, HONEY_D); k.b(vec3(x, 1.43, 0.0), vec3(0.22, 0.07, 0.22), 0.01, CORAL) } for (i, y) in [0.32f32, 0.72, 1.14].into_iter().enumerate() { k.br(vec3(0.03 * i as f32, y, -0.10), vec3(4.8 - 0.1 * i as f32, 0.2, 0.06), 0.012, Quat::from_rotation_z(0.006 * (i as f32 - 1.0)), if i == 1 { SAWN } else { HONEY }) } k.sb(vec3(0.0, 0.65, 0.0), vec3(4.8, 1.5, 0.2)) }
/// Gangway from a deck (top at the origin) down along -X onto a slope: 14 m long, 4.6 m deep, battens to stand on, a rope on both sides.
fn gangway(k: &mut K) { let (run, drop) = (14.0f32, 4.6f32); let sl = drop / run; let at = |x: f32| vec3(-x, -x * sl, 0.0); let tilt = Quat::from_rotation_z(sl.atan());
    for (i, z) in [-0.6f32, -0.2, 0.2, 0.6].into_iter().enumerate() { let n = if k.lod == 0 { 4 } else { 1 }; for j in 0..n { let c = at((j as f32 + 0.5) * run / n as f32); let h = hash2(i as i32, j, 14); k.br(c + vec3(0.0, -0.035, z), vec3(run / n as f32 * 1.045, 0.07, 0.385), 0.01, tilt, if h > 0.8 { SAWN } else { HONEY.k(0.88 + 0.22 * h) }) } }
    if k.lod < 2 { let n = 24; for i in 1..n { k.br(at(run * i as f32 / n as f32) + Vec3::Y * 0.025, vec3(0.07, 0.05, 1.5), 0.0, tilt, SAWN_D) } } for z in [-0.72f32, 0.72] { k.beam(vec3(0.2, -0.16, z), at(run + 0.2) + vec3(0.0, -0.16, z), 0.12, 0.26, 0.015, HONEY_D) }
    for q in [0.02f32, 0.34, 0.67, 0.98] { let p = at(q * run); for sz in [-1.0f32, 1.0] { let foot = if q < 0.1 { p.y - 0.5 } else { -7.4 }; k.b(vec3(p.x, (p.y + 1.1 + foot) * 0.5, sz * 0.88), vec3(0.16, p.y + 1.1 - foot, 0.16), 0.015, HONEY_D); k.b(vec3(p.x, p.y + 1.13, sz * 0.88), vec3(0.21, 0.07, 0.21), 0.01, CORAL) } }
    if k.lod < 2 { for sz in [-1.0f32, 1.0] { for (a, b) in [(0.02f32, 0.34f32), (0.34, 0.67), (0.67, 0.98)] { let (p, q) = (at(a * run) + vec3(0.0, 0.98, sz * 0.88), at(b * run) + vec3(0.0, 0.98, sz * 0.88)); k.tube(&[p, (p + q) * 0.5 - Vec3::Y * 0.16, q], &[0.035], 5, ROPE) } } }
    k.sramp(vec3(0.4, 0.0, 0.0), Vec3::ZERO, 1.7, 0.16); k.sramp(Vec3::ZERO, at(run + 0.5), 1.7, 0.16);
    // the last 5.5 m are filled down to the slope: nobody gets wedged where the planks meet the ground
    let len = 5.5 * (1.0 + sl * sl).sqrt(); k.sbr(at(11.75) + tilt * vec3(0.0, -1.10, 0.0), vec3(len, 2.0, 1.7), tilt) }
fn bridge_10(k: &mut K) { bridge(k, 10.0); if k.lod < 2 { for sx in [-1.0f32, 1.0] { k.ring(vec3(sx * 5.0, 1.12, 0.84), 0.13, 0.03, 10, AMBER) } } }
fn bridge_15(k: &mut K) { bridge(k, 15.0) }

// ---------------------------------------------------------------- the slipway: hull K 41, ribs without a skin
/// Keel of K 41: squared timber, a notch with a coral witness mark every 2 m. The same section and the same marks lie on the saw in Kerfwood.
const KEEL_W: f32 = 0.62;
/// 6 m of keel timber along X round `c` (middle of the timber): three notches on top at -2, 0 and +2, scarfed ends.
fn keel_timber(k: &mut K, c: Vec3) {
    let w = KEEL_W; k.b(c - Vec3::Y * 0.08, vec3(5.3, w - 0.16, w), 0.025, SAWN_D); for i in 0..4 { let (a, b) = ([-2.65f32, -1.82, 0.18, 2.18][i], [-2.18f32, -0.18, 1.82, 2.65][i]); k.b(c + vec3((a + b) * 0.5, w * 0.5 - 0.08, 0.0), vec3(b - a, 0.17, w), 0.012, SAWN_D) }
    for sx in [-1.0f32, 1.0] { k.beam(c + vec3(sx * 2.6, -w * 0.25 * sx, 0.0), c + vec3(sx * 3.0, -w * 0.25 * sx, 0.0), w - 0.02, w * 0.5, 0.015, SAWN) }
    for x in [-2.0f32, 0.0, 2.0] { for sz in [-1.0f32, 1.0] { k.b(c + vec3(x, -0.06, sz * (w * 0.5 + 0.004)), vec3(0.36, w * 0.62, 0.012), 0.0, CORAL) } }
}
/// Half breadth of the hull at height `y` over the keel for a frame of fullness `f` (1 = midship).
fn hull_z(y: f32, f: f32) -> f32 { let t = saturate(y / 7.0); let full = 5.55 * (1.0 - (1.0 - t).powf(3.4)).powf(0.62); let vee = 5.0 * t.powf(1.15); lerp(vee, full, saturate(f * 1.5 - 0.5)) * lerp(0.16, 1.0, f) }
/// One double frame in the plane x = 0: futtocks with shifted butts, a floor timber across the keel, a spall at the height of the staging.
fn frame_k41(k: &mut K, x: f32, f: f32, mark: bool) {
    let ys: &[f32] = if k.lod == 2 { &[0.0, 0.9, 3.2, 7.0] } else { &[0.0, 0.18, 0.55, 1.2, 2.2, 3.6, 5.2, 7.0] }; let p = |i: usize, sz: f32| { let y = ys[i]; vec3(x, y + 0.16, sz * hull_z(y, f)) };
    for sz in [-1.0f32, 1.0] { for i in 0..ys.len() - 1 { let (a, b) = (p(i, sz), p(i + 1, sz)); let e = (b - a).normalize_or(Vec3::Y) * 0.05; let th = lerp(0.36, 0.24, ys[i] / 7.0); let c = if (i + (sz > 0.0) as usize) % 3 == 0 { SAWN } else { SAWN_D };
            if k.lod == 2 { k.beam(a - e, b + e, 0.34, th, 0.0, SAWN_D) } else { k.beam(a - e, b + e, 0.17, th, 0.012, c); k.beam(a - e + Vec3::X * 0.18, b + e + Vec3::X * 0.18, 0.17, th, 0.012, if i % 2 == 0 { HONEY } else { SAWN_D }) } }
        let t = p(ys.len() - 1, sz); k.b(t + vec3(0.09, 0.05, 0.0), vec3(0.40, 0.08, 0.30), 0.01, CORAL) }
    for (a, b) in [(0.0f32, 0.55f32), (0.55, 2.2), (2.2, 7.0)] { for sz in [-1.0f32, 1.0] { let (u, v) = (vec3(x + 0.09, a + 0.16, sz * hull_z(a, f)), vec3(x + 0.09, b + 0.16, sz * hull_z(b, f))); let d = v - u; k.sbr((u + v) * 0.5, vec3(0.36, d.length() + 0.1, 0.34), Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y))) } }
    // bilge shores down to the yard, or to the floor of the pit where the hull is narrow
    for sz in [-1.0f32, 1.0] { let (za, zb) = (hull_z(1.5, f) + 0.05, hull_z(1.5, f) + 0.75); let foot = if zb > 2.65 { -1.0 } else { -3.35 }; let (a, b) = (vec3(x + 0.09, 1.62, sz * za), vec3(x + 0.09, foot, sz * zb)); k.beam(b, a, 0.20, 0.20, 0.02, HONEY_D); let d = a - b; k.sbr((a + b) * 0.5, vec3(0.2, d.length(), 0.2), Quat::from_rotation_arc(Vec3::Y, d.normalize())); if zb > 2.65 { k.b(vec3(x + 0.09, -0.60, sz * (zb - 0.10)), vec3(0.36, 0.10, 0.36), 0.01, CORAL) } }
    let w = hull_z(0.55, f); k.b(vec3(x + 0.09, 0.42, 0.0), vec3(0.36, 0.26, w * 2.0 + 0.1), 0.02, SAWN); k.sb(vec3(x + 0.09, 0.34, 0.0), vec3(0.36, 0.42, w * 2.0)); if mark { for i in 0..3 { k.b(vec3(x - 0.102, 0.42, -0.35 + 0.35 * i as f32), vec3(0.012, 0.18, 0.14), 0.0, CORAL) } }
}
/// Ribbands: the long battens that hold the frames until the planks come.
fn ribbands(k: &mut K, x0: f32, x1: f32, f: impl Fn(f32) -> f32) { let n = if k.lod == 2 { 1 } else { ((x1 - x0) / 2.0).ceil() as usize }; for y in [0.9f32, 2.4, 4.3, 6.4] { for sz in [-1.0f32, 1.0] { for i in 0..n { let at = |i: usize| { let x = lerp(x0, x1, i as f32 / n as f32); vec3(x, y + 0.16, sz * (hull_z(y, f(x)) + 0.19)) }; k.beam(at(i), at(i + 1), 0.07, 0.20, 0.008, HONEY) } } } }
/// Timber sheeting along both sides of the pit from x0 to x1, with a plank walk on top that covers the edge of the ground.
fn sheeting(k: &mut K, x0: f32, x1: f32) {
    let (l, c) = (x1 - x0, (x0 + x1) * 0.5); let n = if k.lod == 2 { 1 } else { (l / 0.5).round() as i32 }; let w = l / n as f32;
    for sz in [-1.0f32, 1.0] { for i in 0..n { let h = hash2(i + (x0 * 3.0) as i32, 5 + sz as i32, 91); k.b(vec3(x0 + (i as f32 + 0.5) * w, -1.88 + 0.03 * h, sz * (2.70 + 0.02 * h)), vec3(w - 0.015, 2.62, 0.10), 0.01, HONEY_D.k(0.92 + 0.3 * h)) }
        k.b(vec3(c, -1.15, sz * 2.58), vec3(l, 0.22, 0.14), 0.0, HONEY); for i in 0..4 { let h = hash2(i, 7 + sz as i32, (x0 + 40.0) as u32); k.b(vec3(c, -0.625 + 0.008 * h, sz * (2.80 + 0.385 * i as f32)), vec3(l - 0.01, 0.07, 0.37), 0.01, if h > 0.7 { SAWN_D } else { HONEY.k(0.9 + 0.2 * h) }) }
        k.sb(vec3(c, -1.9, sz * 2.70), vec3(l, 2.6, 0.12)); k.sb(vec3(c, -0.85, sz * 3.38), vec3(l, 0.52, 1.5)) } }
/// Midship frame, one every 2 m. Origin on top of the keel.
fn rib(k: &mut K) { frame_k41(k, -0.09, 1.0, true); ribbands(k, -1.0, 1.0, |_| 1.0); sheeting(k, -1.0, 1.0) }
/// 6 m of keel with its blocks (2.5 m down to the floor of the pit) and the builder's plank over the floors.
fn keel(k: &mut K) {
    keel_timber(k, vec3(0.0, -KEEL_W * 0.5, 0.0)); for x in [-2.2f32, 0.6, 2.6] { for i in 0..5 { let y = -KEEL_W - 0.25 - 0.53 * i as f32; if i % 2 == 0 { k.b(vec3(x, y, 0.0), vec3(0.5, 0.51, 1.5), 0.03, HONEY_D) } else { for sz in [-1.0f32, 1.0] { k.b(vec3(x, y, sz * 0.48), vec3(0.62, 0.45, 0.42), 0.03, HONEY) } } } k.sb(vec3(x, -KEEL_W - 1.32, 0.0), vec3(0.6, 2.64, 1.5)) }
    k.sb(vec3(0.0, -KEEL_W * 0.5, 0.0), vec3(6.0, KEEL_W, KEEL_W)); for (i, z) in [-0.42f32, 0.0, 0.42].into_iter().enumerate() { k.b(vec3(0.05 * (i as f32 - 1.0), 0.60, z), vec3(6.05, 0.07, 0.39), 0.01, if i == 1 { SAWN } else { HONEY }) } k.sb(vec3(0.0, 0.56, 0.0), vec3(6.0, 0.16, 1.3)); }
/// Both ends of the hull are alike: three frames closing in, the deadwood and the curved post. Origin on top of the keel at the last midship joint, the end points to +X.
fn hull_end(k: &mut K) {
    let f = |x: f32| [1.0f32, 0.93, 0.74, 0.42, 0.0][..].windows(2).enumerate().find_map(|(i, w)| { let (a, b) = ([0.0f32, 1.0, 3.0, 5.0][i], [1.0f32, 3.0, 5.0, 7.6][i]); (x <= b).then(|| lerp(w[0], w[1], saturate((x - a) / (b - a)))) }).unwrap_or(0.0);
    for x in [1.0f32, 3.0, 5.0] { frame_k41(k, x - 0.09, f(x), true) } for (y, xe) in [(0.9f32, 6.9f32), (2.4, 7.4), (4.3, 7.72), (6.4, 8.1)] { for sz in [-1.0f32, 1.0] { let at = |x: f32| vec3(x, y + 0.16, sz * if x > 5.5 { 0.30 } else { hull_z(y, f(x)) + 0.19 }); for w in [0.0f32, 1.0, 3.0, 5.0, xe].windows(2) { k.beam(at(w[0]), at(w[1]), 0.07, 0.20, 0.008, HONEY) } } } let w = KEEL_W; k.b(vec3(3.0, -w * 0.5, 0.0), vec3(6.0, w, w), 0.025, SAWN_D); k.sb(vec3(3.0, -w * 0.5, 0.0), vec3(6.0, w, w));
    let post: Vec<Vec3> = [(5.6f32, -0.3f32), (6.5, 0.3), (7.1, 1.5), (7.5, 3.2), (7.9, 5.4), (8.4, 8.0)].iter().map(|p| vec3(p.0, p.1, 0.0)).collect(); for q in post.windows(2) { let e = (q[1] - q[0]).normalize() * 0.06; k.beam(q[0] - e, q[1] + e, 0.46, 0.52, 0.03, SAWN_D); let d = q[1] - q[0]; k.sbr((q[0] + q[1]) * 0.5, vec3(0.5, d.length() + 0.1, 0.46), Quat::from_rotation_arc(Vec3::Y, d.normalize())) }
    k.b(vec3(8.45, 8.08, 0.0), vec3(0.62, 0.12, 0.56), 0.02, CORAL); k.beam(vec3(4.6, 0.15, 0.0), vec3(6.9, 1.9, 0.0), 0.34, 0.5, 0.03, HONEY); sheeting(k, 0.0, 14.0); k.at(t(8.44, 6.7, 0.0) * ry(-PI * 0.5), |k| { k.board(Vec3::ZERO, 1.75, 0.62, 0.07, INK, Some(CREAM)); k.text(vec3(0.0, 0.0, -0.045), "K 41", 0.40, 0.03, CREAM) });
    for x in [1.4f32, 4.2] { for i in 0..5 { let y = -w - 0.25 - 0.53 * i as f32; k.b(vec3(x, y, 0.0), if i % 2 == 0 { vec3(0.5, 0.45, 1.5) } else { vec3(0.62, 0.45, 1.1) }, 0.03, if i % 2 == 0 { HONEY_D } else { HONEY }) } k.sb(vec3(x, -w - 1.32, 0.0), vec3(0.6, 2.64, 1.5)) }
    for z in [-0.35f32, 0.0, 0.35] { k.b(vec3(2.6, 0.60, z), vec3(5.2, 0.07, 0.33), 0.01, HONEY) } k.sb(vec3(2.6, 0.56, 0.0), vec3(5.2, 0.16, 1.1)) }
/// 6 m of staging beside the hull: a walk 2.2 m wide at y = 0, 7 m over the yard, rail on the outer side (-Z), poles in pairs.
fn staging(k: &mut K) {
    for i in 0..6 { let z = -0.92 + 0.368 * i as f32; let h = hash2(i, 2, 31); k.b(vec3(0.08 * (h - 0.5), -0.035, z), vec3(6.0 + 0.1 * h, 0.07, 0.345), 0.01, if h > 0.7 { SAWN } else { HONEY.k(0.88 + 0.2 * h) }) } k.sb(vec3(0.0, -0.08, 0.0), vec3(6.0, 0.16, 2.2));
    for x in [-2.0f32, 2.0] { k.b(vec3(x, -0.2, 0.0), vec3(0.16, 0.26, 2.5), 0.02, HONEY_D); for sz in [-1.0f32, 1.0] { let top = if sz < 0.0 { 1.15 } else { -0.05 }; k.rod(vec3(x, -7.3, sz * 1.12), vec3(x, top, sz * 1.0), 0.10, 8, BARK); k.sb(vec3(x, (top - 7.3) * 0.5, sz * 1.06), vec3(0.2, top + 7.3, 0.2)); for y in [-2.4f32, -4.8] { k.rod(vec3(x, y, -1.2), vec3(x, y, 1.2), 0.065, 6, HONEY_D) } } }
    if k.lod < 2 { for (a, b) in [((-2.0f32, -7.0f32), (2.0f32, -4.8f32)), ((2.0, -4.8), (-2.0, -2.4)), ((-2.0, -2.4), (2.0, -0.3))] { k.rod(vec3(a.0, a.1, -1.16), vec3(b.0, b.1, -1.16), 0.055, 6, HONEY_D) } for x in [-2.0f32, 2.0] { for y in [-2.4f32, -4.8] { k.ring(vec3(x, y, -1.07), 0.13, 0.035, 8, ROPE) } } }
    for y in [0.55f32, 1.08] { k.b(vec3(0.0, y, -1.02), vec3(6.0, 0.11, 0.06), 0.01, SAWN) } k.sb(vec3(0.0, 0.55, -1.02), vec3(6.0, 1.1, 0.12)) }

// ---------------------------------------------------------------- the mill
/// One 5 m bay of the open saw shed, 11 m wide (Z), posts at its -X end. Raised louvre roof along the ridge.
fn frame(k: &mut K) { for sz in [-1.0f32, 1.0] { k.b(vec3(0.0, 0.16, sz * 5.4), vec3(0.62, 0.4, 0.62), 0.05, STONE); k.b(vec3(0.0, 2.7, sz * 5.4), vec3(0.32, 4.8, 0.32), 0.03, HONEY_D); k.sb(vec3(0.0, 2.55, sz * 5.4), vec3(0.36, 5.1, 0.36)); k.beam(vec3(0.0, 3.5, sz * 5.3), vec3(0.0, 4.9, sz * 3.9), 0.18, 0.18, 0.02, HONEY_D); k.beam(vec3(0.0, 5.02, sz * 6.1), vec3(0.0, 7.12, sz * 1.9), 0.2, 0.26, 0.02, HONEY_D); k.b(vec3(0.0, 6.55, sz * 1.9), vec3(0.2, 3.1, 0.2), 0.02, HONEY_D); k.beam(vec3(0.0, 7.95, sz * 2.3), vec3(0.0, 8.98, 0.0), 0.16, 0.2, 0.02, HONEY_D) } k.b(vec3(0.0, 5.02, 0.0), vec3(0.26, 0.36, 11.0), 0.03, HONEY_D) }
fn shed_bay(k: &mut K) {
    k.at(t(-2.5, 0.0, 0.0), frame); for sz in [-1.0f32, 1.0] { k.b(vec3(0.0, 4.98, sz * 5.4), vec3(5.0, 0.3, 0.24), 0.02, HONEY_D); if k.lod < 2 { for (z, y) in [(4.4f32, 5.72f32), (2.9, 6.48)] { k.b(vec3(0.0, y, sz * z), vec3(5.0, 0.16, 0.12), 0.0, HONEY_D) } for sx in [-1.0f32, 1.0] { k.beam(vec3(sx * 2.4, 3.7, sz * 5.4), vec3(sx * 1.1, 4.9, sz * 5.4), 0.16, 0.16, 0.02, HONEY_D) } }
        slope(k, 5.0, (sz * 6.25, 5.1), (sz * 1.75, 7.36), 8, SHAKE, 0.09); slope(k, 5.0, (sz * 2.5, 7.98), (0.0, 9.12), 4, SHAKE, 0.05); if k.lod < 2 { for i in 0..3 { k.br(vec3(0.0, 7.32 + i as f32 * 0.24, sz * 1.95), vec3(4.8, 0.03, 0.26), 0.0, Quat::from_rotation_x(sz * 0.6), SAWN_D) } } else { k.b(vec3(0.0, 7.6, sz * 1.9), vec3(5.0, 0.7, 0.05), 0.0, HONEY_D) } } k.b(vec3(0.0, 9.16, 0.0), vec3(5.0, 0.10, 0.34), 0.02, CORAL) }
/// Gable end of the shed (at x = 0, outside = -X): frame, upright boards above the tie beam, name board.
fn shed_end(k: &mut K) { frame(k); shed_face(k) }
fn shed_face(k: &mut K) { for sz in [-1.0f32, 1.0] { k.b(vec3(-0.21, 2.3, sz * 5.4), vec3(0.07, 5.0, 0.30), 0.01, CREAM) } let n = if k.lod == 2 { 6 } else { 27 }; let w = 11.6 / n as f32; for i in 0..n { let z = -5.8 + (i as f32 + 0.5) * w; let top = if z.abs() < 2.1 { 9.0 - 0.45 * z.abs() } else { 5.0 + (6.25 - z.abs()) * 0.5 }; let lo = 4.7 + 0.07 * hash2(i, 2, 4); if top - lo < 0.15 { continue } k.b(vec3(-0.16, (lo + top) * 0.5, z), vec3(0.06, top - lo, w - 0.02), 0.01, if hash2(i, 4, 4) > 0.86 { SAWN_D } else { HONEY.k(0.9 + 0.2 * hash2(i, 3, 4)) }) }
    for sz in [-1.0f32, 1.0] { k.beam(vec3(-0.22, 4.98, sz * 6.3), vec3(-0.22, 7.28, sz * 1.7), 0.07, 0.26, 0.012, CREAM); k.beam(vec3(-0.22, 7.86, sz * 2.6), vec3(-0.22, 9.12, 0.0), 0.07, 0.26, 0.012, CREAM) }
    // name board in the shape of a felled trunk seen from the end: a round with one clipped corner of bark
    k.at(t(-0.3, 6.35, 0.0) * ry(PI * 0.5), |k| { k.board(vec3(0.0, 0.0, 0.0), 4.4, 0.95, 0.08, INK, Some(CREAM)); k.text(vec3(0.0, 0.0, -0.05), "KERFWOOD", 0.5, 0.03, CREAM) }) }
/// The saw line, 22 m along X: rails and carriage with a log, the frame saw at x = 0, rollers with the cut boards. Logs go towards +X.
fn saw_line(k: &mut K) {
    for sz in [-1.0f32, 1.0] { k.b(vec3(-6.2, 0.19, sz * 0.62), vec3(9.8, 0.14, 0.09), 0.0, STEEL); k.b(vec3(6.4, 0.62, sz * 0.66), vec3(9.6, 0.2, 0.12), 0.015, HONEY_D) } if k.lod < 2 { for i in 0..11 { k.b(vec3(-10.8 + i as f32 * 0.93, 0.07, 0.0), vec3(0.24, 0.16, 1.9), 0.02, HONEY_D.k(0.85)) } for i in 0..12 { k.rod(vec3(1.9 + i as f32 * 0.82, 0.70, -0.6), vec3(1.9 + i as f32 * 0.82, 0.70, 0.6), 0.07, 8, STEEL) } for i in 0..5 { for sz in [-1.0f32, 1.0] { k.b(vec3(2.0 + i as f32 * 2.2, 0.28, sz * 0.66), vec3(0.16, 0.56, 0.14), 0.0, HONEY_D) } } }
    // carriage
    for sz in [-1.0f32, 1.0] { k.b(vec3(-5.4, 0.55, sz * 0.62), vec3(6.4, 0.2, 0.16), 0.02, TEAL); for x in [-7.9f32, -5.4, -2.9] { k.rod(vec3(x, 0.40, sz * 0.52), vec3(x, 0.40, sz * 0.72), 0.17, 12, IRON) } } for x in [-7.8f32, -5.4, -3.0] { k.b(vec3(x, 0.66, 0.0), vec3(0.26, 0.14, 1.7), 0.02, TEAL); k.b(vec3(x, 1.05, 0.78), vec3(0.12, 0.8, 0.12), 0.02, TEAL); k.beam(vec3(x, 1.4, 0.8), vec3(x, 1.62, 0.2), 0.09, 0.07, 0.01, AMBER) }
    k.b(vec3(-8.75, 1.0, 0.95), vec3(0.08, 1.1, 0.08), 0.0, IRON); k.ball(vec3(-8.75, 1.6, 0.95), 0.09, 8, CORAL);
    // the log, squared on one side, half way through; behind the blades it has become boards
    // its front end is a keel timber of K 41: one cut more and the notches are gone
    let log = |k: &mut K, a: f32, b: f32| { let m = cyl(0.52, 0.50, b - a, k.segs(16), 0.0, 1); k.put(m.rot(Quat::from_rotation_z(-PI * 0.5)).at(vec3(a, 1.24, 0.0)), BARK); k.rod(vec3(a - 0.015, 1.24, 0.0), vec3(a + 0.01, 1.24, 0.0), 0.47, 16, CUT); if k.lod == 0 { for r in [0.36f32, 0.22, 0.09] { k.at(t(a - 0.018, 1.24, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, r, 0.012, 16, SAWN_D)) } } }; log(k, -1.35, 0.0); keel_timber(k, vec3(-4.75, 1.24, 0.0)); for x in [-7.5f32, -5.4, -3.0] { k.b(vec3(x, 0.83, 0.0), vec3(0.3, 0.2, 0.9), 0.02, HONEY_D) } k.b(vec3(-1.5, 1.24, 0.0), vec3(0.5, KEEL_W, KEEL_W), 0.02, SAWN_D);
    for i in 0..9 { let z = (i as f32 - 4.0) * 0.112; let hh = (0.5f32 * 0.5 - z * z).max(0.0).sqrt() * 2.0 - 0.04; let sp = 1.0 + 0.5 * i.min(8 - i) as f32 * 0.0; k.br(vec3(2.5, 1.24, z * sp * 1.12), vec3(5.0, hh, 0.085), 0.006, Quat::from_rotation_y((i as f32 - 4.0) * -0.008), if i % 2 == 0 { SAWN } else { SAWN.k(0.94) }) }
    for (i, z) in [(0, -0.42f32), (1, -0.02), (2, 0.40)] { k.br(vec3(8.6 - 0.3 * i as f32, 0.82, z), vec3(4.6, 0.09, 0.36), 0.008, Quat::from_rotation_y(0.02 * (i as f32 - 1.0)), SAWN) } k.br(vec3(8.4, 0.92, -0.2), vec3(4.4, 0.09, 0.36), 0.008, Quat::from_rotation_y(0.05), SAWN_D);
    // frame saw
    k.b(vec3(0.0, 0.22, 0.0), vec3(2.3, 0.5, 4.6), 0.05, CONC); for sz in [-1.0f32, 1.0] { k.b(vec3(0.0, 2.4, sz * 1.02), vec3(0.62, 4.0, 0.40), 0.06, INK); k.b(vec3(0.0, 0.62, sz * 1.02), vec3(1.2, 0.4, 0.62), 0.05, INK); k.beam(vec3(0.62, 0.7, sz * 1.02), vec3(0.24, 2.7, sz * 1.02), 0.2, 0.16, 0.03, INK); k.beam(vec3(-0.62, 0.7, sz * 1.02), vec3(-0.24, 2.7, sz * 1.02), 0.2, 0.16, 0.03, INK);
        // flywheel, crank and rod
        k.at(t(0.0, 1.55, sz * 1.72) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 1.14, 0.13, 28, CORAL); k.c(vec3(0.0, -0.16, 0.0), 0.24, 0.24, 0.32, 12, 0.03, AMBER); for i in 0..6 { let d = hd(i as f32 / 6.0 * TAU + 0.3); k.beam(d * 0.2, d * 1.08, 0.15, 0.09, 0.02, CORAL) } }); k.beam(vec3(0.0, 1.98, sz * 1.42), vec3(0.0, 3.72, sz * 1.34), 0.16, 0.09, 0.02, STEEL); k.rod(vec3(0.0, 1.55, sz * 1.2), vec3(0.0, 1.55, sz * 2.05), 0.10, 10, STEEL) }
    k.b(vec3(0.0, 4.5, 0.0), vec3(0.8, 0.5, 2.6), 0.08, INK); k.board(vec3(-0.42, 4.5, 0.0), 0.01, 0.01, 0.01, INK, None); k.at(t(-0.42, 4.5, 0.0) * ry(PI * 0.5), |k| k.text(Vec3::ZERO, "N 1", 0.26, 0.02, CREAM));
    for y in [0.72f32, 3.62] { k.b(vec3(0.0, y, 0.0), vec3(0.34, 0.22, 2.4), 0.03, TEAL) } for i in 0..10 { let z = (i as f32 - 4.5) * 0.112; if k.hi() { let mut p = vec![vec2(0.11, 0.0), vec2(0.11, 2.8), vec2(-0.06, 2.8)]; for j in (0..18).rev() { let y = j as f32 / 18.0 * 2.8; p.push(vec2(-0.13, y + 0.07)); p.push(vec2(-0.06, y)) } k.ex(&p, 0.012, 0.0, t(0.0, 0.8, z), BLADE) } else { k.b(vec3(0.0, 2.2, z), vec3(0.2, 2.8, 0.012), 0.0, BLADE) } }
    // guards in brass yellow, and the belt that climbs to the line shaft under the ties
    for sx in [-1.0f32, 1.0] { for sz in [-1.0f32, 1.0] { k.rod(vec3(sx * 1.05, 0.45, sz * 1.25), vec3(sx * 1.05, 1.5, sz * 1.25), 0.035, 7, AMBER); k.rod(vec3(sx * 1.05, 1.5, sz * 1.25), vec3(sx * 1.05, 1.5, sz * 2.25), 0.035, 7, AMBER); k.rod(vec3(sx * 1.05, 0.45, sz * 2.25), vec3(sx * 1.05, 1.5, sz * 2.25), 0.035, 7, AMBER) } } for x in [-0.32f32, 0.32] { k.beam(vec3(x * 1.2, 1.6, 2.02), vec3(x, 4.42, 2.02), 0.2, 0.02, 0.0, s(Mat::Leather, 0x7A4E36)) } k.rod(vec3(0.0, 4.5, 1.8), vec3(0.0, 4.5, 2.3), 0.34, 14, AMBER); k.rod(vec3(0.0, 4.5, 1.3), vec3(0.0, 4.5, 5.2), 0.06, 8, STEEL);
    // colliders: a waist-high line of cover with a way round the saw on both sides
    k.sb(vec3(-5.4, 0.9, 0.05), vec3(6.4, 1.75, 1.75)); k.sb(vec3(0.0, 0.24, 0.0), vec3(2.3, 0.48, 4.6)); k.sb(vec3(0.0, 2.5, 0.0), vec3(0.8, 4.5, 2.7)); for sz in [-1.0f32, 1.0] { k.sb(vec3(0.0, 1.6, sz * 1.72), vec3(2.4, 2.4, 0.3)) } k.sb(vec3(2.7, 0.9, 0.0), vec3(4.6, 1.76, 1.3)); k.sb(vec3(8.2, 0.45, 0.0), vec3(6.2, 0.92, 1.4)) }

/// Sawn boards laid up to dry: courses with sticks between them, so daylight shows through from the side. `f(course)` = x range that this course covers.
fn courses(k: &mut K, w: f32, n: i32, f: impl Fn(i32) -> (f32, f32)) -> f32 {
    let (b, g) = (0.195f32, 0.068f32); for x in [-2.0f32, 0.0, 2.0] { k.b(vec3(x, 0.13, 0.0), vec3(0.28, 0.28, w + 0.12), 0.02, HONEY_D) } let nb = if k.lod == 2 { 1 } else { 6 }; let bw = w / nb as f32; let mut y = 0.27;
    for i in 0..n { let (x0, x1) = f(i); if x1 - x0 < 0.5 { y += b + g; continue } for j in 0..nb { let h = hash2(i * 7 + j, 3, 9); let e = 0.10 * hash2(i * 7 + j, 4, 9); let z = -w * 0.5 + (j as f32 + 0.5) * bw; let c = if h > 0.8 { SAWN_D } else { SAWN.k(0.93 + 0.1 * h) }; k.b(vec3((x0 + x1) * 0.5 + e - 0.05, y + b * 0.5, z), vec3(x1 - x0 - e, b, bw - 0.018), 0.010, c);
            // mill mark: painted ends, the colour says who ordered it
            if k.lod < 2 && (i - j - 2).rem_euclid(11) < 3 { for sx in [-1.0f32, 1.0] { let x = (x0 + x1) * 0.5 + e - 0.05 + sx * ((x1 - x0 - e) * 0.5 + 0.004); k.b(vec3(x, y + b * 0.5, z), vec3(0.012, b * 0.8, bw * 0.86), 0.0, PAINT) } } }
        if k.lod == 2 && i % 4 == 1 { k.b(vec3(x1 - 0.02, y + b * 0.5, 0.0), vec3(0.06, b, w * 0.4), 0.0, PAINT) }
        y += b; if k.lod < 2 { let m = 4; for q in 0..m { let x = lerp(x0 + 0.2, x1 - 0.2, q as f32 / (m - 1) as f32); k.b(vec3(x, y + g * 0.5, 0.0), vec3(0.09, g, w + 0.06), 0.0, HONEY_D) } } else { k.b(vec3((x0 + x1) * 0.5, y + g * 0.5, 0.0), vec3(x1 - x0 - 0.3, g, w - 0.3), 0.0, HONEY_D.k(0.6)) } y += g }
    y }
/// Full stack 5 x 2.4 x 3.2 m under a canvas.
fn stack_a(k: &mut K) { let w = 2.4; let y = courses(k, w, 11, |i| (-2.5 + 0.05 * (i % 3) as f32, 2.5 - 0.04 * (i % 2) as f32));
    let n = if k.hi() { 10 } else { 4 }; let sag = grid(&lin(-1.5, 2.2, n), &lin(1.52, -1.52, n), 50.0, |x, z| { let e = saturate((z.abs() - 1.16) / 0.3); vec3(x + 0.05 * (z * 5.0).sin(), y + 0.13 + 0.03 * (x * 3.0 + z * 2.0).sin() - e * (0.45 + 0.12 * (x * 4.0).sin()), z.signum() * z.abs().min(1.24 + 0.05 * e)) }); k.put(sag, CLOTH); if k.lod < 2 { for x in [-1.0f32, 1.5] { k.tube(&[vec3(x, 0.16, -1.24), vec3(x, y - 0.1, -1.31), vec3(x, y + 0.19, -1.1), vec3(x, y + 0.19, 1.1), vec3(x, y - 0.1, 1.31), vec3(x, 0.16, 1.24)], &[0.025], 5, ROPE) } k.b(vec3(-0.3, y + 0.22, 0.2), vec3(0.42, 0.2, 0.3), 0.06, STONE) }
    k.sb(vec3(0.0, 1.6, 0.0), vec3(5.0, 3.22, 2.4)) }
/// Stack being taken down in three steps of 1.05 m: the way up from the yard.
fn stack_b(k: &mut K) { courses(k, 2.4, 11, |i| (if i < 3 { -2.5 } else if i < 7 { -0.85 } else { 0.8 }, 2.5)); let top = |n: i32| 0.27 + n as f32 * 0.263; for (x0, n) in [(-2.5f32, 3), (-0.85, 7), (0.8, 11)] { let h = top(n); k.sb(vec3((x0 + 2.5) * 0.5, h * 0.5, 0.0), vec3(2.5 - x0, h, 2.4)) } if k.lod < 2 { k.br(vec3(-1.7, top(3) + 0.09, 0.4), vec3(1.2, 0.14, 0.3), 0.01, Quat::from_rotation_y(0.4), SAWN) } }
/// Round timber waiting for the saw: 5 m larch logs, ends numbered in chalk.
fn logs(k: &mut K) { let r = 0.44f32; for row in 0..4i32 { for i in 0..5 - row { let q = row * 9 + i; let z = (i as f32 - (4 - row) as f32 * 0.5) * r * 2.04; let y = r + row as f32 * r * 1.76; let rr = r * (0.9 + 0.13 * hash2(q, 1, 3)); let j = 0.22 * (hash2(q, 2, 3) - 0.5); let l = 2.5; let m = cyl(rr, rr * 0.94, l * 2.0, k.segs(12), 0.0, 0); k.put(m.rot(Quat::from_rotation_z(-PI * 0.5)).at(vec3(j - l, y, z)), BARK.k(0.9 + 0.2 * hash2(q, 5, 3)));
        for sx in [-1.0f32, 1.0] { let x = j + sx * l; let m = cyl(rr * 0.93, rr * 0.9, 0.05, k.segs(12), 0.0, 2); k.put(m.rot(Quat::from_rotation_z(-sx * PI * 0.5)).at(vec3(x - sx * 0.02, y, z)), if hash2(q, 6, 3) > 0.7 { CUT_D } else { CUT }); if k.lod == 0 { k.rod(vec3(x, y, z), vec3(x + sx * 0.036, y, z), rr * 0.42, 9, CUT_D) } } } }
    for sx in [-1.0f32, 1.0] { for sz in [-1.0f32, 1.0] { k.beam(vec3(sx * 1.7, 0.0, sz * 2.45), vec3(sx * 1.7, 1.5, sz * 2.62), 0.14, 0.14, 0.02, HONEY_D) } }
    k.sb(vec3(0.0, 0.44, 0.0), vec3(5.0, 0.88, 4.5)); k.sb(vec3(0.0, 1.25, 0.0), vec3(5.0, 0.8, 3.5)); k.sb(vec3(0.0, 2.05, 0.0), vec3(5.0, 0.85, 2.5)); k.sb(vec3(0.0, 2.75, 0.0), vec3(5.0, 0.7, 1.5)) }

/// Slabs and bark thrown off the saw: a heap to kneel behind, 3 m across and 0.9 m high.
fn offcuts(k: &mut K) { let n = if k.lod == 0 { 46 } else if k.lod == 1 { 18 } else { 7 }; for i in 0..n { let h = |c: i32| hash2(i, c, 77); let a = h(1) * TAU; let lay = (i as f32 / n as f32).powf(1.35); let rr = 1.08 * (1.0 - lay * 0.8) * h(2).sqrt(); let c = vec3(a.cos() * rr, 0.07 + 0.60 * (1.0 - rr / 1.12).max(0.0) + 0.16 * h(10) + 0.10 * lay, a.sin() * rr * 0.8); let l = 1.1 + 1.0 * h(3); let q = Quat::from_rotation_y(h(4) * 1.1 - 0.55 + if h(8) > 0.8 { 1.3 } else { 0.0 }) * Quat::from_rotation_z((h(5) - 0.5) * 0.22); let w = if k.lod == 2 { 0.6 } else { 0.20 + 0.15 * h(6) };
        k.br(c, vec3(l, 0.055, w), 0.008, q, if h(7) > 0.45 { SAWN.k(0.9 + 0.1 * h(9)) } else { SAWN_D }); if k.lod < 2 && h(7) > 0.3 { k.br(c - q * Vec3::Y * 0.045, vec3(l * 0.98, 0.04, w * 0.9), 0.0, q, BARK) } }
    k.lathe(Vec3::ZERO, &[(1.05, -0.05), (0.85, 0.12), (0.50, 0.34), (0.18, 0.50), (0.02, 0.54)], 11, BARK.k(0.62));
    k.sb(vec3(0.0, 0.36, 0.0), vec3(2.3, 0.72, 1.6)) }
/// Two trestles with boards being measured, a coral rule and a pencil box.
fn trestles(k: &mut K) { for x in [-1.1f32, 1.1] { for sz in [-1.0f32, 1.0] { for sx in [-1.0f32, 1.0] { k.beam(vec3(x + sx * 0.17, 0.0, sz * 0.52), vec3(x, 0.78, sz * 0.40), 0.08, 0.05, 0.008, HONEY_D) } } k.b(vec3(x, 0.80, 0.0), vec3(0.11, 0.11, 1.25), 0.012, HONEY) } for (i, z) in [-0.37f32, 0.0, 0.36].into_iter().enumerate() { k.br(vec3(0.12 * i as f32 - 0.1, 0.885, z), vec3(3.5 - 0.3 * i as f32, 0.055, 0.31), 0.008, Quat::from_rotation_y(0.015 * (i as f32 - 1.0)), if i == 1 { SAWN_D } else { SAWN }) } k.br(vec3(0.3, 0.94, 0.05), vec3(1.3, 0.05, 0.34), 0.008, Quat::from_rotation_y(0.22), SAWN); k.br(vec3(-0.9, 0.925, -0.25), vec3(1.0, 0.016, 0.06), 0.0, Quat::from_rotation_y(-0.3), CORAL); k.b(vec3(1.3, 0.97, -0.3), vec3(0.28, 0.12, 0.16), 0.015, TEAL); k.sb(vec3(0.0, 0.46, 0.0), vec3(3.4, 0.92, 1.1)) }
/// Two-wheeled yard cart, loaded with short boards, resting on its handles (-X).
fn cart(k: &mut K) { let q = Quat::from_rotation_z(0.10); k.at(Mat4::from_rotation_translation(q, vec3(0.0, 0.62, 0.0)), |k| { k.b(vec3(0.1, 0.0, 0.0), vec3(2.3, 0.07, 1.15), 0.01, HONEY); for sz in [-1.0f32, 1.0] { k.b(vec3(-0.35, -0.07, sz * 0.5), vec3(3.5, 0.10, 0.09), 0.015, TEAL); k.b(vec3(1.2, 0.32, sz * 0.5), vec3(0.07, 0.62, 0.07), 0.01, TEAL) } for i in 0..12 { let j = hash2(i, 3, 31); k.b(vec3(0.05 + 0.14 * j, 0.075 + 0.062 * (i / 3) as f32, ((i % 3) as f32 - 1.0) * 0.33), vec3(2.0 + 0.3 * j, 0.056, 0.30), 0.006, if j > 0.7 { SAWN_D } else { SAWN }) } });
    for sz in [-1.0f32, 1.0] { k.at(t(0.2, 0.55, sz * 0.72) * rx(PI * 0.5), |k| { k.ring(Vec3::ZERO, 0.50, 0.045, 20, IRON); k.c(vec3(0.0, -0.07, 0.0), 0.09, 0.09, 0.14, 8, 0.01, AMBER); for i in 0..8 { let d = hd(i as f32 / 8.0 * TAU); k.beam(d * 0.08, d * 0.48, 0.045, 0.035, 0.0, AMBER) } }) } k.rod(vec3(0.2, 0.55, -0.72), vec3(0.2, 0.55, 0.72), 0.03, 6, IRON); k.sb(vec3(0.15, 0.55, 0.0), vec3(2.5, 1.1, 1.5)) }
/// The sawdust hill, 15 m across and 5 m high, under the cyclone that the saw blows into. You can run up it and you can jump into it.
fn dust_heap(k: &mut K) {
    let (rr, hh) = (7.6f32, 5.0f32); let prof = move |q: f32| { let q = q.min(1.0); hh * (1.0 - q).powf(1.05) * (1.0 - 0.10 * (1.0 - q).powi(6) * 6.0 * 0.2) }; let (nu, nv) = ([44usize, 22, 11][k.lod as usize], [14usize, 7, 4][k.lod as usize]);
    let m = grid(&lin(0.0, TAU, nu), &lin(0.0, 1.0, nv), 80.0, |u, v| { let q = 1.0 - v; let a = -u; let lob = 1.0 + 0.09 * (a * 2.0 + 0.7).cos() + 0.05 * (a * 5.0).sin(); let d = q * rr * lob; let p = vec3(a.cos() * d, 0.0, a.sin() * d); let rill = 0.16 * q * (1.0 - q) * 4.0 * (a * 11.0 + 2.0 * (a * 3.0).sin()).sin(); let e = if q > 0.985 { -0.25 } else { 0.0 }; p + Vec3::Y * (prof(q) + rill * 0.8 + e) }); k.put(m, s(Mat::Sand, 0xFFE0AC));
    let n = 16; for i in 0..n { let a = (i as f32 + 0.5) / n as f32 * TAU; let d = hd(a); for (q0, q1) in [(1.0f32, 0.68f32), (0.68, 0.40), (0.40, 0.14)] { let (a, b) = (d * q0 * rr + Vec3::Y * prof(q0), d * q1 * rr + Vec3::Y * prof(q1)); k.sramp(a, b, 2.0 * q0 * rr * (PI / n as f32).tan() + 0.05, 0.6) } } k.sc(vec3(0.0, 0.0, 0.0), 0.14 * rr, prof(0.14)); for q in [0.9f32, 0.74, 0.58, 0.42, 0.27] { k.sc(vec3(0.0, 0.0, 0.0), 0.95 * q * rr, prof(q) - 0.12) } // no hollow under the slopes
    // cyclone on four legs, shovel left standing in the side
    for sx in [-1.0f32, 1.0] { for sz in [-1.0f32, 1.0] { k.beam(vec3(sx * 2.7, 0.0, sz * 2.7), vec3(sx * 1.15, 10.2, sz * 1.15), 0.20, 0.20, 0.02, HONEY_D); k.sbr(vec3(sx * 1.93, 5.1, sz * 1.93), vec3(0.22, 10.4, 0.22), Quat::from_rotation_arc(Vec3::Y, vec3(sx * -1.55, 10.2, sz * -1.55).normalize())) } for y in [6.4f32, 9.0] { let q = lerp(2.7, 1.15, y / 10.2); k.beam(vec3(-q, y, sx * q), vec3(q, y, sx * q), 0.13, 0.16, 0.015, HONEY_D); k.beam(vec3(sx * q, y, -q), vec3(sx * q, y, q), 0.13, 0.16, 0.015, HONEY_D) } }
    k.lathe(vec3(0.0, 0.0, 0.0), &[(0.20, 6.5), (0.24, 7.0), (1.28, 9.6), (1.34, 9.7), (1.34, 11.3), (1.22, 11.45), (0.5, 11.9), (0.5, 12.3), (0.02, 12.45)], 22, GALV); k.ring(vec3(0.0, 9.68, 0.0), 1.36, 0.07, 22, CORAL); k.ring(vec3(0.0, 11.32, 0.0), 1.36, 0.07, 22, CREAM); k.rod(vec3(-2.6, 10.7, -0.85), vec3(0.0, 10.7, -0.85), 0.40, 14, GALV); k.sc(vec3(0.0, 9.5, 0.0), 1.36, 2.0);
    k.rod(vec3(3.1, 2.7, 3.2), vec3(3.4, 4.3, 3.6), 0.03, 6, SAWN_D); k.b(vec3(3.42, 4.36, 3.62), vec3(0.24, 0.05, 0.05), 0.0, HONEY_D) }
/// Where the blower pipe leaves the shed ridge: bends from upright to +X.
fn dust_riser(k: &mut K) { let n = if k.hi() { 6 } else { 3 }; let mut p = vec![vec3(0.0, 5.12, 0.0)]; for i in 0..=n { let a = i as f32 / n as f32 * PI * 0.5; p.push(vec3(1.2 - 1.2 * a.cos(), 9.5 + 1.2 * a.sin(), 0.0)) } p.push(vec3(2.0, 10.7, 0.0)); k.tube(&p, &[0.38], 14, GALV); k.rod(vec3(0.0, 8.55, 0.0), vec3(0.0, 8.98, 0.0), 0.5, 14, STEEL); k.rod(vec3(0.0, 9.36, 0.0), vec3(0.0, 9.5, 0.0), 0.44, 14, CORAL) }
/// 10 m of blower pipe on one trestle, centre line 10.7 m up.
fn dust_pipe(k: &mut K) { k.rod(vec3(-5.0, 10.7, 0.0), vec3(5.0, 10.7, 0.0), 0.38, 14, GALV); for x in [-4.9f32, 0.0] { k.rod(vec3(x - 0.07, 10.7, 0.0), vec3(x + 0.07, 10.7, 0.0), 0.44, 14, STEEL) } for sz in [-1.0f32, 1.0] { k.beam(vec3(0.0, -0.35, sz * 1.74), vec3(0.0, 10.4, sz * 0.32), 0.2, 0.2, 0.02, HONEY_D); k.sbr(vec3(0.0, 5.2, sz * 1.0), vec3(0.22, 10.5, 0.22), Quat::from_rotation_arc(Vec3::Y, vec3(0.0, 10.4, sz * -1.38).normalize())) } for y in [2.6f32, 5.6, 8.4] { let q = lerp(1.7, 0.32, y / 10.4); k.b(vec3(0.0, y, 0.0), vec3(0.12, 0.18, q * 2.0 + 0.3), 0.015, HONEY_D) } k.beam(vec3(0.0, 2.7, -1.3), vec3(0.0, 5.5, 0.95), 0.08, 0.14, 0.0, HONEY_D) }

// ---------------------------------------------------------------- the north yard and the ground
/// Whole trunks on bearers, 11 m along X, thick ends at -X: chest-high from the side, 1.9 m where two lie on top.
fn trunks(k: &mut K) {
    for x in [-3.8f32, 0.2, 4.0] { k.b(vec3(x, 0.10, 0.0), vec3(0.24, 0.24, 3.9), 0.03, HONEY_D) }
    for (i, (z, y, x0, x1)) in [(-1.18f32, 0.0f32, -5.6f32, 5.4f32), (0.0, 0.0, -5.3, 5.7), (1.16, 0.0, -5.7, 5.0), (-0.58, 0.92, -5.0, 5.3), (0.60, 0.90, -5.4, 4.6)].into_iter().enumerate() { let (r0, r1) = (0.56 - 0.02 * i as f32, 0.36); let n = if k.lod == 0 { 7 } else { 3 }; let ys = |x: f32| y + 0.22 + lerp(r0, r1, (x - x0) / (x1 - x0));
        let p: Vec<Vec3> = (0..n).map(|j| { let x = lerp(x0, x1, j as f32 / (n - 1) as f32); vec3(x, ys(x), z + 0.05 * (x * 0.7 + i as f32).sin()) }).collect(); let rr: Vec<f32> = (0..n).map(|j| lerp(r0, r1, j as f32 / (n - 1) as f32)).collect(); k.tube(&p, &rr, 12, BARK.k(0.88 + 0.07 * i as f32));
        k.rod(p[0] - Vec3::X * 0.02, p[0] + Vec3::X * 0.03, r0 * 0.93, 12, CUT); let e = p[n - 1]; k.rod(e - Vec3::X * 0.03, e + Vec3::X * 0.02, r1 * 0.93, 12, CUT_D); if k.lod == 0 { k.rod(p[0] - Vec3::X * 0.03, p[0], r0 * 0.4, 9, CUT_D); for j in 0..5 { let q = hash2(i as i32 * 9 + j, 2, 41); let x = lerp(x0 + 1.5, x1 - 0.4, q); let a = 0.4 + 2.3 * hash2(j, i as i32, 42); let d = vec3(0.35, a.sin(), a.cos()); let c = vec3(x, ys(x), z); let r = lerp(r0, r1, (x - x0) / (x1 - x0)); k.cone(c + d * r * 0.7, c + d * (r + 0.22), 0.06, 0.045, 6, BARK.k(0.8)) } } }
    k.at(t(-5.43, 0.78, 0.0) * ry(PI * 0.5), |k| k.text(Vec3::ZERO, "23", 0.34, 0.01, CORAL));
    k.sb(vec3(-0.1, 0.6, 0.0), vec3(11.0, 2.44, 2.8)) } // one block, 0.6 m into the ground: a ledge between the layers caught the feet of walkers
/// Yard trailer, 5.4 m along X, drawbar at -X, loaded with sawn beams under two straps.
fn trailer(k: &mut K) {
    for sz in [-1.0f32, 1.0] { k.b(vec3(0.3, 0.78, sz * 0.6), vec3(5.0, 0.18, 0.12), 0.02, CORAL); for x in [0.1f32, 1.3] { k.rod(vec3(x, 0.44, sz * 0.86), vec3(x, 0.44, sz * 1.10), 0.44, 16, INK); k.rod(vec3(x, 0.44, sz * 1.09), vec3(x, 0.44, sz * 1.13), 0.22, 12, CREAM) } for x in [-1.9f32, 0.7, 2.6] { k.b(vec3(x, 1.42, sz * 1.02), vec3(0.09, 1.1, 0.09), 0.012, STEEL) } k.beam(vec3(-2.2, 0.76, sz * 0.6), vec3(-3.5, 0.62, 0.0), 0.10, 0.12, 0.015, CORAL) }
    k.b(vec3(0.3, 0.90, 0.0), vec3(5.0, 0.07, 2.1), 0.012, HONEY_D); k.ring(vec3(-3.62, 0.62, 0.0), 0.10, 0.03, 10, IRON); k.rod(vec3(-3.1, 0.05, 0.0), vec3(-3.1, 0.7, 0.0), 0.035, 7, STEEL);
    for row in 0..5i32 { let n = if row == 4 { 4 } else { 6 }; for i in 0..n { let j = hash2(row * 7 + i, 3, 55); let z = (i as f32 - (n - 1) as f32 * 0.5) * 0.312; k.b(vec3(0.3 + 0.25 * (j - 0.5), 1.05 + row as f32 * 0.235, z), vec3(4.7, 0.225, 0.296), 0.012, if j > 0.75 { SAWN_D } else { SAWN.k(0.92 + 0.1 * j) }) } }
    for x in [-1.0f32, 1.7] { k.tube(&[vec3(x, 0.9, -1.0), vec3(x, 1.85, -0.99), vec3(x, 2.14, -0.62), vec3(x, 2.14, 0.62), vec3(x, 1.85, 0.99), vec3(x, 0.9, 1.0)], &[0.028], 5, AMBER) } k.b(vec3(2.82, 0.8, 0.0), vec3(0.05, 0.16, 1.9), 0.0, INK); for sz in [-1.0f32, 1.0] { k.b(vec3(2.86, 0.8, sz * 0.8), vec3(0.03, 0.1, 0.22), 0.0, CORAL) }
    k.sb(vec3(0.3, 1.25, 0.0), vec3(5.0, 1.75, 2.1)); k.sb(vec3(-2.9, 0.62, 0.0), vec3(1.4, 0.4, 0.5)) }
/// The drag sledge of the hill crew: two runners along X, one trunk chained on, nose up at -X.
fn sledge(k: &mut K) {
    for sz in [-1.0f32, 1.0] { k.tube(&[vec3(-2.3, 0.62, sz * 0.62), vec3(-2.0, 0.26, sz * 0.62), vec3(-1.5, 0.11, sz * 0.62), vec3(1.9, 0.09, sz * 0.62)], &[0.10], 7, HONEY_D); k.b(vec3(0.2, 0.02, sz * 0.62), vec3(3.4, 0.03, 0.14), 0.0, IRON) } for x in [-1.3f32, 0.1, 1.5] { k.b(vec3(x, 0.24, 0.0), vec3(0.2, 0.18, 1.6), 0.02, HONEY); for sz in [-1.0f32, 1.0] { k.beam(vec3(x, 0.3, sz * 0.72), vec3(x, 0.78, sz * 0.58), 0.1, 0.1, 0.01, HONEY) } }
    k.tube(&[vec3(-2.6, 0.98, 0.05), vec3(0.0, 0.84, 0.0), vec3(2.9, 0.72, -0.04)], &[0.44, 0.47, 0.50], 13, BARK); k.rod(vec3(2.88, 0.72, -0.04), vec3(2.94, 0.72, -0.04), 0.46, 13, CUT); k.rod(vec3(-2.65, 0.98, 0.05), vec3(-2.58, 0.98, 0.05), 0.40, 13, CUT_D); if k.lod < 2 { for x in [-1.2f32, 1.45] { k.at(t(x, 0.84 - 0.045 * x, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.50, 0.03, 14, IRON)) } k.tube(&[vec3(-2.25, 0.5, -0.62), vec3(-3.1, 0.2, -0.2), vec3(-3.7, 0.04, 0.3), vec3(-3.1, 0.03, 0.7)], &[0.03], 5, ROPE) }
    k.sb(vec3(0.1, 0.62, 0.0), vec3(5.4, 1.24, 1.1)) }
/// Crosscut bench, 4 m along X: a big round blade behind a coral guard, a log pushed half through, short rounds dropped at the end.
fn crosscut(k: &mut K) {
    for x in [-1.8f32, 1.0] { for sz in [-1.0f32, 1.0] { k.beam(vec3(x, 0.0, sz * 0.6), vec3(x, 0.72, sz * 0.42), 0.12, 0.12, 0.015, HONEY_D) } } k.b(vec3(-0.5, 0.78, 0.0), vec3(3.6, 0.14, 1.1), 0.02, HONEY); k.rod(vec3(-2.4, 1.14, 0.0), vec3(0.42, 1.14, 0.0), 0.29, 13, BARK); k.rod(vec3(0.42, 1.14, 0.0), vec3(0.45, 1.14, 0.0), 0.27, 13, CUT); k.rod(vec3(-2.43, 1.14, 0.0), vec3(-2.4, 1.14, 0.0), 0.27, 13, CUT_D);
    k.rod(vec3(0.55, 1.18, 0.0), vec3(0.57, 1.18, 0.0), 0.62, if k.lod == 0 { 30 } else { 14 }, BLADE); k.rod(vec3(0.50, 1.18, 0.0), vec3(0.62, 1.18, 0.0), 0.13, 10, IRON); k.b(vec3(0.56, 1.60, 0.0), vec3(0.16, 0.5, 1.36), 0.05, CORAL); k.b(vec3(0.75, 0.55, 0.62), vec3(0.8, 0.7, 0.5), 0.05, INK); k.rod(vec3(0.75, 0.95, 0.62), vec3(0.75, 1.5, 0.62), 0.05, 8, STEEL);
    for (x, z, r, l) in [(1.7f32, 0.1f32, 0.27f32, 0.42f32), (2.2, -0.35, 0.28, 0.40), (2.15, 0.45, 0.26, 0.44), (1.95, 0.02, 0.27, 0.41)] { let y = if l == 0.41 { 0.44 } else { 0.0 }; k.rod(vec3(x, y, z), vec3(x, y + l, z), r, 12, BARK); k.rod(vec3(x, y + l - 0.01, z), vec3(x, y + l + 0.015, z), r * 0.93, 12, CUT) }
    k.sb(vec3(-0.6, 0.72, 0.0), vec3(3.8, 1.44, 1.2)); k.sb(vec3(0.62, 1.0, 0.1), vec3(1.0, 1.9, 1.4)); k.sb(vec3(1.95, 0.3, 0.05), vec3(0.9, 0.6, 1.2)) }
/// A stack just begun: five courses, the sixth half laid, sticks and boards ready beside it. 1.6 m: you see over it standing.
fn stack_c(k: &mut K) { let y = courses(k, 2.4, 5, |i| (-2.5 + 0.06 * (i % 2) as f32, 2.5)); for i in 0..3 { let j = hash2(i, 4, 61); k.b(vec3(0.05 * j, y + 0.1, -1.0 + 0.40 * i as f32), vec3(4.95, 0.195, 0.38), 0.01, if i == 1 { SAWN_D } else { SAWN }) } if k.lod < 2 { k.br(vec3(0.4, y + 0.11, 0.75), vec3(4.6, 0.19, 0.38), 0.01, Quat::from_rotation_y(0.14), SAWN); for i in 0..5 { k.br(vec3(-1.6 + 0.12 * i as f32, 0.08 + 0.05 * i as f32, 1.75), vec3(0.09, 0.07, 2.0), 0.0, Quat::from_rotation_y(1.2 + 0.2 * i as f32), HONEY_D) } } k.sb(vec3(0.0, 0.85, 0.0), vec3(5.0, 1.72, 2.4)) }
/// A stack that slid: the +Z half has gone over and lies fanned out, the rest leans.
fn stack_d(k: &mut K) { courses(k, 1.2, 8, |i| (-2.5 + 0.10 * (i % 3) as f32, 2.4 - 0.12 * (i % 2) as f32)); let n = if k.lod == 2 { 6 } else { 17 }; for i in 0..n { let h = |c: i32| hash2(i, c, 71); let q = i as f32 / n as f32; let z = 1.0 + 1.9 * q; let y = (1.55 - 1.45 * q.sqrt()).max(0.08) + 0.10 * h(1); k.br(vec3(0.5 * (h(2) - 0.5), y, z), vec3(4.3 + 0.7 * h(3), 0.19, 0.38), 0.01, Quat::from_rotation_y((h(4) - 0.5) * 0.75) * Quat::from_rotation_x(0.55 * (1.0 - q) + 0.1 * h(5)), if h(6) > 0.72 { SAWN_D } else { SAWN.k(0.92 + 0.1 * h(7)) }) }
    if k.lod < 2 { k.br(vec3(-0.6, 0.42, 2.7), vec3(1.6, 0.03, 1.2), 0.0, Quat::from_rotation_x(0.35) * Quat::from_rotation_y(0.4), CLOTH) } k.sb(vec3(0.0, 1.18, 0.0), vec3(5.0, 2.36, 1.25)); k.sb(vec3(0.0, 0.62, 1.15), vec3(4.6, 1.24, 1.1)); k.sb(vec3(0.0, 0.25, 2.25), vec3(4.6, 0.5, 1.2)) }
/// Flat piece with ready texture coordinates, 3 cm above the ground.
fn flat(k: &mut K, nx: usize, nz: usize, m: Mat, col: [u8; 3], p: impl Fn(f32, f32) -> (Vec3, Vec2)) { let mut o = MeshData::new(); for i in 0..=nx { for j in 0..=nz { let (q, uv) = p(i as f32 / nx as f32, j as f32 / nz as f32); let mut v = Vertex::new(q, Vec3::Y, uv); v.mat = m as u8; v.col = [col[0], col[1], col[2], 255]; o.verts.push(v) } } let w = nz as u32 + 1; for i in 0..nx as u32 { for j in 0..nz as u32 { let a = i * w + j; let (b, c, d) = (a + 1, a + w, a + w + 1); let up = |x: u32, y: u32, z: u32| { let q = |i: u32| o.verts[i as usize].p(); (q(y) - q(x)).cross(q(z) - q(x)).y > 0.0 }; if up(a, b, c) { o.idx.extend([a, b, c, b, d, c]) } else { o.idx.extend([a, c, b, b, c, d]) } } } k.raw(o) }
/// Two wheel ruts, 8 m along X.
fn ruts(k: &mut K) { for (z, v0) in [(-0.8f32, 0.0f32), (0.8, 0.25)] { flat(k, 4, 1, Mat::RutTrack, [255; 3], |u, w| (vec3(-4.0 + 8.0 * u, 0.03, z + w - 0.5), vec2(2.0 * u, v0 + 0.004 + 0.242 * w))) } }
/// Chips and dust blown together around a post: a low ragged cone, 1.3 m.
fn chips(k: &mut K) { let n = if k.lod == 0 { 18 } else { 9 }; flat(k, n, 3, Mat::EdgeLitter, [246, 214, 160], |u, w| { let a = u * TAU; let r = 0.12 + 1.2 * w; (vec3(a.cos() * r, 0.03 + 0.20 * (1.0 - w).powi(2), a.sin() * r), vec2(u * 3.0, w)) }) }
/// The sign to the hill door: a post with a lamp and a hand-painted arrow, pointing along -X and up.
fn waymark(k: &mut K) { k.br(vec3(0.0, 1.35, 0.0), vec3(0.16, 2.9, 0.16), 0.02, Quat::from_rotation_z(0.03), HONEY_D); k.at(t(-0.25, 1.75, -0.11) * rz(-0.28), |k| { let p = [vec2(-0.95, 0.0), vec2(-0.55, 0.32), vec2(-0.55, 0.17), vec2(0.62, 0.19), vec2(0.60, -0.17), vec2(-0.55, -0.16), vec2(-0.55, -0.31)]; k.ex(&p, 0.05, 0.0, Mat4::IDENTITY, CORAL); k.text(vec3(0.05, 0.0, -0.035), "TOP BUNK", 0.17, 0.01, CREAM); k.text_b(vec3(0.05, 0.0, 0.035), "TOP BUNK", 0.17, 0.01, CREAM) });
    k.beam(vec3(0.0, 2.72, 0.0), vec3(-0.55, 2.78, 0.0), 0.06, 0.07, 0.0, IRON); let p = vec3(-0.5, 2.42, 0.0); k.rod(p + Vec3::Y * 0.2, p + Vec3::Y * 0.34, 0.012, 5, IRON); k.b(p + Vec3::Y * 0.19, vec3(0.28, 0.05, 0.28), 0.01, INK); k.b(p, vec3(0.2, 0.32, 0.2), 0.02, LAMP); k.b(p - Vec3::Y * 0.18, vec3(0.26, 0.05, 0.26), 0.01, INK); k.sb(vec3(0.0, 1.35, 0.0), vec3(0.18, 2.9, 0.18)) }

// ---------------------------------------------------------------- the people of the trees
/// The mapper's wall (stands against a wall, front -Z, 2.2 m wide): the forest drawn stand by stand, one colour for every age, pins and a string.
fn map_wall(k: &mut K) { for sx in [-1.0f32, 1.0] { k.b(vec3(sx * 1.0, 1.06, 0.03), vec3(0.09, 2.16, 0.07), 0.008, HONEY_D) } k.b(vec3(0.0, 1.5, 0.0), vec3(2.2, 1.35, 0.05), 0.012, HONEY_D); k.b(vec3(0.0, 1.5, -0.03), vec3(2.06, 1.21, 0.02), 0.0, CREAM); let ages = [s(Mat::Flat, 0xE9D9A6), s(Mat::Flat, 0xF0C04E), s(Mat::Flat, 0xE09A34), s(Mat::Flat, 0xB9702C), s(Mat::Flat, 0x7C4A2A)]; for i in 0..5 { let x = -0.78 + 0.38 * i as f32; let n = 6 + i % 2; let p: Vec<Vec2> = (0..n).map(|j| { let a = j as f32 / n as f32 * TAU; let r = 0.17 + 0.05 * hash2(i as i32, j as i32, 81); vec2(a.cos() * r, a.sin() * r * 1.35) }).collect(); k.ex(&p, 0.012, 0.0, t(x, 1.52 + 0.20 * (i as f32 * 2.1).sin(), -0.045), ages[i]) }
    if k.lod < 2 { let pin = |i: i32| vec3(-0.78 + 0.38 * i as f32, 1.52 + 0.20 * (i as f32 * 2.1).sin(), -0.07); for i in 0..5 { k.ball(pin(i), 0.022, 6, CORAL); if i < 4 { k.rod(pin(i), pin(i + 1), 0.006, 4, CORAL) } } for (i, x) in [-0.7f32, -0.2, 0.35, 0.8].into_iter().enumerate() { k.at(t(x, 0.62, -0.10) * rz(PI * 0.5), |k| k.c(vec3(0.0, -0.3, 0.0), 0.05, 0.05, 0.6, 9, 0.0, if i % 2 == 0 { CREAM } else { s(Mat::Flat, 0xE9D9A6) })) } k.b(vec3(0.0, 0.54, -0.08), vec3(2.1, 0.04, 0.24), 0.008, HONEY) } }
/// Half a rowing boat, 2.7 m along X, built where it can never leave: ribs all along, planks on one side only, cut off flat at +X.
fn boat_half(k: &mut K) { let keel = |u: f32| vec3(lerp(-1.4, 1.3, u), 0.62 + 0.38 * (1.0 - u).powi(4), 0.0); let rib = |u: f32, a: f32| { let w = 0.58 * (1.0 - (1.0 - u).powi(3)); let h = 0.52 + 0.14 * (1.0 - u).powi(2); keel(u) + vec3(0.0, h * (1.0 - (a * PI * 0.5).cos()), w * (a * PI * 0.5).sin()) };
    let n = if k.lod == 0 { 9 } else { 4 }; let kp: Vec<Vec3> = (0..n).map(|i| keel(i as f32 / (n - 1) as f32)).collect(); k.tube(&kp, &[0.045], 6, HONEY_D); for i in 0..7 { let u = 0.12 + 0.88 * i as f32 / 6.0; for sg in [-1.0f32, 1.0] { let m = if k.lod == 0 { 6 } else { 3 }; let p: Vec<Vec3> = (0..=m).map(|j| rib(u, j as f32 / m as f32) * vec3(1.0, 1.0, sg)).collect(); k.tube(&p, &[0.022], 5, HONEY) } }
    let (nu, nv) = if k.lod == 0 { (9, 6) } else { (4, 3) }; for (off, flip) in [(0.028f32, false), (0.046, true)] { let mut hull = grid(&lin(0.02, 1.0, nu), &lin(0.0, 0.8, nv), 40.0, |u, a| rib(u, a) * vec3(1.0, 1.0, -1.0) + vec3(0.0, -off * 0.7, -off)); if flip { for c in hull.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut hull.verts { let n = -v.n(); v.set_n(n) } } k.put(hull, CORAL) } for x in [-0.7f32, 0.8] { k.b(vec3(x, 0.52, 0.0), vec3(0.09, 0.09, 0.9), 0.01, SAWN_D); for sg in [-1.0f32, 1.0] { k.beam(vec3(x, 0.5, sg * 0.36), vec3(x, 0.0, sg * 0.46), 0.07, 0.05, 0.0, SAWN_D) } }
    if k.lod < 2 { for i in 0..4 { k.br(vec3(0.1, 0.04 + 0.035 * i as f32, 0.62), vec3(1.7, 0.03, 0.14), 0.0, Quat::from_rotation_y(0.05 * i as f32), SAWN) } } k.sb(vec3(0.0, 0.62, 0.0), vec3(2.7, 1.24, 1.2)) }

/// Everybody born at the mill gets a larch. Oldest at -X; the last name is still wet.
pub const NAMES: [&str; 7] = ["MAREN", "ODDLEIF", "TULI", "ANSA", "BEX", "IVO", "PELLE"];
/// Seven name boards, one every 5 m along X, the middle one at x = 0. The trees are placed behind them by the region.
fn name_row(k: &mut K) { for (i, n) in NAMES.iter().enumerate() { let x = i as f32 * 5.0 - 15.0; let q = 0.05 * (i as f32 * 2.3).sin(); let c = [HONEY_D, CORAL, CREAM, TEAL, AMBER, INK, CORAL][i]; k.at(t(x, 0.0, -0.75) * rz(q), |k| { k.b(vec3(0.0, -0.05, 0.0), vec3(0.07, 1.32, 0.05), 0.008, HONEY_D); k.br(vec3(0.0, 0.66, -0.03), vec3(0.78, 0.26, 0.035), 0.01, Quat::from_rotation_x(0.2), c); k.at(t(0.0, 0.66, -0.055) * rx(0.2), |k| k.text(Vec3::ZERO, n, 0.13, 0.008, if i == 2 { INK } else { CREAM })) }) } }
/// Planted yesterday: a dark mound, a hand-high shoot, spade, can, and a board with wet paint and nobody's name yet but one letter.
fn name_new(k: &mut K) { let u = lin(0.0, TAU, if k.lod == 0 { 18 } else { 9 }); let m = grid(&u, &lin(0.0, 1.0, 4), 70.0, |a, v| { let r = 0.62 * (1.0 - v) * (1.0 + 0.10 * (a * 3.0).sin()); vec3((-a).cos() * r, -0.03 + 0.20 * (1.0 - (1.0 - v).powi(2)), (-a).sin() * r) }); k.put(m, s(Mat::Dirt, 0x9A7A66)); for i in 0..5 { let a = i as f32 * 2.4; k.cone(vec3(0.0, 0.2 + 0.05 * i as f32, 0.0), vec3(a.cos() * 0.11, 0.30 + 0.055 * i as f32, a.sin() * 0.11), 0.018, 0.004, 5, AMBER) } k.rod(vec3(0.0, 0.1, 0.0), vec3(0.01, 0.56, 0.0), 0.012, 5, HONEY_D);
    k.beam(vec3(0.72, 0.0, 0.3), vec3(0.86, 1.05, 0.34), 0.04, 0.04, 0.008, HONEY); k.b(vec3(0.70, 0.02, 0.29), vec3(0.2, 0.3, 0.03), 0.01, STEEL); k.b(vec3(0.87, 1.08, 0.34), vec3(0.18, 0.04, 0.04), 0.008, HONEY_D); k.c(vec3(-0.8, 0.0, 0.25), 0.15, 0.13, 0.27, 12, 0.01, TEAL); k.beam(vec3(-0.92, 0.10, 0.25), vec3(-1.18, 0.30, 0.25), 0.04, 0.04, 0.0, TEAL); k.at(t(-0.8, 0.30, 0.25) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.11, 0.014, 10, TEAL));
    k.b(vec3(0.0, 0.28, -0.75), vec3(0.07, 0.66, 0.05), 0.008, SAWN_D); k.br(vec3(0.0, 0.66, -0.78), vec3(0.78, 0.26, 0.035), 0.01, Quat::from_rotation_x(0.2), CREAM); k.at(t(0.24, 0.66, -0.805) * rx(0.2), |k| k.text(Vec3::ZERO, "R", 0.13, 0.008, CORAL)); k.c(vec3(0.42, 0.0, -0.9), 0.07, 0.07, 0.12, 10, 0.0, STEEL); k.c(vec3(0.42, 0.115, -0.9), 0.058, 0.058, 0.01, 10, 0.0, CORAL) }

// ---------------------------------------------------------------- the crew house
/// Everything that turns two plain log blocks (10 x 10 m, two storeys at -X, one storey at +X) into the crew house: one steep roof that runs down low over
/// the wood store (+X), its gable with the great blade to the yard (-Z), gallery with washing and boots, stair at the -X end, field stone chimney.
fn crew(k: &mut K) {
    let (n, r, kink, low) = (vec2(-11.9, 7.2), vec2(-5.0, 15.0), vec2(1.0, 8.25), vec2(13.4, 3.9)); let zf = -5.22f32;
    // roof: ridge along Z, 7.9 m to the front (over the gallery), 6.1 to the back
    k.at(t(0.0, 0.0, -0.9) * ry(PI * 0.5), |k| { let l = 14.0; slope(k, l, (n.x, n.y), (r.x, r.y), 13, SHAKE, 0.05); slope(k, l, (kink.x, kink.y), (r.x, r.y), 12, SHAKE, 0.05); slope(k, l, (low.x, low.y), (kink.x - 0.1, kink.y + 0.02), 15, SHAKE, 0.05) });
    k.b(vec3(r.x, r.y + 0.10, -0.9), vec3(0.42, 0.14, 14.2), 0.03, HONEY_D);
    // gables, boarded upright, front and back; the front one also closes the step between the blocks
    let g = [vec2(-10.25, 7.8), vec2(-10.25, 8.85), vec2(-5.0, 14.75), vec2(0.75, 8.3), vec2(10.2, 5.0), vec2(10.2, 3.9), vec2(0.05, 3.9), vec2(0.05, 7.8)];
    for (z, a) in [(zf, 1.0f32), (5.22, -1.0)] { k.ex(&g, 0.10, 0.0, t(0.0, 0.0, z), HONEY); if k.lod < 2 { let top = |x: f32| if x < -5.0 { 14.75 + (x + 5.0) * 1.124 } else if x < 0.75 { 14.75 - (x + 5.0) * 1.122 } else { 8.3 - (x - 0.75) * 0.349 }; for i in 0..34 { let x = -10.0 + 0.61 * i as f32; let y0 = if x < 0.0 { 7.8 } else { 3.9 }; k.b(vec3(x, (y0 + top(x)) * 0.5, z - a * 0.07), vec3(0.09, top(x) - y0, 0.05), 0.0, if hash2(i, 3, 91) > 0.8 { SAWN_D } else { HONEY_D }) } } }
    k.b(vec3(-5.1, 7.86, zf - 0.09), vec3(10.6, 0.26, 0.2), 0.02, SAWN); k.b(vec3(5.1, 4.0, zf - 0.09), vec3(10.3, 0.24, 0.2), 0.02, SAWN); k.b(vec3(0.05, 6.0, zf - 0.05), vec3(0.26, 4.0, 0.26), 0.02, HONEY_D);
    // barge boards, crossed at the ridge, with a tie high up
    for z in [-7.98f32, 6.18] { let e = |k: &mut K, a: Vec2, b: Vec2| k.beam(vec3(a.x, a.y - 0.05, z), vec3(b.x, b.y - 0.05, z), 0.09, 0.42, 0.015, SAWN); let u = (r - n).normalize() * 0.9; e(k, n, r + u); let v = (r - kink).normalize() * 0.9; e(k, kink, r + v); e(k, low, kink) } k.beam(vec3(-7.0, 12.55, -7.9), vec3(-3.0, 12.55, -7.9), 0.14, 0.24, 0.02, HONEY_D);
    // the great blade, hung under the ridge, and one group of three windows
    let c = vec3(-5.0, 11.95, zf - 0.24); let teeth = if k.lod == 0 { 26 } else { 13 }; let blade: Vec<Vec2> = (0..teeth * 2).map(|i| { let a = i as f32 / (teeth * 2) as f32 * TAU; let q = if i % 2 == 0 { 1.42 } else { 1.22 }; vec2(a.cos() * q, a.sin() * q) }).collect(); k.ex(&blade, 0.06, 0.0, t(c.x, c.y, c.z), SIGN); k.rod(c - Vec3::Z * 0.10, c + Vec3::Z * 0.12, 0.30, 14, CORAL); k.rod(c - Vec3::Z * 0.14, c, 0.09, 8, IRON); if k.lod < 2 { for i in 0..5 { let a = i as f32 * TAU / 5.0; let d = vec3(a.cos(), a.sin(), 0.0); k.rod(c + d * 0.72 - Vec3::Z * 0.04, c + d * 0.72 + Vec3::Z * 0.02, 0.11, 8, IRON) } }
    for i in -1..=1 { let x = -5.0 + 1.36 * i as f32; let h = if i == 0 { 1.5 } else { 1.2 }; let y = 8.35 + h * 0.5; k.b(vec3(x, y, zf - 0.13), vec3(1.30, h + 0.26, 0.12), 0.015, SAWN); k.b(vec3(x, y, zf - 0.18), vec3(1.02, h, 0.06), 0.0, LAMP); k.b(vec3(x, y, zf - 0.22), vec3(0.06, h, 0.04), 0.0, SAWN); k.b(vec3(x, y + 0.1, zf - 0.22), vec3(1.02, 0.06, 0.04), 0.0, SAWN) }
    // gallery at the first floor, posts up to the roof
    let gy = 4.0f32; let (gx0, gx1, gz) = (-11.9f32, 6.0f32, -7.35f32); let nb = if k.lod == 0 { 24 } else { 1 }; let w = (gx1 - gx0) / nb as f32; for i in 0..nb { k.b(vec3(gx0 + (i as f32 + 0.5) * w, gy - 0.04, (gz - 5.12) * 0.5), vec3(w - 0.02, 0.08, 2.23), 0.0, if i % 7 == 3 { SAWN_D } else { HONEY.k(0.9 + 0.2 * hash2(i, 8, 93)) }) } k.b(vec3((gx0 + gx1) * 0.5, gy - 0.2, gz + 0.12), vec3(gx1 - gx0, 0.24, 0.16), 0.02, HONEY_D); k.sb(vec3((gx0 + gx1) * 0.5, gy - 0.1, (gz - 5.12) * 0.5), vec3(gx1 - gx0, 0.2, 2.23));
    for (x, y) in [(-11.8f32, 7.2f32), (-7.5, 11.9), (-2.5, 11.9), (1.0, 8.0), (6.0, 6.4), (10.6, 4.7)] { k.b(vec3(x, y * 0.5, gz + 0.12), vec3(0.24, y, 0.24), 0.025, HONEY_D); k.b(vec3(x, 0.12, gz + 0.12), vec3(0.5, 0.34, 0.5), 0.04, STONE); k.sb(vec3(x, y * 0.5, gz + 0.12), vec3(0.26, y, 0.26)); if k.lod < 2 && x < 5.0 { for sx in [-1.0f32, 1.0] { k.beam(vec3(x, 3.0, gz + 0.12), vec3(x + sx * 0.8, 3.75, gz + 0.12), 0.12, 0.12, 0.012, HONEY_D) } } }
    rail(k, vec3(gx0, gy, gz + 0.1), vec3(gx1, gy, gz + 0.1)); rail(k, vec3(gx1, gy, gz + 0.1), vec3(gx1, gy, -5.2)); rail(k, vec3(gx0, gy, gz + 0.1), vec3(gx0, gy, -5.2));
    // stair along the -X wall, foot at the back
    let ns = if k.lod == 2 { 6 } else { 20 }; for i in 0..ns { let q = (i as f32 + 0.5) / ns as f32; k.b(vec3(-11.05, 4.0 * (1.0 - q) - 0.02, -5.1 + 8.6 * q), vec3(1.4, 0.07, 8.6 / ns as f32 * 0.92), 0.0, if i % 6 == 2 { SAWN_D } else { HONEY }) } for x in [-11.75f32, -10.38] { k.beam(vec3(x, 3.88, -5.1), vec3(x, -0.12, 3.5), 0.10, 0.28, 0.0, HONEY_D) } k.beam(vec3(-11.75, 5.0, -5.1), vec3(-11.75, 1.0, 3.5), 0.08, 0.08, 0.01, SAWN_D); for i in 0..5 { let q = i as f32 / 4.0; k.b(vec3(-11.75, 4.5 - 4.0 * q, -5.1 + 8.6 * q), vec3(0.09, 1.0, 0.09), 0.0, HONEY_D) } k.sramp(vec3(-11.05, 4.0, -5.3), vec3(-11.05, 0.0, 3.6), 1.5, 0.16);
    // washing, boots, a bench: twelve people live here
    if k.lod < 2 { let ly = 6.05; k.tube(&[vec3(-7.5, ly + 0.1, gz + 0.35), vec3(-5.0, ly - 0.05, gz + 0.35), vec3(-2.5, ly + 0.1, gz + 0.35)], &[0.012], 4, ROPE); for i in 0..6 { let x = -7.05 + 0.78 * i as f32; let h = 0.62 + 0.42 * hash2(i, 1, 95); let c = [CLOTH, CORAL, s(Mat::Fabric, 0xEFE6D2), TEAL, CLOTH, s(Mat::Fabric, 0x4A5A86)][i as usize]; k.br(vec3(x, ly - 0.02 - h * 0.5, gz + 0.35), vec3(0.56, h, 0.025), 0.0, Quat::from_rotation_x(0.10 * (hash2(i, 2, 95) - 0.3)), c); if i % 2 == 1 { for sx in [-1.0f32, 1.0] { k.br(vec3(x + sx * 0.34, ly - 0.2, gz + 0.35), vec3(0.16, 0.42, 0.025), 0.0, Quat::from_rotation_z(sx * 0.35), c) } } }
        for i in 0..7 { let x = 1.0 + 0.62 * i as f32; let c = [INK, HONEY_D, CORAL, INK, s(Mat::Leather, 0x6B4A36), TEAL, INK][i as usize]; for sx in [-1.0f32, 1.0] { let p = vec3(x + sx * 0.12, gy, -5.52); k.b(p + vec3(0.0, 0.17, 0.05), vec3(0.13, 0.34, 0.14), 0.03, c); k.b(p + vec3(0.0, 0.05, -0.05), vec3(0.13, 0.10, 0.30), 0.03, c) } } k.b(vec3(-9.4, gy + 0.45, -5.6), vec3(1.8, 0.07, 0.42), 0.01, SAWN_D); for x in [-10.1f32, -8.7] { k.b(vec3(x, gy + 0.21, -5.6), vec3(0.08, 0.42, 0.36), 0.0, HONEY_D) } }
    // wood store under the low eave
    for z in [-6.6f32, -1.0, 4.6] { k.b(vec3(13.0, 1.95, z), vec3(0.2, 3.9, 0.2), 0.02, HONEY_D); k.sb(vec3(13.0, 1.95, z), vec3(0.22, 3.9, 0.22)) } let (cols, rows) = [(20, 6), (10, 3), (1, 1)][k.lod as usize]; if k.lod == 2 { k.b(vec3(11.5, 0.95, 0.2), vec3(0.9, 1.7, 8.0), 0.0, SAWN_D) } else { k.b(vec3(11.42, 0.95, 0.2), vec3(0.66, 1.66, 7.9), 0.0, HONEY_D); let (cw, rh) = (8.0 / cols as f32, 1.75 / rows as f32); for i in 0..cols { for j in 0..rows { let h = hash2(i, j, 97); if j == rows - 1 && h < 0.3 { continue } let p = vec3(11.75 + 0.07 * h, 0.1 + (j as f32 + 0.5) * rh, -3.8 + (i as f32 + 0.5 + 0.5 * (j % 2) as f32 - 0.25) * cw); k.rod(p, p + Vec3::X * 0.22, rh * (0.43 + 0.08 * h), if k.lod == 0 { 7 } else { 5 }, if h > 0.6 { SAWN } else { SAWN_D }) } } } k.sb(vec3(11.5, 0.95, 0.2), vec3(1.0, 1.8, 8.0));
    // field stone chimney
    let cx = vec3(3.0, 0.0, 1.2); k.b(vec3(cx.x, 10.2, cx.z), vec3(1.5, 7.4, 1.5), 0.08, STONE); if k.lod < 2 { for j in 0..12 { for i in 0..8 { let h = hash2(i, j, 99); let side = i / 2; let off = if i % 2 == 0 { -0.36 } else { 0.38 }; let q = [vec3(off, 0.0, -0.76), vec3(0.76, 0.0, off), vec3(off, 0.0, 0.76), vec3(-0.76, 0.0, off)][side as usize]; let y = 7.3 + 0.56 * j as f32 + 0.16 * h; if y > 13.6 { continue } let wide = 0.62 + 0.2 * h; k.b(vec3(cx.x, y, cx.z) + q, if side % 2 == 0 { vec3(wide, 0.44, 0.16) } else { vec3(0.16, 0.44, wide) }, 0.07, STONE.k(0.72 + 0.42 * hash2(j, i, 98))) } } } k.b(vec3(cx.x, 13.95, cx.z), vec3(1.95, 0.26, 1.95), 0.05, STONE.k(0.8)); k.b(vec3(cx.x, 14.2, cx.z), vec3(0.9, 0.36, 0.9), 0.03, CORAL); k.sb(vec3(cx.x, 10.2, cx.z), vec3(1.7, 7.6, 1.7)) }

/// r = 14 x LOD0 distance, 40 x LOD1, 160 x cull; `far` = 8 x LOD0 and seen to the horizon.
/// Plan of a frame laid flat: the keel end at +X, the arms run to -X. Corners of one side from the keel to the arm's end.
fn flat_arm(sz: f32) -> [Vec3; 7] { [0.0f32, 0.4, 1.1, 2.1, 3.5, 5.2, 7.0].map(|y| vec3(3.4 - y, 0.0, sz * hull_z(y, 1.0))) }
/// Three finished frames of the hull on top of each other on their blocks, 7 m along X and 11 m wide, open to -X: a breastwork 1.3 m high that one can kneel inside.
fn frame_flat(k: &mut K) {
    for sz in [-1.0f32, 1.0] { let p = flat_arm(sz);
        for i in [2usize, 4, 6] { let q = p[i] + vec3(if i == 6 { 0.5 } else { 0.0 }, 0.10, 0.0); k.b(q, vec3(0.55, 0.30, 0.85), 0.03, HONEY_D) }
        for l in 0..3i32 { let o = vec3(0.05 * (l % 2) as f32, 0.25 + 0.36 * l as f32, 0.04 * sz * (l - 1) as f32); for i in 0..6 { let (a, b) = (p[i] + o, p[i + 1] + o); let e = (b - a).normalize_or(Vec3::X) * 0.05; let th = lerp(0.36, 0.25, i as f32 / 5.0);
                for j in 0..2 { if k.lod == 2 && j == 1 { continue } let (y, h) = if k.lod == 2 { (0.17, 0.34) } else { (0.085 + 0.175 * j as f32, 0.165) }; k.beam(a - e + Vec3::Y * y, b + e + Vec3::Y * y, th, h, 0.012, [SAWN_D, HONEY.k(1.12), SAWN_D.k(0.93)][l as usize].k(0.95 + 0.1 * hash2(i as i32 + 7 * l, j, 57))) } }
            let t = p[6] + o + vec3(-0.05, 0.17, 0.0); k.b(t, vec3(0.08, 0.36, 0.31), 0.01, CORAL) }
        for i in 0..6 { let d = p[i + 1] - p[i]; k.sbr((p[i] + p[i + 1]) * 0.5 + Vec3::Y * 0.67, vec3(d.length() + 0.1, 1.34, 0.36), Quat::from_rotation_y((-d.z).atan2(d.x))) } }
    // floor timbers across the turn of the bilge, and the numbers in chalk
    let w = hull_z(1.1, 1.0); for l in 0..3 { k.b(vec3(2.55, 0.42 + 0.36 * l as f32, 0.0), vec3(0.30, 0.30, w * 1.74), 0.02, if l == 1 { SAWN_D } else { SAWN }) } k.sb(vec3(2.55, 0.67, 0.0), vec3(0.34, 1.34, w * 1.74));
    k.at(t(2.39, 1.14, 0.0) * ry(PI * 0.5), |k| k.text(Vec3::ZERO, "10 11 12", 0.20, 0.01, CORAL));
}
/// Steam box, 9 m along X: fire and boiler at -X, planks cook in the long chest, three of them already look out of the open end at +X.
fn steam_box(k: &mut K) {
    k.b(vec3(-3.45, 0.48, 0.0), vec3(1.5, 0.96, 1.25), 0.03, STONE); k.b(vec3(-3.45, 0.36, -0.63), vec3(0.52, 0.44, 0.05), 0.02, IRON); k.b(vec3(-3.45, 0.36, -0.665), vec3(0.34, 0.10, 0.02), 0.0, AMBER);
    k.rod(vec3(-4.25, 1.36, 0.0), vec3(-2.62, 1.36, 0.0), 0.47, 20, CORAL); for x in [-4.0f32, -2.9] { k.at(t(x, 1.36, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.475, 0.03, 20, IRON)) }
    k.rod(vec3(-3.9, 1.7, 0.0), vec3(-3.9, 3.7, 0.0), 0.12, 12, IRON); k.cone(vec3(-3.9, 3.70, 0.0), vec3(-3.9, 3.94, 0.0), 0.24, 0.03, 12, IRON); k.tube(&[vec3(-3.0, 1.75, 0.0), vec3(-3.0, 2.12, 0.0), vec3(-2.75, 2.22, 0.0), vec3(-1.9, 2.22, 0.0), vec3(-1.7, 2.1, 0.0), vec3(-1.7, 1.6, 0.0)], &[0.07], 9, STEEL);
    if k.lod < 2 { k.ring(vec3(-2.35, 2.36, 0.0), 0.14, 0.022, 14, AMBER); k.rod(vec3(-2.35, 2.2, 0.0), vec3(-2.35, 2.38, 0.0), 0.022, 6, IRON); k.rod(vec3(-3.4, 1.62, -0.42), vec3(-3.4, 1.72, -0.52), 0.12, 14, CREAM) }
    // the chest: four boards a side, hoops, trestles
    let (x0, x1) = (-2.45f32, 3.3f32); let (c, l) = ((x0 + x1) * 0.5, x1 - x0); for i in 0..4 { let a = i as f32; let col = if i % 2 == 0 { HONEY } else { HONEY.k(0.9) }; for sz in [-1.0f32, 1.0] { k.b(vec3(c, 0.99 + 0.175 * a, sz * 0.44), vec3(l, 0.17, 0.07), 0.008, col) } k.b(vec3(c + 0.02 * a, 1.68, -0.36 + 0.24 * a), vec3(l + 0.1, 0.07, 0.235), 0.008, col.k(1.05)) } k.b(vec3(c, 0.88, 0.0), vec3(l, 0.07, 0.92), 0.0, HONEY_D); k.b(vec3(x0 + 0.04, 1.27, 0.0), vec3(0.08, 0.76, 0.86), 0.0, HONEY_D);
    for x in [-1.9f32, -0.35, 1.2, 2.75] { for sz in [-1.0f32, 1.0] { k.b(vec3(x, 1.27, sz * 0.49), vec3(0.11, 0.98, 0.05), 0.01, IRON); k.beam(vec3(x, 0.0, sz * 0.62), vec3(x, 0.86, sz * 0.40), 0.12, 0.12, 0.015, HONEY_D) } k.b(vec3(x, 1.735, 0.0), vec3(0.11, 0.05, 1.03), 0.01, IRON) }
    // lid thrown up, the next three planks on their way out; cold ones wait below
    k.at(t(x1 + 0.02, 1.72, 0.0) * rz(0.95), |k| { k.b(vec3(0.36, 0.0, 0.0), vec3(0.72, 0.06, 0.92), 0.01, HONEY); k.b(vec3(0.36, 0.045, 0.0), vec3(0.08, 0.04, 0.9), 0.0, IRON) });
    for (i, (z, out)) in [(-0.25f32, 1.25f32), (0.03, 0.85), (0.29, 1.5)].into_iter().enumerate() { let y = 1.02 + 0.07 * i as f32; k.beam(vec3(2.2, y, z), vec3(x1 + out * 0.5, y, z), 0.23, 0.055, 0.006, SAWN); k.beam(vec3(x1 + out * 0.5 - 0.02, y, z), vec3(x1 + out, y - 0.09, z), 0.23, 0.055, 0.006, SAWN) }
    for i in 0..9 { let h = hash2(i, 5, 23); k.b(vec3(0.45 + 0.25 * (h - 0.5), 0.09 + 0.13 * (i / 3) as f32, -0.3 + 0.3 * (i % 3) as f32), vec3(5.2, 0.11, 0.27), 0.01, if h > 0.6 { SAWN_D } else { SAWN }) } k.b(vec3(0.45, 0.63, 0.0), vec3(5.0, 0.28, 0.78), 0.02, CANVAS);
    k.sb(vec3(0.42, 0.87, 0.0), vec3(5.8, 1.74, 1.0)); k.sb(vec3(-3.4, 0.91, 0.0), vec3(1.75, 1.82, 1.25)); k.sb(vec3(3.95, 1.05, 0.0), vec3(1.3, 0.25, 0.8)); k.sc(vec3(-3.9, 1.7, 0.0), 0.13, 2.2);
}
/// Bending posts: four hot planks on edge, wedged between two rows of posts until they have taken the turn of the hull. 7 m along X, 1.35 m high, hollow towards -Z.
fn bend_form(k: &mut K) {
    let z = |x: f32| 0.6 - 0.105 * x * x; let n = if k.lod == 0 { 12 } else if k.lod == 1 { 8 } else { 4 }; let at = |i: usize| { let x = lerp(-3.5, 3.5, i as f32 / n as f32); vec3(x, 0.0, z(x)) };
    for r in 0..4 { let y = Vec3::Y * (0.27 + 0.30 * r as f32); let col = [SAWN, SAWN_D, SAWN, HONEY][r]; for i in 0..n { let (a, b) = (at(i) + y, at(i + 1) + y); let e = (b - a) * 0.004; k.beam(a - e, b + e, 0.07, 0.294, 0.0, col) } }
    for i in 0..5 { let x = -3.1 + 1.55 * i as f32; let s = -0.21 * x; let nrm = vec3(-s, 0.0, 1.0).normalize(); let q = Quat::from_rotation_y((nrm.x).atan2(nrm.z)); let c = vec3(x, 0.0, z(x)); k.br(c + Vec3::Y * 0.06, vec3(0.22, 0.13, 1.5), 0.02, q, HONEY_D);
        for sg in [-1.0f32, 1.0] { let p = c + nrm * 0.24 * sg; k.br(p + Vec3::Y * 0.74, vec3(0.16, 1.45 - 0.12 * (i % 2) as f32, 0.16), 0.02, q, HONEY_D); if k.lod < 2 { k.br(c + nrm * 0.10 * sg + Vec3::Y * (0.6 + 0.35 * (i % 2) as f32), vec3(0.24, 0.11, 0.12), 0.015, q, CORAL) } } }
    for i in 0..5 { let (a, b) = (-3.5 + 1.4 * i as f32, -2.1 + 1.4 * i as f32); let (p, q) = (vec3(a, 0.0, z(a)), vec3(b, 0.0, z(b))); let d = q - p; k.sbr((p + q) * 0.5 + Vec3::Y * 0.7, vec3(d.length() + 0.05, 1.4, 0.42), Quat::from_rotation_y((-d.z).atan2(d.x))) }
}
/// The first four planks on the hull, 8 m along X on the +Z side. Origin on top of the keel; the last one is still held by two cramps and two shores.
fn strake(k: &mut K) {
    let p = |y: f32| vec3(0.0, y + 0.16, hull_z(y, 1.0)); for i in 0..4 { let y = 1.16 + 0.275 * i as f32; let (a, b) = (p(y), p(y + 0.27)); let d = (b - a).normalize(); let out = vec3(0.0, -d.z, d.y); let c = (a + b) * 0.5 + out * 0.20; let q = Quat::from_rotation_arc(Vec3::Y, d); let (x0, x1) = ([-4.0f32, -3.0, -4.0, -2.2][i], [4.0f32, 4.0, 3.0, 4.0][i]);
        let off = if i == 3 { 0.05 } else { 0.0 }; k.br(c + vec3((x0 + x1) * 0.5, 0.0, 0.0) + out * off, vec3(x1 - x0, (b - a).length(), 0.06), 0.006, q * Quat::from_rotation_y(-off * 0.35), [SAWN, SAWN_D, SAWN, HONEY][i]);
        if i == 3 && k.lod < 2 { for x in [-1.0f32, 2.9] { let e = c + Vec3::X * x + out * 0.12; k.br(e, vec3(0.09, 0.42, 0.07), 0.01, q, IRON); k.rod(e, e + out * 0.24, 0.022, 6, STEEL); k.rod(e + out * 0.2 - Vec3::X * 0.11, e + out * 0.2 + Vec3::X * 0.11, 0.016, 6, IRON) } }
        if k.lod == 0 { for x in [-3.0f32, -1.0, 1.0, 3.0] { if x > x0 && x < x1 { for h in [-0.07f32, 0.07] { let e = c + d * h + Vec3::X * x + out * (0.028 + off); k.rod(e, e + out * 0.012, 0.022, 7, HONEY_D) } } } } }
    // raking shores from the yard (0.6 m under the top of the keel) hold it until the bolts are in
    for x in [-1.7f32, 2.2] { let (foot, head) = (vec3(x, -0.66, 5.95), p(2.12) + vec3(x * 0.92, -0.10, 0.36)); k.beam(foot, head, 0.15, 0.15, 0.02, HONEY_D); k.b(foot + vec3(0.0, 0.07, 0.02), vec3(0.42, 0.10, 0.42), 0.01, CORAL); let d = head - foot; k.sbr((foot + head) * 0.5, vec3(0.15, d.length(), 0.15), Quat::from_rotation_arc(Vec3::Y, d.normalize())) }
    let (a, b) = (p(1.16), p(2.26)); let d = (b - a).normalize(); k.sbr((a + b) * 0.5 + vec3(0.0, -d.z, d.y) * 0.20, vec3(8.0, 1.1, 0.10), Quat::from_rotation_arc(Vec3::Y, d));
}
/// Body colour of the car an overlay lies on: the instance's tint.
const BODY: S = s(Mat::MetalPainted, 0xF2F0EA).tint();
/// Front door of `clutter/car_sedan`, open by `a` radians, and the dark gap it left. `sx`: 1 right, -1 left.
fn open_door(k: &mut K, sx: f32, a: f32) {
    k.b(vec3(sx * 0.882, 0.66, -0.25), vec3(0.024, 0.54, 0.86), 0.0, INK);
    k.at(t(sx * 0.90, 0.0, -0.70) * ry(sx * a), |k| {
        k.b(vec3(0.0, 0.64, 0.46), vec3(0.065, 0.58, 0.90), 0.02, BODY); k.sb(vec3(0.0, 0.88, 0.46), vec3(0.08, 1.06, 0.90)); if k.lod == 2 { return }
        k.b(vec3(-sx * 0.04, 0.64, 0.46), vec3(0.02, 0.44, 0.74), 0.01, HONEY_D); k.b(vec3(sx * 0.04, 0.80, 0.80), vec3(0.03, 0.035, 0.13), 0.0, IRON);
        let f = [vec3(0.0, 0.93, 0.04), vec3(0.0, 1.40, 0.38), vec3(0.0, 1.43, 0.88), vec3(0.0, 0.93, 0.89)]; for w in f.windows(2) { k.beam(w[0], w[1], 0.035, 0.04, 0.0, BODY) }
    })
}
/// One suitcase lying flat: centre of its underside, size, turn.
fn suitcase(k: &mut K, c: Vec3, size: Vec3, yaw: f32, p: S) {
    k.at(t(c.x, c.y, c.z) * ry(yaw), |k| { k.b(vec3(0.0, size.y * 0.5, 0.0), size, 0.03, p); if k.lod > 0 { return } for x in [-0.28f32, 0.28] { k.b(vec3(x * size.x, size.y * 0.5, 0.0), vec3(0.05, size.y + 0.014, size.z + 0.014), 0.0, HONEY_D) } k.b(vec3(0.0, size.y * 0.5, -size.z * 0.5 - 0.03), vec3(0.16, 0.035, 0.05), 0.01, IRON) })
}
/// Rack on the raised roof of the sedan.
fn roof_rack(k: &mut K) { if k.lod == 2 { return } for x in [-0.6f32, 0.6] { for z in [-0.22f32, 0.92] { k.rod(vec3(x, 1.46, z), vec3(x, 1.69, z), 0.018, 6, IRON) } k.rod(vec3(x, 1.68, -0.42), vec3(x, 1.68, 1.12), 0.018, 6, IRON) } for z in [-0.22f32, 0.35, 0.92] { k.rod(vec3(-0.62, 1.68, z), vec3(0.62, 1.68, z), 0.018, 6, IRON) } }
/// Lies on `clutter/car_sedan`: a family has got out. Both front doors open, holiday luggage on the roof, lunch on the bonnet, a bag on the road.
fn jam_family(k: &mut K) {
    open_door(k, 1.0, 1.05); open_door(k, -1.0, 0.85); roof_rack(k);
    for (x, y, z, w, h, d, a, p) in [(-0.28f32, 1.70f32, 0.02f32, 0.62f32, 0.20f32, 0.44f32, 0.05f32, CORAL), (0.34, 1.70, 0.04, 0.54, 0.24, 0.46, -0.08, TEAL), (-0.22, 1.70, 0.62, 0.70, 0.26, 0.48, -0.04, HONEY), (0.40, 1.70, 0.64, 0.42, 0.34, 0.44, 0.1, AMBER), (-0.18, 1.90, 0.04, 0.56, 0.18, 0.38, 0.22, AMBER), (0.02, 1.965, 0.60, 0.60, 0.20, 0.42, 0.4, CORAL), (0.22, 1.94, 0.08, 0.40, 0.14, 0.30, -0.3, HONEY_D)] { suitcase(k, vec3(x, y, z), vec3(w, h, d), a, p) }
    k.sb(vec3(0.0, 1.90, 0.32), vec3(1.2, 0.50, 1.1));
    k.at(t(0.0, 0.985, -1.38) * rx(-0.065), |k| { k.b(vec3(0.0, 0.0, 0.0), vec3(1.16, 0.014, 0.86), 0.0, CREAM); if k.lod == 2 { return } for x in [-0.39f32, 0.0, 0.39] { k.b(vec3(x, 0.004, 0.0), vec3(0.14, 0.014, 0.862), 0.0, CORAL) }
        k.b(vec3(-0.30, 0.12, 0.10), vec3(0.42, 0.22, 0.30), 0.03, HONEY); k.b(vec3(-0.30, 0.25, 0.14), vec3(0.44, 0.03, 0.24), 0.01, HONEY_D); for (x, z, p) in [(0.10f32, -0.20f32, TEAL), (0.30, 0.02, CREAM), (0.08, 0.22, AMBER)] { k.rod(vec3(x, 0.01, z), vec3(x, 0.11, z), 0.042, 10, p) } k.b(vec3(0.38, 0.045, -0.24), vec3(0.24, 0.08, 0.12), 0.03, SAWN_D) });
    suitcase(k, vec3(1.55, 0.0, 0.75), vec3(0.62, 0.22, 0.42), 0.5, TEAL)
}
/// Lies on `clutter/car_sedan`: someone who moves house with what fits on a car. A rolled carpet and a chair on the roof, the driver's door open.
fn jam_lone(k: &mut K) {
    open_door(k, -1.0, 1.15); roof_rack(k); k.rod(vec3(-0.36, 1.86, -0.75), vec3(-0.36, 1.86, 1.35), 0.165, 14, CORAL); if k.lod < 2 { for z in [-0.76f32, 1.35] { k.rod(vec3(-0.36, 1.86, z), vec3(-0.36, 1.86, z + 0.01), 0.10, 10, CREAM) } }
    // the chair lies on its seat, legs in the air
    k.b(vec3(0.26, 1.73, 0.30), vec3(0.46, 0.06, 0.46), 0.01, HONEY); for x in [0.06f32, 0.46] { for z in [0.10f32, 0.50] { k.b(vec3(x, 1.97, z), vec3(0.045, 0.44, 0.045), 0.008, HONEY_D) } }
    suitcase(k, vec3(0.24, 1.70, 0.86), vec3(0.62, 0.24, 0.40), 0.0, TEAL); k.sb(vec3(0.0, 1.86, 0.30), vec3(1.1, 0.40, 1.7)); suitcase(k, vec3(-1.62, 0.0, 0.62), vec3(0.50, 0.30, 0.36), -0.4, HONEY)
}
/// Lies on `clutter/van`: rear doors open, a ramp down to the road, removal boxes and folded blankets on the edge of the floor.
fn jam_ramp(k: &mut K) {
    k.b(vec3(0.0, 1.42, 2.36), vec3(1.46, 1.30, 0.03), 0.0, INK); for sx in [-1.0f32, 1.0] { k.at(t(sx * 0.80, 0.0, 2.36) * ry(sx * 0.35), |k| { k.b(vec3(0.0, 1.42, 0.38), vec3(0.05, 1.30, 0.74), 0.015, BODY); k.sb(vec3(0.0, 1.42, 0.38), vec3(0.06, 1.30, 0.74)) }) }
    let (a, b) = (vec3(0.0, 0.74, 2.38), vec3(0.0, 0.03, 4.75)); for x in [-0.36f32, 0.0, 0.36] { k.beam(a + Vec3::X * x, b + Vec3::X * x, 0.33, 0.05, 0.008, SAWN) } if k.lod == 0 { for i in 1..8 { let q = a.lerp(b, i as f32 / 8.0); k.b(q + Vec3::Y * 0.035, vec3(1.02, 0.025, 0.05), 0.0, HONEY_D) } } k.sramp(a + Vec3::Y * 0.03, b + Vec3::Y * 0.01, 1.08, 0.1);
    for (x, y, w, h, p) in [(-0.44f32, 0.80f32, 0.50f32, 0.46f32, HONEY), (0.12, 0.80, 0.54, 0.38, SAWN_D), (-0.36, 1.26, 0.44, 0.34, SAWN_D), (0.52, 0.80, 0.24, 0.30, TEAL), (0.14, 1.18, 0.46, 0.16, CORAL)] { k.b(vec3(x, y + h * 0.5, 2.44), vec3(w, h, 0.16), 0.015, p) }
}


/// Picnic hamper with the lid ajar, a cloth over the rim and two bottles.
fn hamper(k: &mut K) {
    k.b(vec3(0.0, 0.20, 0.0), vec3(0.62, 0.40, 0.42), 0.03, HONEY); k.br(vec3(0.0, 0.47, 0.15), vec3(0.64, 0.04, 0.44), 0.012, Quat::from_rotation_x(-0.62), HONEY_D); k.sb(vec3(0.0, 0.25, 0.0), vec3(0.62, 0.50, 0.42)); if k.lod == 2 { return }
    k.b(vec3(-0.12, 0.33, -0.215), vec3(0.30, 0.18, 0.012), 0.0, CORAL); k.b(vec3(-0.12, 0.415, -0.12), vec3(0.30, 0.012, 0.20), 0.0, CORAL); for (x, p) in [(0.14f32, TEAL), (0.23, AMBER)] { k.rod(vec3(x, 0.38, -0.08), vec3(x, 0.52, -0.08), 0.035, 9, p); k.rod(vec3(x, 0.52, -0.08), vec3(x, 0.60, -0.08), 0.014, 7, p) } for x in [-0.2f32, 0.2] { k.b(vec3(x, 0.20, 0.0), vec3(0.045, 0.405, 0.43), 0.0, HONEY_D) }
}

pub const PROPS: &[Prop] = &[
    px("frame_flat", frame_flat, 3.0, 40.0, true, false), px("steam_box", steam_box, 3.0, 40.0, true, false), px("bend_form", bend_form, 2.4, 40.0, true, false), px("strake", strake, 2.4, 40.0, true, false),
    px("jam_family", jam_family, 2.6, 40.0, true, false), px("jam_lone", jam_lone, 2.6, 40.0, true, false), px("jam_ramp", jam_ramp, 3.0, 40.0, true, false), px("hamper", hamper, 0.7, 40.0, true, false),
    px("elder", elder, 4.6, 40.0, true, true), px("larch_a", larch_a, 3.0, 40.0, true, false), px("larch_b", larch_b, 2.2, 40.0, true, false), px("larch_c", larch_c, 0.9, 40.0, true, false),
    px("deck", deck, 3.2, 40.0, false, true), px("deck_gate", deck_gate, 3.2, 40.0, false, true), px("guard", guard, 1.6, 40.0, false, false), px("gangway", gangway, 2.6, 40.0, false, false), px("house", house, 3.2, 40.0, false, true), px("bridge_10", bridge_10, 2.4, 40.0, false, false), px("bridge_15", bridge_15, 2.4, 40.0, false, false),
    px("crew", crew, 6.0, 40.0, true, true), px("rib", rib, 5.0, 40.0, true, false), px("keel", keel, 3.0, 40.0, false, false), px("hull_end", hull_end, 6.0, 40.0, true, false), px("staging", staging, 4.0, 40.0, false, false), px("stair", stair, 2.6, 40.0, false, false), px("shed_bay", shed_bay, 3.2, 40.0, true, true), px("shed_end", shed_end, 3.2, 40.0, true, true), px("shed_face", shed_face, 3.2, 40.0, true, true), px("dust_riser", dust_riser, 3.0, 40.0, true, true), px("saw_line", saw_line, 2.6, 40.0, true, false),
    px("stack_a", stack_a, 2.2, 40.0, true, false), px("stack_b", stack_b, 2.2, 40.0, true, false), px("stack_c", stack_c, 2.2, 40.0, true, false), px("stack_d", stack_d, 2.2, 40.0, true, false), px("trunks", trunks, 2.6, 40.0, true, false), px("trailer", trailer, 2.2, 40.0, true, false), px("sledge", sledge, 2.0, 40.0, true, false), px("crosscut", crosscut, 1.8, 40.0, true, false), px("ruts", ruts, 2.4, 40.0, false, false), px("chips", chips, 1.5, 40.0, false, false), p("waymark", waymark, 1.6), p("map_wall", map_wall, 1.2), p("boat_half", boat_half, 1.3), px("name_row", name_row, 1.8, 40.0, true, false), p("name_new", name_new, 1.0), px("logs", logs, 2.2, 40.0, true, false), p("offcuts", offcuts, 1.5), p("trestles", trestles, 1.6), p("cart", cart, 1.6), px("dust_heap", dust_heap, 4.0, 40.0, true, true), px("dust_pipe", dust_pipe, 3.0, 40.0, true, true)];
