//! Small containers in two states: full and shut, or searched and open. Metres, front = -Z, origin at the middle of the footprint.
use pal_core::mesh::*;
use pal_core::*;

const CANVAS: [u8; 3] = [0xC9, 0x9A, 0x4E]; const HIDE: [u8; 3] = [0x6B, 0x42, 0x2A]; const DARK: [u8; 3] = [0x2A, 0x24, 0x22]; const STEEL: [u8; 3] = [0xB4, 0xB8, 0xBA]; const TEAL: [u8; 3] = [0x2B, 0x93, 0x92]; const CREAM: [u8; 3] = [0xEF, 0xE4, 0xCC];
const CORAL: [u8; 3] = [0xE8, 0x5F, 0x42]; const BRASS: [u8; 3] = [0xC9, 0x9B, 0x45]; const INK: [u8; 3] = [0x25, 0x31, 0x4C]; const WOOD: [u8; 3] = [0xB9, 0x82, 0x4A]; const ICE: [u8; 3] = [0xDC, 0xEC, 0xEE]; const STRAW: [u8; 3] = [0xE6, 0xC5, 0x6C];

struct B(MeshData);
impl B {
    fn put(&mut self, m: MeshData) -> &mut Self { self.0.append(&m); self }
    fn b(&mut self, c: Vec3, s: Vec3, bevel: f32, m: Mat, k: [u8; 3]) -> &mut Self { self.put(bbox(s, bevel, if bevel > 0.008 { 2 } else { 1 }).paint(m, k).at(c)) }
}
/// Rounded rectangle section, `e` = 2 ellipse .. 6 nearly square.
fn sec(w: f32, d: f32, e: f32, a: f32) -> Vec2 { let (s, c) = a.sin_cos(); let q = |v: f32| v.signum() * v.abs().powf(2.0 / e); vec2(q(c) * w * 0.5, q(s) * d * 0.5) }
/// A soft shell standing on y = rows[0].0, from (height, width, depth) rows; `inside` turns it into the view into a bag.
fn shell(rows: &[(f32, f32, f32)], e: f32, segs: u32, inside: bool) -> MeshData {
    let mut m = MeshData::new(); for (i, r) in rows.iter().enumerate() { for k in 0..=segs { let a = k as f32 / segs as f32 * std::f32::consts::TAU; let p = sec(r.1, r.2, e, a); m.verts.push(Vertex::new(vec3(p.x, r.0, p.y), vec3(p.x, 0.0, p.y).normalize_or(Vec3::Y), vec2(a * 0.12, r.0))); if i > 0 && k > 0 { let n = segs + 1; let (a, b) = (i as u32 * n + k, (i as u32 - 1) * n + k); if inside { m.idx.extend([a, b - 1, b, a, a - 1, b - 1]) } else { m.idx.extend([a, b, b - 1, a, b - 1, a - 1]) } } } }
    m.smooth_normals(50.0)
}
/// Flat rounded plate, seen from above.
fn plate(y: f32, w: f32, d: f32, e: f32, segs: u32) -> MeshData { let mut m = MeshData::new(); m.verts.push(Vertex::new(Vec3::Y * y, Vec3::Y, Vec2::ZERO)); for k in 0..segs { let p = sec(w, d, e, k as f32 / segs as f32 * std::f32::consts::TAU); m.verts.push(Vertex::new(vec3(p.x, y, p.y), Vec3::Y, p)); m.idx.extend([0, 1 + (k + 1) % segs, 1 + k]) } m }

fn tool_bag(open: bool) -> MeshData {
    let mut o = B(MeshData::new()); let n = 28; let h = if open { 0.21 } else { 0.27 };
    // leather base with feet, canvas body: bulging when full, sagging when empty
    o.put(shell(&[(0.012, 0.44, 0.23), (0.02, 0.47, 0.255), (0.075, 0.475, 0.26), (0.08, 0.468, 0.252)], 5.0, n, false).paint(Mat::Leather, HIDE)); o.put(plate(0.079, 0.47, 0.254, 5.0, n).paint(Mat::Leather, HIDE));
    for x in [-0.18f32, 0.18] { for z in [-0.08f32, 0.08] { o.put(cylinder(0.016, 0.013, 0.014, 8, 0.002).paint(Mat::MetalBare, BRASS).at(vec3(x, 0.0, z))); } }
    let body: Vec<(f32, f32, f32)> = if open { vec![(0.076, 0.462, 0.246), (0.12, 0.475, 0.27), (0.17, 0.47, 0.285), (h, 0.45, 0.30)] } else { vec![(0.076, 0.462, 0.246), (0.13, 0.48, 0.272), (0.19, 0.47, 0.262), (0.24, 0.45, 0.215), (h, 0.44, 0.165)] };
    o.put(shell(&body, 4.0, n, false).paint(Mat::Fabric, CANVAS));
    let rim = body[body.len() - 1]; o.put(shell(&[(rim.0 - 0.012, rim.1 + 0.008, rim.2 + 0.008), (rim.0 + 0.006, rim.1 + 0.008, rim.2 + 0.008), (rim.0 + 0.006, rim.1 - 0.014, rim.2 - 0.014)], 4.0, n, false).paint(Mat::Leather, HIDE));
    if open { o.put(shell(&[(0.085, 0.42, 0.21), (0.17, 0.44, 0.262), (h, 0.436, 0.286)], 4.0, n, true).paint(Mat::Fabric, [0x7C, 0x5C, 0x34])); o.put(plate(0.086, 0.43, 0.22, 4.0, n).paint(Mat::Fabric, [0x5A, 0x44, 0x2C])); }
    else { o.put(plate(h - 0.03, 0.44, 0.17, 4.0, n).paint(Mat::Fabric, DARK));
        // what is worth searching for: handles above the rim
        o.put(cylinder(0.014, 0.017, 0.2, 10, 0.003).paint(Mat::WoodPainted, WOOD).rz(0.32).at(vec3(-0.06, 0.17, 0.02))); o.b(vec3(-0.125, 0.372, 0.02), vec3(0.11, 0.032, 0.032), 0.005, Mat::MetalBare, STEEL);
        o.b(vec3(0.075, 0.29, -0.012), vec3(0.028, 0.15, 0.009), 0.003, Mat::MetalBare, STEEL).b(vec3(0.062, 0.372, -0.012), vec3(0.018, 0.04, 0.01), 0.003, Mat::MetalBare, STEEL).b(vec3(0.09, 0.372, -0.012), vec3(0.018, 0.04, 0.01), 0.003, Mat::MetalBare, STEEL);
        o.b(vec3(0.15, 0.285, 0.025), vec3(0.034, 0.1, 0.016), 0.003, Mat::WoodPainted, [0xE9, 0xBE, 0x4A]); o.put(cylinder(0.02, 0.018, 0.1, 10, 0.004).paint(Mat::Plastic, CORAL).rz(-0.15).at(vec3(0.0, 0.225, 0.035))); }
    // straps, pockets, buckles
    for x in [-0.13f32, 0.13] { for s in [-1.0f32, 1.0] { let z = |y: f32| { let k = body.windows(2).find(|w| y <= w[1].0).map_or(rim.2, |w| lerp3(w[0], w[1], y)); s * (k * 0.5 + 0.004) }; for q in 0..4 { let (a, b) = (0.03 + q as f32 * (h - 0.03) / 4.0, 0.03 + (q + 1) as f32 * (h - 0.03) / 4.0); let (p, r) = (vec3(x, a, if a < 0.08 { s * 0.134 } else { z(a) }), vec3(x, b, z(b))); let d = r - p; o.put(bbox(vec3(0.032, d.length() + 0.004, 0.006), 0.002, 1).paint(Mat::Leather, HIDE).rot(Quat::from_rotation_arc(Vec3::Y, d.normalize())).at((p + r) * 0.5)); }
        o.b(vec3(x, 0.105, z(0.105) + s * 0.004), vec3(0.042, 0.03, 0.008), 0.003, Mat::MetalBare, BRASS); } }
    o.put(shell(&[(0.09, 0.15, 0.05), (0.1, 0.165, 0.06), (0.165, 0.165, 0.055), (0.172, 0.155, 0.03)], 5.0, 16, false).paint(Mat::Fabric, mul_rgb(CANVAS, 0.88)).at(vec3(0.0, 0.0, -0.122))); o.b(vec3(0.0, 0.165, -0.147), vec3(0.17, 0.035, 0.012), 0.004, Mat::Leather, HIDE).b(vec3(0.0, 0.15, -0.155), vec3(0.016, 0.016, 0.006), 0.002, Mat::MetalBare, BRASS);
    // handles: up and together when full, fallen outwards when empty
    for s in [-1.0f32, 1.0] { let (up, out) = if open { (0.025, 0.115) } else { (0.115, 0.0) }; let p: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::PI; vec3(-a.cos() * 0.13, h - 0.005 + a.sin().max(0.0).powf(0.6) * up, s * (rim.2 * 0.5 + 0.004 + a.sin() * out * 0.8 - if open { 0.0 } else { a.sin() * 0.035 })) }).collect(); o.put(tube(&p, &[0.0085], 8).paint(Mat::Leather, mul_rgb(HIDE, 1.15))); }
    o.0
}
fn lerp3(a: (f32, f32, f32), b: (f32, f32, f32), y: f32) -> f32 { math::lerp(a.2, b.2, ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)) }

fn cool_box(open: bool) -> MeshData {
    let mut o = B(MeshData::new()); let n = 32; let e = 7.0; let (w, d) = (0.56, 0.34);
    o.put(shell(&[(0.0, w - 0.05, d - 0.05), (0.012, w - 0.03, d - 0.03), (0.16, w - 0.012, d - 0.012), (0.3, w, d)], e, n, false).paint(Mat::Plastic, TEAL)); o.put(shell(&[(0.125, w - 0.004, d - 0.004), (0.128, w + 0.001, d + 0.001), (0.172, w + 0.004, d + 0.004), (0.175, w - 0.002, d - 0.002)], e, n, false).paint(Mat::Plastic, CREAM));
    o.put(shell(&[(0.29, w + 0.006, d + 0.006), (0.305, w + 0.012, d + 0.012), (0.315, w + 0.006, d + 0.006), (0.315, w - 0.06, d - 0.06)], e, n, false).paint(Mat::Plastic, CREAM));
    if open { o.put(shell(&[(0.06, w - 0.1, d - 0.1), (0.315, w - 0.06, d - 0.06)], e, n, true).paint(Mat::Plastic, ICE)); o.put(plate(0.06, w - 0.1, d - 0.1, e, n).paint(Mat::Plastic, ICE)); let mut r = math::Rng::new(5); for _ in 0..9 { let s = r.range(0.022, 0.04); o.put(bbox(vec3(s, s * 0.8, s), 0.005, 1).paint(Mat::Plastic, [0xF2, 0xFA, 0xFC]).ry(r.range(0.0, 3.0)).at(vec3(r.range(-0.18, 0.18), 0.06 + s * 0.35, r.range(-0.08, 0.08)))); } }
    // lid, hinged along the back edge
    let mut l = B(MeshData::new()); l.put(shell(&[(0.0, w - 0.02, d - 0.02), (0.004, w + 0.012, d + 0.012), (0.045, w + 0.008, d + 0.008), (0.066, w - 0.03, d - 0.03)], e, n, false).paint(Mat::Plastic, CREAM)); l.put(plate(0.066, w - 0.03, d - 0.03, e, n).paint(Mat::Plastic, CREAM)); l.put(plate(0.0, w - 0.02, d - 0.02, e, n).paint(Mat::Plastic, ICE).rx(std::f32::consts::PI)); l.put(shell(&[(0.064, w - 0.12, d - 0.1), (0.072, w - 0.13, d - 0.11)], e, n, false).paint(Mat::Plastic, TEAL)); l.put(plate(0.072, w - 0.13, d - 0.11, e, n).paint(Mat::Plastic, TEAL));
    // a gauge mark of our islands: three rising bars
    for (i, h) in [0.03f32, 0.05, 0.075].iter().enumerate() { l.b(vec3(-0.035 + i as f32 * 0.035, 0.0745, 0.03 - h * 0.5), vec3(0.018, 0.005, *h), 0.001, Mat::Plastic, CREAM); }
    let pivot = vec3(0.0, 0.316, d * 0.5); o.put(l.0.at(-Vec3::Z * d * 0.5).rx(if open { 1.85 } else { 0.0 }).at(pivot));
    // latch, side grips, carrying handle folded down in front
    o.b(vec3(0.0, 0.285, -d * 0.5 - 0.012), vec3(0.07, if open { 0.05 } else { 0.085 }, 0.016), 0.005, Mat::Plastic, CORAL); for s in [-1.0f32, 1.0] { o.b(vec3(s * (w * 0.5 + 0.014), 0.235, 0.0), vec3(0.03, 0.03, 0.13), 0.009, Mat::Plastic, CREAM).b(vec3(s * (w * 0.5 + 0.004), 0.215, 0.0), vec3(0.012, 0.05, 0.15), 0.004, Mat::Plastic, mul_rgb(TEAL, 0.8)); }
    let y = 0.24; let p: Vec<Vec3> = [vec3(-0.25, y, -d * 0.5 + 0.02), vec3(-0.25, y - 0.01, -d * 0.5 - 0.018), vec3(-0.23, y - 0.13, -d * 0.5 - 0.02), vec3(0.0, y - 0.14, -d * 0.5 - 0.022), vec3(0.23, y - 0.13, -d * 0.5 - 0.02), vec3(0.25, y - 0.01, -d * 0.5 - 0.018), vec3(0.25, y, -d * 0.5 + 0.02)].to_vec(); o.put(tube(&p, &[0.009], 8).paint(Mat::MetalBare, STEEL));
    o.0
}

fn till(open: bool) -> MeshData {
    let mut o = B(MeshData::new()); let out = if open { 0.2 } else { 0.0 };
    o.b(vec3(0.0, 0.012, 0.0), vec3(0.37, 0.024, 0.36), 0.006, Mat::WoodPainted, HIDE); for s in [-1.0f32, 1.0] { o.b(vec3(s * 0.172, 0.062, 0.0), vec3(0.022, 0.08, 0.35), 0.004, Mat::MetalPainted, CORAL); } o.b(vec3(0.0, 0.062, 0.165), vec3(0.33, 0.08, 0.02), 0.003, Mat::MetalPainted, CORAL); o.b(vec3(0.0, 0.104, 0.0), vec3(0.366, 0.012, 0.352), 0.003, Mat::MetalPainted, CORAL);
    // the box over the drawer: sloping key bed, upright back, all one bent sheet
    let side = [vec2(-0.165, 0.11), vec2(0.165, 0.11), vec2(0.165, 0.315), vec2(0.075, 0.33), vec2(0.035, 0.225), vec2(-0.165, 0.15)]; o.put(extrude(&side, 0.33, 0.008).paint(Mat::MetalPainted, CORAL).ry(-std::f32::consts::FRAC_PI_2)); let edge: Vec<Vec2> = side.iter().map(|p| (*p - vec2(0.02, 0.2)) * vec2(1.03, 1.03) + vec2(0.02, 0.203)).collect(); for s in [-1.0f32, 1.0] { o.put(extrude(&edge, 0.016, 0.004).paint(Mat::MetalPainted, CREAM).ry(-std::f32::consts::FRAC_PI_2).at(Vec3::X * s * 0.17)); }
    // keys in four rows on the slope
    let slope = |z: f32| 0.15 + (z + 0.165) / 0.2 * 0.075; for r in 0..4 { for c in 0..5 { let z = -0.135 + r as f32 * 0.04; let k = if c == 4 { CORAL } else if r == 3 { INK } else { CREAM }; let x = -0.115 + c as f32 * 0.05 + if c == 4 { 0.012 } else { 0.0 }; o.put(cylinder(0.0145, 0.0125, 0.016, 10, 0.003).paint(Mat::Plastic, if c == 4 { BRASS } else { k }).at(vec3(x, slope(z) + 0.002, z))); } }
    // window with the amount on flags
    o.put(bbox(vec3(0.24, 0.075, 0.012), 0.004, 1).paint(Mat::MetalBare, BRASS).rx(0.36).at(vec3(0.0, 0.276, 0.049))); o.put(bbox(vec3(0.214, 0.052, 0.012), 0.002, 1).paint(Mat::Flat, DARK).rx(0.36).at(vec3(0.0, 0.277, 0.045))); for i in 0..3 { o.put(bbox(vec3(0.046, 0.04, 0.006), 0.002, 1).paint(Mat::Flat, if open { [0x8A, 0x86, 0x78] } else { CREAM }).rx(0.36).at(vec3(-0.066 + i as f32 * 0.066, 0.277, 0.037))); o.put(bbox(vec3(0.01, if i == 1 { 0.026 } else { 0.018 }, 0.004), 0.0, 1).paint(Mat::Flat, INK).rx(0.36).at(vec3(-0.066 + i as f32 * 0.066, 0.277, 0.0345))); }
    o.b(vec3(0.0, 0.333, 0.12), vec3(0.3, 0.014, 0.075), 0.004, Mat::MetalBare, BRASS); // tray on top
    // crank
    o.put(cylinder(0.018, 0.018, 0.022, 12, 0.003).paint(Mat::MetalBare, BRASS).rz(-std::f32::consts::FRAC_PI_2).at(vec3(0.178, 0.2, 0.06))); let a: f32 = if open { -2.0 } else { 0.5 }; let arm = vec3(0.0, a.cos(), -a.sin()) * 0.085; let c = vec3(0.193, 0.2, 0.06); o.put(tube(&[c, c + arm], &[0.006], 6).paint(Mat::MetalBare, STEEL)); o.put(cylinder(0.011, 0.012, 0.045, 10, 0.004).paint(Mat::WoodPainted, WOOD).rz(-std::f32::consts::FRAC_PI_2).at(c + arm));
    // drawer
    let z = -0.165 - out; o.b(vec3(0.0, 0.061, z), vec3(0.33, 0.07, 0.022), 0.005, Mat::MetalPainted, CREAM).b(vec3(0.0, 0.061, z - 0.016), vec3(0.09, 0.016, 0.014), 0.005, Mat::MetalBare, BRASS).b(vec3(0.1, 0.061, z - 0.013), vec3(0.016, 0.016, 0.006), 0.002, Mat::MetalBare, STEEL);
    if open { o.b(vec3(0.0, 0.036, z + 0.11), vec3(0.31, 0.008, 0.21), 0.0, Mat::WoodPainted, WOOD); for s in [-1.0f32, 1.0] { o.b(vec3(s * 0.151, 0.055, z + 0.11), vec3(0.008, 0.045, 0.21), 0.0, Mat::WoodPainted, WOOD); } for x in [-0.075f32, 0.0, 0.075] { o.b(vec3(x, 0.052, z + 0.11), vec3(0.006, 0.036, 0.21), 0.0, Mat::WoodPainted, WOOD); } o.b(vec3(0.0, 0.052, z + 0.1), vec3(0.3, 0.036, 0.006), 0.0, Mat::WoodPainted, WOOD);
        for (x, dz) in [(-0.1f32, 0.05f32), (0.03, 0.06)] { o.put(cylinder(0.011, 0.011, 0.003, 10, 0.0).paint(Mat::MetalBare, BRASS).at(vec3(x, 0.041, z + dz))); } } // two coins nobody wanted
    o.0
}

/// The fridge of pal_props with its two doors swung open and a lit, nearly empty inside. Works on any level of detail of that mesh.
fn fridge_open(m: &MeshData, lod: usize) -> MeshData {
    let bev = |b: f32| if lod == 0 { b } else { 0.0 };
    let front = |t: &[u32]| t.iter().all(|&i| { let p = m.verts[i as usize].p(); p.z < -0.268 && p.y > 0.1 && p.y < 1.8 }) && !t.iter().all(|&i| (m.verts[i as usize].pos[2] + 0.277).abs() < 0.0012); let mut body = MeshData { verts: m.verts.clone(), ..Default::default() }; let mut door = body.clone();
    let plate = |t: &[u32]| lod < 2 && t.iter().all(|&i| { let p = m.verts[i as usize].p(); (-0.279..-0.245).contains(&p.z) && p.x.abs() < 0.359 && (0.095..1.765).contains(&p.y) }); // the dark plate that closes the cabinet
    for t in m.idx.chunks_exact(3) { if front(t) { door.idx.extend(t) } else if !plate(t) { body.idx.extend(t) } } let hinge = vec3(0.372, 0.0, -0.275); let mut o = B(body.compact());
    for (lo, hi, a) in [(0.0f32, 1.19f32, 1.75f32), (1.19, 2.0, 1.45)] { let mut d = MeshData { verts: door.verts.clone(), ..Default::default() }; for t in door.idx.chunks_exact(3) { let y = t.iter().map(|&i| door.verts[i as usize].pos[1]).sum::<f32>() / 3.0; if (lo..hi).contains(&y) { d.idx.extend(t) } }
        let (y0, y1) = if lo == 0.0 { (0.12, 1.17) } else { (1.21, 1.75) }; let mut q = B(d.compact()); q.b(vec3(0.0, (y0 + y1) * 0.5, -0.277), vec3(0.73, y1 - y0, 0.012), bev(0.004), Mat::Plastic, [0xE6, 0xEC, 0xE8]); for k in 0..if lod == 2 { 0 } else if lo == 0.0 { 3 } else { 1 } { let y = y0 + 0.14 + k as f32 * 0.32; q.b(vec3(0.0, y, -0.24), vec3(0.62, 0.012, 0.07), bev(0.003), Mat::Plastic, CREAM).b(vec3(0.0, y + 0.03, -0.207), vec3(0.62, 0.05, 0.006), bev(0.002), Mat::Plastic, TEAL); }
        o.put(q.0.at(-hinge).ry(-a).at(hinge)); }
    // inside: two lit compartments, 0.4 m deep. The cabinet is an open shell; at the far detail level it is a solid box and keeps a flat front
    let depth = if lod == 2 { 0.0 } else { 0.4 }; let glow = |c: Vec3, s: Vec3, k: [u8; 3], e: u8| bbox(s, 0.0, 1).paint(Mat::Plastic, k).at(c).emissive(e);
    for (y0, y1) in [(0.13f32, 1.16f32), (1.22, 1.74)] { let (m, h) = ((y0 + y1) * 0.5, y1 - y0); o.put(glow(vec3(0.0, m, -0.281 + depth), vec3(0.66, h, 0.004), [0xD3, 0xE2, 0xE2], 22));
        if depth > 0.0 { let z = -0.281 + depth * 0.5; for x in [-0.335f32, 0.335] { o.put(glow(vec3(x, m, z), vec3(0.01, h, depth), [0xDC, 0xE8, 0xE6], 18)); } o.put(glow(vec3(0.0, y0 - 0.005, z), vec3(0.68, 0.01, depth), [0xC4, 0xD4, 0xD4], 12)); o.put(glow(vec3(0.0, y1 + 0.005, z), vec3(0.68, 0.01, depth), [0xE9, 0xF4, 0xF2], 30)); }
        for s in [-1.0f32, 1.0] { o.b(vec3(s * 0.345, m, -0.292), vec3(0.03, h + 0.03, 0.03), bev(0.004), Mat::Plastic, CREAM); } for y in [y0 - 0.006, y1 + 0.006] { o.b(vec3(0.0, y, -0.292), vec3(0.71, 0.024, 0.03), bev(0.004), Mat::Plastic, CREAM); } }
    if lod < 2 { for x in [-0.367f32, 0.367] { o.b(vec3(x, 0.935, -0.268), vec3(0.028, 1.68, 0.02), 0.0, Mat::Plastic, DARK); } for (y, h) in [(0.102f32, 0.03f32), (1.19, 0.05), (1.769, 0.03)] { o.b(vec3(0.0, y, -0.268), vec3(0.74, h, 0.02), 0.0, Mat::Plastic, DARK); } }
    let (sz, sd) = if lod == 2 { (-0.297, 0.034) } else { (-0.095, 0.33) }; for y in [0.42f32, 0.7, 0.95, 1.47] { o.b(vec3(0.0, y, sz), vec3(0.65, 0.008, sd), 0.0, Mat::MetalBare, STEEL); if lod < 2 { o.b(vec3(0.0, y, -0.262), vec3(0.65, 0.022, 0.008), 0.0, Mat::Plastic, ICE); } }
    o.put(bbox(vec3(0.16, 0.02, 0.05), 0.004, 1).paint(Mat::Emissive, [0xFF, 0xF4, 0xD8]).at(vec3(0.0, 1.148, -0.2)).emissive(90));
    if lod > 0 { return o.0 }
    // what nobody wanted: a jar, a lemon, a lone bottle on its side
    o.put(cylinder(0.034, 0.034, 0.085, 14, 0.004).paint(Mat::Plastic, CORAL).at(vec3(-0.19, 0.704, -0.17))); o.put(cylinder(0.031, 0.031, 0.016, 14, 0.002).paint(Mat::MetalBare, BRASS).at(vec3(-0.19, 0.789, -0.17))); o.put(sphere(0.03, 12).scaled(vec3(1.25, 0.9, 0.9)).paint(Mat::Plastic, [0xF0, 0xCB, 0x3E]).at(vec3(0.13, 0.451, -0.19)));
    o.put(cylinder(0.036, 0.034, 0.17, 14, 0.006).paint(Mat::Plastic, TEAL).rx(std::f32::consts::FRAC_PI_2).ry(0.9).at(vec3(0.08, 0.986, -0.09)));
    o.0
}

pub const NAMES: [&str; 7] = ["living/tool_bag", "living/tool_bag_open", "living/cool_box", "living/cool_box_open", "living/till", "living/till_open", "living/fridge_open"];
/// Add our meshes. After `pal_props::register`, before `pal_world::generate`.
/// Two metres of cut straw as a harvester drops it: a loose low bank along Z whose ends meet the next piece, y = 0 on the ground.
fn straw_row(lod: usize) -> MeshData {
    let (nx, nz) = [(10, 9), (6, 3), (4, 1)][lod.min(2)]; let mut m = MeshData::new(); let wave = |a: f32, b: f32| (a * 9.1 + (b * 5.3).sin() * 1.7).sin() * 0.5 + (a * 17.3 - b * 11.0).sin() * 0.5;
    for j in 0..=nz { let z = j as f32 / nz as f32 * 2.0 - 1.0; let inner = 1.0 - z.powi(6); for i in 0..=nx { let u = i as f32 / nx as f32 * 2.0 - 1.0; let rough = wave(u, z) * inner; let y = 0.27 * (1.0 - u * u).max(0.0).sqrt() * (1.0 + 0.22 * rough) - 0.02; let p = vec3(u * (0.72 + 0.08 * wave(z * 0.7, 3.0) * inner), y, z * 1.05); m.verts.push(Vertex::new(p, Vec3::Y, vec2(p.x, p.z))) } }
    for j in 0..nz as u32 { for i in 0..nx as u32 { let (a, n) = (j * (nx as u32 + 1) + i, nx as u32 + 1); m.idx.extend([a, a + n, a + 1, a + 1, a + n, a + n + 1]) } } let mut o = B(MeshData::new()); o.put(m.smooth_normals(70.0).paint(Mat::Hay, STRAW));
    // loose stalks stand out of it, so that it does not end like a carpet
    let mut r = pal_core::math::Rng::new(91); for k in 0..[64, 18, 0][lod.min(2)] { let u = r.range(-1.0, 1.0); let z = r.range(-0.95, 0.95); let y = 0.27 * (1.0 - u * u).sqrt(); let l = r.range(0.16, 0.36); let c = if k % 3 == 0 { mul_rgb(STRAW, 0.8) } else { STRAW };
        o.put(bbox(vec3(0.012, 0.012, l), 0.0, 1).paint(Mat::Hay, c).rot(Quat::from_rotation_y(r.range(0.0, 6.28)) * Quat::from_rotation_x(r.range(-0.5, 0.2))).at(vec3(u * 0.76, y + 0.01, z))); } o.0
}
pub fn register(reg: &mut MeshRegistry) {
    reg.add_lods("living/straw_row", (0..3).map(|k| (straw_row(k), [18.0, 45.0, 160.0][k])).collect(), vec![]);
    let box_ = |c: Vec3, s: Vec3| vec![Shape::boxy(c, s)];
    for open in [false, true] { for (name, m, s) in [("tool_bag", tool_bag(open), box_(vec3(0.0, 0.14, 0.0), vec3(0.47, 0.28, 0.26))), ("cool_box", cool_box(open), box_(vec3(0.0, 0.19, 0.0), vec3(0.57, 0.38, 0.35))), ("till", till(open), box_(vec3(0.0, 0.165, 0.0), vec3(0.37, 0.33, 0.35)))] {
        let hi = m.bake_ao(40, 0.22, true).optimized(); let mid = hi.simplified(0.35, 0.02).optimized(); let lo = hi.simplified(0.1, 0.06).optimized(); reg.add_lods(&format!("living/{name}{}", if open { "_open" } else { "" }), vec![(hi, 9.0), (mid, 24.0), (lo, 70.0)], s); } }
    if let Some(f) = reg.get("clutter/fridge") { let a = reg.asset(f); let l: Vec<(MeshData, f32)> = a.lods.iter().zip(&a.lod_dist).enumerate().map(|(i, (m, d))| (fridge_open(m, i).optimized(), *d)).collect(); let s = a.shapes.clone(); reg.add_lods("living/fridge_open", l, s); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_model_is_sound() { let mut r = MeshRegistry::new(); pal_props::register(&mut r); register(&mut r);
        for n in NAMES { let a = r.asset(r.get(n).unwrap_or_else(|| panic!("{n} missing"))); assert!(!a.shapes.is_empty() && a.lods[0].tris() < 6000 && a.lods.last().is_some_and(|l| l.tris() < 900), "{n}: {:?}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>());
            for l in &a.lods { for v in &l.verts { assert!(v.p().is_finite() && v.p().length() < 3.0 && v.uv.iter().all(|u| u.is_finite()), "{n} has a bad vertex {:?}", v.pos) } }
            // closed shells look outwards: more area faces away from the middle than towards it
            let l = &a.lods[0]; let c = (a.min + a.max) * 0.5; let s: f32 = l.idx.chunks_exact(3).map(|t| { let p = [0, 1, 2].map(|k| l.verts[t[k] as usize].p()); (p[1] - p[0]).cross(p[2] - p[0]).dot((p[0] + p[1] + p[2]) / 3.0 - c) }).sum(); assert!(s > 0.0, "{n} is inside out") } }
}
