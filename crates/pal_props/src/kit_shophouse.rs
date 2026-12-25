//! Shophouse parts for the lantern quarter, first group: covered walkway, tiled roof with lifted ends, drying deck, shutter front.
//! Drawn from real arcaded shophouses: narrow houses of 5 m, wall against wall, each with its own plaster and shutters; weathered clay roofs that end at party walls.
//! Finishes: walls "" cream, .b celadon, .c rose clay, .d ink blue (shutters go with them). Roofs "" faded clay, .b grey-brown clay, .c glazed teal for the one tea house.
use super::geo::*;
use super::wall::T;
use pal_core::material::Mat;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub const PARTS: [&str; 22] = ["water_door", "wall_step", "arcade", "arcade_corner", "shutter_front", "upper_a", "upper_b", "upper_c", "side_wall", "party_l", "party_r", "roof_slope", "eave_end_l", "eave_end_r", "roof_ridge", "ridge_end_l", "ridge_end_r", "skirt_roof", "well_eave", "drydeck", "drydeck_long", "gallery_rail"];
/// The blind side of a house with something on it, same size as `side_wall`: shuttered blind window, painted dado (ground floor), rain pipe with its hopper (top floor) and with a barrel (ground floor),
/// `side_plain` = the bare wall without the two vents, so that a row need not be regular;
/// and the outline of a neighbour that was pulled down (`_l` rises towards +X, `_r` falls; side by side they make the gable).
pub const SIDES: [&str; 7] = ["side_plain", "side_shut", "side_band", "side_pipe", "side_barrel", "side_scar_l", "side_scar_r"];
/// Parts that show plaster and therefore come in four finishes.
pub const PLASTERED: [&str; 11] = ["water_door", "wall_step", "arcade", "arcade_corner", "shutter_front", "upper_a", "upper_b", "upper_c", "side_wall", "party_l", "party_r"];
/// Parts with roof tiles: three finishes.
pub const TILED: [&str; 8] = ["roof_slope", "eave_end_l", "eave_end_r", "roof_ridge", "ridge_end_l", "ridge_end_r", "skirt_roof", "well_eave"];
/// How many finishes a part has.
pub fn finishes(part: &str) -> u8 { if PLASTERED.contains(&part) || SIDES.contains(&part) { 4 } else if TILED.contains(&part) { 3 } else { 1 } }
pub const FINISH_NAMES: [&str; 4] = ["cream", "celadon", "rose clay", "ink blue"];
const PLASTER: [[u8; 3]; 4] = [[230, 217, 190], [185, 205, 191], [216, 165, 140], [106, 118, 138]];
const TIMBER: Paint = fixed(Mat::WoodPainted, 86, 62, 51);
/// Tile and ridge colour of a roof: faded clay, grey-brown clay, glazed teal.
const TILES: [(Paint, Paint); 3] = [(fixed(Mat::RoofTile, 190, 122, 92), fixed(Mat::RoofTile, 164, 100, 78)), (fixed(Mat::RoofTile, 142, 122, 108), fixed(Mat::RoofTile, 118, 101, 92)), (fixed(Mat::RoofTile, 63, 143, 124), fixed(Mat::RoofTile, 47, 110, 99))];
fn tiles(f: u8) -> (Paint, Paint) { TILES[f as usize % 3] }
/// Shutters that go with the plaster: deep green, chestnut, slate blue, pale straw.
fn shutters(f: u8) -> Paint { let c = [[58u8, 112, 102], [128, 84, 62], [92, 116, 132], [206, 190, 156]][f as usize % 4]; fixed(Mat::WoodPainted, c[0], c[1], c[2]) }
/// Mouldings and copings: lime white, a little warm.
const LIME: Paint = fixed(Mat::Plaster, 232, 224, 204);
fn patch(x: f32, z: f32, seed: u32) -> f32 { (noise2(vec2(x, z), seed) * 0.65 + noise2(vec2(x * 2.3, z * 2.3), seed + 1) * 0.35) * 0.5 + 0.5 }
/// Decades of weather on unglazed tiles: whole areas darker or paler, a little moss where water stays. Glazed tiles stay clean.
fn aged(m: &mut MeshData, f: u8) { if f % 3 == 2 { return } for v in &mut m.verts { if v.mat != Mat::RoofTile as u8 || v.n().y < 0.2 { continue } let p = v.p(); let k = 0.8 + patch(p.x * 0.55 + 3.1, p.z * 0.6 + f as f32 * 7.0, 41) * 0.38; let moss = ((patch(p.x * 1.1 - 5.0, p.z * 0.7, 43) - 0.6) * 3.0).clamp(0.0, 0.5); for i in 0..3 { let c = v.col[i] as f32 * k; v.col[i] = lerp(c, [104.0, 110.0, 78.0][i], moss).clamp(0.0, 255.0) as u8 } } }
const SLATE: Paint = fixed(Mat::StoneBlock, 122, 134, 150);
const SOFFIT: Paint = fixed(Mat::WoodPlanks, 176, 142, 106);
/// Roof slab thickness and verge overhang as on the other kits' roofs, so ridges and gables fit.
const RT: f32 = super::roof::RT;
const VERGE: f32 = super::roof::VERGE;
/// How far an eave end rises at its tip on the tea house; ordinary clay roofs take `CLAY` of it (0.35 m).
pub const LIFT: f32 = 0.6;
pub const CLAY: f32 = 0.583;
fn rise(f: u8) -> f32 { if f % 3 == 2 { 1.0 } else { CLAY } }

fn plaster(f: u8) -> Paint { let c = PLASTER[f as usize % 4]; prim(Mat::Plaster, c[0], c[1], c[2]) }
/// `end`: which side rises (sign) and how much of LIFT (size). Height added to the roof at plan position (x, z): nothing on the inner half and at the ridge, LIFT at the outer end of the eave.
fn lift(end: f32, x: f32, z: f32) -> f32 { if end == 0.0 { return 0.0 } let u = (x * end.signum() / (2.5 + VERGE)).clamp(0.0, 1.05); let w = ((2.5 - z) / 5.5).clamp(0.0, 1.0); LIFT * end.abs() * u * u * w * w }
fn grad(end: f32, x: f32, z: f32) -> Vec2 { let e = 0.01; vec2(lift(end, x + e, z) - lift(end, x - e, z), lift(end, x, z + e) - lift(end, x, z - e)) / (2.0 * e) }
/// Height of the tiled surface over the wall top at plan position (x, z).
pub fn roof_top(end: f32, x: f32, z: f32) -> f32 { (z + 2.5) * 0.5 + RT / super::roof::slope().cos() + lift(end, x, z) }
fn cuts(n: usize, a: f32, b: f32) -> Vec<(f32, f32)> { (0..n).map(|i| (lerp(a, b, i as f32 / n as f32), lerp(a, b, (i + 1) as f32 / n as f32))).collect() }

fn slope(end: f32, lod: u8, f: u8) -> MeshData {
    let (tile, roll) = tiles(f); let side = if end == 0.0 { 0.0 } else { end.signum() }; let mut g = G::new(lod); let (s, c) = super::roof::slope().sin_cos(); let (q0, q1) = ((-0.5 + RT * s) / c, (5.0 + RT * s) / c); let (u0, u1) = (-0.5 / c, 5.0 / c); let bent = end != 0.0;
    let frame = Mat4::from_translation(vec3(0.0, 0.0, -2.5)) * Mat4::from_rotation_x(FRAC_PI_2 - super::roof::slope()); let nq = if !bent { if lod == 0 { 5 } else { 1 } } else if lod == 0 { 6 } else { 3 };
    g.xf(frame, |g| {
        if nq > 1 { g.rows = cuts(nq, q0, q1).iter().skip(1).map(|r| r.0).collect() }
        let segs = match lod { 0 => ribs(-2.5, 2.5, 16, 0.07, 0.045, 0.06, tile.k(0.86), tile, if f % 3 == 2 { 0.05 } else { 0.09 }, 12), 1 => ribs(-2.5, 2.5, 8, 0.1, 0.07, 0.06, tile.k(0.86), tile, if f % 3 == 2 { 0.05 } else { 0.09 }, 12), _ => cuts(if bent { 4 } else { 1 }, -2.5, 2.5).into_iter().map(|(a, b)| seg(a, 0.0, b, 0.0, tile.k(0.87))).collect() }; // far: between roll and furrow, as the ribs average out
        g.sheet(&Sheet { side: -1.0, off: RT, along_y: false, segs: &segs, c0: q0, c1: q1, holes: &[], cw: 0.0, clip: None, fit: vec2(5.0, q1 - q0) }); g.rows.clear();
        // boarded underside; an eave end needs it in pieces to follow the bend
        let under: Vec<Seg> = cuts(if bent && lod < 2 { 4 } else { 1 }, -2.5, 2.5).into_iter().map(|(a, b)| seg(a, 0.0, b, 0.0, SOFFIT)).collect(); for (a, b) in cuts(if bent { nq } else { 1 }, u0, u1) { g.sheet(&Sheet { side: 1.0, off: 0.0, along_y: false, segs: &under, c0: a, c1: b, holes: &[], cw: -1.0, clip: None, fit: vec2(5.0, b - a) }) }
        for sx in [-1.0f32, 1.0] { let inner = if sx > 0.0 { NX } else { PX }; let v = if sx == side { 2.5 + VERGE } else { 2.6 /* ends inside a party wall */ }; for (i, (a, b)) in cuts(if bent { nq } else { 1 }, q0, q1 - 0.01).into_iter().enumerate() { let ends = (if i > 0 { NY } else { 0 }) | (if bent && i + 1 < nq { PY } else { 0 });
            // the verge runs 0.12 m under the sheet: light entering at a butt joint would reach the room
            g.board(vec3(sx * 2.38, a, -RT + 0.02), vec3(sx * v, b, -0.014), 0.0, inner | ends, 0, tile.k(0.8)); if sx != side { continue } // only a real end shows its verge: rows of roof_slope and the inner side of an eave end run on into the neighbour
            g.board(vec3(sx * v, a, -RT - 0.01), vec3(sx * (v + 0.05), b, 0.02), 0.012, inner | ends, NY | PY, TIMBER);
            if lod < 2 { g.board(vec3(sx * (v - 0.1), a, -RT - 0.075), vec3(sx * (v + 0.075), b, -RT + 0.03), 0.03, PZ | ends, NY | PY, roll) } } }
        if lod < 2 { let n = if lod == 0 { 8 } else { 4 }; for i in 0..n { let x = -2.5 + 5.0 * (i as f32 + 0.5) / n as f32; for (k, (a, b)) in cuts(if bent { 3 } else { 1 }, u0 + 0.03, u1 - 0.03).into_iter().enumerate() { g.board(vec3(x - 0.045, a, 0.0), vec3(x + 0.045, b, 0.12), 0.01, NZ | if k > 0 { NY } else { 0 }, NY | PY, TIMBER) } } }
    });
    g.quad([vec3(-2.5, 2.5, 2.5), vec3(2.5, 2.5, 2.5), vec3(2.5, 2.5 + RT / c, 2.5), vec3(-2.5, 2.5 + RT / c, 2.5)], Vec3::Z, TIMBER);
    // eave: a timber fascia under the tiles, and the round end of every roll
    let top = q0 * s + RT * c; let v = |sx: f32| if sx == side { 2.5 + VERGE + 0.045 } else { 2.6 }; for (a, b) in cuts(if bent && lod < 2 { 8 } else { 1 }, -v(-1.0), v(1.0)) { g.board(vec3(a, -0.3, -3.03), vec3(b, top - 0.02, -2.985), 0.0, 0, 0, TIMBER) }
    if lod == 0 { for i in 0..16 { let x = -2.5 + 5.0 * (i as f32 + 0.5) / 16.0; let ctr = vec3(x, top - 0.03, -3.05); let p: Vec<Vec3> = (0..7).map(|k| { let a = PI * 2.0 * k as f32 / 7.0; ctr + vec3(a.cos() * 0.085, a.sin() * 0.085, 0.0) }).collect(); g.poly(&p, -Vec3::Z, roll.k(1.25)); for k in 0..7 { let (a, b) = (p[k], p[(k + 1) % 7]); let n = ((a + b) * 0.5 - ctr).normalize_or(Vec3::Y); g.quad([a, b, b + Vec3::Z * 0.12, a + Vec3::Z * 0.12], n, roll) } } }
    aged(&mut g.m, f);
    if bent { for w in &mut g.m.verts { let p = w.p(); let n = w.n(); let d = grad(end, p.x, p.z); w.pos[1] += lift(end, p.x, p.z); w.set_n(vec3(n.x - n.y * d.x, n.y, n.z - n.y * d.y).normalize_or(n)) } }
    // the wall top and the gable stay straight while the eave rises: boards close the wedge between them and the soffit
    if bent { let k = if lod == 0 { 6 } else { 3 }; let inn = 0.07f32; let up = |x: f32, z: f32| lift(end, x, z) + 0.03;
        for (a, b) in cuts(k, 0.0, 2.5) { let (xa, xb) = (a * side, b * side); for (z, n) in [(-2.5 - inn, -1.0f32), (-2.5 + inn, 1.0)] { let y = (z + 2.5) * 0.5; g.quad([vec3(xa, -0.02, z), vec3(xb, -0.02, z), vec3(xb, y.max(0.0) + up(xb, z), z), vec3(xa, y.max(0.0) + up(xa, z), z)], Vec3::Z * n, TIMBER.k(1.1)) } }
        for (a, b) in cuts(k, -2.5 - inn, 2.5) { for s in [-1.0f32, 1.0] { let x = side * 2.5 + s * inn; let y = |z: f32| (z + 2.5) * 0.5; g.quad([vec3(x, y(a) - 0.06, a), vec3(x, y(b) - 0.06, b), vec3(x, y(b) + up(x, b), b), vec3(x, y(a) + up(x, a), a)], Vec3::X * s, TIMBER.k(1.1)) } } }
    if lod < 2 { g.bake(0.6, &MeshData::new()) } else { g.m }
}
fn slope_shapes(end: f32) -> Vec<Shape> {
    let tile = |x0: f32, x1: f32, z0: f32, z1: f32| { let (x, z) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5); let d = grad(end, x, z) + vec2(0.0, 0.5); let n = vec3(-d.x, 1.0, -d.y).normalize(); let fx = vec3(1.0, d.x, 0.0).normalize(); let fz = fx.cross(n).normalize(); let h = [(x0, z0), (x1, z0), (x0, z1), (x1, z1)].iter().map(|q| roof_top(end, q.0, q.1)).sum::<f32>() * 0.25;
        Shape::Box { c: vec3(x, h, z) - n * RT * 0.5, h: vec3((x1 - x0) * 0.5 * (1.0 + d.x * d.x).sqrt() + 0.01, RT * 0.5, (z1 - z0) * 0.5 * (1.0 + d.y * d.y).sqrt() + 0.01), rot: Quat::from_mat3(&Mat3::from_cols(fx, n, fz)) } };
    let v = 2.5 + VERGE * 0.5; if end == 0.0 { return vec![tile(-v, v, -3.0, 2.55)] }
    let side = end.signum(); let mut o = vec![if end > 0.0 { tile(-v, 0.5, -3.0, 2.55) } else { tile(-0.5, v, -3.0, 2.55) }]; let xs = [0.5, 1.15, 1.75, 2.3, v + 0.1]; let zs = [-3.0, -1.9, -0.7, 0.7, 2.55];
    for x in xs.windows(2) { for z in zs.windows(2) { let (a, b) = (x[0] * side, x[1] * side); o.push(tile(a.min(b), a.max(b), z[0], z[1])) } }
    // the boards that close the wedge under the raised eave stop shots
    for (a, b) in [(1.0f32, 1.75f32), (1.75, 2.5)] { let h = lift(end, side * (a + b) * 0.5, -2.5); o.push(Shape::boxy(vec3(side * (a + b) * 0.5, h * 0.5, -2.5), vec3(b - a, h, 0.14))) }
    for (a, b) in [(-2.5f32, -1.5f32), (-1.5, -0.5), (-0.5, 0.5)] { let z = (a + b) * 0.5; let h = lift(end, side * 2.5, z); o.push(Shape::boxy(vec3(side * 2.5, (z + 2.5) * 0.5 + h * 0.5, z), vec3(0.14, h, b - a))) } o
}

/// Covered walkway before a shop: 5 along the front, 2.5 deep (local z -2.5..0, the house wall stands at z = 0), 3.2 clear, its roof is the floor of the storey above.
fn arcade(lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let z0 = -2.5; let pl = plaster(f);
    // slate walk with a kerb
    g.board(vec3(-2.5, -0.5, z0), vec3(2.5, 0.0, 0.0), 0.02, NY | PZ, NX | PX, SLATE); if lod == 0 { for x in [-1.25f32, 0.0, 1.25] { g.board(vec3(x - 0.008, -0.004, z0 + 0.02), vec3(x + 0.008, 0.003, 0.0), 0.0, NY | PZ, 0, SLATE.k(0.62)) } g.board(vec3(-2.5, -0.004, z0 + 0.3), vec3(2.5, 0.003, z0 + 0.316), 0.0, NY | NX | PX, 0, SLATE.k(0.62)) }
    // half posts at both ends: two neighbours make one whole post
    for s in [-1.0f32, 1.0] { let x = s * 2.5; let q = |w: f32| x - s * w; let (a, b) = (z0 + 0.06, z0 + 0.36); let seam = if s > 0.0 { PX } else { NX };
        g.board(vec3(q(0.2), 0.0, a - 0.04), vec3(x, 0.52, b + 0.04), 0.025, NY, seam, SLATE.k(1.08)); g.board(vec3(q(0.15), 0.52, a), vec3(x, 3.2, b), 0.02, NY | PY, seam, TIMBER);
        if lod < 2 { g.board(vec3(q(0.19), 2.42, a - 0.03), vec3(x, 2.54, b + 0.03), 0.014, 0, seam, TIMBER.k(1.12));
            // curved brace from post to beam
            let n = if lod == 0 { 6 } else { 2 }; let (r0, r1) = (0.62, 0.5); let o = vec2(q(0.15 + 0.62), 3.2 - 0.62); let p = |k: usize, r: f32| { let t = FRAC_PI_2 * k as f32 / n as f32; o + vec2(s * r * t.cos(), r * t.sin()) }; let (za, zb) = (a + 0.1, b - 0.1);
            for i in 0..n { let c = [p(i, r0), p(i + 1, r0), p(i + 1, r1), p(i, r1)]; for (z, nz) in [(za, -1.0f32), (zb, 1.0)] { g.quad([c[0].extend(z), c[1].extend(z), c[2].extend(z), c[3].extend(z)], Vec3::Z * nz, TIMBER) } let m = o - (c[2] + c[3]) * 0.5; g.quad([c[3].extend(za), c[2].extend(za), c[2].extend(zb), c[3].extend(zb)], m.normalize_or(Vec2::NEG_Y).extend(0.0), TIMBER); g.quad([c[0].extend(za), c[1].extend(za), c[1].extend(zb), c[0].extend(zb)], (-m).normalize_or(Vec2::Y).extend(0.0), TIMBER) } }
        g.board(vec3(q(0.12), 3.2, b), vec3(x, 3.42, 0.0), 0.0, PY | PZ, seam, TIMBER) }
    // front beam, plaster band in a timber frame, deck edge
    g.board(vec3(-2.5, 3.2, z0 + 0.08), vec3(2.5, 3.44, z0 + 0.34), 0.018, 0, NX | PX, TIMBER); g.board(vec3(-2.5, 3.44, z0 + 0.13), vec3(2.5, 3.78, z0 + 0.3), 0.0, NY | PY, NX | PX, pl);
    if lod < 2 { for i in 0..4 { let x = -1.875 + 1.25 * i as f32; g.board(vec3(x - 0.05, 3.44, z0 + 0.1), vec3(x + 0.05, 3.78, z0 + 0.14), 0.008, NY | PY | PZ, 0, TIMBER) } }
    if lod == 0 { for i in 0..10 { let x = -2.25 + 0.5 * i as f32; g.board(vec3(x - 0.045, 3.64, z0 + 0.3), vec3(x + 0.045, 3.78, 0.0), 0.0, PY | PZ | NZ, 0, TIMBER.k(1.15)) } }
    g.board(vec3(-2.5, 3.78, z0), vec3(2.5, 3.985, 0.0), 0.0, PY | PZ, NX | PX, TIMBER); g.board(vec3(-2.5, 3.88, z0 - 0.04), vec3(2.5, 3.998, z0 + 0.02), 0.012, PZ, NX | PX, TIMBER);
    let planks: Vec<Seg> = if lod == 0 { (0..10).flat_map(|i| { let a = -2.5 + 0.5 * i as f32; let k = 0.93 + 0.14 * hash2(i, 5, 77); [seg(a, 0.0, a + 0.488, 0.0, SOFFIT.k(k)), seg(a + 0.488, -0.012, a + 0.5, -0.012, TIMBER.k(0.7))] }).collect() } else { vec![seg(-2.5, 0.0, 2.5, 0.0, SOFFIT)] };
    g.xf(Mat4::from_translation(vec3(0.0, 4.0, 0.0)) * super::roof::lay(), |g| g.sheet(&Sheet { side: -1.0, off: 0.0, along_y: false, segs: &planks, c0: z0, c1: 0.0, holes: &[], cw: -1.0, clip: None, fit: vec2(5.0, 2.5) }));
    if lod < 2 { g.bake(0.9, &occluder(-2.5, 2.5, 0.0, 4.0, 0.0).transform(Mat4::from_rotation_x(-FRAC_PI_2))) } else { g.m }
}
fn arcade_shapes() -> Vec<Shape> { let z = -2.29; vec![Shape::boxy(vec3(0.0, -0.25, -1.25), vec3(5.0, 0.5, 2.5)), Shape::boxy(vec3(0.0, 3.89, -1.27), vec3(5.0, 0.22, 2.54)), Shape::boxy(vec3(0.0, 3.49, z), vec3(5.0, 0.58, 0.26)), Shape::boxy(vec3(-2.425, 1.6, z), vec3(0.15, 3.2, 0.3)), Shape::boxy(vec3(2.425, 1.6, z), vec3(0.15, 3.2, 0.3))] }

/// Drying deck on the roof: 5 x 5, walking surface at y = 0. The half at z 0..2.5 rests on the house, the other half hangs over the lane on struts.
fn drydeck(lod: u8, out: f32) -> MeshData {
    // `out`: how far it hangs over the lane. The long one leaves 3 m between two decks in a lane 10 m wide
    let mut g = G::new(lod); let l = 2.5 + out; let n = match lod { 0 => 16, 1 => 8, _ => 1 }; let w = l / n as f32;
    for i in 0..n { let z = -out + w * i as f32; let k = 0.88 + 0.22 * hash2(i, 9, 78); g.board(vec3(-2.5, -0.05, z), vec3(2.5, 0.0, z + w - if n > 1 { 0.016 } else { 0.0 }), 0.006, if lod > 0 { NY } else { 0 }, NY /* no chamfer underneath */, SOFFIT.k(k)) }
    for x in [-2.2f32, -0.75, 0.75, 2.2] { if lod > 1 && x.abs() < 1.0 { continue } g.board(vec3(x - 0.06, -0.23, -out + 0.08), vec3(x + 0.06, -0.05, 2.42), 0.012, PY, 0, TIMBER) } g.board(vec3(-2.46, -0.4, -0.08), vec3(2.46, -0.23, 0.1), 0.014, 0, 0, TIMBER);
    if lod < 2 { for x in [-2.2f32, 2.2] { let (a, b) = (vec3(x, -1.0 - out * 0.3, 0.02), vec3(x, -0.24, -out * 0.74)); let d = b - a; g.xf(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, d.normalize()), a), |g| g.board(vec3(-0.05, 0.0, -0.05), vec3(0.05, d.length(), 0.05), 0.012, 0, 0, TIMBER)); g.board(vec3(x - 0.07, -1.2 - out * 0.3, 0.0), vec3(x + 0.07, -0.4, 0.1), 0.012, PY, 0, TIMBER) } }
    // rail on two sides; the front stays open for the jump to the next roof
    for s in [-1.0f32, 1.0] { let x = s * 2.42; for (k, z) in [-out + 0.1, (-out * 2.0 + 2.6) / 3.0 - 0.02, (-out + 5.0) / 3.0 - 0.03, 2.4].into_iter().enumerate() { let tall = k == 0 || k == 3; if lod > 1 && !tall { continue } g.board(vec3(x - 0.04, 0.0, z - 0.04), vec3(x + 0.04, if tall { 2.15 } else { 0.95 }, z + 0.04), 0.01, NY, 0, TIMBER) } for (y, h) in [(0.9, 0.06), (0.45, 0.045)] { if lod > 1 && y < 0.5 { continue } g.board(vec3(x - 0.025, y, -out + 0.1), vec3(x + 0.025, y + h, 2.4), 0.008, 0, 0, TIMBER.k(1.1)) } }
    // two poles, washing on the one over the house, high enough to walk under
    for (i, z) in [-out + 0.1, 2.4].into_iter().enumerate() { g.board(vec3(-2.6, 2.08, z - 0.025), vec3(2.6, 2.13, z + 0.025), 0.01, 0, 0, SOFFIT.k(1.1)); if i == 0 || lod > 1 { continue }
        let cl = [[217u8, 100, 44], [236, 226, 204], [92, 128, 152], [236, 226, 204]]; let mut x = -2.1; for (j, c) in cl.into_iter().enumerate() { let w = 0.7 + 0.35 * hash2(j as i32, 3, 79); let h = 0.62 + 0.3 * hash2(j as i32, 4, 79); let p = fixed(Mat::Fabric, c[0], c[1], c[2]);
            for (u0, u1) in cuts(if lod == 0 { 4 } else { 1 }, 0.0, 1.0) { for s in [-1.0f32, 1.0] { let q = |u: f32, d: f32| vec3(x + w * u, 2.09 - h * d, z + s * 0.012 + 0.05 * d * (u * PI * 2.0 + j as f32).sin()); let v = [q(u0, 0.0), q(u1, 0.0), q(u1, 1.0), q(u0, 1.0)]; let nn = (v[1] - v[0]).cross(v[3] - v[0]).normalize_or(Vec3::Z); g.quad(v, if nn.z * s < 0.0 { -nn } else { nn }, p) } } x += w + 0.14 } }
    if lod < 2 { g.bake(0.6, &MeshData::new()) } else { g.m }
}
fn drydeck_shapes(out: f32) -> Vec<Shape> { let (z, l) = ((2.5 - out) * 0.5, 2.5 + out); let mut o = vec![Shape::boxy(vec3(0.0, -0.12, z), vec3(5.0, 0.24, l))]; for x in [-2.42f32, 2.42] { o.push(Shape::boxy(vec3(x, 0.48, z), vec3(0.08, 0.96, l - 0.12))) } o }

/// Louvred leaf, `w` x `h`, standing on the origin of `m`, 4.4 cm thick, front towards -Z. `back`: PZ when it lies flat on a wall and nobody can see its back, else 0.
fn leaf(g: &mut G, m: Mat4, w: f32, h: f32, p: Paint, back: u8) {
    let lod = g.lod; let mid = h * 0.48; let (a, b) = (-w * 0.5, w * 0.5); let r = 0.055;
    g.xf(m, |g| {
        if lod > 1 { g.quad([vec3(a, 0.0, -0.022), vec3(b, 0.0, -0.022), vec3(b, h, -0.022), vec3(a, h, -0.022)], -Vec3::Z, p.k(0.9)); return }
        // from 32 m a frame is under two pixels wide: one board with the two darker fields laid on it
        if lod == 1 { g.board(vec3(a, 0.0, -0.022), vec3(b, h, 0.022), 0.0, NY | PY | back, 0, p); for (y0, y1) in [(0.07f32, mid), (mid + 0.07, h - 0.07)] { g.quad([vec3(a + r, y0, -0.03), vec3(b - r, y0, -0.03), vec3(b - r, y1, -0.03), vec3(a + r, y1, -0.03)], -Vec3::Z, p.k(0.88)) } return }
        g.board(vec3(a, 0.0, -0.022), vec3(a + r, h, 0.022), 0.0, back, 0, p); g.board(vec3(b - r, 0.0, -0.022), vec3(b, h, 0.022), 0.0, back, 0, p); for y in [0.0f32, mid, h - 0.07] { g.board(vec3(a + r, y, -0.02), vec3(b - r, y + 0.07, 0.02), 0.0, NX | PX | back, 0, p) }
        for (y0, y1) in [(0.07f32, mid), (mid + 0.07, h - 0.07)] { let sg = if lod == 0 { laps(y0, y1, 8, 0.016, -0.002, p.k(0.94), 0.04, 21) } else { vec![seg(y0, 0.0, y1, 0.0, p.k(0.88))] }; g.sheet(&Sheet { side: -1.0, off: 0.0, along_y: true, segs: &sg, c0: a + r, c1: b - r, holes: &[], cw: -1.0, clip: None, fit: vec2(w, 1.0) }) }
    })
}
/// Contact shade of a wall. The room side gets no extra rows for it in the middle version (32 to 95 m); `even_inside` keeps its few corners from darkening the whole wall.
fn shade(lod: u8, side: f32) -> f32 { if lod == 1 && side > 0.0 { -1.0 } else { 0.14 } }
fn even_inside(m: &mut MeshData, lod: u8) { if lod == 1 { for v in &mut m.verts { if v.n().z > 0.9 && (v.p().z - T).abs() < 0.001 { v.col[3] = v.col[3].max(205) } } } }
/// Shop front: an opening 2.2 wide and 2.6 high, louvred leaves folded back beside it, a lattice above. Exterior on -Z like every wall.
const OPEN: Rect = rect(-1.1, 1.1, 0.0, 2.6);
fn shutter_front(lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let h = 4.0; let pl = plaster(f); let inner = fixed(Mat::Plaster, 250, 240, 218); let z = -T; let lf = shutters(f);
    for (side, h, p) in [(-1.0f32, h, pl), (1.0, h, inner)] { g.sheet(&Sheet { side, off: T, along_y: true, segs: &[seg(0.0, 0.0, h, 0.0, p)], c0: -2.5, c1: 2.5, holes: &[OPEN], cw: shade(lod, side), clip: None, fit: vec2(5.0, 4.0) }) }
    for (x, n) in [(-2.496f32, -1.0f32), (2.496, 1.0)] { g.quad([vec3(x, 0.0, -T), vec3(x, h - 0.01, -T), vec3(x, h - 0.01, T), vec3(x, 0.0, T)], Vec3::X * n, TIMBER) } g.quad([vec3(-2.5, h - 0.01, -T), vec3(2.5, h - 0.01, -T), vec3(2.5, h - 0.01, T), vec3(-2.5, h - 0.01, T)], Vec3::Y, TIMBER);
    // lining of the opening and its frame on both faces
    for s in [-1.0f32, 1.0] { let q = |w: f32| s * (1.1 + w); g.board(vec3(q(0.0), 0.0, z - 0.05), vec3(q(0.13), 2.73, T + 0.03), 0.014, NY, 0, TIMBER) } g.board(vec3(-1.23, 2.6, z - 0.06), vec3(1.23, 2.74, T + 0.03), 0.014, 0, 0, TIMBER);
    if lod < 2 { // slate foot, corner posts, beam
        for s in [-1.0f32, 1.0] { let q = |w: f32| s * w; let seam = if s > 0.0 { PX } else { NX }; let hid = if lod > 0 { seam } else { 0 }; g.board(vec3(q(1.23), 0.0, z - 0.055), vec3(q(2.5), 0.46, z), 0.016, NY | PZ | hid, seam, SLATE); g.board(vec3(q(2.36), 0.46, z - 0.05), vec3(q(2.5), 3.62, z), 0.014, NY | PY | PZ | hid, seam, TIMBER); if lod == 0 { g.board(vec3(q(1.23), 0.0, T), vec3(q(2.5), 0.16, T + 0.022), 0.008, NY | NZ, seam, TIMBER) } }
        g.board(vec3(-2.5, 3.62, z - 0.07), vec3(2.5, 3.84, z), 0.016, if lod > 0 { PZ | NX | PX } else { PZ }, NX | PX, TIMBER);
        // lattice over the door: dark field, frame, upright bars
        g.board(vec3(-1.23, 2.74, z - 0.012), vec3(1.23, 3.42, z), 0.0, PZ, 0, TIMBER.k(0.55)); g.board(vec3(-1.29, 3.36, z - 0.055), vec3(1.29, 3.45, z), 0.01, PZ, 0, TIMBER);
        let n = if lod == 0 { 13 } else { 5 }; for i in 0..n { let x = -1.2 + 2.4 * i as f32 / (n - 1) as f32; g.board(vec3(x - 0.02, 2.74, z - 0.045), vec3(x + 0.02, 3.36, z - 0.01), 0.0, if lod > 0 { NX | PX | NY | PY | PZ } else { NY | PY | PZ }, 0, SOFFIT.k(0.92)) }
        // two louvred leaves folded back on each side, the outer one a little open
        for s in [-1.0f32, 1.0] { for (j, x) in [1.27f32, 1.8].into_iter().enumerate() { let w = 0.5; let m = Mat4::from_translation(vec3(s * (x + w * 0.5), 0.5, z - 0.085)) * Mat4::from_rotation_y(s * if j == 0 { 0.05 } else { -0.05 });
            leaf(&mut g, m, w, 2.1, lf, PZ) } }
    }
    else { for s in [-1.0f32, 1.0] { let (a, b) = ((s * 1.27).min(s * 2.3), (s * 1.27).max(s * 2.3)); g.quad([vec3(a, 0.5, z - 0.1), vec3(b, 0.5, z - 0.1), vec3(b, 2.6, z - 0.1), vec3(a, 2.6, z - 0.1)], Vec3::NEG_Z, lf.k(0.9)) } } // both leaves of a side as one field: without them the ground floor changes colour at 95 m
    let mut m = if lod < 2 { g.bake(0.6, &occluder(-2.5, 2.5, -3.0, 3.0, 0.0)) } else { g.m }; even_inside(&mut m, lod); m
}
fn shutter_shapes() -> Vec<Shape> { vec![Shape::boxy(vec3(-1.8, 2.0, 0.0), vec3(1.4, 4.0, 2.0 * T)), Shape::boxy(vec3(1.8, 2.0, 0.0), vec3(1.4, 4.0, 2.0 * T)), Shape::boxy(vec3(0.0, 3.3, 0.0), vec3(2.2, 1.4, 2.0 * T))] }

/// Openings of the three upper fronts.
const UP_A: [Rect; 2] = [rect(-1.72, -0.68, 0.72, 2.82), rect(0.68, 1.72, 0.72, 2.82)];
const UP_B: [Rect; 1] = [rect(-1.95, 1.95, 0.95, 2.95)];
const UP_C: [Rect; 1] = [rect(-0.75, 0.75, 0.1, 2.75)];
/// Where the pierced vents of a blind side sit. The rain pipe takes the place of the second.
fn vents(part: &str) -> &'static [f32] { match part { "side_plain" => &[], "side_pipe" | "side_barrel" => &[-1.25], _ => &[-1.25, 1.25] } }
/// The middle of a vent from afar, where its bars are left out: 55 % bars before 45 % dark, so that nothing changes colour on the way up to the house.
const GRILLE: Paint = fixed(Mat::Plaster, 158, 152, 137);
fn openings(part: &str) -> &'static [Rect] { match part { "upper_a" => &UP_A, "upper_b" => &UP_B, "upper_c" => &UP_C, _ => &[] } }
/// Ground storey over water: a boat door 1.8 wide and 2.5 high with stone jambs, plank leaves folded back, a hoist beam above, and steps that lead down to half a metre
/// below the floor. The stone foot goes on to 1.6 m under the floor, so the wall can stand in the water without a `foundation`.
const GATE: Rect = rect(-0.9, 0.9, 0.0, 2.5);
/// (front edge measured from the wall face, top, half width) of the landing and the steps.
const STAIR: [(f32, f32, f32); 4] = [(0.6, 0.0, 1.2), (0.92, -0.17, 1.26), (1.24, -0.34, 1.32), (1.62, -0.5, 1.38)];
fn water_door(lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let h = 4.0; let pl = plaster(f); let inner = fixed(Mat::Plaster, 250, 240, 218); let z = -T; let lf = shutters(f); let iron = fixed(Mat::MetalPainted, 64, 62, 66);
    for (side, h, p) in [(-1.0f32, h, pl), (1.0, h, inner)] { g.sheet(&Sheet { side, off: T, along_y: true, segs: &[seg(0.0, 0.0, h, 0.0, p)], c0: -2.5, c1: 2.5, holes: &[GATE], cw: 0.14, clip: None, fit: vec2(5.0, 4.0) }) }
    for (x, n) in [(-2.496f32, -1.0f32), (2.496, 1.0)] { g.quad([vec3(x, 0.0, -T), vec3(x, h - 0.01, -T), vec3(x, h - 0.01, T), vec3(x, 0.0, T)], Vec3::X * n, pl) } g.quad([vec3(-2.5, h - 0.01, -T), vec3(2.5, h - 0.01, -T), vec3(2.5, h - 0.01, T), vec3(-2.5, h - 0.01, T)], Vec3::Y, LIME);
    // foot in the water, landing and steps
    for s in [-1.0f32, 1.0] { let (a, b) = ((s * 1.14).min(s * 2.5), (s * 1.14).max(s * 2.5)); g.board(vec3(a, -1.6, z - 0.08), vec3(b, 0.52, z), if lod < 2 { 0.02 } else { 0.0 }, NY | PZ, if s > 0.0 { PX } else { NX }, SLATE) } g.board(vec3(-1.14, -1.6, z - 0.07), vec3(1.14, 0.0, 0.0), 0.0, NY | NX | PX, 0, SLATE.k(0.94));
    for (i, (d, y, w)) in STAIR.into_iter().enumerate() { if lod > 1 && i % 2 == 1 { continue } let back = if i == 0 { 0.0 } else { STAIR[i - 1].0 - 0.02 }; g.board(vec3(-w, -1.6, z - d), vec3(w, y, z - back), if lod < 2 { 0.022 } else { 0.0 }, NY | PZ, 0, SLATE.k(1.08 - 0.05 * i as f32)) }
    // stone jambs in uneven courses, and a lintel
    for s in [-1.0f32, 1.0] { let n = if lod == 0 { 5 } else { 1 }; for i in 0..n { let (y0, y1) = (2.5 * i as f32 / n as f32, 2.5 * (i + 1) as f32 / n as f32); let w = if lod > 0 || i % 2 == 0 { 0.3 } else { 0.22 }; let (a, b) = ((s * 0.9).min(s * (0.9 + w)), (s * 0.9).max(s * (0.9 + w))); g.board(vec3(a, y0, z - 0.06), vec3(b, y1 - if lod == 0 { 0.012 } else { 0.0 }, T + 0.02), if lod == 0 { 0.016 } else { 0.0 }, 0, 0, SLATE.k(1.12 + 0.05 * (i % 3) as f32)) } }
    g.board(vec3(-1.3, 2.5, z - 0.08), vec3(1.3, 2.8, T + 0.02), if lod < 2 { 0.02 } else { 0.0 }, 0, 0, SLATE.k(1.16));
    if lod < 2 {
        g.board(vec3(-2.5, 3.86, z - 0.045), vec3(2.5, 3.985, z), 0.014, PZ, NX | PX, LIME);
        // plank leaves folded back against the wall, two iron straps each
        for s in [-1.0f32, 1.0] { let m = Mat4::from_translation(vec3(s * 1.24, 0.06, z - 0.1)) * Mat4::from_rotation_y(s * 0.1) * Mat4::from_translation(vec3(s * 0.45, 0.0, 0.0)); g.xf(m, |g| {
            let n = if lod == 0 { 5 } else { 1 }; for i in 0..n { let (a, b) = (-0.44 + 0.88 * i as f32 / n as f32, -0.44 + 0.88 * (i + 1) as f32 / n as f32); g.board(vec3(a + 0.004, 0.52, -0.025), vec3(b - 0.004, 2.38, 0.025), if lod == 0 { 0.008 } else { 0.0 }, 0, 0, lf.k(0.94 + 0.05 * (i % 3) as f32)) }
            for y in [0.82f32, 1.96] { g.board(vec3(-0.44, y, -0.04), vec3(0.4, y + 0.07, -0.024), 0.006, PZ, 0, iron) } }) }
        // hoist beam with its brace, a pulley and a hook
        g.board(vec3(-0.08, 3.38, z - 1.15), vec3(0.08, 3.58, z), 0.016, PZ, 0, TIMBER); let (a, b) = (vec3(0.0, 2.86, z - 0.02), vec3(0.0, 3.4, z - 0.68)); let l = (b - a).length(); let ang = (b.y - a.y).atan2(a.z - b.z); g.xf(Mat4::from_translation(a) * Mat4::from_rotation_x(ang), |g| g.board(vec3(-0.05, -0.06, -l), vec3(0.05, 0.06, 0.0), 0.01, 0, 0, TIMBER.k(1.1)));
        g.board(vec3(-0.03, 3.12, z - 1.06), vec3(0.03, 3.38, z - 0.98), 0.01, PY, 0, iron); if lod == 0 { g.board(vec3(-0.012, 2.94, z - 1.032), vec3(0.012, 3.12, z - 1.008), 0.0, PY, 0, iron); g.board(vec3(-0.014, 2.92, z - 1.035), vec3(0.014, 2.945, z - 0.94), 0.0, 0, 0, iron); g.board(vec3(-0.014, 2.945, z - 0.965), vec3(0.014, 3.0, z - 0.94), 0.0, NY, 0, iron) }
        // mooring rings in the stone foot
        if lod == 0 { for s in [-1.0f32, 1.0] { let c = vec3(s * 1.9, 0.2, z - 0.11); g.board(c - vec3(0.045, 0.045, 0.0), c + vec3(0.045, 0.045, 0.03), 0.008, PZ, 0, iron); let ring = |k: usize| { let a = PI * 2.0 * k as f32 / 10.0; (a.sin(), a.cos()) }; for k in 0..10 { let ((s0, c0), (s1, c1)) = (ring(k), ring(k + 1)); let o = c + vec3(0.0, -0.1, -0.012); let p = |s: f32, c: f32, r: f32| o + vec3(s * r, c * r, 0.0); g.quad([p(s0, c0, 0.075), p(s1, c1, 0.075), p(s1, c1, 0.1), p(s0, c0, 0.1)], Vec3::NEG_Z, iron); g.quad([p(s0, c0, 0.1), p(s1, c1, 0.1), p(s1, c1, 0.1) + Vec3::Z * 0.02, p(s0, c0, 0.1) + Vec3::Z * 0.02], vec3(s0 + s1, c0 + c1, 0.0).normalize_or(Vec3::Y), iron) } } }
    }
    let mut m = if lod < 2 { g.bake(0.6, &MeshData::new()) } else { g.m };
    // years of water: dark and green below the floor, fading out above it
    for v in &mut m.verts { let p = v.p(); if v.mat != Mat::StoneBlock as u8 || p.z > 0.0 { continue } let wet = (1.0 - (p.y + 0.42) / 0.5).clamp(0.0, 1.0); for i in 0..3 { let c = v.col[i] as f32; v.col[i] = lerp(c, c * [0.66, 0.76, 0.66][i], wet) as u8 } } weather(&mut m, &[], 0.5, h, 0.14); m
}
fn water_shapes() -> Vec<Shape> {
    let mut o: Vec<Shape> = [-1.0f32, 1.0].iter().map(|s| Shape::boxy(vec3(s * 1.7, 1.2, 0.0), vec3(1.6, 5.6, 2.0 * T))).collect(); o.push(Shape::boxy(vec3(0.0, 3.25, 0.0), vec3(1.8, 1.5, 2.0 * T))); o.push(Shape::boxy(vec3(0.0, -0.8, 0.0), vec3(1.8, 1.6, 2.0 * T)));
    for (i, (d, y, w)) in STAIR.into_iter().enumerate() { let back = if i == 0 { 0.0 } else { STAIR[i - 1].0 }; o.push(Shape::boxy(vec3(0.0, (y - 1.6) * 0.5, -T - (d + back) * 0.5), vec3(w * 2.0, y + 1.6, d - back))) } o.push(Shape::boxy(vec3(0.0, 3.48, -T - 0.575), vec3(0.16, 0.2, 1.15))); o
}

/// Upper storey of a narrow house, exterior on -Z. a: two tall windows with folded shutters; b: a band of windows over timber panels; c: one tall window door with a rail.
/// `side_wall` is the same wall without anything in it.
fn upper(part: &str, lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let pl = plaster(f); let lf = shutters(f); let inner = fixed(Mat::Plaster, 250, 240, 218); let z = -T; let h = 4.0; let holes = openings(part);
    let bare = part.starts_with("side_"); let pl = if bare && lod > 0 { Paint { col: [(pl.col[0] as f32 * 0.95) as u8, (pl.col[1] as f32 * 0.94) as u8, (pl.col[2] as f32 * 0.91) as u8], ..pl } } else { pl }; /* mean tone of the stains, which need points only the near version has */ if bare { let (nx, ny) = if lod == 0 { (6, 5) } else { (1, 1) }; for (a, b) in cuts(nx, -2.5, 2.5) { for (c, d) in cuts(ny, 0.0, h) { g.quad([vec3(a, c, z), vec3(b, c, z), vec3(b, d, z), vec3(a, d, z)], Vec3::NEG_Z, pl) } } }
    for (side, h, p) in [(-1.0f32, h, pl), (1.0, h, inner)] { if bare && side < 0.0 { continue } g.sheet(&Sheet { side, off: T, along_y: true, segs: &[seg(0.0, 0.0, h, 0.0, p)], c0: -2.5, c1: 2.5, holes: if lod > 1 && side > 0.0 { &[] } else { holes } /* seen from 95 m the room side is a plain wall */, cw: shade(lod, side), clip: None, fit: vec2(5.0, 4.0) }) }
    for (x, n) in [(-2.496f32, -1.0f32), (2.496, 1.0)] { g.quad([vec3(x, 0.0, -T), vec3(x, h - 0.01, -T), vec3(x, h - 0.01, T), vec3(x, 0.0, T)], Vec3::X * n, pl) } g.quad([vec3(-2.5, h - 0.01, -T), vec3(2.5, h - 0.01, -T), vec3(2.5, h - 0.01, T), vec3(-2.5, h - 0.01, T)], Vec3::Y, LIME);
    let post = |g: &mut G, a: Rect, z0: f32, z1: f32, bev: f32, om: u8, p: Paint| g.board(vec3(a.x0, a.y0, z0), vec3(a.x1, a.y1, z1), bev, if lod > 1 { NX | PX | NY | PY | PZ } else { om }, 0, p);
    for r in holes { // lining, frame, panes; the faces buried in the wall are left out from the middle version on
        let bur = |o: u8| if lod == 0 { 0 } else { o };
        let w = 0.06; for (x0, x1, o) in [(r.x0, r.x0 + w, NX), (r.x1 - w, r.x1, PX)] { post(&mut g, rect(x0, x1, r.y0, r.y1), z - 0.012, T + 0.02, if lod == 0 { 0.01 } else { 0.0 }, bur(o | NY | PY), TIMBER) } for (y0, y1, o) in [(r.y0, r.y0 + w, NY), (r.y1 - w, r.y1, PY)] { post(&mut g, rect(r.x0 + w, r.x1 - w, y0, y1), z - 0.012, T + 0.02, 0.0, NX | PX | bur(o), TIMBER) }
        let n = if part == "upper_b" { 4 } else { 2 }; let bar = r.y0 + (r.y1 - r.y0) * 0.74;
        if lod < 2 { for i in 1..n { let x = lerp(r.x0, r.x1, i as f32 / n as f32); let m = if part == "upper_b" { 0.05 } else { 0.03 }; post(&mut g, rect(x - m, x + m, r.y0 + w, r.y1 - w), -0.05, 0.03, 0.0, NY | PY, TIMBER) } post(&mut g, rect(r.x0 + w, r.x1 - w, bar - 0.025, bar + 0.025), -0.045, 0.02, 0.0, NX | PX, TIMBER) }
        if lod == 0 { for i in (1..n * 2).step_by(2) { let x = lerp(r.x0, r.x1, i as f32 / (n * 2) as f32); post(&mut g, rect(x - 0.014, x + 0.014, bar + 0.025, r.y1 - w), -0.035, 0.01, 0.0, NY | PY, TIMBER) } }
        g.glass(rect(r.x0 + w * 0.5, r.x1 - w * 0.5, r.y0 + w * 0.5, r.y1 - w * 0.5), -0.012, fixed(Mat::Glass, 176, 206, 206));
        // lime sill and head
        if part != "upper_c" { post(&mut g, rect(r.x0 - 0.1, r.x1 + 0.1, r.y0 - 0.09, r.y0), z - 0.1, z, 0.014, PZ, LIME) } post(&mut g, rect(r.x0 - 0.14, r.x1 + 0.14, r.y1, r.y1 + 0.13), z - 0.07, z, 0.014, PZ, LIME); if lod == 0 { post(&mut g, rect(r.x0 - 0.2, r.x1 + 0.2, r.y1 + 0.13, r.y1 + 0.18), z - 0.12, z, 0.012, PZ, LIME) } }
    let mut leaves = |x: f32, w: f32, y: f32, h: f32, turn: f32| leaf(&mut g, Mat4::from_translation(vec3(x, y, z - 0.03 - turn.abs() * w * 0.5)) * Mat4::from_rotation_y(turn), w, h, lf, PZ);
    match part { "upper_a" => for r in holes { let w = 0.46; leaves(r.x0 - 0.03 - w * 0.5, w, r.y0, r.y1 - r.y0, 0.04); leaves(r.x1 + 0.03 + w * 0.5, w, r.y0, r.y1 - r.y0, -0.07) }, "upper_c" if lod > 1 => { let r = UP_C[0]; for s in [-1.0f32, 1.0] { leaves(s * (r.x1 + 0.58), 1.1, r.y0, r.y1 - r.y0, 0.0) } } "upper_c" => { let r = UP_C[0]; for s in [-1.0f32, 1.0] { leaves(s * (r.x1 + 0.3), 0.54, r.y0, r.y1 - r.y0, s * -0.05); if lod < 2 { leaves(s * (r.x1 + 0.86), 0.54, r.y0, r.y1 - r.y0, s * 0.05) } } }, _ => {} }
    if part == "upper_b" { let r = UP_B[0]; // timber panels below the band, the two outer leaves half closed
        if lod < 2 { for i in 0..4 { let (a, b) = (lerp(r.x0, r.x1, i as f32 / 4.0), lerp(r.x0, r.x1, (i + 1) as f32 / 4.0)); g.board(vec3(a + 0.02, 0.24, z - 0.03), vec3(b - 0.02, 0.84, z), 0.012, PZ, 0, lf); if lod == 0 { g.board(vec3(a + 0.13, 0.35, z - 0.045), vec3(b - 0.13, 0.73, z - 0.028), 0.012, PZ, 0, lf.k(1.12)) } } } else { g.board(vec3(r.x0, 0.24, z - 0.03), vec3(r.x1, 0.84, z), 0.0, PZ, 0, lf) }
        for s in [-1.0f32, 1.0] { let w = 0.5; let m = Mat4::from_translation(vec3(s * 1.95, r.y0, z - 0.03)) * Mat4::from_rotation_y(s * 0.5) * Mat4::from_translation(vec3(s * w * 0.5, 0.0, 0.0)); leaf(&mut g, m, w, r.y1 - r.y0, lf, 0) } }
    if part == "upper_c" && lod < 2 { // rail before the window door
        for y in [0.42f32, 0.98] { g.board(vec3(-0.83, y, z - 0.15), vec3(0.83, y + 0.05, z - 0.1), 0.008, 0, 0, TIMBER) } for s in [-1.0f32, 1.0] { g.board(vec3(s * 0.8 - 0.03, 0.3, z - 0.15), vec3(s * 0.8 + 0.03, 1.03, z), 0.008, PZ, 0, TIMBER) } let n = if lod == 0 { 9 } else { 4 }; for i in 0..n { let x = lerp(-0.68, 0.68, i as f32 / (n - 1) as f32); g.board(vec3(x - 0.013, 0.47, z - 0.138), vec3(x + 0.013, 0.98, z - 0.112), 0.0, NY | PY, 0, TIMBER) } }
    if !bare { // floor band, frieze and cornice of lime plaster; a flat pilaster closes each narrow house
        for (y0, y1, d, om) in [(0.0f32, 0.16f32, 0.05f32, NY), (3.44, 3.52, 0.05, 0), (3.72, 3.98, 0.09, 0)] { g.board(vec3(-2.5, y0, z - d), vec3(2.5, y1, z), 0.014, PZ | om | if lod > 0 { NX | PX } else { 0 }, NX | PX, LIME) }
        if lod < 2 { for s in [-1.0f32, 1.0] { let (a, b) = ((s * 2.34).min(s * 2.5), (s * 2.34).max(s * 2.5)); let seam = if s > 0.0 { PX } else { NX }; g.board(vec3(a, 0.16, z - 0.04), vec3(b, 3.44, z), 0.012, PZ | NY | PY | if lod > 0 { seam } else { 0 }, seam, pl.k(1.05)) } }
        if lod == 0 { for i in 0..10 { let x = -2.25 + 0.5 * i as f32; g.board(vec3(x - 0.05, 3.58, z - 0.075), vec3(x + 0.05, 3.72, z), 0.0, PZ | PY, 0, LIME) } } }
    else if lod < 2 { // the blind side of a house: a lime course at each floor, two pierced vents under it, iron plates that tie the floor beams
        g.board(vec3(-2.5, 3.86, z - 0.045), vec3(2.5, 3.985, z), 0.014, if lod > 0 { PZ | NX | PX } else { PZ }, NX | PX, LIME);
        for &x in vents(part) { let v = rect(x - 0.27, x + 0.27, 3.1, 3.46); g.board(vec3(v.x0 - 0.06, v.y0 - 0.06, z - 0.03), vec3(v.x1 + 0.06, v.y1 + 0.06, z), 0.01, if lod > 0 { NX | PX | NY | PY | PZ } else { PZ }, 0, LIME.k(0.96)); g.quad([vec3(v.x0, v.y0, z - 0.031), vec3(v.x1, v.y0, z - 0.031), vec3(v.x1, v.y1, z - 0.031), vec3(v.x0, v.y1, z - 0.031)], Vec3::NEG_Z, if lod == 0 { TIMBER.k(0.5) } else { GRILLE }); if lod == 0 { for i in 0..5 { let c = v.x0 + 0.54 * i as f32 / 4.0; g.board(vec3(c - 0.022, v.y0, z - 0.05), vec3(c + 0.022, v.y1, z - 0.03), 0.0, PZ, 0, LIME.k(0.9)) } for i in 0..4 { let c = v.y0 + 0.36 * i as f32 / 3.0; g.board(vec3(v.x0, c - 0.02, z - 0.046), vec3(v.x1, c + 0.02, z - 0.03), 0.0, PZ, 0, LIME.k(0.86)) } } }
        for x in [-2.0f32, 0.0, 2.0] { let iron = fixed(Mat::MetalPainted, 64, 62, 66); /* plain round plates: two crossed bars read as a cross */ if lod > 0 { let p: Vec<Vec3> = (0..6).map(|k| { let (s, c) = (PI * k as f32 / 3.0).sin_cos(); vec3(x + c * 0.115, 3.66 + s * 0.115, z - 0.02) }).collect(); g.poly(&p, Vec3::NEG_Z, iron); continue } let turn = Mat4::from_translation(vec3(x, 3.66, z)) * Mat4::from_rotation_x(-FRAC_PI_2); for (r, h, n) in [(0.115f32, 0.02f32, 14), (0.036, 0.05, 6)] { g.m.append(&mesh::cylinder(r, r * 0.92, h, n, 0.0).paint(iron.mat, iron.col).flag(2).transform(turn)); } } }
    else { for &x in vents(part) { for (e, d, c) in [(0.06f32, 0.018f32, LIME.k(0.96)), (0.0, 0.03, GRILLE)] { let r = rect(x - 0.27 - e, x + 0.27 + e, 3.1 - e, 3.46 + e); g.quad([vec3(r.x0, r.y0, z - d), vec3(r.x1, r.y0, z - d), vec3(r.x1, r.y1, z - d), vec3(r.x0, r.y1, z - d)], Vec3::NEG_Z, c) } } }
    if bare && !matches!(part, "side_wall" | "side_plain") { side_dress(&mut g, part, f) }
    let sills: &[Rect] = if part == "upper_c" { &[] } else { holes }; let floor = if bare { MeshData::new() } else { occluder(-2.5, 2.5, -3.0, 3.0, 0.0) }; let mut m = if lod < 2 { g.bake(0.6, &floor) } else { g.m }; even_inside(&mut m, lod);
    if bare && lod == 1 { for v in &mut m.verts { if v.n().z < -0.9 && v.p().z > z - 0.006 { v.col[3] = v.col[3].max(228) } } } // its few points lie under pipes and scars and would darken the plaster around them
    if !bare { weather(&mut m, sills, 0.0, h, 0.16) } else if lod == 0 { // stains fade out towards the edges, so that panels join without a seam
        for v in &mut m.verts { let p = v.p(); if v.n().z > -0.5 || p.z < z - 0.005 { continue } let e = (1.0 - (p.x / 2.5).abs()).min(p.y.min(4.0 - p.y) * 0.5).clamp(0.0, 0.5) * 2.0; let k = 1.0 - e * patch(p.x * 1.1 + 2.0, p.y * 0.8, 53) * 0.24; for (i, c) in v.col.iter_mut().take(3).enumerate() { *c = (*c as f32 * k.powf([0.9, 1.0, 1.25][i])) as u8 } } } m
}
/// What stands on or in the plaster of a blind side.
fn side_dress(g: &mut G, part: &str, f: u8) {
    let (z, lod) = (-T, g.lod); let pl = plaster(f); let lf = shutters(f); let iron = fixed(Mat::MetalPainted, 92, 96, 98); let tube = |g: &mut G, p: &[Vec3], r: &[f32], n: u32, q: Paint| { g.m.append(&mesh::tube(p, r, n).paint(q.mat, q.col).flag(2)); };
    match part {
        "side_shut" => { let r = rect(-0.52, 0.52, 0.95, 2.8); g.board(vec3(r.x0 - 0.1, r.y0 - 0.1, z - 0.09), vec3(r.x1 + 0.1, r.y0, z), 0.014, PZ, 0, LIME); g.board(vec3(r.x0 - 0.13, r.y1, z - 0.07), vec3(r.x1 + 0.13, r.y1 + 0.13, z), 0.014, PZ, 0, LIME); if lod > 1 { g.quad([vec3(r.x0, r.y0, z - 0.03), vec3(r.x1, r.y0, z - 0.03), vec3(r.x1, r.y1, z - 0.03), vec3(r.x0, r.y1, z - 0.03)], Vec3::NEG_Z, lf.k(0.9)); return }
            for s in [-1.0f32, 1.0] { let (a, b) = ((s * 0.52).min(s * 0.6), (s * 0.52).max(s * 0.6)); g.board(vec3(a, r.y0, z - 0.035), vec3(b, r.y1, z), 0.008, PZ | NY | PY, 0, LIME.k(0.95)); leaf(g, Mat4::from_translation(vec3(s * 0.26, r.y0, z - 0.03)), 0.5, r.y1 - r.y0, lf, PZ) } }
        "side_band" => { let c = fixed(Mat::Plaster, lf.col[0], lf.col[1], lf.col[2]).k(1.3); let top = 1.04; let (nx, ny) = if lod == 0 { (6, 2) } else { (1, 1) }; for (a, b) in cuts(nx, -2.5, 2.5) { for (y0, y1) in cuts(ny, 0.0, top) { g.quad([vec3(a, y0, z - 0.004), vec3(b, y0, z - 0.004), vec3(b, y1, z - 0.004), vec3(a, y1, z - 0.004)], Vec3::NEG_Z, c) } } g.board(vec3(-2.5, top, z - 0.022), vec3(2.5, top + 0.06, z), 0.008, PZ, NX | PX, LIME) }
        "side_pipe" | "side_barrel" => { let (x, zp, n) = (1.74, z - 0.1, [10, 6, 3][lod.min(2) as usize]); let ground = part == "side_barrel"; let c = vec3(x, 0.0, z - 0.4);
            if ground { tube(g, &[vec3(x, 4.0, zp), vec3(x, 1.26, zp), vec3(x, 1.12, zp - 0.07), vec3(x, 1.02, zp - 0.2)], &[0.05], n, iron); let (hs, rs) = ([0.0f32, 0.22, 0.48, 0.74, 0.96], [0.285f32, 0.33, 0.345, 0.33, 0.285]); let wood = fixed(Mat::WoodPlanks, 150, 116, 84); let k: Vec<usize> = if lod == 0 { (0..5).collect() } else { vec![0, 2, 4] };
                tube(g, &k.iter().map(|i| c + Vec3::Y * hs[*i]).collect::<Vec<_>>(), &k.iter().map(|i| rs[*i]).collect::<Vec<_>>(), [14, 9, 6][lod.min(2) as usize], wood); if lod == 0 { for (y, r) in [(0.17f32, 0.328f32), (0.76, 0.334)] { tube(g, &[c + Vec3::Y * (y - 0.025), c + Vec3::Y * (y + 0.025)], &[r], 14, iron.k(0.8)) } }
                if lod < 2 { g.m.append(&mesh::cylinder(0.27, 0.27, 0.012, 12, 0.0).paint(Mat::Plastic, [58, 84, 92]).flag(2).at(c + Vec3::Y * 0.955)); } /* rain water up to the brim */ }
            else { tube(g, &[vec3(x, 3.5, zp), vec3(x, 0.0, zp)], &[0.05], n, iron); g.board(vec3(x - 0.15, 3.6, z - 0.24), vec3(x + 0.15, 3.82, z), 0.012, PZ, 0, iron); g.board(vec3(x - 0.09, 3.48, z - 0.18), vec3(x + 0.09, 3.6, z - 0.02), 0.012, PY, 0, iron.k(0.94)) }
            if lod < 2 { for y in if ground { [3.4f32, 1.9] } else { [2.8, 1.1] } { g.board(vec3(x - 0.075, y, z - 0.16), vec3(x + 0.075, y + 0.05, z), 0.0, PZ, 0, iron.k(0.75)) } } }
        _ => { let s = if part == "side_scar_l" { 1.0f32 } else { -1.0 }; let y = |x: f32| 1.75 + x * 0.5 * s; let old = pl.k(0.93); for (a, b) in cuts(if lod == 0 { 6 } else { 1 }, -2.5, 2.5) { let rows: &[f32] = if lod == 0 { &[0.0, 0.5, 0.86, 1.0] } else { &[0.0, 1.0] }; for w in rows.windows(2) { let q = |x: f32, k: f32| vec3(x, y(x) * k, z - 0.004); g.quad([q(a, w[0]), q(b, w[0]), q(b, w[1]), q(a, w[1])], Vec3::NEG_Z, old) } } // indoors once, so another shade
            g.plate(&[vec2(-2.5, y(-2.5)), vec2(2.5, y(2.5)), vec2(2.5, y(2.5) + 0.11), vec2(-2.5, y(-2.5) + 0.11)], -1.0, T, 0.035, 0.0, LIME.k(0.86)); if lod > 1 { return }
            let spots: &[(f32, f32, f32)] = if s > 0.0 { &[(1.5, 1.55, 0.2), (0.1, 0.75, 0.16), (-1.5, 0.45, 0.14)] } else { &[(0.55, 1.05, 0.26), (-1.1, 0.4, 0.13)] }; // the halves are not mirror images, or the wall looks back at you
            for &(x, h, q) in spots { let c = vec2(x * s, h); g.xf(Mat4::from_translation(vec3(0.0, 0.0, -0.004)), |g| super::kiln::bare(g, -1.0, rect(-3.5, c.x - 1.2, 0.0, 4.0), c, vec2(q * 1.7, q), 7 + (x * 10.0) as i32 as u32 % 90, fixed(Mat::Brick, 226, 206, 192), old)) }
            if lod == 0 { for i in 0..4 { let x = (2.1 - i as f32 * 0.8) * s; let t = y(x) - 0.42; if t < 0.5 { continue } g.quad([vec3(x - 0.07, t, z - 0.006), vec3(x + 0.07, t, z - 0.006), vec3(x + 0.07, t + 0.16, z - 0.006), vec3(x - 0.07, t + 0.16, z - 0.006)], Vec3::NEG_Z, pl.k(0.62)) } } } // sockets of its rafters, filled in
    }
}
/// Strip of plain wall, 5 long and half a metre high, between a wall top and a roof set higher: neighbours in a row need not have their eaves in one line.
pub const STEP: f32 = 0.5;
fn step(lod: u8, f: u8) -> MeshData { let mut g = G::new(lod); let pl = plaster(f); let inner = fixed(Mat::Plaster, 250, 240, 218); g.board(vec3(-2.5, 0.0, -T), vec3(2.5, STEP, T - 0.02), 0.0, PZ | NY, NX | PX, pl); g.quad([vec3(-2.5, 0.0, T), vec3(2.5, 0.0, T), vec3(2.5, STEP, T), vec3(-2.5, STEP, T)], Vec3::Z, inner); g.quad([vec3(-2.5, STEP, T - 0.02), vec3(2.5, STEP, T - 0.02), vec3(2.5, STEP, T), vec3(-2.5, STEP, T)], Vec3::Y, inner); if lod < 2 { g.board(vec3(-2.5, STEP - 0.14, -T - 0.05), vec3(2.5, STEP - 0.02, -T), 0.014, PZ, NX | PX, LIME) } g.m }
/// Boxes round a set of openings that lie side by side.
fn around(holes: &[Rect]) -> Vec<Shape> { let mut o = vec![]; let mut b = |x0: f32, x1: f32, y0: f32, y1: f32| if x1 - x0 > 0.01 && y1 - y0 > 0.01 { o.push(Shape::boxy(vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0), vec3(x1 - x0, y1 - y0, 2.0 * T))) }; let mut at = -2.5; for r in holes { b(at, r.x0, 0.0, 4.0); b(r.x0, r.x1, 0.0, r.y0); b(r.x0, r.x1, r.y1, 4.0); at = r.x1 } b(at, 2.5, 0.0, 4.0); o }

/// How far a party wall stands over the tiles, and half its thickness.
pub const PARTY: f32 = 0.42;
const PARTY_T: f32 = 0.17;
/// Top line of a party wall from the pier at the eave over the slope to the flat crown at the ridge: (x, height), for the half that rises towards +X.
fn party_line() -> [(f32, f32); 6] { let y = |x: f32| roof_top(0.0, 0.0, x) + PARTY; [(-3.14, y(-2.66) + 0.16), (-2.66, y(-2.66) + 0.16), (-2.66, y(-2.66)), (1.9, y(1.9)), (1.9, y(2.5) + 0.12), (2.5, y(2.5) + 0.12)] }
/// Party wall between two houses, above the wall tops: follows one half of the roof like a gable (`_l` rises towards +X, `_r` towards -X) and reaches past the eaves.
/// Rows of `roof_slope` can end against it on both sides, and it gives cover on the roof.
fn party(s: f32, lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let pl = plaster(f); let l = party_line(); let t = PARTY_T; let foot = |x: f32| if x < -2.5 { -0.42 } else { -0.02 }; let bx = |a: f32, b: f32| ((a * s).min(b * s), (a * s).max(b * s));
    for k in [0usize, 2, 4] {
        let ((xa, ya), (xb, yb)) = (l[k], l[k + 1]); let mut cut: Vec<f32> = vec![xa]; if xa < -2.5 && xb > -2.5 { cut.extend([-2.501, -2.499]) } let n = if lod == 0 && k == 2 { 4 } else { 1 }; let c0 = cut[cut.len() - 1]; cut.extend((1..=n).map(|i| lerp(c0, xb, i as f32 / n as f32))); let y = |x: f32| lerp(ya, yb, (x - xa) / (xb - xa));
        for w in cut.windows(2) { let (a, b) = (w[0], w[1]); if b - a < 0.01 { continue } for z in [-1.0f32, 1.0] { g.quad([vec3(a * s, foot(b), z * t), vec3(b * s, foot(b), z * t), vec3(b * s, y(b), z * t), vec3(a * s, y(a), z * t)], Vec3::Z * z, pl) } g.quad([vec3(a * s, foot(b), -t), vec3(b * s, foot(b), -t), vec3(b * s, foot(b), t), vec3(a * s, foot(b), t)], Vec3::NEG_Y, pl.k(0.9)) }
        // coping: a lime slab with a drip, and a thin course on it
        let d = vec2(xb - xa, yb - ya); let q = Mat4::from_translation(vec3(xa * s, ya, 0.0)) * Mat4::from_rotation_z(d.y.atan2(d.x) * s); let e = if k == 2 { 0.0 } else { 0.06 }; let e1 = if k == 0 { 0.06 } else { 0.0 };
        g.xf(q, |g| { let (x0, x1) = bx(-e, d.length() + e1); g.board(vec3(x0, -0.02, -t - 0.07), vec3(x1, 0.07, t + 0.07), 0.018, 0, 0, LIME); if lod < 2 { g.board(vec3(x0, 0.07, -t + 0.03), vec3(x1, 0.12, t - 0.03), 0.014, NY, 0, LIME.k(0.94)) } }) }
    // upright faces: the pier's front and back, the step to the crown
    for (x, y0, y1, n) in [(-3.14f32, -0.42f32, l[0].1, -s), (-2.66, l[2].1 - 0.02, l[1].1, s), (1.9, l[3].1 - 0.02, l[4].1, -s), (-2.5, -0.42, -0.02, s)] { g.quad([vec3(x * s, y0, -t), vec3(x * s, y1, -t), vec3(x * s, y1, t), vec3(x * s, y0, t)], Vec3::X * n, pl) }
    if lod < 2 { let (x0, x1) = bx(-3.18, -2.48); g.board(vec3(x0, -0.5, -t - 0.04), vec3(x1, -0.38, t + 0.04), 0.016, 0, 0, LIME) }
    let mut m = if lod < 2 { g.bake(0.6, &MeshData::new()) } else { g.m }; for v in &mut m.verts { if v.n().y < 0.3 { let p = v.p(); let k = 0.88 + patch(p.x * 0.9, p.y * 0.6 + p.z, 47) * 0.18; for c in v.col.iter_mut().take(3) { *c = (*c as f32 * k).min(255.0) as u8 } } } m
}
fn party_shapes(s: f32) -> Vec<Shape> {
    let l = party_line(); let t = PARTY_T * 2.0; let a = super::roof::slope(); let mut o = vec![Shape::boxy(vec3(-2.9 * s, (l[0].1 - 0.35) * 0.5, 0.0), vec3(0.5, l[0].1 + 0.55, t)), Shape::boxy(vec3(2.2 * s, (l[5].1 + 0.1) * 0.5, 0.0), vec3(0.6, l[5].1 + 0.1, t))];
    let (p, q) = (vec2(l[2].0, l[2].1), vec2(l[3].0, l[3].1)); let c = (p + q) * 0.5 - vec2(-a.sin(), a.cos()) * 0.15; o.push(Shape::Box { c: vec3(c.x * s, c.y, 0.0), h: vec3((q - p).length() * 0.5, 0.25, t * 0.5), rot: Quat::from_rotation_z(a * s) });
    for (x0, x1) in cuts(5, -2.66, 1.9) { let y = lerp(l[2].1, l[3].1, (x0 - l[2].0) / (l[3].0 - l[2].0)) - 0.1; o.push(Shape::boxy(vec3((x0 + x1) * 0.5 * s, y * 0.5, 0.0), vec3(x1 - x0, y, t))) } o
}

/// How far the ridge rises at the end of a roof, over its last 1.6 m.
const RIDGE_LIFT: f32 = 0.24;
/// Plastered ridge, one per 5 m, at the height of the wall top + 2.5 like the other kits' ridges. `end`: the side that finishes the roof, blunt and slightly raised.
fn ridge(end: f32, lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let pl = LIME; let roll = tiles(f).1; let y0 = RT / super::roof::slope().cos() - 0.12; let v = 2.5 + VERGE + 0.06;
    let up = |x: f32| { let u = ((x * end - (v - 1.6)) / 1.6).clamp(0.0, 1.0); RIDGE_LIFT * u * u };
    let mut xs = if end == 0.0 { vec![-2.5f32, 2.5] } else { let n = match lod { 0 => 6, 1 => 3, _ => 1 }; let mut o = vec![-2.5 * end]; o.extend((0..=n).map(|k| end * (v - 1.6 + 1.6 * k as f32 / n as f32))); o }; xs.sort_by(f32::total_cmp);
    // profile from the foot on one side over the top: plaster body, a thin drip moulding, a roll of glazed tile
    let body = [(-0.17f32, 0.0f32), (-0.15, 0.36), (-0.2, 0.37), (-0.2, 0.42), (-0.09, 0.44), (-0.055, 0.52), (0.055, 0.52), (0.09, 0.44), (0.2, 0.42), (0.2, 0.37), (0.15, 0.36), (0.17, 0.0)]; let flat = [(-0.17f32, 0.0f32), (-0.17, 0.42), (-0.06, 0.52), (0.06, 0.52), (0.17, 0.42), (0.17, 0.0)]; let pr: &[(f32, f32)] = if lod == 0 { &body } else { &flat };
    for w in xs.windows(2) { let (a, b) = (w[0], w[1]); for q in pr.windows(2) { let ((z0, h0), (z1, h1)) = (q[0], q[1]); let p = |x: f32, z: f32, h: f32| vec3(x, y0 + h + if h > 0.01 { up(x) } else { 0.0 }, z); let c = [p(a, z0, h0), p(b, z0, h0), p(b, z1, h1), p(a, z1, h1)]; let mid = (c[0] + c[1] + c[2] + c[3]) * 0.25; let mut n = (c[1] - c[0]).cross(c[3] - c[0]).normalize_or(Vec3::Y); if n.dot(vec3(0.0, mid.y - y0 - 0.2 - up(mid.x), mid.z)) < 0.0 { n = -n } g.quad(c, n, if h0.min(h1) >= 0.419 { roll } else { pl }) } }
    if end != 0.0 { let x = end * v; let p: Vec<Vec3> = pr.iter().map(|q| vec3(x, y0 + q.1 + if q.1 > 0.01 { up(x) } else { -0.06 }, q.0)).collect(); let c = vec3(x, y0 + 0.2 + RIDGE_LIFT * 0.5, 0.0); for k in 0..p.len() { let j = (k + 1) % p.len(); g.poly(&[c, p[k], p[j]], Vec3::X * end, pl) } }
    if lod < 2 { g.bake(0.5, &MeshData::new()) } else { g.m }
}
fn ridge_shapes(end: f32) -> Vec<Shape> { let y = RT / super::roof::slope().cos() - 0.12; if end == 0.0 { vec![Shape::boxy(vec3(0.0, y + 0.26, 0.0), vec3(5.0, 0.52, 0.32))] } else { let v = 2.5 + VERGE + 0.06; let m = v - 0.7; vec![Shape::boxy(vec3(end * (m - 2.5) * 0.5, y + 0.26, 0.0), vec3(m + 2.5, 0.52, 0.32)), Shape::boxy(vec3(end * (m + v) * 0.5, y + 0.33, 0.0), vec3(v - m, 0.66, 0.32))] } }

/// Corner of a walkway that runs round two sides of a house: 2.5 x 2.5, x 0..2.5 and z -2.5..0 from the corner of the house, one whole post outside.
fn arcade_corner(lod: u8, f: u8) -> MeshData {
    let mut g = G::new(lod); let pl = plaster(f); let e = 2.5f32;
    g.board(vec3(0.0, -0.5, -e), vec3(e, 0.0, 0.0), 0.02, NY | NX | PZ, 0, SLATE); if lod == 0 { g.board(vec3(1.242, -0.004, -e + 0.02), vec3(1.258, 0.003, 0.0), 0.0, NY | PZ, 0, SLATE.k(0.62)); g.board(vec3(0.0, -0.004, -1.258), vec3(e - 0.02, 0.003, -1.242), 0.0, NY | NX, 0, SLATE.k(0.62)) }
    let (a, b) = (e - 0.36, e - 0.06); g.board(vec3(a - 0.04, 0.0, -b - 0.04), vec3(b + 0.04, 0.52, -a + 0.04), 0.025, NY, 0, SLATE.k(1.08)); g.board(vec3(a, 0.52, -b), vec3(b, 3.2, -a), 0.02, NY | PY, 0, TIMBER); if lod < 2 { g.board(vec3(a - 0.03, 2.42, -b - 0.03), vec3(b + 0.03, 2.54, -a + 0.03), 0.014, 0, 0, TIMBER.k(1.12)) }
    // the other half of the two neighbours' end posts
    g.board(vec3(0.0, 0.0, -b - 0.04), vec3(0.2, 0.52, -a + 0.04), 0.025, NY | NX, NX, SLATE.k(1.08)); g.board(vec3(0.0, 0.52, -b), vec3(0.15, 3.2, -a), 0.02, NY | PY | NX, NX, TIMBER); g.board(vec3(a - 0.04, 0.0, -0.2), vec3(b + 0.04, 0.52, 0.0), 0.025, NY | PZ, PZ, SLATE.k(1.08)); g.board(vec3(a, 0.52, -0.15), vec3(b, 3.2, 0.0), 0.02, NY | PY | PZ, PZ, TIMBER);
    // beams, plaster band and deck edge on both outer sides
    g.board(vec3(0.0, 3.2, -e + 0.08), vec3(e - 0.08, 3.44, -e + 0.34), 0.018, 0, NX, TIMBER); g.board(vec3(e - 0.34, 3.2, -e + 0.34), vec3(e - 0.08, 3.44, 0.0), 0.018, NZ, PZ, TIMBER);
    g.board(vec3(0.0, 3.44, -e + 0.13), vec3(e - 0.13, 3.78, -e + 0.3), 0.0, NY | PY, NX, pl); g.board(vec3(e - 0.3, 3.44, -e + 0.3), vec3(e - 0.13, 3.78, 0.0), 0.0, NY | PY | NZ, PZ, pl);
    if lod < 2 { for t in [0.625f32, 1.875] { g.board(vec3(t - 0.05, 3.44, -e + 0.1), vec3(t + 0.05, 3.78, -e + 0.14), 0.008, NY | PY | PZ, 0, TIMBER); g.board(vec3(e - 0.14, 3.44, -t - 0.05), vec3(e - 0.1, 3.78, -t + 0.05), 0.008, NY | PY | NX, 0, TIMBER) } }
    if lod == 0 { for i in 0..5 { let x = 0.25 + 0.5 * i as f32; if x > e - 0.34 { continue } g.board(vec3(x - 0.045, 3.64, -e + 0.3), vec3(x + 0.045, 3.78, 0.0), 0.0, PY | PZ | NZ, 0, TIMBER.k(1.15)) } }
    g.board(vec3(0.0, 3.78, -e), vec3(e, 3.985, 0.0), 0.0, PY | PZ | NX, 0, TIMBER); g.board(vec3(0.0, 3.88, -e - 0.04), vec3(e + 0.04, 3.998, -e + 0.02), 0.012, PZ, NX, TIMBER); g.board(vec3(e - 0.02, 3.88, -e + 0.02), vec3(e + 0.04, 3.998, 0.0), 0.012, NX | NZ, PZ, TIMBER);
    let planks: Vec<Seg> = if lod == 0 { (0..5).flat_map(|i| { let a = 0.5 * i as f32; let k = 0.93 + 0.14 * hash2(i, 6, 77); [seg(a, 0.0, a + 0.488, 0.0, SOFFIT.k(k)), seg(a + 0.488, -0.012, a + 0.5, -0.012, TIMBER.k(0.7))] }).collect() } else { vec![seg(0.0, 0.0, e, 0.0, SOFFIT)] };
    g.xf(Mat4::from_translation(vec3(0.0, 4.0, 0.0)) * super::roof::lay(), |g| g.sheet(&Sheet { side: -1.0, off: 0.0, along_y: false, segs: &planks, c0: -e, c1: 0.0, holes: &[], cw: -1.0, clip: None, fit: vec2(e, e) }));
    if lod < 2 { g.bake(0.9, &occluder(0.0, e, 0.0, 4.0, 0.0).transform(Mat4::from_rotation_x(-FRAC_PI_2))) } else { g.m }
}
fn arcade_corner_shapes() -> Vec<Shape> { let c = 2.29; vec![Shape::boxy(vec3(1.25, -0.25, -1.25), vec3(2.5, 0.5, 2.5)), Shape::boxy(vec3(1.27, 3.89, -1.27), vec3(2.54, 0.22, 2.54)), Shape::boxy(vec3(1.25, 3.49, -c), vec3(2.5, 0.58, 0.26)), Shape::boxy(vec3(c, 3.49, -1.08), vec3(0.26, 0.58, 2.16)), Shape::boxy(vec3(c, 1.6, -c), vec3(0.3, 3.2, 0.3)), Shape::boxy(vec3(0.075, 1.6, -c), vec3(0.15, 3.2, 0.3)), Shape::boxy(vec3(c, 1.6, -0.075), vec3(0.3, 3.2, 0.15))] }

/// Gallery rail, 5 long and 1 high, centred on z = 0: boarded up to 0.6 so that a crouching player is covered, open above.
fn gallery_rail(lod: u8) -> MeshData {
    let mut g = G::new(lod); for s in [-1.0f32, 1.0] { let seam = if s > 0.0 { PX } else { NX }; g.board(vec3((s * 2.44).min(s * 2.5), 0.0, -0.06), vec3((s * 2.44).max(s * 2.5), 1.0, 0.06), 0.01, NY, seam, TIMBER) }
    g.board(vec3(-2.5, 0.94, -0.07), vec3(2.5, 1.0, 0.07), 0.014, 0, NX | PX, TIMBER.k(1.12)); g.board(vec3(-2.44, 0.54, -0.045), vec3(2.44, 0.6, 0.045), 0.008, NX | PX, 0, TIMBER);
    let n = if lod == 0 { 4 } else { 1 }; for i in 0..n { let (a, b) = (-2.44 + 4.88 * i as f32 / n as f32, -2.44 + 4.88 * (i + 1) as f32 / n as f32); if i > 0 { g.board(vec3(a - 0.045, 0.0, -0.045), vec3(a + 0.045, 0.94, 0.045), 0.008, NY | PY, 0, TIMBER) } g.board(vec3(a, 0.03, -0.02), vec3(b, 0.54, 0.02), 0.0, NX | PX | PY, 0, shutters(0).k(0.95)); if lod == 0 { g.board(vec3(a + 0.14, 0.13, -0.034), vec3(b - 0.14, 0.45, 0.034), 0.012, 0, 0, shutters(0).k(1.1)) } }
    if lod < 2 { let n = if lod == 0 { 24 } else { 8 }; for i in 0..n { let x = -2.44 + 4.88 * (i as f32 + 0.5) / n as f32; g.board(vec3(x - 0.016, 0.6, -0.016), vec3(x + 0.016, 0.94, 0.016), 0.0, NY | PY, 0, TIMBER.k(1.15)) } }
    if lod < 2 { g.bake(0.4, &occluder(-2.5, 2.5, -1.0, 1.0, 0.0)) } else { g.m }
}

/// Small tiled roof along a wall (wall face at z = 0, exterior -Z), `d` deep, its lower edge at y = 0 and rising 1 in 2 to the wall.
fn skirt(d: f32, brackets: bool, lod: u8, f: u8) -> MeshData {
    let (tile, roll) = tiles(f); let mut g = G::new(lod); let t = 0.07f32; let a = super::roof::slope(); let (s, c) = a.sin_cos(); let l = d / c; let segs = match lod { 0 => ribs(-2.5, 2.5, 16, 0.07, 0.045, 0.06, tile.k(0.86), tile, if f % 3 == 2 { 0.05 } else { 0.09 }, 31), 1 => ribs(-2.5, 2.5, 8, 0.1, 0.07, 0.06, tile.k(0.86), tile, if f % 3 == 2 { 0.05 } else { 0.09 }, 31), _ => vec![seg(-2.5, 0.0, 2.5, 0.0, tile.k(0.87))] };
    g.xf(Mat4::from_translation(vec3(0.0, 0.0, -d)) * Mat4::from_rotation_x(FRAC_PI_2 - a), |g| { g.sheet(&Sheet { side: -1.0, off: t, along_y: false, segs: &segs, c0: 0.0, c1: l, holes: &[], cw: 0.0, clip: None, fit: vec2(5.0, l) }); g.sheet(&Sheet { side: 1.0, off: 0.0, along_y: false, segs: &[seg(-2.5, 0.0, 2.5, 0.0, SOFFIT)], c0: 0.0, c1: l, holes: &[], cw: -1.0, clip: None, fit: vec2(5.0, l) });
        for x in [-2.5f32, 2.5] { g.board(vec3((x * 0.976).min(x), 0.0, -t + 0.006), vec3((x * 0.976).max(x), l, 0.004), 0.0, NZ, NY | PY, TIMBER) } if lod < 2 { let n = if lod == 0 { 8 } else { 4 }; for i in 0..n { let x = -2.5 + 5.0 * (i as f32 + 0.5) / n as f32; g.board(vec3(x - 0.035, 0.03, 0.0), vec3(x + 0.035, l, 0.07), 0.008, NZ, NY | PY, TIMBER) } } });
    let top = t * c; g.board(vec3(-2.5, -0.1, -d - 0.03), vec3(2.5, top - 0.02, -d + 0.02), 0.0, 0, NX | PX, TIMBER); g.board(vec3(-2.5, d * 0.5 + 0.02, -0.07), vec3(2.5, d * 0.5 + 0.17, 0.0), 0.016, PZ, NX | PX, LIME);
    if lod == 0 { for i in 0..16 { let x = -2.5 + 5.0 * (i as f32 + 0.5) / 16.0; let o = vec3(x, top - 0.01 - t * s * 0.5, -d - 0.05); let p: Vec<Vec3> = (0..7).map(|k| { let a = PI * 2.0 * k as f32 / 7.0; o + vec3(a.cos() * 0.075, a.sin() * 0.075, 0.0) }).collect(); g.poly(&p, -Vec3::Z, roll.k(1.25)); for k in 0..7 { let (a, b) = (p[k], p[(k + 1) % 7]); let n = ((a + b) * 0.5 - o).normalize_or(Vec3::Y); g.quad([a, b, b + Vec3::Z * 0.1, a + Vec3::Z * 0.1], n, roll) } } }
    if brackets && lod < 2 { for x in [-1.667f32, 0.0, 1.667] { g.board(vec3(x - 0.045, -0.62, -0.09), vec3(x + 0.045, d * 0.5 - 0.02, 0.0), 0.012, PZ, 0, TIMBER); g.board(vec3(x - 0.045, -0.1, -d + 0.1), vec3(x + 0.045, 0.0, -0.09), 0.012, PZ, 0, TIMBER); let (a, b) = (vec3(x, -0.55, -0.06), vec3(x, -0.08, -d * 0.62)); let v = b - a; g.xf(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, v.normalize_or(Vec3::Y)), a), |g| g.board(vec3(-0.035, 0.0, -0.035), vec3(0.035, v.length(), 0.035), 0.008, 0, 0, TIMBER)) } }
    aged(&mut g.m, f);
    if lod < 2 { g.bake(0.6, &occluder(-2.5, 2.5, -3.0, 3.0, 0.0).transform(Mat4::from_rotation_x(-FRAC_PI_2))) } else { g.m }
}
fn skirt_shapes(d: f32) -> Vec<Shape> { let a = super::roof::slope(); let n = vec3(0.0, a.cos(), -a.sin()); vec![Shape::Box { c: vec3(0.0, d * 0.25, -d * 0.5) + n * 0.045, h: vec3(2.5, 0.055, d * 0.5 / a.cos()), rot: Quat::from_rotation_x(-a) }] }

pub fn mesh(part: &str, lod: u8, f: u8) -> Option<MeshData> {
    Some(match part {
        "arcade" => arcade(lod, f), "arcade_corner" => arcade_corner(lod, f), "shutter_front" => shutter_front(lod, f), "upper_a" | "upper_b" | "upper_c" | "side_wall" | "side_plain" | "side_shut" | "side_band" | "side_pipe" | "side_barrel" | "side_scar_l" | "side_scar_r" => upper(part, lod, f), "wall_step" => step(lod, f), "water_door" => water_door(lod, f), "party_l" => party(1.0, lod, f), "party_r" => party(-1.0, lod, f),
        "roof_slope" => slope(0.0, lod, f), "eave_end_l" => slope(-rise(f), lod, f), "eave_end_r" => slope(rise(f), lod, f), "roof_ridge" => ridge(0.0, lod, f), "ridge_end_l" => ridge(-1.0, lod, f), "ridge_end_r" => ridge(1.0, lod, f), "skirt_roof" => skirt(1.2, true, lod, f), "well_eave" => skirt(0.8, false, lod, f),
        "drydeck" => drydeck(lod, 2.5), "drydeck_long" => drydeck(lod, 3.5), "gallery_rail" => gallery_rail(lod), _ => return None })
}
pub fn shapes(part: &str, f: u8) -> Vec<Shape> {
    match part {
        "arcade" => arcade_shapes(), "arcade_corner" => arcade_corner_shapes(), "shutter_front" => shutter_shapes(), "water_door" => water_shapes(), "side_barrel" => { let mut o = around(&[]); o.push(Shape::Cyl { c: vec3(1.74, 0.0, -T - 0.4), r: 0.34, h: 0.97 }); o } "upper_a" | "upper_b" | "upper_c" | "side_wall" | "side_plain" | "side_shut" | "side_band" | "side_pipe" | "side_scar_l" | "side_scar_r" => around(openings(part)), "wall_step" => vec![Shape::boxy(vec3(0.0, STEP * 0.5, 0.0), vec3(5.0, STEP, 2.0 * T))], "party_l" => party_shapes(1.0), "party_r" => party_shapes(-1.0),
        "roof_slope" => slope_shapes(0.0), "eave_end_l" => slope_shapes(-rise(f)), "eave_end_r" => slope_shapes(rise(f)), "roof_ridge" => ridge_shapes(0.0), "ridge_end_l" => ridge_shapes(-1.0), "ridge_end_r" => ridge_shapes(1.0), "skirt_roof" => skirt_shapes(1.2), "well_eave" => skirt_shapes(0.8),
        "drydeck" => drydeck_shapes(2.5), "drydeck_long" => drydeck_shapes(3.5), "gallery_rail" => vec![Shape::boxy(vec3(0.0, 0.3, 0.0), vec3(5.0, 0.6, 0.1)), Shape::boxy(vec3(0.0, 0.97, 0.0), vec3(5.0, 0.08, 0.14))], _ => vec![] }
}
pub fn register(reg: &mut MeshRegistry) {
    for p in PARTS.into_iter().chain(SIDES) { for f in 0..finishes(p) { let l: Vec<(MeshData, f32)> = [(0u8, 32.0f32), (1, 95.0), (2, 1600.0)].into_iter().filter_map(|(k, d)| mesh(p, k, f).map(|mut m| { super::style::strip_roles(&mut m); (m, d) })).collect(); reg.add_lods(&format!("kit/shophouse/{p}{}", ["", ".b", ".c", ".d"][f as usize % 4]), l, shapes(p, f)); } }
}
