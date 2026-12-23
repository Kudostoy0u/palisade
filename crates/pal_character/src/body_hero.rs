//! Hero outfit 0, Datum (survey chief): the surfaces. Every surface is a named field in metres, bind pose, negative inside, so pal_bake can evaluate it per texel.
//! `fine = false` is the form the game mesh is built from (folds, layers, cuffs); `fine = true` adds the 1-4 mm layer (seams, quilting, pucker) for the bake.
//! Layers from the skin out: wound knit band, breeches, gaiters, boots, short field coat, belt, coat hem panels and shoulder cape (pal_cloth's; stand-ins here),
//! coral cape yoke, sling, tools, tripod. Few broad folds, thick edges, every layer shades the next. Lower half: body_hero_low.rs. Assembly: body_hero_kit.rs.
use super::{face::*, fold::*, form::*, hair::*, rig::*, sculpt::*};
use pal_core::math::sdf::{si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;

/// Belt line: the sculpted coat body ends under it, the hem panels are pinned to it.
pub const BELT: f32 = 1.045;

pub struct Datum { pub fr: Form, pub head: Head, pub boot: Boot, pub sling: Vec<Vec3>, pub(super) hem: Prof<3> }
impl Default for Datum { fn default() -> Self { Self::new() } }
impl Datum {
    pub fn new() -> Self {
        let face = Face { jaw: 1.13, chin: 1.20, chin_f: 0.003, chin_y: 0.002, width: 1.00, brow: 1.0, nose_w: 1.16, nose_len: 1.05, nose_f: 0.003, bridge: 1.3, lip: 0.80, mouth_w: 1.06, neck: 1.16, lash: 0.12, eye_w: 0.98, brow_w: 1.50, brow_tilt: 0.55, eye_open: 0.80, eye_tilt: -0.0006, age: 0.80, cheek: 0.42, bone: 0.55, smile: 0.0012,
            skin: rgb(0xC98F69), lips: rgb(0xA8654F), blush: rgb(0xB9684C), iris: rgb(0x55748A), hair: rgb(0x77726F), stubble: Some((rgb(0x7A6A5E), 0.22)), ..Default::default() };
        let sling = curve(&[vec3(0.170, 1.085, 0.14), vec3(0.205, 1.13, 0.0), vec3(0.125, 1.18, -0.16), vec3(0.0, 1.290, -0.18), vec3(-0.095, 1.41, -0.13), vec3(-0.125, 1.50, -0.01), vec3(-0.110, 1.46, 0.11), vec3(-0.060, 1.395, 0.17), vec3(-0.015, 1.33, 0.17)], 30);
        let hem = Prof::new(&[(0.80, [0.238, 0.166, 0.200]), (0.86, [0.236, 0.163, 0.196]), (0.92, [0.228, 0.156, 0.186]), (0.98, [0.209, 0.143, 0.165]), (1.045, [0.173, 0.121, 0.117]), (1.10, [0.164, 0.116, 0.108])]); // half width, front, back
        Datum { fr: Form::heroic(1.24), head: Head::new(face), boot: Boot { top: 0.20, shaft: 1.10, wide: 1.28, sole: 0.048, toe: 1.26 }, sling, hem }
    }
    pub fn face(&self, p: Vec3) -> f32 { self.head.sdf(p) }
    /// Knit band wound three times round the neck: soft overlapping rolls that fill the gap between jaw and coat.
    pub fn knit(&self, p: Vec3, fine: bool) -> f32 {
        let c = vec2(p.x, p.z - 0.014); let r = vec2(c.x, c.y * 0.94).length(); let th = c.x.atan2(-c.y); let mut d = r - 0.080 - 0.026 * smoothstep(1.525, 1.46, p.y);
        for (y, big, rad, tilt, ph) in [(1.538f32, 0.075f32, 0.0145f32, 0.007f32, 0.4f32), (1.509, 0.087, 0.0175, -0.005, 2.2), (1.479, 0.101, 0.0190, 0.004, 4.0)] {
            let cy = y + tilt * (th + ph).cos() + 0.014 * smoothstep(-0.02, 0.07, p.z); let rr = rad * (1.0 + 0.12 * (th * 2.0 + ph).sin()); let e = vec2((r - big) / 1.05, p.y - cy).length() - rr;
            d = su(d, e - 0.0016 * ridge((p.y - cy + 0.010 * (th * 2.0 + ph).sin()) / 0.011), 0.0025) }
        if fine { d -= 0.0012 * ((th * 26.0 + p.y * 190.0).sin() * (th * 26.0 - p.y * 190.0).sin()) }
        si(d, (p.y - 1.556 - 0.016 * smoothstep(-0.03, 0.07, p.z)).max(1.43 - p.y), 0.008)
    }
    /// Coral yoke mask on the coat: over the shoulders with a pointed back edge.
    pub fn yoke(&self, p: Vec3) -> f32 { let q = ax(p); let e = lerp(1.352 + 0.030 * smoothstep(0.0, 0.16, q.x), 1.268 + 0.075 * smoothstep(0.0, 0.18, q.x), smoothstep(-0.04, 0.05, p.z)); (e - p.y).max(arm_co(q).x - 0.045) }
    /// Turned-back cuff mask.
    pub fn cuff(&self, p: Vec3) -> f32 { let c = arm_co(ax(p)); (0.3985 - c.x).max(0.055 - vec2(c.y, c.z).length()) }
    /// Edge of the button placket, just right of centre.
    pub fn lap(p: Vec3) -> f32 { p.x - 0.024 }
    fn arm_folds(&self, p: Vec3) -> f32 {
        let uv = arm_uv(p); let r = p.x >= 0.0; let sd = if r { 11 } else { 23 }; let k = if r { 1.0 } else { 1.12 }; let f = |d: f32| d.to_radians() * 0.055; let c = ARM_CIRC;
        Fan { at: vec2(f(88.0), ELBOW), dir: vec2(-1.0, -0.62), spread: 0.95, len: 0.200, n: 3.0, h: 0.0120 * k, seed: sd }.at(uv, c)
        + Fan { at: vec2(f(96.0), ELBOW + 0.01), dir: vec2(-1.0, 0.75), spread: 0.85, len: 0.170, n: 2.0, h: 0.0100, seed: sd + 1 }.at(uv, c)
        + Fan { at: vec2(f(150.0), 0.075), dir: vec2(-1.0, 0.30), spread: 0.80, len: 0.200, n: 3.0, h: 0.0110, seed: sd + 2 }.at(uv, c)
        + Fan { at: vec2(f(-150.0), 0.075), dir: vec2(1.0, 0.42), spread: 0.80, len: 0.210, n: 3.0, h: 0.0120 * k, seed: sd + 3 }.at(uv, c)
        + Buckle { y0: 0.300, y1: 0.405, pitch: 0.036, corners: 4.0, zig: 0.014, h: 0.0115, phase: if r { 0.6 } else { 2.1 }, seed: sd + 4 }.at(uv, c)
    }
    fn body_folds(&self, p: Vec3) -> f32 {
        let uv = torso_uv(p); let f = |d: f32| d.to_radians() * 0.15; let wy = 1.44 - BELT; let mut s = 0.0;
        for (i, sd) in [(1.0f32, 41u32), (-1.0, 57)] {
            s += Fan { at: vec2(i * f(78.0), 0.115), dir: vec2(-i, 0.80), spread: 0.62, len: 0.280, n: 3.0, h: 0.0120, seed: sd }.at(uv, TORSO_CIRC); // armpit to belly
            s += Fan { at: vec2(i * f(108.0), 0.120), dir: vec2(i, 0.85), spread: 0.60, len: 0.310, n: 3.0, h: 0.0120, seed: sd + 1 }.at(uv, TORSO_CIRC); // armpit to small of the back
        }
        s + Buckle { y0: wy - 0.130, y1: wy - 0.012, pitch: 0.048, corners: 6.0, zig: 0.016, h: 0.0105, phase: 0.9, seed: 71 }.at(uv, TORSO_CIRC)
    }
    /// Coat body and sleeves.
    pub fn coat(&self, p: Vec3, fine: bool) -> f32 {
        let q = ax(p); let c = arm_co(q); let y = p.y; let fr = &self.fr;
        let blouse = 0.022 * bump(y - 1.105, 0.042) + 0.008 * smoothstep(1.20, 1.10, y); let cinch = 0.006 * bump(y - BELT, 0.022);
        let mut b = fr.torso(p) - 0.017 - blouse + cinch; let on = smoothstep(-0.03, 0.07, c.x) * smoothstep(-0.16, -0.09, c.y);
        let slack = 0.010 + 0.010 * bump(c.x - 0.36, 0.055) + 0.004 * smoothstep(0.05, 0.2, c.x) - 0.004 * smoothstep(0.40, 0.42, c.x);
        let mut a = fr.arm(p) - 0.014 - slack; if a < 0.035 { a -= self.arm_folds(p) * smoothstep(0.02, 0.09, c.x) * smoothstep(0.415, 0.40, c.x) } a = si(a, c.x - 0.42, 0.006);
        // turned-back cuff: a separate thick band standing off the sleeve, hollow at the wrist
        let cu = (c.x - 0.4275) / 0.0275; let rad = vec2(c.y * 1.04, c.z * 0.94).length() - 0.0670 - 0.0050 * cu - 0.0022 * (1.0 - cu * cu).max(0.0) - 0.0015 * (c.z.atan2(c.y) * 3.0).sin();
        let band = si(rad, cu.abs() * 0.0275 - 0.0275, 0.005); let band = ss(band, si(rad + 0.0095, 0.440 - c.x, 0.003), 0.003); a = a.min(band);
        if b < 0.035 { b -= self.body_folds(p) * (1.0 - on) * smoothstep(1.46, 1.38, y) * smoothstep(BELT + 0.006, BELT + 0.03, y) }
        let mut d = su(b, a, 0.050); if d > 0.04 { return d.max(1.000 - y) }
        let yk = self.yoke(p); d -= 0.0060 * smoothstep(0.0035, -0.0015, yk); // padded yoke: its own layer
        if p.z < 0.0 && y > 1.0 && q.x < 0.20 { let l = Self::lap(p); d -= 0.0050 * smoothstep(0.0025, -0.0015, l) * smoothstep(-0.052, -0.048, l) } // raised button placket
        let (sl, _) = line(p, &self.sling); if sl < 0.09 { d += 0.0065 * smoothstep(0.026, 0.014, sl) - 0.0050 * bump(sl - 0.035, 0.012) } // the sling presses in, cloth bulges beside it
        if fine {
            let u = torso_uv(p); let i = smoothstep(-0.004, -0.012, yk);
            if i > 0.0 { let v = y - 1.27 + 0.10 * q.x; d -= i * quilt(u.x + v * 0.8, u.x - v * 0.8 + 0.4, 0.044, 0.044, 0.0022) }
            d -= 0.0020 * bump(yk + 0.0030, 0.0022); // piping on the yoke edge
            if q.x < 0.012 && p.z > 0.0 && yk > 0.0 { d -= seam(p.x, y, 0.0022) }
            if p.z > 0.0 && yk > 0.0 && c.x < 0.0 { d -= seam(q.x - 0.118 - 0.04 * (1.30 - y), y, 0.0020) } // back princess seams
            d -= seam(c.x - 0.052, c.z * 0.06, 0.0024) * smoothstep(-0.12, -0.09, c.y) * smoothstep(0.0, 0.004, yk); // armhole
            if c.x > 0.06 && c.y < 0.0 { d -= seam(c.z + 0.004, c.x, 0.0018) }
            d -= 0.0008 * noise3(p * 60.0, 5) + 0.0011 * noise3(p * 27.0, 8);
        }
        let r = vec2(p.x, p.z - 0.012).length(); d = ss(d, (r - 0.113).max(1.440 - 0.020 * smoothstep(0.0, -0.08, p.z) - y), 0.008); si(d, 1.000 - y, 0.005)
    }
    /// Sleeve alone, for straps that pass under the arm.
    pub fn sleeve(&self, p: Vec3) -> f32 { let c = arm_co(ax(p)); self.fr.arm(p) - 0.026 - 0.010 * bump(c.x - 0.36, 0.055) - self.arm_folds(p) * smoothstep(0.02, 0.09, c.x) }
    /// Swept-back grey hair in carved clumps over close-cropped sides.
    pub fn hair(&self) -> impl Fn(Vec3) -> f32 + Sync + '_ { cap(&self.head, Line([0.071, 0.057, -0.010, -0.006, -0.058]), 0.0088, |_| 0.0) }
    /// Grey hair combed back from a widow's peak in broad tapered locks over the smooth cap: long on top, short and tight at the sides and nape.
    pub fn locks(&self, col: Rgb) -> MeshData {
        let h = &self.head; let mut r = Rng::new(77); let mut o = MeshData::new();
        let mut put = |p: &[Vec3], w: f32, taper: &[f32], flat: f32, t: f32| { o.append(&tuft(p, w, taper, flat, mul_rgb(col, t))); };
        for i in 0..5 { let a = 180.0 + (i as f32 - 2.0) * 31.0 + r.range(-3.0, 3.0); put(&[scalp(h, a, 16.0, 0.005), scalp(h, a + 3.0, -8.0, 0.0080), scalp(h, a + 5.0, -31.0, 0.0015)], 0.0225, &[0.7, 1.0, 0.8, 0.14], 0.34, r.range(0.80, 0.90)) } // nape
        for i in 0..5 { let a = 180.0 + (i as f32 - 2.0) * 35.0 + r.range(-4.0, 4.0); put(&[scalp(h, a, 56.0, 0.007), scalp(h, a + 5.0, 32.0, 0.0110), scalp(h, a + 7.0, 5.0, 0.0040)], 0.0225, &[0.7, 1.0, 0.85, 0.14], 0.36, r.range(0.88, 0.97)) } // back
        for s in [1.0f32, -1.0] { for (az, el, w) in [(56.0f32, 9.0f32, 0.0190f32), (84.0, 5.0, 0.0205), (58.0, 26.0, 0.0215), (90.0, 26.0, 0.0235), (64.0, 45.0, 0.0240)] { put(&[scalp(h, az * s, el + 5.0, 0.002), scalp(h, (az + 20.0) * s, el + 1.0, 0.0085), scalp(h, (az + 44.0) * s, el - 11.0, 0.002)], w, &[0.6, 1.0, 0.85, 0.12], 0.34, r.range(0.84, 0.94)) } } // sides, combed back over the ear
        for i in 0..5 { let t = i as f32 / 2.0 - 1.0; let az = t * 70.0 + r.range(-4.0, 4.0); put(&[scalp(h, az, 50.0, 0.007), scalp(h, az * 0.9 + 4.0, 82.0, 0.0185), scalp(h, 180.0 - az * 0.75, 66.0, 0.0150), scalp(h, 180.0 - az * 0.8, 40.0, 0.004)], 0.0225, &[0.6, 1.0, 0.95, 0.14], 0.42, r.range(0.94, 1.03)) } // crown
        for i in 0..7 { let t = i as f32 / 3.0 - 1.0; let az = t * 55.0 + r.range(-2.5, 2.5); let lift = 0.0225 - 0.009 * t.abs() + r.range(-0.002, 0.003); let el = 19.0 + 5.0 * t.abs() + [2.0f32, -1.0, 4.0, 0.0, 3.0, -1.5, 2.5][i]; let end = [44.0f32, 62.0, 38.0, 66.0, 47.0, 58.0, 40.0][i]; put(&[scalp(h, az, el, 0.0005), scalp(h, az + 2.0, el + 13.0, lift * 0.75), scalp(h, az * 0.95 + 6.0, el + 34.0, lift), scalp(h, az * 0.85 + 14.0, el + end, 0.006)], [0.0130f32, 0.0205, 0.0125, 0.0218, 0.0140, 0.0195, 0.0125][i], &[0.36, 0.95, 1.0, 0.16], 0.44, r.range(0.98, 1.12)) } // front, rising off the brow
        for (az, el, lift, w) in [(18.0f32, 32.0f32, 0.029f32, 0.0105f32), (-34.0, 46.0, 0.0265, 0.0100), (74.0, 52.0, 0.0215, 0.0100)] { put(&[scalp(h, az, el, 0.012), scalp(h, az + 7.0, el + 24.0, lift), scalp(h, az + 20.0, el + 48.0, lift - 0.007)], w, &[0.6, 1.0, 0.8, 0.10], 0.42, 1.08) } // looser strands that break the outline
        for s in [1.0f32, -1.0] { for (az, el) in [(12.0f32, 20.0f32), (33.0, 20.5), (51.0, 11.0)] { put(&[scalp(h, az * s, el - r.range(0.0, 3.5), -0.0006), scalp(h, az * s + 3.0, el + 8.0, 0.006), scalp(h, az * s + 7.0, el + 18.0, 0.007)], 0.0095, &[0.25, 0.9, 1.0, 0.4], 0.40, r.range(0.86, 0.96)) } } // short growth along the hairline hides the cap edge
        o
    }
}
