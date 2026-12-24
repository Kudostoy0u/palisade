//! Meshes of the sandbox, `sandbox/<name>`. Small things are made a little larger than life so they read from the shoulder camera (3.4 m).
use pal_core::mesh::*;
use pal_core::{math::*, *};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Drawn by index (`Sandbox::draw`).
/// What `Sandbox::draw` may name in this build. The last ones belong to items that pal_gear has not made yet; they count once `kinds::HELD` is set.
pub const NAMES: &[&str] = if crate::kinds::HELD { &ALL } else { ALL.split_at(ALL.len() - 2).0 };
const ALL: [&str; 57] = ["sandbox/apple", "sandbox/saltberry", "sandbox/tincap", "sandbox/cabbage", "sandbox/saltberry_bare", "clutter/gas_pump", "sandbox/pump_wreck", "sandbox/fuel_drum", "sandbox/drum_wreck",
    "sandbox/pan_a", "sandbox/pan_b", "sandbox/pan_c", "sandbox/brine_deck", "sandbox/salt_heap", "sandbox/cell", "sandbox/cell_broken",
    "sandbox/line_post", "sandbox/line_post_broken", "sandbox/line_cable", "sandbox/line_trolley",
    "gear/tide_rod", "gear/fish_sprat", "gear/fish_dab", "gear/fish_bream", "gear/fish_brass", "gear/fish_wireling", "gear/fish_char", "gear/fish_perch",
    "sandbox/rod_rack", "sandbox/lure", "sandbox/fish_line", "sandbox/foam", "sandbox/bead", "sandbox/cast_ring", "sandbox/cast_ring_no",
    "gear/pistol", "gear/smg", "gear/tac", "gear/ar", "gear/shield_small",
    "sandbox/cache_soil", "sandbox/cache_soil_1", "sandbox/cache_soil_2", "sandbox/cache_open", "sandbox/stake", "sandbox/stake_rag",
    // the broken roof of a fuel stop comes from pal_props, origins as `clutter/gas_canopy`
    "clutter/gas_canopy_roof", "clutter/gas_canopy_frame", "sandbox/grapple_cord", "sandbox/trampoline", "sandbox/trampoline_down", "sandbox/blowhole", "sandbox/fire", "sandbox/fire_burning", "sandbox/fire_burnt", "gear/grapple_hook", "gear/launch_pad"];
/// Made in pal_gear, like the seven fish that follow it in the order of `fish::SPECIES`.
pub const ROD: usize = 20;
pub const RACK_MESH: usize = 28;
/// float on the water; 1 m of line along +Z; one broken ring of radius 1; the marks only the angler sees while casting
pub const LURE: usize = 29;
pub const STRING: usize = 30;
/// The hook comes from pal_gear (origin at the eye, points along -Z); half a metre of line is ours.
pub const HOOK: usize = 55;
pub const CORD: usize = 48;
/// from pal_gear, origin bottom centre; ours: at rest and pushed down
pub const PAD: usize = 56;
pub const TRAMPOLINE: usize = 49;
pub const BLOWHOLE: usize = 51;
/// ready, burning, burnt down
pub const CAMP: usize = 52;
pub const FOAM: usize = 31;
pub const BEAD: usize = 32;
pub const RING: usize = 33;
pub const RING_NO: usize = 34;
/// mound, after one and two blows, open with the tin
pub const SOIL: usize = 40;
pub const STAKE: usize = 44;
pub const RAG: usize = 45;
pub const ROOF: usize = 46;
pub const FRAME: usize = 47;
pub const BARE: usize = 4;
pub const PUMP: usize = 5; // made by Props
pub const PUMP_WRECK: usize = 6;
pub const DRUM: usize = 7;
pub const DRUM_WRECK: usize = 8;
pub const PAN_A: usize = 9;
pub const PAN_B: usize = 10;
pub const PAN_C: usize = 11;
pub const DECK: usize = 12;
pub const HEAP: usize = 13;
pub const CELL: usize = 14;
pub const CELL_BROKEN: usize = 15;
pub const POST: usize = 16;
pub const POST_BROKEN: usize = 17;
/// 10 m along +Z
pub const CABLE: usize = 18;
pub const TROLLEY: usize = 19;
pub fn food_mesh(f: Food) -> usize { f as usize }

pub fn register(reg: &mut MeshRegistry) {
    crate::catch::register(reg); crate::cairn::register(reg); crate::bounce::register(reg); crate::fire::register(reg);
    for (n, m, far) in [(NAMES[0], apple(), 60.0), (NAMES[1], saltberry(true), 85.0), (NAMES[2], tincap(), 60.0), (NAMES[3], cabbage(), 80.0), (NAMES[4], saltberry(false), 85.0)] {
        let m = m.bake_ao(48, if n.ends_with("cabbage") { 0.1 } else { 0.35 }, true); let (a, b) = (m.simplified(0.45, 0.03), m.simplified(0.16, 0.08)); reg.add_lods(n, vec![(m, far * 0.16), (a, far * 0.4), (b, far)], vec![]);
    }
    for (n, m) in [(NAMES[PUMP_WRECK], pump_wreck()), (NAMES[DRUM], drum()), (NAMES[DRUM_WRECK], drum_wreck())] {
        let m = m.bake_ao(64, 0.6, true); let (a, b) = (m.simplified(0.45, 0.02), m.simplified(0.15, 0.06)); reg.add_lods(n, vec![(m, 16.0), (a, 45.0), (b, 260.0)], vec![]);
    }
    for (k, m) in [(POST, post(false)), (POST_BROKEN, post(true)), (TROLLEY, trolley())] { let m = m.bake_ao(48, 0.6, k != TROLLEY); let (a, b) = (m.simplified(0.4, 0.02), m.simplified(0.12, 0.08)); reg.add_lods(NAMES[k], vec![(m, 18.0), (a, 60.0), (b, 500.0)], vec![]); }
    let rope = |r: f32, n| tube(&[Vec3::ZERO, vec3(0.0, 0.0, 10.02)], &[r], n).paint(Mat::Rubber, [0x24, 0x28, 0x34]);
    // dark and dull: it has to stand out against the sky
    reg.add_lods(NAMES[CABLE], vec![(rope(0.028, 6), 30.0), (rope(0.036, 4), 90.0), (rope(0.06, 3), 500.0)], vec![]);
    let pans = crate::pool::PANS; use rayon::prelude::*; // the big ones side by side
    let v: Vec<(usize, MeshData, f32, bool)> = (0..7usize).into_par_iter().map(|i| match i { 0..=2 => (PAN_A + i, pan(pans[i].3, pans[i].4, i as u64), 1.0, true), 3 => (DECK, deck(), 1.2, true), 4 => (HEAP, heap(), 1.0, true), 5 => (CELL, cell(false), 0.5, false), _ => (CELL_BROKEN, cell(true), 0.5, false) }).collect();
    for (k, m, ao, big) in v { let old: Vec<([u8; 4], u8)> = m.verts.iter().map(|v| (v.col, v.emis)).collect(); let mut m = m.bake_ao(48, ao, true);
        // light does not get darker in a corner
        if m.verts.len() == old.len() { for (v, o) in m.verts.iter_mut().zip(old) { if o.1 > 0 { v.col = o.0 } } } let (a, b) = (m.simplified(0.4, 0.02), m.simplified(0.12, 0.08)); let d = if big { (30.0, 90.0, 900.0) } else { (14.0, 45.0, 220.0) }; reg.add_lods(NAMES[k], vec![(m, d.0), (a, d.1), (b, d.2)], vec![]); }
}
/// Bent leaf blade with a raised midrib, `nu` x `nv` quads, pointed or `round`: root at the origin, runs along +Z, rises by `lift`, then droops by `droop`. `w` = half width.
fn leaf((nu, nv, round): (usize, usize, bool), len: f32, w: f32, lift: f32, droop: f32, cup: f32, c: [u8; 3], tip: [u8; 3]) -> MeshData {
    let mut m = MeshData::new();
    for j in 0..=nv { let t = j as f32 / nv as f32; let hw = if round { w * (t.powf(0.6) * (1.0 - t.powi(5)).sqrt()).max(0.16) } else { w * (t * PI * 0.93 + 0.12).sin().max(0.05) * (1.0 - 0.15 * t) };
        for i in 0..=nu { let u = i as f32 / nu as f32 * 2.0 - 1.0; let wave = (t * 17.0 + u * 2.0).sin() * if round { 0.13 } else { 0.035 } * w * u.abs().max(t * t * 0.8); let y = lift * t - droop * t * t + cup * u * u * hw + wave - 0.06 * w * (1.0 - u.abs()).powi(4); let mut v = Vertex::new(vec3(u * hw, y, len * t), Vec3::Y, vec2(u * hw, len * t));
            let vein = (1.0 - u.abs()).powi(8) * 0.35 + ((t * 9.0 - u.abs() * 2.2).rem_euclid(1.0) < 0.14) as u8 as f32 * 0.12; let k = mix_rgb(mix_rgb(c, tip, t * t), [232, 236, 190], vein); v.col = [k[0], k[1], k[2], 255]; m.verts.push(v) } }
    let id = |i: usize, j: usize| (j * (nu + 1) + i) as u32;
    for j in 0..nv { for i in 0..nu { let (a, b, d, e) = (id(i, j), id(i + 1, j), id(i, j + 1), id(i + 1, j + 1)); m.idx.extend([a, d, b, b, d, e]) } }
    // an underside, so it is solid from below without a cutout material
    let n = m.verts.len() as u32; let back: Vec<Vertex> = m.verts.iter().map(|v| { let mut v = *v; v.pos[1] -= 0.0025; let k = mul_rgb([v.col[0], v.col[1], v.col[2]], 0.82); v.col = [k[0], k[1], k[2], 255]; v }).collect(); m.verts.extend(back);
    let f = m.idx.clone(); for t in f.chunks(3) { m.idx.extend([t[0] + n, t[2] + n, t[1] + n]) } m.smooth_normals(70.0)
}
/// Set the material, keep the colours the vertices have.
pub(crate) fn mat(m: MeshData, k: Mat) -> MeshData { let c: Vec<[u8; 4]> = m.verts.iter().map(|v| v.col).collect(); let mut m = m.paint(k, [255; 3]); for (v, c) in m.verts.iter_mut().zip(c) { v.col = c } m }
/// Recolour by position and normal.
pub(crate) fn tone(mut m: MeshData, f: impl Fn(Vec3, Vec3) -> [u8; 3]) -> MeshData { for v in &mut m.verts { let c = f(Vec3::from(v.pos), v.n()); v.col = [c[0], c[1], c[2], v.col[3]] } m }
/// Turns the texture of a plain `bbox` so that wood grain runs along its longest side.
pub(crate) fn grain(mut m: MeshData) -> MeshData { let (a, b) = m.bounds(); let s = b - a; let x = s.x > s.y && s.x > s.z; let z = !x && s.z > s.y; let n = (m.verts.len() / 6).max(1); for (i, v) in m.verts.iter_mut().enumerate() { let ax = i / n / 2; if x && ax != 0 || z && ax == 0 { v.uv = [v.uv[1], v.uv[0]] } } m }
pub(crate) fn rad(p: Vec3) -> f32 { (p.x * p.x + p.z * p.z).sqrt() }

fn apple() -> MeshData {
    let r = 0.066; // a big orchard apple, leaning on its side
    let p: Vec<Vec2> = (0..=18).map(|i| { let a = i as f32 / 18.0; let th = (a - 0.5) * PI; let x = if i == 0 || i == 18 { 0.0 } else { th.cos().max(0.0).powf(0.8) * (0.94 + 0.10 * a) };
        // hollows at the stem and at the flower end
        let y = th.sin() * 0.88 - 0.30 * (-x * x * 9.0).exp() * (a > 0.5) as u8 as f32 + 0.12 * (-x * x * 12.0).exp() * (a < 0.5) as u8 as f32; vec2(x * r, y * r) }).collect();
    let mut body = lathe(&p, 26); for v in &mut body.verts { let a = v.pos[2].atan2(v.pos[0]); let k = 1.0 + 0.028 * (a * 5.0).cos() * (0.5 - v.pos[1] / r).clamp(0.0, 1.0); v.pos[0] *= k; v.pos[2] *= k }
    let body = tone(body.paint(Mat::Plastic, [255; 3]), |p, _| { let a = p.z.atan2(p.x); let sun = smoothstep(-1.25, 0.1, (a - 0.6).cos() + 0.4 * noise3(p * 40.0, 3)); let streak = 0.5 + 0.5 * noise2(vec2((a * 4.0).sin() * 4.0, p.y * 18.0), 8); let c = mix_rgb([246, 204, 66], mix_rgb([222, 34, 26], [246, 96, 44], streak), sun);
        mix_rgb(c, [132, 122, 52], smoothstep(0.3, 0.6, p.y / r) * (1.0 - smoothstep(0.1, 0.5, rad(p) / r))) });
    let stem = tube(&[vec3(0.0, r * 0.45, 0.0), vec3(0.004, r * 0.9, 0.002), vec3(0.016, r * 1.3, 0.006)], &[0.0042, 0.0034, 0.0052], 7).paint(Mat::Bark, [122, 86, 52]);
    let lf = mat(leaf((4, 5, false), 0.075, 0.021, 0.018, 0.03, 0.5, [92, 138, 48], [128, 162, 62]), Mat::Fabric).ry(0.9).at(vec3(0.008, r * 1.02, 0.004));
    body.with(stem).with(lf).rz(0.5).rx(0.2).at(vec3(0.0, r * 0.93, 0.0))
}
/// Low cushion of thick grey-green leaves on red runners; the berries are coral beads with a pale bloom.
fn saltberry(full: bool) -> MeshData {
    let mut m = MeshData::new(); let mut g = Rng::new(77);
    for k in 0..13 { let a = k as f32 * 2.4 + g.range(-0.2, 0.2); let inner = k % 3 == 0; let len = if inner { g.range(0.1, 0.17) } else { g.range(0.22, 0.34) }; let d = vec3(a.cos(), 0.0, a.sin()); let top = if inner { g.range(0.2, 0.27) } else { g.range(0.09, 0.17) }; let end = d * len + Vec3::Y * top; let mid = d * len * 0.45 + Vec3::Y * top * 0.9;
        m.append(&tube(&[Vec3::ZERO, mid, end], &[0.008, 0.006, 0.004], 4).paint(Mat::Bark, [150, 74, 58]));
        for q in 0..6 { let t = 0.3 + q as f32 * 0.14; let p = mid * (2.0 * t * (1.0 - t)) + end * t * t; let side = if q % 2 == 0 { 1.0 } else { -1.0 }; let l = g.range(0.085, 0.12); let sh = g.range(0.84, 1.12);
            m.append(&mat(leaf((2, 3, false), l, l * 0.4, 0.035, 0.012, 0.7, mul_rgb([122, 158, 112], sh), mul_rgb([170, 196, 138], sh)), Mat::Fabric).rx(-0.4).ry(FRAC_PI_2 - a + side * 0.95).at(p)); }
        // the same numbers are drawn with and without berries: a picked bush keeps its shape
        for q in 0..3 { let o = vec3(g.range(-1.0, 1.0), g.range(-0.6, 0.8), g.range(-1.0, 1.0)) * 0.034; let r = g.range(0.022, 0.028); let ripe = g.f(); if !full || k % 2 == 1 { continue }
            let b = tone(sphere(r, 8).paint(Mat::Plastic, [255; 3]), |_, n| mix_rgb(mix_rgb([244, 122, 84], [218, 60, 52], ripe), [252, 218, 194], (n.y - 0.3).max(0.0) * 0.6)); m.append(&b.at(end + Vec3::Y * 0.03 + o + d * 0.012 * (q % 3) as f32)); } }
    for v in &mut m.verts { v.wind = (v.pos[1] * 260.0).clamp(0.0, 70.0) as u8 } m
}
/// A family of three: pale stalk with a skirt, wide cap that shines like dull tin with a rust rim.
fn tincap() -> MeshData {
    let one = |h: f32, r: f32, seed: u32| { let st = lathe(&[vec2(0.0, -0.02), vec2(r * 0.34, -0.02), vec2(r * 0.3, h * 0.1), vec2(r * 0.19, h * 0.45), vec2(r * 0.2, h * 0.85), vec2(0.0, h * 0.86)], 14); let st = tone(st.paint(Mat::Plaster, [255; 3]), |p, _| mix_rgb([196, 176, 142], [244, 234, 212], smoothstep(0.0, h * 0.5, p.y)));
        let skirt = lathe(&[vec2(r * 0.2, h * 0.62), vec2(r * 0.42, h * 0.56), vec2(r * 0.4, h * 0.585), vec2(r * 0.2, h * 0.67)], 14).paint(Mat::Plaster, [238, 226, 200]);
        let cap = lathe(&[vec2(r * 0.18, h * 0.8), vec2(r * 0.7, h * 0.79), vec2(r * 0.98, h * 0.76), vec2(r, h * 0.79), vec2(r * 0.93, h * 0.9), vec2(r * 0.72, h * 1.03), vec2(r * 0.42, h * 1.12), vec2(r * 0.16, h * 1.17), vec2(0.0, h * 1.18)], 26);
        let cap = tone(cap.paint(Mat::MetalPainted, [255; 3]), |p, n| { let d = rad(p) / r; let a = p.z.atan2(p.x); if n.y < -0.3 { return if (a * 14.0).sin() > 0.2 { [216, 190, 158] } else { [168, 134, 106] } }
            let c = mix_rgb(mix_rgb([172, 190, 198], [122, 146, 164], d), [186, 98, 58], smoothstep(0.8, 1.0, d + 0.1 * noise2(vec2(a.cos(), a.sin()) * 3.0, seed))); if noise3(p * 34.0, seed) > 0.42 && n.y > 0.4 { [236, 232, 218] } else { c } });
        st.with(skirt).with(cap.rx(0.12)) };
    one(0.15, 0.085, 3).rz(0.05).with(one(0.1, 0.06, 5).rz(-0.22).ry(0.7).at(vec3(0.085, 0.0, 0.05))).with(one(0.065, 0.038, 9).rx(-0.25).at(vec3(-0.07, 0.0, 0.055)))
}
fn cabbage() -> MeshData {
    let mut m = MeshData::new(); let mut g = Rng::new(31);
    let heart = tone(sphere(0.13, 22).scaled(vec3(1.0, 0.92, 1.0)).displace(0.006, 26.0, 3).paint(Mat::Fabric, [255; 3]), |p, _| { let a = p.z.atan2(p.x); let vein = ((a * 7.0 + noise3(p * 14.0, 2) * 1.4).sin().abs() < 0.13) as u8 as f32; mix_rgb(mix_rgb([172, 202, 116], [222, 234, 170], smoothstep(0.0, 0.1, p.y)), [238, 242, 206], vein * 0.2) }).at(Vec3::Y * 0.14); m.append(&heart);
    // inner leaves hug the heart, outer ones lie open
    for (n, len, w, tilt, r, y, c) in [(4, 0.17, 0.13, 1.0f32, 0.1, 0.035, [178u8, 208, 122]), (5, 0.235, 0.165, 0.66, 0.085, 0.02, [146, 188, 108]), (6, 0.28, 0.18, 0.26, 0.06, 0.012, [112, 164, 104])] {
        for k in 0..n { let a = k as f32 / n as f32 * TAU + g.range(-0.15, 0.15) + len * 9.0; let s = g.range(0.9, 1.1); let sh = g.range(0.9, 1.08);
            let l = mat(leaf((6, 6, true), len * s, w * s, 0.0, -0.10 + 0.16 * (1.0 - tilt), 0.42, mul_rgb(c, sh), mul_rgb(mix_rgb(c, [178, 200, 150], 0.45), sh)), Mat::Fabric); m.append(&l.rx(-tilt).at(vec3(0.0, y, r)).ry(a)); } }
    m
}

// ---------------- fuel ----------------
const CORAL: [u8; 3] = [0xEE, 0x63, 0x45]; const CREAM: [u8; 3] = [0xE9, 0xDD, 0xC3]; const INK: [u8; 3] = [0x26, 0x34, 0x5A]; const AMBER: [u8; 3] = [0xD9, 0x99, 0x3A]; const SOOT: [u8; 3] = [44, 41, 42];
/// Black toward the fire, paint left where it did not reach, rust between.
fn charred(m: MeshData, keep: f32, seed: u32) -> MeshData { burnt(m, keep, seed, [116, 66, 44]) }
fn burnt(m: MeshData, keep: f32, seed: u32, rust: [u8; 3]) -> MeshData { let mut m = m; for v in &mut m.verts { let p = Vec3::from(v.pos); let n = noise3(p * 6.0, seed) * 0.6 + noise3(p * 19.0, seed + 1) * 0.4 + keep; let c = [v.col[0], v.col[1], v.col[2]]; let c = mix_rgb(SOOT, mix_rgb(rust, mul_rgb(c, 0.75), smoothstep(0.25, 0.5, n)), smoothstep(-0.15, 0.2, n)); v.col = [c[0], c[1], c[2], v.col[3]] } m }
/// 200 litre drum: rolled ribs, recessed lid with two bungs, clipped cream label with the fuel mark.
fn drum() -> MeshData {
    let r = 0.3; let mut p = vec![vec2(0.0, 0.025), vec2(r - 0.03, 0.025), vec2(r - 0.025, 0.0), vec2(r + 0.004, 0.0), vec2(r + 0.006, 0.022), vec2(r - 0.004, 0.034)];
    for y in [0.3f32, 0.61] { p.extend([vec2(r - 0.004, y - 0.034), vec2(r - 0.004, y - 0.028), vec2(r + 0.009, y - 0.012), vec2(r + 0.009, y + 0.012), vec2(r - 0.004, y + 0.028), vec2(r - 0.004, y + 0.034)]) }
    p.extend([vec2(r - 0.004, 0.878), vec2(r + 0.006, 0.89), vec2(r + 0.004, 0.912), vec2(r - 0.025, 0.912), vec2(r - 0.03, 0.885), vec2(0.0, 0.885)]);
    let body = tone(lathe(&p, 28).paint(Mat::MetalPainted, [255; 3]), |p, n| { let c = if (0.33..0.58).contains(&p.y) { CREAM } else { CORAL }; let c = if (p.y - 0.3).abs() < 0.031 || (p.y - 0.61).abs() < 0.031 { mul_rgb(INK, 1.1) } else { c };
        // scuffed rims, dust at the foot
        let w = smoothstep(0.35, 0.6, noise3(p * 23.0, 5) + if n.y.abs() > 0.3 && rad(p) > 0.28 { 0.25 } else { 0.0 }); mix_rgb(mix_rgb(c, [150, 142, 134], w * 0.7), [150, 126, 96], (1.0 - p.y * 7.0).max(0.0) * 0.4) });
    let bung = |x: f32, z: f32, r: f32| cylinder(r, r * 0.92, 0.026, 10, 0.004).paint(Mat::MetalBare, [196, 200, 204]).at(vec3(x, 0.89, z));
    // the mark: a drop cut by one clipped corner, twice, so it is seen from both sides
    let mark = |a: f32| { let q = [vec2(0.0, 0.085), vec2(-0.052, 0.0), vec2(-0.046, -0.05), vec2(-0.018, -0.075), vec2(0.022, -0.075), vec2(0.056, -0.038), vec2(0.05, 0.004)]; extrude(&q, 0.012, 0.0).paint(Mat::MetalPainted, INK).at(vec3(0.0, 0.455, r + 0.001)).ry(a) };
    body.with(bung(0.15, 0.08, 0.034)).with(bung(-0.17, -0.06, 0.02)).with(mark(0.0)).with(mark(PI))
}
/// Burst open along a seam and thrown on its side.
fn drum_wreck() -> MeshData {
    let n = 30; let mut m = MeshData::new(); let rows = [0.0f32, 0.12, 0.3, 0.46, 0.61, 0.76, 0.9];
    for (j, y) in rows.iter().enumerate() { for i in 0..=n { let t = i as f32 / n as f32; let open = 0.5 + 1.5 * (y * 3.3).sin().max(0.0); let a = open * 0.5 + t * (TAU - open); let edge = (1.0 - (t * 2.0 - 1.0).abs() * 1.0).min(1.0); let curl = (1.0 - smoothstep(0.0, 0.2, edge)) * (0.1 + 0.09 * hash2(j as i32, (t > 0.5) as i32, 3)); let r = 0.3 + curl + 0.018 * noise2(vec2(t * 9.0, y * 7.0), 4) + if j == 2 || j == 4 { 0.008 } else { 0.0 };
        let p = vec3(a.cos() * r, *y + 0.03 * noise2(vec2(t * 22.0, j as f32), 9) * (1.0 - edge), a.sin() * r); let mut v = Vertex::new(p, vec3(a.cos(), 0.0, a.sin()), vec2(t * 1.9, *y)); let c = if (0.33..0.58).contains(y) { CREAM } else { CORAL }; v.col = [c[0], c[1], c[2], 255]; m.verts.push(v) } }
    let w = n as u32 + 1; for j in 0..rows.len() as u32 - 1 { for i in 0..n as u32 { let (a, b, c, d) = (j * w + i, j * w + i + 1, (j + 1) * w + i, (j + 1) * w + i + 1); m.idx.extend([a, c, b, b, c, d]) } }
    // inside skin
    let k = m.verts.len() as u32; let inner: Vec<Vertex> = m.verts.iter().map(|v| { let mut v = *v; v.pos[0] *= 0.975; v.pos[2] *= 0.975; v.col = [60, 52, 50, 255]; v }).collect(); let f = m.idx.clone(); m.verts.extend(inner); for t in f.chunks(3) { m.idx.extend([t[0] + k, t[2] + k, t[1] + k]) }
    let shell = charred(mat(m.smooth_normals(50.0), Mat::MetalPainted), 0.3, 11); let lid = charred(cylinder(0.29, 0.29, 0.03, 24, 0.008).paint(Mat::MetalPainted, CORAL), 0.45, 13);
    shell.at(vec3(0.0, -0.45, 0.0)).ry(0.5).rz(FRAC_PI_2 - 0.05).at(vec3(0.0, 0.29, 0.0)).with(lid.rz(0.16).at(vec3(0.42, 0.03, -0.62)))
}
/// What is left on the plinth: torn cabinet walls, the pump block, one bent door on the ground.
fn pump_wreck() -> MeshData {
    // a plinth of small tiles, so the scorch has somewhere to go
    let mut m = MeshData::new(); for i in 0..5 { for k in 0..4 { m.append(&burnt(bbox(vec3(0.281, 0.26, 0.251), 0.006, 1).at(vec3((i as f32 - 2.0) * 0.28, 0.03, (k as f32 - 1.5) * 0.25)).paint(Mat::Concrete, [0xC4, 0xBF, 0xB4]), (((i as f32 - 2.0) * 0.5).hypot((k as f32 - 1.5) * 0.6) - 0.62) * 0.8, 3, [112, 106, 100])); } }
    // four walls with ragged tops
    let wall = |w: f32, h: f32, seed: u32| { let mut q = vec![vec2(-w * 0.5, 0.0), vec2(w * 0.5, 0.0)]; for i in 0..=9 { let t = i as f32 / 9.0; q.push(vec2(w * (0.5 - t), h * (0.5 + 0.62 * hash2(i, 0, seed)) * (0.75 + 0.25 * (t * PI).cos().abs()))) } extrude(&q, 0.03, 0.0).paint(Mat::MetalPainted, if seed % 2 == 0 { AMBER } else { INK }) };
    for (w, h, x, z, a, t, s) in [(0.74, 0.55, 0.0, 0.225, 0.0f32, 0.16f32, 2u32), (0.74, 0.34, 0.0, -0.225, PI, 0.3, 3), (0.45, 0.7, 0.355, 0.0, FRAC_PI_2, 0.1, 4), (0.45, 0.42, -0.355, 0.0, -FRAC_PI_2, 0.35, 5)] { m.append(&charred(wall(w, h, s).rx(t), 0.1, s).ry(a).at(vec3(x, 0.16, z))); }
    m.append(&charred(bbox(vec3(0.34, 0.24, 0.26), 0.02, 2).paint(Mat::MetalBare, [150, 154, 158]), 0.1, 21).ry(0.3).at(vec3(0.04, 0.27, 0.0)));
    for (x, z, h, b) in [(-0.16, 0.06, 0.62, 0.12), (0.12, -0.08, 0.48, -0.16), (0.2, 0.09, 0.36, 0.05)] { m.append(&charred(tube(&[vec3(x, 0.15, z), vec3(x, h * 0.7, z), vec3(x + b, h, z + b * 0.4), vec3(x + b * 1.8, h * 1.04, z + b)], &[0.02, 0.02, 0.018, 0.022], 8).paint(Mat::MetalBare, [160, 140, 120]), 0.0, 31)); }
    // the door and a length of hose where the blast left them
    let door = extrude(&[vec2(-0.3, -0.42), vec2(0.3, -0.42), vec2(0.3, 0.3), vec2(0.17, 0.43), vec2(-0.3, 0.43)], 0.03, 0.006).paint(Mat::MetalPainted, AMBER); let mut door = door; for v in &mut door.verts { v.pos[2] += 0.16 * v.pos[1] * v.pos[1] + 0.03 * v.pos[0] } m.append(&charred(door.smooth_normals(40.0), 0.3, 41).rx(-1.42).ry(0.5).at(vec3(0.34, 0.06, -0.98)));
    m.append(&tube(&[vec3(-0.45, 0.17, 0.3), vec3(-0.75, 0.05, 0.42), vec3(-1.0, 0.025, 0.2), vec3(-0.92, 0.025, -0.15), vec3(-0.7, 0.03, -0.3)], &[0.02], 8).paint(Mat::Rubber, [42, 45, 56])); m
}

// ---------------- brine works ----------------
const SALT: [u8; 3] = [244, 242, 236]; const CYAN: [u8; 3] = [0x58, 0xD6, 0xE8]; const PLANK: [u8; 3] = [0xC2, 0xA0, 0x78]; const ZINC: [u8; 3] = [0xB9, 0xC4, 0xC6];
/// Grains and crusts of salt around `p`.
fn salt(g: &mut Rng, p: Vec3, r: f32) -> MeshData { let s = vec3(g.range(0.8, 1.6), g.range(0.35, 0.6), g.range(0.8, 1.3)) * r; tone(sphere(1.0, 6).scaled(s).ry(g.f() * TAU).paint(Mat::Plaster, SALT), |_, n| mix_rgb([206, 220, 224], SALT, 0.5 + n.y * 0.5)).at(p) }
/// Still brine: deep and bright in the middle, pale and grown over with salt lace at the edge. `clip` = size of the missing corner at +x, -z.
fn brine(w: f32, d: f32, y: f32, clip: f32, seed: u32) -> MeshData {
    let (nx, nz) = ((w / 0.4).ceil() as usize, (d / 0.4).ceil() as usize); let mut m = MeshData::new();
    for j in 0..=nz { for i in 0..=nx { let mut p = vec2((i as f32 / nx as f32 - 0.5) * w, (j as f32 / nz as f32 - 0.5) * d); let over = p.x - w * 0.5 - (p.y + d * 0.5) + clip; if over > 0.0 { p += vec2(-over, over) * 0.5 }
        let mut edge = (w * 0.5 - p.x.abs()).min(d * 0.5 - p.y.abs()); if clip > 0.0 { edge = edge.min((w * 0.5 - p.x + p.y + d * 0.5 - clip) * 0.707) } let lace = noise2(p * 1.9, seed) * 0.6 + noise2(p * 4.3, seed + 1) * 0.4; let k = saturate(1.0 - edge.max(0.0) / 0.8 + lace * 0.7);
        let mut v = Vertex::new(vec3(p.x, y + 0.004 * lace, p.y), vec3(lace * 0.05, 1.0, noise2(p * 2.7, seed + 2) * 0.05).normalize(), p); let deep = saturate(edge / (w.min(d) * 0.42)); let c = mix_rgb(mix_rgb(mix_rgb([70, 190, 205], [10, 84, 122], deep), [96, 206, 214], saturate(lace * 1.2)), [226, 240, 234], k * k); v.col = [c[0], c[1], c[2], 255]; v.emis = lerp(lerp(34.0, 20.0, deep), 4.0, k) as u8; m.verts.push(v) } }
    for j in 0..nz { for i in 0..nx { let w = nx + 1; let (a, b, c, e) = ((j * w + i) as u32, (j * w + i + 1) as u32, ((j + 1) * w + i) as u32, ((j + 1) * w + i + 1) as u32); m.idx.extend([a, c, b, b, c, e]) } }
    let old: Vec<(u8, Vec3)> = m.verts.iter().map(|v| (v.emis, v.n())).collect(); let mut m = mat(m, Mat::Plastic); for (v, o) in m.verts.iter_mut().zip(old) { v.emis = o.0; v.set_n(o.1) } m
}
/// Low basin of salt-bleached planks between stakes, crusted white along the water line.
fn pan(w: f32, d: f32, seed: u64) -> MeshData {
    let mut g = Rng::new(900 + seed); let (x, z, c, h) = (w * 0.5, d * 0.5, crate::pool::CLIP, crate::pool::RIM); let level = crate::pool::LEVEL; let mut m = brine(w - 0.9, d - 0.9, level, c - 0.3, seed as u32 * 7 + 1);
    let q = [vec2(-x, -z), vec2(x - c, -z), vec2(x, -z + c), vec2(x, z), vec2(-x, z)];
    for i in 0..5 { let (a, b) = (q[i], q[(i + 1) % 5]); let dir = (b - a).normalize(); let inn = vec2(-dir.y, dir.x); let len = a.distance(b); let yaw = -dir.y.atan2(dir.x); let n = (len / 1.9).round().max(1.0) as i32;
        // two skins of planks with rammed salt between them
        for k in 0..n { let l = len / n as f32; let mid = a + dir * (k as f32 + 0.5) * l; for (off, ht) in [(0.06f32, h), (0.44, h - 0.02)] { for r in 0..2 { let p = mid + inn * off; let y = ht * (0.25 + 0.5 * r as f32); let sh = g.range(0.86, 1.06); m.append(&grain(bbox(vec3(l - 0.014, ht * 0.5 - 0.012, 0.11), 0.012, 1)).paint(Mat::WoodRough, mul_rgb(mix_rgb(PLANK, [226, 220, 208], 0.2 + 0.45 * (1 - r) as f32), sh * if g.chance(0.18) { 0.72 } else { 1.0 })).rz(g.range(-0.004, 0.004)).ry(yaw).at(vec3(p.x, y, p.y))); } } }
        let mid = a + dir * len * 0.5 + inn * 0.25; m.append(&tone(bbox(vec3(len - 0.1, 0.1, 0.3), 0.03, 2).paint(Mat::Plaster, SALT), |p, _| mix_rgb(SALT, [214, 206, 190], saturate(0.5 + noise3(p * 5.0, 3)))).ry(yaw).at(vec3(mid.x, h - 0.065, mid.y)));
        for k in 0..=n { let p = a + dir * (k as f32 / n as f32 * len).clamp(0.12, len - 0.12) - inn * 0.03; m.append(&bbox(vec3(0.13, h + 0.16, 0.13), 0.02, 1).paint(Mat::WoodRough, mul_rgb(PLANK, g.range(0.7, 0.85))).ry(yaw + g.range(-0.06, 0.06)).at(vec3(p.x, (h + 0.16) * 0.5 - 0.06, p.y))); }
        let mut t = 0.3; while t < len - 0.3 { let p = a + dir * t + inn * (0.5 + g.range(0.0, 0.05)); let y = level + g.range(-0.01, 0.03); let r = g.range(0.05, 0.1); m.append(&salt(&mut g, vec3(p.x, y, p.y), r)); if g.chance(0.4) { let p = a + dir * t + inn * g.range(-0.12, 0.3); let y = if g.chance(0.6) { h - 0.01 } else { 0.0 }; let r = g.range(0.05, 0.13); m.append(&salt(&mut g, vec3(p.x, y, p.y), r)); } t += g.range(0.3, 0.6) } }
    // rafts of salt, and a rake left across the rim
    for _ in 0..(w * d / 9.0) as i32 { let p = vec2(g.range(-1.0, 1.0) * (x - 1.4), g.range(-1.0, 1.0) * (z - 1.4)); let r = g.range(0.1, 0.24); if p.x - p.y > x + z - c - 1.6 { continue } m.append(&salt(&mut g, vec3(p.x, level - 0.01, p.y), r)); }
    m.append(&stain(w, d, seed as u32));
    let rake = tube(&[vec3(0.0, 0.0, -1.3), vec3(0.0, 0.02, 1.3)], &[0.022], 6).paint(Mat::WoodRough, PLANK).with(bbox(vec3(0.8, 0.16, 0.03), 0.006, 1).paint(Mat::WoodRough, mul_rgb(PLANK, 0.8)).at(vec3(0.0, -0.04, -1.32))); m.with(rake.ry(0.5).at(vec3(-x + 1.7, h + 0.1, z - 0.9)))
}
fn heap() -> MeshData {
    let p: Vec<Vec2> = (0..=9).map(|i| { let t = i as f32 / 9.0; vec2(1.75 * (1.0 - t).powf(0.8), 1.35 * t.powf(1.15) - 0.04) }).collect(); let m = lathe(&p, 30).displace(0.09, 1.7, 5).displace(0.025, 7.0, 6).smooth_normals(40.0);
    let mut m = tone(m.paint(Mat::Plaster, SALT), |p, n| mix_rgb(mix_rgb([196, 214, 222], SALT, saturate(n.y * 1.3)), [222, 208, 184], (1.0 - p.y * 5.0).max(0.0) * 0.5)); let mut g = Rng::new(5); for _ in 0..22 { let a = g.f() * TAU; let r = g.range(1.45, 2.1); m.append(&salt(&mut g, vec3(a.cos() * r, 0.01, a.sin() * r), 0.07)); }
    // a shovel stands in it
    m.append(&tube(&[vec3(0.35, 0.75, 0.2), vec3(0.75, 1.9, 0.32)], &[0.02], 6).paint(Mat::WoodRough, PLANK)); m.append(&bbox(vec3(0.2, 0.03, 0.03), 0.008, 1).paint(Mat::MetalPainted, CORAL).at(vec3(0.75, 1.9, 0.32))); m
}
/// Tall glass cylinder in hoops of dark steel; brine glows up through it.
fn column(seed: u32) -> MeshData {
    let mut m = lathe(&[vec2(0.0, 0.0), vec2(0.98, 0.0), vec2(0.98, 0.34), vec2(0.86, 0.46), vec2(0.0, 0.46)], 24).paint(Mat::MetalPainted, INK);
    let mut core: Vec<Vec2> = (0..=12).map(|i| vec2(0.82, 0.46 + 0.35 * i as f32)).collect(); core.push(vec2(0.82, 4.98)); core.push(vec2(0.0, 4.98)); let mut core = tone(lathe(&core, 24).paint(Mat::Plastic, [255; 3]), |p, _| { let n = noise3(vec3(p.x * 1.6, p.y * 0.8, p.z * 1.6), seed); mix_rgb([30, 156, 190], mix_rgb(CYAN, [214, 250, 246], 0.4), saturate((p.y - 0.46) / 5.2 + n * 0.5)) }); for v in &mut core.verts { v.emis = lerp(45.0, 110.0, saturate(v.pos[1] / 4.7)) as u8 } m.append(&core);
    // beads of gas against the glass
    let mut g = Rng::new(seed as u64 + 40); for _ in 0..26 { let a = g.f() * TAU; let y = g.range(0.7, 4.6); let r = g.range(0.025, 0.06); let mut b = sphere(r, 6).paint(Mat::Plastic, [226, 252, 250]).at(vec3(a.cos() * 0.81, y, a.sin() * 0.81)); for v in &mut b.verts { v.emis = 170 } m.append(&b); }
    let ring = |r0: f32, r1: f32, y0: f32, y1: f32, k: Mat, c: [u8; 3]| lathe(&[vec2(r0, y0), vec2(r1, y0), vec2(r1, y1), vec2(r0, y1)], 24).paint(k, c); for y in [1.35f32, 2.55, 3.75] { m.append(&ring(0.83, 0.89, y - 0.05, y + 0.05, Mat::MetalPainted, INK)); }
    for k in 0..4 { let a = k as f32 * FRAC_PI_2 + 0.785; m.append(&tube(&[vec3(a.cos() * 0.93, 0.3, a.sin() * 0.93), vec3(a.cos() * 0.93, 5.05, a.sin() * 0.93)], &[0.03], 6).paint(Mat::MetalBare, ZINC)); }
    m.append(&lathe(&[vec2(0.0, 4.96), vec2(0.99, 4.96), vec2(1.0, 5.1), vec2(0.7, 5.32), vec2(0.2, 5.42), vec2(0.2, 5.55), vec2(0.0, 5.56)], 24).paint(Mat::MetalPainted, CREAM)); m.append(&ring(0.98, 1.02, 5.0, 5.07, Mat::MetalPainted, CORAL)); m
}
/// Timber deck with the open vat, three brine columns behind it, and the two channels that feed the pans.
fn deck() -> MeshData {
    use crate::pool::{DECK as H, LEVEL, RIM, VAT_SIZE}; let mut g = Rng::new(61); let mut m = MeshData::new(); let wood = |m: MeshData, k: f32| m.paint(Mat::WoodRough, mul_rgb(PLANK, k));
    for i in 0..22 { let x = -3.82 + i as f32 * 0.364; m.append(&wood(grain(bbox(vec3(0.35, 0.07, 6.0 + g.range(-0.06, 0.06)), 0.01, 1)), g.range(0.86, 1.08)).at(vec3(x, H - 0.035, g.range(-0.02, 0.02)))); }
    for z in [-2.6f32, 0.0, 2.6] { m.append(&wood(grain(bbox(vec3(8.0, 0.2, 0.16), 0.015, 1)), 0.72).at(vec3(0.0, H - 0.17, z))); }
    for x in [-3.6f32, 0.0, 3.6] { for z in [-2.6f32, 2.6] { m.append(&wood(grain(bbox(vec3(0.28, H, 0.28), 0.025, 2)), 0.78).at(vec3(x, H * 0.5 - 0.1, z))); m.append(&bbox(vec3(0.44, 0.24, 0.44), 0.03, 2).paint(Mat::Concrete, [0xC4, 0xBF, 0xB4]).at(vec3(x, 0.04, z))); for s in [-1.0f32, 1.0] { if (x + s * 0.9).abs() < 4.0 { m.append(&wood(tube(&[vec3(x, H - 1.05, z), vec3(x + s * 0.85, H - 0.2, z)], &[0.055], 5), 0.7)); } } } }
    // vat: planks bound with two steel bands
    let (w, d) = VAT_SIZE; m.append(&brine(w - 0.5, d - 0.5, H + LEVEL, 0.0, 77)); for (c, s) in [(vec3(0.0, 0.0, d * 0.5 - 0.15), vec3(w, RIM, 0.3)), (vec3(0.0, 0.0, -d * 0.5 + 0.15), vec3(w, RIM, 0.3)), (vec3(w * 0.5 - 0.15, 0.0, 0.0), vec3(0.3, RIM, d - 0.6)), (vec3(-w * 0.5 + 0.15, 0.0, 0.0), vec3(0.3, RIM, d - 0.6))] { let c = c + Vec3::Y * (H + RIM * 0.5); m.append(&wood(grain(bbox(s, 0.025, 2)), 1.0).at(c)); for y in [-0.12f32, 0.12] { m.append(&bbox(vec3(s.x + 0.03, 0.05, s.z + 0.03), 0.004, 1).paint(Mat::MetalPainted, INK).at(c + Vec3::Y * y)); } }
    let mut t = -w * 0.5 + 0.4; while t < w * 0.5 - 0.3 { for s in [-1.0f32, 1.0] { m.append(&salt(&mut g, vec3(t, H + LEVEL + 0.01, s * (d * 0.5 - 0.31)), 0.07)); } t += g.range(0.25, 0.5) }
    // stairs, stringers, handrail
    for i in 0..5 { let h = H - 0.5 * (i + 1) as f32 + 0.02; m.append(&wood(grain(bbox(vec3(0.72, 0.08, 1.8), 0.012, 1)), g.range(0.9, 1.05)).at(vec3(4.35 + i as f32 * 0.7, h - 0.04, 0.9))); } for z in [0.05f32, 1.75] { m.append(&wood(tube(&[vec3(3.95, H - 0.2, z), vec3(7.5, -0.1, z)], &[0.09], 4), 0.7)); }
    for (x, z) in [(-3.9f32, -2.9f32), (-3.9, 0.0), (-3.9, 2.9), (3.9, 2.9), (3.9, -0.3), (3.9, -2.9)] { m.append(&bbox(vec3(0.09, 1.0, 0.09), 0.012, 1).paint(Mat::MetalPainted, INK).at(vec3(x, H + 0.5, z))); } for (a, b) in [((-3.9f32, -2.9f32), (-3.9f32, 2.9f32)), ((3.9, -2.9), (3.9, -0.3)), ((-3.9, 2.9), (3.9, 2.9))] { for y in [0.55f32, 0.97] { m.append(&tube(&[vec3(a.0, H + y, a.1), vec3(b.0, H + y, b.1)], &[if y > 0.6 { 0.035 } else { 0.022 }], 6).paint(Mat::MetalPainted, if y > 0.6 { CORAL } else { INK })); } }
    for (k, x) in [-2.9f32, 0.0, 2.9].into_iter().enumerate() { m.append(&column(k as u32 * 3 + 1).at(vec3(x, 0.0, 4.3))); m.append(&tube(&[vec3(x, 4.2, 3.5), vec3(x, 4.2, 2.6), vec3(x, 3.7, 2.1), vec3(x, H + 0.55, 1.9)], &[0.1], 10).paint(Mat::MetalPainted, CREAM)); m.append(&lathe(&[vec2(0.1, -0.05), vec2(0.14, -0.05), vec2(0.14, 0.05), vec2(0.1, 0.05)], 10).paint(Mat::MetalPainted, CORAL).at(vec3(x, H + 0.6, 1.9))); }
    // channels on trestles: bright brine runs in them and falls into the pans
    for s in [-1.0f32, 1.0] { let (a, e) = (vec3(s * 3.0, 2.35, -3.0), vec3(s * 5.6, 0.95, -6.6)); let l = e - a; let q = crate::pool::along(l); let n = l.length(); let mid = (a + e) * 0.5; m.append(&wood(grain(bbox(vec3(0.5, 0.05, n), 0.008, 1)), 0.85).rot(q).at(mid - Vec3::Y * 0.1)); for k in [-1.0f32, 1.0] { m.append(&wood(grain(bbox(vec3(0.05, 0.26, n), 0.008, 1)), 0.95).at(vec3(k * 0.24, 0.0, 0.0)).rot(q).at(mid)); }
        let mut run = brine(0.42, n - 0.05, 0.02, 0.0, 9).rot(q).at(mid); for v in &mut run.verts { let c = mix_rgb([v.col[0], v.col[1], v.col[2]], CYAN, 0.6); v.col = [c[0], c[1], c[2], 255]; v.emis = 80 } m.append(&run);
        let fall = [e, e + vec3(s * 0.16, -0.16, -0.22), e + vec3(s * 0.24, -0.62, -0.3)]; let mut f = loft(&fall, |i, t| vec2(t.cos() * (0.18 - 0.03 * i as f32), t.sin() * 0.03), 8).paint(Mat::Plastic, [190, 244, 246]); for v in &mut f.verts { v.emis = 80 } m.append(&f);
        let p = a.lerp(e, 0.62); for k in [-0.3f32, 0.3] { m.append(&wood(tube(&[vec3(p.x + k * 0.6, p.y - 0.12, p.z), vec3(p.x + k * 1.6, -0.1, p.z)], &[0.055], 5), 0.7)); } }
    m
}
/// Knee-high hexagonal cell in a zinc cradle: a small one of what stands behind the deck. Broken: the cradle, shards and a stain.
fn cell(broken: bool) -> MeshData {
    let hexa = |r: f32, y0: f32, y1: f32| lathe(&[vec2(0.0, y0), vec2(r - 0.012, y0), vec2(r, y0 + 0.012), vec2(r, y1 - 0.012), vec2(r - 0.012, y1), vec2(0.0, y1)], 6).smooth_normals(20.0);
    let mut m = hexa(0.28, 0.0, 0.14).paint(Mat::MetalBare, ZINC).with(hexa(0.285, 0.05, 0.085).paint(Mat::MetalPainted, INK)); let mut g = Rng::new(3);
    for k in 0..if broken { 2 } else { 3 } { let a = k as f32 * TAU / 3.0 + 0.52; let (c, s) = (a.cos() * 0.262, a.sin() * 0.262); let bend = if broken { 1.5 } else { 1.0 }; m.append(&tube(&[vec3(c, 0.1, s), vec3(c, 0.5, s), vec3(c * bend, if broken { 0.68 } else { 0.8 }, s)], &[0.022], 6).paint(Mat::MetalBare, ZINC)); }
    if broken { let mut pud = brine(1.1, 1.0, 0.012, 0.3, 21); for v in &mut pud.verts { let p = Vec3::from(v.pos); let r = 0.4 + 0.13 * noise2(vec2(p.x, p.z) * 4.0, 2); let l = rad(p); if l > r { v.pos[0] *= r / l; v.pos[2] *= r / l } v.emis = 40 } m.append(&pud); for _ in 0..9 { let a = g.f() * TAU; let r = g.range(0.12, 0.6); let h = g.range(0.07, 0.2); m.append(&extrude(&[vec2(-0.05, 0.0), vec2(0.06, 0.0), vec2(0.02, h)], 0.012, 0.0).paint(Mat::Plastic, [176, 232, 238]).rx(g.range(-1.4, 0.5)).ry(g.f() * TAU).at(vec3(a.cos() * r, 0.03, a.sin() * r))); } return m }
    let mut core = hexa(0.2, 0.14, 0.74).paint(Mat::Plastic, CYAN); for v in &mut core.verts { let t = saturate((v.pos[1] - 0.14) / 0.6); let c = mix_rgb([40, 178, 206], [200, 248, 246], t); v.col = [c[0], c[1], c[2], 255]; v.emis = lerp(90.0, 170.0, t) as u8 } m.append(&core);
    for y in [0.33f32, 0.52] { m.append(&hexa(0.235, y, y + 0.035).paint(Mat::MetalPainted, INK)); } m.append(&hexa(0.28, 0.74, 0.84).paint(Mat::MetalPainted, CREAM)); m.append(&hexa(0.287, 0.765, 0.79).paint(Mat::MetalPainted, CORAL)); m.append(&tube(&[vec3(-0.12, 0.84, 0.0), vec3(-0.1, 0.92, 0.0), vec3(0.1, 0.92, 0.0), vec3(0.12, 0.84, 0.0)], &[0.018], 6).paint(Mat::MetalPainted, INK)); m
}
/// Wet, stained ground around a pan with a dried salt line; the outer edge dips below the surface so it has no hard border.
fn stain(w: f32, d: f32, seed: u32) -> MeshData {
    const N: usize = 72; const RINGS: [f32; 6] = [0.0, 0.3, 0.62, 0.8, 0.9, 1.0]; let mut m = MeshData::new(); let half = vec2(w, d) * 0.5;
    for i in 0..=N { let a = (i % N) as f32 / N as f32 * TAU; let u = Vec2::from_angle(a); let r0 = (half.x / u.x.abs().max(1e-4)).min(half.y / u.y.abs().max(1e-4)); let n = noise2(u * 2.3, seed + 50) * 0.7 + noise2(u * 6.0, seed + 51) * 0.5; let out = (1.15 + n * 0.8).max(0.45); let at = u * r0; let q = at / half; let dir = (q * q.abs().powf(7.0)).normalize_or(u);
        for r in RINGS { let p = at + dir * (r * out - 0.3); let g = noise2(p * 2.4, seed + 52); let wet = mix_rgb([92, 84, 74], [122, 110, 94], saturate(0.5 + g)); let c = if r > 0.75 && r < 0.95 { mix_rgb(wet, [232, 228, 216], saturate(0.55 + g)) } else { mix_rgb(wet, [176, 164, 142], saturate(r * 1.2 - 0.4)) };
            let mut v = Vertex::new(vec3(p.x, if r > 0.95 { -0.05 } else { 0.022 - r * 0.008 }, p.y), Vec3::Y, p); v.col = [c[0], c[1], c[2], 255]; m.verts.push(v) } }
    let k = RINGS.len(); for i in 0..N { for j in 0..k - 1 { let (a, b, c, e) = ((i * k + j) as u32, (i * k + j + 1) as u32, ((i + 1) * k + j) as u32, ((i + 1) * k + j + 1) as u32); m.idx.extend([a, c, b, b, c, e]) } } mat(m, Mat::Concrete)
}
// ---------------- cargo lines ----------------
/// Mast of the line, front (-Z) towards the cable: ballast block, braced steel mast in ranging bands, head plate with one clipped corner, sheave and lamp.
fn post(broken: bool) -> MeshData {
    let h = crate::line::POST; let steel = |m: MeshData, c: [u8; 3]| m.paint(Mat::MetalPainted, c); let mut m = tone(bbox(vec3(0.9, 0.42, 0.9), 0.05, 2).paint(Mat::Concrete, [0xC8, 0xC2, 0xB6]), |p, _| mix_rgb([0xC8, 0xC2, 0xB6], [0x8E, 0x8A, 0x80], saturate(0.3 - p.y * 1.6))).at(vec3(0.0, 0.16, 0.0));
    for (x, z) in [(-0.33f32, -0.33f32), (0.33, -0.33), (-0.33, 0.33), (0.33, 0.33)] { m.append(&cylinder(0.035, 0.035, 0.07, 6, 0.006).paint(Mat::MetalBare, ZINC).at(vec3(x, 0.37, z))); } m.append(&steel(bbox(vec3(0.5, 0.05, 0.5), 0.01, 1), INK).at(vec3(0.0, 0.395, 0.06)));
    let top = if broken { 1.25 } else { h + 0.22 }; let mut mast = MeshData::new(); let mut y = 0.4; let mut k = 0; while y < top - 0.01 { let e = (y + [0.75, 0.25, 0.25][k % 3]).min(top); mast.append(&steel(bbox(vec3(0.2, e - y - 0.004, 0.2), 0.022, 2), [CORAL, CREAM, INK][k % 3]).at(vec3(0.0, (y + e) * 0.5, 0.12))); y = e; k += 1 }
    if broken { mast = mast.map(|v| { let t = saturate((v.pos[1] - 0.8) / 0.45); v.pos[2] -= t * t * 0.22; v.pos[0] += t * t * 0.09; if t > 0.7 { v.col = [SOOT[0], SOOT[1], SOOT[2], v.col[3]] } }) } m.append(&mast);
    // rear stays to the block
    for s in [-1.0f32, 1.0] { m.append(&steel(tube(&[vec3(s * 0.08, if broken { 1.0 } else { 2.35 }, 0.2), vec3(s * 0.36, 0.36, 0.4)], &[0.032], 8), INK)); }
    if broken { let mut g = Rng::new(12); m.append(&tube(&[vec3(0.1, 1.2, -0.1), vec3(0.35, 0.6, -0.5), vec3(0.2, 0.05, -1.0), vec3(-0.4, 0.03, -1.6), vec3(-0.2, 0.03, -2.4)], &[0.022], 6).paint(Mat::MetalBare, [0x4A, 0x52, 0x5C])); for _ in 0..5 { let p = vec3(g.range(-0.9, 0.9), 0.04, g.range(-1.1, 0.7)); let l = g.range(0.1, 0.35); m.append(&steel(bbox(vec3(0.2, 0.05, l), 0.01, 1), CORAL).ry(g.f() * 6.0).at(p)); } return m }
    // head: clipped plates either side of the sheave the cable ends in, bumper, amber lamp
    let plate = [vec2(-0.3, -0.2), vec2(0.22, -0.2), vec2(0.3, -0.12), vec2(0.3, 0.2), vec2(-0.14, 0.2), vec2(-0.3, 0.04)]; for s in [-1.0f32, 1.0] { m.append(&steel(extrude(&plate, 0.03, 0.006).ry(FRAC_PI_2), CREAM).at(vec3(s * 0.12, h, 0.0))); }
    m.append(&lathe(&[vec2(0.0, -0.05), vec2(0.17, -0.05), vec2(0.13, -0.015), vec2(0.13, 0.015), vec2(0.17, 0.05), vec2(0.0, 0.05)], 20).paint(Mat::MetalBare, ZINC).rz(FRAC_PI_2).at(vec3(0.0, h - 0.13, 0.0)));
    m.append(&bbox(vec3(0.16, 0.16, 0.12), 0.03, 2).paint(Mat::Rubber, [0x2A, 0x2C, 0x34]).at(vec3(0.0, h - 0.02, -0.34)));
    m.append(&steel(bbox(vec3(0.16, 0.06, 0.16), 0.015, 1), INK).at(vec3(0.0, h + 0.24, 0.12))); m.append(&sphere(0.07, 12).scaled(vec3(1.0, 1.25, 1.0)).paint(Mat::Plastic, AMBER).emissive(150).at(vec3(0.0, h + 0.33, 0.12)));
    // call plate at hand height
    m.append(&steel(extrude(&[vec2(-0.13, -0.17), vec2(0.13, -0.17), vec2(0.13, 0.1), vec2(0.06, 0.17), vec2(-0.13, 0.17)], 0.03, 0.005), INK).at(vec3(0.0, 1.45, -0.005))); m.append(&bbox(vec3(0.12, 0.035, 0.03), 0.008, 1).paint(Mat::Plastic, AMBER).emissive(110).at(vec3(0.0, 1.38, -0.025))); for k in 0..3 { m.append(&steel(bbox(vec3(0.05, 0.02, 0.012), 0.003, 1), CREAM).rz(0.6).at(vec3(-0.05 + k as f32 * 0.05, 1.5, -0.025))); } m
}
/// Origin on the cable, +Z the way it runs; the handle hangs 0.3 m below.
fn trolley() -> MeshData {
    let steel = |m: MeshData, c: [u8; 3]| m.paint(Mat::MetalPainted, c); let mut m = MeshData::new();
    for z in [-0.13f32, 0.13] { m.append(&lathe(&[vec2(0.0, -0.022), vec2(0.065, -0.022), vec2(0.045, -0.006), vec2(0.045, 0.006), vec2(0.065, 0.022), vec2(0.0, 0.022)], 16).paint(Mat::MetalBare, ZINC).rz(FRAC_PI_2).at(vec3(0.0, 0.05, z))); }
    let side = [vec2(-0.22, -0.02), vec2(-0.05, -0.14), vec2(0.05, -0.14), vec2(0.22, -0.02), vec2(0.22, 0.06), vec2(0.15, 0.11), vec2(-0.22, 0.11)]; for s in [-1.0f32, 1.0] { m.append(&steel(extrude(&side, 0.016, 0.003).ry(FRAC_PI_2), CORAL).at(vec3(s * 0.045, 0.0, 0.0))); }
    for s in [-1.0f32, 1.0] { m.append(&steel(bbox(vec3(0.006, 0.035, 0.3), 0.002, 1), CREAM).at(vec3(s * 0.056, 0.075, -0.03))); for z in [-0.13f32, 0.13] { m.append(&tube(&[vec3(s * 0.05, 0.05, z), vec3(s * 0.066, 0.05, z)], &[0.016], 6).paint(Mat::MetalBare, ZINC)); } }
    m.append(&steel(bbox(vec3(0.06, 0.05, 0.2), 0.012, 2), INK).at(vec3(0.0, -0.12, 0.0))); for s in [-1.0f32, 1.0] { m.append(&tube(&[vec3(0.0, -0.13, s * 0.05), vec3(0.0, -0.2, s * 0.09), vec3(0.0, -0.3, s * 0.09)], &[0.014], 6).paint(Mat::MetalBare, ZINC)); }
    m.append(&tube(&[vec3(0.0, -0.3, -0.1), vec3(0.0, -0.3, 0.1)], &[0.026], 12).paint(Mat::Rubber, [0x2A, 0x2C, 0x34])); m.append(&sphere(0.022, 8).paint(Mat::Plastic, AMBER).emissive(150).at(vec3(0.0, -0.02, 0.23))); m
}
