//! Body masses and garment fields: torso/arm/leg profiles, hands, boots, and drawn cloth folds.
use super::rig::*;
use super::sculpt::*;
use pal_core::math::sdf::{sphere, *};
use pal_core::math::{lerp, smoothstep, Rng};
use pal_core::*;

/// Fold stroke in unrolled limb space: x = angle * radius (m), y = distance down the limb (m).
#[derive(Clone, Copy)]
pub struct Crease { pub a: Vec2, pub b: Vec2, pub w: f32, pub h: f32 }
/// Fold field over a tube of nominal radius r; `wrap` = circumference.
pub fn creases(fs: &[Crease], uv: Vec2, wrap: f32) -> f32 {
    let mut s = 0.0;
    for f in fs {
        let ab = f.b - f.a; let l2 = ab.length_squared().max(1e-8); let mut q = uv; let cx = (f.a.x + f.b.x) * 0.5;
        if q.x - cx > wrap * 0.5 { q.x -= wrap } else if q.x - cx < -wrap * 0.5 { q.x += wrap }
        let t = ((q - f.a).dot(ab) / l2).clamp(0.0, 1.0); let d = q - f.a - ab * t; let d2 = d.length_squared(); let r = f.w * 2.8; if d2 > r * r { continue }
        let tp = (4.0 * t * (1.0 - t)).max(0.0).powf(0.6); let l = l2.sqrt(); let nrm = if ab.x >= 0.0 { vec2(-ab.y, ab.x) } else { vec2(ab.y, -ab.x) } / l; let sd = d.dot(nrm); let along = (d2 - sd * sd).max(0.0);
        let fall = (-along / (f.w * f.w)).exp();
        // rounded crest, tight valley just below it
        s += f.h * tp * fall * (bump(sd, f.w) - 0.60 * bump(sd - f.w * 1.35, f.w * 0.55));
    }
    s
}
/// Folds radiating from a pinch point (inner elbow, back of the knee, crotch): `n` strokes about `at`, spanning `span` either side.
pub fn gather(r: &mut Rng, o: &mut Vec<Crease>, at: Vec2, spread: f32, span: f32, n: usize, w: f32, h: f32) {
    for i in 0..n { let t = if n > 1 { i as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 }; let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let y = at.y + t * spread + r.range(-0.004, 0.004); let len = span * r.range(0.7, 1.15);
        o.push(Crease { a: vec2(at.x - side * span * r.range(0.05, 0.35), at.y + t * spread * 0.45), b: vec2(at.x + side * len, y + t * spread * 0.8 + r.range(-0.008, 0.008)), w: w * r.range(0.8, 1.2), h: h * r.range(0.7, 1.2) }); }
}
/// Slack stacking above a cuff or boot: broken rings.
pub fn stack(r: &mut Rng, o: &mut Vec<Crease>, y0: f32, y1: f32, n: usize, circ: f32, w: f32, h: f32) {
    let mut a = r.range(0.0, circ); for i in 0..n { let y = lerp(y0, y1, (i as f32 + 0.5) / n as f32); let k = lerp(0.7, 1.15, i as f32 / n as f32); let len = circ * r.range(0.32, 0.55); let tilt = r.range(-0.018, 0.018);
        o.push(Crease { a: vec2(a, y - tilt), b: vec2(a + len, y + tilt), w: w * r.range(0.85, 1.15), h: h * k * r.range(0.8, 1.2) }); a += circ * r.range(0.38, 0.62); if a > circ { a -= circ } }
}

/// Body proportions. fem/bulk blend measured profiles; all outfits share the skeleton.
#[derive(Clone, Copy)]
pub struct Build { pub fem: f32, /// limb and chest mass, 1 = athletic
    pub bulk: f32, /// belly/waist softness 0..1
    pub belly: f32, pub hand: f32 }
pub struct Form { pub b: Build, torso: Prof<4>, arm: Prof<2>, leg: Prof<4> }
impl Form {
    pub fn new(b: Build) -> Self {
        // y: half width, front depth, back depth, exponent
        let m: [(f32, [f32; 4]); 14] = [
            (0.80, [0.120, 0.080, 0.090, 2.2]), (0.86, [0.158, 0.092, 0.110, 2.3]), (0.92, [0.171, 0.100, 0.122, 2.3]), (0.98, [0.170, 0.104, 0.112, 2.3]), (1.04, [0.159, 0.104, 0.096, 2.3]),
            (1.10, [0.153, 0.106, 0.088, 2.3]), (1.17, [0.159, 0.110, 0.094, 2.3]), (1.25, [0.174, 0.119, 0.108, 2.35]), (1.32, [0.186, 0.124, 0.116, 2.4]), (1.38, [0.184, 0.114, 0.116, 2.4]),
            (1.43, [0.158, 0.090, 0.104, 2.3]), (1.47, [0.108, 0.066, 0.088, 2.1]), (1.51, [0.066, 0.050, 0.072, 2.0]), (1.56, [0.050, 0.044, 0.062, 2.0])];
        let f: [[f32; 4]; 14] = [
            [0.125, 0.078, 0.092, 2.2], [0.166, 0.088, 0.114, 2.3], [0.177, 0.094, 0.126, 2.3], [0.170, 0.096, 0.112, 2.25], [0.146, 0.092, 0.086, 2.2],
            [0.129, 0.090, 0.074, 2.2], [0.131, 0.094, 0.080, 2.2], [0.147, 0.104, 0.092, 2.25], [0.157, 0.110, 0.100, 2.3], [0.157, 0.100, 0.102, 2.3],
            [0.138, 0.078, 0.092, 2.25], [0.094, 0.058, 0.078, 2.1], [0.055, 0.044, 0.062, 2.0], [0.043, 0.039, 0.054, 2.0]];
        let k = b.bulk;
        let rows: Vec<(f32, [f32; 4])> = m.iter().zip(&f).map(|((y, a), g)| { let bel = b.belly * bump(y - 1.08, 0.115); (*y, [lerp(a[0], g[0], b.fem) * (0.72 + 0.28 * k) + 0.026 * bel, lerp(a[1], g[1], b.fem) * (0.8 + 0.2 * k) + 0.058 * bel, lerp(a[2], g[2], b.fem) * (0.8 + 0.2 * k) + 0.012 * bel, a[3]]) }).collect();
        let g = lerp(1.0, 0.80, b.fem) * (0.55 + 0.45 * k);
        let arm: Vec<(f32, [f32; 2])> = [(-0.05, 0.050, 0.052), (0.0, 0.062, 0.064), (0.05, 0.068, 0.071), (0.12, 0.058, 0.063), (0.19, 0.049, 0.053), (0.265, 0.041, 0.043), (0.32, 0.049, 0.053), (0.38, 0.045, 0.049), (0.46, 0.034, 0.038), (0.536, 0.026, 0.032), (0.60, 0.025, 0.032)].iter().map(|(s, v, z)| (*s, [v * g, z * g])).collect();
        let l = lerp(1.0, 0.95, b.fem) * (0.62 + 0.38 * k);
        // y: half width, front, back, x shift
        let leg: Vec<(f32, [f32; 4])> = [(0.04, [0.034, 0.036, 0.038, 0.0]), (0.10, [0.035, 0.037, 0.040, 0.0]), (0.18, [0.038, 0.040, 0.044, 0.0]), (0.28, [0.051, 0.047, 0.066, 0.002]), (0.37, [0.062, 0.051, 0.080, 0.005]), (0.45, [0.051, 0.053, 0.056, 0.0]), (0.51, [0.053, 0.063, 0.048, -0.001]), (0.58, [0.062, 0.068, 0.058, 0.0]), (0.68, [0.079, 0.084, 0.076, 0.005]), (0.78, [0.092, 0.094, 0.091, 0.007]), (0.88, [0.092, 0.090, 0.100, 0.002]), (0.98, [0.085, 0.084, 0.098, 0.0])].iter().map(|(y, a)| (*y, [a[0] * l, a[1] * l, a[2] * l, a[3]])).collect();
        Form { b, torso: Prof::new(&rows), arm: Prof::new(&arm), leg: Prof::new(&leg) }
    }
    /// Hero proportions: broad shoulders over a narrow waist, full thigh, narrow knee, calf set back, thin ankle.
    pub fn heroic(hand: f32) -> Self {
        let t = [(0.80, [0.126, 0.086, 0.096, 2.2]), (0.86, [0.158, 0.097, 0.116, 2.3]), (0.92, [0.167, 0.102, 0.124, 2.3]), (0.98, [0.162, 0.101, 0.110, 2.3]), (1.04, [0.150, 0.098, 0.092, 2.3]), (1.10, [0.150, 0.102, 0.088, 2.3]), (1.17, [0.166, 0.113, 0.100, 2.35]),
            (1.25, [0.193, 0.128, 0.118, 2.45]), (1.32, [0.212, 0.135, 0.128, 2.5]), (1.38, [0.212, 0.124, 0.130, 2.5]), (1.43, [0.186, 0.099, 0.120, 2.35]), (1.47, [0.130, 0.074, 0.102, 2.1]), (1.51, [0.080, 0.056, 0.084, 2.0]), (1.56, [0.060, 0.050, 0.070, 2.0])];
        let a = [(-0.05, [0.062, 0.064]), (0.0, [0.078, 0.080]), (0.05, [0.084, 0.087]), (0.12, [0.069, 0.075]), (0.19, [0.056, 0.061]), (0.265, [0.047, 0.050]), (0.32, [0.057, 0.063]), (0.38, [0.054, 0.059]), (0.46, [0.041, 0.046]), (0.536, [0.031, 0.038]), (0.60, [0.030, 0.038])];
        let l = [(0.04, [0.034, 0.036, 0.038, 0.0]), (0.10, [0.035, 0.036, 0.041, 0.0]), (0.18, [0.039, 0.038, 0.050, 0.001]), (0.28, [0.057, 0.044, 0.082, 0.004]), (0.36, [0.066, 0.048, 0.093, 0.007]), (0.44, [0.053, 0.055, 0.061, 0.001]), (0.51, [0.055, 0.071, 0.047, 0.0]), (0.58, [0.067, 0.083, 0.060, 0.003]), (0.68, [0.089, 0.103, 0.083, 0.008]), (0.78, [0.102, 0.110, 0.100, 0.011]), (0.88, [0.099, 0.100, 0.112, 0.006]), (0.98, [0.088, 0.088, 0.102, 0.0])];
        Form { b: Build { fem: 0.0, bulk: 1.25, belly: 0.0, hand }, torso: Prof::new(&t), arm: Prof::new(&a), leg: Prof::new(&l) }
    }
    /// Torso incl. chest, shoulder blades, glutes and trapezius, no arms.
    pub fn torso(&self, p: Vec3) -> f32 {
        let q = vec3(p.x.abs(), p.y, -p.z); let fem = self.b.fem; let [a, f, b, n] = self.torso.at(p.y);
        let mut d = super_ell(q.x, q.z, a, f, b, n); d = si(d, 0.80 - p.y, 0.02).max(p.y - 1.56); if d > if p.y > 1.34 { 0.32 } else { 0.15 } { return d } // near the shoulders the base ellipse is only neck-wide: the trapezius must still count
        let m = self.b.bulk;
        d = su(d, ellipsoid(q, vec3(0.076, 1.335, 0.074), vec3(0.074, 0.046, 0.044)) + 0.02 * fem + 0.006 * (1.0 - m), 0.045); // pecs
        if fem > 0.4 { d = su(d, ellipsoid(q, vec3(0.066, 1.300, 0.074), vec3(0.058, 0.058, 0.056)), 0.034) }
        d = su(d, ellipsoid(q, vec3(0.088, 1.345, -0.070), vec3(0.066, 0.080, 0.046)) + 0.004 * fem, 0.040); // scapula + lats
        d = su(d, ellipsoid(q, vec3(0.078, 0.895, -0.066), vec3(0.080, 0.085, 0.072)), 0.035); // glutes
        d = su(d, cone(q, vec3(0.030, 1.508, -0.020), vec3(0.165, 1.450, -0.010), 0.030, lerp(0.044, 0.036, fem)), 0.040); // trapezius
        d + 0.004 * bump(q.x, 0.018) * bump(p.y - 1.22, 0.16) * (q.z < 0.0) as i32 as f32
    }
    /// Arm radius-field. s along the arm; includes the deltoid.
    pub fn arm(&self, p: Vec3) -> f32 {
        let c = arm_co(ax(p)); let [v, z] = self.arm.at(c.x); let r = super_ell(c.z, c.y, z, v, v, 2.1);
        let cap = -0.045 - c.x; si(r, cap, 0.05).max(c.x - 0.62) // no shortcut far from the cap: where it began, a line would run across the shoulder
    }
    pub fn arm_r(&self, s: f32) -> f32 { let [v, z] = self.arm.at(s); (v + z) * 0.5 }
    pub fn leg(&self, p: Vec3) -> f32 { let q = ax(p); let [a, f, b, dx] = self.leg.at(p.y); super_ell(q.x - leg_x(p.y) - dx, -q.z, a, f, b, 2.1).max(p.y - 0.985) }
    pub fn leg_r(&self, y: f32) -> f32 { let l = self.leg.at(y); (l[0] * 2.0 + l[1] + l[2]) * 0.25 }
}
/// Unrolled arm coordinate for `creases` (angle 0 = outer/top of the arm, + = front).
pub fn arm_uv(p: Vec3) -> Vec2 { let c = arm_co(ax(p)); vec2(c.z.atan2(c.y) * 0.055, c.x) }
pub const ARM_CIRC: f32 = 0.055 * std::f32::consts::TAU;
/// Unrolled leg coordinate (0 = front, + = outside), y grows downwards from the hip joint.
pub fn leg_uv(p: Vec3) -> Vec2 { let q = ax(p); vec2((q.x - leg_x(p.y)).atan2(-q.z) * 0.08, 0.94 - p.y) }
pub const LEG_CIRC: f32 = 0.08 * std::f32::consts::TAU;
/// Unrolled torso coordinate (0 = front centre, + = character's right), y downwards from the shoulders.
pub fn torso_uv(p: Vec3) -> Vec2 { vec2(p.x.atan2(-p.z) * 0.15, 1.44 - p.y) }
pub const TORSO_CIRC: f32 = 0.15 * std::f32::consts::TAU;

/// Per-side fold sets so left and right never mirror exactly.
pub struct Drape { arm: [Vec<Crease>; 2], leg: [Vec<Crease>; 2], torso: Vec<Crease>, noise: f32, seed: u32 }
pub struct DrapeCfg { pub seed: u64, /// overall depth multiplier
    pub depth: f32, /// sleeve end (arm s) for the cuff stack, 0 = none
    pub cuff: f32, /// hem of the trouser leg (y), 0 = none
    pub ankle: f32, /// waist line where the top blouses
    pub waist: f32, pub noise: f32 }
impl Drape {
    pub fn new(c: &DrapeCfg) -> Self {
        let mut r = Rng::new(c.seed); let k = c.depth; let f = |d: f32| d.to_radians();
        let arm = [0, 1].map(|_| { let mut o = vec![]; let q = 0.055;
            gather(&mut r, &mut o, vec2(f(85.0) * q, ELBOW), 0.055, 0.080, 6, 0.0085, 0.0062 * k); // inner elbow
            gather(&mut r, &mut o, vec2(f(-150.0) * q, 0.075), 0.035, 0.060, 4, 0.010, 0.0050 * k); // armpit pull
            o.push(Crease { a: vec2(f(40.0) * q, 0.03), b: vec2(f(100.0) * q, 0.15), w: 0.012, h: 0.0045 * k }); o.push(Crease { a: vec2(f(-60.0) * q, 0.05), b: vec2(f(-100.0) * q, 0.19), w: 0.012, h: 0.0045 * k });
            if c.cuff > 0.0 { stack(&mut r, &mut o, c.cuff - 0.105, c.cuff - 0.012, 4, ARM_CIRC, 0.0085, 0.0055 * k) } o });
        let leg = [0, 1].map(|_| { let mut o = vec![]; let q = 0.08;
            gather(&mut r, &mut o, vec2(f(180.0) * q, 0.43), 0.070, 0.120, 6, 0.011, 0.0075 * k); // back of knee
            gather(&mut r, &mut o, vec2(f(0.0), 0.355), 0.020, 0.075, 2, 0.010, 0.0045 * k); // above kneecap
            for i in 0..3 { let t = i as f32 * 0.036 + r.range(-0.004, 0.004); o.push(Crease { a: vec2(f(-62.0) * q, 0.105 + t), b: vec2(f(18.0 + 14.0 * i as f32) * q, 0.045 + t * 1.25), w: 0.011, h: 0.0050 * k * r.range(0.8, 1.2) }) } // crotch whiskers, fanning up and out
            gather(&mut r, &mut o, vec2(f(165.0) * q, 0.120), 0.030, 0.090, 3, 0.012, 0.0055 * k); // under the seat
            o.push(Crease { a: vec2(f(70.0) * q, 0.12), b: vec2(f(40.0) * q, 0.34), w: 0.014, h: 0.0050 * k }); o.push(Crease { a: vec2(f(110.0) * q, 0.50), b: vec2(f(60.0) * q, 0.66), w: 0.012, h: 0.0050 * k });
            if c.ankle > 0.0 { let y = 0.94 - c.ankle; stack(&mut r, &mut o, y - 0.150, y - 0.010, 5, LEG_CIRC, 0.0115, 0.0085 * k) } o });
        let mut t = vec![]; let q = 0.15; let wy = 1.44 - c.waist;
        for s in [1.0f32, -1.0] {
            gather(&mut r, &mut t, vec2(s * f(75.0) * q, 0.135), 0.040, 0.100, 4, 0.012, 0.0060 * k); // from the armpit across the chest
            gather(&mut r, &mut t, vec2(s * f(120.0) * q, 0.150), 0.045, 0.110, 4, 0.013, 0.0065 * k); // across the back
            for i in 0..3 { let a = s * f(38.0 + 46.0 * i as f32) * q; t.push(Crease { a: vec2(a, wy - r.range(0.02, 0.05)), b: vec2(a + s * r.range(0.03, 0.08), wy - r.range(0.10, 0.17)), w: 0.012, h: 0.0060 * k * r.range(0.7, 1.2) }) }
        }
        stack(&mut r, &mut t, wy - 0.075, wy - 0.008, 4, TORSO_CIRC, 0.0125, 0.0060 * k);
        // The sculpt grid is 8 mm: folds must be wide enough to survive it and deep enough to read at 3.4 m.
        let big = |v: &mut Vec<Crease>, w: f32, h: f32| for c in v.iter_mut() { c.w *= w; c.h *= h }; let mut arm = arm; let mut leg = leg; for v in &mut arm { big(v, 1.40, 1.75) } for v in &mut leg { big(v, 1.45, 1.80) } big(&mut t, 1.40, 1.65);
        Drape { arm, leg, torso: t, noise: c.noise, seed: c.seed as u32 }
    }
    fn n(&self, p: Vec3) -> f32 { if self.noise == 0.0 { 0.0 } else { pal_core::math::noise3(p * 13.0, self.seed) * self.noise } }
    pub fn arm(&self, p: Vec3) -> f32 { creases(&self.arm[(p.x < 0.0) as usize], arm_uv(p), ARM_CIRC) + self.n(p) }
    pub fn leg(&self, p: Vec3) -> f32 { creases(&self.leg[(p.x < 0.0) as usize], leg_uv(p), LEG_CIRC) + self.n(p) }
    pub fn torso(&self, p: Vec3) -> f32 { creases(&self.torso, torso_uv(p), TORSO_CIRC) + self.n(p) }
}

/// Bare or gloved hand (right side; evaluate on |x|). `k` scales size, `t` adds glove thickness.
pub fn hand(p: Vec3, k: f32, t: f32) -> f32 {
    let c = arm_co(ax(p)); let q = vec3((c.x - WRIST) / k, c.y / k, c.z / k); let g = t / k;
    if q.x < -0.09 { return 0.05 } let r3 = |s: f32, v: f32, f: f32| vec3(s, v, f);
    // Datum's hand (the largest) is the first with the new shape: a shorter palm, so that its knuckles sit on the finger joints 0.094 and 0.131 m from the wrist, and drawn joints and finger pads
    let fine = k > 1.23; let sh = if fine { (0.0885 - 0.0975 / k).clamp(0.0, 0.012) } else { 0.0 };
    // palm: wedge, thicker at the heel and thumb side
    let mut d = rbox(q, r3(0.050 - sh * 0.5, -0.001, 0.0), vec3(0.042 - sh * 0.5, 0.0125, 0.0385), 0.0118);
    d = su(d, ellipsoid(q, r3(0.030, -0.008, 0.021), vec3(0.030, 0.0135, 0.0175)), 0.012); // thenar
    d = su(d, ellipsoid(q, r3(0.036, -0.007, -0.022), vec3(0.036, 0.0120, 0.0160)), 0.012);
    d = su(d, cone(q, r3(-0.085, 0.0, 0.0), r3(0.012, 0.0, 0.0), 0.0290, 0.0265), 0.020); // wrist
    let mut fing = 1e3f32;
    for (z, s0, l, r, a, bend) in [(0.0318f32, 0.088f32, 0.074f32, 0.0096f32, 0.060f32, 0.55f32), (0.0106, 0.093, 0.082, 0.0098, 0.014, 0.95), (-0.0106, 0.090, 0.076, 0.0094, -0.030, 1.10), (-0.0312, 0.082, 0.060, 0.0083, -0.085, 1.30)] { let (s0, l) = (s0 - sh, if fine { l * 1.015 } else { l });
        let (l1, l2, l3) = (l * 0.46, l * 0.30, l * 0.24); let dir = |b: f32| r3(b.cos(), -b.sin(), a); let p0 = r3(s0 - 0.006, 0.0025, z); let p1 = p0 + dir(0.16 * bend) * l1; let p2 = p1 + dir(0.50 * bend) * l2; let p3 = p2 + dir(0.76 * bend) * l3;
        let f = cone(q, p0, p1, r * 1.05, r * 0.97).min(cone(q, p1, p2, r * 1.0, r * 0.93)).min(cone(q, p2, p3, r * 0.95, r * 0.84)); let f = if fine { let f = su(f, sphere(q, p1 + r3(0.0, 0.0014, 0.0), r * 1.06), 0.003); let f = su(f, sphere(q, p2 + r3(0.0, 0.0008, 0.0), r * 0.99), 0.0025); su(f, ellipsoid(q, p2.lerp(p3, 0.80) + r3(0.0, -0.0012, 0.0), vec3(r * 1.10, r * 0.86, r * 0.92)), 0.003) } else { su(f, sphere(q, p1 + r3(0.0, 0.0015, 0.0), r * 1.02), 0.004) };
        d = su(d, sphere(q, p0 + r3(-0.001, 0.0052, 0.0), r * 1.04), 0.0045); d = su(d, cone(q, p0 + r3(-0.052, 0.0022, -z * 0.35), p0 + r3(-0.004, 0.0046, 0.0), 0.0052, 0.0076), 0.006); fing = fing.min(f);
    }
    // valleys between the knuckles run a little way up the back of the hand
    for z in [0.0212f32, 0.0, -0.0209] { d = ss(d, cone(q, r3(0.066 - sh, 0.0185, z * 0.8), r3(0.100 - sh, 0.0130, z), 0.0022, 0.0050), 0.004) }
    d = su(d, fing, 0.0040);
    let o = r3(WRIST, 0.0, 0.0); let (t0, t1, t2) = (TH0 - o, TH1 - o, TH2 - o); let tm = t1.lerp(t2, 0.52);
    let th = su(cone(q, t0, t1, 0.0150, 0.0122), cone(q, t1, tm, 0.0120, 0.0112).min(cone(q, tm, t2, 0.0116, 0.0092)), 0.004); let th = su(th, sphere(q, t1 + r3(0.0, 0.0012, 0.0), 0.0130), 0.004); let th = su(th, sphere(q, tm + r3(0.0, 0.0010, 0.0), 0.0121), 0.003); let th = su(th, sphere(q, tm.lerp(t2, 0.72) + r3(0.0, -0.0014, 0.0), 0.0108), 0.004); // both joints and the pad
    (su(d, th, 0.010) - g * (1.0 - 0.6 * smoothstep(0.085 - sh, 0.105 - sh, q.x))) * k
}
/// 1 on the thumb, 0 a centimetre away from it: simplifying has to treat it as a finger, not as part of the palm.
pub fn on_thumb(p: Vec3, k: f32) -> f32 { let c = arm_co(ax(p)); let q = vec3((c.x - WRIST) / k, c.y / k, c.z / k); let o = vec3(WRIST, 0.0, 0.0); smoothstep(0.010, 0.001, cone(q, TH0 - o, TH1 - o, 0.0150, 0.0122).min(cone(q, TH1 - o, TH2 - o, 0.0122, 0.0092))) }
/// Skin forearm + hand for rolled sleeves.
pub fn bare_arm(f: &Form, p: Vec3, k: f32) -> f32 { su(f.arm(p).max(arm_co(ax(p)).x - WRIST - 0.01), hand(p, k, 0.0), 0.012) }

/// Boot/shoe shape parameters. All dims in metres; the boot is authored on the right foot.
#[derive(Clone, Copy)]
pub struct Boot { pub top: f32, pub shaft: f32, pub wide: f32, pub sole: f32, pub toe: f32 }
pub const FX: f32 = 0.116;
fn foot(p: Vec3) -> Vec3 { let q = ax(p); let x = q.x - FX; let a = 0.10f32; let (s, c) = a.sin_cos(); let z = q.z - 0.02; vec3(x * c + z * s, q.y, -x * s + z * c + 0.02) }
/// Inverse of the foot frame, for placing laces and straps.
pub fn foot_pt(x: f32, y: f32, z: f32) -> Vec3 { let a = 0.10f32; let (s, c) = a.sin_cos(); let z = z - 0.02; vec3(x * c - z * s + FX, y, x * s + z * c + 0.02) }
impl Boot {
    fn print(&self, q: Vec3) -> f32 { let c = |x: f32, z: f32, r: f32| (vec2(q.x - x, q.z - z)).length() - r * self.wide; su(su(su(c(-0.004, -0.150, 0.048), c(0.004, -0.105, 0.051), 0.05), c(0.004, -0.030, 0.040), 0.06), c(0.0, 0.048, 0.043), 0.06) }
    pub fn upper(&self, p: Vec3) -> f32 {
        let q = foot(p); let w = self.wide; let t = self.toe;
        let mut d = ellipsoid(q, vec3(-0.003, 0.040, -0.140), vec3(0.049 * w, 0.044 * t, 0.060));
        d = su(d, cone(q, vec3(0.0, 0.125, -0.012), vec3(0.0, 0.060, -0.120), 0.047 * w, 0.040 * w), 0.030);
        d = su(d, ellipsoid(q, vec3(0.0, 0.060, 0.042), vec3(0.041 * w, 0.052, 0.049)), 0.030);
        let y = q.y; let sh = super_ell(q.x, -(q.z - 0.020), 0.045 * w * self.shaft, 0.050 * self.shaft, 0.050 * self.shaft, 2.1).max(y - self.top).max(0.08 - y); d = su(d, sh, 0.028);
        d = d.max(self.print(q) - 0.001); si(d, self.sole - 0.006 - y, 0.004).max(y - self.top)
    }
    pub fn sole_f(&self, p: Vec3) -> f32 {
        let q = foot(p); let pr = self.print(q); let h = self.sole; let toe_up = 0.014 * smoothstep(-0.13, -0.20, q.z).max(0.0); let y = q.y - 0.4 * toe_up;
        let mut d = si(pr - 0.0035 - 0.0015 * bump(y - h * 0.80, 0.004), (y - h * 0.5).abs() - h * 0.5, 0.004);
        let arch = rbox(q, vec3(0.0, 0.0, -0.018), vec3(0.09, 0.010, 0.022), 0.004); d = ss(d, arch, 0.004); // heel breast
        let tr = (q.z * 1.0 + 0.3).rem_euclid(0.021) - 0.0105; let lug = (tr.abs() - 0.0032).max(y - 0.0085).max(0.018 - pr.abs().max(-pr)); let lug2 = (tr.abs() - 0.0032).max(y - 0.0085).max(-pr - 0.016); let _ = lug; ss(d, lug2, 0.002)
    }
}
