//! Walls on open ground. A wall takes the grid level at which at least `STAND` metres of it stand above the highest ground under it. What is below its
//! foot is closed down into the ground by the same piece, against bullets and bodies: its "legs". They fill the slot below, so nothing else goes there.
//! Walls that share a post keep to one level as long as the ground allows it, so a row across a slope has one top edge.
use crate::{abandoned::sunk, *};

/// A wall on the ground stands at least this far above the highest ground under it...
pub const STAND: f32 = 2.4;
/// A wall that makes room for a ramp is seen going down for this long; it stops shots and bodies at its new place at once.
const SINK_SECS: f32 = 0.12;
/// ...or this far, if that keeps it level with the wall beside it.
const STAND_IN_ROW: f32 = 2.2;
/// Off switch: false = walls on open ground take the level the player's feet are in, without legs, as before 24 December.
pub const GROUND_WALLS: bool = true;
/// A refused preview lies this far above the ground, clear of most of the grass.
const ON_GRASS: f32 = 0.12;
/// Longest legs of a wall in line with its neighbour, and of one that closes a corner: a box on a steep slope has one top edge, a long row steps instead.
const LEGS_IN_ROW: f32 = GRID_H;
const LEGS_AT_CORNER: f32 = GRID_H * 1.7;
/// The guide lines of the preview: how wide when fully in, how far in front of the wall's middle; and the strip they are stretched from, which lies where
/// the preview's shader draws its chalk line.
const GUIDE_WIDTH: f32 = 0.22;
const GUIDE_OUT: f32 = 0.17;
pub(crate) const GUIDE_LONG: f32 = 0.4;
pub(crate) const GUIDE_AT: f32 = 2.45;
pub(crate) const GUIDE_NAME: &str = "build/ghost/line";
const ALONG: [f32; 5] = [-2.4, -1.2, 0.0, 1.2, 2.4];

/// Off: the first floor on open ground goes only where its own level comes out of the grass, as before 24 Dec.
pub const FIRST_FLOOR: bool = true;
/// A first floor stands on the ground if one of its edges hangs at most this far above it (Head of play: not more, it would look unsupported).
pub const HANG: f32 = 1.0;
/// And the edge next to the builder hangs at most this far above it, or he would walk under his own floor instead of onto it (Head of play).
pub const HANG_NEAR: f32 = 1.5;
/// How far a floor's four edges hang above the ground where they come nearest to it: north, east, south, west. Negative: under it.
pub fn edge_gaps(key: &SlotKey, phys: &PhysWorld) -> [f32; 4] {
    let mid = (key.cell.as_vec3() + vec3(0.5, 0.0, 0.5)).with_y(key.cell.y as f32) * vec3(GRID, GRID_H, GRID); let half = GRID * 0.5;
    [vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)].map(|out| (0..=20).map(|k| { let q = out * half + out.perp() * (k as f32 * 0.25 - half); mid.y - phys.ground(mid.x + q.x, mid.z + q.y) }).fold(f32::MAX, f32::min))
}

impl BuildWorld {
    /// Lowest and highest ground under a wall.
    fn ground_under(key: &SlotKey, phys: &PhysWorld) -> (f32, f32) {
        let o = origin(key); let along = if key.edge == 0 { Vec3::X } else { Vec3::Z };
        ALONG.iter().fold((f32::MAX, f32::MIN), |(lo, hi), d| { let p = o + along * *d; let g = phys.ground(p.x, p.z); (lo.min(g), hi.max(g)) })
    }
    /// The wall that stands on the ground at this place, whatever its level: (level, piece).
    fn ground_wall(&self, key: &SlotKey, near: i32, phys: &PhysWorld) -> Option<i32> {
        [near, near + 1, near - 1].into_iter().find(|y| { let k = SlotKey { cell: ivec3(key.cell.x, *y, key.cell.z), ..*key };
            self.at(&k).is_some_and(|p| p.legs > 0.0 || *y as f32 * GRID_H < Self::ground_under(&k, phys).1 + 0.35) })
    }
    /// The level a wall takes on this edge when it is built from the ground.
    pub fn ground_level(&self, key: &SlotKey, phys: &PhysWorld) -> i32 {
        let (lo, hi) = Self::ground_under(key, phys); let own = ((hi + STAND) / GRID_H).ceil() as i32 - 1;
        if let Some(y) = self.ground_wall(key, own, phys) { return y }
        let mut level = None;
        for k in beside(key) { match self.ground_wall(&k, own, phys) {
            Some(y) if y == own => return own,
            Some(y) if y > own && y as f32 * GRID_H - lo <= if k.edge == key.edge { LEGS_IN_ROW } else { LEGS_AT_CORNER } => level = Some(y),
            Some(y) if y < own && (y + 1) as f32 * GRID_H - hi >= STAND_IN_ROW => level = level.or(Some(y)),
            _ => {} } }
        level.unwrap_or(own)
    }
    /// How far the closed part of a wall in this slot reaches below its foot; 0 for one that stands on something else or needs none.
    pub(crate) fn legs_for(&self, key: &SlotKey, phys: &PhysWorld) -> f32 {
        if key.kind != PieceKind::Wall || !GROUND_WALLS { return 0.0 } let below = below(key); if self.slots.contains_key(&below) || self.legs.contains_key(&below) { return 0.0 }
        let gap = key.cell.y as f32 * GRID_H - Self::ground_under(key, phys).0; if gap <= 0.02 || gap > LEGS_AT_CORNER || key.cell.y != self.ground_level(key, phys) { return 0.0 }
        let two = below_n(key, 2); if gap > GRID_H && (self.slots.contains_key(&two) || self.legs.contains_key(&two)) { GRID_H } else { gap + 0.25 }
    }
    /// The wall in this slot, or the one above it if that one closes this slot with its legs.
    pub fn wall_at(&self, key: &SlotKey) -> Option<&Piece> { self.at(key).or_else(|| self.legs.get(key).and_then(|id| self.pieces.get(id))) }
    /// What to draw below a wall: the mesh and its place.
    pub fn legs_mesh(&self, p: &Piece) -> Option<(MeshId, [Option<Mat4>; 2])> {
        let open = p.mask & 7; let legs = p.legs.max(p.sink); if legs <= 0.0 || open == 7 { return None } let ends = if p.res == Resource::Wood { self.wall_ends(p) } else { 0 };
        let id = *self.under.get(legs_index(p.res, open, Self::wear_stage(p), ends))?; let mut at = leg_slots(&p.key, legs).map(|k| lifted(pose(&k, p.rot), p.sink - sunk(p))); Some((id, [at.next(), at.next()]))
    }
    /// The mesh for a build preview, in the placement's own place: one slab down to the ground.
    pub fn preview(&self, p: &Placement, phys: &PhysWorld) -> MeshId {
        let n = if p.valid { leg_slots(&p.key, self.legs_for(&p.key, phys)).count() } else { 0 }; if n == 0 { self.ghost(p.key.kind) } else { self.tall_ghosts[n.min(2) - 1] }
    }
    /// A floor whose place one level lower lies completely under the ground, while one of its edges here comes within `HANG` of it. Such a floor may be the
    /// first piece on open ground and stands on it: levels are 4 m apart, and between them nothing could be built.
    pub(crate) fn hangs_low(&self, key: &SlotKey, phys: &PhysWorld) -> bool {
        FIRST_FLOOR && key.kind == PieceKind::Floor && support::anchor(&SlotKey { cell: key.cell - IVec3::Y, ..*key }, 0, phys, None).buried && edge_gaps(key, phys).into_iter().fold(f32::MAX, f32::min) <= HANG
    }
    /// Where to draw the preview. A refused floor or pyramid whose place lies under the ground is laid on the grass above it, along the slope:
    /// down there nobody would see that the click cannot work.
    pub fn preview_xform(&self, p: &Placement, phys: &PhysWorld) -> Mat4 {
        let at = Self::placement_xform(p); if p.valid || !matches!(self.refusal(p, true, phys), Some(BuildRefusal::Underground | BuildRefusal::UnderGroundHere)) { return at }
        let mid = at.w_axis.truncate(); let (mut mean, mut slope) = (0.0, Vec2::ZERO); const S: [f32; 3] = [-2.4, 0.0, 2.4];
        for x in S { for z in S { let g = phys.ground(mid.x + x, mid.z + z); mean += g / 9.0; slope += vec2(x, z) * g / (6.0 * 2.4 * 2.4) } }
        let over = S.iter().flat_map(|x| S.map(|z| phys.ground(mid.x + x, mid.z + z) - mean - slope.dot(vec2(*x, z)))).fold(0.0, f32::max);
        let lie = Mat4::from_cols(vec4(1.0, slope.x, 0.0, 0.0), Vec4::Y, vec4(0.0, slope.y, 1.0, 0.0), Vec4::W); // leans up and down only: the outline stays on the grid
        Mat4::from_translation(vec3(mid.x, mean + over + ON_GRASS, mid.z)) * lie * Mat4::from_translation(-mid) * at
    }
    /// Lines that show where a wall will stand while its top edge is above the picture: both posts and the edge along the ground, on the side the camera
    /// looks at. They grow in as the top edge leaves the picture, so nothing pops while the player turns. All `None` while the top edge is in view.
    pub fn guides(&self, p: &Placement, cam: &scene::Camera, aspect: f32, phys: &PhysWorld) -> [Option<(MeshId, Mat4)>; 7] {
        let mut out = [None; 7]; let (Some(line), PieceKind::Wall) = (self.guide, p.key.kind) else { return out };
        let x = pose(&p.key, p.rot); let half = (cam.fov_y * 0.5).tan(); let view = cam.view();
        let over = (-5..=5).filter_map(|i| { let v = view.transform_point3(x.transform_point3(vec3(i as f32 * 0.5, GRID_H, 0.0))); let d = -v.z * half; (d > 0.05 && v.x.abs() < d * aspect).then(|| v.y / d) }).fold(f32::MAX, f32::min);
        let wide = GUIDE_WIDTH * math::smoothstep(0.96, 1.16, over.min(2.0)); if wide < 0.02 { return out }
        let near = if x.inverse().transform_point3(cam.pos).z < 0.0 { -1.0 } else { 1.0 }; let face = x.transform_vector3(Vec3::Z * near);
        let deep = if p.valid { leg_slots(&p.key, self.legs_for(&p.key, phys)).count() } else { 0 }; let foot = x.w_axis.y - deep as f32 * GRID_H;
        let base = |i: usize| { let q = x.transform_point3(vec3((i as f32 / 5.0 - 0.5) * 4.9, 0.0, near * GUIDE_OUT)); q.with_y((phys.ground(q.x, q.z) + 0.05).max(foot)) };
        let mut draw = |n: usize, a: Vec3, b: Vec3| { let long = (b - a).length(); if long > 0.05 { let y = (b - a) / long; let z = (face - y * face.dot(y)).normalize(); let r = Mat3::from_cols(y.cross(z), y, z);
            out[n] = Some((line, Mat4::from_rotation_translation(Quat::from_mat3(&r), a) * Mat4::from_scale(vec3(wide / 0.1, long / GUIDE_LONG, 1.0)) * Mat4::from_translation(Vec3::X * -GUIDE_AT))) } };
        for (n, i) in [(0, 0), (1, 5)] { let a = base(i); draw(n, a, a.with_y(x.w_axis.y + GRID_H)) } for i in 0..5 { draw(2 + i, base(i), base(i + 1)) }
        out
    }
    /// Where to draw a piece: its place, or on the way there while it makes room for a ramp, or sinking away.
    pub fn drawn(&self, p: &Piece) -> Mat4 { lifted(pose(&p.key, p.rot), p.sink - sunk(p)) }
    /// One tick of that movement; true while it goes on.
    pub(crate) fn sinking(p: &mut Piece, dt: f32) -> bool { p.sink = (p.sink - dt * GRID_H / SINK_SECS).max(0.0); if p.sink < 1e-3 { p.sink = 0.0 } p.sink > 0.0 }
    /// A ramp whose high end meets the foot of the builder's own wall: the wall steps down to the ramp's level, so that the ramp leads to its top edge.
    /// Only a wall that nothing else touches: with a neighbour, a floor, a roof or an edit it is part of something and stays.
    pub(crate) fn step_down(&mut self, ramp_id: u32, ramp: &SlotKey, rot: u8, owner: ActorId, phys: &mut PhysWorld) {
        let key = SlotKey::wall(ramp.cell + IVec3::Y, rot); let Some(p) = self.at(&key) else { return }; if self.keep_walls || p.legs <= 0.0 || p.owner != owner || p.mask != 0 || !self.graph.touches_only(p.id, ramp_id) { return }
        let (id, rot, old) = (p.id, p.rot, p.clone()); let key = below(&key); let anchor = support::anchor(&key, rot, phys, None); if anchor.buried { return }
        let hit = self.recent.iter().find(|r| r.0 == id).copied(); if self.unlink(id, phys).is_none() { return } let lost = self.graph.remove(id); self.falling.extend(lost); // it stays the same piece: a mate who is editing it goes on
        let colliders = phys.add_all(piece_shapes(PieceKind::Wall, 0), origin(&key), quat(rot), 1.0, Owner::Piece(id));
        self.pieces.insert(id, Piece { id, key, legs: 0.0, sink: GRID_H, colliders, ..old }); self.slots.insert(key, id); self.recent.extend(hit); if !self.active.contains(&id) { self.active.push(id) }
        if self.graph.add(id, &key, rot, anchor) { let g = &self.graph; self.falling.retain(|f| g.doomed(f.1)); }
    }
}
/// The six walls that share one of the two posts of this one, on its level.
pub(crate) fn beside(key: &SlotKey) -> [SlotKey; 6] {
    let (along, across) = if key.edge == 0 { (IVec3::X, IVec3::Z) } else { (IVec3::Z, IVec3::X) }; let (c, turned) = (key.cell, 1 - key.edge.min(1));
    [(c - along, key.edge), (c + along, key.edge), (c, turned), (c - across, turned), (c + along, turned), (c + along - across, turned)].map(|(cell, edge)| SlotKey { cell, edge, ..*key })
}
fn lifted(mut m: Mat4, by: f32) -> Mat4 { m.w_axis.y += by; m }
pub(crate) fn below(key: &SlotKey) -> SlotKey { below_n(key, 1) }
fn below_n(key: &SlotKey, n: i32) -> SlotKey { SlotKey { cell: key.cell - IVec3::Y * n, ..*key } }
/// The one or two slots that legs of this length fill.
pub(crate) fn leg_slots(key: &SlotKey, legs: f32) -> impl Iterator<Item = SlotKey> + '_ { (1..=if legs <= 0.0 { 0 } else if legs <= GRID_H + 0.25 { 1 } else { 2 }).map(|n| below_n(key, n)) }
/// Registry name of the part below a wall: `open` = the open bottom cells, `ends` as in `end_name`.
pub fn legs_name(res: Resource, open: u16, stage: u8, ends: u8) -> String { format!("{}/legs{open}/end{ends}", stage_name(PieceKind::Wall, res, 0, stage)) }
pub fn tall_ghost_name(slots: u8) -> String { format!("{}/down{slots}", ghost_name(PieceKind::Wall)) }
fn legs_index(res: Resource, open: u16, stage: u8, ends: u8) -> usize { ((stage as usize * RES.len() + res as usize) * 7 + open as usize) * 4 + ends as usize }
/// Legs by `legs_index`; only wood has its own ends.
pub(crate) fn legs_meshes(reg: &MeshRegistry) -> Vec<MeshId> {
    let mut v = vec![MeshId::default(); STAGES * RES.len() * 7 * 4];
    for s in 0..STAGES as u8 { for r in RES { for open in 0..7 { let plain = reg.get(&legs_name(r, open, s, 0)).unwrap_or_default(); for e in 0..4 { v[legs_index(r, open, s, e)] = reg.get(&legs_name(r, open, s, e)).unwrap_or(plain) } } } } v
}
/// Legs stand under every column of the wall whose lowest cell is closed: under a doorway the way is open down to the ground.
pub(crate) fn column_mask(mask: u16) -> u16 { (mask & 7) * 0b001_001_001 }
/// Colliders of the legs in the wall's own frame.
pub(crate) fn legs_shapes(mask: u16, legs: f32) -> Vec<Shape> {
    if legs <= 0.0 { return vec![] } let w = GRID / 3.0; let open = |i: usize| mask >> i & 1 == 1; let mut out = vec![]; let mut i = 0;
    while i < 3 { if open(i) { i += 1; continue } let from = i; while i < 3 && !open(i) { i += 1 } let n = (i - from) as f32;
        out.push(Shape::boxy(vec3(GRID * 0.5 - w * (from as f32 + n * 0.5), -legs * 0.5, 0.0), vec3(w * n, legs, TOP * 2.0))) } out
}
