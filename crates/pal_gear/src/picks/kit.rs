//! What all wardrobe pickaxes share: measures of the hand and the swing, distance-field tools for forged, cast and wound things, and the step from
//! fields to meshes (game mesh, dense sculpt for pal_bake, far versions).
//!
//! FIELD SPACE: x right, y up from the palm, z towards `gear/pickaxe`'s trailing blade. In the world this z is -Z, so the side that STRIKES has
//! NEGATIVE field z. Metres. A field returns the distance to the surface, negative inside; it may be too small, never too large.
use crate::guns::Sockets;
use crate::tk::{self, g};
use pal_core::math::{fbm3, hash2, saturate, smoothstep};
use pal_core::mesh::{mix_rgb, rgb, sdf_mesh};
use pal_core::*;
use rayon::prelude::*;
pub use pal_core::math::{lerp, sdf::*};
pub use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

pub type V = Vec3;
/// Field of one part. The flag asks for the fine relief that only the bake sees (tool marks, dents, fibres): keep it within 3 mm of the plain shape.
pub type Field = fn(V, bool) -> f32;

// ---------- measures, the same for every pickaxe so that one swing fits all ----------
/// Middle of the head above the palm.
pub const HEAD: f32 = 0.432;
/// Lower end of the handle.
pub const FOOT: f32 = -0.222;
/// The striking face lies this far ahead of the handle.
pub const STRIKE: f32 = 0.300;
/// Where the left hand holds.
pub const LEFT: f32 = -0.150;
/// Forward sweep of the handle's axis: straight through palm and head, kicked out at the foot.
pub const fn sweep(y: f32) -> f32 {
    if y < -0.055 { let d = y + 0.055; 0.95 * d * d } else { 0.0 }
}
/// Attachment points of a pickaxe that strikes at height `y`, `reach` ahead of the handle.
pub const fn sockets(y: f32, reach: f32) -> Sockets {
    Sockets { muzzle: g(0.0, y, -reach), left_hand: g(0.0, LEFT, sweep(LEFT)), eject: g(0.0, HEAD, 0.0), mag: g(0.0, HEAD, 0.0), sight: g(0.0, HEAD + 0.078, 0.0) }
}

// ---------- plain bodies ----------
/// (distance from the axis plane, position along it) of `p` round `c`; axis 0 x, 1 y, 2 z.
fn split(p: V, c: V, axis: usize) -> (Vec2, f32) {
    let q = p - c;
    match axis { 0 => (vec2(q.y, q.z), q.x), 1 => (vec2(q.x, q.z), q.y), _ => (vec2(q.x, q.y), q.z) }
}
/// Cylinder along an axis: radius, half length, rounding of its rims.
pub fn cyl(p: V, c: V, axis: usize, r: f32, half: f32, round: f32) -> f32 {
    let (u, a) = split(p, c, axis);
    let d = vec2(u.length() - r + round, a.abs() - half + round);
    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0) - round
}
/// Hexagonal nut or bolt head with the rounded corners a real one has: half width across the flats, half height.
pub fn hex(p: V, c: V, axis: usize, r: f32, half: f32) -> f32 {
    let (u, a) = split(p, c, axis);
    let (w, u) = (u.length(), u.abs());
    si((u.x * 0.866 + u.y * 0.5).max(u.y) - r, si(a.abs() - half, w + a.abs() * 0.5 - r * 1.08 - half * 0.5, 0.001), 0.0015)
}
/// Domed rivet head sitting on a surface: centre of its foot, outward direction, radius.
pub fn rivet(p: V, foot: V, out: V, r: f32) -> f32 {
    let q = p - foot;
    let h = q.dot(out);
    si(sphere(p, foot - out * r * 0.45, r * 1.12), -h - r * 0.4, 0.0006)
}
/// Flat shape in the (z, y) plane given by its signed distance `d`, thickness 2 `half` across x, rounded edges.
pub fn sheet(d: f32, x: f32, half: f32, round: f32) -> f32 {
    let q = vec2(d + round, x.abs() - half + round);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - round
}
/// Signed distance to a closed polygon, for `sheet`.
pub fn poly(q: Vec2, points: &[Vec2]) -> f32 { tk::poly(q, points) }
/// A bar that follows points with their radii (hooks, tines, horns); `k` blends the joints.
pub fn bar(p: V, points: &[(V, f32)], k: f32) -> f32 {
    points.windows(2).fold(1.0, |d, w| su(d, cone(p, w[0].0, w[1].0, w[0].1, w[1].1), k))
}
/// Points on a curve through `points`, `sub` per span, so that `bar` bends smoothly. Radii are carried along.
pub fn curve(points: &[(V, f32)], sub: u32) -> Vec<(V, f32)> {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    let mut out = vec![];
    for i in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..sub {
            let t = k as f32 / sub as f32;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((vec3(f(a.0.x, b.0.x, c.0.x, d.0.x), f(a.0.y, b.0.y, c.0.y, d.0.y), f(a.0.z, b.0.z, c.0.z, d.0.z)), lerp(b.1, c.1, t)));
        }
    }
    out.extend(points.last());
    out
}

/// Smooth plane curve through `points`, `sub` steps per span.
pub fn curve2(points: &[(f32, f32)], sub: u32) -> Vec<Vec2> {
    let in_space: Vec<(V, f32)> = points.iter().map(|p| (vec3(p.0, p.1, 0.0), 0.0)).collect();
    curve(&in_space, sub).iter().map(|p| p.0.truncate()).collect()
}
/// Where `q` lies along a plane curve: (distance, positive on its left; share of the way 0 to 1).
pub fn along(q: Vec2, points: &[Vec2]) -> (f32, f32) {
    let spans = points.len().saturating_sub(1).max(1) as f32;
    let mut best = (f32::MAX, 0.0, 1.0);
    for (i, w) in points.windows(2).enumerate() {
        let (e, a) = (w[1] - w[0], q - w[0]);
        let t = (a.dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let d = (a - e * t).length_squared();
        if d < best.0 { best = (d, (i as f32 + t) / spans, if e.perp_dot(a) < 0.0 { -1.0 } else { 1.0 }) }
    }
    (best.0.sqrt() * best.2, best.1)
}

// ---------- handles ----------
/// Handle with an oval section round the swept axis: half width `rx`, half depth `rz`. Not cut off at its ends.
pub fn oval(p: V, rx: f32, rz: f32) -> f32 {
    let q = vec2(p.x / rx, (p.z - sweep(p.y)) / rz);
    let (long, steep) = (q.length(), vec2(q.x / rx, q.y / rz).length().max(1e-6));
    if long < 0.3 { return -0.7 * rx.min(rz) }
    long * (long - 1.0) / steep
}
/// Height of `p` over the point of the axis at `y`, measured along the axis, so that rings and cuts sit square on the leaning foot.
pub fn level(p: V, y: f32) -> f32 {
    let lean = if y < -0.055 { 1.9 * (y + 0.055) } else { 0.0 };
    ((p.y - y) + lean * (p.z - sweep(y))) / (1.0 + lean * lean).sqrt()
}
/// Cut `d` off below `y0` and above `y1`, square to the axis, edges rounded by `k`.
pub fn span(d: f32, p: V, y0: f32, y1: f32, k: f32) -> f32 { si(d, level(p, y1).max(-level(p, y0)), k) }
/// Rope, cord or wire wound round a core. `core` = distance to the core's surface, `r` = radius of the strand, `pitch` = rise per turn.
/// With `hi` the strand is laid from three yarns.
pub fn wound(p: V, core: f32, y0: f32, y1: f32, r: f32, pitch: f32, hi: bool) -> f32 {
    let a = (p.z - sweep(p.y)).atan2(p.x) / TAU;
    let turns = (p.y - y0) / pitch - a;
    let dy = (turns - turns.round()) * pitch;
    let q = vec2(core - r * 0.85, dy);
    let mut d = q.length() - r;
    if hi { d += 0.13 * r * (1.0 - (q.y.atan2(q.x) * 3.0 + (turns.round() + a) * TAU * 9.0).sin().abs()) }
    span(d, p, y0, y1, r * 0.8) * 0.8
}
/// Strap wound as a helix, every turn lapping over the one below. `thick` = at the lap.
pub fn strapped(p: V, core: f32, y0: f32, y1: f32, thick: f32, pitch: f32, hi: bool) -> f32 {
    let a = (p.z - sweep(p.y)).atan2(p.x) / TAU;
    let s = (p.y + 0.0016 * (a * TAU * 2.0 + p.y * 40.0).sin()) / pitch - a;
    let u = s - s.floor();
    let lap = smoothstep(0.0, 0.10, u) * (1.0 - 0.55 * u);
    let mut d = span(core - thick * (0.38 + 0.62 * lap), p, y0, y1, 0.004) * 0.8;
    if hi {
        d += 0.0005 * fbm3(p * 90.0, 2, 7) + 0.0006 * hash2(s.floor() as i32, 3, 5);
        d -= 0.0007 * smoothstep(0.78, 0.90, u) * (1.0 - smoothstep(0.93, 0.99, u));
    }
    d
}

// ---------- marks of making and of use (for the fine sculpt) ----------
/// Planished hammer facets, 0 to about 0.8: multiply by the depth. `cell` = size of one blow.
pub fn facet(p: V, cell: f32, seed: u32) -> f32 {
    let q = p / cell;
    let b = q.floor();
    let mut near = 9.0f32;
    for k in -1..=1 { for j in -1..=1 { for i in -1..=1 {
        let c = b + vec3(i as f32, j as f32, k as f32);
        let h = |s: i32| hash2(c.x as i32 * 57 + c.y as i32, c.z as i32 * 131 + s, seed);
        near = near.min((c + vec3(h(1), h(2), h(3)) - q).length_squared());
    } } }
    near.sqrt().min(1.0)
}
/// Skin of a forging: broad blows and scale.
pub fn forged(d: f32, p: V, seed: u32) -> f32 { d + 0.0012 * (facet(p, 0.0165, seed) - 0.45) + 0.0003 * fbm3(p * 70.0, 2, seed) }
/// Skin of a sand casting.
pub fn cast(d: f32, p: V, seed: u32) -> f32 { d + 0.0007 * fbm3(p * 55.0, 3, seed) + 0.0003 * facet(p, 0.0075, seed) }
/// Dents and bruised edges: (centre on the surface, radius 4 to 10 mm). Shallow bowls without a rim, longer than wide, each turned another way.
pub fn dents(d: f32, p: V, at: &[(V, f32)]) -> f32 {
    at.iter().enumerate().fold(d, |d, (i, (c, r))| {
        let q = p - *c;
        if q.length_squared() > 9.0 * r * r { return d }
        let turn = i as f32 * 2.4 + 0.5;
        let along = q.dot(vec3(turn.cos() * 0.5, turn.sin() * 0.7, 0.6).normalize());
        let far = (q.length_squared() - 0.60 * along * along) / (r * r);
        d + 0.0016 * (-1.6 * far * (1.0 + 0.5 * (fbm3(p * 120.0, 2, 29) - 0.5))).exp()
    })
}
/// Weld bead along a line: rippled like laid by hand.
pub fn bead(p: V, a: V, b: V, r: f32, hi: bool) -> f32 {
    let t = saturate((p - a).dot(b - a) / (b - a).length_squared().max(1e-9));
    let ripple = if hi { 0.18 * r * (t * a.distance(b) / (r * 0.75) * PI).sin().abs() } else { 0.0 };
    capsule(p, a, b, r) + ripple
}
/// Long fibres and shallow checks of split or planed wood that runs along y.
pub fn woody(d: f32, p: V, seed: u32) -> f32 {
    let q = vec3(p.x, p.y * 0.06, p.z);
    d + 0.0007 * fbm3(q * 170.0, 3, seed) + 0.0010 * smoothstep(0.30, 0.48, fbm3(q * 95.0, 2, seed + 1))
}

// ---------- from fields to meshes ----------
/// One part: its look family (`kind`, see bake/picks.rs), plain paint for the far versions, the box it lies in, its cells and its triangle budget.
pub struct Def {
    pub name: &'static str, pub kind: &'static str, pub mat: Mat, pub col: u32,
    pub lo: V, pub hi: V,
    /// cell of the grid for the game mesh, triangles it is reduced to, cell for the dense sculpt; metres
    pub cell: f32, pub tris: usize, pub fine: f32,
    pub f: Field,
    /// direction of brush marks and wood fibres
    pub grain: V,
}
impl Def {
    /// Fibres and brush marks follow the blow instead of the handle.
    pub fn lengthwise(self) -> Def { Def { grain: V::Z, ..self } }
}
/// `paint` = material and plain colour, `bounds` from [`within`], `grid` = cell, triangles, fine cell.
pub fn part(name: &'static str, kind: &'static str, paint: (Mat, u32), bounds: (V, V), grid: (f32, usize, f32), f: Field) -> Def {
    Def { name, kind, mat: paint.0, col: paint.1, lo: bounds.0, hi: bounds.1, cell: grid.0, tris: grid.1, fine: grid.2, f, grain: V::Y }
}
/// Box in field space: half width in x, then y and z ranges. Leave 4 mm of air on every side: a part that touches its box is cut open.
pub const fn within(x: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> (V, V) { (Vec3::new(-x, y0, z0), Vec3::new(x, y1, z1)) }

/// Far versions: triangles, largest error (share of the part's size), used up to this distance.
const FAR: [(f32, f32, f32); 2] = [(3000.0, 0.05, 28.0), (1050.0, 0.12, 90.0)];

/// `title` and `line` stand in the Locker.
pub struct Pick { pub mesh: &'static str, pub title: &'static str, pub line: &'static str, pub parts: fn() -> Vec<Def>, pub sockets: Sockets }
/// One bakeable part: game mesh and dense sculpt of the same shape.
pub struct SculptPart { pub name: &'static str, pub kind: &'static str, pub col: u32, pub grain: V, pub low: MeshData, pub high: MeshData }

fn mesh(d: &Def, dense: bool) -> MeshData {
    let field = |p: V| vec3(p.x, p.y, -p.z);
    let (lo, hi) = (vec3(d.lo.x, d.lo.y, -d.hi.z), vec3(d.hi.x, d.hi.y, -d.lo.z));
    let m = sdf_mesh(lo, hi, if dense { d.fine } else { d.cell }, |p| (d.f)(field(p), dense), |_, _, _| {});
    let m = if dense { m } else { m.simplified(d.tris as f32 / m.tris().max(1) as f32, 0.02).smooth_normals(46.0) };
    let mut m = m.paint(d.mat, rgb(d.col));
    if dense { return m }
    // plain paint for the far versions: lighter on convex edges, darker in creases, from the curvature of the field itself
    let (base, hot) = (rgb(d.col), mix_rgb(rgb(d.col), [255, 246, 226], 0.22));
    for v in &mut m.verts {
        let p = field(v.p());
        let e = 0.0030;
        let around: f32 = [Vec3::X, Vec3::Y, Vec3::Z].iter().map(|a| (d.f)(p + *a * e, false) + (d.f)(p - *a * e, false)).sum();
        let bend = (around - 6.0 * (d.f)(p, false)) / e;
        let c = mix_rgb(base, hot, smoothstep(0.55, 1.3, bend + 0.35 * fbm3(p * 40.0, 2, 5)));
        let shade = 1.0 - 0.16 * smoothstep(0.25, 1.0, -bend);
        v.col[..3].copy_from_slice(&c.map(|c| (c as f32 * shade) as u8));
        v.wind = 0;
    }
    m
}
impl Pick {
    /// Game mesh and dense sculpt of every part. Takes seconds: for the bake and for tests, never for the game.
    pub fn sculpt(&self) -> Vec<SculptPart> {
        (self.parts)().par_iter().map(|d| SculptPart { name: d.name, kind: d.kind, col: d.col, grain: d.grain, low: mesh(d, false), high: mesh(d, true) }).collect()
    }
    /// The two far versions, about 3,000 and 1,000 triangles, with their distances, in plain paint. The first level is the baked mesh.
    pub fn far(parts: &[SculptPart]) -> Vec<(MeshData, f32)> {
        let whole = |share: f32, error: f32| {
            let mut m = MeshData::new();
            // each part keeps its share, so that no small one disappears or eats the budget
            for p in parts { m.append(&p.low.simplified(share, error).smooth_normals(50.0)); }
            tk::bake(m, 48, 0.06, false)
        };
        let all = parts.iter().map(|p| p.low.tris()).sum::<usize>().max(1) as f32;
        FAR.map(|(tris, error, until)| (whole(tris / all, error), until)).to_vec()
    }
}

/// Rules every pickaxe keeps; call it from a test in the pickaxe's own file. Prints the figures.
pub fn check(pick: &Pick) {
    use pal_core::mesh::TriBvh;
    let parts = pick.sculpt();
    let (mut low, mut high, mut whole) = (0, 0, MeshData::new());
    for s in &parts {
        assert!(!s.low.idx.is_empty() && !s.high.idx.is_empty(), "{} is empty", s.name);
        let bvh = TriBvh::new(&s.low);
        let step = (s.high.verts.len() / 4000).max(1);
        let gap = |v: &Vertex| [v.n(), -v.n()].iter().filter_map(|d| bvh.hit(v.p(), *d, 0.02)).fold(0.02f32, f32::min);
        let off: Vec<bool> = s.high.verts.iter().step_by(step).map(|v| gap(v) > 0.006).collect();
        let off = off.iter().filter(|x| **x).count() as f32 / off.len() as f32;
        println!("{:10} {:10} low {:5} high {:7} further than 6 mm {:.1} %", s.name, s.kind, s.low.tris(), s.high.tris(), off * 100.0);
        // rays that slip past a sharp edge count as well, hence the generous share
        assert!(off < 0.10, "{}: {:.0} % of the sculpt is over 6 mm from the game mesh", s.name, off * 100.0);
        low += s.low.tris(); high += s.high.tris(); whole.append(&s.low);
    }
    let (a, b) = whole.bounds();
    let far: Vec<usize> = Pick::far(&parts).iter().map(|l| l.0.tris()).collect();
    println!("{}: {low} triangles, far {far:?}, sculpt {high}, from {a:?} to {b:?}", pick.mesh);
    assert!((8_000..=15_000).contains(&low), "{low} game triangles");
    assert!((250_000..=2_500_000).contains(&high), "{high} sculpt triangles");
    // the stock tool reaches from -0.278 to 0.525 in height, -0.367 to 0.298 along the blow, 0.078 to the side
    assert!(a.y > -0.300 && b.y < 0.560 && a.z > -0.400 && b.z < 0.345 && b.x.max(-a.x) < 0.095, "outside the space of the swing");
    let bvh = TriBvh::new(&whole);
    let reach = |p: Vec3| (0..200).map(|i| { let a = i as f32 * 2.399_963; let y = 1.0 - (i as f32 + 0.5) / 100.0; let r = (1.0 - y * y).sqrt(); vec3(a.cos() * r, y, a.sin() * r) }).filter_map(|d| bvh.hit(p, d, 0.2)).fold(0.2f32, f32::min);
    let strike = reach(pick.sockets.muzzle);
    println!("striking point {:.1} mm from the surface", strike * 1000.0);
    assert!(strike < 0.008 && (pick.sockets.muzzle.z - STRIKE).abs() < 0.03, "the striking face belongs {STRIKE} m ahead");
    // both hands close round 15 to 27 mm of handle
    for y in [-0.040f32, -0.020, 0.0, 0.020, 0.040, LEFT - 0.03, LEFT, LEFT + 0.03] {
        let c = vec3(0.0, y, -sweep(y));
        for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            let r = bvh.hit(c + d * 0.08, -d, 0.08).map_or(0.0, |t| 0.08 - t);
            assert!((0.015..=0.031).contains(&r), "handle radius {:.1} mm at height {y}", r * 1000.0);
        }
    }
}
