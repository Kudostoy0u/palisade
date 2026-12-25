//! Small things to search: fridges, tills, tool bags, cool boxes. A short hold, one modest find, and it stays open for everybody to see.
//! They never hold a gun and never more than one thing, so lockers stay worth the walk. Smashing one spills what is left in it.
use crate::{doors::shatter_at, furnish::stand_on, Drawn};
use pal_core::math::Rng;
use pal_core::*;
use pal_sim::*;

/// Seconds of holding the key.
pub const HOLD: f32 = 0.9;
#[derive(Clone, Copy, Debug)]
pub struct Store { /// index into WorldData.objects, and the piece of furniture it stands on
    pub object: u32, pub on: Option<u32>, pub what: StoreKind, /// where the hand goes
    pub pos: Vec3, pub loot: Stack, pub done: bool, pub gone: bool, /// unit vector away from its back
    front: Vec3, open: MeshId }
impl Store {
    pub fn title(&self) -> &'static str { match self.what { StoreKind::Fridge => "Fridge", StoreKind::Till => "Till", StoreKind::ToolBag => "Tool bag", StoreKind::CoolBox => "Cool box" } }
    pub fn offer(&self) -> Option<UseOffer> { (!self.done && !self.gone).then(|| UseOffer { target: UseTarget { owner: UseOwner::Living, id: self.object }, pos: self.pos, reach: USE_REACH, bias: 0.05, hold: HOLD, title: self.title(), verb: "Search", rarity: None, enabled: true }) }
}
/// (mesh when shut, mesh when searched, kind, hand position in the object's space)
const KINDS: [(&str, &str, StoreKind, Vec3); 4] = [("clutter/fridge", "living/fridge_open", StoreKind::Fridge, Vec3::new(0.0, 1.05, -0.5)), ("living/till", "living/till_open", StoreKind::Till, Vec3::new(0.0, 0.4, -0.12)),
    ("living/tool_bag", "living/tool_bag_open", StoreKind::ToolBag, Vec3::new(0.0, 0.42, 0.0)), ("living/cool_box", "living/cool_box_open", StoreKind::CoolBox, Vec3::new(0.0, 0.5, 0.0))];

/// One find. Rough worth: a third of a locker's side dish, never its gun.
pub fn find(what: StoreKind, r: &mut Rng) -> Stack {
    use ItemKind::*; let s = |k: ItemKind, n: u32| Stack::new(k, match k { ShieldSmall => Rarity::Uncommon, _ => Rarity::Common }, n);
    match what {
        StoreKind::Fridge => [s(Bandage, 2), s(ShieldSmall, 1), s(Bandage, 1)][r.weighted(&[45.0, 30.0, 25.0])],
        StoreKind::Till => match r.weighted(&[55.0, 30.0, 15.0]) { 0 => s(Metal, 15), 1 => s(AmmoLight, 20), _ => s(Bandage, 1) }, // coins are metal
        StoreKind::ToolBag => match r.weighted(&[30.0, 25.0, 45.0]) { 0 => s(Metal, 20), 1 => s(Wood, 20), _ => [s(AmmoLight, 20), s(AmmoMedium, 15), s(AmmoShells, 5)][r.weighted(&[35.0, 35.0, 30.0])] } // half a pack,
        StoreKind::CoolBox => [s(ShieldSmall, 1), s(Bandage, 2)][r.weighted(&[50.0, 50.0])],
    }
}

pub struct Stores { /// by object id, ascending
    pub all: Vec<Store>, hosts: Vec<(u32, u32)>, start: Vec<u32>, list: Vec<u32>, dirty: Vec<u32>, /// what each actor has its hands in
    busy: Vec<Option<u32>> }
const CELL: f32 = 8.0; const N: i32 = (2.0 * WORLD_HALF / CELL) as i32;
fn cell(x: f32, z: f32) -> (i32, i32) { let c = |v: f32| (((v + WORLD_HALF) / CELL).floor() as i32).clamp(0, N - 1); (c(x), c(z)) }
impl Stores {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Stores {
        let w = &sim.world; let luck = sim.rng.clone().u32() as u64; let kinds: Vec<_> = KINDS.iter().filter_map(|k| Some((reg.get(k.0)?, reg.get(k.1)?, k.2, k.3))).collect(); let mut all = vec![]; let mut hosts = vec![];
        for (i, o) in w.objects.iter().enumerate() { let Some(k) = kinds.iter().find(|k| k.0 == o.mesh) else { continue }; let mut r = Rng::new(luck << 32 ^ 0x5EA2_C400 ^ i as u64);
            let on = if k.2 == StoreKind::Till { stand_on(w, reg, o.pos) } else { None }; if let Some(h) = on { hosts.push((h, all.len() as u32)) }
            all.push(Store { object: i as u32, on, what: k.2, pos: o.pos + o.rot * (k.3 * o.scale), loot: find(k.2, &mut r), done: false, gone: false, front: o.rot * Vec3::NEG_Z, open: k.1 }) }
        hosts.sort_unstable(); let at = |s: &Store| { let c = cell(s.pos.x, s.pos.z); (c.1 * N + c.0) as usize }; let mut start = vec![0u32; (N * N) as usize + 1]; for s in &all { start[at(s) + 1] += 1 } for k in 1..start.len() { start[k] += start[k - 1] }
        let mut fill = start.clone(); let mut list = vec![0u32; all.len()]; for (k, s) in all.iter().enumerate() { let f = &mut fill[at(s)]; list[*f as usize] = k as u32; *f += 1 }
        let n = all.len(); Stores { all, hosts, start, list, dirty: Vec::with_capacity(n), busy: vec![None; sim.actors.len()] }
    }
    fn index(&self, object: u32) -> Option<usize> { self.all.binary_search_by_key(&object, |s| s.object).ok() }
    pub fn by_object(&self, object: u32) -> Option<&Store> { self.all.get(self.index(object)?) }
    pub fn near(&self, p: Vec3, r: f32, mut f: impl FnMut(&Store)) {
        if !p.is_finite() { return } let (a, b) = (cell(p.x - r, p.z - r), cell(p.x + r, p.z + r));
        for z in a.1..=b.1 { for x in a.0..=b.0 { let k = (z * N + x) as usize; for &i in &self.list[self.start[k] as usize..self.start[k + 1] as usize] { let s = &self.all[i as usize]; if !s.gone && s.pos.distance_squared(p) <= r * r { f(s) } } } }
    }
    /// What bots may plan with: everything that nobody has searched or broken, in the order of the island. Call it again when `left` has changed.
    pub fn spots(&self, mut f: impl FnMut(UseOffer)) { for s in &self.all { if let Some(o) = s.offer() { f(o) } } }
    pub fn left(&self) -> usize { self.all.iter().filter(|s| !s.done && !s.gone).count() }
    pub fn offers(&self, a: &Actor, mut f: impl FnMut(UseOffer)) { if a.alive && a.mv.mode == MoveMode::Ground { self.near(a.center(), USE_REACH, |s| if let Some(o) = s.offer() { f(o) }) } }
    /// The hold is complete. Two hands in one tick: the first one gets it.
    pub fn search(&mut self, sim: &mut Sim, actor: ActorId, object: u32) {
        let Some(k) = self.index(object) else { return }; let s = self.all[k]; if s.done || s.gone || !sim.actors.get(actor as usize).is_some_and(|a| a.alive) { return }
        self.all[k].done = true; self.dirty.push(k as u32); spill(sim, &s); sim.events.push(GameEvent::Living(LivingEvent::SearchDone { object, what: s.what, actor, pos: s.pos }));
    }
    /// A client's copy, as the server has it.
    pub(crate) fn set(&mut self, object: u32, done: bool, gone: bool) { if let Some(k) = self.index(object) { let s = &mut self.all[k]; if done && !s.done { self.dirty.push(k as u32) } s.done = done; s.gone = gone } }
    /// Once a tick after the sim: what broke, and who has begun to rummage.
    pub fn step(&mut self, sim: &mut Sim) {
        let mut e = 0; while e < sim.events.len() { if let GameEvent::ObjectDestroyed { object, .. } = sim.events[e] {
            if let Some(k) = self.index(object) { let s = self.all[k]; if !s.gone { self.all[k].gone = true; if !s.done { spill(sim, &s) } } }
            else if let Ok(h) = self.hosts.binary_search_by_key(&object, |h| h.0) { let s = self.all[self.hosts[h].1 as usize]; if !s.gone && sim.objects.get(s.object as usize).is_some_and(|o| o.alive) { shatter_at(sim, s.object, s.pos, Vec3::splat(0.18), Surface::Metal) } }
        } e += 1 }
        for i in 0..self.busy.len().min(sim.actors.len()) { let a = &sim.actors[i]; let now = match a.interact { Some(Interact::Other(t)) if a.interact_t > 0.0 && t.owner == UseOwner::Living => Some(t.id), _ => None }; if now == self.busy[i] { continue } self.busy[i] = now;
            if let Some(s) = now.and_then(|o| self.by_object(o)) { let ev = LivingEvent::SearchStart { object: s.object, what: s.what, actor: i as u32, pos: s.pos }; sim.events.push(GameEvent::Living(ev)) } }
    }
    /// The Courier leaves: nothing has been broken or searched.
    pub(crate) fn restore(&mut self) { for s in &mut self.all { s.done = false; s.gone = false } self.dirty.clear(); }
    /// Client: this one was broken during the wait and stands again.
    pub(crate) fn back(&mut self, object: u32) { if let Some(k) = self.index(object) { let s = &mut self.all[k]; s.done = false; s.gone = false; self.dirty.retain(|d| *d as usize != k) } }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for k in self.dirty.drain(..) { f(self.all[k as usize].object, false) } }
    /// The searched ones: their static copy is hidden, this one is drawn.
    pub fn look(&self, w: &WorldData, object: u32) -> Option<Drawn> { let s = self.by_object(object)?; if !s.done || s.gone { return None } let o = w.objects.get(object as usize)?; Some(Drawn::new(object, s.open, o.pos, o.rot)) }
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, mut f: impl FnMut(Drawn)) { self.near(eye, range, |s| if s.done { if let Some(d) = self.look(w, s.object) { f(d) } }) }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for s in &self.all { if s.done || s.gone { u((s.object as u64) << 2 | (s.done as u64) << 1 | s.gone as u64) } } }
}
fn spill(sim: &mut Sim, s: &Store) { let v = s.front * 1.3 + Vec3::Y * 2.2; sim.spawn_pickup(s.loot, s.pos + Vec3::Y * 0.1, v); }
