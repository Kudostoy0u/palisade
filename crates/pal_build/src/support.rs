//! Structural support. Pieces touch when they share lattice corners; terrain and world objects are roots. A spanning forest (parent links) makes
//! removal cost proportional to the pieces that actually hung from the removed one, not to the size of the base.
use crate::*;
use std::collections::VecDeque;
use std::hash::{BuildHasherDefault, Hasher};

/// Cheap mixing hash for lattice corners (never attacker-controlled).
#[derive(Default)]
pub struct Mix(u64);
impl Hasher for Mix { fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) } fn write(&mut self, b: &[u8]) { for x in b { self.write_u32(*x as u32) } }
    fn write_i32(&mut self, v: i32) { self.write_u32(v as u32) } fn write_u32(&mut self, v: u32) { self.0 = (self.0.rotate_left(23) ^ v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) } }

/// What a slot rests on in the world.
#[derive(Clone, Debug, Default)]
pub struct Anchor { pub terrain: bool, pub objects: Vec<u32>, pub buried: bool }
impl Anchor { pub fn solid(&self) -> bool { self.terrain || !self.objects.is_empty() } }

/// A gap this large between a piece's lowest edge and the ground still counts as standing on it.
const GROUND_GAP: f32 = 0.35;

pub fn anchor(key: &SlotKey, rot: u8, phys: &PhysWorld, ignore: Option<u32>) -> Anchor {
    let m = pose(key, rot); let w = |x: f32, y: f32, z: f32| m.transform_point3(vec3(x, y, z)); let mut a = Anchor { buried: true, ..Default::default() };
    // terrain: compare the ground with the piece's underside (rests on it) and its upper surface (completely underground)
    let mut probe = |p: Vec3, up: f32| { let g = phys.ground(p.x, p.z); if g > p.y - GROUND_GAP { a.terrain = true } if g < p.y + up { a.buried = false } };
    const S: [f32; 5] = [-2.4, -1.2, 0.0, 1.2, 2.4];
    match key.kind {
        PieceKind::Wall => for x in S { probe(w(x, 0.0, 0.0), GRID_H - 0.15) },
        PieceKind::Floor => for x in [-2.4, 0.0, 2.4] { for z in [-2.4, 0.0, 2.4] { probe(w(x, 0.0, z), 0.3) } },
        PieceKind::Ramp => for x in [-2.4, 0.0, 2.4] { for z in S { probe(w(x, (2.5 - z) * GRID_H / GRID, z), 0.2) } },
        PieceKind::Pyramid => for x in [-2.4f32, 0.0, 2.4] { for z in [-2.4f32, 0.0, 2.4] { let y = PYRAMID_H * (1.0 - x.abs().max(z.abs()) / 2.5); probe(w(x, y, z), 0.2) } },
    }
    if a.buried { a.terrain = false; return a }
    // world objects: a few capsules hugging the piece; exact shape tests, so a tree beside the slot does not count
    let caps: &[[f32; 6]] = match key.kind {
        PieceKind::Wall => &[[-2.4, 0.1, 0., 2.4, 0.1, 0.], [-2.4, 2., 0., 2.4, 2., 0.], [-2.4, 3.9, 0., 2.4, 3.9, 0.], [-2.4, 0.1, 0., -2.4, 3.9, 0.], [2.4, 0.1, 0., 2.4, 3.9, 0.]],
        PieceKind::Floor | PieceKind::Pyramid => &[[-2.4, 0., -2.4, 2.4, 0., -2.4], [-2.4, 0., 0., 2.4, 0., 0.], [-2.4, 0., 2.4, 2.4, 0., 2.4], [-2.4, 0., -2.4, -2.4, 0., 2.4], [2.4, 0., -2.4, 2.4, 0., 2.4]],
        PieceKind::Ramp => &[[-2.4, 0.1, 2.4, -2.4, 3.9, -2.4], [0., 0.1, 2.4, 0., 3.9, -2.4], [2.4, 0.1, 2.4, 2.4, 3.9, -2.4], [-2.4, 0.1, 2.4, 2.4, 0.1, 2.4], [-2.4, 3.9, -2.4, 2.4, 3.9, -2.4]],
    };
    let (c, h) = bounds(key); NEAR.with_borrow_mut(|near| { phys.gather(c - h - 0.2, c + h + 0.2, near);
        for n in near.iter() { let Owner::Object(o) = n.owner else { continue }; if Some(o) == ignore || a.objects.contains(&o) || a.objects.len() >= 6 { continue }
            if caps.iter().any(|c| { let (p, q) = (w(c[0], c[1], c[2]), w(c[3], c[4], c[5])); let (p, q) = if p.y <= q.y { (p, q) } else { (q, p) }; capsule_shape(&n.shape, p, q, 0.2).is_some() }) { a.objects.push(o) } } });
    a
}
thread_local! { static NEAR: std::cell::RefCell<Vec<Near>> = const { std::cell::RefCell::new(vec![]) }; }

/// Lattice corners a piece holds on to.
fn corners(key: &SlotKey, rot: u8) -> [IVec3; 4] { let c = key.cell; let v = |x, y, z| c + ivec3(x, y, z);
    match (key.kind, key.edge) { (PieceKind::Wall, 0) => [v(0, 0, 0), v(1, 0, 0), v(0, 1, 0), v(1, 1, 0)], (PieceKind::Wall, _) => [v(0, 0, 0), v(0, 0, 1), v(0, 1, 0), v(0, 1, 1)],
        (PieceKind::Ramp, _) => match rot & 3 { 0 => [v(0, 0, 1), v(1, 0, 1), v(0, 1, 0), v(1, 1, 0)], 1 => [v(1, 0, 0), v(1, 0, 1), v(0, 1, 0), v(0, 1, 1)], 2 => [v(0, 0, 0), v(1, 0, 0), v(0, 1, 1), v(1, 1, 1)], _ => [v(0, 0, 0), v(0, 0, 1), v(1, 1, 0), v(1, 1, 1)] },
        _ => [v(0, 0, 0), v(1, 0, 0), v(0, 0, 1), v(1, 0, 1)] } }

#[derive(Clone, Debug, Default)]
struct Node { kind: u8, live: bool, doomed: bool, anchored: bool, /// 0 = hangs directly on the world
    parent: u32, depth: u32, seen: u32, adj: Vec<u32>, corners: Vec<IVec3>, objects: Vec<u32> }
#[derive(Default)]
pub struct Graph { nodes: Vec<Node>, at: HashMap<IVec3, Vec<u32>, BuildHasherDefault<Mix>>, by_object: HashMap<u32, Vec<u32>>, epoch: u32 }

impl Graph {
    /// Does this piece share corners with `other` and nothing else?
    pub fn touches_only(&self, id: u32, other: u32) -> bool { self.nodes.get(id as usize).is_some_and(|n| n.adj.iter().all(|o| *o == other)) }
    pub fn touching(&self, id: u32) -> impl Iterator<Item = u32> + '_ { self.nodes.get(id as usize).into_iter().flat_map(|n| n.adj.iter().copied()) }
    pub fn depth(&self, id: u32) -> u32 { self.nodes.get(id as usize).map_or(0, |n| n.depth) }
    /// Go through all groups of touching pieces: `begin_groups`, then `next_group` for every piece; false for one whose group has been told already.
    pub fn begin_groups(&mut self) { self.epoch += 1 }
    pub fn next_group(&mut self, id: u32, out: &mut Vec<u32>) -> bool {
        let ep = self.epoch; out.clear(); match self.nodes.get_mut(id as usize) { Some(n) if n.live && n.seen != ep => n.seen = ep, _ => return false } out.push(id); let mut i = 0;
        while i < out.len() { for k in 0..self.nodes[out[i] as usize].adj.len() { let y = self.nodes[out[i] as usize].adj[k]; let n = self.n(y); if n.live && n.seen != ep { n.seen = ep; out.push(y) } } i += 1 } true
    }
    pub fn doomed(&self, id: u32) -> bool { self.nodes.get(id as usize).is_some_and(|n| n.live && n.doomed) }
    fn n(&mut self, id: u32) -> &mut Node { &mut self.nodes[id as usize] }
    /// Pieces joined to a set of corners: a shared edge, or a single shared corner where a ramp meets another ramp or a floor (side jumps).
    fn joined(&self, kind: PieceKind, cs: &[IVec3], mut f: impl FnMut(u32)) {
        let mut found: [(u32, u8); 48] = [(0, 0); 48]; let mut n = 0;
        for c in cs { for &id in self.at.get(c).map_or(&[][..], |v| v) { if let Some(e) = found[..n].iter_mut().find(|e| e.0 == id) { e.1 += 1 } else if n < 48 { found[n] = (id, 1); n += 1 } } }
        let (ramp, floor) = (PieceKind::Ramp as u8, PieceKind::Floor as u8); let k = kind as u8; let flat = |k| k == ramp || k == floor;
        for &(id, shared) in &found[..n] { let o = self.nodes[id as usize].kind; if shared >= 2 || (flat(k) && flat(o) && (k == ramp || o == ramp)) { f(id) } }
    }
    pub fn touches_support(&self, key: &SlotKey, rot: u8) -> bool { let mut ok = false; self.joined(key.kind, &corners(key, rot), |id| ok |= !self.nodes[id as usize].doomed); ok }

    /// Returns true if it rescued pieces that were about to fall.
    pub fn add(&mut self, id: u32, key: &SlotKey, rot: u8, a: Anchor) -> bool {
        if self.nodes.len() <= id as usize { self.nodes.resize(id as usize + 1, Node::default()) }
        let cs = corners(key, rot); let mut adj = Vec::with_capacity(12); self.joined(key.kind, &cs, |o| adj.push(o));
        for c in cs { self.at.entry(c).or_default().push(id) } for o in &adj { self.nodes[*o as usize].adj.push(id) } for o in &a.objects { self.by_object.entry(*o).or_default().push(id) }
        let anchored = a.solid(); let best = if anchored { None } else { adj.iter().filter(|o| !self.nodes[**o as usize].doomed).min_by_key(|o| self.nodes[**o as usize].depth).copied() };
        let (parent, depth) = best.map_or((0, 0), |b| (b, self.nodes[b as usize].depth + 1));
        *self.n(id) = Node { kind: key.kind as u8, live: true, doomed: false, anchored, parent, depth, seen: 0, adj, corners: cs.to_vec(), objects: a.objects };
        self.rescue(id)
    }
    /// Spread support from `id` into doomed neighbours.
    fn rescue(&mut self, id: u32) -> bool { let mut q = VecDeque::from([id]); let mut any = false;
        while let Some(x) = q.pop_front() { let d = self.nodes[x as usize].depth; for i in 0..self.nodes[x as usize].adj.len() { let y = self.nodes[x as usize].adj[i]; let n = self.n(y); if n.doomed { n.doomed = false; n.parent = x; n.depth = d + 1; any = true; q.push_back(y) } } } any }
    /// Edited ramps end at other edges of the cell; let pieces hold on there too. Old joints stay. Returns true if anything was rescued.
    pub fn ramp_exits(&mut self, id: u32, key: &SlotKey, rot: u8, mask: u16) -> bool {
        // local (x, z) corners of the exit edge at the top, in units of half cells, front = -z
        let e: [(i32, i32); 2] = match mask { 1 => [(0, 0), (0, 1)], 2 | 4 => if mask == 2 { [(1, 0), (1, 1)] } else { return false }, 3 => [(0, 0), (0, 1)], 12 => [(1, 0), (1, 1)], 6 | 9 => [(0, 1), (1, 1)], _ => return false };
        let kind = PieceKind::Ramp; let mut fresh = vec![];
        for (x, z) in e { let (x, z) = match rot & 3 { 0 => (x, z), 1 => (z, 1 - x), 2 => (1 - x, 1 - z), _ => (1 - z, x) }; let c = key.cell + ivec3(x, 1, z); if !self.nodes[id as usize].corners.contains(&c) { self.n(id).corners.push(c); self.at.entry(c).or_default().push(id); fresh.push(c) } }
        if fresh.is_empty() { return false } let cs = self.nodes[id as usize].corners.clone(); let mut new = vec![]; self.joined(kind, &cs, |o| if o != id && !self.nodes[id as usize].adj.contains(&o) { new.push(o) });
        for o in new { self.n(o).adj.push(id); self.n(id).adj.push(o) } if self.nodes[id as usize].doomed { return false } self.rescue(id)
    }
    /// Drop a piece. Returns (delay, piece) for everything that lost its last path to the world, rippling outward from the hole.
    pub fn remove(&mut self, id: u32) -> Vec<(f32, u32)> {
        let n = std::mem::take(self.n(id)); if !n.live { return vec![] }
        for c in &n.corners { if let Some(v) = self.at.get_mut(c) { v.retain(|x| *x != id); if v.is_empty() { self.at.remove(c); } } }
        for o in &n.objects { if let Some(v) = self.by_object.get_mut(o) { v.retain(|x| *x != id) } }
        let mut hung = vec![]; for &o in &n.adj { let m = self.n(o); m.adj.retain(|x| *x != id); if m.parent == id && !m.doomed { hung.push(o) } }
        if hung.is_empty() { return vec![] } self.settle(hung, &n.adj)
    }
    pub fn leaning_on(&self, object: u32) -> Vec<u32> { self.by_object.get(&object).cloned().unwrap_or_default() }
    /// Replace a piece's world contacts after the world changed.
    pub fn reanchor(&mut self, id: u32, a: Anchor) -> Vec<(f32, u32)> {
        let old = std::mem::take(&mut self.n(id).objects); for o in old { if let Some(v) = self.by_object.get_mut(&o) { v.retain(|x| *x != id) } } for o in &a.objects { self.by_object.entry(*o).or_default().push(id) }
        let was = self.nodes[id as usize].anchored; let now = a.solid(); let n = self.n(id); n.objects = a.objects; n.anchored = now; if !was || now || n.doomed { return vec![] } self.settle(vec![id], &[id])
    }
    /// `hung` lost their parent. Re-hang their whole subtrees from whatever still stands; doom the rest.
    fn settle(&mut self, hung: Vec<u32>, origin: &[u32]) -> Vec<(f32, u32)> {
        self.epoch += 1; let ep = self.epoch; let mut set = hung; for &x in &set { self.nodes[x as usize].seen = ep } let mut i = 0;
        while i < set.len() { let x = set[i]; i += 1; for k in 0..self.nodes[x as usize].adj.len() { let y = self.nodes[x as usize].adj[k]; let n = self.n(y); if n.parent == x && n.seen != ep && !n.doomed && !n.anchored { n.seen = ep; set.push(y) } } }
        // breadth-first re-attachment from the still-standing border
        let mut q = VecDeque::new();
        for &x in &set { let best = self.nodes[x as usize].adj.iter().filter(|o| { let n = &self.nodes[**o as usize]; n.seen != ep && !n.doomed }).min_by_key(|o| self.nodes[**o as usize].depth).copied(); if let Some(b) = best { let d = self.nodes[b as usize].depth + 1; let n = self.n(x); n.parent = b; n.depth = d; q.push_back(x) } }
        for x in &q { self.nodes[*x as usize].seen = 0 }
        while let Some(x) = q.pop_front() { let d = self.nodes[x as usize].depth; for k in 0..self.nodes[x as usize].adj.len() { let y = self.nodes[x as usize].adj[k]; let n = self.n(y); if n.seen == ep { n.seen = 0; n.parent = x; n.depth = d + 1; q.push_back(y) } } }
        // what is left falls, ring by ring away from the break
        let mut ring: Vec<u32> = origin.iter().copied().filter(|x| self.nodes[*x as usize].seen == ep).collect(); let mut rings = vec![];
        while !ring.is_empty() { for &x in &ring { let n = self.n(x); n.seen = 0; n.doomed = true; n.parent = 0 } let mut next = vec![]; for &x in &ring { for k in 0..self.nodes[x as usize].adj.len() { let y = self.nodes[x as usize].adj[k]; let n = self.n(y); if n.seen == ep { n.seen = 0; next.push(y) } } } rings.push(std::mem::replace(&mut ring, next)) }
        let step = (2.4 / rings.len().max(1) as f32).clamp(0.06, 0.1); let mut out = Vec::with_capacity(set.len());
        for (r, ids) in rings.iter().enumerate() { for id in ids { out.push(((r as f32 + 1.0) * step + math::hash2(*id as i32, 0, 5) * 0.035 - 0.015, *id)) } } out
    }
    /// Test hook: every standing piece must reach a root through live parents.
    #[cfg(test)]
    pub fn audit(&self) { for (i, n) in self.nodes.iter().enumerate() { if !n.live || n.doomed { continue } let (mut x, mut k) = (i, 0); while !self.nodes[x].anchored { let p = self.nodes[x].parent as usize; assert!(p != 0 && self.nodes[p].live && !self.nodes[p].doomed && self.nodes[x].adj.contains(&(p as u32)), "piece {i} hangs on nothing"); x = p; k += 1; assert!(k < 100_000, "parent cycle at {i}") } } }
    /// Test hook: brute-force connectivity.
    #[cfg(test)]
    pub fn standing(&self) -> std::collections::BTreeSet<u32> { let mut s: std::collections::BTreeSet<u32> = Default::default(); let mut q: Vec<u32> = (0..self.nodes.len() as u32).filter(|i| { let n = &self.nodes[*i as usize]; n.live && n.anchored }).collect(); while let Some(x) = q.pop() { if s.insert(x) { q.extend(self.nodes[x as usize].adj.iter().filter(|y| !s.contains(y))) } } s }
}
