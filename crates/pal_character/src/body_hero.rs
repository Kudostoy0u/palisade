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
        let m = |lid, squint, brow, corner, tuck| Mood { lid, squint, brow, corner, tuck };
        // surveyor in his fifties, confident: long face, square jaw, nose with a hump, heavy lids, creases from forty summers of looking into the light; a pale scar on the left cheekbone
        let face = Face { width: 0.99, temple: 0.985, crown: 1.01, slope: 0.005, long: 1.045, jaw: 1.09, angle: 0.95, chin: 1.14, chin_f: 0.003, chin_y: 0.001, neck: 1.10, cheek: 0.12, bone: 0.85, brow: 0.80, nose_w: 1.10, nose_len: 1.07, nose_f: 0.003, bridge: 1.3, bent: 0.0012, lip: 0.84, mouth_w: 1.08, ear: 1.10, ear_out: 0.06, hood: 0.50, bags: 0.60, crow: 1.0, age: 0.95,
            eye_open: 0.90, eye_w: 0.98, eye_tilt: -0.0004, lash: 0.12, brow_w: 1.20, brow_tilt: 0.05, smile: 0.0002, mood: [m(0.08, 0.45, 0.0026, 0.0046, 1.0), m(0.18, 0.42, 0.0006, 0.0022, 0.5)],
            skin: rgb(0xC98F69), lips: rgb(0xB0715A), blush: rgb(0xBC664A), iris: rgb(0x55748A), hair: rgb(0x77726F), stubble: Some((rgb(0x666A70), 0.34)),
            marks: vec![Mark { a: vec3(-0.0400, -0.0165, 0.072), b: vec3(-0.0555, -0.0290, 0.052), w: 0.0015, deep: 0.0006, col: rgb(0xE0B090), k: 0.7 }], roots: Some(([0.070, 0.056, -0.004, -0.006, -0.062], 0.35)), ..Default::default() };
        let sling = curve(&[vec3(0.140, 1.120, 0.16), vec3(0.182, 1.128, 0.10), vec3(0.205, 1.135, 0.0), vec3(0.125, 1.18, -0.16), vec3(0.0, 1.290, -0.18), vec3(-0.080, 1.430, -0.178), vec3(-0.138, 1.600, -0.045), vec3(-0.136, 1.600, 0.075), vec3(-0.082, 1.460, 0.205), vec3(-0.013, 1.362, 0.17)], 38);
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
    pub fn cuff(&self, p: Vec3) -> f32 { let c = arm_co(ax(p)); (0.3985 - c.x).max(0.030 - vec2(c.y, c.z).length()) }
    /// Edge of the button placket, just right of centre.
    pub fn lap(p: Vec3) -> f32 { p.x - 0.024 }
    /// How far the sleeve stands off the arm: close under the shoulder, room at the elbow, gathered above the cuff.
    fn sleeve_off(s: f32) -> f32 { 0.0125 - 0.0035 * smoothstep(0.03, 0.11, s) + 0.0085 * smoothstep(0.17, ELBOW, s) + 0.0125 * bump(s - 0.372, 0.040) - 0.004 * smoothstep(0.400, 0.420, s) }
    /// The folds one reads from three metres: rolls that fan out from the crook of the elbow, and one long fold down the back of the upper arm.
    fn big_folds(p: Vec3) -> f32 {
        let c = arm_co(ax(p)); let (s, z) = (c.x, c.z); if !(0.03..0.42).contains(&s) { return 0.0 } let lean = if p.x >= 0.0 { 1.0 } else { 0.85 }; let mut o = 0.0;
        for (i, (at, h)) in [(-0.042f32, 0.0070f32), (-0.013, 0.0120), (0.019, 0.0120), (0.050, 0.0085)].into_iter().enumerate() { // crook at the front (z > 0), opening towards the outside
            let open = (0.060 - z).max(0.0); let mid = ELBOW + at * (0.66 + 5.0 * open * lean) + 0.18 * c.y * if i % 2 == 0 { 1.0 } else { -0.6 }; let k = 0.42 * smoothstep(-0.090, -0.050, z) + 0.58 * smoothstep(-0.050, 0.020, z); let out = smoothstep(0.005, 0.045, c.y); let w = (0.0088 + 0.030 * open) * (1.0 + 0.45 * out); let h = h * (1.0 - 0.55 * out); let d = s - mid; o += k * h * (bump(d, w) - 0.55 * bump(d - w * 1.7, w * 0.7)) }
        let u = c.y.atan2(-z) * 0.075; let mid = 0.018 + 0.16 * (s - 0.15) * lean; let run = smoothstep(0.045, 0.085, s) * smoothstep(ELBOW + 0.010, ELBOW - 0.050, s) * smoothstep(0.02, -0.02, z);
        o + run * (0.0105 * bump(u - mid, 0.0115) - 0.0060 * bump(u - mid - 0.019, 0.0095) - 0.0040 * bump(u - mid + 0.019, 0.0095))
    }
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
    pub fn coat(&self, p: Vec3, fine: bool) -> f32 { self.coat_folds(p, fine, 1.0) }
    /// `folds` scales the drawn folds; stiffer things worn over the coat follow a calmer one.
    pub fn coat_folds(&self, p: Vec3, fine: bool, folds: f32) -> f32 {
        let q = ax(p); let c = arm_co(q); let y = p.y; let fr = &self.fr;
        let blouse = 0.022 * bump(y - 1.105, 0.042) + 0.008 * smoothstep(1.20, 1.10, y); let cinch = 0.006 * bump(y - BELT, 0.022);
        let mut b = fr.torso(p) - 0.017 - blouse + cinch; let on = smoothstep(-0.03, 0.07, c.x) * smoothstep(-0.16, -0.09, c.y);
        let mut a = fr.arm(p) - Self::sleeve_off(c.x); if a < 0.035 { a -= folds * (self.arm_folds(p) * 0.55 + Self::big_folds(p)) * smoothstep(0.02, 0.09, c.x) * smoothstep(0.415, 0.40, c.x) } a = si(a, c.x - 0.42, 0.006);
        // turned-back cuff: a separate thick band standing off the sleeve, hollow at the wrist
        let cu = (c.x - 0.4275) / 0.0275; let rad = vec2(c.y * 1.04, c.z * 0.94).length() - 0.0670 - 0.0050 * cu - 0.0022 * (1.0 - cu * cu).max(0.0) - 0.0015 * (c.z.atan2(c.y) * 3.0).sin();
        let band = si(rad, cu.abs() * 0.0275 - 0.0275, 0.005); let band = ss(band, si(rad + 0.0095, 0.440 - c.x, 0.003), 0.003); a = a.min(band);
        if b < 0.035 { b -= folds * self.body_folds(p) * (1.0 - on) * smoothstep(1.46, 1.38, y) * smoothstep(BELT + 0.006, BELT + 0.03, y) }
        let mut d = su(b, a, 0.050); if d > 0.04 { return d.max(1.000 - y) }
        if folds < 0.5 { return (d - 0.0060).max(1.000 - y) } // no seam step, placket or strap mark either: a stiff piece bridges them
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
    pub fn sleeve(&self, p: Vec3) -> f32 { let c = arm_co(ax(p)); self.fr.arm(p) - Self::sleeve_off(c.x) - (self.arm_folds(p) * 0.55 + Self::big_folds(p)) * smoothstep(0.02, 0.09, c.x) }
    /// Crown of the hair (azimuth, elevation in degrees): behind the top, a little to his right. The back hair turns out from here.
    const CROWN: (f32, f32) = (172.0, 63.0);
    /// Every lock of the hair: three widths mixed, tips parted into strands. Long from the parting across the brow, turning out of the crown behind, short towards the nape.
    fn sweeps(&self, fine: bool) -> Vec<Sweep> {
        let h = &self.head; let mut r = Rng::new(77); let mut l: Vec<Sweep> = vec![]; const PART: f32 = -30.0; let grain = if fine { 0.0006 } else { 0.0 };
        let at = |p: [(f32, f32, f32); 4]| -> Vec<Vec3> { p.iter().map(|(a, e, u)| scalp(h, *a, *e, *u)).collect() };
        // the long side: ten locks along the brow, every other one lies higher and runs further
        for i in 0..10 { let a = PART + 5.0 + 9.2 * i as f32 + r.range(-1.6, 1.6); let up = i % 2 == 0; let e = 19.5 + 5.0 * (1.0 - ((a - 8.0) / 50.0).powi(2)) + r.range(-2.2, 2.2); let run = if up { 1.12 } else { 0.86 } * r.range(0.90, 1.12); let hi = if up { 0.0140 } else { 0.0104 } * (1.0 - 0.35 * (a / 60.0).abs());
            let q = at([(a, e, 0.0022), (a + 7.0 * run, e + 13.0 * run, hi), (a + 21.0 * run, e + 32.0 * run, hi + 0.0010), (a + 45.0 * run, e + 47.0 * run, 0.0080)]); let w = if up { 0.0136 } else { 0.0112 } * r.range(0.90, 1.10); l.push(Sweep::new(&q, w, &[0.46, 0.92, 1.0, 0.82, 0.10], 0.0105).split(if up { 4 } else { 3 }, 0.70, &mut r)) }
        // over the crown, filling behind the front row
        for i in 0..5 { let e = 44.0 + 7.5 * i as f32; let k = r.range(0.9, 1.15); let low = 1.0 - 0.12 * i as f32; let q = at([(PART + 4.0, e, 0.0020), (PART + 30.0 * k, e + 8.0, 0.0105 * low), (PART + 68.0 * k, e + 6.0, 0.0090 * low), (PART + 112.0 * k, e - 8.0, 0.0080 * low)]); l.push(Sweep::new(&q, 0.0128 * r.range(0.8, 1.1), &[0.25, 0.85, 1.0, 0.8, 0.10], 0.0095).split(3, 0.78, &mut r)) }
        // the short side of the parting, down and back
        for (i, (a, e)) in [(PART - 5.0, 31.0f32), (PART - 6.0, 44.0), (PART - 6.0, 58.0), (PART - 8.0, 71.0)].into_iter().enumerate() { let n = [44.0f32, 60.0, 74.0, 96.0][i]; let q = at([(a, e, 0.0012), (a - n * 0.30, e + 1.0, 0.0085), (a - n * 0.66, e - 7.0, 0.0080), (a - n, e - 19.0, 0.0085)]); l.push(Sweep::new(&q, 0.0112 * r.range(0.86, 1.1), &[0.30, 0.9, 1.0, 0.78, 0.10], 0.0095).split(3, 0.78, &mut r)) }
        // two strands that never stay in place, down onto the brow
        l.push(Sweep::new(&at([(PART + 9.0, 36.0, 0.0110), (PART + 14.0, 27.0, 0.0165), (PART + 21.0, 17.0, 0.0130), (PART + 31.0, 8.5, 0.0035)]), 0.0070, &[0.4, 0.9, 1.0, 0.75, 0.14], 0.0056).split(2, 0.8, &mut r));
        l.push(Sweep::new(&at([(PART + 20.0, 37.0, 0.0120), (PART + 25.0, 28.0, 0.0165), (PART + 31.0, 19.0, 0.0130), (PART + 39.0, 12.5, 0.0040)]), 0.0058, &[0.4, 0.9, 1.0, 0.75, 0.14], 0.0050));
        // sides, back over the ear; every third one slim and lying on top, tips off the head
        for s in [1.0f32, -1.0] { for i in 0..8 { let (a, e) = [(60.0f32, 38.0f32), (58.0, 31.0), (57.0, 25.0), (58.0, 19.0), (61.0, 14.0), (66.0, 9.0), (74.0, 6.0), (83.0, 3.0)][i]; let j = r.range(-2.0, 2.0); let len = [90.0f32, 84.0, 86.0, 72.0, 66.0, 58.0, 50.0, 42.0][i] * r.range(0.80, 1.12); let down = 15.0 + r.range(-3.0, 9.0); let slim = i % 3 == 2; let hi = if slim { 0.0084 } else if i % 2 == 0 { 0.0072 } else { 0.0058 };
            let q = at([(a * s, e, 0.0010), ((a + len * 0.33) * s, e + 3.0 + j, hi), ((a + len * 0.68) * s, e - down * 0.45 + j, hi - 0.0005), ((a + len) * s, e - down, if slim { 0.0092 } else { 0.0080 })]); let w = if slim { 0.0068 } else { [0.0126, 0.0104][i % 2] } * r.range(0.9, 1.1); l.push(Sweep::new(&q, w, if slim { &[0.30, 0.90, 1.0, 0.84, 0.42] } else { &[0.30, 0.90, 1.0, 0.76, 0.24] }, if slim { 0.0056 } else { 0.0088 }).split(if slim { 1 } else { 4 }, 0.70, &mut r)) } }
        // the back turns out of the crown in four rows, the lowest first: each lies on the one below
        let mut row = |n: usize, half: f32, r0: f32, r1: f32, hi: f32, w: [f32; 3], turn: f32, loose: f32, thick: f32| { for i in 0..n {
            let a = -half + 2.0 * half * (i as f32 + 0.5) / n as f32 + r.range(-0.32, 0.32) * 2.0 * half / n as f32; let k = [0usize, 2, 1, 0, 1, 2, 1][(i * 3 + n) % 7]; let end = r1 + r.range(-9.0, 7.0); let sw = turn * r.range(0.6, 1.35); let hi = hi + if k == 2 { 0.0022 } else { r.range(-0.0010, 0.0010) };
            let q: Vec<Vec3> = [(0.0f32, 0.0012f32), (0.33, hi), (0.70, hi - 0.0008), (1.0, loose + if k == 2 { 0.0025 } else { 0.0 })].iter().map(|(u, lift)| whorl(h, Self::CROWN, a + sw * u, lerp(r0, end, *u), *lift)).collect();
            l.push(Sweep::new(&q, w[k] * r.range(0.9, 1.12), if r1 > 90.0 { &[0.35, 0.92, 1.0, 0.90, 0.46] } else { &[0.35, 0.92, 1.0, 0.76, 0.12] }, if k == 2 { thick * 0.60 } else { thick }).split([3, 2, 1][k], 0.72, &mut r)) } };
        row(15, 62.0, 64.0, 94.5, 0.0024, [0.0084, 0.0072, 0.0062], 5.0, 0.0002, 0.0046); // nape: short, thin, uneven, past the edge of the cap
        row(15, 84.0, 42.0, 80.0, 0.0048, [0.0118, 0.0084, 0.0046], 12.0, 0.0034, 0.0066);
        row(13, 104.0, 20.0, 60.0, 0.0076, [0.0126, 0.0088, 0.0048], 20.0, 0.0066, 0.0082);
        row(11, 150.0, 3.0, 36.0, 0.0086, [0.0112, 0.0080, 0.0046], 34.0, 0.0092, 0.0086);
        l.into_iter().map(|s| s.grain(grain)).collect()
    }
    /// Grey hair with a side parting: locks over a close cap, one closed mass, so no gap can open between them. `fine` adds the strand relief for the bake.
    pub fn hair_at(&self, fine: bool) -> impl Fn(Vec3) -> f32 + Sync + '_ {
        let h = &self.head; let base = cap(h, Line([0.071, 0.057, -0.010, -0.002, -0.052]), 0.0078, |_| 0.0); let l = self.sweeps(fine); const PART: f32 = -30.0;
        let part = [scalp(h, PART, 27.0, 0.0145), scalp(h, PART, 45.0, 0.0145), scalp(h, PART + 2.0, 62.0, 0.0145), scalp(h, PART + 8.0, 76.0, 0.0150)];
        move |p: Vec3| { let b = base(p); if b > 0.05 { return b } let mut d = b; for s in &l { d = su(d, s.sdf(p), 0.0008) } let mut g = f32::MAX; for w in part.windows(2) { g = g.min(cone_f(p, w[0], w[1], 0.0095, 0.0085)) } ss(d, g, 0.0020) }
    }
    pub fn hair(&self) -> impl Fn(Vec3) -> f32 + Sync + '_ { self.hair_at(false) }
    /// For the lock nearest to a point: unit direction root to tip, position along it 0 (root) to 1 (tip), signed distance across in metres, number of the strand (the baker paints lines along it).
    pub fn hair_flow(&self) -> impl Fn(Vec3) -> (Vec3, f32, f32, u32) + Sync + '_ {
        let l = self.sweeps(false); move |p: Vec3| { let mut b = (OnLock { d: f32::MAX, dir: Vec3::NEG_Y, t: 0.0, side: 0.0, strand: 0 }, 0u32); for (i, s) in l.iter().enumerate() { if s.sdf(p) > b.0.d + 0.012 { continue } let o = s.probe(p); if o.d < b.0.d { b = (o, i as u32) } } (b.0.dir, b.0.t, b.0.side, b.1 * 5 + b.0.strand) }
    }
    /// Two tones: silver where the sun gets at it, dark iron at the temples, over the ears and down the nape.
    pub fn hair_tone(p: Vec3, c: Rgb) -> Rgb { let q = Head::local(p); let low = smoothstep(0.075, 0.010, q.y + 0.020 * noise3(p * 34.0, 41)); let streak = smoothstep(0.15, 0.55, noise3(vec3(p.x * 90.0, p.y * 26.0, p.z * 26.0), 43)); mix_rgb(c, mul_rgb(rgb(0x5E5650), c[0] as f32 / 156.0), (low * 0.72 + streak * 0.30 * (1.0 - low)).min(1.0)) }
    /// A few loose strands that break the outline of the sculpted mass.
    pub fn locks(&self, col: Rgb) -> MeshData {
        let h = &self.head; let mut o = MeshData::new(); let hair = self.hair();
        // a loose strand lies on the locks along its whole length: seven points, each set to its own small height over their surface, both ends tucked in
        let ride = |p: Vec3, w: f32| { let mut q = p; for _ in 0..8 { let e = 0.0015; let g = vec3(hair(q + Vec3::X * e) - hair(q - Vec3::X * e), hair(q + Vec3::Y * e) - hair(q - Vec3::Y * e), hair(q + Vec3::Z * e) - hair(q - Vec3::Z * e)).normalize_or_zero(); q += g * (w - hair(q)).clamp(-0.005, 0.005) } q };
        let mut put = |a: (f32, f32), da: f32, de: f32, w: f32, t: f32, loose: bool| { let p: Vec<Vec3> = (0..7).map(|i| { let u = i as f32 / 6.0; let q = scalp(h, a.0 + da * u * u, a.1 + de * u, 0.010); let up = 0.0026 * (std::f32::consts::PI * u).sin(); if loose && u > 0.7 { scalp(h, a.0 + da * u * u, a.1 + de * u, 0.0032) } else { ride(q, up - 0.0012) } }).collect(); o.append(&tuft(&p, w, &[0.45, 0.9, 1.0, 0.9, 0.7, 0.45, 0.10], 0.40, mul_rgb(col, t))); };
        put((40.0, 62.0), 30.0, 8.0, 0.0040, 1.04, false);
        // a few that stand off: out of the crown and over the ears (at the nape they read as thorns); they break the outline
        let mut fly = |crown: bool, a: f32, r0: f32, r1: f32, bend: f32, lift: f32, w: f32, t: f32| { let p: Vec<Vec3> = (0..6).map(|i| { let u = i as f32 / 5.0; let up = 0.0035 + lift * u * u; if crown { whorl(h, Self::CROWN, a + bend * u, lerp(r0, r1, u), up) } else { scalp(h, a + bend * u, lerp(r0, r1, u), up) } }).collect(); o.append(&tuft_n(&p, w, &[0.5, 0.9, 1.0, 0.7, 0.10], 0.45, mul_rgb(col, t), 3)); };
        for (a, r0, r1, b, li, w) in [(-150.0f32, 8.0f32, 34.0f32, 34.0f32, 0.0110f32, 0.0046f32), (-60.0, 7.0, 32.0, 30.0, 0.0105, 0.0042), (30.0, 8.0, 38.0, 26.0, 0.0105, 0.0046), (115.0, 8.0, 33.0, 32.0, 0.0110, 0.0044)] { fly(true, a, r0, r1, b, li, w, 1.0); }
        for (a, r0, r1, b, li, w) in [(104.0f32, 10.0f32, -9.0f32, 26.0f32, 0.0078f32, 0.0040f32), (-106.0, 12.0, -8.0, -24.0, 0.0082, 0.0042)] { fly(false, a, r0, r1, b, li, w, 0.70); }
        o
    }
}
