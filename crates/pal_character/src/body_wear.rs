//! Shared wardrobe: trousers, tops, boots, gloves and small hardware that every outfit composes.
use super::form::*;
use super::rig::*;
use super::sculpt::*;
use pal_core::math::sdf::{cone, si, ss, su, torus};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::TAU;

/// UV metres -> tiles for hand-built meshes, then colour (same contract as MeshData::paint).
pub fn dye(m: MeshData, mat: Mat, c: Rgb) -> MeshData { m.paint(mat, c) }
/// Closed ring of surface points around `axis` through `c` (cast inwards from radius r).
pub fn girdle(f: &Field, c: Vec3, axis: Vec3, r: f32, n: usize) -> Vec<Vec3> {
    let a = axis.normalize(); let x = Vec3::NEG_Z.reject_from(a).normalize_or(a.any_orthonormal_vector()); let y = a.cross(x);
    (0..n).map(|i| { let t = i as f32 / n as f32 * TAU; let d = x * t.cos() + y * t.sin(); cast(f, c + d * r, -d, r, 0.0).unwrap_or(c + d * r * 0.4) }).collect()
}
/// Surface hit looking from outside along -n0 at `c`.
pub fn touch(f: &Field, c: Vec3, n0: Vec3) -> (Vec3, Vec3) { let n0 = n0.normalize(); let p = cast(f, c + n0 * 0.10, -n0, 0.25, 0.0).unwrap_or(c); (p, grad(f, p, 0.012).normalize_or(n0)) }
/// Like `stick` but the item hangs plumb (normal flattened to horizontal).
pub fn hang(kit: &mut Kit, f: &Field, m: MeshData, c: Vec3, n0: Vec3, mask: Mask, last: u8) { let (p, _) = touch(f, c, n0); kit.stiff(m.rot(facez(vec3(n0.x, 0.0, n0.z), Vec3::Y)).at(p), p, mask, 1.0, last) }
/// Put a prop (authored facing +Z, back at z = 0) on the surface.
pub fn stick(kit: &mut Kit, f: &Field, m: MeshData, c: Vec3, n0: Vec3, up: Vec3, mask: Mask, last: u8) { let (p, n) = touch(f, c, n0); kit.stiff(m.rot(facez(n, up)).at(p), p, mask, 1.0, last) }

pub struct Trousers<'a> { pub f: &'a Form, pub d: &'a Drape, /// waist and hem heights
    pub top: f32, pub hem: f32, pub loose: f32, /// extra width at the lower leg
    pub flare: f32 }
impl Trousers<'_> {
    pub fn sdf(&self, p: Vec3) -> f32 {
        let y = p.y; if y > self.top + 0.03 { return y - self.top } let t = 0.009;
        let lo = self.loose * (0.55 + 0.45 * smoothstep(0.80, 0.55, y)) + self.flare * smoothstep(0.55, 0.25, y);
        let mut d = self.f.leg(p) - t - lo; let hip = self.f.torso(p) - t - 0.35 * self.loose; d = su(d, hip, 0.035);
        if d < 0.03 { let k = smoothstep(self.top, self.top - 0.06, y); d -= self.d.leg(p) * k;
            let q = ax(p); d += 0.0016 * bump(q.z - 0.004, 0.0024) * (q.x > 0.13) as i32 as f32; // outseam
            if y > 0.86 { d += 0.0014 * bump(p.x - 0.016 * smoothstep(0.90, 0.96, y), 0.0022) * (p.z < 0.0) as i32 as f32 + 0.0014 * bump(p.x, 0.0022) * (p.z > 0.0) as i32 as f32 } }
        d = ss(d, (p.x.abs() - 0.009).max(y - 0.785), 0.010); // wide hems must never fuse across the centre line
        si(d, (y - self.top).max(self.hem - y), 0.006)
    }
    pub fn mesh(&self, cell: f32) -> MeshData { nets(vec3(-0.27, self.hem - 0.02, -0.22), vec3(0.27, self.top + 0.02, 0.24), cell, 0.0045, &|p| self.sdf(p)) }
}

pub struct Top<'a> { pub f: &'a Form, pub d: &'a Drape, pub hem: f32, /// sleeve end along the arm; < 0.05 = sleeveless
    pub sleeve: f32, pub thick: f32, pub loose: f32, /// extra fabric at the hem line
    pub bag: f32, /// neckline: radius and height, front drop
    pub neck_r: f32, pub neck_y: f32, pub vee: f32, /// rolled cuff height (0 = plain)
    pub roll: f32 }
impl Top<'_> {
    pub fn sdf(&self, p: Vec3) -> f32 {
        let q = ax(p); let c = arm_co(q); let y = p.y; let bag = self.bag * smoothstep(1.30, 1.06, y);
        let mut d = self.f.torso(p) - self.thick - bag; let dt = d; let on = smoothstep(-0.03, 0.07, c.x) * smoothstep(-0.15, -0.085, c.y);
        if self.sleeve > 0.05 { let slack = self.loose * (0.6 + 0.4 * smoothstep(0.05, 0.22, c.x)) + 0.004 * smoothstep(self.sleeve - 0.05, self.sleeve - 0.10, c.x);
            let mut a = self.f.arm(p) - self.thick * 0.85 - slack; if a < 0.03 { a -= self.d.arm(p) * smoothstep(-0.01, 0.06, c.x) }
            a = si(a, c.x - self.sleeve, 0.005);
            if self.roll > 0.0 { let r = self.f.arm_r(self.sleeve - self.roll * 0.5) + self.thick + 0.011; let rad = vec2(c.y, c.z * 0.97).length(); let u = (c.x - self.sleeve + self.roll * 0.5) / (self.roll * 0.5); let band = ((c.x - self.sleeve + self.roll * 0.5).abs() - self.roll * 0.5).max(rad - r - 0.0025 * (1.0 - u * u).max(0.0)); let band = band + 0.0012 * bump(u, 0.10); a = su(a, band, 0.003) }
            d = su(d, a, 0.045); }
        if dt < 0.03 { d -= self.d.torso(p) * (1.0 - on) * smoothstep(1.47, 1.40, y) }
        let r = (vec2(p.x, p.z - 0.012)).length(); let front = (-p.z / r.max(0.02)).max(0.0); let ny = self.neck_y - self.vee * front.powi(3) * smoothstep(0.075, 0.0, q.x) + 0.024 * ((p.z - 0.012) / r.max(0.02)).max(0.0);
        d = ss(d, (r - self.neck_r).max(ny - 0.02 - y), 0.006); d = si(d, y - ny - (r - self.neck_r).max(0.0) * 2.0 - 0.012, 0.008);
        if self.sleeve <= 0.05 { d = ss(d, cone(q, SH + AD * 0.012 + AP * 0.01, SH + AD * 0.30, 0.078, 0.098), 0.012) }
        if c.x > 0.12 && y < self.hem + 0.05 && c.y > -0.15 { return d } si(d, self.hem - y, 0.006)
    }
    pub fn mesh(&self, cell: f32) -> MeshData { let x = if self.sleeve > 0.05 { (SH + AD * self.sleeve).x + 0.08 } else { 0.25 }; let lo = if self.sleeve > 0.05 { self.hem.min((SH + AD * self.sleeve).y - 0.08) } else { self.hem }; nets(vec3(-x, lo - 0.02, -0.22), vec3(x, 1.57, 0.24), cell, 0.0045, &|p| self.sdf(p)) }
}
/// Mirror a right-side mesh to both sides.
pub fn both(m: MeshData) -> MeshData { m.mirrored_x() }

/// Gloves or bare hands. cuff > 0 adds a gauntlet band of that length.
pub fn gloves(kit: &mut Kit, k: f32, mat: Mat, col: Rgb, palm: Option<Rgb>, cuff: f32, cuff_col: Rgb, tris: usize) {
    let f = |p: Vec3| { let c = arm_co(p); let mut d = hand(p, k, 0.0016); if cuff > 0.0 { let u = (c.x - WRIST + cuff + 0.004) / cuff; let r = 0.0335 * k + 0.005 * smoothstep(1.0, 0.0, u); let rad = vec2(c.y, c.z * 0.90).length(); let band = si(rad - r - 0.0015 * bump(u - 0.12, 0.10) - 0.0015 * bump(u - 0.9, 0.08), (c.x - WRIST + cuff * 0.5 + 0.004).abs() - cuff * 0.5, 0.004); d = su(d, band, 0.004) } d.max(WRIST - cuff.max(0.03) - 0.02 - c.x) };
    let a = SH + AD * (WRIST - 0.10); let b = SH + AD * (WRIST + 0.23);
    let m = nets(vec3(a.x.min(b.x) - 0.06, b.y - 0.05, -0.105), vec3(b.x + 0.04, a.y + 0.06, 0.075), 0.0031, 0.0018, &f);
    let tip = if k > 1.23 { 0.45 } else { 0.0 }; let m = reduce(&m, tris, &|p| { let s = arm_co(p).x; let a: f32 = if s > WRIST + 0.07 { 0.60 + tip * smoothstep(WRIST + 0.125, WRIST + 0.165, s) } else { 0.16 }; a.max(0.95 * on_thumb(p, k)) });
    let cz = move |p: Vec3| arm_co(p).x - (WRIST - 0.0045); let mut z = vec![]; if let Some(pc) = palm { z.push(zone(mat, pc, move |p| { let c = arm_co(p); (c.y + 0.0045 + 0.16 * (c.x - WRIST - 0.08).max(0.0)).max(WRIST + 0.014 - c.x).min(0.0052 - 0.008 * on_thumb(p, k) * smoothstep(0.045, 0.060, (c.x - WRIST) / k)) })) } if cuff > 0.0 { z.push(zone(mat, cuff_col, cz)) }
    kit.cloth(both(paint_zones(m, mat, col, &z)), Mask::Hand, 1.0, 3);
}
/// Skin forearms and hands from arm distance `s0`.
pub fn bare_arms(kit: &mut Kit, f: &Form, s0: f32, skin: Rgb, blush: Rgb, hands: bool, tris: usize) {
    let k = f.b.hand; let g = |p: Vec3| { let d = if hands { bare_arm(f, p, k) } else { f.arm(p).max(arm_co(p).x - WRIST) }; d.max(s0 - arm_co(p).x) };
    let a = SH + AD * s0; let b = SH + AD * if hands { WRIST + 0.23 } else { WRIST }; let m = nets(vec3(a.x - 0.05, b.y - 0.05, -0.105), vec3(b.x + 0.05, a.y + 0.07, 0.08), if hands { 0.0033 } else { 0.006 }, 0.002, &g);
    let m = set_paint(reduce(&m, tris, &|p| { let a: f32 = if arm_co(p).x > WRIST + 0.07 { 0.60 } else { 0.12 }; if hands { a.max(0.95 * on_thumb(p, k)) } else { a } }), Mat::Skin, skin).map(|v| { let c = arm_co(v.p()); let k = 0.35 * bump(c.x - WRIST - 0.09, 0.014) + 0.30 * bump(c.x - ELBOW, 0.03) * (c.y > 0.0) as i32 as f32 + 0.25 * smoothstep(WRIST + 0.14, WRIST + 0.18, c.x); let q = mix_rgb([v.col[0], v.col[1], v.col[2]], blush, k); v.col[..3].copy_from_slice(&q) });
    kit.cloth(both(m), Mask::Hand, 1.0, 3);
    if hands { for (z, s, l, r) in [(0.0305f32, 0.088f32, 0.074f32, 0.0099f32), (0.0104, 0.093, 0.082, 0.0103), (-0.0100, 0.090, 0.076, 0.0098), (-0.0296, 0.082, 0.060, 0.0086)] { // nails
        let a = match z { x if x > 0.02 => 0.035, x if x > 0.0 => 0.008, x if x > -0.02 => -0.018, _ => -0.055 }; let tip = vec3(s + l * 0.90, -l * 0.31, z + a * l * 0.9); let o = |p: Vec3| hand(p, k, 0.0); let c = arm_pt(WRIST + tip.x * k, tip.y * k + 0.006, tip.z * k); let n0 = AD * 0.60 + AP * 0.80;
        let m = plate(&o, c, n0, AD, &rrect(r * 1.15, r * 1.35, r * 0.5, 2), &Plate { thick: 0.0006, puff: 0.0002, lift: 0.0, inset: 0.0006, rows: 1 }); kit.stiff(both_paint(m, Mat::Skin, mix_rgb(skin, [255, 214, 200], 0.35)), c, Mask::Hand, 0.3, 0); } }
}
fn both_paint(m: MeshData, mat: Mat, c: Rgb) -> MeshData { m.paint(mat, c) }

/// Laced work boots, both feet.
pub struct BootLook { pub upper: Rgb, pub mat: Mat, pub toe: Option<Rgb>, pub sole: Rgb, pub lace: Option<Rgb>, pub collar: Rgb, pub tris: usize }
/// Leather of the right boot with its padded collar and the seam above the welt.
pub fn boot_leather(b: &Boot, p: Vec3) -> f32 {
    let mut d = b.upper(p); let c = p - foot_pt(0.0, b.top - 0.012, 0.020); let r = vec2(c.x, c.z).length(); d = su(d, torus(p, foot_pt(0.0, b.top - 0.010, 0.020), Vec3::Y, 0.044 * b.shaft, 0.0095), 0.006); let _ = r; // padded collar
        d += 0.0014 * bump(p.y - b.sole - 0.022 - 0.10 * (p.z + 0.05).max(0.0), 0.0022) * (p.z > -0.09) as i32 as f32; d
}
pub fn boots(kit: &mut Kit, b: &Boot, l: &BootLook) {
    let f = |p: Vec3| boot_leather(b, p);
    let lo = vec3(0.045, -0.005, -0.225); let hi = vec3(0.195, b.top + 0.02, 0.115);
    let m = reduce(&nets(lo, hi, 0.0048, 0.0028, &f), l.tris, &|_| 0.22);
    let mut z = vec![]; if let Some(t) = l.toe { z.push(zone(l.mat, t, |p: Vec3| p.z + 0.128 - 0.5 * (p.y - 0.03).max(0.0))); z.push(zone(l.mat, t, |p: Vec3| (0.048 - p.z).max(p.y - 0.10 - 0.3 * (p.z - 0.048)))) } let top = b.top; z.push(zone(Mat::Fabric, l.collar, move |p: Vec3| top - 0.020 - p.y));
    kit.cloth(both(paint_zones(m, l.mat, l.upper, &z)), Mask::Boot, 1.0, 3);
    let s = reduce(&nets(vec3(0.045, -0.008, -0.225), vec3(0.195, b.sole + 0.012, 0.115), 0.0042, 0.0022, &|p| b.sole_f(p)), l.tris * 5 / 10, &|_| 0.12); kit.cloth(both(set_paint(s, Mat::Rubber, l.sole)), Mask::Boot, 0.8, 3);
    if let Some(c) = l.lace {
        let rows = if b.top > 0.2 { 5 } else { 4 }; let g = |p: Vec3| f(p); let mut m = MeshData::new();
        let at = |i: f32, x: f32| { let t = i / (rows as f32 - 1.0); let (y, z) = (lerp(0.075, b.top - 0.035, t), lerp(-0.115, -0.035, t.powf(0.6))); let n = vec3(0.0, lerp(0.85, 0.12, t), -lerp(0.5, 1.0, t)); let c = foot_pt(x, y, z); touch(&g, c, n).0 };
        for i in 0..rows { for s in [-1.0f32, 1.0] { let w = 0.017; let j = (i + 1).min(rows - 1) as f32; let p: Vec<Vec3> = (0..4).map(|k| { let t = k as f32 / 3.0; at(lerp(i as f32, j, t), s * lerp(-w, w, t)) }).collect(); m.append(&cord_on(&g, &p, 0.0026, 0.0012, 3)); let (e, n) = touch(&g, at(i as f32, s * 0.019), vec3(s * 0.3, 0.3, -1.0)); m.append(&lathe(&[vec2(0.0045, -0.001), vec2(0.0045, 0.0014), vec2(0.0, 0.0020)], 5).rot(face(n, Vec3::Y)).at(e)); } }
        for s in [-1.0f32, 1.0] { let o = at(rows as f32 - 1.0, 0.0) + vec3(0.0, 0.0, -0.004); let p = curve(&[o, o + vec3(s * 0.016, 0.006, -0.010), o + vec3(s * 0.030, -0.010, -0.006), o + vec3(s * 0.016, -0.014, -0.006), o], 9); m.append(&cord(&p, 0.0021, 4)); m.append(&cord(&curve(&[o, o + vec3(s * 0.010, -0.018, -0.010), o + vec3(s * 0.018, -0.040, -0.008)], 5), 0.0020, 4)); }
        kit.gear(both(dye(m, Mat::Fabric, c)), Mask::Boot, 0.5, 1);
    }
}

// ---------- hardware (authored facing +Z, back at z = 0, y up) ----------
/// Frame buckle with prong for a strap `w` wide running along X.
pub fn buckle(w: f32, c: Rgb) -> MeshData {
    let (h, l) = ((w + 0.009) * 0.5, w * 0.48); let z = 0.0075; let q = 0.003;
    let p = [vec3(l - q, h, z), vec3(l, h - q, z), vec3(l, -h + q, z), vec3(l - q, -h, z), vec3(-l + q, -h, z), vec3(-l, -h + q, z), vec3(-l, h - q, z), vec3(-l + q, h, z), vec3(l - q, h, z), vec3(l, h - q, z)];
    dye(cord(&p, 0.0024, 5).with(cord(&[vec3(-l, 0.0, z), vec3(0.0, 0.0, z + 0.0015), vec3(l + 0.002, 0.0, z + 0.0005)], 0.0017, 4)), Mat::MetalBare, c)
}
/// Moulded side-release clip along X.
pub fn clip(w: f32, c: Rgb) -> MeshData { let l = w * 1.7; dye(bbox(vec3(l * 0.56, w * 1.10, 0.009), 0.0025, 1).at(vec3(l * 0.22, 0.0, 0.006)).with(bbox(vec3(l * 0.40, w * 0.80, 0.008), 0.0025, 1).at(vec3(-l * 0.28, 0.0, 0.0055))).with(both(bbox(vec3(l * 0.16, w * 0.22, 0.009), 0.002, 1).at(vec3(0.0, w * 0.44, 0.006)).rz(1.5708)).rz(-1.5708).at(vec3(-l * 0.08, 0.0, 0.0))), Mat::Plastic, c) }
pub fn d_ring(r: f32, c: Rgb) -> MeshData { let p: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; vec3(a.cos() * r, a.sin() * r * if a.sin() < 0.0 { 1.0 } else { 0.35 }, 0.009) }).collect(); dye(cord(&p, 0.0024, 6), Mat::MetalBare, c) }
/// Snap-link: long axis Y, hanging down from y = 0.
pub fn snaplink(h: f32, c: Rgb) -> MeshData { let w = h * 0.52; let p = ring(&[vec3(0.0, 0.0, 0.0), vec3(w * 0.42, -h * 0.10, 0.0), vec3(w * 0.46, -h * 0.55, 0.0), vec3(w * 0.22, -h * 0.97, 0.0), vec3(-w * 0.20, -h, 0.0), vec3(-w * 0.32, -h * 0.70, 0.0), vec3(-w * 0.36, -h * 0.15, 0.0)], 22); let mut q = p.clone(); q.push(p[0]); dye(cord(&q, 0.0036, 6), Mat::MetalPainted, c).with(dye(cylinder(0.0056, 0.0056, h * 0.30, 8, 0.001).at(vec3(w * 0.45, -h * 0.55, 0.0)), Mat::MetalBare, rgb(0xC9CDD2))).at(Vec3::Z * 0.006) }
pub fn button(r: f32, mat: Mat, c: Rgb) -> MeshData { button_n(r, mat, c, if r > 0.008 { 16 } else { 9 }) }
pub fn button_n(r: f32, mat: Mat, c: Rgb, segs: u32) -> MeshData { dye(lathe(&[vec2(r, 0.0), vec2(r, 0.0016), vec2(r * 0.80, 0.0030), vec2(r * 0.60, 0.0022), vec2(0.0, 0.0024)], segs).rx(1.5708), mat, c) }
/// Soft box pouch w x h x d with a flap and snap.
pub fn pouch(w: f32, h: f32, d: f32, mat: Mat, c: Rgb, flap: Rgb, snap: Rgb) -> MeshData {
    let body = bbox(vec3(w, h, d), d * 0.28, 1).map(|v| { let q = v.p(); let k = 1.0 - (q.x / (w * 0.5)).powi(2) * 0.10; v.pos = [q.x * (1.0 - 0.05 * (q.y / h)), q.y, if q.z > 0.0 { q.z * k + 0.05 * d * (1.0 - (q.y / (h * 0.5)).powi(2)) } else { q.z }] }).at(vec3(0.0, 0.0, d * 0.5));
    let fl = extrude(&rrect(w * 1.05, h * 0.46, 0.012, 3), 0.005, 0.0016).at(vec3(0.0, h * 0.28, d * 1.05 + 0.002)); let top = bbox(vec3(w * 1.05, 0.006, d * 1.02), 0.0025, 1).at(vec3(0.0, h * 0.50, d * 0.54));
    dye(body, mat, c).with(dye(fl.with(top), mat, flap)).with(button(0.0065, Mat::MetalBare, snap).at(vec3(0.0, h * 0.12, d * 1.05 + 0.0045)))
}
/// Coil of rope hanging in the XY plane.
pub fn rope_coil(rx: f32, ry: f32, turns: usize, r: f32, c: Rgb, wrap: Rgb) -> MeshData {
    let mut m = MeshData::new(); for t in 0..turns { let k = t as f32 / turns.max(1) as f32; let z = 0.012 + ((t * 5) % turns) as f32 / turns as f32 * r * 4.0; let s = 1.0 - 0.10 * ((t * 3) % turns) as f32 / turns as f32; let ph = k * 1.7; let p: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; vec3(a.cos() * rx * s + 0.004 * (a * 2.0 + ph).sin(), a.sin() * ry * s, z + r * 0.8 * (a * 2.0 + ph * 3.0).sin()) }).collect(); m.append(&cord(&p, r, 5)); }
    dye(m, Mat::Fabric, c).with(dye(bbox(vec3(0.030, 0.032, r * 7.0 + 0.012), 0.008, 1).at(vec3(0.0, ry * 0.94, 0.012 + r * 2.0)), Mat::Fabric, wrap))
}
/// Zip along a path on `f`: tape, coil teeth and pull.
pub fn zip(kit: &mut Kit, f: &Field, path: &[Vec3], tape: Rgb, teeth: Rgb, mask: Mask) {
    kit.gear(dye(strap(f, path, &Strap { width: 0.018, thick: 0.0018, lift: 0.0010, closed: false, taut: 0.9 }), Mat::Fabric, tape), mask, 0.5, 1);
    kit.gear(dye(strap(f, path, &Strap { width: 0.0065, thick: 0.0036, lift: 0.0016, closed: false, taut: 0.9 }), Mat::MetalBare, teeth), mask, 0.4, 0);
    let p = path[0]; let n = grad(f, p, 0.01).normalize_or(Vec3::NEG_Z); let m = dye(bbox(vec3(0.011, 0.012, 0.007), 0.002, 1).at(vec3(0.0, 0.0, 0.006)).with(bbox(vec3(0.007, 0.024, 0.0025), 0.001, 1).at(vec3(0.0, -0.016, 0.009))), Mat::MetalBare, teeth); kit.stiff(m.rot(facez(n, Vec3::Y)).at(p), p, mask, 0.3, 0);
}
/// Stitched patch pocket with flap.
pub fn pocket(kit: &mut Kit, f: &Field, c: Vec3, n0: Vec3, up: Vec3, w: f32, h: f32, mat: Mat, col: Rgb, flap: Option<(Rgb, Rgb)>, mask: Mask) {
    let o = densify(&rrect(w, h, 0.012, 2), 0.030); kit.gear(dye(plate(f, c, n0, up, &o, &Plate { thick: 0.0045, puff: 0.0060, inset: 0.006, rows: 2, lift: 0.0 }), mat, col), mask, 1.0, 1);
    if let Some((fc, snap)) = flap { let u = up.reject_from(n0.normalize()).normalize(); let fo = densify(&[vec2(-w * 0.53, h * 0.17), vec2(w * 0.53, h * 0.17), vec2(w * 0.53, -h * 0.08), vec2(w * 0.40, -h * 0.17), vec2(-w * 0.40, -h * 0.17), vec2(-w * 0.53, -h * 0.08)], 0.030);
        let fc0 = c + u * h * 0.40; kit.gear(dye(plate(f, fc0, n0, up, &fo, &Plate { thick: 0.0095, puff: 0.0025, inset: 0.004, rows: 2, lift: 0.0 }), mat, fc), mask, 1.0, 1);
        let (p, n) = touch(f, fc0 - u * h * 0.06, n0); kit.stiff(button(0.0062, Mat::MetalBare, snap).rot(facez(n, up)).at(p + n * 0.0110), p, mask, 0.2, 0); }
}
/// Hard-shell or padded knee guard with straps, both legs.
pub fn knee_pads(kit: &mut Kit, f: &Field, shell: Rgb, mat: Mat, pad: Rgb, band: Rgb) {
    for s in [1.0f32, -1.0] { let c = vec3(leg_x(0.505) * s, 0.505, -0.09); let n0 = vec3(0.10 * s, 0.05, -1.0);
        kit.gear(dye(plate(f, c, n0, Vec3::Y, &densify(&rrect(0.112, 0.150, 0.040, 3), 0.045), &Plate { thick: 0.012, puff: 0.006, inset: 0.010, rows: 2, lift: 0.0 }), Mat::Fabric, pad), Mask::Leg, 1.2, 2);
        kit.gear(dye(plate(f, c + Vec3::Y * 0.004, n0, Vec3::Y, &densify(&[vec2(-0.034, 0.052), vec2(0.034, 0.052), vec2(0.044, 0.020), vec2(0.040, -0.034), vec2(0.020, -0.054), vec2(-0.020, -0.054), vec2(-0.040, -0.034), vec2(-0.044, 0.020)], 0.035), &Plate { thick: 0.022, puff: 0.009, inset: 0.010, rows: 3, lift: 0.0 }), mat, shell), Mask::Leg, 1.2, 2);
        for y in [0.555f32, 0.452] { let g = girdle(f, vec3(leg_x(y) * s, y, 0.0), Vec3::Y, 0.095, 16); kit.gear(dye(strap(f, &g, &Strap { width: 0.022, thick: 0.0035, lift: 0.001, closed: true, taut: 0.8 }), Mat::Fabric, band), Mask::Leg, 0.6, 1) } }
}
/// Belt at height y (tilt drops the front), with buckle and loops. `f` is the garment field.
pub fn belt(kit: &mut Kit, f: &Field, y: f32, w: f32, mat: Mat, col: Rgb, metal: Rgb, mask: Mask) {
    let g = girdle(f, vec3(0.0, y, 0.0), Vec3::Y, 0.30, 34); kit.gear(dye(strap(f, &g, &Strap { width: w, thick: 0.0055, lift: 0.0005, closed: true, taut: 0.7 }), mat, col), mask, 1.2, 2);
    let h = |p: Vec3| f(p) - 0.004; stick(kit, &h, buckle(w, metal), vec3(0.0, y, -0.13), Vec3::NEG_Z, Vec3::Y, mask, 1);
}
/// Two-tone colour variation: darker towards hems, sun-faded on upward faces, plus grime near the ground.
pub fn weather(m: MeshData, seed: u32, amt: f32) -> MeshData { m.map(|v| { let p = v.p(); let n = v.n(); let k = 1.0 + amt * (0.55 * fbm3(p * 9.0, 2, seed) + 0.28 * (n.y - 0.1) - 0.35 * smoothstep(0.35, 0.05, p.y)); let c = mul_rgb([v.col[0], v.col[1], v.col[2]], k); v.col[..3].copy_from_slice(&c) }) }
pub fn bead(r: f32) -> MeshData { sphere(r, 8) }
/// Round leather keeper, back at z = 0.
pub fn plate_round(r: f32, t: f32) -> MeshData { lathe(&[vec2(r, -0.002), vec2(r, t * 0.7), vec2(r * 0.86, t), vec2(0.0, t * 1.1)], 16).rx(1.5708) }

/// The four-stake Palisade mark, `h` tall, facing +Z with its back at z = 0. Use once per outfit, at most 7 cm.
pub fn mark(h: f32, c: Rgb) -> MeshData {
    let w = h * 0.15; let mut m = MeshData::new();
    for (i, k) in [5.0f32, 7.0, 4.0, 6.0].iter().enumerate() { let x = (i as f32 - 1.5) * w * 1.55; let t = h * k / 7.0; let cut = if i % 2 == 0 { w } else { 0.0 }; m.append(&extrude(&[vec2(x - w * 0.5, 0.0), vec2(x + w * 0.5, 0.0), vec2(x + w * 0.5, t - cut), vec2(x - w * 0.5, t - w + cut)], 0.003, 0.0)); }
    m.append(&extrude(&[vec2(-w * 3.1, h * 0.36), vec2(w * 3.1, h * 0.36), vec2(w * 3.1, h * 0.46), vec2(-w * 3.1, h * 0.46)], 0.0042, 0.0)); dye(m.at(vec3(0.0, -h * 0.45, 0.0018)), Mat::Flat, c)
}
/// Pole or slat from a to b painted in unequal ranging bands (coral / cream / ink, 3:1:1). `unit` = short band length, w x d section with cut corners.
pub fn ranging_pole(a: Vec3, b: Vec3, up: Vec3, w: f32, d: f32, unit: f32, mat: Mat, cols: [Rgb; 3]) -> MeshData { ranging_pole_n(a, b, up, w, d, unit, mat, cols, 40.0) }
/// The same with the angle (deg) below which neighbouring sides are shaded as one round surface.
pub fn ranging_pole_n(a: Vec3, b: Vec3, up: Vec3, w: f32, d: f32, unit: f32, mat: Mat, cols: [Rgb; 3], round: f32) -> MeshData { ranging_pole_sided(a, b, up, w, d, unit, mat, cols, round, 6) }
/// The same with any number of sides; more than six make an oval section.
#[allow(clippy::too_many_arguments)]
pub fn ranging_pole_sided(a: Vec3, b: Vec3, up: Vec3, w: f32, d: f32, unit: f32, mat: Mat, cols: [Rgb; 3], round: f32, sides: usize) -> MeshData {
    let l = a.distance(b); let t = (b - a) / l; let x = up.cross(t).normalize_or(Vec3::X); let y = t.cross(x); let c = w.min(d) * 0.30; let (hw, hd) = (w * 0.5, d * 0.5);
    let sec: Vec<Vec2> = if sides <= 6 { vec![vec2(hw, 0.0), vec2(hw - c, hd), vec2(-hw + c, hd), vec2(-hw, 0.0), vec2(-hw + c, -hd), vec2(hw - c, -hd)] } else { (0..sides).map(|i| { let t = i as f32 / sides as f32 * TAU; vec2(t.cos() * hw, t.sin() * hd) }).collect() }; let n = sec.len(); let g = n as u32 + 1;
    let mut m = MeshData::new(); let mut s = 0.0; let mut i = 0; while s < l - 1e-4 { let e = (s + unit * [3.0, 1.0, 1.0][i % 3]).min(l); let mut q = MeshData::new();
        for z in [s, e] { for k in 0..=n { let v = sec[k % n]; q.verts.push(Vertex::new(a + t * z + x * v.x + y * v.y, x * v.x + y * v.y, vec2(k as f32 * w * 2.4 / n as f32, z))) } } for k in 0..n as u32 { q.idx.extend([k, k + 1, k + g, k + 1, k + g + 1, k + g]) }
        if s == 0.0 { for k in 1..n as u32 - 1 { q.idx.extend([0, k + 1, k]) } } if e >= l - 1e-4 { for k in 1..n as u32 - 1 { q.idx.extend([g, g + k, g + 1 + k]) } } m.append(&dye(q.smooth_normals(round), mat, cols[i % 3])); s = e; i += 1; } m
}
/// Rounded beam from a to b with square-ish section (w across, d deep), subdivided so bands can be cut.
pub fn beam(a: Vec3, b: Vec3, up: Vec3, w: f32, d: f32) -> MeshData { let l = a.distance(b); let q = facez(b - a, up); bbox(vec3(w, d, l), w.min(d) * 0.25, 1).rot(q).at((a + b) * 0.5) }
/// Lapel or shirt collar: a strap standing round the neck and folded over. Heights are for the back; it dips at the front.
pub fn collar(kit: &mut Kit, f: &Field, y: f32, r: f32, tilt: f32, w: f32, gap: f32, mat: Mat, c: Rgb) {
    let n = 22; let p: Vec<Vec3> = (0..n).map(|i| { let a = lerp(gap, TAU - gap, i as f32 / (n - 1) as f32); let d = vec3(a.sin(), 0.0, -a.cos()); let fr = (a.cos() * 0.5 + 0.5).powi(2); vec3(0.0, y - tilt * fr, 0.014) + d * (r + 0.012 * fr) }).collect();
    // folded leaf: inner stand, rounded fold, outer fall
    let prof = [(0.0f32, -0.030f32), (-0.001, 0.0), (0.003, 0.006), (0.009, 0.004), (0.016, -w * 0.45), (0.024, -w), (0.019, -w - 0.001), (0.010, -w * 0.45)];
    let mut m = MeshData::new(); let mut len = 0.0; for i in 0..n { let o = vec3(p[i].x, 0.0, p[i].z - 0.014).normalize_or(Vec3::Z); if i > 0 { len += p[i].distance(p[i - 1]) } let e = 1.0 - 0.0 * i as f32; let tip = if i == 0 || i == n - 1 { 1.25 } else { e }; for (j, (dx, dy)) in prof.iter().enumerate() { let mut q = p[i] + o * *dx + Vec3::Y * (*dy * if *dy < -0.02 { tip } else { 1.0 }); if j >= 3 { let lift = [0.0, 0.0, 0.0, 0.019, 0.019, 0.017, 0.009, 0.009][j]; if f(q) < lift { q = project(f, q, lift).0 } } m.verts.push(Vertex::new(q, Vec3::Y, vec2(len, j as f32 * 0.012))); } }
    let k = prof.len() as u32; for i in 0..n as u32 - 1 { for j in 0..k { let (a, b) = (i * k + j, i * k + (j + 1) % k); m.idx.extend([a, b, a + k, b, b + k, a + k]); } } for (o, fl) in [(0u32, false), ((n as u32 - 1) * k, true)] { for j in 1..k - 1 { if fl { m.idx.extend([o, o + j, o + j + 1]) } else { m.idx.extend([o, o + j + 1, o + j]) } } }
    let v: f32 = m.idx.chunks(3).map(|t| { let q = [0, 1, 2].map(|i| m.verts[t[i] as usize].p() - p[n / 2]); q[0].dot(q[1].cross(q[2])) }).sum(); if v < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } }
    kit.gear(dye(m.smooth_normals(60.0), mat, c), Mask::Collar, 1.0, 2);
}
/// Gaiters / puttees: a snug tube over the lower leg between y0 and y1.
pub fn gaiters(kit: &mut Kit, f: &Form, b: &Boot, y0: f32, y1: f32, mat: Mat, c: Rgb, band: Rgb, metal: Rgb, tris: usize) {
    let g = |p: Vec3| { let q = ax(p); let leg = f.leg(p) - 0.016 - 0.006 * smoothstep(0.22, 0.12, p.y); let boot = b.upper(p) - 0.006; let mut d = su(leg, boot, 0.030); d -= 0.0016 * (p.y * 210.0 + 2.0 * q.z * 40.0).sin() * smoothstep(y1 - 0.02, y1 - 0.10, p.y) * 0.6; d += 0.0018 * bump(q.x - leg_x(p.y) - 0.020, 0.003) * (p.z < 0.0) as i32 as f32; let tongue = y0 - 0.045 * smoothstep(-0.02, -0.12, p.z); si(d, (p.y - y1 - 0.018 * smoothstep(0.02, -0.06, p.z)).max(tongue - p.y), 0.005) };
    let m = reduce(&nets(vec3(0.02, y0 - 0.06, -0.20), vec3(0.22, y1 + 0.04, 0.12), 0.0068, 0.0035, &g), tris, &|_| 0.2); kit.cloth(both(set_paint(m, mat, c)), Mask::Leg, 1.0, 3);
    for s in [1.0f32, -1.0] { for y in [y1 - 0.030, (y0 + y1) * 0.5 + 0.005] { let r = girdle(&g, vec3(leg_x(y) * s, y, 0.004), Vec3::Y, 0.10, 16); kit.gear(dye(strap(&g, &r, &Strap { width: 0.018, thick: 0.0045, lift: 0.0015, closed: true, taut: 0.6 }), Mat::Leather, band), Mask::Leg, 0.6, 1); let h = |p: Vec3| g(p) - 0.003; stick(kit, &h, buckle(0.017, metal), vec3((leg_x(y) + 0.09) * s, y, -0.03), vec3(s, 0.0, -0.5), Vec3::Y, Mask::Leg, 0); } }
}

/// Cloth or leather sheet from a grid function p(u, v), u and v in 0..1, thickness `t`; `out` hints the outer side.
pub fn sheet(nu: usize, nv: usize, t: f32, out: Vec3, p: impl Fn(f32, f32) -> Vec3) -> MeshData {
    let g: Vec<Vec3> = (0..nv).flat_map(|j| { let p = &p; (0..nu).map(move |i| p(i as f32 / (nu - 1) as f32, j as f32 / (nv - 1) as f32)) }).collect(); let at = |i: usize, j: usize| g[j * nu + i];
    let mut n: Vec<Vec3> = (0..nv * nu).map(|k| { let (i, j) = (k % nu, k / nu); (at((i + 1).min(nu - 1), j) - at(i.saturating_sub(1), j)).cross(at(i, (j + 1).min(nv - 1)) - at(i, j.saturating_sub(1))).normalize_or(out) }).collect();
    if n.iter().map(|n| n.dot(out)).sum::<f32>() < 0.0 { for x in &mut n { *x = -*x } }
    let mut m = MeshData::new(); let (mut lu, mut lv) = (vec![0.0f32; nu * nv], vec![0.0f32; nu * nv]); for j in 0..nv { for i in 0..nu { if i > 0 { lu[j * nu + i] = lu[j * nu + i - 1] + at(i, j).distance(at(i - 1, j)) } if j > 0 { lv[j * nu + i] = lv[(j - 1) * nu + i] + at(i, j).distance(at(i, j - 1)) } } }
    for s in [0.5f32, -0.5] { for k in 0..nu * nv { m.verts.push(Vertex::new(g[k] + n[k] * t * s, n[k] * s, vec2(lu[k], lv[k]))) } }
    let o = (nu * nv) as u32; let id = |i: usize, j: usize| (j * nu + i) as u32; let flip = (at(1, 0) - at(0, 0)).cross(at(0, 1) - at(0, 0)).dot(n[0]) < 0.0; let mut tri = |a: u32, b: u32, c: u32| if flip { m.idx.extend([a, c, b]) } else { m.idx.extend([a, b, c]) };
    for j in 0..nv - 1 { for i in 0..nu - 1 { let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i, j + 1), id(i + 1, j + 1)); tri(a, b, c); tri(b, d, c); tri(a + o, c + o, b + o); tri(b + o, c + o, d + o); } }
    for i in 0..nu - 1 { let (a, b) = (id(i, 0), id(i + 1, 0)); tri(a, a + o, b); tri(b, a + o, b + o); let (a, b) = (id(i, nv - 1), id(i + 1, nv - 1)); tri(a, b, a + o); tri(b, b + o, a + o); }
    for j in 0..nv - 1 { let (a, b) = (id(0, j), id(0, j + 1)); tri(a, b, a + o); tri(b, b + o, a + o); let (a, b) = (id(nu - 1, j), id(nu - 1, j + 1)); tri(a, a + o, b); tri(b, a + o, b + o); }
    m.smooth_normals(50.0)
}
/// Point on the back (dir +1) or front (dir -1) of a garment at x, y, lifted by `lift`.
pub fn over(f: &Field, x: f32, y: f32, dir: f32, lift: f32) -> Vec3 { cast(f, vec3(x, y, 0.42 * dir), Vec3::Z * -dir, 0.42, lift).unwrap_or(vec3(x, y, 0.06 * dir)) }
/// Blend of ordinary cloth weights with a dangle: `k` 0..1 how loose, choosing Back1..3 by height.
pub fn dangle(p: Vec3, mask: Mask, k: f32) -> [f32; pal_core::skeleton::JN] {
    use pal_core::skeleton::J; let mut w = weigh(p, mask); let k = k.clamp(0.0, 1.0); for x in &mut w { *x *= 1.0 - k }
    let (a, b) = (smoothstep(1.24, 1.08, p.y), smoothstep(0.94, 0.72, p.y)); w[J::Back1 as usize] += k * (1.0 - a); w[J::Back2 as usize] += k * a * (1.0 - b); w[J::Back3 as usize] += k * a * b; w
}
/// Hand most of the arm's pull on a laid-over panel back to the chest, so it slides instead of stretching.
pub fn calm(mut w: [f32; pal_core::skeleton::JN], k: f32) -> [f32; pal_core::skeleton::JN] {
    use pal_core::skeleton::J; for a in [J::ClavR as usize, J::ClavL as usize] { let t = w[a + 1] * k; w[a + 1] -= t; w[J::Chest as usize] += t; } w
}
/// Head covering field: skull plus thickness, cut below a hairline-style boundary.
pub fn knit_cap(kit: &mut Kit, h: &super::face::Head, front: f32, back: f32, col: Rgb, roll: Rgb) {
    use super::face::{Head, HS}; let edge = move |q: Vec3| lerp(front, back, smoothstep(0.09, -0.09, q.z));
    let f = |p: Vec3| { let q = Head::local(p); let e = q.y - edge(q); let a = q.x.atan2(q.z); let rib = 0.0011 * (a * 46.0).cos(); let slouch = 0.010 * smoothstep(0.05, 0.12, q.y) * smoothstep(0.03, -0.06, q.z); let mut d = h.skull(p) - (0.013 + slouch + rib) * HS; d = si(d, -e, 0.006);
        let rl = h.skull(p) - (0.0205 + rib * 1.6 + 0.004 * (1.0 - ((e - 0.021) / 0.021).powi(2)).max(0.0)) * HS; su(d, si(rl, (e - 0.021).abs() - 0.021, 0.006), 0.003) };
    let (lo, hi) = super::hair::head_box(); let m = reduce(&nets(lo, hi, 0.0042, 0.0024, &f), 1700, &|_| 0.3); let m = paint_zones(m, Mat::Knit, col, &[zone(Mat::Knit, roll, move |p: Vec3| { let q = Head::local(p); q.y - edge(q) - 0.0435 })]);
    super::hair::wear(kit, m, 1.0, 3);
}
/// Hemisphere cup opening towards +Z, wall `t`.
pub fn cup(r: f32, t: f32) -> MeshData { let mut p = vec![]; for i in 0..=3 { let a = i as f32 / 3.0 * 1.5708; p.push(vec2(a.sin() * r, -a.cos() * r)) } for i in (0..=2).rev() { let a = i as f32 / 2.0 * 1.5708; p.push(vec2(a.sin() * (r - t), -a.cos() * (r - t))) } lathe(&p, 9).rx(1.5708) }

/// Painted form: folds and hollows go darker and richer, crests and edges are rubbed lighter, dust collects near the ground. Curvature comes from the garment field itself.
pub fn worn(m: MeshData, f: &Field, seed: u32, amt: f32, rub: Rgb) -> MeshData {
    m.map(|v| { let p = v.p(); let n = v.n(); let x = n.any_orthonormal_vector(); let y = n.cross(x); let lap = |r: f32| (f(p + x * r) + f(p - x * r) + f(p + y * r) + f(p - y * r)) * 0.25 / r; let (a, b) = (lap(0.009), lap(0.022));
        let hollow = ((-a - 0.02).max(0.0) * 1.9 + (-b - 0.02).max(0.0) * 1.3).min(0.46); let crest = ((a - 0.10).max(0.0) * 1.7).min(0.42); let g = fbm3(p * 9.0, 2, seed); let patch = smoothstep(-0.25, 0.35, fbm3(p * 26.0, 2, seed + 7));
        let c = [v.col[0], v.col[1], v.col[2]]; let k = 1.0 - hollow + amt * (0.50 * g + 0.26 * (n.y - 0.1)); let c = mul_rgb(c, k); let c = [c[0], c[1], (c[2] as f32 * (1.0 + 0.10 * hollow)) as u8]; let c = mix_rgb(c, rub, crest * patch); let dust = smoothstep(0.42, 0.06, p.y) * (0.16 + 0.34 * smoothstep(-0.1, 0.35, g)); v.col[..3].copy_from_slice(&mix_rgb(c, rgb(0xA8926E), dust * 0.55)); })
}
/// Raised seam or bound edge along a path on a garment. Real geometry: grooves this fine vanish on the sculpt grid.
pub fn welt(kit: &mut Kit, f: &Field, path: &[Vec3], w: f32, h: f32, closed: bool, mat: Mat, col: Rgb, mask: Mask) {
    let n = path.len(); if n < 3 { return } let p: Vec<(Vec3, Vec3)> = path.iter().map(|q| project(f, *q, 0.0)).collect(); let c = if closed { n + 1 } else { n }; let mut m = MeshData::new(); let mut len = 0.0;
    let ok: Vec<bool> = p.iter().zip(path).map(|(a, b)| f(a.0).abs() < 0.003 && a.0.distance(*b) < 0.030).collect(); // a ring may dive inside the body: leave those stretches out
    for i in 0..c { let k = i % n; let (a, b) = if closed { (p[(k + n - 1) % n].0, p[(k + 1) % n].0) } else { (p[k.saturating_sub(1)].0, p[(k + 1).min(n - 1)].0) }; let t = (b - a).normalize_or(Vec3::X); let s = p[k].1.cross(t).normalize_or(Vec3::X); if i > 0 { len += p[k].0.distance(p[(i - 1) % n].0) }
        for (o, z) in [(-0.5f32, -0.25f32), (-0.24, 1.0), (0.24, 1.0), (0.5, -0.25)] { let q = p[k].0 + s * o * w; let d = f(q); m.verts.push(Vertex::new(q - p[k].1 * d.clamp(-0.012, 0.012) + p[k].1 * h * z, p[k].1, vec2(o * w, len) / mat.info().tile_m)); } }
    for j in 0..c as u32 - 1 { let (a, b) = (j as usize % n, (j as usize + 1) % n); if !ok[a] || !ok[b] || p[a].0.distance(p[b].0) > 0.065 { continue } for i in 0..3 { let a = j * 4 + i; m.idx.extend([a, a + 4, a + 1, a + 1, a + 4, a + 5]); } } if m.idx.is_empty() { return } let m0 = m.idx[0] as usize / 4 % n; let t = &m.idx[0..3]; let q = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot(p[m0].1) < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } }
    kit.gear(dye(m.compact().smooth_normals(75.0), mat, col), mask, 0.5, 1);
}
/// Seam ring round an arm at distance s, both sides.
pub fn arm_welt(kit: &mut Kit, f: &Field, s: f32, w: f32, h: f32, mat: Mat, col: Rgb) { for x in [1.0f32, -1.0] { let c = arm_pt(s, 0.0, 0.0); let g = girdle(f, vec3(c.x * x, c.y, c.z), vec3(AD.x * x, AD.y, 0.0), 0.12, 20); welt(kit, f, &g, w, h, true, mat, col, Mask::Body) } }
