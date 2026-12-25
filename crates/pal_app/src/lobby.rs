//! Menu backdrop: the player's character, live, in front of a parked Courier on the island.
use crate::{assets::*, play::open_spot, scene::*};
use pal_core::{phys::*, scene::*, *};

/// The locker stands behind him and to the side (back, left of him), clear of his legs and whole inside the picture from 3:2 upwards.
const LOCKER: (f32, f32) = (5.3, 2.5);
pub struct Lobby { vis: ActorVis, /** what he wears besides the outfit */ pub wear: Wear, spot: Vec3, yaw: f32, sway: Vec2, /// 1 = a wide sheet covers the left side
    pub aside: f32, room: f32, /// the gesture he performs, and for how many seconds
    emote: Option<(Emote, f32)>, /// the other places of the team
    pub places: crate::lobby_places::Places }
/// Level, dry ground near the world's lobby point where nothing stands around the character, in front of the camera or on the parked Courier.
/// The island keeps changing, so the picture must not depend on one fixed point: it once ended up behind crates in a warehouse.
fn clear_spot(a: &Assets, yaw: f32) -> Option<Vec3> {
    let hf = &a.world.terrain.hf; let l = vec2(a.world.lobby.x, a.world.lobby.z); let (f, r) = (math::yaw_dir(yaw), math::yaw_right(yaw)); let (f, r) = (vec2(f.x, f.z), vec2(r.x, r.z));
    // Everything taller than a boot, as circles on the ground.
    let tall: Vec<(Vec2, f32)> = a.world.objects.iter().filter_map(|o| { let p = vec2(o.pos.x, o.pos.z); if p.distance_squared(l) > 360.0 * 360.0 { return None } let b = a.reg.asset(o.mesh); if (b.max.y - b.min.y) * o.scale < 0.5 { return None } Some((p, vec2(b.max.x.max(-b.min.x), b.max.z.max(-b.min.z)).length() * o.scale)) }).collect();
    let free = |c: Vec2, r: f32| !tall.iter().any(|t| t.0.distance_squared(c) < (r + t.1) * (r + t.1));
    let level = |c: Vec2, r: f32, d: f32| { let h = hf.height(c.x, c.y); h > 1.2 && (0..8).all(|i| { let q = c + Vec2::from_angle(i as f32 * 0.785) * r; (hf.height(q.x, q.y) - h).abs() < d }) };
    // Full grass around his feet and up to the camera: it is the closest ground of the whole game. If no such place is left, any clear one.
    let t = &a.world.terrain; let grass = |c: Vec2| { let (x, z) = (((c.x - hf.origin.x) / hf.spacing).round().max(0.0) as usize, ((c.y - hf.origin.y) / hf.spacing).round().max(0.0) as usize); if x < hf.n { t.tint.get(z * hf.n + x).map_or(0, |v| v[3]) } else { 0 } };
    let lush = |p: Vec2| [Vec2::ZERO, f * 2.0, f * 4.0, r * 2.5, r * -2.5, f * 2.0 + r * 2.0, f * -3.0].iter().all(|o| grass(p + *o) > 190);
    [true, false].into_iter().find_map(|full| (0..2200).map(|i| l + Vec2::from_angle(i as f32 * 2.39996) * ((i as f32).sqrt() * 6.4)).find(|p| {
        let p = *p; (!full || lush(p)) && level(p, 3.0, 0.5) && level(p - f * LOCKER.0 - r * LOCKER.1, 0.8, 0.12) && free(p - f * LOCKER.0 - r * LOCKER.1, 1.3) && level(p - f * 21.0 + r * 9.0, 9.0, 1.6) && free(p + f * 1.5, 4.5) && free(p + f * 5.0, 2.5) && free(p - f * 9.0 + r * 4.0, 4.0) && free(p - f * 21.0 + r * 9.0, 9.0) })).map(|p| vec3(p.x, hf.height(p.x, p.y), p.y))
}

impl Lobby {
    pub fn new(a: &Assets) -> Lobby {
        let yaw = 0.9; if let Some(spot) = clear_spot(a, yaw) { return Lobby::at(spot) } crate::warn!("lobby", "no clear ground near the lobby point");
        // Terrain-only physics is enough here.
        let hf = &a.world.terrain.hf; let l = a.world.lobby; let spot = if l.y > 0.3 { vec3(l.x, hf.height(l.x, l.z), l.z) } else { open_spot(&PhysWorld::new(HeightField { n: hf.n, spacing: hf.spacing, origin: hf.origin, h: hf.h.clone() }), vec2(l.x, l.z)) };
        Lobby::at(spot)
    }
    fn at(spot: Vec3) -> Lobby {
        let mut vis = ActorVis::lobby(); vis.anim.set_menu(true); Lobby { vis, wear: Wear::default(), spot, yaw: 0.9, sway: Vec2::ZERO, aside: 0.0, room: 0.0, emote: None, places: Default::default() }
    }
    /// Where he stands and looks.
    pub fn ground(&self) -> (Vec3, f32) { (self.spot, self.yaw) }
    /// The hull origin is its centre: rest the belly on the ground.
    fn park(&self, a: &Assets, p: Vec3, yaw: f32, out: &mut FrameScene) {
        let Some(m) = a.ids.courier else { return }; let y = a.world.terrain.hf.height(p.x, p.z) - a.reg.asset(m).min.y; let x = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), vec3(p.x, y, p.z)); out.instances.push((m, Instance::new(x)));
        if let Some(r) = a.ids.rotor { for (i, h) in pal_gear::COURIER_HUBS.iter().enumerate() { out.instances.push((r, Instance::new(x * pal_gear::props::rotor_mount(*h) * Mat4::from_rotation_y(0.4 + i as f32)))) } }
    }
    /// The outfit was changed: he squares his shoulders and nods. Never raised arms: they hide the outfit.
    pub fn celebrate(&mut self) { self.vis.anim.menu_react() }
    /// He puts the pickaxe away and performs, a repeating gesture for two rounds; the same one again starts anew. He has no room here for one that walks.
    pub fn perform(&mut self, e: Emote) { if e.ready() && e.lacks_on_home().is_none() { self.emote = Some((e, 0.0)) } }
    /// Starts one of his idle gestures now, by name (captures). False if there is none of that name.
    pub fn gesture(&mut self, name: &str) -> bool { let g = pal_character::MenuGesture::ALL.into_iter().find(|g| g.name() == name); if let Some(g) = g { self.vis.anim.menu_play(g) } g.is_some() }
    /// Returns the menu camera. `mouse` in -1..1 gives gentle parallax.
    pub fn build(&mut self, a: &Assets, outfit: u8, mouse: Vec2, dt: f32, _time: f32, out: &mut FrameScene) -> Camera {
        self.sway = self.sway.lerp(mouse.clamp(Vec2::NEG_ONE, Vec2::ONE), 1.0 - (-3.0 * dt).exp());
        let hf = &a.world.terrain.hf; let face = self.yaw; // he only breathes: no turning on the spot, the pickaxe always in his hands
         let root = Mat4::from_translation(self.spot) * Mat4::from_rotation_y(face); let inv = root.inverse();
        let emote = self.emote.map(|(emote, t)| EmotePose { emote, t, second: false }); let kneels = emote.is_some_and(|p| p.emote.def().crouch);
        let ai = AnimInput { emote, crouch: kneels, mode: MoveMode::Ground, yaw: face, aim_pitch: 0.04, grounded: true, hold: Hold::Pickaxe, action_t: 1.0, ..Default::default() };
        self.vis.anim.set_menu_outfit(outfit); self.vis.anim.update(&ai, dt.min(0.1), 0, &|x, z| { let w = root.transform_point3(vec3(x, 0., z)); inv.transform_point3(vec3(w.x, hf.height(w.x, w.z), w.z)).y });
        let item = a.ids.racks.pickaxe(outfit, &self.wear).filter(|_| !self.vis.anim.performing()); self.vis.wear = self.wear;
        self.emote = self.emote.map(|(e, t)| (e, t + dt.min(0.1))).filter(|(e, t)| !e.def().over(*t) && *t < e.def().enter + 2.0 * e.def().seconds);
        crate::connect::hair::comb_at_home(&mut self.vis, a, outfit, root, dt);
        submit_actor(&mut self.vis, outfit, item, a, root, root, vec4(1., 0., 0., 0.), out); self.vis.after_draw(root);
        let f = math::yaw_dir(self.yaw); let r = math::yaw_right(self.yaw); let put = |out: &mut FrameScene, m: Option<MeshId>, p: Vec3, yaw: f32| if let Some(m) = m { let y = hf.height(p.x, p.z); out.instances.push((m, Instance::new(Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), vec3(p.x, y, p.z))))) };
        self.places.draw(a, self.spot, self.yaw, dt, out);
        self.park(a, self.spot - f * 21.0 + r * 9.0, self.yaw + 0.75, out); let chest = self.spot - f * LOCKER.0 - r * LOCKER.1; put(out, a.ids.chest_closed, chest, self.yaw + 0.35);
        out.lights.push(PointLight { pos: chest + f * 0.6 + Vec3::Y * 0.7, radius: 3.0, color: vec3(1.0, 0.55, 0.16) * 1.6 });
        // The key light: warm, from the front and above, on the side the camera sees; it ends before the lawn behind him.
        out.lights.push(PointLight { pos: self.spot + f * 1.7 + r * 0.9 + Vec3::Y * 2.35, radius: 3.4, color: vec3(1.0, 0.80, 0.58) * 2.6 });
        // Character sits right of centre; menus live on the left. A wide sheet asks for more room, then the camera turns away from him.
        self.room += (self.aside - self.room) * (1.0 - (-7.0 * dt).exp()); let turn = self.room * 0.095;
        let cam_yaw = self.yaw + std::f32::consts::PI + self.sway.x * -0.05; let shot = self.places.shot(); let dist = shot.distance; let target = self.spot + Vec3::Y * (shot.height - self.sway.y * 0.04) - math::yaw_right(cam_yaw) * shot.left;
        let mut pos = target - math::yaw_dir(cam_yaw) * dist + Vec3::Y * 0.22; pos.y = pos.y.max(hf.height(pos.x, pos.z) + 0.35); let (y, p) = math::dir_to_yaw_pitch((target - pos).normalize());
        Camera { pos, rot: math::look_rot(y + turn, p), fov_y: 0.62, near: 0.08 }
    }
}
