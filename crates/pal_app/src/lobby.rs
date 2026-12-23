//! Menu backdrop: the player's character, live, in front of a parked Courier on the island.
use crate::{assets::*, play::open_spot, scene::*};
use pal_core::{phys::*, scene::*, *};

pub struct Lobby { vis: ActorVis, spot: Vec3, yaw: f32, seq: u32, act_t: f32, action: ActionKind, next_fidget: f32, rng: math::Rng, sway: Vec2, turn: f32 }
/// Level, dry ground near the world's lobby point where nothing stands around the character, in front of the camera or on the parked Courier.
/// The island keeps changing, so the picture must not depend on one fixed point: it once ended up behind crates in a warehouse.
fn clear_spot(a: &Assets, yaw: f32) -> Option<Vec3> {
    let hf = &a.world.terrain.hf; let l = vec2(a.world.lobby.x, a.world.lobby.z); let (f, r) = (math::yaw_dir(yaw), math::yaw_right(yaw)); let (f, r) = (vec2(f.x, f.z), vec2(r.x, r.z));
    // Everything taller than a boot, as circles on the ground.
    let tall: Vec<(Vec2, f32)> = a.world.objects.iter().filter_map(|o| { let p = vec2(o.pos.x, o.pos.z); if p.distance_squared(l) > 360.0 * 360.0 { return None } let b = a.reg.asset(o.mesh); if (b.max.y - b.min.y) * o.scale < 0.5 { return None } Some((p, vec2(b.max.x.max(-b.min.x), b.max.z.max(-b.min.z)).length() * o.scale)) }).collect();
    let free = |c: Vec2, r: f32| !tall.iter().any(|t| t.0.distance_squared(c) < (r + t.1) * (r + t.1));
    let level = |c: Vec2, r: f32, d: f32| { let h = hf.height(c.x, c.y); h > 1.2 && (0..8).all(|i| { let q = c + Vec2::from_angle(i as f32 * 0.785) * r; (hf.height(q.x, q.y) - h).abs() < d }) };
    (0..2200).map(|i| l + Vec2::from_angle(i as f32 * 2.39996) * ((i as f32).sqrt() * 6.4)).find(|p| {
        let p = *p; level(p, 3.0, 0.5) && level(p - f * 21.0 + r * 9.0, 9.0, 1.6) && free(p + f * 1.5, 4.5) && free(p + f * 5.0, 2.5) && free(p - f * 9.0 + r * 4.0, 4.0) && free(p - f * 21.0 + r * 9.0, 9.0) }).map(|p| vec3(p.x, hf.height(p.x, p.y), p.y))
}

impl Lobby {
    pub fn new(a: &Assets) -> Lobby {
        let yaw = 0.9; if let Some(spot) = clear_spot(a, yaw) { return Lobby::at(spot) } crate::warn!("lobby", "no clear ground near the lobby point");
        // Terrain-only physics is enough here.
        let hf = &a.world.terrain.hf; let l = a.world.lobby; let spot = if l.y > 0.3 { vec3(l.x, hf.height(l.x, l.z), l.z) } else { open_spot(&PhysWorld::new(HeightField { n: hf.n, spacing: hf.spacing, origin: hf.origin, h: hf.h.clone() }), vec2(l.x, l.z)) };
        Lobby::at(spot)
    }
    fn at(spot: Vec3) -> Lobby {
        Lobby { vis: ActorVis::lobby(), spot, yaw: 0.9, seq: 0, act_t: 1.0, action: ActionKind::None, next_fidget: 3.0, rng: math::Rng::new(5), sway: Vec2::ZERO, turn: 0.0 }
    }
    /// The hull origin is its centre: rest the belly on the ground.
    fn park(&self, a: &Assets, p: Vec3, yaw: f32, out: &mut FrameScene) {
        let Some(m) = a.ids.courier else { return }; let y = a.world.terrain.hf.height(p.x, p.z) - a.reg.asset(m).min.y; let x = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), vec3(p.x, y, p.z)); out.instances.push((m, Instance::new(x)));
        if let Some(r) = a.ids.rotor { for (i, h) in pal_gear::COURIER_HUBS.iter().enumerate() { out.instances.push((r, Instance::new(x * Mat4::from_translation(*h) * Mat4::from_rotation_y(0.4 + i as f32)))) } }
    }
    pub fn celebrate(&mut self) { self.action = ActionKind::Celebrate; self.act_t = 0.0; self.seq += 1; self.next_fidget = 7.0; self.turn = 0.0 }
    /// Returns the menu camera. `mouse` in -1..1 gives gentle parallax.
    pub fn build(&mut self, a: &Assets, outfit: u8, mouse: Vec2, dt: f32, time: f32, out: &mut FrameScene) -> Camera {
        self.next_fidget -= dt; self.act_t = (self.act_t + dt / 2.2).min(1.0);
        if self.next_fidget <= 0.0 { self.next_fidget = self.rng.range(9.0, 15.0); self.action = ActionKind::Celebrate; self.act_t = 0.0; self.seq += 1 }
        if self.act_t >= 1.0 { self.action = ActionKind::None }
        self.sway = self.sway.lerp(mouse.clamp(Vec2::NEG_ONE, Vec2::ONE), 1.0 - (-3.0 * dt).exp());
        let hf = &a.world.terrain.hf; let face = self.yaw + (time * 0.35).sin() * 0.05; let root = Mat4::from_translation(self.spot) * Mat4::from_rotation_y(face); let inv = root.inverse();
        let ai = AnimInput { mode: MoveMode::Ground, yaw: face, aim_pitch: 0.04, grounded: true, hold: if self.action == ActionKind::None { Hold::Pickaxe } else { Hold::Empty }, action: self.action, action_t: self.act_t, action_seq: self.seq, ..Default::default() };
        self.vis.anim.update(&ai, dt.min(0.1), 0, &|x, z| { let w = root.transform_point3(vec3(x, 0., z)); inv.transform_point3(vec3(w.x, hf.height(w.x, w.z), w.z)).y });
        let item = if self.action == ActionKind::None { a.ids.items[ItemKind::Pickaxe as usize] } else { None };
        submit_actor(&mut self.vis, outfit, item, a, root, root, vec4(1., 0., 0., 0.), out); self.vis.after_draw(root);
        let f = math::yaw_dir(self.yaw); let r = math::yaw_right(self.yaw); let put = |out: &mut FrameScene, m: Option<MeshId>, p: Vec3, yaw: f32| if let Some(m) = m { let y = hf.height(p.x, p.z); out.instances.push((m, Instance::new(Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), vec3(p.x, y, p.z))))) };
        self.park(a, self.spot - f * 21.0 + r * 9.0, self.yaw + 0.75, out); put(out, a.ids.chest_closed, self.spot - f * 1.3 - r * 1.6, self.yaw + 0.35); put(out, a.ids.ammo_box, self.spot - f * 1.9 - r * 0.5, self.yaw - 0.3);
        out.lights.push(PointLight { pos: self.spot - f * 0.7 - r * 1.6 + Vec3::Y * 0.7, radius: 3.0, color: vec3(1.0, 0.55, 0.16) * 1.6 });
        // Character sits right of centre; menus live on the left.
        let cam_yaw = self.yaw + std::f32::consts::PI + self.sway.x * -0.05; let dist = 4.7; let target = self.spot + Vec3::Y * (0.98 - self.sway.y * 0.04) + math::yaw_right(cam_yaw) * -1.05;
        let mut pos = target - math::yaw_dir(cam_yaw) * dist + Vec3::Y * 0.22; pos.y = pos.y.max(hf.height(pos.x, pos.z) + 0.35); let (y, p) = math::dir_to_yaw_pitch((target - pos).normalize());
        Camera { pos, rot: math::look_rot(y, p), fov_y: 0.62, near: 0.08 }
    }
}
