//! Port, farm and camp props: containers, docks, bridge, crates, bales, tent, dish, panels.
//! dock and bridge_segment have their walking surface at exactly y = 0 and tile at 5 m / 10 m.
use super::street::*;
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const HAY: S = s(Mat::Hay, 0xFFF6E0);
const CANVAS: S = s(Mat::Fabric, 0xF3EEE2).tint();
const DECK: S = s(Mat::WoodRough, 0xAE9374);
const BEAM: S = s(Mat::WoodRough, 0x80654D);

// ---------- crates, pallets, barrels ----------
/// Boards of a crate: fresh ones, ones left out in the rain, and a mixed lot with two painted ones.
const CRATE_WOOD: [S; 9] = [s(Mat::WoodRough, 0xC79A64), s(Mat::WoodRough, 0xB58D62), s(Mat::WoodRough, 0xCFA878), s(Mat::WoodRough, 0x9A8E7C), s(Mat::WoodRough, 0xB3A286), s(Mat::WoodRough, 0x8E7F6A),
    s(Mat::WoodPainted, 0x5F938C), s(Mat::WoodRough, 0xC09A6E), s(Mat::WoodPainted, 0xC9B98F)];
/// Slatted crate standing on y = 0. `v` picks boards and their mix; v > 0 is the lighter build used in stacks.
fn crate_at(k: &mut K, sz: f32, v: i32, stencil: &str) {
    let lite = v > 0;
    let h = sz * 0.5; let base = CRATE_WOOD[v as usize % 9]; let fr = base.k(0.84); let e = 0.105 * sz;
    if k.lod == 2 { k.b(vec3(0.0, h, 0.0), Vec3::splat(sz), 0.0, base.k(0.96)); for f in [1.0f32, -1.0] { k.at(ry(f * PI * 0.5), |k| { let q = h - e; k.beam(vec3(-q, e, -h - 0.004), vec3(q, sz - e, -h - 0.004), 0.012, e, 0.0, fr) }) } return }
    k.b(vec3(0.0, h, 0.0), Vec3::splat(sz - 0.094), 0.0, fr.k(0.5));
    // four sides: boards behind a frame, one diagonal brace
    let n = if k.hi() { 4 } else if lite { 1 } else { 2 }; let q0 = e + 0.004; for f in 0..4 { k.at(ry(f as f32 * PI * 0.5), |k| { let z = -h + 0.035; let w = (sz - 2.0 * q0) / n as f32;
        for i in 0..n { let id = v * 50 + f * 8 + i; let x = -h + q0 + (i as f32 + 0.5) * w; let c = if h2(id, 1) > 0.8 { TIMBER_G } else { base.k(1.0 + j2(id, 2) * 0.07) }; brd(k, vec3(x, q0, z), vec3(x, sz - q0, z), -Vec3::Z, w - if n > 1 { 0.012 } else { 0.0 }, 0.026, if lite { 0.0 } else { 0.007 }, 0.0, c) }
        let fw = if f % 2 == 0 { h } else { h - e * 0.36 }; for y in [e * 0.5, sz - e * 0.5] { brd(k, vec3(-fw, y, -h + 0.012), vec3(fw, y, -h + 0.012), -Vec3::Z, e, 0.034, 0.01, 0.0, fr.k(1.0 + j2(f + v, 5) * 0.06)) }
        for x in [-h + e * 0.5, h - e * 0.5] { brd(k, vec3(x, e, -h + 0.013), vec3(x, sz - e, -h + 0.013), -Vec3::Z, e, 0.032, 0.01, 0.0, fr) }
        if f % 2 == 1 { let q = h - e; brd(k, vec3(-q * 0.93, e, -h + 0.018), vec3(q * 0.93, sz - e, -h + 0.018), -Vec3::Z, e * 0.9, 0.028, 0.008, 0.0, fr.k(1.08)) }
        if k.hi() && !lite { for (x, y) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] { k.bolt(vec3(x * (h - e * 0.5), e * 0.5 + y * (sz - e), -h - 0.004), -Vec3::Z, 0.013, DARK) } }
    }) }
    // lid boards; the front right one is cut back at 45 degrees
    let m = if k.lod == 1 && lite { 3 } else { 5 }; let w = sz / m as f32; for i in 0..m { let x = -h + (i as f32 + 0.5) * w; let id = v * 9 + i; let c = base.k(1.05 + j2(id, 8) * 0.07); if i == 0 && k.hi() { let o = [vec2(-w * 0.5, -h + w), vec2(w * 0.5 - 0.01, -h), vec2(w * 0.5 - 0.01, h), vec2(-w * 0.5, h)]; k.put(slab(&o, 0.03, 0.007, false).rx(PI * 0.5).at(vec3(x, sz + 0.004, 0.0)), c) } else { brd(k, vec3(x, sz + 0.004, -h), vec3(x, sz + 0.004, h), Vec3::Y, w - 0.012, 0.03, 0.008, 0.0, c) } }
    if k.hi() && !lite { for z in [-h * 0.62, h * 0.62] { brd(k, vec3(-h * 0.96, sz + 0.026, z), vec3(h * 0.96, sz + 0.026, z), Vec3::Y, e * 0.85, 0.022, 0.006, 0.0, fr) } }
    k.mark(vec3(0.0, sz * 0.62, -h + 0.022), sz * 0.25, 0.005, INK_W); k.text(vec3(0.0, sz * 0.3, -h + 0.021), stencil, sz * 0.14, 0.004, INK_W); if k.hi() || !lite { k.at(ry(PI), |k| k.text(vec3(0.0, sz * 0.5, -h + 0.021), stencil, sz * 0.15, 0.004, INK_W)) }
}
fn crate_wood(k: &mut K) { k.jit = 0.04; crate_at(k, 1.0, 0, "S 204"); k.sb(vec3(0.0, 0.51, 0.0), vec3(1.0, 1.02, 1.0)) }
/// Three crates, two below and one on top. Every `look` has the same boxes and colliders, other stencils, boards and things lying on them.
fn stack(k: &mut K, look: i32, stencils: [&str; 3]) {
    k.jit = 0.04; for (i, (x, y, z, a, sz)) in [(-0.55f32, 0.0f32, 0.0f32, 0.04f32, 1.0f32), (0.56, 0.0, 0.05, -0.07, 1.0), (-0.12, 1.035, 0.0, 0.17, 0.95)].into_iter().enumerate() { let quarter = if look == 0 { 0.0 } else { ((i as i32 + look) % 4) as f32 * PI * 0.5 };
        k.at(t(x, y, z) * ry(a), |k| { k.at(ry(quarter), |k| { crate_at(k, sz, look * 3 + i as i32 + if look == 0 { 1 } else { 0 }, stencils[i]); if look == 1 && k.lod < 2 { for x in [-0.365f32, 0.365] { k.b(vec3(x * sz, sz * 0.5 + 0.004, 0.0), vec3(0.045, sz + 0.036, sz + 0.012), 0.0, DARK) } } }); k.sb(vec3(0.0, sz * 0.5 + 0.015, 0.0), vec3(sz, sz + 0.03, sz)) }) }
    if !k.hi() { return } let on = vec3(0.74, 1.02, 0.10);
    match look { 0 => { let m = rough(vec3(0.42, 0.2, 0.3), 0.06, 0.03, 9); k.put(m.at(on + Vec3::Y * 0.10), s(Mat::Fabric, 0xCDB88C)) }
        1 => for (y, r) in [(0.03f32, 0.17f32), (0.085, 0.155), (0.135, 0.165)] { k.ring(on + Vec3::Y * y, r, 0.030, 12, ROPE) },
        _ => { let m = rough(vec3(0.46, 0.055, 0.40), 0.02, 0.012, 21); k.put(m.at(on + Vec3::Y * 0.03), CORAL); let m = rough(vec3(0.42, 0.045, 0.37), 0.02, 0.012, 22); k.put(m.ry(0.12).at(on + Vec3::Y * 0.08), CORAL.k(0.9)) } }
}
fn crate_stack(k: &mut K) { stack(k, 0, ["K 20", "S 07", "K 26"]) }
fn crate_stack_b(k: &mut K) { stack(k, 1, ["M 11", "T 34", "M 12"]) }
fn crate_stack_c(k: &mut K) { stack(k, 2, ["B 52", "R 08", "H 63"]) }
pub(crate) fn pallet(k: &mut K) {
    k.jit = 0.09; let n = if k.lod == 2 { 3 } else { 7 }; let w = 1.0 / n as f32; for i in 0..n { let z = -0.5 + (i as f32 + 0.5) * w; let c = if i == 2 && n > 3 { s(Mat::WoodRough, 0xD9B684) } else { TIMBER_G }; let a = j2(i, 3) * 0.008; brd(k, vec3(-0.6, 0.139, z + a), vec3(0.6 - if i == 5 { 0.05 } else { 0.0 }, 0.139, z - a), Vec3::Y, w - 0.03, 0.022, 0.006, 0.0, c) }
    for x in [-0.54f32, 0.0, 0.54] { for z in [-0.44f32, 0.0, 0.44] { if k.lod < 2 { k.b(vec3(x, 0.075, z), vec3(0.1, 0.072, 0.12), 0.008, TIMBER.k(0.9)) } } brd(k, vec3(x, 0.119, -0.5), vec3(x, 0.119, 0.5), Vec3::Y, 0.1, 0.018, 0.0, 0.0, TIMBER_G.k(0.92)); if k.lod < 2 { k.b(vec3(x, 0.028, 0.0), vec3(0.1, 0.022, 1.0), 0.005, TIMBER_G.k(0.85)) } }
    if k.lod == 2 { k.b(vec3(0.0, 0.07, 0.0), vec3(1.1, 0.08, 0.9), 0.0, TIMBER_D.k(0.7)) } if k.hi() { let m = slab(&clipped(0.1, 0.06, 0.018), 0.004, 0.0, false); k.put(m.at(vec3(0.0, 0.076, -0.502)), CORAL) }
    k.sb(vec3(0.0, 0.075, 0.0), vec3(1.2, 0.15, 1.0));
}
fn barrel(k: &mut K) {
    let lo = k.lod == 2; let (r, sg) = (0.29f32, 18); // the whole drum is one ranging band: coral 3, cream 1, ink 1
    if lo { for (a, b, c) in [(0.0f32, 0.55f32, CORAL), (0.55, 0.73, CREAM), (0.73, 0.9, INK)] { k.c(vec3(0.0, a, 0.0), r + 0.005, r + 0.005, b - a, 18, 0.0, c) } }
    else { let hoop = |y: f32| [(r, y - 0.035), (r + 0.016, y - 0.012), (r + 0.016, y + 0.012), (r, y + 0.035)]; let mut a = vec![(r - 0.012, 0.0), (r + 0.012, 0.004), (r + 0.012, 0.024), (r, 0.034)]; a.extend(hoop(0.3)); a.push((r, 0.55)); k.lathe(Vec3::ZERO, &a, sg, CORAL); let mut b = vec![(r, 0.55)]; b.extend(hoop(0.6)); b.push((r, 0.73)); k.lathe(Vec3::ZERO, &b, sg, CREAM);
        k.lathe(Vec3::ZERO, &[(r, 0.73), (r, 0.862), (r + 0.012, 0.872), (r + 0.014, 0.894), (r + 0.002, 0.9), (r - 0.014, 0.893), (r - 0.016, 0.874), (0.0, 0.872)], sg, INK); k.c(vec3(0.15, 0.872, -0.06), 0.036, 0.034, 0.018, 8, 0.0, AMBER); k.c(vec3(-0.17, 0.872, 0.05), 0.022, 0.022, 0.014, 7, 0.0, GALV) }
    // stencil bent round the shell
    if k.hi() { let m = lettering("K 40", 0.15, 0.0, 1.3, false).ry(PI); let m = m.map(|v| { let a = v.pos[0] / r; let q = r + 0.004; v.pos = [a.sin() * q, v.pos[1] + 0.44, -a.cos() * q]; v.set_n(vec3(a.sin(), 0.0, -a.cos())) }); k.put(m, CREAM) }
    k.sc(Vec3::ZERO, 0.305, 0.9);
}

// ---------- hay ----------
/// `n` loose straws standing off a surface; `at` turns two random numbers and an id into a point and its outward normal. LOD0 only.
pub fn straw(k: &mut K, n: i32, seed: i32, at: impl Fn(f32, f32, i32) -> (Vec3, Vec3)) { if k.lod > 0 { return } let mut l = vec![]; let mut m = MeshData::new(); for i in 0..n { let id = seed + i; let (p, nn) = at(h2(id, 1), h2(id, 2), id); let d = (nn * 0.32 + vec3(j2(id, 3), j2(id, 4) * 0.7, j2(id, 5))).normalize(); let len = 0.05 + 0.08 * h2(id, 6); l.clear(); l.push((p - d * 0.02, p + d * len)); m.append(&wires(&l, 0.009, d.any_orthonormal_vector()).map(|v| { let q = v.n(); v.set_n(nn * 0.7 + Vec3::Y * 0.3 + q) })); } k.put(m, s(Mat::Flat, 0xE8CB7C)) }
pub const BALE: Vec3 = vec3(1.2, 0.6, 0.62);
/// One pressed bale on the ground, long side along X, without a collider. `fine` = every flake modelled, for a bale that stands alone; stacks take
/// the plain one, a third of the triangles. `seed` changes the outline.
pub fn bale(k: &mut K, fine: bool, seed: i32) {
    let sz = BALE; let j2 = |a: i32, b: i32| j2(a + seed * 500, b);
    if k.lod == 2 { k.b(vec3(0.0, 0.3, 0.0), sz, 0.0, HAY); for x in [-0.32f32, 0.32] { k.b(vec3(x, 0.3, 0.0), sz * vec3(0.0, 1.02, 1.02) + vec3(0.03, 0.0, 0.0), 0.0, CORAL_W) } return }
    // pressed flakes: separate wads of straw, each a slightly different size, pinched under two twines
    let n = if fine { 9 } else { 4 }; let base = [(-1.0f32, -0.84f32), (-0.84, -1.0), (0.0, -1.03), (0.84, -1.0), (1.0, -0.84), (1.03, 0.0), (1.0, 0.84), (0.84, 1.0), (0.0, 1.03), (-0.84, 1.0), (-1.0, 0.84), (-1.03, 0.0)];
    let ring = |x: f32, g: f32, q: i32| -> Vec<Vec3> { base.iter().enumerate().map(|(j, (a, b))| { let r = 1.0 + j2(q * 13 + j as i32, 14) * 0.022 - g; vec3(x + j2(q * 13 + j as i32, 17) * 0.008, (0.3 + b * 0.3 * r + j2(q, 11) * 0.007).max(-0.01), a * 0.31 * r + j2(q, 12) * 0.008) }).collect() };
    let mut rs = vec![ring(-0.6, 0.06, 0)]; let mut x = -0.6; for i in 0..n { let w = 1.2 / n as f32 * if n % 2 == 0 { 1.0 } else if i % 2 == 0 { 1.1 } else { 0.875 }; let q = i * 3 + 1; if fine || i == 0 { rs.push(ring(x + 0.028, 0.0, q)) } if fine || i == n - 1 { rs.push(ring(x + w - 0.028, 0.0, q + 1)) } if i < n - 1 { rs.push(ring(x + w, if fine { 0.05 } else { 0.0 }, q + 2)) } x += w } rs.push(ring(0.6, 0.06, 99));
    let mut m = MeshData::new(); for w in rs.windows(2) { let c = (w[0].iter().sum::<Vec3>() + w[1].iter().sum::<Vec3>()) / 24.0; for j in 0..12 { let h = (j + 1) % 12; let f = [w[0][j], w[0][h], w[1][h], w[1][j]]; let nn = (f[1] - f[0]).cross(f[2] - f[0]) + (f[2] - f[0]).cross(f[3] - f[0]); let o = m.verts.len() as u32; let a = nn.abs(); for p in f { m.verts.push(Vertex::new(p, Vec3::Y, if a.y > a.z { vec2(p.x, p.z) } else { vec2(p.x, -p.y) })) } if nn.dot((f[0] + f[2]) * 0.5 - c) > 0.0 { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } else { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } } }
    for (e, r) in [(-1.0f32, &rs[0]), (1.0, &rs[rs.len() - 1])] { let o = m.verts.len() as u32; m.verts.push(Vertex::new(vec3(e * 0.622, 0.3, 0.0), Vec3::X * e, Vec2::ZERO)); for p in r { m.verts.push(Vertex::new(*p, Vec3::X * e, vec2(p.z, 0.3 - p.y))) } for j in 0..12u32 { let (a, b) = (o + 1 + j, o + 1 + (j + 1) % 12); if e < 0.0 { m.idx.extend([o, a, b]) } else { m.idx.extend([o, b, a]) } } }
    let m = m.smooth_normals(62.0);
    k.put(m, HAY);
    for x in [-0.32f32, 0.32] { let (y, z) = if fine { (0.292, 0.303) } else { (0.31, 0.322) }; let p: Vec<Vec3> = [vec3(x, -y, -z), vec3(x, y, -z), vec3(x, y, z), vec3(x, -y, z), vec3(x, -y, -z)].map(|q| q + Vec3::Y * 0.3).to_vec(); k.pipe(&p, 0.05, 0.0135, 5, CORAL_W); if fine { k.ball(vec3(x, 0.6, -0.08), 0.026, 6, CORAL_W) } }
}
fn hay_bale(k: &mut K) {
    bale(k, k.hi(), 0); k.sb(vec3(0.0, 0.3, 0.0), BALE);
    straw(k, 70, 0, |a, b, id| { let s = id % 5; let q = vec3((a - 0.5) * 1.18, 0.0, 0.0); match s { 0 => (vec3(q.x, 0.6, (b - 0.5) * 0.6), Vec3::Y), 1 => (vec3(q.x, b * 0.58, -0.31), -Vec3::Z), 2 => (vec3(q.x, b * 0.58, 0.31), Vec3::Z), 3 => (vec3(0.6, a * 0.58, (b - 0.5) * 0.56), Vec3::X), _ => (vec3(-0.6, a * 0.58, (b - 0.5) * 0.56), -Vec3::X) } });
}
pub fn hay_round(k: &mut K) {
    let r = 0.7; let hx = 0.64; let sg = match k.lod { 0 => 26, 1 => 14, _ => 9 }; let at = |a: f32, q: f32, x: f32| { let sq = 1.0 - 0.05 * smoothstep(-0.6, -1.0, a.sin()); vec3(x, 0.68 + a.sin() * q * sq, a.cos() * q) }; let hi = k.hi(); let rr = move |a: f32, x: f32| r + if hi { fbm3(vec3(a.cos() * 3.0, a.sin() * 3.0, x * 4.0), 2, 3) * 0.035 } else { 0.0 } - 0.05 * (x.abs() / hx).powi(8);
    let xs: Vec<f32> = match k.lod { 0 => vec![-hx, -0.58, -0.36, -0.12, 0.12, 0.36, 0.58, hx], 1 => vec![-hx, -0.5, 0.5, hx], _ => vec![-hx, hx] }; let m = grid(&lin(0.0, TAU, sg), &xs, 60.0, |a, x| { let a = if a >= TAU - 1e-4 { 0.0 } else { a }; at(a, rr(a, x), x) }); k.put(orient(m, vec3(0.0, 0.68, 0.0)), HAY);
    // dished ends with the roll drawn as a raised spiral
    for e in [-1.0f32, 1.0] { let rs: &[f32] = if k.hi() { &[0.0, 0.22, 0.45, 0.655] } else { &[0.0, 0.655] }; let m = grid(&lin(0.0, TAU, sg), rs, 70.0, |a, q| { let a = if a >= TAU - 1e-4 { 0.0 } else { a }; let z = if q > 0.6 { rr(a, hx) } else { q }; at(a, z, e * (hx + 0.045 * (1.0 - (q / 0.655).powi(2)))) }); k.put(orient(m, Vec3::Y * 0.68), HAY.k(0.86));
        if k.lod < 2 { let n = if k.hi() { 74 } else { 30 }; let p: Vec<Vec2> = (0..=n).map(|i| { let u = i as f32 / n as f32; let a = u * TAU * 4.2; let q = 0.05 + 0.555 * u; vec2(a.cos() * q, a.sin() * q) }).collect(); let m = ribbon(&p, 0.075, 0.035, k.hi()).map(|v| v.pos[2] += 0.035 * (1.0 - (v.pos[0].powi(2) + v.pos[1].powi(2)) / 0.43)); k.put(m.ry(e * PI * 0.5).at(vec3(e * hx, 0.68, 0.0)), HAY.k(1.04)) } }
    for x in [-0.4f32, 0.0, 0.4] { let n = if k.hi() { 22 } else { 10 }; if k.lod < 2 { let p: Vec<Vec3> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; at(a, r + 0.012, x) }).collect(); k.tube(&p, &[0.013], 5, CORAL_W) } else { let m = grid(&lin(0.0, TAU, sg), &[x - 0.025, x + 0.025], 60.0, |a, x| at(if a >= TAU - 1e-4 { 0.0 } else { a }, r - 0.04, x)); k.put(orient(m, vec3(x, 0.68, 0.0)), CORAL_W) } }
    straw(k, 60, 200, |a, b, id| { let an = a * TAU; if id % 3 == 0 { let e = if id % 2 == 0 { 1.0 } else { -1.0 }; (at(an, 0.62 * b.sqrt(), e * (hx + 0.03)), vec3(e, 0.0, 0.0)) } else { let n = vec3(0.0, an.sin(), an.cos()); (at(an, 0.7, (b - 0.5) * 1.2), n) } });
    k.at(t(0.0, 0.68, 0.0), |k| { for i in 0..4 { let q = Quat::from_rotation_x(i as f32 * PI * 0.25); k.sbr(Vec3::ZERO, vec3(1.3, 1.38, 0.58), q) } });
}
/// Make winding and normals of an open, roughly star-shaped sheet point away from `c`.
pub fn orient(mut m: MeshData, c: Vec3) -> MeshData { for v in &mut m.verts { if v.n().dot(v.p() - c) < 0.0 { let n = -v.n(); v.set_n(n) } } let v = &m.verts; for t in m.idx.chunks_mut(3) { let p = [0, 1, 2].map(|i| v[t[i] as usize].p()); if (p[1] - p[0]).cross(p[2] - p[0]).dot(p[0] + p[1] + p[2] - c * 3.0) < 0.0 { t.swap(1, 2) } } m }

// ---------- containers ----------
/// Corrugated sheet in the XY plane facing -Z: width `w` (x), height `h` from y = 0, crests at z = 0, valleys at z = d. Flat between `flat` (x range).
fn corr(k: &K, w: f32, h: f32, d: f32, n: usize, flat: Option<(f32, f32)>) -> MeshData {
    let n = if k.lod == 1 { (n * 2).div_ceil(3) } else { n }; let mut xs = vec![(-w * 0.5, d)]; if k.lod < 2 { let p = w / n as f32; for i in 0..n { let x = -w * 0.5 + i as f32 * p; let mid = x + p * 0.5; if flat.is_some_and(|f| mid > f.0 && mid < f.1) { if xs.last().is_some_and(|l| l.1 > 0.0) { xs.push((x + p * 0.14, 0.0)) } continue } if xs.last().is_some_and(|l| l.1 == 0.0) { xs.push((x - p * 0.14, 0.0)); xs.push((x + p * 0.02, d)) } xs.extend([(x + p * 0.18, d), (x + p * 0.36, 0.0), (x + p * 0.82, 0.0), (x + p, d)]) } } else { xs = vec![(-w * 0.5, 0.0)]; } if xs.last().is_some_and(|l| l.0 < w * 0.5 - 1e-3) { xs.push((w * 0.5, if k.lod < 2 { 0.0 } else { 0.0 })) }
    let mut m = MeshData::new(); for i in 0..xs.len() - 1 { let (a, b) = (xs[i], xs[i + 1]); if b.0 - a.0 < 1e-4 { continue } let o = m.verts.len() as u32; let n = vec3(b.1 - a.1, 0.0, -(b.0 - a.0)).normalize(); for (q, y) in [(a, 0.0), (b, 0.0), (b, h), (a, h)] { m.verts.push(Vertex::new(vec3(q.0, y, q.1), n, vec2(q.0, -y))) } m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } m
}
const CW: f32 = 2.44; const CH: f32 = 2.6; const CL: f32 = 6.06;
/// What tells one container from the next: number, its panel (none = straight on the steel), colour of the digits, payload, and how battered it is (0 = freshly painted).
struct Lot { num: &'static str, panel: Option<S>, ink: S, load: &'static str, wear: i32 }
/// Closed ones, in the order of the mesh names `shipping_container`, `.b`, `.c`...; the world picks by place (pal_world out.rs).
const LOTS: [Lot; 8] = [Lot { num: "K 35", panel: Some(INK), ink: CREAM, load: "22 T", wear: 0 }, Lot { num: "T 12", panel: Some(CREAM), ink: INK, load: "24 T", wear: 5 }, Lot { num: "R 07", panel: None, ink: CREAM, load: "20 T", wear: 9 },
    Lot { num: "S 48", panel: Some(OXBLOOD), ink: CREAM, load: "22 T", wear: 3 }, Lot { num: "H 61", panel: Some(s(Mat::MetalPainted, 0x3A3F47)), ink: s(Mat::MetalPainted, 0xE8B23A), load: "26 T", wear: 7 },
    Lot { num: "N 26", panel: Some(CREAM), ink: OXBLOOD, load: "24 T", wear: 4 }, Lot { num: "B 54", panel: None, ink: INK, load: "20 T", wear: 6 }, Lot { num: "M 13", panel: Some(s(Mat::MetalPainted, 0x3E6B66)), ink: CREAM, load: "26 T", wear: 2 }];
const OPEN_LOTS: [Lot; 3] = [Lot { num: "K 08", panel: Some(INK), ink: CREAM, load: "", wear: 0 }, Lot { num: "T 23", panel: Some(CREAM), ink: INK, load: "", wear: 6 }, Lot { num: "M 90", panel: None, ink: CREAM, load: "", wear: 8 }];
/// Rust runs, scraped rails and a welded repair sheet: `n` marks on each long side, all on faces that are flat. Looks only, dropped at LOD2.
fn wear(k: &mut K, n: i32, seed: i32) {
    if n == 0 || k.lod == 2 { return } let hx = CW * 0.5; let rust = [s(Mat::MetalPainted, 0x8A4B2A), s(Mat::MetalPainted, 0x6E4029), RUST.k(0.85)];
    let spot = |k: &mut K, x: f32, y: f32, w: f32, h: f32, id: i32, p: S| { let q: Vec<Vec2> = (0..7).map(|i| { let a = i as f32 / 7.0 * TAU; let r = 0.72 + 0.28 * h2(id * 7 + i, 91); vec2(x + a.cos() * r * w * 0.5, y + a.sin() * r * h * 0.5) }).collect(); let m = slab(&q, 0.005, 0.0, false); k.put(m, p) };
    for f in [1.0f32, -1.0] { let base = seed * 100 + if f > 0.0 { 0 } else { 50 };
        // on the flat field: water runs down from the marking panel, the foot rusts
        k.at(ry(f * PI * 0.5) * t(-0.85 * f, 0.0, -(hx - 0.034)), |k| {
            for i in 0..n { let id = base + i; let x = 1.7 * j2(id, 92); let l = 0.12 + 0.34 * h2(id, 93); let w = 0.018 + 0.03 * h2(id, 94); let m = slab(&[vec2(x - w, 0.70), vec2(x + w, 0.70), vec2(x + w * 0.4, 0.70 - l * 0.7), vec2(x, 0.70 - l), vec2(x - w * 0.5, 0.70 - l * 0.6)], 0.004, 0.0, false); k.put(m, rust[(h2(id, 95) * 2.99) as usize]); if i % 2 == 0 { spot(k, 1.7 * j2(id, 96), 0.25, 0.2 + 0.4 * h2(id, 97), 0.09 + 0.06 * h2(id, 98), id, rust[(i % 3) as usize]) } }
            if n > 4 { let x = 1.2 * j2(base, 99); k.b(vec3(x, 2.26, -0.004), vec3(0.62, 0.34, 0.010), 0.0, s(Mat::MetalPainted, 0x8E8F8C)); if k.hi() { for e in [-1.0f32, 1.0] { k.b(vec3(x, 2.26 + e * 0.17, -0.010), vec3(0.64, 0.016, 0.010), 0.0, DARK); k.b(vec3(x + e * 0.31, 2.26, -0.010), vec3(0.016, 0.34, 0.010), 0.0, DARK) } } } });
        // on rails and posts: paint knocked off by the crane
        k.at(ry(f * PI * 0.5) * t(0.0, 0.0, -(hx + 0.001)), |k| for i in 0..n { let id = base + 20 + i; if i % 3 == 2 { let e = if h2(id, 90) > 0.5 { 1.0 } else { -1.0 }; spot(k, e * (CL * 0.5 - 0.075), 0.3 + 1.9 * h2(id, 91), 0.10, 0.16 + 0.25 * h2(id, 92), id, rust[(i % 2) as usize]) } else { spot(k, 2.6 * j2(id, 93), if i % 3 == 0 { 0.10 } else { CH - 0.05 }, 0.2 + 0.5 * h2(id, 94), if i % 3 == 0 { 0.11 } else { 0.06 }, id, rust[(i % 3) as usize]) } }) }
}
/// Posts, rails, castings, corrugated sides, back and roof. `open` = hollow, seen from inside too.
fn shell(k: &mut K, open: bool, lot: &Lot) {
    let lo = k.lod == 2; let hi = k.hi(); let p = PAINT; let fr = PAINT.k(0.86); let (hx, hz) = (CW * 0.5, CL * 0.5); 
    if lo { if open { for x in [-1.0f32, 1.0] { k.b(vec3(x * (hx - 0.05), CH * 0.5, 0.0), vec3(0.1, CH, CL), 0.0, p) } k.b(vec3(0.0, CH - 0.05, 0.0), vec3(CW - 0.2, 0.1, CL), 0.0, p); k.b(vec3(0.0, 0.07, 0.0), vec3(CW - 0.2, 0.14, CL), 0.0, fr); k.b(vec3(0.0, CH * 0.5, hz - 0.05), vec3(CW - 0.2, CH - 0.2, 0.1), 0.0, p) } else { k.b(vec3(0.0, CH * 0.5, 0.0), vec3(CW, CH, CL), 0.0, p) }
        for f in [1.0f32, -1.0] { k.at(ry(f * PI * 0.5) * t(-0.85 * f, 1.38, -(hx + 0.006)), |k| { if let Some(c) = lot.panel { let m = slab(&clipped(3.66, 1.34, 0.3), 0.016, 0.0, false); k.put(m, c) } k.b(vec3(0.0, 0.0, -0.012), vec3(2.6, 0.6, 0.012), 0.0, lot.ink.k(0.8)) }) } return }
    let two = |m: MeshData| if open { thick(m, 0.022) } else { m };
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.b(vec3(x * (hx - 0.075), CH * 0.5, z * (hz - 0.075)), vec3(0.15, CH - 0.2, 0.15), 0.012, fr); if !lo { for y in [0.06, CH - 0.06] { k.b(vec3(x * (hx - 0.085), y, z * (hz - 0.095)), vec3(0.18, 0.125, 0.2), 0.016, s(Mat::MetalPainted, 0x4A5468)); if hi { k.b(vec3(x * (hx + 0.005), y, z * (hz - 0.095)), vec3(0.004, 0.055, 0.09), 0.0, BLACK); k.b(vec3(x * (hx - 0.085), y, z * (hz + 0.005)), vec3(0.08, 0.055, 0.004), 0.0, BLACK) } } } } }
    for x in [-1.0f32, 1.0] { if !lo { k.b(vec3(x * (hx - 0.04), 0.1, 0.0), vec3(0.08, 0.17, CL - 0.38), 0.012, fr); k.b(vec3(x * (hx - 0.05), CH - 0.05, 0.0), vec3(0.1, 0.09, CL - 0.38), 0.012, fr); } if hi { for z in [-0.95f32, 0.95] { k.b(vec3(x * (hx + 0.001), 0.1, z), vec3(0.01, 0.11, 0.34), 0.0, BLACK) } } }
    for z in [-1.0f32, 1.0] { if lo { continue } k.b(vec3(0.0, 0.09, z * (hz - 0.07)), vec3(CW - 0.34, 0.15, 0.14), 0.012, fr); k.b(vec3(0.0, CH - 0.07, z * (hz - 0.07)), vec3(CW - 0.34, 0.13, 0.14), 0.012, fr) }
    // sides: marking panel stays flat, everything else is pressed steel
    let (sh, y0) = (CH - 0.295, 0.19); for f in [1.0f32, -1.0] { let z = -0.85 * f; k.at(ry(f * PI * 0.5) * t(0.0, y0, -(hx - 0.035)), |k| { let m = corr(k, CL - 0.28, sh, 0.05, 20, Some((z - 1.86, z + 1.86))); k.put(two(m), p) }) }
    k.at(ry(PI) * t(0.0, 0.17, -(hz - 0.03)), |k| { let m = corr(k, CW - 0.28, CH - 0.31, 0.05, 8, None); k.put(two(m), p) });
    k.at(t(0.0, CH - 0.035, 0.0) * rx(PI * 0.5) * rz(PI * 0.5) * t(0.0, -CW * 0.5 + 0.105, 0.0), |k| { let m = corr(k, CL - 0.26, CW - 0.21, 0.03, 13, None); k.put(two(m), p.k(0.97)) });
    // one-metre numerals on an ink panel with one clipped corner
    wear(k, lot.wear, lot.wear);
    for f in [1.0f32, -1.0] { k.at(ry(f * PI * 0.5) * t(-0.85 * f, 1.38, -(hx - 0.028)), |k| { let z = if let Some(c) = lot.panel { let m = slab(&clipped(3.66, 1.34, 0.3), 0.02, 0.0, false); k.put(m, c); -0.012 } else { 0.004 }; k.text(vec3(0.0, 0.0, z), lot.num, 1.0, 0.008, lot.ink); }); if !open { k.at(ry(f * PI * 0.5) * t(2.0 * f, 1.9, -(hx - 0.028)), |k| k.mark(Vec3::ZERO, 0.5, 0.02, CREAM)) } }
}
/// What an open leaf shows on its inner face (+Z): rubber seal all round, two pressed ribs, a notice about lashing and scrapes from the cargo.
fn door_inside(k: &mut K, w: f32, h: f32) {
    let z = 0.034; for x in [0.045, w - 0.05] { k.b(vec3(x, h * 0.5, z), vec3(0.055, h - 0.03, 0.035), 0.0, SEAL) } for y in [0.04, h - 0.04] { k.b(vec3(w * 0.5, y, z), vec3(w - 0.14, 0.055, 0.035), 0.0, SEAL) }
    for y in [0.77f32, 1.47] { k.b(vec3(w * 0.5, y, z), vec3(w - 0.16, 0.075, 0.040), k.bev(0.012), PAINT.k(0.80)) } if !k.hi() { return }
    let c = vec3(w * 0.52, 1.76, 0.041); k.b(c, vec3(0.36, 0.26, 0.008), 0.0, AMBER); for (y, l) in [(0.075f32, 0.26f32), (0.025, 0.20), (-0.025, 0.24), (-0.075, 0.15)] { k.b(c + vec3((l - 0.28) * 0.5, y, 0.005), vec3(l, 0.020, 0.004), 0.0, INK) }
    for i in 0..5 { let y = 0.24 + 0.36 * h2(i, 61); k.br(vec3(w * (0.25 + 0.5 * h2(i, 62)), y, 0.0405), vec3(0.12 + 0.2 * h2(i, 63), 0.012, 0.004), 0.0, Quat::from_rotation_z(0.25 * j2(i, 64)), if i % 2 == 0 { RUST } else { GALV }) }
}
const SEAL: S = s(Mat::Rubber, 0x33353B);
/// One door leaf hinged at x = 0 and reaching to +X, outer face -Z.
fn leaf_door(k: &mut K, w: f32, both: bool) {
    if both && k.lod < 2 { door_inside(k, w, CH - 0.32) }
    let hi = k.hi(); let h = CH - 0.32; k.b(vec3(w * 0.5, h * 0.5, 0.0), vec3(w - 0.015, h, 0.05), 0.012, PAINT); if k.lod == 2 { return } let g = PAINT.k(0.93); for (y0, y1) in [(0.08f32, 0.72f32), (0.82, 1.42), (1.52, h - 0.08)] { let y = (y0 + y1) * 0.5; k.b(vec3(w * 0.5, y, -0.03), vec3(w - 0.2, y1 - y0, 0.03), 0.014, g); if both { k.b(vec3(w * 0.5, y, 0.028), vec3(w - 0.2, y1 - y0, 0.02), 0.0, g) } }
    for x in [w * 0.34, w * 0.78] { k.rod(vec3(x, -0.06, -0.075), vec3(x, h + 0.06, -0.075), 0.02, 6, GALV); if hi { for y in [0.05f32, 0.75, 1.5, h - 0.05] { k.b(vec3(x, y, -0.065), vec3(0.085, 0.07, 0.05), 0.0, DARK) } } k.beam(vec3(x, 1.02, -0.1), vec3(x + w * 0.24, 1.06, -0.1), 0.02, 0.045, 0.0, GALV) } if hi { for y in [0.25f32, 0.9, 1.55, 2.1] { k.b(vec3(0.015, y, -0.02), vec3(0.09, 0.13, 0.08), 0.0, DARK) } k.b(vec3(w - 0.02, h * 0.5, 0.005), vec3(0.03, h, 0.06), 0.0, BLACK) }
}
fn shipping_container(k: &mut K) { closed(k, &LOTS[0]) }
fn closed_b(k: &mut K) { closed(k, &LOTS[1]) }
fn closed_c(k: &mut K) { closed(k, &LOTS[2]) }
fn closed_d(k: &mut K) { closed(k, &LOTS[3]) }
fn closed_e(k: &mut K) { closed(k, &LOTS[4]) }
fn closed_f(k: &mut K) { closed(k, &LOTS[5]) }
fn closed_g(k: &mut K) { closed(k, &LOTS[6]) }
fn closed_h(k: &mut K) { closed(k, &LOTS[7]) }
fn closed(k: &mut K, lot: &Lot) {
    k.jit = 0.03; shell(k, false, lot); let hz = CL * 0.5; k.b(vec3(0.0, 0.14, 0.0), vec3(CW - 0.2, 0.1, CL - 0.2), 0.0, DARK); let w = CW * 0.5 - 0.15; if k.lod < 2 { k.at(t(-w, 0.17, -hz + 0.07), |k| leaf_door(k, w, false)); k.at(t(w, 0.17, -hz + 0.07) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| leaf_door(k, w, false)) }
    // label and payload stand between the lock rods, never behind one
    if k.lod < 2 { let m = slab(&clipped(0.38, 0.26, 0.06), 0.012, k.bev(0.004), false); k.put(m.at(vec3(-0.47, 1.98, -hz + 0.012)), CORAL); k.text(vec3(-0.47, 1.98, -hz + 0.003), lot.num, 0.115, 0.005, CREAM); k.text(vec3(0.47, 1.98, -hz + 0.02), lot.load, 0.115, 0.005, INK) }
    k.sb(vec3(0.0, CH * 0.5, 0.0), vec3(CW, CH, CL));
}
fn container_open(k: &mut K) { opened(k, &OPEN_LOTS[0]) }
fn opened_b(k: &mut K) { opened(k, &OPEN_LOTS[1]) }
fn opened_c(k: &mut K) { opened(k, &OPEN_LOTS[2]) }
fn opened(k: &mut K, lot: &Lot) {
    k.jit = 0.03; shell(k, true, lot); let (hx, hz) = (CW * 0.5, CL * 0.5); let lo = k.lod == 2; let n = match k.lod { 0 => 9, 1 => 4, _ => 1 }; let fw = CW - 0.2; if !lo { k.b(vec3(0.0, 0.1, 0.0), vec3(CW - 0.18, 0.08, CL - 0.16), 0.0, DARK) }
    for i in 0..n { let w = fw / n as f32; let x = -fw * 0.5 + (i as f32 + 0.5) * w; let c = if h2(i, 4) > 0.7 { TIMBER_G } else { TIMBER.k(0.92 + 0.1 * h2(i, 5)) }; let m = plank(w - 0.01, CL - 0.17, 0.024, 0.0, 0.0, 0); let m = if lo { m } else { if k.hi() { tess(m, 2.4) } else { m } }; lay(k, m, vec3(x, 0.148, -hz + 0.05), vec3(x, 0.148, hz - 0.12), Vec3::Y, c) }
    let w = hx - 0.15; let doors = [(-1.0f32, 252.0f32), (1.0, 226.0)]; for (e, a) in doors { let a = a.to_radians(); k.at(t(e * (hx - 0.02), 0.17, -hz + 0.02) * Mat4::from_scale(vec3(-e, 1.0, 1.0)) * ry(a), |k| { leaf_door(k, w, true); k.sb(vec3(w * 0.5, 1.14, -0.02), vec3(w, 2.28, 0.1)) }) }
    // lashing rings and one amber work lamp
    if k.hi() { for x in [-1.0f32, 1.0] { for z in [0.6f32] { k.at(t(x * (hx - 0.1), 1.25, z) * rz(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.05, 0.009, 8, GALV)) } } } if !lo { k.b(vec3(0.0, CH - 0.14, 2.2), vec3(0.5, 0.06, 0.14), 0.012, DARK); k.b(vec3(0.0, CH - 0.18, 2.2), vec3(0.42, 0.03, 0.09), 0.0, s(Mat::Emissive, 0xF6B24C).glow(60)) }
    k.sb(vec3(0.0, 0.08, 0.0), vec3(CW, 0.16, CL)); k.sb(vec3(0.0, CH - 0.05, 0.0), vec3(CW, 0.1, CL)); for x in [-1.0f32, 1.0] { k.sb(vec3(x * (hx - 0.045), CH * 0.5, 0.0), vec3(0.09, CH - 0.24, CL)); k.sb(vec3(x * (hx - 0.09), CH * 0.5, -hz + 0.075), vec3(0.18, CH - 0.24, 0.15)) } k.sb(vec3(0.0, CH * 0.5, hz - 0.045), vec3(CW - 0.18, CH - 0.24, 0.09));
}

// ---------- docks and bridge ----------
/// Driven timber pile from y0 up to y1: dark and wet low down, cream-dipped head.
fn pile(k: &mut K, x: f32, z: f32, y0: f32, y1: f32, r: f32, head: bool) {
    let id = (x * 7.0 + z * 13.0) as i32; let ln = vec3(j2(id, 1) * 0.012, 0.0, j2(id, 2) * 0.012); let at = |y: f32| vec3(x, y, z) + ln * (y - y1); let w = -0.9; let g = s(Mat::WoodRough, 0x9A7B5C); k.cone(at(y0), at(w), r * 1.08, r * 1.02, 9, s(Mat::WoodRough, 0x55584A)); k.cone(at(w), at(if head { y1 - 0.14 } else { y1 }), r * 1.02, r, 9, g); if head { k.cone(at(y1 - 0.14), at(y1), r * 1.03, r * 0.94, 9, CREAM_W) }
}
fn dock(k: &mut K) { dock_tile(k, true) }
/// The tile at the edge of a wide deck: bollard, cleat and fender on the side of +X only.
fn dock_side(k: &mut K) { dock_tile(k, false); mooring(k) }
/// The same with the open side at +Z, so that the planks of a deck all run one way.
fn dock_end(k: &mut K) { dock_tile(k, false); k.at(ry(-PI * 0.5), mooring) }
/// What a boat ties up to, for an edge 2.5 m from the origin along +X.
fn mooring(k: &mut K) {
    if k.lod == 2 { k.c(vec3(2.27, -0.05, -1.25), 0.15, 0.15, 0.31, 9, 0.0, s(Mat::WoodRough, 0x7A6A54)); k.c(vec3(2.27, 0.26, -1.25), 0.155, 0.14, 0.14, 9, 0.0, CREAM_W); return }
    k.c(vec3(2.27, -0.05, -1.25), 0.15, 0.148, 0.32, 9, 0.0, s(Mat::WoodRough, 0x9A7B5C)); k.c(vec3(2.27, 0.27, -1.25), 0.154, 0.141, 0.13, 9, 0.0, CREAM_W); turns(k, vec3(2.27, 0.06, -1.25), 0.152, 3.3, 0.02); k.sc(vec3(2.27, -0.05, -1.25), 0.16, 0.45);
    k.at(t(2.2, 0.0, 1.3) * ry(PI * 0.5), cleat); fender(k); if k.hi() { coil(k) }
}
/// Same tile for the middle of a wide deck, where no boat ties up: no fender, cleats or line. Size, piles and colliders are those of `dock`.
fn dock_inner(k: &mut K) { dock_tile(k, false) }
fn dock_tile(k: &mut K, edge: bool) {
    k.jit = 0.07; let lo = k.lod == 2; let hi = k.hi(); let n = match k.lod { 0 => 20, 1 => 10, _ => 5 }; let w = 5.0 / n as f32;
    if lo { k.b(vec3(0.0, -0.13, 0.0), vec3(5.0, 0.26, 5.0), 0.0, DECK); for x in [-2.3f32, 2.3] { for z in [-1.25f32, 1.25] { let up = z < 0.0 && edge; k.c(vec3(x, -4.6, z), 0.16, 0.15, if up { 4.86 } else { 4.4 }, 9, 0.0, s(Mat::WoodRough, 0x7A6A54)); if up { k.c(vec3(x, 0.26, z), 0.155, 0.14, 0.14, 9, 0.0, CREAM_W) } } } return }
    for i in 0..n { let z = -2.5 + (i as f32 + 0.5) * w; let id = i + 7; let dy = -0.006 * h2(id, 1); let c = if h2(id, 2) > 0.84 { s(Mat::WoodRough, 0xC3A174) } else { DECK.k(0.96 + 0.1 * h2(id, 3)) }; let g = 0.016; let split = hi && i % 4 == 1; let e = |x: f32| if hi { x - x.signum() * 0.004 * h2(id, 5) } else { x };
        let f = |k: &mut K, a: f32, b: f32| brd(k, vec3(a, -0.03 + dy, z), vec3(b, -0.03 + dy, z), Vec3::Y, w - g, 0.06, 0.012, 0.0, c); if split { f(k, e(-2.5), -0.006); f(k, 0.006, e(2.5)) } else { f(k, e(-2.5), e(2.5)) } if hi { for x in [-2.05f32, 2.05] { nail(k, vec3(x, dy + 0.0015, z), Vec3::Y, 0.018, DARK) } } }
    // stringers, bearers, edge boards
    for x in [-2.05f32, 0.0, 2.05] { k.b(vec3(x, -0.16, 0.0), vec3(0.16, 0.2, 5.0), 0.0, BEAM) } for x in [-2.475f32, 2.475] { brd(k, vec3(x, -0.15, -2.5), vec3(x, -0.15, 2.5), Vec3::X * x.signum(), 0.17, 0.05, 0.012, 0.0, BEAM.k(1.12)) }
    for z in [-1.25f32, 1.25] { if !lo { k.b(vec3(0.0, -0.36, z), vec3(4.9, 0.2, 0.2), 0.02, BEAM) } for x in [-2.3f32, 2.3] { let up = z < 0.0 && edge; pile(k, x, z, -4.6, if up { 0.4 } else { -0.27 }, 0.15, up); k.sc(vec3(x, -4.6, z), 0.16, if up { 5.0 } else { 4.33 }) }
        if !lo { k.beam(vec3(-2.2, -0.5, z + 0.12), vec3(2.2, -2.3, z + 0.12), 0.05, 0.16, 0.0, BEAM.k(0.92)); k.beam(vec3(2.2, -0.5, z - 0.12), vec3(-2.2, -2.3, z - 0.12), 0.05, 0.16, 0.0, BEAM.k(0.92)) } }
    if edge { for x in [-2.3f32, 2.3] { turns(k, vec3(x, 0.06, -1.25), 0.152, 3.3, 0.02) } }
    // mooring cleat, coil of line and a tyre fender
    if edge && !lo { for x in [-2.2f32, 2.2] { k.at(t(x, 0.0, 1.3) * ry(PI * 0.5), cleat) } fender(k) }
    if edge && hi { coil(k) }
    k.sb(vec3(0.0, -0.13, 0.0), vec3(5.0, 0.26, 5.0)); k.sb(vec3(0.0, -0.36, -1.25), vec3(4.9, 0.2, 0.2)); k.sb(vec3(0.0, -0.36, 1.25), vec3(4.9, 0.2, 0.2));
}
fn cleat(k: &mut K) { k.b(vec3(0.0, 0.03, 0.0), vec3(0.2, 0.03, 0.09), 0.008, INK); k.cone(vec3(-0.05, 0.03, 0.0), vec3(-0.06, 0.1, 0.0), 0.028, 0.024, 6, INK); k.cone(vec3(0.05, 0.03, 0.0), vec3(0.06, 0.1, 0.0), 0.028, 0.024, 6, INK); k.tube(&[vec3(-0.2, 0.135, 0.0), vec3(-0.07, 0.115, 0.0), vec3(0.07, 0.115, 0.0), vec3(0.2, 0.135, 0.0)], &[0.014, 0.028, 0.028, 0.014], 6, INK) }
/// A tyre on two ropes, over the edge at +X.
fn fender(k: &mut K) { k.at(t(2.56, -0.42, 1.3) * rz(PI * 0.5), |k| k.lathe(Vec3::ZERO, &[(0.13, -0.07), (0.2, -0.085), (0.28, -0.06), (0.3, 0.0), (0.28, 0.06), (0.2, 0.085), (0.13, 0.07), (0.13, -0.07)], 12, BLACK.k(1.15))); k.rod(vec3(2.52, -0.05, 1.3), vec3(2.56, -0.25, 1.3), 0.014, 5, ROPE) }
fn coil(k: &mut K) { turns(k, vec3(-1.75, 0.02, 1.75), 0.18, 3.2, 0.021); k.pipe(&[vec3(-1.98, 0.02, 1.7), vec3(-2.12, 0.02, 1.5), vec3(-2.2, 0.1, 1.36)], 0.06, 0.017, 5, ROPE) }
fn dock_post(k: &mut K) {
    let r = 0.18; pile(k, 0.0, 0.0, -5.0, 1.02, r, true); k.bands(vec3(0.0, 0.3, 0.0), vec3(0.0, 0.72, 0.0), r * 1.03, 9); turns(k, vec3(0.0, 0.05, 0.0), r, 4.4, 0.021); if k.lod < 2 { k.lathe(vec3(0.0, 1.02, 0.0), &[(r * 0.92, 0.0), (r * 0.7, 0.045), (0.0, 0.07)], 9, CREAM_W.k(0.96)); k.rod(vec3(-0.27, 0.8, 0.0), vec3(0.27, 0.8, 0.0), 0.026, 7, INK) }
    if k.hi() { for i in 0..11 { let a = h2(i, 1) * TAU; let y = -0.85 - 1.0 * h2(i, 2); let q = 0.03 + 0.025 * h2(i, 3); k.cone(vec3(a.cos() * r * 0.98, y, a.sin() * r * 0.98), vec3(a.cos() * (r + 0.05), y + 0.01, a.sin() * (r + 0.05)), q, q * 0.5, 5, s(Mat::Flat, 0xC9C4B2)) } k.pipe(&[vec3(0.19, 0.17, 0.05), vec3(0.24, -0.1, 0.06), vec3(0.22, -0.7, 0.05), vec3(0.2, -1.3, 0.04)], 0.1, 0.018, 5, ROPE) }
    k.sc(vec3(0.0, -5.0, 0.0), 0.19, 6.08);
}
fn bridge_segment(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.jit = 0.04; let gd = s(Mat::MetalPainted, 0x3F8F91); // asphalt lane with paint, between precast kerbs
    k.b(vec3(0.0, -0.05, 0.0), vec3(4.84, 0.1, 10.0), 0.0, s(Mat::Asphalt, 0xF4F1F0)); k.b(vec3(0.0, -0.2, 0.0), vec3(5.7, 0.2, 10.0), 0.0, CONC_D);
    if !lo { for z in [-2.5f32, 2.5] { k.b(vec3(0.0, 0.0015, z), vec3(0.14, 0.004, 2.4), 0.0, CREAM.mat(Mat::Flat)) } for x in [-2.28f32, 2.28] { k.b(vec3(x, 0.0015, 0.0), vec3(0.09, 0.004, 10.0), 0.0, CREAM.mat(Mat::Flat)) } }
    let nk = if lo { 1 } else { 4 }; for e in [-1.0f32, 1.0] { for i in 0..nk { let l = 10.0 / nk as f32; let z = -5.0 + (i as f32 + 0.5) * l; k.b(vec3(e * 2.7, -0.03, z), vec3(0.6, 0.4, l - if lo { 0.0 } else { 0.018 }), 0.035, CONC.k(1.0 + j2(i, 3) * 0.03)) } // steel girders with stiffeners
        k.b(vec3(e * 1.9, -0.75, 0.0), vec3(0.06, 0.9, 10.0), 0.0, gd); for (y, w) in [(-0.32f32, 0.36f32), (-1.2, 0.44)] { k.b(vec3(e * 1.9, y, 0.0), vec3(w, 0.05, 10.0), 0.0, gd.k(1.06)) } if !lo { for i in 0..5 { let z = -4.0 + 2.0 * i as f32; k.b(vec3(e * 1.9, -0.76, z), vec3(0.32, 0.84, 0.035), 0.0, gd.k(0.96)) } }
        // railing: raked posts, two rails and a fat timber handrail
        if lo { k.b(vec3(e * 2.74, 0.62, 0.0), vec3(0.05, 0.5, 10.0), 0.0, INK) } else { for i in 0..5 { let z = -4.0 + 2.0 * i as f32; let o = [vec2(-0.13, 0.16), vec2(0.09, 0.16), vec2(0.05, 1.0), vec2(-0.03, 1.0)]; let m = slab(&o, 0.07, k.bev(0.01), true).scaled(vec3(e, 1.0, 1.0)); k.put(m.at(vec3(e * 2.74, 0.0, z)), INK); if hi { k.b(vec3(e * 2.72, 0.18, z), vec3(0.3, 0.04, 0.2), 0.008, INK) } } for y in [0.42f32, 0.7] { k.rod(vec3(e * 2.74, y, -5.0), vec3(e * 2.74, y, 5.0), 0.028, 6, INK) } }
        brd(k, vec3(e * 2.75, 1.03, -5.0), vec3(e * 2.75, 1.03, 5.0), Vec3::Y, 0.16, 0.07, 0.016, 0.0, TIMBER);
        // end pillar on the joint, coral-plated on the lane side
        k.b(vec3(e * 2.7, 0.52, 4.82), vec3(0.42, 1.3, 0.36), 0.035, CONC.k(1.04)); k.b(vec3(e * 2.7, 1.2, 4.82), vec3(0.5, 0.1, 0.36), 0.025, CREAM.mat(Mat::Concrete)); if !lo { k.at(t(e * 2.488, 0.82, 4.82) * ry(-e * PI * 0.5), |k| { let m = slab(&clipped(0.27, 0.27, 0.06), 0.014, k.bev(0.004), true).ry(PI); k.put(m, CORAL); k.at(ry(PI), |k| k.text(vec3(0.0, 0.0, -0.008), "B 4", 0.12, 0.005, CREAM)) }) }
        k.sb(vec3(e * 2.7, -0.03, 0.0), vec3(0.6, 0.4, 10.0)); k.sb(vec3(e * 2.75, 0.62, 0.0), vec3(0.14, 0.9, 10.0)); k.sb(vec3(e * 2.7, 0.55, 4.82), vec3(0.46, 1.4, 0.36)) }
    // cross frames, then the end pier: hammerhead on two banded columns
    if !lo { for z in [-3.0f32, 0.0] { for (a, b) in [((-1.85f32, -0.4f32), (1.85f32, -1.15f32)), ((1.85, -0.4), (-1.85, -1.15))] { k.beam(vec3(a.0, a.1, z), vec3(b.0, b.1, z + 0.05), 0.06, 0.09, 0.0, gd.k(0.9)) } } if hi { k.rod(vec3(-1.1, -0.45, -5.0), vec3(-1.1, -0.45, 5.0), 0.07, 8, CORAL) } }
    k.at(t(0.0, 0.0, 4.55), |k| { let o = [vec2(-2.75, -1.23), vec2(2.75, -1.23), vec2(2.75, -1.5), vec2(1.9, -1.95), vec2(-1.9, -1.95), vec2(-2.75, -1.5)]; k.put(slab(&o, 0.8, k.bev(0.05), true), CONC.k(0.97)); for x in [-1.35f32, 1.35] { if lo { k.c(vec3(x, -7.0, 0.0), 0.42, 0.36, 5.1, 12, 0.0, CONC) } else { k.lathe(vec3(x, 0.0, 0.0), &[(0.42, -7.0), (0.385, -4.3), (0.38, -3.62), (0.372, -2.48), (0.37, -2.3), (0.366, -1.955)], 12, CONC) } if !lo { k.bands(vec3(x, -3.6, 0.0), vec3(x, -2.5, 0.0), 0.385, 12) } k.sc(vec3(x, -7.0, 0.0), 0.4, 5.1) } if !lo { k.b(vec3(0.0, -3.9, 0.0), vec3(1.93, 0.4, 0.4), 0.0, CONC.k(0.95)) } k.sb(vec3(0.0, -1.58, 0.0), vec3(5.2, 0.7, 0.8)) });
    k.sb(vec3(0.0, -0.15, 0.0), vec3(5.7, 0.3, 10.0)); for e in [-1.0f32, 1.0] { k.sb(vec3(e * 1.9, -0.77, 0.0), vec3(0.4, 0.9, 10.0)) }
}

// ---------- camp ----------
fn tent(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let (hw, hl, top, eave) = (1.2f32, 1.4f32, 1.72f32, 0.42f32); let nv = match k.lod { 0 => 8, 1 => 4, _ => 1 }; let nz = match k.lod { 0 => 10, 1 => 5, _ => 2 };
    let ridge = |z: f32| top - 0.075 * (1.0 - (z / hl).powi(2)); // sags between the poles
    // roof slopes with catenary sag, then short walls
    let roof = |e: f32, v: f32, z: f32| { let (yr, u) = (ridge(z), v); let sag = 0.075 * (u * PI).sin() * (1.0 - 0.35 * (z / hl).powi(2)) + 0.012 * (z * 7.0).sin() * (u * PI).sin(); let p = vec3(lerp(0.0, hw * 0.93, u), lerp(yr, eave + 0.03 * (z / hl).powi(2), u), z); let n = vec3(yr - eave, hw * 0.93, 0.0).normalize(); let q = p - n * sag; vec3(e * q.x, q.y, z * (1.0 + 0.0 * u)) };
    let cz = [(-hl, hl - 0.34), (hl - 0.34, hl)]; for e in [-1.0f32, 1.0] { for (i, (z0, z1)) in cz.iter().enumerate() { let zs = lin(*z0, *z1, if i == 0 { nz } else { 1 }); let c = if i == 0 { CANVAS } else { s(Mat::Fabric, 0xF0E5CC) }; let m = grid(&lin(0.0, 1.0, nv), &zs, 80.0, |v, z| roof(e, v, z)); k.put(thick(orient(m, vec3(0.0, 0.3, (*z0 + *z1) * 0.5)), 0.008), c);
            let m = grid(&[0.0, 0.5, 1.0], &zs, 80.0, |v, z| { let a = roof(e, 1.0, z); vec3(e * lerp(a.x.abs(), hw, v) - e * 0.03 * (v * PI).sin(), lerp(a.y + 0.014, 0.015, v), z) }); k.put(thick(orient(m, vec3(0.0, 0.3, (*z0 + *z1) * 0.5)), 0.008), c.k(0.94)) } }
    // closed back, and front flaps rolled to the sides
    let bk = |x: f32| { let v = (x.abs() / (hw * 0.93)).min(1.0); roof(1.0, v, hl).y }; let xs: &[f32] = if lo { &[-hw * 0.93, 0.0, hw * 0.93] } else { &[-hw * 0.93, -0.7, -0.35, 0.0, 0.35, 0.7, hw * 0.93] }; let m = grid(xs, &[0.0, 0.35, 1.0], 80.0, |x, v| vec3(x * if v == 0.0 { 1.07 } else { 1.0 }, lerp(0.015, bk(x) - 0.005, v), hl - 0.02 + 0.03 * (v * PI).sin())); k.put(thick(orient(m, vec3(0.0, 0.5, 0.0)), 0.008), CANVAS.k(0.9));
    for e in [-1.0f32, 1.0] { let ed = |v: f32| { let q = roof(1.0, v, -hl); vec3(e * q.x, q.y, -hl) }; let nn = if lo { 1 } else { 6 }; let m = grid(&lin(0.0, 1.0, nn), &[0.0, 0.5, 1.0], 70.0, |u, w| { let a = if u < 0.75 { ed(u / 0.75) } else { ed(1.0).lerp(vec3(e * hw, 0.03, -hl), (u - 0.75) / 0.25) }; let wd = 0.10 + 0.2 * (u * 1.4).min(1.0) - 0.13 * smoothstep(0.35, 0.6, u) * smoothstep(0.85, 0.6, u); let b = vec3(a.x - e * wd * 0.85, a.y - wd * 0.35, a.z + 0.04 + 0.05 * (w * 3.0).sin()); a.lerp(b, w) }); k.put(thick(m, 0.008), s(Mat::Fabric, 0xEFE3C8)); if hi { let q = ed(0.7); k.b(q + vec3(-e * 0.08, -0.05, 0.02), vec3(0.18, 0.03, 0.1), 0.0, CORAL_W) } }
    // poles, ridge pole, guys and pegs
    for z in [-hl + 0.03, hl - 0.05] { k.rod(vec3(0.0, -0.1, z), vec3(0.0, top + 0.12, z), 0.028, 7, TIMBER_D.k(1.2)); if !lo { k.ball(vec3(0.0, top + 0.13, z), 0.042, 7, CORAL_W) } } if !lo { k.rod(vec3(0.0, ridge(0.0) - 0.045, -hl), vec3(0.0, ridge(0.0) - 0.045, hl), 0.02, 6, TIMBER_D.k(1.1)) }
    if !lo { let mut g = vec![]; for e in [-1.0f32, 1.0] { g.push((vec3(0.0, top + 0.06, e * hl), vec3(0.0, 0.03, e * (hl + 0.62)))); for z in [-hl + 0.05, 0.0, hl - 0.05] { let a = roof(e, 1.0, z); g.push((a, vec3(e * (hw + 0.42), 0.03, z * 1.12))) } } for (a, b) in &g { k.rod(*a, *b, 0.009, 4, ROPE); let d = (*b - *a).normalize(); let o = vec3(d.x, 0.0, d.z).normalize_or_zero(); k.beam(*b - Vec3::Y * 0.12 - o * 0.05, *b + Vec3::Y * 0.08 + o * 0.03, 0.032, 0.032, 0.0, TIMBER) } }
    // bedroll, pillow, lantern and a groundsheet
    k.b(vec3(0.0, 0.012, 0.02), vec3(2.37, 0.022, 2.76), 0.0, s(Mat::Fabric, 0x6D6A5E)); if !lo { k.rb(vec3(0.42, 0.075, 0.15), vec3(0.72, 0.11, 1.9), 0.045, 1, s(Mat::Fabric, 0x3E5B86)); k.rb(vec3(0.42, 0.1, -0.12), vec3(0.75, 0.1, 1.15), 0.045, 1, s(Mat::Fabric, 0xD9A24A)); k.rb(vec3(0.42, 0.16, 0.86), vec3(0.52, 0.13, 0.32), 0.06, 1, CREAM_W.mat(Mat::Fabric)); k.at(t(-0.55, 0.13, 0.95) * rz(PI * 0.5), |k| { k.c(vec3(0.0, -0.36, 0.0), 0.12, 0.12, 0.72, 10, 0.02, s(Mat::Fabric, 0xA8443A)); for y in [-0.2f32, 0.2] { k.c(vec3(0.0, y - 0.02, 0.0), 0.126, 0.126, 0.04, 10, 0.0, TIMBER_D.mat(Mat::Leather)) } }) }
    if hi { k.at(t(-0.55, 0.02, 0.2), |k| { k.c(Vec3::ZERO, 0.075, 0.07, 0.05, 8, 0.008, INK); k.c(vec3(0.0, 0.05, 0.0), 0.05, 0.055, 0.12, 8, 0.0, LAMP); k.lathe(vec3(0.0, 0.17, 0.0), &[(0.08, 0.0), (0.06, 0.04), (0.0, 0.055)], 8, INK) }) }
    for e in [-1.0f32, 1.0] { let (a, b) = (vec3(0.0, top - 0.06, 0.0), vec3(e * hw * 0.93, eave - 0.03, 0.0)); let d = b - a; k.sbr((a + b) * 0.5 - vec3(e * 0.03, 0.04, 0.0), vec3(d.length(), 0.05, 2.0 * hl), Quat::from_rotation_z(d.y.atan2(d.x))); k.sb(vec3(e * 1.15, 0.21, 0.0), vec3(0.06, 0.42, 2.0 * hl)) } for (y0, y1, w) in [(0.0f32, 0.44f32, 2.24f32), (0.44, 0.86, 1.5), (0.86, 1.3, 0.76)] { k.sb(vec3(0.0, (y0 + y1) * 0.5, hl - 0.02), vec3(w, y1 - y0, 0.05)) } for z in [-hl + 0.03, hl - 0.05] { k.sc(vec3(0.0, -0.1, z), 0.035, 1.9) }
}
fn campfire(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.jit = 0.12; let n = if lo { 5 } else { 10 }; k.c(vec3(0.0, -0.03, 0.0), 0.5, 0.42, 0.055, 12, 0.0, s(Mat::Flat, 0x6A625C)); for i in 0..n { let id = i + 3; let a = (i as f32 + j2(id, 1) * 0.14) / n as f32 * TAU; let w = TAU * 0.5 / n as f32 * (0.98 + 0.12 * h2(id, 2)); let h = 0.17 + 0.09 * h2(id, 3); let c = [0xEFE8E8, 0xDCD5DE, 0xFFF2E0][(h2(id, 4) * 2.99) as usize]; k.at(ry(-a) * t(0.5, h * 0.36, 0.0) * rz(j2(id, 5) * 0.16), |k| { let b = if hi { 0.035 } else { 0.0 }; k.put(rough(vec3(0.2, h, w), b, 0.022, id), s(Mat::Rock, c)) }) }
    // charred logs leaning together over live embers
    let ch = s(Mat::Bark, 0x5A4638); let nl = if lo { 3 } else { 6 }; for i in 0..nl { let id = i + 40; let a = (i as f32 + j2(id, 1) * 0.2) / nl as f32 * TAU; let d = vec3(a.cos(), 0.0, a.sin()); let (p, q) = (d * 0.36 + Vec3::Y * 0.05, -d * 0.045 + Vec3::Y * (0.34 + 0.07 * h2(id, 2))); let r = 0.047 + 0.014 * h2(id, 3); let m = p.lerp(q, 0.52); k.cone(p, m, r * 1.05, r, 7, s(Mat::Bark, 0xA47B55)); k.cone(m, q, r, r * 0.72, 7, ch.k(0.62)); if hi { k.cone(p - (q - p).normalize() * 0.002, p, r * 0.8, r * 0.8, 7, s(Mat::WoodRough, 0xD9B482)) } }
    if !lo { for i in 0..if hi { 14 } else { 5 } { let id = i + 70; let a = h2(id, 1) * TAU; let r = 0.26 * h2(id, 2).sqrt(); let z = 0.05 + 0.045 * h2(id, 3); let e = h2(id, 4) > 0.35; k.put(rough(Vec3::splat(z), 0.0, z * 0.18, id).ry(a).at(vec3(a.cos() * r, 0.045, a.sin() * r)), if e { s(Mat::Emissive, 0xFF7A35).glow(26) } else { s(Mat::Flat, 0x3C3840) }) } }
    // enamel kettle resting on a flat stone
    if !lo { k.at(t(0.47, 0.172, -0.36) * ry(0.7), |k| { k.put(rough(vec3(0.3, 0.13, 0.27), k.bev(0.03), 0.015, 99).at(vec3(0.0, -0.105, 0.0)), s(Mat::Rock, 0xE9E2E6)); k.lathe(vec3(0.0, -0.04, 0.0), &[(0.0, 0.0), (0.095, 0.0), (0.112, 0.03), (0.1, 0.1), (0.066, 0.14), (0.066, 0.15), (0.03, 0.165), (0.018, 0.19), (0.0, 0.195)], 11, TEAL); k.cone(vec3(-0.09, 0.02, 0.0), vec3(-0.18, 0.1, 0.0), 0.026, 0.014, 6, TEAL); if hi { k.pipe(&[vec3(-0.06, 0.1, 0.0), vec3(-0.06, 0.24, 0.0), vec3(0.06, 0.24, 0.0), vec3(0.06, 0.1, 0.0)], 0.04, 0.009, 5, DARK) } }) }
    k.sc(vec3(0.0, -0.05, 0.0), 0.58, 0.24); k.sc(vec3(0.0, 0.1, 0.0), 0.2, 0.28);
}

// ---------- survey hardware ----------
fn antenna_dish(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.b(vec3(0.0, 0.0, 0.1), vec3(1.0, 0.24, 1.0), 0.04, CONC); k.c(vec3(0.0, 0.1, 0.1), 0.2, 0.13, 1.05, 10, 0.0, INK); if !lo { k.c(vec3(0.0, 0.12, 0.1), 0.28, 0.26, 0.05, 10, 0.012, INK); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.bolt(vec3(a.cos() * 0.24, 0.17, 0.1 + a.sin() * 0.24), Vec3::Y, 0.018, GALV) } } k.c(vec3(0.0, 1.12, 0.1), 0.17, 0.17, 0.2, 10, 0.02, CORAL); if !lo { for x in [-0.2f32, 0.2] { k.b(vec3(x, 1.4, 0.2), vec3(0.06, 0.42, 0.26), 0.015, INK) } }
    // dish frame: +Y is the beam axis, tipped up 32 degrees from -Z
    let el = 32f32.to_radians(); k.at(t(0.0, 1.72, 0.02) * rx(-(PI * 0.5 - el)), |k| { let (r, d) = (1.22f32, 0.36f32); let n = match k.lod { 0 => 6, 1 => 3, _ => 2 }; let sg = match k.lod { 0 => 24, 1 => 14, _ => 8 }; let f = |q: f32| d * q * q; let us = lin(0.0, TAU, sg);
        let bowl = |o: f32| grid(&us, &lin(0.0, 1.0, n), 60.0, |a, q| { let a = if a >= TAU - 1e-4 { 0.0 } else { a }; vec3(a.cos() * r * q, f(q) + o * (1.0 - q.powi(4)), a.sin() * r * q) }); let up = |m: MeshData, s: f32| { let mut m = m; for v in &mut m.verts { if v.n().y * s < 0.0 { let n = -v.n(); v.set_n(n) } } let v = &m.verts; for t in m.idx.chunks_mut(3) { let p = [0, 1, 2].map(|i| v[t[i] as usize].p()); if (p[1] - p[0]).cross(p[2] - p[0]).y * s < 0.0 { t.swap(1, 2) } } m };
        k.put(up(bowl(0.0), 1.0), CREAM); k.put(up(bowl(-0.035), -1.0), CREAM.k(0.82)); if !lo { k.ring(vec3(0.0, d - 0.012, 0.0), r, 0.034, sg as u32 * if hi { 1 } else { 2 }, CORAL) } if !lo { k.line(&(0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; vec2(a.cos() * 0.66, a.sin() * 0.66) }).collect::<Vec<_>>(), 0.05, 0.003, t(0.0, f(0.66 / r) + 0.008, 0.0) * rx(-PI * 0.5), CORAL)
            ; for i in 0..8 { let a = i as f32 / 8.0 * TAU; let o = [vec2(0.14, -0.2), vec2(r * 0.97, f(0.97) - 0.075), vec2(r * 0.97, f(0.97) - 0.035), vec2(r * 0.5, f(0.5) - 0.03), vec2(0.14, -0.03)]; k.at(ry(-a), |k| k.ex(&o, 0.03, 0.0, t(0.0, 0.0, 0.0), INK)) } }
        k.c(vec3(0.0, -0.22, 0.0), 0.2, 0.24, 0.2, 10, 0.0, INK); let fp = 0.92; for i in 0..3 { let a = (i as f32 + 0.25) / 3.0 * TAU; k.rod(vec3(a.cos() * r * 0.86, f(0.86), a.sin() * r * 0.86), vec3(a.cos() * 0.05, fp, a.sin() * 0.05), 0.017, 5, INK) } k.c(vec3(0.0, fp - 0.1, 0.0), 0.05, 0.085, 0.09, 8, 0.0, AMBER); k.c(vec3(0.0, fp - 0.01, 0.0), 0.085, 0.07, 0.14, 8, 0.012, INK);
        k.at(t(0.0, 0.06, 0.0), |k| { for (q, y) in [(0.98f32, 0.24f32), (0.62, 0.05)] { let w = r * q * 1.35; let h = 0.12; let _ = h; k.sb(vec3(0.0, y - 0.03, 0.0), vec3(w, if q > 0.8 { 0.24 } else { 0.18 }, w)) } k.sbr(vec3(0.0, 0.21, 0.0), vec3(r * 1.35, 0.24, r * 1.35), Quat::from_rotation_y(PI * 0.25)) }) });
    // control cabinet with a clipped door
    if !lo { k.b(vec3(0.36, 0.55, 0.36), vec3(0.42, 0.6, 0.26), 0.02, TEAL); k.b(vec3(0.36, 0.18, 0.36), vec3(0.3, 0.2, 0.18), 0.0, DARK); let m = slab(&clipped(0.34, 0.48, 0.08), 0.016, k.bev(0.005), false); k.put(m.at(vec3(0.36, 0.56, 0.226)), TEAL.k(1.12)); k.text(vec3(0.36, 0.64, 0.217), "R 9", 0.1, 0.004, CREAM); k.b(vec3(0.42, 0.48, 0.214), vec3(0.06, 0.02, 0.02), 0.0, AMBER); if hi { k.pipe(&[vec3(0.3, 0.84, 0.36), vec3(0.28, 1.05, 0.34), vec3(0.12, 1.2, 0.2)], 0.1, 0.02, 5, BLACK) } }
    k.sb(vec3(0.0, 0.0, 0.1), vec3(1.0, 0.24, 1.0)); k.sc(vec3(0.0, 0.1, 0.1), 0.2, 1.5); k.sb(vec3(0.36, 0.47, 0.36), vec3(0.42, 0.78, 0.26));
}
fn solar_panel(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let (a, b) = (vec3(0.0, 0.55, -0.85), vec3(0.0, 1.55, 0.85)); let len = a.distance(b); let tilt = (b.y - a.y).atan2(b.z - a.z); let c = (a + b) * 0.5; let fr = s(Mat::MetalPainted, 0xE6DCC6);
    for x in [-0.62f32, 0.62] { k.b(vec3(x, -0.02, 0.1), vec3(0.34, 0.24, 0.6), 0.025, CONC); k.rod(vec3(x, 0.0, 0.3), vec3(x, 1.12, 0.3), 0.04, 8, INK); k.rod(vec3(x, 0.0, -0.1), vec3(x, 0.74, -0.42), 0.032, 7, INK); if !lo { k.beam(vec3(x, 0.52, -0.8), vec3(x, 1.43, 0.75), 0.06, 0.08, 0.01, GALV); k.bands(vec3(x, 0.18, 0.3), vec3(x, 0.72, 0.3), 0.047, 8) } } if !lo { k.rod(vec3(-0.62, 0.72, 0.3), vec3(0.62, 0.72, 0.3), 0.022, 6, INK) }
    // frame `q`: x right, y up the slope, face -Z -> sky
    k.at(t(c.x, c.y, c.z) * rx(-tilt + PI * 0.5), |k| { let (w, l) = (2.2, len); let cl = 0.3; let o = clipped(w, l, cl); let back = |v: &[Vec2]| v.to_vec(); k.put(slab(&back(&o), 0.07, k.bev(0.012), true), fr); let o = clipped(w - 0.1, l - 0.1, cl - 0.03); k.put(slab(&o, 0.012, 0.0, false).at(vec3(0.0, 0.0, -0.036)), s(Mat::MetalPainted, 0x8FA3B4));
        // cells: 6 x 4 with a chamfered glass sheen; the clipped corner drops one
        let (nx, ny) = if lo { (1, 1) } else { (6, 4) }; let (cw, ch) = ((w - 0.13) / nx as f32, (l - 0.13) / ny as f32); if lo { let o = clipped(w - 0.14, l - 0.14, cl - 0.04); k.put(slab(&o, 0.012, 0.0, false).at(vec3(0.0, 0.0, -0.044)), s(Mat::Plastic, 0x2A4478)) } else { for i in 0..nx { for j in 0..ny { let (x, y) = (-(w - 0.13) * 0.5 + (i as f32 + 0.5) * cw, -(l - 0.13) * 0.5 + (j as f32 + 0.5) * ch); let id = i * 9 + j; let c = s(Mat::Plastic, 0x233A6C).k(1.0 + j2(id, 1) * 0.13); let (u, v) = (cw - 0.022, ch - 0.022); let o = if i == 0 && j == ny - 1 { clipped(u, v, 0.26) } else { vec![vec2(-u * 0.5, -v * 0.5), vec2(u * 0.5, -v * 0.5), vec2(u * 0.5, v * 0.5), vec2(-u * 0.5, v * 0.5)] }; let m = slab(&o, 0.016, 0.0, false); k.put(m.at(vec3(x, y, -0.046)), c); if hi { k.b(vec3(x, y, -0.0545), vec3(u, 0.007, 0.002), 0.0, GALV) } } } } });
    if !lo { k.b(vec3(0.0, 0.95, 0.26), vec3(0.34, 0.26, 0.1), 0.014, TEAL); k.b(vec3(0.0, 0.76, 0.3), vec3(0.24, 0.12, 0.06), 0.0, DARK); k.at(ry(PI) * t(0.0, 0.96, -0.312), |k| k.text(Vec3::ZERO, "V 3", 0.1, 0.004, CREAM)) }
    k.sramp(a - vec3(0.0, 0.0, 0.0), b, 2.2, 0.1); for x in [-0.62f32, 0.62] { k.sb(vec3(x, 0.0, 0.1), vec3(0.34, 0.22, 0.6)); k.sb(vec3(x, 0.55, 0.3), vec3(0.09, 1.1, 0.09)); k.sb(vec3(x, 0.36, -0.26), vec3(0.08, 0.7, 0.3)) }
}

pub static PROPS: &[Prop] = &[
    px("shipping_container.b", closed_b, 3.5, 6.2, true, false), px("shipping_container.c", closed_c, 3.5, 6.2, true, false), px("shipping_container.d", closed_d, 3.5, 6.2, true, false), px("shipping_container.e", closed_e, 3.5, 6.2, true, false),
    px("shipping_container.f", closed_f, 3.5, 6.2, true, false), px("shipping_container.g", closed_g, 3.5, 6.2, true, false), px("shipping_container.h", closed_h, 3.5, 6.2, true, false),
    px("container_open.b", opened_b, 3.5, 6.2, true, false), px("container_open.c", opened_c, 3.5, 6.2, true, false),
    px("shipping_container", shipping_container, 3.5, 6.2, true, false), px("container_open", container_open, 3.5, 6.2, true, false), px("dock", dock, 3.6, 5.2, false, false), px("dock_inner", dock_inner, 3.6, 5.2, false, false), px("dock_side", dock_side, 3.6, 5.2, false, false), px("dock_end", dock_end, 3.6, 5.2, false, false), px("dock_post", dock_post, 2.2, 2.0, false, false), px("bridge_segment", bridge_segment, 6.0, 5.2, false, false),
    px("crate_wood", crate_wood, 0.8, 1.1, true, false), px("crate_stack", crate_stack, 1.6, 1.1, true, false), px("crate_stack.b", crate_stack_b, 1.6, 1.1, true, false), px("crate_stack.c", crate_stack_c, 1.6, 1.1, true, false), px("pallet", pallet, 0.8, 0.8, true, false), px("barrel", barrel, 0.6, 0.6, true, false), px("hay_bale", hay_bale, 0.8, 0.6, true, false), px("hay_round", hay_round, 1.0, 0.8, true, false),
    px("tent", tent, 1.9, 1.0, true, false), px("campfire", campfire, 0.7, 0.6, true, false), px("antenna_dish", antenna_dish, 2.0, 1.2, true, false), px("solar_panel", solar_panel, 1.6, 1.3, true, false),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn all() -> impl Iterator<Item = &'static Prop> { super::super::street::PROPS.iter().chain(PROPS) }
    /// The renderer culls back faces and the preview does not: rays from outside must meet front faces.
    #[test] fn other_numbers_are_the_same_box() { let get = |n: &str| PROPS.iter().find(|q| q.name == n).map(super::super::build); for (base, more) in [("shipping_container", "bcdefgh"), ("container_open", "bc"), ("crate_stack", "bc")] { let (l, s) = get(base).expect(base); for c in more.chars() { let n = format!("{base}.{c}"); let (m, t) = get(&n).expect(&n);
        assert_eq!(format!("{s:?}"), format!("{t:?}"), "{n}: colliders differ"); let ((a, b), (p, q)) = (l[0].0.bounds(), m[0].0.bounds()); assert!((a - p).abs().max_element() < 0.02 && (b - q).abs().max_element() < 0.02, "{n}: {a:?} {b:?} {p:?} {q:?}"); assert!(m[0].0.tris() < l[0].0.tris() + 1500, "{n}: {} triangles", m[0].0.tris()) } } }
    #[test] fn faces_point_outward() { let mut fails = vec![]; for q in all() { let under = matches!(q.name, "gas_canopy" | "bridge_segment" | "dock" | "dock_inner" | "dock_side" | "dock_end" | "slide" | "billboard" | "market_stall" | "swing_set" | "antenna_dish" | "solar_panel" | "basketball_hoop" | "container_open"); for (lod, (m, _)) in super::super::build(q).0.iter().enumerate() { let bvh = TriBvh::new(m); let (a, b) = m.bounds(); let c = (a + b) * 0.5; let mut g = Rng::new(5); let (mut hit, mut bad) = (0usize, vec![]);
        for _ in 0..6000 { let mut d = g.on_sphere(); if !under { d.y = -d.y.abs() } let p = c + (b - a) * 0.5 * vec3(g.range(-1., 1.), g.range(-1., 1.), g.range(-1., 1.)); if let Some((dist, i)) = bvh.hit_tri(p - d * 20.0, d, 60.0) { let t = &m.idx[i as usize * 3..][..3]; if Mat::from_u8(m.verts[t[0] as usize].mat).info().flags & material::M_CUTOUT != 0 { continue } hit += 1; let w = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (w[1] - w[0]).cross(w[2] - w[0]).dot(d) > 0.0 { bad.push((p - d * 20.0 + d * dist, m.verts[t[0] as usize].col)) } } }
        let sheet = matches!(q.name, "fence_chain" | "slide" | "swing_set"); // thin two-sided sheets show their open edge to grazing rays
        if bad.len() > 9 && bad.len() * if sheet { 9 } else if lod == 2 { 100 } else { 200 } > hit { fails.push(format!("{} lod{lod}: {} of {hit}, e.g. {:?}", q.name, bad.len(), &bad[..bad.len().min(4)])) } } } assert!(fails.is_empty(), "back faces visible:\n{}", fails.join("\n")) }
    /// From inside an open container only the open end may show daylight.
    #[test] fn open_container_is_tight() { let q = PROPS.iter().find(|q| q.name == "container_open").expect("container_open"); for (lod, (m, _)) in super::super::build(q).0.iter().enumerate() { let bvh = TriBvh::new(m); let mut g = Rng::new(3); let mut out = vec![];
        for _ in 0..20000 { let o = vec3(g.range(-0.8, 0.8), g.range(0.4, 2.1), g.range(-2.0, 2.6)); let d = g.on_sphere(); if d.z < -0.15 { continue } let seen = bvh.hit_tri(o, d, 20.0).is_some_and(|(_, i)| { let w = [0, 1, 2].map(|k| m.verts[m.idx[i as usize * 3 + k] as usize].p()); (w[1] - w[0]).cross(w[2] - w[0]).dot(d) < 0.0 }); if !seen { out.push(o + d) } }
        assert!(out.len() < 20, "lod {lod}: {} rays of 20000 leave through the walls, e.g. {:?}", out.len(), &out[..3]) } }
    /// Walking surfaces at y = 0 and pieces that repeat along their length without a gap.
    #[test] fn tiles_and_decks() { for q in all() { let (l, _) = super::super::build(q); let (a, b) = l[0].0.bounds(); let e = b - a; let want = match q.name.split('.').next().unwrap_or(q.name) { "fence_wood" => Some((e.x, 5.0)), "wall_stone" => Some((e.x, 5.0 + 2.0 * TOOTH)) /* limit: courses interlock, QA yes */, "fence_picket" => Some((e.x, 2.5)), "dock" | "dock_inner" | "dock_side" => Some((e.z, 5.0)), "dock_end" => Some((e.x, 5.0)), "bridge_segment" => Some((e.z, 10.0)), _ => None }; if let Some((x, w)) = want { assert!((x - w).abs() < 0.012, "{} is {x} m, tiles at {w}", q.name) }
        if matches!(q.name, "dock" | "dock_inner" | "dock_side" | "dock_end" | "bridge_segment") { let bvh = TriBvh::new(&l[0].0); for i in 0..40 { let p = vec3(-1.4 + 0.07 * i as f32, 1.0, -0.9 + 0.043 * i as f32); let y = bvh.hit_tri(p, -Vec3::Y, 9.0).map_or(-9.0, |h| 1.0 - h.0); assert!((-0.03..=0.006).contains(&y) || y < -0.05 && q.name.starts_with("dock"), "{} deck at {y} below {p}", q.name) } } } }
}
