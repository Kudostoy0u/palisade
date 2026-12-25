//! One posed figure as meshes: body, hair, cape, what he holds, what is on his back. The lobby uses it too.
use super::*;

pub fn held_mesh(a: &Assets, ac: &pal_sim::Actor) -> Option<MeshId> {
    if !ac.alive || matches!(ac.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide | MoveMode::Dead) || ac.seat.is_some_and(|s| s.role == SeatRole::Driver) { return None }
    if ac.action.kind == ActionKind::Throw && ac.action.t >= pal_character::THROW_RELEASE_T * ac.action.dur { return None } // it has left the hand (ANI-001)
    let k = if ac.build_piece.is_some() || ac.edit.is_some() { ItemKind::BuildPlan } else if ac.selected == 0 { ItemKind::Pickaxe } else { ac.held()? }; if k == ItemKind::Pickaxe { a.ids.racks.pickaxe(ac.outfit, &ac.wear) } else { a.ids.items[k as usize] }
}

/// Body, held item and backpack for one posed character (shared with the lobby).
pub fn submit_actor(vis: &mut ActorVis, outfit: u8, item: Option<MeshId>, a: &Assets, root: Mat4, prev: Mat4, fx: Vec4, out: &mut FrameScene) {
    let Some(mesh) = a.ids.outfits.get(outfit as usize % pal_character::OUTFITS_READY).copied().flatten() else { return };
    let mesh = if vis.seated { a.ids.seated.get(outfit as usize % pal_character::OUTFITS_READY).copied().flatten().unwrap_or(mesh) } else { mesh };
    // a back piece lies on a body without the outfit's own back gear; people in seats wear none
    let back = if vis.detail < 2 && !vis.seated { a.ids.racks.backs.worn(outfit, &vis.wear) } else { None }; let mesh = back.map_or(mesh, |worn| worn.body);
    let base = out.bones.len() as u32; out.bones.extend_from_slice(&vis.anim.palette); out.prev_bones.extend_from_slice(&vis.anim.prev_palette);
    // the body under a back piece has no moving hair of its own
    let hair = if back.is_none() { crate::connect::hair::submit(&vis.hair, a, outfit, out) } else { None }; let (mesh, joints) = hair.unwrap_or((mesh, JN as u32));
    let mut inst = Instance::new(root); inst.prev = prev; inst.fx = fx; inst.fx.y = crate::connect::colours::code(outfit, &vis.wear); let body = crate::connect::cape::body(&vis.cape, a.cape.as_ref()).unwrap_or(mesh); out.skinned.push(SkinnedInstance { mesh: body, inst, bone_base: base, bone_count: joints }); crate::connect::cape::submit(&vis.cape, a.cape.as_ref(), inst, out);
    if let Some(m) = item { let x = root * vis.anim.weapon_xform(); let mut i = Instance::new(x); i.prev = vis.prev_item.filter(|p| p.0 == m).map_or(x, |p| p.1); i.fx.x = fx.x; i.fx.y = a.ids.racks.paint(m, outfit, &vis.wear); i.fx.z = fx.z; let same = vis.prev_item.is_some_and(|p| p.0 == m); vis.prev_item = Some((m, x)); if !same { vis.prev_parts = Default::default() }
        // while a part moves, and close up, a gun is drawn in pieces instead of whole; body and pieces together are the whole gun, so nobody sees the change
        let gun = if vis.detail == 0 && vis.anim.gun_apart() { a.ids.guns.iter().zip(&a.ids.items).find_map(|(g, i)| g.as_ref().filter(|_| *i == Some(m))) } else { None };
        if let Some(g) = gun { let whole = vis.prev_parts.iter().all(Option::is_none); out.instances.push((g.body, i));
            for ((id, p), was) in g.parts.iter().zip(vis.anim.gun_parts()).zip(vis.prev_parts.iter_mut()) { let Some(id) = id else { continue }; let y = x * p.xf; let mut j = i; j.xform = y; j.prev = was.unwrap_or(if whole && same { i.prev } else { y }); *was = p.shown.then_some(y); if p.shown { out.instances.push((*id, j)) } } }
        else { vis.prev_parts = Default::default(); out.instances.push((m, i)) } } else { vis.prev_item = None; vis.prev_parts = Default::default() }
    // what appears with a gesture: staff, cup, rope
    for p in vis.anim.emote_props() { if let Some(id) = a.reg.get(p.mesh) { let mut i = Instance::new(root * p.at); i.prev = prev * p.at; i.fx.x = fx.x; i.fx.z = fx.z; out.instances.push((id, i)) } }
    vis.prev_pack = back.and_then(|worn| worn.piece).map(|piece| { let x = root * vis.anim.joints[J::Chest as usize] * backs::seat(piece); a.ids.racks.backs.draw(piece, x, vis.prev_pack.unwrap_or(x), fx, vis.own_back.as_ref(), out); x });
}
