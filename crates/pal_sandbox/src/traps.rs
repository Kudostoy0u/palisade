//! A one-shot plate. Local Y always points out of the mounting surface.
use crate::*;
use pal_core::phys::Owner;

pub(super) const LIMIT: usize = 128;
pub(super) struct Trap {
    pos: Vec3,
    rot: Quat,
    support: Owner,
    owner: ActorId,
    arm: f32,
    fired: Option<f32>,
}

impl Trap {
    fn supported(&self, sim: &Sim, offset: Vec3) -> bool {
        let n = self.rot * Vec3::Y;
        sim.phys.raycast(self.pos + self.rot * offset + n * 0.15, -n, 0.25, |_| false)
            .is_some_and(|hit| hit.owner == self.support && hit.nrm.dot(n) > 0.9)
    }

    fn tick(&mut self, sim: &mut Sim) -> bool {
        if self.owner == ActorId::MAX { return true }
        if let Some(t) = &mut self.fired {
            *t += DT;
            return *t < 0.42
        }
        if !self.supported(sim, Vec3::ZERO) { return false }
        self.arm -= DT;
        if self.arm > 0.0 { return true }
        let origin = self.pos + self.rot * Vec3::Y * 0.1;
        for i in 0..sim.actors.len() {
            let a = &sim.actors[i];
            if !a.alive || a.id == self.owner || sim.mates(a.id, self.owner) || a.mv.mode != MoveMode::Ground { continue }
            let target = a.mv.pos + Vec3::Y * 0.8;
            let local = self.rot.inverse() * (target - self.pos);
            if (0.0..1.55).contains(&local.y) && local.x.abs() < 1.03 && local.z.abs() < 1.03
                && sim.phys.line_clear(origin, target, |_| false)
                && sim.harm(i as u32, Some(self.owner), 90.0, target, Some(ItemKind::SpikeTrap), false) {
                self.fired = Some(0.0);
            }
        }
        true
    }
}

impl Sandbox {
    fn trap_spot(&self, sim: &Sim, a: &Actor, yaw: f32, pitch: f32) -> Option<(Trap, bool)> {
        let hit = sim.phys.raycast(a.mv.eye(), look_dir(yaw, pitch), 5.5, |_| false)?;
        let normal = hit.nrm.normalize_or(Vec3::Y);
        let rot = Quat::from_rotation_arc(Vec3::Y, normal);
        let plate = Trap { pos: hit.pos, rot, support: hit.owner, owner: a.id, arm: 0.7, fired: None };
        let valid = (self.traps.len() < LIMIT || self.traps.iter().any(Option::is_none)) && a.mv.grounded && !matches!(hit.owner, Owner::Prop(_))
            && (normal.y > 0.88 || normal.y.abs() < 0.1)
            && sim.water_level(hit.pos.x, hit.pos.z).is_none_or(|water| hit.pos.y >= water)
            && self.traps.iter().flatten().all(|other| other.pos.distance_squared(hit.pos) > 1.7 * 1.7)
            && [-0.76, 0.76].into_iter().all(|x| [-0.76, 0.76].into_iter().all(|z| plate.supported(sim, vec3(x, 0.0, z))));
        Some((plate, valid))
    }

    pub(super) fn place_trap(&mut self, sim: &mut Sim, i: usize, input: &InputFrame) {
        let Some((plate, true)) = self.trap_spot(sim, &sim.actors[i], input.yaw, input.pitch) else {
            sim.events.push(GameEvent::BuildDenied { actor: i as u32 });
            return
        };
        let a = &mut sim.actors[i];
        let slot = &mut a.slots[a.selected as usize - 1];
        if let Some(stack) = slot {
            stack.count = stack.count.saturating_sub(1);
            if stack.count == 0 { *slot = None }
        }
        self.bodies[i].wait = 0.4;
        if let Some(slot) = self.traps.iter_mut().find(|t| t.is_none()) { *slot = Some(plate) } else { self.traps.push(Some(plate)) }
    }

    pub(super) fn tick_traps(&mut self, sim: &mut Sim) {
        for slot in &mut self.traps {
            if slot.as_mut().is_some_and(|p| !p.tick(sim)) { *slot = None }
        }
    }

    // Keep indices stable when an earlier plate fires. Only the host resolves damage.
    pub(super) fn trap_record(&self, i: usize) -> Told {
        let Some(Some(p)) = self.traps.get(i) else { return Told::default() };
        let n = p.rot * Vec3::Y;
        Told { num: [p.pos.x, p.pos.y, p.pos.z, n.x, n.y, n.z], bits: if p.fired.is_some() { 3 } else { 1 } }
    }

    pub(super) fn hear_trap(&mut self, i: usize, pos: Vec3, normal: Vec3, bits: u8) {
        if self.traps.len() <= i { self.traps.resize_with(i + 1, || None) }
        self.traps[i] = (bits & 1 != 0).then(|| Trap {
            pos, rot: Quat::from_rotation_arc(Vec3::Y, normal.normalize_or(Vec3::Y)),
            support: Owner::Terrain, owner: ActorId::MAX, arm: f32::INFINITY,
            fired: (bits & 2 != 0).then_some(0.1),
        })
    }

    pub(super) fn preview_trap(&self, sim: &Sim, id: ActorId, yaw: f32, pitch: f32, draw: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        let Some(a) = sim.actors.get(id as usize) else { return };
        if a.held() != Some(ItemKind::SpikeTrap) || a.build_piece.is_some() || a.edit.is_some() || a.mv.mode != MoveMode::Ground { return }
        if let Some((p, valid)) = self.trap_spot(sim, a, yaw, pitch) {
            draw(if valid { models::RING } else { models::RING_NO }, p.pos + p.rot * Vec3::Y * 0.04, p.rot, 1.22);
            draw(models::TRAP, p.pos, p.rot, 5.0);
        }
    }

    pub(super) fn draw_traps(&self, eye: Vec3, range: f32, draw: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for p in self.traps.iter().flatten() {
            if p.pos.distance_squared(eye) > range * range { continue }
            draw(models::TRAP, p.pos, p.rot, 5.0);
            if let Some(t) = p.fired {
                let reach = (0.45 + t * 12.0).min(1.0).min((0.42 - t) * 6.0);
                for x in [-0.5, 0.0, 0.5] {
                    for z in [-0.5, 0.0, 0.5] {
                        draw(models::SPIKE, p.pos + p.rot * vec3(x, 0.16, z), p.rot, reach);
                    }
                }
            }
        }
    }
}
