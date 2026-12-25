//! Trees lean, crack and fall. The sim takes a tree's collision away in the tick it is cut through; from that tick on this is a picture with a sound:
//! it hurts nobody and stops nothing. It falls away from the last blow, turns aside for people and their cameras, lies on what it meets, and breaks up
//! about two seconds after the blow. A low stump without a collider stays for the rest of the match.
use crate::{shards::cut, Drawn};
use pal_core::{glam::Vec3Swizzles, phys::*};
use pal_core::{math::*, *};
use pal_sim::*;

const TREES: [&str; 6] = ["nature/oak", "nature/maple", "nature/pine", "nature/birch", "nature/palm", "nature/dead_tree"];
/// Height of the cut above the root, for a tree of scale 1.
const CUT: f32 = 0.24;
/// Pieces the trunk breaks into
const LOGS: usize = 5;
/// It leans and cracks this long, then goes. After it has come to rest it lies for a moment, then breaks up: the logs roll apart and are gone.
const LEAN: f32 = 0.38; const LEAN_BY: f32 = 0.075; const LIE: f32 = 0.45; const SINK: f32 = 1.0; /// the crown breaks up in shells, the outer one first: how many, how much later each begins, how long one takes
const SHELLS: usize = 3; const LATER: f32 = 0.2; const TAKES: f32 = 0.6;
const GONE: f32 = LIE + SINK;
fn is_tree(name: &str) -> bool { TREES.iter().any(|t| name.starts_with(t)) }

/// Cut every tree in two: what stays and what falls. After `pal_props::register`.
pub fn register(reg: &mut MeshRegistry) {
    let names: Vec<(String, MeshId)> = reg.names_with("nature/").filter(|n| is_tree(n.0)).map(|n| (n.0.to_string(), n.1)).collect();
    for (n, id) in names { if reg.get(&format!("bits/{n}/top")).is_some() { continue } let a = reg.asset(id); let dist = a.lod_dist.clone(); let half = |s: f32, leafy: bool| -> Vec<(MeshData, f32)> { a.lods.iter().zip(&dist).enumerate().map(|(k, (m, d))| (part(m, s, k < 2, leafy), *d)).collect() };
        // the crown in shells; a tree whose far picture has too few leaves for that keeps them on the trunk
        let shells: Vec<[MeshData; SHELLS]> = a.lods.iter().map(|m| peel(&split(m).1)).collect(); let crowned = shells.iter().flatten().all(|m| !m.idx.is_empty());
        // the far picture of a stump may be nothing at all
        let (top, mut stump) = (half(1.0, !crowned), half(-1.0, false)); while stump.len() > 1 && stump.last().is_some_and(|l| l.0.idx.is_empty()) { stump.pop(); } if top.iter().any(|l| l.0.idx.is_empty()) || stump.iter().any(|l| l.0.idx.is_empty()) { continue } for l in &mut stump { l.1 = l.1.min(120.0) }
        let facts = facts(&n, &split(&a.lods[0]).1, &stump[0].0, a.max.y); reg.add_lods(&format!("bits/{n}/top"), top, facts.to_vec()); reg.add_lods(&format!("bits/{n}/stump"), stump, vec![]);
        // what the top breaks into: logs, each round its own middle (its box is the place in the tree), and the leaves in one
        let a = reg.asset(id); let near = split(&a.lods[0]); let far = a.lods.get(1).map(split); let (lo, hi) = near.0.bounds(); let step = (hi.y - lo.y.max(CUT)) / LOGS as f32; 
        let log = |m: &MeshData, k: usize| cut(&cut(m, Vec3::Y * (CUT + step * k as f32), Vec3::Y), Vec3::Y * (CUT + step * (k + 1) as f32), Vec3::NEG_Y); let logs: Vec<(MeshData, Option<MeshData>)> = (0..LOGS).map(|k| (log(&near.0, k), far.as_ref().map(|f| log(&f.0, k)))).collect();
        for (k, (m, f)) in logs.into_iter().enumerate() { if m.idx.is_empty() { continue } let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; let mut l = vec![(m.at(-c), 30.0)]; if let Some(f) = f.filter(|f| !f.idx.is_empty()) { l.push((f.at(-c), 450.0)) } else { l[0].1 = 450.0 } reg.add_lods(&format!("bits/{n}/log{k}"), l, vec![Shape::boxy(c, hi - lo)]); }
        if crowned { for k in 0..SHELLS { reg.add_lods(&format!("bits/{n}/shell{k}"), shells.iter().zip(&dist).map(|(s, d)| (s[k].clone(), *d)).collect(), vec![]); } } }
}
/// Leaves in shells of equally many triangles, the outer one first.
fn peel(m: &MeshData) -> [MeshData; SHELLS] {
    let mut o: [MeshData; SHELLS] = std::array::from_fn(|_| MeshData::new()); if m.idx.len() < SHELLS * 3 { return o } let (lo, hi) = m.bounds(); let (c, h) = ((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.01)));
    let mid = |t: &[u32]| t.iter().map(|k| m.verts[*k as usize].p()).sum::<Vec3>() / 3.0; let mut all: Vec<(f32, usize)> = m.idx.chunks_exact(3).enumerate().map(|(k, t)| (((mid(t) - c) / h).length(), k)).collect(); all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let n = all.len(); for (i, (_, k)) in all.into_iter().enumerate() { let q = &mut o[i * SHELLS / n]; let b = q.verts.len() as u32; q.verts.extend(m.idx[k * 3..k * 3 + 3].iter().map(|k| m.verts[*k as usize])); q.idx.extend([b, b + 1, b + 2]) } o
}
/// (wood, leaves)
fn split(m: &MeshData) -> (MeshData, MeshData) {
    let (mut wood, mut leaves) = (MeshData::new(), MeshData::new()); for t in m.idx.chunks_exact(3) { let v = [0, 1, 2].map(|k| m.verts[t[k] as usize]); let o = if Mat::from_u8(v[0].mat).info().flags & material::M_FOLIAGE != 0 { &mut leaves } else { &mut wood }; let b = o.verts.len() as u32; o.verts.extend(v); o.idx.extend([b, b + 1, b + 2]) } (wood, leaves)
}

/// One half of a tree: `s` = 1 what falls, -1 what stays. Leaves are never cut, they all go with the top.
/// The break is fresh wood, with splinters on both sides when seen near by.
fn part(m: &MeshData, s: f32, near: bool, leafy: bool) -> MeshData {
    let (wood, leaves) = split(m);
    let mut o = cut(&wood, Vec3::Y * CUT, Vec3::Y * s); let fresh = |v: &mut Vertex, k: f32| { v.mat = Mat::WoodRough as u8; v.col = [(222.0 * k) as u8, (182.0 * k) as u8, (124.0 * k) as u8, 255]; v.wind = 0 };
    let (mut c, mut n, mut r) = (Vec3::ZERO, 0.0, 0.0f32); let face = |v: &Vertex| (v.pos[1] - CUT).abs() < 0.002 && v.nrm[1] as f32 * -s > 120.0; for v in o.verts.iter().filter(|v| face(v)) { c += v.p(); n += 1.0 } if n > 0.0 { c /= n; for v in o.verts.iter_mut().filter(|v| face(v)) { r = r.max((v.p() - c).length()); fresh(v, 1.0) } }
    if near && r > 0.05 { let mut g = Rng::new(41); for _ in 0..11 { let a = g.range(0.0, std::f32::consts::TAU); let at = c + vec3(a.cos(), 0.0, a.sin()) * r * g.range(0.1, 0.78); let w = r * g.range(0.16, 0.32); let tip = at + vec3(g.range(-0.3, 0.3) * r, -s * r.min(0.3) * g.range(0.15, 0.5), g.range(-0.3, 0.3) * r); let turn = g.range(0.0, 2.0); let k = g.range(0.8, 1.05);
        let foot = [0, 1, 2].map(|k| { let a = turn + k as f32 * 2.094; at + vec3(a.cos(), 0.0, a.sin()) * w }); for k2 in 0..3 { let (p, mut q, mut e) = (tip, foot[k2], foot[(k2 + 1) % 3]); if (q - p).cross(e - p).dot((q + e) * 0.5 - at) < 0.0 { std::mem::swap(&mut q, &mut e) } let nr = (q - p).cross(e - p); let b = o.verts.len() as u32; for (i, x) in [p, q, e].into_iter().enumerate() { let mut v = Vertex::new(x, nr.normalize_or(Vec3::Y), vec2(i as f32 * 0.1, (x.y - CUT) * 0.5)); fresh(&mut v, k); o.verts.push(v) } o.idx.extend([b, b + 1, b + 2]) } } }
    if leafy { o.append(&leaves); } o
}

#[derive(Clone, Copy, Debug)]
pub struct Fall { pub object: u32, top: MeshId, /// the hinge in the world, and the unit vector it falls along
    pub pivot: Vec3, pub dir: Vec3, pub height: f32, pub angle: f32, prev: f32, speed: f32, /// where it will lie
    pub rest: f32, t: f32, down: Option<f32>, pub by: Option<ActorId>, crown: f32, leaf: Option<[u8; 3]> }
impl Fall {
    fn rot(&self, a: f32) -> Quat { Quat::from_axis_angle(Vec3::Y.cross(self.dir).normalize_or(Vec3::X), a) }
    /// A point of the trunk, `h` metres above the cut.
    pub fn at(&self, a: f32, h: f32) -> Vec3 { self.pivot + self.rot(a) * (Vec3::Y * h) }
}
/// `trunk` = radius at the cut, `crown` = radius of the crown, `leaf` = its middle colour; a bare tree has none
/// `logs` = mesh and its box in the tree
#[derive(Clone, Copy)]
struct Kind { top: MeshId, stump: MeshId, shells: [Option<MeshId>; SHELLS], logs: [Option<(MeshId, Vec3, Vec3)>; LOGS], height: f32, trunk: f32, crown: f32, leaf: Option<[u8; 3]> }
/// What the game wants to know of a tree and can only read from its vertices: the app empties every mesh once it is on the GPU. Kept as a shape of the top, which is
/// no collider: first the middle colour of the leaves as its centre (negative = bare) and the trunk's radius at the cut, then the height and the radius of the crown.
fn facts(name: &str, leaves: &MeshData, stump: &MeshData, height: f32) -> [Shape; 2] {
    let ring: Vec<Vec3> = stump.verts.iter().map(|v| v.p()).filter(|p| p.y > CUT - 0.02).collect(); let c = ring.iter().copied().sum::<Vec3>() / ring.len().max(1) as f32; let trunk = ring.iter().map(|p| (*p - c).xz().length()).fold(0.05, f32::max);
    let (mut sum, mut n) = (Vec3::ZERO, 0.0f32); for v in leaves.verts.iter() { sum += vec3(v.col[0] as f32, v.col[1] as f32, v.col[2] as f32); n += 1.0 }
    let wide = if leaves.verts.is_empty() { 1.0 } else { let (lo, hi) = leaves.bounds(); (hi - lo).x.max((hi - lo).z) * 0.5 };
    [Shape::Sphere { c: if n > 100.0 && !name.contains("dead") { sum / n } else { Vec3::NEG_ONE }, r: trunk }, Shape::Sphere { c: Vec3::Y * height, r: wide }]
}
fn measure(name: &str, top: MeshId, stump: MeshId, reg: &MeshRegistry) -> Kind {
    let t = reg.asset(top); let (mut trunk, mut leaf, mut height, mut crown) = (0.05, None, t.max.y, 1.0); if let [Shape::Sphere { c, r }, Shape::Sphere { c: h, r: wide }] = t.shapes[..] { trunk = r; leaf = (c.x >= 0.0).then(|| c.to_array().map(|v| v as u8)); height = h.y; crown = wide }
    let logs = std::array::from_fn(|k| { let id = reg.get(&format!("bits/{name}/log{k}"))?; let Some(Shape::Box { c, h, .. }) = reg.asset(id).shapes.first() else { return None }; Some((id, *c, *h)) }); Kind { top, stump, shells: std::array::from_fn(|k| reg.get(&format!("bits/{name}/shell{k}"))), logs, height, trunk, crown, leaf }
}
pub struct Trees { kinds: Vec<Option<Kind>>, pub falls: Vec<Fall>, /// by object: seen to
    done: Vec<bool>, /// stumps that stay for the rest of the match
    pub stumps: Vec<u32> }
impl Trees {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Trees {
        let mut kinds = vec![None; reg.meshes.len()]; for (n, id) in reg.names_with("nature/").filter(|n| is_tree(n.0)) { if let (Some(top), Some(stump)) = (reg.get(&format!("bits/{n}/top")), reg.get(&format!("bits/{n}/stump"))) { kinds[id.0 as usize] = Some(measure(n, top, stump, reg)) } }
        let n = sim.world.objects.iter().filter(|o| kinds.get(o.mesh.0 as usize).is_some_and(|k| k.is_some())).count(); Trees { kinds, falls: Vec::with_capacity(64), done: vec![false; sim.world.objects.len()], stumps: Vec::with_capacity(n) }
    }
    /// The Courier leaves: every tree stands.
    pub(crate) fn restore(&mut self) { self.falls.clear(); self.done.fill(false); self.stumps.clear(); }
    fn kind(&self, o: &WorldObject) -> Option<Kind> { *self.kinds.get(o.mesh.0 as usize)? }
    /// Once a tick after the sim. `heard` gets the noise of the landing.
    pub fn step(&mut self, sim: &mut Sim, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        // `TreeCrack` goes in front of the `ObjectDestroyed` it belongs to, so that effects know what is coming
        let mut e = 0; while e < sim.events.len() { if let GameEvent::ObjectDestroyed { object, .. } = sim.events[e] { if self.done.get(object as usize) == Some(&false) { self.done[object as usize] = true; if let Some(ev) = self.start(sim, object) { sim.events.insert(e, GameEvent::Living(ev)); e += 1 } } } e += 1 }
        let mut k = 0; while k < self.falls.len() { let f = &mut self.falls[k]; f.t += DT; f.prev = f.angle;
            match f.down {
                Some(t) => { f.down = Some(t + DT);
                    // one small bounce, then still
                    if f.angle < f.rest || f.speed < 0.0 { f.speed += 5.0 * DT; f.angle += f.speed * DT; if f.angle >= f.rest { f.angle = f.rest; f.speed = if f.speed > 0.25 { -f.speed * 0.25 } else { 0.0 } } }
                    if t < LIE && t + DT >= LIE { let f = *f; sim.events.push(GameEvent::Living(LivingEvent::TreeBreak { object: f.object, from: f.at(f.angle, 0.0), to: f.at(f.angle, f.height * 0.9), crown: f.crown, leaf: f.leaf })) }
                    if t > GONE { self.falls.remove(k); continue } }
                None if f.t < LEAN => { let x = f.t / LEAN; f.angle = (LEAN_BY * x * x).min(f.rest); f.speed = 2.0 * LEAN_BY * x / LEAN; if f.t + DT >= LEAN { let f = *f; sim.events.push(GameEvent::Living(LivingEvent::TreeFall { object: f.object, pos: f.at(f.angle, f.height * 0.5), dir: f.dir, height: f.height })) } }
                None => { f.speed += (54.0 / f.height.max(3.0)).min(11.0) * f.angle.sin().max(0.05) * DT; f.speed *= 1.0 - 0.12 * DT; f.angle += f.speed * DT;
                    if f.angle >= f.rest { f.angle = f.rest; let speed = f.speed * f.height; f.speed = -f.speed * 0.12; f.down = Some(0.0); let f = *f; let (from, to) = (f.at(f.rest, f.height * 0.35), f.at(f.rest, f.height * 0.9)); let mid = (from + to) * 0.5;
                        if let Some(a) = f.by { if heard.len() < heard.capacity() { heard.push((a, mid, 20.0 + speed.min(25.0))) } }
                        let surface = sim.phys.raycast(mid + Vec3::Y * 0.5, Vec3::NEG_Y, 4.0, |_| false).and_then(|h| match h.owner { Owner::Object(i) => sim.world.objects.get(i as usize).map(|o| o.surface), Owner::Piece(_) => Some(Surface::Wood), _ => None }).unwrap_or(Surface::Grass);
                        sim.events.push(GameEvent::Living(LivingEvent::TreeDown { object: f.object, from, to, crown: f.crown, speed, surface, leaf: f.leaf })) } } }
            k += 1 }
    }
    fn start(&mut self, sim: &Sim, object: u32) -> Option<LivingEvent> {
        let o = sim.world.objects.get(object as usize)?; let kind = self.kind(o)?; self.stumps.push(object); let up = o.rot * Vec3::Y; let pivot = o.pos + up * (CUT * o.scale); let height = (kind.height - CUT).max(1.0) * o.scale;
        // who did it: the last blow in this tick near the trunk, else whoever stands closest
        let mut from: Option<(Vec3, Option<ActorId>)> = None; let near = |p: Vec3, r: f32| (p - pivot).xz().length() < r;
        for e in &sim.events { match *e { GameEvent::HarvestHit { actor, pos, .. } if near(pos, 2.5) => from = sim.actors.get(actor as usize).map(|a| (a.mv.pos, Some(actor))), GameEvent::Explosion { pos, radius } if near(pos, radius + 1.0) => from = Some((pos, None)), _ => {} } }
        let from = from.or_else(|| sim.actors.iter().filter(|a| a.alive && near(a.mv.pos, 60.0)).min_by(|a, b| a.mv.pos.distance_squared(pivot).total_cmp(&b.mv.pos.distance_squared(pivot)).then(a.id.cmp(&b.id))).map(|a| (a.mv.pos, Some(a.id))));
        let turn = hash2(object as i32, 3, 77) * std::f32::consts::TAU; let any = vec3(turn.cos(), 0.0, turn.sin()); let away = from.map_or(any, |f| ((pivot - f.0) * vec3(1.0, 0.0, 1.0)).try_normalize().unwrap_or(any));
        // the first way that is free of people and long enough; else the freest of them
        let mut best: Option<(f32, Vec3, f32)> = None;
        for (k, a) in [0.0f32, 0.45, -0.45, 0.9, -0.9, 1.4, -1.4].into_iter().enumerate() { let dir = Quat::from_rotation_y(a) * away; let people = in_the_way(sim, pivot, dir, height); if people > 0 && best.is_some_and(|b| b.0 > -1.5) { continue }
            let rest = lies_at(&sim.phys, pivot, dir, height, object); let score = -(people as f32) * 2.0 - if rest < 0.9 { 1.0 } else { 0.0 } - k as f32 * 0.01; if best.is_none_or(|b| score > b.0) { best = Some((score, dir, rest)) } if people == 0 && rest >= 0.9 { break } }
        let (_, dir, rest) = best?; if self.falls.len() >= 48 { self.falls.remove(0); } let leaf = kind.leaf.map(|c| [0, 1, 2].map(|k| (c[k] as u32 * o.tint[k] as u32 / 255) as u8));
        self.falls.push(Fall { object, top: kind.top, pivot, dir, height, angle: 0.0, prev: 0.0, speed: 0.0, rest, t: 0.0, down: None, by: from.and_then(|f| f.1), crown: kind.crown * o.scale, leaf }); Some(LivingEvent::TreeCrack { object, pos: pivot, dir, height, radius: kind.trunk * o.scale })
    }
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn)) {
        for s in &self.stumps { let Some(o) = w.objects.get(*s as usize) else { continue }; if o.pos.distance_squared(eye) > range * range { continue } if let Some(k) = self.kind(o) { f(Drawn::new(*s, k.stump, o.pos, o.rot)) } }
        // a tall tree is seen falling from far away
        for t in &self.falls { let Some(o) = w.objects.get(t.object as usize) else { continue }; if o.pos.distance(eye) > range.max(450.0) { continue } let a = t.prev + (t.angle - t.prev) * alpha.clamp(0.0, 1.0); let q = t.rot(a);
            let Some(k) = self.kind(o) else { continue }; let place = |c: Vec3| t.pivot + q * (o.pos + o.rot * (c * o.scale) - t.pivot); let d = t.down.map_or(0.0, |d| d + alpha.clamp(0.0, 1.0) * DT); let u = ((d - LIE) / SINK).clamp(0.0, 1.0);
            let ground = |p: Vec3| { let g = w.terrain.hf.height(p.x, p.z); if g.is_finite() { g.min(p.y) } else { p.y } };
            // the crown gives when it lands, springs back a little, and later comes down shell by shell, the outer one first
            let mid = place(Vec3::Y * (k.height * 0.65)); let low = ground(mid); let floor = low.max(mid.y - t.crown); let give = if t.down.is_some() { 0.8 + 0.2 * (-6.0 * d).exp() * (22.0 * d).cos() } else { 1.0 };
            for (n, mesh) in k.shells.iter().enumerate() { let Some(mesh) = *mesh else { continue }; let v = ((d - LIE - LATER * n as f32) / TAKES).clamp(0.0, 1.0); if v >= 1.0 { continue } let v = v * v * (3.0 - 2.0 * v); f(Drawn { flat: [floor, give * (1.0 - v) + 0.03 * v], ..Drawn::new(t.object, mesh, place(Vec3::ZERO) - Vec3::Y * (v * (floor - low)), q * o.rot) }) }
            if u <= 0.0 { f(Drawn::new(t.object, t.top, place(Vec3::ZERO), q * o.rot)); continue }
            // broken up: the logs roll to both sides and go into the ground
            let sink = u * u * (0.45 + 0.55 * u); let side = vec3(-t.dir.z, 0.0, t.dir.x);
            for (i, l) in k.logs.iter().enumerate() { let Some((mesh, c, h)) = *l else { continue }; let p = place(c); let s = if i % 2 == 0 { 1.0 } else { -1.0 }; let r = h.x.max(h.z) * o.scale; f(Drawn::new(t.object, mesh, p + side * (s * (0.5 + 0.12 * i as f32) * u) - Vec3::Y * (sink * (r * 2.0 + 0.3 + (p.y - ground(p)))), Quat::from_axis_angle(t.dir, s * u * (0.7 + 0.2 * i as f32)) * q * o.rot)) } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { u(self.stumps.len() as u64); for f in &self.falls { u(f.object as u64); u(f.angle.to_bits() as u64); u(f.dir.x.to_bits() as u64); u(f.rest.to_bits() as u64) } }
}
/// People and the cameras behind them on the strip where it would come down.
fn in_the_way(sim: &Sim, pivot: Vec3, dir: Vec3, height: f32) -> u32 {
    let side = vec3(-dir.z, 0.0, dir.x); let mut n = 0; for a in sim.actors.iter().filter(|a| a.alive) { let d = a.mv.pos - pivot; if d.length_squared() > (height + 8.0).powi(2) { continue }
        let hit = |p: Vec3| { let d = p - pivot; let l = d.dot(dir); l > 0.3 && l < height + 1.5 && d.dot(side).abs() < 1.2 + 0.16 * height }; if hit(a.mv.pos) || hit(a.mv.pos - yaw_dir(a.mv.yaw) * 4.5) { n += 1 } } n
}
/// The angle at which the trunk first meets a wall, another tree or a hill, or the crown the ground. The whole trunk counts, not single points of it:
/// a tree that falls over a wall stays lying on its edge.
fn lies_at(phys: &PhysWorld, pivot: Vec3, dir: Vec3, height: f32, me: u32) -> f32 {
    let axis = Vec3::Y.cross(dir).normalize_or(Vec3::X); let line = |a: f32| Quat::from_axis_angle(axis, a) * Vec3::Y; let skip = |o| o == Owner::Object(me);
    let stops = |a: f32| { let l = line(a); [(0.3f32, 0.25f32), (0.55, 0.45), (0.8, 0.6), (0.97, 0.35)].iter().any(|(part, thick)| { let q = pivot + l * (height * part); q.y - thick < phys.ground(q.x, q.z) })
        // things that touch the standing tree do not hold it
        || (a > 0.2 && phys.raycast(pivot + l * 0.4, l, (height - 0.4).max(0.1), skip).is_some()) };
    let mut a = 0.0f32; while a < 2.1 { let b = a + 0.12; if stops(b) { for k in 1..4 { let c = a + 0.03 * k as f32; if stops(c) { return c.max(0.15) } } return b.max(0.15) } a = b } 2.1
}
