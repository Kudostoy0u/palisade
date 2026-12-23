//! Hero Datum: assembly. `kit(false, ..)` is the game mesh (LOD0 15-25k), `kit(true, ..)` the dense sculpt for judging form and for baking.
use super::{hair::*, hero::*, hero_low::HEM, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{si, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const IVORY: Rgb = [0xE9, 0xDC, 0xC2];
const CORAL: Rgb = [0xEE, 0x63, 0x45];
const INK: Rgb = [0x34, 0x46, 0x6F];
const DEEP: Rgb = [0x26, 0x34, 0x5A];
const DRIFT: Rgb = [0x8A, 0x74, 0x58];
const BRASS: Rgb = [0xD9, 0x99, 0x3A];
const CREAM: Rgb = [0xF1, 0xE6, 0xCE];
const HIDE: Rgb = [0x9A, 0x62, 0x36];
const STEEL: Rgb = [0x4A, 0x54, 0x68];

impl Datum {
    /// Coral canvas yoke the cape hangs from: 14 mm of padded cloth over the left shoulder and upper back, right end cut at 45 degrees.
    pub fn cape_yoke(&self, p: Vec3) -> f32 {
        let c = self.coat(p, false); if c > 0.06 { return c } let y = p.y; let back = smoothstep(-0.05, 0.03, p.z); let open = smoothstep(0.015, 0.060, p.z); let edge = lerp(1.395, Self::cape_edge(p.x), back); let arm = arm_co(ax(p)).x - 0.088;
        let g = (edge - y).max(p.x - lerp(-0.095, 0.115 - (y - 1.33).max(0.0) * 0.25, open)); let g = if p.x < 0.0 { g.max(arm) } else { g }; let r = vec2(p.x, p.z - 0.012).length(); let g = g.max(0.136 - r);
        let hem = 0.0030 * bump(g + 0.006, 0.0045); si((c - 0.0200 - hem).max(-(c + 0.0100)), g, 0.004)
    }
    /// `skirt`: include stand-ins for the simulated cloth (cape and coat hem); off when pal_cloth supplies them.
    pub fn kit(&self, high: bool, skirt: bool) -> Kit {
        let mut k = Kit::default(); let hd = &self.head; let fine = high; let s = if high { 0.42 } else { 1.0 }; let n = |lo: usize, hi: usize| if high { hi } else { lo }; let rub = rgb(0xFFF8E8);
        let mk = |lo: Vec3, hi: Vec3, cell: f32, tris: usize, imp: f32, f: &Field| { let m = nets(lo, hi, cell * s, cell * 0.5 * s, f); if high { m } else { reduce(&m, tris, &|_| imp) } };
        let mut m = hd.mesh(1.47, n(2250, 60000)); m.idx = m.idx.chunks_exact(3).filter(|t| !t.iter().all(|&i| m.verts[i as usize].pos[1] < 1.4725)).flatten().copied().collect(); k.cloth(m, Mask::Neck, 2.2, 3); hd.features(&mut k);
        let (lo, hi) = head_box(); let hf = self.hair(); wear(&mut k, hair_mesh(&hf, lo, hi, 0.0036 * s, n(560, 60000), rgb(0x7E7A79)), 1.0, 3); wear(&mut k, self.locks(rgb(0xA6A29F)), 1.0, 3);
        k.cloth(set_paint(mk(vec3(-0.14, 1.42, -0.13), vec3(0.14, 1.59, 0.15), 0.0052, 800, 0.3, &|p| self.knit(p, fine)), Mat::Knit, rgb(0xD8B27A)), Mask::Collar, 1.0, 3);
        // ---- coat
        let coat = |p: Vec3| self.coat(p, fine); let m = mk(vec3(-0.68, 0.98, -0.26), vec3(0.68, 1.58, 0.28), 0.0078, 2150, 0.22, &coat);
        let m = paint_zones(m, Mat::Fabric, INK, &[zone(Mat::Fabric, DEEP, |p| self.yoke(p)), zone(Mat::Fabric, IVORY, |p| self.cuff(p))]); k.cloth(worn(m, &coat, 5, 0.14, rgb(0x8FA0C6)), Mask::Coat2, 1.1, 3);
        let yf = |p: Vec3| self.cape_yoke(p); let m = nets(vec3(-0.34, 1.26, -0.20), vec3(0.17, 1.56, 0.27), 0.0052 * s, 0.0026 * s, &yf); let m = cull_inside(m, &|p| self.coat(p, false), 0.004); let m = if high { m } else { reduce(&m, 1000, &|_| 0.35) }; k.cloth(worn(set_paint(m, Mat::Fabric, CORAL), &yf, 8, 0.12, rgb(0xFFB49C)), Mask::Body, 1.0, 3);
        if skirt {
            let f = |p: Vec3| self.hem_panels(p, fine); let m = nets(vec3(-0.27, HEM - 0.03, -0.20), vec3(0.27, 1.07, 0.24), 0.0062 * s, 0.0031 * s, &f); let m = cull_inside(m, &|p| self.trousers(p, false), 0.003); let m = if high { m } else { reduce(&m, 600, &|_| 0.22) }; let m = m.map(|v| { let n = v.n(); let lining = vec2(n.x, n.z).dot(vec2(v.pos[0], v.pos[2]).normalize_or_zero()) < -0.45 && v.pos[1] < 1.03; let c = if lining { CORAL } else { INK }; v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Fabric as u8 }); k.cloth(worn(m, &f, 7, 0.14, rgb(0x8FA0C6)), Mask::Coat2, 1.0, 3);
            self.cape(&mut k, high) }
        // ---- legs
        let tf = |p: Vec3| self.trousers(p, fine); let m = mk(vec3(-0.27, 0.385, -0.20), vec3(0.27, 1.06, 0.22), 0.0082, 1280, 0.22, &tf); let m = paint_zones(m, Mat::Fabric, DRIFT, &[zone(Mat::Leather, mul_rgb(HIDE, 0.80), |p| self.knee(p))]); k.cloth(worn(m, &tf, 4, 0.18, rgb(0xC8B08C)), Mask::Body, 1.0, 3);
        let gf = |p: Vec3| self.gaiter(p, fine); let m = mk(vec3(0.02, 0.06, -0.20), vec3(0.23, 0.50, 0.14), 0.0066, 410, 0.2, &gf); k.cloth(both(worn(set_paint(m, Mat::Fabric, mul_rgb(IVORY, 0.90)), &gf, 9, 0.16, rub)), Mask::Leg, 1.0, 3);
        let of = |p: Vec3| self.boots(p); let m = mk(vec3(0.030, 0.0, -0.250), vec3(0.215, 0.215, 0.130), 0.0048, 390, 0.25, &of); let dark = mul_rgb(HIDE, 0.62);
        let m = paint_zones(m, Mat::Leather, HIDE, &[zone(Mat::Leather, dark, Self::toe_cap), zone(Mat::Leather, dark, Self::heel_cap)]); k.cloth(both(worn(m, &of, 3, 0.2, rgb(0xC48C58))), Mask::Boot, 1.0, 3);
        let m = mk(vec3(0.030, -0.008, -0.250), vec3(0.215, 0.066, 0.130), 0.0046, 240, 0.12, &|p| self.boot.sole_f(p)); k.cloth(both(set_paint(m, Mat::Rubber, rgb(0x3A3340))), Mask::Boot, 0.8, 3);
        for x in [1.0f32, -1.0] {
            for (y, w) in [(0.395f32, 0.020f32), (0.205, 0.022)] { let r = girdle(&gf, vec3(leg_x(y) * x, y, 0.010), Vec3::Y, 0.13, 14); k.gear(dye(strap(&gf, &r, &Strap { width: w, thick: 0.0050, lift: 0.0, closed: true, taut: 0.6 }), Mat::Leather, HIDE), Mask::Leg, 0.6, 1); let h = |p: Vec3| gf(p) - 0.004; stick(&mut k, &h, buckle(0.021, BRASS), vec3((leg_x(y) + 0.10) * x, y, -0.035), vec3(x, 0.0, -0.45), Vec3::Y, Mask::Leg, 0); }
            let at = |i: usize, o: f32| touch(&gf, vec3((leg_x(0.3) + 0.09) * x, 0.236 + 0.0325 * i as f32, 0.012 + o), vec3(x, 0.0, 0.12)); let mut m = MeshData::new(); // side lacing up the calf
            for i in 0..5 { for o in [-0.011f32, 0.011] { let (e, n) = at(i, o); m.append(&dye(lathe(&[vec2(0.0048, -0.001), vec2(0.0048, 0.0014), vec2(0.0, 0.0018)], 5).rot(face_y(n)).at(e), Mat::MetalBare, BRASS)); if i < 4 { let (e2, n2) = at(i + 1, -o); m.append(&dye(cord(&[e + n * 0.002, (e + e2) * 0.5 + n * 0.0045, e2 + n2 * 0.002], 0.0018, 3), Mat::Fabric, CORAL)); } } }
            k.gear(m, Mask::Leg, 0.4, 0); }
        gloves(&mut k, self.fr.b.hand, Mat::Leather, HIDE, Some(mul_rgb(HIDE, 0.66)), 0.060, mul_rgb(HIDE, 0.80), n(520, 60000));
        self.shoulder(&mut k); self.furniture(&mut k); self.tripod(&mut k); k
    }
    /// Stand-in cape: a thick canvas sheet falling from the yoke in broad folds, lower right corner cut at 45 degrees.
    fn cape(&self, k: &mut Kit, high: bool) {
        let cf = |p: Vec3| self.coat(p, false); let (nu, nv) = if high { (161, 121) } else { (19, 9) }; let y1 = 0.745f32;
        let top: Vec<(f32, f32, f32)> = (0..=64).map(|i| { let x = lerp(-0.215, 0.105, i as f32 / 64.0); let y = Self::cape_edge(x) + 0.025; (x, y, over(&cf, x, y, 1.0, 0.012).z) }).collect(); let zmax = top.iter().map(|t| t.2).fold(0.0, f32::max);
        let m = sheet(nu, nv, 0.0105, Vec3::Z, |u, v| { let f = u * 64.0; let i = (f as usize).min(63); let (a, b) = (top[i], top[i + 1]); let t = f - i as f32; let (tx, ty, tz) = (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t));
            let cut = ((u - 0.62) / 0.38).max(0.0) * 0.36; let len = 1.0 - cut * 0.62; let w = v * len; let y = lerp(ty, y1 + 0.020 * (u * 7.0).sin(), w); let x = lerp(tx, lerp(-0.300, 0.150, u), w.powf(0.8));
            let ph = 0.15 + u * 3.6 + 0.9 * (u - 0.3) * (u - 0.3) + 0.30 * noise3(vec3(u * 2.0, v * 0.9, 0.3), 19) + 0.22 * v; let fold = 1.0 - 2.0 * (ph * PI).sin().abs().powf(0.75); let own = 0.65 + 0.5 * (ph.floor() * 2.3 + 0.8).sin().abs(); let fold = -fold * own; let z = lerp(tz, zmax.max(0.150) + 0.040 + 0.055 * w, smoothstep(0.0, 0.40, w)) + fold * 0.024 * w.powf(0.55) - 0.05 * (u - 0.45).powi(2) * w; vec3(x, y, z) });
        let m = dye(m, Mat::Fabric, IVORY).map(|v| if v.n().z < 0.0 { v.col = [DEEP[0], DEEP[1], DEEP[2], 255] });
        k.custom(m, false, |p| dangle(p, Mask::Torso, 0.85 * smoothstep(1.36, 1.10, p.y)), 1.2, 3);
    }
    /// The shoulder the camera looks over (right): sleeve, stiff coral leaf, leather and cork carrying pad strapped under the arm. No metal plate here (Art veto).
    fn shoulder(&self, k: &mut Kit) {
        let fr = &self.fr; let cf = |p: Vec3| self.coat(p, false); let up = AP + vec3(0.0, 0.25, 0.0); let cork = rgb(0xC79A63);
        let fl = |p: Vec3| su(fr.torso(p) - 0.022, fr.arm(p) - 0.030, 0.05) - 0.006 - 0.014 * smoothstep(0.03, 0.11, arm_co(p).x);
        let fo = densify(&[vec2(-0.072, 0.052), vec2(0.072, 0.052), vec2(0.078, -0.048), vec2(0.046, -0.084), vec2(-0.078, -0.084)], 0.018);
        k.gear(dye(plate(&fl, SH + AD * 0.050 + AP * 0.08, up, -AD, &fo, &Plate { thick: 0.0095, puff: 0.004, inset: 0.006, rows: 2, lift: 0.0 }), Mat::Fabric, CORAL), Mask::Body, 1.0, 2);
        let pf = |p: Vec3| fl(p) - 0.0105; let po = densify(&[vec2(-0.056, 0.048), vec2(0.056, 0.048), vec2(0.064, 0.010), vec2(0.056, -0.040), vec2(0.028, -0.062), vec2(-0.028, -0.062), vec2(-0.056, -0.040), vec2(-0.064, 0.010)], 0.030);
        k.gear(dye(plate(&pf, SH + AD * 0.020 + AP * 0.08, up, -AD, &po, &Plate { thick: 0.0120, puff: 0.0030, inset: 0.009, rows: 2, lift: 0.0 }), Mat::Leather, HIDE), Mask::Body, 1.0, 2);
        let cp = |p: Vec3| { let c = arm_co(p); pf(p) - 0.0120 + 0.0022 * bump((c.x + 0.012).rem_euclid(0.021) - 0.0105, 0.0032) }; // cork block, grooved so a carried pole does not roll
        k.gear(dye(plate(&cp, SH + AD * 0.018 + AP * 0.09, up, -AD, &densify(&rrect(0.084, 0.076, 0.012, 2), 0.012), &Plate { thick: 0.0080, puff: 0.0010, inset: 0.003, rows: 4, lift: 0.0 }), Mat::Leather, cork), Mask::Body, 0.6, 2);
        let c = arm_pt(0.120, 0.0, 0.0); let sl = |p: Vec3| self.sleeve(p); let g = girdle(&sl, c, AD, 0.14, 24); k.gear(dye(strap(&sl, &g, &Strap { width: 0.026, thick: 0.0060, lift: 0.0045, closed: true, taut: 0.6 }), Mat::Leather, mul_rgb(HIDE, 0.78)), Mask::Body, 0.7, 1);
        let h = |p: Vec3| cf(p) - 0.006; stick(k, &h, buckle(0.030, BRASS), arm_pt(0.120, 0.05, -0.07), vec3(0.35, 0.35, 1.0), AP, Mask::Body, 1);
        // level gauge on the left forearm: painted wood case with a glass vial on a hide bed
        let mx = |v: Vec3| vec3(-v.x, v.y, v.z); let (ad, ap) = (mx(AD), mx(AP)); let (p, n) = touch(&cf, mx(arm_pt(0.335, 0.08, 0.020)), ap + vec3(0.0, 0.0, -0.35)); let x = ad.reject_from(n).normalize_or(Vec3::X); let q = Quat::from_mat3(&Mat3::from_cols(x, n.cross(x), n));
        let mut m = dye(bbox(vec3(0.086, 0.046, 0.010), 0.004, 1).at(vec3(0.0, 0.0, 0.003)), Mat::Leather, mul_rgb(HIDE, 0.70)); m.append(&dye(bbox(vec3(0.068, 0.030, 0.014), 0.004, 1).at(vec3(0.0, 0.0, 0.013)), Mat::WoodPainted, CREAM)); m.append(&dye(tube(&[vec3(-0.024, 0.0, 0.0195), vec3(0.024, 0.0, 0.0195)], &[0.0068], 9), Mat::Plastic, rgb(0x9FD6B4)));
        for x in [-0.029f32, 0.029] { m.append(&dye(bbox(vec3(0.008, 0.020, 0.012), 0.002, 1).at(vec3(x, 0.0, 0.022)), Mat::WoodPainted, CORAL)); } k.stiff(m.rot(q).at(p), p, Mask::Body, 0.8, 1);
        for s in [0.310f32, 0.360] { let c = mx(arm_pt(s, 0.0, 0.0)); let g = girdle(&cf, c, ad, 0.12, 20); k.gear(dye(strap(&cf, &g, &Strap { width: 0.015, thick: 0.0050, lift: 0.0030, closed: true, taut: 0.6 }), Mat::Leather, HIDE), Mask::Body, 0.5, 1) }
    }
    fn furniture(&self, k: &mut Kit) {
        let cf = |p: Vec3| self.coat(p, false); let all = |p: Vec3| cf(p).min(self.hem_panels(p, false)); 
        for y in [1.360f32, 1.215, 1.130, 0.985, 0.915] { let (p, n) = touch(&all, vec3(-0.002, y, -0.16), Vec3::NEG_Z); k.stiff(button(0.0115, Mat::Plastic, CREAM).rot(facez(n, Vec3::Y)).at(p), p, if y < 1.0 { Mask::Coat2 } else { Mask::Torso }, 0.5, 1) }
        pocket(k, &cf, vec3(-0.112, 1.262, -0.15), vec3(-0.35, 0.0, -1.0), Vec3::Y, 0.088, 0.096, Mat::Fabric, INK, Some((INK, CREAM)), Mask::Torso);
        for x in [1.0f32, -1.0] { pocket(k, &all, vec3(0.125 * x, 0.945, -0.13), vec3(0.50 * x, 0.0, -1.0), Vec3::Y, 0.100, 0.096, Mat::Fabric, INK, Some((INK, CREAM)), Mask::Coat2) }
        { let (p, n) = touch(&cf, vec3(0.112, 1.405, -0.15), vec3(0.30, 0.30, -1.0)); k.stiff(mark(0.044, CREAM).rot(facez(n, Vec3::Y)).at(p), p, Mask::Torso, 0.1, 0) }
        belt(k, &cf, BELT, 0.056, Mat::Leather, HIDE, BRASS, Mask::Torso);
        let sf = |p: Vec3| cf(p).min(self.cape_yoke(p)); k.gear(dye(strap(&sf, &self.sling, &Strap { width: 0.046, thick: 0.0065, lift: 0.0, closed: false, taut: 0.6 }), Mat::Leather, HIDE), Mask::Torso, 1.0, 2);
        let h = |p: Vec3| cf(p) - 0.006; stick(k, &h, buckle(0.046, BRASS).rz(0.9), vec3(0.0, 1.290, -0.18), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1);
        let sk = |p: Vec3| all(p) - 0.008;
        hang(k, &sk, pouch(0.092, 0.110, 0.048, Mat::Leather, HIDE, mul_rgb(HIDE, 0.78), BRASS).at(vec3(0.0, -0.030, 0.004)), vec3(0.19, BELT, 0.0), vec3(1.0, 0.0, 0.10), Mask::Torso, 2);
        hang(k, &sk, pouch(0.130, 0.150, 0.046, Mat::Leather, mul_rgb(HIDE, 0.86), mul_rgb(HIDE, 0.66), BRASS).rx(-0.10).at(vec3(0.0, -0.045, 0.014)), vec3(-0.18, BELT - 0.015, 0.045), vec3(-0.95, 0.0, 0.30), Mask::Torso, 3);
        { let (p, _) = touch(&sk, vec3(-0.165, BELT - 0.015, -0.075), vec3(-1.0, 0.0, -0.45)); let p = p + vec3(-0.022, 0.0, -0.006); let mut m = dye(lathe(&[vec2(0.0, -0.070), vec2(0.004, -0.060), vec2(0.0210, -0.024), vec2(0.0220, -0.010), vec2(0.014, 0.002), vec2(0.008, 0.007), vec2(0.008, 0.019), vec2(0.0, 0.021)], 14).at(p - Vec3::Y * 0.150), Mat::MetalBare, BRASS);
            m.append(&dye(cord(&[p, p + vec3(-0.004, -0.070, 0.0), p - Vec3::Y * 0.131], 0.0030, 6), Mat::Fabric, CORAL)); k.custom(m, false, |q| dangle(q, Mask::Coat, 0.7 * smoothstep(p.y, p.y - 0.10, q.y)), 0.9, 1); }
        for (i, c) in [CORAL, CREAM, HIDE].iter().enumerate() { let (p, n) = touch(&cf, vec3(-0.134 + 0.019 * i as f32, 1.318, -0.15), vec3(-0.35, 0.0, -1.0)); let p = p + n * 0.008; let t = vec3(0.05 - 0.05 * i as f32, 1.0, 0.0).normalize(); let l = [0.034f32, 0.022, 0.030][i];
            let mut m = dye(tube(&[p - t * 0.024, p + t * l], &[0.0055], 6), Mat::WoodPainted, *c); m.append(&dye(cylinder(0.0055, 0.0008, 0.014, 6, 0.0).rot(Quat::from_rotation_arc(Vec3::Y, t)).at(p + t * l), Mat::WoodPainted, CREAM)); k.stiff(m, p, Mask::Torso, 0.4, 1) }
    }
    /// Folded ranging tripod, the bold back shape: head low on the right hip, feet splayed above the left shoulder. It lies on the cape and traps it.
    fn tripod(&self, k: &mut Kit) {
        let (a, b) = (vec3(0.240, 0.955, 0.258), vec3(-0.265, 1.770, 0.236)); let d = (b - a).normalize(); let side = d.cross(Vec3::Z).normalize(); let mut m = MeshData::new(); let len = a.distance(b);
        for (o, z, l) in [(-1.0f32, 0.0f32, 1.0f32), (1.0, 0.004, 0.950), (0.0, 0.042, 1.050)] { let at = |t: f32| { let sp = lerp(0.030, 0.092, smoothstep(0.60, 1.0, t)); a + d * len * t + side * o * sp + Vec3::Z * (z * lerp(1.0, 1.9, smoothstep(0.60, 1.0, t))) }; let (p0, pm, p1) = (at(0.06), at(0.60), at(l));
            m.append(&ranging_pole(p0, pm, Vec3::Z, 0.035, 0.028, 0.080, Mat::WoodPainted, [CREAM, CORAL, DEEP])); m.append(&ranging_pole(pm - d * 0.012, p1, Vec3::Z, 0.028, 0.023, 0.066, Mat::WoodPainted, [CREAM, CORAL, DEEP]));
            let e = (p1 - pm).normalize(); let q = Quat::from_rotation_arc(Vec3::Y, e); m.append(&dye(beam(pm - d * 0.036, pm + e * 0.026, Vec3::Z, 0.046, 0.039), Mat::GunMetal, STEEL)); m.append(&dye(cylinder(0.0085, 0.0085, 0.028, 6, 0.0).rx(PI * 0.5).at(pm + Vec3::Z * 0.018), Mat::MetalBare, BRASS));
            m.append(&dye(cylinder(0.0190, 0.0190, 0.044, 8, 0.0).rot(q).at(p1 - e * 0.026), Mat::GunMetal, STEEL)); m.append(&dye(cylinder(0.0135, 0.0025, 0.078, 8, 0.0).rot(q).at(p1 + e * 0.014), Mat::MetalBare, rgb(0xB9C4C6))); m.append(&dye(cylinder(0.0255, 0.0255, 0.0070, 9, 0.0).rot(q).at(p1 + e * 0.014), Mat::GunMetal, STEEL)); }
        let mid = Vec3::Z * 0.014; let q = Quat::from_rotation_arc(Vec3::Y, d); m.append(&dye(lathe(&[vec2(0.0, -0.040), vec2(0.030, -0.040), vec2(0.036, -0.032), vec2(0.036, -0.010), vec2(0.066, -0.005), vec2(0.072, 0.004), vec2(0.072, 0.026), vec2(0.062, 0.036), vec2(0.040, 0.041), vec2(0.0, 0.041)], 16).rot(q).at(a + mid), Mat::GunMetal, STEEL));
        for t in [0.24f32, 0.50] { let c = a + d * len * t + mid; let g: Vec<Vec3> = (0..=14).map(|i| { let an = i as f32 / 14.0 * TAU; c + side * an.cos() * 0.064 + Vec3::Z * (an.sin() * 0.044) }).collect(); m.append(&dye(loft(&g, |_, a| vec2(a.cos() * 0.016, a.sin() * 0.0045), 6), Mat::Leather, HIDE)); }
        k.stiff(m, vec3(0.0, 1.33, 0.14), Mask::Torso, 5.0, 3);
    }
}
fn face_y(n: Vec3) -> Quat { super::sculpt::face(n, Vec3::Y) }
/// Dense sculpt: no reduction, fine relief on, no LODs.
pub fn high() -> Kit { Datum::new().kit(true, true) }
