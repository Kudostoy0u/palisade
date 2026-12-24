//! Lamps that go out: a shot or a blast that meets the glowing part of a lamp puts it out for the rest of the match.
//! Shared by all players, because a dark lamp tells that somebody has been here. The dark version is the same mesh without its glow.
use crate::{aim, loose::off, Drawn};
use pal_core::*;
use pal_sim::*;

/// Meshes whose glow is electric or behind glass, by a part of the name. Fires, embers and screens stay as they are.
const LIT: [&str; 4] = ["lamp", "arcade", "vending", "stop_shelter"];
/// Bigger things keep their light: a lighthouse is not put out with a pistol.
const LARGEST: f32 = 12.0;
/// How far beside the glass a bullet still counts, and the size of one glowing spot, metres.
const MISS: f32 = 0.06; const SPOT: f32 = 0.45;
fn name_of(lit: &str) -> String { format!("dark/{lit}") }
fn glows(v: &Vertex) -> bool { v.emis > 24 || v.mat == Mat::Emissive as u8 }
/// Middle and radius of every glowing spot of a mesh.
fn spots(m: &MeshData) -> Vec<(Vec3, f32)> {
    let mut c: Vec<(Vec3, Vec3)> = vec![]; for v in m.verts.iter().filter(|v| glows(v)) { let p = v.p(); match c.iter_mut().find(|b| p.distance((b.0 + b.1) * 0.5) < SPOT) { Some(b) => { b.0 = b.0.min(p); b.1 = b.1.max(p) } None => c.push((p, p)) } }
    c.into_iter().map(|(a, b)| ((a + b) * 0.5, (b - a).length() * 0.5)).collect()
}
/// The glass turns grey, and a shade that was lit from within is only cloth again.
fn dark(m: &MeshData) -> MeshData { m.clone().map(|v| { let glass = glows(v); v.emis = 0; if glass { v.mat = Mat::Glass as u8; for c in &mut v.col[..3] { *c = (*c as u32 * 62 / 100) as u8 } } }) }
/// After every mesh of the world is registered.
pub fn register(reg: &mut MeshRegistry) {
    let mut new = vec![]; for a in &reg.meshes { if a.name.starts_with("dark/") || a.name.starts_with("bits/") || !LIT.iter().any(|l| a.name.contains(l)) || (a.max - a.min).max_element() > LARGEST || reg.get(&name_of(&a.name)).is_some() || !a.lods[0].verts.iter().any(glows) { continue }
        new.push((name_of(&a.name), a.lods.iter().map(dark).zip(a.lod_dist.iter().copied()).collect::<Vec<_>>())) }
    for (n, l) in new { reg.add_lods(&n, l, vec![]); }
}

struct Kind { mesh: MeshId, spots: Vec<(Vec3, f32)> }
pub struct Lamps { post: Vec<MeshId>, kinds: Vec<Option<Kind>>, /// objects that still shine
    lit: Vec<u32>, /// (object, dark mesh) of those that do not
    pub out: Vec<(u32, MeshId)>, seen: Vec<u32>, /// shine again
    back: Vec<u32> }
impl Lamps {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Lamps {
        let kinds: Vec<Option<Kind>> = reg.meshes.iter().map(|a| Some(Kind { mesh: reg.get(&name_of(&a.name))?, spots: spots(&a.lods[0]) })).collect();
        let lit: Vec<u32> = sim.world.objects.iter().enumerate().filter(|(_, o)| kinds.get(o.mesh.0 as usize).is_some_and(|k| k.is_some())).map(|(i, _)| i as u32).collect(); let n = lit.len(); Lamps { post: reg.get("clutter/lamp_post").into_iter().collect(), kinds, lit, out: Vec::with_capacity(n), seen: Vec::with_capacity(n), back: vec![] }
    }
    pub fn count(&self) -> usize { self.lit.len() }
    pub fn is_post(&self, w: &WorldData, object: u32) -> bool { w.objects.get(object as usize).is_some_and(|o| self.post.contains(&o.mesh)) }
    /// Lamps that still shine: object and the middle of its glass (the first glowing spot).
    pub fn shining<'a>(&'a self, w: &'a WorldData) -> impl Iterator<Item = (u32, Vec3)> + 'a { self.lit.iter().filter_map(move |i| { let o = w.objects.get(*i as usize)?; let k = self.kinds.get(o.mesh.0 as usize)?.as_ref()?; let c = k.spots.first()?.0; Some((*i, o.pos + o.rot * (c * o.scale))) }) }
    /// After the sim's step. `from`: the first event of this tick.
    pub fn step(&mut self, sim: &mut Sim, from: usize) { let lines = &aim::lines(sim, from);
        let n = sim.events.len(); for e in from.min(n)..n { let (a, b, more, by) = match sim.events[e] { GameEvent::Tracer { actor, from, to, .. } => (from, to, MISS, Some(actor)), GameEvent::Explosion { pos, radius } => (pos, pos, radius, None), _ => continue };
            let line = aim::of(lines, e); let mut i = 0; while i < self.lit.len() { let object = self.lit[i]; let Some(o) = sim.world.objects.get(object as usize) else { i += 1; continue }; let Some(k) = self.kinds[o.mesh.0 as usize].as_ref() else { i += 1; continue };
                if off(o.pos, a, b) > LARGEST * o.scale + more && line.is_none_or(|l| { let (p, q) = l.far(); off(o.pos, p, q) > LARGEST * o.scale }) || sim.objects.get(object as usize).is_none_or(|s| !s.alive) { i += 1; continue }
                let hit = k.spots.iter().map(|(c, r)| (o.pos + o.rot * (*c * o.scale), r * o.scale)).find(|(c, r)| off(*c, a, b) < r + more || line.is_some_and(|l| l.on(&sim.phys, *c, r + more).is_some()));
                if let Some((pos, _)) = hit { self.lit.swap_remove(i); self.out.push((object, k.mesh)); self.seen.push(object); sim.events.push(GameEvent::Living(LivingEvent::LampOut { object, pos, actor: by })) } else { i += 1 } } }
    }
    /// The Courier leaves: every lamp shines, in the order of the objects as at the start.
    pub(crate) fn restore(&mut self) { for (o, _) in self.out.drain(..) { self.lit.push(o); self.back.push(o) } self.lit.sort_unstable(); }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for o in self.seen.drain(..) { f(o, false) } for o in self.back.drain(..) { f(o, true) } }
    fn at(w: &WorldData, l: &(u32, MeshId)) -> Option<Drawn> { let o = w.objects.get(l.0 as usize)?; Some(Drawn { object: l.0, mesh: l.1, pos: o.pos, rot: o.rot }) }
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alive: impl Fn(u32) -> bool, mut f: impl FnMut(Drawn)) { for l in &self.out { if let Some(d) = Self::at(w, l) { if alive(l.0) && d.pos.distance_squared(eye) < range * range { f(d) } } } }
    pub fn look(&self, w: &WorldData, object: u32) -> Option<Drawn> { self.out.iter().find(|l| l.0 == object).and_then(|l| Self::at(w, l)) }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for l in &self.out { u(l.0 as u64) } }
}
