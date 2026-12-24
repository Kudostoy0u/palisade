//! pal_living in the match: doors, things to search, falling trees.
use crate::{autorun::Args, cheats, play::Match, scene::View};
use pal_ai::AiDirector;
use pal_core::{scene::*, *};
use pal_living::Living;
use pal_sim::Sim;

/// Leaves away from their resting place are drawn this far; the static copy of all others has its own range.
const RANGE: f32 = 170.0;
/// Birds are small but move, and a flock in the air is news.
const BIRDS: f32 = 260.0;

pub struct Link { pub live: Living, /// where moving leaves were in the last frame and in this one, for motion vectors
    /// by object and mesh: a felled tree is several pieces of one object
    was: Vec<(u32, MeshId, Mat4)>, now: Vec<(u32, MeshId, Mat4)>, /// leaves that are see-through now, and how much
    veils: Vec<(u32, f32)>, /// what is left of a car: drawn in its own colours, or the oil under a red car looks like blood
    wrecks: Vec<MeshId>, /// parts of birds in the last frame and in this one: moving ones only
    flew: Vec<(u32, Mat4)>, fly: Vec<(u32, Mat4)> }
/// How see-through a leaf in the way becomes, and how long it takes to go and to come back (3C).
const VEIL: (f32, f32, f32) = (0.82, 0.12, 0.18);
/// A leaf nearer to the lens than this (m) is in the way, wherever the player stands.
const NEAR: f32 = 0.6;
/// Meshes of pal_living that lie where a car stood.
const WRECKS: [&str; 4] = ["remains/clutter/car_sedan", "remains/clutter/car_pickup", "remains/clutter/van", "remains/clutter/tractor"];
/// Is this leaf between the eye and the body standing at `feet`, or right in front of the eye? `lo`, `hi`: its box in its own space.
fn in_the_way(x: Mat4, lo: Vec3, hi: Vec3, eye: Vec3, feet: Vec3) -> bool {
    let inv = x.inverse(); let e = inv.transform_point3(eye); if !e.is_finite() { return false }
    if x.transform_point3(e.clamp(lo, hi)).distance_squared(eye) < NEAR * NEAR { return true }
    [1.1, 1.65].into_iter().any(|h| { let d = inv.transform_point3(feet + Vec3::Y * h) - e; let (mut a, mut b) = (0.0f32, 1.0f32);
        for k in 0..3 { if d[k].abs() < 1e-6 { if e[k] < lo[k] || e[k] > hi[k] { return false } continue } let (p, q) = ((lo[k] - e[k]) / d[k], (hi[k] - e[k]) / d[k]); a = a.max(p.min(q)); b = b.min(p.max(q)) } a <= b })
}
impl Link {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Link { let l = Living::new(sim, reg); crate::info!("living", "{} doors", l.door_ids().len()); Link { live: l, was: Vec::with_capacity(256), now: Vec::with_capacity(256), veils: Vec::with_capacity(8), wrecks: WRECKS.iter().filter_map(|n| reg.get(n)).collect(), flew: Vec::with_capacity(256), fly: Vec::with_capacity(256) } }
    /// Bots walk through closed doors on their map, because they open them on the way.
    pub fn attach(&self, sim: &Sim, ai: &mut AiDirector) { ai.set_doors(sim, self.live.door_ids()) }
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame], ai: Option<&AiDirector>) {
        let bot = |id: ActorId| sim.actors.get(id as usize).is_some_and(|a| a.bot); self.live.assist(sim, inputs, bot);
        if let Some(ai) = ai { self.live.assist_search(sim, inputs, |id| bot(id) && ai.is_calm(id)) }
    }
    pub fn after(&mut self, sim: &mut Sim, ai: Option<&mut AiDirector>) { self.live.after(sim); if let Some(ai) = ai { self.live.noises(|who, pos, r| ai.noise(who, pos, r)) } }
    /// `shaking`: objects the stage draws itself while they wobble, doors included (it asks `Extra::placed`).
    /// `body`: where the watched player stands, if the picture is his own view.
    pub fn draw(&mut self, w: &WorldData, reg: &MeshRegistry, body: Option<Vec3>, dt: f32, alpha: f32, cam: &Camera, v: &View, shaking: &[u32], out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        // A leaf that comes to rest while it still wobbles is shown again by the stage when the wobble ends.
        self.live.drain_visible(|o, show| if !(show && shaking.contains(&o)) { cmds.push((o, show)) });
        std::mem::swap(&mut self.was, &mut self.now); self.now.clear(); let (was, now, falls, veils, wrecks) = (&self.was, &mut self.now, &self.live.trees.falls, &mut self.veils, &self.wrecks);
        for k in veils.iter_mut() { k.1 -= dt / VEIL.2 } veils.retain(|k| k.1 > 0.0);
        self.live.draw(w, cam.pos, RANGE, alpha, |d| { let (i, p, q) = (d.object, d.pos, d.rot); let Some(o) = w.objects.get(i as usize) else { return }; let x = Mat4::from_scale_rotation_translation(Vec3::splat(o.scale), q, p); now.push((i, d.mesh, x));
            // a crown is far from the foot of its tree
            let reach = if falls.iter().any(|f| f.object == i) { 25.0 } else { 9.0 }; if shaking.contains(&i) || !v.sees(p, reach) { return }
            let mut n = Instance::new(x); if let Some(k) = was.iter().find(|k| k.0 == i && k.1 == d.mesh) { n.prev = k.2 } if let Some(b) = body.filter(|_| p.distance_squared(cam.pos) < 64.0 && !falls.iter().any(|f| f.object == i)) { let a = reg.asset(d.mesh);
                if in_the_way(x, a.min, a.max, cam.pos, b) { let up = dt / VEIL.1; match veils.iter_mut().find(|k| k.0 == i) { Some(k) => k.1 = (k.1 + dt / VEIL.2 + up).min(1.0), None => veils.push((i, up.clamp(0.01, 1.0))) } } }
            if let Some(k) = veils.iter().find(|k| k.0 == i) { n.fx.z = -VEIL.0 * k.1.clamp(0.0, 1.0) }
            n.tint = if wrecks.contains(&d.mesh) { Vec4::ONE } else { crate::scene::lin([o.tint[0], o.tint[1], o.tint[2]]).extend(1.0) }; out.instances.push((d.mesh, n)) });
        if self.live.alive { std::mem::swap(&mut self.flew, &mut self.fly); self.fly.clear(); let (flew, fly) = (&self.flew, &mut self.fly); let mut hint = 0;
            // birds come in the same order every frame, so the place of the last one found is where the next one is
            self.live.animals.draw(cam.pos, BIRDS, alpha, |b| { let x = Mat4::from_rotation_translation(b.rot, b.pos); fly.push((b.id, x)); let was = (0..flew.len()).map(|k| (hint + k) % flew.len()).take(64).find(|k| flew[*k].0 == b.id); if let Some(k) = was { hint = k + 1 }
                if v.sees(b.pos, 0.8) { let mut n = Instance::new(x); if let Some(k) = was { n.prev = flew[k].1 } out.instances.push((b.mesh, n)) } }) }
    }
}
/// `door [DIST]`: stand before the nearest closed door and look at its middle.
pub fn cheat(m: &mut Match, a: &Args) -> Result<(), String> {
    let me = m.me().mv.pos; let l = m.extra.living.as_ref().ok_or("no doors in this match")?;
    let p = l.live.door_ids().iter().filter_map(|i| l.live.doors.by_object(*i)).filter(|d| d.closed()).map(|d| d.middle()).min_by(|x, y| x.distance_squared(me).total_cmp(&y.distance_squared(me))).ok_or("no closed door")?;
    // From where one stands now if that works, so a script can choose the side; else the most open side.
    let d = a.opt(1, 1.8)?; let side = (me - p) * vec3(1.0, 0.0, 1.0); let q = p + side.normalize_or(Vec3::Z) * d;
    if side.length() < 9.0 { let y = m.sim.phys.raycast(q + Vec3::Y * 0.5, Vec3::NEG_Y, 4.0, |_| false).map_or(m.sim.phys.ground(q.x, q.z), |h| h.pos.y); cheats::put(m, 0, vec3(q.x, y, q.z)) } else { cheats::stand_before(m, p, d) } cheats::aim_at(m, p); Ok(())
}
/// `birds gull|crow|sparrow [DIST] [SIDE]`: stand DIST metres from the nearest flock that sits, crouched steps away, and aim at its first bird, or SIDE metres beside it.
/// `birds on|off`: with or without them, to measure what they cost.
pub fn birds(m: &mut Match, a: &Args) -> Result<(), String> {
    if let Some(on) = match a.s(1) { "on" => Some(true), "off" => Some(false), _ => None } { m.extra.living.as_mut().ok_or("no living world in this match")?.live.alive = on; return Ok(()) }
    let me = m.me().mv.pos; let l = m.extra.living.as_ref().ok_or("no living world in this match")?;
    let mut sit: Vec<(f32, Vec3, Vec3)> = l.live.animals.flocks.iter().filter(|f| !f.gone && f.mood == pal_living::animals::Mood::Sit && format!("{:?}", f.kind).eq_ignore_ascii_case(a.s(1))).map(|f| { let k = (0..6).find(|k| f.has(*k)).unwrap_or(0); (f.at.distance_squared(me), f.at, f.place(k, 0.0) + Vec3::Y * 0.17) }).collect(); sit.sort_by(|x, y| x.0.total_cmp(&y.0));
    if sit.is_empty() { return Err("no such flock sits".into()) }
    // the first bird that can be seen from there: a roof edge or a hill in between proves nothing about the shot
    for (n, (_, at, bird)) in sit.iter().enumerate() { cheats::stand_before(m, vec3(at.x, m.sim.phys.ground(at.x, at.z), at.z), a.opt(2, 16.0)?); let d = (*bird - m.me().mv.pos).normalize_or(Vec3::Z); cheats::aim_at(m, *bird + d.cross(Vec3::Y).normalize_or_zero() * a.opt(3, 0.0)?);
        let eye = pal_move::aim(&m.me().mv, 1.0, &m.sim.phys, 0.1).0; let w = *bird - eye; if m.sim.phys.raycast(eye, w.normalize_or(Vec3::Z), (w.length() - 0.4).max(0.0), |_| false).is_none() { crate::info!("birds", "in sight at {bird}, number {n}, {:.1} m", w.length()); return Ok(()) } }
    Err("none of them can be seen from that far".into())
}
/// `lamp [DIST] [SKIP]`: stand before the nearest street lamp that still shines and whose glass can be seen, and aim at the glass.
pub fn lamp(m: &mut Match, a: &Args) -> Result<(), String> {
    let me = m.me().mv.pos; let l = m.extra.living.as_ref().ok_or("no living world in this match")?; let w = &m.sim.world;
    let mut v: Vec<(f32, Vec3)> = l.live.lamps.shining(w).filter(|q| l.live.lamps.is_post(w, q.0)).map(|q| (q.1.distance_squared(me), q.1)).collect(); v.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (_, c) in v.into_iter().skip(a.opt(2, 0.0)? as usize) { cheats::stand_before(m, vec3(c.x, m.sim.phys.ground(c.x, c.z), c.z), a.opt(1, 6.0)?); cheats::aim_at(m, c);
        let eye = pal_move::aim(&m.me().mv, 1.0, &m.sim.phys, 0.1).0; let d = c - eye; if m.sim.phys.raycast(eye, d.normalize_or(Vec3::Z), (d.length() - 0.5).max(0.0), |_| false).is_none() { crate::info!("lamp", "in sight at {c}, {:.1} m", d.length()); return Ok(()) } }
    Err("no lamp that still shines can be seen from that far".into())
}
/// `search fridge|till|toolbag|coolbox [DIST]`: stand before the nearest one nobody has searched and look at it.
pub fn search(m: &mut Match, a: &Args) -> Result<(), String> {
    let me = m.me().mv.pos; let l = m.extra.living.as_ref().ok_or("no living world in this match")?;
    let p = l.live.stores.all.iter().filter(|s| !s.done && format!("{:?}", s.what).eq_ignore_ascii_case(a.s(1))).map(|s| s.pos).min_by(|x, y| x.distance_squared(me).total_cmp(&y.distance_squared(me))).ok_or("nothing like that left to search")?;
    cheats::stand_before(m, p, a.opt(2, 1.5)?); cheats::aim_at(m, p); Ok(())
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn only_a_leaf_in_the_way_fades() {
        let (lo, hi) = (vec3(0.0, 0.0, -0.03), vec3(1.0, 2.1, 0.03)); let x = Mat4::from_translation(vec3(-0.5, 0.0, 2.0)); let feet = Vec3::ZERO;
        assert!(in_the_way(x, lo, hi, vec3(0.0, 1.7, 4.0), feet)); // between
        assert!(!in_the_way(x, lo, hi, vec3(0.0, 1.7, -4.0), feet)); // behind him
        assert!(!in_the_way(x, lo, hi, vec3(3.0, 1.7, 4.0), feet)); // beside
        assert!(in_the_way(x, lo, hi, vec3(0.0, 1.7, 1.6), vec3(0.0, 0.0, -2.0))); // right in front of the lens
    }
}
