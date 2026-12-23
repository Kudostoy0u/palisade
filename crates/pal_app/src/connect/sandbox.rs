//! pal_sandbox in the match: food on the ground, fuel stops, the brine works.
use crate::{autorun::Args, cheats, play::Match, scene::View};
use pal_ai::AiDirector;
use pal_core::{sandbox::*, scene::*, *};
use pal_fx::{Emitter, Fx};
use pal_sandbox::{bots::Assist, models, Sandbox, Sites, TankKind};
use pal_sim::Sim;

/// Food is drawn this near; pumps, drums and the works carry on further (see their `draw`).
const RANGE: f32 = 90.0;
/// How far fires, leaks and alarms are reported: as far as Audio listens.
const HEARD: f32 = 120.0;

pub struct Link { pub sb: Sandbox, assist: Assist, /// objects of the island that the sandbox took over
    pub hidden: Vec<u32>, /// (mesh, radius around its origin) by `models::NAMES`
    meshes: Vec<Option<(MeshId, f32)>>, /// what lasts near the camera this frame, for effects and sound
    pub amb: Vec<Ambience> }
impl Link {
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Link {
        let t = std::time::Instant::now(); let sites = Sites::plan(&sim.world, reg, &sim.phys, seed); let hidden = sites.tanks.iter().filter_map(|t| t.object).collect(); let sb = Sandbox::with_sites(sim, sites, seed);
        let meshes = models::NAMES.iter().map(|n| { let i = reg.get(n); if i.is_none() { crate::warn!("sandbox", "missing mesh {n}") } i.map(|i| { let a = reg.asset(i); (i, a.min.abs().max(a.max.abs()).length()) }) }).collect();
        crate::info!("sandbox", "{} food, {} tanks, {} pools in {:.2}s", sb.food.items.len(), sb.fuel.tanks.len(), sb.pools.pools.len(), t.elapsed().as_secs_f32());
        Link { assist: Assist::new(sim), sb, hidden, meshes, amb: Vec::with_capacity(32) }
    }
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame], ai: &AiDirector) { self.assist.run(&mut self.sb, sim, inputs, &|id| ai.is_calm(id)) }
    pub fn after(&mut self, sim: &mut Sim, ai: Option<&mut AiDirector>) { self.sb.after(sim); if let Some(ai) = ai { for (lo, hi) in &self.sb.changed { ai.mark_dirty(*lo, *hi) } } self.sb.changed.clear() }
    pub fn draw(&mut self, cam: &Camera, v: &View, fx: &mut Fx, out: &mut FrameScene) {
        let meshes = &self.meshes; self.sb.draw(cam.pos, RANGE, |k, p, q, s| if let Some((mesh, r)) = meshes.get(k).copied().flatten() { if v.sees(p, r * s) { out.instances.push((mesh, Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(s), q, p)))) } });
        self.amb.clear(); let amb = &mut self.amb; self.sb.ambience(cam.pos, HEARD, |a| amb.push(a));
        // Burning fuel borrows the campfire until VFX has a fire of its own: one in the middle and a ring that fills the burning ground.
        for a in &self.amb { if a.kind != AmbienceKind::Fire || a.k < 0.3 || !v.sees(a.pos, a.size + 1.0) { continue } let n = ((a.size * 2.0) as u32).clamp(1, 4);
            for i in 0..n { let o = if i == 0 { Vec3::ZERO } else { let w = i as f32 * std::f32::consts::TAU / (n - 1) as f32 + a.key as f32; vec3(w.cos(), 0.0, w.sin()) * a.size * 0.6 }; fx.emitter(64 << 32 | (a.key as u64 & 0xFFF_FFFF) << 3 | i as u64, Emitter::Campfire, a.pos + o) } }
    }
    pub fn hud(&self, sim: &Sim, id: ActorId, h: &mut HudState) { h.sandbox = self.sb.hud(sim, id); if let Some((name, t)) = h.sandbox.progress { h.progress = Some((name.into(), t)) } }
}
/// `food apple|saltberry|tincap|cabbage [DIST]`, `pump [DIST]`, `brine`: stand before the nearest one and look at it.
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> {
    let me = m.me().mv.pos; let l = m.extra.sandbox.as_ref().ok_or("no sandbox in this match")?; let near = |i: &mut dyn Iterator<Item = Vec3>| i.min_by(|x, y| x.distance_squared(me).total_cmp(&y.distance_squared(me)));
    let (p, d, up) = match a.s(0) {
        "food" => { let f = Food::ALL.into_iter().find(|f| format!("{f:?}").eq_ignore_ascii_case(a.s(1))).ok_or("unknown food")?; (near(&mut l.sb.food.items.iter().filter(|i| i.food == f && !i.gone).map(|i| i.pos)), a.opt(2, 1.6)?, 0.1) }
        "pump" => (near(&mut l.sb.fuel.tanks.iter().filter(|t| t.kind == TankKind::Pump && !t.dead).map(|t| t.pos)), a.opt(1, 9.0)?, 1.0),
        _ => (l.sb.pools.pools.first().map(|p| p.pos), a.opt(1, 12.0)?, 0.5),
    };
    let p = p.ok_or("none on this island")?; cheats::stand_before(m, p, d); cheats::aim_at(m, p + Vec3::Y * up); Ok(())
}
