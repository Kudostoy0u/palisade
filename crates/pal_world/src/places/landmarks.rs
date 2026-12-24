//! Eight painted rocks, always in the same places: each one hides a locker, so players can learn them (docs/DETAILS.md, block A).
//! On the side away from the road the rock carries a coral ring at knee height, a number and an arrow:
//! so many steps round the rock, the way the arrow points, to the locker.
use super::*;

/// One painted rock: where it stands, how many steps the number says, and which way round (1: to the right of somebody reading the number, -1: to the left).
pub struct PaintedRock { pub at: Vec2, pub steps: u32, pub turn: f32 }
const fn rock(x: f32, z: f32, steps: u32, turn: f32) -> PaintedRock { PaintedRock { at: vec2(x, z), steps, turn } }

pub const ROCKS: [PaintedRock; 8] = [
    rock(330.0, 120.0, 12, 1.0), rock(430.0, -450.0, 17, -1.0), rock(500.0, 670.0, 9, 1.0), rock(-820.0, -390.0, 14, 1.0),
    rock(770.0, -470.0, 11, -1.0), rock(-70.0, 625.0, 16, 1.0), rock(790.0, 690.0, 13, -1.0), rock(200.0, -560.0, 18, 1.0),
];

const MESH: &str = "nature/rock_l_b";
const SCALE: f32 = 1.5;
/// How deep the foot of the rock sits in the ground, in metres.
const SUNK: f32 = 0.25;
/// Radius of the walk round the rock, and the length of one step.
const WALK: f32 = 4.9;
const STEP: f32 = 0.8;
/// Thickness of the paint in metres: enough to win against the stone behind it, too little to see.
const COAT: f32 = 0.012;
/// Middle of the number above the ground: over the low boulders at the foot, on the open face of the rock.
const NUMBER_Y: f32 = 2.75;
/// Size of number and arrow against the drawing in `digit`; 1.7 makes digits 1.1 m high, readable from the edge of a field.
const NUMBER_SIZE: f32 = 1.7;

pub fn mark_name(i: usize) -> String { format!("world/rock_mark_{i}") }

impl PaintedRock {
    /// Where the locker stands when the number is read from direction `front`, and the direction it faces (away from the rock).
    pub fn locker(&self, front: Vec2) -> (Vec2, Vec2) {
        let right = (-front).perp();
        let angle = self.steps as f32 * STEP / WALK;
        let out = front * angle.cos() + right * (self.turn * angle.sin());
        (self.at + out * WALK, out)
    }
}

/// Unit vector away from the nearest road: there the number is read.
pub fn front(p: &Plan, at: Vec2) -> Vec2 {
    let near = p.roads.iter().flat_map(|r| r.pts.windows(2).map(|w| { let (d, t) = crate::terrain::seg_dist(at, w[0], w[1]); (d, w[0].lerp(w[1], t)) }))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    near.map_or(Vec2::NEG_Y, |n| (at - n.1).normalize_or(Vec2::NEG_Y))
}

/// Yaw that turns a mesh's front (-Z) towards `d`.
fn yaw_to(d: Vec2) -> f32 { (-d.x).atan2(-d.y) }

/// Puts the rocks, their paint and their lockers into the plan. Call it when all roads are known.
pub fn all(p: &mut Plan) {
    for (i, r) in ROCKS.iter().enumerate() {
        let front = front(p, r.at);
        let (locker, out) = r.locker(front);
        for mesh in [MESH.to_string(), mark_name(i)] {
            p.props.push(Prop { mesh, p: r.at, y: Y::Up(-SUNK), yaw: yaw_to(front), scale: SCALE, tint: WHITE, r: 0.0 });
        }
        p.loot.push(LootAt { p: locker, kind: LootKind::Chest, yaw: yaw_to(out), y: None });
        p.clear.push((r.at, WALK + 3.6)); // no bush in front of the number
    }
}

/// Makes the paint of every rock from the rock's own surface. Without the rock mesh (block-out registries) there is no paint.
pub fn register(reg: &mut MeshRegistry) {
    let Some(id) = reg.get(MESH) else { return };
    let asset = reg.asset(id);
    let stone: Vec<(MeshData, f32)> = asset.lods.iter().cloned().zip(asset.lod_dist.iter().copied()).collect();
    for (i, r) in ROCKS.iter().enumerate() {
        if reg.get(&mark_name(i)).is_some() { continue }
        let shapes = mark(r);
        let lods = stone.iter().map(|(m, range)| (painted(m, &shapes), *range)).collect();
        reg.add_lods(&mark_name(i), lods, vec![]);
    }
}

/// A painted shape: the part of the surface inside all half spaces `n . p <= d`, on faces that look towards the reader if `front_only`.
struct Shape { planes: Vec<(Vec3, f32)>, front_only: bool }

/// Ring, number and arrow in the rock's own units. The reader stands at -Z, so his right is -X.
fn mark(r: &PaintedRock) -> Vec<Shape> {
    let up = |metres: f32| (metres + SUNK) / SCALE;
    let mut shapes = vec![Shape { planes: vec![(-Vec3::Y, -up(0.38)), (Vec3::Y, up(0.62))], front_only: false }];
    // a convex shape on the front, corners counted clockwise as the reader sees them: to his right and up from the number's middle
    let mut face = |corners: &[Vec2]| {
        let c: Vec<Vec3> = corners.iter().map(|q| vec3(-q.x * NUMBER_SIZE / SCALE, up(NUMBER_Y + q.y * NUMBER_SIZE), 0.0)).collect();
        let middle = c.iter().sum::<Vec3>() / c.len() as f32;
        let planes = (0..c.len()).map(|k| { let (a, b) = (c[k], c[(k + 1) % c.len()]); let n = (b - a).cross(Vec3::Z).normalize(); let n = if n.dot(middle - a) > 0.0 { -n } else { n }; (n, n.dot(a)) }).collect();
        shapes.push(Shape { planes, front_only: true });
    };
    let digits: Vec<u32> = if r.steps < 10 { vec![r.steps] } else { vec![r.steps / 10, r.steps % 10] };
    let pitch = 0.52;
    let first = -(digits.len() as f32 - 1.0) * 0.5 * pitch - r.turn * 0.25;
    for (k, d) in digits.iter().enumerate() { for bar in digit(*d) { let o = vec2(first + k as f32 * pitch, 0.0); face(&bar.iter().map(|q| *q + o).collect::<Vec<_>>()) } }
    let tip = r.turn * (digits.len() as f32 * 0.5 * pitch + 0.42);
    let tail = tip - r.turn * 0.34;
    face(&[vec2(tail, 0.24), vec2(tip, 0.0), vec2(tail, -0.24)]);
    shapes
}

/// Bars of a stencilled digit, 0.36 m wide and 0.66 m high, as corners round its middle. The digit's outer corners are cut off.
fn digit(d: u32) -> Vec<Vec<Vec2>> {
    const W: f32 = 0.18; const H: f32 = 0.33; const T: f32 = 0.115; const GAP: f32 = 0.015;
    // top, upper right, lower right, bottom, lower left, upper left, middle
    let on: [bool; 7] = [d != 1 && d != 4, d != 5 && d != 6, d != 2, d != 1 && d != 4 && d != 7, matches!(d, 0 | 2 | 6 | 8), !matches!(d, 1 | 2 | 3 | 7), !matches!(d, 0 | 1 | 7)];
    let across = |y: f32| (vec2(-W + T + GAP, y), vec2(W - T - GAP, y + T));
    let upright = |x: f32, y: f32| (vec2(x, y + GAP), vec2(x + T, y + H - GAP));
    let bars = [across(H - T), upright(W - T, 0.0), upright(W - T, -H), across(-H), upright(-W, -H), upright(-W, 0.0), across(-T * 0.5)];
    let corner = W + H - 0.075;
    bars.into_iter().zip(on).filter(|b| b.1).map(|((lo, hi), _)| {
        let mut c = vec![vec3(lo.x, hi.y, 0.0), hi.extend(0.0), vec3(hi.x, lo.y, 0.0), lo.extend(0.0)];
        for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { c = clip(&c, vec3(x, y, 0.0), corner) }
        c.into_iter().map(|q| vec2(q.x, q.y)).collect()
    }).collect()
}

/// The parts of `stone` inside the shapes, lifted by the thickness of the coat.
fn painted(stone: &MeshData, shapes: &[Shape]) -> MeshData {
    let mut m = MeshData::new();
    let col = mesh::rgb(CORAL);
    for t in stone.idx.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| stone.verts[t[k] as usize].p());
        let n = (c[1] - c[0]).cross(c[2] - c[0]).normalize_or_zero();
        if n == Vec3::ZERO || n.y.abs() > 0.9 { continue }
        for s in shapes {
            if s.front_only && n.z > -0.15 { continue }
            let mut poly = c.to_vec();
            for (pn, d) in &s.planes { poly = clip(&poly, *pn, *d) }
            if poly.len() < 3 { continue }
            let first = m.verts.len() as u32;
            for q in &poly { let mut v = Vertex::new(*q + n * (COAT / SCALE), n, vec2(q.x + q.z, q.y)); v.mat = Mat::Flat as u8; v.col = [col[0], col[1], col[2], v.col[3]]; m.verts.push(v) }
            for k in 1..poly.len() as u32 - 1 { m.idx.extend([first, first + k, first + k + 1]) }
        }
    }
    m
}

/// The part of a convex polygon where `n . p <= d`.
fn clip(poly: &[Vec3], n: Vec3, d: f32) -> Vec<Vec3> {
    let mut o = Vec::with_capacity(poly.len() + 1);
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let (ea, eb) = (n.dot(a) - d, n.dot(b) - d);
        if ea <= 0.0 { o.push(a) }
        if (ea < 0.0 && eb > 0.0) || (ea > 0.0 && eb < 0.0) { o.push(a.lerp(b, ea / (ea - eb))) }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Number and arrow lie on the rock as a whole, at every distance: no part hangs over an edge or a hollow.
    #[test]
    fn numbers_are_complete() {
        let reg = crate::proxy::dev_registry();
        // painted area above the ring as the reader sees it, in square metres
        let seen = |m: &MeshData| -> f32 { m.idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| m.verts[t[k] as usize].p())).filter(|c| c[0].y > 1.0).map(|c| (c[1] - c[0]).cross(c[2] - c[0]).z.abs() * 0.5 * SCALE * SCALE).sum() };
        let mut board = MeshData::new();
        for (x, y) in [(-9.0, 0.0), (-9.0, 9.0), (9.0, 9.0), (9.0, 0.0)] { board.verts.push(Vertex::new(vec3(x, y, 0.0), -Vec3::Z, Vec2::ZERO)) }
        board.idx = vec![0, 1, 2, 0, 2, 3];
        for (i, r) in ROCKS.iter().enumerate() {
            let Some(id) = reg.get(&mark_name(i)) else { println!("no rock mesh here, nothing to check"); return };
            let whole = seen(&painted(&board, &mark(r)));
            for (lod, m) in reg.asset(id).lods.iter().enumerate() {
                let part = seen(m) / whole;
                println!("number {} at distance step {lod}: {:.0} % of {whole:.2} m2 on the rock, {} triangles", r.steps, part * 100.0, m.tris());
                assert!((0.93..1.12).contains(&part), "number {} at distance step {lod}: {:.0} % of it on the rock", r.steps, part * 100.0);
            }
        }
    }
}
