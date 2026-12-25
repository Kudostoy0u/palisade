//! High Summer: what Dulse and Leadline wear and carry over the swimwear.
//!
//! Everything is laid on the skin field of `Woman`. Bands and cords are pulled taut: they touch the skin and never wave in the air.
//! Hanging pieces are bound to the hips or the back joints until Cloth moves them. Left is the wearer's left (-x).
use super::{face::Head, rig::*, sculpt::*, swim::Woman, wear::*};
use pal_core::math::sdf::{cone, ellipsoid, si, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::J;
use pal_core::*;
use std::f32::consts::TAU;

/// Pulls a path tight over `f`: every point moves towards the middle of its neighbours, but stays between `lift` and `lift` + 3 mm
/// above the surface. The ends of an open path keep their place.
pub fn taut(f: &Field, points: &[Vec3], n: usize, lift: f32, closed: bool) -> Vec<Vec3> {
    let start = if closed { ring(points, n) } else { curve(points, n) };
    let mut path: Vec<Vec3> = start.iter().map(|p| project(f, *p, lift).0).collect();
    for _ in 0..60 {
        let old = path.clone();
        for i in 0..n {
            if !closed && (i == 0 || i == n - 1) {
                continue;
            }
            let mut p = old[i].lerp((old[(i + n - 1) % n] + old[(i + 1) % n]) * 0.5, 0.8);
            let d = f(p) - lift;
            let off = d.min(0.0) + (d - 0.003).max(0.0);
            if off != 0.0 {
                p -= grad(f, p, 0.004).normalize_or(Vec3::Y) * off;
            }
            path[i] = p;
        }
    }
    path
}

/// Cord pulled tight over the skin; a closed one gets its first point again at the end.
fn taut_cord(f: &Field, points: &[Vec3], n: usize, r: f32, sides: u32, closed: bool) -> MeshData {
    let mut path = taut(f, points, n, r * 0.7, closed);
    if closed {
        path.push(path[0]);
    }
    cord(&path, r, sides)
}

/// Bow of a tied cord in the local frame x = across, y = up, z = away from the body.
fn bow(size: f32, r: f32) -> MeshData {
    let mut m = MeshData::new();
    for s in [1.0f32, -1.0] {
        let loop_ = curve(&[vec3(0.0, 0.0, 0.003), vec3(0.45 * s, 0.30, 0.008 / size), vec3(0.95 * s, 0.16, 0.006 / size), vec3(0.80 * s, -0.16, 0.004 / size), vec3(0.0, 0.0, 0.002)].map(|p| vec3(p.x * size, p.y * size, p.z * if p.z > 0.05 { size } else { 1.0 })), 8);
        m.append(&cord(&loop_, r, 4));
        let tail = curve(&[vec3(0.0, 0.0, 0.003), vec3(0.22 * s * size, -0.75 * size, 0.005), vec3(0.30 * s * size, -1.70 * size, 0.004)], 5);
        m.append(&cord(&tail, r, 4));
    }
    m.with(sphere(r * 1.9, 6).at(vec3(0.0, 0.0, 0.004)))
}

/// Places a piece made in the local frame of `bow` on the surface at `at`, looking along `out`.
fn lay(kit: &mut Kit, f: &Field, m: MeshData, at: Vec3, out: Vec3, last: u8) {
    let (p, n) = touch(f, at, out);
    // below the waist nothing follows an arm
    let mask = if p.y < 1.10 { Mask::Leg } else { Mask::Body };
    kit.stiff(m.rot(facez(n, Vec3::Y)).at(p), p, mask, 1.0, last);
}

// ---------------------------------------------------------------- shoes

/// Outline of the sole seen from above, in the frame of the right foot; `wide` widens it.
fn print(q: Vec3, wide: f32) -> f32 {
    let c = |x: f32, z: f32, r: f32| vec2(q.x - x, q.z - z).length() - r - wide;
    su(su(su(c(-0.008, -0.142, 0.038), c(0.004, -0.098, 0.042), 0.04), c(0.004, -0.025, 0.030), 0.05), c(0.0, 0.034, 0.031), 0.05)
}

/// Low shoe for the reef: a stretch upper that shows the form of the foot, a flat rubber sole with a raised toe edge. Right side, on |x|.
fn reef_shoe(p: Vec3, sole: bool) -> f32 {
    let q = Woman::to_foot(p);
    let edge = print(q, 0.004);
    if sole {
        let top = 0.021 + 0.010 * smoothstep(-0.11, -0.17, q.z);
        return si(edge, (q.y - top).max(-q.y), 0.005);
    }
    let mut d = cone(q, vec3(0.0, 0.140, 0.006), vec3(0.0, 0.058, 0.008), 0.0495, 0.036);
    d = su(d, ellipsoid(q, vec3(0.0, 0.042, 0.034), vec3(0.034, 0.036, 0.039)), 0.022);
    d = su(d, cone(q, vec3(-0.003, 0.080, -0.024), vec3(-0.002, 0.042, -0.118), 0.033, 0.025), 0.030);
    d = su(d, ellipsoid(q, vec3(-0.004, 0.030, -0.136), vec3(0.040, 0.024, 0.044)), 0.026);
    d = su(d, ellipsoid(q, vec3(0.0, 0.033, -0.046), vec3(0.036, 0.030, 0.101)), 0.014);
    let collar = q.y - (0.149 + 0.10 * q.z.max(-0.02));
    si(si(d, edge - 0.017 * smoothstep(0.060, 0.114, q.y), 0.004), collar, 0.003).max(0.012 - q.y)
}

/// Footbed of a sandal on the right foot.
fn footbed(p: Vec3) -> f32 {
    let q = Woman::to_foot(p);
    si(print(q, 0.003), (q.y - 0.0145).max(-q.y), 0.003)
}

fn right_foot(f: &Field, cell: f32, tris: usize) -> MeshData {
    reduce(&nets(vec3(0.05, -0.006, -0.21), vec3(0.20, 0.17, 0.11), cell, 0.002, f), tris, &|_| 0.25)
}

// ---------------------------------------------------------------- Dulse

/// Seaweed band that winds round a limb as one spiral. `centre(t)` is the axis, `turns` how often it goes round.
fn spiral(f: &Field, centre: impl Fn(f32) -> Vec3, axis: Vec3, turns: f32, width: f32) -> MeshData {
    const N: usize = 46;
    let x = Vec3::NEG_Z.reject_from(axis).normalize();
    let y = axis.cross(x);
    let at = |i: usize| {
        let t = i as f32 / (N - 1) as f32;
        let a = t * turns * TAU + 0.8;
        let (c, d) = (centre(t), x * a.cos() + y * a.sin());
        cast(f, c + d * 0.11, -d, 0.11, 0.0).unwrap_or(c)
    };
    let path: Vec<Vec3> = (0..N).map(at).collect();
    let out = |p: Vec3| grad(f, p, 0.006).normalize_or(x);
    lock(&path, &[0.05, 0.85, 1.0, 0.94, 1.0, 1.0, 0.94, 1.0, 0.85, 0.05].map(|k| k * width * 0.5), 0.17, out, 4)
}

/// Hanging blade of weed with a slow wave of `wave` metres, `side` = direction of its flat side.
fn blade(top: Vec3, len: f32, width: f32, side: Vec3, wave: f32, phase: f32) -> MeshData {
    let at = |i: usize| {
        let t = i as f32 / 7.0;
        top + vec3(0.0, -len * t, 0.0) + side * (wave * (t * 6.0 + phase).sin() * t)
    };
    lock(&(0..8).map(at).collect::<Vec<_>>(), &[0.6, 1.0, 0.82, 1.05, 0.85, 0.9, 0.12].map(|k| k * width), 0.12, |_| side, 4)
}

/// Narrow leather belt low on the hips with its buckle at `front` (x of the buckle), worn over the suit. Gear hangs from it.
fn hip_belt(f: &Field, kit: &mut Kit, y: f32, front: f32, leather: Rgb, metal: Rgb) {
    let path = girdle(f, vec3(0.0, y, 0.0), vec3(0.06, 1.0, 0.08), 0.3, 26);
    let belt = strap(f, &path, &Strap { width: 0.0165, thick: 0.0032, lift: 0.0006, closed: true, taut: 0.5 });
    kit.gear(set_paint(belt, Mat::Leather, leather), Mask::Leg, 1.0, 1);
    let (p, n) = touch(f, vec3(front, y + 0.010, -0.10), Vec3::NEG_Z);
    kit.stiff(buckle(0.0175, metal).rot(facez(n, Vec3::Y)).at(p), p, Mask::Leg, 1.0, 1);
}

fn flower(petal: Rgb) -> MeshData {
    let mut m = MeshData::new();
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        let d = vec3(a.cos(), a.sin(), 0.0);
        let leaf = lock(&[d * 0.002, d * 0.009 + Vec3::Z * 0.0025, d * 0.0165 + Vec3::Z * 0.001], &[0.2, 1.0, 0.35].map(|k: f32| k * 0.0062), 0.18, |_| Vec3::Z, 4);
        m.append(&leaf);
    }
    set_paint(m, Mat::Fabric, petal).with(set_paint(sphere(0.0036, 6).at(vec3(0.0, 0.0, 0.003)), Mat::Fabric, rgb(0xE2B23C)))
}

/// Cross straps, weed bands, creel with four ribbons of weed, shell string, flowers above the left ear, sea glass, reef shoes.
pub fn dulse_gear(w: &Woman, kit: &mut Kit) {
    let skin = |p: Vec3| w.body(p);
    let clothed = |p: Vec3| w.body(p) - 0.0035;
    let (wine, plum, green) = (rgb(0x86233F), rgb(0x5E3550), rgb(0x3E9A6C));
    // two sea-lettuce straps cross over the chest under a shell clasp
    for s in [1.0f32, -1.0] {
        let path = taut(&clothed, &[vec3(-0.128 * s, 1.243, -0.050), vec3(-0.075 * s, 1.285, -0.135), vec3(0.0, 1.330, -0.120), vec3(0.052 * s, 1.378, -0.118), vec3(0.070 * s, 1.412, -0.100)], 15, 0.0008, false);
        let band = strap(&clothed, &path, &Strap { width: 0.017, thick: 0.0020, lift: 0.0006, closed: false, taut: 0.3 });
        kit.gear(set_paint(band, Mat::Fabric, green), Mask::Body, 1.0, 1);
    }
    let clasp = lathe(&[vec2(0.0145, 0.0), vec2(0.0130, 0.0032), vec2(0.0070, 0.0072), vec2(0.0, 0.0092)], 10).rx(1.5708).scaled(vec3(1.0, 0.86, 1.0)).at(vec3(0.0, 0.0, 0.003));
    lay(kit, &clothed, set_paint(clasp, Mat::Plastic, rgb(0xDCD8E2)), vec3(0.0, 1.330, -0.10), Vec3::NEG_Z, 1);
    // one closed spiral on the left forearm, one on the right calf
    let axis = vec3(-AD.x, AD.y, 0.0);
    let arm = spiral(&skin, |t| { let c = arm_pt(lerp(0.325, WRIST - 0.055, t), 0.0, 0.0); vec3(-c.x, c.y, c.z) }, axis, 2.6, 0.026);
    kit.gear(set_paint(arm, Mat::Fabric, wine), Mask::Body, 1.0, 1);
    let calf = spiral(&skin, |t| { let y = lerp(0.415, 0.225, t); vec3(leg_x(y), y, 0.012) }, Vec3::NEG_Y, 2.3, 0.032);
    kit.gear(set_paint(calf, Mat::Fabric, wine), Mask::Leg, 1.0, 1);
    hip_belt(&clothed, kit, 0.998, 0.055, rgb(0x6B4A34), rgb(0xB79A5E));
    // string of small shells above the belt
    let string = taut(&clothed, &girdle(&clothed, vec3(0.0, 1.030, 0.0), vec3(0.0, 1.0, 0.10), 0.3, 24), 52, 0.0020, true);
    let beads: Vec<f32> = (0..53).map(|i| if i % 2 == 0 { 0.0046 } else { 0.0014 }).collect();
    let closed: Vec<Vec3> = string.iter().copied().chain([string[0]]).collect();
    kit.gear(set_paint(tube(&closed, &beads, 3), Mat::Plastic, rgb(0xEFE6D6)), Mask::Leg, 0.8, 1);
    // creel tucked behind the belt at the small of the back, above the path of the swinging hands (example `ward_swim -- reach`)
    let out = vec3(-0.10, 0.12, 0.98).normalize();
    let (seat, _) = touch(&clothed, vec3(-0.030, 1.052, 0.080), out);
    let wall = [vec2(0.0, -0.070), vec2(0.043, -0.070), vec2(0.050, -0.062), vec2(0.0555, -0.035), vec2(0.0580, -0.005), vec2(0.0555, 0.025), vec2(0.0500, 0.050), vec2(0.0535, 0.056), vec2(0.0535, 0.064), vec2(0.0480, 0.068), vec2(0.026, 0.077), vec2(0.0, 0.080)];
    let creel = lathe(&wall, 14).scaled(vec3(1.18, 1.0, 0.66)).rot(facez(out, Vec3::Y)).at(seat + out * 0.034);
    let straw = rgb(0xB98E50);
    let creel = set_paint(creel, Mat::Fabric, straw).map(|v| {
        let rows = 0.88 + 0.14 * (v.pos[1] * 260.0).sin();
        let c = mul_rgb(straw, rows);
        v.col[..3].copy_from_slice(&c);
    });
    kit.bone(creel, J::Hips, 1.2, 3);
    kit.tag("tools");
    let peg = set_paint(tube(&[seat + out * 0.076 + vec3(0.0, 0.046, 0.0), seat + out * 0.080 + vec3(0.0, 0.074, 0.0)], &[0.0042, 0.0034], 5), Mat::Plastic, rgb(0xE8E2D4));
    kit.bone(peg, J::Hips, 0.6, 1);
    // the harvest: four flat wine-red ribbons over the rim of the creel
    let along = Vec3::Y.cross(out);
    let loose = |p: Vec3| dangle(p, Mask::Torso, 0.55 * smoothstep(0.97, 0.80, p.y));
    for (k, len, tone, ph) in [(-0.040f32, 0.118f32, 1.00f32, 0.0f32), (-0.013, 0.148, 0.88, 1.3), (0.014, 0.128, 1.10, 2.4), (0.040, 0.142, 0.94, 3.9)] {
        let top = seat + out * (0.0805 - 5.5 * k * k) + along * k + vec3(0.0, 0.056, 0.0);
        kit.custom(set_paint(blade(top, len, 0.0120, out, 0.0025, ph), Mat::Fabric, mul_rgb(wine, tone)), false, loose, 1.0, 2);
    }
    for (z, len, col, ph) in [(0.012f32, 0.062f32, wine, 0.7f32), (0.036, 0.080, plum, 2.0)] {
        let (top, n) = touch(&clothed, vec3(0.15, 1.004, z), Vec3::X);
        kit.gear(set_paint(blade(top + n * 0.012 + vec3(0.012, 0.0, 0.0), len, 0.0115, n, 0.010, ph), Mat::Fabric, col), Mask::Leg, 0.8, 1);
    }
    // flowers above the left ear, sea glass at both
    for (at, col, size) in [(vec3(-0.1010, 0.034, 0.014), rgb(0xF1ECE4), 1.15f32), (vec3(-0.1030, 0.008, 0.004), rgb(0x7A5AA6), 0.95), (vec3(-0.0960, 0.060, 0.004), rgb(0x8A68B4), 0.90)] {
        let m = flower(col).scaled(Vec3::splat(size)).rot(facez(vec3(-1.0, 0.25, -0.35).normalize(), Vec3::Y)).at(Head::world(at) + vec3(-0.004, 0.0, 0.0));
        kit.bone(m, J::Head, 1.0, 1);
    }
    for s in [1.0f32, -1.0] {
        let drop = lathe(&[vec2(0.0, -0.019), vec2(0.0062, -0.004), vec2(0.0, 0.010)], 5).at(w.face.world(vec3(0.0735 * s, -0.052, -0.012)));
        kit.bone(set_paint(drop, Mat::Plastic, rgb(0x7CC9C2)), J::Head, 0.6, 1);
    }
    let upper = right_foot(&|p| reef_shoe(p, false), 0.0042, 520);
    let sole = right_foot(&|p| reef_shoe(p, true), 0.0042, 300);
    kit.cloth(set_paint(upper, Mat::Fabric, rgb(0x2F4E5E)).mirrored_x(), Mask::Boot, 1.0, 3);
    kit.cloth(set_paint(sole, Mat::Plastic, rgb(0xDAD2C0)).mirrored_x(), Mask::Boot, 0.8, 2);
}

// ---------------------------------------------------------------- Leadline

/// Tinted glasses that have slid down the nose: she looks over them.
fn glasses(w: &Woman, kit: &mut Kit, frame: Rgb, tint: Rgb) {
    let at = |x: f32, y: f32, z: f32| w.face.world(vec3(x, y, z));
    let mut wire = MeshData::new();
    for s in [1.0f32, -1.0] {
        let centre = at(0.0310 * s, -0.0235, 0.0985);
        let turn = Quat::from_rotation_y(-0.16 * s) * Quat::from_rotation_x(-0.14);
        let lens = bbox(vec3(0.0450, 0.0230, 0.0016), 0.0004, 1).rot(turn).at(centre);
        kit.bone(set_paint(lens, Mat::Plastic, tint), J::Head, 0.8, 1);
        let mut rim: Vec<Vec3> = rrect(0.0460, 0.0240, 0.0040, 1).iter().map(|q| centre + turn * vec3(q.x, q.y, 0.0)).collect();
        rim.push(rim[0]);
        wire.append(&cord(&rim, 0.0012, 4));
        let hinge = centre + turn * vec3(0.0230 * s, 0.0070, 0.0);
        wire.append(&cord(&[hinge, at(0.0690 * s, -0.0060, 0.0350), at(0.0745 * s, 0.0080, -0.0080), at(0.0740 * s, -0.0020, -0.0240)], 0.0012, 4));
    }
    wire.append(&cord(&[at(-0.0090, -0.0190, 0.0985), at(0.0, -0.0160, 0.1010), at(0.0090, -0.0190, 0.0985)], 0.0012, 4));
    kit.bone(set_paint(wire, Mat::MetalBare, frame), J::Head, 0.8, 1);
}

/// Sounding line made up into a hank, with cloth marks and the lead. Local frame as in `bow`, the lashing at the origin.
fn hank(rope: Rgb) -> MeshData {
    let mut m = MeshData::new();
    for i in 0..5 {
        let (k, z) = (i as f32 / 4.0 - 0.5, 0.008 + 0.006 * ((i * 2) % 5) as f32 / 2.0);
        let (top, low, wide) = (0.082 + 0.012 * k, -0.118 - 0.022 * k, 0.026 + 0.012 * k);
        let path = ring(&[vec3(0.006, 0.0, z), vec3(wide, 0.048, z), vec3(0.0, top, z + 0.002), vec3(-wide, 0.048, z), vec3(-0.006, 0.0, z), vec3(-wide * 1.1, -0.060, z), vec3(0.0, low, z + 0.002), vec3(wide * 1.1, -0.060, z)], 18);
        let closed: Vec<Vec3> = path.iter().copied().chain([path[0]]).collect();
        m.append(&cord(&closed, 0.0046, 4));
    }
    let lashing = lathe(&[vec2(0.0145, -0.015), vec2(0.0165, -0.008), vec2(0.0165, 0.008), vec2(0.0145, 0.015)], 8).scaled(vec3(1.0, 1.0, 0.95)).at(vec3(0.0, 0.0, 0.014));
    let line = curve(&[vec3(0.006, 0.060, 0.024), vec3(0.028, 0.045, 0.026), vec3(0.036, 0.010, 0.022)], 7); // to the lead beside the hank
    set_paint(m.with(lashing).with(cord(&line, 0.0032, 4)), Mat::Fabric, rope)
}

fn mark_cloth(col: Rgb) -> MeshData {
    // swallow-tailed strip, both sides
    let p = [vec3(-0.009, 0.0, 0.0), vec3(0.009, 0.0, 0.0), vec3(0.0095, -0.052, 0.002), vec3(0.0, -0.040, 0.002), vec3(-0.0095, -0.052, 0.002)];
    let mut m = MeshData::new();
    for (n, flip) in [(Vec3::Z, false), (Vec3::NEG_Z, true)] {
        let base = m.verts.len() as u32;
        m.verts.extend(p.map(|q| Vertex::new(q + n * 0.0007, n, vec2(q.x, -q.y))));
        for t in [[0u32, 3, 1], [1, 3, 2], [0, 4, 3]] {
            m.idx.extend(if flip { [base + t[0], base + t[2], base + t[1]] } else { [base + t[0], base + t[1], base + t[2]] });
        }
    }
    set_paint(m, Mat::Fabric, col)
}

/// Glasses, pencil, ties, necklace, bracelets, anklet, sounding line with its lead, strapped sandals.
pub fn leadline_gear(w: &Woman, kit: &mut Kit, suit: Rgb) {
    let skin = |p: Vec3| w.body(p);
    let clothed = |p: Vec3| w.body(p) - 0.0035;
    let (white, leather, steel) = (rgb(0xEFEAE0), rgb(0x5A3E2C), rgb(0x8E98A2));
    glasses(w, kit, white, rgb(0x3F93B4));
    // red pencil behind the right ear
    let (a, b) = (Head::world(vec3(0.0790, 0.0200, -0.052)), Head::world(vec3(0.0800, 0.0120, 0.052)));
    let pencil = set_paint(tube(&[a, b], &[0.0034; 2], 6), Mat::Plastic, rgb(0xC8402E)).with(set_paint(tube(&[b, b + (b - a).normalize() * 0.013], &[0.0034, 0.0004], 6), Mat::WoodPlanks, rgb(0xE0BE8C)));
    kit.bone(pencil, J::Head, 0.6, 1);
    // tied ends of the swimsuit: both hips and the middle of the back
    let knot = |m: MeshData| set_paint(m, Mat::Fabric, suit);
    lay(kit, &clothed, knot(bow(0.034, 0.0024)), vec3(0.0, 1.240, 0.08), Vec3::Z, 1);
    // cord with a drop of sea glass, on the skin
    let base = [vec3(0.0, 1.436, -0.10), vec3(0.046, 1.462, -0.075), vec3(0.072, 1.515, -0.030), vec3(0.072, 1.540, 0.020), vec3(0.045, 1.530, 0.066), vec3(0.0, 1.520, 0.090), vec3(-0.045, 1.530, 0.066), vec3(-0.072, 1.540, 0.020), vec3(-0.072, 1.515, -0.030), vec3(-0.046, 1.462, -0.075)];
    let mut cord_path: Vec<Vec3> = ring(&base, 34).iter().map(|p| project(&skin, project(&skin, *p, 0.0016).0, 0.0016).0).collect();
    cord_path.push(cord_path[0]);
    kit.gear(set_paint(cord(&cord_path, 0.0017, 4), Mat::Leather, leather), Mask::Body, 0.7, 1);
    let drop = lathe(&[vec2(0.0, -0.026), vec2(0.0070, -0.016), vec2(0.0052, -0.004), vec2(0.0, 0.002)], 6).scaled(vec3(1.0, 1.0, 0.7));
    lay(kit, &skin, set_paint(drop.at(vec3(0.0, 0.0, 0.004)), Mat::Plastic, rgb(0x7CC9C2)), cord_path[0], Vec3::NEG_Z, 1);
    // three bracelets on the right wrist, beads round the left ankle
    for (s, r, col) in [(WRIST - 0.030, 0.0030, white), (WRIST - 0.041, 0.0026, rgb(0x5FB3B0)), (WRIST - 0.051, 0.0030, leather)] {
        let g = girdle(&skin, arm_pt(s, 0.0, 0.0), AD, 0.08, 14);
        kit.gear(set_paint(taut_cord(&skin, &g, 14, r, 4, true), Mat::Plastic, col), Mask::Body, 0.7, 1);
    }
    let ankle = girdle(&skin, vec3(-leg_x(0.150), 0.150, 0.014), vec3(0.0, 1.0, 0.14), 0.09, 26);
    let ankle: Vec<Vec3> = ankle.iter().copied().chain([ankle[0]]).collect();
    let beads: Vec<f32> = (0..27).map(|i| if i % 2 == 0 { 0.0040 } else { 0.0014 }).collect();
    kit.gear(set_paint(tube(&ankle, &beads, 4), Mat::Plastic, white), Mask::Leg, 0.6, 1);
    hip_belt(&clothed, kit, 0.998, -0.050, leather, rgb(0xA9A49A));
    // slate for the depths, tucked behind the belt right of the spine, above the path of the swinging hands (example `ward_swim -- reach`)
    let back = vec3(0.22, 0.12, 0.97).normalize();
    let (at, _) = touch(&clothed, vec3(0.056, 1.032, 0.080), back);
    let board = |m: MeshData| m.rot(facez(back, Vec3::Y)).at(at + back * 0.007);
    let frame = |w: f32, h: f32, y: f32, x: f32| bbox(vec3(w, h, 0.0085), 0.0015, 1).at(vec3(x, y, 0.0));
    let wood = frame(0.096, 0.011, 0.054, 0.0).with(frame(0.096, 0.011, -0.054, 0.0)).with(frame(0.011, 0.099, 0.0, 0.0425)).with(frame(0.011, 0.099, 0.0, -0.0425));
    kit.bone(board(set_paint(wood, Mat::WoodPlanks, rgb(0xB48A58))), J::Hips, 1.0, 2);
    kit.tag("tools");
    kit.bone(board(set_paint(bbox(vec3(0.078, 0.100, 0.0050), 0.0004, 1), Mat::Flat, rgb(0x353D47))), J::Hips, 1.0, 2);
    // the belt runs over slate and hank and holds them
    let over_belt = |m: MeshData| set_paint(m, Mat::Leather, leather);
    kit.bone(over_belt(bbox(vec3(0.112, 0.0165, 0.0032), 0.0003, 1).rot(facez(back, Vec3::Y)).at(at + back * 0.0135 + vec3(0.0, 0.998 - at.y, 0.0))), J::Hips, 0.8, 1);
    // the sounding line left of the spine
    let out = vec3(-0.22, 0.12, 0.97).normalize();
    let (hip, _) = touch(&clothed, vec3(-0.042, 1.082, 0.080), out);
    let turn = facez(out, Vec3::Y);
    let place = |m: MeshData, p: Vec3| m.at(p).rot(turn).at(hip);
    kit.bone(place(hank(rgb(0x4B3A30)), Vec3::ZERO), J::Hips, 1.2, 1); // far away it is only a dark shard
    kit.tag("tools");
    for (x, y, z, col) in [(-0.030f32, 0.052f32, 0.025f32, rgb(0xC98A4E)), (-0.010, 0.012, 0.030, rgb(0xC6402E)), (0.014, 0.070, 0.026, white)] {
        kit.bone(place(mark_cloth(col), vec3(x, y, z)), J::Hips, 0.8, 1);
    }
    kit.bone(over_belt(place(bbox(vec3(0.080, 0.0165, 0.0032), 0.0003, 1), vec3(0.0, 0.998 - hip.y, 0.032))), J::Hips, 0.8, 1);
    let lead = lathe(&[vec2(0.0, -0.062), vec2(0.0118, -0.060), vec2(0.0125, -0.050), vec2(0.0080, -0.006), vec2(0.0040, 0.000), vec2(0.0, 0.002)], 8);
    kit.bone(place(set_paint(lead, Mat::MetalBare, steel), vec3(0.036, 0.010, 0.024)), J::Hips, 0.9, 1);
    // sandals: a flat footbed, two straps over the toes, two round the ankle
    kit.cloth(set_paint(right_foot(&footbed, 0.0042, 220), Mat::Leather, mul_rgb(leather, 0.86)).mirrored_x(), Mask::Boot, 0.8, 2);
    let foot_ring = |c: Vec3, axis: Vec3, r: f32| {
        let s = Strap { width: 0.0085, thick: 0.0024, lift: 0.0004, closed: true, taut: 0.3 };
        strap(&skin, &girdle(&skin, Woman::from_foot(c), axis, r, 14), &s)
    };
    for m in [foot_ring(vec3(-0.002, 0.030, -0.122), vec3(0.10, 0.25, -1.0), 0.09), foot_ring(vec3(0.0, 0.040, -0.088), vec3(-0.12, 0.35, -1.0), 0.09), foot_ring(vec3(0.0, 0.092, 0.004), vec3(0.0, 1.0, -0.30), 0.09), foot_ring(vec3(0.0, 0.114, 0.006), vec3(0.0, 1.0, 0.10), 0.09)] {
        kit.gear(set_paint(m, Mat::Leather, leather).mirrored_x(), Mask::Boot, 0.7, 1);
    }
}

/// Direction from the axis of a limb to the middle of an island: the arms run along `AD`, the legs down.
fn middle_out(middle: Vec3) -> Vec3 {
    if middle.x < 0.0 { Vec3::NEG_Z } else { (middle - vec3(leg_x(middle.y), middle.y, 0.0)).normalize_or(Vec3::NEG_Z) }
}

/// Leadline's tattoo, a sea chart: ink (0..1) of the depth lines round small islands on the left arm and the right leg. Too fine for the
/// mesh; the bake asks it for every texel. Each island: middle on the outside of the limb, direction of the limb, reach.
pub fn sea_chart(p: Vec3) -> f32 {
    const STEP: f32 = 0.0085; // metres between two depth lines
    let left_arm = |s: f32, out: f32, fwd: f32| { let c = arm_pt(s, out, fwd); vec3(-c.x, c.y, c.z) };
    let arm = vec3(-AD.x, AD.y, 0.0);
    let islands = [
        (left_arm(0.130, 0.018, 0.045), arm, 0.052),
        (left_arm(0.365, 0.016, 0.034), arm, 0.038),
        (vec3(0.150, 0.665, -0.062), Vec3::Y, 0.064),
        (vec3(0.148, 0.350, -0.022), Vec3::Y, 0.044),
    ];
    let mut ink = 0.0f32;
    for (i, (middle, along, reach)) in islands.into_iter().enumerate() {
        let d = p - middle;
        let (a, across) = (d.dot(along), d.dot(along.cross(middle_out(middle))));
        // the lines break off towards one end of the limb, each a little elsewhere: a stretch of coast, no target
        let up = if i % 2 == 0 { 1.0 } else { -1.0 };
        let r = ((d - along * a).length_squared() + (a * 0.62).powi(2)).sqrt() * (1.0 + 0.52 * noise3(p * 19.0, 40 + i as u32));
        let open = (across.abs() + 0.0001).atan2(a * up) - 0.75 - 0.35 * noise3(p * 30.0, 60 + i as u32);
        if r < reach && open > 0.0 {
            let line = (r / STEP - (r / STEP).round()).abs() * STEP;
            ink = ink.max(smoothstep(0.0011, 0.0005, line) * smoothstep(1.4, 1.6, r / STEP) * smoothstep(0.0, 0.08, open));
        }
        // survey cross beside the island, in the open end
        let (x, y) = (a - up * 0.95 * reach, across);
        let cross = x.abs().min(y.abs()).max(x.abs().max(y.abs()) - 0.0055);
        ink = ink.max(smoothstep(0.0011, 0.0005, cross));
    }
    ink
}

pub fn hip_ties(skin:&Field, kit:&mut Kit, col:Rgb) {
    for s in [-1.0f32,1.0] {
        let tie = set_paint(bow(0.043,0.0031),Mat::Fabric,col);
        lay(kit, &|p| skin(p)-0.0045,tie,vec3(0.15*s,0.971,-0.025),Vec3::X*s,1);
    }
}
