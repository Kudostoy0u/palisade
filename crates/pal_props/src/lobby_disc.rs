//! Survey discs the figures of the lobby stand on (docs/HOME.md, "Four discs"): the base plate of a big field instrument, turned from one piece of steel.
//!
//! * `lobby/disc`: plain. `lobby/disc_own`: the same plate with an open channel. `lobby/disc_ring`: the glass that lies in this channel.
//! * All three share one origin: the middle of the standing surface, y = 0; the plate reaches down to -[`TOP`]. Radius [`RIM`].
//! * The ring is a mesh of its own, white, and takes the object's tint, so its colour and brightness can change from frame to frame.
//! * Brush marks run round the centre: U follows the turn, V the radius.
use crate::clutter::{build, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[px("disc", disc_plain, 1.2, 9.0, false, false), px("disc_own", disc_own, 1.2, 9.0, false, false), px("disc_ring", disc_ring, 1.2, 9.0, false, false), px("stage", stage, 9.0, 99.0, false, false)];
pub fn register(reg: &mut MeshRegistry) { let built: Vec<_> = PROPS.par_iter().map(build).collect(); for (q, (l, s)) in PROPS.iter().zip(built) { reg.add_lods(&format!("lobby/{}", q.name), l, s); } }

/// Thickness: from the ground to the standing surface.
pub const TOP: f32 = 0.140;
/// Top of the flange that carries the bolts.
const FLANGE: f32 = 0.078;
/// Channel for the light, inner and outer radius.
const CHANNEL: (f32, f32) = (0.780, 0.872);
/// The glass in it, with a black joint on both sides so that the light stands out in full sun.
const GLASS: (f32, f32) = (0.803, 0.849);
/// Plate: warm dull steel. `GunMetal` because its brushing is fine and even; `MetalBare` has a coarse grain that reflects the sky in patches.
const PLATE: S = s(Mat::GunMetal, 0x857F76);
const STEEL_B: S = s(Mat::MetalBare, 0xB3BBBF);
/// The three plain discs, so that an empty place is read at once on the dark deck. `MetalPainted` although they are bare steel: seen as flat as in the
/// lobby a real metal mirrors nothing but the evening sky, as the deck does, and both turn equally dark. This one also takes the light of the lamps;
/// what makes it metal is painted on, see [`fan`].
const BRIGHT: S = s(Mat::MetalPainted, 0x7E868A);
/// Their raised rim and the edge of the flange: rubbed bright, the outline that is seen from far away.
const EDGE: S = s(Mat::MetalPainted, 0xD5DADB);
/// Flange: blued steel, darker than the plate, so that the notches stand out against it from far away.
const BLUED: S = s(Mat::GunMetal, 0x66727F);
const BRASS: S = s(Mat::MetalBare, 0xD8A95A);
const LINE: S = s(Mat::MetalPainted, 0x39424E);
/// Outer radius.
pub const RIM: f32 = 1.10;
/// Texture repeats round the circle, a whole number so that the brush marks close.
const ROUND: f32 = 4.0 / TAU;

fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 57) }
fn j2(a: i32, b: i32) -> f32 { h2(a, b) * 2.0 - 1.0 }
const ROPE: S = s(Mat::Fabric, 0xC9B184);
fn polar(a: f32, r: f32, y: f32) -> Vec3 { vec3(a.sin() * r, y, -a.cos() * r) }
/// Turned surface through rings of (radius, height): brushed round the centre, hard edges between rings that differ in slope. `tone(a, r)` shades it.
fn turned(k: &mut K, rings: &[(f32, f32)], n: usize, p: S, tone: impl Fn(f32, f32) -> f32) {
    for w in rings.windows(2) {
        let (q, z) = (w[0], w[1]); let slope = vec2(q.1 - z.1, z.0 - q.0).normalize_or(Vec2::Y); let mut m = MeshData::new();
        for i in 0..=n { let a = i as f32 / n as f32 * TAU; for (r, y) in [q, z] { let along = r + (q.1 - y).abs(); m.verts.push(Vertex::new(polar(a, r, y), vec3(a.sin() * slope.x, slope.y, -a.cos() * slope.x), vec2(a * ROUND, along))) } }
        for i in 0..n as u32 { let o = i * 2; for t in [[o, o + 2, o + 1], [o + 1, o + 2, o + 3]] { let [a, b, c] = t.map(|j| m.verts[j as usize].p()); let nn = (b - a).cross(c - a); if nn.length_squared() < 1e-12 { continue } if nn.dot(m.verts[o as usize].n()) < 0.0 { m.idx.extend([t[0], t[2], t[1]]) } else { m.idx.extend(t) } } }
        let m = m.paint(p.m, p.c).map(|v| { let q = v.p(); let c = mul_rgb([v.col[0], v.col[1], v.col[2]], tone(q.x.atan2(-q.z), q.x.hypot(q.z))); v.col[..3].copy_from_slice(&c) }); k.raw(m);
    }
}
/// Flat inlay on the plate: polygon in (sideways, outward) metres around radius `r` at angle `a`, lifted by `up`.
fn inlay(k: &mut K, a: f32, r: f32, up: f32, poly: &[Vec2], p: S) {
    let out = polar(a, 1.0, 0.0); let side = vec3(a.cos(), 0.0, a.sin()); let mut m = MeshData::new(); for q in poly { m.verts.push(Vertex::new(out * (r + q.y) + side * q.x + Vec3::Y * (TOP + up), Vec3::Y, *q)) }
    for i in 1..poly.len() as u32 - 1 { let [a, b, c] = [0, i, i + 1].map(|j| m.verts[j as usize].p()); if (b - a).cross(c - a).y < 0.0 { m.idx.extend([0, i + 1, i]) } else { m.idx.extend([0, i, i + 1]) } } k.put(m, p);
}
fn bar(w: f32, l: f32) -> [Vec2; 4] { [vec2(-w, -l), vec2(w, -l), vec2(w, l), vec2(-w, l)].map(|v| v * 0.5) }

/// Sheen of steel that is brushed round the centre: two bright fans across from each other, one broad and one narrow pair, 0 to 1.
fn fan(a: f32) -> f32 { let lobe = |mid: f32, sharp: f32| (a - mid).cos().abs().powf(sharp); (lobe(0.42, 7.0) + 0.45 * lobe(1.72, 16.0)).min(1.0) }

/// Rim with 36 notches, one every ten degrees, as on the circle of a theodolite. `edge`: its chamfer wider and in a colour of its own.
fn rim(k: &mut K, p: S, edge: Option<S>) {
    let teeth = 36; let (y0, y1) = (0.030, FLANGE); let mut at = vec![]; for i in 0..teeth { let f = |u: f32| (i as f32 + u) / teeth as f32 * TAU; let deep = if i % 9 == 0 { 0.040 } else { 0.024 }; at.extend([(f(-0.36), RIM), (f(0.36), RIM), (f(0.41), RIM - deep), (f(0.59), RIM - deep)]) }
    let n = at.len(); let (mut m, mut bright) = (MeshData::new(), MeshData::new());
    let quad = |m: &mut MeshData, q: [Vec3; 4], ang: [f32; 4], out: Vec3| { let o = m.verts.len() as u32; let mut nn = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(out); let flip = nn.dot(out) < 0.0; if flip { nn = -nn } for (v, a) in q.into_iter().zip(ang) { m.verts.push(Vertex::new(v, nn, vec2(a * ROUND, if nn.y > 0.9 { v.x.hypot(v.z) } else { v.y }))) } if flip { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } else { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } };
    let c = if edge.is_some() { 0.014 } else { 0.007 }; let ang = |a: f32, b: f32| [a, b, b, a]; for i in 0..n { let ((a, r), (b, s)) = (at[i], at[(i + 1) % n]); let b = if i + 1 == n { b + TAU } else { b }; let out = polar((a + b) * 0.5, 1.0, 0.0);
        quad(&mut m, [polar(a, r, y0), polar(b, s, y0), polar(b, s, y1 - c), polar(a, r, y1 - c)], ang(a, b), out); quad(if edge.is_some() { &mut bright } else { &mut m }, [polar(a, r, y1 - c), polar(b, s, y1 - c), polar(b, s - c, y1), polar(a, r - c, y1)], ang(a, b), out + Vec3::Y); quad(&mut m, [polar(a, 0.97, y1), polar(b, 0.97, y1), polar(b, s - c, y1), polar(a, r - c, y1)], ang(a, b), Vec3::Y) }
    k.put(m, p); if let Some(e) = edge { k.put(bright, e) }
}
fn disc(k: &mut K, lit: bool) {
    let (steel, flange) = if lit { (PLATE, BLUED) } else { (BRIGHT, BLUED.k(1.3)) };
    let (n, far) = (match k.lod { 0 => 96, 1 => 48, _ => 28 }, k.lod == 2);
    // plinth in shadow, so that the plate seems to float a finger above the ground
    turned(k, &[(1.045, 0.034), (1.02, 0.0)], n, s(Mat::Rubber, 0x2A2D38), |_, _| 1.0); rim(k, flange, if lit { None } else { Some(EDGE) });
    // boots have polished the middle; toward the edge the steel is duller, with a few turned rings that stand out
    let worn = |a: f32, r: f32| { let p = vec3(a.sin() * r, 0.0, -a.cos() * r); let feet = [-0.17f32, 0.17].iter().map(|x| 1.0 - smoothstep(0.10, 0.44, vec2(p.x - x, p.z * 0.8).length())).fold(0.0, f32::max); let cloud = fbm3(p * 3.1, 3, 41); let sheen = if lit { 0.0 } else { 0.42 * fan(a) * smoothstep(0.03, 0.30, r) - 0.06 + 0.05 * (r * 23.0).sin() }; 0.90 + 0.24 * feet + 0.04 * cloud + 0.03 * (r * 61.0).sin() + sheen };
    let edge = |a: f32, r: f32| 0.96 + 0.05 * fbm3(vec3(a.sin(), r * 2.0, a.cos()) * 2.3, 2, 43) - if lit { 0.0 } else { 0.10 * (1.0 - fan(a)) };
    let inner: &[f32] = if far { &[0.0, 0.40, CHANNEL.0] } else { &[0.0, 0.08, 0.17, 0.27, 0.37, 0.48, 0.59, 0.69, CHANNEL.0 - 0.004] };
    let mut top: Vec<(f32, f32)> = inner.iter().map(|r| (*r, TOP)).collect(); if !far { top.push((CHANNEL.0, TOP - 0.004)) } turned(k, &top, n, steel, worn);
    let deep = if lit { TOP - 0.022 } else { TOP - 0.007 }; turned(k, &[(CHANNEL.0, TOP - 0.004), (CHANNEL.0, deep), (CHANNEL.1, deep), (CHANNEL.1, TOP - 0.004)], n, if lit { s(Mat::Rubber, 0x15161A) } else { flange.k(0.8) }, |_, _| 1.0);
    turned(k, &[(CHANNEL.1, TOP - 0.004), (CHANNEL.1 + 0.004, TOP), (0.963, TOP), (0.975, TOP - 0.010), (0.975, FLANGE)], n, if lit { steel } else { EDGE }, edge);
    if far { return }
    // graduation: a stroke every five degrees, longer every thirty; no numbers, they cannot be read from the camera
    for i in 0..72 { let a = i as f32 / 72.0 * TAU; if i % 18 == 0 { continue } let l = if i % 6 == 0 { 0.044 } else if i % 2 == 0 { 0.026 } else { 0.015 }; inlay(k, a, 0.954 - l * 0.5, 0.0006, &bar(if i % 6 == 0 { 0.0055 } else { 0.0036 }, l), LINE) }
    // four stake marks: a coral arrow on the plate, an iron peg through a lug of the flange
    for i in 0..4 { let a = i as f32 * PI * 0.5; let arrow = |g: f32| [vec2(0.0, 0.040 + g * 1.6), vec2(-0.038 - g, -0.036 - g), vec2(0.0, -0.018 - g), vec2(0.038 + g, -0.036 - g)]; for (g, up, p) in [(0.006, 0.0006, LINE), (0.0, 0.0012, CORAL)] { let q = arrow(g); inlay(k, a, 0.917, up, &[q[0], q[1], q[2]], p); inlay(k, a, 0.917, up, &[q[0], q[2], q[3]], p) }
        // the peg sits in the wide tooth, clear of the notch
        let q = polar(a, 1.034, FLANGE); k.c(q, 0.034, 0.031, 0.007, 16, 0.002, STEEL_B); k.c(q + Vec3::Y * 0.007, 0.021, 0.021, 0.016, 12, 0.004, BRASS); k.c(q + Vec3::Y * 0.023, 0.014, 0.012, 0.002, 10, 0.0, LINE) }
    // bolt circle
    for i in 0..20 { if i % 5 == 0 { continue } let a = i as f32 / 20.0 * TAU; let q = polar(a, 1.030, FLANGE); k.at(t(q.x, q.y, q.z) * ry(a * 3.0), |k| { k.c(Vec3::ZERO, 0.023, 0.022, 0.003, 14, 0.0, STEEL_B.k(0.8)); let hex = cyl(0.0165, 0.0165, 0.012, 6, k.bev(0.002), 2); k.put(hex.at(Vec3::Y * 0.003), STEEL_B.k(0.95)) }) }
    // seams of the plate and the centre mark the instrument is plumbed over
    for i in 0..4 { inlay(k, (i as f32 + 0.5) * PI * 0.5, 0.45, 0.0005, &bar(0.0032, 0.66), LINE.k(1.2)) }
    k.c(vec3(0.0, TOP - 0.004, 0.0), 0.034, 0.032, 0.0052, 24, 0.001, BRASS); for i in 0..2 { inlay(k, i as f32 * PI * 0.5, 0.0, 0.0017, &bar(0.003, 0.046), LINE) }
    // scratches of boots and tripod feet, short bright strokes
    if k.hi() { for i in 0..34 { let q = |s: i32| hash2(i, s, 57); let (a, r) = (q(1) * TAU, 0.12 + 0.60 * q(2)); let l = 0.03 + 0.09 * q(3); let e = vec2(0.0, 1.0).rotate(Vec2::from_angle(q(4) * TAU)); let w = e.perp() * 0.0011; inlay(k, a, r, 0.0004, &[e * -l * 0.5 - w, e * -l * 0.5 + w, e * l * 0.5], STEEL_B.k(if q(5) > 0.4 { 1.25 } else { 0.55 })) } }
}
fn floor(k: &mut K, f: impl Fn(&mut K)) { k.at(t(0.0, -TOP, 0.0), |k| f(k)) }
fn disc_plain(k: &mut K) { floor(k, |k| { disc(k, false); k.sc(Vec3::ZERO, RIM - 0.01, TOP) }) }
fn disc_own(k: &mut K) { floor(k, |k| { disc(k, true); k.sc(Vec3::ZERO, RIM - 0.01, TOP) }) }
/// Four bows of milky glass, parted at the seams by steel bridges; a finger's breadth above the plate, slightly domed.
fn disc_ring(k: &mut K) { floor(k, ring) }
fn ring(k: &mut K) {
    let glass = s(Mat::Emissive, 0xFFFFFF).tint().glow(150); let n = match k.lod { 0 => 24, 1 => 12, _ => 7 }; let (r0, r1) = GLASS; let gap = 0.022;
    for q in 0..4 { let (a0, a1) = ((q as f32 + 0.5) * PI * 0.5 + gap, (q as f32 + 1.5) * PI * 0.5 - gap); let prof: &[(f32, f32)] = &[(r0, TOP - 0.020), (r0, TOP - 0.001), (r0 + 0.010, TOP + 0.0025), (r1 - 0.010, TOP + 0.0025), (r1, TOP - 0.001), (r1, TOP - 0.020)];
        let us: Vec<f32> = (0..prof.len()).map(|i| i as f32).collect(); let m = grid(&us, &lin(a0, a1, n), 40.0, |i, a| { let p = prof[(i as usize).min(prof.len() - 1)]; polar(a, p.0, p.1) }); let up = m.verts.iter().map(|v| v.n().y).sum::<f32>() > 0.0;
        let m = if up { m } else { let mut m = m; for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for t in m.idx.chunks_mut(3) { t.swap(1, 2) } m }; k.put(m, glass);
        if k.lod < 2 { let a = (q as f32 + 0.5) * PI * 0.5; let p = polar(a, (r0 + r1) * 0.5, TOP - 0.009); k.at(t(p.x, p.y, p.z) * ry(-a), |k| k.b(Vec3::ZERO, vec3(0.032, 0.020, CHANNEL.1 - CHANNEL.0), 0.002, PLATE)) } }
}
// ---------------------------------------------------------------- the deck under the discs
/// Top of the deck, below the discs' standing surface: their underside at the lobby's scale of 0.78.
const DECK: f32 = -0.11;
/// Front edge (toward the camera), back edge, half width.
const DECK_Z: (f32, f32) = (-4.0, 9.0);
const DECK_X: f32 = 8.0;
/// Middles of the four discs in the lobby (sideways, back) and the radius of their feet; the cables start there.
const FEET: [Vec2; 4] = [Vec2::ZERO, vec2(0.82, 3.55), vec2(-0.96, 3.55), vec2(-1.90, 6.1)];
/// Dark ink blue with hardly any red in it: an evening sky adds that by itself.
const DECK_STEEL: S = s(Mat::GunMetal, 0x4E6278);
/// Height of painted marks: above the highest corner of a plate that lies a little askew.
const PAINTED: f32 = DECK + 0.0035;

/// Deck plate seen only from above: top, chamfers and sides, no underside. `c` is the middle of its top. Each corner has
/// a tone of its own, the front of the deck is darker, and the chamfers are rubbed bright by boots and crates.
fn plate(k: &mut K, c: Vec3, size: Vec2, tip: Quat, p: S, id: i32) {
    let ring = |inset: f32, y: f32| [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)].map(|q| (q * (size * 0.5 - Vec2::splat(inset))).extend(y)).map(|q| vec3(q.x, q.z, q.y)); let (top, rim, foot) = (ring(0.007, 0.0), ring(0.0, -0.007), ring(0.0, -0.04)); let mut m = MeshData::new();
    let mut quad = |q: [Vec3; 4], out: Vec3| { let mut n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y); let flip = n.dot(out) < 0.0; if flip { n = -n } let o = m.verts.len() as u32; for v in q { m.verts.push(Vertex::new(v, n, if n.y > 0.5 { vec2(v.x, v.z) } else { vec2(v.x + v.z, v.y) })) } if flip { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } else { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } };
    quad(top, Vec3::Y); for i in 0..4 { let j = (i + 1) % 4; let out = (rim[i] + rim[j]) * vec3(1.0, 0.0, 1.0); quad([rim[i], rim[j], top[j], top[i]], out.normalize_or(Vec3::Y) + Vec3::Y); quad([foot[i], foot[j], rim[j], rim[i]], out) }
    let slide = vec2(h2(id, 89) * 7.0, h2(id, 90) * 7.0); let m = m.map(|v| { v.uv[0] += slide.x; v.uv[1] += slide.y }).rot(tip).at(c).paint(p.m, p.c).map(|v| { let (q, n) = (v.p(), v.n()); let corner = id * 4 + (q.x > c.x) as i32 + 2 * (q.z > c.z) as i32; let rubbed = if n.y > 0.3 && n.y < 0.95 { 1.7 } else { 1.0 };
        let f = lerp(0.70, 1.0, smoothstep(DECK_Z.0, 3.0, q.z)) * (1.0 + 0.13 * j2(id, 85) + 0.09 * j2(corner, 86)) * rubbed; let c = mul_rgb([v.col[0], v.col[1], v.col[2]], f); v.col[..3].copy_from_slice(&c) });
    k.raw(m)
}
/// Painted bar on the deck, `at` and `size` as (sideways, back) in metres.
fn stripe(k: &mut K, at: Vec2, size: Vec2, p: S) { inlay(k, 0.0, 0.0, PAINTED - TOP, &bar(size.x, size.y).map(|q| q + vec2(at.x, -at.y)), p) }
/// What a survey leaves on a deck: a measured line across it with a tick every metre, and one station with cross and number. All of it far from the
/// player's ring, and long toward the back, because the camera looks along the deck from one metre up.
fn survey(k: &mut K) {
    let (cream, amber) = (CREAM.k(0.72), AMBER.k(0.78)); let z = 2.12;
    // the line is worn away where people walk, and leaves room for the cable channels
    for i in -7..7 { let gone = 0.10 + 0.22 * h2(i, 87); stripe(k, vec2(i as f32 + 0.5, z), vec2(1.0 - gone, 0.075), cream); if h2(i, 88) > 0.15 { stripe(k, vec2(i as f32, z + 0.17), vec2(0.045, if i % 5 == 0 { 0.52 } else { 0.26 }), amber) } }
    let c = vec2(-1.66, 1.12); for s in [-1.0f32, 1.0] { stripe(k, c + vec2(0.0, s * 0.27), vec2(0.045, 0.36), amber); stripe(k, c + vec2(s * 0.155, 0.0), vec2(0.19, 0.11), amber) }
    // station 14, read from the front: right in the picture is -X, up is +Z
    let n = c + vec2(-0.42, 0.0); stripe(k, n + vec2(0.06, 0.0), vec2(0.042, 0.70), cream); stripe(k, n + vec2(-0.19, 0.0), vec2(0.042, 0.70), cream); stripe(k, n + vec2(-0.045, 0.19), vec2(0.042, 0.32), cream); stripe(k, n + vec2(-0.12, -0.02), vec2(0.19, 0.10), cream);
}
/// Long scratches of dragged crates, brighter than the plate.
fn scuffs(k: &mut K) {
    for i in 0..46 { let c = vec2(3.6 * j2(i, 71), lerp(-1.6, 5.4, h2(i, 72))); let l = 0.16 + 0.42 * h2(i, 73); let e = Vec2::from_angle(0.5 * j2(i, 74)); if FEET.iter().any(|f| f.distance(c) < 0.92 + l) { continue } let w = e.perp() * 0.014; let q = [e * -l, w, e * l].map(|q| q + vec2(c.x, -c.y)); inlay(k, 0.0, 0.0, PAINTED - TOP - 0.0004, &q, DECK_STEEL.k(1.5)) }
}

/// `lobby/stage`: a loading jetty of the salvagers. Origin in the middle of the player's disc, front -Z. Broad plates with open seams, cable channels from
/// the discs to the edge, toe board, bollards and lamps at the back. Nothing within 3.2 m of the middle stands higher than 0.35 m.
fn stage(k: &mut K) {
    let (z0, z1) = DECK_Z; let (mid, long) = ((z0 + z1) * 0.5, z1 - z0); let rows = 7; let deep = long / rows as f32; let seam = 0.014; let y = DECK;
    // girders below: what shows through the seams is black
    k.jit = 0.0; k.b(vec3(0.0, y - 0.27, mid), vec3(DECK_X * 2.0 - 0.10, 0.46, long - 0.10), 0.0, s(Mat::Rubber, 0x15171D));
    // plates in a running bond, every one a little different in tone and in how flat it lies
    k.jit = 0.13; for r in 0..rows { let z = z0 + (r as f32 + 0.5) * deep; let step = 2.0f32; let shift = if r % 2 == 0 { 0.0 } else { step * 0.5 }; let mut x = -DECK_X - shift; while x < DECK_X - 0.01 { let (a, b) = (x.max(-DECK_X), (x + step).min(DECK_X)); x += step; if b - a < 0.05 { continue }
        let id = r * 40 + (a * 2.0) as i32 + 20; let c = vec3((a + b) * 0.5, y - 0.02, z); let tip = Quat::from_rotation_x(0.0016 * j2(id, 81)) * Quat::from_rotation_z(0.0016 * j2(id, 82)); plate(k, c + Vec3::Y * 0.02, vec2(b - a - seam, deep - seam), tip, DECK_STEEL, id);
        // countersunk bolts, only where the camera is near enough to see them
        if k.hi() && r < 4 && (a + b).abs() < 6.5 { for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { let q = vec3(c.x + sx * ((b - a) * 0.5 - 0.09), y - 0.001, z + sz * (deep * 0.5 - 0.09)); if FEET.iter().any(|f| f.distance(vec2(q.x, q.z)) < 0.90) { continue } k.at(t(q.x, q.y, q.z), |k| { let m = cyl(0.029, 0.021, 0.008, 8, 0.0, 2); k.put(m, STEEL_B.k(0.52)) }) } } } }
    // front: rubbing timber behind steel straps, a dull painted line on the last plates
    k.jit = 0.08; k.b(vec3(0.0, y - 0.03, z0 - 0.012), vec3(DECK_X * 2.0, 0.07, 0.05), 0.008, BLUED.k(0.8));
    for i in 0..5 { k.b(vec3(-6.4 + 3.2 * i as f32, y - 0.27, z0 - 0.02), vec3(3.17, 0.28, 0.12), 0.02, TIMBER_D.k(0.62)) } for i in 0..9 { k.b(vec3(-7.2 + 1.8 * i as f32, y - 0.27, z0 - 0.088), vec3(0.10, 0.36, 0.022), 0.0, BLUED.k(0.7)) }
    for i in 0..16 { if h2(i, 83) < 0.14 { continue } let w = 0.58 + 0.16 * h2(i, 84); k.b(vec3(-7.5 + i as f32, y + 0.0006, z0 + 0.22), vec3(w, 0.002, 0.055), 0.0, s(Mat::MetalPainted, 0x8F7C4E)) }
    // cable channels: flat covers with clips, from the feet of the discs to one trunk that leaves at the side
    let cover = s(Mat::GunMetal, 0x3C4855); let trunk = z1 - 0.55; let run = |k: &mut K, a: Vec2, b: Vec2| { let d = b - a; let l = d.length(); let q = Quat::from_rotation_y(d.x.atan2(d.y)); let c = (a + b) * 0.5; k.br(vec3(c.x, y + 0.009, c.y), vec3(0.085, 0.022, l), 0.006, q, cover);
        for i in 0..(l / 1.05) as i32 { let p = a + d * ((i as f32 + 0.5) * 1.05 / l); k.br(vec3(p.x, y + 0.012, p.y), vec3(0.13, 0.024, 0.030), 0.0, q, BLUED) } };
    for (f, out, x) in [(FEET[0], vec2(-0.96, 0.30), -2.95f32), (FEET[1], vec2(0.60, 0.72), 1.86), (FEET[2], vec2(-0.93, -0.30), -2.95), (FEET[3], vec2(0.0, 0.95), -1.78)] { let start = f + out * 0.90; let knee = vec2(x, start.y); if (knee.x - start.x).abs() > 0.05 { run(k, start, knee) } run(k, knee, vec2(x, trunk)) }
    run(k, vec2(-2.99, trunk), vec2(DECK_X - 0.05, trunk)); k.b(vec3(6.9, y + 0.13, trunk), vec3(0.42, 0.26, 0.30), 0.02, INK.k(0.9)); k.b(vec3(6.9, y + 0.17, trunk - 0.152), vec3(0.20, 0.08, 0.008), 0.0, CORAL);
    survey(k); if k.lod < 2 { scuffs(k) }
    // back: toe board on short feet
    for i in 0..5 { k.b(vec3(-6.4 + 3.2 * i as f32, y + 0.115, z1 - 0.06), vec3(3.16, 0.13, 0.035), 0.0, BLUED) } for i in 0..11 { k.b(vec3(-7.9 + 1.58 * i as f32, y + 0.09, z1 - 0.10), vec3(0.05, 0.18, 0.05), 0.0, BLUED.k(0.8)) }
    // mooring bollards and work lamps far out on both sides, a slack rope between the bollards
    let sides = |k: &mut K, m: f32| { let iron = s(Mat::GunMetal, 0x3E4552); for x in [4.25f32, 5.05] { k.lathe(vec3(x * m, y, z1 - 1.0), &[(0.21, 0.0), (0.20, 0.035), (0.112, 0.05), (0.104, 0.33), (0.158, 0.38), (0.150, 0.44), (0.0, 0.47)], 11, iron); k.lathe(vec3(x * m, y, z1 - 1.0), &[(0.119, 0.215), (0.136, 0.24), (0.119, 0.265)], 10, ROPE); k.lathe(vec3(x * m, y, z1 - 1.0), &[(0.119, 0.265), (0.136, 0.29), (0.119, 0.315)], 10, ROPE) }
        let rope: Vec<Vec3> = lin(0.0, 1.0, if k.hi() { 10 } else { 5 }).into_iter().map(|u| vec3(lerp(4.37, 4.93, u) * m, y + 0.26 - 0.17 * (u * PI).sin(), z1 - 1.1)).collect(); k.tube(&rope, &[0.022], 6, ROPE);
        let p = vec3(7.35 * m, y, 4.2); k.c(p, 0.17, 0.16, 0.03, 12, 0.006, BLUED); k.c(p, 0.045, 0.040, 0.86, 10, 0.0, iron); k.c(p + Vec3::Y * 0.86, 0.115, 0.115, 0.03, 12, 0.005, iron); k.c(p + Vec3::Y * 0.89, 0.085, 0.085, 0.17, 12, 0.0, LAMP); k.c(p + Vec3::Y * 1.06, 0.135, 0.05, 0.075, 12, 0.005, iron);
        for i in 0..4 { let a = (i as f32 + 0.5) * PI * 0.5; let q = polar(a, 0.100, 0.0) + p; k.rod(q + Vec3::Y * 0.88, q + Vec3::Y * 1.07, 0.008, 5, iron) } };
    sides(k, 1.0); sides(k, -1.0);
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn discs_fit_together() { let l: Vec<_> = PROPS[..3].iter().map(|q| (q.name, build(q).0)).collect(); for (n, l) in &l { let (a, b) = l[0].0.bounds(); println!("{n}: {:?} triangles, {a:?} to {b:?}", l.iter().map(|x| x.0.tris()).collect::<Vec<_>>()); assert!(l[0].0.tris() <= 8000 && l.windows(2).all(|w| w[1].0.tris() < w[0].0.tris()), "{n}"); assert!(b.y < 0.03 && a.y > -TOP - 0.001 && b.x <= RIM + 0.01, "{n} {a:?} {b:?}") }
        // boots stand on steel at y = 0, and nothing but the glass lies in the channel of the player's disc
        let hit = |i: usize, x: f32, z: f32| TriBvh::new(&l[i].1[0].0).hit(vec3(x, 1.0, z), -Vec3::Y, 2.0).map(|h| 1.0 - h); let mid = (GLASS.0 + GLASS.1) * 0.5;
        for i in 0..2 { for (x, z) in [(0.17, 0.05), (-0.17, -0.05), (0.4, 0.3)] { assert!(hit(i, x, z).is_some_and(|y| y.abs() < 0.004), "{i} {x} {z} {:?}", hit(i, x, z)) } }
        assert!(hit(1, mid, 0.01).is_some_and(|y| y < -0.015) && hit(2, mid, 0.01).is_some_and(|y| y > -0.002)); }
    #[test] fn deck_carries_the_discs() { let l = build(&PROPS[3]).0; let m = &l[0].0; let (a, b) = m.bounds(); println!("stage: {:?} triangles, {a:?} to {b:?}", l.iter().map(|x| x.0.tris()).collect::<Vec<_>>()); assert!(m.tris() <= 6000);
        for v in &m.verts { let p = v.p(); assert!(p.x.abs() > 3.2 || p.y < DECK + 0.35, "{p:?} stands in the picture") }
        // nothing on the deck reaches into a disc above it
        for v in &m.verts { let p = v.p(); if FEET.iter().any(|f| f.distance(vec2(p.x, p.z)) < 0.75) { assert!(p.y < DECK + 0.004, "{p:?} under a disc") } } }
}
