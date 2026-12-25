//! What the picture does with an event of the match: what flashes, what is hidden, which fragments fly, where a shot starts.
use super::*;

impl Stage {
    pub fn event(&mut self, e: &GameEvent, cmds: &mut Vec<(u32, bool)>) {
        match *e {
            GameEvent::Damage { target, .. } => if let Some(a) = self.actors.get_mut(target as usize) { a.flash = 1.0 },
            GameEvent::Eliminated { pos, .. } => self.falls.push((pos, self.newest, DROP_WAIT)),
            GameEvent::Land { actor, speed, .. } => if let Some(a) = self.actors.get_mut(actor as usize) { a.land = speed },
            GameEvent::ObjectDestroyed { object, .. } => { cmds.push((object, false)); self.shaking.retain(|s| *s != object) }
            GameEvent::HarvestHit { .. } => self.shake_scan = 0.5,
            // the roof of a fuel stop trembles before it falls; from here on the island's own copy is hidden and the sandbox draws the pieces
            GameEvent::Sandbox(pal_core::sandbox::SandboxEvent::RoofBreak { .. }) => self.shake_scan = 0.5,
            GameEvent::PiecePlaced { piece, .. } => { self.placed.insert(piece, 0.0); }
            GameEvent::PieceDestroyed { piece, .. } => { self.placed.remove(&piece); self.worn.remove(&piece); }
            _ => {}
        }
    }

    /// The Courier leaves: what was broken while everybody waited is shown again, and nothing that was built then is remembered.
    pub fn depart(&mut self, sim: &pal_sim::Sim, cmds: &mut Vec<(u32, bool)>) {
        cmds.extend(sim.restored.iter().map(|o| (*o, true))); self.placed.clear(); self.worn.clear();
    }

    /// True when the visible feet play this footstep instead of the simulation's event.
    pub fn owns_step(&mut self, e: &GameEvent) -> bool { let GameEvent::Footstep { actor, surface, loud, .. } = *e else { return false }; let Some(v) = self.actors.get_mut(actor as usize) else { return false }; let known = v.step.is_some(); v.step = Some((surface, loud)); v.stepping && known }

    /// Mesh fragments for a broken part of a house or a piece of furniture. None for everything that has no fragments: use the plain event.
    pub fn fragments(&self, e: &GameEvent, blasts: &[Vec3], m: &Match, a: &Assets) -> Option<(pal_fx::Shatter, Vec<pal_fx::Chunk>)> {
        let GameEvent::ObjectDestroyed { object, pos, half, surface } = *e else { return None }; let o = a.world.objects.get(object as usize)?; let kit = a.reg.asset(o.mesh).name.strip_prefix("kit/").and_then(|n| n.split_once('/'));
        let tint = lin([o.tint[0], o.tint[1], o.tint[2]]).extend(1.0); let tint2 = Instance::new(Mat4::IDENTITY).tint2;
        let own = m.extra.living.as_ref().map(|l| l.live.bits(&a.world, &a.reg, object)).unwrap_or_default();
        let list: Vec<_> = if !own.is_empty() { own.into_iter().map(|b| pal_fx::Chunk { mesh: b.mesh, pos: b.pos, rot: b.rot, half: b.half, mass: b.mass, tint, tint2 }).collect() } else if let Some((style, part)) = kit { pal_props::kit::breakage::debris(style, part).into_iter().filter_map(|c| { let mesh = a.reg.get(&c.mesh)?; let b = a.reg.asset(mesh); Some(pal_fx::Chunk { mesh, pos: o.pos + o.rot * (c.pos * o.scale), rot: o.rot * c.rot, half: (b.max - b.min) * 0.5, mass: c.mass, tint, tint2 }) }).collect() }
            else { vec![] }; if list.is_empty() { return None }
        // The event does not say who did it: a blast in the same tick, else whoever stands close enough to be swinging at it.
        let near = |p: &Vec3, r: f32| p.distance_squared(pos) < r * r;
        let from = blasts.iter().copied().filter(|b| near(b, 14.0)).min_by(|x, y| x.distance_squared(pos).total_cmp(&y.distance_squared(pos))).or_else(|| m.sim.actors.iter().filter(|x| x.alive).map(|x| x.mv.pos + Vec3::Y * 1.2).filter(|p| near(p, 5.0)).min_by(|x, y| x.distance_squared(pos).total_cmp(&y.distance_squared(pos))));
        let floor = m.sim.phys.raycast(pos, Vec3::NEG_Y, half.y + 1.5, |_| false).map(|h| h.pos.y); Some((pal_fx::Shatter { pos, half, surface, from, floor }, list))
    }

    /// Flash and tracers start at the muzzle that is drawn, not at the simulation's idealised one.
    pub fn refine(&self, e: &mut GameEvent, a: &Assets) {
        if let GameEvent::Shot { actor, item, muzzle: p, .. } | GameEvent::Tracer { actor, item, from: p, .. } = e {
            let Some(vis) = self.actors.get(*actor as usize) else { return }; let Some((mesh, x)) = vis.prev_item else { return };
            if vis.visible && a.ids.items[*item as usize] == Some(mesh) { *p = x.transform_point3(crate::assets::weapon_sockets(*item).muzzle) }
        }
    }
}
