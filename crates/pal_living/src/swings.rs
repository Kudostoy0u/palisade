//! Hanging things that swing: playground seats, washing on its line, the swing in the farm's oak. A shot, a blast or somebody who brushes past sets them going;
//! they sway to rest by themselves. The mesh is cut once, at start, into a frame that stands still and the parts that hang from it. Never solid beyond what the prop was.
use crate::{aim, loose::off, Drawn};
use pal_core::*;
use pal_sim::*;

/// One hanging part, in the prop's own metres: a box that holds all of it, where it turns (about X), how far down its weight is, how it is posed in the mesh and how fast it calms down.
struct Part { lo: Vec3, hi: Vec3, pivot: Vec3, len: f32, posed: f32, calm: f32, light: f32, /// sag of the cord it hangs from: the cord itself stays where it is
    cord: Option<f32> }
const SEAT_Y: (f32, f32) = (0.2, 2.303); /// Height and half length of the washing line (pal_props/src/clutter_wayside.rs `washing_line`), and how thick its cord counts.
const LINE: f32 = 1.985; const SPAN: f32 = 2.24; const CORD: f32 = 0.012;
const fn seat(x: f32, posed: f32) -> Part { Part { lo: Vec3::new(x - 0.42, SEAT_Y.0, -0.7), hi: Vec3::new(x + 0.42, SEAT_Y.1, 0.7), pivot: Vec3::new(x, 2.31, 0.0), len: 1.83, posed, calm: 0.28, light: 1.0, cord: None } }
const fn row(z: f32, sag: f32) -> Part { Part { lo: Vec3::new(-2.15, 0.5, z - 0.3), hi: Vec3::new(2.15, 1.972, z + 0.3), pivot: Vec3::new(0.0, LINE - sag * 0.8, z), len: 0.62, posed: 0.0, calm: 1.5, light: 0.8, cord: Some(sag) } }
static SPECS: [(&str, &[Part]); 2] = [("clutter/swing_set", &[seat(-0.72, 0.16), seat(0.76, -0.05)]), ("clutter/washing_line", &[row(-0.36, 0.16), row(0.36, 0.10)])];
/// Steepest angle, how near a bullet has to pass, and the turning speed one bullet gives, rad/s.
const MOST: f32 = 1.15; const MISS: f32 = 0.28; const SHOT: f32 = 1.5;
/// A blast is felt this much further than it hurts. Somebody who walks through pushes within `BRUSH` metres.
const GUST: f32 = 5.0; const BRUSH: f32 = 0.75;
fn piece(name: &str, k: usize) -> String { format!("hung/{name}/{k}") }

/// The triangles of `m` that lie wholly in one of `parts` (`Some(k)`), or in none of them.
fn cut(m: &MeshData, parts: &[Part], want: Option<usize>) -> MeshData {
    let inside = |p: Vec3| parts.iter().position(|q| p.cmpge(q.lo).all() && p.cmple(q.hi).all()); let cord = |k: usize, p: Vec3| parts[k].cord.is_some_and(|s| (p.y - (LINE - s * (1.0 - (p.x / SPAN).powi(2)))).abs() < CORD && (p.z - parts[k].pivot.z).abs() < CORD); let mut o = MeshData::new(); let mut map = vec![u32::MAX; m.verts.len()];
    for t in m.idx.chunks_exact(3) { let v: [Option<usize>; 3] = std::array::from_fn(|i| m.verts.get(t[i] as usize).and_then(|v| inside(v.p()))); let k = if v[0] == v[1] && v[1] == v[2] { v[0].filter(|k| !t.iter().all(|i| cord(*k, m.verts[*i as usize].p()))) } else { None }; if k != want { continue }
        for &i in t { let Some(n) = map.get_mut(i as usize) else { continue }; if *n == u32::MAX { *n = o.verts.len() as u32; let mut w = m.verts[i as usize]; if let Some(q) = want.and_then(|k| parts.get(k)) { w.pos = (w.p() - q.pivot).to_array() } o.verts.push(w) } o.idx.push(*n) } }
    o
}
/// After every prop is registered.
pub fn register(reg: &mut MeshRegistry) {
    for (name, parts) in &SPECS { let Some(id) = reg.get(name) else { continue }; if reg.get(&piece(name, 0)).is_some() { continue }
        let a = reg.asset(id); let make = |want: Option<usize>| a.lods.iter().map(|l| cut(l, parts, want)).zip(a.lod_dist.iter().copied()).filter(|(m, _)| !m.idx.is_empty()).collect::<Vec<_>>();
        let all: Vec<_> = std::iter::once(None).chain((0..parts.len()).map(Some)).map(make).collect(); if all.iter().any(|l| l.is_empty()) { continue }
        for (k, l) in all.into_iter().enumerate() { reg.add_lods(&piece(name, k), l, vec![]); } }
}

struct Kind { frame: MeshId, parts: &'static [Part], mesh: Vec<MeshId> }
#[derive(Clone, Copy, Default, Debug)]
pub struct Hung { pub a: f32, pub v: f32, was: f32 }
pub struct Swing { pub object: u32, kind: usize, pub parts: [Hung; 2], /// has moved in this match: drawn by us from now on
    pub moved: bool, awake: bool }
pub struct Swings { kinds: Vec<Kind>, pub all: Vec<Swing>, seen: Vec<u32>, /// hang still again: the static copy is shown
    back: Vec<u32> }
impl Swings {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Swings {
        let mut kinds = vec![]; let mut of = vec![usize::MAX; reg.meshes.len()];
        for (name, parts) in &SPECS { let ids: Option<Vec<MeshId>> = (0..=parts.len()).map(|k| reg.get(&piece(name, k))).collect(); if let (Some(id), Some(ids)) = (reg.get(name), ids) { of[id.0 as usize] = kinds.len(); kinds.push(Kind { frame: ids[0], parts, mesh: ids[1..].to_vec() }) } }
        let all: Vec<Swing> = sim.world.objects.iter().enumerate().filter_map(|(i, o)| { let k = *of.get(o.mesh.0 as usize)?; let parts = kinds.get(k)?.parts; let mut h = [Hung::default(); 2]; for (h, p) in h.iter_mut().zip(parts) { h.a = p.posed; h.was = p.posed } Some(Swing { object: i as u32, kind: k, parts: h, moved: false, awake: false }) }).collect();
        let n = all.len(); Swings { kinds, all, seen: Vec::with_capacity(n), back: vec![] }
    }
    /// After the sim's step. `from`: the first event of this tick.
    pub fn step(&mut self, sim: &Sim, from: usize) { let lines = &aim::lines(sim, from);
        let Swings { kinds, all, seen, .. } = self;
        for s in all.iter_mut() { let (Some(o), Some(k)) = (sim.world.objects.get(s.object as usize), kinds.get(s.kind)) else { continue }; if sim.objects.get(s.object as usize).is_none_or(|q| !q.alive) { continue }
            let back = o.rot.inverse(); let mut push = [0.0f32; 2];
            // +a carries the lower end towards -Z
            for (p, (h, push)) in k.parts.iter().zip(s.parts.iter().zip(&mut push)) {
                let at = |f: f32| o.pos + o.rot * ((p.pivot + vec3(0.0, -h.a.cos(), -h.a.sin()) * p.len * f) * o.scale); let (mid, low) = (at(0.6), at(1.0)); let side = (p.hi.x - p.lo.x) * 0.5 * o.scale;
                for (e, event) in sim.events.iter().enumerate().skip(from) { match *event {
                    GameEvent::Tracer { from: a, to: b, .. } => for (a, b) in std::iter::once((a, b)).chain(aim::of(lines, e).filter(|l| l.on(&sim.phys, mid, side + p.len).is_some()).map(|l| l.far())) { if off(mid, a, b) > side + p.len { continue } let (la, lb) = (back * (a - o.pos) / o.scale, back * (b - o.pos) / o.scale); let d = lb - la; if d.z.abs() < 1e-4 { continue } let t = (p.pivot.z - la.z) / d.z; if !(0.0..=1.02).contains(&t) { continue } let q = la + d * t;
                        if q.x > p.lo.x - MISS && q.x < p.hi.x + MISS && q.y > p.lo.y - MISS && q.y < p.hi.y { *push -= d.normalize().z * SHOT * p.light * ((p.pivot.y - q.y) / p.len).clamp(0.2, 1.2); break } }
                    GameEvent::Explosion { pos, radius } => { let d = mid - pos; let far = d.length(); let r = radius + GUST; if far < r { *push -= (back * d / far.max(0.3)).z * 6.0 * (1.0 - far / r) * p.light } }
                    _ => {} } }
                for a in &sim.actors { let c = a.center(); if (c - low).length_squared() > (side + 1.6).powi(2) || !a.alive { continue } let l = back * (c - low) / o.scale; if l.x.abs() < side / o.scale + 0.25 && l.z.abs() < BRUSH && l.y.abs() < 1.1 { let v = (back * a.mv.vel).z; if v.abs() > 0.4 { *push += (-v / p.len * 0.7 - h.v) * 0.25 } } }
            }
            if push.iter().any(|p| p.abs() > 0.02) { s.awake = true; if !s.moved { s.moved = true; seen.push(s.object) } }
            if !s.awake { for h in &mut s.parts { h.was = h.a } continue }
            let mut still = true; for (p, (h, push)) in k.parts.iter().zip(s.parts.iter_mut().zip(push)) { h.was = h.a; h.v += push; h.v -= (9.81 / p.len * h.a.sin() + p.calm * h.v) * DT; h.a += h.v * DT; if h.a.abs() > MOST { h.a = h.a.clamp(-MOST, MOST); h.v *= -0.2 } still &= h.a.abs() < 0.008 && h.v.abs() < 0.02 }
            if still { s.awake = false } }
    }
    /// The Courier leaves: everything hangs as it was built.
    pub(crate) fn restore(&mut self) {
        for s in self.all.iter_mut().filter(|s| s.moved || s.awake) {
            let Some(k) = self.kinds.get(s.kind) else { continue };
            for (h, p) in s.parts.iter_mut().zip(k.parts) { *h = Hung { a: p.posed, v: 0.0, was: p.posed } }
            s.moved = false; s.awake = false; self.back.push(s.object);
        }
    }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for o in self.seen.drain(..) { f(o, false) } for o in self.back.drain(..) { f(o, true) } }
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alpha: f32, alive: impl Fn(u32) -> bool, mut f: impl FnMut(Drawn)) {
        for s in self.all.iter().filter(|s| s.moved) { let (Some(o), Some(k)) = (w.objects.get(s.object as usize), self.kinds.get(s.kind)) else { continue }; if o.pos.distance_squared(eye) > range * range || !alive(s.object) { continue }
            f(Drawn { object: s.object, mesh: k.frame, pos: o.pos, rot: o.rot });
            for ((p, h), m) in k.parts.iter().zip(&s.parts).zip(&k.mesh) { let a = h.was + (h.a - h.was) * alpha; f(Drawn { object: s.object, mesh: *m, pos: o.pos + o.rot * (p.pivot * o.scale), rot: o.rot * Quat::from_rotation_x(a - p.posed) }) } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for s in self.all.iter().filter(|s| s.moved) { u(s.object as u64); for h in &s.parts { u(h.a.to_bits() as u64); u(h.v.to_bits() as u64) } } }
}
