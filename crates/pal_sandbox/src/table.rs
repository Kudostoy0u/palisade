//! The Squall Table at High Camp: the whole island in plaster under a pendulum. In the last seconds before the squall stops, whoever stands at the table
//! learns where the next circle will be. Only that one person: mates have to be told. The needle swings over the place, and the lamp tells everybody
//! outside that somebody is in there.
use crate::*;

/// The switch of the whole rule. It needs `high/squall_needle` in pal_props and pal_world, and the ring on the map in pal_ui.
pub const PLACED: bool = true;
/// How close one has to stand to the middle of the table, across the floor.
pub const NEAR: f32 = 3.0;
/// The needle hangs this high over the floor of the hut; the plaster lies at `TOP` and shows `ISLAND` metres of world on `WIDE` metres of table, north up.
pub const HANG: f32 = 2.6;
const TOP: f32 = 1.0;
const ISLAND: f32 = 1950.0;
const WIDE: f32 = 2.98;
/// One swing takes about this long, and it comes to rest after about four of them.
const SWING: f32 = 2.1;

/// `object` = the island's own needle at rest, which this one takes the place of. `floor` = under the middle of the table.
#[derive(Clone, Copy, Debug)]
pub struct TableSpot { pub floor: Vec3, pub rot: Quat, pub object: u32 }
impl TableSpot {
    /// The table on this island, if it is switched on and its needle hangs there.
    pub(crate) fn find(w: &WorldData, reg: &MeshRegistry) -> Option<TableSpot> { if !PLACED { return None } let m = reg.get("high/squall_needle")?; w.objects.iter().position(|o| o.mesh == m).map(|k| { let o = &w.objects[k]; TableSpot { floor: o.pos - Vec3::Y * HANG, rot: o.rot, object: k as u32 } }) }
    fn by(&self, a: &Actor) -> bool { let d = a.mv.pos - self.floor; a.alive && a.mv.mode == MoveMode::Ground && d.y.abs() < 2.0 && xz(d).length_squared() < NEAR * NEAR }
}

#[derive(Default)]
pub struct Table { pub spot: Option<TableSpot>, /// 0 nobody there .. 1 somebody at the table
    pub lamp: f32, /// where the needle points, metres on the table from its middle, and how fast that moves
    needle: Vec2, vel: Vec2, /// what each actor learnt last: a squall phase and the middle of the circle after it
    knows: Vec<Option<(u32, Vec2)>> }
impl Table {
    pub fn new(spot: Option<TableSpot>, actors: usize) -> Table { Table { spot, knows: vec![None; if spot.is_some() { actors } else { 0 }], ..Default::default() } }
    /// The circle after the next one, for somebody who has seen it, until the squall stops and everybody sees it.
    pub fn knows(&self, sim: &Sim, id: ActorId) -> Option<(Vec2, f32)> {
        let (phase, mid) = (*self.knows.get(id as usize)?)?; let s = &sim.storm; if !s.active || !s.shrinking || s.phase != phase { return None } Some((mid, STORM_PHASES.get(phase as usize + 1)?.radius))
    }
    pub(crate) fn step(&mut self, sim: &mut Sim) {
        let Some(spot) = self.spot else { return }; let coming = sim.storm.coming.filter(|_| sim.storm.active && sim.storm.shrinking); let mut there = false;
        for (k, a) in self.knows.iter_mut().zip(&sim.actors) {
            if !spot.by(a) { continue } there = true; let Some(c) = coming else { continue }; let new = Some((sim.storm.phase, c));
            if *k != new { *k = new; sim.events.push(GameEvent::Sandbox(SandboxEvent::SquallSeen { actor: a.id, pos: spot.floor + Vec3::Y * HANG })) }
        }
        self.swing(sim, there, coming);
    }
    /// The needle rests on the circle everybody knows. The one after it shows only while somebody stands there.
    fn swing(&mut self, sim: &Sim, there: bool, coming: Option<Vec2>) {
        self.lamp = (self.lamp + if there { DT * 2.5 } else { -DT * 0.8 }).clamp(0.0, 1.0); let Some(spot) = self.spot else { return };
        let c = coming.filter(|_| there).unwrap_or(sim.storm.next_center) / ISLAND * WIDE; let c = spot.rot.inverse() * vec3(c.x, 0.0, c.y); let half = Vec2::splat(WIDE * 0.5); let to = vec2(c.x, c.z).clamp(-half, half);
        let w = std::f32::consts::TAU / SWING; self.vel += ((to - self.needle) * w * w - self.vel * 0.55) * DT; self.needle += self.vel * DT;
    }
    /// On a machine that decides nothing: the only knowledge that ever arrives here is that of its own player.
    pub(crate) fn coast(&mut self, sim: &Sim) {
        let Some(spot) = self.spot else { return }; let there = sim.actors.iter().any(|a| spot.by(a)); let s = &sim.storm; let mine = self.knows.iter().flatten().find(|k| s.shrinking && k.0 == s.phase).map(|k| k.1); self.swing(sim, there, mine)
    }
    pub(crate) fn seats(&self) -> usize { self.knows.len() }
    /// What one actor learnt, for that player alone: phase + 1 and place; phase 0 = nothing.
    pub(crate) fn tell(&self, i: usize) -> [f32; 3] { match self.knows.get(i) { Some(Some((p, c))) => [*p as f32 + 1.0, c.x, c.y], _ => [0.0; 3] } }
    pub(crate) fn hear(&mut self, i: usize, [phase, x, z]: [f32; 3]) { if let Some(k) = self.knows.get_mut(i) { let edge = Vec2::splat(WORLD_HALF); *k = (phase >= 1.0).then(|| (phase as u32 - 1, vec2(x, z).clamp(-edge, edge))) } }
    pub(crate) fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        let Some(s) = self.spot else { return }; if s.floor.distance_squared(eye) > range * range { return }
        f(models::NEEDLE, s.floor + Vec3::Y * HANG, s.rot * Quat::from_rotation_arc(Vec3::NEG_Y, vec3(self.needle.x, TOP - HANG, self.needle.y).normalize_or(Vec3::NEG_Y)), 1.0);
    }
    pub(crate) fn ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        let Some(s) = self.spot else { return }; if self.lamp <= 0.0 || s.floor.distance_squared(eye) > range * range * 9.0 { return }
        f(Ambience { key: 0x7400_0000, kind: AmbienceKind::TableLamp, pos: s.floor + s.rot * vec3(0.0, 2.5, -1.1), dir: Vec3::NEG_Y, size: 1.5, k: self.lamp })
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for k in self.knows.iter().flatten() { u((k.0 as u64) << 40 ^ (k.1.x.to_bits() as u64).rotate_left(17) ^ k.1.y.to_bits() as u64) } }
}
