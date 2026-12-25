//! Loads that hang on a rope: a shot that meets the rope, or a blast beside it, cuts it, and down they come. Whoever stands underneath is hit, and what stands
//! underneath breaks; the credit goes to whoever cut it. The rope belongs to the crane and stays.
//!
//! The server cuts (`take_down`, so the collider is gone in the same tick) and harms. The fall itself starts from `ObjectDestroyed` and is computed on both sides
//! alike, as with trees, and it speaks with the trees' events: `TreeCrack` before it (so no ordinary burst is drawn), `TreeDown` when it lands. No new event is needed.
use crate::{aim, doors::shatter_at, loose::off, Drawn};
use pal_core::{glam::Vec3Swizzles, math::*, phys::*, *};
use pal_sim::*;

/// Shots cut ropes. Off: loads hang for ever.
pub const LOADS_FALL: bool = true;
/// One kind of load, in the space of its mesh, whose origin lies on the rope's axis. `rope` = from the hook up to the trolley, `under` = its underside,
/// `half` = half its footprint, `parts` = where the pieces lie in it, `part` = their mesh.
struct Kind { mesh: &'static str, rope: (f32, f32), under: f32, half: Vec2, part: &'static str, parts: &'static [Vec3] }
const ROW: [f32; 4] = [-0.6, -0.2, 0.2, 0.6];
const KINDS: &[Kind] = &[Kind { mesh: "crane/load", rope: (16.9, 38.9), under: 13.15, half: vec2(2.1, 0.83), part: "crane/beam",
    parts: &[vec3(0.0, 13.51, ROW[0]), vec3(0.0, 13.51, ROW[1]), vec3(0.0, 13.51, ROW[2]), vec3(0.0, 13.51, ROW[3]), vec3(0.0, 13.97, ROW[0]), vec3(0.0, 13.97, ROW[1]), vec3(0.0, 13.97, ROW[2]), vec3(0.0, 13.97, ROW[3])] }];
/// How far beside the rope a bullet still counts: the rope is 6 cm thick and nobody should need luck. Metres.
const MISS: f32 = 0.16;
const PULL: f32 = 20.0; /// enough for full health and full shield, and for any wall or car beneath it
const HARM: f32 = 220.0; const CRUSH: f32 = 700.0; /// people this near to its edge are hit too
const EDGE: f32 = 0.45; /// the bundle bursts and the pieces roll out within this time
const ROLL: f32 = 0.55;

fn piece(k: usize, n: usize) -> String { format!("bits/{}/{n}", KINDS[k].part) }
/// Every piece is a mesh of its own: whoever draws keeps the last matrix per object and mesh. After the props.
pub fn register(reg: &mut MeshRegistry) {
    for (k, kind) in KINDS.iter().enumerate() { let Some(id) = reg.get(kind.part) else { continue }; if reg.get(&piece(k, 0)).is_some() { continue } let a = reg.asset(id); let l: Vec<(MeshData, f32)> = a.lods.iter().cloned().zip(a.lod_dist.iter().copied()).collect(); for n in 0..kind.parts.len() { reg.add_lods(&piece(k, n), l.clone(), vec![]); } }
}

/// `drop` = metres fallen, now and a tick ago; `down` = seconds since it landed.
#[derive(Clone, Copy)]
struct Fall { drop: f32, prev: f32, speed: f32, down: Option<f32>, by: Option<ActorId> }
struct Load { object: u32, kind: usize, mesh: MeshId, pos: Vec3, rot: Quat, fall: Option<Fall>, /// where each piece comes to rest, and how it is turned there
    rest: Vec<(Vec3, f32)> }
pub struct Loads { all: Vec<Load>, parts: Vec<Vec<MeshId>>, pub on: bool }

/// The points of two stretches where they come closest: (on the first, distance).
fn closest(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> (Vec3, f32) {
    let (u, v, w) = (b - a, d - c, a - c); let (uu, uv, vv, uw, vw) = (u.dot(u).max(1e-9), u.dot(v), v.dot(v).max(1e-9), u.dot(w), v.dot(w)); let den = uu * vv - uv * uv;
    let s = if den > 1e-6 { ((uv * vw - vv * uw) / den).clamp(0.0, 1.0) } else { 0.0 }; let t = ((uv * s + vw) / vv).clamp(0.0, 1.0); let s = ((uv * t - uw) / uu).clamp(0.0, 1.0); let p = a + u * s; (p, p.distance(c + v * t))
}
impl Load {
    fn at(&self, p: Vec3) -> Vec3 { self.pos + self.rot * p }
    fn rope(&self) -> (Vec3, Vec3) { let r = KINDS[self.kind].rope; (self.at(Vec3::Y * r.0), self.at(Vec3::Y * r.1)) }
    /// Nine points of its underside, after falling so far.
    fn sole(&self, drop: f32) -> impl Iterator<Item = Vec3> + '_ { let k = &KINDS[self.kind]; (0..9).map(move |i| self.at(vec3((i % 3) as f32 - 1.0, 0.0, (i / 3) as f32 - 1.0) * vec3(k.half.x, 0.0, k.half.y) * 0.95 + Vec3::Y * (k.under - drop))) }
}
impl Loads {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Loads {
        let parts: Vec<Vec<MeshId>> = KINDS.iter().enumerate().map(|(k, q)| (0..q.parts.len()).filter_map(|n| reg.get(&piece(k, n))).collect()).collect(); let ids: Vec<Option<MeshId>> = KINDS.iter().map(|k| reg.get(k.mesh)).collect();
        let all = sim.world.objects.iter().enumerate().filter_map(|(i, o)| { let kind = ids.iter().position(|m| *m == Some(o.mesh))?; Some(Load { object: i as u32, kind, mesh: o.mesh, pos: o.pos, rot: o.rot, fall: None, rest: vec![] }) }).collect(); Loads { all, parts, on: LOADS_FALL }
    }
    pub(crate) fn restore(&mut self) { for l in &mut self.all { l.fall = None; l.rest.clear() } }
    pub fn count(&self) -> usize { self.all.len() }
    pub fn falling(&self) -> bool { self.all.iter().any(|l| l.fall.is_some_and(|f| f.down.is_none())) }
    /// Has a shot or a blast since event `from` met this rope? Who, and where.
    fn cut(sim: &Sim, lines: &[aim::Line], from: usize, l: &Load) -> Option<(Option<ActorId>, Vec3)> {
        let (a, b) = l.rope(); for (e, ev) in sim.events.iter().enumerate().skip(from) { match *ev {
            GameEvent::Tracer { actor, from: p, to: q, .. } => { let hit = match aim::of(lines, e) { Some(line) => { let (p, q) = line.far(); let (c, d) = closest(a, b, p, q); (d < MISS && line.on(&sim.phys, c, MISS).is_some()).then_some(c) } None => { let (c, d) = closest(a, b, p, q); (d < MISS).then_some(c) } }; if let Some(c) = hit { return Some((Some(actor), c)) } }
            GameEvent::Explosion { pos, radius } if off(pos, a, b) < radius * 0.7 => return Some((None, pos)), _ => {} } } None
    }
    /// Once a tick after the sim. `rules`: the server's side, which cuts and harms; a client only lets fall what the server has cut.
    pub fn step(&mut self, sim: &mut Sim, from: usize, rules: bool, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        if !self.on || self.all.is_empty() { return } let from = from.min(sim.events.len()); let lines = if rules && self.all.iter().any(|l| l.fall.is_none()) { aim::lines(sim, from) } else { vec![] };
        for l in &mut self.all { let k = &KINDS[l.kind];
            if l.fall.is_none() { let mut by = None; let mut at = l.rope().0;
                if rules && sim.objects.get(l.object as usize).is_some_and(|o| o.alive) { if let Some((who, c)) = Self::cut(sim, &lines, from, l) { by = who; at = c; let mid = l.at(Vec3::Y * (k.under + 0.5)); shatter_at(sim, l.object, mid, vec3(k.half.x, 0.5, k.half.y), Surface::Concrete) } }
                let Some(e) = sim.events.iter().position(|e| matches!(e, GameEvent::ObjectDestroyed { object, .. } if *object == l.object)) else { continue };
                sim.events.insert(e, GameEvent::Living(LivingEvent::TreeCrack { object: l.object, pos: at, dir: Vec3::NEG_Y, height: 5.0, radius: 0.04 })); l.fall = Some(Fall { drop: 0.0, prev: 0.0, speed: 0.0, down: None, by }); continue }
            let Some(mut f) = l.fall else { continue }; f.prev = f.drop;
            if let Some(t) = &mut f.down { *t += DT; l.fall = Some(f); continue }
            f.speed += PULL * DT; let way = f.speed * DT; let own = l.object; let mut hit: Option<RayHit> = None; let mut under: Vec<Owner> = vec![];
            for p in l.sole(f.drop) { if let Some(h) = sim.phys.raycast(p + Vec3::Y * 0.3, Vec3::NEG_Y, way + 0.3, |o| o == Owner::Object(own)) { if !under.contains(&h.owner) { under.push(h.owner) } if hit.as_ref().is_none_or(|q| h.t < q.t) { hit = Some(h) } } }
            let Some(h) = hit else { f.drop += way; if f.drop > 200.0 { f.down = Some(9.0) } l.fall = Some(f); continue };
            f.drop += (h.t - 0.3).max(0.0); f.down = Some(0.0); l.fall = Some(f); let foot = l.at(Vec3::Y * (k.under - f.drop)); let along = l.rot * Vec3::X * k.half.x;
            let surface = match h.owner { Owner::Object(i) => sim.world.objects.get(i as usize).map_or(Surface::Concrete, |o| o.surface), Owner::Piece(_) => Surface::Wood, _ => Surface::Concrete };
            sim.events.push(GameEvent::Living(LivingEvent::TreeDown { object: own, from: foot - along, to: foot + along, crown: 1.0, speed: f.speed, surface, leaf: None })); if let Some(a) = f.by { if heard.len() < heard.capacity() { heard.push((a, foot, 45.0)) } }
            if rules { let inv = l.rot.inverse(); for i in 0..sim.actors.len() { let a = &sim.actors[i]; let q = inv * (a.mv.pos - foot); if a.alive && q.x.abs() < k.half.x + EDGE && q.z.abs() < k.half.y + EDGE && (-1.2..2.2).contains(&q.y) { let (id, p) = (a.id, a.mv.pos + Vec3::Y * 1.6); sim.harm(id, f.by, HARM, p, None, false); } }
                for o in under.drain(..).filter(|o| !matches!(o, Owner::Terrain)) { sim.harm_solid(o, CRUSH, foot) } }
            // the pieces lie about where there is ground for them, the upper ones farther out
            l.rest = k.parts.iter().enumerate().map(|(n, p)| { let g = |j: i32| hash2(l.object as i32 + j, n as i32, 91) - 0.5; let wide = if n < k.parts.len() / 2 { 1.7 } else { 3.1 }; let q = l.at(vec3(p.x + 1.1 * g(1), 0.0, p.z * wide + 0.3 * g(2))); let top = vec3(q.x, foot.y + 1.2, q.z); let y = sim.phys.raycast(top, Vec3::NEG_Y, 12.0, |o| o == Owner::Object(own)).map_or(foot.y, |h| h.pos.y); (vec3(q.x, y + 0.21, q.z), 0.7 * g(3)) }).collect(); }
    }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn)) {
        for l in &self.all { let Some(q) = l.fall else { continue }; if l.pos.distance(eye) > range.max(450.0) { continue } let k = &KINDS[l.kind]; let drop = q.prev + (q.drop - q.prev) * alpha.clamp(0.0, 1.0);
            let Some(t) = q.down else { f(Drawn::new(l.object, l.mesh, l.pos - Vec3::Y * drop, l.rot)); continue }; let v = ((t + alpha.clamp(0.0, 1.0) * DT) / ROLL).clamp(0.0, 1.0); let hop = 4.0 * v * (1.0 - v);
            for (n, mesh) in self.parts[l.kind].iter().enumerate() { let (Some(p), Some((to, turn))) = (k.parts.get(n), l.rest.get(n)) else { continue }; let a = l.at(*p - Vec3::Y * drop); let e = 1.0 - (1.0 - v) * (1.0 - v); let flat = a.xz().lerp(to.xz(), e); let y = a.y + (to.y - a.y) * v * v + 0.35 * hop; f(Drawn::new(l.object, *mesh, vec3(flat.x, y, flat.y), Quat::from_rotation_y(turn * e) * l.rot)) } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for l in &self.all { if let Some(f) = l.fall { u(l.object as u64); u(f.drop.to_bits() as u64) } } }
}
