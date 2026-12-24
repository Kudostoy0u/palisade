//! Reed thatch for the wetlands (region water): a deep, low hat over the walls and gables of any kit style. Same grid, slope and origin as the other roofs:
//! cell 5 x 5 m, wall top at z = -2.5, ridge at z = 2.5. Finishes: "" old reed, .b old reed with a fresh patch.
use super::geo::*;
use pal_core::material::Mat;
use pal_core::math::{self, *};
use pal_core::mesh;
use pal_core::*;
use std::f32::consts::TAU;

pub const PARTS: [&str; 8] = ["roof_slope", "gable_end_l", "gable_end_r", "hip_l", "hip_r", "roof_ridge", "ridge_end_l", "ridge_end_r"];
pub const FINISHES: u8 = 2;
/// Thickness of the reed (vertical), how far the eave and the gable end reach past the wall.
pub const THICK: f32 = 0.36;
pub const EAVE: f32 = 1.1;
pub const VERGE: f32 = 0.45;
// the straw texture is yellow: these tints pull it to old grey-brown reed (about #A89A6C) and to fresh reed (about #D0BE7C)
const OLD: Paint = fixed(Mat::Hay, 150, 157, 196);
const FRESH: Paint = fixed(Mat::Hay, 188, 194, 222);
const BUTT: Paint = fixed(Mat::Hay, 108, 114, 136);
const UNDER: Paint = fixed(Mat::Hay, 136, 140, 164);
const POLE: Paint = fixed(Mat::WoodRough, 185, 180, 164);
const CORD: Paint = fixed(Mat::WoodRough, 112, 92, 70);
fn r01(a: i32, b: i32, s: u32) -> f32 { math::hash2(a, b, s) }

/// Slow swell of the surface; repeats every 5 m, so cells meet without a step.
fn swell(u: f32, v: f32) -> f32 { let w = TAU * u / 5.0; 0.022 * (w * 2.0 + v * 0.9).sin() + 0.016 * (w * 3.0 - v * 1.7 + 1.3).sin() }
/// One reed face falling along -v: three thick coats with soft lower edges and pointed straw tips. `at(u, v, lift)` maps cell coordinates (u across, v up the slope, from the wall corner, 0..5) to space; `end(u)` is where the face stops at the top.
fn reed(g: &mut G, u0: f32, u1: f32, at: &dyn Fn(f32, f32, f32) -> Vec3, n: Vec3, end: &dyn Fn(f32) -> f32, seed: u32, fresh: bool) {
    let far = g.lod > 1; let cols = match g.lod { 0 => ((u1 - u0) / 0.5).round() as i32, 1 => ((u1 - u0) / 1.25).round() as i32, _ => ((u1 - u0) / 2.6).round().max(1.0) as i32 }; let w = (u1 - u0) / cols as f32;
    let starts: &[f32] = if far { &[-EAVE] } else { &[-EAVE, 0.95, 2.95] }; let fall = (at(0.0, 0.0, 0.0) - at(0.0, 1.0, 0.0)).normalize(); let across = at(1.0, 0.0, 0.0) - at(0.0, 0.0, 0.0);
    let shade = |u: f32, v: f32, k: i32| { let w = TAU * u / 5.0; let t = 0.5 + 0.28 * (w + v * 1.1 + seed as f32).sin() + 0.22 * (w * 4.0 + v * 0.5).sin(); /* faster waves would alias on the 0.5 m columns and stripe the roof */
        let new = if fresh && k == 1 { 1.0 - smoothstep(0.55, 1.5, (u - 2.4 - 0.35 * (v * 2.1).sin()).abs()) } else { 0.0 }; /* the mended place has no edge: new reed is worked in between the old */ let mut q = OLD; for i in 0..3 { q.col[i] = lerp(OLD.col[i] as f32, FRESH.col[i] as f32, new) as u8 } q.k(0.84 + t * 0.24) };
    let mut skin = G::new(g.lod); for (k, &s) in starts.iter().enumerate() { let k = k as i32; let stop = starts.get(k as usize + 1).map_or(5.0, |x| x + 0.12);
        // profile of a coat: rounded nose, then a long back that runs out under the next coat
        let prof: Vec<(f32, f32)> = match (g.lod, k) { (0, 0) => vec![(0.0, -0.15), (0.07, -0.05), (0.24, 0.01), (1.1, 0.03), (stop - s, 0.0)], (0, _) => vec![(0.0, 0.03), (0.06, 0.09), (0.2, 0.125), (0.9, 0.09), (stop - s, 0.01)], (1, 0) => vec![(0.0, -0.12), (0.2, 0.01), (stop - s, 0.0)], (1, _) => vec![(0.0, 0.05), (0.16, 0.12), (stop - s, 0.01)], _ => vec![(0.0, -0.08), (stop - s, 0.05)] };
        let edge = |u: f32| if far { 0.0 } else { let w = TAU * u / 5.0; 0.05 * (w * 3.0 + k as f32 * 2.0).sin() + 0.03 * (w * 7.0 + k as f32).sin() };
        for i in 0..cols { let (a, b) = (u0 + i as f32 * w, u0 + (i + 1) as f32 * w); let (ea, eb) = (end(a), end(b)); let p = |u: f32, j: usize, top: f32| { let v = (s + prof[j].0 + if j + 1 < prof.len() { edge(u) } else { 0.0 }).min(top); at(u, v, prof[j].1 + if far { 0.0 } else { swell(u, v) }) };
            for j in 0..prof.len() - 1 { if s + prof[j].0 + 0.09 >= ea.max(eb) { break } skin.quad([p(a, j, ea), p(b, j, eb), p(b, j + 1, eb), p(a, j + 1, ea)], n, shade((a + b) * 0.5, s + prof[j].0, k)); let m = skin.m.verts.len(); if m >= 4 { for (t, (u, v)) in [(a, prof[j].0), (b, prof[j].0), (b, prof[j + 1].0), (a, prof[j + 1].0)].into_iter().enumerate() { let c = shade(u, s + v, k).col; skin.m.verts[m - 4 + t].col[..3].copy_from_slice(&c[..3]) } } } }
        if far { let q = [at(u0, s + 0.1, -THICK), at(u1, s + 0.1, -THICK), at(u1, s, prof[0].1), at(u0, s, prof[0].1)]; g.quad(q, fall, BUTT); continue }
        // cut ends below the nose, and tips that hang out of it
        let depth = 0.07; for i in 0..cols { let (a, b) = (u0 + i as f32 * w, u0 + (i + 1) as f32 * w); if s + 0.05 >= end((a + b) * 0.5) { continue } let lo = |u: f32| if k == 0 { at(u, s + 0.17, -THICK - 0.012) } else { at(u, s + edge(u) + 0.03, prof[0].1 + swell(u, s) - depth) }; /* the eave closes straight against the underside: no sky between them */ let hi = |u: f32| at(u, s + edge(u), prof[0].1 + swell(u, s)); g.quad([lo(a), lo(b), hi(b), hi(a)], fall, BUTT.k(0.92 + r01(i, k, seed) * 0.2)) }
        if g.lod == 0 { let m = ((u1 - u0) / if k == 0 { 0.065 } else { 0.15 }).round() as i32; let d = (u1 - u0) / m as f32; for i in 0..m { let r = r01(i, k + 20, seed); let a = u0 + i as f32 * d; let c = a + d * (0.2 + r01(i, k + 40, seed) * 0.9); if s + 0.05 >= end(c) { continue } let wide = d * if k == 0 { 0.75 } else { 1.1 }; let len = 0.05 + r * if k == 0 { 0.075 } else { 0.06 } + if k == 0 && r01(i / 3, 50, seed) > 0.8 { 0.05 } else { 0.0 }; /* cut to one length, here and there a strand has slipped */ let e = |u: f32| s + edge(u) + 0.015; let l = |u: f32| prof[0].1 + swell(u, s) + 0.012; let q = shade(a, s, k).k(0.8 + r01(i, k + 30, seed) * 0.3);
                let tip = at(c, e(c) - len, l(c) - if k == 0 { len * 0.55 } else { 0.02 }); g.poly(&[at(a, e(a), l(a)), at(a + wide, e(a + wide), l(a + wide)), tip], (n + across * (r - 0.5) * 0.3).normalize(), q) } } }
    g.m.append(&if far { skin.m } else { skin.m.smooth_normals(50.0) });
}
/// Cell coordinates to space on the front face.
fn front(u: f32, v: f32, lift: f32) -> Vec3 { vec3(u - 2.5, v * 0.5 + THICK + lift, v - 2.5) }
const NF: Vec3 = Vec3::new(0.0, 0.894, -0.447);

fn slope(end: f32, lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let (x0, x1) = (if end < 0.0 { -VERGE } else { 0.0 }, if end > 0.0 { 5.0 + VERGE } else { 5.0 }); reed(&mut g, x0, x1, &front, NF, &|_| 5.0, 61, f == 1);
    let y = |z: f32| (z + 2.5) * 0.5; let (z0, z1) = (-2.5 - EAVE + 0.12, 2.5); let (a, b) = (x0 - 2.5, x1 - 2.5); let e = 0.004; g.quad([vec3(a, y(z0) + e, z0), vec3(b, y(z0) + e, z0), vec3(b, y(z1) + e, z1), vec3(a, y(z1) + e, z1)], vec3(0.0, -0.894, 0.447), UNDER);
    if end != 0.0 { // cut end of the reed, layer over layer
        let x = if end > 0.0 { b } else { a }; let u = x + 2.5; let top: &[(f32, f32)] = match lod { 0 => &[(-1.1, -0.15), (-1.03, -0.05), (-0.86, 0.01), (0.0, 0.03), (0.95, 0.03), (1.01, 0.09), (1.15, 0.125), (1.85, 0.09), (2.95, 0.03), (3.01, 0.09), (3.15, 0.125), (3.85, 0.09), (5.0, 0.01)], 1 => &[(-1.1, -0.12), (-0.9, 0.01), (0.95, 0.05), (1.11, 0.12), (2.95, 0.05), (3.11, 0.12), (5.0, 0.01)], _ => &[(-1.1, -0.08), (5.0, 0.05)] };
        for (i, w) in top.windows(2).enumerate() { // follows the three coats, so nothing gapes under them
            let lo = |v: f32| { let v = v.max(-EAVE + 0.12); vec3(x, v * 0.5, v - 2.5) }; let hi = |p: (f32, f32)| front(u, p.0, p.1 + 0.012 + if lod < 2 { swell(u, p.0) } else { 0.0 }); g.quad([lo(w[0].0), lo(w[1].0), hi(w[1]), hi(w[0])], Vec3::X * end, BUTT.k(0.92 + r01(i as i32, 5, 66) * 0.3)) }
        if lod < 2 { rod(&mut g, vec3(x - end * 0.2, y(z0) - 0.05, z0 + 0.05), vec3(x - end * 0.2, y(z1) - 0.05, z1), 0.055, POLE) } }
    if lod < 2 { for z in [z0 + 0.2, -0.9, 0.9] { rod(&mut g, vec3(a, y(z) - 0.05, z), vec3(b, y(z) - 0.05, z), 0.05, POLE) } if lod == 0 { for i in 0..3 { let x = -1.67 + i as f32 * 1.67; rod(&mut g, vec3(x, y(z0) - 0.12, z0 + 0.06), vec3(x, y(z1) - 0.12, z1), 0.045, POLE.k(0.92)) } } }
    done(g)
}
fn rod(g: &mut G, a: Vec3, b: Vec3, r: f32, q: Paint) { let m = mesh::tube(&[a, b], &[r], if g.lod == 0 { 6 } else { 4 }).paint(q.mat, q.col).flag(2); g.m.append(&m); }
fn done(g: G) -> MeshData { if g.lod < 2 { g.bake(0.5, &MeshData::new()) } else { g.m } }

/// Corner of a hipped roof: falls to the front and to the left (`side` -1) or right. The break runs from the eave corner to the ridge end.
fn hip(side: f32, lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let fr = |u: f32, v: f32, l: f32| vec3((u - 2.5) * -side, v * 0.5 + THICK + l, v - 2.5); let sd = |u: f32, v: f32, l: f32| vec3((v - 2.5) * -side, v * 0.5 + THICK + l, u - 2.5);
    reed(&mut g, -EAVE, 5.0, &fr, NF, &|u| u + 0.12, 63, f == 1); reed(&mut g, -EAVE, 5.0, &sd, vec3(side * 0.447, 0.894, 0.0), &|u| u + 0.12, 64, false);
    let o = -EAVE + 0.12; let e = 0.004; let under = |p: Vec3| p - Vec3::Y * (THICK - e); g.poly(&[under(fr(o, o, 0.0)), under(fr(5.0, o, 0.0)), under(fr(5.0, 5.0, 0.0))], vec3(0.0, -0.894, 0.447), UNDER); g.poly(&[under(sd(o, o, 0.0)), under(sd(5.0, o, 0.0)), under(sd(5.0, 5.0, 0.0))], vec3(-side * 0.447, -0.894, 0.0), UNDER);
    // bundle laid over the break, tied every half metre
    // It starts as a point pressed into the eave and swells to the height of the ridge saddle, under which its last piece disappears, so the open end of the saddle is filled.
    let n = match lod { 0 => 9, 1 => 4, _ => 1 }; let p = |t: f32| fr(lerp(-EAVE + 0.02, 5.0, t), lerp(-EAVE + 0.02, 5.0, t), 0.0); let mut path: Vec<Vec3> = (0..=n).map(|i| p(i as f32 / n as f32) + Vec3::Y * if lod == 0 && i % 2 == 1 { 0.015 } else { 0.0 }).collect(); let mut rad = vec![0.17; path.len()];
    if lod < 2 { let k = if lod == 0 { 0.05 } else { 0.08 }; path[0] = p(0.0) - Vec3::Y * 0.12; rad[0] = 0.085; path.insert(1, p(k) - Vec3::Y * 0.02); rad.insert(1, 0.15); path.push(fr(5.45, 5.0, 0.03)); rad.push(0.22); let l = rad.len(); rad[l - 2] = 0.21 }
    g.m.append(&mesh::tube(&path, &rad, match lod { 0 => 8, 1 => 5, _ => 3 }).paint(OLD.mat, OLD.k(0.94).col).flag(2)); if lod == 0 { for i in 1..n { let c = p(i as f32 / n as f32); let d = (p(1.0) - p(0.0)).normalize() * 0.025; g.m.append(&mesh::tube(&[c - d, c + d], &[0.186], 8).paint(CORD.mat, CORD.col).flag(2)); } }
    if lod == 0 { // cut end of the bundle: a dark core in a pale ring, with a few straws standing out
        let out = (path[0] - path[1]).normalize(); let (a, b) = out.any_orthonormal_pair(); let at = |r: f32, t: f32, d: f32| path[0] + (a * t.cos() + b * t.sin()) * r + out * d; let ring = |r: f32, d: f32| (0..8).map(|i| at(r, TAU * i as f32 / 8.0, d)).collect::<Vec<_>>();
        g.poly(&ring(0.084, 0.004), out, FRESH.k(0.86)); g.poly(&ring(0.05, 0.008), out, BUTT);
        for i in 0..7 { let t = TAU * (i as f32 + r01(i, 8, 65)) / 7.0; let w = 0.09; g.poly(&[at(0.082, t - w, 0.0), at(0.082, t + w, 0.0), at(0.09, t, 0.05 + 0.06 * r01(i, 9, 65))], (a * t.cos() + b * t.sin()).normalize(), FRESH.k(0.8 + 0.2 * r01(i, 10, 65))) } }
    if lod < 2 { for v in [o + 0.2, 1.6, 3.4] { rod(&mut g, under(fr(v, v, 0.0)) - Vec3::Y * 0.05, under(fr(5.0, v, 0.0)) - Vec3::Y * 0.05, 0.05, POLE); rod(&mut g, under(sd(v, v, 0.0)) - Vec3::Y * 0.05, under(sd(5.0, v, 0.0)) - Vec3::Y * 0.05, 0.05, POLE) } }
    done(g)
}

/// Plaited saddle over the ridge, origin on the wall-top plane of the ridge line like the other kits (y = 2.5 above the wall top is the caller's). It sags a hand between two supports.
fn ridge(end: f32, lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let (x0, x1) = (if end < 0.0 { -2.5 - VERGE - 0.06 } else { -2.5 }, if end > 0.0 { 2.5 + VERGE + 0.06 } else { 2.5 }); let sag = |x: f32| { let t = (x.clamp(-2.5, 2.5) / 5.0 + 0.5) * std::f32::consts::PI; -0.07 * t.sin() }; let n = match lod { 0 => 14, 1 => 6, _ => 2 }; let q = if f == 1 { FRESH.k(0.94) } else { OLD.k(0.9) };
    let prof = |s: f32, k: usize| [vec2(0.0, THICK + 0.27), vec2(s * 0.3, THICK + 0.18), vec2(s * 0.78, THICK - 0.39 + 0.17)][k]; let w = (x1 - x0) / n as f32;
    for i in 0..n { let (a, b) = (x0 + i as f32 * w, x0 + (i + 1) as f32 * w); let c = q.k(0.93 + r01(i, 1, 71) * 0.14); for s in [-1.0f32, 1.0] { let v = |x: f32, k: usize, d: f32| { let p = prof(s, k); vec3(x, p.y + sag(x) - d * 0.5, p.x + s * d) }; let nn = |a: Vec2, b: Vec2| { let d = b - a; vec3(0.0, d.x.abs(), -d.y * s).normalize() };
            g.quad([v(a, 0, 0.0), v(b, 0, 0.0), v(b, 1, 0.0), v(a, 1, 0.0)], nn(prof(s, 0), prof(s, 1)), c); let r = r01(i, if s > 0.0 { 2 } else { 3 }, 71); let m = lerp(a, b, 0.32 + r01(i, 5, 72) * 0.36); let tip = if lod == 0 { 0.03 + r * 0.07 } else { 0.0 }; let ln = nn(prof(s, 1), prof(s, 2)); // the lower edge is cut in points
            g.poly(&[v(a, 1, 0.0), v(b, 1, 0.0), v(b, 2, 0.0), v(m, 2, tip), v(a, 2, 0.0)], ln, c); if lod < 2 { let dn = |p: Vec3| p - Vec3::Y * 0.18; /* down into the reed: at 0.09 the saddle floated and the sky showed under it */ for (p, r) in [(v(a, 2, 0.0), v(m, 2, tip)), (v(m, 2, tip), v(b, 2, 0.0))] { g.quad([dn(p), dn(r), r, p], Vec3::Z * s, c.k(0.92)) } } } } // cut edge in the colour of the saddle: in shade it is dark enough by itself
    if lod < 2 { for s in [-1.0f32, 1.0] { let on = |x: f32, t: f32| { let p = prof(s, 1).lerp(prof(s, 2), t); vec3(x, p.y + sag(x) + 0.02, p.x + s * 0.01) }; for t in [0.12, 0.86] { let m = if lod == 0 { 4 } else { 1 }; let p: Vec<Vec3> = (0..=m).map(|i| on(lerp(x0, x1, i as f32 / m as f32), t)).collect(); g.m.append(&mesh::tube(&p, &[0.02], 4).paint(CORD.mat, CORD.col).flag(2)); }
            if lod == 0 { let k = ((x1 - x0) / 0.62).round() as i32; let d = (x1 - x0) / k as f32; for i in 0..k { let a = x0 + i as f32 * d; for (p, r) in [(0.12, 0.86), (0.86, 0.12)] { rod4(&mut g, on(a, p), on(a + d, r)) } } } } }
    // both ends are closed down into the reed: a ridge may stop at a hip, where one looks straight into it
    for (x, s) in [(x0, -1.0f32), (x1, 1.0)] { if lod > 1 && end * s <= 0.0 { continue } let x = if end * s > 0.0 { x } else { x - s * 0.004 }; let y = |p: Vec2| vec3(x, p.y + sag(x), p.x); g.poly(&[vec3(x, -0.1, -0.78), y(prof(-1.0, 2)), y(prof(-1.0, 1)), y(prof(1.0, 0)), y(prof(1.0, 1)), y(prof(1.0, 2)), vec3(x, -0.1, 0.78)], Vec3::X * s, BUTT) }
    done(g)
}
fn rod4(g: &mut G, a: Vec3, b: Vec3) { let m = mesh::tube(&[a, b], &[0.016], 3).paint(CORD.mat, CORD.col).flag(2); g.m.append(&m); }

pub fn mesh(part: &str, lod: u8, f: u8) -> Option<MeshData> { Some(match part { "roof_slope" => slope(0.0, lod, f), "gable_end_l" => slope(-1.0, lod, f), "gable_end_r" => slope(1.0, lod, f), "hip_l" => hip(-1.0, lod, f), "hip_r" => hip(1.0, lod, f), "roof_ridge" => ridge(0.0, lod, f), "ridge_end_l" => ridge(-1.0, lod, f), "ridge_end_r" => ridge(1.0, lod, f), _ => return None }) }
/// Sloped slab for a straight face; steps of 0.625 m for a hip corner.
pub fn shapes(part: &str) -> Vec<Shape> {
    let slab = |x0: f32, x1: f32| { let a = 0.5f32.atan(); let (l, t) = ((5.0 + EAVE) / a.cos(), THICK * a.cos()); let zc = -EAVE * 0.5; let up = vec3(0.0, a.cos(), -a.sin()); Shape::Box { c: vec3((x0 + x1) * 0.5, (zc + 2.5) * 0.5, zc) + up * (t * 0.5 + 0.03), h: vec3((x1 - x0) * 0.5, t * 0.5 + 0.03, l * 0.5), rot: Quat::from_rotation_x(-a) } };
    match part { "roof_slope" => vec![slab(-2.5, 2.5)], "gable_end_l" => vec![slab(-2.5 - VERGE, 2.5)], "gable_end_r" => vec![slab(-2.5, 2.5 + VERGE)],
        "hip_l" | "hip_r" => { let s = if part == "hip_l" { 1.0 } else { -1.0 }; let n = 16; let w = (5.0 + EAVE) / n as f32; (0..n).map(|i| { let v = -EAVE + i as f32 * w; let c = (v + 5.0) * 0.5; /* square rings seen from the corner: everything from v on is at least this high */ let y1 = (v + w * 0.5) * 0.5 + THICK + 0.05; let y0 = if i == 0 { v * 0.5 } else { (v - w) * 0.5 + 0.02 }; Shape::boxy(vec3((c - 2.5) * s, (y0 + y1) * 0.5, c - 2.5), vec3(5.0 - v, y1 - y0, 5.0 - v)) }).collect() }
        "roof_ridge" | "ridge_end_l" | "ridge_end_r" => { let (a, b) = (if part == "ridge_end_l" { -2.5 - VERGE } else { -2.5 }, if part == "ridge_end_r" { 2.5 + VERGE } else { 2.5 }); vec![Shape::boxy(vec3((a + b) * 0.5, THICK + 0.02, 0.0), vec3(b - a, 0.38, 0.6))] }
        _ => vec![] }
}
pub fn register(reg: &mut MeshRegistry) { for p in PARTS { for f in 0..FINISHES { let l: Vec<(MeshData, f32)> = [(0u8, 32.0f32), (1, 95.0), (2, 1600.0)].into_iter().filter_map(|(k, d)| mesh(p, k, f).map(|m| (m, d))).collect(); reg.add_lods(&format!("kit/thatch/{p}{}", ["", ".b"][f as usize % 2]), l, shapes(p)); } } }
