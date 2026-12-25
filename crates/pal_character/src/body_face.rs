//! Head sculpt: skull and face planes, expression, lids around real eyeballs, nose with nostrils, lips, ears, neck; brows, lashes, scars; and the paint of the skin.
//! Everything that makes one person differ from another is a number in [`Face`]; how somebody feels at rest is a [`Mood`] for each side of the face.
use super::rig::*;
use super::sculpt::*;
use pal_core::math::sdf::{sphere, *};
use pal_core::math::{lerp, noise3, smoothstep, worley2};
use pal_core::mesh::*;
use pal_core::skeleton::J;
use pal_core::*;

/// Eye level; face space is (x right, y up from here, forward = -z).
pub const EYE_Y: f32 = 1.692;

/// Resting expression of one half of the face.
#[derive(Clone, Copy, Default)]
pub struct Mood {
    /// how far the upper lid hangs, 0 awake .. 1 half shut
    pub lid: f32,
    /// lower lid pushed up by the cheek, 0..1: the part of a smile that sits in the eyes
    pub squint: f32,
    /// brow lift in metres, minus = pulled down
    pub brow: f32,
    /// corner of the mouth, lift in metres
    pub corner: f32,
    /// corner pressed into the cheek, 0..1
    pub tuck: f32,
}
/// A scar, a burn or a mole: a line in face space (x signed, right is plus) with a width, a depth and a colour.
#[derive(Clone, Copy)]
pub struct Mark { pub a: Vec3, pub b: Vec3, pub w: f32, /// groove in metres, minus = raised
    pub deep: f32, pub col: Rgb, pub k: f32 }

#[derive(Clone)]
pub struct Face {
    /// overall face width / jaw corner width / chin width (1 = neutral)
    pub width: f32, pub jaw: f32, pub chin: f32, /// chin forward offset in metres, chin drop
    pub chin_f: f32, pub chin_y: f32, /// cheek fullness and cheekbone strength 0..1
    pub cheek: f32, pub bone: f32, /// brow ridge 0..1
    pub brow: f32, pub nose_w: f32, pub nose_len: f32, pub nose_f: f32, /// bridge height -1..1 (hump/dish)
    pub bridge: f32, pub lip: f32, pub mouth_w: f32, /// lip corner lift, metres
    pub smile: f32, pub eye_open: f32, pub eye_tilt: f32, pub eye_w: f32, /// 0 young .. 1 weathered
    pub age: f32, pub neck: f32, pub skin: Rgb, pub lips: Rgb, pub blush: Rgb, pub iris: Rgb, pub hair: Rgb,
    pub brow_w: f32, pub brow_tilt: f32, pub lash: f32, /// stubble colour + strength
    pub stubble: Option<(Rgb, f32)>, pub freckles: bool,
    /// skull: height over the brow, width at the temples (1 = neutral), forehead leaning back (metres)
    pub crown: f32, pub temple: f32, pub slope: f32,
    /// length of the face below the eyes (1 = neutral), corner of the jaw 0 soft .. 1 square
    pub long: f32, pub angle: f32,
    /// ear size (1 = neutral) and how far the ears stand out (radians)
    pub ear: f32, pub ear_out: f32,
    /// tip of the nose turned up, bridge knocked to one side (metres)
    pub tip_up: f32, pub bent: f32,
    /// skin over the outer upper lid, bags under the eyes, creases at the outer corner, all 0..1
    pub hood: f32, pub bags: f32, pub crow: f32,
    /// how far the lips stand apart in the middle, half the gap in metres; from about 2 mm on the upper teeth show
    pub open: f32,
    /// right half, left half
    pub mood: [Mood; 2],
    pub marks: Vec<Mark>,
    /// hairline to shade the skin towards, as in [`super::hair::Line`], and how strongly
    pub roots: Option<([f32; 5], f32)>,
}
impl Default for Face {
    fn default() -> Self {
        Face { width: 1.0, jaw: 1.0, chin: 1.0, chin_f: 0.0, chin_y: 0.0, cheek: 0.4, bone: 0.5, brow: 0.5, nose_w: 1.0, nose_len: 1.0, nose_f: 0.0, bridge: 0.0, lip: 1.0, mouth_w: 1.0, smile: 0.001, eye_open: 1.0, eye_tilt: 0.0, eye_w: 1.0, age: 0.3, neck: 1.0,
            skin: rgb(0xD9A47E), lips: rgb(0xB9705F), blush: rgb(0xCB7A5E), iris: rgb(0x5B7F8F), hair: rgb(0x3A2A20), brow_w: 1.0, brow_tilt: 0.0, lash: 0.5, stubble: None, freckles: false,
            crown: 1.0, temple: 1.0, slope: 0.0, long: 1.0, angle: 0.0, ear: 1.0, ear_out: 0.0, tip_up: 0.0, bent: 0.0, hood: 0.0, bags: 0.0, crow: 0.0, open: 0.0, mood: [Mood::default(); 2], marks: vec![], roots: None }
    }
}

/// Head scale about the top of the neck. Heroic proportions want it close to life size.
pub const HS: f32 = 1.015;
const PIV: Vec3 = Vec3::new(0.0, 1.585, 0.01);
const EX: f32 = 0.0325;
const EF: f32 = 0.0652;
const ER: f32 = 0.0163;
/// Radius of the iris; the upper lid of a calm eye covers its top.
const IRIS: f32 = 0.0083;
/// Half width of the opening between the lids.
const EW: f32 = 0.0183;

pub struct Head { pub f: Face, w: Prof<4> }
impl Head {
    pub fn new(f: Face) -> Self {
        let (jw, ch, k) = (f.jaw, f.chin, f.width); let cy = f.chin_y; let t = k * f.temple; let up = |y: f32| 0.030 + (y - 0.030) * f.crown; let lean = |y: f32| f.slope * (y - 0.030) / 0.050;
        // y, [half width, front, back, exponent] - the big planes of the head
        let w = Prof::new(&[
            (-0.127 - cy, [0.012 * ch, 0.066 + f.chin_f, -0.050, 2.0]),
            (-0.118 - cy, [0.027 * ch, 0.081 + f.chin_f, -0.034, 2.2]),
            (-0.103 - cy * 0.8, [0.040 * ch * 0.6 + 0.040 * jw * 0.4, 0.083 + f.chin_f, -0.018, 2.25]),
            (-0.085, [0.0535 * jw, 0.080 + f.chin_f * 0.6, 0.000, 2.45]),
            (-0.062, [0.0620 * jw * 0.8 + 0.0610 * k * 0.2, 0.084, 0.030, 2.40]),
            (-0.040, [0.0660 * jw * 0.4 + 0.0660 * k * 0.6, 0.0845, 0.060, 2.35]),
            (-0.015, [0.0700 * k, 0.0850, 0.082, 2.2]),
            (0.010, [0.0720 * lerp(k, t, 0.5), 0.0860, 0.095, 2.3]),
            (0.030, [0.0745 * t, 0.0900, 0.101, 2.55]),
            (up(0.055), [0.0765 * t, 0.0895 - lean(0.055), 0.102, 2.40]),
            (up(0.080), [0.0720 * t, 0.0790 - lean(0.080), 0.096, 2.15]),
            (up(0.102), [0.0580 * t, 0.0590 - lean(0.080), 0.078, 2.05]),
            (up(0.118), [0.0370 * t, 0.0340 - lean(0.080), 0.050, 2.0]),
            (up(0.126), [0.0120, 0.0100, 0.016, 2.0]),
        ]);
        Head { f, w }
    }
    pub fn local(p: Vec3) -> Vec3 { let p = (p - PIV) / HS + PIV; vec3(p.x, p.y - EYE_Y, -p.z) }
    pub fn world(q: Vec3) -> Vec3 { (vec3(q.x, q.y + EYE_Y, -q.z) - PIV) * HS + PIV }
    /// Face space of this person: a long or a short face is stretched back to the neutral one below the eyes, so every feature keeps its table height.
    pub fn own(&self, p: Vec3) -> Vec3 { let mut q = Self::local(p); let t = (q.y + 0.012).min(0.0); q.y += t * (1.0 / self.f.long - 1.0) * smoothstep(0.0, 0.030, -t); q }
    /// Expression of the half that `x` lies on.
    fn mood(&self, x: f32) -> &Mood { &self.f.mood[(x < 0.0) as usize] }
    /// Lift of the mouth line at `x`.
    pub fn corner(&self, x: f32) -> f32 { (self.f.smile + self.mood(x).corner) * (x / 0.024).powi(2).min(1.6) }
    /// Height of the gap between the lips at `x`.
    fn gap(&self, x: f32) -> f32 { 1.7 * self.f.open * (1.0 - (x / (0.0215 * self.f.mouth_w)).powi(2)).max(0.0) }
    fn eye_uv(&self, a: Vec3) -> (f32, f32) { let hw = EW * self.f.eye_w; let u = (a.x - EX) / hw; (u, a.y - u * (0.0012 + self.f.eye_tilt)) }
    /// Edge of the upper and the lower lid at `u` (-1 inner corner, 1 outer) of the eye on side `s`.
    fn lid_up(&self, u: f32, s: f32) -> f32 { let o = self.f.eye_open * (1.0 - 0.42 * self.mood(s).lid); let t = (1.0 - (u + 0.12 * (1.0 - u * u)).abs().powf(2.3)).max(0.0); (0.0087 * o - 0.0020 * self.f.hood * smoothstep(0.0, 0.9, u)) * t }
    fn lid_lo(&self, u: f32, s: f32) -> f32 { let o = self.f.eye_open; let t = (1.0 - (u - 0.16 * (1.0 - u * u)).abs().powf(2.1)).max(0.0); -0.0069 * (0.6 + 0.4 * o) * (1.0 - 0.42 * self.mood(s).squint) * t }
    /// Middle line of the brow on side `s` (1 right, -1 left) in face space, nose to temple; z is not set. The baker paints single hairs along it.
    pub fn brow_line(&self, s: f32) -> [Vec3; 5] {
        let t = self.f.brow_tilt; let up = self.mood(s).brow;
        [(0.0110, 0.0212 - t * 0.0040, 0.45), (0.0205, 0.0242 - t * 0.0012, 0.90), (0.0335, 0.0264 + t * 0.0015, 1.15), (0.0445, 0.0245 + t * 0.0025, 1.0), (0.0530, 0.0182 + t * 0.0020, 0.70)].map(|(x, y, k)| vec3(x * s, y + up * k, 0.0))
    }
    /// Skull + jaw planes only: used as the base for hair, hats and beards.
    pub fn skull(&self, p: Vec3) -> f32 {
        let q = self.own(p); let [a, fr, bk, n] = self.w.at(q.y); let half = (fr + bk) * 0.5; let c = (fr - bk) * 0.5; let f = &self.f;
        let side = super_ell(q.x, q.z - c, a, half, half, n); let (lo, hi) = (self.w.lo() + 0.004, self.w.hi() - 0.003);
        let cap = (q.y - hi).max(lo - q.y); let d = si(side, cap, 0.012);
        su(d, ellipsoid(q, vec3(0.0, 0.034, -0.008 - f.slope * 0.5), vec3(0.0745 * f.width * f.temple, 0.096 * f.crown - 0.004, 0.0965 - f.slope * 0.5)), 0.012) * HS
    }
    pub fn neck(&self, p: Vec3) -> f32 {
        let k = self.f.neck; let a = ax(p);
        let mut d = cone(p, vec3(0.0, 1.655, 0.018), vec3(0.0, 1.47, 0.026), 0.0455 * k, 0.0590 * k); // widens downwards, leans forward
        d = su(d, cone(a, vec3(0.056, 1.650, 0.012), vec3(0.013, 1.478, -0.030), 0.0125, 0.0100), 0.011); // sternomastoid, a clear cord from the ear to the pit of the throat
        d = su(d, cone(a, vec3(0.020, 1.630, 0.046), vec3(0.062, 1.475, 0.034), 0.022 * k, 0.030 * k), 0.034); // trapezius
        if k > 0.95 { d = su(d, ellipsoid(p, vec3(0.0, 1.552, -0.030), vec3(0.0085, 0.0135, 0.0100)), 0.012) } // larynx
        d += 0.0030 * bump(a.x - 0.017, 0.010) * bump(p.y - 1.525, 0.040) * smoothstep(0.0, -0.02, p.z); // hollows beside the windpipe
        d
    }
    /// Lines that age and expression have drawn: from the nose to the mouth, across the forehead, between the brows and at the outer corner of the eye. As depth in metres, or as strength 0..1 for the paint.
    pub fn lines(&self, q: Vec3, depth: bool) -> f32 {
        let f = &self.f; if q.z < 0.02 { return 0.0 } let md = self.mood(q.x); let a = vec3(q.x.abs(), q.y, q.z); let old = (f.age - 0.55).max(0.0) / 0.45; let glad = (md.corner / 0.004).clamp(0.0, 1.2); let mut s = 0.0f32;
        let mut put = |k: f32, deep: f32, d: f32, w: f32| s += k * bump(d, w) * deep * if depth { 1.0 } else { 200.0 };
        put(0.35 * f.age.min(1.0) + 0.35 * old + 0.30 * glad, 0.0034, seg2(a, vec3(0.0190, -0.036, 0.090), vec3(0.0325 + 0.003 * glad, -0.066 + 0.003 * glad, 0.074)), 0.0036);
        put(0.55 * old, 0.0016, seg2(a, vec3(0.0290, -0.080, 0.078), vec3(0.0300, -0.098, 0.066)), 0.0040); // from the corner of the mouth down
        let lift = (md.brow * 200.0).clamp(0.0, 1.0); let across = ss2(0.046, 0.026, a.x);
        for (i, y) in [0.0445f32, 0.0535, 0.0620].into_iter().enumerate() { put((0.75 * old + 0.50 * lift * (i < 2) as i32 as f32) * across, 0.0014, q.y - y - 0.006 * (a.x / 0.045).powi(2) - md.brow * 0.6 - 0.0006 * (q.x * 260.0 + i as f32).sin(), 0.0021) }
        put(0.50 * f.age, 0.0012, seg2(a, vec3(0.0050, 0.0165, 0.096), vec3(0.0064, 0.0290, 0.095)), 0.0019);
        for i in 0..3 { let k = i as f32 - 1.0; put(f.crow * (0.6 + 0.4 * md.squint), 0.0013, seg2(a, vec3(0.0545, -0.0010 - 0.0032 * k, 0.0650), vec3(0.0655, -0.0010 - 0.0085 * k, 0.0480)), 0.0017) }
        s
    }
    pub fn sdf(&self, p: Vec3) -> f32 {
        let f = &self.f; let q = self.own(p); let a = vec3(q.x.abs(), q.y, q.z); let md = *self.mood(q.x); let front = (q.z > 0.0) as i32 as f32;
        let mut d = self.skull(p) / HS; if d > 0.05 { return (d * HS).min(self.neck(p)) }
        let nl = f.nose_len; let nb = -0.040 * nl; // nose base height
        // how much of a smile this half carries: the cheek rides up and the fold beside the nose deepens
        let glad = (md.corner / 0.004).clamp(0.0, 1.2);
        // --- masses
        let by = md.brow * 0.6;
        d = su(d, cone(a, vec3(0.008, 0.0195 + by * 0.4, 0.0905), vec3(0.047, 0.0238 + by, 0.0690), 0.0052 + 0.0066 * f.brow, 0.0066 + 0.0058 * f.brow), 0.010 + 0.004 * f.brow) - 0.0012 * f.brow * bump(q.y - 0.021, 0.010) * bump(a.x - 0.026, 0.022) * front;
        d = su(d, ellipsoid(a, vec3(0.0490 * f.width, -0.0190, 0.0560), vec3(0.0215, 0.0125, 0.0245) * (0.92 + 0.14 * f.bone)), 0.028); // zygoma: wide blend, a tight one leaves a dark line under the cheekbone
        d = su(d, ellipsoid(a, vec3(0.0385 + 0.0015 * glad, -0.0420 + 0.0060 * glad, 0.0600 + 0.0012 * glad), vec3(0.0225, 0.0250 - 0.0035 * glad, 0.0180) * (0.78 + 0.36 * f.cheek + 0.08 * glad)), 0.022); // cheek
        d = ss(d, ellipsoid(a, vec3(0.0950, -0.0560, 0.0660), vec3(0.0275 + 0.0030 * (f.bone - f.cheek), 0.0400, 0.0440)), 0.030); // plane under the cheekbone: wide and shallow, a tight cut leaves a dark crease
        if f.angle > 0.0 { d = su(d, ellipsoid(a, vec3(0.0500 * f.jaw, -0.0720, 0.0160), vec3(0.0110, 0.0170, 0.0190) * (0.55 + 0.50 * f.angle)), 0.018) } // corner of the jaw
        d = su(d, ellipsoid(q, vec3(0.0, -0.0660, 0.0680), vec3(0.0270, 0.0230, 0.0195)), 0.030); // muzzle
        d = su(d, ellipsoid(q, vec3(0.0, -0.1085 - f.chin_y, 0.0745 + f.chin_f), vec3(0.0165 * f.chin, 0.0125, 0.0115)), 0.014); // chin ball
        // --- sockets
        d = ss(d, ellipsoid(a, vec3(0.0325, 0.0005, 0.0975), vec3(0.0225, 0.0125, 0.0215)), 0.014);
        d = ss(d, ellipsoid(a, vec3(0.0150, 0.0010, 0.0930), vec3(0.0065, 0.0100, 0.0130)), 0.010); // inner corner beside the bridge
        // --- nose: its own space, so a broken bridge bends without moving the face
        let b = vec3(q.x - f.bent * bump(q.y + 0.010, 0.013), q.y, q.z); let ab = vec3(b.x.abs(), b.y, b.z);
        let nf = f.nose_f - 0.0035; let tip = vec3(0.0, nb + 0.0075 + f.tip_up, 0.1105 + nf);
        let mid = vec3(0.0, -0.0120 * nl, 0.0985 + nf * 0.6 + f.bridge * 0.0035);
        let mut n = cone(b, vec3(0.0, 0.0140, 0.0865 + f.bridge * 0.003), mid, 0.0075, 0.0080); n = su(n, cone(b, mid, tip, 0.0080, 0.0100), 0.006);
        let root = su(cone(b, vec3(0.0, 0.0120, 0.0770), vec3(0.0, nb + 0.0100, 0.0850), 0.0095, 0.0150 * (0.6 + 0.4 * f.nose_w)), cone(ab, vec3(0.0, 0.0, 0.0850), vec3(0.0095 * f.nose_w, nb + 0.0070, 0.0900), 0.0080, 0.0090), 0.006);
        n = su(n, root, 0.010);
        n = su(n, ellipsoid(b, tip, vec3(0.0110 * (0.6 + 0.4 * f.nose_w), 0.0092, 0.0095)), 0.006);
        n = su(n, ellipsoid(ab, vec3(0.0118 * f.nose_w, nb + 0.0035, 0.0970 + nf * 0.6), vec3(0.0072 * (0.5 + 0.5 * f.nose_w), 0.0075, 0.0100)), 0.0050);
        n = su(n, ellipsoid(b, vec3(0.0, nb + 0.0005 + f.tip_up * 0.5, 0.1020 + nf * 0.8), vec3(0.0042, 0.0045, 0.0085)), 0.004); // columella
        d = su(d, n, 0.0095);
        d = ss(d, ellipsoid(ab, vec3(0.0066 * f.nose_w, nb - 0.0040, 0.1020 + nf * 0.7), vec3(0.0036 * f.nose_w, 0.0058, 0.0058)), 0.0028); // nostril
        d = ss(d, cone(ab, vec3(0.0195 * f.nose_w, nb + 0.0090, 0.0925), vec3(0.0165 * f.nose_w, nb - 0.0030, 0.0895), 0.0012, 0.0012), 0.0075); // alar crease
        // --- mouth
        let mw = f.mouth_w; let my = -0.0700; let l = f.lip; let sm = self.corner(q.x);
        let qm = vec3(a.x, q.y - sm, q.z);
        d = ss(d, cone(q, vec3(0.0, my + 0.0195, 0.0960), vec3(0.0, my + 0.0090, 0.0975), 0.0016, 0.0024), 0.0065); // philtrum
        let ul = |x: f32, r: Vec3, z: f32| ellipsoid(qm, vec3(x, my + 0.0042 * l, z), r);
        let mut u = ul(0.0062, vec3(0.0085 * mw, 0.0044 * l, 0.0062), 0.0905); u = su(u, ellipsoid(qm, vec3(0.0135 * mw, my + 0.0026 * l, 0.0862), vec3(0.0105 * mw, 0.0036 * l, 0.0062)), 0.0045); u = su(u, ellipsoid(qm, vec3(0.0, my + 0.0034 * l, 0.0910), vec3(0.0042, 0.0038 * l, 0.0062)), 0.003);
        d = su(d, u, 0.0045);
        let gap = self.gap(q.x); let qm = vec3(qm.x, qm.y + gap * 0.92, qm.z); let mut lo = ellipsoid(qm, vec3(0.0050, my - 0.0056 * l, 0.0885), vec3(0.0115 * mw, 0.0052 * l, 0.0066)); lo = su(lo, ellipsoid(qm, vec3(0.0130 * mw, my - 0.0038 * l, 0.0855), vec3(0.0095 * mw, 0.0036 * l, 0.0058)), 0.0050);
        d = su(d, lo, 0.0045);
        let line = my + 0.0010 * bump(a.x, 0.0045) - 0.0009 * bump(a.x - 0.010, 0.006) + sm; // cupid's bow
        let arc = 0.0985 - (a.x / 0.024).powi(2) * 0.0125; let inm = (a.x - 0.0235 * mw).max(0.0);
        d = ss(d, (vec3(inm, (q.y - line) * 1.0, (q.z - arc) * 0.35)).length() - 0.0011, 0.0036);
        if f.open > 0.0022 { d = ss(d, (q.y - line).max(line - gap - q.y).max(0.0800 - q.z), 0.0016) } let qm = vec3(a.x, q.y - sm, q.z);
        d = ss(d, sphere(qm, vec3(0.0255 * mw, my, 0.0850), 0.0014 + 0.0010 * md.tuck), 0.0090); // corners
        if md.tuck > 0.0 { d -= 0.0009 * md.tuck * bump(seg2(qm, vec3(0.0315 * mw, my + 0.004, 0.078), vec3(0.0310 * mw, my - 0.009, 0.077)), 0.0062) } // small pillow beside a pressed corner
        d = ss(d, ellipsoid(q, vec3(0.0, my - 0.0190, 0.0975), vec3(0.0150, 0.0040, 0.0085)), 0.010); // mentolabial fold
        d += self.lines(q, true);
        if f.age > 0.05 { d += 0.0010 * f.age * bump(seg2(a, vec3(0.0180, -0.0125, 0.086), vec3(0.0400, -0.0185, 0.075)), 0.0030) } // tear trough
        if f.bags > 0.0 { d -= 0.0014 * f.bags * bump(q.y + 0.0128 + 0.0025 * ((a.x - EX) / 0.012).powi(2), 0.0036) * bump(a.x - 0.0315, 0.0120) * front } // bags
        // --- lids: a shell over the eyeball with an almond opening
        let e = vec3(EX, 0.0, EF); let (u, v) = self.eye_uv(a); let (up, dn) = (self.lid_up(u, q.x), self.lid_lo(u, q.x)); let de = a - e; let ahead = (de.z > 0.0) as i32 as f32;
        let rl = ER + 0.0026 + 0.0010 * ss2(0.0, 0.004, v); let lid = de.length() - rl;
        d = su(d, lid.max(-de.z - 0.002), 0.0075);
        d += 0.0026 * (1.0 - 0.6 * f.hood) * bump(v - up - 0.0048 - 0.0012 * u, 0.0014) * ss2(0.95, 0.35, u.abs()) * ahead; // crease
        if f.hood > 0.0 { d = su(d, ellipsoid(a, vec3(EX + 0.0075, 0.0120, EF + 0.0153), vec3(0.0150, 0.0040, 0.0048) * (0.55 + 0.45 * f.hood)), 0.0100) } // skin that hangs over the outer half
        d -= 0.0011 * md.squint * bump(v - dn + 0.0028, 0.0022) * ss2(1.10, 0.60, u.abs()) * ahead; // roll under the lower lid
        let hole = ((v - up).max(dn - v)) * 0.85; let hole = hole.max((u.abs() - 1.02) * 0.017); d = ss(d, hole.max(-de.z - 0.004), 0.0012);
        // --- ears
        let ang = 0.42 + f.ear_out; let b = (a - vec3(0.0715 * f.width, -0.010, -0.010)) / f.ear; let (s, c) = ang.sin_cos(); let b = vec3(b.x * c + b.z * s, b.y, -b.x * s + b.z * c); let b = vec3(b.x, b.y, b.z + b.y * -0.22);
        let mut ear = ellipsoid(b, vec3(0.0055, 0.003, -0.012), vec3(0.0075, 0.0300, 0.0185)); ear = su(ear, ellipsoid(b, vec3(0.0035, -0.0255, -0.004), vec3(0.0055, 0.0085, 0.0075)), 0.006);
        ear = ss(ear, ellipsoid(b, vec3(0.0125, 0.0055, -0.0105), vec3(0.0090, 0.0215, 0.0125)), 0.0025);
        ear = su(ear, cone(b, vec3(0.0058, 0.015, -0.0125), vec3(0.0058, -0.012, -0.0175), 0.0026, 0.0026), 0.003); // antihelix
        ear = ss(ear, sphere(b, vec3(0.0110, -0.003, -0.007), 0.0066), 0.004);
        ear = su(ear, ellipsoid(b, vec3(0.0045, -0.003, 0.0035), vec3(0.0042, 0.0060, 0.0035)), 0.003); // tragus
        d = su(d, ear * f.ear, 0.006); d = su(d, ellipsoid(a, vec3(0.0715 * f.width, -0.0240, -0.0130), vec3(0.0070, 0.0100, 0.0100)), 0.006); // closes the pinhole between lobe and jaw
        for m in &f.marks { let k = bump(seg_xy(q, m.a, m.b), m.w); if k > 0.01 { d += m.deep * k } }
        su(d * HS, self.neck(p), 0.016)
    }
    fn lip_mask(&self, q: Vec3) -> f32 {
        let f = &self.f; let my = -0.0700; let a = q.x.abs(); let k = (a / (0.0245 * f.mouth_w)).min(1.0); let sm = self.corner(q.x);
        let up = my + sm + 0.0083 * f.lip * (1.0 - k.powf(1.8)) - 0.0012 * bump(a, 0.0032); let lo = my + sm - self.gap(q.x) * 0.92 - 0.0108 * f.lip * (1.0 - k.powf(2.2));
        if q.z < 0.07 { return 1.0 } ((q.y - up).max(lo - q.y)).max((a - 0.0250 * f.mouth_w) * 0.5)
    }
    /// Distance across the brow in units of its half width, and the place along it 0..1.
    fn on_brow(&self, q: Vec3) -> (f32, f32) {
        let l = self.brow_line(if q.x < 0.0 { -1.0 } else { 1.0 }); let a = vec2(q.x, q.y); let mut best = (f32::MAX, 0.0);
        for i in 0..4 { let (b, c) = (l[i].truncate(), l[i + 1].truncate()); let r = c - b; let t = ((a - b).dot(r) / r.length_squared()).clamp(0.0, 1.0); let d = (a - b - r * t).length(); if d < best.0 { best = (d, (i as f32 + t) / 4.0) } }
        (best.0 / (0.0040 * self.f.brow_w.max(0.6) * lerp(1.15, 0.70, best.1)), best.1)
    }
    /// Where a beard would grow, 0..1.
    pub fn beard_area(&self, q: Vec3) -> f32 {
        let a = q.x.abs(); let jaw = ss2(-0.036, -0.060, q.y + 0.18 * (a - 0.03).max(0.0)) * ss2(-0.012, 0.012, q.z) * ss2(1.500 - EYE_Y, 1.555 - EYE_Y, q.y);
        (jaw + 0.8 * bump(q.y + 0.054, 0.006) * ss2(0.032, 0.014, a) * ss2(0.060, 0.074, q.z)).min(1.0)
    }
    /// Colour of the skin at `p` (sRGB, 0..1), soft enough for vertex colours: paler forehead, blood in cheeks, nose and ears, deeper colour in the folds, lids, shade under the jaw, roots of hair and brows, scars.
    pub fn tone(&self, p: Vec3, n: Vec3) -> Vec3 {
        let f = &self.f; let q = self.own(p); let a = vec3(q.x.abs(), q.y, q.z); let g = |c: Vec3, r: Vec3| (-((a - c) / r).length_squared()).exp(); let front = ss2(0.02, 0.06, q.z);
        let (skin, blush, hair) = (v3(f.skin), v3(f.blush), v3(f.hair)); let mut c = skin;
        c *= Vec3::ONE.lerp(vec3(1.05, 1.045, 1.00), ss2(0.024, 0.046, q.y) * front);
        let warm = g(vec3(0.0430, -0.0250, 0.0720), vec3(0.0200, 0.0150, 0.0300)) * 0.62 + g(vec3(0.0, -0.0300, 0.1100), vec3(0.0140, 0.0135, 0.0200)) * 0.68 + g(vec3(0.0800, -0.0080, -0.0180), Vec3::splat(0.028)) * 0.80 + g(vec3(0.0, -0.1120, 0.0800), vec3(0.0150, 0.0110, 0.0200)) * 0.22;
        c = c.lerp(blush, warm.min(0.9));
        let deep = blush * vec3(0.62, 0.52, 0.50); // blood and shade together: folds go to this, not to grey
        c = c.lerp(deep.lerp(skin, 0.35), 0.40 * g(vec3(EX, 0.0060, 0.0800), vec3(0.0170, 0.0090, 0.0200)) + 0.16 * g(vec3(0.0270, -0.0130, 0.0850), vec3(0.0110, 0.0040, 0.0200)));
        let (x, r) = (n.any_orthonormal_vector(), 0.0050); let y = n.cross(x); let lap = (self.sdf(p + x * r) + self.sdf(p - x * r) + self.sdf(p + y * r) + self.sdf(p - y * r) - 4.0 * self.sdf(p)) * 0.25 / r - 0.03;
        c = if lap < 0.0 { c.lerp(deep, (-lap * 2.4).min(0.55)) } else { c * (1.0 + (lap * 0.45).min(0.07)) };
        c = c.lerp(deep, 0.55 * self.lines(q, false).min(1.0));
        if let Some((sc, k)) = f.stubble { c = c.lerp(v3(sc), self.beard_area(q) * k) }
        c = c.lerp(c * 0.45 + hair * 0.30, 0.34 * bump(self.on_brow(q).0, 1.1) * front);
        if let Some((l, k)) = f.roots { c = c.lerp(hair * 0.72, k * ss2(-0.0120, 0.0040, q.y - super::hair::Line(l).at(q))) }
        if n.y < -0.4 { c *= 0.90 }
        let under = smoothstep(-0.112, -0.135, q.y) * smoothstep(-0.215, -0.150, q.y) * smoothstep(-0.045, 0.030, q.z); c = c.lerp(c.lerp(blush, 0.35) * 0.70, under * 0.62); // soft shadow under the jaw
        for m in &f.marks { c = c.lerp(v3(m.col), m.k * bump(seg_xy(q, m.a, m.b), m.w * 1.15)) }
        c.clamp(Vec3::ZERO, Vec3::ONE)
    }
    /// Colour inside the lips: the upper one in shade, dark where they meet.
    fn lip_tone(&self, q: Vec3) -> Vec3 { let e = q.y + 0.0700 - self.corner(q.x); let gap = self.gap(q.x); if gap > 0.0008 && e < 0.0002 && e > -gap { return vec3(0.17, 0.07, 0.06) } let e = if e < 0.0 { e + gap } else { e }; v3(self.f.lips) * if e.abs() < 0.0012 { 0.52 } else if e > 0.0005 { 0.84 } else { 1.0 } }
    /// The whole paint of the head for the baker (sRGB 0..1 and how much of it covers): [`Head::tone`] with lips, single brow hairs, stubble, freckles, and the first hairs of the hairline.
    pub fn fine_paint(&self, p: Vec3, n: Vec3) -> (Vec3, f32) {
        let f = &self.f; let q = self.own(p); let front = ss2(0.02, 0.06, q.z); let hair = v3(f.hair); let mut c = self.tone(p, n);
        let m = self.lip_mask(q); let lip = ss2(0.0006, -0.0006, m); if lip > 0.0 { let e = q.y + 0.0700 - self.corner(q.x); let crack = noise3(vec3(q.x * 1500.0, q.y * 160.0, 3.0), 41); c = c.lerp(self.lip_tone(q) * lerp(0.90, 1.06, crack) * lerp(1.0, 1.10, bump(e + 0.0055, 0.0020)), lip) }
        // brow: short hairs, upright at the nose, lying down towards the temple
        let (e, t) = self.on_brow(q); if e < 1.9 && front > 0.5 { let s = if q.x < 0.0 { -1.0 } else { 1.0 }; let r = Vec2::from_angle(-lerp(1.15, -0.35, t)).rotate(vec2(q.x * s, q.y)); let h = noise3(vec3(r.y * 900.0, r.x * 75.0, 5.0 * s), 83);
            let k = ss2(0.34, 0.60, h - 0.42 * ss2(0.35, 1.5, e) - 0.10 * t) * ss2(1.8, 1.0, e); c = c.lerp(hair * 0.75, 0.85 * k) }
        // freckles: two sizes, thick over the nose and the cheeks, none under the jaw
        if f.freckles { let w = (bump((vec3(q.x.abs(), q.y, q.z) - vec3(0.026, -0.020, 0.088)).length(), 0.024) + 0.35 * bump(q.y - 0.040, 0.016) * front).min(1.0);
            for (z, seed, k) in [(330.0f32, 5u32, 0.55f32), (210.0, 17, 0.42)] { let o = worley2(vec2(q.x, q.y) * z, seed); let s = if o.2 < 0.75 * w { ss2(0.40, 0.18, o.0) * (0.5 + 0.8 * o.2) } else { 0.0 }; c = c.lerp(v3(f.blush) * vec3(0.72, 0.60, 0.52), k * s) } }
        // stubble: dots, denser along the jaw
        if let Some((sc, k)) = f.stubble { let b = self.beard_area(q); let h = noise3(p * 950.0, 81); c = c.lerp(v3(sc) * 0.75, 1.1 * k * b * ss2(0.52, 0.70, h)) }
        // first hairs in front of the hairline
        if let Some((l, k)) = f.roots { let e = q.y - super::hair::Line(l).at(q); let a = q.x.atan2(q.z); let h = noise3(vec3(a * 95.0, e * 34.0, 7.0), 37); c = c.lerp(hair * 0.8, k * ss2(0.40, 0.62, h + 0.30 * ss2(-0.012, 0.004, e)) * ss2(-0.015, -0.004, e)) }
        (c.clamp(Vec3::ZERO, Vec3::ONE), 1.0)
    }
    /// Painted skin mesh (head + neck down to `cut_y`), reduced to `tris`.
    pub fn mesh(&self, cut_y: f32, tris: usize) -> MeshData {
        let g = |p: Vec3| si(self.sdf(p), cut_y - p.y, 0.004);
        let m = nets(vec3(-0.112, cut_y - 0.01, -0.145), vec3(0.112, 1.860, 0.125), 0.0027, 0.0016, &g);
        let imp = |p: Vec3| { let q = self.own(p); let a = vec3(q.x.abs(), q.y, q.z); let eye = bump((a - vec3(EX, 0.0, 0.082)).length(), 0.022); let mo = bump((q - vec3(0.0, -0.070, 0.090)).length(), 0.026); let no = bump((q - vec3(0.0, -0.034, 0.102)).length(), 0.020); let ear = bump((a - vec3(0.075, -0.01, -0.015)).length(), 0.03); 0.16 + 0.34 * eye.max(mo).max(no) + 0.10 * ear - 0.05 * (q.z < -0.03) as i32 as f32 };
        let m = reduce(&m, tris, &imp); let f = &self.f;
        // crisp vermilion border, everything else painted softly
        let lz = |p: Vec3| self.lip_mask(self.own(p));
        let m = paint_zones(m, Mat::Skin, f.skin, &[zone(Mat::Skin, f.lips, lz)]);
        m.map(|v| { let q = self.own(v.p()); let c = if self.lip_mask(q) <= 1e-5 { self.lip_tone(q) } else { self.tone(v.p(), v.n()) }; v.col[..3].copy_from_slice(&rgb_of(c)); })
    }
    /// Eyeballs, highlights, wet edge, lashes and brows. Parts are named "eye", "lid" and "brow".
    pub fn features(&self, kit: &mut Kit) {
        for s in [1.0f32, -1.0] {
            kit.bone(self.eyeball(s), J::Head, 6.0, 2); kit.tag("eye");
            let (wet, rims, lash) = self.lids(s); kit.bone(wet, J::Head, 1.0, 0); kit.tag("eye"); kit.bone(rims, J::Head, 1.5, 0); kit.tag("lid"); kit.bone(lash, J::Head, 2.0, 1); kit.tag("lash");
            kit.bone(self.brow_hair(s), J::Head, 2.5, 2); kit.tag("brow");
        }
        if self.f.open > 0.0022 { kit.bone(self.teeth(), J::Head, 1.0, 1); kit.tag("teeth") }
        for p in &mut kit.parts { if p.name == "eye" { let m = &mut p.m; m.idx = m.idx.chunks_exact(3).filter(|t| t.iter().map(|&i| m.verts[i as usize].n().z).sum::<f32>() < 1.0).flatten().copied().collect(); } } // the back of the eyeballs
    }
    /// White, iris and pupil as rings with hard colour steps, and two catch-lights on the same side of both eyes.
    fn eyeball(&self, s: f32) -> MeshData {
        let iris = self.f.iris; let c = Self::world(vec3(EX * s, 0.0, EF)); let mut m = MeshData::new();
        let white = rgb(0xE6DCD2); let red = [201, 138, 122]; let dark = mul_rgb(iris, 0.24);
        let ang = |r: f32| (r / ER).asin(); let bands: [(f32, f32, Rgb, Rgb); 4] = [(0.0, ang(0.0031), rgb(0x0B0A0C), rgb(0x0B0A0C)), (ang(0.0031), ang(IRIS * 0.82), mul_rgb(iris, 0.80), mix_rgb(iris, [255, 240, 210], 0.24)), (ang(IRIS * 0.82), ang(IRIS), mul_rgb(iris, 0.70), dark), (ang(IRIS), 1.45, mix_rgb(white, dark, 0.30), white)];
        let gaze = Quat::from_rotation_y(0.035 * s); let sg = 20u32;
        for (bi, (a0, a1, c0, c1)) in bands.iter().enumerate() {
            let st: Vec<f32> = if bi == 3 { vec![0.0, 0.12, 0.5, 1.0] } else { vec![0.0, 1.0] }; let base = m.verts.len() as u32;
            for t in &st { let a = lerp(*a0, *a1, *t); let col = mix_rgb(*c0, *c1, if bi == 3 { (*t * 8.0f32).min(1.0) } else { *t }); for i in 0..=sg { let b = i as f32 / sg as f32 * std::f32::consts::TAU; let d = vec3(a.sin() * b.cos(), a.sin() * b.sin(), -a.cos()); let mut v = Vertex::new(c + gaze * d * (ER * HS), gaze * d, Vec2::ZERO);
                let col = if bi == 3 { mix_rgb(col, red, 0.42 * ss2(0.0095, 0.0153, d.x.abs() * ER)) } else { col }; // blood towards both corners
                let sh = 1.0 - 0.50 * ss2(0.0005, 0.0088, d.y * ER); let lower = if bi == 1 { 1.0 + 0.55 * (-b.sin()).max(0.0) } else { 1.0 }; let q = mul_rgb(col, sh * lower); v.col = [q[0], q[1], q[2], 255]; v.mat = Mat::Plastic as u8; m.verts.push(v) } }
            let w = sg + 1; for j in 0..st.len() as u32 - 1 { for i in 0..sg { let q = base + j * w + i; m.idx.extend([q, q + w, q + 1, q + 1, q + w, q + w + 1]); } } }
        for (dx, dy, r, k) in [(-0.0029f32, 0.0033f32, 0.00175f32, 26u8), (0.0026, -0.0028, 0.0008, 8)] {
            let d = vec3(dx, dy, -(ER * ER - dx * dx - dy * dy).sqrt()).normalize(); let o = c + d * (ER + 0.0004) * HS; let x = d.cross(Vec3::Y).normalize(); let y = x.cross(d); let b = m.verts.len() as u32;
            for i in 0..8 { let a = i as f32 / 8.0 * std::f32::consts::TAU; let mut v = Vertex::new(o + (x * a.cos() + y * a.sin()) * r, d, Vec2::ZERO); v.col = [255, 252, 244, 255]; v.mat = Mat::Flat as u8; v.emis = k; m.verts.push(v) }
            for i in 1..7u32 { m.idx.extend([b, b + i, b + i + 1]) } }
        orient(m, c)
    }
    /// Upper teeth: one curved band behind the lips, darker towards the corners of the mouth.
    fn teeth(&self) -> MeshData {
        let mut m = MeshData::new(); const N: u32 = 10; let w = 0.0195 * self.f.mouth_w;
        for i in 0..=N { let x = lerp(-w, w, i as f32 / N as f32); let line = -0.0700 + self.corner(x); let z = 0.0890 - (x / 0.024).powi(2) * 0.0110; let n = vec3(x * 18.0, 0.0, -1.0).normalize(); let k = lerp(0.92, 0.45, (x / w).abs().powi(2));
            for y in [line + 0.0012, line - (self.gap(x) * 0.72).max(0.0004)] { let mut v = Vertex::new(Self::world(vec3(x, y, z)), n, Vec2::ZERO); let c = mul_rgb(rgb(0xEFE6D8), if y > line { k * 0.72 } else { k }); v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Plastic as u8; m.verts.push(v) } }
        for i in 0..N { let a = i * 2; m.idx.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]) } orient(m, Self::world(vec3(0.0, -0.07, 0.0)))
    }
    /// Wet edge of the lower lid with the pink inner corner; thick skin rims of both lids; upper lash line.
    fn lids(&self, s: f32) -> (MeshData, MeshData, MeshData) {
        let f = &self.f; let c = Self::world(vec3(EX * s, 0.0, EF));
        let on = |u: f32, v: f32, r: f32| { let x = EX + u * EW * f.eye_w; let y = v + u * (0.0012 + f.eye_tilt); let dx = x - EX; let z = (r * r - dx * dx - y * y).max(1e-6).sqrt(); Self::world(vec3(x * s, y, EF + z)) }; let out = |p: Vec3| (p - c).normalize_or(Vec3::NEG_Z);
        let row = |n: usize, a: f32, b: f32, h: &dyn Fn(f32) -> Vec3| -> Vec<Vec3> { (0..n).map(|i| h(lerp(a, b, i as f32 / (n - 1) as f32))).collect() };
        let mut wet = set_paint(lock(&row(8, -0.90, 0.92, &|u| on(u, self.lid_lo(u, s) + 0.0004, ER + 0.0007)), &[0.0004, 0.0008, 0.0008, 0.0004], 0.8, out, 3), Mat::Plastic, mix_rgb(f.skin, [240, 196, 184], 0.55));
        wet.append(&set_paint(lock(&[on(-1.03, 0.0001, ER + 0.0004), on(-0.93, -0.0002, ER + 0.0008), on(-0.80, -0.0006, ER + 0.0002)], &[0.0006, 0.0013, 0.0004], 0.8, out, 4), Mat::Plastic, mix_rgb(f.blush, [205, 112, 104], 0.6)));
        let edge = mix_rgb(mul_rgb(f.skin, 0.88), f.blush, 0.45);
        let mut rims = lock(&row(9, -0.98, 1.03, &|u| on(u, self.lid_lo(u.min(1.0), s) - 0.0007, ER + 0.0024)), &[0.0005, 0.0011, 0.0012, 0.0011, 0.0005], 0.9, out, 3);
        rims.append(&lock(&row(9, -0.98, 1.06, &|u| on(u, self.lid_up(u.min(1.0), s) + 0.0008, ER + 0.0033)), &[0.0005, 0.0011, 0.0013, 0.0013, 0.0006], 0.9, out, 3));
        let up = row(11, -0.98, 1.08, &|u| on(u, self.lid_up(u.clamp(-1.0, 1.0), s) - 0.0003 + 0.0010 * f.lash * ss2(0.7, 1.08, u), ER + 0.0039));
        let k = 0.50 + 0.75 * f.lash; let lash = lock(&up, &[0.0004, 0.0008 * k, 0.0011 * k, 0.0015 * k, 0.0005], 0.75, out, 4);
        (wet, set_paint(rims, Mat::Skin, edge), set_paint(lash, Mat::Hair, mix_rgb(mul_rgb(f.hair, 0.35), rgb(0x1A110E), 0.6)))
    }
    /// Brow: slim clumps in two staggered rows along the ridge, upright at the nose and lying down outwards; their roots start in the skin, so nothing ends in a blunt edge. A scar across the brow leaves its gap.
    fn brow_hair(&self, s: f32) -> MeshData {
        const CLUMPS: usize = 14; let f = &self.f; let hd = |p: Vec3| self.sdf(p); let pts = self.brow_line(s).map(|p| vec3(p.x.abs(), p.y, 0.0));
        let cp = curve(&pts, CLUMPS + 1); let bw = 0.0034 * f.brow_w; let mut br = MeshData::new();
        for i in 0..CLUMPS { let t = i as f32 / (CLUMPS - 1) as f32; let n = i as f32; let tan = (cp[i + 1] - cp[i.saturating_sub(1)]).normalize_or(Vec3::X); let dir = (tan + Vec3::Y * (0.60 - 0.76 * t + 0.09 * (n * 2.4).sin())).normalize_or(tan); let l = 0.0120 + 0.0030 * t + 0.0016 * (n * 4.1).cos();
            if f.marks.iter().any(|m| m.k > 0.5 && seg_xy(vec3(cp[i].x * s, cp[i].y, 0.0), m.a, m.b) < m.w + 0.0012) { continue }
            let w = bw * (0.90 - 0.50 * t) * smoothstep(-2.5, 2.0, n); let row = if i % 2 == 0 { 0.24 } else { -0.24 }; let a = cp[i] - dir * l * 0.38 + Vec3::Y * (row * w - 0.0004);
            let q: Vec<Vec3> = [0.0f32, 0.45, 1.0].iter().map(|u| { let c = a + dir * l * *u; let o = Self::world(vec3(c.x * s, c.y, 0.15)); cast(&hd, o, Vec3::Z, 0.15, 0.0).unwrap_or(o) + vec3(0.0, 0.0, 0.0010 - 0.0032 * u * (1.35 - u)) }).collect();
            let m = lock(&q, &[w * 0.30, w, w * 0.04], 0.36, |p| grad(&hd, p, 0.004).normalize_or(Vec3::NEG_Z), 3); let shade = 0.90 + 0.16 * (n * 3.3).sin();
            br.append(&set_paint(m, Mat::Hair, mul_rgb(mix_rgb(f.hair, f.skin, 0.10), shade))); }
        br.map(|v| { v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3] })
    }
}
fn v3(c: Rgb) -> Vec3 { vec3(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0 }
fn rgb_of(c: Vec3) -> Rgb { [c.x, c.y, c.z].map(|x| (x * 255.0 + 0.5) as u8) }
pub fn orient(mut m: MeshData, c: Vec3) -> MeshData { for t in m.idx.chunks_mut(3) { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (p[1] - p[0]).cross(p[2] - p[0]).dot(p[0] - c) < 0.0 { t.swap(1, 2) } } m }
fn seg2(p: Vec3, a: Vec3, b: Vec3) -> f32 { let ab = b - a; let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0); (p - a - ab * t).length() }
/// Distance to a mark seen from the front: its depth counts for little, so a mark need not lie exactly on the skin, but it does not go through to the back of the head.
fn seg_xy(p: Vec3, a: Vec3, b: Vec3) -> f32 { let k = vec3(1.0, 1.0, 0.12); seg2(p * k, a * k, b * k) }
/// smoothstep; a > b gives a falling edge
pub fn ss2(a: f32, b: f32, x: f32) -> f32 { smoothstep(a, b, x) }
