//! pal_sandbox in the match: food on the ground, fuel stops, the brine works.
use crate::{autorun::Args, cheats, play::Match, scene::View};
use pal_ai::AiDirector;
use pal_core::{sandbox::*, scene::*, *};
use pal_fx::Fx;
use pal_sandbox::{bots::Assist, models, Sandbox, Sites, TankKind};
use pal_sim::Sim;

/// Food is drawn this near; pumps, drums and the works carry on further (see their `draw`).
const RANGE: f32 = 90.0;
/// How far fires, leaks and alarms are reported: as far as Audio listens.
const HEARD: f32 = 120.0;

pub struct Link { pub sb: Sandbox, assist: Assist, /// objects of the island that the sandbox took over
    pub hidden: Vec<u32>, /// (mesh, radius around its origin) by `models::NAMES`
    meshes: Vec<Option<(MeshId, f32)>>, /// the grappler without its hook: body, trigger, drum
    gun: Option<[MeshId; 3]>, /// what lasts near the camera this frame, for effects and sound
    pub amb: Vec<Ambience> }
impl Link {
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Link {
        let t = std::time::Instant::now(); let sites = Sites::plan(&sim.world, reg, &sim.phys, seed); let hidden = sites.tanks.iter().filter_map(|t| t.object).collect(); let sb = Sandbox::with_sites(sim, sites, seed);
        let meshes = models::NAMES.iter().map(|n| { let i = reg.get(n); if i.is_none() { crate::warn!("sandbox", "missing mesh {n}") } i.map(|i| { let a = reg.asset(i); (i, a.min.abs().max(a.max.abs()).length()) }) }).collect();
        crate::info!("sandbox", "{} food, {} tanks, {} pools in {:.2}s", sb.food.items.len(), sb.fuel.tanks.len(), sb.pools.pools.len(), t.elapsed().as_secs_f32());
        let part = |n: &str| reg.get(n); let gun = part("gear/grappler_body").zip(part("gear/grappler_trigger")).zip(part("gear/grappler_drum")).map(|((a, b), c)| [a, b, c]);
        Link { assist: Assist::new(sim), sb, hidden, meshes, gun, amb: Vec::with_capacity(32) }
    }
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame], ai: &AiDirector) { self.assist.run(&mut self.sb, sim, inputs, &|id| ai.is_calm(id)) }
    pub fn after(&mut self, sim: &mut Sim, ai: Option<&mut AiDirector>) { self.sb.after(sim); if let Some(ai) = ai { for (lo, hi) in &self.sb.changed { ai.mark_dirty(*lo, *hi) } } self.sb.changed.clear() }
    pub fn draw(&mut self, cam: &Camera, v: &View, fx: &mut Fx, out: &mut FrameScene) {
        let meshes = &self.meshes; self.sb.draw(cam.pos, RANGE, |k, p, q, s| if let Some((mesh, r)) = meshes.get(k).copied().flatten() { if v.sees(p, r * s) { out.instances.push((mesh, Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(s), q, p)))) } });
        self.amb.clear(); let amb = &mut self.amb; self.sb.ambience(cam.pos, HEARD, |a| amb.push(a));
        fx.sandbox(&self.amb);
    }
    /// The parts of a grappler whose hook is out, and the drum's turn: it unwinds and winds up with the line.
    pub fn open_gun(&self, a: &pal_sim::Actor) -> Option<([MeshId; 3], Mat4)> {
        if a.held() != Some(ItemKind::Grappler) { return None } let s = self.sb.hooked(a.id)?; let at = vec3(0.0, -0.017, -0.133); let turn = (s.at.distance(a.mv.pos) / 0.05).rem_euclid(std::f32::consts::TAU);
        Some((self.gun?, Mat4::from_translation(at) * Mat4::from_rotation_x(turn) * Mat4::from_translation(-at)))
    }
    /// After `Stage::build`, before `draw`: the line starts at the muzzle that was drawn.
    pub fn hands(&mut self, sim: &Sim, stage: &crate::scene::Stage) {
        for a in &sim.actors { if a.held() == Some(ItemKind::Grappler) && self.sb.hooked(a.id).is_some() { if let Some(x) = stage.held_at(a.id as usize) { self.sb.set_muzzle(a.id, x.transform_point3(pal_gear::sockets(ItemKind::Grappler).muzzle)) } } }
    }
    /// For the player's own eyes only: where the pad in hand would stand, as a hologram like the building pieces.
    pub fn own(&self, sim: &Sim, id: ActorId, yaw: f32, pitch: f32, out: &mut FrameScene) {
        let meshes = &self.meshes; let mut ok = true; self.sb.draw_own(sim, id, yaw, pitch, |k, p, q, s| if let Some((mesh, _)) = meshes.get(k).copied().flatten() { let mut i = Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(s), q, p)); ok &= k != models::RING_NO; if k == models::PAD { i.fx.y = if ok { 1.0 } else { 2.0 } } out.instances.push((mesh, i)) });
    }
    /// Somebody on a cargo line: the view widens with the speed and leans with the swing. Before `CameraRig::update`.
    pub fn camera(&self, id: ActorId, rig: &mut pal_move::CameraRig) { let r = self.sb.ride(id); rig.ride = r.map_or(0.0, |r| (r.speed / pal_sandbox::line::TOP).clamp(0.0, 1.0)); rig.bank = r.map_or(0.0, |r| r.sway) }
    pub fn hud(&self, sim: &Sim, id: ActorId, h: &mut HudState) { h.sandbox = self.sb.hud(sim, id); if let Some((name, t)) = h.sandbox.progress { h.progress = Some((name.into(), t)) } }
}
/// `food apple|saltberry|tincap|cabbage [DIST]`, `pump [DIST]`, `brine`: stand before the nearest one and look at it. `line [N]`: at the start of a cargo line, looking along it.
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> {
    let me = m.me().mv.pos; let l = m.extra.sandbox.as_ref().ok_or("no sandbox in this match")?; let near = |i: &mut dyn Iterator<Item = Vec3>| i.min_by(|x, y| x.distance_squared(me).total_cmp(&y.distance_squared(me)));
    if a.s(0) == "line" { let n = a.opt(1, 0.0)?.max(0.0) as usize; let (s, e) = l.sb.lines.lines.get(n).map(|l| (l.a, l.b)).ok_or("no such line on this island")?; let to = ((e - s) * vec3(1.0, 0.0, 1.0)).normalize_or(Vec3::NEG_Z);
        // some posts stand at the edge of a platform: of the places around it, the one with the highest floor, the way of the cable first
        let floor = |p: Vec3| m.sim.phys.raycast(p + Vec3::Y * 1.0, Vec3::NEG_Y, 6.0, |_| false).map_or(m.sim.phys.ground(p.x, p.z), |h| h.pos.y);
        let p = [0.0f32, 0.9, -0.9, 1.6, -1.6, 2.4, -2.4, 3.1].map(|a| s + Quat::from_rotation_y(a) * to * 1.4).map(|p| vec3(p.x, floor(p), p.z)).into_iter().reduce(|a, b| if b.y > a.y + 0.4 { b } else { a }).unwrap_or(s); cheats::put(m, 0, p); m.yaw = math::dir_to_yaw_pitch(to).0; m.pitch = -0.05; return Ok(()) }
    let (p, d, up) = match a.s(0) {
        "food" => { let f = Food::ALL.into_iter().find(|f| format!("{f:?}").eq_ignore_ascii_case(a.s(1))).ok_or("unknown food")?; (near(&mut l.sb.food.items.iter().filter(|i| i.food == f && !i.gone).map(|i| i.pos)), a.opt(2, 1.6)?, 0.1) }
        "pump" => (near(&mut l.sb.fuel.tanks.iter().filter(|t| t.kind == TankKind::Pump && !t.dead).map(|t| t.pos)), a.opt(1, 9.0)?, 1.0),
        _ => (l.sb.pools.pools.first().map(|p| p.pos), a.opt(1, 12.0)?, 0.5),
    };
    let p = p.ok_or("none on this island")?; cheats::stand_before(m, p, d); cheats::aim_at(m, p + Vec3::Y * up); Ok(())
}
