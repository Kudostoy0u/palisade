//! A soft, adult woman's face for the High Summer outfits: one field for head and neck, eyes, lashes and brows.
//!
//! Face space as in `body_face`: x right, y up from the eye line, z forward, metres. `Soft` holds what makes two faces two people.
use super::{face::Head, hair::Line, rig::*, sculpt::*};
use pal_core::math::sdf::{cone, ellipsoid, si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::J;
use pal_core::*;
use std::f32::consts::TAU;

/// Proportions and colours of one face; 1 = the common base. Right is the wearer's right (+x).
#[derive(Clone)]
pub struct Soft {
    /// Length of everything below the eyes, width of the skull, of the jaw corners and of the chin.
    pub long: f32,
    pub wide: f32,
    pub jaw: f32,
    pub chin: f32,
    /// Fullness of the lower cheek, strength of the cheekbone.
    pub cheek: f32,
    pub bone: f32,
    /// Nose: width of wings and tip, length, lift of the tip and height of the bridge (metres).
    pub nose_w: f32,
    pub nose_len: f32,
    pub nose_up: f32,
    pub bridge: f32,
    pub lips: f32,
    pub mouth: f32,
    /// Lift of both corners of the mouth, and the extra lift of the right one (metres).
    pub smile: f32,
    pub grin: f32,
    /// Size of the eyes, opening of the upper and the lower lid, lift of the outer corners (metres).
    pub eye: f32,
    pub lid: f32,
    pub low: f32,
    pub tilt: f32,
    /// Thickness of the brows, height of their arch, lift of the right and the left one (metres).
    pub brow: f32,
    pub arch: f32,
    pub brow_lift: [f32; 2],
    pub freckles: f32,
    pub skin: Rgb,
    pub blush: Rgb,
    pub lip_col: Rgb,
    pub iris: Rgb,
    pub brow_col: Rgb,
    /// Hairline and colour of the shade the roots throw on the skin; `None` = bald.
    pub hairline: Option<(Line, Rgb)>,
}

const EYE: Vec3 = Vec3::new(0.0322, 0.0, 0.0572);
const EYE_R: f32 = 0.0202;
/// Half width of the eye opening.
const EYE_W: f32 = 0.0188;
const IRIS_R: f32 = 0.0098;
const MOUTH_Y: f32 = -0.0680;

pub struct SoftHead {
    pub s: Soft,
    planes: Prof<4>,
}

impl SoftHead {
    pub fn new(s: Soft) -> Self {
        let (w, j, c) = (s.wide, s.jaw, s.chin);
        // height: half width, front, back, exponent. The jaw corner, the cheekbone and the chin are added in `sdf`.
        let planes = Prof::new(&[
            (-0.120, [0.010 * c, 0.0560, -0.046, 2.0]),
            (-0.112, [0.020 * c, 0.0680, -0.036, 2.0]),
            (-0.098, [0.030 * (c + j) * 0.5, 0.0730, -0.016, 2.0]),
            (-0.082, [0.0450 * j, 0.0755, 0.006, 2.0]),
            (-0.062, [0.0540 * j, 0.0770, 0.030, 2.0]),
            (-0.040, [0.0606 * (j + w) * 0.5, 0.0785, 0.055, 2.0]),
            (-0.015, [0.0660 * w, 0.0800, 0.080, 2.0]),
            (0.010, [0.0680 * w, 0.0815, 0.094, 2.1]),
            (0.030, [0.0700 * w, 0.0855, 0.100, 2.2]),
            (0.055, [0.0730 * w, 0.0855, 0.102, 2.2]),
            (0.076, [0.0700 * w, 0.0780, 0.097, 2.1]),
            (0.096, [0.0575 * w, 0.0585, 0.078, 2.05]),
            (0.112, [0.0365 * w, 0.0335, 0.050, 2.0]),
            (0.120, [0.0120, 0.0100, 0.016, 2.0]),
        ]);
        SoftHead { s, planes }
    }

    /// Model space to face space, with the lower face brought to the common length.
    fn local(&self, p: Vec3) -> Vec3 {
        let q = Head::local(p);
        let y = if q.y < -0.010 { -0.010 + (q.y + 0.010) / self.s.long } else { q.y };
        vec3(q.x, y, q.z)
    }

    /// Inverse of `local`.
    pub fn world(&self, q: Vec3) -> Vec3 {
        let y = if q.y < -0.010 { -0.010 + (q.y + 0.010) * self.s.long } else { q.y };
        Head::world(vec3(q.x, y, q.z))
    }

    /// Slim, nearly straight neck; the shoulder starts at its foot with a clear bend. Hint of the two cords.
    pub fn neck(&self, p: Vec3) -> f32 {
        let a = ax(p);
        let mut d = cone(p, vec3(0.0, 1.650, 0.022), vec3(0.0, 1.470, 0.024), 0.0455, 0.0485);
        d = su(d, cone(a, vec3(0.036, 1.625, 0.010), vec3(0.012, 1.480, -0.024), 0.0060, 0.0060), 0.030);
        d = su(d, cone(a, vec3(0.022, 1.572, 0.030), vec3(0.126, 1.478, 0.012), 0.013, 0.026), 0.032);
        su(d, cone(a, vec3(0.012, 1.530, 0.026), vec3(0.110, 1.462, 0.010), 0.030, 0.030), 0.030) // fills the hollow under the slope
    }

    /// Opening of the lids: (position across the eye -1..1, height above the line of the eye, upper lid, lower lid).
    fn lids(&self, a: Vec3) -> (f32, f32, f32, f32) {
        let s = &self.s;
        let u = (a.x - EYE.x) / (EYE_W * s.eye);
        let v = a.y - u * (0.0010 + s.tilt);
        let up = 0.0090 * s.eye * s.lid * (1.0 - (u + 0.12 * (1.0 - u * u)).abs().powf(2.4)).max(0.0);
        let low = -0.0078 * s.eye * s.low * (1.0 - (u - 0.16 * (1.0 - u * u)).abs().powf(2.1)).max(0.0);
        (u, v, up, low)
    }

    /// Lift of the corner of the mouth on the side of `x`.
    fn corner(&self, x: f32) -> f32 {
        self.s.smile + if x > 0.0 { self.s.grin } else { 0.0 }
    }

    /// The lips as relief on the surface: (outline, negative inside; height above the skin in metres).
    fn lips(&self, q: Vec3) -> (f32, f32) {
        let (l, wide, x) = (self.s.lips, 0.0262 * self.s.mouth, q.x.abs());
        let t = (x / wide).min(1.3);
        let line = MOUTH_Y + self.corner(q.x) * t * t;
        let bow = 0.0014 * bump(x, 0.0032) - 0.0006 * bump(x - 0.0060, 0.0040);
        let top = line + 0.0080 * l * (1.0 - t.powf(1.7)).max(0.0) - bow;
        let bottom = line - 0.0100 * l * (1.0 - t.powf(2.4)).max(0.0);
        let outline = (q.y - top).max(bottom - q.y).max((x - wide) * 0.5);
        let f = if q.y > line { (q.y - line) / (top - line).max(1e-4) } else { (line - q.y) / (line - bottom).max(1e-4) };
        let round = (4.0 * f * (1.0 - f)).max(0.0).powf(0.6);
        let full = if q.y > line { 0.0020 } else { 0.0035 };
        let part = 0.0018 * bump(q.y - line, 0.0010) * smoothstep(1.15, 0.95, t);
        (outline, full * l * round * (1.0 - t * t).max(0.0).powf(0.6) - part)
    }

    /// Big planes: skull, cheekbone, cheek, jaw line and chin.
    fn planes(&self, q: Vec3) -> f32 {
        let s = &self.s;
        let a = vec3(q.x.abs(), q.y, q.z);
        let [half, front, back, n] = self.planes.at(q.y);
        let (mid, deep) = ((front - back) * 0.5, (front + back) * 0.5);
        let mut d = super_ell(q.x, q.z - mid, half, deep, deep, n);
        d = si(d, (q.y - 0.117).max(-0.117 - q.y), 0.014);
        d = su(d, ellipsoid(q, vec3(0.0, 0.034, -0.008), vec3(0.0735 * s.wide, 0.0850, 0.0935)), 0.014);
        if d > 0.05 {
            return d;
        }
        let bone = 0.0095 + 0.0020 * s.bone;
        d = su(d, cone(a, vec3(0.0385 * s.wide, -0.0225, 0.0590), vec3(0.0575 * s.wide, -0.0120, 0.0240), bone, 0.0080), 0.030);
        d = su(d, ellipsoid(a, vec3(0.0335 * s.wide, -0.0440, 0.0545), vec3(0.0225, 0.0230, 0.0205) * (0.80 + 0.20 * s.cheek)), 0.034);
        d = ss(d, ellipsoid(a, vec3(0.0790 * s.wide, -0.0480, 0.0560), vec3(0.0160, 0.0220, 0.0190) * (0.45 + 0.35 * s.bone)), 0.036);
        d = su(d, cone(a, vec3(0.0400 * s.jaw, -0.0600, 0.0020), vec3(0.0110 * s.chin, -0.1030, 0.0570), 0.0130, 0.0120), 0.045);
        d = su(d, ellipsoid(q, vec3(0.0, -0.1045, 0.0690), vec3(0.0165 * s.chin, 0.0125, 0.0130)), 0.018);
        d = su(d, ellipsoid(q, vec3(0.0, MOUTH_Y + 0.003, 0.0625), vec3(0.0320, 0.0220, 0.0170)), 0.026);
        ss(d, ellipsoid(q, vec3(0.0, -0.0880, 0.0900), vec3(0.0150, 0.0045, 0.0060)), 0.012)
    }

    fn nose(&self, q: Vec3) -> (f32, f32) {
        let s = &self.s;
        let (k, a) = (s.nose_w, vec3(q.x.abs(), q.y, q.z));
        let y = -0.0335 * s.nose_len;
        let tip = vec3(0.0, y + s.nose_up, 0.0938);
        let mut d = cone(q, vec3(0.0, 0.0120, 0.0765 + s.bridge * 0.6), vec3(0.0, y * 0.45, 0.0840 + s.bridge), 0.0056, 0.0064);
        d = su(d, cone(q, vec3(0.0, y * 0.45, 0.0840 + s.bridge), tip, 0.0062, 0.0070 * k), 0.006);
        d = su(d, ellipsoid(q, tip, vec3(0.0092 * k, 0.0080, 0.0080)), 0.006);
        d = su(d, ellipsoid(a, vec3(0.0108 * k, y - 0.0028 + 0.5 * s.nose_up, 0.0860), vec3(0.0058 * k.sqrt(), 0.0058, 0.0085)), 0.006);
        let hole = ellipsoid(a, vec3(0.0058 * k, y - 0.0092 + 0.8 * s.nose_up, 0.0920), vec3(0.0030 * k, 0.0026, 0.0046));
        (d, hole)
    }

    pub fn sdf(&self, p: Vec3) -> f32 {
        let s = &self.s;
        let q = self.local(p);
        let a = vec3(q.x.abs(), q.y, q.z);
        let mut d = self.planes(q);
        if d > 0.04 {
            return d.min(self.neck(p));
        }
        // sockets under a light brow
        d = su(d, cone(a, vec3(0.0160, 0.0205, 0.0760), vec3(0.0480, 0.0230, 0.0590), 0.0055, 0.0050), 0.018);
        d = ss(d, ellipsoid(a, vec3(0.0325, 0.0030, 0.0985), vec3(0.0245, 0.0145, 0.0190)), 0.018);
        let (nose, nostril) = self.nose(q);
        d = su(d, nose, 0.011);
        d = ss(d, nostril, 0.0024);
        // groove between nose and lip, then the lips themselves
        d = ss(d, cone(q, vec3(0.0, -0.0490, 0.0920), vec3(0.0, -0.0580, 0.0925), 0.0012, 0.0018), 0.0070);
        if q.z > 0.050 {
            d -= self.lips(q).1;
            let end = vec3(0.0282 * s.mouth, MOUTH_Y + self.corner(q.x), 0.076);
            d += 0.0014 * bump((a - end).length(), 0.0038);
            // a smile pushes the cheek up and draws a soft crease from the wing of the nose to the corner
            let crease = cone(a, vec3(0.0190, -0.0400, 0.080), end + vec3(0.0045, 0.004, 0.0), 0.0, 0.0);
            d += (0.03 + 0.05 * (self.corner(q.x) / 0.006).min(1.5)) * 0.010 * bump(crease, 0.0045);
        }
        // lids round the eyeball
        let e = a - EYE;
        let (u, v, up, low) = self.lids(a);
        let lid = (e.length() - EYE_R - 0.0019).max(-e.z - 0.002);
        d = su(d, lid, 0.0070);
        d += 0.0013 * bump(v - up - 0.0046, 0.0014) * smoothstep(1.15, 0.65, u.abs()) * (e.z > 0.0) as i32 as f32;
        let hole = ((v - up).max(low - v) * 0.85).max((u.abs() - 1.0) * EYE_W).max(-e.z - 0.004);
        d = ss(d, hole, 0.0012);
        // ears
        let b = a - vec3(0.0680 * s.wide, -0.0090, -0.0100);
        let (sn, cs) = 0.36f32.sin_cos();
        let b = vec3(b.x * cs + b.z * sn, b.y, -b.x * sn + b.z * cs - b.y * 0.20);
        let mut ear = ellipsoid(b, vec3(0.0040, 0.002, -0.010), vec3(0.0062, 0.0265, 0.0160));
        ear = su(ear, ellipsoid(b, vec3(0.0026, -0.0225, -0.003), vec3(0.0050, 0.0072, 0.0064)), 0.006);
        ear = ss(ear, ellipsoid(b, vec3(0.0100, 0.0040, -0.0090), vec3(0.0075, 0.0180, 0.0100)), 0.0030);
        d = su(d, ear, 0.007);
        su(d, self.neck(p), 0.016)
    }

    /// Painted head and neck, cut off where `cut` is positive; nothing of it lies below `floor`.
    pub fn mesh(&self, floor: f32, cut: &Field, tris: usize) -> MeshData {
        let whole = |p: Vec3| self.sdf(p);
        let m = nets(vec3(-0.130, floor, -0.145), vec3(0.130, 1.850, 0.125), 0.0023, 0.0015, &|p| whole(p).max(cut(p)));
        let m = cull_inside(m, &whole, 0.0012);
        let detail = |p: Vec3| {
            let q = self.local(p);
            let a = vec3(q.x.abs(), q.y, q.z);
            let eye = bump((a - vec3(EYE.x, 0.0, 0.080)).length(), 0.022);
            let mouth = bump((q - vec3(0.0, MOUTH_Y, 0.088)).length(), 0.025);
            let nose = bump((q - vec3(0.0, -0.036, 0.096)).length(), 0.017);
            0.18 + 0.40 * eye.max(mouth).max(nose)
        };
        let s = &self.s;
        // height above the hairline; what the hair covers is not built
        let above = |p: Vec3| {
            let q = Head::local(p);
            s.hairline.map_or(-1.0, |(line, _)| q.y - line.at(q))
        };
        let m = cull_inside(m, &|p| -above(p), 0.012);
        let m = reduce(&m, tris, &detail);
        let lips = |p: Vec3| {
            let q = self.local(p);
            self.lips(q).0.max(0.055 - q.z)
        };
        paint_zones(m, Mat::Skin, s.skin, &[zone(Mat::Skin, s.lip_col, lips)]).map(|v| {
            let q = self.local(v.p());
            let a = vec3(q.x.abs(), q.y, q.z);
            let mut c = [v.col[0], v.col[1], v.col[2]];
            if lips(v.p()) > 1e-5 {
                let cheek = 0.42 * bump((a - vec3(0.043, -0.030, 0.062)).length(), 0.023);
                let tip = 0.22 * bump((q - vec3(0.0, -0.034, 0.105)).length(), 0.013);
                let ear = 0.40 * bump((a - vec3(0.077, -0.008, -0.016)).length(), 0.024);
                c = mix_rgb(c, s.blush, (cheek + tip + ear).min(0.6));
                let (u, w, up, _) = self.lids(a);
                let front = (q.z > 0.055) as i32 as f32 * smoothstep(1.35, 0.80, u.abs());
                c = mix_rgb(c, mul_rgb(s.blush, 0.66), 0.42 * front * bump(w - up - 0.003, 0.0045));
                if s.freckles > 0.0 {
                    let spots = smoothstep(0.42, 0.60, noise3(q * 330.0, 7));
                    let where_ = bump((a - vec3(0.026, -0.024, 0.080)).length(), 0.022);
                    c = mix_rgb(c, mul_rgb(s.blush, 0.72), s.freckles * spots * where_);
                }
                if let Some((_, roots)) = s.hairline {
                    c = mix_rgb(c, roots, 0.75 * smoothstep(-0.012, 0.004, above(v.p())));
                }
            } else if q.y > MOUTH_Y {
                c = mul_rgb(c, 0.88);
            }
            v.col[..3].copy_from_slice(&c);
        })
    }

    /// Eyeballs, lashes and brows, all fixed to the head.
    pub fn features(&self, kit: &mut Kit) {
        let s = &self.s;
        let whole = |p: Vec3| self.sdf(p);
        for side in [1.0f32, -1.0] {
            let centre = self.world(vec3(EYE.x * side, 0.0, EYE.z));
            // the lid throws a soft shadow on the eye
            let eye = eyeball(centre, side, s.iris).map(|v| {
                let q = self.local(v.p());
                let (_, y, up, _) = self.lids(vec3(q.x.abs(), q.y, q.z));
                let c = mul_rgb([v.col[0], v.col[1], v.col[2]], lerp(1.0, 0.66, smoothstep(up - 0.0042, up, y)));
                v.col[..3].copy_from_slice(&c);
            });
            kit.bone(eye, J::Head, 6.0, 2);
            // on the edge of a lid: u across the eye, `off` above the lid
            let edge = |u: f32, upper: bool, off: f32, r: f32| {
                let half = EYE_W * s.eye;
                let x = EYE.x + u * half;
                let (_, _, up, low) = self.lids(vec3(x.clamp(EYE.x - half, EYE.x + half), 0.0, 0.08));
                let y = (if upper { up } else { low }) + off + u * (0.0010 + s.tilt);
                let dx = x - EYE.x;
                let z = ((EYE_R + r).powi(2) - dx * dx - y * y).max(1e-6).sqrt();
                self.world(vec3(x * side, y, EYE.z + z))
            };
            let out = |p: Vec3| (p - centre).normalize_or(Vec3::NEG_Z);
            let dark = rgb(0x241A18);
            let upper: Vec<Vec3> = (0..12).map(|i| { let u = -0.96 + 2.04 * i as f32 / 11.0; edge(u, true, 0.0002 + 0.0018 * smoothstep(0.75, 1.08, u), 0.0026 + 0.0016 * smoothstep(0.85, 1.08, u)) }).collect();
            kit.bone(set_paint(lock(&upper, &[0.0004, 0.0011, 0.0015, 0.0018, 0.0020, 0.0004], 0.55, out, 5), Mat::Hair, dark), J::Head, 2.0, 1);
            let lower: Vec<Vec3> = (0..7).map(|i| edge(0.05 + 0.95 * i as f32 / 6.0, false, -0.0002, 0.0024)).collect();
            kit.bone(set_paint(lock(&lower, &[0.0002, 0.0005, 0.0007, 0.0003], 0.5, out, 4), Mat::Hair, mix_rgb(dark, s.skin, 0.35)), J::Head, 1.0, 1);
            // brow: one smooth stroke, thick inside, arched, thin outside
            let brow: Vec<Vec3> = (0..11).map(|i| {
                let t = i as f32 / 10.0;
                let x = lerp(0.0140, 0.0550, t);
                let side_of_peak = if t < 0.62 { 0.65 * (0.62 - t) / 0.62 } else { (t - 0.62) / 0.36 };
                let lift = s.brow_lift[(side < 0.0) as usize] * smoothstep(-0.2, 0.6, t);
                let y = 0.0185 - 0.0020 * t + lift + s.arch * (1.0 - side_of_peak * side_of_peak);
                let from = self.world(vec3(x * side, y, 0.13));
                cast(&whole, from, Vec3::Z, 0.13, 0.0004).unwrap_or(from)
            }).collect();
            let w = 0.0035 * s.brow;
            let normal = |p: Vec3| grad(&whole, p, 0.004).normalize_or(Vec3::NEG_Z);
            kit.bone(set_paint(lock(&brow, &[w * 0.42, w * 1.10, w * 1.08, w * 0.74, w * 0.10], 0.34, normal, 5), Mat::Hair, s.brow_col), J::Head, 2.5, 1);
        }
    }
}

/// Front of an eyeball: pupil, iris with a dark ring, warm white, and one catch-light on the same side of both eyes.
fn eyeball(c: Vec3, side: f32, iris: Rgb) -> MeshData {
    const SEG: u32 = 20;
    let white = rgb(0xE4DCD0);
    let ring = mul_rgb(iris, 0.34);
    let bright = mix_rgb(iris, [255, 240, 205], 0.30);
    let angle = |r: f32| (r / EYE_R).asin();
    // (angle from the line of sight, colour inside, colour outside)
    let steps = [
        (0.0, rgb(0x0C0A0C)), (angle(0.0037), rgb(0x0C0A0C)), (angle(0.0038), mul_rgb(iris, 0.90)), (angle(0.0066), bright),
        (angle(IRIS_R - 0.0004), ring), (angle(IRIS_R), mix_rgb(white, ring, 0.30)), (angle(0.0122), white), (1.05, white), (1.45, mul_rgb(white, 0.80)),
    ];
    let gaze = Quat::from_rotation_y(0.030 * side);
    let mut m = MeshData::new();
    for (a, col) in steps {
        for i in 0..=SEG {
            let b = i as f32 / SEG as f32 * TAU;
            let d = vec3(a.sin() * b.cos(), a.sin() * b.sin(), -a.cos());
            let mut v = Vertex::new(c + gaze * d * EYE_R, gaze * d, Vec2::ZERO);
            let shade = 1.0 - 0.45 * smoothstep(0.0005, 0.0080, d.y * EYE_R); // shadow of the upper lid
            let k = mul_rgb(col, shade);
            v.col = [k[0], k[1], k[2], 255];
            v.mat = Mat::Plastic as u8;
            m.verts.push(v);
        }
    }
    let w = SEG + 1;
    for j in 0..steps.len() as u32 - 1 {
        for i in 0..SEG {
            let q = j * w + i;
            m.idx.extend([q, q + w, q + 1, q + 1, q + w, q + w + 1]);
        }
    }
    for (dx, dy, r) in [(-0.0030f32, 0.0032f32, 0.0018f32), (0.0030, -0.0034, 0.0009)] {
        let d = vec3(dx, dy, -(EYE_R * EYE_R - dx * dx - dy * dy).sqrt()).normalize();
        let (x, o) = (d.cross(Vec3::Y).normalize(), c + d * (EYE_R + 0.0004));
        let (y, base) = (x.cross(d), m.verts.len() as u32);
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            let mut v = Vertex::new(o + (x * a.cos() + y * a.sin()) * r, d, Vec2::ZERO);
            v.col = [255, 252, 244, 255];
            v.mat = Mat::Plastic as u8;
            v.emis = 20;
            m.verts.push(v);
        }
        for i in 1..7 {
            m.idx.extend([base, base + i, base + i + 1]);
        }
    }
    for t in m.idx.chunks_mut(3) {
        let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p());
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(p[0] - c) < 0.0 {
            t.swap(1, 2);
        }
    }
    m
}
