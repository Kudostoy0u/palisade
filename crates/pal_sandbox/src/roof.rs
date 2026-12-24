//! The roof of a fuel stop. A pump that blows under it breaks the column on its side: the roof groans, tips over the other column and comes to rest
//! like a ramp. Nothing here falls without a warning.
use crate::*;
use pal_core::phys::*;

/// Seconds of groaning, seconds of falling.
pub const GROAN: f32 = 0.8;
pub const FALL: f32 = 1.05;
/// What it does to somebody it comes down on.
pub const CRUSH: f32 = 40.0;
/// Column from the middle, underside, half length, half depth.
const COL: f32 = 3.6; const UNDER: f32 = 4.6; const LONG: f32 = 5.0; const DEEP: f32 = 3.5;
const HALF: Vec3 = vec3(LONG, 0.28, DEEP);

pub struct Roof { object: u32, pub pos: Vec3, rot: Quat, /// +1 or -1: the end that comes down, in its own x
    side: f32, /// steepest tilt; seconds since the blast, below 0 while it stands
    tilt: f32, pub t: f32, by: Option<ActorId>, /// 0 the world's roof stands, 1 it falls, 2 it lies
    built: u8, cols: Vec<ColliderId> }
impl Roof {
    /// What one can walk into follows the fall.
    fn settle(&mut self, sim: &mut Sim, changed: &mut Vec<(Vec3, Vec3)>) {
        let own = Owner::Object(self.object); if self.t >= GROAN && self.built == 0 { self.built = 1; if let Some(o) = sim.objects.get_mut(self.object as usize) { o.alive = false; for c in std::mem::take(&mut o.colliders) { sim.phys.remove(c) } } self.cols = sim.phys.add_all(&frame_shapes(self.side), self.pos, self.rot, 1.0, own) }
        if self.down() && self.built == 1 { self.built = 2; let (p, s) = self.place(); self.cols.extend(sim.phys.add_all(&roof_shapes(), p, s, 1.0, own)); let mid = p + s * vec3(0.0, UNDER + 0.3, 0.0); if changed.len() < 64 { changed.push((mid - vec3(6.5, 4.0, 6.5), mid + vec3(6.5, 4.0, 6.5))) } }
    }
    fn groan(&self, sim: &mut Sim) { if (0.0..GROAN).contains(&self.t) { if let Some(o) = sim.objects.get_mut(self.object as usize) { o.shake = o.shake.max(0.35 + 0.5 * self.t / GROAN) } } }
    pub(crate) fn tell(&self) -> [f32; 3] { if self.t < 0.0 { [-1.0, 0.0, 0.0] } else { [self.t, self.side, self.tilt] } }
    /// Follows by itself.
    pub(crate) fn drift(t: &mut f32) { if (0.0..=GROAN + FALL + 1.0).contains(t) { *t += DT } }
    pub fn down(&self) -> bool { self.t >= GROAN + FALL }
    /// Where the slab is now: it turns about the top of the column that holds.
    fn place(&self) -> (Vec3, Quat) {
        let t = (self.t - GROAN) / FALL; let k = if t <= 0.0 { 0.0 } else if t < 1.0 { t * t } else { let u = (self.t - GROAN - FALL) * 9.0; 1.0 - 0.03 * (u.sin() * (-u * 0.7).exp()).max(0.0) };
        let q = self.rot * Quat::from_rotation_z(-self.side * self.tilt * k); let p = vec3(-self.side * COL, UNDER, 0.0); (self.pos + self.rot * p - q * p, q)
    }
}
#[derive(Default)]
pub struct Roofs { pub list: Vec<Roof>, near: Vec<Near>, hit: Vec<Owner> }
impl Roofs {
    pub fn new(sim: &Sim, objects: &[u32]) -> Roofs {
        Roofs { list: objects.iter().filter_map(|k| sim.world.objects.get(*k as usize).map(|o| Roof { object: *k, pos: o.pos, rot: o.rot, side: 1.0, tilt: 0.5, t: -1.0, by: None, built: 0, cols: vec![] })).collect(), near: Vec::with_capacity(128), hit: Vec::with_capacity(64) }
    }
    /// After the fuel: `from` = first event of this step.
    pub fn step(&mut self, sim: &mut Sim, from: usize, fuel: &mut Fuel, changed: &mut Vec<(Vec3, Vec3)>) {
        for j in from..sim.events.len() { let GameEvent::Sandbox(SandboxEvent::FuelBlast { by, pos, drum: false, .. }) = sim.events[j] else { continue };
            for r in &mut self.list { let q = r.rot.inverse() * (pos - r.pos); if r.t >= 0.0 || q.x.abs() > LONG + 1.0 || q.z.abs() > DEEP + 1.0 || !(-1.0..UNDER).contains(&q.y) || !sim.objects.get(r.object as usize).is_some_and(|o| o.alive) { continue }
                r.t = 0.0; r.by = by; r.side = if q.x < 0.0 { -1.0 } else { 1.0 }; let e = r.pos + r.rot * Vec3::X * r.side * LONG; let g = sim.phys.ground(e.x, e.z) - r.pos.y; r.tilt = ((UNDER - g) / (COL + LONG)).clamp(0.2, 0.75).asin();
                sim.events.push(GameEvent::Sandbox(SandboxEvent::RoofBreak { pos: r.pos + Vec3::Y * (UNDER + 0.3), half: HALF, rot: r.rot, secs: GROAN + FALL })) } }
        for k in 0..self.list.len() { let r = &mut self.list[k]; if r.t < 0.0 || r.t > GROAN + FALL + 1.0 { continue } let was = r.t; r.groan(sim); r.t += DT; r.settle(sim, changed);
            if was < GROAN + FALL && r.down() { let (p, s) = r.place(); let mid = p + s * vec3(0.0, UNDER + 0.3, 0.0); let by = r.by;
                sim.events.push(GameEvent::Sandbox(SandboxEvent::RoofDown { pos: mid, half: HALF, rot: s }));
                // whoever stands where the slab lies now; room to stand under the high end is room to live
                let under = |c: Vec3| { let l = s.inverse() * (c - p); l.x.abs() < LONG && l.z.abs() < DEEP && (UNDER - 1.35..UNDER + 0.6).contains(&l.y) };
                for v in 0..sim.actors.len() { let a = &sim.actors[v]; if !a.alive || !under(a.center()) && !under(a.mv.pos + Vec3::Y * 0.3) { continue } let c = a.center(); let d = fuel.allow(v, CRUSH, sim.time); if d > 0.0 { hook::harm(sim, v, by, d, c); } }
                for c in &fuel.cars { if under(c.pos + Vec3::Y * 0.7) && fuel.out.len() < fuel.out.capacity() { fuel.out.push(CarOut { vehicle: c.id, damage: 150.0, by, ..Default::default() }) } }
                let (near, hit) = (&mut self.near, &mut self.hit); near.clear(); hit.clear(); sim.phys.gather(mid - vec3(5.5, 3.0, 5.5), mid + vec3(5.5, 3.0, 5.5), near);
                for n in near.iter() { if matches!(n.owner, Owner::Piece(_)) && !hit.contains(&n.owner) && under((n.lo + n.hi) * 0.5) { hit.push(n.owner); hook::harm_solid(sim, n.owner, 450.0, (n.lo + n.hi) * 0.5) } } }
        }
    }
    pub(crate) fn hear(&mut self, sim: &mut Sim, k: usize, n: [f32; 3], changed: &mut Vec<(Vec3, Vec3)>) { let Some(r) = self.list.get_mut(k) else { return }; if n[0] < 0.0 { return } r.t = n[0]; if r.built == 0 { r.side = if n[1] < 0.0 { -1.0 } else { 1.0 }; r.tilt = n[2].clamp(0.15, 0.85) } r.settle(sim, changed) }
    /// The fall as one sees and walks into it; it hurts nobody.
    pub(crate) fn coast(&mut self, sim: &mut Sim, changed: &mut Vec<(Vec3, Vec3)>) { for r in &mut self.list { if r.t >= 0.0 && r.t <= GROAN + FALL + 1.0 { r.groan(sim); Roof::drift(&mut r.t); r.settle(sim, changed) } } }
    pub fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for r in &self.list { if r.t < GROAN || r.pos.distance_squared(eye) > (range * 4.0).powi(2) { continue } let (p, q) = r.place(); f(models::ROOF, p, q, 1.0); f(models::FRAME, r.pos, if r.side > 0.0 { r.rot } else { r.rot * Quat::from_rotation_y(std::f32::consts::PI) }, 1.0) }
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for r in &self.list { u(r.t.to_bits() as u64) } }
}
/// Kerbs, the column that holds, and the stump on the side of the blast.
fn frame_shapes(side: f32) -> [Shape; 4] { let x = COL * side; let kerb = |x: f32| Shape::boxy(vec3(x, 0.0, 0.0), vec3(0.95, 0.4, 0.95)); let post = |x: f32, h: f32| Shape::Cyl { c: vec3(x, 0.2, 0.0), r: 0.23, h }; [kerb(x), kerb(-x), post(-x, UNDER - 0.3), post(x, 0.4)] }
fn roof_shapes() -> [Shape; 1] { [Shape::boxy(vec3(0.0, UNDER + 0.3, 0.0), vec3(LONG * 2.0, 0.56, DEEP * 2.0))] }
