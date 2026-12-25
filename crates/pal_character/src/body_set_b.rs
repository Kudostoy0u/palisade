//! Outfits 1 Tidewright (dock rigger), 2 Kilnhand (brick and foundry), 3 Weatherglass (forecaster).
use super::{face::*, heads, form::*, hair::*, rig::*, sculpt::*, wear::*};
use pal_core::math::sdf::{cone, si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::J;
use pal_core::*;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

const CREAM: Rgb = [0xF1, 0xE6, 0xCE];
const INK: Rgb = [0x2A, 0x39, 0x60];
const ZINC: Rgb = [0xB9, 0xC4, 0xC6];
const BRASS: Rgb = [0xD9, 0x99, 0x3A];

/// Sleeveless body garment over a shirt field, with armholes and a round/V neck.
fn sleeveless(fr: &Form, shirt: &Field, p: Vec3, t: f32, hem: f32, vee: f32, neck: f32) -> f32 {
    let q = ax(p); let y = p.y; let mut d = if y > 1.28 { su(fr.torso(p) - t, shirt(p) - 0.0125 * smoothstep(1.28, 1.36, y), 0.014) } else { fr.torso(p) - t };
    let r = vec2(p.x, p.z - 0.012).length(); let fz = (-p.z / r.max(0.02)).max(0.0); let ny = 1.505 - vee * fz.powi(2) * smoothstep(0.10, 0.0, q.x) + 0.024 * ((p.z - 0.012) / r.max(0.02)).max(0.0); d = ss(d, (r - neck).max(ny - 0.03 - y), 0.012); d = si(d, y - ny - (r - neck).max(0.0), 0.012);
    let c = arm_co(q); d = ss(d, (0.046 - c.x).max(-0.118 - 0.30 * (c.x - 0.05).max(0.0) - c.y), 0.012); si(d, hem - y, 0.010)
}

/// Broad dock rigger in a teal oilskin with a square shoulder flap, rope coil on a peg-board.
pub fn tidewright() -> Kit { tidewright_with(&mut vec![]) }
fn tidewright_with(shapes: &mut Vec<Relief>) -> Kit {
    let mut k = Kit::default(); let (teal, rust, tan, wood) = (rgb(0x2B9A98), rgb(0xB65434), rgb(0xB07A48), rgb(0xB98B58));
    static FR: OnceLock<Form> = OnceLock::new(); let fr = FR.get_or_init(|| Form::new(Build { fem: 0.0, bulk: 1.36, belly: 0.34, hand: 1.22 }));
    static DR: OnceLock<Drape> = OnceLock::new(); let dr = DR.get_or_init(|| Drape::new(&DrapeCfg { seed: 31, depth: 1.05, cuff: 0.235, ankle: 0.0, waist: 1.04, noise: 0.0018 }));
    static HD: OnceLock<(Head, Grown)> = OnceLock::new(); let grown = heads::grow(1, &mut k); let (hd, hair) = HD.get_or_init(move || grown); let face = hd.f.clone();
    // ---- shirt, trousers, oilskin
    static TOP: OnceLock<Top> = OnceLock::new(); let sh = TOP.get_or_init(|| Top { f: fr, d: dr, hem: 1.00, sleeve: 0.250, thick: 0.010, loose: 0.013, bag: 0.004, neck_r: 0.066, neck_y: 1.500, vee: 0.040, roll: 0.056 }); let shf = move |p: Vec3| sh.sdf(p);
    static TR: OnceLock<Trousers> = OnceLock::new(); let tr = TR.get_or_init(|| Trousers { f: fr, d: dr, top: 0.985, hem: 0.270, loose: 0.014, flare: 0.022 }); let trf = move |p: Vec3| tr.sdf(p);
    static SKIRT: OnceLock<Prof<3>> = OnceLock::new(); let skirt = SKIRT.get_or_init(|| Prof::new(&[(0.84, [0.236, 0.168, 0.186]), (0.92, [0.226, 0.164, 0.176]), (1.00, [0.208, 0.156, 0.150]), (1.08, [0.194, 0.150, 0.128])]));
    let oil = move |p: Vec3| { let y = p.y; let mut d = sleeveless(fr, &shf, p, 0.020 + 0.006 * smoothstep(1.3, 1.1, y), 0.90, 0.075, 0.076); if y < 1.10 { let [a, f, b] = skirt.at(y); let th = torso_uv(p).x / 0.15; let s = super_ell(p.x, -p.z, a, f, b, 2.4) - 0.0045 * (th * 6.0).sin() * smoothstep(1.02, 0.90, y); d = su(d, s.max(y - 1.07), 0.03); d = si(d, 0.885 - y, 0.008); } d - dr.torso(p) * 0.7 * smoothstep(1.42, 1.34, y) + 0.0034 * bump(p.x - 0.045, 0.0022) * (p.z < 0.0) as i32 as f32 };
    let of = move |p: Vec3| oil(p); let ib = |p: Vec3| hd.neck(p) + 0.012;
    let m = nets(vec3(-0.46, 1.0, -0.24), vec3(0.46, 1.55, 0.24), 0.0078, 0.0045, &shf); let m = reduce(&cull_inside(cull_inside(m, &|p: Vec3| { let c = arm_co(ax(p)); oil(p).max((c.x + 0.015).min(c.y + 0.105 + 0.30 * (c.x - 0.05).max(0.0))) }, 0.009), &ib, 0.002), 1540, &|_| 0.22); k.cloth(worn(set_paint(m, Mat::Fabric, CREAM), &shf, 3, 0.14, rgb(0xFFFAEC)), Mask::Body, 1.0, 3); k.name_rest("shirt");
    let m = nets(vec3(-0.27, 0.25, -0.22), vec3(0.27, 1.05, 0.24), 0.0085, 0.0045, &trf); let m = reduce(&cull_inside(m, &oil, 0.012), 2030, &|_| 0.22); let oat = rgb(0xDCC9A4);
    let m = paint_zones(m, Mat::Fabric, oat, &[zone(Mat::Fabric, rust, |p: Vec3| p.y - 0.318)]); k.cloth(worn(m, &trf, 4, 0.22, rgb(0xF6EAD0)), Mask::Body, 1.0, 3); k.name_rest("trousers");
    let m = reduce(&nets(vec3(-0.27, 0.87, -0.25), vec3(0.27, 1.55, 0.25), 0.0076, 0.0042, &oil), 2300, &|_| 0.24); let m = paint_zones(m, Mat::Leather, teal, &[zone(Mat::Leather, mul_rgb(teal, 0.72), |p: Vec3| p.y - 0.915)]); k.cloth(worn(m, &oil, 5, 0.16, rgb(0x8FD2CB)), Mask::Coat2, 1.1, 3); k.name_rest("coat");
    let dk = mul_rgb(teal, 0.62); for s in [1.0f32, -1.0] { let p: Vec<Vec3> = (0..12).map(|i| { let t = i as f32 / 11.0; over(&of, s * lerp(0.150, 0.165, t), lerp(1.290, 0.90, t), 1.0, 0.0) }).collect(); welt(&mut k, &of, &p, 0.010, 0.0028, false, Mat::Leather, dk, Mask::Coat2); let p: Vec<Vec3> = (0..9).map(|i| { let t = i as f32 / 8.0; over(&of, s * lerp(0.030, 0.165, t), lerp(1.215, 1.265, t), -1.0, 0.0) }).collect(); welt(&mut k, &of, &p, 0.010, 0.0028, false, Mat::Leather, dk, Mask::Torso); }
    let hm: Vec<Vec3> = (0..34).map(|i| { let a = TAU * i as f32 / 34.0; let o = vec3(a.sin(), 0.0, a.cos()); cast(&of, vec3(0.0, 0.915, 0.0) + o * 0.42, -o, 0.42, 0.0).unwrap_or(o * 0.2) }).collect(); welt(&mut k, &of, &hm, 0.010, 0.0030, true, Mat::Leather, CREAM, Mask::Coat2); k.name_rest("coat_seam");
    for i in 0..4 { for s in [0.0f32, 1.0] { let y = 1.345 - i as f32 * 0.082; stick(&mut k, &of, button(0.011, Mat::WoodPainted, wood), vec3(0.030 - 0.062 * s, y, -0.2), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1) } } k.name_rest("button");
    bare_arms(&mut k, fr, 0.215, face.skin, face.blush, true, 1060); k.name_rest("hands");
    for s in [1.0f32, -1.0] { let g = |p: Vec3| fr.arm(p); let c0 = arm_pt(WRIST - 0.055, 0.0, 0.0); let c = vec3(c0.x * s, c0.y, c0.z); let ad = vec3(AD.x * s, AD.y, 0.0); for o in [-0.016f32, 0.010] { let r = girdle(&g, c + ad * o, ad, 0.07, 14); k.gear(dye(strap(&g, &r, &Strap { width: 0.027, thick: 0.0045, lift: 0.0005, closed: true, taut: 0.6 }), Mat::Leather, mul_rgb(tan, 1.0 + o * 4.0)), Mask::Hand, 0.6, 1); } } k.name_rest("bracelet");
    let boot = Boot { top: 0.290, shaft: 1.30, wide: 1.24, sole: 0.044, toe: 1.22 }; boots(&mut k, &boot, &BootLook { upper: mul_rgb(teal, 0.80), mat: Mat::Leather, toe: Some(rgb(0x34424A)), sole: CREAM, lace: None, collar: CREAM, tris: 740 }); k.name_rest("boots");
    belt(&mut k, &of, 1.020, 0.050, Mat::Leather, tan, BRASS, Mask::Torso); k.name_rest("belt");
    let bf = |p: Vec3| oil(p) - 0.006; hang(&mut k, &bf, snaplink(0.075, rust), vec3(0.150, 1.000, -0.12), vec3(0.8, 0.0, -1.0), Mask::Torso, 1); hang(&mut k, &bf, pouch(0.098, 0.110, 0.045, Mat::Leather, tan, mul_rgb(tan, 0.78), BRASS).at(vec3(0.0, -0.045, 0.0)), vec3(-0.19, 1.010, 0.0), vec3(-1.0, 0.0, -0.2), Mask::Torso, 2); k.name_rest("pouch");
    { let (p, n) = touch(&of, vec3(-0.105, 1.300, -0.2), vec3(-0.3, 0.1, -1.0)); k.stiff(mark(0.050, CREAM).rot(facez(n, Vec3::Y)).at(p), p, Mask::Torso, 0.1, 0) } k.name_rest("badge");
    // ---- square sailor-width flap: over the shoulders and down the back
    let hug = |p: Vec3| oil(p).min(shf(p)); let flap = |u: f32, v: f32, up: f32| { let x = lerp(-0.205, 0.205, u); let top = v < 0.16; let clip = ((u - 0.78) / 0.22).max(0.0) * 0.050 * smoothstep(0.70, 1.0, v); let y = lerp(1.47, 1.085, ((v - 0.16) / 0.84).max(0.0)) + clip; let nx = x; let z0 = lerp(0.092, -0.020, smoothstep(0.066, 0.108, x.abs())); // the front edge is a U around the neck
        let p = if top { cast(&hug, vec3(nx, 1.70, lerp(z0, 0.092, v / 0.16)), Vec3::NEG_Y, 0.4, lerp(0.0010, 0.008, (v / 0.12).min(1.0)) + up).unwrap_or(vec3(nx, 1.5, 0.0)) } else { over(&hug, nx, y.min(1.45), 1.0, 0.009 + up + 0.020 * smoothstep(0.45, 1.0, v)) }; p + vec3(0.0, 0.0, 0.006 * (u * 11.0).sin() * smoothstep(0.6, 1.0, v)) };
    let fw = |p: Vec3| calm(dangle(p, Mask::Torso, 0.75 * smoothstep(1.32, 1.10, p.y) * smoothstep(0.0, 0.08, p.z)), 0.75); k.custom(dye(sheet(17, 15, 0.0055, Vec3::Z, |u, v| flap(u, v, 0.0)), Mat::Leather, mul_rgb(teal, 1.08)), false, fw, 1.4, 3); k.name_rest("flap");
    let mut m = sheet(2, 13, 0.0030, Vec3::Z, |a, v| flap(lerp(0.055, 0.095, a), lerp(0.20, 0.935, v), 0.0035)); m.append(&sheet(2, 13, 0.0030, Vec3::Z, |a, v| flap(lerp(0.905, 0.945, a), lerp(0.20, 0.935, v), 0.0035))); m.append(&sheet(17, 2, 0.0030, Vec3::Z, |u, b| flap(lerp(0.055, 0.945, u), lerp(0.895, 0.935, b), 0.0035))); k.custom(dye(m, Mat::Leather, CREAM), false, fw, 0.8, 2); k.name_rest("flap_trim");
    // ---- peg-board and coil
    let hub = vec3(0.0, 1.300, 0.0); let z0 = over(&of, 0.0, 1.29, 1.0, 0.026).z.max(over(&of, 0.08, 1.30, 1.0, 0.026).z); let mut m = MeshData::new();
    for i in 0..3 { let o = (i as f32 - 1.0) * 0.062; m.append(&dye(bbox(vec3(0.056, 0.300, 0.017), 0.004, 1).at(vec3(o, 0.0, 0.0)), Mat::WoodPlanks, mul_rgb(wood, [0.94, 1.06, 0.98][i]))); } for y in [0.095f32, -0.095] { m.append(&dye(bbox(vec3(0.196, 0.030, 0.014), 0.004, 1).at(vec3(0.0, y, 0.012)), Mat::WoodPlanks, mul_rgb(wood, 0.80))); }
    for (x, y) in [(-0.055f32, 0.105f32), (0.055, 0.105), (0.0, -0.105)] { m.append(&dye(cylinder(0.0125, 0.0105, 0.100, 9, 0.003).rx(PI * 0.5 - 0.14).at(vec3(x, y, 0.012)), Mat::WoodRough, mul_rgb(wood, 1.12))); }
    let mut rp = MeshData::new(); for t in 0..5 { let z = 0.032 + (t % 3) as f32 * 0.0205; let s = [1.0, 0.985, 1.0, 0.895, 0.885][t]; let ph = t as f32 * 1.3; let p: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; vec3(a.cos() * 0.206 * s, a.sin() * 0.232 * s - 0.018 + 0.006 * (a * 3.0 + ph).sin(), z + 0.005 * (a * 2.0 + ph).sin()) }).collect(); rp.append(&cord(&p, 0.0140, 5)); }
    m.append(&dye(rp, Mat::Fabric, CREAM)); for a in [0.35f32, 2.0, 3.6, 5.1] { let c = vec3(a.cos() * 0.196, a.sin() * 0.222 - 0.018, 0.052); m.append(&dye(bbox(vec3(0.056, 0.030, 0.072), 0.010, 1).rz(a).at(c), Mat::Fabric, rust)); }
    let o = vec3(0.0, 1.362, z0 + 0.010); k.stiff(m.at(o), hub, Mask::Torso, 2.2, 3); k.name_rest("rope");
    // the working end hangs loose off the left peg, whipped in rust
    let a = o + vec3(-0.165, -0.150, 0.062); let p = curve(&[a, a + vec3(-0.030, -0.090, 0.016), a + vec3(-0.018, -0.200, 0.010), a + vec3(-0.036, -0.330, 0.014)], 9); let mut m = dye(cord(&p, 0.0135, 6), Mat::Fabric, CREAM); m.append(&dye(cylinder(0.0170, 0.0165, 0.050, 8, 0.003).at(p[8] + Vec3::Y * 0.006), Mat::Fabric, rust)); k.custom(m, false, |q| dangle(q, Mask::Torso, smoothstep(a.y - 0.02, a.y - 0.18, q.y)), 1.2, 2); k.name_rest("rope_end");
    // hooked spike on the right hip only
    { let (p, _) = touch(&of, vec3(0.19, 0.985, 0.03), Vec3::X); let p = p + Vec3::X * 0.016; let mut m = dye(tube(&curve(&[p + Vec3::Y * 0.055, p, p - Vec3::Y * 0.110, p + vec3(0.0, -0.160, -0.022), p + vec3(0.0, -0.165, -0.062), p + vec3(0.0, -0.135, -0.084)], 14), &[0.0085], 6), Mat::GunMetal, rgb(0x6E7B84)); m.append(&dye(cylinder(0.0165, 0.0150, 0.105, 8, 0.004).at(p + Vec3::Y * 0.005), Mat::WoodRough, wood)); m.append(&dye(bbox(vec3(0.020, 0.030, 0.048), 0.004, 1).at(p - Vec3::Y * 0.018), Mat::Leather, tan)); k.stiff(m, p, Mask::Coat2, 1.0, 2) } k.name_rest("hook");
    shapes.push(("head", Arc::new(move |p| hd.sdf(p)))); shapes.push(("hair_cap", Arc::new(move |p| hair.cap(hd, p)))); shapes.push(("hair", Arc::new(move |p| hair.coiled(hd, p)))); shapes.push(("beard", Arc::new(move |p| hair.beard(hd, p))));
    shapes.extend([("shirt", Arc::new(shf) as _), ("trousers", Arc::new(trf) as _), ("coat", Arc::new(oil) as _), ("hands", Arc::new(move |p| bare_arm(fr, ax(p), fr.b.hand)) as _), ("boots", Arc::new(move |p| boot_leather(&boot, ax(p))) as _)]);
    k
}

/// Foundry hand: plum shirt, clay leather apron with split tails, ochre straps crossed on the back, tongs in a holster.
pub fn kilnhand() -> Kit { kilnhand_with(&mut vec![]) }
fn kilnhand_with(shapes: &mut Vec<Relief>) -> Kit {
    let mut k = Kit::default(); let (plum, ochre, clay, coal) = (rgb(0x7A3F5E), rgb(0xD9993A), rgb(0xC0714E), rgb(0x3A3B48));
    static FR: OnceLock<Form> = OnceLock::new(); let fr = FR.get_or_init(|| Form::new(Build { fem: 0.75, bulk: 1.55, belly: 0.26, hand: 1.20 }));
    static DR: OnceLock<Drape> = OnceLock::new(); let dr = DR.get_or_init(|| Drape::new(&DrapeCfg { seed: 41, depth: 1.0, cuff: 0.225, ankle: 0.23, waist: 1.03, noise: 0.0018 }));
    static HD: OnceLock<(Head, Grown)> = OnceLock::new(); let grown = heads::grow(2, &mut k); let (hd, hair) = HD.get_or_init(move || grown); let face = hd.f.clone();
    // ---- knotted head-wrap
    let edge = move |q: Vec3| lerp(0.056, -0.034, smoothstep(0.085, -0.085, q.z));
    let wrap = move |p: Vec3| { let q = Head::local(p); let e = q.y - edge(q); let a = q.x.atan2(q.z); let w = (q.y * 95.0 + 2.2 * (a * 0.5).sin().abs() * 3.0 + 0.8 * noise3(q * 18.0, 7)).sin(); let fold = 0.0030 * w.abs().powf(0.6); let vol = 0.0085 + 0.0085 * smoothstep(0.02, 0.10, q.y) * smoothstep(0.07, -0.05, q.z); let d = si(hd.skull(p) - (vol + fold) * HS, -e, 0.008); if d > 0.05 { return d }
        // one flat knot over the left temple with two short ends: measured on the surface of the wrap, so it lies close everywhere
        const AT: Vec3 = Vec3::new(-0.0600, 0.0640, 0.0560); let n = AT.normalize(); let r = q - AT; let r = r - n * r.dot(n); let up = (Vec3::Y - n * n.y).normalize(); let (u, v, s) = (r.dot(n.cross(up)), r.dot(up), hd.skull(p) / HS - vol);
        let flat = |u: f32, v: f32, s: f32, a: Vec3| (((u / a.x).powi(2) + (v / a.y).powi(2) + (s / a.z).powi(2)).sqrt() - 1.0) * a.z;
        let end = |turn: f32, long: f32| { let (a, b) = (u * turn.cos() + v * turn.sin(), v * turn.cos() - u * turn.sin()); flat(a - 0.010 - long * 0.5, b, s - 0.0030, vec3(long * 0.62, 0.0050 + 0.18 * a.max(0.0), 0.0052)).max(a - 0.010 - long) };
        let knot = flat(u, v, s - 0.0030, vec3(0.0125, 0.0150, 0.0105)) - 0.0010 * ((v + 0.5 * u) * 560.0).sin(); su(su(d, end(-0.75, 0.030).min(end(-1.65, 0.024)), 0.0020), knot, 0.0016) };
    let (lo, hi) = head_box(); let m = reduce(&nets(lo, hi + vec3(0.0, 0.03, 0.02), 0.0044, 0.0026, &wrap), 1400, &|_| 0.3); wear(&mut k, set_paint(m, Mat::Fabric, ochre), 1.0, 3); k.name_rest("wrap");
    let kn = Head::world(vec3(0.0, 0.006, -0.118)); let mut m = dye(bbox(vec3(0.052, 0.040, 0.036), 0.016, 3).rz(0.25).at(kn), Mat::Fabric, mul_rgb(ochre, 0.94)); for (s, l) in [(1.0f32, 0.150f32), (-1.0, 0.115)] { m.append(&dye(sheet(4, 7, 0.005, Vec3::Z, |u, v| { let w = lerp(0.012, 0.030, v) * (u - 0.5) * 2.0; kn + vec3(s * (0.014 + 0.050 * v) + w * 0.92, -0.010 - l * v - w * 0.35 * s, 0.010 + 0.036 * (v * 2.4).sin() + 0.006 * (u * 6.0).sin()) }), Mat::Fabric, ochre)); } k.custom(m, false, |p| sway(smoothstep(0.02, 0.11, p.distance(kn))), 1.0, 3); k.name_rest("wrap_tails");
    for s in [1.0f32, -1.0] { let p = Head::world(vec3(0.0775 * s, -0.052, -0.004)); let r: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; p + vec3(0.003 * s, a.sin() * 0.013, a.cos() * 0.013) }).collect(); k.bone(dye(cord(&r, 0.0022, 5), Mat::MetalBare, BRASS), J::Head, 0.3, 0) } k.name_rest("earring");
    // ---- shirt, trousers
    static TOP: OnceLock<Top> = OnceLock::new(); let sh = TOP.get_or_init(|| Top { f: fr, d: dr, hem: 1.015, sleeve: 0.245, thick: 0.012, loose: 0.016, bag: 0.010, neck_r: 0.066, neck_y: 1.490, vee: 0.055, roll: 0.060 }); let shf = move |p: Vec3| sh.sdf(p) + 0.010 * smoothstep(1.075, 1.040, p.y) - 0.009 * bump(vec2(p.x, p.y - 1.420).length(), 0.110) * smoothstep(0.0, -0.05, p.z); // a little fuller where the hand straightens the collar
    static TR: OnceLock<Trousers> = OnceLock::new(); let tr = TR.get_or_init(|| Trousers { f: fr, d: dr, top: 1.045, hem: 0.200, loose: 0.013, flare: 0.006 }); let trf = move |p: Vec3| tr.sdf(p) - 0.004 * smoothstep(0.96, 1.02, p.y); let body = move |p: Vec3| shf(p).min(trf(p));
    let m = nets(vec3(-0.46, 1.0, -0.26), vec3(0.46, 1.55, 0.26), 0.0080, 0.0045, &shf); let m = cull_inside(m, &|p: Vec3| hd.neck(p) + 0.012, 0.002); let m = reduce(&m, 2180, &|_| 0.23); let m = paint_zones(m, Mat::Fabric, plum, &[zone(Mat::Fabric, mul_rgb(plum, 1.25), |p: Vec3| 0.182 - arm_co(ax(p)).x + 10.0 * (arm_co(ax(p)).y < -0.16) as i32 as f32)]); k.cloth(worn(m, &shf, 3, 0.16, rgb(0xB57A97)), Mask::Body, 1.0, 3); k.name_rest("shirt");
    // Keep the full trouser surface behind the split apron when the knee rises.
    let tight = move |p: Vec3| trf(p) + 0.024 * smoothstep(0.075, 0.025, p.x.abs()) * smoothstep(0.66, 0.74, p.y) * smoothstep(0.13, 0.08, p.z); // the crotch sits higher than the hide hangs
    let m = nets(vec3(-0.28, 0.18, -0.23), vec3(0.28, 1.06, 0.25), 0.0085, 0.0045, &tight); let m = reduce(&m, 1900, &|_| 0.22); k.cloth(worn(set_paint(m, Mat::Fabric, coal), &trf, 4, 0.22, rgb(0x7C7E92)), Mask::Body, 1.0, 3); let pd = mul_rgb(plum, 0.66); arm_welt(&mut k, &shf, 0.028, 0.009, 0.0026, Mat::Fabric, pd); { let p: Vec<Vec3> = (0..13).map(|i| over(&shf, lerp(-0.150, 0.150, i as f32 / 12.0), 1.375, 1.0, 0.0)).collect(); welt(&mut k, &shf, &p, 0.010, 0.0028, false, Mat::Fabric, pd, Mask::Body); let p: Vec<Vec3> = (0..10).map(|i| over(&shf, 0.0, lerp(1.370, 1.070, i as f32 / 9.0), 1.0, 0.0)).collect(); welt(&mut k, &shf, &p, 0.008, 0.0024, false, Mat::Fabric, pd, Mask::Body); } let nb = |p: Vec3| fr.torso(p) - 0.019; collar(&mut k, &nb, 1.530, 0.065, 0.040, 0.044, 0.46, Mat::Fabric, plum); k.name_rest("trousers");
    bare_arms(&mut k, fr, 0.215, face.skin, face.blush, false, 340); gloves(&mut k, 1.20, Mat::Leather, coal, Some(mul_rgb(clay, 0.85)), 0.105, clay, 890); k.name_rest("arms_gloves");
    let boot = Boot { top: 0.235, shaft: 1.12, wide: 1.24, sole: 0.046, toe: 1.22 }; boots(&mut k, &boot, &BootLook { upper: mul_rgb(clay, 0.60), mat: Mat::Leather, toe: Some(coal), sole: rgb(0x2A2830), lace: Some(ochre), collar: mul_rgb(coal, 1.3), tris: 740 }); k.name_rest("boots");
    // ---- apron: bib and lap in one hide, below it one flap for each leg (a smith's split apron), two swinging tails behind
    let half = |y: f32| if y > 1.06 { lerp(0.155, 0.112, smoothstep(1.08, 1.34, y)) } else { lerp(0.200, 0.187, smoothstep(0.60, 0.80, y)) - 0.031 * smoothstep(0.84, 0.97, y) }; // narrow at the hip, where a raised thigh passes in front of it
    let hull = |p: Vec3| su(body(p), body(vec3(-p.x, p.y, p.z)), 0.02).min(super_ell(p.x, -p.z, 0.205, 0.128, 0.10, 2.4).max(p.y - 0.94));
    let clear = |x: f32, y: f32| 0.009 + 0.007 * smoothstep(0.90, 0.82, y) * smoothstep(0.070, 0.020, x.abs()); // off the seam between the legs
    let bib = |u: f32, v: f32| { let y = lerp(1.370, 0.800, v); let x = (u * 2.0 - 1.0) * half(y); over(&hull, x, y, -1.0, clear(x, y)) };
    let flap = |s: f32, u: f32, v: f32| { let y = lerp(0.840, 0.560, v); let x = lerp(-0.024 - 0.016 * v, half(y) + 0.002, u); over(&hull, s * x, y, -1.0, clear(x, y) + 0.002 + 0.003 * (s > 0.0) as i32 as f32 * smoothstep(0.06, 0.03, x)) + vec3(0.0, 0.0, -0.004 * (u * 6.0).sin() * smoothstep(0.45, 1.0, v)) };
    let hide = |m: MeshData| { let m = weather(dye(m, Mat::Leather, clay), 6, 0.30); m.map(|v| { let p = v.p(); let s = smoothstep(0.72, 0.40, p.y) * (0.55 + 0.9 * fbm3(p * 14.0, 2, 77)).clamp(0.0, 1.0); let c = mix_rgb([v.col[0], v.col[1], v.col[2]], rgb(0x3E2A28), s * 0.75); v.col[..3].copy_from_slice(&c) }) }; // scorched towards the hems
    // over the thighs the hide moves exactly like the trousers below it, between them it stays one piece
    let front = |p: Vec3| { let (mut a, b) = (weigh(p, Mask::Coat), weigh(super::hero_kit::foot(&body, p), Mask::Body)); let t = smoothstep(0.0, 0.030, p.x.abs()); for (a, b) in a.iter_mut().zip(b) { *a = lerp(*a, b, t) } a };
    k.custom(hide(sheet(12, 13, 0.0055, Vec3::NEG_Z, bib)), false, front, 1.3, 3); k.name_rest("apron");
    // a flap belongs to its own thigh alone, so a stride opens the split instead of tearing the hide
    for s in [1.0f32, -1.0] {
        let own = |p: Vec3| { let mut w = front(p); let b = weigh(super::hero_kit::foot(&body, vec3(s * (p.x * s).max(0.055), p.y, p.z)), Mask::Body); let t = smoothstep(0.800, 0.745, p.y); for (a, b) in w.iter_mut().zip(b) { *a = lerp(*a, b, t) } w };
        k.custom(hide(sheet(6, 8, 0.0055, Vec3::NEG_Z, |u, v| flap(s, if s > 0.0 { u } else { 1.0 - u }, v))), false, own, 1.3, 3); k.name_rest("apron");
    }
    // tails sit on the seat, then swing: the top follows the hips and thighs exactly
    let swing = |p: Vec3| { let (a, b) = (weigh(p, Mask::Body), dangle(p, Mask::Coat, 0.35)); let k = 0.62 * smoothstep(0.86, 0.62, p.y); let mut w = a; for j in 0..w.len() { w[j] = a[j] * (1.0 - k) + b[j] * k } w };
    for s in [1.0f32, -1.0] { let tail = |u: f32, v: f32| { let y = lerp(1.030, 0.480, v); let x = s * lerp(0.010 + 0.020 * v, 0.205 + 0.014 * v, u); let xi = x.abs().min(0.195) * s; let hull = |p: Vec3| body(p).min(super_ell(p.x, -p.z, 0.20, 0.10, 0.150, 2.3).max(p.y - 0.98)); let p = over(&hull, xi, y.max(0.62), 1.0, 0.007 + 0.014 * smoothstep(0.98, 0.84, y)); vec3(x, y + 0.030 * smoothstep(0.75, 1.0, v) * u, p.z + 0.030 * v * v + 0.008 * (u * 7.0 + 1.0).sin() * v) }; k.custom(hide(sheet(8, 17, 0.0055, Vec3::Z, tail)), false, swing, 1.3, 3);
        for (a, b) in [(0.0f32, 0.075f32), (0.925, 1.0)] { let e = sheet(2, 13, 0.0095, Vec3::Z, |u, v| tail(lerp(a, b, u), v)); k.custom(weather(dye(e, Mat::Leather, mul_rgb(clay, 0.55)), 6, 0.2), false, swing, 0.7, 2); } } k.name_rest("apron_tail");
    // ochre work rag stuffed through the belt, right side only
    { let hull = |p: Vec3| body(p); let r0 = over(&hull, 0.135, 1.030, 1.0, 0.030); let rag = |u: f32, v: f32| r0 + vec3((u - 0.5) * (0.040 + 0.075 * v) + 0.020 * v, -0.265 * v - 0.020 * (u * 9.0).sin() * v, 0.010 + 0.022 * v + 0.013 * (u * 12.0).sin() * (0.4 + v)); k.custom(weather(dye(sheet(9, 8, 0.0050, Vec3::Z, rag), Mat::Fabric, ochre), 12, 0.30), false, |p| dangle(p, Mask::Body, 0.40 * smoothstep(1.00, 0.80, p.y)), 1.0, 2) } k.name_rest("rag");
    let af = |p: Vec3| body(p) - 0.0155 * smoothstep(0.212, 0.186, p.x.abs()); belt(&mut k, &af, 1.035, 0.044, Mat::Leather, mul_rgb(coal, 0.9), BRASS, Mask::Torso); let bf = |p: Vec3| af(p) - 0.006; k.name_rest("belt");
    pocket(&mut k, &af, vec3(0.0, 1.225, -0.2), Vec3::NEG_Z, Vec3::Y, 0.120, 0.090, Mat::Leather, mul_rgb(clay, 0.88), None, Mask::Torso); { let (p, n) = touch(&af, vec3(0.0, 1.300, -0.2), Vec3::NEG_Z); k.stiff(mark(0.044, CREAM).rot(facez(n, Vec3::Y)).at(p), p, Mask::Torso, 0.1, 0) } k.name_rest("pocket");
    hang(&mut k, &bf, pouch(0.090, 0.100, 0.044, Mat::Leather, coal, mul_rgb(coal, 0.8), BRASS).at(vec3(0.0, -0.045, 0.0)), vec3(-0.20, 1.030, 0.0), vec3(-1.0, 0.0, 0.1), Mask::Torso, 2); k.name_rest("pouch");
    // ---- wide ochre straps crossing in an X
    let xf = |p: Vec3| shf(p).min(af(p)); for s in [1.0f32, -1.0] { let p = curve(&[vec3(0.104 * s, 1.345, -0.2), vec3(0.124 * s, 1.43, -0.12), vec3(0.132 * s, 1.50, 0.0), vec3(0.116 * s, 1.42, 0.16), vec3(0.0, 1.255, 0.18), vec3(-0.080 * s, 1.130, 0.16), vec3(-0.120 * s, 1.044, 0.15)], 24); let g = |p: Vec3| xf(p) - if s > 0.0 { 0.0 } else { 0.0055 * bump(vec2(p.x, p.y - 1.255).length(), 0.06) }; k.custom(dye(strap(&g, &p, &Strap { width: 0.056, thick: 0.0060, lift: 0.0030, closed: false, taut: 0.7 }), Mat::Leather, ochre), false, |p| weigh(super::hero_kit::foot(&shf, p), Mask::Torso), 1.4, 3); let h = |p: Vec3| g(p) - 0.006; stick(&mut k, &h, buckle(0.050, BRASS).rz(1.5708), vec3(0.106 * s, 1.390, -0.2), vec3(0.1 * s, 0.3, -1.0), Vec3::Y, Mask::Torso, 1); } k.name_rest("straps");
    // ---- tongs: long crossed reins, jaws down in the holster, handles above the right shoulder
    let z = over(&xf, 0.0, 1.27, 1.0, 0.030).z + 0.012; let d = vec3(0.36, 1.0, 0.0).normalize(); let sd = vec3(d.y, -d.x, 0.0); let base = vec3(-0.105, 1.000, z); let mut m = MeshData::new(); let steel = rgb(0x7D868E);
    for (o, zz, l) in [(-0.026f32, 0.0f32, 0.80f32), (0.030, 0.014, 0.74)] { let c = base + sd * o + Vec3::Z * zz; for s in [1.0f32, -1.0] { let p = curve(&[c + sd * s * 0.010, c + d * 0.16 + sd * s * 0.013, c + d * 0.24, c + d * 0.42 - sd * s * 0.016, c + d * (l - 0.10) - sd * s * 0.019, c + d * l - sd * s * 0.012 + Vec3::Z * 0.008], 12); m.append(&dye(tube(&p, &[0.0072], 6), Mat::GunMetal, steel)); m.append(&dye(tube(&p[9..], &[0.0100], 7), Mat::Leather, ochre)); } m.append(&dye(cylinder(0.014, 0.014, 0.024, 10, 0.003).rx(PI * 0.5).at(c + d * 0.24 - Vec3::Z * 0.012), Mat::MetalBare, BRASS)); }
    let q = facez(Vec3::Z, d); m.append(&dye(extrude(&[vec2(-0.062, 0.115), vec2(0.062, 0.115), vec2(0.050, -0.115), vec2(-0.030, -0.135), vec2(-0.050, -0.115)], 0.050, 0.010).rot(q).at(base + d * 0.075 + Vec3::Z * 0.006), Mat::Leather, mul_rgb(clay, 0.80))); m.append(&dye(bbox(vec3(0.134, 0.026, 0.058), 0.006, 1).rot(q).at(base + d * 0.150 + Vec3::Z * 0.006), Mat::Leather, ochre)); k.stiff(m, vec3(0.0, 1.27, 0.0), Mask::Torso, 3.0, 3); k.name_rest("tongs");
    shapes.push(("head", Arc::new(move |p| hd.sdf(p)))); shapes.push(("hair_cap", Arc::new(move |p| hair.cap(hd, p))));
    shapes.extend([("wrap", Arc::new(wrap) as _), ("shirt", Arc::new(shf) as _), ("trousers", Arc::new(trf) as _), ("boots", Arc::new(move |p| boot_leather(&boot, ax(p))) as _)]);
    k
}

/// The parts of outfit `i` (1 to 3) as distance functions, for the baker.
pub fn shapes(i: usize) -> Vec<Relief> { let mut s = vec![]; match i { 1 => { tidewright_with(&mut s); } 2 => { kilnhand_with(&mut s); } 3 => { weatherglass_with(&mut s); } _ => {} } s }

/// Tall forecaster: cobalt jacket, stiff off-white shoulder cape, breeches, lemon socks, barometer case and wind gauge.
pub fn weatherglass() -> Kit { weatherglass_with(&mut vec![]) }
fn weatherglass_with(shapes: &mut Vec<Relief>) -> Kit {
    let mut k = Kit::default(); let (cobalt, lemon, off, tan) = (rgb(0x2F5FB3), rgb(0xF3D65B), rgb(0xD2CCBE), rgb(0xB58657));
    static FR: OnceLock<Form> = OnceLock::new(); let fr = FR.get_or_init(|| Form::new(Build { fem: 0.12, bulk: 0.88, belly: 0.0, hand: 1.16 }));
    static DR: OnceLock<Drape> = OnceLock::new(); let dr = DR.get_or_init(|| Drape::new(&DrapeCfg { seed: 51, depth: 0.8, cuff: 0.49, ankle: 0.0, waist: 1.06, noise: 0.0014 }));
    static HD: OnceLock<(Head, Grown)> = OnceLock::new(); let grown = heads::grow(3, &mut k); let (hd, hair) = HD.get_or_init(move || grown);
    { // brass spyglass on a head strap, pushed up over the left brow; the strap presses the hair down and runs lower at the back
        let ring: Vec<(Vec3, Vec3)> = (0..30).map(|i| { let a = i as f32 / 30.0 * TAU; let d = vec3(a.sin(), 0.0, -a.cos()); let y = 0.0470 + 0.0125 * a.cos(); let c = Head::world(vec3(0.0, y, 0.0)); let lift = lerp(0.0008, 0.0095, smoothstep(0.75, 1.25, a.min(TAU - a))); (cast(&|p: Vec3| hd.skull(p), c + d * 0.17, -d, 0.17, lift).unwrap_or(c + d * 0.09), d) }).collect();
        let mut m = MeshData::new(); let n = ring.len() as u32; let up = Vec3::Y * 0.0080;
        for face in 0..3u32 { let base = m.verts.len() as u32; for (p, d) in &ring { let out = *p + *d * 0.0030; let (a, b, nn) = match face { 0 => (out - up, out + up, *d), 1 => (out + up, *p + up * 0.98, Vec3::Y), _ => (*p - up * 0.98, out - up, Vec3::NEG_Y) }; m.verts.push(Vertex::new(a, nn, Vec2::ZERO)); m.verts.push(Vertex::new(b, nn, vec2(0.0, 0.016))) }
            for i in 0..n { let (a, b) = (base + i * 2, base + (i + 1) % n * 2); m.idx.extend([a, a + 1, b, b, a + 1, b + 1]) } }
        k.bone(dye(super::face::orient(m, Head::world(vec3(0.0, 0.047, 0.0))), Mat::Leather, mul_rgb(tan, 0.55)), J::Head, 0.7, 1);
        let at = ring.iter().map(|r| r.0).min_by(|a, b| (a.x + 0.030).hypot((a.z + 0.2) * 0.2).total_cmp(&(b.x + 0.030).hypot((b.z + 0.2) * 0.2))).unwrap_or(Vec3::ZERO); let dir = vec3(-0.10, 0.34, -1.0).normalize(); let mut t = MeshData::new();
        let body = lathe(&[vec2(0.0150, 0.0), vec2(0.0150, 0.0130), vec2(0.0168, 0.0140), vec2(0.0168, 0.0180), vec2(0.0158, 0.0190), vec2(0.0158, 0.0330), vec2(0.0190, 0.0350), vec2(0.0190, 0.0410), vec2(0.0165, 0.0420), vec2(0.0160, 0.0375)], 16); t.append(&dye(body, Mat::MetalBare, BRASS)); t.append(&dye(lathe(&[vec2(0.0162, 0.0378), vec2(0.0, 0.0400)], 16), Mat::Plastic, rgb(0x24405E))); t.append(&dye(lathe(&[vec2(0.0205, -0.0020), vec2(0.0205, 0.0035), vec2(0.0150, 0.0045)], 16), Mat::Leather, mul_rgb(tan, 0.42)));
        k.bone(t.rx(PI * 0.5).rot(facez(dir, Vec3::Y)).at(at - dir * 0.001), J::Head, 0.8, 1) } k.name_rest("spyglass");
    // ---- jacket, cape, breeches, socks
    static TOP: OnceLock<Top> = OnceLock::new(); let jk = TOP.get_or_init(|| Top { f: fr, d: dr, hem: 0.935, sleeve: 0.500, thick: 0.013, loose: 0.008, bag: 0.026, neck_r: 0.060, neck_y: 1.472, vee: 0.0, roll: 0.0 }); let jf = move |p: Vec3| jk.sdf(p) + 0.0030 * bump(p.x - 0.034, 0.0022) * (p.z < 0.0 && p.y < 1.46) as i32 as f32;
    static TR: OnceLock<Trousers> = OnceLock::new(); let tr = TR.get_or_init(|| Trousers { f: fr, d: dr, top: 1.0, hem: 0.470, loose: 0.010, flare: 0.0 }); let trf = move |p: Vec3| tr.sdf(p) + 0.016 * smoothstep(0.515, 0.480, p.y) + 0.014 * smoothstep(0.90, 0.955, p.y);
    let cape_s = move |p: Vec3, hollow: bool| { let q = ax(p); let c = arm_co(q); let y = p.y; let drop = smoothstep(1.46, 1.24, y); let core = su(fr.torso(p) - 0.024 - 0.040 * drop, cone(q, SH + AD * 0.02, SH + AD * 0.27, 0.090, 0.106), 0.10); let inner = su(fr.torso(p) - 0.013, fr.arm(p) - 0.012, 0.05); let core = su(core, inner - 0.014, 0.020); let r = vec2(p.x, p.z - 0.012).length(); let mut d = core; d = ss(d, (r - 0.062).max(1.44 - y), 0.010); d = si(d, y - 1.500 - (r - 0.062).max(0.0) * 1.2, 0.010);
        let hem = 1.262 + 0.050 * smoothstep(0.03, 0.0, q.x) * (p.z < 0.0) as i32 as f32 - 0.10 * smoothstep(0.17, 0.33, q.x); d = si(d, (hem - y).max(c.x - 0.235), 0.007); if !hollow { return d } ss(d, inner.max(y - hem - 0.035), 0.004) + 0.0028 * bump(p.x, 0.0020) * (p.z < 0.0) as i32 as f32 };
    let cape = move |p: Vec3| cape_s(p, true); let hid = move |p: Vec3| (cape_s(p, false) - 0.030).max(1.300 - p.y - 0.10 * smoothstep(0.17, 0.33, p.x.abs())).max(arm_co(ax(p)).x - 0.195);
    let m = nets(vec3(-0.66, 0.90, -0.22), vec3(0.66, 1.55, 0.24), 0.0080, 0.0045, &jf); let m = cull_inside(cull_inside(m, &hid, 0.002), &|p: Vec3| hd.neck(p) + 0.010, 0.002); let m = reduce(&m, 2210, &|_| 0.23); let m = paint_zones(m, Mat::Fabric, cobalt, &[zone(Mat::Fabric, lemon, |p: Vec3| 0.462 - arm_co(ax(p)).x + 10.0 * (arm_co(ax(p)).y < -0.14) as i32 as f32)]); k.cloth(worn(m, &jf, 3, 0.14, rgb(0x86A8DC)), Mask::Body, 1.0, 3); k.name_rest("coat");
    let m = reduce(&nets(vec3(-0.44, 1.10, -0.24), vec3(0.44, 1.56, 0.26), 0.0078, 0.0042, &cape), 2300, &|_| 0.24); let edge = |p: Vec3| { let q = ax(p); let hem = 1.262 + 0.050 * smoothstep(0.03, 0.0, q.x) * (p.z < 0.0) as i32 as f32 - 0.10 * smoothstep(0.17, 0.33, q.x); (p.y - hem - 0.024).min(0.235 - 0.024 - arm_co(q).x) }; k.cloth(worn(paint_zones(m, Mat::Fabric, off, &[zone(Mat::Fabric, cobalt, edge)]), &cape, 7, 0.12, rgb(0xFFFDF4)), Mask::Body, 1.2, 3); k.name_rest("cape");
    // cape panels: seams fan from the collar, two across each shoulder and four down the back
    let pc = mul_rgb(off, 0.80); for x in [-0.150f32, -0.078, 0.078, 0.150] { let p: Vec<Vec3> = (0..9).map(|i| { let t = i as f32 / 8.0; over(&cape, x * lerp(0.62, 1.12, t), lerp(1.470, 1.288, t), 1.0, 0.0) }).collect(); welt(&mut k, &cape, &p, 0.0095, 0.0028, false, Mat::Fabric, pc, Mask::Body); }
    for s in [1.0f32, -1.0] { for z in [-0.020f32, 0.052] { let p: Vec<Vec3> = (0..10).map(|i| { let t = i as f32 / 9.0; let c = vec3(lerp(0.085, 0.330, t), 1.80, 0.010 + z * lerp(0.8, 1.1, t)); let q = cast(&cape, c, Vec3::NEG_Y, 0.7, 0.0).unwrap_or(c - Vec3::Y * 0.4); vec3(q.x * s, q.y, q.z) }).collect(); welt(&mut k, &cape, &p, 0.0095, 0.0028, false, Mat::Fabric, pc, Mask::Body); } } k.name_rest("cape_seam");
    let m = nets(vec3(-0.25, 0.45, -0.20), vec3(0.25, 1.02, 0.22), 0.0085, 0.0045, &trf); let m = reduce(&cull_inside(m, &jf, 0.010), 1650, &|_| 0.22); k.cloth(worn(set_paint(m, Mat::Fabric, tan), &trf, 4, 0.20, rgb(0xD9B384)), Mask::Body, 1.0, 3); k.name_rest("trousers");
    let sock = move |p: Vec3| { let a = (ax(p).x - leg_x(p.y)).atan2(-p.z); si(fr.leg(p) - 0.0075 - 0.0010 * (a * 26.0).cos() - 0.0045 * bump(p.y - 0.462, 0.012), (p.y - 0.492).max(0.075 - p.y), 0.004) }; let m = reduce(&nets(vec3(0.03, 0.07, -0.10), vec3(0.20, 0.51, 0.12), 0.0062, 0.003, &sock), 620, &|_| 0.2); k.cloth(both(paint_zones(m, Mat::Knit, lemon, &[zone(Mat::Knit, mul_rgb(lemon, 0.86), |p: Vec3| 0.448 - p.y)])), Mask::Leg, 1.0, 3); k.name_rest("socks");
    for s in [1.0f32, -1.0] { let g = girdle(&trf, vec3(leg_x(0.492) * s, 0.492, 0.0), Vec3::Y, 0.10, 16); k.gear(dye(strap(&trf, &g, &Strap { width: 0.024, thick: 0.0045, lift: 0.0005, closed: true, taut: 0.6 }), Mat::Fabric, cobalt), Mask::Leg, 0.7, 1); } k.name_rest("garter");
    let boot = Boot { top: 0.130, shaft: 1.02, wide: 1.16, sole: 0.040, toe: 1.12 }; boots(&mut k, &boot, &BootLook { upper: mul_rgb(tan, 0.72), mat: Mat::Leather, toe: Some(mul_rgb(tan, 0.52)), sole: rgb(0x3A3038), lace: Some(mul_rgb(tan, 1.15)), collar: mul_rgb(tan, 0.6), tris: 660 }); gloves(&mut k, 1.16, Mat::Leather, mul_rgb(tan, 0.92), Some(mul_rgb(tan, 0.66)), 0.0, tan, 850); k.name_rest("boots");
    // stand collar, buttons, belt, pockets
    let nk = |p: Vec3| hd.neck(p) - 0.007; let g = girdle(&nk, vec3(0.0, 1.512, 0.016), vec3(0.0, 1.0, 0.24), 0.12, 22); k.gear(dye(strap(&nk, &g, &Strap { width: 0.074, thick: 0.0070, lift: 0.0, closed: true, taut: 0.5 }), Mat::Fabric, cobalt), Mask::Collar, 0.8, 2); let g = girdle(&nk, vec3(0.0, 1.546, 0.020), vec3(0.0, 1.0, 0.24), 0.12, 22); let nk2 = |p: Vec3| hd.neck(p) - 0.0125; k.gear(dye(strap(&nk2, &g, &Strap { width: 0.009, thick: 0.0030, lift: 0.0, closed: true, taut: 0.5 }), Mat::Fabric, lemon), Mask::Collar, 0.4, 1); k.name_rest("collar");
    for i in 0..3 { stick(&mut k, &jf, button(0.0098, Mat::MetalBare, BRASS), vec3(0.012, 1.210 - i as f32 * 0.066, -0.2), Vec3::NEG_Z, Vec3::Y, Mask::Torso, 1) } stick(&mut k, &cape, button(0.0135, Mat::MetalBare, BRASS), vec3(0.0, 1.435, -0.2), vec3(0.0, 0.3, -1.0), Vec3::Y, Mask::Torso, 1); belt(&mut k, &jf, 1.040, 0.036, Mat::Leather, mul_rgb(tan, 0.70), BRASS, Mask::Torso); for s in [1.0f32, -1.0] { pocket(&mut k, &jf, vec3(0.090 * s, 0.980, -0.2), vec3(0.45 * s, 0.0, -1.0), Vec3::Y, 0.090, 0.070, Mat::Fabric, mul_rgb(cobalt, 1.08), Some((cobalt, BRASS)), Mask::Torso) } k.name_rest("button");
    { let (p, n) = touch(&cape, vec3(-0.105, 1.330, -0.2), vec3(-0.4, 0.2, -1.0)); k.stiff(mark(0.048, cobalt).rot(facez(n, Vec3::Y)).at(p), p, Mask::Torso, 0.1, 0) } k.name_rest("badge");
    // ---- barometer case with lemon dial; wind gauge on a mast
    let cf = |p: Vec3| cape(p).min(jf(p)); let z = [1.05f32, 1.2, 1.35, 1.42].iter().map(|y| over(&cf, 0.0, *y, 1.0, 0.004).z).fold(0.0, f32::max); let mut m = MeshData::new(); let wood = rgb(0x9A6236);
    m.append(&dye(extrude(&[vec2(-0.048, -0.245), vec2(0.048, -0.245), vec2(0.048, 0.205), vec2(0.026, 0.240), vec2(-0.048, 0.240)], 0.050, 0.008).at(vec3(0.0, 0.0, 0.025)), Mat::WoodPainted, wood)); m.append(&dye(cylinder(0.072, 0.072, 0.040, 24, 0.006).rx(PI * 0.5).at(vec3(0.0, 0.120, 0.022)), Mat::MetalBare, BRASS)); m.append(&dye(lathe(&[vec2(0.060, 0.0), vec2(0.060, 0.003), vec2(0.0, 0.004)], 24).rx(PI * 0.5).at(vec3(0.0, 0.120, 0.062)), Mat::Flat, lemon));
    for i in 0..9 { let a = -2.2 + i as f32 * 0.55; let q = Quat::from_rotation_z(-a); m.append(&dye(bbox(vec3(0.0035, 0.012, 0.002), 0.0, 1).at(vec3(0.0, 0.048, 0.0665)).rot(q).at(vec3(0.0, 0.120, 0.0)), Mat::Flat, INK)); } m.append(&dye(extrude(&[vec2(-0.003, -0.014), vec2(0.003, -0.014), vec2(0.0012, 0.042), vec2(-0.0012, 0.042)], 0.002, 0.0).rz(-0.7).at(vec3(0.0, 0.120, 0.068)), Mat::Flat, rgb(0xEE6345))); m.append(&button(0.007, Mat::MetalBare, BRASS).at(vec3(0.0, 0.120, 0.068)));
    m.append(&dye(tube(&[vec3(0.0, -0.215, 0.056), vec3(0.0, 0.030, 0.056)], &[0.0080], 8), Mat::Plastic, off)); m.append(&dye(tube(&[vec3(0.0, -0.215, 0.0568), vec3(0.0, -0.090, 0.0568)], &[0.0083], 8), Mat::Plastic, rgb(0xEE6345))); for y in [-0.205f32, 0.030, -0.090] { m.append(&dye(bbox(vec3(0.050, 0.014, 0.022), 0.003, 1).at(vec3(0.0, y, 0.054)), Mat::MetalBare, BRASS)); }
    let mast = [vec3(0.046, 0.060, 0.030), vec3(0.100, 0.120, 0.032), vec3(0.150, 0.260, 0.020), vec3(0.155, 0.545, 0.004)]; let mp = curve(&mast, 10); m.append(&dye(tube(&mp, &[0.0058], 6), Mat::MetalBare, ZINC)); let top = mast[3]; m.append(&dye(cylinder(0.0095, 0.0075, 0.034, 8, 0.002).at(top - Vec3::Y * 0.010), Mat::MetalBare, BRASS));
    for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.4; let d = vec3(a.cos(), 0.0, a.sin()); let h = top + Vec3::Y * 0.014; m.append(&dye(tube(&[h, h + d * 0.066], &[0.0030], 5), Mat::MetalBare, ZINC)); m.append(&dye(cup(0.023, 0.0025).rot(facez(vec3(-d.z, 0.0, d.x), Vec3::Y)).at(h + d * 0.084), Mat::MetalPainted, lemon)); }
    k.stiff(m.at(vec3(0.0, 1.235, z)), vec3(0.0, 1.29, 0.0), Mask::Torso, 2.4, 3); for s in [1.0f32, -1.0] { let p = curve(&[vec3(0.040 * s, 1.085, 0.2), vec3(0.125 * s, 1.110, 0.1), vec3(0.155 * s, 1.135, -0.02), vec3(0.105 * s, 1.120, -0.14), vec3(0.0, 1.100, -0.2)], 18); k.gear(dye(strap(&jf, &p, &Strap { width: 0.026, thick: 0.0042, lift: 0.001, closed: false, taut: 0.7 }), Mat::Leather, mul_rgb(tan, 0.80)), Mask::Torso, 0.8, 1); } k.name_rest("gauge");
    // chart roll slung on the left hip only
    { let (p, _) = touch(&jf, vec3(-0.17, 0.985, 0.045), vec3(-1.0, 0.0, 0.25)); let p = p + vec3(-0.029, 0.012, 0.004); let d = vec3(0.02, 0.80, 0.46).normalize(); let q = Quat::from_rotation_arc(Vec3::Y, d); let mut m = dye(lathe(&[vec2(0.0, -0.150), vec2(0.031, -0.150), vec2(0.031, 0.150), vec2(0.0, 0.150)], 12).rot(q).at(p), Mat::Leather, mul_rgb(tan, 0.78)); for t in [-1.0f32, 1.0] { m.append(&dye(lathe(&[vec2(0.0, -0.022), vec2(0.034, -0.022), vec2(0.0355, -0.016), vec2(0.0355, 0.016), vec2(0.034, 0.022), vec2(0.0, 0.022)], 12).rot(q).at(p + d * t * 0.146), Mat::Leather, lemon)); } m.append(&dye(bbox(vec3(0.050, 0.030, 0.076), 0.005, 1).rot(q).at(p), Mat::Leather, mul_rgb(tan, 0.55))); k.stiff(m, vec3(-0.12, 1.02, 0.0), Mask::Torso, 1.4, 3) } k.name_rest("chart_roll");
    shapes.push(("head", Arc::new(move |p| hd.sdf(p)))); shapes.push(("hair_cap", Arc::new(move |p| hair.cap(hd, p))));
    shapes.extend([("coat", Arc::new(jf) as _), ("cape", Arc::new(cape) as _), ("trousers", Arc::new(trf) as _), ("socks", Arc::new(sock) as _), ("boots", Arc::new(move |p| boot_leather(&boot, ax(p))) as _)]);
    k
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Animator;
    fn posed(m: &MeshData, pal: &[Mat4]) -> Vec<Vec3> { m.verts.iter().zip(&m.skin).map(|(v, s)| (0..4).map(|i| pal[s.joints[i] as usize].transform_point3(v.p()) * (s.weights[i] as f32 / 255.0)).sum()).collect() }
    /// Distance along a ray to a triangle, from either side.
    fn hit(o: Vec3, d: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
        let (e, f) = (b - a, c - a); let h = d.cross(f); let det = e.dot(h); if det.abs() < 1e-12 { return None }
        let s = o - a; let u = s.dot(h) / det; let q = s.cross(e); let v = d.dot(q) / det; let t = f.dot(q) / det;
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
    }
    /// No trouser lies before the hide that belongs to it, seen from the front, both sides, above and below: near and far version, in every stance and through whole strides.
    #[test] fn no_leg_comes_through_the_apron() {
        let lods = kilnhand().finish(&super::super::LOD_TRIS); let mut bad = vec![];
        let g = AnimInput { grounded: true, hold: Hold::Rifle, ..Default::default() };
        for (lod, m) in lods.iter().enumerate().take(2) {
            let corners = |t: &[u32]| [t[0], t[1], t[2]].map(|i| m.verts[i as usize]); let is = |t: &[u32], mat: Mat| corners(t).iter().all(|v| v.mat == mat as u8);
            let mid = |t: &[u32]| corners(t).iter().map(|v| v.p()).sum::<Vec3>() / 3.0;
            let front: Vec<[usize; 3]> = m.idx.chunks_exact(3).filter(|t| { let [a, b, c] = corners(t).map(|v| v.p()); let p = mid(t); is(t, Mat::Leather) && (0.56..0.99).contains(&p.y) && p.x.abs() < 0.20 && p.z < 0.0 && (b - a).cross(c - a).normalize_or_zero().z < -0.3 }).map(|t| [0, 1, 2].map(|i| t[i] as usize)).collect();
            let legs: Vec<[usize; 3]> = m.idx.chunks_exact(3).filter(|t| { let p = mid(t); is(t, Mat::Fabric) && p.y < 1.04 && p.x.abs() < 0.30 }).map(|t| [0, 1, 2].map(|i| t[i] as usize)).collect();
            let hide: Vec<[usize; 3]> = m.idx.chunks_exact(3).filter(|t| { let p = mid(t); is(t, Mat::Leather) && (0.50..1.36).contains(&p.y) && p.x.abs() < 0.22 && p.z < 0.0 }).map(|t| [0, 1, 2].map(|i| t[i] as usize)).collect();
            assert!(front.len() > 40 && legs.len() > 100, "version {lod}: {} places, {} of the trousers", front.len(), legs.len());
            let side = |t: &[usize; 3]| { let mut r = 0.0; for j in t { let k = m.skin[*j]; for i in 0..4 { let w = k.weights[i] as f32 / 255.0; if [J::ThighR, J::ShinR].iter().any(|b| *b as u8 == k.joints[i]) { r += w } else if [J::ThighL, J::ShinL].iter().any(|b| *b as u8 == k.joints[i]) { r -= w } } } r };
            for (name, menu, inp) in [("stand", false, g.clone()), ("aim", false, AnimInput { ads: 1.0, ..g.clone() }), ("pickaxe", false, AnimInput { hold: Hold::Pickaxe, ..g.clone() }), ("squad screen", true, g.clone()), ("squad screen pickaxe", true, AnimInput { hold: Hold::Pickaxe, ..g.clone() }),
                ("crouch", false, AnimInput { crouch: true, ..g.clone() }), ("crouch aim", false, AnimInput { crouch: true, ads: 1.0, ..g.clone() }), ("crouch walk", false, AnimInput { crouch: true, vel_local: vec3(0.0, 0.0, 2.5), ..g.clone() }),
                ("run", false, AnimInput { vel_local: vec3(0.0, 0.0, 5.6), ..g.clone() }), ("strafe", false, AnimInput { vel_local: vec3(5.0, 0.0, 0.0), ..g.clone() }), ("sprint", false, AnimInput { vel_local: vec3(0.0, 0.0, 7.6), sprint: true, hold: Hold::Pickaxe, ..g.clone() })] {
                let mut a = Animator::new(); a.set_menu(menu); for _ in 0..90 { a.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0) }
                let (mut worst, mut list) = (0, vec![]);
                for _ in 0..24 { for _ in 0..3 { a.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0) }
                    let v = posed(m, &a.palette); let mut now = vec![];
                    for t in &front { let [p, q, r] = t.map(|j| v[j]); let up = (q - p).cross(r - p).normalize_or_zero(); let o = (p + q + r) / 3.0 + up * 0.0003; let place = t.iter().map(|j| m.verts[*j].p()).sum::<Vec3>() / 3.0;
                        // from the front, both sides, above and below; a leg swinging across in front of the other leg's flap is no fault
                        let seen = [vec3(0.0, 0.1, -1.0), vec3(0.6, 0.1, -1.0), vec3(-0.6, 0.1, -1.0), vec3(0.0, 1.0, -1.0), vec3(0.0, -0.4, -1.0)].map(|d| d.normalize()).into_iter().filter(|d| d.dot(up) > 0.2).filter_map(|d| {
                            let (x, l) = legs.iter().filter_map(|l| { let c = l.map(|j| v[j]); let x = hit(o, d, c)?; ((c[1] - c[0]).cross(c[2] - c[0]).dot(d) > 0.0 && side(l) * side(t) > 0.0).then_some((x, l)) }).min_by(|a, b| a.0.total_cmp(&b.0))?;
                            (x < 0.03 && !hide.iter().any(|h| hit(o, d, h.map(|j| v[j])).is_some_and(|y| y > 0.001))).then_some((x, l)) }).min_by(|a, b| a.0.total_cmp(&b.0));
                        if let Some((x, l)) = seen { now.push((x, place, m.verts[l[0]].p())) } }
                    if now.len() > worst { worst = now.len(); list = now } }
                println!("free hand / apron {lod} {name}: {worst} of {} places covered by a leg  {}", front.len(), list.iter().take(4).map(|(x, p, l)| format!("{:.1} cm at ({:.2} {:.2}) by ({:.2} {:.2})", x * 100.0, p.x, p.y, l.x, l.y)).collect::<Vec<_>>().join(", ")); if worst > 0 { bad.push((lod, name)) } }
        }
        assert!(bad.is_empty(), "a leg in front of the apron: {bad:?}");
    }
}
