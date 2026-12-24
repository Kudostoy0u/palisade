//! Head sculpt: skull and face planes, lids around real eyeballs, nose with nostrils, lips, ears, neck; brows, lashes, beards.
use super::rig::*;
use super::sculpt::*;
use pal_core::math::sdf::{sphere, *};
use pal_core::math::{lerp, smoothstep};
use pal_core::mesh::*;
use pal_core::skeleton::J;
use pal_core::*;

/// Eye level; face space is (x right, y up from here, forward = -z).
pub const EYE_Y: f32 = 1.692;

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
}
impl Default for Face { fn default() -> Self { Face { width: 1.0, jaw: 1.0, chin: 1.0, chin_f: 0.0, chin_y: 0.0, cheek: 0.4, bone: 0.5, brow: 0.5, nose_w: 1.0, nose_len: 1.0, nose_f: 0.0, bridge: 0.0, lip: 1.0, mouth_w: 1.0, smile: 0.001, eye_open: 1.0, eye_tilt: 0.0, eye_w: 1.0, age: 0.3, neck: 1.0, skin: rgb(0xD9A47E), lips: rgb(0xB9705F), blush: rgb(0xCB7A5E), iris: rgb(0x5B7F8F), hair: rgb(0x3A2A20), brow_w: 1.0, brow_tilt: 0.0, lash: 0.5, stubble: None, freckles: false } } }

/// Head scale about the top of the neck. Heroic proportions want it close to life size.
pub const HS: f32 = 1.015;
const PIV: Vec3 = Vec3::new(0.0, 1.585, 0.01);
const EX: f32 = 0.0325;
const EF: f32 = 0.0660;
const ER: f32 = 0.0152;

pub struct Head { pub f: Face, w: Prof<4> }
impl Head {
    pub fn new(f: Face) -> Self {
        let (jw, ch, k) = (f.jaw, f.chin, f.width); let cy = f.chin_y;
        // y, [half width, front, back, exponent] - the big planes of the head
        let w = Prof::new(&[
            (-0.127 - cy, [0.012 * ch, 0.066 + f.chin_f, -0.050, 2.0]),
            (-0.118 - cy, [0.027 * ch, 0.081 + f.chin_f, -0.034, 2.2]),
            (-0.103 - cy * 0.8, [0.040 * ch * 0.6 + 0.040 * jw * 0.4, 0.083 + f.chin_f, -0.018, 2.25]),
            (-0.085, [0.0535 * jw, 0.080 + f.chin_f * 0.6, 0.000, 2.45]),
            (-0.062, [0.0620 * jw * 0.8 + 0.0610 * k * 0.2, 0.084, 0.030, 2.40]),
            (-0.040, [0.0660 * jw * 0.4 + 0.0660 * k * 0.6, 0.0845, 0.060, 2.35]),
            (-0.015, [0.0700 * k, 0.0850, 0.082, 2.2]),
            (0.010, [0.0720 * k, 0.0860, 0.095, 2.3]),
            (0.030, [0.0745 * k, 0.0900, 0.101, 2.55]),
            (0.055, [0.0765 * k, 0.0895, 0.102, 2.40]),
            (0.080, [0.0720 * k, 0.0790, 0.096, 2.15]),
            (0.102, [0.0580 * k, 0.0590, 0.078, 2.05]),
            (0.118, [0.0370 * k, 0.0340, 0.050, 2.0]),
            (0.126, [0.0120, 0.0100, 0.016, 2.0]),
        ]);
        Head { f, w }
    }
    pub fn local(p: Vec3) -> Vec3 { let p = (p - PIV) / HS + PIV; vec3(p.x, p.y - EYE_Y, -p.z) }
    pub fn world(q: Vec3) -> Vec3 { (vec3(q.x, q.y + EYE_Y, -q.z) - PIV) * HS + PIV }
    fn eye_uv(&self, a: Vec3) -> (f32, f32) { let hw = 0.0172 * self.f.eye_w; let u = (a.x - EX) / hw; (u, a.y - u * (0.0012 + self.f.eye_tilt)) }
    fn lid_up(&self, u: f32) -> f32 { let o = self.f.eye_open; let t = (1.0 - (u + 0.12 * (1.0 - u * u)).abs().powf(2.3)).max(0.0); 0.0080 * o * t }
    fn lid_lo(&self, u: f32) -> f32 { let o = self.f.eye_open; let t = (1.0 - (u - 0.16 * (1.0 - u * u)).abs().powf(2.1)).max(0.0); -0.0056 * (0.6 + 0.4 * o) * t }
    /// Skull + jaw planes only: used as the base for hair, hats and beards.
    pub fn skull(&self, p: Vec3) -> f32 {
        let q = Self::local(p); let [a, fr, bk, n] = self.w.at(q.y); let half = (fr + bk) * 0.5; let c = (fr - bk) * 0.5;
        let side = super_ell(q.x, q.z - c, a, half, half, n); let (lo, hi) = (self.w.lo() + 0.004, self.w.hi() - 0.003);
        let cap = (q.y - hi).max(lo - q.y); let d = si(side, cap, 0.012);
        su(d, ellipsoid(q, vec3(0.0, 0.034, -0.008), vec3(0.0745 * self.f.width, 0.0920, 0.0965)), 0.012) * HS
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
    pub fn sdf(&self, p: Vec3) -> f32 {
        let f = &self.f; let q = Self::local(p); let a = vec3(q.x.abs(), q.y, q.z);
        let mut d = self.skull(p) / HS; if d > 0.05 { return (d * HS).min(self.neck(p)) }
        let nl = f.nose_len; let nb = -0.040 * nl; // nose base height
        // --- masses
        d = su(d, cone(a, vec3(0.008, 0.0185, 0.0905), vec3(0.047, 0.0235, 0.0690), 0.0052 + 0.0066 * f.brow, 0.0066 + 0.0058 * f.brow), 0.010 + 0.004 * f.brow) - 0.0012 * f.brow * bump(q.y - 0.021, 0.010) * bump(a.x - 0.026, 0.022) * (q.z > 0.0) as i32 as f32;
        d = su(d, ellipsoid(a, vec3(0.0490 * f.width, -0.0190, 0.0560), vec3(0.0215, 0.0125, 0.0245) * (0.97 + 0.07 * f.bone)), 0.028); // zygoma: wide blend, a tight one leaves a dark line under the cheekbone
        d = su(d, ellipsoid(a, vec3(0.0385, -0.0420, 0.0600), vec3(0.0225, 0.0250, 0.0180) * (0.80 + 0.32 * f.cheek)), 0.022); // cheek
        d = ss(d, ellipsoid(a, vec3(0.0950, -0.0560, 0.0660), vec3(0.0275, 0.0400, 0.0440)), 0.030); // plane under the cheekbone: wide and shallow, a tight cut leaves a dark crease
        d = su(d, ellipsoid(q, vec3(0.0, -0.0660, 0.0690), vec3(0.0270, 0.0230, 0.0195)), 0.020); // muzzle
        d = su(d, ellipsoid(q, vec3(0.0, -0.1085 - f.chin_y, 0.0745 + f.chin_f), vec3(0.0165 * f.chin, 0.0125, 0.0115)), 0.014); // chin ball
        // --- sockets
        d = ss(d, ellipsoid(a, vec3(0.0325, 0.0005, 0.0975), vec3(0.0225, 0.0125, 0.0215)), 0.014);
        d = ss(d, ellipsoid(a, vec3(0.0150, 0.0010, 0.0930), vec3(0.0065, 0.0100, 0.0130)), 0.010); // inner corner beside the bridge
        // --- nose
        let nf = f.nose_f - 0.0035; let tip = vec3(0.0, nb + 0.0075, 0.1105 + nf);
        let mid = vec3(0.0, -0.0120 * nl, 0.0985 + nf * 0.6 + f.bridge * 0.0035);
        let mut n = cone(q, vec3(0.0, 0.0140, 0.0865 + f.bridge * 0.003), mid, 0.0075, 0.0080); n = su(n, cone(q, mid, tip, 0.0080, 0.0100), 0.006);
        let root = su(cone(q, vec3(0.0, 0.0120, 0.0770), vec3(0.0, nb + 0.0100, 0.0850), 0.0095, 0.0150 * (0.6 + 0.4 * f.nose_w)), cone(a, vec3(0.0, 0.0, 0.0850), vec3(0.0095 * f.nose_w, nb + 0.0070, 0.0900), 0.0080, 0.0090), 0.006);
        n = su(n, root, 0.010);
        n = su(n, ellipsoid(q, tip, vec3(0.0110 * (0.6 + 0.4 * f.nose_w), 0.0092, 0.0095)), 0.006);
        n = su(n, ellipsoid(a, vec3(0.0118 * f.nose_w, nb + 0.0035, 0.0970 + nf * 0.6), vec3(0.0072 * (0.5 + 0.5 * f.nose_w), 0.0075, 0.0100)), 0.0050);
        n = su(n, ellipsoid(q, vec3(0.0, nb + 0.0005, 0.1020 + nf * 0.8), vec3(0.0042, 0.0045, 0.0085)), 0.004); // columella
        d = su(d, n, 0.0095);
        d = ss(d, ellipsoid(a, vec3(0.0066 * f.nose_w, nb - 0.0040, 0.1020 + nf * 0.7), vec3(0.0036 * f.nose_w, 0.0058, 0.0058)), 0.0028); // nostril
        d = ss(d, cone(a, vec3(0.0195 * f.nose_w, nb + 0.0090, 0.0925), vec3(0.0165 * f.nose_w, nb - 0.0030, 0.0895), 0.0012, 0.0012), 0.0075); // alar crease
        // --- mouth
        let mw = f.mouth_w; let my = -0.0700; let l = f.lip; let sm = f.smile * (a.x / 0.024).powi(2).min(1.6);
        let qm = vec3(a.x, q.y - sm, q.z);
        d = ss(d, cone(q, vec3(0.0, my + 0.0195, 0.0960), vec3(0.0, my + 0.0090, 0.0975), 0.0016, 0.0024), 0.0065); // philtrum
        let ul = |x: f32, r: Vec3, z: f32| ellipsoid(qm, vec3(x, my + 0.0042 * l, z), r);
        let mut u = ul(0.0062, vec3(0.0085 * mw, 0.0044 * l, 0.0062), 0.0905); u = su(u, ellipsoid(qm, vec3(0.0135 * mw, my + 0.0026 * l, 0.0862), vec3(0.0105 * mw, 0.0036 * l, 0.0062)), 0.0045); u = su(u, ellipsoid(qm, vec3(0.0, my + 0.0034 * l, 0.0910), vec3(0.0042, 0.0038 * l, 0.0062)), 0.003);
        d = su(d, u, 0.0045);
        let mut lo = ellipsoid(qm, vec3(0.0050, my - 0.0056 * l, 0.0885), vec3(0.0115 * mw, 0.0052 * l, 0.0066)); lo = su(lo, ellipsoid(qm, vec3(0.0130 * mw, my - 0.0038 * l, 0.0855), vec3(0.0095 * mw, 0.0036 * l, 0.0058)), 0.0050);
        d = su(d, lo, 0.0045);
        let line = my + 0.0010 * bump(a.x, 0.0045) - 0.0009 * bump(a.x - 0.010, 0.006) + sm; // cupid's bow
        let arc = 0.0985 - (a.x / 0.024).powi(2) * 0.0125; let inm = (a.x - 0.0235 * mw).max(0.0);
        d = ss(d, (vec3(inm, (q.y - line) * 1.0, (q.z - arc) * 0.35)).length() - 0.0011, 0.0036);
        d = ss(d, sphere(qm, vec3(0.0255 * mw, my, 0.0850), 0.0016), 0.0075); // corners
        d = ss(d, ellipsoid(q, vec3(0.0, my - 0.0190, 0.0975), vec3(0.0150, 0.0040, 0.0085)), 0.010); // mentolabial fold
        // --- age
        if f.age > 0.05 { let g = f.age;
            d += 0.0019 * g * bump(seg2(a, vec3(0.0185, -0.038, 0.090), vec3(0.0325, -0.070, 0.074)), 0.0034); // nasolabial
            d += 0.0010 * g * bump(seg2(a, vec3(0.0180, -0.0125, 0.086), vec3(0.0400, -0.0185, 0.075)), 0.0030); // tear trough
            d += 0.0009 * (g - 0.3).max(0.0) * 1.6 * (bump(q.y - 0.046 - 0.02 * a.x, 0.0018) + bump(q.y - 0.058 - 0.01 * a.x, 0.0018)) * ss2(0.045, 0.030, a.x) * (q.z > 0.0) as i32 as f32;
            d += 0.0010 * g * bump(seg2(a, vec3(0.0045, 0.0145, 0.096), vec3(0.0060, 0.0270, 0.095)), 0.0018); }
        // --- lids: a shell over the eyeball with an almond opening
        let e = vec3(EX, 0.0, EF); let (u, v) = self.eye_uv(a); let (up, dn) = (self.lid_up(u), self.lid_lo(u)); let de = a - e;
        let rl = ER + 0.0026 + 0.0010 * ss2(0.0, 0.004, v); let lid = de.length() - rl;
        d = su(d, lid.max(-de.z - 0.002), 0.0050);
        d += 0.0026 * bump(v - up - 0.0048 - 0.0012 * u, 0.0014) * ss2(1.25, 0.75, u.abs()) * (de.z > 0.0) as i32 as f32; // crease
        let hole = ((v - up).max(dn - v)) * 0.85; let hole = hole.max((u.abs() - 1.02) * 0.017); d = ss(d, hole.max(-de.z - 0.004), 0.0012);
        // --- ears
        let ang = 0.42f32; let b = a - vec3(0.0715 * f.width, -0.010, -0.010); let (s, c) = ang.sin_cos(); let b = vec3(b.x * c + b.z * s, b.y, -b.x * s + b.z * c); let b = vec3(b.x, b.y, b.z + b.y * -0.22);
        let mut ear = ellipsoid(b, vec3(0.0055, 0.003, -0.012), vec3(0.0075, 0.0300, 0.0185)); ear = su(ear, ellipsoid(b, vec3(0.0035, -0.0255, -0.004), vec3(0.0055, 0.0085, 0.0075)), 0.006);
        ear = ss(ear, ellipsoid(b, vec3(0.0125, 0.0055, -0.0105), vec3(0.0090, 0.0215, 0.0125)), 0.0025);
        ear = su(ear, cone(b, vec3(0.0058, 0.015, -0.0125), vec3(0.0058, -0.012, -0.0175), 0.0026, 0.0026), 0.003); // antihelix
        ear = ss(ear, sphere(b, vec3(0.0110, -0.003, -0.007), 0.0066), 0.004);
        ear = su(ear, ellipsoid(b, vec3(0.0045, -0.003, 0.0035), vec3(0.0042, 0.0060, 0.0035)), 0.003); // tragus
        d = su(d, ear, 0.006); d = su(d, ellipsoid(a, vec3(0.0715, -0.0240, -0.0130), vec3(0.0070, 0.0100, 0.0100)), 0.006); // closes the pinhole between lobe and jaw
        su(d * HS, self.neck(p), 0.016)
    }
    fn lip_mask(&self, q: Vec3) -> f32 {
        let f = &self.f; let my = -0.0700; let a = q.x.abs(); let k = (a / (0.0245 * f.mouth_w)).min(1.0); let sm = f.smile * (a / 0.024).powi(2).min(1.6);
        let up = my + sm + 0.0083 * f.lip * (1.0 - k.powf(1.8)) - 0.0012 * bump(a, 0.0032); let lo = my + sm - 0.0108 * f.lip * (1.0 - k.powf(2.2));
        if q.z < 0.07 { return 1.0 } ((q.y - up).max(lo - q.y)).max((a - 0.0250 * f.mouth_w) * 0.5)
    }
    /// Painted skin mesh (head + neck down to `cut_y`), reduced to `tris`.
    pub fn mesh(&self, cut_y: f32, tris: usize) -> MeshData {
        let g = |p: Vec3| si(self.sdf(p), cut_y - p.y, 0.004);
        let m = nets(vec3(-0.105, cut_y - 0.01, -0.145), vec3(0.105, 1.850, 0.125), 0.0027, 0.0016, &g);
        let imp = |p: Vec3| { let q = Self::local(p); let a = vec3(q.x.abs(), q.y, q.z); let eye = bump((a - vec3(EX, 0.0, 0.082)).length(), 0.022); let mo = bump((q - vec3(0.0, -0.070, 0.090)).length(), 0.026); let no = bump((q - vec3(0.0, -0.034, 0.102)).length(), 0.020); let ear = bump((a - vec3(0.075, -0.01, -0.015)).length(), 0.03); 0.16 + 0.34 * eye.max(mo).max(no) + 0.10 * ear - 0.05 * (q.z < -0.03) as i32 as f32 };
        let m = reduce(&m, tris, &imp); let f = &self.f;
        // crisp vermilion border, everything else painted softly
        let lz = |p: Vec3| self.lip_mask(Self::local(p));
        let m = paint_zones(m, Mat::Skin, f.skin, &[zone(Mat::Skin, f.lips, lz)]);
        m.map(|v| { let q = Self::local(v.p()); let a = vec3(q.x.abs(), q.y, q.z); let n = v.n(); let lip = self.lip_mask(q) <= 1e-5; let mut c = [v.col[0], v.col[1], v.col[2]];
            if !lip {
                let warm = bump((a - vec3(0.044, -0.030, 0.070)).length(), 0.022) * 0.42 + bump((q - vec3(0.0, -0.032, 0.110)).length(), 0.017) * 0.78 + bump((a - vec3(0.080, -0.008, -0.018)).length(), 0.028) * 0.85 + bump(q.y + 0.112, 0.012) * 0.12 * (q.z > 0.06) as i32 as f32;
                c = mix_rgb(c, f.blush, warm);
                let sock = bump((a - vec3(EX, 0.003, 0.080)).length(), 0.017); c = mix_rgb(c, mix_rgb(mul_rgb(f.skin, 0.62), f.blush, 0.35), sock * 0.62); // lids a touch deeper
                if let Some((sc, k)) = f.stubble { let jaw = ss2(-0.036, -0.060, q.y + 0.18 * (a.x - 0.03).max(0.0)) * ss2(-0.012, 0.012, q.z) * ss2(1.500 - EYE_Y, 1.555 - EYE_Y, q.y) + 0.8 * bump(q.y + 0.054, 0.006) * (a.x < 0.026 && q.z > 0.07) as i32 as f32; c = mix_rgb(c, sc, jaw.min(1.0) * k) }
                if f.freckles { let s = noise2spots(q); c = mix_rgb(c, mul_rgb(f.blush, 0.70), s * bump((a - vec3(0.028, -0.022, 0.085)).length(), 0.026) * 0.75) }
                c = mul_rgb(c, 1.0 - 0.10 * (n.y < -0.4) as i32 as f32);
                let under = smoothstep(-0.112, -0.135, q.y) * smoothstep(-0.215, -0.150, q.y) * smoothstep(-0.045, 0.030, q.z); c = mix_rgb(c, mul_rgb(mix_rgb(c, f.blush, 0.35), 0.70), under * 0.62); // soft shadow under the jaw
            } else { let up = q.y > -0.0695 + f.smile * (a.x / 0.024).powi(2); if up { c = mul_rgb(c, 0.84) } if (q.y + 0.0700 - f.smile * (a.x / 0.024).powi(2)).abs() < 0.0012 { c = mul_rgb(c, 0.55) } }
            v.col[..3].copy_from_slice(&c); })
    }
    /// Eyeballs, highlights, lashes and brows.
    pub fn features(&self, kit: &mut Kit) {
        let f = &self.f; let iris = f.iris;
        for s in [1.0f32, -1.0] {
            let c = Self::world(vec3(EX * s, 0.0, EF)); let mut m = MeshData::new();
            // rings of (angle from gaze, colour) with hard colour steps
            let white = rgb(0xE9E2DA); let dark = mul_rgb(iris, 0.28); let ri = 0.0069f32;
            let ang = |r: f32| (r / ER).asin(); let bands: [(f32, f32, Rgb, Rgb); 4] = [(0.0, ang(0.0030), rgb(0x0B0A0C), rgb(0x0B0A0C)), (ang(0.0030), ang(ri * 0.80), mul_rgb(iris, 0.80), mix_rgb(iris, [255, 240, 210], 0.22)), (ang(ri * 0.80), ang(ri), mul_rgb(iris, 0.75), dark), (ang(ri), 1.45, mix_rgb(white, dark, 0.25), white)];
            let gaze = Quat::from_rotation_y(0.035 * s); let sg = 20u32;
            for (bi, (a0, a1, c0, c1)) in bands.iter().enumerate() { let st: Vec<f32> = if bi == 3 { vec![0.0, 0.12, 0.5, 1.0] } else { vec![0.0, 1.0] }; let base = m.verts.len() as u32;
                for t in &st { let a = lerp(*a0, *a1, *t); let col = mix_rgb(*c0, *c1, if bi == 3 { (*t * 8.0f32).min(1.0) } else { *t }); for i in 0..=sg { let b = i as f32 / sg as f32 * std::f32::consts::TAU; let d = vec3(a.sin() * b.cos(), a.sin() * b.sin(), -a.cos()); let mut v = Vertex::new(c + gaze * d * (ER * HS), gaze * d, Vec2::ZERO);
                    let sh = 1.0 - 0.55 * ss2(-0.0005, 0.0085, d.y * ER); let lower = if bi == 1 { 1.0 + 0.45 * (-b.sin()).max(0.0) } else { 1.0 }; let q = mul_rgb(col, sh * lower); v.col = [q[0], q[1], q[2], 255]; v.mat = Mat::Plastic as u8; m.verts.push(v) } }
                let w = sg + 1; for j in 0..st.len() as u32 - 1 { for i in 0..sg { let q = base + j * w + i; m.idx.extend([q, q + w, q + 1, q + 1, q + w, q + w + 1]); } } }
            // catch-light: same side on both eyes
            for (dx, dy, r, k) in [(-0.0026f32, 0.0034f32, 0.00135f32, 26u8), (0.0024, -0.0026, 0.0007, 8)] { let d = vec3(dx, dy, -(ER * ER - dx * dx - dy * dy).sqrt()).normalize(); let o = c + d * (ER + 0.0004) * HS; let (x, y) = (d.cross(Vec3::Y).normalize(), d.cross(Vec3::Y).normalize().cross(d)); let b = m.verts.len() as u32; for i in 0..8 { let a = i as f32 / 8.0 * std::f32::consts::TAU; let mut v = Vertex::new(o + (x * a.cos() + y * a.sin()) * r, d, Vec2::ZERO); v.col = [255, 252, 244, 255]; v.mat = Mat::Flat as u8; v.emis = k; m.verts.push(v) } for i in 1..7u32 { m.idx.extend([b, b + i, b + i + 1]) } }
            let m = orient(m, c); kit.bone(m, J::Head, 6.0, 2);
            // upper lash line and a hint of the lower one
            let hd = |p: Vec3| self.sdf(p); let eh = vec3(EX, 0.0, EF);
            let on = |u: f32, v: f32, r: f32| { let x = EX + u * 0.0172 * f.eye_w; let y = v + u * (0.0012 + f.eye_tilt); let dx = x - eh.x; let z = (r * r - dx * dx - y * y).max(1e-6).sqrt(); Self::world(vec3(x * s, y, EF + z)) };
            let rl = ER + 0.0037; let up: Vec<Vec3> = (0..11).map(|i| { let u = -0.98 + 2.06 * i as f32 / 10.0; on(u, self.lid_up(u.clamp(-1.0, 1.0)) - 0.0002 + 0.0010 * f.lash * ss2(0.7, 1.08, u), rl) }).collect();
            let lk = 0.55 + 0.75 * f.lash; let lw = [0.0004, 0.0009 * lk, 0.0013 * lk, 0.0016 * lk, 0.0005];
            kit.bone(set_paint(lock(&up, &lw, 0.75, |p| (p - c).normalize_or(Vec3::NEG_Z), 5), Mat::Hair, mix_rgb(mul_rgb(f.hair, 0.35), rgb(0x140E0C), 0.6)), J::Head, 2.0, 1);
            // brow: carved clumps following the ridge
            let bt = f.brow_tilt; let pts = [vec3(0.0095, 0.0175 - bt * 0.0035, 0.0), vec3(0.0200, 0.0222 - bt * 0.0010, 0.0), vec3(0.0330, 0.0255 + bt * 0.0015, 0.0), vec3(0.0440, 0.0235 + bt * 0.0025, 0.0), vec3(0.0525, 0.0165 + bt * 0.0020, 0.0)];
            let cp = curve(&pts, 10); let bw = 0.0036 * f.brow_w; let mut br = MeshData::new();
            for i in 0..9 { let t = i as f32 / 8.0; let tan = (cp[i + 1] - cp[i.saturating_sub(1)]).normalize_or(Vec3::X); let dir = (tan + Vec3::Y * (0.62 - 0.74 * t + 0.07 * (i as f32 * 2.4).sin())).normalize_or(tan); let l = 0.0140 + 0.0025 * t + 0.0012 * (i as f32 * 4.1).cos(); let a = cp[i] - dir * l * 0.40 - Vec3::Y * 0.0004;
                let q: Vec<Vec3> = (0..4).map(|k| { let u = k as f32 / 3.0; let c = a + dir * l * u; let o = Self::world(vec3(c.x * s, c.y, 0.15)); cast(&hd, o, Vec3::Z, 0.15, 0.0).unwrap_or(o) + vec3(0.0, 0.0, 0.0002 - 0.0008 * u) }).collect();
                let w = bw * (0.92 - (0.42 + 0.26 * ss2(1.355, 1.365, f.brow_w)) * t); br.append(&lock(&q, &[w * 0.40, w, w * 0.62, w * 0.03], 0.32, |p| grad(&hd, p, 0.004).normalize_or(Vec3::NEG_Z), 4)); }
            let br = br.map(|v| { v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3] });
            kit.bone(set_paint(br, Mat::Hair, f.hair), J::Head, 2.5, 2);
        }
        for p in &mut kit.parts { if p.m.verts.first().is_some_and(|v| v.mat == Mat::Plastic as u8) { let m = &mut p.m; m.idx = m.idx.chunks_exact(3).filter(|t| t.iter().map(|&i| m.verts[i as usize].n().z).sum::<f32>() < 1.0).flatten().copied().collect(); } } // the back of the eyeballs
    }
}
fn orient(mut m: MeshData, c: Vec3) -> MeshData { for t in m.idx.chunks_mut(3) { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (p[1] - p[0]).cross(p[2] - p[0]).dot(p[0] - c) < 0.0 { t.swap(1, 2) } } m }
fn seg2(p: Vec3, a: Vec3, b: Vec3) -> f32 { let ab = b - a; let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0); (p - a - ab * t).length() }
/// smoothstep; a > b gives a falling edge
pub fn ss2(a: f32, b: f32, x: f32) -> f32 { smoothstep(a, b, x) }
fn noise2spots(q: Vec3) -> f32 { let n = pal_core::math::worley2(vec2(q.x * 210.0, q.y * 210.0), 5); if n.2 > 0.45 { smoothstep(0.42, 0.20, n.0) } else { 0.0 } }
