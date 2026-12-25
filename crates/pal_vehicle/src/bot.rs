//! Driving for bots: a map of where a truck can go, a route search that is spread over ticks, and a driver that uses the same keys as a player.
//!
//! ```text
//! once:       let map = DriveMap::build(&sim);  let mut planner = Planner::new();
//! decide:     map.worth_it(from, to, car)            // seconds saved against running, None = do not
//! get in:     walk to the car while `vehicles.may_board(bot, car.id)`, `vehicles.claim_seat(bot, Some(car.id))`, press use
//! every tick: planner.work(&map, 1500);  let out = driver.tick(&sim, car, &map, &mut planner);  inputs[bot] = out.input   (before `Vehicles::before`)
//! ```
//! Only cars. A skiff has no map; `worth_it` says None for it. When to give up the wheel for a fight is the AI's decision, `GetOut` is only for what the car
//! itself says. No clock, no luck: same calls, same path.
use crate::{drive::{lock_at, wheelbase}, tune::GRAVITY, Car};
use pal_core::{math::*, phys::*, *};
use pal_sim::{Sim, DT};
use rayon::prelude::*;
use std::{cmp::Reverse, collections::{BinaryHeap, VecDeque}};

pub const CELL: f32 = 4.0;
const N: i32 = (2.0 * WORLD_HALF / CELL) as i32;
const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
/// Nothing solid nearer than this to the middle of the car: half a truck, some air, and what the 1 m grid rounds off. Nearer than ROOMY = slowly.
const WIDE: f32 = 1.70;
const ROOMY: f32 = 3.0;
/// Things lower than this are driven over; the car is about 2.2 m high.
const LOW: f32 = 0.30;
const HIGH: f32 = 2.2;
/// Speed where it is tight, m/s.
const SLOW: f32 = 9.5;
/// Steepest link, up or down.
const STEEP: f32 = 0.40;
/// Deeper water than this is left alone, metres.
const FORD: f32 = 0.35;
/// Farther from its route than this, metres, a car is astray and goes no faster than that, m/s.
const ASTRAY: f32 = 2.5;
const ASTRAY_SPEED: f32 = 6.0;
/// Metres beside its route from which a car in a narrow place takes that same slow speed: it has cut or missed a bend, and the next tree stands closer than the route knew.
const BESIDE: f32 = 0.6;
/// Backing out of a corner no faster than this, m/s.
const BACKING: f32 = 3.5;
/// Running speed of a bot over land, m/s, detours included.
const RUN: f32 = 5.6;
/// Radius round a place where somebody got stuck, and what each cell in it costs more, in metres of road.
const AVOID: f32 = 7.0;
const DEAR: f32 = 25.0;

/// Two metres side by side are not joined when one lies this much higher.
const JUMP: f32 = 0.8;
/// 32 x 32 m of the map while it is made: room and height of every metre, whether that is a deck, and decks above ground that has room of its own (metre, height, room).
struct Tile { room: Vec<u8>, high: Vec<f32>, deck: Vec<bool>, over: Vec<(usize, f32, u8)> }
pub struct DriveMap { /// one per metre: 0 = no place for a car, 1 = tight, 2 = free
    room: Vec<u8>, /// height of the ground or deck there
    high: Vec<f32>, /// the clearest point of each cell, at the height of the ground or bridge
    at: Vec<Vec3>, /// one bit per direction of DIRS
    links: Vec<u8>, /// tenths per metre: 10 on a road; 0 = no way
    cost: Vec<u8>, /// connected parts; 0 = nowhere
    part: Vec<u16> }
const M: i32 = N * CELL as i32;
fn idx(x: i32, z: i32) -> Option<usize> { (x >= 0 && z >= 0 && x < N && z < N).then(|| (z * N + x) as usize) }
fn cell(p: Vec3) -> (i32, i32) { (((p.x + WORLD_HALF) / CELL).floor().clamp(0.0, N as f32 - 1.0) as i32, ((p.z + WORLD_HALF) / CELL).floor().clamp(0.0, N as f32 - 1.0) as i32) }
/// Something a car drives through, as in `damage::smash`, or another vehicle, which may be gone tomorrow.
fn light(sim: &Sim, o: Owner) -> bool { match o { Owner::Object(i) => sim.world.objects.get(i as usize).and_then(|w| w.harvest).is_some_and(|h| h.hp < crate::damage::LIGHT * 0.5), Owner::Prop(_) => vehicle_of(o).is_some(), _ => false } }
/// How far, seen from above, a car standing at `p` is from this shape. Only what lies between LOW and HIGH above the ground counts.
fn gap(s: &Shape, p: Vec3) -> f32 {
    let mut best = f32::MAX; for up in [0.35, 0.8, 1.25, 1.7, 2.1] { let y = p + Vec3::Y * up;
        let q = match *s { Shape::Box { c, h, rot } => c + rot * (rot.inverse() * (y - c)).clamp(-h, h), Shape::Cyl { c, r, h } => { let d = vec2(y.x - c.x, y.z - c.z).clamp_length_max(r); vec3(c.x + d.x, y.y.clamp(c.y, c.y + h), c.z + d.y) } Shape::Sphere { c, r } => c + (y - c).clamp_length_max(r) };
        if q.y < p.y + LOW || q.y > p.y + HIGH || (q.y - y.y).abs() > 0.3 { continue } best = best.min(vec2(q.x - p.x, q.z - p.z).length()) } best
}

impl DriveMap {
    /// Once per match, after `Sim::new`. Uses all cores for a moment.
    pub fn build(sim: &Sim) -> DriveMap {
        // ---- room for a car on every metre, in tiles of 32 m; and the clearest point of every cell
        const T: i32 = 32; const C: i32 = CELL as i32; let t = M / T; let tiles: Vec<Tile> = (0..t * t).into_par_iter().map(|k| {
            let (tx, tz) = (k % t * T, k / t * T); let o = vec3(tx as f32 + 0.5 - WORLD_HALF, 0.0, tz as f32 + 0.5 - WORLD_HALF); let mut near = vec![]; sim.phys.gather(o + vec3(-4.0, -60.0, -4.0), o + vec3(T as f32 + 4.0, 400.0, T as f32 + 4.0), &mut near); near.retain(|n| n.owner != Owner::Terrain && !light(sim, n.owner));
            let mut p = vec![Vec3::ZERO; (T * T) as usize]; let mut deck = vec![false; p.len()]; let mut room = vec![0u8; p.len()];
            for j in 0..T { for i in 0..T { let q = (j * T + i) as usize; let (x, z) = (o.x + i as f32, o.z + j as f32); let g = sim.phys.ground(x, z); p[q] = vec3(x, g, z); if x.abs().max(z.abs()) < WORLD_HALF - 14.0 && sim.water_level(x, z).is_none_or(|l| l - g <= FORD) && sim.phys.hf.normal(x, z).y > 0.90 { room[q] = 2 } } }
            for n in &near { let (a, b) = ((n.lo - o - ROOMY).ceil().max(Vec3::ZERO), (n.hi - o + ROOMY).floor().min(Vec3::splat(T as f32 - 1.0))); for j in a.z as i32..=b.z as i32 { for i in a.x as i32..=b.x as i32 { let q = (j * T + i) as usize; if room[q] == 0 || n.lo.y > p[q].y + HIGH || n.hi.y < p[q].y + LOW { continue } let d = gap(&n.shape, p[q]); if d < WIDE { room[q] = 0 } else if d < ROOMY { room[q] = room[q].min(1) } } } }
            // no way on the ground (water, a steep bank, or something in it): is there a deck above, at least 2 m wide? Where there is a way on both, `join` decides
            let above = |p: Vec3| -> Option<(f32, u8)> { let Vec3 { x, y: g, z } = p; if x.abs().max(z.abs()) > WORLD_HALF - 14.0 { return None } let top = |dx: f32, dz: f32| sim.phys.raycast(vec3(x + dx, g + 60.0, z + dz), Vec3::NEG_Y, 60.0, |o| light(sim, o)).filter(|h| h.nrm.y > 0.93).map(|h| h.pos.y);
                let y = top(0.0, 0.0)?; if y < g + 0.1 || sim.water_level(x, z).is_some_and(|l| y < l) || ![(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|d| top(d.0, d.1).is_some_and(|t| (t - y).abs() < 0.5)) { return None }
                let at = vec3(x, y, z); let d = near.iter().filter(|n| n.lo.x < x + ROOMY && n.hi.x > x - ROOMY && n.lo.z < z + ROOMY && n.hi.z > z - ROOMY && n.lo.y < y + HIGH && n.hi.y > y + LOW).map(|n| gap(&n.shape, at)).fold(f32::MAX, f32::min); (d >= WIDE).then_some((y, if d < ROOMY { 1 } else { 2 })) };
            let mut roofed = vec![false; p.len()]; for n in &near { let (a, b) = ((n.lo - o).ceil().max(Vec3::ZERO), (n.hi - o).floor().min(Vec3::splat(T as f32 - 1.0))); for j in a.z as i32..=b.z as i32 { for i in a.x as i32..=b.x as i32 { let q = (j * T + i) as usize; if n.hi.y > p[q].y + HIGH { roofed[q] = true } } } }
            let mut over = vec![]; if !near.is_empty() { for q in 0..p.len() { if room[q] == 0 { if let Some((y, r)) = above(p[q]) { p[q].y = y; deck[q] = true; room[q] = r } } else if roofed[q] { if let Some((y, r)) = above(p[q]) { over.push((q, y, r)) } } } }
            Tile { room, high: p.iter().map(|p| p.y).collect(), deck, over } }).collect();
        let n = (N * N) as usize; let mut m = DriveMap { room: vec![0; (M * M) as usize], high: vec![0.0; (M * M) as usize], at: vec![Vec3::ZERO; n], links: vec![0; n], cost: vec![0; n], part: vec![0; n] };
        let mut deck = vec![false; m.room.len()]; let mut over = vec![(f32::NAN, 0u8); m.room.len()];
        for (k, a) in tiles.iter().enumerate() { let (tx, tz) = (k as i32 % t, k as i32 / t); let w = T as usize; for j in 0..T { let g = ((tz * T + j) * M + tx * T) as usize; let b = (j * T) as usize; m.room[g..g + w].copy_from_slice(&a.room[b..b + w]); m.high[g..g + w].copy_from_slice(&a.high[b..b + w]); deck[g..g + w].copy_from_slice(&a.deck[b..b + w]) } for (q, y, r) in &a.over { let q = *q as i32; over[((tz * T + q / T) * M + tx * T + q % T) as usize] = (*y, *r) } }
        m.join(&mut deck, &over);
        // ---- the clearest point of every cell
        let cells: Vec<(Vec3, u8)> = (0..N * N).into_par_iter().map(|k| { let (cx, cz) = (k % N * C, k / N * C); let mid = |i: i32| i as f32 + 0.5 - WORLD_HALF; let mut best = (f32::MAX, vec3(mid(cx) + 1.5, 0.0, mid(cz) + 1.5), 0u8);
            for j in 0..C { for i in 0..C { let q = ((cz + j) * M + cx + i) as usize; if m.room[q] == 0 { continue } let p = vec3(mid(cx + i), m.high[q], mid(cz + j)); let s = if deck[q] { Surface::Concrete } else { sim.surface_at(Owner::Terrain, p) }; let mut c = match s { Surface::Concrete | Surface::Wood | Surface::Brick | Surface::Metal => 10.0, Surface::Dirt => 12.0, Surface::Grass => 15.0, _ => 18.0 }; if m.room[q] == 1 { c *= 1.8 } let v = c + ((i as f32 - 1.5).abs() + (j as f32 - 1.5).abs()) * 0.4; if v < best.0 { best = (v, p, c as u8) } } } (best.1, best.2) }).collect();
        for (i, (p, c)) in cells.into_iter().enumerate() { m.at[i] = p; m.cost[i] = c }
        // ---- links: room all the way between the two points, and not too steep
        let links: Vec<u8> = (0..n as i32).into_par_iter().map(|a| { let (x, z) = (a % N, a / N); let a = a as usize; if m.cost[a] == 0 { return 0 } let mut l = 0u8; for (d, (dx, dz)) in DIRS.iter().enumerate() { let Some(b) = idx(x + dx, z + dz) else { continue }; if m.cost[b] == 0 { continue } let (p, q) = (m.at[a], m.at[b]); if (q.y - p.y).abs() <= STEEP * vec2(q.x - p.x, q.z - p.z).length().max(1.0) && m.room(p, q) > 0 { l |= 1 << d } } l }).collect(); m.links = links;
        // both ways or not at all
        for i in 0..n { for (d, (dx, dz)) in DIRS.iter().enumerate() { if m.links[i] >> d & 1 == 1 { let b = (i as i32 + dz * N + dx) as usize; if m.links[b] >> ((d + 4) % 8) & 1 == 0 { m.links[i] &= !(1 << d) } } } }
        let mut id = 0u16; let mut q = vec![]; for i in 0..n { if m.part[i] != 0 || m.links[i] == 0 { continue } id = id.saturating_add(1); m.part[i] = id; q.push(i); while let Some(a) = q.pop() { for (d, (dx, dz)) in DIRS.iter().enumerate() { if m.links[a] >> d & 1 == 1 { let b = (a as i32 + dz * N + dx) as usize; if m.part[b] == 0 { m.part[b] = id; q.push(b) } } } } } m
    }
    /// Where there is a way both on the ground and on a deck above it, the deck wins if it is part of a road: followed from metre to metre it comes down to the ground at an end. The bank under a bridge must not cut the bridge; a canopy or a roof joins nothing, and the ground beneath it stays.
    fn join(&mut self, deck: &mut [bool], over: &[(f32, u8)]) {
        let next = |k: usize| { let (x, z) = (k as i32 % M, k as i32 / M); [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter_map(move |(i, j)| { let (x, z) = (x + i, z + j); (x >= 0 && z >= 0 && x < M && z < M).then_some((z * M + x) as usize) }) };
        let up = |k: usize, deck: &[bool], high: &[f32]| if deck[k] { high[k] } else { over[k].0 }; let mut seen = vec![false; over.len()]; let mut q = vec![];
        for k in 0..over.len() { let y = up(k, deck, &self.high); if !y.is_nan() && next(k).any(|n| self.room[n] > 0 && !deck[n] && over[n].0.is_nan() && (self.high[n] - y).abs() <= JUMP) { seen[k] = true; q.push(k) } }
        while let Some(k) = q.pop() { let y = up(k, deck, &self.high); if !deck[k] { deck[k] = true; self.high[k] = y; self.room[k] = over[k].1 } for n in next(k) { if !seen[n] && (up(n, deck, &self.high) - y).abs() <= JUMP { seen[n] = true; q.push(n) } } }
    }
    /// 0 = no place for a car, 1 = tight, 2 = free; for tests and debug pictures.
    pub fn room_at(&self, p: Vec3) -> u8 { self.room(p, p) }
    /// Which connected part of the island a car at `p` gets onto, 0 = none. Two places with the same number have a way between them.
    pub fn part_at(&self, p: Vec3) -> u16 { self.enter(p).and_then(|k| self.part.get(k).copied()).unwrap_or(0) }
    /// Share of open ground 5 and 10 m around: low in a thicket or a narrow yard.
    pub fn open(&self, p: Vec3) -> f32 { (0..32).filter(|i| { let a = *i as f32 * std::f32::consts::TAU / 32.0; self.room_at(p + yaw_dir(a) * if i % 2 == 0 { 5.0 } else { 10.0 }) == 2 }).count() as f32 / 32.0 }
    /// The largest connected part, 0 on an island without any way.
    pub fn mainland(&self) -> u16 { let mut n: Vec<u32> = vec![]; for p in &self.part { let p = *p as usize; if p == 0 { continue } if n.len() <= p { n.resize(p + 1, 0) } if let Some(k) = n.get_mut(p) { *k += 1 } } (1..n.len()).rev().max_by_key(|p| n.get(*p).copied().unwrap_or(0)).unwrap_or(0) as u16 }
    /// The least room on the straight line between two points; none where the ground jumps, as from a road to a roof.
    fn room(&self, a: Vec3, b: Vec3) -> u8 { let n = (vec2(b.x - a.x, b.z - a.z).length() / 0.5).ceil().max(1.0) as i32; let mut r = 2; let mut y = f32::NAN; for i in 0..=n { let p = a.lerp(b, i as f32 / n as f32); let (x, z) = ((p.x + WORLD_HALF).floor() as i32, (p.z + WORLD_HALF).floor() as i32); if x < 0 || z < 0 || x >= M || z >= M { return 0 } let k = (z * M + x) as usize; r = r.min(self.room[k]); if (self.high[k] - y).abs() > JUMP { return 0 } y = self.high[k]; if r == 0 { break } } r }
    /// Where a car standing at `p` gets onto the map: the nearest cell with a way on, but rather a farther one than one behind a wall.
    fn enter(&self, p: Vec3) -> Option<usize> { self.near(p, 3, |k| { let q = self.at[k]; let l = vec2(q.x - p.x, q.z - p.z).length(); let n = (l / 0.5).ceil().max(1.0) as i32; Some(q.distance(p) + (1..=n).filter(|i| { let w = p.lerp(q, *i as f32 / n as f32); self.room(w, w) == 0 }).count() as f32 * 2.0) }) }
    /// Where it leaves the map for `p`: near it, on the same level, and rather with a clear way to it.
    fn leave(&self, p: Vec3, part: u16) -> Option<usize> { self.near(p, 5, |k| { let q = self.at[k]; (self.part[k] == part && (q.y - p.y).abs() < 4.0).then(|| q.distance(p) + if self.room(q, p) == 0 { 6.0 } else { 0.0 }) }) }
    fn near(&self, p: Vec3, r: i32, worth: impl Fn(usize) -> Option<f32>) -> Option<usize> { let (x, z) = cell(p); let mut best: Option<(f32, usize)> = None; for j in -r..=r { for i in -r..=r { let Some(k) = idx(x + i, z + j).filter(|k| self.links[*k] != 0) else { continue }; let Some(d) = worth(k) else { continue }; if best.is_none_or(|b| d < b.0) { best = Some((d, k)) } } } best.map(|b| b.1) }
    /// Can one drive from here to within about 20 m of there?
    pub fn reaches(&self, from: Vec3, to: Vec3) -> bool { self.enter(from).is_some_and(|a| self.leave(to, self.part[a]).is_some()) }
    /// Seconds saved by taking this car instead of running, or None when it is not worth it, not possible, or not wise.
    /// Only for an empty car: whoever sits in it may be an opponent, and then nobody gets in. On the way there ask `Vehicles::may_board`, and turn away when it says no.
    pub fn worth_it(&self, from: Vec3, to: Vec3, c: &Car) -> Option<f32> {
        if matches!(c.kind, VehicleKind::Skiff | VehicleKind::Plane) || c.occupied() || c.stage >= 2 || c.fuse.is_some() || c.flipped() || c.flooded { return None } let at = c.body.pos; let flat = |a: Vec3, b: Vec3| vec2(a.x - b.x, a.z - b.z).length();
        let (walk, way) = (flat(from, to) / RUN, flat(at, to)); if way < 90.0 { return None } let cruise = c.spec().top * 0.58; if c.fuel * c.spec().tank < way * 1.4 / cruise + 5.0 { return None }
        let gain = walk - (flat(from, at) / RUN + 3.0 + way * 1.35 / cruise); (gain > 6.0 && self.reaches(at, to)).then_some(gain) }
    /// Straight line that stays in linked cells no dearer than `most`.
    fn straight(&self, a: Vec3, b: Vec3, most: u8, room: u8) -> bool { if self.room(a, b) < room { return false } let n = (a.distance(b) / 1.5).ceil() as i32; let mut last = cell(a); for i in 1..=n { let q = cell(a.lerp(b, i as f32 / n as f32)); if q == last { continue } let d = (q.0 - last.0, q.1 - last.1); let (Some(k), Some(l), Some(dir)) = (idx(last.0, last.1), idx(q.0, q.1), DIRS.iter().position(|x| *x == d)) else { return false }; if self.links[k] >> dir & 1 == 0 || self.cost[l] > most { return false } last = q } true }
}

/// One search at a time, first come first served.
#[derive(Default)]
pub struct Planner { g: Vec<f32>, back: Vec<u8>, mark: Vec<u32>, run: u32, heap: BinaryHeap<Reverse<(u32, u32)>>, queue: VecDeque<(ActorId, Vec3, Vec3)>, now: Option<(ActorId, usize, usize, Vec3)>, done: Vec<(ActorId, Option<Vec<Vec3>>)>, /// calls of `work`, and where cars got stuck lately with the call at which that is forgotten
    calls: u32, bad: Vec<(Vec3, u32)>, /// cells looked at since the start
    pub looked: u64 }
impl Planner {
    pub fn new() -> Planner { let n = (N * N) as usize; Planner { g: vec![0.0; n], back: vec![0; n], mark: vec![0; n], ..Default::default() } }
    fn ask(&mut self, who: ActorId, from: Vec3, to: Vec3) { self.forget(who); self.queue.push_back((who, from, to)) }
    /// Drop everything this bot asked for, e.g. when it leaves the car or is eliminated.
    pub fn forget(&mut self, who: ActorId) { self.queue.retain(|q| q.0 != who); self.done.retain(|d| d.0 != who); if self.now.is_some_and(|n| n.0 == who) { self.now = None } }
    pub fn busy(&self, who: ActorId) -> bool { self.queue.iter().any(|q| q.0 == who) || self.done.iter().any(|d| d.0 == who) || self.now.is_some_and(|n| n.0 == who) }
    /// Somebody got stuck here: for 25 s (at one `work` a tick) all routes rather go round it, the more so the more often it happens.
    pub fn penalise(&mut self, at: Vec3) { if self.bad.len() >= 12 { self.bad.remove(0); } self.bad.push((at, self.calls + 1500)) }
    /// Look at no more than `budget` cells.
    pub fn work(&mut self, m: &DriveMap, budget: u32) {
        self.calls += 1; let now = self.calls; self.bad.retain(|b| b.1 > now); let mut left = budget; while left > 0 {
            if self.now.is_none() { let Some((who, from, to)) = self.queue.pop_front() else { return }; let ends = m.enter(from).and_then(|a| Some((a, m.leave(to, m.part[a])?))); let Some((a, b)) = ends else { self.done.push((who, None)); continue };
                self.run += 1; self.heap.clear(); self.g[a] = 0.0; self.mark[a] = self.run; self.back[a] = 8; self.heap.push(Reverse((0, a as u32))); self.now = Some((who, a, b, to)) }
            let Some((who, a, b, to)) = self.now else { return }; let goal = m.at[b];
            while left > 0 { let Some(Reverse((_, k))) = self.heap.pop() else { self.done.push((who, None)); self.now = None; break }; left -= 1; self.looked += 1; let k = k as usize;
                if k == b { let mut p = vec![goal]; if to.distance(goal) > 2.0 && m.room(goal, to) > 0 { p.insert(0, to) } let mut c = b; while c != a { let d = DIRS[self.back[c] as usize & 7]; c = (c as i32 - d.1 * N - d.0) as usize; p.push(m.at[c]) } p.reverse(); self.done.push((who, Some(smooth(m, p, &self.bad)))); self.now = None; break }
                let gk = self.g[k]; for (d, (dx, dz)) in DIRS.iter().enumerate() { if m.links[k] >> d & 1 == 0 { continue } let q = (k as i32 + dz * N + dx) as usize; let step = m.at[k].distance(m.at[q]) * 0.05 * (m.cost[k] as f32 + m.cost[q] as f32) + if self.back[k] < 8 && self.back[k] as usize != d { 0.8 } else { 0.0 } + if self.bad.is_empty() { 0.0 } else { DEAR * bad(&self.bad, m.at[q]) as f32 }; let g = gk + step;
                    if self.mark[q] != self.run || g < self.g[q] - 1e-3 { self.mark[q] = self.run; self.g[q] = g; self.back[q] = d as u8; let f = g + m.at[q].distance(goal) * 1.15; self.heap.push(Reverse(((f * 64.0) as u32, q as u32))) } } } }
    }
    fn take(&mut self, who: ActorId) -> Option<Option<Vec<Vec3>>> { let i = self.done.iter().position(|d| d.0 == who)?; Some(self.done.swap_remove(i).1) }
}
/// How many of the bad places are near this point.
fn bad(b: &[(Vec3, u32)], p: Vec3) -> usize { b.iter().filter(|b| b.0.distance_squared(p) < AVOID * AVOID).count() }
/// Leave out points that a straight line does as well, then round the corners where there is plenty of room: on a bridge or between walls the car keeps to the middle. Every stretch of the result has been tested.
fn smooth(m: &DriveMap, p: Vec<Vec3>, b: &[(Vec3, u32)]) -> Vec<Vec3> {
    if p.len() < 3 { return p } let mut o = vec![p[0]]; let mut i = 0; while i + 1 < p.len() { let mut j = i + 1; let mut most = 0u8; let mut room = 2u8; for k in i + 1..(i + 14).min(p.len()) { let (x, z) = cell(p[k]); most = most.max(idx(x, z).map_or(0, |c| m.cost[c])); room = room.min(m.room(p[k - 1], p[k])).max(1); if m.straight(p[i], p[k], most, room) && (b.is_empty() || { let n = (p[i].distance(p[k]) / 2.0).ceil().max(1.0); let most = p[i..=k].iter().map(|q| bad(b, *q)).max().unwrap_or(0); (0..=n as i32).all(|t| bad(b, p[i].lerp(p[k], t as f32 / n)) <= most) }) { j = k } } o.push(p[j]); i = j }
    for r in [7.0f32, 2.5] { let mut q = vec![o[0]]; for i in 1..o.len() - 1 { let (a, b, c) = (o[i - 1], o[i], o[i + 1]); let mut cut = r; loop { if cut < 0.6 { q.push(b); break } let (u, v) = (b.lerp(a, (cut / a.distance(b).max(0.1)).min(0.45)), b.lerp(c, (cut / b.distance(c).max(0.1)).min(0.45))); if m.room(u, v) > 1 { q.push(u); q.push(v); break } cut *= 0.5 } } q.push(o[o.len() - 1]); o = q }
    // short stretches, so that each knows its own speed
    let mut q = vec![o[0]]; for w in o.windows(2) { let n = (w[0].distance(w[1]) / 6.0).ceil().max(1.0) as i32; for i in 1..=n { q.push(w[0].lerp(w[1], i as f32 / n as f32)) } } q
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why { Stuck, OnItsSide, Fire, Dry, Flooded, NoWay }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DriveState { /// waiting for a route or on the way
    Driving, /// standing at the goal: press use
    Arrived, /// leave the car and do not take it again
    GetOut(Why) }
#[derive(Clone, Copy, Debug)]
pub struct DriveOut { pub input: InputFrame, pub state: DriveState }

/// One bot at the wheel.
#[derive(Clone, Debug)]
pub struct Driver { pub who: ActorId, goal: Vec3, /// how near is near enough
    close: f32, path: Vec<Vec3>, /// metres left from each point
    rest: Vec<f32>, at: usize, /// the goal is new: whatever is being searched is of no use
    fresh: bool, /// `path` leads to `goal`
    mine: bool, asked: bool, /// seconds until it may ask again
    again: f32, slow: f32, back: f32, ahead: f32, turn: f32, tries: u8, wait: f32, /// seconds on its side
    lying: f32, best: f32, /// how far it keeps to the left of its route to get past something, how long still, and how far off that was a tick ago
    aside: f32, hold: f32, gap: f32, /// how fast that comes nearer, m/s
    closing: f32, /// share of the sensible speed, 0.5 .. 1: skill
    pub nerve: f32 }
impl Driver {
    pub fn new(who: ActorId, nerve: f32) -> Driver { Driver { who, goal: Vec3::ZERO, close: 9.0, path: vec![], rest: vec![], at: 0, fresh: true, mine: false, asked: false, again: 0.0, slow: 0.0, back: 0.0, ahead: 0.0, turn: 0.0, tries: 0, wait: 0.0, lying: 0.0, best: f32::MAX, aside: 0.0, hold: 0.0, gap: f32::MAX, closing: 0.0, nerve: nerve.clamp(0.5, 1.0) } }
    /// Drive there and stop within `close` metres, or as near as a car gets (stuck less than 18 m away also counts as `Arrived`): a goal in a house is reached at its door (`DriveMap::reaches` allows 20 m). A new goal while driving keeps the old road until the new one is found.
    pub fn go(&mut self, goal: Vec3, close: f32) { if goal.distance(self.goal) < 4.0 && (self.fresh || self.asked || !self.path.is_empty()) { return } self.goal = goal; self.close = close.max(6.0); self.fresh = true; self.mine = false; self.tries = 0; self.best = f32::MAX; self.wait = 0.0 }
    pub fn path(&self) -> &[Vec3] { &self.path }
    pub fn tick(&mut self, sim: &Sim, c: &Car, m: &DriveMap, pl: &mut Planner) -> DriveOut {
        let b = &c.body; let pos = b.origin(); let v = c.speed(); let sp = c.spec(); let yaw = b.yaw(); let mut k = InputFrame { yaw, ..Default::default() }; let stop = |mut k: InputFrame, state| { k.mv = vec2(0.0, if v > 1.0 { -1.0 } else if v < -1.0 { 1.0 } else { 0.0 }); DriveOut { input: k, state } };
        if c.fuse.is_some() || c.stage >= 3 { return stop(k, DriveState::GetOut(Why::Fire)) } if c.flooded { return stop(k, DriveState::GetOut(Why::Flooded)) } if c.fuel <= 0.0 { return stop(k, DriveState::GetOut(Why::Dry)) }
        if !c.flipped() { self.lying = 0.0 } else { self.lying += DT; k.jump = true; return stop(k, if self.lying > 6.0 { DriveState::GetOut(Why::OnItsSide) } else { DriveState::Driving }) }
        if self.fresh { pl.ask(self.who, pos, self.goal); self.fresh = false; self.asked = true; self.again = 1.0 }
        if let Some(r) = pl.take(self.who) { match r { Some(p) => { let mut l = 0.0; self.rest = vec![0.0; p.len()]; for i in (0..p.len().saturating_sub(1)).rev() { l += p[i].distance(p[i + 1]); self.rest[i] = l } self.best = l; self.path = p; self.at = 0; self.mine = true } None => if !self.mine { return stop(k, DriveState::GetOut(Why::NoWay)) } } }
        // a second look at the road: never while one is under way, or it would never end
        self.again -= DT; if !self.asked && self.again <= 0.0 && !pl.busy(self.who) { pl.ask(self.who, pos, self.goal); self.asked = true; self.again = 1.0 }
        let left = vec2(self.goal.x - pos.x, self.goal.z - pos.z).length(); let end = if self.mine { self.path.last().map_or(f32::MAX, |e| vec2(e.x - pos.x, e.z - pos.z).length()) } else { f32::MAX }; if left < self.close || end < 3.5 { return stop(k, if v.abs() < 1.5 { DriveState::Arrived } else { DriveState::Driving }) }
        if self.path.len() < 2 { return stop(k, DriveState::Driving) }
        // ---- where on the way: the nearest stretch from here on
        let flat = |p: Vec3| vec2(p.x, p.z); let q = flat(pos); let mut near = (f32::MAX, self.at, 0.0); for i in self.at..(self.at + 14).min(self.path.len() - 1) { let (a, e) = (flat(self.path[i]), flat(self.path[i + 1])); let d = e - a; let t = ((q - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0); let r = q.distance(a + d * t); if r < near.0 { near = (r, i, t) } } self.at = near.1;
        if near.0 > 10.0 { self.asked = false } // far off: ask again, keep going meanwhile
        // ---- aim ahead on it, and look how fast its bends allow
        let high = lerp(self.path[near.1].y, self.path[near.1 + 1].y, near.2); let ahead = 3.5 + v.max(0.0) * 0.38; let mut p = flat(self.path[near.1]).lerp(flat(self.path[near.1 + 1]), near.2); let mut aim = p; let mut gone = 0.0; let mut dir = Vec2::ZERO; let hold = sp.grip * GRAVITY * 0.46 * self.nerve; let brake = sp.brake * 0.42; let mut most = sp.top * self.nerve; let far = 14.0 + v * v / (2.0 * brake); let mut aimed = false; let mut rise = b.fwd().y;
        // how fast here, to be at `then` m/s after `gone` metres that lead down to height `y`: downhill the brakes also carry the car
        let slowing = |then: f32, gone: f32, y: f32| (then * then + 2.0 * (brake * gone - GRAVITY * (high - y)).max(0.0)).sqrt();
        for i in near.1 + 1..self.path.len() { let e = flat(self.path[i]); let d = e - p; let l = d.length(); if l < 0.05 { continue } let n = d / l; if m.room(self.path[i - 1], self.path[i]) < 2 { most = most.min(slowing(SLOW, gone, self.path[i - 1].y)) } if !aimed && gone + l >= ahead { aim = p + n * (ahead - gone); aimed = true; if near.0 < 3.0 { rise = ((self.path[i].y - high) / (gone + l)).clamp(-0.6, 0.6) } } if dir != Vec2::ZERO { let a = dir.angle_to(n).abs(); if a > 0.02 { let r = (l * 0.5 + 2.5) / a; let bend = (hold * r).sqrt().max(4.5); most = most.min(slowing(bend, gone, self.path[i - 1].y)) } } dir = n; gone += l; p = e; if gone > far { break } }
        if !aimed { aim = p } if gone < far { most = most.min((2.0 * brake * (gone - self.close * 0.5).max(0.0)).sqrt().max(3.0)) }
        let left_of = yaw_dir(yaw + std::f32::consts::FRAC_PI_2); let to = vec3(aim.x - pos.x, 0.0, aim.y - pos.z) + left_of * self.aside; let mut off = wrap_angle(dir_to_yaw_pitch(to.normalize_or(b.fwd())).0 - yaw);
        // ---- what the map does not know: builds and other cars. Walls and trees are left to the route: seen from a bend they would push the car off it
        // along the slope of the road, not of the car: it dives when it brakes and would look under what stands there
        let me = c.owner(); let eye = b.at(vec3(0.0, sp.com.y + 0.25, -sp.size.z * 0.5 + 0.2)); let reach = 5.0 + v.max(0.0) * 0.9; let look = |a: f32, r: f32, across: &[f32], eye: Vec3| { let d = yaw_dir(yaw + a); let d = vec3(d.x, if a.abs() < 1.6 { rise } else { b.fwd().y }, d.z).normalize(); across.iter().map(|s| sim.phys.raycast(eye + b.rot * vec3(sp.size.x * s, 0.0, 0.0), d, r, |o| o == me || matches!(o, Owner::Object(_) | Owner::Terrain)).filter(|h| h.nrm.y < 0.7).map_or(r, |h| h.t)).fold(r, f32::min) }; let free = |a: f32, r: f32| look(a, r, &[-0.36, 0.36], eye);
        // it looks as far as it needs to stop. How fast the gap shrinks tells what that is: something standing, somebody in front, or somebody coming the other way
        let sight = reach.max(v * v / (2.0 * brake) + 12.0).min(75.0); let a = off.clamp(-0.5, 0.5) * 0.5; let fwd = look(a, sight, &[-0.62, -0.3, 0.0, 0.3, 0.62], b.at(vec3(0.0, 0.7, -sp.size.z * 0.5 + 0.2))); let was = std::mem::replace(&mut self.gap, if fwd < sight { fwd } else { f32::MAX }); self.hold -= DT;
        if fwd < sight { let c = (was - fwd) / DT; let new = was > sight || c.abs() > 90.0; if new { self.closing = f32::NAN } else if self.closing.is_nan() { self.closing = c } else { self.closing = damp(self.closing, c, 20.0, DT) } let goes = if new { 0.0 } else { v - self.closing };
            // both keep to the right of each other; past anything else on the side with more room
            if goes < -3.0 && self.aside > 0.0 && self.aside < 1.5 { self.aside = -0.1 }
            if goes < 3.0 && v > 3.0 && !new { if self.hold <= 0.0 || self.aside == 0.0 { let b = (4.5 / fwd.max(4.5)).atan(); let (l, r) = (free(a + b, sight), free(a - b, sight)); let mut side = if goes < -3.0 || r > l + 0.5 { -1.0 } else if l > r + 0.5 || off >= 0.0 { 1.0 } else { -1.0 }; let shut = |s: f32| m.room_at(pos + yaw_dir(yaw) * (fwd * 0.6).min(12.0) + left_of * (3.0 * s)) == 0; if shut(side) && !shut(-side) { side = -side } self.aside = side * self.aside.abs().max(0.1) }
                let s = self.aside.signum(); self.aside = (self.aside + s * 8.0 * DT).clamp(-5.0, 5.0); self.hold = fwd / self.closing.max(3.0) + 0.5 }
            let run = if goes < -3.0 { fwd * v / (v - goes) } else { fwd }; let u = goes.max(0.0); most = most.min((u * u + 2.0 * brake * (run - 2.0 - u * 0.4).max(0.0)).sqrt().max(3.5));
            if fwd < reach && goes < 3.0 { let s = if self.aside != 0.0 { self.aside.signum() } else { let (l, r) = (free(0.45, reach), free(-0.45, reach)); if l > r + 0.5 { 1.0 } else if r > l + 0.5 { -1.0 } else if off >= 0.0 { 1.0 } else { -1.0 } }; off += s * (1.0 - fwd / reach) * 0.7 } }
        else if self.hold <= 0.0 { self.aside -= self.aside.clamp(-4.0 * DT, 4.0 * DT) }
        // ---- deep water: the route keeps clear of it, but turning round beside a shore does not. Decks lie well above the level
        let deep = |p: Vec3| sim.water_level(p.x, p.z).is_some_and(|l| l - sim.phys.ground(p.x, p.z) > FORD && p.y < l + 1.5); let nose = sp.size.z * 0.5; let dry = !deep(pos); let down = -b.fwd().y * GRAVITY * v.signum();
        if dry { let brake = (brake - down).max(2.0); let run = if v > 0.0 { v * v / (2.0 * brake) } else { 0.0 }; let mut d = nose + 0.5; while d < nose + 2.0 + run { if deep(pos + b.fwd() * d) { most = most.min((2.0 * brake * (d - nose - 1.0).max(0.0)).sqrt()); break } d += 1.0 } }
        // ---- away from the route, as when it turns round: slowly, and never faster than it can stop before the next tree, wall or bank on the map
        if near.0 > BESIDE && m.room_at(pos) == 1 { most = most.min(ASTRAY_SPEED) }
        if near.0 > ASTRAY { most = most.min(if m.room_at(pos) > 0 { ASTRAY_SPEED } else { ASTRAY_SPEED * 0.6 }); let shut = |d: f32| m.room_at(pos + b.fwd() * (nose + d)) == 0; let run = v.max(0.0).powi(2) / (2.0 * brake); let mut d = 0.0; while m.room_at(pos) > 0 && d < 1.0 + run { if shut(d) && shut(d + 1.0) { most = most.min((2.0 * brake * d).sqrt()); break } d += 1.0 } }
        // ---- stuck: back out with the wheel the other way, a few times, then give up
        if self.back > 0.0 { self.back -= DT; if dry && deep(pos - b.fwd() * (nose + 1.0 + v * v / (2.0 * brake))) { k.mv.y = if v < -0.5 { 1.0 } else { 0.0 }; if v > -0.5 { self.back = 0.0; self.slow = 0.0; self.ahead = 1.8; self.asked = false } return DriveOut { input: k, state: DriveState::Driving } } let clear = free(std::f32::consts::PI, sp.size.z + 1.5) > sp.size.z; let tail = pos - b.fwd() * (nose + 1.5); let edge = pos.y - sim.phys.ground(tail.x, tail.z).max(tail.y - 2.0) > 0.7 * (nose + 1.5);
            k.mv = vec2(self.turn, if v < -BACKING || edge && v < -0.5 { 1.0 } else if edge { 0.0 } else if clear || self.back > 0.9 { -1.0 } else { 0.0 }); if self.back <= 0.0 { self.slow = 0.0; self.ahead = 1.8; self.asked = false; } return DriveOut { input: k, state: DriveState::Driving } }
        if v.abs() < 1.0 { self.slow += DT } else { self.slow = (self.slow - DT * 2.0).max(0.0) } self.ahead -= DT; let turned = off.abs() > 1.9 && v < 4.0 && self.ahead <= 0.0;
        let rest = self.rest.get(self.at).copied().unwrap_or(left); if rest < self.best - 12.0 { self.best = rest; self.tries = 0; self.wait = 0.0 } else { self.wait += DT } if self.tries > 8 || self.wait > 45.0 { return stop(k, DriveState::GetOut(Why::Stuck)) }
        // stuck at the goal's door (a pallet, a bench): the last steps are quicker on foot
        if self.slow > 0.9 && self.mine && rest < 16.0 && left < 18.0 && (self.goal.y - pos.y).abs() < 4.0 { self.close = left + 2.0; return stop(k, DriveState::Arrived) }
        if self.slow > 0.9 || turned && self.slow > 0.15 { if !turned { pl.penalise(pos + to.normalize_or(b.fwd()) * (sp.size.z * 0.5 + 1.5)) } self.tries += 1; self.back = 1.5 + 0.4 * (self.tries % 3) as f32; self.turn = [1.0, 0.0, -1.0][(self.tries as usize + 2) % 3] * if off > 0.0 { 1.0 } else { -1.0 }; self.slow = 0.0 }
        // ---- keys: + steer = left, + mv.x = right
        let l = to.length().max(3.0); let want = (2.0 * wheelbase(sp) * off.clamp(-1.5, 1.5).sin() / l).atan(); k.mv.x = (-want / lock_at(sp, v)).clamp(-1.0, 1.0); if off.abs() > 0.9 { most = most.min(6.5) }
        let e = most - v; k.mv.y = if e > 0.0 { (e * 0.6 + 0.12).min(1.0) } else if e < -1.2 || down > 1.0 { (e * 0.22 - down.max(0.0) / sp.brake).max(-1.0) } else { 0.0 }; if v < 0.5 && k.mv.y < 0.0 { k.mv.y = 0.0 } DriveOut { input: k, state: DriveState::Driving }
    }
}
