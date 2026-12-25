//! Things people leave beside a path (docs/REGIONS.md, shared roadside props). Origin at ground centre, front = -Z.
//! Wheelbarrow: the wheel is the front (-Z), the handles point to +Z. Its boards take the object's tint.
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[px("asphalt_slab_a", asphalt_slab_a, 0.95, 0.9, false, false), px("asphalt_slab_b", asphalt_slab_b, 0.65, 0.9, false, false), px("asphalt_slab_c", asphalt_slab_c, 0.4, 0.9, false, false),
    px("wheelbarrow", barrow_empty, 1.0, 0.9, true, false), px("wheelbarrow_loaded", barrow_loaded, 1.05, 0.9, true, false), px("wheelbarrow_tipped", barrow_tipped, 1.15, 0.9, true, false),
    px("wheelbarrow_leaning", barrow_leaning, 0.95, 0.9, true, false), px("bicycle", bicycle, 1.05, 0.9, true, false), px("bicycle_lying", bicycle_lying, 1.15, 0.9, true, false), px("scarecrow", scarecrow, 1.2, 0.9, true, false), px("scarecrow_felt", scarecrow_felt, 1.2, 0.9, true, false), px("hand_cart", hand_cart, 1.5, 0.9, true, false), px("well", well, 1.6, 0.9, true, false), px("stile", stile, 1.3, 0.9, true, false), px("milestone", milestone, 0.6, 0.9, true, false), px("trough", trough, 1.3, 0.9, true, false), px("milk_churns", milk_churns, 0.9, 0.9, true, false), px("beehive", beehive, 0.7, 0.9, true, false), px("beehive_skep", beehive_skep, 0.7, 0.9, true, false), px("log_pile", log_pile, 1.4, 0.9, true, false), px("washing_line", washing_line, 2.4, 0.9, true, false), px("field_gate", field_gate, 2.0, 0.9, true, false), px("field_gate_open", field_gate_open, 2.4, 0.9, true, false), px("field_gate_wide", field_gate_wide, 2.6, 0.9, true, false), px("field_gate_wide_open", field_gate_wide_open, 2.8, 0.9, true, false), px("finger_post", finger_post, 1.5, 0.9, true, false)];

/// Paint of the barrow's boards: the object's tint.
const BOARD: S = s(Mat::WoodPainted, 0xF4F1EA).tint();
const IRON: S = s(Mat::MetalPainted, 0x4A5160);
const HAY: S = s(Mat::Hay, 0xE6C56C);
const GOURD: S = s(Mat::Flat, 0xE88A34);

/// Turn every triangle toward `want` at its centroid, and the normals with it: a normal left behind lights the surface from the wrong side.
fn face(mut m: MeshData, want: impl Fn(Vec3) -> Vec3) -> MeshData {
    let mut sum = vec![Vec3::ZERO; m.verts.len()];
    for c in m.idx.chunks_mut(3) { let q = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); let mut n = (q[1] - q[0]).cross(q[2] - q[0]); if n.dot(want((q[0] + q[1] + q[2]) / 3.0)) < 0.0 { c.swap(1, 2); n = -n } for i in c { sum[*i as usize] += n } }
    for (v, n) in m.verts.iter_mut().zip(sum) { if v.n().dot(n) < 0.0 { let b = -v.n(); v.set_n(b) } } m
}
/// Board between four corners (a-b lower edge, d-c upper edge); its outside is where (b - a) x (d - a) points. Grain runs along a-b.
fn slab(k: &mut K, [a, b, c, d]: [Vec3; 4], th: f32, s: S) {
    let n = ((b - a).cross(d - a) + (d - c).cross(b - c)).normalize_or(Vec3::Y) * -th; let mut m = MeshData::new(); let hi = a.distance(d);
    let mut quad = |q: [Vec3; 4], w: f32, along: bool| { let nn = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); let o = m.verts.len() as u32; let l = q[0].distance(q[1]); for (p, uv) in q.into_iter().zip([[0.0, 0.0], [0.0, l], [w, l], [w, 0.0]]) { m.verts.push(Vertex::new(p, nn, if along { vec2(uv[0], uv[1]) } else { vec2(uv[1], uv[0]) })) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
    quad([a, b, c, d], hi, true); quad([b + n, a + n, d + n, c + n], hi, true); quad([d, c, c + n, d + n], th, true); quad([a + n, b + n, b, a], th, true); quad([b, b + n, c + n, c], hi, true); quad([a + n, a, d, d + n], hi, true); k.put(m, s)
}
/// Frame of the shafts: origin on the axle, +Z runs up along the shafts to the handles.
fn shaft_frame() -> Mat4 { t(0.0, 0.23, -0.68) * rx(-0.2035) }
fn shaft_x(z: f32) -> f32 { lerp(0.095, 0.325, (z + 0.13) / 1.43) }
/// Inner corner of the tray: f 0 = front, 1 = back; v 0 = floor, 1 = rim.
fn tray(sg: f32, f: f32, v: f32) -> Vec3 { let (fl, rim) = (vec3(lerp(0.19, 0.265, f), 0.055, lerp(0.31, 1.00, f)), vec3(lerp(0.275, 0.365, f), lerp(0.41, 0.35, f), lerp(0.01, 1.16, f))); let p = fl.lerp(rim, v); vec3(p.x * sg, p.y, p.z) }

fn barrow_wheel(k: &mut K) {
    k.at(rz(PI * 0.5), |k| {
        if k.lod == 2 { k.lathe(vec3(0.0, 0.0, 0.0), &[(0.0, -0.035), (0.23, -0.035), (0.23, 0.035), (0.0, 0.035)], 18, BLACK); return }
        k.lathe(Vec3::ZERO, &[(0.168, -0.03), (0.2, -0.042), (0.224, -0.03), (0.23, 0.0), (0.224, 0.03), (0.2, 0.042), (0.168, 0.03)], 24, BLACK); k.lathe(Vec3::ZERO, &[(0.172, 0.03), (0.146, 0.022), (0.146, -0.022), (0.172, -0.03)], 24, CORAL);
        k.c(vec3(0.0, -0.065, 0.0), 0.04, 0.04, 0.13, 10, 0.006, IRON); for i in 0..6 { let a = i as f32 / 6.0 * TAU + 0.2; let d = vec3(a.cos(), 0.0, a.sin()); let y = if i % 2 == 0 { 0.02 } else { -0.02 }; k.beam(d * 0.035 + Vec3::Y * y, d * 0.15, 0.026, 0.014, 0.0, CORAL) }
        k.rod(vec3(0.0, -0.15, 0.0), vec3(0.0, 0.15, 0.0), 0.014, 7, STEEL)
    })
}
/// The barrow itself, standing on wheel and legs. Colliders keep inside tray, wheel and handles.
fn barrow(k: &mut K) {
    let lod = k.lod; k.at(shaft_frame(), |k| {
        barrow_wheel(k);
        for sg in [1.0, -1.0f32] { let x = |z: f32| shaft_x(z) * sg; k.beam(vec3(x(-0.13), 0.0, -0.13), vec3(x(1.32), 0.0, 1.32), 0.05, 0.062, 0.007, TIMBER_G);
            if lod < 2 { // rounded grips bound with cloth, a longer binding on the mended one
                k.rod(vec3(x(1.29), 0.002, 1.29), vec3(x(1.29) + 0.022 * sg, 0.012, 1.62), 0.024, 9, TIMBER); let (g0, w) = if sg > 0.0 { (1.37, s(Mat::Leather, 0x8E5636)) } else { (1.29, CORAL.mat(Mat::Fabric)) }; let gx = |z: f32| x(1.29) + (z - 1.29) / 0.33 * 0.022 * sg; k.rod(vec3(gx(g0), 0.004, g0), vec3(gx(1.6), 0.0115, 1.6), 0.0295, 9, w);
                k.b(vec3(x(0.0) + 0.028 * sg, 0.0, 0.0), vec3(0.014, 0.075, 0.13), 0.004, IRON); k.bolt(vec3(x(0.0) + 0.036 * sg, 0.0, 0.0), Vec3::X * sg, 0.018, STEEL); k.bolt(vec3(x(0.95) + 0.027 * sg, 0.0, 0.93), Vec3::X * sg, 0.015, STEEL) } }
        if lod == 2 { // one closed tub with a dark mouth
            let c = |sg: f32, f: f32, v: f32| tray(sg, f, v); let one = |k: &mut K, q: [Vec3; 4], s: S| { let mut m = MeshData::new(); let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); for p in q { m.verts.push(Vertex::new(p, n, vec2(p.x, p.z))) } m.idx.extend([0, 1, 2, 0, 2, 3]); k.put(m, s) };
            one(k, [c(1.0, 1.0, 0.0), c(1.0, 0.0, 0.0), c(1.0, 0.0, 1.0), c(1.0, 1.0, 1.0)], BOARD); one(k, [c(-1.0, 0.0, 0.0), c(-1.0, 1.0, 0.0), c(-1.0, 1.0, 1.0), c(-1.0, 0.0, 1.0)], BOARD); one(k, [c(1.0, 0.0, 0.0), c(-1.0, 0.0, 0.0), c(-1.0, 0.0, 1.0), c(1.0, 0.0, 1.0)], BOARD); one(k, [c(-1.0, 1.0, 0.0), c(1.0, 1.0, 0.0), c(1.0, 1.0, 1.0), c(-1.0, 1.0, 1.0)], BOARD);
            one(k, [c(1.0, 0.0, 1.0), c(-1.0, 0.0, 1.0), c(-1.0, 1.0, 1.0), c(1.0, 1.0, 1.0)], BOARD.k(0.55)); one(k, [c(1.0, 0.0, 0.0), c(1.0, 1.0, 0.0), c(-1.0, 1.0, 0.0), c(-1.0, 0.0, 0.0)], TIMBER_G); return }
        // tray: two boards to each side, one of them a raw timber mend; floor boards; rubbing rail with iron corners
        let th = 0.026; let v = [(0.0, 0.485), (0.515, 0.97)];
        for (i, (v0, v1)) in v.into_iter().enumerate() {
            slab(k, [tray(1.0, 1.0, v0), tray(1.0, 0.0, v0), tray(1.0, 0.0, v1), tray(1.0, 1.0, v1)], th, if i == 1 { TIMBER } else { BOARD });
            slab(k, [tray(-1.0, 0.0, v0), tray(-1.0, 1.0, v0), tray(-1.0, 1.0, v1), tray(-1.0, 0.0, v1)], th, BOARD.k(if i == 1 { 1.0 } else { 0.95 }));
            slab(k, [tray(1.0, 0.0, v0), tray(-1.0, 0.0, v0), tray(-1.0, 0.0, v1), tray(1.0, 0.0, v1)], th, BOARD.k(if i == 0 { 1.0 } else { 0.96 })); slab(k, [tray(-1.0, 1.0, v0), tray(1.0, 1.0, v0), tray(1.0, 1.0, v1), tray(-1.0, 1.0, v1)], th, BOARD.k(if i == 0 { 0.96 } else { 1.0 })) }
        for i in 0..4 { let f = |i: i32, e: f32| (i as f32 + e) / 2.0 - 1.0; let (a, b) = (f(i, 0.02), f(i, 0.98)); let p = |u: f32, f: f32| { let q = tray(1.0, f, 0.02); vec3(q.x * u, q.y, q.z) }; slab(k, [p(a, 0.0), p(a, 1.0), p(b, 1.0), p(b, 0.0)].map(|q| q - Vec3::Y * 0.004), 0.024, TIMBER_G.k(0.94 + 0.05 * (i % 2) as f32)) }
        let c = |sg: f32, f: f32| tray(sg, f, 1.0) - Vec3::Y * 0.004; for (a, b) in [(c(1.0, 0.0), c(1.0, 1.0)), (c(-1.0, 0.0), c(-1.0, 1.0)), (c(1.0, 0.0), c(-1.0, 0.0)), (c(1.0, 1.0), c(-1.0, 1.0))] { let d = (b - a).normalize() * 0.018; k.beam(a - d, b + d, 0.042, 0.03, 0.007, TIMBER_D) }
        if k.hi() { for sg in [1.0, -1.0] { for f in [0.0, 1.0f32] { let (lo, up) = (tray(sg, f, 0.1), tray(sg, f, 0.93)); let o = vec3(sg * 0.006, 0.0, if f > 0.5 { 0.006 } else { -0.006 }); k.beam(lo + o, up + o, 0.036, 0.036, 0.006, IRON); for v in [0.25, 0.75] { let p = tray(sg, f, v); k.bolt(p + vec3(sg * 0.023, 0.0, 0.0), Vec3::X * sg, 0.011, STEEL) } } }
            for f in [0.36, 0.7f32] { let y = 0.022; let z = lerp(0.31, 1.0, f); k.b(vec3(0.0, y, z), vec3(shaft_x(z) * 2.0 + 0.06, 0.03, 0.055), 0.005, TIMBER_D) } }
    });
    // legs: splayed, braced to each other and forward to the shafts, on iron shoes
    let l = shaft_frame(); for sg in [1.0, -1.0f32] { let top = l.transform_point3(vec3(shaft_x(0.93) * sg + 0.01 * sg, 0.02, 0.93)); let foot = vec3(0.33 * sg, 0.014, 0.37); k.beam(top, foot, 0.052, 0.062, 0.007, TIMBER_G); if lod < 2 { k.b(foot, vec3(0.074, 0.028, 0.1), 0.006, IRON); let q = l.transform_point3(vec3(shaft_x(0.5) * sg, -0.02, 0.5)); k.beam(top.lerp(foot, 0.62), q, 0.026, 0.014, 0.0, IRON) } }
    if lod < 2 { k.beam(vec3(-0.31, 0.17, 0.335), vec3(0.31, 0.185, 0.335), 0.03, 0.045, 0.005, TIMBER_D) }
    if k.hi() { let p = l.transform_point3(vec3(-shaft_x(1.16), 0.0, 1.16)); for i in 0..4 { let q = p + vec3(0.0, i as f32 * 0.0045, i as f32 * 0.022); cord(k, q, 0.042, 0.009) } } // cord lashing where a shaft was mended
    let c = l; k.at(c, |k| { k.sb(vec3(0.0, 0.2, 0.6), vec3(0.5, 0.28, 0.72)); k.sb(vec3(0.0, 0.0, 0.0), vec3(0.07, 0.32, 0.32)); k.sb(vec3(0.0, 0.0, 1.25), vec3(0.63, 0.05, 0.6)) }) // one plate for both handles: nobody fits between them
}
/// Cord ring round a shaft that runs along Z.
fn cord(k: &mut K, c: Vec3, r: f32, w: f32) { k.at(Mat4::from_translation(c) * rx(PI * 0.5 - 0.2), |k| k.ring(Vec3::ZERO, r, w, 8, s(Mat::Fabric, 0xD8C7A0))) }

/// Ribbed gourd with a bent stalk, standing on y = 0 of its frame.
fn gourd(k: &mut K, c: Vec3, r: f32, q: Quat, tone: f32) {
    let (nu, nv) = [(30, 9), (10, 5), (4, 2)][k.lod as usize]; let m = grid(&lin(0.0, TAU, nu), &lin(0.0, PI, nv), 50.0, |a, p| { let rib = if nu >= 30 { 1.0 + 0.055 * (a * 10.0).cos() * p.sin() } else { 1.0 }; vec3(a.cos() * p.sin() * r * rib, r * 0.78 * p.cos() - r * 0.16 * (-(p / 0.4).powi(2)).exp(), a.sin() * p.sin() * r * rib) });
    let m = face(m, |p| p + Vec3::Y * r * 0.05); k.at(Mat4::from_rotation_translation(q, c), |k| { k.put(m, GOURD.k(tone)); if k.lod < 2 { k.tube(&[vec3(0.0, r * 0.55, 0.0), vec3(0.012, r * 0.82, 0.0), vec3(0.05, r * 1.02, 0.015)], &[0.026, 0.017, 0.02], 6, s(Mat::Flat, 0x7F8A4B)) } })
}
/// Loose heap on an ellipse; `h` its height. Straws stick out of it close up.
fn heap(k: &mut K, c: Vec3, hw: f32, hl: f32, h: f32, seed: i32, straws: i32, reach: f32) {
    let n = [10, 6, 2][k.lod as usize]; let f = |a: f32, q: f32| { let l = 0.9 + 0.2 * hash2((a * 1.6).cos().mul_add(9.0, a.sin() * 7.0).round() as i32, seed, 3); let e = if q > 0.99 { 0.0 } else { (1.0 - q * q).powf(0.75) }; c + vec3(a.cos() * hw * q * l, h * e * (0.88 + 0.24 * hash2((a * 3.0) as i32, (q * 8.0) as i32 + seed, 4)), a.sin() * hl * q * l) };
    let nu = n * 2; let g = grid(&lin(0.0, TAU, nu), &lin(0.0, 1.0, n / 2 + 1), 40.0, |a, q| f(if a >= TAU - 1e-4 { 0.0 } else { a }, q)); k.put(face(g.uv_box(), |_| Vec3::Y), HAY);
    if k.hi() { for i in 0..straws { let r = |s: i32| hash2(i * 3 + seed, s, 17); let (a, q) = (r(1) * TAU, r(2).sqrt() * reach); let p = f(a, q.min(0.985)); let out = if reach < 1.0 { 0.15 } else { 0.8 }; let d = vec3(a.cos() * out + (r(3) - 0.5) * (0.4 + out * 0.75), 0.25 + 0.6 * r(4) - 0.5 * q * out, a.sin() * out + (r(5) - 0.5) * (0.4 + out * 0.75)).normalize(); k.beam(p - d * 0.05, p + d * (0.07 + 0.1 * r(6)), 0.013, 0.006, 0.0, HAY.k(0.86 + 0.26 * r(7))) } }
}
fn barrow_empty(k: &mut K) { barrow(k); k.at(shaft_frame(), |k| if k.lod < 2 { heap(k, vec3(0.03, 0.062, 0.52), 0.15, 0.17, 0.035, 5, 12, 0.8) }) }
fn barrow_loaded(k: &mut K) { barrow(k); let l = shaft_frame(); k.at(l, |k| { heap(k, vec3(0.0, 0.27, 0.56), 0.29, 0.5, 0.17, 2, 34, 0.72) });
    for (x, y, z, r, a, b, c) in [(-0.1, 0.49, 0.33, 0.185, 0.25, 0.15, 1.0), (0.13, 0.47, 0.62, 0.165, -0.3, -0.3, 0.93), (-0.13, 0.46, 0.82, 0.135, 0.5, 0.35, 1.06)] { if k.lod == 2 && c > 1.0 && r < 0.14 { continue } let p = l.transform_point3(vec3(x, y, z)); gourd(k, p, r, Quat::from_euler(EulerRot::XYZ, a, 0.7 + x * 5.0, b), c) } let c = l.transform_point3(vec3(0.0, 0.43, 0.56)); k.sbr(c, vec3(0.4, 0.2, 0.56), Quat::from_rotation_x(-0.2035)) }
/// On its right side: it rests on the tray's rim and one shoe, the wheel in the air, the load rolled out of the mouth toward +X.
fn barrow_tipped(k: &mut K) {
    let up = vec3(-0.9966, 0.0401, 0.0713).normalize(); k.at(t(-0.62, 0.3228 + 0.018, 0.0) * Mat4::from_quat(Quat::from_rotation_arc(up, Vec3::Y)), barrow);
    heap(k, vec3(0.42, -0.006, 0.05), 0.5, 0.4, 0.15, 7, 44, 1.04); for (x, z, r, a, b, c) in [(0.40, -0.34, 0.18, 1.1, 0.3, 1.0), (0.86, 0.12, 0.165, -0.5, 1.2, 0.93), (0.52, 0.5, 0.135, 0.2, -0.25, 1.06)] { if k.lod == 2 && r < 0.14 { continue } let q = Quat::from_euler(EulerRot::XYZ, a, x * 4.0, b); let sq = (q * Vec3::Y).y.abs(); gourd(k, vec3(x, r * lerp(0.99, 0.78, sq) - 0.012, z), r, q, c); k.sb(vec3(x, r * 0.75, z), vec3(r * 1.3, r * 1.2, r * 1.3)) }
}

/// Put away on its nose against a wall: wheel on the ground, handles up, the mouth toward the wall. The wall stands at z = +0.33.
fn barrow_leaning(k: &mut K) { let l = 0.19f32; let up = vec3(0.0, l.cos(), l.sin()); let out = vec3(0.0, -l.sin(), l.cos()); let m = Mat4::from_cols((-Vec3::X).extend(0.0), out.extend(0.0), up.extend(0.0), vec3(0.0, 0.226, -0.27).extend(1.0)); let n = k.shapes.len(); k.at(m * shaft_frame().inverse(), barrow); k.shapes.truncate(n);
    // colliders of its own, all from the ground up: tray, wheel with the legs, handles
    k.sb(vec3(0.0, 0.58, 0.04), vec3(0.62, 1.16, 0.42)); k.sb(vec3(0.0, 0.50, -0.30), vec3(0.10, 1.00, 0.26)); k.sb(vec3(0.0, 1.44, 0.06), vec3(0.60, 0.56, 0.10))
}

const CLOTH: S = s(Mat::Fabric, 0xF4F1EA).tint();
const HIDE: S = s(Mat::Leather, 0x8E5636);
const SACK: S = s(Mat::Fabric, 0xCDB182);
const CHART: S = s(Mat::Fabric, 0xEDE3CB);

// ---------------------------------------------------------------- bicycle: a surveyor's, low frame, chart crate over the front wheel
fn bike_wheel(k: &mut K, c: Vec3) {
    k.at(Mat4::from_translation(c) * rz(PI * 0.5), |k| {
        if k.lod == 2 { let m = grid(&lin(0.0, TAU, 8), &[0.255, 0.339], 60.0, |a, q| vec3(a.cos() * q, 0.0, a.sin() * q)); k.put(two_sided(m), BLACK); return }
        k.ring(Vec3::ZERO, 0.313, 0.026, 26, BLACK); k.lathe(Vec3::ZERO, &[(0.298, 0.015), (0.276, 0.012), (0.276, -0.012), (0.298, -0.015)], 26, CREAM); k.c(vec3(0.0, -0.045, 0.0), 0.024, 0.024, 0.09, 8, 0.0, STEEL); k.rod(vec3(0.0, -0.075, 0.0), vec3(0.0, 0.075, 0.0), 0.011, 6, STEEL);
        if k.hi() { for i in 0..14 { let a = i as f32 / 14.0 * TAU; let d = vec3(a.cos(), 0.0, a.sin()); k.beam(d * 0.02 + Vec3::Y * if i % 2 == 0 { 0.028 } else { -0.028 }, d * 0.282, 0.007, 0.007, 0.0, GALV) } }
    })
}
/// Mudguard over a wheel, from angle a0 to a1; 0 is behind the wheel, PI in front of it.
fn guard(k: &mut K, c: Vec3, a0: f32, a1: f32) { if k.lod == 2 { return } let n = if k.hi() { 10 } else { 5 }; let m = grid(&lin(a0, a1, n), &[-0.036, 0.0, 0.036], 60.0, |a, x| { let r = 0.369 - (x / 0.036).powi(2) * 0.014; c + vec3(x, a.sin() * r, a.cos() * r) }); k.put(two_sided(m), PAINT) }
/// Upright in its own frame, tyres on y = 0. The front parts turn by `steer` round the head tube.
fn bike(k: &mut K, steer: f32, charts: bool) {
    let far = k.lod == 2; let (re, fr) = (vec3(0.0, 0.339, 0.53), vec3(0.0, 0.339, -0.53)); let (bb, st, hb, ht) = (vec3(0.0, 0.30, 0.10), vec3(0.0, 0.80, 0.26), vec3(0.0, 0.66, -0.36), vec3(0.0, 0.86, -0.30));
    k.rod(hb, bb, 0.021, 9, PAINT); k.rod(ht - Vec3::Y * 0.06, vec3(0.0, 0.53, 0.174), 0.019, 9, PAINT); k.rod(bb, st, 0.019, 9, PAINT); bike_wheel(k, re); guard(k, re, -0.1, 2.25);
    if !far {
        for sg in [1.0, -1.0f32] { k.rod(vec3(0.02 * sg, 0.72, 0.235), re + Vec3::X * 0.062 * sg, 0.011, 7, PAINT); k.rod(bb + Vec3::X * 0.03 * sg, re + Vec3::X * 0.062 * sg, 0.012, 7, PAINT); k.rod(vec3(0.075 * sg, 0.728, 0.66), re + Vec3::X * 0.07 * sg, 0.007, 6, STEEL) }
        k.rod(st - Vec3::Y * 0.02, vec3(0.0, 0.925, 0.30), 0.013, 8, CHROME); k.rb(vec3(0.0, 0.945, 0.36), vec3(0.18, 0.06, 0.15), 0.026, 2, HIDE); k.rb(vec3(0.0, 0.948, 0.24), vec3(0.07, 0.045, 0.18), 0.02, 2, HIDE);
        for x in [-0.055, 0.0, 0.055] { k.b(vec3(x, 0.737, 0.57), vec3(0.038, 0.014, 0.36), 0.004, TIMBER) } for z in [0.44, 0.70] { k.b(vec3(0.0, 0.727, z), vec3(0.17, 0.012, 0.024), 0.0, STEEL) } k.b(vec3(0.0, 0.60, 0.815), vec3(0.06, 0.05, 0.02), 0.006, TAIL);
        k.at(t(0.05, bb.y, bb.z) * rz(-PI * 0.5), |k| k.c(Vec3::ZERO, 0.085, 0.085, 0.008, 16, 0.0, CHROME)); k.beam(vec3(0.054, 0.384, 0.10), vec3(0.054, 0.375, 0.53), 0.01, 0.014, 0.0, DARK); k.beam(vec3(0.054, 0.217, 0.10), vec3(0.054, 0.303, 0.53), 0.01, 0.014, 0.0, DARK);
        for sg in [1.0, -1.0f32] { let y = bb.y + 0.17 * sg; k.beam(vec3(0.07 * sg, bb.y, 0.10), vec3(0.076 * sg, y, 0.10), 0.024, 0.014, 0.003, STEEL); k.b(vec3(0.122 * sg, y, 0.10), vec3(0.09, 0.024, 0.07), 0.006, BLACK) }
    }
    let ax = (ht - hb).normalize(); let turn = Mat4::from_translation(hb) * Mat4::from_quat(Quat::from_axis_angle(ax, steer)) * Mat4::from_translation(-hb);
    k.at(turn, |k| {
        bike_wheel(k, fr); guard(k, fr, 0.95, 2.75); let top = vec3(0.0, 0.955, -0.272);
        if far { k.rod(top, fr, 0.022, 9, PAINT); k.rod(vec3(-0.28, 0.96, -0.17), vec3(0.28, 0.96, -0.17), 0.016, 7, CHROME); k.b(vec3(0.0, 0.84, -0.58), vec3(0.34, 0.2, 0.28), 0.0, TIMBER); return }
        k.rod(hb - ax * 0.03, ht + ax * 0.01, 0.028, 10, PAINT); k.rod(ht, top, 0.014, 8, CHROME); for sg in [1.0, -1.0f32] { k.pipe(&[hb - ax * 0.03, hb - ax * 0.05 + Vec3::X * 0.052 * sg, fr + Vec3::X * 0.056 * sg], 0.03, 0.013, 7, PAINT); k.rod(fr + Vec3::X * 0.07 * sg, vec3(0.13 * sg, 0.742, -0.62), 0.008, 6, STEEL) }
        k.pipe(&[vec3(-0.29, 0.958, -0.06), vec3(-0.255, 0.985, -0.23), top, vec3(0.255, 0.985, -0.23), vec3(0.29, 0.958, -0.06)], 0.07, 0.0125, 7, CHROME); for sg in [1.0, -1.0f32] { k.rod(vec3(0.291 * sg, 0.957, -0.05), vec3(0.268 * sg, 0.974, -0.165), 0.018, 8, HIDE) } if k.hi() { k.dome(vec3(0.13, 0.986, -0.262), 0.028, 0.022, 9, AMBER) }
        // crate for charts, carried on the fork
        let (c, w, d) = (vec3(0.0, 0.752, -0.58), 0.34, 0.27); k.b(c, vec3(w, 0.018, d), 0.004, TIMBER_G); for (i, y) in [0.055, 0.145].into_iter().enumerate() { let p = if i == 0 { TIMBER } else { TIMBER.k(1.08) }; for sg in [1.0, -1.0f32] { k.b(c + vec3(0.0, y, sg * d * 0.5), vec3(w + 0.012, 0.07, 0.014), 0.004, p); k.b(c + vec3(sg * w * 0.5, y, 0.0), vec3(0.014, 0.07, d), 0.004, p) } } for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0f32)] { k.b(c + vec3(x * (w * 0.5 - 0.018), 0.1, z * (d * 0.5 - 0.018)), vec3(0.024, 0.2, 0.024), 0.0, TIMBER_D) }
        k.b(vec3(0.0, 0.852, -0.745), vec3(0.075, 0.09, 0.05), 0.012, AMBER); k.b(vec3(0.0, 0.85, -0.773), vec3(0.052, 0.056, 0.012), 0.004, LAMP);
        if charts { for (x, z, dx, dz, h, p) in [(-0.09, -0.60, -0.05, 0.02, 0.40, CHART), (-0.02, -0.53, 0.02, 0.05, 0.34, CHART.k(0.94)), (0.07, -0.63, 0.08, -0.02, 0.30, s(Mat::Fabric, 0x5B7FA6))] { let (a, b) = (vec3(x, 0.765, z), vec3(x + dx, 0.765 + h, z + dz)); k.rod(a, b, 0.029, 9, p); k.rod(a.lerp(b, 0.72), a.lerp(b, 0.80), 0.0315, 9, CORAL) } }
        k.sb(vec3(0.0, 0.84, -0.58), vec3(0.32, 0.19, 0.26)); k.sb(fr, vec3(0.05, 0.46, 0.46))
    });
    k.sb(re, vec3(0.05, 0.46, 0.46)); k.sb(vec3(0.0, 0.52, 0.0), vec3(0.05, 0.36, 0.44)); k.sb(vec3(0.0, 0.93, 0.31), vec3(0.14, 0.07, 0.24));
}
/// Leaning on its prop, the front wheel turned a little.
fn bicycle(k: &mut K) { let l = rz(-0.075); k.at(l, |k| bike(k, 0.32, true)); if k.lod < 2 { let a = l.transform_point3(vec3(0.03, 0.29, 0.15)); k.rod(a, vec3(0.215, 0.006, 0.19), 0.011, 7, STEEL); k.b(vec3(0.218, 0.008, 0.19), vec3(0.06, 0.014, 0.05), 0.0, STEEL) } }
/// Dropped on its right side: it rests on a tyre and the end of the handlebar; two charts have rolled out of the crate.
fn bicycle_lying(k: &mut K) {
    let d = vec3(0.30 - 0.026, 0.96, 0.0).normalize(); let q = Quat::from_rotation_arc(vec3(-d.y, d.x, 0.0), Vec3::Y); let p = q * vec3(0.026, 0.0, 0.0); let n = k.shapes.len(); k.at(t(-0.48, 0.004 - p.y, 0.0) * Mat4::from_quat(q), |k| bike(k, 0.0, false)); k.shapes.truncate(n);
    // colliders of its own, all from the ground up and low enough to step over: wheels and frame, crate, saddle
    k.sb(vec3(-0.12, 0.09, 0.0), vec3(0.72, 0.18, 1.56)); k.sb(vec3(0.325, 0.21, -0.58), vec3(0.27, 0.42, 0.26)); k.sb(vec3(0.41, 0.17, 0.31), vec3(0.10, 0.34, 0.24));
    if k.lod < 2 { for (a, b, p) in [(vec3(0.52, 0.03, -0.72), vec3(0.83, 0.03, -0.55), CHART), (vec3(0.60, 0.03, -0.34), vec3(0.90, 0.03, -0.40), s(Mat::Fabric, 0x5B7FA6))] { k.rod(a, b, 0.029, 9, p); k.rod(a.lerp(b, 0.7), a.lerp(b, 0.78), 0.0315, 9, CORAL) } }
}

// ---------------------------------------------------------------- scarecrow: a ranging pole in a work coat, arm out like a finger post
fn tuft(k: &mut K, c: Vec3, d: Vec3, n: i32, len: f32, seed: i32) { if !k.hi() { return } for i in 0..n { let r = |s: i32| hash2(i * 5 + seed, s, 23) - 0.5; let e = (d + vec3(r(1), r(2), r(3)) * 0.9).normalize_or(d); k.beam(c - e * 0.03, c + e * len * (0.8 + 0.5 * r(4)), 0.014, 0.006, 0.0, HAY.k(0.95 + 0.25 * r(5))) } }
fn scarecrow(k: &mut K) { scarecrow_1(k, HAY.k(1.04), CORAL.mat(Mat::Fabric)) }
/// In a dark felt hat, which stands out over ripe wheat.
fn scarecrow_felt(k: &mut K) { scarecrow_1(k, INK.mat(Mat::Fabric), AMBER.mat(Mat::Fabric)) }
fn scarecrow_1(k: &mut K, hat: S, band: S) {
    let far = k.lod == 2; if !far { heap(k, vec3(0.0, -0.004, 0.0), 0.27, 0.24, 0.11, 11, 20, 0.9) }
    k.at(rz(0.05), |k| {
        if far { k.rod(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.5, 0.0), 0.04, 8, CREAM) } else { k.bands(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.92, 0.0), 0.036, 9); k.rod(vec3(0.0, 0.9, 0.0), vec3(0.0, 1.56, 0.0), 0.034, 7, TIMBER_G); k.beam(vec3(-0.70, 1.36, 0.0), vec3(0.74, 1.43, 0.0), 0.05, 0.045, 0.006, TIMBER_G) }
        // coat: stuffed at the chest, flaring to a wavy hem; its front edge laps over
        let prof = [(0.70, 0.265, 0.205), (0.86, 0.235, 0.185), (1.04, 0.205, 0.165), (1.24, 0.225, 0.175), (1.40, 0.205, 0.15), (1.49, 0.085, 0.08)]; let n = [26, 14, 7][k.lod as usize]; let hy: Vec<f32> = if far { vec![0.0, 2.0, 4.0, 5.0] } else { lin(0.0, 5.0, if k.hi() { 12 } else { 5 }) };
        let at = |a: f32, v: f32, o: f32| { let i = (v as usize).min(4); let f = v - i as f32; let (p, q) = (prof[i], prof[i + 1]); let w = 1.0 - (v / 5.0); let fold = 1.0 + 0.05 * w * (a * 7.0 + 0.6).sin(); let y = lerp(p.0, q.0, f) - 0.028 * w * w * (a * 3.0).cos(); vec3(a.sin() * (lerp(p.1, q.1, f) * fold + o), y, -a.cos() * (lerp(p.2, q.2, f) * fold + o)) };
        let coat = face(grid(&lin(0.0, TAU, n), &hy, 60.0, |a, v| at(a, v, 0.0)), |p| vec3(p.x, 0.0, p.z)); k.put(coat, CLOTH);
        let inner = face(grid(&lin(0.0, TAU, n), &[0.0, 1.0], 60.0, |a, v| at(a, v, -0.012)), |p| vec3(-p.x, 0.0, -p.z)); k.put(inner, CLOTH.k(0.55));
        if !far {
            let edge = face(grid(&[0.0, 0.055], &hy, 60.0, |x, v| at(0.10 + x * 3.2, v, 0.012)), |_| -Vec3::Z); k.put(edge, CLOTH.k(0.86)); for i in 0..4 { let p = at(0.16, 0.9 + i as f32 * 0.95, 0.016); k.bolt(p, -Vec3::Z, 0.019, AMBER) }
            for sg in [1.0, -1.0f32] { let p = at(0.72 * sg, 1.0, 0.012); k.at(Mat4::from_translation(p) * ry(-0.72 * sg), |k| { k.b(Vec3::ZERO, vec3(0.13, 0.13, 0.014), 0.004, CLOTH.k(0.84)); if sg > 0.0 { k.b(vec3(0.0, 0.085, 0.0), vec3(0.022, 0.12, 0.01), 0.0, TIMBER); k.b(vec3(0.034, 0.075, 0.0), vec3(0.018, 0.1, 0.01), 0.0, CORAL) } }) }
            let q = at(-0.5, 2.5, 0.006); k.at(Mat4::from_translation(q) * ry(0.5) * rz(0.12), |k| k.b(Vec3::ZERO, vec3(0.11, 0.10, 0.012), 0.0, s(Mat::Fabric, 0xD9993A))) }
        // sleeves over the cross-bar: the left one points the way, the right one droops
        for (sg, y1, y2) in [(-1.0, 1.375, 1.33), (1.0, 1.425, 1.45f32)] { let p = [vec3(0.15 * sg, 1.37, 0.0), vec3(0.36 * sg, (1.40 + y1) * 0.5 - 0.01, 0.0), vec3(0.60 * sg, y2 - 0.005, 0.0)]; if far { k.rod(p[0], p[2], 0.06, 9, CLOTH) } else { k.tube(&p, &[0.092, 0.074, 0.082], 12, CLOTH); let e = vec3(sg, 0.0, 0.0); k.rod(p[2] - e * 0.045, p[2] + e * 0.008, 0.09, 12, CLOTH.k(0.8)); tuft(k, p[2], e, 16, 0.15, if sg > 0.0 { 3 } else { 40 }) } }
        if !far { // work gloves, one with the finger out
            let g = s(Mat::Leather, 0xC98F52); k.rb(vec3(0.735, 1.443, 0.0), vec3(0.13, 0.1, 0.055), 0.024, 2, g); k.rod(vec3(0.78, 1.468, 0.0), vec3(0.90, 1.478, 0.0), 0.017, 7, g); k.rod(vec3(0.72, 1.48, -0.01), vec3(0.755, 1.545, -0.02), 0.016, 7, g); k.at(t(-0.685, 1.335, 0.0) * rz(0.5), |k| { k.rb(Vec3::ZERO, vec3(0.12, 0.1, 0.055), 0.024, 2, g); for i in 0..3 { k.rod(vec3(-0.05, 0.03 - i as f32 * 0.03, 0.0), vec3(-0.12, 0.022 - i as f32 * 0.03, 0.0), 0.0145, 6, g) } })
        }
        // head: a stuffed sack with two buttons and a stitched smile under a straw hat
        let hc = vec3(0.0, 1.655, -0.01); let m = grid(&lin(0.0, TAU, [18, 10, 6][k.lod as usize]), &lin(0.0, PI, [10, 6, 3][k.lod as usize]), 60.0, |a, p| vec3(a.sin() * p.sin() * 0.135, p.cos() * 0.158 - 0.012 * p.sin(), a.cos() * p.sin() * 0.13)); k.at(Mat4::from_translation(hc) * rz(-0.12), |k| {
            k.put(face(m, |p| p), SACK); let on = |x: f32, y: f32| vec3(x, y, -0.13 * (1.0 - (x / 0.135).powi(2) - (y / 0.158).powi(2)).max(0.0).sqrt());
            if k.hi() { for x in [-0.05, 0.05f32] { let p = on(x, 0.012); let nn = vec3(x / 0.0182, 0.6, p.z / 0.0169).normalize(); k.bolt(p, nn, 0.017, INK) } let pts: Vec<Vec3> = lin(-0.062, 0.062, 8).into_iter().map(|x| on(x, -0.066 + 6.5 * x * x) - Vec3::Z * 0.002).collect(); k.tube(&pts, &[0.0042], 5, OXBLOOD.mat(Mat::Fabric)); for i in 0..5 { let x = -0.05 + i as f32 * 0.025; let p = on(x, -0.066 + 6.5 * x * x) - Vec3::Z * 0.003; k.beam(p - Vec3::Y * 0.011, p + Vec3::Y * 0.011, 0.005, 0.005, 0.0, OXBLOOD.mat(Mat::Fabric)) } }
            k.at(t(0.0, 0.085, 0.012) * rx(0.10) * rz(-0.08), |k| if far { k.lathe(Vec3::ZERO, &[(0.0, -0.01), (0.27, -0.02), (0.13, 0.03), (0.0, 0.17)], 14, hat) } else { k.lathe(Vec3::ZERO, &[(0.12, -0.006), (0.27, -0.034), (0.278, -0.026), (0.20, 0.008), (0.146, 0.018), (0.132, 0.10), (0.105, 0.142), (0.0, 0.155)], 20, hat); k.lathe(Vec3::ZERO, &[(0.149, 0.016), (0.145, 0.052)], 20, band); tuft(k, vec3(0.1, 0.0, 0.03), vec3(0.8, -0.6, 0.3), 7, 0.11, 70); tuft(k, vec3(-0.1, 0.0, 0.03), vec3(-0.8, -0.6, 0.3), 7, 0.11, 90) })
        });
        if !far { k.at(t(0.0, 1.497, 0.0) * rz(0.06), |k| k.ring(Vec3::ZERO, 0.092, 0.036, 16, CORAL.mat(Mat::Fabric))); let a = vec3(0.055, 1.48, -0.13); k.beam(a, vec3(0.09, 1.22, -0.20), 0.075, 0.018, 0.005, CORAL.mat(Mat::Fabric)); tuft(k, vec3(0.0, 0.70, 0.0), vec3(0.0, -1.0, -0.4), 14, 0.13, 120);
            // tins on a cord from the drooping hand, to rattle in the wind
            let h = vec3(-0.70, 1.29, 0.0); k.rod(h, h - Vec3::Y * 0.30, 0.005, 5, s(Mat::Fabric, 0xD8C7A0)); for (i, p) in [TEAL, AMBER].into_iter().enumerate() { k.at(Mat4::from_translation(h - Vec3::Y * (0.24 + i as f32 * 0.14)) * rz(0.25 - i as f32 * 0.5), |k| { k.c(Vec3::ZERO, 0.041, 0.041, 0.095, 10, 0.005, p); k.c(vec3(0.0, 0.03, 0.0), 0.0425, 0.0425, 0.034, 10, 0.0, CREAM) }) } }
        k.sb(vec3(0.0, 1.1, 0.0), vec3(0.34, 0.74, 0.27)); k.sb(vec3(0.0, 0.36, 0.0), vec3(0.06, 0.72, 0.06)); k.sb(vec3(0.02, 1.40, 0.0), vec3(1.2, 0.09, 0.09)); k.sb(hc, vec3(0.2, 0.26, 0.2))
    })
}

// ---------------------------------------------------------------- hand cart: two tall wheels, boarded bed, pulled toward -Z
fn cart_wheel(k: &mut K, c: Vec3) {
    k.at(Mat4::from_translation(c) * rz(PI * 0.5), |k| {
        if k.lod == 2 { k.lathe(Vec3::ZERO, &[(0.0, -0.025), (0.40, -0.025), (0.40, 0.025), (0.0, 0.025)], 20, TIMBER_D); return }
        k.lathe(Vec3::ZERO, &[(0.33, -0.026), (0.392, -0.026), (0.392, 0.026), (0.33, 0.026), (0.33, -0.026)], 26, CORAL); k.lathe(Vec3::ZERO, &[(0.392, -0.03), (0.403, -0.03), (0.403, 0.03), (0.392, 0.03)], 26, IRON);
        k.c(vec3(0.0, -0.075, 0.0), 0.062, 0.062, 0.15, 12, 0.012, TIMBER_D); k.c(vec3(0.0, -0.082, 0.0), 0.044, 0.044, 0.164, 10, 0.004, IRON); for i in 0..10 { let a = i as f32 / 10.0 * TAU + 0.1; let d = vec3(a.cos(), 0.0, a.sin()); k.beam(d * 0.05, d * 0.338, 0.036, 0.03, 0.006, if i == 3 { TIMBER } else { CORAL }) }
    })
}
fn sack(k: &mut K, m: Mat4, sz: Vec3, p: S) { k.at(m, |k| { k.rb(vec3(0.0, sz.y * 0.5, 0.0), sz, sz.y * 0.42, 3, p); if k.hi() { k.rod(vec3(sz.x * 0.48, sz.y * 0.55, 0.0), vec3(sz.x * 0.62, sz.y * 0.62, 0.0), 0.034, 9, p.k(0.92)); k.at(t(sz.x * 0.52, sz.y * 0.57, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.036, 0.008, 10, CORAL.mat(Mat::Fabric))) } }) }
fn hand_cart(k: &mut K) {
    let far = k.lod == 2; let (y, zb, zf, w) = (0.50, 0.72, -0.66, 0.42); for x in [-0.555, 0.555] { cart_wheel(k, vec3(x, 0.403, 0.10)) }
    // shafts run the whole length under the bed and out to the pull bar
    for sg in [1.0, -1.0f32] { k.beam(vec3(0.34 * sg, y - 0.045, zb), vec3(0.29 * sg, y + 0.135, -1.42), 0.055, 0.07, 0.007, TIMBER_G) } k.rod(vec3(-0.36, y + 0.13, -1.40), vec3(0.36, y + 0.13, -1.40), 0.024, 9, TIMBER);
    if far { let c = |x: f32, y: f32, z: f32| vec3(x, y, z); let one = |k: &mut K, q: [Vec3; 4], p: S| { let mut m = MeshData::new(); let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); for v in q { m.verts.push(Vertex::new(v, n, vec2(v.x + v.y, v.z))) } m.idx.extend([0, 1, 2, 0, 2, 3]); k.put(m, p) }; let (a, b) = (0.44, 0.50); let (h0, h1) = (0.52, 0.84);
        one(k, [c(a, h0, zb), c(a, h0, zf), c(b, h1, zf), c(b, h1, zb)], BOARD); one(k, [c(-a, h0, zf), c(-a, h0, zb), c(-b, h1, zb), c(-b, h1, zf)], BOARD); one(k, [c(a, h0, zf), c(-a, h0, zf), c(-b, h1, zf), c(b, h1, zf)], BOARD); one(k, [c(-a, h0, zb), c(a, h0, zb), c(b, h1, zb), c(-b, h1, zb)], BOARD); one(k, [c(b, h1, zf), c(-b, h1, zf), c(-b, h1, zb), c(b, h1, zb)], TIMBER_G) }
    else {
        k.rod(vec3(-0.60, 0.403, 0.10), vec3(0.60, 0.403, 0.10), 0.02, 8, IRON); k.b(vec3(0.0, 0.42, 0.10), vec3(0.86, 0.07, 0.09), 0.008, TIMBER_D); for i in 0..6 { let x = (i as f32 - 2.5) * 0.142; k.b(vec3(x, y + 0.045 + if i == 4 { 0.004 } else { 0.0 }, (zb + zf) * 0.5), vec3(0.134, 0.024, zb - zf), 0.004, TIMBER_G.k(0.95 + 0.04 * (i % 3) as f32)) }
        // sides lean out, two boards each; the front board is lower, the tail board hangs on hooks
        let side = |sg: f32, v: f32, z: f32| vec3((w + 0.02 + 0.075 * v) * sg, y + 0.055 + 0.29 * v, z); for (i, (v0, v1)) in [(0.0, 0.48), (0.52, 1.0)].into_iter().enumerate() { let p = |a: bool| BOARD.k(if a { 1.0 } else { 0.95 }); slab(k, [side(1.0, v0, zb), side(1.0, v0, zf), side(1.0, v1, zf), side(1.0, v1, zb)], 0.026, p(i == 0)); slab(k, [side(-1.0, v0, zf), side(-1.0, v0, zb), side(-1.0, v1, zb), side(-1.0, v1, zf)], 0.026, if i == 0 { TIMBER } else { p(true) });
            slab(k, [side(1.0, v0, zf - 0.004), side(-1.0, v0, zf - 0.004), side(-1.0, v1, zf - 0.004), side(1.0, v1, zf - 0.004)], 0.026, p(i == 1)); slab(k, [side(-1.0, v0, zb + 0.004), side(1.0, v0, zb + 0.004), side(1.0, v1, zb + 0.004), side(-1.0, v1, zb + 0.004)], 0.026, p(i == 0)) }
        for sg in [1.0, -1.0f32] { for z in [zf + 0.10, 0.03, zb - 0.10] { let o = Vec3::X * 0.018 * sg; k.beam(side(sg, -0.3, z) + o, side(sg, 1.06, z) + o, 0.05, 0.034, 0.006, TIMBER_D); for v in [0.25, 0.75] { k.bolt(side(sg, v, z) + Vec3::X * 0.036 * sg, Vec3::X * sg, 0.012, STEEL) } } }
        // prop leg under the shafts, cloth on the pull bar, lamp on the tail
        for sg in [1.0, -1.0f32] { k.beam(vec3(0.30 * sg, y + 0.02, -0.80), vec3(0.33 * sg, 0.012, -0.74), 0.045, 0.045, 0.006, TIMBER_G); k.b(vec3(0.33 * sg, 0.012, -0.74), vec3(0.066, 0.024, 0.08), 0.005, IRON) } k.beam(vec3(-0.32, 0.2, -0.762), vec3(0.32, 0.215, -0.762), 0.03, 0.045, 0.005, TIMBER_D); k.rod(vec3(-0.12, y + 0.13, -1.40), vec3(0.14, y + 0.13, -1.40), 0.031, 9, CORAL.mat(Mat::Fabric));
        k.b(vec3(0.33, 0.70, zb + 0.045), vec3(0.075, 0.11, 0.06), 0.01, AMBER); k.b(vec3(0.33, 0.70, zb + 0.079), vec3(0.052, 0.07, 0.01), 0.003, LAMP) }
    // load: two feed sacks and a survey crate
    let f = y + 0.057; sack(k, t(-0.17, f, 0.36) * ry(0.25), vec3(0.42, 0.24, 0.52), SACK); if !far { sack(k, t(-0.13, f + 0.2, 0.30) * ry(1.35), vec3(0.50, 0.2, 0.36), SACK.k(0.92)) }
    k.at(t(0.19, f, -0.28) * ry(-0.12), |k| { k.b(vec3(0.0, 0.18, 0.0), vec3(0.38, 0.36, 0.42), 0.01, TIMBER); if k.lod < 2 { for z in [-0.14, 0.14] { k.b(vec3(0.0, 0.181, z), vec3(0.394, 0.374, 0.04), 0.004, TIMBER_D) } k.mark(vec3(0.0, 0.18, -0.215), 0.13, 0.006, INK) } });
    k.sb(vec3(0.0, 0.69, 0.03), vec3(0.88, 0.28, 1.34)); for x in [-0.555, 0.555] { k.sb(vec3(x, 0.403, 0.10), vec3(0.05, 0.56, 0.56)) } k.sb(vec3(0.0, 0.60, -1.03), vec3(0.65, 0.06, 0.66)); /* both shafts in one: nobody fits between them */ k.sb(vec3(0.19, 0.80, -0.28), vec3(0.34, 0.24, 0.38));
}

// ---------------------------------------------------------------- well, stile, milestone, trough, churns, hives
const ROCK: S = s(Mat::Concrete, 0xC3B69E);
const POOL: S = s(Mat::Glass, 0x3FB5B2);
const DEEP: S = s(Mat::Flat, 0x2C4A5C);
/// Ring of dressed blocks, one course; `n` blocks, every one a little different.
fn course(k: &mut K, y: f32, h: f32, r: f32, d: f32, n: u32, turn: f32, seed: i32) { for i in 0..n { let q = |s: i32| hash2(i as i32 + seed * 31, s, 9); let a = (i as f32 + turn + (q(1) - 0.5) * 0.12) / n as f32 * TAU; let w = TAU * (r + d * 0.3) / n as f32 * (0.955 + 0.03 * q(2)); let o = r + d * 0.5 + (q(3) - 0.5) * 0.022; k.br(vec3(a.sin() * o, y + h * 0.5, a.cos() * o), vec3(w, h * (0.955 + 0.03 * q(4)), d), 0.02, Quat::from_rotation_y(a), ROCK.k(0.88 + 0.2 * q(5))) } }
fn well(k: &mut K) {
    let far = k.lod == 2; let r = 0.55; if far { k.lathe(Vec3::ZERO, &[(0.84, 0.0), (0.80, 0.84), (0.55, 0.84), (0.55, 0.35), (0.0, 0.35)], 18, ROCK) } else { for i in 0..3 { course(k, i as f32 * 0.245, 0.25, r + 0.01 * (2 - i) as f32, 0.25, 11, i as f32 * 0.5, i) } course(k, 0.735, 0.11, r - 0.035, 0.33, 9, 0.2, 7); k.lathe(Vec3::ZERO, &[(0.575, 0.76), (0.575, 0.22)], 18, ROCK.k(0.55)); k.c(vec3(0.0, 0.18, 0.0), 0.57, 0.57, 0.02, 18, 0.0, DEEP); k.c(vec3(0.0, 0.40, 0.0), 0.565, 0.565, 0.006, 18, 0.0, POOL) }
    k.at(rz(0.022), |k| {
        for sg in [1.0, -1.0f32] { k.beam(vec3(0.74 * sg, if far { 0.8 } else { 0.0 }, 0.0), vec3(0.70 * sg, 2.0, 0.0), 0.12, 0.13, 0.012, TIMBER_G); if !far { k.beam(vec3(0.70 * sg, 1.62, 0.0), vec3(0.70 * sg, 1.86, 0.36), 0.06, 0.06, 0.007, TIMBER_D); k.beam(vec3(0.70 * sg, 1.62, 0.0), vec3(0.70 * sg, 1.86, -0.36), 0.06, 0.06, 0.007, TIMBER_D) } }
        // roof: boards laid along the ridge, painted, one replaced
        for sg in [1.0, -1.0f32] { let p = |x: f32, v: f32| vec3(x, lerp(2.34, 1.80, v), sg * lerp(0.0, 0.60, v)); let n = if far { 1 } else { 4 }; for i in 0..n { let (v0, v1) = (i as f32 / n as f32, (i as f32 + 1.0) / n as f32 + if far { 0.0 } else { 0.05 }); let up = Vec3::Y * (n - i) as f32 * 0.002 + Vec3::Y * if far { 0.0 } else { 0.012 * (i % 2) as f32 }; let (e, x) = (0.012 * (i % 3) as f32, 1.02); let q = [p(-x * sg, v1) + up, p((x + e) * sg, v1) + up, p((x + e) * sg, v0) + up, p(-x * sg, v0) + up]; slab(k, q, 0.034, if i == 2 && sg > 0.0 { TIMBER } else { BOARD.k(0.94 + 0.03 * (i % 3) as f32) }) } }
        if far { return } k.b(vec3(0.0, 2.35, 0.0), vec3(2.06, 0.05, 0.11), 0.01, INK);
        // windlass, rope, bucket
        k.rod(vec3(-0.86, 1.32, 0.0), vec3(0.84, 1.32, 0.0), 0.024, 8, IRON); k.rod(vec3(-0.5, 1.32, 0.0), vec3(0.5, 1.32, 0.0), 0.085, 12, TIMBER); for i in 0..7 { k.at(t(-0.16 + i as f32 * 0.034, 1.32, 0.0) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.095, 0.017, 12, s(Mat::Fabric, 0xD8C7A0))) } k.beam(vec3(0.84, 1.32, 0.0), vec3(0.85, 1.12, 0.17), 0.028, 0.045, 0.005, IRON); k.rod(vec3(0.85, 1.12, 0.17), vec3(1.02, 1.12, 0.17), 0.021, 8, TIMBER);
        k.rod(vec3(0.03, 1.32, -0.1), vec3(0.03, 1.17, -0.1), 0.012, 6, s(Mat::Fabric, 0xD8C7A0)); let b = vec3(0.03, 0.80, -0.10); k.lathe(b, &[(0.0, 0.0), (0.115, 0.0), (0.145, 0.27), (0.13, 0.27), (0.102, 0.05), (0.0, 0.05)], 12, TIMBER); for y in [0.05, 0.20] { let r = lerp(0.115, 0.145, y / 0.27); k.lathe(b, &[(r + 0.004, y - 0.014), (r + 0.007, y + 0.014)], 12, IRON) } k.pipe(&[b + vec3(-0.14, 0.25, 0.0), b + vec3(-0.08, 0.38, 0.0), b + vec3(0.08, 0.38, 0.0), b + vec3(0.14, 0.25, 0.0)], 0.06, 0.008, 6, IRON)
    });
    k.sc(Vec3::ZERO, 0.78, 0.82); for sg in [1.0, -1.0] { k.sb(vec3(0.71 * sg, 1.35, 0.0), vec3(0.11, 1.25, 0.12)); k.sbr(vec3(0.0, 2.06, 0.31 * sg), vec3(1.98, 0.05, 0.76), Quat::from_rotation_x(0.73 * sg)) }
}
/// Steps over a fence that runs along X; people cross along Z. The tall hand post carries the survey bands.
fn stile(k: &mut K) {
    let far = k.lod == 2; for (x, h) in [(-0.8, 1.22), (0.8, 1.24f32)] { k.beam(vec3(x, -0.02, 0.0), vec3(x + 0.012, h, 0.01), 0.13, 0.12, 0.012, TIMBER_G) } for (i, y) in [0.42, 0.70, 0.98].into_iter().enumerate() { k.beam(vec3(-0.86, y + 0.012 * (i % 2) as f32, 0.04), vec3(0.86, y, 0.045), 0.034, 0.125, 0.007, if i == 1 { TIMBER } else { TIMBER_G }) }
    for (x, y, a) in [(-0.22, 0.30, 0.06), (0.20, 0.60, -0.05f32)] { k.at(t(x, 0.0, 0.0) * ry(a), |k| { k.b(vec3(0.0, y, 0.0), vec3(0.30, 0.06, 1.24), 0.012, BOARD); if !far { for z in [-0.46, 0.46f32] { k.beam(vec3(0.0, -0.01, z * 1.04), vec3(0.0, y - 0.028, z), 0.20, 0.075, 0.009, TIMBER_D) } for z in [-0.46, 0.46] { for sg in [-0.07, 0.07] { k.bolt(vec3(sg, y + 0.03, z), Vec3::Y, 0.014, STEEL) } } } k.sb(vec3(0.0, y * 0.5 + 0.01, 0.0), vec3(0.27, y, 1.18)) }) }
    let p = vec3(0.50, 0.0, -0.10); k.rod(p, p + Vec3::Y * 1.0, 0.044, 9, TIMBER_G); k.bands(p + Vec3::Y * 1.0, p + Vec3::Y * 1.62, 0.046, 10); if !far { k.dome(p + Vec3::Y * 1.62, 0.05, 0.035, 10, INK) }
    k.sb(vec3(0.0, 0.70, 0.045), vec3(1.68, 0.66, 0.05)); for x in [-0.8, 0.8] { k.sb(vec3(x, 0.6, 0.0), vec3(0.12, 1.2, 0.11)) } k.sb(p + Vec3::Y * 0.8, vec3(0.07, 1.6, 0.07));
}
fn milestone(k: &mut K) {
    k.at(rz(-0.045) * rx(0.03), |k| {
        let poly = [vec2(-0.23, -0.012), vec2(0.23, -0.012), vec2(0.205, 0.80), vec2(0.13, 0.87), vec2(-0.09, 0.87), vec2(-0.205, 0.74)]; k.ex(&poly, 0.25, 0.022, Mat4::IDENTITY, ROCK); if k.lod == 2 { return }
        let p = [vec2(-0.165, 0.20), vec2(0.165, 0.20), vec2(0.15, 0.74), vec2(-0.05, 0.74), vec2(-0.15, 0.65)]; for (a, one, two) in [(0.0f32, "< 2", "5 >"), (PI, "< 5", "2 >")] { k.at(ry(a), |k| { k.ex(&p, 0.012, 0.003, t(0.0, 0.0, -0.128), CREAM.mat(Mat::Concrete)); k.mark(vec3(0.0, 0.62, -0.135), 0.13, 0.005, INK); k.b(vec3(0.0, 0.50, -0.136), vec3(0.24, 0.014, 0.005), 0.0, CORAL); k.text(vec3(0.0, 0.415, -0.135), one, 0.085, 0.005, INK); k.text(vec3(0.0, 0.285, -0.135), two, 0.085, 0.005, INK) }) }
        for i in 0..5 { let a = i as f32 / 5.0 * TAU + 0.4; k.br(vec3(a.sin() * 0.29, 0.058, a.cos() * 0.21), vec3(0.17, 0.10, 0.12), 0.024, Quat::from_euler(EulerRot::XYZ, 0.2, a, 0.15), ROCK.k(0.82 + 0.05 * i as f32)) }
        k.sb(vec3(0.0, 0.42, 0.0), vec3(0.40, 0.80, 0.23))
    }); if k.lod == 2 { k.at(rz(-0.045) * rx(0.03), |k| k.sb(vec3(0.0, 0.42, 0.0), vec3(0.40, 0.80, 0.23))) }
}
/// Stone trough fed by a hand pump at its right end.
fn trough(k: &mut K) {
    let far = k.lod == 2; let (hx, hz, h) = (0.92, 0.33, 0.52); if far { k.b(vec3(0.0, h * 0.5, 0.0), vec3(hx * 2.0, h, hz * 2.0), 0.0, ROCK); k.b(vec3(0.0, h - 0.02, 0.0), vec3(hx * 2.0 - 0.2, 0.06, hz * 2.0 - 0.2), 0.0, DEEP.k(1.5)) } else {
        for sg in [1.0, -1.0f32] { k.b(vec3(0.0, 0.30, sg * (hz - 0.05)), vec3(hx * 2.0, 0.44, 0.10), 0.02, ROCK.k(if sg > 0.0 { 0.95 } else { 1.0 })); k.b(vec3(sg * (hx - 0.055), 0.30, 0.0), vec3(0.11, 0.436, hz * 2.0 - 0.19), 0.018, ROCK.k(0.97)); k.b(vec3(sg * 0.58, 0.05, 0.0), vec3(0.24, 0.11, 0.60), 0.016, ROCK.k(0.85)) }
        k.b(vec3(0.0, 0.14, 0.0), vec3(hx * 2.0 - 0.2, 0.08, hz * 2.0 - 0.18), 0.0, DEEP); k.b(vec3(0.0, 0.425, 0.0), vec3(hx * 2.0 - 0.215, 0.008, hz * 2.0 - 0.195), 0.0, POOL);
        k.b(vec3(-0.36, 0.30, -hz - 0.002), vec3(0.055, 0.45, 0.012), 0.0, IRON); k.b(vec3(-0.36, 0.52, -0.27), vec3(0.055, 0.012, 0.12), 0.0, IRON) }
    k.at(t(1.10, 0.0, 0.05) * rz(0.02), |k| { k.c(Vec3::ZERO, 0.095, 0.07, 0.16, 12, 0.01, PAINT); k.c(vec3(0.0, 0.14, 0.0), 0.058, 0.052, 0.84, 12, 0.0, PAINT); if far { return } k.lathe(Vec3::ZERO, &[(0.055, 0.94), (0.085, 0.96), (0.085, 1.10), (0.045, 1.15), (0.0, 1.16)], 12, PAINT); k.pipe(&[vec3(-0.04, 0.80, 0.0), vec3(-0.27, 0.80, 0.0), vec3(-0.29, 0.66, 0.0)], 0.06, 0.027, 9, PAINT); k.rod(vec3(0.0, 1.15, 0.0), vec3(0.0, 1.29, 0.0), 0.012, 7, STEEL); k.pipe(&[vec3(-0.05, 1.31, 0.0), vec3(0.10, 1.29, 0.0), vec3(0.34, 0.96, 0.0), vec3(0.36, 0.78, 0.0)], 0.08, 0.016, 8, IRON); k.rod(vec3(0.352, 0.88, 0.0), vec3(0.362, 0.76, 0.0), 0.024, 9, TIMBER) });
    for sg in [1.0, -1.0] { k.sb(vec3(0.0, 0.27, sg * (hz - 0.05)), vec3(hx * 2.0 - 0.02, 0.48, 0.09)); k.sb(vec3(sg * (hx - 0.055), 0.27, 0.0), vec3(0.09, 0.48, hz * 2.0 - 0.2)) } k.sb(vec3(0.0, 0.22, 0.0), vec3(hx * 2.0 - 0.2, 0.36, hz * 2.0 - 0.2)); k.sb(vec3(1.10, 0.56, 0.05), vec3(0.09, 1.1, 0.09));
}
fn churn(k: &mut K, m: Mat4, lid: bool, band: S) {
    k.at(m, |k| { if k.lod == 2 { k.lathe(Vec3::ZERO, &[(0.17, 0.0), (0.175, 0.44), (0.10, 0.57), (0.12, 0.70), (0.0, 0.72)], 14, GALV); return }
        k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.165, 0.0), (0.172, 0.02), (0.172, 0.43), (0.150, 0.49), (0.102, 0.545), (0.098, 0.60), (0.125, 0.655), (0.116, 0.655), (0.09, 0.60), (0.088, 0.5)], 18, GALV); k.lathe(Vec3::ZERO, &[(0.1755, 0.20), (0.1755, 0.33)], 18, band); for y in [0.02, 0.43] { k.ring(vec3(0.0, y, 0.0), 0.172, 0.009, 18, STEEL) }
        if lid { k.lathe(Vec3::ZERO, &[(0.125, 0.648), (0.138, 0.665), (0.13, 0.70), (0.05, 0.725), (0.0, 0.727)], 16, GALV.k(1.05)); k.pipe(&[vec3(-0.045, 0.72, 0.0), vec3(-0.04, 0.765, 0.0), vec3(0.04, 0.765, 0.0), vec3(0.045, 0.72, 0.0)], 0.02, 0.008, 6, STEEL) } else { k.c(vec3(0.0, 0.595, 0.0), 0.097, 0.097, 0.012, 14, 0.0, s(Mat::Flat, 0xF1EAD6)) }
        for sg in [1.0, -1.0f32] { k.pipe(&[vec3(0.10 * sg, 0.60, 0.0), vec3(0.185 * sg, 0.60, 0.0), vec3(0.19 * sg, 0.47, 0.0), vec3(0.155 * sg, 0.46, 0.0)], 0.03, 0.010, 6, STEEL) } })
}
/// Three churns on a low stand, waiting for the cart; one is open, its lid leans on the stand.
fn milk_churns(k: &mut K) {
    let far = k.lod == 2; if far { k.b(vec3(0.0, 0.13, 0.0), vec3(1.30, 0.26, 0.52), 0.0, TIMBER_G) } else { for i in 0..4 { let z = (i as f32 - 1.5) * 0.132; k.b(vec3(0.006 * i as f32, 0.245, z), vec3(1.30 - 0.02 * (i % 2) as f32, 0.032, 0.122), 0.006, if i == 2 { BOARD } else { TIMBER_G.k(0.95 + 0.04 * (i % 2) as f32) }) } for x in [-0.5, 0.5] { k.b(vec3(x, 0.205, 0.0), vec3(0.08, 0.05, 0.48), 0.006, TIMBER_D); for z in [-0.18, 0.18] { k.beam(vec3(x, 0.19, z), vec3(x * 1.08, 0.0, z * 1.15), 0.075, 0.075, 0.008, TIMBER_D) } } }
    churn(k, t(-0.42, 0.262, 0.02), true, PAINT); churn(k, t(-0.02, 0.262, -0.03) * ry(0.8), false, PAINT); churn(k, t(0.41, 0.262, 0.03) * ry(-0.5), true, PAINT.k(0.94));
    if !far { k.at(t(0.12, 0.11, -0.335) * rx(-1.25), |k| { k.lathe(vec3(0.0, -0.02, 0.0), &[(0.0, 0.0), (0.12, 0.0), (0.138, 0.018), (0.13, 0.05), (0.05, 0.075), (0.0, 0.077)], 16, GALV.k(1.05)) }) }
    k.sb(vec3(0.0, 0.14, 0.0), vec3(1.26, 0.24, 0.50)); for (x, z) in [(-0.42, 0.02), (-0.02, -0.03), (0.41, 0.03)] { k.sc(vec3(x, 0.26, z), 0.165, 0.66) }
}
/// Box hive: painted lifts of slightly different size, a pitched lid with one clipped end, a landing board.
fn beehive(k: &mut K) {
    let far = k.lod == 2; k.at(rz(0.018), |k| {
        if !far { for x in [-0.2, 0.2f32] { for z in [-0.17, 0.17] { k.beam(vec3(x, 0.30, z), vec3(x * 1.22, 0.0, z * 1.22), 0.055, 0.055, 0.007, TIMBER_D) } } } k.b(vec3(0.0, 0.315, -0.03), vec3(0.54, 0.035, 0.58), 0.007, TIMBER_G); if !far { k.at(t(0.0, 0.305, -0.33) * rx(-0.3), |k| k.b(Vec3::ZERO, vec3(0.36, 0.02, 0.14), 0.004, TIMBER)) }
        let mut y = 0.333; for (i, (w, h)) in [(0.47, 0.235), (0.45, 0.20), (0.44, 0.16f32)].into_iter().enumerate() { let q = 0.03 * (i as f32 - 0.8); k.at(ry(q), |k| { k.b(vec3(0.0, y + h * 0.5, 0.0), vec3(w, h - 0.006, w * 0.94), 0.01, if i == 1 { CREAM_B } else { BOARD.k(1.0 - 0.03 * i as f32) }); if !far { for sg in [1.0, -1.0] { k.b(vec3(sg * (w * 0.5 + 0.002), y + h * 0.62, 0.0), vec3(0.012, 0.03, 0.12), 0.003, TIMBER_D) } } }); y += h }
        k.b(vec3(0.0, 0.352, -0.222), vec3(0.24, 0.022, 0.012), 0.0, DARK.k(0.6)); if !far { k.mark(vec3(0.0, 0.67, -0.217), 0.09, 0.005, INK); k.b(vec3(0.13, 0.46, -0.226), vec3(0.05, 0.05, 0.008), 0.0, AMBER) }
        let poly = [vec2(-0.27, 0.0), vec2(0.27, 0.0), vec2(0.27, 0.035), vec2(0.02, 0.145), vec2(-0.27, 0.035)]; k.ex(&poly, 0.54, 0.009, t(0.0, y, 0.0), GALV); if !far { k.br(vec3(-0.04, y + 0.17, 0.06), vec3(0.2, 0.09, 0.15), 0.024, Quat::from_euler(EulerRot::XYZ, 0.05, 0.4, 0.1), ROCK) }
        k.sb(vec3(0.0, 0.62, 0.0), vec3(0.43, 0.6, 0.41)); k.sb(vec3(0.0, 0.2, 0.0), vec3(0.42, 0.24, 0.38)); k.sb(vec3(0.0, 0.975, 0.0), vec3(0.4, 0.08, 0.5))
    })
}
const CREAM_B: S = s(Mat::WoodPainted, 0xE9DDC3);
/// Coiled straw hive on a stool.
fn beehive_skep(k: &mut K) {
    let far = k.lod == 2; k.c(vec3(0.0, 0.42, 0.0), 0.30, 0.31, 0.045, 14, 0.008, BOARD); if !far { for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.3; k.rod(vec3(a.sin() * 0.19, 0.43, a.cos() * 0.19), vec3(a.sin() * 0.29, 0.0, a.cos() * 0.29), 0.028, 8, TIMBER_G) } } else { k.b(vec3(0.0, 0.21, 0.0), vec3(0.3, 0.42, 0.3), 0.0, TIMBER_G) }
    k.at(t(0.0, 0.465, 0.0) * rz(-0.03), |k| { let n = 8; let r = |i: usize| 0.262 * (1.0 - (i as f32 / n as f32).powf(2.6)).max(0.0).sqrt() + 0.012; if far { k.lathe(Vec3::ZERO, &[(0.27, 0.0), (0.25, 0.24), (0.13, 0.42), (0.0, 0.47)], 14, HAY); return } let mut p = vec![]; for i in 0..n { let (y, q) = (i as f32 * 0.056, r(i)); let st: &[f32] = if k.hi() { &[0.0, 0.33, 0.67] } else { &[0.0, 0.5] }; for f in st { p.push((q + (r(i + 1) - q) * f + 0.017 * (f * PI).sin(), y + 0.056 * f)) } } p.push((0.03, 0.455)); p.push((0.0, 0.46)); k.lathe(Vec3::ZERO, &p, 20, HAY.k(0.95)); k.b(vec3(0.0, 0.035, -0.262), vec3(0.085, 0.055, 0.04), 0.01, DARK.k(0.6)); k.rod(vec3(0.0, 0.45, 0.0), vec3(0.012, 0.52, 0.0), 0.02, 7, TIMBER); k.sc(Vec3::ZERO, 0.235, 0.38) });
    k.sc(Vec3::ZERO, 0.26, 0.455);
}

// ---------------------------------------------------------------- log pile, washing line, field gate, finger post
fn log_pile(k: &mut K) {
    let far = k.lod == 2; let lz = 0.92; if far { let p = [vec2(-0.98, 0.0), vec2(0.98, 0.0), vec2(0.96, 0.66), vec2(-0.96, 0.78)]; k.ex(&p, lz, 0.0, Mat4::IDENTITY, s(Mat::Bark, 0xB08A62)) }
    let rows = [(0.118, 8, 0.0), (0.322, 7, 0.0), (0.526, 8, 0.004), (0.728, 5, -0.22f32)]; let mut id = 0; if !far { for (y, n, dx) in rows { for i in 0..n { id += 1; let q = |s: i32| hash2(id, s, 41); let r = 0.104 + 0.014 * q(1); let c = vec3((i as f32 - (n - 1) as f32 * 0.5) * 0.236 + dx, y + (r - 0.11), (q(2) - 0.5) * 0.10); let l = lz * (0.93 + 0.1 * q(3)); let split = q(4) > 0.7;
        k.at(Mat4::from_translation(c) * rz(q(5) * TAU) * rx(PI * 0.5), |k| { if split { let poly: Vec<Vec2> = (0..=6).map(|j| { let a = j as f32 / 6.0 * PI; vec2(a.cos() * r * 1.05, a.sin() * r * 1.05 - r * 0.4) }).collect(); k.ex(&poly, l, 0.0, rx(PI * 0.5), TIMBER.k(0.95 + 0.15 * q(6))) } else { k.at(t(0.0, -l * 0.5, 0.0), |k| { k.lathe(Vec3::ZERO, &[(r, 0.0), (r * 0.985, l)], 11, s(Mat::Bark, 0x8F7050).k(0.9 + 0.25 * q(6))); for (y, f) in [(l, 1.0), (0.0, -1.0f32)] { let m = face(grid(&lin(0.0, TAU, if k.hi() { 11 } else { 6 }), &[0.0, 0.55, 1.0], 60.0, |a, s| vec3(a.cos() * s * r, y + f * 0.004 * (1.0 - s), a.sin() * s * r)), |_| Vec3::Y * f); k.put(m, TIMBER.k(1.08 + 0.15 * q(7))) } }) } }) } }
        for x in [-1.0, 1.0f32] { for z in [-0.30, 0.30] { k.beam(vec3(x, 0.0, z), vec3(x * 1.045, 0.98, z), 0.07, 0.07, 0.009, TIMBER_D) } }
        // a wedge and a mallet left on top
        k.at(t(0.42, 0.70, -0.1) * ry(0.5), |k| { k.rod(vec3(-0.02, 0.0, 0.0), vec3(0.36, 0.02, 0.0), 0.017, 8, TIMBER); k.b(vec3(0.38, 0.03, 0.0), vec3(0.12, 0.12, 0.2), 0.016, TIMBER_D) }); k.beam(vec3(0.62, 0.66, -0.28), vec3(0.78, 0.67, -0.32), 0.05, 0.04, 0.0, AMBER) }
    k.sb(vec3(0.0, 0.31, 0.0), vec3(1.86, 0.62, 0.84)); k.sb(vec3(-0.2, 0.70, 0.0), vec3(1.10, 0.2, 0.80));
}
/// Cloth hung over a line: `w` wide, `h` deep, pushed out by the wind toward +X's right side (-Z).
fn hung(k: &mut K, line: impl Fn(f32) -> Vec3, x0: f32, x1: f32, h: f32, seed: f32, p: S) {
    let (nu, nv) = [(9, 6), (5, 3), (1, 1)][k.lod as usize]; let m = grid(&lin(x0, x1, nu), &lin(0.0, 1.0, nv), 60.0, |x, v| line(x) + vec3(0.03 * v * v, -h * v * (1.0 - 0.05 * v), -v * v * h * (0.24 + 0.05 * (x * 9.0 + seed).sin()) + 0.018 * v * (x * 21.0 + seed).sin())); k.put(two_sided(m), p)
}
fn washing_line(k: &mut K) {
    let far = k.lod == 2; let hx = 2.3; for sg in [1.0, -1.0f32] { k.at(t(hx * sg, 0.0, 0.0) * rz(-0.03 * sg), |k| { if far { k.rod(Vec3::ZERO, vec3(0.0, 2.05, 0.0), 0.05, 8, TIMBER_G) } else { k.beam(Vec3::ZERO, vec3(0.0, 2.05, 0.0), 0.10, 0.10, 0.01, TIMBER_G); k.b(vec3(0.0, 1.96, 0.0), vec3(0.08, 0.08, 0.95), 0.009, TIMBER_D); for z in [-0.2, 0.2f32] { k.beam(vec3(0.0, 1.66, z * 0.2), vec3(0.0, 1.93, z * 1.5), 0.045, 0.045, 0.005, TIMBER_D) } k.c(vec3(0.0, -0.01, 0.0), 0.13, 0.10, 0.07, 9, 0.01, ROCK) } }) }
    let ln = |z: f32, sag: f32| move |x: f32| vec3(x, 1.985 - sag * (1.0 - (x / 2.24).powi(2)), z); let (a, b) = (ln(-0.36, 0.16), ln(0.36, 0.10)); if !far { for f in [&a as &dyn Fn(f32) -> Vec3, &b] { let p: Vec<Vec3> = lin(-2.24, 2.24, if k.hi() { 14 } else { 6 }).into_iter().map(f).collect(); k.tube(&p, &[0.0075], 5, s(Mat::Fabric, 0xEDE3CB)) } }
    let (w, blue, red, gold) = (s(Mat::Fabric, 0xF1E9D8), s(Mat::Fabric, 0x5B7FA6), CORAL.mat(Mat::Fabric), s(Mat::Fabric, 0xD9A84A));
    hung(k, b, -1.75, 0.05, 1.18, 0.4, w); hung(k, b, 0.35, 1.0, 0.78, 2.1, CLOTH); hung(k, a, -1.9, -1.35, 0.62, 1.0, gold);
    // work shirt with sleeves, socks, a striped towel
    hung(k, a, -0.95, -0.35, 0.72, 3.0, CLOTH); if !far { hung(k, a, -1.13, -0.96, 0.42, 3.3, CLOTH.k(0.92)); hung(k, a, -0.34, -0.17, 0.44, 3.9, CLOTH.k(0.92)); for (i, x) in [0.25, 0.40, 0.62, 0.77].into_iter().enumerate() { hung(k, a, x, x + 0.095, 0.27, x * 7.0, if i < 2 { red } else { blue }) } hung(k, a, 1.10, 1.62, 0.80, 5.0, blue); hung(k, |x| a(x) + vec3(0.004, -0.19, -0.022), 1.10, 1.62, 0.10, 5.0, w) } else { hung(k, a, 1.10, 1.62, 0.80, 5.0, blue) }
    if k.hi() { for (f, xs) in [(&a as &dyn Fn(f32) -> Vec3, &[-1.86, -1.39, -0.91, -0.39, 0.297, 0.447, 0.667, 0.817, 1.14, 1.58][..]), (&b, &[-1.7, -0.85, 0.0, 0.39, 0.96][..])] { for x in xs { k.b(f(*x) + Vec3::Y * 0.004, vec3(0.018, 0.075, 0.022), 0.0, TIMBER) } } }
    // basket under the line
    if !far { k.at(t(-0.5, 0.0, 0.0) * ry(0.3), |k| { k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.20, 0.0), (0.26, 0.24), (0.275, 0.25), (0.265, 0.265), (0.245, 0.24), (0.235, 0.17), (0.0, 0.17)], 16, HAY.k(0.8)); k.rb(vec3(0.03, 0.21, 0.0), vec3(0.34, 0.13, 0.28), 0.05, 2, w.k(0.97)); k.rb(vec3(-0.07, 0.25, 0.04), vec3(0.2, 0.09, 0.2), 0.04, 2, gold) }) }
    for sg in [1.0, -1.0] { k.sb(vec3(2.33 * sg, 1.0, 0.0), vec3(0.09, 2.0, 0.09)) } if !far { k.sb(vec3(-0.5, 0.13, 0.0), vec3(0.36, 0.25, 0.36)) }
}
/// Five-bar gate, 3.2 m between posts; `swing` opens it round the left post (-X), away from the front.
fn gate(k: &mut K, swing: f32, hw: f32) {
    let far = k.lod == 2; for (x, h) in [(-hw, 1.46), (hw, 1.38f32)] { k.at(t(x, 0.0, 0.0) * rz(0.024 * x.signum()), |k| { k.beam(vec3(0.0, -0.02, 0.0), vec3(0.0, h, 0.0), 0.19, 0.19, 0.018, TIMBER_G); if !far { k.b(vec3(0.0, h - 0.10, 0.0), vec3(0.20, 0.11, 0.20), 0.016, CREAM_B); for q in 0..4 { k.at(ry(q as f32 * PI * 0.5 + 0.3), |k| k.br(vec3(0.0, 0.03, -0.15), vec3(0.17, 0.09, 0.10), 0.02, Quat::from_rotation_z(0.1), ROCK.k(0.85))) } } k.sb(vec3(0.0, h * 0.5, 0.0), vec3(0.17, h, 0.17)) }) }
    k.at(t(0.12 - hw, 0.0, 0.0) * ry(swing) * rz(-0.012), |k| {
        let l = hw * 2.0 - 0.28; k.beam(vec3(0.05, 0.14, 0.0), vec3(0.05, 1.30, 0.0), 0.09, 0.075, 0.009, BOARD); k.beam(vec3(l - 0.05, 0.14, 0.0), vec3(l - 0.05, 1.18, 0.0), 0.08, 0.07, 0.009, BOARD); for (i, y) in [0.20, 0.40, 0.62, 0.86, 1.13].into_iter().enumerate() { if far && i % 2 == 1 { continue } k.beam(vec3(0.03, y, -0.004), vec3(l - 0.03, y + 0.004, -0.004), if i == 4 { 0.09 } else { 0.032 }, if i == 4 { 0.10 } else { 0.095 }, 0.007, if i == 2 { TIMBER } else { BOARD.k(0.95 + 0.012 * i as f32) }) }
        k.beam(vec3(0.10, 0.20, 0.036), vec3(l * 0.55, 1.12, 0.036), 0.028, 0.085, 0.006, BOARD.k(0.93)); if !far { k.beam(vec3(l * 0.55, 0.18, 0.036), vec3(l * 0.55, 1.16, 0.036), 0.028, 0.08, 0.006, BOARD.k(0.95)); for y in [0.30, 1.13] { k.b(vec3(0.16, y, -0.026), vec3(0.42, 0.045, 0.010), 0.002, IRON); k.rod(vec3(-0.03, y - 0.05, 0.0), vec3(-0.03, y + 0.05, 0.0), 0.02, 8, IRON); for x in [0.05, 0.30] { k.bolt(vec3(x, y, -0.031), -Vec3::Z, 0.013, STEEL) } } k.pipe(&[vec3(l - 0.08, 0.98, -0.04), vec3(l + 0.06, 0.98, -0.045), vec3(l + 0.06, 0.93, -0.045)], 0.02, 0.011, 6, STEEL);
            k.at(t(l * 0.55 + 0.42, 0.73, -0.028), |k| { k.board(Vec3::ZERO, 0.34, 0.24, 0.014, CREAM, Some(INK)); k.mark(vec3(0.0, 0.0, -0.009), 0.12, 0.005, CORAL) }) }
        k.sb(vec3(l * 0.5, 0.67, 0.0), vec3(l - 0.06, 1.0, 0.05))
    })
}
fn field_gate(k: &mut K) { gate(k, 0.0, 1.72) }
fn field_gate_open(k: &mut K) { gate(k, -1.15, 1.72) }
/// Fills a whole 5 m fence panel, post to post.
fn field_gate_wide(k: &mut K) { gate(k, 0.0, 2.385) }
fn field_gate_wide_open(k: &mut K) { gate(k, -1.15, 2.385) }
/// Three arms at different heights and directions, each with a picture of what lies that way: grain, fish, lamp.
fn finger_post(k: &mut K) {
    let far = k.lod == 2; let v = |p: &[(f32, f32)]| p.iter().map(|q| vec2(q.0, q.1)).collect::<Vec<_>>(); k.at(rz(0.03), |k| {
        if far { k.rod(Vec3::ZERO, vec3(0.0, 2.62, 0.0), 0.075, 8, CREAM) } else { k.bands(Vec3::ZERO, vec3(0.0, 1.35, 0.0), 0.068, 12); k.rod(vec3(0.0, 1.33, 0.0), vec3(0.0, 2.60, 0.0), 0.062, 12, TIMBER_G); k.cone(vec3(0.0, 2.58, 0.0), vec3(0.0, 2.73, 0.0), 0.095, 0.012, 12, INK); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.br(vec3(a.sin() * 0.15, 0.04, a.cos() * 0.15), vec3(0.16, 0.11, 0.12), 0.024, Quat::from_rotation_y(a), ROCK.k(0.82 + 0.05 * (i % 3) as f32)) } }
        for (i, (y, a, l, p)) in [(2.34, 0.10, 0.98, BOARD), (2.02, 2.75, 0.90, CREAM_B), (1.72, 1.75, 0.80, BOARD.k(0.95f32))].into_iter().enumerate() { k.at(t(0.0, y, 0.0) * ry(a) * rz(0.02 * (i as f32 - 1.0)), |k| {
            let poly = v(&[(-0.16, -0.12), (l - 0.16, -0.12), (l, 0.0), (l - 0.10, 0.12), (-0.16, 0.12)]); k.ex(&poly, 0.045, 0.008, t(0.0, 0.0, -0.085), p); if far { return } for x in [-0.09, 0.03] { k.bolt(vec3(x, 0.0, -0.109), -Vec3::Z, 0.016, STEEL) }
            for f in [0.0f32, PI] { let z = -0.085 - if f == 0.0 { 0.024 } else { -0.024 }; k.at(t(0.36, 0.0, z) * ry(PI + f), |k| { let id = Mat4::IDENTITY; match i { // pictures, raised, readable from both sides
                0 => { k.line(&v(&[(0.0, -0.085), (0.0, 0.085)]), 0.014, 0.005, id, INK); for j in 0..3 { let y = -0.02 + j as f32 * 0.035; for s in [1.0, -1.0f32] { k.line(&v(&[(0.0, y), (0.045 * s, y + 0.03)]), 0.018, 0.005, id, AMBER) } } }
                1 => { let e: Vec<Vec2> = (0..12).map(|j| { let a = j as f32 / 12.0 * TAU; vec2(a.cos() * 0.085, a.sin() * 0.045) }).collect(); k.ex(&e, 0.008, 0.0, t(0.0, 0.0, 0.002), TEAL); k.ex(&v(&[(-0.075, 0.0), (-0.135, -0.05), (-0.135, 0.05)]), 0.008, 0.0, t(0.0, 0.0, 0.002), TEAL); k.ex(&circle(0.009, 7), 0.004, 0.0, t(0.045, 0.012, 0.008), CREAM) }
                _ => { k.ex(&v(&[(-0.032, -0.06), (0.032, -0.06), (0.048, 0.03), (-0.048, 0.03)]), 0.008, 0.0, t(0.0, 0.0, 0.002), AMBER); k.ex(&v(&[(-0.066, 0.03), (0.066, 0.03), (0.02, 0.075), (-0.02, 0.075)]), 0.008, 0.0, t(0.0, 0.0, 0.002), INK); k.line(&v(&[(-0.045, -0.072), (0.045, -0.072)]), 0.02, 0.005, id, INK) } } }) }
            if k.hi() { k.line(&v(&[(-0.55, 0.045), (-0.60, 0.0), (-0.55, -0.045)]), 0.02, 0.005, t(0.0, 0.0, -0.1085) * ry(PI), CORAL) }
            k.sb(vec3(l * 0.42, 0.0, -0.085), vec3(l * 0.9, 0.2, 0.04)) }) }
        k.sb(vec3(0.0, 1.3, 0.0), vec3(0.10, 2.6, 0.10))
    })
}

/// Plate of broken road surface: straight fracture edges with small chips, tar over a paler stony layer. `out` runs once around the plate.
/// It lies tilted by `tilt` radians toward `low`, whose edge ends up under the ground, so the thickness shows on the other side only.
fn plate(k: &mut K, out: &[Vec2], h: f32, low: Vec2, tilt: f32, seed: i32) {
    let j = |i: usize, a: u32| hash2(i as i32, seed, a) * 2.0 - 1.0; let low = low.normalize_or(Vec2::X); let mid = out.iter().copied().sum::<Vec2>() / out.len() as f32;
    let mut poly: Vec<Vec2> = vec![]; for i in 0..out.len() { let (a, b) = (out[i], out[(i + 1) % out.len()]); poly.push(a); let l = (b - a).length(); if k.lod == 0 && l > 0.22 { let nn = (b - a).perp() / l; for (q, u) in [0.31f32, 0.68].into_iter().enumerate() { poly.push(a.lerp(b, u + 0.08 * j(i * 2 + q, 1)) + nn * 0.016 * j(i * 2 + q, 2)) } } }
    let n = poly.len(); let reach = poly.iter().map(|p| (*p - mid).dot(low)).fold(0.0, f32::max); let sl = tilt.tan();
    // height of the tar: 1.5 cm under the ground at the lowest corner, rising away from it
    let top = |p: Vec2| -0.015 + (reach - (p - mid).dot(low)) * sl;
    let ring = |grow: f32, down: f32, amt: f32, a: u32| -> Vec<Vec3> { (0..n).map(|i| { let d = (poly[i] - mid).normalize_or(Vec2::X); let p = poly[i] + d * (grow + amt * j(i, a)); vec3(p.x, top(p) - down + 0.3 * amt * j(i, a + 1), p.y) }).collect() };
    let band = |a: &[Vec3], b: &[Vec3]| { let mut m = MeshData::new(); for i in 0..n { let q = (i + 1) % n; let e = poly[q] - poly[i]; let o2 = { let p = e.perp(); if p.dot((poly[i] + poly[q]) * 0.5 - mid) < 0.0 { -p } else { p } }.normalize_or(Vec2::X); let want = vec3(o2.x, 0.25, o2.y);
        for mut t in [[a[i], a[q], b[q]], [a[i], b[q], b[i]]] { let mut nn = (t[1] - t[0]).cross(t[2] - t[0]); if nn.length() < 1e-7 { continue } if nn.dot(want) < 0.0 { t.swap(1, 2); nn = -nn } let o = m.verts.len() as u32; for p in t { m.verts.push(Vertex::new(p, nn.normalize(), Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2]) } } m.uv_box() };
    let cap = |a: &[Vec3], up: f32| { let mut m = MeshData::new(); m.verts.push(Vertex::new(a.iter().copied().sum::<Vec3>() / n as f32, Vec3::Y * up, Vec2::ZERO)); for p in a { m.verts.push(Vertex::new(*p, Vec3::Y * up, Vec2::ZERO)) } for i in 0..n as u32 { m.idx.extend([0, i + 1, (i + 1) % n as u32 + 1]) } face(m, |_| Vec3::Y * up).uv_box() };
    // the road is the same tar times (1.10, 1.00, 0.84) linear (pal_world terrain.rs, "roads and yards"); vertex colour ends at white, so this is that hue, 9 % darker
    let (tar, side, bed) = (s(Mat::Asphalt, 0xFFF4E2), s(Mat::Asphalt, 0xA8A095), s(Mat::Gravel, 0xE4D8C6));
    if k.lod > 0 { let (t, b) = (ring(0.0, 0.0, 0.0, 9), ring(0.012, h, 0.0, 9)); k.put(cap(&t, 1.0), tar); k.put(band(&b, &t), side); k.put(cap(&b, -1.0), side); return }
    let (t0, t1, t2, b) = (ring(-0.008, 0.0, 0.004, 9), ring(0.0, 0.009, 0.003, 12), ring(0.004, h * 0.56, 0.007, 15), ring(0.014, h, 0.014, 18));
    k.put(cap(&t0, 1.0), tar); k.put(band(&t1, &t0), side.k(1.18)); k.put(band(&t2, &t1), side); k.put(band(&b, &t2), bed); k.put(cap(&b, -1.0), bed);
    // rubble only where the plate stands proud: grit against the broken face, a few stones and crumbs of tar
    let hi: Vec<usize> = (0..n).filter(|i| top(poly[*i]) > h * 0.55).collect();
    for (c, i) in hi.iter().copied().enumerate() { if c > 8 { break } let d = (poly[i] - mid).normalize_or(Vec2::X); let e = poly[i] + d * (0.035 + 0.07 * hash2(i as i32, seed, 30)) + d.perp() * 0.06 * j(i, 31); let z = 0.013 + 0.022 * hash2(i as i32, seed, 32).powi(2); let st = if c % 3 == 1 { side } else { s(Mat::Rock, [0xCFC1AC, 0xB7ACA2, 0xDCD0BC][i % 3]) };
        k.br(vec3(e.x, z * 0.45, e.y), vec3(z * 1.5, z, z * 1.1), 0.0, Quat::from_euler(EulerRot::XYZ, 0.5 * j(i, 33), 3.0 * j(i, 34), 0.5 * j(i, 35)), st) }
}
/// Three sizes that come out of the same break; the lowest corner lies under y = 0, the raised edge ends 9 to 13 cm above it. Turn them freely, the tilt is part of the mesh.
/// Collider: one flat box that feet and wheels simply step over.
fn asphalt_slab_a(k: &mut K) {
    // both halves share the crack: what is missing on one side is there on the other
    let crack = [vec2(0.02, -0.56), vec2(0.13, -0.17), vec2(0.03, 0.12), vec2(0.17, 0.50)];
    let mut l = vec![vec2(-0.02, 0.0) + crack[3], vec2(-0.02, 0.0) + crack[2], vec2(-0.02, 0.0) + crack[1], vec2(-0.02, 0.0) + crack[0]]; l.extend([vec2(-0.55, -0.47), vec2(-0.80, 0.06), vec2(-0.58, 0.44)]); plate(k, &l, 0.105, vec2(-0.9, 0.35), 0.125, 11);
    let mut r: Vec<Vec2> = crack.iter().map(|p| *p + vec2(0.065, 0.0)).collect(); r.extend([vec2(0.62, 0.42), vec2(0.80, -0.12), vec2(0.52, -0.52)]); plate(k, &r, 0.105, vec2(-0.55, -0.85), 0.10, 12);
    k.sb(vec3(0.0, 0.03, 0.0), vec3(1.3, 0.08, 0.8))
}
fn asphalt_slab_b(k: &mut K) { plate(k, &[vec2(-0.50, -0.18), vec2(-0.05, -0.41), vec2(0.49, -0.24), vec2(0.36, 0.34), vec2(-0.30, 0.38)], 0.095, vec2(0.8, 0.6), 0.135, 23); k.sb(vec3(0.0, 0.03, 0.0), vec3(0.76, 0.08, 0.56)) }
fn asphalt_slab_c(k: &mut K) { plate(k, &[vec2(-0.31, 0.16), vec2(-0.10, -0.24), vec2(0.30, -0.12), vec2(0.12, 0.22)], 0.08, vec2(-0.5, 0.85), 0.17, 37) }

#[cfg(test)]
mod tests { use super::*;
    /// The renderer culls back faces, so every visible face must be a front face; things stand on the ground and stay in budget.
    #[test] fn stands_and_faces_outward() { let mut bad = vec![];
        for q in PROPS { let (l, sh) = super::super::build(q); if sh.is_empty() && q.name != "asphalt_slab_c" { bad.push(format!("{} has no collider", q.name)) } let (a, b) = l[0].0.bounds(); println!("{} {:?} {:?} tris {:?}", q.name, a, b, l.iter().map(|x| x.0.tris()).collect::<Vec<_>>());
            if a.y < (if q.name.starts_with("asphalt") { -0.17 } else { -0.03 }) || a.y > 0.012 { bad.push(format!("{} lowest point {}", q.name, a.y)) } if l[0].0.tris() > 6000 || l.last().is_some_and(|x| x.0.tris() > 130) { bad.push(format!("{} over budget", q.name)) }
            for (lod, (m, _)) in l.iter().enumerate() { let turned = m.idx.chunks(3).filter(|c| { let q = [0, 1, 2].map(|i| &m.verts[c[i] as usize]); let n = (q[1].p() - q[0].p()).cross(q[2].p() - q[0].p()); n.length() > 1e-9 && n.dot(q[0].n() + q[1].n() + q[2].n()) < 0.0 }).count(); if turned * 100 > m.tris() { bad.push(format!("{} lod{lod}: normals of {turned} triangles point the wrong way", q.name)) } let bvh = TriBvh::new(m); let key = |t: usize| { let mut a = [0, 1, 2].map(|j| (m.verts[m.idx[t * 3 + j] as usize].p() * 1e4).round().as_ivec3().to_array()); a.sort(); a }; let mut twice = std::collections::HashMap::new(); for t in 0..m.tris() { *twice.entry(key(t)).or_insert(0) += 1 } /* cloth and tin are two sheets back to back */ let mut g = Rng::new(3); let (mut hit, mut wrong) = (0, 0); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5;
                for _ in 0..4000 { let d = vec3(g.range(-1.0, 1.0), g.range(-1.0, 0.15), g.range(-1.0, 1.0)).normalize_or(-Vec3::Y); let p = c + vec3(g.range(-0.5, 0.5), g.range(-0.4, 0.4), g.range(-0.5, 0.5)) * r; if let Some((_, t)) = bvh.hit_tri(p - d * r * 3.0, d, r * 9.0) { hit += 1; let w = [0, 1, 2].map(|j| m.verts[m.idx[t as usize * 3 + j] as usize].p()); if (w[1] - w[0]).cross(w[2] - w[0]).dot(d) > 0.0 && twice[&key(t as usize)] < 2 { wrong += 1 } } }
                if wrong * 60 > hit { bad.push(format!("{} lod{lod}: {wrong} of {hit} rays meet a back face", q.name)) } } }
        assert!(bad.is_empty(), "{}", bad.join("\n")) }
}
