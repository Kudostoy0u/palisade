//! Clearing up after bots. What they put up in a fight and left behind would fill the island with lone walls. A group of touching pieces that bots alone have
//! built goes, piece by piece and without a sound, once nobody alive has been near any of it for a while. A group that a person has added to or edited stays for
//! the whole match (`Piece::kept`). Only the server, or the game offline, decides (`BuildWorld::clear_up`); a copy is told like of any piece that is gone.
//!
//! The work is spread out: every tick looks at a sixtieth of the pieces, once a second the next groups are chosen, every quarter of a second one piece leaves.
use crate::*;

/// Off switch: false = everything stays until somebody breaks it, as before 24 December.
pub const CLEAR_UP: bool = true;
/// Somebody alive this close to one piece keeps its whole group...
pub const NEAR: f32 = 60.0;
/// ...and for this many ticks after leaving.
pub const WAIT: u32 = 60 * 60;
/// Ticks between two pieces: at most four a second on the whole island.
const PACE: u32 = 15;
/// Ticks a piece takes to sink into the ground.
const LEAVE: u32 = 30;
/// Ticks in which every piece is looked at once.
const ROUND: usize = 60;
/// Groups that a person can see from closer than this go last. At most `LOOKS` groups a second are tested for it.
const IN_SIGHT: f32 = 150.0;
const LOOKS: usize = 6;

#[derive(Default)]
pub(crate) struct Abandoned { clock: u32, /// bots' pieces by id, and the tick at which somebody was last near
    ids: Vec<(u32, u32)>, at: usize, /// pieces chosen to go, the next one last
    queue: Vec<u32>, /// pieces on their way down, and since when
    leaving: Vec<(u32, u32)>, group: Vec<u32>, found: Vec<Found> }
/// A group nobody is near: how far the nearest person is, and one of its pieces.
#[derive(Clone, Copy)]
struct Found { far: f32, id: u32, mid: Vec3 }

impl Abandoned {
    pub(crate) fn add(&mut self, id: u32) { self.ids.push((id, self.clock)) }
    fn last_near(&self, id: u32) -> Option<u32> { self.ids.binary_search_by_key(&id, |e| e.0).ok().map(|i| self.ids[i].1) }
}
impl BuildWorld {
    /// A person had a hand in this piece: it and all that touches it stay for the match.
    pub fn keep(&mut self, id: u32) {
        let mut q = vec![id]; while let Some(x) = q.pop() { let Some(p) = self.pieces.get_mut(&x).filter(|p| !p.kept) else { continue }; p.kept = true; p.leaving = 0.0; q.extend(self.graph.touching(x)) }
    }
    /// One tick of clearing up; call it after `tick`, never on a client. `alive`: the eyes of everybody alive, and whether it is a person.
    /// Returns what has gone. Tell nobody of it but the things that may have lain on it.
    pub fn clear_up(&mut self, alive: impl Iterator<Item = (Vec3, bool)> + Clone, phys: &mut PhysWorld) -> Vec<Destroyed> {
        if !CLEAR_UP { return vec![] } let mut s = std::mem::take(&mut self.abandoned); s.clock += 1;
        self.look_around(&mut s, alive.clone());
        if s.at >= s.ids.len() && s.clock % ROUND as u32 == 0 { s.at = 0; let pieces = &self.pieces; s.ids.retain(|e| pieces.get(&e.0).is_some_and(|p| !p.kept)); if s.queue.len() < ROUND / PACE as usize { self.choose(&mut s, alive.clone(), phys) } }
        if s.clock % PACE == 0 { self.send_off(&mut s, alive) }
        let gone = self.sink_away(&mut s, phys); self.abandoned = s; gone
    }
    /// Note who is near, for this tick's share of the pieces.
    fn look_around(&self, s: &mut Abandoned, alive: impl Iterator<Item = (Vec3, bool)> + Clone) {
        let end = (s.at + s.ids.len().div_ceil(ROUND)).min(s.ids.len()); let clock = s.clock;
        for e in &mut s.ids[s.at.min(end)..end] { if self.pieces.get(&e.0).is_some_and(|p| nearest(reach(p).0, alive.clone()) < NEAR) { e.1 = clock } } s.at = end;
    }
    /// The next groups to go: those farthest from everybody first, those a person can see from nearby last.
    fn choose(&mut self, s: &mut Abandoned, alive: impl Iterator<Item = (Vec3, bool)> + Clone, phys: &PhysWorld) {
        s.found.clear(); self.graph.begin_groups(); let mut group = std::mem::take(&mut s.group);
        for i in 0..s.ids.len() { let id = s.ids[i].0; if !self.graph.next_group(id, &mut group) { continue }
            if !group.iter().all(|g| s.last_near(*g).is_some_and(|t| s.clock - t >= WAIT)) || group.iter().any(|g| s.queue.contains(g) || s.leaving.iter().any(|l| l.0 == *g)) { continue }
            let (mut far, mut mid) = (f32::MAX, Vec3::ZERO); for g in &group { let c = reach(&self.pieces[g]).0; far = far.min(nearest(c, alive.clone())); if c.y > mid.y || mid == Vec3::ZERO { mid = c } }
            if far < NEAR { continue }
            s.found.push(Found { far, id, mid }) }
        s.found.sort_by(|a, b| b.far.total_cmp(&a.far).then(a.id.cmp(&b.id)));
        let seen = |f: &Found| alive.clone().any(|(eye, person)| { let d = f.mid - eye; let l = d.length(); person && l < IN_SIGHT && phys.raycast(eye, d / l.max(0.01), (l - 3.0).max(0.1), |_| false).is_none() });
        let (mut looks, mut late) = (0, vec![]); let mut order = Vec::with_capacity(8);
        for f in &s.found { if order.len() >= LOOKS { break } if looks < LOOKS && f.far < IN_SIGHT { looks += 1; if seen(f) { late.push(f.id); continue } } order.push(f.id) } order.extend(late); order.truncate(LOOKS);
        for id in order { if s.queue.len() >= ROUND / PACE as usize { break } self.graph.begin_groups(); if !self.graph.next_group(id, &mut group) { continue }
            // something parked or lying on it would hang in the air: this group waits another round
            if group.iter().any(|g| { let (c, h) = reach(&self.pieces[g]); phys.overlap_owners(c - h - 0.3, c + h + 0.3).iter().any(|o| matches!(o, Owner::Prop(_))) }) { let now = s.clock; for g in &group { if let Ok(k) = s.ids.binary_search_by_key(g, |e| e.0) { s.ids[k].1 = now } } continue }
            // whatever hangs on another piece leaves before it, so nothing ever collapses
            group.sort_by_key(|g| (self.graph.depth(*g), *g)); s.queue.splice(0..0, group.iter().copied()); }
        s.group = group;
    }
    /// Start one piece on its way, unless somebody has come near meanwhile: then the rest stays.
    fn send_off(&mut self, s: &mut Abandoned, alive: impl Iterator<Item = (Vec3, bool)> + Clone) {
        let Some(id) = s.queue.pop() else { return }; let doomed = self.graph.doomed(id); let Some(p) = self.pieces.get(&id) else { return };
        if p.kept || doomed || nearest(reach(p).0, alive) < NEAR { s.queue.clear(); return } s.leaving.push((id, s.clock))
    }
    fn sink_away(&mut self, s: &mut Abandoned, phys: &mut PhysWorld) -> Vec<Destroyed> {
        let mut gone = vec![]; let clock = s.clock;
        s.leaving.retain(|&(id, since)| { let Some(p) = self.pieces.get_mut(&id).filter(|p| !p.kept) else { return false }; p.leaving = (clock - since) as f32 / LEAVE as f32; if p.leaving < 1.0 { return true } gone.extend(self.destroy(id, phys)); false });
        gone
    }
}
fn nearest(p: Vec3, alive: impl Iterator<Item = (Vec3, bool)>) -> f32 { alive.map(|a| a.0.distance_squared(p)).fold(f32::MAX, f32::min).sqrt() }
/// How far below its place a leaving piece is drawn: at the end nothing of it is left above its foot.
pub(crate) fn sunk(p: &Piece) -> f32 { p.leaving * p.leaving * (GRID_H + p.legs + 0.3) }
#[cfg(test)]
mod t { use super::*;
    const DT: f32 = 1.0 / 60.0;
    fn world() -> (BuildWorld, PhysWorld) { let mut r = MeshRegistry::new(); register(&mut r); (BuildWorld::new(&r), PhysWorld::new(pal_core::phys::HeightField::flat(257, 4.0, 0.0))) }
    fn put(b: &mut BuildWorld, ph: &mut PhysWorld, key: SlotKey, bot: bool) -> u32 { b.place_as(&Placement { key, rot: 0, valid: true }, Resource::Wood, 1, bot, ph).expect("a free place") }
    /// A tower of three storeys: four walls and a floor on each.
    fn tower(b: &mut BuildWorld, ph: &mut PhysWorld, c: IVec3) -> Vec<u32> { let mut v = vec![]; for y in 0..3 { let c = c + IVec3::Y * y; for d in 0..4 { v.push(put(b, ph, SlotKey::wall(c, d), true)) } v.push(put(b, ph, SlotKey::flat(PieceKind::Floor, c + IVec3::Y), true)) } v }
    /// Seconds go by. Returns when each piece went; nothing may ever break or hang in the air on the way.
    fn wait(b: &mut BuildWorld, ph: &mut PhysWorld, secs: f32, who: &[(Vec3, bool)]) -> Vec<(f32, u32)> { let mut out = vec![];
        for t in 0..(secs * 60.0) as u32 { assert!(b.tick(DT, ph).is_empty(), "something collapsed"); for d in b.clear_up(who.iter().copied(), ph) { out.push((t as f32 * DT, d.id)) } assert!(b.falling.is_empty()); b.graph.audit(); } out }
    #[test] fn a_tower_nobody_needs_goes_from_the_top() {
        let (mut b, mut ph) = world(); let ids = tower(&mut b, &mut ph, IVec3::ZERO); let far = [(vec3(70.0, 2.0, 0.0), true), (vec3(0.0, 2.0, 200.0), false)];
        assert!(wait(&mut b, &mut ph, 59.0, &far).is_empty()); let gone = wait(&mut b, &mut ph, 12.0, &far); assert_eq!(gone.len(), ids.len());
        for k in 4..gone.len() { assert!(gone[k].0 - gone[k - 4].0 > 0.95, "five pieces within a second") } assert_eq!(gone.last().unwrap().1.min(4), gone.last().unwrap().1, "a wall on the ground goes last");
        assert!(b.pieces.is_empty() && b.slots.is_empty() && b.legs.is_empty()); assert!(ph.overlap_owners(Vec3::splat(-30.0), Vec3::splat(30.0)).iter().all(|o| !matches!(o, Owner::Piece(_))));
    }
    #[test] fn somebody_near_keeps_it_and_coming_back_saves_the_rest() {
        let (mut b, mut ph) = world(); let ids = tower(&mut b, &mut ph, IVec3::ZERO); let (near, far) = ([(vec3(50.0, 2.0, 0.0), false)], [(vec3(90.0, 2.0, 0.0), false)]);
        assert!(wait(&mut b, &mut ph, 100.0, &near).is_empty()); assert!(wait(&mut b, &mut ph, 58.0, &far).is_empty()); let some = wait(&mut b, &mut ph, 5.0, &far).len(); assert!(some > 2 && some < ids.len(), "{some}");
        let more = wait(&mut b, &mut ph, 90.0, &near).len(); assert!(more <= 2, "{more} went although somebody was there"); assert!(b.pieces.values().filter(|p| p.leaving > 0.0).count() == 0);
    }
    #[test] fn what_a_person_had_a_hand_in_stays_for_the_match() {
        let far = [(vec3(500.0, 2.0, 0.0), true)];
        for by_edit in [false, true] { let (mut b, mut ph) = world(); let ids = tower(&mut b, &mut ph, IVec3::ZERO); let other = put(&mut b, &mut ph, SlotKey::wall(ivec3(6, 0, 0), 0), true);
            if by_edit { assert!(b.apply_edit(ids[1], 0b010_010, &mut ph)); b.keep(ids[1]) } else { let mine = put(&mut b, &mut ph, SlotKey::wall(ivec3(0, 0, -1), 1), false); let later = put(&mut b, &mut ph, SlotKey::wall(ivec3(0, 0, -1), 3), true); b.destroy(mine, &mut ph); assert!(b.pieces[&later].kept) }
            let gone = wait(&mut b, &mut ph, 300.0, &far); assert_eq!(gone.iter().map(|g| g.1).collect::<Vec<_>>(), [other]); assert!(ids.iter().all(|i| b.pieces.contains_key(i))); }
    }
    #[test] fn something_parked_on_it_keeps_it() {
        let (mut b, mut ph) = world(); tower(&mut b, &mut ph, IVec3::ZERO); let car = ph.add(&Shape::boxy(Vec3::ZERO, vec3(2.0, 1.5, 4.0)), vec3(2.5, 12.9, 2.5), Quat::IDENTITY, 1.0, Owner::Prop(7)); let far = [(vec3(300.0, 2.0, 0.0), true)];
        assert!(wait(&mut b, &mut ph, 150.0, &far).is_empty()); ph.remove(car); assert_eq!(wait(&mut b, &mut ph, 140.0, &far).len(), 15);
    }
    /// Farthest from everybody first; what a person can see from nearby last.
    #[test] fn the_order_of_going() {
        let (mut b, mut ph) = world(); let k = |x| SlotKey::wall(ivec3(x, 0, 0), 0); let (seen, hidden, farthest) = (put(&mut b, &mut ph, k(20), true), put(&mut b, &mut ph, k(-14), true), put(&mut b, &mut ph, k(-60), true));
        ph.add(&Shape::boxy(Vec3::ZERO, vec3(1.0, 30.0, 60.0)), vec3(-20.0, 10.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(0)); let gone = wait(&mut b, &mut ph, 70.0, &[(vec3(0.0, 2.0, 0.5), true)]);
        assert_eq!(gone.iter().map(|g| g.1).collect::<Vec<_>>(), [farthest, hidden, seen]);
    }
    /// Processor time of this thread in us: a busy build box cannot fake a slow tick with it.
    fn cpu_us() -> f32 { #[repr(C)] struct Ts { s: i64, n: i64 } extern "C" { fn clock_gettime(id: i32, t: *mut Ts) -> i32; } let mut t = Ts { s: 0, n: 0 }; unsafe { clock_gettime(if cfg!(target_os = "macos") { 16 } else { 3 }, &mut t); } (t.s as f64 * 1e6 + t.n as f64 * 1e-3) as f32 }
    /// Time per tick in a full match's worth of walls. Prints only: the build box is shared.
    #[test] fn cost() {
        let (mut b, mut ph) = world(); let mut r = math::Rng::new(9); let mut n = 0; while n < 1200 { let c = ivec3(r.range(-90.0, 90.0) as i32, 0, r.range(-90.0, 90.0) as i32); for d in 0..(1 + n % 4) as u8 { n += b.place_as(&Placement { key: SlotKey::wall(c, d), rot: d, valid: true }, Resource::Wood, 1, true, &mut ph).is_some() as u32 } }
        let mut who: Vec<(Vec3, bool)> = (0..100).map(|i| (vec3(r.range(-450.0, 450.0), 1.7, r.range(-450.0, 450.0)), i < 50)).collect(); let mut us = vec![]; let mut gone = 0;
        for _ in 0..60 * 300 { for w in &mut who { w.0.x = (w.0.x + 0.03).min(450.0) } let t = cpu_us(); gone += b.clear_up(who.iter().copied(), &mut ph).len(); us.push(cpu_us() - t) }
        let when = (0..us.len()).max_by(|a, b| us[*a].total_cmp(&us[*b])).unwrap(); us.sort_by(f32::total_cmp); println!("clear_up with {n} pieces and 100 people: average {:.1} us, p99 {:.0} us, longest five {:.0?} us, the longest at tick {when}; {gone} went in five minutes", us.iter().sum::<f32>() / us.len() as f32, us[us.len() * 99 / 100], &us[us.len() - 5..]);
    }
}
