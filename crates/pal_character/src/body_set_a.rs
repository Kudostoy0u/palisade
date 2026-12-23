//! Outfit 0 Datum (survey chief).
use super::{face::*, form::*, hair::*, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const IVORY: Rgb = [0xEF, 0xE3, 0xCC];
const CORAL: Rgb = [0xEE, 0x63, 0x45];
const INK: Rgb = [0x2A, 0x39, 0x60];
const BRASS: Rgb = [0xD9, 0x99, 0x3A];
const CREAM: Rgb = [0xF1, 0xE6, 0xCE];

/// Survey chief, late fifties: boxy ivory field coat with coral yoke, gaiters, folded ranging tripod across the back.
pub fn datum() -> Kit {
    let mut k = Kit::default(); let hide = rgb(0x9A6236); let grey = rgb(0xA9A6A3);
    let fr = Form::new(Build { fem: 0.85, bulk: 1.22, belly: 0.10, hand: 1.18 });
    let dr = Drape::new(&DrapeCfg { seed: 21, depth: 1.0, cuff: 0.50, ankle: 0.0, waist: 1.045, noise: 0.0016 });
    let face = Face { jaw: 0.86, chin: 0.84, width: 0.96, brow: 0.0, nose_w: 0.90, nose_len: 1.04, nose_f: 0.001, bridge: 0.6, lip: 1.08, mouth_w: 0.98, neck: 0.76, lash: 0.90, eye_w: 1.05, brow_w: 0.74, brow_tilt: 0.15, eye_open: 1.0, eye_tilt: 0.0004, age: 0.72, cheek: 0.62, bone: 0.95, smile: 0.0020, skin: rgb(0xD2A07C), lips: rgb(0xB06A5C), blush: rgb(0xC47E62), iris: rgb(0x55748A), hair: rgb(0x7D7977), ..Default::default() };
    let hd = Head::new(face.clone()); k.cloth(hd.mesh(1.46, 3250), Mask::Neck, 2.2, 3); hd.features(&mut k);
    // ---- cropped hair: carved cap plus a swept-over top
    let line = Line([0.068, 0.054, -0.012, -0.008, -0.064]);
    let c = cap(&hd, line, 0.0085, |q: Vec3| { let a = (q.x + 0.030).atan2(q.y + 0.02); 0.0016 * (a * 34.0 + 1.5 * noise3(q * 45.0, 2) + q.z * 30.0).sin() }); let (lo, hi) = head_box();
    // big swept masses from a low side part, over a close carved cap
    let mut r = Rng::new(77); let mut ms = vec![];
    for (row, n) in [(0usize, 6usize), (1, 6), (2, 5)] { for i in 0..n { let t = i as f32 / (n - 1) as f32; let az = lerp(-46.0, 60.0, t) + row as f32 * 8.0; let e = [44.0f32, 58.0, 74.0][row] + r.range(-3.0, 3.0); let p = [scalp(&hd, az - 34.0, e + 16.0, 0.003), scalp(&hd, az - 12.0, e + 9.0, 0.009), scalp(&hd, az + 10.0, e, 0.008), scalp(&hd, az + 26.0, e - 10.0, 0.002)]; let w = r.range(0.0092, 0.0122); ms.push(Mass::new(&p, &[w * 0.6, w, w * 0.92, w * 0.28])); } }
    for s in [1.0f32, -1.0] { for (az, el) in [(72.0f32, 24.0f32), (88.0, 14.0), (106.0, 24.0), (124.0, 10.0), (146.0, 20.0), (166.0, 4.0)] { let p = [scalp(&hd, az * s, el + 14.0, 0.002), scalp(&hd, (az + 7.0) * s, el + 2.0, 0.005), scalp(&hd, (az + 14.0) * s, el - 14.0, 0.0005)]; let w = r.range(0.0085, 0.0105); ms.push(Mass::new(&p, &[w * 0.7, w, w * 0.30])); } }
    let hf = massed(c, ms, 0.0026); wear(&mut k, hair_mesh(&|p| hf(p), lo, hi, 0.0036, 1750, grey), 1.0, 3);
    // ---- garments
    let boot = Boot { top: 0.20, shaft: 1.05, wide: 1.20, sole: 0.042, toe: 1.18 };
    let tr = Trousers { f: &fr, d: &dr, top: 1.03, hem: 0.385, loose: 0.004, flare: 0.0 };
    let top = Top { f: &fr, d: &dr, hem: 0.86, sleeve: 0.505, thick: 0.017, loose: 0.014, bag: 0.012, neck_r: 0.066, neck_y: 1.468, vee: 0.040, roll: 0.060 };
    let skirt = Prof::new(&[(0.80, [0.252, 0.172, 0.214]), (0.90, [0.234, 0.158, 0.194]), (0.98, [0.204, 0.142, 0.162]), (1.04, [0.168, 0.124, 0.126]), (1.10, [0.155, 0.115, 0.110])]);
    let coat = |p: Vec3| { let y = p.y; let mut d = top.sdf(p); let q = ax(p);
        if y < 1.12 && q.x < 0.32 { let [a, f, b] = skirt.at(y); let th = torso_uv(p).x / 0.15; let flute = 0.0055 * (th * 7.0 + 0.6).sin() * smoothstep(1.02, 0.86, y); let s = super_ell(p.x, -p.z, a, f, b, 2.35) - flute; d = su(d.max(0.86 - y), s.max(y - 1.10), 0.030);
            d = ss(d, (q.x - 0.004 - 0.16 * (0.985 - y).max(0.0)).max(y - 0.985).max(-p.z), 0.006); // back vent
            d = si(d, 0.853 - y, 0.007) }
        if q.x < 0.16 { d += 0.0032 * bump(p.x - 0.030, 0.0022) * (p.z < 0.0) as i32 as f32 * (y < 1.45) as i32 as f32 } // overlapped front edge
        d + 0.0022 * bump(yoke(p), 0.0030) };
    let m = nets(vec3(-0.66, 0.83, -0.24), vec3(0.66, 1.56, 0.26), 0.0080, 0.0045, &coat);
    let m = cull_inside(m, &|p: Vec3| hd.neck(p) + 0.010, 0.002); let m = reduce(&m, 3700, &|_| 0.24);
    let cuffz = |p: Vec3| 0.445 - arm_co(ax(p)).x;
    let m = paint_zones(m, Mat::Fabric, IVORY, &[zone(Mat::Fabric, CORAL, yoke), zone(Mat::Fabric, INK, move |p: Vec3| cuffz(p).max(-arm_co(ax(p)).y - 0.12))]);
    let rub = rgb(0xFFF8E8); k.cloth(worn(m, &coat, 5, 0.12, rub), Mask::Coat2, 1.1, 3);
    let m = nets(vec3(-0.24, 0.36, -0.20), vec3(0.24, 1.0, 0.22), 0.0085, 0.0045, &|p| tr.sdf(p)); let m = reduce(&cull_inside(m, &coat, 0.012), 1650, &|_| 0.22); let tf = |p: Vec3| tr.sdf(p); k.cloth(worn(set_paint(m, Mat::Fabric, INK), &tf, 4, 0.18, rgb(0x6B7CA6)), Mask::Body, 1.0, 3);
    boots(&mut k, &boot, &BootLook { upper: hide, mat: Mat::Leather, toe: Some(mul_rgb(hide, 0.66)), sole: rgb(0x3A3340), lace: None, collar: INK, tris: 720 });
    gaiters(&mut k, &fr, &boot, 0.125, 0.425, Mat::Fabric, mul_rgb(IVORY, 0.90), hide, BRASS, 620);
    gloves(&mut k, 1.18, Mat::Leather, hide, Some(mul_rgb(hide, 0.70)), 0.055, mul_rgb(hide, 0.82), 730);
    // ---- coat furniture
    let cf = |p: Vec3| coat(p); let nb = |p: Vec3| fr.torso(p) - 0.020; collar(&mut k, &nb, 1.545, 0.066, 0.040, 0.056, 0.38, Mat::Fabric, INK);
    // seams and bound edges
    let seam = mul_rgb(IVORY, 0.80); arm_welt(&mut k, &cf, 0.030, 0.0085, 0.0024, Mat::Fabric, mul_rgb(CORAL, 0.78));
    let ye = |back: bool| (0..12).map(|i| { let x = lerp(-0.132, 0.132, i as f32 / 11.0); let ax = x.abs(); if back { over(&cf, x, 1.330 - 0.030 * smoothstep(0.02, 0.16, ax), 1.0, 0.0) } else { over(&cf, x, 1.385 + 0.020 * smoothstep(0.02, 0.14, ax), -1.0, 0.0) } }).collect::<Vec<_>>();
    for b in [true, false] { welt(&mut k, &cf, &ye(b), 0.0095, 0.0026, false, Mat::Fabric, mul_rgb(CORAL, 0.76), Mask::Body) }
    let col = |x: f32, y0: f32, y1: f32, n: usize| (0..n).map(|i| over(&cf, x, lerp(y0, y1, i as f32 / (n - 1) as f32), 1.0, 0.0)).collect::<Vec<_>>(); welt(&mut k, &cf, &col(0.0, 1.325, 1.00, 11), 0.0080, 0.0022, false, Mat::Fabric, seam, Mask::Coat2);
    for s in [1.0f32, -1.0] { let p: Vec<Vec3> = (0..14).map(|i| { let t = i as f32 / 13.0; over(&cf, s * lerp(0.112, 0.128, t), lerp(1.300, 0.875, t), 1.0, 0.0) }).collect(); welt(&mut k, &cf, &p, 0.0080, 0.0022, false, Mat::Fabric, seam, Mask::Coat2); }
    let hb: Vec<Vec3> = (0..34).map(|i| { let a = 0.17 + (TAU - 0.34) * i as f32 / 33.0; let o = vec3(a.sin(), 0.0, a.cos()); cast(&cf, vec3(0.0, 0.868, 0.0) + o * 0.42, -o, 0.42, 0.0).unwrap_or(o * 0.2) }).collect(); welt(&mut k, &cf, &hb, 0.020, 0.0030, false, Mat::Fabric, mul_rgb(IVORY, 0.86), Mask::Coat2);
    for i in 0..5 { let y = 1.375 - i as f32 * 0.082; if i == 4 { continue } stick(&mut k, &cf, button(0.0105, Mat::MetalBare, BRASS), vec3(0.012, y, -0.15), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1) }
    for s in [1.0f32, -1.0] { pocket(&mut k, &cf, vec3(0.128 * s, 0.945, -0.13), vec3(0.62 * s, 0.0, -1.0), Vec3::Y, 0.112, 0.118, Mat::Fabric, IVORY, Some((IVORY, BRASS)), Mask::Coat2); }
    pocket(&mut k, &cf, vec3(-0.082, 1.300, -0.15), vec3(-0.25, 0.0, -1.0), Vec3::Y, 0.082, 0.090, Mat::Fabric, IVORY, Some((IVORY, BRASS)), Mask::Torso);
    // raised shoulder flap, right side only: a stiff coral leaf standing off the sleeve head
    let fo = densify(&[vec2(-0.052, 0.050), vec2(0.052, 0.050), vec2(0.056, -0.040), vec2(0.032, -0.064), vec2(-0.056, -0.064)], 0.035); let fl = |p: Vec3| su(fr.torso(p) - 0.018, fr.arm(p) - 0.028, 0.05) - 0.004 - 0.012 * smoothstep(0.03, 0.09, arm_co(p).x);
    k.gear(dye(plate(&fl, SH + AD * 0.018 + AP * 0.07, AP + vec3(0.0, 0.25, 0.0), -AD, &fo, &Plate { thick: 0.010, puff: 0.004, inset: 0.006, rows: 2, lift: 0.0 }), Mat::Fabric, CORAL), Mask::Body, 1.0, 2);
    belt(&mut k, &cf, 1.045, 0.050, Mat::Leather, INK, BRASS, Mask::Torso);
    let bf = |p: Vec3| coat(p) - 0.006; hang(&mut k, &bf, pouch(0.082, 0.096, 0.040, Mat::Leather, hide, mul_rgb(hide, 0.78), BRASS).at(vec3(0.0, -0.035, 0.0)), vec3(0.17, 1.045, 0.02), vec3(1.0, 0.0, 0.15), Mask::Torso, 2);
    { let (p, n) = touch(&cf, vec3(0.088, 1.418, -0.15), vec3(0.25, 0.35, -1.0)); k.stiff(mark(0.046, CREAM).rot(facez(n, Vec3::Y)).at(p), p, Mask::Torso, 0.1, 0) }
    // ---- folded ranging tripod: head low on the right hip, legs splaying apart above the left shoulder
    let (a, b) = (vec3(0.215, 0.965, 0.225), vec3(-0.235, 1.760, 0.200)); let d = (b - a).normalize(); let side = d.cross(Vec3::Z).normalize(); let mut m = MeshData::new(); let len = a.distance(b); let steel = rgb(0x4A5468);
    for (o, z, l) in [(-1.0f32, 0.0f32, 1.0f32), (1.0, 0.004, 0.955), (0.0, 0.034, 1.045)] { let at = |t: f32| { let sp = lerp(0.024, 0.074, smoothstep(0.62, 1.0, t)); a + d * len * t + side * o * sp + Vec3::Z * (z * lerp(1.0, 1.9, smoothstep(0.62, 1.0, t))) }; let (p0, pm, p1) = (at(0.06), at(0.62), at(l));
        m.append(&ranging_pole(p0, pm, Vec3::Z, 0.026, 0.021, 0.062, Mat::WoodPainted, [CREAM, CORAL, INK])); m.append(&ranging_pole(pm - d * 0.012, p1, Vec3::Z, 0.021, 0.017, 0.050, Mat::WoodPainted, [CREAM, CORAL, INK]));
        let e = (p1 - pm).normalize(); m.append(&dye(beam(pm - d * 0.030, pm + e * 0.022, Vec3::Z, 0.035, 0.030), Mat::GunMetal, steel)); m.append(&dye(cylinder(0.0060, 0.0060, 0.022, 6, 0.001).rx(PI * 0.5).at(pm + Vec3::Z * 0.014), Mat::MetalBare, BRASS)); // leg clamp and its thumb screw
        m.append(&dye(cylinder(0.0145, 0.0145, 0.034, 8, 0.002).rot(Quat::from_rotation_arc(Vec3::Y, e)).at(p1 - e * 0.020), Mat::GunMetal, steel)); m.append(&dye(cylinder(0.0105, 0.0022, 0.062, 7, 0.0).rot(Quat::from_rotation_arc(Vec3::Y, e)).at(p1 + e * 0.012), Mat::MetalBare, rgb(0xB9C4C6))); m.append(&dye(cylinder(0.0195, 0.0195, 0.0055, 9, 0.001).rot(Quat::from_rotation_arc(Vec3::Y, e)).at(p1 + e * 0.012), Mat::MetalBare, BRASS)); }
    let mid = Vec3::Z * 0.012; let q = Quat::from_rotation_arc(Vec3::Y, d); m.append(&dye(lathe(&[vec2(0.0, -0.030), vec2(0.026, -0.030), vec2(0.030, -0.024), vec2(0.030, -0.008), vec2(0.056, -0.004), vec2(0.060, 0.004), vec2(0.060, 0.022), vec2(0.052, 0.030), vec2(0.034, 0.034), vec2(0.0, 0.034)], 18).rot(q).at(a + mid), Mat::MetalBare, BRASS));
    for t in [0.26f32, 0.52] { let c = a + d * len * t + mid; let y = Vec3::Z; let g: Vec<Vec3> = (0..=12).map(|i| { let an = i as f32 / 12.0 * std::f32::consts::TAU; c + side * an.cos() * 0.052 + y * (an.sin() * 0.036) }).collect(); m.append(&dye(loft(&g, |_, a| vec2(a.cos() * 0.004, a.sin() * 0.013), 6), Mat::Leather, hide)); }
    let hub = vec3(0.0, 1.33, 0.14); k.stiff(m, hub, Mask::Torso, 5.0, 3);
    // sling across the chest
    let sp = curve(&[vec3(0.150, 1.085, 0.13), vec3(0.185, 1.13, 0.0), vec3(0.115, 1.17, -0.15), vec3(0.0, 1.275, -0.17), vec3(-0.085, 1.40, -0.12), vec3(-0.118, 1.49, -0.01), vec3(-0.105, 1.46, 0.10), vec3(-0.060, 1.395, 0.16), vec3(-0.015, 1.33, 0.16)], 30);
    k.gear(dye(strap(&cf, &sp, &Strap { width: 0.036, thick: 0.0050, lift: 0.0015, closed: false, taut: 0.7 }), Mat::Leather, hide), Mask::Torso, 1.0, 2);
    // working kit, deliberately lopsided: field book and plumb bob on the left hip, pencils in the breast pocket
    hang(&mut k, &bf, pouch(0.128, 0.150, 0.046, Mat::Leather, mul_rgb(hide, 0.86), mul_rgb(hide, 0.66), BRASS).rx(-0.12).at(vec3(0.0, -0.050, 0.012)), vec3(-0.165, 1.030, 0.075), vec3(-0.80, 0.0, 0.62), Mask::Torso, 3);
    { let (p, _) = touch(&bf, vec3(-0.165, 1.030, -0.055), vec3(-1.0, 0.0, -0.30)); let p = p + vec3(-0.018, 0.0, 0.0); let mut m = dye(lathe(&[vec2(0.0, -0.058), vec2(0.004, -0.050), vec2(0.0175, -0.020), vec2(0.0185, -0.008), vec2(0.012, 0.002), vec2(0.0065, 0.006), vec2(0.0065, 0.016), vec2(0.0, 0.018)], 10).at(p - Vec3::Y * 0.128), Mat::MetalBare, BRASS); m.append(&dye(cord(&[p, p + vec3(-0.004, -0.060, 0.0), p - Vec3::Y * 0.112], 0.0026, 5), Mat::Fabric, CORAL)); k.custom(m, false, |q| dangle(q, Mask::Coat, 0.7 * smoothstep(p.y, p.y - 0.10, q.y)), 0.9, 1); }
    for (i, c) in [CORAL, INK].iter().enumerate() { let (p, n) = touch(&cf, vec3(-0.098 + 0.020 * i as f32, 1.350, -0.15), vec3(-0.25, 0.0, -1.0)); let p = p + n * 0.007; let t = vec3(0.04 - 0.05 * i as f32, 1.0, 0.0).normalize(); let mut m = dye(tube(&[p - t * 0.020, p + t * (0.030 - 0.008 * i as f32)], &[0.0050], 6), Mat::WoodPainted, *c); m.append(&dye(cylinder(0.0050, 0.0008, 0.013, 6, 0.0).rot(Quat::from_rotation_arc(Vec3::Y, t)).at(p + t * (0.030 - 0.008 * i as f32)), Mat::WoodPainted, CREAM)); k.stiff(m, p, Mask::Torso, 0.4, 1) }
    let h = |p: Vec3| coat(p) - 0.005; stick(&mut k, &h, buckle(0.036, BRASS).rz(0.9), vec3(0.0, 1.275, -0.17), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1);
    k
}
/// Coral yoke: over the shoulders, curved lower edge, sleeves excluded past the sleeve head.
fn yoke(p: Vec3) -> f32 { let q = ax(p); let e = if p.z > 0.0 { 1.330 - 0.030 * smoothstep(0.02, 0.16, q.x) } else { 1.385 + 0.020 * smoothstep(0.02, 0.14, q.x) }; let c = arm_co(q); (lerp(1.385, e, smoothstep(-0.03, 0.05, p.z)) - p.y).max(c.x - 0.028) }
