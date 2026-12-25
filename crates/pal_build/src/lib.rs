//! Grid building: targeting, placement, structural support, damage, editing; plus the piece meshes/colliders.
//!
//! **Start with** [`BuildWorld`] (all pieces, their support and damage), [`Piece`] (one of them), [`Placement`] (where the next one would go, and
//! whether it may).
//!
//! **Not here:** materials in the bag and who may build when (pal_sim), when a bot builds (pal_ai), houses of the island (pal_props `kit`,
//! pal_world).
//!
//! Frames. Every piece has a local frame with its FRONT along -Z (`rot` quarter turns about +Y, 0 = facing -Z).
//! * Wall: origin bottom-centre of the cell edge, x -2.5..2.5, y 0..4, 0.22 thick about z = 0. Front (= "outside") points away from the builder.
//! * Floor / Ramp / Pyramid: origin at the centre of the cell's bottom face. Walking surfaces sit `TOP` (0.11) above the grid plane so floors, ramp ends
//!   and chained ramps are flush with one another. A ramp ascends toward its front.
//! Edit bits are `row * cols + col`: walls count from the bottom-left seen from outside; the flat pieces from the near-left as seen by someone facing the front.
#![allow(clippy::possible_missing_else)] // dense layout: `if a { b } if c { d }` on one line is meant
use pal_core::{phys::*, *};
use std::collections::HashMap;

mod abandoned;
mod edit;
mod ground;
mod mesh;
mod net;
mod plate;
mod support;
mod target;
pub use abandoned::{CLEAR_UP, NEAR, WAIT};
pub use edit::{legal_masks, piece_shapes};
pub use ground::{edge_gaps, FIRST_FLOOR, GROUND_WALLS, HANG, HANG_NEAR, STAND};
pub use mesh::{piece_mesh, piece_mesh_worn, register, wall_with_ends};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SlotKey { pub kind: PieceKind, /// grid cell; Wall: rot 0/1 selects the cell's -Z / -X edge (normalised). Floor: bottom face of the cell.
    pub cell: IVec3, pub edge: u8 }
#[derive(Clone, Debug)]
pub struct Piece { pub id: u32, pub key: SlotKey, /// facing in quarter turns (ramp ascent direction, wall edit handedness)
    pub rot: u8, pub res: Resource, /// bit set = cell removed; bit = row * cols + col from bottom-left seen from outside
    pub mask: u16, /// how far a wall on open ground reaches below its foot, metres; 0 = not at all (see `ground.rs`)
    pub legs: f32, /// metres it is still drawn above its place while it steps down to a ramp (`BuildWorld::drawn`)
    pub sink: f32, pub hp: f32, pub max_hp: f32, pub owner: ActorId, /// 0..1 construction progress (hp ramps with it)
    pub built: f32, pub hit_flash: f32, /// a person built or edited it, or something it touches: it stays for the match (`abandoned.rs`)
    pub kept: bool, /// 0..1 while it sinks away because nobody needs it any more
    pub leaving: f32, pub colliders: Vec<ColliderId> }
#[derive(Clone, Copy, Debug)]
pub struct Placement { pub key: SlotKey, pub rot: u8, pub valid: bool }
#[derive(Clone, Copy, Debug)]
pub struct Destroyed { pub id: u32, pub kind: PieceKind, pub res: Resource, pub center: Vec3, pub half: Vec3 }
pub const PIECE_COST: u32 = 10;
/// Seconds from the placement click until a piece looks whole (it is solid at once; its strength keeps growing for `build_stats`).
pub const ASSEMBLE_SECS: f32 = 0.2;
/// A piece shows its strength while the crosshair is on it within this many metres of the player, and for this long after a hit.
pub const STRENGTH_REACH: f32 = 12.0;
pub const STRENGTH_SECS: f32 = 1.5;
/// Height of walking surfaces above the grid plane, and half the wall thickness.
pub const TOP: f32 = 0.11;
/// Apex height of the pyramid (same slope as a ramp).
pub const PYRAMID_H: f32 = 2.0;
/// Highest cell layer that accepts pieces.
pub const MAX_LAYER: i32 = 40;

/// (final hp, fraction present on the placement tick, seconds to finish)
pub fn build_stats(r: Resource) -> (f32, f32, f32) { match r { Resource::Wood => (150.0, 0.55, 3.5), Resource::Brick => (300.0, 0.47, 9.0), Resource::Metal => (450.0, 0.42, 15.0) } }

impl SlotKey {
    /// Wall slot on side `dir` (quarter turns: 0 -Z, 1 -X, 2 +Z, 3 +X) of a cell, normalised so both neighbours name the same slot.
    pub fn wall(cell: IVec3, dir: u8) -> SlotKey { let (cell, edge) = match dir & 3 { 0 => (cell, 0), 1 => (cell, 1), 2 => (cell + IVec3::Z, 0), _ => (cell + IVec3::X, 1) }; SlotKey { kind: PieceKind::Wall, cell, edge } }
    pub fn flat(kind: PieceKind, cell: IVec3) -> SlotKey { SlotKey { kind, cell, edge: 0 } }
}
/// Unit cell step for a quarter-turn direction.
pub fn dir_step(dir: u8) -> IVec3 { match dir & 3 { 0 => -IVec3::Z, 1 => -IVec3::X, 2 => IVec3::Z, _ => IVec3::X } }
/// Grid cell containing a point.
pub fn cell_of(p: Vec3) -> IVec3 { ivec3((p.x / GRID).floor() as i32, (p.y / GRID_H).floor() as i32, (p.z / GRID).floor() as i32) }

/// Walls can only face across their edge; accept any rot and snap it to a legal one.
fn norm_rot(key: &SlotKey, rot: u8) -> u8 { if key.kind == PieceKind::Wall { (rot & 2) | (key.edge & 1) } else { rot & 3 } }
fn origin(k: &SlotKey) -> Vec3 { let c = k.cell.as_vec3(); let h = GRID * 0.5; let b = vec3(c.x * GRID, c.y * GRID_H, c.z * GRID);
    match (k.kind, k.edge) { (PieceKind::Wall, 0) => b + vec3(h, 0.0, 0.0), (PieceKind::Wall, _) => b + vec3(0.0, 0.0, h), _ => b + vec3(h, 0.0, h) } }
/// Exact quarter-turn matrix: no trigonometric rounding, so neighbouring pieces share bit-identical edges.
fn pose(k: &SlotKey, rot: u8) -> Mat4 { let (x, z) = match rot & 3 { 0 => (Vec3::X, Vec3::Z), 1 => (-Vec3::Z, Vec3::X), 2 => (-Vec3::X, -Vec3::Z), _ => (Vec3::Z, -Vec3::X) };
    Mat4::from_cols(x.extend(0.0), Vec4::Y, z.extend(0.0), origin(k).extend(1.0)) }
fn quat(rot: u8) -> Quat { const S: f32 = std::f32::consts::FRAC_1_SQRT_2; match rot & 3 { 0 => Quat::IDENTITY, 1 => Quat::from_xyzw(0.0, S, 0.0, S), 2 => Quat::from_xyzw(0.0, 1.0, 0.0, 0.0), _ => Quat::from_xyzw(0.0, -S, 0.0, S) } }
/// World-space centre and half extents of the slot's box.
fn bounds(k: &SlotKey) -> (Vec3, Vec3) { let o = origin(k); let g = GRID * 0.5; match (k.kind, k.edge) {
    (PieceKind::Wall, 0) => (o + Vec3::Y * GRID_H * 0.5, vec3(g, GRID_H * 0.5, TOP)), (PieceKind::Wall, _) => (o + Vec3::Y * GRID_H * 0.5, vec3(TOP, GRID_H * 0.5, g)),
    (PieceKind::Floor, _) => (o, vec3(g, TOP, g)), (PieceKind::Ramp, _) => (o + Vec3::Y * GRID_H * 0.5, vec3(g, GRID_H * 0.5, g)), (PieceKind::Pyramid, _) => (o + Vec3::Y * PYRAMID_H * 0.5, vec3(g, PYRAMID_H * 0.5, g)) } }

/// Everything of a piece that stops shots and bodies, legs included.
fn solid(id: u32, key: &SlotKey, rot: u8, mask: u16, legs: f32, phys: &mut PhysWorld) -> Vec<ColliderId> {
    let mut c = phys.add_all(piece_shapes(key.kind, mask), origin(key), quat(rot), 1.0, Owner::Piece(id));
    if legs > 0.0 { c.extend(phys.add_all(&ground::legs_shapes(mask, legs), origin(key), quat(rot), 1.0, Owner::Piece(id))) } c
}
/// `bounds` of a standing piece, legs included.
fn reach(p: &Piece) -> (Vec3, Vec3) { let (c, h) = bounds(&p.key); (c - Vec3::Y * p.legs * 0.5, h + Vec3::Y * p.legs * 0.5) }

const KINDS: [PieceKind; 4] = [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid];
const RES: [Resource; 3] = [Resource::Wood, Resource::Brick, Resource::Metal];
/// Registry name of a piece mesh.
pub fn mesh_name(kind: PieceKind, res: Resource, mask: u16) -> String {
    format!("build/{}/{}/{mask}", ["wood", "brick", "metal"][res as usize], ["wall", "floor", "ramp", "pyramid"][kind as usize]) }

/// Looks of a piece as it wears: whole, damaged, battered.
pub const STAGES: usize = 3;
/// Registry name of a worn piece; stage 0 is `mesh_name`.
pub fn stage_name(kind: PieceKind, res: Resource, mask: u16, stage: u8) -> String { let n = mesh_name(kind, res, mask); if stage == 0 { n } else { format!("{n}/worn{stage}") } }

/// A wood wall whose rails are capped: `ends` 1 = left, 2 = right, 3 = both.
pub fn end_name(mask: u16, stage: u8, ends: u8) -> String { format!("{}/end{ends}", stage_name(PieceKind::Wall, Resource::Wood, mask, stage)) }
/// The plain slab a build preview is drawn with: the detailed meshes would catch extra chalk lines on every raised part.
pub fn ghost_name(kind: PieceKind) -> &'static str { match kind { PieceKind::Wall => "build/ghost/wall", PieceKind::Floor => "build/ghost/floor", PieceKind::Ramp => "build/ghost/ramp", PieceKind::Pyramid => "build/ghost/pyramid" } }

#[derive(Default)]
pub struct BuildWorld { /// online: no wall steps down for a ramp, because a client keeps the place of a piece it already knows; set it on the server and in every copy
    pub keep_walls: bool, pub pieces: HashMap<u32, Piece>, pub slots: HashMap<SlotKey, u32>,
    next: u32, graph: support::Graph, /// pieces still under construction or flashing
    active: Vec<u32>, /// (seconds left, piece) for unsupported pieces waiting to fall
    falling: Vec<(f32, u32)>, /// (piece, seconds since its last hit)
    recent: Vec<(u32, f32)>, meshes: Vec<MeshId>, ghosts: [MeshId; 4], /// wood walls by [stage][ends][mask]
    ended: Vec<MeshId>, /// the part below a wall's foot, by `ground::legs_index`
    under: Vec<MeshId>, /// wall previews that reach one and two levels down
    tall_ghosts: [MeshId; 2], guide: Option<MeshId>, /// slots closed by the legs of the wall above them
    legs: HashMap<SlotKey, u32>, abandoned: abandoned::Abandoned }

impl BuildWorld {
    pub fn new(reg: &MeshRegistry) -> Self {
        let mut meshes = vec![MeshId::default(); STAGES * 12 * 512];
        for k in KINDS { for r in RES { let base = reg.get(&mesh_name(k, r, 0)).unwrap_or_default(); let s = (k as usize * 3 + r as usize) * 512; meshes[s..s + 512].fill(base);
            for &m in legal_masks(k) { if let Some(id) = reg.get(&mesh_name(k, r, m)) { meshes[s + m as usize] = id } } } }
        for t in 1..STAGES { for i in 0..12 * 512 { meshes[t * 12 * 512 + i] = meshes[i] }
            for k in KINDS { for r in RES { for &m in legal_masks(k) { if let Some(id) = reg.get(&stage_name(k, r, m, t as u8)) { meshes[(t * 12 + k as usize * 3 + r as usize) * 512 + m as usize] = id } } } } }
        let ghosts = KINDS.map(|k| reg.get(ghost_name(k)).unwrap_or(meshes[k as usize * 3 * 512]));
        let wood = |s: usize, m: usize| meshes[(s * 12 + PieceKind::Wall as usize * 3 + Resource::Wood as usize) * 512 + m]; let mut ended: Vec<MeshId> = (0..STAGES * 4 * 512).map(|i| wood(i / 2048, i % 512)).collect();
        for s in 0..STAGES { for e in 1..4usize { for &m in legal_masks(PieceKind::Wall) { if let Some(id) = reg.get(&end_name(m, s as u8, e as u8)) { ended[(s * 4 + e) * 512 + m as usize] = id } } } }
        let tall_ghosts = [1, 2].map(|n| reg.get(&ground::tall_ghost_name(n)).unwrap_or(ghosts[PieceKind::Wall as usize]));
        BuildWorld { meshes, ghosts, ended, under: ground::legs_meshes(reg), tall_ghosts, guide: reg.get(ground::GUIDE_NAME), ..Default::default() }
    }
    pub fn at(&self, key: &SlotKey) -> Option<&Piece> { self.slots.get(key).and_then(|id| self.pieces.get(id)) }
    /// True once a piece has lost its support and is waiting for its turn in the collapse.
    pub fn is_falling(&self, id: u32) -> bool { self.graph.doomed(id) }
    /// World-space centre and half extents.
    pub fn bounds(&self, id: u32) -> Option<(Vec3, Vec3)> { self.pieces.get(&id).map(reach) }

    /// Authoritative: `valid` in the placement is only a hint, the slot is re-checked here. The piece is solid on return.
    pub fn place(&mut self, p: &Placement, res: Resource, owner: ActorId, phys: &mut PhysWorld) -> Option<u32> { self.place_as(p, res, owner, false, phys) }
    /// `place`, saying whether a bot does it: what only bots have built is cleared up when nobody is near for a while.
    pub fn place_as(&mut self, p: &Placement, res: Resource, owner: ActorId, bot: bool, phys: &mut PhysWorld) -> Option<u32> {
        let rot = norm_rot(&p.key, p.rot); let legs = self.legs_for(&p.key, phys); let anchor = match self.stands(&p.key, rot, phys) { Slot::Free(a) => a, _ => return None };
        self.next += 1; let id = self.next; let (max_hp, start, _) = build_stats(res);
        let colliders = solid(id, &p.key, rot, 0, legs, phys);
        for k in ground::leg_slots(&p.key, legs) { self.legs.insert(k, id); }
        self.pieces.insert(id, Piece { id, key: p.key, rot, res, mask: 0, legs, sink: 0.0, hp: max_hp * start, max_hp, owner, built: 0.0, hit_flash: 0.0, kept: false, leaving: 0.0, colliders });
        self.slots.insert(p.key, id); self.active.push(id);
        if self.graph.add(id, &p.key, rot, anchor) { let g = &self.graph; self.falling.retain(|f| g.doomed(f.1)); }
        if p.key.kind == PieceKind::Ramp { self.step_down(id, &p.key, rot, owner, phys) }
        self.abandoned.add(id); if !bot || self.graph.touching(id).any(|o| self.pieces.get(&o).is_some_and(|p| p.kept)) { self.keep(id) }
        Some(id)
    }
    /// Returns the piece itself if this kills it; whatever it held up follows from `tick` over the next moments. Damage beyond the remaining hp is dropped.
    pub fn damage(&mut self, id: u32, amount: f32, phys: &mut PhysWorld) -> Vec<Destroyed> {
        let Some(p) = self.pieces.get_mut(&id) else { return vec![] }; if !(amount > 0.0) { return vec![] }
        match self.recent.iter_mut().find(|r| r.0 == id) { Some(r) => r.1 = 0.0, None => self.recent.push((id, 0.0)) }
        p.hp -= amount; if p.hp > 0.01 { if p.hit_flash <= 0.0 && p.built >= 1.0 { self.active.push(id) } p.hit_flash = 1.0; return vec![] }
        self.destroy(id, phys).into_iter().collect()
    }
    /// Remove a piece at once regardless of hp, starting the collapse of anything it supported.
    pub fn destroy(&mut self, id: u32, phys: &mut PhysWorld) -> Option<Destroyed> {
        let d = self.unlink(id, phys)?; if self.graph.doomed(id) { self.falling.retain(|f| f.1 != id) } let lost = self.graph.remove(id); self.falling.extend(lost); Some(d)
    }
    fn unlink(&mut self, id: u32, phys: &mut PhysWorld) -> Option<Destroyed> {
        let p = self.pieces.remove(&id)?; self.recent.retain(|r| r.0 != id); self.slots.remove(&p.key); for k in ground::leg_slots(&p.key, p.legs) { self.legs.remove(&k); } let r = reach(&p); for c in p.colliders { phys.remove(c) }
        let (center, half) = r; Some(Destroyed { id, kind: p.key.kind, res: p.res, center, half })
    }
    /// Call after a world object's colliders were removed (tree felled, house wall broken): pieces that leaned on it look for other support or collapse.
    pub fn object_removed(&mut self, object: u32, phys: &PhysWorld) {
        for id in self.graph.leaning_on(object) { let Some(p) = self.pieces.get(&id) else { continue };
            let mut a = support::anchor(&p.key, p.rot, phys, Some(object)); a.terrain |= p.legs > 0.0 || self.hangs_low(&p.key, phys); let lost = self.graph.reanchor(id, a); self.falling.extend(lost) }
    }
    /// Construction progress, delayed support collapse cascades.
    pub fn tick(&mut self, dt: f32, phys: &mut PhysWorld) -> Vec<Destroyed> {
        let pieces = &mut self.pieces;
        self.active.retain(|id| { let Some(p) = pieces.get_mut(id) else { return false };
            if p.built < 1.0 { let (max, start, secs) = build_stats(p.res); let b = (p.built + dt / secs).min(1.0); p.hp = (p.hp + (b - p.built) * max * (1.0 - start)).min(p.max_hp); p.built = b; if 1.0 - b < 1e-4 { p.built = 1.0 } }
            p.hit_flash = (p.hit_flash - dt * 7.0).max(0.0); let moves = Self::sinking(p, dt); moves || p.built < 1.0 || p.hit_flash > 0.0 });
        for r in &mut self.recent { r.1 += dt } self.recent.retain(|r| r.1 < STRENGTH_SECS);
        if self.falling.is_empty() { return vec![] }
        for f in &mut self.falling { f.0 -= dt } let mut due = vec![]; self.falling.retain(|f| { if f.0 <= 0.0 { due.push(*f) } f.0 > 0.0 }); due.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut out = Vec::with_capacity(due.len()); for (_, id) in due { if let Some(d) = self.destroy(id, phys) { out.push(d) } } out
    }
    pub fn xform(&self, id: u32) -> Mat4 { self.pieces.get(&id).map_or(Mat4::IDENTITY, |p| pose(&p.key, p.rot)) }
    pub fn placement_xform(p: &Placement) -> Mat4 { pose(&p.key, norm_rot(&p.key, p.rot)) }
    pub fn mesh(&self, kind: PieceKind, res: Resource, mask: u16) -> MeshId { self.meshes.get((kind as usize * 3 + res as usize) * 512 + (mask & 511) as usize).copied().unwrap_or_default() }

    /// The mesh to draw for a build preview.
    pub fn ghost(&self, kind: PieceKind) -> MeshId { self.ghosts[kind as usize & 3] }
    /// The mesh to draw for a standing piece: like `mesh`, but boards go missing and plates buckle as it loses strength.
    /// Wood walls also get their coral rail caps here, only where a run of wood walls ends.
    pub fn mesh_of(&self, p: &Piece) -> MeshId { let s = Self::wear_stage(p) as usize; if p.key.kind == PieceKind::Wall && p.res == Resource::Wood { return self.ended.get((s * 4 + self.wall_ends(p) as usize) * 512 + (p.mask & 511) as usize).copied().unwrap_or_default() } self.meshes.get((s * 12 + p.key.kind as usize * 3 + p.res as usize) * 512 + (p.mask & 511) as usize).copied().unwrap_or_default() }
    /// Which ends of a wall have no wall of the same material running on beside them: bit 0 = left, bit 1 = right as seen from outside (local +X is on the left there).
    pub fn wall_ends(&self, p: &Piece) -> u8 { let x = pose(&p.key, p.rot).x_axis.truncate(); let d = ivec3(x.x.round() as i32, 0, x.z.round() as i32); let on = |c: IVec3| self.at(&SlotKey { cell: c, ..p.key }).is_some_and(|q| q.res == p.res); u8::from(!on(p.key.cell + d)) | u8::from(!on(p.key.cell - d)) << 1 }
    /// Share of the strength a piece should have at its construction progress that has been shot or hacked away, 0..1.
    pub fn wear(p: &Piece) -> f32 { let start = build_stats(p.res).1; (1.0 - p.hp / (p.max_hp * math::lerp(start, 1.0, p.built)).max(1.0)).clamp(0.0, 1.0) }
    /// 0 whole, 1 damaged (a third gone), 2 battered (two thirds gone).
    pub fn wear_stage(p: &Piece) -> u8 { let w = Self::wear(p); if w > 0.66 { 2 } else if w > 0.33 { 1 } else { 0 } }

    pub fn strength(&self, id: u32) -> Option<PieceStrength> { self.pieces.get(&id).map(|p| PieceStrength { piece: id, kind: p.key.kind, res: p.res, hp: p.hp, max_hp: p.max_hp, built: p.built, center: bounds(&p.key).0, aimed: false, hit_age: self.recent.iter().find(|r| r.0 == id).map(|r| r.1) }) }
    /// What the HUD should show a strength bar for: the piece under the crosshair first, then recently hit ones within `range` of the player, freshest first.
    /// `o`, `d` = aim ray (it may start behind the player), `eye` = the player's eyes.
    pub fn strengths(&self, o: Vec3, d: Vec3, eye: Vec3, range: f32, phys: &PhysWorld) -> Vec<PieceStrength> {
        let aimed = phys.raycast(o, d, STRENGTH_REACH + o.distance(eye), |_| false).and_then(|h| match h.owner { Owner::Piece(id) if h.pos.distance(eye) <= STRENGTH_REACH => Some(id), _ => None });
        let mut out: Vec<PieceStrength> = aimed.and_then(|id| self.strength(id)).map(|s| PieceStrength { aimed: true, ..s }).into_iter().collect();
        let mut hit: Vec<(u32, f32)> = self.recent.iter().copied().filter(|r| Some(r.0) != aimed).collect(); hit.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        out.extend(hit.into_iter().filter_map(|r| self.strength(r.0)).filter(|s| s.center.distance(eye) <= range)); out
    }
    /// Does a wall, or the closed part under one, stand around this cell or the one beside it?
    fn walls_around(&self, cell: IVec3) -> bool { (0..4).any(|d| { let next = cell + dir_step(d); (0..4).any(|e| self.wall_at(&SlotKey::wall(cell, e)).is_some() || self.wall_at(&SlotKey::wall(next, e)).is_some()) }) }
    /// Why this placement cannot be built right now, None if it can. `material` = the builder can pay for it.
    pub fn refusal(&self, p: &Placement, material: bool, phys: &PhysWorld) -> Option<BuildRefusal> {
        match self.stands(&p.key, norm_rot(&p.key, p.rot), phys) { Slot::Free(_) => (!material).then_some(BuildRefusal::NoMaterial), Slot::Unsupported => Some(BuildRefusal::NoSupport), Slot::Buried if matches!(p.key.kind, PieceKind::Floor | PieceKind::Pyramid) => Some(if self.walls_around(p.key.cell) { BuildRefusal::UnderGroundHere } else { BuildRefusal::Underground }), Slot::Taken | Slot::Buried | Slot::Outside => Some(BuildRefusal::Blocked) } }

    /// (cols, rows): wall 3x3, floor/pyramid 2x2, ramp 2x2
    pub fn edit_dims(kind: PieceKind) -> (u8, u8) { if kind == PieceKind::Wall { (3, 3) } else { (2, 2) } }
    /// World quads of each edit cell, row-major from bottom-left.
    pub fn edit_cells(&self, id: u32) -> Vec<[Vec3; 4]> { let Some(p) = self.pieces.get(&id) else { return vec![] }; let m = pose(&p.key, p.rot); edit::cells(p.key.kind).into_iter().map(|q| q.map(|v| m.transform_point3(v))).collect() }
    /// Cell under a ray while editing (works through already-removed cells). Rays that narrowly miss the piece snap to the closest cell.
    pub fn edit_pick(&self, id: u32, o: Vec3, d: Vec3) -> Option<u8> { edit::pick(&self.edit_cells(id), o, d) }
    /// Which of these pieces the player means to edit: the first one the ray goes through (open cells count), else the one nearest to the crosshair.
    /// `limit` = distance of the first solid thing on the ray.
    pub fn edit_aim(&self, ids: impl IntoIterator<Item = u32>, o: Vec3, d: Vec3, limit: f32) -> Option<u32> {
        ids.into_iter().filter_map(|id| edit::aim(&self.edit_cells(id), o, d, limit).map(|(near, k)| (near, k, id))).min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))).map(|x| x.2)
    }
    /// For a look that goes past all of them (past the end of a wall, under one that stands high). Of these pieces the one with the part nearest to the crosshair; among those
    /// about as near (`edit::EVEN`) the newest that is still going up, for it was built a moment ago. Only parts within `reach` and as far beside the crosshair as `edit::beside` allows for the kind count;
    /// `sees` = nothing solid, another piece neither, stands between `o` and that part of that piece.
    pub fn edit_beside(&self, ids: impl IntoIterator<Item = u32>, o: Vec3, d: Vec3, reach: f32, sees: impl Fn(u32, Vec3) -> bool) -> Option<u32> {
        let off = |id: u32| -> Option<f32> { let p = self.pieces.get(&id)?; let mut best: Option<f32> = None;
            for q in edit::marks(&self.edit_cells(id), p.legs) { let v = q - o; let off = v.angle_between(d) / edit::beside(p.key.kind); if v.length() <= reach && off <= 1.0 && best.is_none_or(|b| off < b) && sees(id, q) { best = Some(off) } } best };
        let found: Vec<(u32, f32)> = ids.into_iter().filter_map(|id| Some((id, off(id)?))).collect();
        let near = found.iter().min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))?;
        found.iter().filter(|f| f.1 <= near.1 + edit::EVEN && self.pieces.get(&f.0).is_some_and(|p| p.built < 1.0)).map(|f| f.0).max().or(Some(near.0))
    }
    pub fn edit_legal(kind: PieceKind, mask: u16) -> bool { legal_masks(kind).contains(&mask) }
    /// Swap the piece to an edited shape, keeping its hp and construction progress. False (and no change) for shapes that do not exist.
    pub fn apply_edit(&mut self, id: u32, mask: u16, phys: &mut PhysWorld) -> bool {
        let Some(p) = self.pieces.get_mut(&id) else { return false }; if !Self::edit_legal(p.key.kind, mask) || self.graph.doomed(id) { return false } if p.mask == mask { return true }
        for c in p.colliders.drain(..) { phys.remove(c) }
        p.colliders = solid(id, &p.key, p.rot, mask, p.legs, phys); p.mask = mask;
        if p.key.kind == PieceKind::Ramp { let (key, rot) = (p.key, p.rot); if self.graph.ramp_exits(id, &key, rot, mask) { let g = &self.graph; self.falling.retain(|f| g.doomed(f.1)); } }
        true
    }
    /// Is this slot free, connected and above ground?
    /// `check`, and a first floor that hangs a little above the open ground stands on it.
    pub(crate) fn stands(&self, key: &SlotKey, rot: u8, phys: &PhysWorld) -> Slot {
        let low = |a: support::Anchor| support::Anchor { terrain: a.terrain || self.hangs_low(key, phys), ..a };
        match self.check(key, rot, phys) { Slot::Free(a) => Slot::Free(low(a)), Slot::Unsupported => { let a = low(Default::default()); if a.terrain { Slot::Free(a) } else { Slot::Unsupported } } slot => slot }
    }
    pub(crate) fn check(&self, key: &SlotKey, rot: u8, phys: &PhysWorld) -> Slot {
        let w = (WORLD_HALF / GRID) as i32; if key.cell.y < -4 || key.cell.y > MAX_LAYER || key.cell.x.abs() > w || key.cell.z.abs() > w { return Slot::Outside }
        if self.slots.contains_key(key) || self.legs.contains_key(key) { return Slot::Taken }
        let mut a = support::anchor(key, rot, phys, None); a.terrain |= !a.buried && self.legs_for(key, phys) > 0.0; if a.buried { return Slot::Buried }
        if a.solid() || self.graph.touches_support(key, rot) { Slot::Free(a) } else { Slot::Unsupported }
    }
}
/// Verdict on a slot.
#[derive(Clone, Debug)]
pub(crate) enum Slot { Free(support::Anchor), Taken, Unsupported, Buried, Outside }
#[cfg(test)]
mod tests;
