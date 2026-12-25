//! Piece geometry: a paling wall, kiln blocks, hull plate (ART_BIBLE, build pieces). The Build* tiles are the drawing: every raised part sits exactly on
//! its painted counterpart (`BOARDS`, `RAILS`, `STRAKES`, ... mirror pal_textures/src/build.rs), so relief, colour and normal map agree. All detail stays
//! within the collider slab, openings get their own trim, and wall ends taper through the grid line so corners close and neighbours never share a surface.
//! Each face is a layer of parts on a closed core sheet, so a missing part shows the core and never a hole that bullets would not go through.
use crate::edit::plates;
use crate::plate::*;
use crate::*;
use pal_core::{material::M_OWNCOLOR, mesh::*};
use rayon::prelude::*;

/// Registers "build/{wood,brick,metal}/{wall,floor,ramp,pyramid}/{mask}" for every legal edit shape.
pub fn register(reg: &mut MeshRegistry) {
    let all: Vec<(PieceKind, Resource, u16)> = KINDS.iter().flat_map(|k| RES.iter().flat_map(move |r| legal_masks(*k).iter().map(move |m| (*k, *r, *m)))).collect();
    for k in KINDS { reg.add_lods(ghost_name(k), vec![(piece_mesh(k, Resource::Wood, 0, 2), 900.0)], piece_shapes(k, 0).to_vec()); }
    let built: Vec<_> = all.par_iter().map(|&(k, r, m)| ([0, 1, 2].map(|l| piece_mesh(k, r, m, l)), [1u8, 2].map(|w| [0, 1].map(|l| piece_mesh_worn(k, r, m, l, w))))).collect();
    for ((k, r, m), ([a, b, c], worn)) in all.into_iter().zip(built) { let sh = piece_shapes(k, m).to_vec();
        for (i, [w, far]) in worn.into_iter().enumerate() { reg.add_lods(&stage_name(k, r, m, i as u8 + 1), vec![(w, 30.0), (far, 85.0), (c.clone(), 900.0)], sh.clone()); }
        reg.add_lods(&mesh_name(k, r, m), vec![(a, 30.0), (b, 85.0), (c, 900.0)], sh); }
    register_legs(reg);
    // wood walls again with their rails capped at one end or both: which one is drawn depends on the neighbours (`mesh_of`)
    let (k, r) = (PieceKind::Wall, Resource::Wood); for &m in legal_masks(k) { for s in 0..STAGES as u8 { let Some(base) = reg.get(&stage_name(k, r, m, s)) else { continue }; let base = reg.asset(base).lods.clone();
        for e in 1..4u8 { let mut l = base.clone(); if let Some(q) = l.first_mut() { q.append(&end_caps(m, e, false)); } reg.add_lods(&end_name(m, s, e), l.into_iter().zip([30.0, 85.0, 900.0]).collect(), piece_shapes(k, m).to_vec()); } } }
}
/// What stands between a wall's foot and the ground, for each set of open bottom cells and stage of wear: the wall's own boards, courses and strakes
/// running on downward, without a second top edge. And the preview slabs that reach down with it.
fn register_legs(reg: &mut MeshRegistry) {
    let all: Vec<(Resource, u16, u8)> = RES.iter().flat_map(|r| (0..7u16).flat_map(move |open| (0..STAGES as u8).map(move |s| (*r, open, s)))).collect();
    let made: Vec<_> = all.par_iter().map(|&(r, open, s)| [0, 1, 2].map(|l| wall_mesh(r, ground::column_mask(open), l, s, true))).collect();
    for ((r, open, s), lods) in all.into_iter().zip(made) { let sh = ground::legs_shapes(open, 0.1); let far = [30.0, 85.0, 900.0];
        for e in 0..if r == Resource::Wood { 4 } else { 1u8 } { let mut l = lods.clone(); if e > 0 { l[0].append(&end_caps(ground::column_mask(open), e, true)); } reg.add_lods(&ground::legs_name(r, open, s, e), l.into_iter().zip(far).collect(), sh.clone()); } }
    let strip = piece_mesh(PieceKind::Wall, Resource::Wood, 0, 2).map(|v| v.pos = [ground::GUIDE_AT + v.pos[0] * 0.02, v.pos[1] * ground::GUIDE_LONG / GRID_H, v.pos[2] * 0.05]); reg.add_lods(ground::GUIDE_NAME, vec![(strip, 900.0)], vec![]);
    for n in 1..3u8 { let slab = piece_mesh(PieceKind::Wall, Resource::Wood, 0, 2).map(|v| if v.pos[1] < 0.01 { v.pos[1] = -GRID_H * n as f32 }); reg.add_lods(&ground::tall_ghost_name(n), vec![(slab, 900.0)], piece_shapes(PieceKind::Wall, 0).to_vec()); }
}
/// A wood wall with coral caps where its rails end: `ends` bit 0 = left, bit 1 = right as seen from outside.
pub fn wall_with_ends(mask: u16, worn: u8, ends: u8) -> MeshData { let mut m = piece_mesh_worn(PieceKind::Wall, Resource::Wood, mask, 0, worn); m.append(&end_caps(mask, ends, false)); m }
/// Just the caps: tin sleeves that slip over the rail ends.
fn end_caps(mask: u16, ends: u8, under: bool) -> MeshData { let mut out = MeshData::new(); let mut rng = math::Rng::new(5); for p in plates(PieceKind::Wall, mask) { let mut b = Dress { m: MeshData::new(), plate: &p, res: Resource::Wood, rng: &mut rng, wall: true, under, lod: 0, worn: 0, turn: 0, flip: false }; b.caps(ends); out.append(&b.finish()); } out.map(|v| v.col[3] = 236) }

/// One level of detail of a piece in its local frame. 0 = full, 1 = frames and panels, 2 = plain slab.
pub fn piece_mesh(kind: PieceKind, res: Resource, mask: u16, lod: u8) -> MeshData { piece_mesh_worn(kind, res, mask, lod, 0) }
/// `piece_mesh` at a stage of wear: 0 whole, 1 damaged, 2 battered. Level 1 shows it as flat patches, level 2 not at all.
pub fn piece_mesh_worn(kind: PieceKind, res: Resource, mask: u16, lod: u8, worn: u8) -> MeshData { dressed(kind, res, mask, lod, worn, false) }
/// A wall, or (`under`) the closed part below its foot.
pub fn wall_mesh(res: Resource, mask: u16, lod: u8, worn: u8, under: bool) -> MeshData { dressed(PieceKind::Wall, res, mask, lod, worn, under) }
fn dressed(kind: PieceKind, res: Resource, mask: u16, lod: u8, worn: u8, under: bool) -> MeshData {
    let mut out = MeshData::new(); let mut rng = math::Rng::new(kind as u64 * 7919 + res as u64 * 131 + mask as u64 * 17 + 3);
    for p in plates(kind, mask) { let mut b = Dress { m: MeshData::new(), plate: &p, res, rng: &mut rng, wall: p.part == Part::Wall, under, lod, worn: if lod < 2 { worn } else { 0 }, turn: turn(&p), flip: false }; b.build(); out.append(&b.finish()); }
    if kind == PieceKind::Pyramid && mask == 0 && lod < 2 { out.append(&finial(res)); }
    out = out.bake_ao(if lod == 0 { 40 } else { 16 }, 0.55, false);
    // vertex AO on long boards is sparse: keep it gentle, the renderer adds its own contact shading
    let (lo, hi) = out.bounds();
    out.map(|v| { let a = v.col[3] as f32 / 255.0; v.col[3] = (255.0 * (0.42 + 0.58 * a.sqrt())) as u8; if kind == PieceKind::Wall { let t = if under { 0.0 } else { (v.pos[1] - lo.y) / (hi.y - lo.y).max(0.1) }; let c = mul_rgb([v.col[0], v.col[1], v.col[2]], 0.9 + 0.12 * t); v.col[..3].copy_from_slice(&c) } })
}

/// Capping block over the pyramid's four hips.
fn finial(res: Resource) -> MeshData { let (mat, col) = match res { Resource::Wood => WOOD_BEAM, Resource::Brick => CAPSTONE, Resource::Metal => ZINC }; let k = PYRAMID_H / (GRID * 0.5); let r = 0.34; let y = PYRAMID_H + TOP + 0.045;
    let mut m = MeshData::new(); let c = [vec2(-r, -r), vec2(r, -r), vec2(r, r), vec2(-r, r)]; for i in 0..4 { let (a, b) = (c[i], c[(i + 1) % 4]); let v = |p: Vec2, s: f32, d: f32| vec3(p.x * s, y - k * r * s - d, p.y * s);
        for q in [[v(b, 1., 0.), v(a, 1., 0.), v(a, 0.25, 0.), v(b, 0.25, 0.)], [v(b, 1., 0.07), v(a, 1., 0.07), v(a, 1., 0.), v(b, 1., 0.)]] { let n = (q[1] - q[0]).cross(q[2] - q[0]); let o = m.verts.len() as u32; for p in q { m.verts.push(Vertex::new(p, n, vec2(p.x + p.z, -p.y))) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } }
    let h = y - k * r * 0.25; let o = m.verts.len() as u32; for p in c { m.verts.push(Vertex::new(vec3(p.x * 0.25, h, p.y * 0.25), Vec3::Y, p * 0.25)) } m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]); m.paint(mat, col) }

type Look = (Mat, [u8; 3]);
const WOOD: Look = (Mat::BuildWood, [250, 244, 236]);
const WOOD_BEAM: Look = (Mat::WoodRough, [168, 116, 76]);
const WOOD_TRIM: Look = (Mat::WoodRough, [150, 102, 66]);
const WOOD_DARK: Look = (Mat::WoodRough, [78, 54, 48]);
/// Where a board has just broken: pale, dry, never painted.
const WOOD_FRESH: Look = (Mat::WoodRough, [244, 206, 142]);
const CORAL: Look = (Mat::MetalPainted, [226, 96, 68]);
const BRICK: Look = (Mat::BuildBrick, [250, 246, 240]);
const CAPSTONE: Look = (Mat::Concrete, [255, 240, 206]);
const INNER_LEAF: Look = (Mat::BuildBrick, [128, 112, 106]);
/// Warmer than the paint: in shade the sky adds enough blue to turn teal into the blue we must not have.
const METAL: Look = (Mat::BuildMetal, [252, 250, 230]);
const TEAL: Look = (Mat::MetalPainted, [62, 113, 112]);
const ZINC: Look = (Mat::MetalPainted, [160, 174, 180]);
const FRAMES: Look = (Mat::MetalPainted, [92, 116, 122]);
/// Behind lost blocks: rubble fill, dark enough to read as depth from across a field.
const FILL: Look = (Mat::Concrete, [84, 60, 52]);
/// The bricks one layer in.
const INNER: Look = (BRICK.0, [96, 72, 66]);
/// Freshly broken clay and stone.
const RAW: Look = (Mat::Concrete, [214, 122, 88]);
const RAW_CREAM: Look = (Mat::Concrete, [232, 200, 158]);
const CRUMB: Look = (Mat::Concrete, [226, 206, 172]);
/// The inside of a torn plate, where there was never any paint.
const BARE: Look = (Mat::MetalBare, [226, 228, 222]);
const HOLD: Look = (Mat::MetalPainted, [44, 58, 66]);

// ---- the painted layouts, in metres from the tile's left edge / as v from its top (see pal_textures/src/build.rs) ----
const BOARDS: [f32; 10] = [0.50, 0.36, 0.64, 0.44, 0.56, 0.36, 0.64, 0.50, 0.56, 0.44];
/// (centre v, the two boards whose left edges carry a lashing)
const RAILS: [(f32, [usize; 2]); 2] = [(0.150, [3, 8]), (0.630, [2, 6])];
const RAIL_HALF: Vec2 = vec2(2.5, 0.132);
/// Enamelled tin caps on the outer rail ends.
const TIP: f32 = 0.24;
const STRAKES: [f32; 5] = [0.0, 0.27, 0.535, 0.8, 1.0];
const BUTTS: [[f32; 2]; 4] = [[0.36, 0.83], [0.14, 0.60], [0.40, 0.93], [0.22, 0.70]];
const RIB: [Vec2; 2] = [vec2(0.075, 0.742), vec2(0.925, 0.062)];
const RIB_HALF: f32 = 0.195;
const COURSE: f32 = 0.25;

/// Below its foot a wall goes on with the tile from this many metres below the tile's top.
const UNDER: f32 = GRID - GRID_H;
/// How far wall ends run past the grid line, and their relative thickness there.
const LAP: f32 = 0.085;
const LAP_TAPER: f32 = 0.74;

#[derive(Clone, Copy)]
enum Uv { /// the painted tile: one repeat across the piece, v = 0 at its top
    Piece, /// texture V runs along this direction
    Along(Vec2) }

/// Quarter turns from the tile's frame to plate space: boards run up ramps and roofs toward their high side.
fn turn(p: &Plate) -> u8 { match p.part { Part::Face(i) => i & 3, Part::FlightX => if p.frame.x_axis.y > 0.0 { 3 } else { 1 }, Part::FlightY if p.frame.y_axis.y < 0.0 => 2, _ => 0 } }
fn spin(p: Vec2, k: u8) -> Vec2 { match k & 3 { 0 => p, 1 => p.perp(), 2 => -p, _ => -p.perp() } }

struct Dress<'a> { m: MeshData, plate: &'a Plate, res: Resource, rng: &'a mut math::Rng, wall: bool, /// below a wall's foot: shows the painted tile from `UNDER` on, so without the top edge
    under: bool, lod: u8, worn: u8, turn: u8, /// laying out the back: tile x runs the other way, so painted numerals read right from there too
    flip: bool }

impl Dress<'_> {
    fn z1(&self) -> f32 { self.plate.z1 } fn z0(&self) -> f32 { self.plate.z0 }
    /// Depth of the closed core sheet below the face.
    fn core(&self) -> f32 { if self.wall && self.worn > 0 { return 0.088 } match self.res { Resource::Wood => 0.062, Resource::Brick => 0.066, Resource::Metal => 0.064 } }
    fn top(&self) -> f32 { if self.under { GRID_H + UNDER } else if self.wall { GRID_H } else { GRID * 0.5 } }
    /// Plate space -> tile metres (x from the left edge, y down from the top) and back.
    fn to_tile(&self, p: Vec2) -> Vec2 { let q = spin(p, 4 - self.turn); vec2(self.hand() * q.x + GRID * 0.5, self.top() - q.y) }
    fn of_tile(&self, q: Vec2) -> Vec2 { spin(vec2(self.hand() * (q.x - GRID * 0.5), self.top() - q.y), self.turn) }
    fn hand(&self) -> f32 { if self.flip { -1.0 } else { 1.0 } }
    fn uv(&self, p: Vec2, m: Mat, uv: Uv) -> Vec2 { let k = 1.0 / m.info().tile_m; match uv { Uv::Piece => self.to_tile(p) * k, Uv::Along(d) => vec2(d.perp().dot(p), d.dot(p)) * k } }
    /// Walls run slightly past their grid line.
    fn lap(&self, p: Vec2) -> Vec2 { if self.wall && self.lod < 2 && p.x.abs() > GRID * 0.5 - 0.005 { vec2(p.x.signum() * (GRID * 0.5 + LAP), p.y) } else { p } }
    /// Chamfered prism over a convex CCW polygon between two depths. `side(a, b)` chooses which edges get side walls.
    fn prism(&mut self, poly: &[Vec2], back: f32, front: f32, bevel: f32, faces: (bool, bool), side: impl Fn(Vec2, Vec2) -> bool, look: Look, uv: Uv) {
        let mut poly = poly.to_vec(); poly.dedup_by(|a, b| a.distance(*b) < 2e-3); if poly.len() > 2 && poly[0].distance(poly[poly.len() - 1]) < 2e-3 { poly.pop(); }
        let n = poly.len(); if n < 3 || area(&poly) < 1e-3 { return } let (mat, col) = look; let mut bevel = if self.lod == 0 { bevel } else { 0.0 }; let p: Vec<Vec2> = poly.iter().map(|q| self.lap(*q)).collect(); let mut inner = p.clone();
        // slivers cannot carry a full chamfer: shrink it until no edge turns inside out
        while bevel > 0.0 { inner = inset(&p, &vec![bevel; n]); if area(&inner) > 0.0 && (0..n).all(|i| (inner[(i + 1) % n] - inner[i]).dot(p[(i + 1) % n] - p[i]) > 0.0) { break } bevel = if bevel > 0.003 { bevel * 0.5 } else { inner = p.clone(); 0.0 } }
        let tuv: Vec<Vec2> = inner.iter().chain(&p).map(|q| self.uv(*q, mat, uv)).collect(); let k = 1.0 / mat.info().tile_m; let (a, b) = (if faces.0 { front - bevel } else { front }, if faces.1 { back + bevel } else { back });
        // painted tiles continue over the edge from the strip just inside it; along-grain materials keep their grain along the edge
        let sides: Vec<Option<[Vec2; 4]>> = (0..n).map(|i| { let j = (i + 1) % n; if a - b < 1e-4 || !side(poly[i], poly[j]) { return None } let d = p[j] - p[i]; let l = d.length(); let inw = d.normalize_or_zero().perp();
            let t = |s: f32, z: f32| match uv { Uv::Piece => self.uv(p[i] + d * s + inw * (0.012 + (front - z).min(z - back).abs()), mat, uv), Uv::Along(_) => vec2(z, s * l) * k }; Some([t(0.0, a), t(0.0, b), t(1.0, b), t(1.0, a)]) }).collect();
        let mut v = |q: Vec2, z: f32, nn: Vec3, t: Vec2| { let mut x = Vertex::new(q.extend(z), nn, t); x.mat = mat as u8; x.col = [col[0], col[1], col[2], 255]; self.m.verts.push(x); self.m.verts.len() as u32 - 1 }; let mut idx = vec![];
        for (on, z, s) in [(faces.0, front, 1.0f32), (faces.1, back, -1.0)] { if !on { continue } let nz = Vec3::Z * s; let cap: Vec<u32> = (0..n).map(|i| v(inner[i], z, nz, tuv[i])).collect();
            for i in 1..n - 1 { if s > 0.0 { idx.extend([cap[0], cap[i], cap[i + 1]]) } else { idx.extend([cap[0], cap[i + 1], cap[i]]) } }
            if bevel > 0.0 { for i in 0..n { let j = (i + 1) % n; let d = (p[j] - p[i]).normalize_or_zero(); let en = (vec2(d.y, -d.x).extend(0.0) + nz * 0.45).normalize_or(nz); let a = v(p[i], z - bevel * s, en, tuv[n + i]); let b = v(p[j], z - bevel * s, en, tuv[n + j]); if s > 0.0 { idx.extend([cap[i], a, b, cap[i], b, cap[j]]) } else { idx.extend([cap[i], b, a, cap[i], cap[j], b]) } } } }
        for (i, t) in sides.into_iter().enumerate() { let Some(t) = t else { continue }; let j = (i + 1) % n; let d = p[j] - p[i]; let en = vec3(d.y, -d.x, 0.0); let q = [v(p[i], a, en, t[0]), v(p[i], b, en, t[1]), v(p[j], b, en, t[2]), v(p[j], a, en, t[3])]; idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]) }
        self.m.idx.extend(idx);
    }
    /// One part of a face: from `base` below the surface up to `depth` below it (negative = proud).
    fn part(&mut self, poly: &[Vec2], front: bool, base: f32, depth: f32, bevel: f32, side: impl Fn(Vec2, Vec2) -> bool, look: Look, uv: Uv) { let (z0, z1) = (self.z0(), self.z1()); let b = bevel.min(base - depth); if front { self.prism(poly, z1 - base, z1 - depth, b, (true, false), side, look, uv) } else { self.prism(poly, z0 + depth, z0 + base, b, (false, true), side, look, uv) } }
    /// Does the piece end at this edge (rather than another part continuing there)?
    fn rim_edge(&self) -> impl Fn(Vec2, Vec2) -> bool + 'static { let r = self.plate.region.clone(); move |a, b| { let t = (b - a).normalize_or_zero(); !r.contains((a + b) * 0.5 + vec2(t.y, -t.x) * 0.03) } }

    // ---------------- trims and clear fields ----------------
    /// Width of the edging along a boundary edge: `grid` = on the 5 m outline, otherwise around an opening or along a hip.
    fn edging(&self, grid: bool) -> f32 { match (self.res, grid) { (Resource::Wood, true) => if self.wall { 0.0 } else { 0.1 }, (Resource::Wood, _) => 0.15, (Resource::Brick, true) => 0.0, (Resource::Brick, _) => 0.2, (Resource::Metal, true) => 0.07, _ => 0.12 } }
    fn on_grid(&self, a: Vec2, b: Vec2) -> bool { let h = GRID * 0.5; let on = |p: f32, q: f32, v: f32| (p - v).abs() < 0.01 && (q - v).abs() < 0.01; let (lo, hi) = if self.wall { (0.0, GRID_H) } else { (-h, h) }; on(a.x, b.x, -h) || on(a.x, b.x, h) || on(a.y, b.y, lo) || on(a.y, b.y, hi) }
    fn widths(&self, l: &[Vec2]) -> Vec<f32> { (0..l.len()).map(|i| self.edging(self.on_grid(l[i], l[(i + 1) % l.len()]))).collect() }
    /// Mitred edging pieces: (quad: outer edge first, on the grid outline?, outward normal).
    fn edgings(&self) -> Vec<(Vec<Vec2>, bool, Vec2)> { let mut out = vec![]; for l in self.plate.region.loops() { let w = self.widths(&l); let q = inset(&l, &w); for i in 0..l.len() { let j = (i + 1) % l.len(); if w[i] < 0.01 { continue } let d = (l[j] - l[i]).normalize_or_zero(); out.push((vec![l[i], l[j], q[j], q[i]], self.on_grid(l[i], l[j]), vec2(d.y, -d.x))) } } out }
    /// The parts of a tile-space rectangle that are clear of openings and edgings, in plate space. Long pieces run along the tile's x when `level`.
    fn clear(&self, lo: Vec2, hi: Vec2, level: bool) -> Vec<Vec<Vec2>> {
        let mut c = [vec2(lo.x, hi.y), hi, vec2(hi.x, lo.y), lo].map(|q| self.of_tile(q)); if self.flip { c.reverse() }
        let Region::Tiles { nx, ny, size, org, .. } = &self.plate.region else { let Region::Convex(p) = &self.plate.region else { return vec![] }; let q = clip_convex(&c, &inset(p, &self.widths(p))); return if q.len() > 2 && area(&q) > 0.003 { vec![q] } else { vec![] } };
        let (tw, ow) = (self.edging(false), self.edging(true)); let (a, b) = (c[0].min(c[2]), c[0].max(c[2])); let ax = if level { 1 } else { 0 }; let end = *org + *size * vec2(*nx as f32, *ny as f32);
        let ok = |p: Vec2| { if !self.plate.region.contains(p) || p.cmplt(*org + ow).any() || p.cmpgt(end - ow).any() { return false } (0..9).all(|i| { let q = p + vec2((i % 3 - 1) as f32, (i / 3 - 1) as f32) * (tw - 1e-3); q.cmplt(*org).any() || q.cmpgt(end).any() || self.plate.region.contains(q) }) };
        let lines = |k: usize, n: usize| { let mut l = vec![a[k], b[k]]; for i in 0..=n { let x = org[k] + size[k] * i as f32; for e in [x - tw, x + tw, x - ow, x + ow] { if e > a[k] + 1e-3 && e < b[k] - 1e-3 { l.push(e) } } } l.sort_by(f32::total_cmp); l.dedup_by(|a, b| (*a - *b).abs() < 1e-3); l };
        let n = [*nx, *ny]; let (ss, ts) = (lines(ax, n[ax]), lines(1 - ax, n[1 - ax])); let mk = |s: f32, t: f32| if level { vec2(t, s) } else { vec2(s, t) }; let mut out: Vec<(f32, f32, Vec<(f32, f32)>)> = vec![];
        for s in ss.windows(2) { let mut runs: Vec<(f32, f32)> = vec![]; for t in ts.windows(2) { if !ok(mk((s[0] + s[1]) * 0.5, (t[0] + t[1]) * 0.5)) { continue } match runs.last_mut() { Some(r) if (r.1 - t[0]).abs() < 1e-3 => r.1 = t[1], _ => runs.push((t[0], t[1])) } }
            match out.last_mut() { Some(o) if o.2 == runs && (o.1 - s[0]).abs() < 1e-3 => o.1 = s[1], _ => out.push((s[0], s[1], runs)) } }
        out.into_iter().flat_map(|(s0, s1, r)| r.into_iter().map(move |(t0, t1)| (s0, s1, t0, t1))).filter(|r| r.1 - r.0 > 0.02 && r.3 - r.2 > 0.05).map(|(s0, s1, t0, t1)| if level { vec![vec2(t0, s0), vec2(t1, s0), vec2(t1, s1), vec2(t0, s1)] } else { vec![vec2(s0, t0), vec2(s1, t0), vec2(s1, t1), vec2(s0, t1)] }).collect()
    }
    /// `clear` for something that only makes sense whole.
    fn whole(&self, lo: Vec2, hi: Vec2) -> Option<Vec<Vec2>> { let q = self.clear(lo, hi, true).into_iter().next()?; ((area(&q) - (hi - lo).element_product()).abs() < 1e-3).then_some(q) }
    /// Height of the painted tile that this plate can show.
    fn rows(&self) -> f32 { if self.wall && !self.under { GRID_H } else { GRID } }
    fn shade(&mut self, c: [u8; 3], lo: f32, hi: f32) -> [u8; 3] { let k = self.rng.range(lo, hi); let w = self.rng.range(-0.012, 0.012); [(c[0] as f32 * (k + w)).min(255.0) as u8, (c[1] as f32 * k).min(255.0) as u8, (c[2] as f32 * (k - w)).min(255.0) as u8] }
    fn flight(&self) -> bool { matches!(self.plate.part, Part::FlightX | Part::FlightY) }
    /// Wear must not depend on how many random numbers the whole piece used.
    /// The same for both stages: the second one breaks open further where the first one was hit.
    fn wear_rng(&self) -> math::Rng { math::Rng::new(self.res as u64 * 977 + self.plate.part.key() * 53 + 25) }

    /// Number of damaged spots for this plate: `full` on a whole piece, fewer on what an edit has left.
    fn wounds(&self, full: [usize; 3]) -> usize { let n = full[self.worn as usize]; let a: f32 = self.plate.region.convex_parts().iter().map(|p| area(p)).sum(); if n == 0 { 0 } else { ((n as f32 * a / 18.0).round() as usize).clamp(1, n) } }
    /// A place (tile metres) where there is something to break: edited pieces may have lost most of their area.
    fn spot(&self, r: &mut math::Rng) -> Vec2 { let mut q = vec2(GRID, self.rows()) * 0.5; for _ in 0..40 { q = vec2(r.range(0.25, GRID - 0.25), r.range(0.3, self.rows() - 0.3)); let e = 0.22; if [vec2(0.0, 0.0), vec2(e, 0.0), vec2(-e, 0.0), vec2(0.0, e), vec2(0.0, -e)].iter().all(|o| self.plate.region.contains(self.of_tile(q + *o))) { break } } q }

    // ---------------- construction ----------------
    fn build(&mut self) {
        let (look, edge, core) = match self.res { Resource::Wood => (WOOD, WOOD_BEAM, WOOD_DARK), Resource::Brick => (BRICK, BRICK, INNER_LEAF), Resource::Metal => (METAL, TEAL, HOLD) };
        if self.lod > 0 { let (z0, z1) = (self.z0() + 0.012, self.z1() - 0.012); for p in self.plate.region.convex_parts() { for back in [false, true] { self.flip = back && self.res == Resource::Metal; self.prism(&p, z0, z1, 0.0, (!back, back), |_, _| false, look, Uv::Piece) } } self.flip = false; for l in self.plate.region.loops() { self.rim(&l, z0, z1, edge, self.lod == 1) }
            if self.lod == 1 { self.frame(); if self.worn > 0 { self.scars() } } return }
        let c = self.core(); let (z0, z1) = (self.z0() + c, self.z1() - c); for p in self.plate.region.convex_parts() { self.prism(&p, z0, z1, 0.0, (true, true), |_, _| false, core, Uv::Piece) } for l in self.plate.region.loops() { self.rim(&l, z0, z1, edge, true) }
        match self.res { Resource::Wood => self.wood(), Resource::Brick => self.brick(), Resource::Metal => self.metal() } self.frame(); if !self.wall { self.joists() }
    }
    /// Side walls along the outline; `bare` = only where no edging covers them.
    fn rim(&mut self, l: &[Vec2], z0: f32, z1: f32, look: Look, bare: bool) { let uv = if look.0.info().flags & M_OWNCOLOR != 0 { Uv::Piece } else { Uv::Along(Vec2::Y) }; for i in 0..l.len() { let (a, b) = (l[i], l[(i + 1) % l.len()]); if bare && self.edging(self.on_grid(a, b)) > 0.01 { continue } let d = (b - a).normalize_or_zero(); let q = [a, b, b + d.perp() * 0.02, a + d.perp() * 0.02]; self.prism(&q, z0, z1, 0.0, (false, false), |s, e| s == a && e == b, look, uv) } }
    /// Mitred edging: beams, dressed stone or angle bar around openings, along hips and where the design has a frame.
    fn frame(&mut self) { let (z0, z1) = (self.z0(), self.z1()); let open = self.rim_edge(); let (grid, trim, bevel) = match self.res { Resource::Wood => (WOOD_BEAM, WOOD_TRIM, 0.018), Resource::Brick => (CAPSTONE, CAPSTONE, 0.024), Resource::Metal => (TEAL, ZINC, 0.014) };
        for (q, on, n) in self.edgings() { let l = if on { grid } else { trim }; let d = vec2(-n.y, n.x); let (a, b) = (q[0].dot(d), q[1].dot(d));
            // stone comes in blocks of about 0.8 m; timber and bar in one length
            let k = if self.lod == 0 && self.res == Resource::Brick { ((b - a) / 0.8).round().max(1.0) as usize } else { 1 };
            for i in 0..k { let (u0, u1) = (math::lerp(a, b, i as f32 / k as f32), math::lerp(a, b, (i + 1) as f32 / k as f32)); let mut s = q.clone(); if i > 0 { s = clip_half(&s, -d, -u0) } if i + 1 < k { s = clip_half(&s, d, u1) } let c = self.shade(l.1, 0.94, 1.04); self.prism(&s, z0, z1, bevel, (true, true), |a, b| (b - a).normalize_or_zero().dot(d).abs() > 0.99 || open(a, b), (l.0, c), Uv::Along(d)) }
            if self.lod > 0 || on { continue } let len = b - a; let w = self.edging(false);
            if self.res == Resource::Wood && self.wall && len > 1.2 && n.y.abs() > 0.9 { // coral tips on sills and lintels, like the rails
                for t in [a + w + 0.02, b - w - 0.15] { let m = |u: f32, o: f32| q[0] + d * (u - a) - n * o; let r = [m(t, 0.02), m(t + 0.13, 0.02), m(t + 0.13, w - 0.02), m(t, w - 0.02)]; for f in [true, false] { self.part(&r, f, 0.0, -0.003, 0.0, |_, _| false, CORAL, Uv::Along(d)) } } }
            if self.res == Resource::Metal { let k = (len / 0.55).round().max(1.0) as usize; for i in 0..k { let c = q[0] + d * (len * (i as f32 + 0.5) / k as f32) - n * w * 0.5; self.stud(c, true, 0.026, ZINC); if self.wall { self.stud(c, false, 0.026, ZINC) } } } } }
    /// Low domed stud on one side of the plate.
    fn stud(&mut self, c: Vec2, front: bool, r: f32, look: Look) { let (s, z) = if front { (1.0, self.z1()) } else { (-1.0, self.z0()) }; let o = self.m.verts.len() as u32; const N: u32 = 6; let k = 1.0 / look.0.info().tile_m;
        let mut v = |p: Vec3, n: Vec3| { let mut x = Vertex::new(p, n, p.truncate() * k); x.mat = look.0 as u8; x.col = [look.1[0], look.1[1], look.1[2], 255]; self.m.verts.push(x) };
        v(c.extend(z + s * r * 0.5), Vec3::Z * s); for i in 0..N { let a = i as f32 / N as f32 * std::f32::consts::TAU; let d = vec2(a.cos(), a.sin()); v((c + d * r).extend(z), (d.extend(0.0) + Vec3::Z * s * 0.5).normalize()) }
        for i in 0..N { let (a, b) = (o + 1 + i, o + 1 + (i + 1) % N); if front { self.m.idx.extend([o, a, b]) } else { self.m.idx.extend([o, b, a]) } } }

    /// Broken boards as (from, to, slant) in tile metres down from the top; which rail is snapped, and at which board.
    fn lost_boards(&self, left: &[f32; 10]) -> ([Option<(f32, f32, f32)>; 10], [bool; 2], [usize; 2], math::Rng) {
        let mut gone: [Option<(f32, f32, f32)>; 10] = [None; 10]; let mut r = self.wear_rng(); let at = [3 + r.below(4), 3 + r.below(4)]; let two = self.worn == 2;
        // the second stage makes the first one's gaps longer and adds its own; two hits on one board make one gap
        let mut hit = |i: usize, a: f32, b: f32, sl: f32| gone[i] = Some(match gone[i] { Some((c, d, t)) => (a.min(c), b.max(d), t), None => (a, b, sl) });
        // a rail snaps where its board went too (the painted rail on the board would hide the break)
        let snapped = [self.worn > 0, two]; for k in 0..2 { let y = RAILS[k].0 * GRID; let (a, b, sl) = (r.range(0.45, 0.8), r.range(0.5, 0.9), r.range(-0.3, 0.3)); if snapped[k] { hit(at[k], y - a, y + b, sl) } }
        for _ in 0..self.wounds([0, 3, 6]) { let q = self.spot(&mut r); let i = left.iter().rposition(|x| *x <= q.x).unwrap_or(0); let l = r.range(0.7, 1.5); let a = q.y - l * r.range(0.3, 0.7); let more = if two { l * 0.15 } else { 0.0 }; hit(i, a - more, a + l + more, r.range(-0.3, 0.3)) }
        (gone, snapped, at, r)
    }
    /// Splinters on the broken end of a board `q`, that is its edge on the line `n . p = at`: uneven, pointing along `dir`, up to `len` long and never outside `room`.
    #[allow(clippy::too_many_arguments)]
    fn splinters(&mut self, q: &[Vec2], (n, at): (Vec2, f32), dir: Vec2, len: f32, room: &[Vec2], base: f32, depth: (f32, f32), seed: u64) {
        let c = q.len(); let Some((a, b)) = (0..c).map(|i| (q[i], q[(i + 1) % c])).find(|(a, b)| [a, b].iter().all(|p| (p.dot(n) - at).abs() < 2e-3)) else { return }; if a.distance(b) < 0.1 || room.len() < 3 { return }
        let inside = |p: Vec2| { let s: Vec<f32> = (0..room.len()).map(|i| { let (u, v) = (room[i], room[(i + 1) % room.len()]); (v - u).perp_dot(p - u) }).collect(); s.iter().all(|x| *x > 1e-3) || s.iter().all(|x| *x < -1e-3) };
        let mut r = math::Rng::new(self.plate.part.key() * 131 + seed * 17 + 7); let whole = self.wall && self.plate.region.convex_parts().iter().map(|p| area(p)).sum::<f32>() > GRID * GRID_H - 0.5; let k = match (whole, a.distance(b) > 0.42) { (true, true) => 4, (false, false) => 2, _ => 3 }; let cuts: Vec<f32> = (0..=k).map(|i| if i == 0 || i == k { i as f32 / k as f32 } else { (i as f32 + r.range(-0.28, 0.28)) / k as f32 }).collect();
        for t in cuts.windows(2) { let (p, o) = (a.lerp(b, t[0]), a.lerp(b, t[1])); let (m, mut l) = (p.lerp(o, r.range(0.05, 0.95)), len * r.range(0.2, 1.0)); for _ in 0..4 { if !inside(m + dir * l) { l *= 0.6 } } let tip = m + dir * l; if !inside(tip) { continue }
            let back = dir * 0.02; for f in [true, false] { self.part(&[o - back, p - back, tip], f, base, if f { depth.0 } else { depth.1 } + 0.006, 0.0, |u, v| whole && (u.distance(tip) < 1e-4 || v.distance(tip) < 1e-4), WOOD_FRESH, Uv::Along(dir)) } }
    }
    fn board_edges() -> [f32; 10] { let mut x = 0.0; BOARDS.map(|w| { x += w; x - w }) }
    /// Salvaged boards of five widths with clipped tops, two rails with coral ends, rope lashings.
    fn wood(&mut self) {
        let h = self.rows(); let core = self.core(); let open = self.rim_edge(); let worn = self.worn > 0; let (up, right) = (spin(Vec2::Y, self.turn), spin(Vec2::X, self.turn)); let left = Self::board_edges();
        let (gone, snapped, at, mut r) = self.lost_boards(&left);
        for i in 0..10 { let (a, w) = (left[i], BOARDS[i]); let c = self.shade(WOOD.1, 0.93, 1.03); let d = self.rng.range(0.020, 0.032); let e = self.rng.range(0.020, 0.032);
            for p in self.clear(vec2(a, 0.0), vec2(a + w, h), false) { let nrm = (up + right).normalize(); let p = clip_half(&p, nrm, nrm.dot(self.of_tile(vec2(a + w * 0.69, 0.0)))); let mut parts = vec![p.clone()]; let mut broken = None;
                if let Some((g0, g1, sl)) = gone[i] { let side = |g: f32, s: f32| { let n = (up + right * s).normalize(); (n, n.dot(self.of_tile(vec2(a + w * 0.5, g)))) }; let (n0, d0) = side(g0, sl + 0.5); let (n1, d1) = side(g1, sl - 0.6); parts = vec![clip_half(&p, -n0, -d0), clip_half(&p, n1, d1)]; broken = Some(([(n0, d0, -up), (n1, d1, up)], ((g1 - g0) * 0.42).clamp(0.0, 0.55))) }
                for (j, q) in parts.into_iter().enumerate() { if q.len() < 3 { continue } if broken.is_some() { let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |s, v| (s.0.min(v.dot(up)), s.1.max(v.dot(up)))); if hi - lo < 0.32 { continue } } if let Some((ends, len)) = broken { let (n, at, dir) = ends[j]; self.splinters(&q, (n, at), dir, len, &p, core, (d, e), (i * 2 + j) as u64) } for f in [true, false] { self.part(&q, f, core, if f { d } else { e }, if f || self.wall { 0.013 } else { 0.0 }, |a, b| worn || (b - a).normalize_or_zero().dot(up).abs() < 0.99 || open(a, b), (WOOD.0, c), Uv::Piece) } } } }
        for (k, (v, lash)) in RAILS.iter().enumerate() { let y = v * GRID; let (lo, hi) = (vec2(GRID * 0.5 - RAIL_HALF.x, y - RAIL_HALF.y), vec2(GRID * 0.5 + RAIL_HALF.x, y + RAIL_HALF.y)); let snap = snapped[k].then_some(at[k]);
            let spans = match snap { Some(i) => vec![(lo.x, left[i] + 0.07), (left[i] + BOARDS[i] - 0.05, hi.x)], None => vec![(lo.x, hi.x)] };
            for (x0, x1) in spans { for q in self.clear(vec2(x0, lo.y), vec2(x1, hi.y), true) { if let (Some(_), true) = (snap, self.wall) { let first = x0 == lo.x; let end = if first { x1 } else { x0 }; let dir = right * self.hand() * if first { 1.0 } else { -1.0 }; let at = right.dot(self.of_tile(vec2(end, y)));
                for room in self.clear(vec2(end - 0.3, lo.y), vec2(end + 0.3, hi.y), true) { self.splinters(&q, (right, at), dir, 0.22, &room, core, (-0.006, -0.006), 40 + k as u64 * 2 + first as u64) } }
                for f in [true, false] { if self.wall || f { self.part(&q, f, core, if self.wall { -0.006 } else { 0.006 }, 0.014, |a, b| worn || (b - a).normalize_or_zero().dot(up).abs() < 0.99 || open(a, b), WOOD, Uv::Piece) } } } }
            for g in lash { let x = left[*g]; if snap.is_some_and(|i| i == *g || i + 1 == *g) { continue } if let Some(q) = self.whole(vec2(x - 0.074, y - 0.158), vec2(x + 0.074, y + 0.158)) { for f in [true, false] { if self.wall || f { self.part(&q, f, if self.wall { 0.0 } else { 0.02 }, if self.wall { -0.022 } else { -0.002 }, 0.022, |_, _| false, WOOD, Uv::Piece) } } } } }
        // ramps: more cleats in the rhythm of the two painted rails
        if self.flight() { for i in 0..9 { let v = 0.03 + 0.12 * i as f32; if i == 1 || i == 5 || (self.worn > 0 && r.chance(0.3 * self.worn as f32)) { continue } for q in self.clear(vec2(0.0, v * GRID - 0.045), vec2(GRID, v * GRID + 0.045), true) { let c = self.shade(WOOD_TRIM.1, 0.92, 1.05); self.part(&q, true, core, 0.004, 0.014, |_, _| true, (WOOD_TRIM.0, c), Uv::Along(right)) } } }
    }
    fn caps(&mut self, ends: u8) { let core = self.core(); let open = self.rim_edge(); for (v, _) in RAILS { for side in [0usize, 1] { if ends >> side & 1 == 0 { continue } let (x, y, r) = (if side == 0 { 0.0 } else { GRID - TIP }, v * GRID, RAIL_HALF.y + 0.013);
        for q in self.clear(vec2(x, y - r), vec2(x + TIP, y + r), true) { for f in [true, false] { self.part(&q, f, core, -0.013, 0.012, |a, b| (b - a).x.abs() > 0.05 || open(a, b), CORAL, Uv::Along(Vec2::X)) } } } } }
    /// Half-metre blocks in thick mortar, a fifth of them standing proud, long and short quoins, coping slabs.
    fn brick(&mut self) {
        if self.worn > 0 { return self.brick_worn() }
        let h = self.rows(); let core = self.core(); let rows = (h / COURSE) as usize; const BASE: f32 = 0.026; let open = self.rim_edge(); let faces = [true, false];
        let block = |row: usize, i: i32| (i as f32 + if row & 1 == 1 { 0.5 } else { 0.0 }) * 0.5;
        for f in faces { for q in self.clear(Vec2::ZERO, vec2(GRID, h), true) { self.part(&q, f, core, BASE, 0.0, &open, BRICK, Uv::Piece) } }
        // proud blocks, the same on both faces (they go right through)
        let p = if self.wall { 0.20 } else { 0.08 }; for row in usize::from(self.wall)..rows { for i in 0..10 { let x = block(row, i); if x < 0.55 || x + 0.5 > GRID - 0.55 || !self.rng.chance(p) { continue } let y = row as f32 * COURSE; let d = self.rng.range(0.004, 0.012); if let Some(q) = self.whole(vec2(x + 0.034, y + 0.032), vec2(x + 0.466, y + COURSE - 0.032)) { for f in faces { if self.wall || f { self.part(&q, f, BASE, d, 0.02, |_, _| false, BRICK, Uv::Piece) } } } } }
        if self.wall || matches!(self.plate.part, Part::Floor | Part::Landing) { for two in 0..(h * 2.0) as usize { let y = (two as f32 * 0.5).max(if self.wall { COURSE } else { 0.0 }); let y1 = (two + 1) as f32 * 0.5; let w = if two & 1 == 0 { 0.5 } else { 0.25 }; for x in [0.0, GRID - w] {
            for q in self.clear(vec2(x, y), vec2(x + w, y1), true) { for f in faces { if self.wall || f { self.part(&q, f, BASE, 0.004, 0.02, &open, BRICK, Uv::Piece) } } } } } }
        if self.wall { for i in 0..5 { for q in self.clear(vec2(i as f32, 0.0), vec2(i as f32 + 1.0, COURSE), true) { for f in faces { self.part(&q, f, BASE, 0.0, 0.022, &open, BRICK, Uv::Piece) } } } }
        // ramps: a cream nosing on every second course
        if self.flight() { for i in 1..10 { let y = i as f32 * 0.5; for q in self.clear(vec2(0.3, y - 0.06), vec2(GRID - 0.3, y + 0.06), true) { let c = self.shade(CAPSTONE.1, 0.94, 1.03); self.part(&q, true, BASE, 0.004, 0.018, |_, _| true, (CAPSTONE.0, c), Uv::Along(spin(Vec2::X, self.turn))) } } }
    }
    /// Where blocks have been knocked out: hits as (centre, radius) in tile metres, the same seen from both sides.
    fn hits(&self) -> (Vec<(Vec2, f32)>, math::Rng) { let mut r = self.wear_rng(); let v = (0..self.wounds([0, 2, 4])).map(|_| (self.spot(&mut r), r.range(0.34, 0.5) + 0.12 * self.worn as f32)).collect(); (v, r) }
    /// Left edge of a block, and whether it is gone.
    fn block_x(row: i32, i: i32) -> f32 { (i as f32 + if row & 1 == 1 { 0.5 } else { 0.0 }) * 0.5 }
    fn lost(hits: &[(Vec2, f32)], row: i32, i: i32) -> bool { hits.iter().any(|(c, s)| c.distance(vec2(Self::block_x(row, i) + 0.25, (row as f32 + 0.5) * COURSE)) < *s) }
    /// The damaged wall: untouched courses stay one sheet, the blocks round a hole stand alone and many of them are snapped, rubble lies on the ledges.
    fn brick_worn(&mut self) {
        let h = self.rows(); let core = self.core(); let rows = (h / COURSE) as i32; const BASE: f32 = 0.026; let open = self.rim_edge(); let (hits, mut r) = self.hits(); let gap = vec2(0.034, 0.032);
        let lost = |row: i32, i: i32| (0..rows).contains(&row) && Self::lost(&hits, row, i);
        // a block is on the rim if one of its six neighbours is gone; quoins, coping and cut blocks stay with the sheet
        let near = |row: i32, i: i32| { let o = if row & 1 == 1 { 0 } else { -1 }; [(row, i - 1), (row, i + 1), (row - 1, i + o), (row - 1, i + o + 1), (row + 1, i + o), (row + 1, i + o + 1)].into_iter().find(|(a, b)| lost(*a, *b)) };
        let mut rim: Vec<(i32, i32, Vec<Vec2>)> = vec![]; for row in i32::from(self.wall)..rows { for i in 0..10 { let x = Self::block_x(row, i); if lost(row, i) || !(0.45..=GRID - 0.95).contains(&x) || near(row, i).is_none() { continue }
            let lo = vec2(x, row as f32 * COURSE); if self.whole(lo, lo + vec2(0.5, COURSE)).is_none() { continue } if let Some(q) = self.whole(lo + gap, lo + vec2(0.5, COURSE) - gap) { rim.push((row, i, q)) } } }
        let single = |row: i32, i: i32| lost(row, i) || rim.iter().any(|b| b.0 == row && b.1 == i);
        for f in [true, false] { let mut row = 0; while row < rows { let y0 = row as f32 * COURSE; let n = (row..rows).take_while(|k| (-1..10).all(|i| !single(*k, i))).count() as i32;
            if n > 0 { row += n; for q in self.clear(vec2(0.0, y0), vec2(GRID, row as f32 * COURSE), true) { self.part(&q, f, core, BASE, 0.0, |_, _| true, BRICK, Uv::Piece) } continue }
            let mut x = 0.0; for i in -1..11 { let (a, b) = (Self::block_x(row, i).max(0.0), (Self::block_x(row, i) + 0.5).min(GRID)); let hole = b > a && single(row, i); if hole || i == 10 { let e = if hole { a } else { GRID }; if e > x + 0.01 { for q in self.clear(vec2(x, y0), vec2(e, y0 + COURSE), true) { self.part(&q, f, core, BASE, 0.0, |_, _| true, BRICK, Uv::Piece) } } x = b } }
            row += 1 } }
        // the inner layer of the wall, in the shade behind everything that is gone or stands alone
        for row in 0..rows { let mut i = -1; while i < 10 { if !single(row, i) { i += 1; continue } let from = i; while i < 10 && single(row, i) { i += 1 }
            for q in self.clear(vec2(Self::block_x(row, from).max(0.0), row as f32 * COURSE), vec2((Self::block_x(row, i - 1) + 0.5).min(GRID), (row + 1) as f32 * COURSE), true) { for f in [true, false] { self.part(&q, f, core, core - 0.003, 0.0, |_, _| false, INNER, Uv::Piece) } } } }
        for (row, i, q) in &rim { let Some((a, b)) = near(*row, *i) else { continue }; let c = q.iter().sum::<Vec2>() / q.len() as f32; let mut p = q.clone(); let snapped = r.chance(0.55);
            if snapped { let t = self.of_tile(vec2(Self::block_x(a, b) + 0.25, (a as f32 + 0.5) * COURSE)); let n = (t - c).normalize_or(Vec2::X); let m = Vec2::from_angle(if r.chance(0.5) { 0.8 } else { -0.8 }).rotate(n); let reach = n.x.abs() * 0.21 + n.y.abs() * 0.09; p = clip_half(&p, n, n.dot(c) + reach * r.range(-0.35, 0.45)); p = clip_half(&p, m, m.dot(c) + reach * r.range(0.1, 0.5)); }
            if p.len() < 3 || area(&p) < 0.012 { continue } let d = r.range(-0.006, 0.014); let raw = if snapped { RAW } else { (RAW.0, mul_rgb(RAW.1, 0.8)) }; for f in [true, false] { if self.wall || f { self.block(&p, f, core, d.max(if self.wall { -0.006 } else { 0.004 }), if snapped { 0.02 } else { 0.012 }, BRICK, Uv::Piece, raw) } } }
        // rubble on the ledges: a few loose bricks, crumbs of mortar beside them
        let mut ledges: Vec<(f32, f32)> = vec![]; for i in 0..10 { if lost(rows - 1, i) { ledges.push((Self::block_x(rows - 1, i) + 0.25, h)) } } for row in 0..rows - 1 { for i in 0..10 { let o = if row & 1 == 1 { 0 } else { -1 }; if lost(row, i) && !lost(row + 1, i + o) && !lost(row + 1, i + o + 1) { ledges.push((Self::block_x(row, i) + 0.25, (row + 1) as f32 * COURSE + gap.y)) } } }
        if self.wall { for f in [true, false] { let mut left = if self.worn == 2 { 4 } else { 2 }; for (x, y) in &ledges {
            if left > 0 && r.chance(0.6) { let (w, t) = (if r.chance(0.5) { 0.36 } else { 0.22 }, 0.165); let a: f32 = r.range(0.12, 0.5) * if r.chance(0.5) { 1.0 } else { -1.0 }; let c = vec2(x + r.range(-0.06, 0.06), y - (w * 0.5 * a.sin().abs() + t * 0.5 * a.cos())); let look = if r.chance(0.3) { RAW_CREAM } else { RAW }; if self.lump(c, vec2(w, t) * 0.5, a, f, core, r.range(-0.02, 0.006), 0.012, look) { left -= 1 } }
            for _ in 0..self.worn { if r.chance(0.6) { let e = r.range(0.02, 0.042); self.lump(vec2(x + r.range(-0.22, 0.22), y - e * 0.8), vec2(e * 1.4, e), r.range(-0.6, 0.6), f, core, r.range(0.0, 0.03), e * 0.5, CRUMB); } } } } }
        for two in 0..(h * 2.0) as usize { if !(self.wall || matches!(self.plate.part, Part::Floor | Part::Landing)) { break } let y = (two as f32 * 0.5).max(if self.wall { COURSE } else { 0.0 }); let y1 = (two + 1) as f32 * 0.5; let w = if two & 1 == 0 { 0.5 } else { 0.25 };
            for x in [0.0, GRID - w] { if hits.iter().any(|(c, s)| c.distance(vec2(x + w * 0.5, (y + y1) * 0.5)) < s + 0.1) { continue } for q in self.clear(vec2(x, y), vec2(x + w, y1), true) { for f in [true, false] { if self.wall || f { self.part(&q, f, BASE, 0.004, 0.02, &open, BRICK, Uv::Piece) } } } } }
        if self.wall { for i in 0..5 { if r.chance(0.25 * self.worn as f32) { continue } for q in self.clear(vec2(i as f32, 0.0), vec2(i as f32 + 1.0, COURSE), true) { for f in [true, false] { self.part(&q, f, BASE, 0.0, 0.022, &open, BRICK, Uv::Piece) } } } }
        if self.flight() { for i in 1..10 { if r.chance(0.25 * self.worn as f32) { continue } let y = i as f32 * 0.5; for q in self.clear(vec2(0.3, y - 0.06), vec2(GRID - 0.3, y + 0.06), true) { let c = self.shade(CAPSTONE.1, 0.94, 1.03); self.part(&q, true, BASE, 0.004, 0.018, |_, _| true, (CAPSTONE.0, c), Uv::Along(spin(Vec2::X, self.turn))) } } }
    }
    /// A turned block at a place in tile metres; false if it would leave the piece.
    fn lump(&mut self, c: Vec2, half: Vec2, a: f32, f: bool, base: f32, depth: f32, lean: f32, look: Look) -> bool { let u = Vec2::from_angle(a); let mut q: Vec<Vec2> = [vec2(-1.0, 1.0), vec2(1.0, 1.0), vec2(1.0, -1.0), vec2(-1.0, -1.0)].iter().map(|s| self.of_tile(c + u.rotate(*s * half))).collect(); if self.flip { q.reverse() }
        if !q.iter().all(|p| self.plate.region.contains(*p)) { return false } self.block(&q, f, base, depth, lean, look, Uv::Along(Vec2::X), (look.0, mul_rgb(look.1, 0.82))); true }
    /// Convex block with sloping flanks of their own colour: 10 triangles for a brick, where a chamfered prism takes 18.
    fn block(&mut self, poly: &[Vec2], f: bool, base: f32, depth: f32, lean: f32, face: Look, uv: Uv, flank: Look) {
        let mut p = poly.to_vec(); p.dedup_by(|a, b| a.distance(*b) < 4e-3); let n = p.len(); if n < 3 || area(&p) < 1e-4 { return } let mut lean = lean; let mut top; loop { top = inset(&p, &vec![lean; n]); if area(&top) > 0.0 && (0..n).all(|i| (top[(i + 1) % n] - top[i]).dot(p[(i + 1) % n] - p[i]) > 0.0) { break } lean *= 0.5; if lean < 1e-3 { top = p.clone(); break } }
        let (zt, zb, s) = if f { (self.z1() - depth, self.z1() - base, 1.0) } else { (self.z0() + depth, self.z0() + base, -1.0) }; let slope = lean / (base - depth).max(1e-3);
        let t: Vec<[f32; 2]> = top.iter().map(|q| self.uv(*q, face.0, uv).into()).collect(); let cap: Vec<Vec3> = top.iter().map(|q| q.extend(zt)).collect(); self.facet(&cap, Vec3::Z * s, face, &t);
        let k = 1.0 / flank.0.info().tile_m; for i in 0..n { let j = (i + 1) % n; let d = (p[j] - p[i]).normalize_or_zero(); let l = p[i].distance(p[j]); let nn = vec3(d.y, -d.x, s * slope).normalize_or(Vec3::Z); let w = (zt - zb).abs(); self.facet(&[top[i].extend(zt), p[i].extend(zb), p[j].extend(zb), top[j].extend(zt)], nn, flank, &[[0.0, 0.0], [w * k, 0.0], [w * k, l * k], [0.0, l * k]]) }
    }
    /// Flat convex facet turned toward `n`.
    fn facet(&mut self, p: &[Vec3], n: Vec3, look: Look, uv: &[[f32; 2]]) { if p.len() < 3 { return } let o = self.m.verts.len() as u32; let c = (1..p.len() - 1).map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0])).sum::<Vec3>(); if c.length() < 1e-6 { return } let ccw = c.dot(n) > 0.0; let g = c.normalize() * if ccw { 1.0 } else { -1.0 };
        for (q, t) in p.iter().zip(uv) { let mut x = Vertex::new(*q, g, Vec2::from(*t)); x.mat = look.0 as u8; x.col = [look.1[0], look.1[1], look.1[2], 255]; self.m.verts.push(x) } for i in 1..p.len() as u32 - 1 { if ccw { self.m.idx.extend([o, o + i, o + i + 1]) } else { self.m.idx.extend([o, o + i + 1, o + i]) } } }

    /// Damage in the middle distance: the same shapes as up close, flat on the face.
    fn scars(&mut self) { let dark = |s: &mut Self, q: &[Vec2], f: bool, c: Look| s.part(q, f, 0.012, 0.004, 0.0, |_, _| false, c, Uv::Along(Vec2::Y)); let h = self.rows();
        match self.res {
            Resource::Wood => { let left = Self::board_edges(); let (gone, ..) = self.lost_boards(&left); let (up, right) = (spin(Vec2::Y, self.turn), spin(Vec2::X, self.turn)); for (i, g) in gone.iter().enumerate() { let Some((g0, g1, sl)) = *g else { continue };
                for p in self.clear(vec2(left[i], 0.0), vec2(left[i] + BOARDS[i], h), false) { let side = |g: f32, s: f32| { let n = (up + right * s).normalize(); (n, n.dot(self.of_tile(vec2(left[i] + BOARDS[i] * 0.5, g)))) }; let ((n0, d0), (n1, d1)) = (side(g0, sl + 0.5), side(g1, sl - 0.6)); let q = clip_half(&clip_half(&p, n0, d0), -n1, -d1); if q.len() > 2 { for f in [true, false] { dark(self, &q, f, WOOD_DARK) } } } } }
            Resource::Brick => { let (mut hits, _) = self.hits(); for q in &mut hits { q.1 += 0.13 } /* as wide as the dark gaps between the rim blocks */ for row in 0..(h / COURSE) as i32 { let mut i = -1; while i < 10 { if !Self::lost(&hits, row, i) { i += 1; continue } let from = i; while i < 10 && Self::lost(&hits, row, i) { i += 1 }
                for q in self.clear(vec2(Self::block_x(row, from).max(0.0), row as f32 * COURSE), vec2((Self::block_x(row, i - 1) + 0.5).min(GRID), (row + 1) as f32 * COURSE), true) { for f in [true, false] { dark(self, &q, f, FILL) } } } } }
            Resource::Metal => { for f in [true, false] { self.flip = !f; let (off, torn, _) = self.tears(); for (s, i) in off { for q in self.strake(s, i) { dark(self, &q, f, HOLD) } }
                for (s, i) in torn { for q in self.strake(s, i) { let (n, d, deep) = self.tear(&q, i); let gap = clip_half(&q, -n, -d); if gap.len() > 2 { dark(self, &gap, f, HOLD) } let lip = clip_half(&clip_half(&q, n, d), -n, deep.min(0.36) * 0.5 - d); if lip.len() > 2 && self.wall { dark(self, &lip, f, BARE) } } } } self.flip = false }
        } }
    /// Lapped strakes: each plate leans out over the one below, one pressed rib across.
    fn metal(&mut self) {
        let h = self.rows(); let core = self.core(); let open = self.rim_edge(); let shown = STRAKES.windows(2).filter(|s| s[0] * GRID < h - 0.01).count(); let k = self.turn;
        // the frames behind the plating
        if self.worn > 0 && !matches!(self.plate.part, Part::Face(_) | Part::Leaf(_)) { for i in 0..5 { let x = 0.5 + i as f32; for q in self.clear(vec2(x - 0.06, 0.0), vec2(x + 0.06, h), false) { for f in [true, false] { if !self.wall && !f { continue } self.part(&q, f, core, 0.052, 0.01, |a, b| a.distance(b) > 0.2, FRAMES, Uv::Along(spin(Vec2::Y, k))) } } } }
        // each side is laid out for whoever looks at it, so front and back never share a strake
        for f in [true, false] { self.flip = !f; let (off, torn, mut r) = self.tears();
        let tuck = 0.6f32.min(0.026 / (core - 0.012).max(0.01));
        for s in 0..shown { let (y0, y1) = (STRAKES[s] * GRID, (STRAKES[s + 1] * GRID).min(h)); let cuts = if self.worn > 0 { vec![0.0, BUTTS[s][0], BUTTS[s][1], 1.0] } else { vec![0.0, 1.0] };
            for (i, c) in cuts.windows(2).enumerate() { if off.contains(&(s, i)) { continue } for q in self.clear(vec2(c[0] * GRID, y0), vec2(c[1] * GRID, y1), true) {
                let q = if torn.contains(&(s, i)) { let (n, d, _) = self.tear(&q, i); clip_half(&q, n, d) } else { q };
                { let from = self.m.verts.len(); let all = self.worn > 0; self.part(&q, f, core, 0.012, 0.008, |a, b| all || open(a, b) || spin((b - a).normalize_or_zero(), 4 - k).x > 0.9, METAL, Uv::Piece);
                    // lean: the foot of the strake stands proud, its head tucks under the next
                    let base = if f { self.z1() - core } else { self.z0() + core }; let mut m = std::mem::take(&mut self.m); for v in &mut m.verts[from..] { let y = self.to_tile(vec2(v.pos[0], v.pos[1])).y; v.pos[2] = base + (v.pos[2] - base) * (1.0 - tuck * ((y1 - y) / (y1 - y0)).clamp(0.0, 1.0)) } self.m = m } } } }
        if f && self.flight() { for i in 1..10 { let y = i as f32 * 0.5; for q in self.clear(vec2(0.45, y - 0.04), vec2(GRID - 0.45, y + 0.04), true) { let c = self.shade(ZINC.1, 0.92, 1.04); self.part(&q, true, core, 0.003, 0.014, |_, _| true, (ZINC.0, c), Uv::Along(spin(Vec2::X, k))) } } } if self.flight() || !(self.wall || f) { if self.worn > 0 { self.rips(f, &off, &torn, &mut r) } continue }
        let (a, b) = (RIB[0] * GRID, RIB[1] * GRID); let d = (b - a).normalize(); let (w, e) = (d.perp() * RIB_HALF, d * RIB_HALF * 0.6); let mut q: Vec<Vec2> = [a + e + w, b + e + w, b - e - w, a - e - w].iter().map(|p| self.of_tile(*p)).collect(); if self.flip { q.reverse() } let dp = (q[1] - q[0]).normalize();
        let field = match &self.plate.region { Region::Convex(p) => inset(p, &self.widths(p)), reg => { let Some((lo, hi)) = reg.biggest_rect() else { if self.worn > 0 { self.rips(f, &off, &torn, &mut r) } continue }; let l = vec![lo, vec2(hi.x, lo.y), hi, vec2(lo.x, hi.y)]; inset(&l, &self.widths(&l)) } };
        let p = clip_convex(&q, &field); let parts = if self.worn == 2 && p.len() > 2 { let m = dp.dot(q.iter().sum::<Vec2>() * 0.25) + r.range(-0.8, 0.8); vec![clip_half(&p, dp, m - 0.25), clip_half(&p, -dp, -m - 0.2)] } else { vec![p] };
        for p in parts { if p.len() < 3 || area(&p) < 0.25 { continue } self.part(&p, f, core, if self.wall { -0.012 } else { 0.002 }, 0.022, |_, _| true, METAL, Uv::Piece) }
        if self.worn > 0 { self.rips(f, &off, &torn, &mut r) }
        }
        self.flip = false;
    }
    /// Plates as (strake, segment between butts): torn off altogether, and with a corner ripped open. For the side now being laid out.
    fn tears(&self) -> (Vec<(usize, usize)>, Vec<(usize, usize)>, math::Rng) { let shown = STRAKES.windows(2).filter(|s| s[0] * GRID < self.rows() - 0.01).count(); let mut r = self.wear_rng(); let (mut off, mut torn) = (vec![], vec![]);
        for i in 0..self.wounds([0, 2, 5]) { let q = self.spot(&mut r) / GRID; let s = STRAKES[1..shown].iter().filter(|v| **v < q.y).count(); let t = (s, BUTTS[s].iter().filter(|u| **u < q.x).count()); let l: &mut Vec<_> = if i > 2 || (self.worn == 2 && i == 0) { &mut off } else { &mut torn }; if !l.contains(&t) { l.push(t) } } torn.retain(|t| !off.contains(t)); (off, torn, r) }
    /// What is left of a plate after edits, in plate space.
    fn strake(&self, s: usize, i: usize) -> Vec<Vec<Vec2>> { let c = [0.0, BUTTS[s][0], BUTTS[s][1], 1.0]; self.clear(vec2(c[i] * GRID, STRAKES[s] * GRID), vec2(c[i + 1] * GRID, (STRAKES[s + 1] * GRID).min(self.rows())), true) }
    /// The line a corner tears along: the plate stays where n.p <= d; the last number is how deep the torn corner is.
    fn tear(&self, q: &[Vec2], i: usize) -> (Vec2, f32, f32) { let n = spin(vec2(self.hand() * if i & 1 == 0 { -0.8 } else { 0.8 }, -0.6).normalize(), self.turn); let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(n.dot(*p)), a.1.max(n.dot(*p)))); let deep = (hi - lo) * 0.36; (n, hi - deep, deep) }
    /// Torn edges: corners folded back over the plate with their bare side out, teeth along the rips, one rivet strip hanging by its last rivet.
    fn rips(&mut self, f: bool, off: &[(usize, usize)], torn: &[(usize, usize)], r: &mut math::Rng) {
        if !self.wall && !f { return } let mut strip = self.wall;
        for (s, i) in torn { for q in self.strake(*s, *i) { let (n, d, deep) = self.tear(&q, *i); let cut = clip_half(&q, n, d); let on: Vec<Vec2> = cut.iter().copied().filter(|p| (n.dot(*p) - d).abs() < 1e-3).collect(); let [a, b] = on[..] else { continue }; if a.distance(b) < 0.25 { continue }
            self.teeth(a, b, n, f, r); if self.wall { self.fold(a.lerp(b, 0.12), a.lerp(b, r.range(0.78, 0.9)), n, deep.min(0.36), f, r) } } }
        for (s, i) in off { let c = [0.0, BUTTS[*s][0], BUTTS[*s][1], 1.0]; let (y0, y1) = (STRAKES[*s] * GRID, (STRAKES[*s + 1] * GRID).min(self.rows())); let mut folded = false;
            // the neighbours in the same strake keep a ragged edge
            for (x, side, next) in [(c[*i] * GRID, 1.0f32, i.wrapping_sub(1)), (c[*i + 1] * GRID, -1.0, *i + 1)] { if next > 2 || off.contains(&(*s, next)) { continue } let (a, b) = (self.of_tile(vec2(x, y0 + 0.08)), self.of_tile(vec2(x, y1 - 0.08))); let n = (self.of_tile(vec2(x + side, y0)) - self.of_tile(vec2(x, y0))).normalize_or_zero();
                if ![a, b, a.lerp(b, 0.5)].iter().all(|p| self.plate.region.contains(*p - n * 0.2) && self.plate.region.contains(*p + n * 0.2)) { continue }
                self.teeth(a, b, n, f, r); if self.wall && !folded { let (u, v) = (r.range(0.05, 0.25), r.range(0.7, 0.95)); self.fold(a.lerp(b, u), a.lerp(b, v), n, 0.36, f, r); folded = true } }
            // only where the plate above is whole: it hangs from that lap
            let held = |u: f32| *s > 0 && !off.iter().chain(torn).any(|t| t.0 + 1 == *s && t.1 == BUTTS[*s - 1].iter().filter(|b| **b < u).count()); let u0 = r.range(0.35, 0.65);
            if let Some(u) = [u0, 0.25, 0.75, 0.5].into_iter().map(|k| math::lerp(c[*i], c[*i + 1], k)).find(|u| strip && held(*u)) { let x = u * GRID; let l = r.range(0.62, 0.85); let a = r.range(0.2, 0.42) * if r.chance(0.5) { 1.0 } else { -1.0 }; let t = Vec2::from_angle(a).rotate(Vec2::Y); let top = vec2(x, y0 - 0.09);
                if self.lump(top + t * l * 0.5, vec2(l * 0.5, 0.055), a + std::f32::consts::FRAC_PI_2, f, 0.022, -0.012, 0.006, TEAL) { strip = false; for u in [0.05f32, 0.35, 0.65, 0.92] { let p = self.of_tile(top + t * l * u); let from = self.m.verts.len(); self.stud(p, f, 0.026, BARE); for v in &mut self.m.verts[from..] { v.pos[2] += if f { 0.012 } else { -0.012 } } } } } }
    }
    /// Bare splinters along a rip from a to b, leaning out of the wall; `n` points into the gap.
    fn teeth(&mut self, a: Vec2, b: Vec2, n: Vec2, f: bool, r: &mut math::Rng) { let s = if f { 1.0 } else { -1.0 }; let z = if f { self.z1() - 0.02 } else { self.z0() + 0.02 }; let len = a.distance(b).max(0.05); let out = if self.wall { 0.05 } else { 0.008 }; let mut x = r.range(0.0, 0.06);
        while x < len - 0.06 { let w = r.range(0.07, 0.34).min(len - x); let (p, q) = (a.lerp(b, x / len), a.lerp(b, (x + w) / len)); x += w + if r.chance(0.35) { r.range(0.08, 0.3) } else { 0.0 }; let tip = p.lerp(q, r.range(0.1, 0.9)) + n * (w * r.range(0.25, 0.6)).min(0.13); let t = [(p - n * 0.02).extend(z + s * 0.012), (q - n * 0.02).extend(z + s * 0.012), tip.extend(z + s * r.range(0.2, 1.0) * out)]; self.facet(&t, Vec3::Z * s, BARE, &t.map(|p| [p.x, p.y])); } }
    /// A corner peeled outward about the line a-b until it lies back over the plate: paint underneath, bare metal toward the viewer.
    fn fold(&mut self, a: Vec2, b: Vec2, n: Vec2, len: f32, f: bool, r: &mut math::Rng) { const R: f32 = 0.05; const TURN: f32 = 3.0; let s = if f { 1.0 } else { -1.0 }; let z0 = if f { self.z1() - 0.02 } else { self.z0() + 0.02 }; let len = len.max(R * TURN + 0.05); let mid = a.lerp(b, r.range(0.35, 0.65));
        let at = |u: f32| -> (Vec2, f32) { let t = (u / R).min(TURN); let rest = (u - R * TURN).max(0.0); (n * (R * t.sin() + rest * TURN.cos()), R * (1.0 - t.cos()) + rest * TURN.sin()) }; let st = [0.0, R * 1.0, R * 2.0, R * TURN, len];
        let edge = |u: f32| { let k = 0.62 * u / len; (a.lerp(mid, k), b.lerp(mid, k)) };
        for w in st.windows(2) { let ((d0, o0), (d1, o1)) = (at(w[0]), at(w[1])); let ((a0, b0), (a1, b1)) = (edge(w[0]), edge(w[1])); let t = ((w[0] + w[1]) * 0.5 / R).min(TURN); let paint = (n * -t.sin()).extend(s * t.cos());
            let p = [(a0 + d0).extend(z0 + s * o0), (b0 + d0).extend(z0 + s * o0), (b1 + d1).extend(z0 + s * o1), (a1 + d1).extend(z0 + s * o1)]; let fl = [a0 + n * w[0], b0 + n * w[0], b1 + n * w[1], a1 + n * w[1]];
            let u: [[f32; 2]; 4] = fl.map(|q| self.uv(q, METAL.0, Uv::Piece).into()); self.facet(&p, paint, METAL, &u); let lift = p.map(|q| q - paint * 0.003); self.facet(&lift, -paint, BARE, &fl.map(|q| [q.x, q.y])) }
        // a ragged end
        let (d, o) = at(len); let (a1, b1) = edge(len); let back = n * TURN.cos(); for i in 0..3 { let (p, q) = (a1.lerp(b1, i as f32 / 3.0) + d, a1.lerp(b1, (i + 1) as f32 / 3.0) + d); let z = z0 + s * (o + 0.003); let tip = p.lerp(q, r.range(0.25, 0.75)) + back * r.range(0.03, 0.09); let t = [p.extend(z), q.extend(z), tip.extend(z + s * 0.004)]; self.facet(&t, Vec3::Z * s, BARE, &t.map(|p| [p.x, p.y])) }
    }
    /// Bearers under decks and ramps.
    fn joists(&mut self) { let look = match self.res { Resource::Wood => WOOD_TRIM, Resource::Brick => CAPSTONE, Resource::Metal => TEAL }; let along_y = !matches!(self.plate.part, Part::FlightX); if matches!(self.plate.part, Part::Face(_) | Part::Leaf(_)) { return } let e = self.edging(true).max(0.06) + 0.02;
        for p in self.plate.region.convex_parts() { let (lo, hi) = p.iter().fold((Vec2::splat(9.0), Vec2::splat(-9.0)), |a, q| (a.0.min(*q), a.1.max(*q))); let s = hi - lo; let n = if (if along_y { s.x } else { s.y }) > 3.0 { 3 } else { 1 };
            for i in 0..n { let t = (i as f32 + 0.5) / n as f32; let w = 0.1; let q = if along_y { let x = math::lerp(lo.x, hi.x, t); [vec2(x - w, lo.y + e), vec2(x + w, lo.y + e), vec2(x + w, hi.y - e), vec2(x - w, hi.y - e)] } else { let y = math::lerp(lo.y, hi.y, t); [vec2(lo.x + e, y - w), vec2(hi.x - e, y - w), vec2(hi.x - e, y + w), vec2(lo.x + e, y + w)] };
                let c = self.shade(look.1, 0.86, 0.94); self.part(&q, false, 0.05, 0.002, 0.016, |a, b| a.distance(b) > 0.5, (look.0, c), Uv::Along(if along_y { Vec2::Y } else { Vec2::X })) } } }
    fn finish(self) -> MeshData { let taper = self.wall && self.lod < 2; self.m.map(|v| if taper && v.pos[0].abs() > GRID * 0.5 { v.pos[2] *= LAP_TAPER }).transform(self.plate.frame) }
}

/// Offset each edge of a loop toward its left (inside) by its own width; corners are mitred.
fn inset(p: &[Vec2], w: &[f32]) -> Vec<Vec2> { let n = p.len(); (0..n).map(|i| { let k = (i + n - 1) % n; let (d0, d1) = ((p[i] - p[k]).normalize_or_zero(), (p[(i + 1) % n] - p[i]).normalize_or_zero()); let (n0, n1) = (d0.perp(), d1.perp()); let det = n0.perp_dot(n1);
    if det.abs() < 1e-3 { return p[i] + n1 * w[i] } let (a, b) = (w[k], w[i]); p[i] + vec2(a * n1.y - b * n0.y, b * n0.x - a * n1.x) / det }).collect() }
