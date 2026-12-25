//! Loot, chests, projectiles, supply crates, the Courier, and objects that shake while somebody works on them.
use super::*;

const CHUTE_Y: f32 = 1.2;

impl Stage {
    pub(super) fn loot(&mut self, m: &Match, a: &Assets, cam: &Camera, v: &View, time: f32, fx: &mut Fx, out: &mut FrameScene) {
        self.newest = m.sim.pickups.iter().map(|p| p.id).max().unwrap_or(0).max(self.newest);
        for p in &m.sim.pickups {
            if self.falls.iter().any(|f| p.id > f.1 && p.pos.distance_squared(f.0) < 16.0) || m.staged && p.pos.distance_squared(m.viewed().mv.pos) < 49.0 { continue }
            let pos = if p.resting { p.pos } else { m.lag(p.pos, p.vel) }; let d2 = pos.distance_squared(cam.pos); if d2 > 110.0 * 110.0 || !v.sees(pos, 1.2) { continue }
            let ph = p.id as f32 * 1.7; let bob = if p.resting { (time * 2.1 + ph).sin() * 0.06 + 0.34 } else { 0.2 }; let k = if p.stack.item.is_gun() { 1.15 } else if p.stack.item.is_ammo_or_res() { 1.3 } else { 1.4 };
            let x = trs(pos + Vec3::Y * bob, Quat::from_rotation_y(time * 0.9 + ph) * Quat::from_rotation_x(if p.stack.item.is_gun() { 0.22 } else { 0.0 }), k);
            self.moving(Key::Pickup(p.id), a.ids.items[p.stack.item as usize], x, out, |_| {});
            if !p.stack.item.is_ammo_or_res() { fx.emitter(key(1, p.id), Emitter::Pickup(p.stack.rarity), pos) }
        }
        for c in &m.sim.chests {
            let d2 = c.pos.distance_squared(cam.pos); if d2 > 220.0 * 220.0 || !v.sees(c.pos, 1.5) { continue }
            let mesh = if c.ammo { a.ids.ammo_box } else if c.bonded { if c.opened { a.ids.bonded_open } else { a.ids.bonded_closed } } else if c.opened { a.ids.chest_open } else { a.ids.chest_closed }; let Some(mesh) = mesh else { continue };
            if c.ammo && c.opened { continue } // spent ammo boxes are cleared away
            out.instances.push((mesh, Instance::new(trs(c.pos, Quat::from_rotation_y(c.yaw), 1.0))));
            if !c.opened && !c.ammo && d2 < 40.0 * 40.0 { fx.emitter(key(2, c.id), Emitter::Chest, c.pos); }
        }
        for p in &m.sim.projectiles {
            let pos = m.lag(p.pos, p.vel); let dir = p.vel.normalize_or(Vec3::NEG_Z); let (yaw, pitch) = math::dir_to_yaw_pitch(dir);
            let (mesh, q) = match p.item { ItemKind::Launcher => (a.ids.rocket, math::look_rot(yaw, pitch)), ItemKind::DrumLauncher => (a.ids.charge, math::look_rot(yaw, pitch)), k if k.class() == ItemClass::Throwable => (a.ids.items[k as usize], Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-p.fuse * 9.0)), _ => continue };
            self.moving(Key::Shot(p.id), mesh, trs(pos, q, 1.0), out, |_| {}); if p.item == ItemKind::Launcher { out.lights.push(PointLight { pos: pos - dir * 0.6, radius: 6.0, color: vec3(1.0, 0.5, 0.2) * 6.0 }) }
        }
        for s in &m.sim.supplies {
            if s.opened { continue } let pos = m.supply_pos(s); let sway = if s.landed { Quat::IDENTITY } else { Quat::from_rotation_z((time * 0.9 + s.id as f32).sin() * 0.07) * Quat::from_rotation_x((time * 0.7).cos() * 0.05) } * Quat::from_rotation_y(s.id as f32 * 1.3);
            self.moving(Key::Supply(s.id), a.ids.crate_, trs(pos, sway, 1.0), out, |_| {}); if !s.landed { self.moving(Key::Chute(s.id), a.ids.chute, trs(pos + sway * (Vec3::Y * CHUTE_Y), sway, 1.0), out, |_| {}) }
            fx.emitter(key(3, s.id), Emitter::Supply, pos);
        }
    }

    pub(super) fn vehicles(&mut self, m: &Match, a: &Assets, time: f32, fx: &mut Fx, out: &mut FrameScene) {
        let t = &m.sim.transport; let wait = m.sim.waiting_courier(); if !t.active && wait.is_none() { return } let (pos, yaw) = wait.unwrap_or_else(|| (m.transport_pos(), t.yaw())); // it hangs in sight while everybody waits
        let x = trs(pos, Quat::from_rotation_y(yaw) * Quat::from_rotation_z((time * 0.6).sin() * 0.02) * Quat::from_rotation_x(-0.03 + (time * 0.43).sin() * 0.012), 1.0);
        self.moving(Key::Courier, a.ids.courier, x, out, |_| {});
        fx.emitter(key(4, 0), Emitter::Rotor(5.2), pos);
        for (i, hub) in pal_gear::COURIER_HUBS.iter().enumerate() { let s = if i == 0 { 1.0 } else { -1.0 }; let q = Mat4::from_rotation_y(s * (time * 31.0) % std::f32::consts::TAU); self.moving(Key::Rotor(i as u8), a.ids.rotor, x * pal_gear::props::rotor_mount(*hub) * q, out, |_| {}) }
    }

    /// Objects being harvested wobble: hide the static copy and draw a moving one until it settles.
    pub(super) fn objects(&mut self, m: &Match, a: &Assets, dt: f32, time: f32, out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        if self.shake_scan > 0.0 { self.shake_scan -= dt; for (i, o) in m.sim.objects.iter().enumerate() { if o.shake > 0.01 && o.alive && !self.shaking.contains(&(i as u32)) { self.shaking.push(i as u32); cmds.push((i as u32, false)) } } }
        let w = &a.world.objects;
        self.shaking.retain(|&i| {
            let st = &m.sim.objects[i as usize]; if !st.alive { return false } let at = m.extra.placed(&a.world, i, m.alpha); if st.shake <= 0.01 { if at.is_none() { cmds.push((i, true)) } return false }
            let o = &w[i as usize]; let k = st.shake.min(1.0) * 0.03; let q = Quat::from_rotation_x((time * 47.0).sin() * k) * Quat::from_rotation_z((time * 39.0 + 1.0).sin() * k);
            let mut inst = Instance::new({ let (_, p, r) = at.unwrap_or((o.mesh, o.pos, o.rot)); trs(p, q * r, o.scale) }); inst.tint = lin([o.tint[0], o.tint[1], o.tint[2]]).extend(1.0); inst.fx.z = (1.0 - st.hp / (o.harvest.map_or(1.0, |h| h.hp).max(1.0) * m.sim.wall_strength(i))).clamp(0.0, 1.0) * 0.6; /* walls are stronger without building */ out.instances.push((at.map_or(o.mesh, |a| a.0), inst)); true
        });
    }
}
