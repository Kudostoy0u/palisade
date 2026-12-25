//! Hero Datum: assembly. `kit(false, ..)` is the game mesh (LOD0 15-25k), `kit(true, ..)` the dense sculpt for judging form and for baking.
use super::{hair::*, hero::*, hero_low::HEM, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{si, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const IVORY: Rgb = [0xE9, 0xDC, 0xC2];
const CORAL: Rgb = [0xEE, 0x63, 0x45];
const INK: Rgb = [0x47, 0x54, 0x77];
const DEEP: Rgb = [0x26, 0x34, 0x5A];
const DRIFT: Rgb = [0x6E, 0x5A, 0x44];
const BRASS: Rgb = [0xD9, 0x99, 0x3A];
const CREAM: Rgb = [0xF1, 0xE6, 0xCE];
const HIDE: Rgb = [0x9A, 0x62, 0x36];
/// Gloves and pole holder: 30 % darker than belts and straps, so the hand stands off the sleeve.
const DARK_HIDE: Rgb = [0x6C, 0x45, 0x26];
const STEEL: Rgb = [0x4A, 0x54, 0x68];

/// The point of a surface below `p`. Gear that takes its weights there moves exactly like the cloth it lies on.
pub fn foot(f: &Field, p: Vec3) -> Vec3 { let mut q = p; for _ in 0..3 { let e = 0.003; let d = f(q); let g = vec3(f(q + Vec3::X * e) - d, f(q + Vec3::Y * e) - d, f(q + Vec3::Z * e) - d); q -= g.normalize_or_zero() * d } q }

impl Datum {
    /// Coral canvas yoke the cape hangs from: 14 mm of padded cloth over the left shoulder and upper back, right end cut at 45 degrees.
    pub fn cape_yoke(&self, p: Vec3) -> f32 {
        let c = self.coat(p, false); if c > 0.06 { return c } let y = p.y; let back = smoothstep(-0.05, 0.03, p.z); let open = smoothstep(0.015, 0.060, p.z); let edge = lerp(1.395, Self::cape_edge(p.x), back); let arm = arm_co(ax(p)).x - 0.088;
        let g = (edge - y).max(p.x - lerp(-0.095, 0.115 - (y - 1.33).max(0.0) * 0.25, open)); let g = if p.x < 0.0 { g.max(arm) } else { g }; let r = vec2(p.x, p.z - 0.012).length(); let g = g.max(0.136 - r);
        let hem = 0.0036 * bump(g + 0.009, 0.0080); // a thick hide does not copy the sleeve's folds: a calm surface of its own, nowhere closer than 12 mm to the coat
        let o = su(self.coat_folds(p, false, 0.12) - 0.0140, c - 0.0120, 0.010); si((o - hem).max(-(o + 0.0300)), g, 0.005)
    }
    /// `skirt`: include stand-ins for the simulated cloth (cape and coat hem); off when pal_cloth supplies them.
    pub fn kit(&self, high: bool, skirt: bool) -> Kit {
        let mut k = Kit::default(); let hd = &self.head; let fine = high; let s = if high { 0.42 } else { 1.0 }; let n = |lo: usize, hi: usize| if high { hi } else { lo }; let rub = rgb(0xFFF8E8);
        let mk = |lo: Vec3, hi: Vec3, cell: f32, tris: usize, imp: f32, f: &Field| { let m = nets(lo, hi, cell * s, cell * 0.5 * s, f); if high { m } else { reduce(&m, tris, &|_| imp) } };
        let hf = self.hair_at(fine); let mut m = hd.mesh(1.47, n(2040, 60000)); if !high { m.idx = deep_cut(&m, &hf, 0.0035); m = m.compact() } // no scalp deep under the hair
         m.idx = m.idx.chunks_exact(3).filter(|t| !t.iter().all(|&i| m.verts[i as usize].pos[1] < 1.4725)).flatten().copied().collect(); k.cloth(m, Mask::Neck, 2.2, 3); hd.features(&mut k);
        let flow = self.hair_flow(); let (lo, hi) = head_box(); wear(&mut k, hair_mesh_on(hd, &hf, lo, hi, 0.0026 * s, n(1780, 110000), rgb(0x9C9792)).map(|v| { let c = Self::hair_tone(v.p(), [v.col[0], v.col[1], v.col[2]]); let c = mix_rgb(c, mul_rgb(rgb(0xD8D2C8), v.col[0] as f32 / 156.0), 0.55 * smoothstep(0.45, 1.0, flow(v.p()).1)); v.col[..3].copy_from_slice(&c) }), 1.0, 3); wear(&mut k, self.locks(rgb(0xA6A29F)), 1.0, 3);
        k.cloth(set_paint(mk(vec3(-0.14, 1.42, -0.13), vec3(0.14, 1.59, 0.15), 0.0052, 640, 0.3, &|p| self.knit(p, fine)), Mat::Knit, rgb(0xD8B27A)), Mask::Collar, 1.0, 3);
        // ---- coat
        let coat = |p: Vec3| self.coat(p, fine); let m = nets(vec3(-0.68, 0.98, -0.26), vec3(0.68, 1.58, 0.28), 0.0066 * s, 0.0033 * s, &coat); let m = if high { m } else { cull_inside(m, &|p| self.cape_yoke(p).min(under_leaf(p)), 0.008) }; // nothing under the shoulder piece and the pad, they never come off
        // triangles go where cloth bends or is looked at (elbows, sleeves, breast yoke); the back under the cape gets next to none
        let m = if high { m } else { reduce(&m, 1840, &|p| { let c = arm_co(ax(p)); if c.x > 0.06 && c.y > -0.14 { 0.34 - 0.04 * smoothstep(0.10, 0.16, c.x) + 0.45 * bump(c.x - ELBOW, 0.065) + 0.18 * smoothstep(0.390, 0.410, c.x) } else if p.z > 0.02 && p.x < 0.05 && p.y < 1.36 { 0.05 } else if p.z < 0.0 && p.y > 1.33 { 0.34 } else { 0.20 } }) };
        let m = paint_zones(m, Mat::Fabric, INK, &[zone(Mat::Fabric, DEEP, |p| self.yoke(p)), zone(Mat::Fabric, IVORY, |p| self.cuff(p))]); k.cloth(worn(m, &coat, 5, 0.14, rgb(0x8FA0C6)), Mask::Coat2, 1.1, 3);
        let yf = |p: Vec3| self.cape_yoke(p); let m = nets(vec3(-0.44, 1.24, -0.24), vec3(0.19, 1.64, 0.29), 0.0052 * s, 0.0026 * s, &yf); let m = cull_inside(m, &|p| self.coat(p, false), 0.004); let m = if high { m } else { reduce(&m, 700, &|_| 0.35) }; k.cloth(worn(set_paint(m, Mat::Fabric, CORAL), &yf, 8, 0.12, rgb(0xFFB49C)), Mask::Body, 1.0, 3);
        // out on the shoulder the whole ring turns with the arm; with its underside left on the chest the rolled edge crumples as soon as the arm hangs
        if let Some(p) = k.parts.last_mut() { p.m.skin = p.m.verts.iter().map(|v| { let q = v.p(); let (mut w, arm) = (weigh(q, Mask::Body), weigh(q, Mask::Arm)); let t = smoothstep(0.150, 0.215, -q.x); for (a, b) in w.iter_mut().zip(arm.iter()) { *a = lerp(*a, *b, t) } pack(&w) }).collect() }
        if skirt {
            let f = |p: Vec3| self.hem_panels(p, fine); let m = nets(vec3(-0.27, HEM - 0.03, -0.20), vec3(0.27, 1.07, 0.24), 0.0062 * s, 0.0031 * s, &f); let m = cull_inside(m, &|p| self.trousers(p, false), 0.003); let m = if high { m } else { reduce(&m, 600, &|_| 0.22) }; let m = m.map(|v| { let n = v.n(); let lining = vec2(n.x, n.z).dot(vec2(v.pos[0], v.pos[2]).normalize_or_zero()) < -0.45 && v.pos[1] < 1.03 && (v.pos[2] > 0.0 || v.pos[0].abs() > 0.040); let c = if lining { DEEP } else { INK }; v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Fabric as u8 }); k.cloth(worn(m, &f, 7, 0.14, rgb(0x8FA0C6)), Mask::Coat2, 1.0, 3);
            k.tag("hem");
            // a short stiff hem: only a quarter of the tail swing, the rest stays with the hips, so its corner never kicks out past the cape
            if let Some(p) = k.parts.last_mut() { use pal_core::skeleton::J; p.m.skin = p.m.verts.iter().map(|v| { let mut w = weigh(v.p(), Mask::Coat2); for j in [J::Back1, J::Back2, J::Back3] { let t = w[j as usize] * 0.75; w[j as usize] -= t; w[J::Hips as usize] += t } pack(&w) }).collect() }
            self.cape(&mut k, high); k.tag("cape") }
        // ---- legs
        let tf = |p: Vec3| self.trousers(p, fine); let m = mk(vec3(-0.27, 0.385, -0.20), vec3(0.27, 1.06, 0.22), 0.0082, 1200, 0.22, &tf); let m = if high { m } else { cull_inside(m, &|p| if p.y > 1.015 { self.coat(p, false) } else { 1.0 }, 0.005) }; let m = paint_zones(m, Mat::Fabric, DRIFT, &[zone(Mat::Leather, mul_rgb(HIDE, 0.80), |p| self.knee(p))]); k.cloth(worn(m, &tf, 4, 0.18, rgb(0xC8B08C)), Mask::Body, 1.0, 3);
        let gf = |p: Vec3| self.gaiter(p, fine); let m = mk(vec3(0.02, 0.06, -0.20), vec3(0.23, 0.50, 0.14), 0.0066, 410, 0.2, &gf); k.cloth(both(worn(set_paint(m, Mat::Fabric, IVORY), &gf, 9, 0.16, rub)), Mask::Leg, 1.0, 3);
        let of = |p: Vec3| self.boots(p); let m = mk(vec3(0.030, 0.0, -0.250), vec3(0.215, 0.215, 0.130), 0.0048, 360, 0.25, &of); let dark = mul_rgb(HIDE, 0.62);
        let m = paint_zones(m, Mat::Leather, HIDE, &[zone(Mat::Leather, dark, Self::toe_cap), zone(Mat::Leather, dark, Self::heel_cap)]); k.cloth(both(worn(m, &of, 3, 0.2, rgb(0xC48C58))), Mask::Boot, 1.0, 3);
        let m = mk(vec3(0.030, -0.008, -0.250), vec3(0.215, 0.066, 0.130), 0.0046, 240, 0.12, &|p| self.boot.sole_f(p)); k.cloth(both(set_paint(m, Mat::Rubber, rgb(0x3A3340))), Mask::Boot, 0.8, 3);
        for x in [1.0f32, -1.0] {
            for (y, w) in [(0.395f32, 0.020f32), (0.205, 0.022)] { let r = girdle(&gf, vec3(leg_x(y) * x, y, 0.010), Vec3::Y, 0.13, 14); k.gear(dye(strap(&gf, &r, &Strap { width: w, thick: 0.0050, lift: 0.0, closed: true, taut: 0.6 }), Mat::Leather, HIDE), Mask::Leg, 0.6, 1); let h = |p: Vec3| gf(p) - 0.004; stick(&mut k, &h, buckle(0.021, BRASS), vec3((leg_x(y) + 0.10) * x, y, -0.035), vec3(x, 0.0, -0.45), Vec3::Y, Mask::Leg, 0); }
            let at = |i: usize, o: f32| touch(&gf, vec3((leg_x(0.3) + 0.09) * x, 0.236 + 0.0325 * i as f32, 0.012 + o), vec3(x, 0.0, 0.12)); let mut m = MeshData::new(); // side lacing up the calf
            for i in 0..5 { for o in [-0.011f32, 0.011] { let (e, n) = at(i, o); m.append(&dye(lathe(&[vec2(0.0048, -0.001), vec2(0.0048, 0.0014), vec2(0.0, 0.0018)], 5).rot(face_y(n)).at(e), Mat::MetalBare, BRASS)); if i < 4 { let (e2, n2) = at(i + 1, -o); m.append(&dye(cord(&[e + n * 0.002, (e + e2) * 0.5 + n * 0.0045, e2 + n2 * 0.002], 0.0018, 3), Mat::Fabric, CORAL)); } } }
            k.gear(m, Mask::Leg, 0.4, 0); }
        gloves(&mut k, self.fr.b.hand, Mat::Leather, DARK_HIDE, Some(mul_rgb(DARK_HIDE, 0.66)), 0.060, mul_rgb(DARK_HIDE, 0.80), n(1060, 60000));
        self.shoulder(&mut k); self.furniture(&mut k); self.tripod(&mut k, high); k.tag("bundle"); k
    }
    /// For people in vehicles: no cape, no pole bundle, no skirt with its pockets and buttons (thighs hide its front, a seat cuts its back). `k` is a full `kit(_, true)`.
    pub fn seated(k: &Kit) -> Kit { k.less(&["cape", "bundle", "hem", "hem_trim"]) }
    /// Without the modelled cape and skirt, for pal_cloth's moving ones: what `kit(_, false)` gives.
    pub fn bare(k: &Kit) -> Kit { k.less(&["cape", "hem"]) }
    /// Stand-in cape: a thick canvas sheet falling from the yoke in broad folds, lower right corner cut at 45 degrees.
    fn cape(&self, k: &mut Kit, high: bool) {
        let (ba, bb) = self.bundle(); let bd = (bb - ba).normalize(); let near = move |x: f32, y: f32| { let t = ((y - ba.y) / bd.y).max(-0.06); let c = ba + bd * t; let e = vec2(bd.x, bd.y).normalize(); (((x - c.x) * e.y - (y - c.y) * e.x).abs(), c.z) }; let all = |p: Vec3| self.coat(p, false).min(self.hem_panels(p, false)).min(self.trousers(p, false));
        let cf = |p: Vec3| self.coat(p, false); let (nu, nv) = if high { (161, 121) } else { (19, 9) }; let y1 = 0.745f32;
        let top: Vec<(f32, f32, f32)> = (0..=64).map(|i| { let x = lerp(-0.172, 0.105, i as f32 / 64.0); let y = Self::cape_edge(x) + 0.010; (x, y, over(&cf, x, y, 1.0, 0.004).z) }).collect(); let zmax = top.iter().map(|t| t.2).fold(0.0, f32::max);
        let m = sheet(nu, nv, 0.0105, Vec3::Z, |u, v| { let f = u * 64.0; let i = (f as usize).min(63); let (a, b) = (top[i], top[i + 1]); let t = f - i as f32; let (tx, ty, tz) = (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t));
            let cut = ((u - 0.62) / 0.38).max(0.0) * 0.36; let len = 1.0 - cut * 0.62; let w = v * len; let y = lerp(ty, y1 + 0.020 * (u * 7.0).sin(), w); let x = lerp(tx, lerp(-0.222, 0.150, u), w.powf(0.8));
            let ph = 0.15 + u * 3.6 + 0.9 * (u - 0.3) * (u - 0.3) + 0.30 * noise3(vec3(u * 2.0, v * 0.9, 0.3), 19) + 0.22 * v; let fold = 1.0 - 2.0 * (ph * PI).sin().abs().powf(0.75); let own = 0.65 + 0.5 * (ph.floor() * 2.3 + 0.8).sin().abs(); let fold = -fold * own; let z = lerp(tz, zmax.max(0.145) + 0.024 + 0.040 * w, smoothstep(0.0, 0.40, w)) + fold * 0.024 * w.powf(0.55) - 0.05 * (u - 0.45).powi(2) * w; let (d, bz) = near(x, y); let k = smoothstep(0.170, 0.070, d); let under = over(&all, x, y, 1.0, 0.007).z; let z = lerp(z, z.min(bz - 0.040).max(under), k); vec3(x, y, z.max(under)) });
        let m = dye(m, Mat::Fabric, IVORY).map(|v| if v.n().z < 0.0 { v.col = [DEEP[0], DEEP[1], DEEP[2], 255] });
        k.custom(m, false, |p| dangle(p, Mask::Torso, 0.85 * smoothstep(1.36, 1.10, p.y) * smoothstep(0.070, 0.210, near(p.x, p.y).0)), 1.2, 3);
    }
    /// The shoulder the camera looks over (right): sleeve, stiff coral leaf, leather and cork carrying pad strapped under the arm. No metal plate here (Art veto).
    fn shoulder(&self, k: &mut Kit) {
        let cf = |p: Vec3| self.coat(p, false); let up = AP + vec3(0.0, 0.25, 0.0); let cork = rgb(0xC79A63);
        // three thin layers that saddle the shoulder: the leaf 2 mm off the padded coat, hide and cork on it and nowhere past its edge; each moves exactly like the cloth right below it
        let fl = |p: Vec3| self.coat_folds(p, false, 0.12) - 0.002; let below = |p: Vec3| weigh(foot(&fl, p), Mask::Coat2);
        let mid = SH + AD * 0.022 + AP * 0.09; let core = below(mid); let r = up.cross(-AD).normalize(); let u = (-AD).cross(r);
        let saddle = |p: Vec3| { let mut w = core; let q = p - mid; let t = smoothstep(0.52, 0.96, (q.dot(r).abs() / 0.078).max(q.dot(u).max(q.dot(u) * -0.80) / 0.074)); for (a, b) in w.iter_mut().zip(below(p)) { *a = lerp(*a, b, t) } w };
        let fo = densify(&[vec2(-0.034, 0.082), vec2(0.034, 0.082), vec2(0.060, 0.068), vec2(0.076, 0.036), vec2(0.078, -0.048), vec2(0.046, -0.084), vec2(-0.078, -0.084), vec2(-0.076, 0.036), vec2(-0.060, 0.068)], 0.018);
        // the edge towards the neck is tucked in: the coat bends in larger steps than the thin leaf
        let tucked = |p: Vec3| { let q = p - mid; fl(p) + 0.0060 * smoothstep(0.022, 0.056, q.dot(u)) + 0.0025 * smoothstep(0.055, 0.078, q.dot(r).abs()) };
        k.custom(dye(plate(&tucked, SH + AD * 0.050 + AP * 0.08, up, -AD, &fo, &Plate { thick: 0.0070, puff: 0.0030, inset: 0.006, rows: 2, lift: 0.0 }), Mat::Fabric, CORAL), false, saddle, 1.0, 2);
        let pf = |p: Vec3| fl(p) - 0.0080; let po = densify(&[vec2(-0.046, 0.044), vec2(0.046, 0.044), vec2(0.062, 0.010), vec2(0.056, -0.040), vec2(0.028, -0.062), vec2(-0.028, -0.062), vec2(-0.056, -0.040), vec2(-0.062, 0.010)], 0.030);
        // leaf, hide and cork share one stiff middle and one soft rim, so no layer can sink into the next
        k.custom(dye(plate(&pf, SH + AD * 0.024 + AP * 0.08, up, -AD, &po, &Plate { thick: 0.0085, puff: 0.0025, inset: 0.009, rows: 2, lift: 0.0 }), Mat::Leather, HIDE), false, saddle, 1.0, 2);
        // cork block with a straight edge; grooves inside it keep a carried pole from rolling
        let cp = |p: Vec3| { let q = p - mid; let rim = (0.042 - q.dot(r).abs()).min(0.038 - q.dot(u).abs()); pf(p) - 0.0085 + 0.0022 * bump((arm_co(p).x + 0.012).rem_euclid(0.021) - 0.0105, 0.0032) * smoothstep(0.003, 0.010, rim) };
        k.custom(dye(plate(&cp, mid, up, -AD, &densify(&rrect(0.084, 0.076, 0.012, 2), 0.012), &Plate { thick: 0.0070, puff: 0.0010, inset: 0.003, rows: 4, lift: 0.0 }), Mat::Leather, cork), false, |_| core, 0.6, 2);
        // the arm strap runs over the leaf's lower end and holds it down
        let across = up.cross(-AD).normalize(); let over_leaf = |p: Vec3| { let side = ((p - SH).dot(across).abs() - 0.074).max(0.0); self.sleeve(p).min(fl(p) - 0.0085 + 1.0 * side + 2.0 * (0.012 - arm_co(p).y).max(0.0)) };
        let c = arm_pt(0.120, 0.0, 0.0); let g = girdle(&over_leaf, c, AD, 0.14, 22); k.custom(dye(strap(&over_leaf, &g, &Strap { width: 0.026, thick: 0.0060, lift: 0.0015, closed: true, taut: 0.25 }), Mat::Leather, mul_rgb(HIDE, 0.78)), false, below, 0.7, 1);
        let h = |p: Vec3| over_leaf(p) - 0.006; stick(k, &h, buckle(0.030, BRASS), arm_pt(0.120, 0.05, -0.07), vec3(0.35, 0.35, 1.0), AP, Mask::Body, 1);
        // level gauge on the left forearm: painted wood case with a glass vial on a hide bed. It sits where the forearm no longer bends (6 cm past the elbow), or its straps hang off the bent arm as rings
        let mx = |v: Vec3| vec3(-v.x, v.y, v.z); let (ad, ap) = (mx(AD), mx(AP)); let (p, n) = touch(&cf, mx(arm_pt(0.366, 0.08, 0.020)), ap + vec3(0.0, 0.0, -0.35)); let x = ad.reject_from(n).normalize_or(Vec3::X); let q = Quat::from_mat3(&Mat3::from_cols(x, n.cross(x), n));
        let mut m = dye(bbox(vec3(0.086, 0.046, 0.010), 0.004, 1).at(vec3(0.0, 0.0, 0.003)), Mat::Leather, mul_rgb(HIDE, 0.70)); m.append(&dye(bbox(vec3(0.068, 0.030, 0.014), 0.004, 1).at(vec3(0.0, 0.0, 0.013)), Mat::WoodPainted, CREAM)); m.append(&dye(tube(&[vec3(-0.024, 0.0, 0.0195), vec3(0.024, 0.0, 0.0195)], &[0.0068], 9), Mat::Plastic, rgb(0x9FD6B4)));
        for x in [-0.029f32, 0.029] { m.append(&dye(bbox(vec3(0.008, 0.020, 0.012), 0.002, 1).at(vec3(x, 0.0, 0.022)), Mat::WoodPainted, CORAL)); } k.stiff(m.rot(q).at(p), p, Mask::Body, 0.8, 1);
        for s in [0.346f32, 0.386] { let c = mx(arm_pt(s, 0.0, 0.0)); let g = girdle(&cf, c, ad, 0.12, 20); k.custom(dye(strap(&cf, &g, &Strap { width: 0.015, thick: 0.0050, lift: 0.0012, closed: true, taut: 0.15 }), Mat::Leather, HIDE), false, |p| weigh(foot(&cf, p), Mask::Coat2), 0.5, 1) }
    }
    fn furniture(&self, k: &mut Kit) {
        let cf = |p: Vec3| self.coat(p, false); let all = |p: Vec3| cf(p).min(self.hem_panels(p, false)); 
        for y in [1.360f32, 1.215, 1.130, 0.985, 0.915] { let from = k.parts.len(); let (p, n) = touch(&all, vec3(-0.002, y, -0.16), Vec3::NEG_Z); k.stiff(button_n(0.0115, Mat::Plastic, CREAM, 10).rot(facez(n, Vec3::Y)).at(p + n * if y > 1.3 { 0.0055 } else { 0.0 }), p, if y < 1.0 { Mask::Coat2 } else { Mask::Torso }, 0.5, 1) ; if y < 1.0 { k.tag_from(from, "hem_trim") } }
        pocket(k, &cf, vec3(-0.112, 1.262, -0.15), vec3(-0.35, 0.0, -1.0), Vec3::Y, 0.088, 0.096, Mat::Fabric, INK, Some((INK, CREAM)), Mask::Torso);
        let from = k.parts.len();
        for x in [1.0f32, -1.0] { pocket(k, &all, vec3(0.125 * x, 0.945, -0.13), vec3(0.50 * x, 0.0, -1.0), Vec3::Y, 0.100, 0.096, Mat::Fabric, INK, Some((INK, CREAM)), Mask::Coat2) }
        k.tag_from(from, "hem_trim");
        { let (p, n) = touch(&cf, vec3(0.112, 1.405, -0.15), vec3(0.30, 0.30, -1.0)); k.stiff(mark(0.044, CREAM).rot(facez(n, Vec3::Y)).at(p), p, Mask::Torso, 0.1, 0) }
        let bf = |p: Vec3| cf(p).min(self.hem_panels(p, false)) - 0.0030; // clears the skirt pinned under it: its edge came through as small teeth
        belt(k, &bf, BELT, 0.056, Mat::Leather, HIDE, BRASS, Mask::Torso);
        let sf = |p: Vec3| cf(p).min(self.cape_yoke(p)); k.custom(dye(strap(&sf, &self.sling, &Strap { width: 0.046, thick: 0.0065, lift: 0.0, closed: false, taut: 0.6 }), Mat::Leather, HIDE), false, |p| weigh(foot(&cf, p), Mask::Torso), 1.0, 2);
        let h = |p: Vec3| cf(p) - 0.006; stick(k, &h, buckle(0.046, BRASS).rz(0.9), vec3(0.0, 1.290, -0.18), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1);
        let sk = |p: Vec3| all(p) - 0.008;
        hang(k, &sk, pouch(0.092, 0.110, 0.048, Mat::Leather, HIDE, mul_rgb(HIDE, 0.78), BRASS).at(vec3(0.0, -0.030, 0.004)), vec3(0.19, BELT, 0.0), vec3(1.0, 0.0, 0.10), Mask::Torso, 2);
        hang(k, &sk, pouch(0.130, 0.150, 0.046, Mat::Leather, mul_rgb(HIDE, 0.86), mul_rgb(HIDE, 0.66), BRASS).rx(-0.10).at(vec3(0.0, -0.045, 0.014)), vec3(-0.18, BELT - 0.015, 0.045), vec3(-0.95, 0.0, 0.30), Mask::Torso, 3);
        { let (p, _) = touch(&sk, vec3(-0.165, BELT - 0.015, -0.075), vec3(-1.0, 0.0, -0.45)); let low = touch(&sk, vec3(p.x, p.y - 0.085, p.z), vec3(-1.0, 0.0, -0.45)).0 + vec3(-0.031, 0.0, -0.013); let p = p + vec3(-0.012, 0.0, -0.005); let mut m = dye(lathe(&[vec2(0.0, -0.070), vec2(0.004, -0.060), vec2(0.0210, -0.024), vec2(0.0220, -0.010), vec2(0.014, 0.002), vec2(0.008, 0.007), vec2(0.008, 0.019), vec2(0.0, 0.021)], 14).at(low), Mat::MetalBare, BRASS);
            m.append(&dye(cord(&[p, p.lerp(low, 0.5) + vec3(-0.004, 0.004, 0.0), low + Vec3::Y * 0.019], 0.0030, 6), Mat::Fabric, CORAL)); k.custom(m, false, |q| dangle(q, Mask::Coat, 0.45 * smoothstep(p.y, p.y - 0.10, q.y)), 0.9, 1); }
        for (i, c) in [CORAL, CREAM, HIDE].iter().enumerate() { let (p, n) = touch(&cf, vec3(-0.134 + 0.019 * i as f32, 1.318, -0.15), vec3(-0.35, 0.0, -1.0)); let p = p + n * 0.008; let t = vec3(0.05 - 0.05 * i as f32, 1.0, 0.0).normalize(); let l = [0.034f32, 0.022, 0.030][i];
            let mut m = dye(tube(&[p - t * 0.024, p + t * l], &[0.0055], 6), Mat::WoodPainted, *c); m.append(&dye(cylinder(0.0055, 0.0008, 0.014, 6, 0.0).rot(Quat::from_rotation_arc(Vec3::Y, t)).at(p + t * l), Mat::WoodPainted, CREAM)); k.stiff(m, p, Mask::Torso, 0.4, 1) }
    }
    /// Three ranging poles, the bold back shape: steel points down through the holder on the right hip, blunt heads of three lengths above the left shoulder, one with a sighting prism. They lie on the cape and trap it.
    /// Axis of the pole bundle, foot to tips. Both ends slide towards the back until the poles touch the cape yoke above and the coat over the hip below, one cape thickness off.
    pub fn bundle(&self) -> (Vec3, Vec3) {
        let (mut a, mut b) = (vec3(0.194, 1.0235, 0.300), vec3(-0.205, 1.640, 0.300)); let body = |p: Vec3| { let c = self.coat(p, false) - 0.020 * smoothstep(1.28, 1.33, p.y); if p.y < 1.07 { c.min(self.hem_panels(p, false)) } else { c } }; let head = |p: Vec3| self.head.skull(p).min(self.knit(p, false));
        let gap = |a: Vec3, b: Vec3, t0: f32, t1: f32| (0..=24).map(|i| { let t = lerp(t0, t1, i as f32 / 24.0); let c = a.lerp(b, t); let side = lerp(0.045, 0.080, smoothstep(0.60, 1.0, t)); [-side, 0.0, side].iter().map(|x| { let p = c + vec3(*x * 0.85, *x * 0.53, 0.0); (body(p) - if t < 0.08 { 0.046 } else if t < 0.22 { 0.036 } else { 0.046 }).min(head(p) - 0.050) }).fold(f32::MAX, f32::min) }).fold(f32::MAX, f32::min);
        for _ in 0..40 { let g = gap(a, b, 0.0, 0.24); a.z -= g.clamp(-0.02, 0.02) * 0.7; let g = gap(a, b, 0.24, 1.0); b.z -= g.clamp(-0.02, 0.02) * 0.7; b.z = b.z.clamp(0.08, 0.245); a.z = a.z.clamp(0.08, 0.30) }
        for _ in 0..20 { let g = gap(a, b, 0.0, 1.0); if g < 0.0 { a.z = (a.z - g).min(0.30) } } (a, b)
    }
    fn tripod(&self, k: &mut Kit, high: bool) { let (ps, ls) = if high { (24, 28) } else { (8, 12) }; // round in the sculpt, so the bake shades the game's poles round
        let (a, b) = self.bundle(); let d = (b - a).normalize(); let side = d.cross(Vec3::Z).normalize(); let mut m = MeshData::new(); let len = a.distance(b);
        for (o, z, l, prism) in [(-1.0f32, 0.0f32, 0.890f32, false), (1.0, 0.004, 0.955, false), (0.0, 0.042, 0.995, true)] { let at = |t: f32| { let sp = lerp(0.030, 0.050, smoothstep(0.60, 1.0, t)); a + d * len * t + side * o * sp + Vec3::Z * (z * lerp(1.0, 1.6, smoothstep(0.60, 1.0, t))) }; let (p0, pm, p1) = (at(0.06), at(0.60), at(l));
            m.append(&ranging_pole_sided(p0, pm, Vec3::Z, 0.035, 0.030, 0.080, Mat::WoodPainted, [CREAM, CORAL, DEEP], 75.0, ps)); m.append(&ranging_pole_sided(pm - d * 0.012, p1, Vec3::Z, 0.030, 0.027, 0.066, Mat::WoodPainted, [CREAM, CORAL, DEEP], 75.0, ps));
            let e = (p1 - pm).normalize(); let q = Quat::from_rotation_arc(Vec3::Y, e); let turned = |r: &[Vec2], n: u32| lathe(r, n).rot(q); // screw joint of the two halves, with its knob
            m.append(&dye(turned(&[vec2(0.0172, -0.030), vec2(0.0205, -0.027), vec2(0.0205, 0.020), vec2(0.0165, 0.024)], ls).at(pm), Mat::GunMetal, STEEL)); m.append(&dye(cylinder(0.0080, 0.0080, 0.022, 6, 0.0).rx(PI * 0.5).at(pm + Vec3::Z * 0.024), Mat::MetalBare, BRASS));
            m.append(&dye(turned(&[vec2(0.0145, -0.030), vec2(0.0182, -0.027), vec2(0.0190, 0.000), vec2(0.0165, 0.0095), vec2(0.0, 0.0145)], ls).at(p1), Mat::GunMetal, mul_rgb(STEEL, 0.72))); // blunt head, worn by many palms
            if prism { let c = p1 + e * 0.041; m.append(&dye(turned(&[vec2(0.0120, 0.010), vec2(0.0120, 0.0165), vec2(0.0088, 0.0185), vec2(0.0092, 0.030)], 6).at(p1), Mat::MetalBare, BRASS)); m.append(&dye(cylinder(0.0205, 0.0205, 0.0190, 12, 0.003).rx(PI * 0.5).at(c), Mat::GunMetal, STEEL)); m.append(&dye(cylinder(0.0145, 0.0145, 0.0220, 10, 0.003).rx(PI * 0.5).at(c), Mat::Glass, rgb(0xBFE3EA))); }
            let foot = a + side * o * 0.013 + Vec3::Z * (0.010 + z * 0.35) - d * 0.018; let q = Quat::from_rotation_arc(Vec3::Y, -d); m.append(&dye(lathe(&[vec2(0.0105, -0.012), vec2(0.0105, 0.010), vec2(0.0078, 0.012), vec2(0.0, 0.026)], 7).rot(q).at(foot), Mat::MetalBare, rgb(0xB9C4C6))); }
        let mid = Vec3::Z * 0.014; let q = Quat::from_rotation_arc(Vec3::Y, d); m.append(&dye(lathe(&[vec2(0.0, -0.034), vec2(0.030, -0.032), vec2(0.040, -0.018), vec2(0.046, 0.006), vec2(0.057, 0.046), vec2(0.061, 0.050), vec2(0.061, 0.057), vec2(0.053, 0.058), vec2(0.049, 0.030)], 12).rot(q).at(a + mid + d * 0.020), Mat::Leather, DARK_HIDE)); // hide socket on the belt takes the weight
        for o in [-0.020f32, 0.020] { let p = a + mid + d * 0.050 + side * o - Vec3::Z * 0.052; m.append(&dye(bbox(vec3(0.016, 0.070, 0.008), 0.002, 1).at(p), Mat::Leather, HIDE)); }
        for t in [0.150f32, 0.470] { let c = a + d * len * t + mid; let g: Vec<Vec3> = (0..=11).map(|i| { let an = i as f32 / 11.0 * TAU - PI * 0.5; let z = an.sin(); c + side * an.cos() * 0.063 + Vec3::Z * (z * if z < 0.0 { 0.058 } else { 0.050 }) }).collect(); m.append(&dye(loft(&g, |_, a| vec2(a.cos() * 0.018, a.sin() * 0.0050), 5), Mat::Leather, HIDE)); m.append(&buckle(0.030, BRASS).at(c + Vec3::Z * 0.053)); }
        k.stiff(m, vec3(0.0, 1.33, 0.14), Mask::Torso, 5.0, 3);
    }
}
/// Negative on the coat below the middle of the right shoulder leaf, about 2 cm in from its edge.
fn under_leaf(p: Vec3) -> f32 { let r = (AP + vec3(0.0, 0.25, 0.0)).cross(-AD).normalize(); let u = (-AD).cross(r); let q = p - (SH + AD * 0.050 + AP * 0.08); (q.dot(r).abs() - 0.056).max(q.dot(u).abs() - 0.060).max(0.020 - arm_co(p).y).max(0.012 - arm_co(p).x).max(arm_co(p).x - 0.110) }
fn face_y(n: Vec3) -> Quat { super::sculpt::face(n, Vec3::Y) }
/// Dense sculpt: no reduction, fine relief on, no LODs.
pub fn high() -> Kit { Datum::new().kit(true, true) }

#[cfg(test)]
mod tests {
    use super::*; use pal_core::skeleton::J;
    /// The baker paints lines along the strands: the direction must be usable everywhere on the hair.
    #[test]
    fn hair_flow_is_sane() {
        let d = Datum::new(); let f = d.hair_flow(); let mut strands = std::collections::BTreeSet::new();
        for i in 0..36 { for e in [-20.0f32, 0.0, 25.0, 50.0, 80.0] { let (dir, t, side, n) = f(scalp(&d.head, i as f32 * 10.0, e, 0.008)); assert!((dir.length() - 1.0).abs() < 1e-3 && (0.0..=1.0).contains(&t) && side.is_finite(), "{i} {e}: {dir} {t} {side}"); strands.insert(n); } }
        assert!(strands.len() > 40, "only {} strands seen", strands.len());
    }
    /// The trigger finger hangs on its own joints, the other three fingers on none of them, and they match the left hand.
    #[test]
    fn trigger_finger_has_its_own_joints() {
        let mut seen = 0.0f32; for i in 0..4000 { let mut r = Rng::new(i); let p = vec3(r.range(0.58, 0.82), r.range(0.88, 1.12), r.range(-0.08, 0.06)); let (a, b) = (weigh(p, Mask::Hand), weigh(vec3(-p.x, p.y, p.z), Mask::Hand)); let g = |w: &[f32], j: J| w[j as usize];
            seen = seen.max(g(&a, J::IndexR)); assert!((a.iter().sum::<f32>() - 1.0).abs() < 1e-3, "{p}"); if arm_co(p).z < 0.018 { assert!(g(&a, J::IndexR) + g(&a, J::Index2R) < 1e-4 && (g(&a, J::FingersR) - g(&b, J::FingersL)).abs() < 1e-4 && (g(&a, J::Fingers2R) - g(&b, J::Fingers2L)).abs() < 1e-4, "{p}") } }
        assert!(seen > 0.2, "the index finger has no weights of its own");
        assert!(pal_core::skeleton::JOINTS[J::IndexR as usize].2 == pal_core::skeleton::JOINTS[J::FingersR as usize].2 && pal_core::skeleton::JOINTS[J::Index2R as usize].2 == pal_core::skeleton::JOINTS[J::Fingers2R as usize].2);
    }
    /// The variants find their parts by name.
    #[test]
    fn variants_drop_what_they_should() {
        let k = Datum::new().kit(false, true); let n = |k: &Kit| k.parts.iter().map(|p| p.m.tris()).sum::<usize>(); let (f, b, s) = (n(&k), n(&Datum::bare(&k)), n(&Datum::seated(&k))); assert!(f <= 25_000 && s < b && b < f, "{f} {b} {s}");
        for name in ["cape", "bundle", "hem", "hem_trim"] { assert!(k.parts.iter().any(|p| p.name == name), "{name}"); }
    }
}
