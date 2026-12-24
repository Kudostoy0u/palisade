//! pal_vehicle in the match: parked trucks, buggies and skiffs, driving, the view from behind, and what others need to know about them.
use crate::{autorun::Args, cheats, play::{Match, ME}, scene::View};
use pal_ai::AiDirector;
use pal_core::{math::*, phys::*, scene::*, *};
use pal_fx::Fx;
use pal_move::{DriveInput, DriveRig};
use pal_sim::Sim;
use pal_vehicle::{show::{Leg, Show}, bot::{DriveMap, Driver, Planner}, models, spawn, tune::spec, Spot, Vehicles};

/// Drawn this near. The far level of a truck is a few hundred triangles.
const RANGE: f32 = 420.0;
/// A wreck smokes this long, then it is only a wreck.
const SMOKE: f32 = 40.0;
/// Seconds between the view on foot and the one behind the wheel.
const BLEND: f32 = 0.35;
const PARTS: [&str; 22] = ["body", "body_worn1", "body_worn2", "wreck", "wheel_f", "wheel_r", "arm_f", "arm_r", "spring_f", "spring_r", "steer", "door_l", "door_r", "door_l_worn", "tailgate", "tailgate_worn", "motor", "motor_worn", "screw", "lights", "brake", "glass"];

pub struct Link { pub v: Vehicles, meshes: [Vec<(&'static str, MeshId)>; VehicleKind::ALL.len()], /// per vehicle and part: mesh and place in the last frame
    prev: Vec<Vec<(MeshId, Mat4)>>, /// per vehicle: when it was first seen as a wreck
    gone: Vec<Option<f32>>, /// how much of the view is the one behind the wheel
    chase: f32, rig: DriveRig, /// the view after the last frame: anything else now is the player's hand
    looked: (f32, f32), /// films and tests: the player's car finds its own way
    pilot: Option<Box<Pilot>>, /// films: the player's plane flies this
    show: Option<Show>, fly: FlyRig, trace: bool }
struct Pilot { map: DriveMap, plan: Planner, who: Driver }
impl Link {
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Link { let t = std::time::Instant::now(); let spots = spawn::plan(seed, sim, reg); let l = Self::with(sim, reg, &spots); crate::info!("vehicle", "{} parked in {:.2}s", l.v.cars.len(), t.elapsed().as_secs_f32()); l }
    pub fn with(sim: &mut Sim, reg: &MeshRegistry, spots: &[Spot]) -> Link {
        let meshes = VehicleKind::ALL.map(|k| { let r = models::rig(k); let v: Vec<_> = PARTS.iter().filter_map(|p| reg.get(&r.mesh(p)).map(|m| (*p, m))).collect(); if v.is_empty() { crate::warn!("vehicle", "no meshes for {}", k.name()) } v });
        Link { v: Vehicles::new(sim, spots), meshes, prev: vec![], gone: vec![], chase: 0.0, rig: DriveRig::default(), looked: (0.0, 0.0), pilot: None, show: None, fly: FlyRig::default(), trace: false }
    }
    pub fn before(&mut self, sim: &mut Sim, inputs: &mut [InputFrame]) {
        if let (Some(p), Some(c), Some(i)) = (&mut self.pilot, self.v.aboard(ME).and_then(|c| self.v.car(c)), inputs.get_mut(ME as usize)) { p.plan.work(&p.map, 1500); *i = p.who.tick(sim, c, &p.map, &mut p.plan).input }
        if let (Some(p), Some((_, a)), Some(i)) = (&mut self.show, self.v.pilot(ME), inputs.get_mut(ME as usize)) { *i = p.input(a) }
        self.v.before(sim, inputs);
        if self.trace && sim.tick % 6 == 0 { if let Some(c) = self.v.aboard(ME).and_then(|c| self.v.car(c)) { let p = c.body.pos; let f = c.body.rot * Vec3::NEG_Z; crate::info!("car", "tick {} at {:.1} {:.1} {:.1} speed {:.1} heading {:.0} above ground {:.2} {}", sim.tick, p.x, p.y, p.z, c.speed(), dir_to_yaw_pitch(f).0.to_degrees(), p.y - sim.phys.ground(p.x, p.z), c.wing.map_or(String::new(), |w| format!("others {:?} {:?} v {:.1} {:?} health {:.0} stage {} asleep {} seat {:?}", self.v.cars.iter().rev().take(4).map(|c| c.health as i32).collect::<Vec<_>>(), w.mode, w.speed, w.trick, c.health, c.stage, c.asleep, c.driver()))) } }
    }
    pub fn after(&mut self, sim: &mut Sim, ai: Option<&mut AiDirector>) { self.v.after(sim); if let Some(ai) = ai { for (lo, hi) in &self.v.changed { ai.mark_dirty(*lo, *hi) } for r in &self.v.raids { ai.raid(sim, r.0, r.1, r.2) } } self.v.changed.clear() }
    pub fn driving(&self, id: ActorId) -> bool { self.v.riders().get(id as usize).is_some_and(|r| r.car.is_some() && r.seat == 0) }
    pub fn draw(&mut self, sim: &Sim, alpha: f32, cam: &Camera, view: &View, fx: &mut Fx, out: &mut FrameScene) {
        let n = self.v.cars.len(); self.prev.resize_with(n, Vec::new); self.gone.resize(n, None);
        for s in &self.v.snapshots { let Some(g) = self.gone.get_mut(s.id as usize) else { continue }; if s.stage < 4 { *g = None } else if sim.time - *g.get_or_insert(sim.time) > SMOKE { continue } fx.vehicle(s) }
        for i in 0..n {
            let Some(l) = self.v.look(i, alpha) else { continue }; let last = &mut self.prev[i]; if l.pos.distance_squared(cam.pos) > RANGE * RANGE || !view.sees(l.pos + Vec3::Y, 5.0) { last.clear(); continue }
            let rig = models::rig(l.kind); let names = &self.meshes[l.kind as usize]; let (tint, trim) = rig.paints[l.paint as usize % rig.paints.len().max(1)]; let base = Mat4::from_rotation_translation(l.rot, l.pos); let mut k = 0;
            rig.parts(&l.pose, |part, x| { let Some(m) = names.iter().find(|p| p.0 == part).map(|p| p.1) else { return }; let x = base * x; let mut o = Instance::new(x); o.tint = Vec3::from(tint).extend(1.0); o.tint2 = Vec3::from(trim).extend(1.0);
                // the same part as last frame, or it has just appeared
                match last.get_mut(k) { Some(p) => { if p.0 == m { o.prev = p.1 } *p = (m, x) } None => last.push((m, x)) } k += 1; out.instances.push((m, o)) }); last.truncate(k);
        }
    }
    /// Behind the wheel the mouse turns the view, not the vehicle. Left alone for a while, the view goes back behind it (`DriveRig::follow`): the new angles.
    pub fn turn(&mut self, id: ActorId, yaw: f32, pitch: f32, alpha: f32, dt: f32) -> (f32, f32) {
        let c = if self.driving(id) { self.v.aboard(id) } else { None }; let Some((c, l)) = c.and_then(|c| Some((self.v.car(c)?, self.v.look(c as usize, alpha)?))) else { self.looked = (yaw, pitch); return (yaw, pitch) };
        // the plane goes where the player looks; only in a loop the view goes with the plane, and in films it is the pilot of the film who looks
        if let Some(w) = &c.wing { let to = if self.show.is_some() { Some(dir_to_yaw_pitch(w.nose())) } else { w.view() }; self.looked = to.unwrap_or((yaw, pitch)); return self.looked }
        let hand = wrap_angle(yaw - self.looked.0).abs() > 1e-4 || (pitch - self.looked.1).abs() > 1e-4; let nose = dir_to_yaw_pitch(l.rot * Vec3::NEG_Z).0;
        let (y, p) = self.rig.follow(yaw, pitch, nose, c.body.vel, DriveRig::view(spec(l.kind).size).2, hand, dt); self.looked = if y.is_finite() && p.is_finite() { (wrap_angle(y), p) } else { (yaw, pitch) }; self.looked
    }
    /// The driver's view (3C's `DriveRig`), eased in from the view on foot. Passengers aim, so they keep the view of the simulation.
    pub fn camera(&mut self, id: ActorId, yaw: f32, pitch: f32, fov_deg: f32, alpha: f32, dt: f32, foot: Camera, phys: &PhysWorld) -> Camera {
        let car = if self.driving(id) { self.v.aboard(id) } else { None }; let Some((c, l)) = car.and_then(|c| Some((self.v.car(c)?, self.v.look(c as usize, alpha)?))) else { self.chase = 0.0; self.rig.snap(); return foot };
        if c.wing.is_some() { self.chase = (self.chase + dt / BLEND).min(1.0); let cam = self.fly.update(l.pos, l.rot, c, yaw, pitch, fov_deg, phys, dt); let k = smoothstep(0.0, 1.0, self.chase); return Camera { pos: foot.pos.lerp(cam.pos, k), rot: foot.rot.slerp(cam.rot, k), fov_y: foot.fov_y + (cam.fov_y - foot.fov_y) * k, near: cam.near } } self.fly = FlyRig::default();
        self.chase = (self.chase + dt / BLEND).min(1.0); let (up, back, _) = DriveRig::view(spec(l.kind).size);
        let cam = self.rig.update(&DriveInput { pos: l.pos, vel: c.body.vel, yaw, pitch, up, back, own: c.owner(), fov_deg }, phys, dt); let k = smoothstep(0.0, 1.0, self.chase);
        Camera { pos: foot.pos.lerp(cam.pos, k), rot: foot.rot.slerp(cam.rot, k), fov_y: foot.fov_y + (cam.fov_y - foot.fov_y) * k, near: cam.near }
    }
    /// The view jumped: the picture must forget its history.
    pub fn cut(&self) -> bool { self.chase >= 1.0 && self.rig.cut }
    /// What the prompt says and where it stands: the plain word, above the roof, so that it does not cover the vehicle. None if the offer is not about one.
    pub fn sign(&self, o: &UseOffer) -> Option<(&'static str, Vec3)> {
        if o.target.owner != UseOwner::Vehicle { return None } let c = self.v.cars.iter().min_by(|a, b| a.middle().distance_squared(o.pos).total_cmp(&b.middle().distance_squared(o.pos)))?;
        Some((["Truck", "Buggy", "Skiff", "Plane"][c.kind as usize], c.middle() + Vec3::Y * (if c.wing.is_some() { 1.9 } else { spec(c.kind).size.y * 0.5 + 0.3 })))
    }
    /// 0 on foot, 1 behind the wheel.
    pub fn away(&self) -> f32 { self.chase }
}
/// `car truck|buggy|skiff [DIST]`: stand beside the driver's seat of the nearest one. `car truck here`: park one in front of the player first.
/// The view of a pilot: behind and above, along the way he looks. It lags a little, leans a quarter of the bank, opens with speed, shakes a hair with the guns, and never goes into the ground.
#[derive(Default)]
struct FlyRig { live: bool, look: Vec3, lean: f32, fast: f32, kick: f32, t: f32 }
impl FlyRig {
    #[allow(clippy::too_many_arguments)]
    fn update(&mut self, pos: Vec3, rot: Quat, c: &pal_vehicle::Car, yaw: f32, pitch: f32, fov_deg: f32, phys: &PhysWorld, dt: f32) -> Camera {
        let dt = dt.clamp(0.0, 0.1); let Some(w) = &c.wing else { return Camera::default() }; self.t += dt; let to = look_dir(yaw, pitch.clamp(-1.45, 1.45)); if !self.live { *self = FlyRig { live: true, look: to, ..Default::default() } }
        self.look = damp3(self.look, to, 9.0, dt).normalize_or(to); self.lean = damp(self.lean, if w.trick == pal_vehicle::fly::Trick::None { w.bank() * 0.25 } else { 0.0 }, 4.0, dt); self.fast = damp(self.fast, smoothstep(24.0, 48.0, w.speed), 3.0, dt); self.kick = damp(self.kick, f32::from(c.guns.spin >= 1.0 && c.guns.want && !c.guns.hot), 12.0, dt);
        let (y, p) = dir_to_yaw_pitch(self.look); let mid = pos + rot * vec3(0.0, 1.6, 0.0) + Vec3::Y * 2.7; /* over the upper wing: the aim point stays in the open */ let back = 11.0 + 1.6 * self.fast; let own = c.owner(); let mut at = mid - self.look * back; let d = at - mid; let l = d.length(); if let Some(h) = phys.raycast(mid, d / l, l + 0.4, |o| o == own) { at = mid + d / l * (h.t - 0.4).max(1.5) }
        let floor = phys.ground(at.x, at.z) + 0.6; at.y = at.y.max(floor); 
        // the middle of the picture is where both guns meet, not a line beside theirs
        let (y, p) = dir_to_yaw_pitch(pos + rot * vec3(0.0, 1.5, -2.0) + look_dir(y, p) * pal_vehicle::guns::num::MEET - at); let shake = self.kick * 0.0035; let q = look_rot(y + (self.t * 61.0).sin() * shake, p + (self.t * 73.0).cos() * shake) * Quat::from_rotation_z(self.lean); let hfov = (fov_deg.clamp(40.0, 120.0) + 12.0 * self.fast).to_radians();
        Camera { pos: at, rot: q.normalize(), fov_y: 2.0 * ((hfov * 0.5).tan() / 1.6).atan(), near: foot_near() }
    }
}
fn foot_near() -> f32 { 0.1 }
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> {
    match a.s(1) {
        // `car drive X Z [NERVE]`: the player's car drives there by itself; `car drive off`. `car trace`: where it is, ten times a second.
        "drive" => { let l = m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?; l.pilot = if a.s(2) == "off" { None } else { let to = vec3(a.num(2)?, 0.0, a.num(3)?); let to = vec3(to.x, m.sim.phys.ground(to.x, to.z), to.z); let mut p = l.pilot.take().unwrap_or_else(|| Box::new(Pilot { map: DriveMap::build(&m.sim), plan: Planner::new(), who: Driver::new(ME, 0.9) })); p.who.nerve = a.opt(4, 0.9)?.clamp(0.5, 1.0); p.who.go(to, 9.0); Some(p) }; return Ok(()) }
        // `car row KIND N DIST [HEALTH 0..1]`: N of them side by side, DIST in front of the player, standing still.
        "row" => { let k = VehicleKind::ALL.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(a.s(2))).ok_or("unknown vehicle")?; let (n, d, hp) = (a.num(3)?.clamp(1.0, 40.0) as i32, a.num(4)?, a.opt(5, 1.0)?.clamp(0.02, 1.0)); let (at, yaw) = (m.me().mv.pos, m.yaw); let l = m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?; let step = spec(k).size.x + 1.2;
            for i in 0..n { let p = at + yaw_dir(yaw) * d + yaw_right(yaw) * ((i as f32 - (n - 1) as f32 * 0.5) * step); let y = m.sim.phys.ground(p.x, p.z); let id = l.v.add(&mut m.sim, Spot { kind: k, pos: vec3(p.x, y, p.z), yaw: yaw + 1.2 }); if hp < 1.0 { let full = l.v.car(id).map_or(0.0, |c| c.health); l.v.outside(&mut m.sim, id, 0.0, full * (1.0 - hp), Vec3::ZERO, None); } }
            return Ok(()) }
        // `car roll DEG`: the player's car lies on its side (90) or its roof (180), at rest.
        "roll" => { let d = a.num(2)?.clamp(-180.0, 180.0).to_radians(); let l = m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?; let id = l.v.aboard(ME).ok_or("sit in one first")?; let c = l.v.cars.get_mut(id as usize).ok_or("no such car")?;
            let (w, yaw) = (spec(c.kind).size.x, c.body.yaw()); c.body.rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(d); c.body.pos.y += w * 0.5 + 0.2; c.body.vel = Vec3::ZERO; return Ok(()) }
        // `car bot N KIND`: bot N takes the wheel of the nearest KIND, its engine runs.
        "bot" => { let n = a.num(2)?.max(1.0) as ActorId; let at = m.sim.actors.get(n as usize).ok_or("no such bot")?.mv.pos; let l = m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?;
            let id = l.v.cars.iter().filter(|c| format!("{:?}", c.kind).eq_ignore_ascii_case(a.s(3)) && !c.wreck() && c.driver().is_none()).min_by(|x, y| x.body.pos.distance_squared(at).total_cmp(&y.body.pos.distance_squared(at))).ok_or("none free")?.id;
            return if l.v.board(&mut m.sim, id, n, Some(0)) { Ok(()) } else { Err("this bot may not board".into()) } }
        // `car show first|strafe|loop`: the pilot of the film flies from where the plane stands. `car show off`: the keys are the player's again.
        "show" => { let l = m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?; if a.s(2) == "off" { l.show = None; return Ok(()) } let (_, w) = l.v.pilot(ME).ok_or("sit in a plane first")?; let (p, yaw) = (w.pos, dir_to_yaw_pitch(w.nose()).0); let q = |ahead: f32, side: f32, up: f32| p + yaw_dir(yaw) * ahead + yaw_right(yaw) * side + Vec3::Y * up;
            l.show = Some(match a.s(2) { "first" => Show::first(p, yaw), "tour" => Show::new(vec![Leg::Climb(14.0), Leg::To(q(170.0, -60.0, 30.0), 30.0), Leg::To(q(190.0, -160.0, 48.0), 30.0), Leg::To(q(60.0, -210.0, 55.0), 30.0), Leg::To(q(-120.0, -180.0, 55.0), 30.0), Leg::To(q(-190.0, -80.0, 50.0), 30.0), Leg::Strafe(q(55.0, -22.0, 1.0), 190.0), Leg::To(q(230.0, -20.0, 40.0), 35.0), Leg::To(q(300.0, 160.0, 45.0), 35.0), Leg::To(q(0.0, 170.0, 40.0), 35.0), Leg::To(q(-260.0, 120.0, 34.0), 35.0), Leg::To(q(-260.0, 0.0, 28.0), 35.0), Leg::Land(q(10.0, 0.0, 0.0), yaw)]), "strafe" => Show::new(vec![Leg::Climb(14.0), Leg::To(q(170.0, -60.0, 30.0), 30.0), Leg::To(q(190.0, -160.0, 48.0), 30.0), Leg::To(q(60.0, -210.0, 55.0), 30.0), Leg::To(q(-120.0, -180.0, 55.0), 30.0), Leg::To(q(-190.0, -80.0, 50.0), 30.0), Leg::Strafe(q(55.0, -22.0, 1.0), 190.0), Leg::To(q(230.0, -40.0, 40.0), 35.0), Leg::Roll(1), Leg::To(q(230.0, -200.0, 45.0), 35.0)]), _ => return Err("show first, strafe or tour".into()) }); return Ok(()) }
        "trace" => { m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?.trace = true; return Ok(()) }
        _ => {}
    }
    let kind = VehicleKind::ALL.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(a.s(1))).ok_or("unknown vehicle")?; let (me, yaw) = (m.me().mv.pos, m.yaw);
    let l = m.extra.vehicle.as_mut().ok_or("no vehicles in this match")?;
    if a.s(2) == "here" { let p = me + yaw_dir(yaw) * 5.0; let y = m.sim.phys.ground(p.x, p.z); l.v.add(&mut m.sim, Spot { kind, pos: vec3(p.x, y, p.z), yaw }); }
    let c = l.v.cars.iter().filter(|c| c.kind == kind && !c.wreck()).min_by(|x, y| x.body.pos.distance_squared(me).total_cmp(&y.body.pos.distance_squared(me))).ok_or("none on this island")?;
    let s = spec(kind); let d = if a.s(2) == "here" { 0.9 } else { a.opt(2, 0.9)? }; let z = s.seats.first().map_or(0.0, |q| q.hip.z); let q = c.body.at(vec3(-(s.size.x * 0.5 + d), 0.0, z)); let t = c.middle();
    let y = m.sim.phys.raycast(q + Vec3::Y * 1.5, Vec3::NEG_Y, 4.0, |_| false).map_or(m.sim.phys.ground(q.x, q.z), |h| h.pos.y); cheats::put(m, 0, vec3(q.x, y, q.z)); cheats::aim_at(m, t); Ok(())
}
#[cfg(test)]
mod t {
    use super::*; use crate::connect::Extra; use pal_sim::SimConfig; use std::sync::Arc;
    fn field() -> Sim {
        let mut r = MeshRegistry::new(); r.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]); let hf = HeightField::flat(65, 32.0, 5.0);
        let w = WorldData { terrain: Terrain { hf, splat_a: vec![], splat_b: vec![], tint: vec![] }, objects: vec![], loot: vec![], pois: (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect(), water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, 5.0, 0.0) };
        let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s
    }
    /// Through the same calls and in the same order as in a match: get in with the use key, drive off, get out.
    #[test] fn get_in_drive_and_leave() {
        for kind in [VehicleKind::Truck, VehicleKind::Buggy] {
            let mut s = field(); let reg = MeshRegistry::new(); let at = Spot { kind, pos: vec3(0.0, 5.0, 0.0), yaw: 0.0 }; let mut x = Extra { vehicle: Some(Link::with(&mut s, &reg, &[at])), ..Default::default() };
            let sp = spec(kind); let p = vec3(-(sp.size.x * 0.5 + 0.8), 5.0, sp.seats[0].hip.z); s.actors[0].mv = pal_move::MoveState::spawn(p, -std::f32::consts::FRAC_PI_2, MoveMode::Ground); s.actors[0].mv.grounded = true; s.actors[1].mv.pos = vec3(200.0, 5.0, 200.0);
            let run = |x: &mut Extra, s: &mut Sim, n: usize, f: &dyn Fn(usize, &mut InputFrame)| { for k in 0..n { let mut i: Vec<InputFrame> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }).collect(); f(k, &mut i[0]); x.before(s, &mut i); s.step(&i); x.after(s, None); s.events.clear() } };
            run(&mut x, &mut s, 20, &|_, _| {}); run(&mut x, &mut s, 60, &|k, i| if k == 0 { i.use_pressed = true; i.use_held = true });
            let l = x.vehicle.as_ref().unwrap(); assert!(l.driving(0), "{kind:?}: not at the wheel, mode {:?}", s.actors[0].mv.mode); let from = l.v.cars[0].body.pos;
            run(&mut x, &mut s, 150, &|_, i| i.mv.y = 1.0); let to = x.vehicle.as_ref().unwrap().v.cars[0].body.pos; assert!(to.distance(from) > 8.0, "{kind:?}: moved {}", to.distance(from)); assert!(s.actors[0].mv.pos.distance(to) < 4.0, "the driver stays aboard");
            run(&mut x, &mut s, 240, &|_, i| i.mv.y = -1.0); run(&mut x, &mut s, 90, &|_, i| i.jump = true); run(&mut x, &mut s, 30, &|k, i| if k == 0 { i.use_pressed = true; i.use_held = true });
            assert!(!x.vehicle.as_ref().unwrap().driving(0) && s.actors[0].mv.mode == MoveMode::Ground, "{kind:?}: still aboard");
        }
    }
    #[test] fn the_view_drifts_back_only_when_left_alone() {
        let mut s = field(); let at = Spot { kind: VehicleKind::Buggy, pos: vec3(0.0, 5.0, 0.0), yaw: 0.0 }; let mut l = Link::with(&mut s, &MeshRegistry::new(), &[at]); assert!(l.v.board(&mut s, 0, 0, Some(0))); let dt = 1.0 / 60.0; let mut yaw = 1.0; let mut pitch = -0.1;
        for k in 0..420 { let mut i: Vec<InputFrame> = s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, ..Default::default() }).collect(); i[0].mv.y = 1.0; l.v.before(&mut s, &mut i); s.step(&i); l.v.after(&mut s); if k < 90 { yaw += 0.002 } let was = yaw; (yaw, pitch) = l.turn(0, yaw, pitch, 1.0, dt); if k < 90 { assert!((yaw - was).abs() < 1e-3, "the mouse has the view") } }
        assert!(yaw.abs() < 0.1, "still {yaw} beside the way ahead"); assert_eq!(l.turn(1, 0.7, 0.2, 1.0, dt), (0.7, 0.2), "on foot nothing turns");
    }
    #[test] fn the_crosshair_of_a_plane_is_where_its_guns_meet() {
        let mut s = field(); let at = Spot { kind: VehicleKind::Plane, pos: vec3(0.0, 5.0, 0.0), yaw: 0.0 }; let mut l = Link::with(&mut s, &MeshRegistry::new(), &[at]); let (y, p) = (0.4f32, -0.2f32); let mut w = pal_vehicle::fly::Air::flying(vec3(0.0, 80.0, 0.0), y, 34.0); w.rot = look_rot(y, p); l.v.cars[0].wing = Some(w);
        let c = &l.v.cars[0]; let mut cam = Camera::default(); for _ in 0..240 { cam = l.fly.update(w.pos, w.rot, c, y, p, 90.0, &s.phys, 1.0 / 60.0) }
        for left in 0..2 { let m = w.at(pal_vehicle::guns::MUZZLES[left]); let d = pal_vehicle::guns::aim(w.at(vec3(0.0, 1.5, -2.0)), w.nose(), m, 0, 0); let off = cam.fwd().angle_between(m + d * 120.0 - cam.pos).to_degrees(); println!("gun {left}: {off:.2} degrees beside the crosshair at 120 m"); assert!(off < 0.8) } assert!((cam.pos - w.pos).length() < 15.0 && cam.pos.y > w.pos.y);
        // low over the ground it never looks from below it
        let mut f = FlyRig::default(); for i in 0..200 { let cam = f.update(vec3(0.0, 5.3, 0.0), look_rot(0.0, 1.0), c, 0.0, 1.0 + i as f32 * 0.001, 90.0, &s.phys, 1.0 / 60.0); assert!(cam.pos.y > s.phys.ground(cam.pos.x, cam.pos.z) + 0.3) }
    }
    #[test] fn every_part_has_a_mesh() { let mut reg = MeshRegistry::new(); models::register(&mut reg); for k in VehicleKind::ALL { let r = models::rig(k); for stage in 0..5 { r.parts(&models::Pose { stage, lights: true, brake: true, ..Default::default() }, |p, _| { assert!(PARTS.contains(&p), "{p} is not in the list"); assert!(reg.get(&r.mesh(p)).is_some(), "{} missing", r.mesh(p)) }) } } }
}
