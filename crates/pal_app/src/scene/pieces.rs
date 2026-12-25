//! What players build: the pieces, the preview of the next one, its guide lines.
use super::*;

impl Stage {
    pub(super) fn pieces(&mut self, m: &Match, cam: &Camera, v: &View, dt: f32, fx: &mut Fx, out: &mut FrameScene) {
        for t in self.placed.values_mut() { *t += dt } self.placed.retain(|_, t| *t < 20.0);
        let b = &m.sim.build; let me = m.me(); let editing = me.edit.as_ref().map(|e| e.piece);
        // in the order of their ids: the map has another order in every process, and dust draws its chance from it
        let mut all: Vec<_> = b.pieces.values().collect(); all.sort_unstable_by_key(|p| p.id);
        for p in all {
            let now = BuildWorld::wear_stage(p); if self.worn.insert(p.id, now).is_some_and(|old| now > old) { if let Some((c, half)) = b.bounds(p.id) { fx.piece_worn(p.res, c, half, now, cam) } }
            let x = b.drawn(p); let c = x.w_axis.truncate(); if c.distance_squared(cam.pos) > 520.0 * 520.0 || !v.sees(c + Vec3::Y * 2.0, 30.0) { continue }
            let mut i = Instance::new(x);
            // Solid within a fifth of a second so it reads as cover at once; the last details finish with real construction progress.
            let pop = self.placed.get(&p.id).map_or(1.0, |t| math::smoothstep(0.0, pal_build::ASSEMBLE_SECS, *t));
            let expect = p.max_hp * math::lerp(0.45, 1.0, p.built); i.fx = vec4((0.25 + 0.6 * pop + 0.15 * p.built).min(1.0), if editing == Some(p.id) { 3.0 } else { 0.0 }, (1.0 - p.hp / expect.max(1.0)).clamp(0.0, 1.0), p.hit_flash.clamp(0.0, 1.0));
            let veil = if m.rig_view { m.rig.veil(p.id) } else { 0.0 }; if veil > 0.0 { i.fx.z = -veil }
            out.instances.push((b.mesh_of(p), i)); if let Some((mesh, at)) = b.legs_mesh(p) { for at in at.into_iter().flatten() { let mut j = Instance::new(at); j.fx = i.fx; j.fx.x = (i.fx.x * 1.6).min(1.0); /* from the ground up */ out.instances.push((mesh, j)) } }
            if p.built < 1.0 && c.distance_squared(cam.pos) < 45.0 * 45.0 { let (half, up) = match p.key.kind { PieceKind::Wall => { let q = (x.x_axis * 2.5).truncate().abs(); (vec3(q.x.max(0.12), 2.0, q.z.max(0.12)), 2.0) } PieceKind::Floor => (vec3(2.5, 0.12, 2.5), 0.1), _ => (vec3(2.5, 2.0, 2.5), 2.0) }; fx.emitter(key(8, p.id), Emitter::Building { half, res: p.res }, c + Vec3::Y * up) }
        }
        // Hologram follows this frame's view, not last tick's; the sim re-derives the same placement from the same angles on click.
        if let (Some(kind), None, true) = (me.build_piece, &me.edit, m.view_of == ME && me.alive) {
            let pl = if m.live_view() { let p = m.pose(0); b.target_moving(me.placement.as_ref(), p.pos + (me.mv.eye() - me.mv.pos), m.yaw, m.pitch, p.pos, me.mv.vel, kind, me.build_rot, &m.sim.phys) } else if let Some(p) = me.placement { p } else { return };
            // Still aiming at the piece that stands there: no red copy over it. The preview comes back with the next free place.
            if !pl.valid && b.slots.contains_key(&pl.key) { return }
            let mut i = Instance::new(b.preview_xform(&pl, &m.sim.phys)); i.fx.y = if pl.valid && me.res.iter().any(|r| *r >= pal_build::PIECE_COST) { 1.0 } else { 2.0 }; out.instances.push((b.preview(&pl, &m.sim.phys), i)); for (line, at) in b.guides(&pl, cam, v.tx / v.ty, &m.sim.phys).into_iter().flatten() { let mut j = Instance::new(at); j.fx.y = i.fx.y; out.instances.push((line, j)) }
            // A wall too low to hide behind: show the level above it as well.
            let pay = me.res.iter().map(|r| r / pal_build::PIECE_COST).sum(); if let Some(up) = b.cover_above(&pl, me.mv.pos, pay) { let mut j = Instance::new(BuildWorld::placement_xform(&up)); j.fx.y = i.fx.y; out.instances.push((b.ghost(kind), j)) }
        }
    }
}
