//! pal_living in the match: doors.
use crate::{autorun::Args, cheats, play::Match, scene::View};
use pal_ai::AiDirector;
use pal_core::{scene::*, *};
use pal_living::Living;
use pal_sim::Sim;

/// Leaves away from their resting place are drawn this far; the static copy of all others has its own range.
const RANGE: f32 = 170.0;

pub struct Link { pub live: Living, /// where moving leaves were in the last frame and in this one, for motion vectors
    was: Vec<(u32, Mat4)>, now: Vec<(u32, Mat4)> }
impl Link {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Link { let l = Living::new(sim, reg); crate::info!("living", "{} doors", l.door_ids().len()); Link { live: l, was: Vec::with_capacity(32), now: Vec::with_capacity(32) } }
    /// Bots walk through closed doors on their map, because they open them on the way.
    pub fn attach(&self, sim: &Sim, ai: &mut AiDirector) { ai.set_doors(sim, self.live.door_ids()) }
    pub fn think(&mut self, sim: &Sim, inputs: &mut [InputFrame]) { self.live.assist(sim, inputs, |id| sim.actors.get(id as usize).is_some_and(|a| a.bot)) }
    pub fn after(&mut self, sim: &mut Sim, ai: Option<&mut AiDirector>) { self.live.after(sim); if let Some(ai) = ai { self.live.noises(|who, pos, r| ai.noise(who, pos, r)) } }
    /// `shaking`: objects the stage draws itself while they wobble, doors included (it asks `Extra::placed`).
    pub fn draw(&mut self, w: &WorldData, alpha: f32, cam: &Camera, v: &View, shaking: &[u32], out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        // A leaf that comes to rest while it still wobbles is shown again by the stage when the wobble ends.
        self.live.doors.drain_visible(|o, show| if !(show && shaking.contains(&o)) { cmds.push((o, show)) });
        std::mem::swap(&mut self.was, &mut self.now); self.now.clear(); let (was, now) = (&self.was, &mut self.now);
        self.live.doors.draw(cam.pos, RANGE, alpha, |i, p, q| { let Some(o) = w.objects.get(i as usize) else { return }; let x = Mat4::from_scale_rotation_translation(Vec3::splat(o.scale), q, p); now.push((i, x));
            if shaking.contains(&i) || !v.sees(p, 3.0) { return }
            let mut n = Instance::new(x); if let Some(k) = was.iter().find(|k| k.0 == i) { n.prev = k.1 } n.tint = crate::scene::lin([o.tint[0], o.tint[1], o.tint[2]]).extend(1.0); out.instances.push((o.mesh, n)) });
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
