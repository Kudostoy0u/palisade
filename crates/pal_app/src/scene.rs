//! Builds the FrameScene for a match: skinned actors with held gear, build pieces, loot, vehicles, projectiles, storm.
//! Persistent state here is purely visual (animators, previous transforms for motion vectors, flashes).
use crate::{assets::*, play::*, threads};
use pal_build::BuildWorld;
use pal_character::Animator;
use pal_cloth::canopy::Canopy;
use pal_fx::{Emitter, Fx};
use pal_core::{scene::*, skeleton::*, *};
use rayon::prelude::*;
use std::collections::HashMap;

pub struct ActorVis {
    pub anim: Animator, /// reactions waiting for the next pose (feel.rs)
    pub cue: crate::feel::Cue, lag: f32, prev_root: Option<Mat4>, pub prev_item: Option<(MeshId, Mat4)>, prev_parts: [Option<Mat4>; pal_character::PARTS], prev_glider: Option<Mat4>, prev_pack: Option<Mat4>, flash: f32, land: f32, dead_t: f32, fall_t: f32, /// made at the first glide
    canopy: Option<Box<Canopy>>, fresh: bool, detail: u8, seated: bool, visible: bool, root: Mat4, /// visible and posed this frame: footsteps come from the drawn feet, not from the simulation
    stepping: bool, step: Option<(Surface, f32)>, air: f32, /// cape and coat hem
    cape: Option<crate::connect::cape::Worn>,
}
impl ActorVis { fn new() -> Self { ActorVis { anim: Animator::new(), cue: Default::default(), lag: 0.0, prev_root: None, prev_item: None, prev_parts: Default::default(), prev_glider: None, prev_pack: None, flash: 0.0, land: 0.0, dead_t: 0.0, fall_t: 0.0, canopy: None, fresh: false, detail: 0, visible: false, root: Mat4::IDENTITY, stepping: false, seated: false, step: None, air: 0.0, cape: None } } }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key { Pickup(u32), Shot(u32), Supply(u32), Chute(u32), Courier, Rotor(u8) }
#[derive(Default)]
pub struct Stage { pub actors: Vec<ActorVis>, prev: HashMap<Key, Mat4>, next: HashMap<Key, Mat4>, placed: HashMap<u32, f32>, /// worn look each piece had last frame
    worn: HashMap<u32, u8>, sites: Option<Sites>, pub shaking: Vec<u32>, shake_scan: f32, frame: u32, /// skeletons solved this frame, and feet that touched down (actor, where, on what, how loud)
    pub posed: u32, pub steps: Vec<(ActorId, Vec3, Surface, f32)>, pub anim_ms: f32, pub drawn_actors: u32, /// the player's own glider, linear: canvas, trim
    pub canvas: [Vec4; 2],
    /// newest pickup drawn so far; and where somebody was just eliminated: what they drop (newer than .1) stays hidden for .2 seconds, clear of the effect
    newest: u32, falls: Vec<(Vec3, u32, f32)> }

/// Direction towards the sun, as in pal_render's `sun_dir()` (which is not available on the build box).
pub const SUN: Vec3 = Vec3::new(0.593_830, 0.662_349, 0.456_792);
/// Places on houses that give off something all match long. Found once per match.
struct Sites { /// (object, rim of the stack)
    chimneys: Vec<(u32, Vec3)>, /// (object, middle of the opening, half width, sun reaches it: tested when first near)
    windows: Vec<(u32, Vec3, f32, Option<bool>)> }
impl Sites {
    fn find(a: &Assets) -> Sites {
        let mut s = Sites { chimneys: vec![], windows: vec![] };
        for (i, o) in a.world.objects.iter().enumerate() {
            let m = a.reg.asset(o.mesh); let Some(part) = m.name.strip_prefix("kit/").and_then(|n| n.split('/').nth(1)) else { continue };
            // Somebody is home in every other house.
            if part.starts_with("chimney") { if (i as u32).wrapping_mul(2_654_435_761) >> 31 == 0 { s.chimneys.push((i as u32, o.pos + o.rot * Vec3::Y * m.max.y * o.scale)) } }
            else if part.starts_with("wall_window") && (o.rot * Vec3::NEG_Z).dot(SUN) > 0.25 { s.windows.push((i as u32, o.pos + o.rot * vec3(0.0, 1.9, 0.0), if part.starts_with("wall_window2") { 1.5 } else { 0.8 }, None)) }
        }
        s
    }
    fn emit(&mut self, m: &Match, cam: &Camera, v: &View, fx: &mut Fx) {
        let up = |i: u32| m.sim.objects.get(i as usize).is_some_and(|o| o.alive);
        for &(i, p) in &self.chimneys { if p.distance_squared(cam.pos) < 260.0 * 260.0 && v.sees(p + Vec3::Y * 6.0, 14.0) && up(i) { fx.emitter(key(9, i), Emitter::Chimney, p) } }
        for (i, p, w, lit) in &mut self.windows {
            if p.distance_squared(cam.pos) > 16.0 * 16.0 || !up(*i) { continue }
            if !*lit.get_or_insert_with(|| m.sim.phys.raycast(*p + SUN * 0.5, SUN, 70.0, |_| false).is_none()) { continue }
            let c = *p - SUN * 1.45; if v.sees(c, 2.0) { fx.emitter(key(10, *i), Emitter::LightShaft { half: vec3(*w, 0.95, *w) }, c) }
        }
    }
}
/// Cheap view test: sphere against the four side planes.
pub struct View { pos: Vec3, fwd: Vec3, right: Vec3, up: Vec3, tx: f32, ty: f32, cx: f32, cy: f32 }
impl View {
    pub fn new(c: &Camera, aspect: f32) -> View { let ty = (c.fov_y * 0.5).tan(); let tx = ty * aspect; View { pos: c.pos, fwd: c.fwd(), right: c.rot * Vec3::X, up: c.rot * Vec3::Y, tx, ty, cx: (1.0 + tx * tx).sqrt(), cy: (1.0 + ty * ty).sqrt() } }
    pub fn sees(&self, p: Vec3, r: f32) -> bool { let d = p - self.pos; let z = d.dot(self.fwd); z > -r && d.dot(self.right).abs() < z * self.tx + r * self.cx && d.dot(self.up).abs() < z * self.ty + r * self.cy }
}
/// Stable identity for a persistent effect: what kind of thing, and which one.
fn key(kind: u64, id: u32) -> u64 { kind << 32 | id as u64 }
fn trs(p: Vec3, q: Quat, s: f32) -> Mat4 { Mat4::from_scale_rotation_translation(Vec3::splat(s), q, p) }
pub fn lin(c: [u8; 3]) -> Vec3 { Vec3::from(c.map(|x| (x as f32 / 255.0).powf(2.2))) }

/// A hit brightens the body a little and briefly: the body stays readable, the hit mark and the numbers do the talking.
const HIT_FLASH: f32 = 0.15;
const HIT_FLASH_SECS: f32 = 0.033; // two frames; the arc, the marker and the numbers carry the hit
const DROP_WAIT: f32 = 0.4;

impl Stage {
    pub fn new(actors: usize) -> Stage { Stage { actors: (0..actors).map(|_| ActorVis::new()).collect(), ..Default::default() } }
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
            if vis.visible && a.ids.items[*item as usize] == Some(mesh) { *p = x.transform_point3(pal_gear::sockets(*item).muzzle) }
        }
    }
    /// Where the thing in the hand of this actor was drawn this frame.
    pub fn held_at(&self, i: usize) -> Option<Mat4> { self.actors.get(i).filter(|v| v.visible).and_then(|v| v.prev_item).map(|p| p.1) }
    pub fn build(&mut self, m: &Match, a: &Assets, cam: &Camera, aspect: f32, dt: f32, time: f32, fx: &mut Fx, out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        self.falls.retain_mut(|f| { f.2 -= dt; f.2 > 0.0 }); self.frame = self.frame.wrapping_add(1); std::mem::swap(&mut self.prev, &mut self.next); self.next.clear();
        let v = View::new(cam, aspect); self.actors(m, a, cam, &v, dt, fx, out); self.pieces(m, cam, &v, dt, fx, out); self.sites.get_or_insert_with(|| Sites::find(a)).emit(m, cam, &v, fx); self.loot(m, a, cam, &v, time, fx, out); self.vehicles(m, a, time, fx, out); self.objects(m, a, dt, time, out, cmds);
        let s = &m.sim.storm; out.storm = crate::transition::clearing_squall(s.radius, m.decided_for).map(|radius| StormViz { center: s.center, radius, active: s.active });
    }
    fn moving(&mut self, k: Key, mesh: Option<MeshId>, x: Mat4, out: &mut FrameScene, f: impl FnOnce(&mut Instance)) {
        let Some(mesh) = mesh else { return }; let mut i = Instance::new(x); i.prev = self.prev.get(&k).copied().unwrap_or(x); f(&mut i); self.next.insert(k, x); out.instances.push((mesh, i))
    }

    fn actors(&mut self, m: &Match, a: &Assets, cam: &Camera, v: &View, dt: f32, fx_sys: &mut Fx, out: &mut FrameScene) {
        let t = std::time::Instant::now(); let frame = self.frame; let sim = &m.sim;
        // 1. pose every actor that needs it, in parallel; far and unseen ones update less often
        let job = |(i, vis): (usize, &mut ActorVis)| {
            let ac = &sim.actors[i]; let p = m.pose(i); vis.lag += dt; vis.flash = (vis.flash - dt / HIT_FLASH_SECS).max(0.0);
            if ac.alive { vis.dead_t = 0.0; vis.fall_t = 0.0 } else { vis.fall_t += dt; if ac.mv.grounded || vis.dead_t < 0.3 || ac.mv.swim.depth > 0.0 || vis.fall_t > 6.0 { vis.dead_t += dt } } // no fading in mid-air
            let hidden = ac.mv.mode == MoveMode::Transport || vis.dead_t > 3.6; let d = p.pos.distance(cam.pos); let me = i as u32 == m.view_of;
            let zoom = (cam.fov_y / 0.95).clamp(0.12, 1.0); let dd = d * zoom; // a scope brings far actors close again
            vis.visible = !hidden && dd < 420.0 && (me || v.sees(p.pos + Vec3::Y, 2.6) || d < 30.0) && (me || !m.rig_view || m.rig.shows(&sim.phys, &ac.mv));
            let gliding = ac.mv.mode == MoveMode::Glide; if gliding && vis.canopy.is_none() { vis.canopy = a.wing.clone().map(|w| Box::new(Canopy::new(w))) }
            if let Some(c) = vis.canopy.as_mut().filter(|c| gliding || c.visible()) { let ai = sim.anim_input(i as u32); c.update(dt, gliding, ai.vel_local, ai.yaw_rate, !vis.visible || dd > 110.0) }
            if hidden { crate::connect::cape::off(&mut vis.cape); vis.stepping = false; vis.step = None; vis.prev_root = None; vis.fresh = false; vis.lag = 0.0; return }
            let (detail, every) = if me { (0, 1) } else if !vis.visible { (2, 6) } else if dd < 28.0 { (0, 1) } else if dd < 55.0 { (1, 1) } else if dd < 110.0 { (1, 2) } else if dd < 220.0 { (2, 3) } else { (2, 4) };
            vis.stepping = vis.visible && every == 1; vis.air = if ac.mv.grounded && ac.mv.mode == MoveMode::Ground { vis.air + dt } else { 0.0 };
            let seat = m.extra.vehicle.as_ref().and_then(|v| v.v.seat_pose(i as u32, p.yaw, m.alpha));
            vis.root = seat.map_or_else(|| Mat4::from_translation(p.vis) * Mat4::from_rotation_y(p.yaw), |s| Mat4::from_rotation_translation(s.rot, s.pos)); vis.detail = detail; vis.seated = seat.is_some();
            // Respawn or teleport: nobody runs this fast, so no motion vectors and no blending across the gap.
            if vis.prev_root.is_some_and(|r| r.w_axis.truncate().distance(p.vis) > 8.0 + ac.mv.vel.length() * dt * 3.0) { vis.fresh = false; vis.prev_root = None; vis.prev_item = None; vis.prev_pack = None; vis.prev_glider = None }
            let lag = vis.lag; if !vis.fresh { crate::connect::cape::off(&mut vis.cape); vis.anim.reset(); vis.cue = Default::default() }
            if !vis.fresh || (frame as usize + i) % every == 0 {
                let mut ai = sim.anim_input(i as u32); ai.yaw = p.yaw; ai.aim_pitch = p.pitch + p.recoil.x;
                // Under a cargo line the left hand holds the handle. Every frame, also with nothing, or he would hang for ever; the pickaxe is put away (`stowed` below), a gun stays in the right hand.
                let body = m.extra.sandbox.as_ref().map(|s| s.sb.pose(i as u32, p.yaw)).filter(|b| crate::connect::RIDE || !matches!(b, pal_core::sandbox::BodyPose::Ride { .. })); if matches!(body, Some(pal_core::sandbox::BodyPose::Ride { .. })) && ai.hold == Hold::Pickaxe { ai.hold = Hold::Empty }
                vis.anim.set_body_pose(body);
                // The folded pad hangs from a straight arm; thrown by a pad, he falls free with both hands empty.
                if ac.held() == Some(ItemKind::LaunchPad) { if ac.action.kind == ActionKind::None { ai.hold = Hold::Empty } if m.extra.sandbox.as_ref().is_some_and(|s| s.sb.thrown(sim, i as u32)) { ai.mode = MoveMode::Skydive } }
                // Impacts come from the event stream, so they are seen exactly once however ticks and frames line up.
                ai.land_impact = std::mem::take(&mut vis.land);
                let gun = if detail < 2 && ac.build_piece.is_none() && ac.edit.is_none() { ac.held().filter(|k| k.is_gun() || *k == ItemKind::Grappler) } else { None };
                vis.anim.set_gun(gun.map(|k| a.ids.guns[k as usize].as_ref().map_or_else(|| { let s = pal_gear::sockets(k); pal_character::GunRig { left: s.left_hand, sight: s.sight.y, ..Default::default() } }, |g| g.rig))); vis.anim.set_loaded(ac.held_stack().is_none_or(|s| s.mag > 0)); vis.anim.set_spin(ac.spin); let inv = vis.root.inverse(); let root = vis.root;
                let ground = |x: f32, z: f32| { let w = root.transform_point3(vec3(x, 0.0, z)); let from = w + Vec3::Y * 0.7; let h = sim.phys.raycast(from, Vec3::NEG_Y, 1.6, |_| false).map_or(w.y, |h| h.pos.y); inv.transform_point3(vec3(w.x, h, w.z)).y };
                vis.cue.drive(&mut vis.anim, p.yaw, ac.held()); if m.staged && me { vis.anim.at_ease() } let inv = vis.root.inverse(); vis.anim.set_strike(ac.strike.filter(|_| sim.blow_steps).map(|(p, n)| (inv.transform_point3(p), inv.transform_vector3(n)))); if sim.blow_steps { vis.anim.set_step(Some(inv.transform_vector3(ac.step))) } vis.anim.set_swim(crate::connect::swim::pose(&ac.mv)); if let Some(s) = &seat { if s.role == pal_core::vehicle::SeatRole::Driver { ai.aim_pitch = 0.05 } /* eyes on the way, not on the ground: the chase camera looks down */ vis.anim.update_seated(&ai, s, vis.lag.min(0.2), detail) } else { vis.anim.update(&ai, vis.lag.min(0.2), detail, &ground) } vis.lag = 0.0;
                vis.fresh = true;
            } else { vis.anim.freeze() }
            if let Some(w) = &a.cape {
                let ground = sim.phys.raycast(p.vis + Vec3::Y * 0.7, Vec3::NEG_Y, 2.2, |_| false).map(|h| h.pos); let dist = (vis.visible && every == 1 && !vis.seated).then_some(if me { 0.0 } else { dd });
                let wearer = crate::connect::cape::Wearer { outfit: ac.outfit, dist, bones: &vis.anim.palette, root: vis.root, ground, water: (ac.mv.swim.depth > 0.0).then_some(ac.mv.swim.level) }; crate::connect::cape::dress(&mut vis.cape, Some(w), &wearer, sim.time, lag);
            }
        };
        if self.actors.len() > 6 { threads::frame_pool().install(|| self.actors.par_iter_mut().enumerate().with_min_len(3).for_each(job)) } else { self.actors.iter_mut().enumerate().for_each(job) }
        self.anim_ms = t.elapsed().as_secs_f32() * 1e3; self.drawn_actors = 0; self.steps.clear(); self.posed = self.actors.iter().filter(|v| v.fresh && v.lag == 0.0).count() as u32;
        // The landing itself has its own thud, so feet stay quiet for a moment after it.
        for (i, v) in self.actors.iter().enumerate() { if let (true, true, Some((s, loud))) = (v.stepping, v.air > 0.12, v.step) { for (hit, j) in v.anim.foot_strikes().into_iter().zip([J::ToeL, J::ToeR]) { if hit { let p = v.root.transform_point3(v.anim.joints[j as usize].w_axis.truncate()); self.steps.push((i as u32, vec3(p.x, p.y - 0.03, p.z), s, loud)) } } } }
        // 2. submit
        for (i, vis) in self.actors.iter_mut().enumerate() {
            let ac = &sim.actors[i];
            let stowed = m.extra.sandbox.as_ref().is_some_and(|s| match ac.held() { Some(ItemKind::Pickaxe) => crate::connect::RIDE && s.sb.ride(i as u32).is_some(), Some(ItemKind::LaunchPad) => s.sb.thrown(sim, i as u32), _ => false });
            // Swimmers and people still dripping, in the picture or not: `pal_fx` keeps the wake, the ripples and the wet footprints itself, and forgets who is not sent.
            if ac.alive && ac.seat.is_none() && ac.mv.mode != MoveMode::Transport && m.viewed().mv.pos.distance_squared(ac.mv.pos) < 60.0 * 60.0 { let pos = if vis.visible { vis.root.w_axis.truncate() } else { ac.mv.pos }; fx_sys.swimmer(&pal_fx::Swimmer { actor: i as u32, pos, vel: ac.mv.vel, yaw: ac.mv.yaw, swim: ac.mv.swim, hands: None }) }
            // the empty magazine leaves the hand once per reload and falls as a mesh of its own
            if let (Some(d), true) = (vis.anim.take_dropped(), vis.visible) { if let Some(id) = ac.held().and_then(|k| a.ids.guns[k as usize].as_ref()).and_then(|g| g.parts.get(d.part).copied().flatten()) {
                let s = a.reg.asset(id); let mid = (s.min + s.max) * 0.5; let x = vis.root * d.xf; let pos = x.transform_point3(mid); let floor = sim.phys.raycast(pos, Vec3::NEG_Y, 3.0, |_| false).map(|h| h.pos.y);
                fx_sys.drop_mesh(pal_fx::Chunk { mesh: id, pos, rot: Quat::from_mat4(&x).normalize(), half: (s.max - s.min) * 0.5, mass: 1.0, tint: Vec4::ONE, tint2: Vec4::ONE }, mid, vis.root.transform_vector3(d.vel) + ac.mv.vel, vis.root.transform_vector3(d.spin), floor) } }
            if vis.visible && ac.alive && !stowed && ac.held() == Some(ItemKind::Pickaxe) { let h = (vis.root * vis.anim.weapon_xform()).transform_point3(vec3(0.0, 0.40, 0.0)); fx_sys.tool_head(i as u32, vis.root.w_axis.truncate(), h) }
            if vis.visible && ac.alive { if let Some(k) = ac.held().filter(|k| k.is_gun()) { let x = vis.root * vis.anim.weapon_xform(); let s = pal_gear::sockets(k); fx_sys.gun(i as u32, x.transform_point3(s.muzzle), x.transform_vector3(Vec3::NEG_Z), (k != ItemKind::Launcher).then(|| x.transform_point3(s.eject))) } }
            if !vis.visible { vis.prev_root = if vis.fresh { Some(vis.root) } else { None }; vis.prev_item = None; vis.prev_pack = None; vis.prev_glider = None; continue }
            self.drawn_actors += 1;
            let root = vis.root; let prev = vis.prev_root.unwrap_or(root); let me = i as u32 == m.view_of; let mut fx = vec4(1.0, 0.0, 0.0, vis.flash * HIT_FLASH);
            if vis.dead_t > 0.0 { fx.x = 1.0 - math::smoothstep(2.2, 3.5, vis.dead_t) }
            // The camera may be squeezed against a wall: melt the body away instead of showing its inside, and drop it entirely when scoped.
            let head = root.transform_point3(vec3(0.0, if ac.mv.crouch { 1.0 } else { 1.45 }, 0.0)); let near = head.distance(cam.pos);
            let alpha = if m.rig_view { m.rig.char_alpha } else { math::remap(near, 0.32, 0.50, 0.0, 1.0) };
            if me && alpha < 0.03 { vis.prev_root = Some(root); vis.prev_item = None; vis.prev_pack = None; continue }
            if me { fx.z = alpha.min(1.0) - 1.0 } // below 0 = see-through (camera close); fx.x is the dissolve of the dead and of new builds
            let open = m.extra.sandbox.as_ref().and_then(|s| s.open_gun(ac)); let was = vis.prev_item;
            let case = if !stowed && ac.held() == Some(ItemKind::LaunchPad) && ac.action.kind == ActionKind::None { held_mesh(a, ac) } else { None };
            submit_actor(vis, ac.outfit, if stowed || case.is_some() { None } else { held_mesh(a, ac).map(|k| open.map_or(k, |o| o.0[0])) }, a, root, prev, fx, out);
            // a case hangs straight down from the hand, its long side along the leg
            if let Some(k) = case { let hand = root.transform_point3(vis.anim.weapon_xform().w_axis.truncate()) + root.x_axis.truncate() * 0.03; let (_, q, _) = root.to_scale_rotation_translation(); let x = Mat4::from_rotation_translation(q * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), hand); let mut i = Instance::new(x); i.prev = was.filter(|w| w.0 == k).map_or(x, |w| w.1); i.fx.x = fx.x; i.fx.z = fx.z; vis.prev_item = Some((k, x)); out.instances.push((k, i)) }
            // its hook is out: the gun in its parts, and the drum turns with the line
            if let (Some((parts, turn)), Some((_, x))) = (open, vis.prev_item) { let was = was.map_or(x, |p| p.1); for (mesh, q) in [(parts[1], Mat4::IDENTITY), (parts[2], turn)] { let mut i = Instance::new(x * q); i.prev = was * q; i.fx.x = fx.x; i.fx.z = fx.z; out.instances.push((mesh, i)) } }
            if let (Some(c), Some(g)) = (vis.canopy.as_ref().filter(|c| c.visible()), a.ids.sail) { let x = root * vis.anim.glider_xform(); let mut inst = Instance::new(x); inst.prev = vis.prev_glider.unwrap_or(x); vis.prev_glider = Some(x); (inst.tint, inst.tint2) = if i == 0 && self.canvas[0].w > 0.0 { (self.canvas[0], self.canvas[1]) } else { (tint_for(i as u32), lin(if i % 3 == 0 { [38, 52, 90] } else { [242, 230, 204] }).extend(1.0)) }; c.submit(g, inst, out) } else { vis.prev_glider = None }
            if ac.mv.mode == MoveMode::Glide { fx_sys.emitter(key(5, i as u32), Emitter::Glider { vel: ac.mv.vel, yaw: ac.mv.yaw }, root.w_axis.truncate()) }
            if ac.alive && ac.action.kind == ActionKind::Consume { fx_sys.emitter(key(6, i as u32), Emitter::Heal(matches!(ac.held(), Some(ItemKind::ShieldSmall | ItemKind::ShieldBig))), root.w_axis.truncate()) }
            vis.prev_root = Some(root);
        }
        if let Some((_, p)) = m.viewed().weak_point { fx_sys.emitter(key(7, 0), Emitter::WeakPoint, p) }
    }
    fn pieces(&mut self, m: &Match, cam: &Camera, v: &View, dt: f32, fx: &mut Fx, out: &mut FrameScene) {
        for t in self.placed.values_mut() { *t += dt } self.placed.retain(|_, t| *t < 20.0);
        let b = &m.sim.build; let me = m.me(); let editing = me.edit.as_ref().map(|e| e.piece);
        for p in b.pieces.values() {
            let now = BuildWorld::wear_stage(p); if self.worn.insert(p.id, now).is_some_and(|old| now > old) { if let Some((c, half)) = b.bounds(p.id) { fx.piece_worn(p.res, c, half, now, cam) } }
            let x = b.xform(p.id); let c = x.w_axis.truncate(); if c.distance_squared(cam.pos) > 520.0 * 520.0 || !v.sees(c + Vec3::Y * 2.0, 30.0) { continue }
            let mut i = Instance::new(x);
            // Solid within a fifth of a second so it reads as cover at once; the last details finish with real construction progress.
            let pop = self.placed.get(&p.id).map_or(1.0, |t| math::smoothstep(0.0, pal_build::ASSEMBLE_SECS, *t));
            let expect = p.max_hp * math::lerp(0.45, 1.0, p.built); i.fx = vec4((0.25 + 0.6 * pop + 0.15 * p.built).min(1.0), if editing == Some(p.id) { 3.0 } else { 0.0 }, (1.0 - p.hp / expect.max(1.0)).clamp(0.0, 1.0), p.hit_flash.clamp(0.0, 1.0));
            let veil = if m.rig_view { m.rig.veil(p.id) } else { 0.0 }; if veil > 0.0 { i.fx.z = -veil }
            out.instances.push((b.mesh_of(p), i));
            if p.built < 1.0 && c.distance_squared(cam.pos) < 45.0 * 45.0 { let (half, up) = match p.key.kind { PieceKind::Wall => { let q = (x.x_axis * 2.5).truncate().abs(); (vec3(q.x.max(0.12), 2.0, q.z.max(0.12)), 2.0) } PieceKind::Floor => (vec3(2.5, 0.12, 2.5), 0.1), _ => (vec3(2.5, 2.0, 2.5), 2.0) }; fx.emitter(key(8, p.id), Emitter::Building { half, res: p.res }, c + Vec3::Y * up) }
        }
        // Hologram follows this frame's view, not last tick's; the sim re-derives the same placement from the same angles on click.
        if let (Some(kind), None, true) = (me.build_piece, &me.edit, m.view_of == ME && me.alive) {
            let pl = if m.live_view() { let p = m.pose(0); b.target_moving(me.placement.as_ref(), p.pos + (me.mv.eye() - me.mv.pos), m.yaw, m.pitch, p.pos, me.mv.vel, kind, me.build_rot, &m.sim.phys) } else if let Some(p) = me.placement { p } else { return };
            // Still aiming at the piece that stands there: no red copy over it. The preview comes back with the next free place.
            if !pl.valid && b.slots.contains_key(&pl.key) { return }
            let mut i = Instance::new(BuildWorld::placement_xform(&pl)); i.fx.y = if pl.valid && me.res.iter().any(|r| *r >= pal_build::PIECE_COST) { 1.0 } else { 2.0 }; out.instances.push((b.ghost(kind), i));
            // A wall too low to hide behind: show the level above it as well.
            let pay = me.res.iter().map(|r| r / pal_build::PIECE_COST).sum(); if let Some(up) = b.cover_above(&pl, me.mv.pos, pay) { let mut j = Instance::new(BuildWorld::placement_xform(&up)); j.fx.y = i.fx.y; out.instances.push((b.ghost(kind), j)) }
        }
    }
    fn loot(&mut self, m: &Match, a: &Assets, cam: &Camera, v: &View, time: f32, fx: &mut Fx, out: &mut FrameScene) {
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
            let (mesh, q) = match p.item { ItemKind::Launcher => (a.ids.rocket, math::look_rot(yaw, pitch)), k if k.class() == ItemClass::Throwable => (a.ids.items[k as usize], Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-p.fuse * 9.0)), _ => continue };
            self.moving(Key::Shot(p.id), mesh, trs(pos, q, 1.0), out, |_| {}); if p.item == ItemKind::Launcher { out.lights.push(PointLight { pos: pos - dir * 0.6, radius: 6.0, color: vec3(1.0, 0.5, 0.2) * 6.0 }) }
        }
        for s in &m.sim.supplies {
            if s.opened { continue } let pos = m.supply_pos(s); let sway = if s.landed { Quat::IDENTITY } else { Quat::from_rotation_z((time * 0.9 + s.id as f32).sin() * 0.07) * Quat::from_rotation_x((time * 0.7).cos() * 0.05) } * Quat::from_rotation_y(s.id as f32 * 1.3);
            self.moving(Key::Supply(s.id), a.ids.crate_, trs(pos, sway, 1.0), out, |_| {}); if !s.landed { self.moving(Key::Chute(s.id), a.ids.chute, trs(pos + sway * (Vec3::Y * CHUTE_Y), sway, 1.0), out, |_| {}) }
            fx.emitter(key(3, s.id), Emitter::Supply, pos);
        }
    }
    fn vehicles(&mut self, m: &Match, a: &Assets, time: f32, fx: &mut Fx, out: &mut FrameScene) {
        let t = &m.sim.transport; if !t.active { return } let pos = m.transport_pos(); let yaw = t.yaw();
        let x = trs(pos, Quat::from_rotation_y(yaw) * Quat::from_rotation_z((time * 0.6).sin() * 0.02) * Quat::from_rotation_x(-0.03 + (time * 0.43).sin() * 0.012), 1.0);
        self.moving(Key::Courier, a.ids.courier, x, out, |_| {});
        fx.emitter(key(4, 0), Emitter::Rotor(5.2), pos);
        for (i, hub) in pal_gear::COURIER_HUBS.iter().enumerate() { let s = if i == 0 { 1.0 } else { -1.0 }; let q = Mat4::from_rotation_y(s * (time * 31.0) % std::f32::consts::TAU); self.moving(Key::Rotor(i as u8), a.ids.rotor, x * Mat4::from_translation(*hub) * q, out, |_| {}) }
    }
    /// Objects being harvested wobble: hide the static copy and draw a moving one until it settles.
    fn objects(&mut self, m: &Match, a: &Assets, dt: f32, time: f32, out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        if self.shake_scan > 0.0 { self.shake_scan -= dt; for (i, o) in m.sim.objects.iter().enumerate() { if o.shake > 0.01 && o.alive && !self.shaking.contains(&(i as u32)) { self.shaking.push(i as u32); cmds.push((i as u32, false)) } } }
        let w = &a.world.objects;
        self.shaking.retain(|&i| {
            let st = &m.sim.objects[i as usize]; if !st.alive { return false } let at = m.extra.placed(&a.world, i, m.alpha); if st.shake <= 0.01 { if at.is_none() { cmds.push((i, true)) } return false }
            let o = &w[i as usize]; let k = st.shake.min(1.0) * 0.03; let q = Quat::from_rotation_x((time * 47.0).sin() * k) * Quat::from_rotation_z((time * 39.0 + 1.0).sin() * k);
            let mut inst = Instance::new({ let (_, p, r) = at.unwrap_or((o.mesh, o.pos, o.rot)); trs(p, q * r, o.scale) }); inst.tint = lin([o.tint[0], o.tint[1], o.tint[2]]).extend(1.0); inst.fx.z = (1.0 - st.hp / o.harvest.map_or(1.0, |h| h.hp).max(1.0)).clamp(0.0, 1.0) * 0.6; out.instances.push((at.map_or(o.mesh, |a| a.0), inst)); true
        });
    }
}
const CHUTE_Y: f32 = 1.2;
fn tint_for(i: u32) -> Vec4 { let c = [[255, 107, 74], [250, 180, 60], [70, 190, 180], [90, 140, 230], [240, 235, 220], [150, 200, 90], [200, 110, 200], [230, 90, 110]][i as usize % 8]; lin(c).extend(1.0) }

pub fn held_mesh(a: &Assets, ac: &pal_sim::Actor) -> Option<MeshId> {
    if !ac.alive || matches!(ac.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide | MoveMode::Dead) || ac.seat.is_some_and(|s| s.role == SeatRole::Driver) { return None }
    if ac.action.kind == ActionKind::Throw && ac.action.t >= pal_character::THROW_RELEASE_T * ac.action.dur { return None } // it has left the hand (ANI-001)
    let k = if ac.build_piece.is_some() || ac.edit.is_some() { ItemKind::BuildPlan } else if ac.selected == 0 { ItemKind::Pickaxe } else { ac.held()? }; a.ids.items[k as usize]
}
/// Which pack (index into gear/backpack_a..c) an outfit wears. Most outfits carry their own back gear and get none.
const PACKS: [Option<usize>; 8] = [None; 8];
impl Stage {
    /// Characters in the picture within 15, 40 and 100 m of the camera, and all of them.
    pub fn people(&self, cam: Vec3) -> [u32; 4] { let mut n = [0; 4]; for v in self.actors.iter().filter(|v| v.visible) { let d = v.root.w_axis.truncate().distance(cam); for (i, r) in [15.0, 40.0, 100.0, f32::MAX].iter().enumerate() { if d <= *r { n[i] += 1 } } } n }
}
/// Body, held item and backpack for one posed character (shared with the lobby).
pub fn submit_actor(vis: &mut ActorVis, outfit: u8, item: Option<MeshId>, a: &Assets, root: Mat4, prev: Mat4, fx: Vec4, out: &mut FrameScene) {
    let Some(mesh) = a.ids.outfits.get(outfit as usize % pal_character::OUTFITS_READY).copied().flatten() else { return };
    let mesh = if vis.seated { a.ids.seated.get(outfit as usize % pal_character::OUTFITS_READY).copied().flatten().unwrap_or(mesh) } else { mesh };
    let base = out.bones.len() as u32; out.bones.extend_from_slice(&vis.anim.palette); out.prev_bones.extend_from_slice(&vis.anim.prev_palette);
    let mut inst = Instance::new(root); inst.prev = prev; inst.fx = fx; let body = crate::connect::cape::body(&vis.cape, a.cape.as_ref()).unwrap_or(mesh); out.skinned.push(SkinnedInstance { mesh: body, inst, bone_base: base, bone_count: JN as u32 }); crate::connect::cape::submit(&vis.cape, a.cape.as_ref(), inst, out);
    if let Some(m) = item { let x = root * vis.anim.weapon_xform(); let mut i = Instance::new(x); i.prev = vis.prev_item.filter(|p| p.0 == m).map_or(x, |p| p.1); i.fx.x = fx.x; i.fx.z = fx.z; let same = vis.prev_item.is_some_and(|p| p.0 == m); vis.prev_item = Some((m, x)); if !same { vis.prev_parts = Default::default() }
        // while a part moves, and close up, a gun is drawn in pieces instead of whole; body and pieces together are the whole gun, so nobody sees the change
        let gun = if vis.detail == 0 && vis.anim.gun_apart() { a.ids.guns.iter().zip(&a.ids.items).find_map(|(g, i)| g.as_ref().filter(|_| *i == Some(m))) } else { None };
        if let Some(g) = gun { let whole = vis.prev_parts.iter().all(Option::is_none); out.instances.push((g.body, i));
            for ((id, p), was) in g.parts.iter().zip(vis.anim.gun_parts()).zip(vis.prev_parts.iter_mut()) { let Some(id) = id else { continue }; let y = x * p.xf; let mut j = i; j.xform = y; j.prev = was.unwrap_or(if whole && same { i.prev } else { y }); *was = p.shown.then_some(y); if p.shown { out.instances.push((*id, j)) } } }
        else { vis.prev_parts = Default::default(); out.instances.push((m, i)) } } else { vis.prev_item = None; vis.prev_parts = Default::default() }
    if vis.detail < 2 { if let Some(b) = PACKS[outfit as usize % PACKS.len()].and_then(|p| a.ids.backpacks.get(p).copied().flatten()) { let x = root * vis.anim.joints[J::Chest as usize] * Mat4::from_translation(PACK_OFFSET); let mut i = Instance::new(x); i.prev = vis.prev_pack.unwrap_or(x); i.fx.x = fx.x; i.fx.z = fx.z; vis.prev_pack = Some(x); out.instances.push((b, i)) } }
}
const PACK_OFFSET: Vec3 = Vec3::new(0.0, 0.05, 0.14);
impl ActorVis {
    pub fn lobby() -> Self { ActorVis::new() }
    pub fn after_draw(&mut self, root: Mat4) { self.prev_root = Some(root) }
}
