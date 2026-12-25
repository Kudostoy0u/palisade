//! Build mode, turbo placement and edit sessions.
use crate::*;
use pal_build::{BuildWorld, PIECE_COST};

const TURBO: f32 = 0.05;
/// A click lasts 60 to 150 ms. Until this long after the press only turning the view builds a second piece, not a target that moves by itself: it falls
/// through to another slot when the first one fills, and again when the new piece pushes the body and the feet end up on another level.
const CLICK: f32 = 0.17;
/// Radians the view has to turn after a piece before a click may build the next one. A full spin in 0.8 s does that in one tick.
const TURNED: f32 = 0.1;
const EDIT_REACH: f32 = 7.5;
const RES: [Resource; 3] = [Resource::Wood, Resource::Brick, Resource::Metal];

impl Sim {
    /// Weapon goes away: whatever the hands were doing stops.
    fn enter_build(&mut self, i: usize, k: PieceKind) {
        let a = &mut self.actors[i];
        if a.build_piece.is_none() {
            a.reload_want = false; a.begin(ActionKind::Swap, 0.12);
            let pos = a.center(); self.events.push(GameEvent::Swap { actor: i as u32, item: ItemKind::BuildPlan, pos });
        }
        let a = &mut self.actors[i];
        if a.build_piece != Some(k) { a.place_cd = 0.0 }
        a.build_piece = Some(k); a.edit = None;
    }
    pub(crate) fn exit_build(&mut self, i: usize) {
        let a = &mut self.actors[i]; a.edit = None;
        if a.build_piece.take().is_some() { a.placement = None; let s = a.selected; self.equip(i, s, 0.5); }
    }
    pub(crate) fn build_buttons(&mut self, i: usize) {
        let inp = self.actors[i].input;
        if let Some(k) = inp.build_piece { self.enter_build(i, k); }
        else if inp.build_toggle { if self.actors[i].build_piece.is_some() { self.exit_build(i) } else { self.enter_build(i, PieceKind::Wall) } }
        let a = &mut self.actors[i];
        if inp.rotate_pressed { a.build_rot = (a.build_rot + 1) & 3; }
        if inp.cycle_material { a.build_mat = next_mat(&a.res, a.build_mat, false).unwrap_or(RES[(a.build_mat as usize + 1) % 3]); }
    }
    fn aim_build(&self, i: usize, k: PieceKind) -> pal_build::Placement {
        let a = &self.actors[i]; self.build.target_moving(a.placement.as_ref(), a.mv.eye(), a.mv.yaw, a.mv.pitch, a.mv.pos, a.mv.vel, k, a.build_rot, &self.phys)
    }
    pub(crate) fn build_update(&mut self, i: usize) {
        let Some(k) = self.actors[i].build_piece else { return };
        let mut t = self.aim_build(i, k);
        let a = &mut self.actors[i];
        a.press_t += DT; if a.input.fire_pressed { a.place_cd = 0.0; a.press_t = 0.0; a.next_slot = None }
        a.fire_buf = 0.0; let look = vec2(a.mv.yaw, a.mv.pitch);
        if let Some((slot, from)) = &mut a.next_slot { if slot.kind == k && vec2(math::wrap_angle(look.x - from.x), look.y - from.y).length() < TURNED { *slot = t.key } }
        let click = a.press_t < CLICK && a.next_slot.is_some_and(|n| n.0 == t.key);
        if a.input.fire && !a.fire_lock || a.input.fire_pressed {
            if a.place_cd <= 1e-4 && !click {
                let mat = next_mat(&a.res, a.build_mat, true); let id = i as ActorId;
                let placed = match mat { Some(m) if t.valid => self.build.place_as(&t, m, id, self.actors[i].bot, &mut self.phys).map(|p| (p, m)), _ => None };
                if let Some((piece, res)) = placed {
                    let piece = if self.ghost() { self.ghost_placed(piece) } else { piece };
                    let pos = BuildWorld::placement_xform(&t).w_axis.truncate();
                    let a = &mut self.actors[i]; a.res[res as usize] -= PIECE_COST; a.build_mat = res; a.place_cd = TURBO; a.begin(ActionKind::PlacePiece, 0.2);
                    self.events.push(GameEvent::PiecePlaced { actor: id, piece, kind: k, res, pos });
                    t = self.aim_build(i, k); self.actors[i].next_slot = Some((t.key, look)); // the preview already shows the next free slot
                } else if self.actors[i].input.fire_pressed { self.events.push(GameEvent::BuildDenied { actor: id }) }
            }
        }
        let a = &mut self.actors[i];
        t.valid &= next_mat(&a.res, a.build_mat, true).is_some();
        a.placement = Some(t);
    }

    pub(crate) fn damage_piece(&mut self, id: u32, dmg: f32, pos: Vec3) {
        let Some(p) = self.build.pieces.get(&id) else { return };
        self.events.push(GameEvent::PieceHit { piece: id, pos, res: p.res });
        let gone = self.build.damage(id, dmg, &mut self.phys);
        self.on_pieces_destroyed(gone);
    }
    pub(crate) fn on_pieces_destroyed(&mut self, gone: Vec<pal_build::Destroyed>) {
        for d in gone { self.events.push(GameEvent::PieceDestroyed { piece: d.id, kind: d.kind, res: d.res, pos: d.center, half: d.half }); self.wake(d.center, d.half); }
    }

    // ---------------- editing ----------------
    /// Own or mate's piece under the crosshair, looking through cells that are already open.
    fn edit_target(&self, i: usize) -> Option<u32> {
        let (o, d, _) = self.aim_ray(i); let eye = self.actors[i].mv.eye(); let me = i as ActorId;
        let own = |id: u32| self.our_piece(me, id);
        let first = self.phys.raycast(o, d, EDIT_REACH, |_| false);
        if let Some(RayHit { owner: Owner::Piece(id), .. }) = first { if own(id) { return Some(id) } }
        let limit = first.map_or(EDIT_REACH, |h| h.t);
        let ids: Vec<u32> = self.phys.overlap_owners(eye - EDIT_REACH, eye + EDIT_REACH).into_iter().filter_map(|w| match w { Owner::Piece(id) if own(id) => Some(id), _ => None }).collect();
        if let Some(id) = self.build.edit_aim(ids.iter().copied(), o, d, limit) { return Some(id) }
        // Nothing of ours under the crosshair, and he does not look at somebody else's wall: of the pieces he built himself in front of him the one just built, else the nearest to it.
        if matches!(first, Some(RayHit { owner: Owner::Piece(_), .. })) { return None }
        let mine = ids.into_iter().filter(|id| self.build.pieces.get(id).is_some_and(|p| p.owner == me));
        self.build.edit_beside(mine, o, d, EDIT_REACH, |id, q| { let v = q - o; let l = v.length(); self.phys.raycast(o, v / l.max(1e-3), l - 0.05, |w| w == Owner::Piece(id)).is_none() })
    }
    pub(crate) fn edit_start(&mut self, i: usize) {
        let id = i as ActorId;
        let Some((piece, mask)) = self.edit_target(i).and_then(|p| Some((p, self.build.pieces.get(&p)?.mask))) else { self.events.push(GameEvent::BuildDenied { actor: id }); return };
        let a = &mut self.actors[i];
        a.reload_want = false; a.fire_buf = 0.0; a.edit_look = vec2(a.mv.yaw, a.mv.pitch); a.edit = Some(EditSession { piece, mask, drag: None, hover: None }); a.begin(ActionKind::EditPiece, 0.18);
        self.events.push(GameEvent::EditStart { actor: id });
    }
    pub(crate) fn edit_update(&mut self, i: usize) {
        let Some(mut e) = self.actors[i].edit.take() else { return }; let id = i as ActorId;
        let Some(p) = self.build.pieces.get(&e.piece) else { return self.edit_over(i) }; let key = p.key;
        let c = vec3(key.cell.x as f32 + 0.5, 0.0, key.cell.z as f32 + 0.5) * GRID + Vec3::Y * (key.cell.y as f32 + 0.5) * GRID_H;
        if c.distance(self.actors[i].mv.eye()) > EDIT_REACH + 4.0 { return self.edit_over(i) }
        let (o, d, _) = self.aim_ray(i); let a = &mut self.actors[i]; let inp = a.input;
        let look = vec2(a.mv.yaw, a.mv.pitch); let from = std::mem::replace(&mut a.edit_look, look);
        a.fire_buf = 0.0;
        let was = e.mask;
        if inp.ads && !a.prev.ads { e.mask = 0; e.drag = None; }
        e.hover = self.build.edit_pick(e.piece, o, d);
        if inp.fire_pressed { if let Some(h) = e.hover { e.drag = Some(e.mask >> h & 1 == 0) } }
        if let Some(on) = e.drag {
            // a fast flick may cross several cells within one tick: sample along the way
            let turn = vec2(math::wrap_angle(look.x - from.x), look.y - from.y); let n = if inp.fire_pressed { 1 } else { ((turn.length() / 0.06).ceil() as i32).clamp(1, 12) };
            for k in 1..=n {
                let back = turn * (1.0 - k as f32 / n as f32); let cell = if k == n { e.hover } else { self.build.edit_pick(e.piece, o, math::look_dir(look.x - back.x, look.y - back.y)) };
                if let Some(h) = cell { if on { e.mask |= 1 << h } else { e.mask &= !(1 << h) } }
            }
        }
        if !inp.fire { e.drag = None }
        if e.mask != was { self.events.push(GameEvent::EditSelect { actor: id }) }
        self.actors[i].edit = Some(e);
    }
    /// Confirmed, or the piece is gone or out of reach: back to the gun or the piece that was in the hand before.
    /// A trigger still held from dragging must neither fire nor build; a fresh press does, immediately.
    pub(crate) fn edit_over(&mut self, i: usize) { let a = &mut self.actors[i]; a.edit = None; a.action.kind = ActionKind::None; a.fire_lock = !a.input.fire_pressed; }
    pub(crate) fn edit_confirm(&mut self, i: usize) {
        let Some(e) = self.actors[i].edit.clone() else { return }; let id = i as ActorId;
        let Some(p) = self.build.pieces.get(&e.piece) else { return self.edit_over(i) };
        let (kind, old) = (p.key.kind, p.mask); let pos = self.build.xform(e.piece).w_axis.truncate();
        if e.mask != old && (!BuildWorld::edit_legal(kind, e.mask) || !self.build.apply_edit(e.piece, e.mask, &mut self.phys)) { self.events.push(GameEvent::BuildDenied { actor: id }); return }
        if e.mask != old && !self.actors[i].bot { self.build.keep(e.piece) }
        if self.ghost() && e.mask != old { let t = self.tick; self.net.ops.push((t, net::BuildOp::Edited { piece: e.piece, was: old })) }
        self.edit_over(i);
        self.events.push(GameEvent::EditConfirm { actor: id, pos });
    }
}

/// `keep`: the current material if affordable, else the next affordable one. Otherwise always moves on.
pub(crate) fn next_mat(res: &[u32; 3], cur: Resource, keep: bool) -> Option<Resource> {
    (if keep { 0 } else { 1 }..if keep { 3 } else { 4 }).map(|k| RES[(cur as usize + k) % 3]).find(|r| res[*r as usize] >= PIECE_COST)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn material_fallback() {
        use Resource::*;
        assert_eq!(next_mat(&[10, 0, 50], Wood, true), Some(Wood)); assert_eq!(next_mat(&[9, 0, 50], Wood, true), Some(Metal));
        assert_eq!(next_mat(&[10, 0, 50], Wood, false), Some(Metal)); assert_eq!(next_mat(&[10, 0, 0], Wood, false), Some(Wood)); assert_eq!(next_mat(&[0; 3], Wood, true), None);
    }
}
