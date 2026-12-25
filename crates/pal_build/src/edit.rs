//! Edit vocabulary: which cell selections exist for each piece, the plates they are made of, their colliders, and cell picking.
use crate::plate::*;
use crate::*;
use std::sync::OnceLock;

/// Every accepted removal mask, 0 (whole piece) first. Anything else is rejected while editing.
pub fn legal_masks(kind: PieceKind) -> &'static [u16] {
    const fn m(b: &[u16]) -> u16 { let mut r = 0; let mut i = 0; while i < b.len() { r |= 1 << b[i]; i += 1 } r }
    // wall cells:  6 7 8
    //              3 4 5
    //              0 1 2
    const WALL: &[u16] = &[0,
        m(&[3]), m(&[4]), m(&[5]), m(&[3, 5]), m(&[3, 4]), m(&[4, 5]), m(&[3, 4, 5]),                    // windows: single, pair, wide, slot
        m(&[7]), m(&[4, 7]), m(&[1, 4, 7]),                                                              // crenel, deep crenel, full-height gap
        m(&[1, 4]), m(&[0, 3]), m(&[2, 5]), m(&[0, 3, 5]), m(&[2, 5, 3]), m(&[0, 3, 2, 5]),              // doors, door + window, twin side doors
        m(&[0, 1, 3, 4]), m(&[1, 2, 4, 5]),                                                              // wide arches
        m(&[6, 7, 8]), m(&[3, 4, 5, 6, 7, 8]), m(&[4, 6, 7, 8]),                                         // two-thirds, low wall, low wall with raised ends
        m(&[0, 3, 6]), m(&[2, 5, 8]), m(&[0, 1, 3, 4, 6, 7]), m(&[1, 2, 4, 5, 7, 8]),                    // side strips open, pillars
        m(&[0, 3, 6, 7, 8]), m(&[2, 5, 6, 7, 8]), m(&[1, 4, 6, 7, 8]),                                   // two-thirds height with a passage
        m(&[4, 5, 7, 8]), m(&[3, 4, 6, 7]),                                                              // L shapes
        m(&[6]), m(&[3, 6, 7]), m(&[0, 3, 4, 6, 7, 8]), m(&[8]), m(&[5, 7, 8]), m(&[2, 4, 5, 6, 7, 8]),  // sloping tops: clipped corner, half, small wedge
        m(&[0]), m(&[0, 1, 3]), m(&[2]), m(&[1, 2, 5]),                                                  // sloping undersides
        m(&[6, 8])];                                                                                     // gable
    // flat cells:  2 3   (far)
    //              0 1   (near)
    const FLOOR: &[u16] = &[0, 1, 2, 4, 8, 3, 12, 5, 10, 14, 13, 11, 7];
    const RAMP: &[u16] = &[0, 5, 10, 1, 2, 4, 8, 3, 12, 9, 6];
    const PYRAMID: &[u16] = &[0, 1, 2, 4, 8, 3, 12, 5, 10, 9, 6, 14, 13, 11, 7];
    match kind { PieceKind::Wall => WALL, PieceKind::Floor => FLOOR, PieceKind::Ramp => RAMP, PieceKind::Pyramid => PYRAMID }
}

const H: f32 = GRID * 0.5;
fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Vec2> { vec![vec2(x0, y0), vec2(x1, y0), vec2(x1, y1), vec2(x0, y1)] }

/// Plates (flat slabs) making up a shape. Colliders and meshes are both derived from these, which is what keeps them in agreement.
pub fn plates(kind: PieceKind, mask: u16) -> Vec<Plate> {
    match kind {
        PieceKind::Wall => vec![Plate { region: wall_region(mask), frame: wall_frame(), z1: TOP, z0: -TOP, part: Part::Wall }],
        PieceKind::Floor => vec![Plate { region: Region::tiles(2, 2, H, H, vec2(-H, -H), mask), frame: flat_frame(0.0, 0.0, 0.0), z1: TOP, z0: -TOP, part: Part::Floor }],
        PieceKind::Ramp => {
            let k = GRID_H / GRID; let t = TOP * 2.0 * (1.0 + k * k).sqrt(); // vertical thickness giving 0.22 across the slope
            // a flight: plan rectangle rising by k per metre along +-X or +-Y, from height y0 at its low edge
            let fl = |x0: f32, z0: f32, x1: f32, z1: f32, dir: Vec2, y0: f32| { let low = if dir.x + dir.y > 0.0 { vec2(x0, z0) } else { vec2(x1, z1) }; let g = dir * k; let slope = g.length() > 0.0;
                Plate { region: Region::Convex(rect(x0, z0, x1, z1)), frame: flat_frame(g.x, g.y, y0 - g.dot(low)), z1: TOP, z0: if slope { TOP - t } else { -TOP }, part: if !slope { Part::Landing } else if dir.x != 0.0 { Part::FlightX } else { Part::FlightY } } };
            let (u, r, l, o) = (vec2(0., 1.), vec2(1., 0.), vec2(-1., 0.), Vec2::ZERO); let d = -u; let m = GRID_H * 0.5;
            match mask { 5 => vec![fl(0., -H, H, H, u, 0.)], 10 => vec![fl(-H, -H, 0., H, u, 0.)],
                1 => vec![fl(0., -H, H, 0., u, 0.), fl(0., 0., H, H, o, m), fl(-H, 0., 0., H, l, m)], 2 => vec![fl(-H, -H, 0., 0., u, 0.), fl(-H, 0., 0., H, o, m), fl(0., 0., H, H, r, m)],
                4 => vec![fl(-H, -H, 0., 0., r, 0.), fl(0., -H, H, 0., o, m), fl(0., 0., H, H, u, m)], 8 => vec![fl(0., -H, H, 0., l, 0.), fl(-H, -H, 0., 0., o, m), fl(-H, 0., 0., H, u, m)],
                3 => vec![fl(-H, 0., H, H, l, 0.)], 12 => vec![fl(-H, -H, H, 0., r, 0.)],
                9 => vec![fl(0., -H, H, 0., u, 0.), fl(-H, 0., H, H, o, m), fl(-H, -H, 0., 0., d, m)], 6 => vec![fl(-H, -H, 0., 0., u, 0.), fl(-H, 0., H, H, o, m), fl(0., -H, H, 0., d, m)],
                _ => vec![fl(-H, -H, H, H, u, 0.)] }
        }
        PieceKind::Pyramid => {
            // sits 25 mm proud of a floor or ramp sharing the cell so the surfaces never coincide
            let top = TOP + 0.025; let up = |i: usize| if mask >> i & 1 == 1 { PYRAMID_H } else { 0.0 };
            let c = [vec3(-H, -H, up(0)), vec3(H, -H, up(1)), vec3(H, H, up(3)), vec3(-H, H, up(2))]; let mut out = vec![];
            let mut face = |p: Vec<Vec3>, part: Part| { let n = (p[1] - p[0]).cross(p[2] - p[0]); let (gx, gy) = (-n.x / n.z, -n.y / n.z); let g2 = 1.0 + gx * gx + gy * gy;
                out.push(Plate { region: Region::Convex(p.iter().map(|q| q.truncate()).collect()), frame: flat_frame(gx, gy, p[0].z - gx * p[0].x - gy * p[0].y), z1: top, z0: top - TOP * 2.0 * g2.sqrt(), part }) };
            match mask {
                0 => { let a = vec3(0., 0., PYRAMID_H); for i in 0..4 { face(vec![c[i], c[(i + 1) % 4], a], Part::Face(i as u8)) } }
                3 | 12 => face(c.to_vec(), Part::Leaf(true)), 5 | 10 => face(c.to_vec(), Part::Leaf(false)),
                // folded along the diagonal that joins two equal corners (for opposite lifts: the raised ridge)
                1 | 8 | 14 | 7 | 6 => { face(vec![c[0], c[1], c[3]], Part::Leaf(true)); face(vec![c[1], c[2], c[3]], Part::Leaf(true)) }
                _ => { face(vec![c[0], c[1], c[2]], Part::Leaf(true)); face(vec![c[0], c[2], c[3]], Part::Leaf(true)) }
            }
            out
        }
    }
}

fn wall_region(mask: u16) -> Region {
    // sloped cuts all run parallel to the wall's diagonal and pass through tile corners, so removed cells are always fully open
    let has = |b: u16| mask >> b & 1 == 1; let full = rect(-H, 0.0, H, GRID_H); let (tw, th) = (GRID / 3.0, GRID_H / 3.0); let k = th / tw;
    // keep the side of the line (through tile-lattice point) that lies below / above it
    let cut = |p: &[Vec2], i: f32, j: f32, rising: bool, below: bool| { let q = vec2(-H + tw * i, th * j); let d = vec2(1.0, if rising { k } else { -k }).normalize(); let n = if below { d.perp() } else { -d.perp() }; clip_half(p, n, n.dot(q)) };
    let ul = has(6) && !has(1) && !has(5) && (mask == 1 << 6 || mask == 1 << 3 | 1 << 6 | 1 << 7 || mask == 0b111_011_001 || mask == 1 << 6 | 1 << 8);
    let ur = has(8) && (mask == 1 << 8 || mask == 1 << 5 | 1 << 7 | 1 << 8 || mask == 0b111_110_100 || mask == 1 << 6 | 1 << 8);
    let mut p = full; let mut sloped = false;
    if ul { let (i, j) = if has(0) { (1.0, 0.0) } else if has(3) { (0.0, 0.0) } else { (0.0, 1.0) }; p = cut(&p, i, j, true, true); sloped = true }
    if ur { let (i, j) = if has(2) { (2.0, 0.0) } else if has(5) { (3.0, 0.0) } else { (3.0, 1.0) }; p = cut(&p, i, j, false, true); sloped = true }
    if mask == 1 || mask == 1 << 0 | 1 << 1 | 1 << 3 { p = cut(&p, 0.0, if mask == 1 { 2.0 } else { 3.0 }, false, false); sloped = true }
    if mask == 1 << 2 || mask == 1 << 1 | 1 << 2 | 1 << 5 { p = cut(&p, 3.0, if mask == 4 { 2.0 } else { 3.0 }, true, false); sloped = true }
    if sloped { Region::Convex(p) } else { Region::tiles(3, 3, tw, th, vec2(-H, 0.0), mask) }
}

/// Colliders in the piece's local frame, cached per shape.
pub fn piece_shapes(kind: PieceKind, mask: u16) -> &'static [Shape] {
    static CACHE: OnceLock<Vec<Vec<Shape>>> = OnceLock::new();
    let c = CACHE.get_or_init(|| { let mut v = vec![vec![]; 4 * 512]; for k in KINDS { for &m in legal_masks(k) { v[k as usize * 512 + m as usize] = { let mut s: Vec<Shape> = plates(k, m).iter().flat_map(|p| p.colliders()).collect();
        // the four faces leave a pinhole where they meet: plug it with a block under the capping piece
        if k == PieceKind::Pyramid && m == 0 { s.push(Shape::boxy(vec3(0.0, PYRAMID_H - 0.1, 0.0), vec3(0.4, 0.2, 0.4))) } s } } } v });
    &c[kind as usize * 512 + (mask & 511) as usize]
}

/// Edit cell quads in the local frame: bottom-left, bottom-right, top-right, top-left.
pub fn cells(kind: PieceKind) -> Vec<[Vec3; 4]> {
    let (cols, rows) = BuildWorld::edit_dims(kind); let mut out = vec![];
    let f = |u: f32, v: f32| -> Vec3 { let (x, y) = ((u - 0.5) * GRID, (v - 0.5) * GRID); match kind {
        PieceKind::Wall => vec3(-x, v * GRID_H, 0.0), PieceKind::Floor => vec3(x, TOP + 0.02, -y), PieceKind::Ramp => vec3(x, v * GRID_H + TOP + 0.02, -y),
        PieceKind::Pyramid => vec3(x, PYRAMID_H * (1.0 - x.abs().max(y.abs()) / H) + TOP + 0.045, -y) } };
    for r in 0..rows { for c in 0..cols { let (u0, u1) = (c as f32 / cols as f32, (c + 1) as f32 / cols as f32); let (v0, v1) = (r as f32 / rows as f32, (r + 1) as f32 / rows as f32); out.push([f(u0, v0), f(u1, v0), f(u1, v1), f(u0, v1)]) } } out
}
pub fn pick(cells: &[[Vec3; 4]], o: Vec3, d: Vec3) -> Option<u8> {
    let tri = |a: Vec3, b: Vec3, c: Vec3| { let (e1, e2) = (b - a, c - a); let h = d.cross(e2); let det = e1.dot(h); if det.abs() < 1e-9 { return None } let s = (o - a) / det; let u = s.dot(h); let q = s.cross(e1); let v = d.dot(q); let t = e2.dot(q); (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0002 && t > 0.0).then_some(t) };
    let mut best: Option<(f32, u8)> = None;
    for (i, q) in cells.iter().enumerate() { for t in [tri(q[0], q[1], q[2]), tri(q[0], q[2], q[3])].into_iter().flatten() { if best.map_or(true, |b| t < b.0) { best = Some((t, i as u8)) } } }
    if let Some(b) = best { return Some(b.1) }
    // near miss: closest cell centre, if the ray passes within about half a cell of the cell's rim
    let mut near: Option<(f32, u8)> = None;
    for (i, q) in cells.iter().enumerate() { let c = (q[0] + q[1] + q[2] + q[3]) * 0.25; let t = (c - o).dot(d); if t <= 0.0 { continue } let miss = (o + d * t - c).length() - (q[0] - c).length(); if miss < 0.8 && near.map_or(true, |n| miss < n.0) { near = Some((miss, i as u8)) } }
    near.map(|n| n.1)
}
/// How well a piece answers "the one I am looking at": (false, distance) when the ray goes through one of its cells, else (true, angle) from the ray to
/// the nearest part of it, if `pick` would still accept the near miss. Smaller is better.
pub fn aim(cells: &[[Vec3; 4]], o: Vec3, d: Vec3, limit: f32) -> Option<(bool, f32)> {
    let i = pick(cells, o, d)?; let q = cells.get(i as usize)?; let n = (q[1] - q[0]).cross(q[3] - q[0]); let t = (q[0] - o).dot(n) / n.dot(d); let p = o + d * t;
    let inside = t.is_finite() && t > 0.0 && (0..4).all(|k| (q[(k + 1) % 4] - q[k]).cross(p - q[k]).dot(n) >= -1e-3 * n.length());
    if inside { return (t < limit + 0.6).then_some((false, t)) }
    let c = (q[0] + q[1] + q[2] + q[3]) * 0.25; if (c - o).dot(d) >= limit + 0.6 { return None }
    let mut best = f32::MAX; for q in cells { for a in 0..=4 { for b in 0..=4 { let (u, v) = (a as f32 * 0.25, b as f32 * 0.25); let r = q[0].lerp(q[1], u).lerp(q[3].lerp(q[2], u), v) - o; if r.dot(d) > 0.0 { best = best.min(d.cross(r).length().atan2(r.dot(d))) } } } }
    (best < f32::MAX).then_some((true, best))
}
/// How far beside the crosshair (radians) Edit still finds a piece when nothing lies under it. A wall may stand 45 degrees off the look that built it, seen from its
/// end a little more; floors, ramps and roofs have to be closer to it: mostly they are the ones he stands on.
pub fn beside(kind: PieceKind) -> f32 { if kind == PieceKind::Wall { 1.05 } else { 0.52 } }
/// Two pieces are about as near to the crosshair within this share of `beside`: 7 degrees for walls.
pub const EVEN: f32 = 0.12;
/// Points all over a piece's cells, and over the closed part below a wall's foot: `legs` metres.
pub fn marks(cells: &[[Vec3; 4]], legs: f32) -> impl Iterator<Item = Vec3> + '_ {
    let at = |a: Vec3, b: Vec3, k: u8| a.lerp(b, k as f32 * 0.5);
    let on = cells.iter().flat_map(move |q| (0..9).map(move |k| at(at(q[0], q[1], k % 3), at(q[3], q[2], k % 3), k / 3)));
    let foot = cells.iter().map(|q| q[0].y.min(q[2].y)).fold(f32::MAX, f32::min);
    let under = cells.iter().filter(move |q| legs > 0.0 && q[0].y.min(q[2].y) < foot + 0.1).flat_map(move |q| (0..9).map(move |k| at(q[0], q[1], k % 3) - Vec3::Y * legs * (k / 3) as f32 * 0.5)); on.chain(under)
}
