//! Everything in the world that can change, with a version for each. A seat remembers which versions its player has confirmed; the difference is what is sent.
use crate::host::Host;
use pal_core::*;
use pal_sim::Phase;
use pal_net::ent::*;
use std::collections::HashMap;

pub struct Ent { pub class: Class, pub id: u32, pub ver: u32, /// tick of the last change that others must learn about
    pub changed: u32, pub pos: Vec3, pub thing: Thing, seen: u32 }
#[derive(Default)]
pub struct Ledger { pub ents: Vec<Ent>, at: HashMap<(Class, u32), u32>, /// changed in the last scan
    pub news: Vec<u32>, /// loot lying about
    pub loot: Vec<u32>, /// the match has begun: what the wait has broken stands again
    left: bool, scan: u32, doors: Vec<DoorState>, stores: Vec<StoreState>, food: Vec<FoodState>, /// the counter of each of the sandbox's records
    records: Vec<u32> }
use glam::Vec3;
impl Ledger {
    /// The state a fresh copy of the match has anyway, so that only differences are ever sent.
    pub fn new(h: &Host) -> Ledger { let mut l = Ledger::default(); l.doors = doors(h); l.stores = stores(h); l.food = food(h); l.records = vec![0; h.sandbox.told_len()]; for (i, c) in h.sim.chests.iter().enumerate() { l.quiet(Class::Chest, i as u32, c.pos, Thing::Chest(ChestState { pos: c.pos, opened: c.opened, bonded: c.bonded })); if c.bonded { if let Some(e) = l.ents.last_mut() { e.ver = 1 } } }
        // some things are taken out of the island before the match begins
        for (i, o) in h.sim.objects.iter().enumerate() { if !o.alive { l.object_gone(i as u32, 0) } } l.left = h.sim.phase != Phase::Lobby; l }
    fn quiet(&mut self, class: Class, id: u32, pos: Vec3, thing: Thing) { self.at.insert((class, id), self.ents.len() as u32); self.ents.push(Ent { class, id, ver: 0, changed: 0, pos, thing, seen: 0 }) }
    /// Note the state now; `big` says whether the difference to the old state matters to anybody.
    fn put(&mut self, class: Class, id: u32, pos: Vec3, thing: Thing, tick: u32, big: impl Fn(&Thing, &Thing) -> bool) {
        let k = match self.at.get(&(class, id)) { Some(k) => *k, None => { let k = self.ents.len() as u32; self.at.insert((class, id), k); self.ents.push(Ent { class, id, ver: 0, changed: tick, pos, thing: Thing::Gone, seen: 0 }); k } };
        let e = &mut self.ents[k as usize]; if e.ver == 0 && !matches!(class, Class::Chest) || big(&e.thing, &thing) { e.ver += 1; e.changed = tick; self.news.push(k) } e.thing = thing; e.pos = pos; e.seen = self.scan;
    }
    pub fn object_gone(&mut self, id: u32, tick: u32) { if !self.at.get(&(Class::Object, id)).is_some_and(|k| self.ents[*k as usize].thing == Thing::Gone) { self.put(Class::Object, id, Vec3::ZERO, Thing::Gone, tick, |_, _| true) } }
    /// Once per snapshot. `news` holds what changed; whoever has read it clears it.
    pub fn scan(&mut self, h: &Host) {
        self.scan += 1; let s = &h.sim; let tick = s.tick as u32; let ne = |a: &Thing, b: &Thing| a != b;
        if !self.left && s.phase != Phase::Lobby {
            self.left = true; let back: Vec<u32> = self.ents.iter().filter(|e| e.class == Class::Object && e.thing == Thing::Gone && s.objects.get(e.id as usize).is_some_and(|o| o.alive)).map(|e| e.id).collect();
            for id in back { self.put(Class::Object, id, Vec3::ZERO, Thing::Back, tick, ne) }
        }
        for a in &s.actors { if let Some(t) = of_sim(s, Class::Player, a.id) { self.put(Class::Player, a.id, a.mv.pos, t, tick, ne) } }
        let mut ids: Vec<u32> = s.build.pieces.keys().copied().collect(); ids.sort_unstable();
        // strength grows by itself while a piece is being built, the same everywhere; only a loss is news
        for id in ids { if let (Some(t), Some((c, _))) = (of_sim(s, Class::Piece, id), s.build.bounds(id)) { self.put(Class::Piece, id, c, t, tick, |a, b| match (a, b) { (Thing::Piece(a), Thing::Piece(b)) => a.mask != b.mask || (missing(a) - missing(b)).abs() > 0.05, _ => true }) } }
        for c in &s.chests { self.put(Class::Chest, c.id, c.pos, Thing::Chest(ChestState { pos: c.pos, opened: c.opened, bonded: c.bonded }), tick, ne) }
        for x in &s.supplies { if let Some(t) = of_sim(s, Class::Supply, x.id) { self.put(Class::Supply, x.id, x.pos, t, tick, |a, b| match (a, b) { (Thing::Supply(a), Thing::Supply(b)) => a.landed != b.landed || a.opened != b.opened || a.cut != b.cut, _ => true }) } }
        for p in &s.pickups { self.put(Class::Pickup, p.id, p.pos, pickup(p), tick, |a, b| match (a, b) { (Thing::Pickup(a), Thing::Pickup(b)) => a.resting != b.resting || a.count != b.count || a.resting && a.pos != b.pos, _ => true }) }
        for p in &s.projectiles { self.put(Class::Projectile, p.id, p.pos, shell(p), tick, |a, _| *a == Thing::Gone) }
        for (k, d) in doors(h).into_iter().enumerate() { let old = self.doors[k]; let moving = (d.goal - d.angle).abs() > 1e-4; if d.goal != old.goal || !moving && d.angle != old.angle { self.doors[k] = d; if let Some(x) = h.living.doors.all.get(k) { self.put(Class::Door, x.object, x.hinge.pos, Thing::Door(d), tick, |_, _| true) } } }
        for (k, d) in stores(h).into_iter().enumerate() { if d != self.stores[k] { self.stores[k] = d; if let Some(x) = h.living.stores.all.get(k) { self.put(Class::Store, x.object, x.pos, Thing::Store(d), tick, |_, _| true) } } }
        for (k, d) in food(h).into_iter().enumerate() { if d != self.food[k] { self.food[k] = d; self.put(Class::Food, k as u32, d.pos, Thing::Food(d), tick, |_, _| true) } }
        // food comes first among the records and is told above; what still stands as at the beginning needs no words
        for k in self.food.len()..self.records.len() { let (count, t) = h.sandbox.told(k); if count == 0 { continue } let news = std::mem::replace(&mut self.records[k], count) != count; self.put(Class::Record, k as u32, h.sandbox.told_at(s, k).unwrap_or(Vec3::ZERO), Thing::Record(t), tick, |_, _| news) }
        self.loot.clear();
        for (k, e) in self.ents.iter_mut().enumerate() { if !matches!(e.class, Class::Piece | Class::Pickup | Class::Projectile) || e.thing == Thing::Gone { continue }
            if e.seen != self.scan { e.thing = Thing::Gone; e.ver += 1; e.changed = tick; self.news.push(k as u32) } else if e.class == Class::Pickup { self.loot.push(k as u32) } }
    }
}
fn doors(h: &Host) -> Vec<DoorState> { h.living.doors.all.iter().map(|d| DoorState { goal: d.goal, angle: d.angle, fast: false }).enumerate().map(|(k, d)| DoorState { fast: h.living.doors.burst(k), ..d }).collect() }
/// Strength lost to damage: what it would have by now without any.
pub fn missing(p: &PieceState) -> f32 { let (max, start, _) = pal_build::build_stats(p.res); max * (start + (1.0 - start) * p.built) - p.hp }
fn stores(h: &Host) -> Vec<StoreState> { h.living.stores.all.iter().map(|s| StoreState { done: s.done, gone: s.gone }).collect() }
fn food(h: &Host) -> Vec<FoodState> { h.sandbox.food.items.iter().map(|f| FoodState { gone: f.gone, moved: f.moved, pos: f.pos }).collect() }
