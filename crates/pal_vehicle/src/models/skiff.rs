//! "Dabchick": open clinker work boat with a high bow. Five lapped planks a side over grown ribs, a cream top plank, red lead below the boot-top, thwarts where the crew sits,
//! ranging-band fenders, a boathook marked off in bands along the side, and a tiller outboard with a clipped cowl.
use super::kit::*;
use super::SKIFF;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI};

const FAR: [f32; 3] = [26.0, 75.0, 800.0];
pub const PARTS: &[Part] = &[
    part("vehicle/skiff/body", body, 2.6, FAR).road(Road::Water(0.30)), part("vehicle/skiff/body_worn1", body, 2.6, FAR).road(Road::Water(0.30)).dmg(1), part("vehicle/skiff/body_worn2", body, 2.6, FAR).road(Road::Water(0.30)).dmg(2), part("vehicle/skiff/wreck", wreck, 2.6, FAR).dmg(3),
    part("vehicle/skiff/motor", motor, 1.4, FAR), part("vehicle/skiff/screw", screw, 0.6, [12.0, 30.0, 60.0]), part("vehicle/skiff/lights", lights, 2.6, FAR), part("vehicle/skiff/brake", brake, 2.6, FAR),
    part("vehicle/skiff/motor_worn", motor, 1.4, FAR).dmg(2),
];

// ---------------------------------------------------------------- lines of the boat
const NP: usize = 5; const STERN: f32 = 2.45; const BOW: f32 = -2.60;
fn beam_at(z: f32) -> f32 { spline(&[(BOW, 0.030), (-2.30, 0.265), (-1.80, 0.515), (-1.10, 0.735), (-0.20, 0.855), (0.80, 0.880), (1.70, 0.840), (STERN, 0.755)], z) }
fn sheer(z: f32) -> f32 { spline(&[(BOW, 1.075), (-1.80, 0.955), (-0.90, 0.875), (0.40, 0.835), (1.50, 0.840), (STERN, 0.870)], z) }
fn keel(z: f32) -> f32 { spline(&[(BOW, 0.640), (-2.45, 0.350), (-2.15, 0.150), (-1.60, 0.062), (-0.80, 0.042), (1.00, 0.040), (STERN, 0.080)], z) }
/// Section of the hull at `z`; q = 0 keel .. 1 sheer, straight between the plank lands.
fn hull(z: f32, q: f32) -> Vec2 {
    const FM: [f32; 6] = [0.0, 0.50, 0.785, 0.925, 0.980, 1.0]; const GM: [f32; 6] = [0.0, 0.085, 0.225, 0.440, 0.710, 1.0]; const FB: [f32; 6] = [0.0, 0.17, 0.35, 0.55, 0.77, 1.0]; const GB: [f32; 6] = [0.0, 0.19, 0.37, 0.56, 0.77, 1.0];
    let w = smoothstep(-2.45, -0.70, z); let x = (q * NP as f32).clamp(0.0, NP as f32); let i = (x as usize).min(NP - 1); let f = x - i as f32; let l = |m: &[f32; 6], b: &[f32; 6]| lerp(lerp(b[i], b[i + 1], f), lerp(m[i], m[i + 1], f), w); vec2(beam_at(z) * l(&FM, &FB), lerp(keel(z), sheer(z), l(&GM, &GB)))
}
fn out_n(z: f32, j: usize) -> Vec2 { let d = hull(z, (j + 1) as f32 / NP as f32) - hull(z, j as f32 / NP as f32); vec2(d.y, -d.x).normalize_or(Vec2::X) }
/// The section as built: planks run straight between the stations of this level of detail, so what is fitted inside must follow the chord, not the curve.
fn laid(st: &[f32], z: f32, q: f32) -> Vec2 { for w in st.windows(2) { if z <= w[1] { return hull(w[0], q).lerp(hull(w[1], q), ((z - w[0]) / (w[1] - w[0])).clamp(0.0, 1.0)) } } hull(z, q) }
/// Half breadth inside the planking at height y.
fn half_at(st: &[f32], z: f32, y: f32) -> f32 { let mut a = laid(st, z, 0.0); if y <= a.y { return 0.0 } for i in 1..=NP { let b = laid(st, z, i as f32 / NP as f32); if y <= b.y { return lerp(a.x, b.x, (y - a.y) / (b.y - a.y).max(1e-4)) - 0.014 } a = b } a.x - 0.014 }
/// Outside of the planking as a surface of (z, height).
fn skin(z: f32, y: f32) -> Vec3 { for j in 0..NP { let (a, b) = (hull(z, j as f32 / NP as f32), hull(z, (j + 1) as f32 / NP as f32)); if y <= b.y || j == NP - 1 { let f = ((y - a.y) / (b.y - a.y).max(1e-4)).clamp(0.0, 1.0); let p = a.lerp(b, f) + out_n(z, j) * lerp(0.020, 0.004, f); return vec3(p.x, p.y, z) } } Vec3::ZERO }
/// The same without the steps of the laps, for lettering that crosses them.
fn fair(z: f32, y: f32) -> Vec3 { let p = skin(z, y); for j in 0..NP { let (a, b) = (hull(z, j as f32 / NP as f32), hull(z, (j + 1) as f32 / NP as f32)); if y <= b.y || j == NP - 1 { let f = ((y - a.y) / (b.y - a.y).max(1e-4)).clamp(0.0, 1.0); let n = out_n(z, j) * (0.016 * f + 0.005); return p + vec3(n.x, n.y, 0.0) } } p }
fn stations(k: &K) -> Vec<f32> { let l = [BOW, -2.56, -2.52, -2.46, -2.40, -2.31, -2.22, -2.10, -1.98, -1.83, -1.68, -1.49, -1.30, -1.05, -0.80, -0.50, -0.20, 0.13, 0.45, 0.78, 1.10, 1.40, 1.70, 1.93, 2.15, STERN]; let st = k.pick(1, 3, 6); let torn: &[usize] = match k.dmg { 2 if k.lod < 2 => &[22], 3 => &[8, 14, 16, 20, 22], _ => &[] }; // where planks end
    (0..l.len()).filter(|i| i % st == 0 || *i == l.len() - 1 || torn.contains(i)).map(|i| l[if i == 12 && k.lod == 2 && k.dmg == 2 { 13 } else { i }]).collect() } // not in the middle of the dent

const LEAD: S = s(Mat::WoodPainted, 0xB4503C); const TOPSIDE: S = s(Mat::WoodPainted, 0xD6D3CD).tint().wear(1); const TOP: S = s(Mat::WoodPainted, 0xE6DABF).tint2().wear(1); const INSIDE: S = s(Mat::WoodPainted, 0xCFC2A4); const RUBRAIL: S = s(Mat::WoodPainted, 0x2C3B62).wear(3);
const BARE: [S; 2] = [s(Mat::WoodPainted, 0xE2D3B4), s(Mat::WoodRough, 0x9A7A54)]; const CHALK: S = s(Mat::WoodPainted, 0xF0E6CE); const OAK: S = s(Mat::WoodRough, 0xA67C4E).wear(1); const OAK_D: S = s(Mat::WoodRough, 0x80603F);

fn body(k: &mut K) {
    let d = k.dmg; shell(k); timbers(k); bow(k); stern(k); gear(k); marks(k);
    let m = std::mem::take(&mut k.m); k.m = batter(m, match d { 1 => DENT1, 2 => DENT2, _ => &[] }, if d == 2 { 0.006 } else { 0.0 });
}
const DENT1: &[Dent] = &[dent([0.86, 0.70, -0.30], 0.50, [-0.05, 0.0, 0.0]), dent([-0.70, 0.75, -1.40], 0.45, [0.05, -0.02, 0.0])];
const DENT2: &[Dent] = &[dent([0.86, 0.70, -0.30], 0.60, [-0.09, -0.02, 0.0]), dent([-0.70, 0.75, -1.40], 0.55, [0.09, -0.03, 0.04]), dent([-0.80, 0.80, 1.90], 0.50, [0.07, -0.05, 0.0]), dent([0.1, 1.0, -2.55], 0.45, [0.07, -0.05, 0.06])];

fn shell(k: &mut K) {
    let d = k.dmg; let zs = stations(k); let n = zs.len();
    k.both(|k, sd| {
        for j in 0..NP { // plank: its lower edge stands proud of the one below, and that lip is what draws the lines of the boat
            let p = [LEAD.k(0.94), LEAD, TOPSIDE.k(0.98), TOPSIDE, TOP][j]; let (q0, q1) = (j as f32 / NP as f32, (j + 1) as f32 / NP as f32);
            let holes: &[(f32, f32)] = match (d, j, sd > 0.0) { (2, 4, true) => &[(0.45, 1.70)], (3, 4, true) => &[(-0.80, 2.15)], (3, 3, true) => &[(0.45, 1.70)], (3, 4, false) => &[(-1.98, -0.20), (1.10, 2.15)], (3, 3, false) => &[(-1.30, -0.80)], _ => &[] };
            let mut runs: Vec<Vec<f32>> = vec![vec![]]; for z in &zs { let gap = holes.iter().any(|h| *z > h.0 + 0.01 && *z < h.1 - 0.01); if gap { if runs.last().is_some_and(|r| !r.is_empty()) { runs.push(vec![]) } } else { if let Some(r) = runs.last_mut() { if holes.iter().any(|h| (*z - h.1).abs() < 0.02) && !r.is_empty() { runs.push(vec![*z]) } else { r.push(*z) } } } }
            for r in runs.iter().filter(|r| r.len() > 1) { let row = |i: usize, w: usize| { let z = r[i]; let nn = out_n(z, j); let a = hull(z, q0); let b = hull(z, q1); let v = match w { 0 => a - nn * 0.004, 1 => a + nn * 0.020, 2 => { let f = 1.0 - 0.024 / a.distance(b).max(0.03); a.lerp(b, f) + nn * lerp(0.020, 0.003, f) } _ => b + nn * 0.003 }; vec3(v.x.max(0.0), v.y, z) }; let joint = k.hi() && j + 1 < NP; // the last 24 mm under the next plank lie in its shadow
                let m = if joint { sheet(r.len(), 4, 34.0, |i, w| row(i, w)) } else if k.mid() { sheet(r.len(), 3, 34.0, |i, w| row(i, if w == 2 { 3 } else { w })) } else { sheet(r.len(), 2, 34.0, |i, w| row(i, if w == 0 { 1 } else { 3 })) }; let m = face(m, 34.0, |p| vec3(p.x + 0.05, (p.y - 0.75) * 0.6, 0.0)); let mk = p.w * 80; let m = if k.hi() && mk > 0 { m.map(|v| { let q = v.p(); let a = hull(q.z, q0) + out_n(q.z, j) * 0.020; if vec2(q.x, q.y).distance(a) < 0.004 { v.wind = mk } }) } else { m }; let m = if joint { m.map(|v| { let q = v.p(); let b = hull(q.z, q1) + out_n(q.z, j) * 0.003; if vec2(q.x, q.y).distance(b) < 0.004 { v.wind = GROOVE } }) } else { m }; k.put_long(m, p);
                let m = sheet(r.len(), 2, 40.0, |i, w| { let z = r[i]; let v = if w == 0 { hull(z, q0) } else { hull(z, q1) } - out_n(z, j) * 0.012; vec3(v.x.max(0.0), v.y, z) }); k.put_long(face(m, 40.0, |p| vec3(-p.x - 0.05, 0.3, 0.0)), INSIDE.k(if j < 2 { 0.86 } else { 1.0 })); }
            // where a plank is gone its neighbours end in splinters
            if k.mid() { for h in holes { for (e, z0) in [(0i32, h.0), (1, h.1)] { let dir = if e == 0 { 1.0 } else { -1.0 }; let mut m = MeshData::new(); let ns = k.pick(7, 3, 0); for s in 0..ns { let a = |f: f32, z: f32, o: f32| { let q = lerp(q0, q1, (s as f32 + f) / ns as f32); let v = hull(z, q) + out_n(z, j) * o; vec3(v.x, v.y, z) }; let l = 0.03 + 0.26 * hash2(s as i32 + e * 7, j as i32, 31).powi(2); let tip = 0.25 + 0.5 * hash2(s as i32, e, 32); let o = 0.010 - 0.016 * hash2(s as i32, e, 33); let b = m.verts.len() as u32; for v in [a(0.0, z0 - dir * 0.01, 0.002), a(1.0, z0 - dir * 0.01, 0.002), a(tip, z0 + dir * l, o)] { m.verts.push(Vertex::new(v, Vec3::X, vec2(v.z, v.y))) } m.idx.extend([b, b + 1, b + 2]) } k.put(two_sided(face(m, 30.0, |p| vec3(p.x + 0.05, 0.0, 0.0))), OAK.k(0.95)) } } }
            if k.hi() && j > 0 { for (i, w) in zs.windows(2).enumerate() { if i < 7 || i % 2 == 1 || holes.iter().any(|h| w[0] >= h.0 - 0.01 && w[0] < h.1) { continue } let z = (w[0] + w[1]) * 0.5; let v = hull(z, q0) + out_n(z, j) * 0.019 + (hull(z, q1) - hull(z, q0)).normalize_or_zero() * 0.018; k.bolt(vec3(v.x, v.y, z), out_n(z, j).extend(0.0), 0.0075, s(Mat::MetalBare, 0xB07A48)) } }
        }
        // cap rail, rub rail below it
        let gap = d == 3; let run = |lo: f32, hi: f32| -> Vec<f32> { zs.iter().copied().filter(|z| *z >= lo - 0.01 && *z <= hi + 0.01).collect() }; let runs = if gap && sd > 0.0 { vec![run(BOW, -0.80), run(1.70, STERN)] } else if gap { vec![run(-0.80, STERN)] } else { vec![run(BOW, STERN)] };
        for r in runs { if r.len() < 2 { continue } let sec: Vec<Vec2> = if k.hi() { [(-0.050, 0.0), (0.030, 0.0), (0.030, 0.026), (0.020, 0.036), (-0.040, 0.036), (-0.050, 0.026)].iter().map(|q| vec2(q.0, q.1)).collect() } else { let w = k.pick(0.03, 0.03, 0.042); vec![vec2(-0.05, 0.0), vec2(w, 0.0), vec2(w, 0.034), vec2(-0.05, 0.034)] };
            let m = sweep(r.len(), &sec, 36.0, |i| { let z = r[i]; (vec3(beam_at(z), sheer(z), z), Vec3::X, Vec3::Y) }); k.put_long(if k.hi() { m.map(|v| if v.nrm[1] > 20 && v.nrm[1] < 110 { v.wind = 240 }) } else { m }, OAK.wear(3));
            if k.mid() { let sec: Vec<Vec2> = [(0.0, 0.0), (0.024, 0.006), (0.034, 0.024), (0.024, 0.042), (0.0, 0.048)].iter().map(|q| vec2(q.0, q.1)).collect(); let m = sweep(r.len(), &sec, 60.0, |i| { let z = r[i]; (vec3(beam_at(z) - 0.004, sheer(z) - 0.058, z), Vec3::X, Vec3::Y) }); k.put_long(m.map(|v| if v.nrm[0] > 90 { v.wind = 160 }), RUBRAIL) } }
        // the rail is pieced together: two butt joints a side
        if k.hi() && d < 3 { for z in [-1.18f32, 0.92] { k.br(vec3(beam_at(z) - 0.010, sheer(z) + 0.0355, z), vec3(0.074, 0.003, 0.006), 0.0, Quat::from_rotation_y(0.35), SEAM) } }
    });
    // keel and stem in one sweep, oak shod with a zinc strip
    let mut p: Vec<Vec3> = vec![]; for z in zs.iter().rev() { p.push(vec3(0.0, keel(*z) - 0.022, *z)) } p.push(vec3(0.0, 0.88, BOW - 0.030)); p.push(vec3(0.0, 1.155, BOW - 0.052)); let np = p.len(); let nrm = |i: usize| { let e = (p[(i + 1).min(np - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y); vec3(0.0, -e.z, e.y) }; // up and inboard
    k.put_long(sweep(np, &[vec2(-0.027, -0.018), vec2(0.027, -0.018), vec2(0.034, 0.030), vec2(-0.034, 0.030)], 30.0, |i| (p[i], Vec3::X, nrm(i))), OAK_D.wear(2)); if k.hi() { k.put(sweep(np - 1, &[vec2(-0.014, -0.022), vec2(0.014, -0.022), vec2(0.014, -0.014), vec2(-0.014, -0.014)], 30.0, |i| (p[i], Vec3::X, nrm(i))), ZINC) }
    // boot-top: a thin cream line where red lead meets paint, laid along the land of the third plank
    if k.mid() { k.both(|k, _| { let m = sheet(n, 2, 60.0, |i, w| { let z = zs[i]; let q = hull(z, 0.4); let nn = out_n(z, 2); let v = q + nn * 0.0225 + (hull(z, 0.6) - q).normalize_or_zero() * [0.004, 0.030][w]; vec3(v.x, v.y, z) }); k.put_long(face(m, 60.0, |p| vec3(p.x + 0.1, 0.0, 0.0)), s(Mat::WoodPainted, 0xEDE2C8)) }) }
}

/// Ribs, stringer, bilge boards, thwarts with their knees and pads.
fn timbers(k: &mut K) {
    let st = stations(k);
    let d = k.dmg; if k.lod == 2 { let w = half_at(&st, -1.0, 0.15).min(half_at(&st, 2.3, 0.15)) - 0.02; k.patch(vec3(0.0, 0.185, 0.65), Vec3::X * w * 2.0, -Vec3::Z * 3.3, OAK); for z in [1.60, 0.42, -0.92] { let h = half_at(&st, z - 0.13, 0.51).min(half_at(&st, z + 0.13, 0.51)); k.b(vec3(0.0, 0.545, z), vec3(h * 2.0, 0.045, 0.27), 0.0, OAK) } return }
    let ribs: &[f32] = if k.hi() { &[-1.95, -1.55, -1.15, -0.62, -0.18, 0.08, 0.80, 1.12, 1.95, 2.25] } else { &[-1.55, -0.62, 0.08, 1.12, 1.95] };
    k.mir(|k| for z in ribs { let p: Vec<Vec2> = (0..=NP).map(|j| { let q = j as f32 / NP as f32; let nn = out_n(*z, j.min(NP - 1)); let slope = (beam_at(*z + 0.05) - beam_at(*z - 0.05)).abs() * 10.0; laid(&st, *z, q) - nn * (0.013 + 0.017 * slope) }).collect(); let m = sweep(p.len(), &[vec2(-0.017, 0.0), vec2(0.017, 0.0), vec2(0.014, 0.024), vec2(-0.014, 0.024)], 40.0, |i| { let e = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec2::Y); (vec3(p[i].x, p[i].y, *z), Vec3::Z, vec3(-e.y, e.x, 0.0)) }); k.put_long(m, OAK.k(0.92)) });
    k.mir(|k| { let zs = [-1.75, -1.10, -0.40, 0.45, 1.20, 1.85, 2.42]; let m = sweep(zs.len(), &[vec2(-0.012, -0.022), vec2(0.010, -0.022), vec2(0.010, 0.022), vec2(-0.012, 0.022)], 30.0, |i| (vec3(half_at(&st, zs[i], 0.50) - 0.034, 0.50, zs[i]), Vec3::X, Vec3::Y)); k.put_long(m, OAK) });
    // bilge boards with air between them, resting on floors
    let nb = k.pick(7, 5, 1); let y = 0.178; for i in 0..nb { let j = hash2(i, 8, 2); let x = (i as f32 - (nb - 1) as f32 * 0.5) * 1.12 / nb as f32; let w = 1.12 / nb as f32 - 0.020; let ax = x.abs() + w * 0.5; let ends = |s: f32| { let mut z = if s < 0.0 { -1.95 } else { 2.34 }; while half_at(&st, z, y - 0.012) < ax + 0.02 && z.abs() > 0.3 { z -= s * 0.04 } z }; let (a, b) = (ends(-1.0), ends(1.0)); if d == 2 && i == 4 && k.hi() { k.b(vec3(x, y, (a + 0.35) * 0.5), vec3(w, 0.026, 0.35 - a), 0.005, OAK.k(0.84)); k.br(vec3(x + 0.02, y + 0.02, 1.35), vec3(w, 0.026, 1.6), 0.005, Quat::from_euler(EulerRot::XYZ, -0.02, 0.06, 0.05), OAK.k(0.76)); continue } k.b(vec3(x, y + 0.003 * j, (a + b) * 0.5), vec3(w, 0.026, b - a), 0.006, OAK.k(0.86 + 0.24 * j)) }
    for z in [-1.55, -0.62, 0.08, 1.12, 1.95] { let h = half_at(&st, z - 0.03, 0.107).min(half_at(&st, z + 0.03, 0.107)) - 0.004; k.b(vec3(0.0, 0.135, z), vec3(h * 2.0, 0.055, 0.045), 0.0, OAK_D) }
    // thwarts: thick oak, let in to the stringer; pads where people sit
    for (i, z) in [1.62f32, 0.42, -0.92].into_iter().enumerate() { let yt = [0.548, 0.530, 0.548][i]; let h = half_at(&st, z - 0.13, yt - 0.02).min(half_at(&st, z + 0.13, yt - 0.02)) - 0.006; let broken = d >= 2 && i == 2; if broken { k.br(vec3(-h * 0.52, yt - 0.03, z), vec3(h * 0.98, 0.042, 0.265), 0.010, Quat::from_rotation_z(-0.10), OAK); k.br(vec3(h * 0.55, yt - 0.055, z), vec3(h * 0.88, 0.042, 0.265), 0.010, Quat::from_rotation_z(0.20), OAK.k(0.9)) } else { for (s, w) in [(-0.069, 0.131), (0.069, 0.131)] { k.b(vec3(0.0, yt, z + s), vec3(h * 2.0, 0.042, w), 0.010, OAK.k(1.0 + s * 0.6).wear(3)) } }
        if k.hi() { k.b(vec3(0.0, yt - 0.18, z), vec3(0.055, 0.33, 0.055), 0.0, OAK_D); k.mir(|k| { let hh = half_at(&st, z, 0.74); k.ex(&poly(&[(h - 0.15, yt + 0.021, 0.0), (h - 0.005, yt + 0.021, 0.0), (hh - 0.004, 0.80, 0.0), (hh - 0.050, 0.80, 0.02), (h - 0.060, yt + 0.080, 0.05)], 2), 0.034, 0.005, t(0.0, 0.0, z), OAK.k(0.94)); for dz in [-0.10, 0.10] { k.bolt(vec3(h - 0.05, yt + 0.021, z + dz), Vec3::Y, 0.010, ZINC) } }) }
        let pads: &[f32] = [&[-0.42][..], &[-0.36, 0.36], &[0.0]][i]; if !(broken) { for px in pads { k.pad(0.40, 0.25, 0.050, 0.020, 3, t(*px, yt + 0.020, z) * rx(-FRAC_PI_2), if i == 0 { s(Mat::Fabric, 0x36486F) } else { CANVAS }); } } }
}

/// Foredeck with its coaming, samson post, lantern, anchor and warp.
fn bow(k: &mut K) {
    let st = stations(k);
    let d = k.dmg; let zd = -1.840; let l: Vec<Vec2> = { let zs = [-2.56, -2.40, -2.20, -2.00, zd]; let mut o: Vec<Vec2> = zs.iter().map(|z| vec2(beam_at(*z) - 0.045, *z)).collect(); o.extend(zs.iter().rev().map(|z| vec2(-(beam_at(*z) - 0.045), *z))); for q in &mut o { if q.x.abs() < 0.012 { q.x = 0.012 * q.x.signum() } } o };
    let f = |x: f32, z: f32| vec3(x, sheer(z) + 0.012 + 0.035 * (1.0 - (x / beam_at(z).max(0.1)).powi(2)), z); k.panel(&f, Vec3::Y, &l, &[], PN.cell(0.16, 0.24).bev(0.005, 0.022), TOPSIDE); if k.lod == 2 { return }
    if k.hi() { for x in [-0.33, -0.22, -0.11, 0.0, 0.11, 0.22, 0.33f32] { let mut z0 = -2.5; while beam_at(z0) - 0.06 < x.abs() { z0 += 0.03 } k.decal(ribbon(&[vec2(x, z0), vec2(x, zd - 0.01)], 0.007, 0.0), &f, Vec3::Y, 0.003, |q| q, SEAM) } }
    let h = beam_at(zd) - 0.03; k.strap(&[vec3(-h, sheer(zd) - 0.02, zd + 0.012), vec3(-h * 0.5, sheer(zd) + 0.018, zd + 0.012), vec3(0.0, sheer(zd) + 0.030, zd + 0.012), vec3(h * 0.5, sheer(zd) + 0.018, zd + 0.012), vec3(h, sheer(zd) - 0.02, zd + 0.012)], Vec3::Y, 0.075, 0.026, OAK.wear(2));
    // bulkhead under the deck, dark locker mouth with a clipped corner
    let bh = |x: f32, y: f32| vec3(x, y, zd - 0.030); let mut o: Vec<Vec2> = [0.22, 0.45, 0.70, 0.93].iter().map(|y| vec2(half_at(&st, zd - 0.060, *y) - 0.004, *y)).collect(); o.extend([0.93, 0.70, 0.45, 0.22].iter().map(|y| vec2(-half_at(&st, zd - 0.060, *y) - 0.004, *y))); let hole = poly(&[(-0.20, 0.46, 0.03), (0.20, 0.46, 0.03), (0.20, 0.72, 0.02), (0.12, 0.80, 0.02), (-0.20, 0.80, 0.03)], 2); k.panel(&bh, Vec3::Z, &o, &[hole], PN.cell(0.5, 0.5).bev(0.006, 0.020), INSIDE); k.b(vec3(0.0, 0.645, zd - 0.070), vec3(0.43, 0.38, 0.02), 0.0, SEAM);
    // samson post, stemhead roller, bow eye
    let p = vec3(0.0, f(0.0, -2.06).y, -2.06); k.b(p + vec3(0.0, 0.075, 0.0), vec3(0.075, 0.17, 0.075), 0.012, OAK.wear(3)); k.rod(p + vec3(-0.095, 0.105, 0.0), p + vec3(0.095, 0.105, 0.0), 0.0125, 7, ZINC); k.b(vec3(0.0, 1.128, BOW + 0.03), vec3(0.085, 0.022, 0.16), 0.0, ZINC_D); k.ring(vec3(0.0, 0.70, BOW - 0.045), Quat::from_rotation_z(FRAC_PI_2), 0.030, 0.009, 10, ZINC);
    // lantern on a short stalk to port of the stem
    let q = vec3(0.0, f(0.0, -2.32).y, -2.32); if d < 3 { k.keep = k.lod == 1; k.c(q, 0.030, 0.026, 0.055, 9, 0.004, INK); k.lathe(q + Vec3::Y * 0.055, &LANTERN, 12, LENS); k.c(q + Vec3::Y * 0.130, 0.044, 0.028, 0.018, 12, 0.0, INK); k.keep = false; if k.hi() { k.ring(q + Vec3::Y * 0.162, Quat::from_rotation_x(FRAC_PI_2), 0.016, 0.004, 8, INK) } }
    // anchor lashed to the starboard side of the deck, warp flaked down beside it
    if d != 2 { let a = |x: f32, z: f32, h: f32| { let g = f(x, z); vec3(x, g.y + h, z) }; k.rod(a(0.10, -2.18, 0.022), a(0.26, -1.90, 0.022), 0.0135, 7, ZINC_D); let e = a(0.10, -2.18, 0.022); k.pipe(&[e + vec3(-0.105, 0.012, 0.035), e + vec3(-0.055, 0.0, -0.035), e, e + vec3(0.055, 0.0, 0.028), e + vec3(0.085, 0.012, 0.115)], 0.0, 0.0135, 7, ZINC_D); if k.hi() { for (p, r) in [(vec3(-0.105, 0.018, 0.035), 0.6), (vec3(0.085, 0.018, 0.115), -0.2)] { k.br(e + p, vec3(0.055, 0.010, 0.060), 0.0, Quat::from_rotation_y(r), ZINC_D) } let g = a(0.26, -1.90, 0.022); k.ring(g + vec3(0.01, 0.0, 0.018), Quat::IDENTITY, 0.021, 0.006, 9, ZINC); k.rod(a(0.19, -1.90, 0.026), a(0.30, -1.965, 0.026), 0.008, 6, ZINC) } }
    k.at(t(-0.20, f(-0.20, -1.99).y - 0.004, -1.99) * rz(0.05), |k| k.rope_coil(Vec3::ZERO, 0.052, 0.0125, 3, 2, ROPE));
}
const LANTERN: [(f32, f32); 5] = [(0.030, 0.0), (0.038, 0.010), (0.040, 0.050), (0.032, 0.070), (0.026, 0.078)];

fn stern(k: &mut K) {
    let d = k.dmg; let f = |x: f32, y: f32| vec3(x, y, STERN - 0.004 + (y - 0.10) * 0.03);
    let mut o: Vec<Vec2> = (1..=NP).map(|j| hull(STERN, j as f32 / NP as f32) + out_n(STERN, j.min(NP - 1)) * 0.006).collect(); o.insert(0, vec2(0.045, hull(STERN, 0.0).y + 0.005)); if let Some(q) = o.last_mut() { q.y += 0.030 } let top = sheer(STERN) + 0.045; o.extend([vec2(0.50, top), vec2(0.235, top), vec2(0.205, 0.800)]); let m: Vec<Vec2> = o.iter().rev().map(|q| vec2(-q.x, q.y)).collect(); o.extend(m);
    k.panel(&f, Vec3::Z, &o, &[], PN.cell(0.4, 0.4).bev(0.010, 0.045).back(), TOPSIDE); if k.lod == 2 { let l: Vec<Vec2> = [(-1.0, 0.4), (-1.0, 0.2), (0.0, 0.0), (1.0, 0.2), (1.0, 0.4)].iter().map(|q: &(f32, f32)| { let v = hull(STERN, q.1); vec2(v.x * q.0, v.y + 0.006) }).collect(); k.keep = true; k.panel(&|x, y| f(x, y) + Vec3::Z * 0.012, Vec3::Z, &l, &[], PN.cell(2.0, 2.0).bev(0.0, 0.0), LEAD); k.keep = false; return }
    // oak cap either side of the motor well, zinc pad for the clamps, quarter knees
    k.mir(|k| { k.beam(vec3(0.225, top + 0.012, STERN - 0.004), vec3(0.515, top + 0.012, STERN - 0.004), 0.070, 0.030, 0.008, OAK.wear(3)); k.beam(vec3(0.505, top + 0.012, STERN - 0.004), vec3(0.760, sheer(STERN) + 0.030, STERN - 0.004), 0.070, 0.030, 0.008, OAK.wear(3)); k.ex(&poly(&[(0.0, 0.0, 0.0), (-0.21, 0.0, 0.0), (-0.035, 0.23, 0.10), (0.0, 0.23, 0.0)], 3), 0.036, 0.006, t(beam_at(2.33) - 0.045, sheer(2.4) + 0.012, STERN - 0.040) * rx(-FRAC_PI_2), OAK) });
    k.b(vec3(0.0, 0.735, STERN + 0.022), vec3(0.34, 0.15, 0.014), 0.0, ZINC); k.b(vec3(0.0, 0.735, STERN - 0.054), vec3(0.34, 0.15, 0.014), 0.0, ZINC);
    // her name across the stern, seen all day by whoever drives
    k.decal(lettering("DABCHICK", 0.072, 1.45), &f, Vec3::Z, 0.004, |q| vec2(q.x - 0.440, q.y + 0.690), CREAM); k.decal(lettering("LQ 03", 0.082, 1.4), &f, Vec3::Z, 0.004, |q| vec2(q.x + 0.430, q.y + 0.690), CREAM); k.decal(ribbon(&[vec2(-0.23, 0.0), vec2(0.23, 0.0)], 0.013, 0.0), &f, Vec3::Z, 0.004, |q| vec2(q.x - 0.445, q.y + 0.622), CORAL); if k.hi() { k.decal(ribbon(&[vec2(-0.14, 0.0), vec2(0.14, 0.0)], 0.013, 0.0), &f, Vec3::Z, 0.004, |q| vec2(q.x + 0.430, q.y + 0.622), CORAL) }
    k.panel(&|x, y| f(x, y) + Vec3::Z * 0.006, Vec3::Z, &{ let mut l: Vec<Vec2> = (0..=4).map(|j| { let q = j as f32 * 0.1; let v = hull(STERN, q); vec2(v.x, v.y + 0.006) }).collect(); let r: Vec<Vec2> = l.iter().skip(1).rev().map(|q| vec2(-q.x, q.y)).collect(); l.extend(r); l }, &[], PN.cell(0.8, 0.5).bev(0.0, 0.004), LEAD);
    if k.hi() { for x in [-0.30, 0.52] { k.at(t(x, 0.355, STERN + 0.010) * rx(FRAC_PI_2), |k| k.lathe(Vec3::ZERO, &[(0.024, 0.0), (0.024, 0.012), (0.014, 0.014), (0.010, 0.002), (0.0, 0.002)], 10, ZINC)) } }
    // stern lamp on the starboard quarter
    if !(d == 2) { k.b(vec3(0.62, 0.945, STERN + 0.004), vec3(0.05, 0.06, 0.05), 0.0, INK); k.at(t(0.62, 0.965, STERN + 0.050) * ry(PI), |k| k.lamp(Vec3::ZERO, 0.042, 0.05, INK, TAIL)) }
}

/// Everything loose: fenders, boathook, tank, crate, bucket, bailer, rowlocks.
fn gear(k: &mut K) {
    let d = k.dmg; if k.lod == 2 { k.keep = true; k.both(|k, s| for (i, z) in [-0.42f32, 0.98].into_iter().enumerate() { if d == 2 && (s > 0.0) == (i == 1) { continue } let x = skin(z, 0.52).x + 0.078; let (c, h) = (vec3(x, 0.43, z), Vec3::Y * 0.26); k.patch(c + Vec3::X * 0.06, h, Vec3::Z * 0.12, CORAL); k.patch(c + Vec3::Z * 0.06, Vec3::X * 0.12, h, CORAL); k.patch(c - Vec3::Z * 0.06, h, Vec3::X * 0.12, CORAL) }); k.b(vec3(0.40, 0.34, 2.10), vec3(0.30, 0.24, 0.40), 0.0, CORAL); k.keep = false; return }
    k.both(|k, s| for (i, z) in [-0.42f32, 0.98].into_iter().enumerate() { if d == 2 && (s > 0.0) == (i == 1) { continue } let x = skin(z, 0.52).x + 0.078; let top = 0.700; let sg = 11; let r = 0.066;
        k.lathe(vec3(x, top - 0.40, z), &[(0.018, 0.0), (0.050, 0.012), (r, 0.045), (r, 0.225)], sg, CORAL); k.lathe(vec3(x, top - 0.40, z), &[(r, 0.225), (r, 0.285)], sg, s_cream()); k.lathe(vec3(x, top - 0.40, z), &[(r, 0.285), (r, 0.350), (0.048, 0.385), (0.016, 0.400)], sg, INK); let g = vec3(beam_at(z), sheer(z) + 0.040, z); k.pipe(&[vec3(x, top - 0.005, z), vec3(g.x + 0.045, g.y - 0.02, z), g, vec3(g.x - 0.062, g.y - 0.005, z), vec3(g.x - 0.062, g.y - 0.070, z)], 0.02, 0.0085, 5, ROPE) });
    // rowlocks on their blocks
    if k.hi() { k.mir(|k| for z in [0.02f32, -1.24] { let p = vec3(beam_at(z) - 0.010, sheer(z) + 0.036, z); k.b(p + Vec3::Y * 0.010, vec3(0.062, 0.022, 0.20), 0.0, OAK_D); k.pipe(&[p + vec3(0.0, 0.105, -0.045), p + vec3(0.0, 0.045, -0.040), p + vec3(0.0, 0.032, 0.0), p + vec3(0.0, 0.045, 0.040), p + vec3(0.0, 0.105, 0.045)], 0.0, 0.0085, 6, ZINC) }) }
    // boathook marked off in bands, lying along the starboard side on the thwarts
    if d < 2 { let (a, b) = (vec3(0.655, 0.590, 1.95), vec3(0.515, 0.592, -1.12)); k.bands(a, b, 0.0185, 9); k.cone(b, b + (b - a).normalize() * 0.13, 0.018, 0.005, 8, ZINC); if k.hi() { k.pipe(&[b + vec3(0.0, 0.0, -0.02), b + vec3(-0.055, 0.0, -0.06), b + vec3(-0.075, 0.0, -0.01), b + vec3(-0.062, 0.0, 0.025)], 0.02, 0.008, 6, ZINC); for z in [1.62, 0.42] { let x = lerp(b.x, a.x, (z - b.z) / (a.z - b.z)); k.strap(&[vec3(x - 0.036, 0.572, z), vec3(x - 0.020, 0.612, z), vec3(x + 0.018, 0.612, z), vec3(x + 0.036, 0.572, z)], Vec3::Z, 0.030, 0.004, s(Mat::Leather, 0x8B5E3E)) } } }
    // a pair of oars along the port side, blades forward
    if d < 3 { for i in 0..2 { if d == 2 && i == 1 { continue } let o = i as f32 * 0.041; let (a, b) = (vec3(-0.700 + o, 0.592 + o * 0.25, 2.02 - o), vec3(-0.560 + o, 0.594 + o * 0.25, -0.78 - o)); let q = (b - a).normalize(); k.rod(a, b, 0.0185, 8, OAK.k(1.12)); k.rod(a - q * 0.02, a + q * 0.12, 0.0165, 8, OAK_D); k.rod(a + q * 0.62, a + q * 0.78, 0.0215, 8, SEAM); let bl = poly(&[(-0.020, 0.0, 0.0), (0.020, 0.0, 0.0), (0.050, -0.16, 0.06), (0.050, -0.46, 0.02), (-0.050, -0.46, 0.02), (-0.050, -0.16, 0.06)], 2); let x = Mat4::from_rotation_translation(Quat::from_rotation_arc(-Vec3::Y, q) * Quat::from_rotation_y(0.5), b - q * 0.03); k.ex(&bl, 0.013, 0.004, x, OAK.k(1.12)); k.ex(&poly(&[(-0.052, -0.36, 0.0), (0.052, -0.36, 0.0), (0.052, -0.463, 0.02), (-0.052, -0.463, 0.02)], 2), 0.0155, 0.0, x, if i == 0 { CORAL } else { INK }) } }
    // grab line looped along the outside
    if k.hi() { k.mir(|k| { let zs = [-1.95f32, -1.45, -0.90, 0.28, 1.45, 2.20]; for w in zs.windows(2) { let n = 5; let p: Vec<Vec3> = (0..=n).map(|i| { let f = i as f32 / n as f32; let z = lerp(w[0], w[1], f); let y = sheer(z) - 0.075 - 0.075 * (f * PI).sin(); let q = skin(z, y); q + vec3(0.012, 0.0, 0.0) }).collect(); k.tube(&p, &[0.0075], 5, ROPE) } for z in zs { let q = skin(z, sheer(z) - 0.075); k.bolt(q + vec3(0.004, 0.0, 0.0), Vec3::X, 0.016, ZINC) } }) }
    // fuel tank under the driver's elbow, its hose to the motor
    let fc = super::super::tune::SKIFF.fuel_cap; k.rbr(vec3(fc.x, 0.325, fc.z), vec3(0.32, 0.25, 0.42), 0.035, 2, Quat::IDENTITY, CORAL.wear(2)); k.c(vec3(fc.x, 0.445, fc.z), 0.046, 0.042, 0.050, 12, 0.006, INK); if k.hi() { k.pipe(&[vec3(fc.x - 0.12, 0.44, fc.z - 0.05), vec3(fc.x - 0.12, 0.50, fc.z - 0.05), vec3(fc.x - 0.12, 0.50, fc.z + 0.12), vec3(fc.x - 0.12, 0.44, fc.z + 0.12)], 0.03, 0.009, 6, INK); for z in [-0.12, 0.12] { k.strap(&[vec3(fc.x - 0.166, 0.20, fc.z + z), vec3(fc.x - 0.164, 0.44, fc.z + z), vec3(fc.x + 0.164, 0.448, fc.z + z), vec3(fc.x + 0.166, 0.20, fc.z + z)], Vec3::Z, 0.026, 0.003, WEB) } if d < 3 { k.pipe(&[vec3(0.27, 0.42, 2.20), vec3(0.12, 0.40, 2.28), vec3(0.10, 0.62, 2.36), vec3(0.09, 0.845, 2.40), vec3(0.06, 0.885, 2.48)], 0.07, 0.0095, 6, SEAM) } }
    // salvage crate forward of the mid thwart, rope lashed; bucket and bailer
    if d != 2 { k.at(t(-0.30, 0.192, -0.57) * ry(0.12), |k| { let (w, h, l) = (0.40, 0.25, 0.32); k.b(vec3(0.0, h * 0.5, 0.0), vec3(w - 0.03, h - 0.01, l - 0.03), 0.0, OAK_D); let n = 3; for i in 0..n { let y = (i as f32 + 0.5) * h / n as f32; for s in [-1.0, 1.0] { k.b(vec3(0.0, y, s * l * 0.5), vec3(w, h / n as f32 - 0.012, 0.016), 0.0, OAK.k(1.0 + 0.08 * s)); k.b(vec3(s * w * 0.5, y, 0.0), vec3(0.016, h / n as f32 - 0.012, l), 0.0, OAK.k(0.95)) } } for i in 0..4 { k.b(vec3(0.0, h + 0.004, (i as f32 - 1.5) * l * 0.25), vec3(w + 0.012, 0.016, l * 0.25 - 0.010), 0.0, OAK.k(0.96 + 0.1 * hash2(i, 9, 9))) } k.mir(|k| k.b(vec3(w * 0.36, h * 0.5, l * 0.5 + 0.014), vec3(0.040, h, 0.014), 0.0, TEAL)); if k.hi() { k.decal(lettering("03", 0.10, 1.4), &|x, z| vec3(x, h + 0.013, z), Vec3::Y, 0.003, |q| vec2(q.x, -q.y), INK) } }) }
    if d < 2 { let c = vec3(0.36, 0.192, -0.62); k.lathe(c, &[(0.0, 0.004), (0.082, 0.004), (0.106, 0.200), (0.112, 0.205), (0.112, 0.216), (0.103, 0.214), (0.080, 0.016), (0.0, 0.016)], 14, ZINC); if k.hi() { let p: Vec<Vec3> = (0..=8).map(|i| { let a = i as f32 / 8.0 * PI; c + vec3(a.cos() * 0.110, 0.205 + a.sin() * 0.030, a.sin() * 0.095) }).collect(); k.tube(&p, &[0.0045], 5, ZINC_D); k.ring(c + Vec3::Y * 0.10, Quat::IDENTITY, 0.0945, 0.0065, 14, CORAL) } }
    if k.hi() { k.rope_coil(vec3(0.26, 0.192, 0.92), 0.075, 0.0125, 3, 2, ROPE) }
}
fn s_cream() -> S { s(Mat::MetalPainted, 0xE9DDC3) }

// ---------------------------------------------------------------- outboard
/// Closed skin through a stack of rings of equal count, bottom to top, capped.
fn stack(rings: &[Vec<Vec3>], hard: f32) -> MeshData { let n = rings[0].len(); let c: Vec3 = rings.iter().flatten().sum::<Vec3>() / (n * rings.len()) as f32; let m = sheet(n + 1, rings.len(), hard, |i, j| rings[j][i % n]); let mut m = face(m, hard, |p| p - vec3(c.x, p.y, c.z)); for (r, up) in [(rings.first(), -1.0), (rings.last(), 1.0)] { let Some(r) = r else { continue }; let mut f = MeshData::new(); for p in r { f.verts.push(Vertex::new(*p, Vec3::Y, vec2(p.x, p.z))) } for i in 1..n as u32 - 1 { f.idx.extend([0, i, i + 1]) } m.append(&face(f, 30.0, |_| Vec3::Y * up)); } m }
fn motor(k: &mut K) {
    let hi = k.hi(); // origin = steering axis over the transom; the head stands above, the leg hangs behind
    // cowl: rounded in plan, crowned, its after upper edge cut at 45 degrees
    let ring = |y: f32, w: f32, z0: f32, z1: f32| -> Vec<Vec3> { let r = 0.055f32.min(w * 0.4); poly(&[(-w * 0.5, z0, r), (w * 0.5, z0, r), (w * 0.5, z1, r), (-w * 0.5, z1, r)], if hi { 3 } else { 1 }).iter().map(|q| vec3(q.x, y, q.y)).collect() };
    let ring = |y: f32, w: f32, z0: f32, z1: f32| { let mut v = ring(y, w, z0, z1); let n = if hi { 16 } else { 8 }; v.truncate(n); v };
    k.put(stack(&[ring(0.165, 0.250, -0.165, 0.215), ring(0.185, 0.275, -0.185, 0.240), ring(0.245, 0.285, -0.190, 0.250)], 40.0), INK); k.put(stack(&[ring(0.245, 0.276, -0.182, 0.242), ring(0.290, 0.276, -0.182, 0.242)], 40.0), s_cream());
    // a hit has sprung the catch: the cowl gapes at the back, crooked, over a sooty block and a loose plug lead
    let hurt = k.dmg == 2; if hurt { k.b(vec3(0.0, 0.365, 0.035), vec3(0.165, 0.150, 0.250), 0.0, ZINC_D.k(0.75)); k.c(vec3(0.0, 0.285, 0.165), 0.070, 0.066, 0.10, 11, 0.0, IRON); if hi { for i in 0..3 { k.c(vec3(0.0, 0.310 + i as f32 * 0.026, 0.165), 0.082, 0.082, 0.007, 11, 0.0, ZINC) } k.pipe(&[vec3(0.045, 0.375, 0.195), vec3(0.075, 0.385, 0.300), vec3(0.110, 0.270, 0.320), vec3(0.120, 0.170, 0.285)], 0.05, 0.0065, 5, CORAL) } }
    let sprung = if hurt { t(0.006, 0.290, -0.185) * ry(-0.05) * rz(0.075) * rx(-0.23) * t(0.0, -0.290, 0.185) } else { Mat4::IDENTITY }; let done = std::mem::take(&mut k.m); k.at(sprung, |k| {
    k.put(stack(&[ring(0.290, 0.290, -0.195, 0.256), ring(0.420, 0.284, -0.190, 0.250), ring(0.500, 0.262, -0.165, 0.160), ring(0.535, 0.210, -0.120, 0.100)], 40.0), CORAL.wear(2));
    if hi { // lifting grip, pull cord, louvres, number
        k.at(t(0.0, 0.460, 0.205) * rx(0.84), |k| k.b(vec3(0.0, 0.004, 0.0), vec3(0.13, 0.012, 0.050), 0.0, SEAM)); k.at(t(0.0, 0.400, -0.192), |k| { k.c(vec3(0.0, 0.0, 0.0), 0.018, 0.018, 0.004, 8, 0.0, SEAM); k.b(vec3(0.0, 0.0, -0.022), vec3(0.085, 0.020, 0.020), 0.0, INK) }); k.mir(|k| for i in 0..4 { k.br(vec3(0.144, 0.335 + i as f32 * 0.026, 0.150), vec3(0.010, 0.012, 0.120), 0.0, Quat::from_rotation_z(-0.5), SEAM) });
        k.both(|k, s| k.decal(lettering("8", 0.095, 1.5), &|z, y| vec3(0.144 - (y - 0.29) * 0.02, y, z), Vec3::X, 0.004, |q| vec2(-0.055 - s * q.x, 0.360 + q.y), CREAM)); }
        if hurt { let f = |z: f32, y: f32| vec3(0.1455 - (y - 0.29) * 0.03, y, z); k.scrape(&f, Vec3::X, vec2(0.03, 0.335), 0.13, 0.035, 71); k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| k.scrape(&f, Vec3::X, vec2(-0.09, 0.345), 0.08, 0.035, 72)) }
    }); let m = std::mem::replace(&mut k.m, done); let m = if hurt { batter(m, &[dent([0.13, 0.46, 0.10], 0.20, [-0.045, -0.035, 0.0]), dent([-0.12, 0.50, -0.05], 0.17, [0.030, -0.030, 0.0])], 0.004).map(|v| { let q = (v.pos[2] + 0.10).clamp(0.0, 0.40) / 0.40 * (0.62 - v.pos[1]).clamp(0.0, 0.30) / 0.30; let g = 1.0 - 0.75 * q * q; for c in 0..3 { v.col[c] = (v.col[c] as f32 * g) as u8 } }) } else { m }; k.m.append(&m);
    // swivel, clamps over the transom, leg, plate, gear case
    k.c(vec3(0.0, -0.20, 0.0), 0.040, 0.040, 0.37, 11, 0.004, ZINC_D); if k.mid() { k.mir(|k| { k.b(vec3(0.105, 0.030, -0.085), vec3(0.045, 0.045, 0.165), 0.006, ZINC_D); k.b(vec3(0.105, -0.055, -0.155), vec3(0.040, 0.17, 0.030), 0.006, ZINC_D); k.b(vec3(0.105, -0.080, -0.012), vec3(0.045, 0.22, 0.030), 0.006, ZINC_D); if k.hi() { k.rod(vec3(0.105, -0.075, -0.170), vec3(0.105, -0.075, -0.225), 0.009, 6, CHROME); k.b(vec3(0.105, -0.075, -0.228), vec3(0.065, 0.014, 0.012), 0.0, CHROME) } }) }
    let foil = |y: f32, a: f32, b: f32, w: f32| -> Vec<Vec3> { [(0.0, a), (w * 0.8, a + 0.035), (w, lerp(a, b, 0.4)), (w * 0.55, lerp(a, b, 0.78)), (0.0, b), (-w * 0.55, lerp(a, b, 0.78)), (-w, lerp(a, b, 0.4)), (-w * 0.8, a + 0.035)].iter().map(|q| vec3(q.0, y, q.1)).collect() };
    k.put(stack(&[foil(-0.655, 0.020, 0.170, 0.030), foil(-0.470, 0.000, 0.185, 0.036), foil(-0.100, -0.030, 0.185, 0.058), foil(0.170, -0.090, 0.180, 0.085)], 50.0), INK); if k.mid() { k.br(vec3(0.0, -0.475, 0.140), vec3(0.200, 0.012, 0.36), 0.0, Quat::from_rotation_z(if hurt { 0.16 } else { 0.0 }), INK); k.b(vec3(0.0, -0.470, 0.0), vec3(0.10, 0.030, 0.12), 0.0, INK) }
    k.at(t(0.0, -0.700, 0.0) * rx(FRAC_PI_2), |k| k.lathe(Vec3::ZERO, &[(0.0, -0.105), (0.030, -0.080), (0.046, -0.020), (0.048, 0.100), (0.040, 0.205), (0.0, 0.206)], 11, INK)); k.ex(&[vec2(-0.075, -0.735), vec2(0.115, -0.735), vec2(0.125, -0.840), vec2(0.060, -0.845)].map(|q| vec2(-q.x, q.y)), 0.014, 0.0, ry(FRAC_PI_2), INK);
    if hi { let e = super::super::tune::SKIFF.exhaust - SKIFF.motor.map_or(Vec3::ZERO, |m| m.0); k.rod(e + vec3(0.0, 0.03, -0.045), e, 0.024, 8, SEAM); k.b(vec3(0.0, -0.18, 0.192), vec3(0.055, 0.10, 0.008), 0.0, CREAM) }
    // tiller: runs forward and a little to port, straight to the driver's right hand
    let g = vec3(-0.10, 0.12, -0.70); let q = (g - vec3(-0.07, 0.190, -0.330)).normalize(); k.pipe(&[vec3(-0.03, 0.195, -0.150), vec3(-0.07, 0.190, -0.330), g - q * 0.105], 0.05, 0.019, 9, INK); k.rod(g - q * 0.115, g + q * 0.075, 0.024, 10, SEAM); if hi { for i in 0..5 { let p = g - q * (0.085 - i as f32 * 0.032); k.rod(p, p + q * 0.012, 0.0265, 10, SEAM.k(1.35)) } k.rod(g + q * 0.074, g + q * 0.084, 0.019, 9, CORAL); k.pipe(&[g - q * 0.12 + vec3(0.02, -0.01, 0.0), g + vec3(0.06, -0.10, 0.16), vec3(0.02, 0.10, -0.24), vec3(0.03, 0.18, -0.17)], 0.05, 0.005, 5, CORAL) }
}
fn screw(k: &mut K) {
    k.at(rx(FRAC_PI_2), |k| k.lathe(Vec3::ZERO, &[(0.034, -0.035), (0.036, 0.030), (0.020, 0.062), (0.0, 0.070)], 10, ZINC_D)); let n = k.pick(5, 3, 2);
    for b in 0..3 { let m = sheet(n + 1, 3, 40.0, |i, j| { let r = lerp(0.030, 0.128, i as f32 / n as f32); let c = (0.040 + 0.055 * (i as f32 / n as f32 * PI).sin()) * (j as f32 - 1.0); let tw = lerp(0.95, 0.45, i as f32 / n as f32); let a = c * tw.cos() / r.max(0.05); vec3(r * a.cos(), r * a.sin(), c * tw.sin()) }); k.put(two_sided(m).rz(b as f32 * PI * 2.0 / 3.0), s(Mat::MetalBare, 0xC09A58)) }
}
const LIT: S = s(Mat::Emissive, 0xFFE9BE).glow(95); const STOP: S = s(Mat::Emissive, 0xFF1808).glow(120);
fn lights(k: &mut K) { let z = -2.32; let q = vec3(0.0, sheer(z) + 0.047 + 0.055, z); k.keep = true; k.lathe(q, &LANTERN.map(|v| (v.0 + 0.003, v.1)), 12, LIT) }
fn brake(k: &mut K) { k.keep = true; k.at(t(0.62, 0.965, STERN + 0.050) * ry(PI), |k| disc(k, Vec3::ZERO, 0.042, STOP)) }

fn marks(k: &mut K) {
    // draught marks at stem and quarter
    if k.hi() && k.dmg < 3 { k.both(|k, s| { for (z, n) in [(-2.02f32, 4), (2.28, 3)] { for i in 0..n { let y = 0.39 + i as f32 * 0.105; let c = ["3", "4", "5", "6"][i]; k.decal(lettering(c, 0.050, 1.4), &fair, Vec3::X, 0.004, |q| vec2(z - s * q.x, y + q.y), CHALK); k.decal(ribbon(&[vec2(-0.018, 0.0), vec2(0.018, 0.0)], 0.009, 0.0), &fair, Vec3::X, 0.004, |q| vec2(z + 0.060 - s * q.x, y + q.y - 0.025), CHALK) } }
        let f = |z: f32, y: f32| fair(z, y); k.decal(lettering("LQ 03", 0.105, 1.45), &f, Vec3::X, 0.004, |q| vec2(-1.52 - s * q.x, 0.610 + q.y), CREAM) }) }
    let d = k.dmg; if d == 0 || d > 2 || k.lod > 1 { return } k.scrape_in(&skin, Vec3::X, vec2(-0.25, 0.60), 0.42, 0.10, 61, BARE); k.scrape_in(&skin, Vec3::X, vec2(1.75, 0.50), 0.38, 0.07, 62, BARE); k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| { k.scrape_in(&skin, Vec3::X, vec2(-1.05, 0.58), 0.40, 0.10, 63, BARE); k.scrape_in(&skin, Vec3::X, vec2(0.40, 0.55), 0.36, 0.07, 64, BARE) });
    if k.hi() { // tingles: lead patches nailed over old holes
        for (z, y, w) in [(0.60f32, 0.49, 0.10), (-0.72, 0.52, 0.08)] { k.panel(&skin, Vec3::X, &[vec2(z - w, y - 0.045), vec2(z + w, y - 0.045), vec2(z + w, y + 0.045), vec2(z - w, y + 0.045)], &[], PN.cell(0.3, 0.3).bev(0.004, 0.004).off(0.009), ZINC_D) } }
}
fn wreck(k: &mut K) {
    shell(k); timbers(k); bow(k); stern(k); gear(k); let p = SKIFF.motor.map_or(Vec3::ZERO, |m| m.0); k.at(t(p.x, p.y - 0.02, p.z) * rz(0.30) * rx(-0.16), motor);
    let m = std::mem::take(&mut k.m); let m = batter(m, DENT2, 0.020); let m = batter(m, &[dent([0.80, 0.80, 0.60], 0.90, [0.16, -0.16, 0.0]), dent([-0.75, 0.85, -1.0], 0.70, [0.12, -0.14, 0.0]), dent([0.0, 0.55, 0.40], 0.60, [0.0, -0.20, 0.0])], 0.0);
    k.m = m.transform(t(0.0, -0.05, 0.0) * rz(-0.10) * rx(0.015));
}
