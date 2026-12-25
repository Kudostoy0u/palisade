//! Bot navigation: a multi-storey walkability grid plus a time-sliced path service.
//!
//! * Columns of 0.5 m, grouped 4x4 into 2 m blocks. A block without colliders keeps only a 16-bit "bad column" mask (steep / deep water) and reads its
//!   height straight from the heightfield; a block near colliders becomes `Dense`: up to 16 stacked surfaces per column with a clearance flag.
//! * `Fine` search: A* over (column, surface) in a 96 m window. `Coarse`: A* over 8 m cells whose links were verified on the fine grid at build time.
//!   The two run side by side, each with its own FIFO queue, so a cross-island search never holds up a bot that wants to get through a door.
//! * Nothing here iterates a hash map, so results depend only on the order of calls.
use glam::*;
use crate::nearby::Nearby;
use pal_core::{phys::*, WaterBody, WORLD_HALF};
use rayon::prelude::*;
use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, VecDeque}};

mod stalks;
use stalks::STALKS;

/// Column size, columns per side, blocks per side, coarse cells per side.
const COL: f32 = 0.5;
const N: i32 = 4096;
const B: i32 = N / 4;
const C: i32 = B / 4;
const LAYERS: usize = 16;
const DENSE: u32 = 1 << 31;

/// A jump clears this much; a walk steps up / down this much per column (dense, open terrain).
const JUMP: f32 = 1.30;
const STEP: f32 = 0.6;
/// Taller than this it must be a slope rather than a ledge (step-up is 0.5; stored heights are rounded to 1/16 m).
const LEDGE: f32 = 0.46;
const STEP_OPEN: f32 = 0.65;
const MAX_DROP: f32 = 4.2;
/// Clearance radii: columns closer than R_BODY to a collider are blocked (deliberately under the 0.38 m character so that every 1.3 m door keeps a lane at
/// any rotation), closer than R_TIGHT cost extra, and straight-line shortcuts are tested exactly with R_LINE.
const R_BODY: f32 = 0.28;
const R_TIGHT: f32 = 0.62;
const R_LINE: f32 = 0.34;
const DEEP: f32 = 0.8;
/// Cost per metre climbed or descended; also used by the heuristic so searches lean towards ramps when the goal is on another floor.
const CLIMB: f32 = 0.8;
/// What a metre of height beyond the next floor really costs on top: the way round to every flight of stairs. Without it a search for a high roof floods
/// the whole street before it tries the second floor.
const STOREY: f32 = 4.0;

const FREE: u8 = 0;
/// passable but close to something
const TIGHT: u8 = 1;
/// blocked at body height, clear above jump height
const HOP: u8 = 2;
/// blocked by a collider
const WALL: u8 = 3;
/// steep or deep water
const BAD: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavPt { pub p: Vec3, /// jump needed to get here from the previous point
    pub hop: bool }

/// Surfaces ascending, each `(y + 64) * 16 << 3 | flag`.
#[derive(Clone, Copy)]
struct Dense { n: [u8; 16], s: [[u16; LAYERS]; 16] }
fn enc(y: f32, flag: u8) -> u16 { (((y + 64.0) * 16.0).round().clamp(0.0, 8191.0) as u16) << 3 | flag as u16 }
fn dec(s: u16) -> (f32, u8) { ((s >> 3) as f32 / 16.0 - 64.0, (s & 7) as u8) }

#[derive(Clone, Copy, Debug)]
struct Hit { y: f32, flag: u8, layer: u8, open: bool }
impl Hit { fn stand(&self) -> bool { self.flag <= TIGHT } }

/// Coarse cell: representative standing point and links E, S, SE, SW in 1/16 m of cost (0 = none), first to the lower level of the neighbour, then to its
/// upper one. There are CC cells for the lowest place to stand in each square, then CC for a deck, roof or crest above it (`ok` only where there is one).
#[derive(Clone, Copy)]
struct Cell { p: Vec3, ok: bool, w: f32, link: [u16; 8], /// lower cell: the way between its two levels inside the square
    stair: u16, comp: u32 }
const CC: i32 = C * C;

pub struct NavGrid { doors: Vec<bool>, code: Vec<u32>, pool: Vec<Dense>, free: Vec<u32>, /// per block: 0 = sea only, else lake index + 1
    lake: Vec<u8>, level: Vec<f32>, queue: VecDeque<u32>, queued: Vec<bool>, scratch: (Nearby, Vec<Contact>), cells: Vec<Cell>, comp_size: Vec<u32>, /// one bit per block: a crop taller than a person; empty = there is none
    stalks: Vec<u64> }

/// Column centre / containing column.
fn cen(i: i32) -> f32 { (i as f32 + 0.5) * COL - WORLD_HALF }
fn col(x: f32) -> i32 { ((x + WORLD_HALF) / COL).floor() as i32 }
/// `hf.height` at a column centre (same formula; local so that it inlines into the search loop).
#[inline(always)] fn ground(hf: &HeightField, ix: i32, iz: i32) -> f32 {
    let s = 1.0 / hf.spacing; let (px, pz) = ((cen(ix) - hf.origin.x) * s, (cen(iz) - hf.origin.y) * s); let m = hf.n as i32 - 1; let (i, j) = (px.floor() as i32, pz.floor() as i32); if i < 0 || j < 0 || i >= m || j >= m { return hf.height(cen(ix), cen(iz)) }
    let (qx, qz) = (px - i as f32, pz - j as f32); let k = (j * hf.n as i32 + i) as usize; let r = &hf.h[k..k + hf.n + 2]; let (a, b, c, d) = (r[0], r[1], r[hf.n], r[hf.n + 1]); if qx > qz { a + (b - a) * qx + (d - b) * qz } else { a + (d - c) * qx + (c - a) * qz }
}
fn at(ix: i32, iz: i32, y: f32) -> Vec3 { vec3(cen(ix), y, cen(iz)) }
fn sane(p: Vec3) -> Vec3 { let m = WORLD_HALF - 0.01; let p = if p.is_nan() { Vec3::ZERO } else { p }; p.clamp(vec3(-m, -60.0, -m), vec3(m, 1000.0, m)) }
fn flat(a: Vec3, b: Vec3) -> f32 { vec2(a.x - b.x, a.z - b.z).length() }
/// Length of the part of a-b that passes within 1.3 m of `c` (in plan).
fn near_len(a: Vec3, b: Vec3, c: Vec3) -> f32 { let (a, b, c) = (a.xz(), b.xz(), c.xz()); let l = (b - a).length(); if l < 1e-3 { return 0.0 } let d = (b - a) / l; let t = (c - a).dot(d); let q = 1.69 - (c - a - d * t).length_squared(); if q <= 0.0 { return 0.0 } let q = q.sqrt(); ((t + q).min(l) - (t - q).max(0.0)).max(0.0) }
fn octile(dx: i32, dz: i32) -> f32 { let (a, b) = (dx.abs() as f32, dz.abs() as f32); a.max(b) + 0.41421 * a.min(b) }

/// Body-sized capsule with feet at `p` touches nothing above step height.
/// Door leaves are no obstacle: whoever walks at one opens it.
#[inline] fn door(dr: &[bool], o: Owner) -> bool { matches!(o, Owner::Object(i) if dr.get(i as usize).copied().unwrap_or(false)) }
fn clear(phys: &PhysWorld, dr: &[bool], p: Vec3, r: f32) -> bool { let mut c = Vec::new(); phys.capsule_contacts(p + Vec3::Y * 0.8, p + Vec3::Y * 1.57, r, &mut c, |o| door(dr, o)); c.is_empty() }

/// Height change between two neighbouring columns can be walked: small, or a real slope (its midpoint lies halfway up, which is not so for a ledge).
#[inline] fn walk_step(phys: &PhysWorld, dr: &[bool], a: Vec3, b: Vec3, open: bool) -> bool {
    let dh = (a.y - b.y).abs(); let k = if a.x != b.x && a.z != b.z { 1.41 } else { 1.0 }; if open { return dh <= STEP_OPEN * k } if dh <= LEDGE { return true } if dh > STEP * k { return false }
    let m = (a + b) * 0.5; let top = a.y.max(b.y) + 0.6; phys.raycast(vec3(m.x, top, m.z), -Vec3::Y, 2.0, |o| door(dr, o)).is_some_and(|h| (h.pos.y - m.y).abs() < 0.25 * dh)
}
fn steep(hf: &HeightField, x: f32, z: f32) -> bool { pal_move::steep_terrain(hf, x, z) }

/// The top of a wall, fence or beam: open drops 0.6 m to both sides of it. One hops over that, nobody walks along it. A wall at one side is no drop.
fn narrow(hf: &HeightField, near: &Nearby, p: Vec3) -> bool {
    let gone = |x: f32, z: f32| near.free(hf, p + vec3(x, 0.5, z), -Vec3::Y, 1.1) && near.free(hf, p + Vec3::Y * 0.9, vec3(x, 0.0, z) / 0.6, 0.62); gone(0.6, 0.0) && gone(-0.6, 0.0) || gone(0.0, 0.6) && gone(0.0, -0.6)
}
/// Rasterise one block: Ok(mask of bad columns) for open terrain, Err(dense) near colliders.
fn raster(phys: &PhysWorld, dr: &[bool], bx: i32, bz: i32, level: f32, (near, con): &mut (Nearby, Vec<Contact>)) -> Result<u32, Dense> {
    let (x0, z0) = (bx as f32 * 2.0 - WORLD_HALF, bz as f32 * 2.0 - WORLD_HALF);
    let (lo, hi) = (vec2(x0, z0) - R_TIGHT, vec2(x0, z0) + 2.0 + R_TIGHT);
    let hf = &phys.hf; near.collect(phys, vec3(lo.x - 0.6, -200.0, lo.y - 0.6), vec3(hi.x + 0.6, 900.0, hi.y + 0.6));
    if !near.any_in(vec3(lo.x, -200.0, lo.y), vec3(hi.x, 900.0, hi.y)) {
        let mut m = 0; for k in 0..16 { let (x, z) = (cen(bx * 4 + (k & 3)), cen(bz * 4 + (k >> 2))); if level - hf.height(x, z) > DEEP || steep(hf, x, z) { m |= 1 << k } } return Ok(m)
    }
    let g = hf.height(x0 + 1.0, z0 + 1.0);
    let top = if near.any_in(vec3(lo.x, g + 38.0, lo.y), vec3(hi.x, 900.0, hi.y)) { g + 400.0 } else { g + 40.0 }; near.drop_owners(|o| door(dr, o));
    let mut d = Dense { n: [0; 16], s: [[0; LAYERS]; 16] };
    for k in 0..16usize {
        let (x, z) = (cen(bx * 4 + (k & 3) as i32), cen(bz * 4 + (k >> 2) as i32)); let g = hf.height(x, z);
        // collider surfaces from the top down (rays that start inside a shape ignore it, so 2 cm below each hit is enough), then the terrain
        let mut s = [(0.0f32, false); 32]; let mut n = 0; let mut y = top.max(g + 1.0);
        while n < 31 { let Some((hit, nrm)) = near.below(vec3(x, y, z), y - g - 0.02) else { break }; s[n] = (hit, nrm.y < 0.65); n += 1; y = hit - 0.02; if y - g < 0.03 { break } }
        s[n] = (g, steep(hf, x, z)); n += 1;
        let mut f = [(0.0f32, 0u8); 32]; for (l, &(y, st)) in s[..n].iter().rev().enumerate() {
            let p = vec3(x, y, z);
            let flag = if st || level - y > DEEP { BAD } else {
                near.capsule(p + Vec3::Y * 0.8, p + Vec3::Y * 1.57, R_TIGHT, con);
                // near contacts from below are just the slope we stand on
                let tight = con.iter().filter(|c| c.nrm.y < 0.6).map(|c| R_TIGHT - c.depth).fold(9.0, f32::min); let any = con.iter().map(|c| R_TIGHT - c.depth).fold(9.0, f32::min);
                if any >= R_BODY { if l > 0 && narrow(hf, near, p) { HOP } else if tight < R_TIGHT { TIGHT } else { FREE } } else {
                    near.capsule(p + Vec3::Y * (JUMP + R_BODY), p + Vec3::Y * 2.6, R_BODY, con); if con.is_empty() { HOP } else { WALL } }
            };
            f[l] = (y, flag);
        }
        // more surfaces than fit (decks, shelves, beams): give up those nobody can stand on first, then the highest
        for drop in [WALL, BAD, HOP] { let mut l = n; while n > LAYERS && l > 0 { l -= 1; if f[l].1 == drop { f.copy_within(l + 1..n, l); n -= 1 } } }
        for (l, &(y, flag)) in f[..n].iter().take(LAYERS).enumerate() { d.s[k][l] = enc(y, flag); d.n[k] = l as u8 + 1 }
    }
    Err(d)
}

impl NavGrid {
    pub fn build(phys: &PhysWorld, water: &[WaterBody]) -> Self { Self::build_with_doors(phys, water, vec![]) }
    /// `doors[i]`: object i is a door leaf, passable for planning.
    pub fn build_with_doors(phys: &PhysWorld, water: &[WaterBody], doors: Vec<bool>) -> Self {
        let mut level = vec![0.0]; let mut lake = vec![0u8; (B * B) as usize];
        for w in water.iter().filter(|w| w.level > 0.0).take(255) {
            let r = |v: f32| (((v + WORLD_HALF) / 2.0).floor() as i32).clamp(0, B - 1); let i = level.len() as u8; level.push(w.level);
            for z in r(w.center.y - w.half.y)..=r(w.center.y + w.half.y) { for x in r(w.center.x - w.half.x)..=r(w.center.x + w.half.x) { let l = &mut lake[(z * B + x) as usize]; if level[*l as usize] < w.level { *l = i } } }
        }
        let rows: Vec<(Vec<u32>, Vec<Dense>)> = (0..B).into_par_iter().map(|bz| { let mut con = Default::default(); let mut pool = vec![];
            let codes = (0..B).map(|bx| match raster(phys, &doors, bx, bz, level[lake[(bz * B + bx) as usize] as usize], &mut con) { Ok(m) => m, Err(d) => { pool.push(d); DENSE | (pool.len() as u32 - 1) } }).collect(); (codes, pool) }).collect();
        let mut code = Vec::with_capacity((B * B) as usize); let mut pool = Vec::with_capacity(rows.iter().map(|r| r.1.len()).sum::<usize>() + 12000); // room for a whole match of building: growing would copy 30 MB in one tick
        for (c, p) in rows { let base = pool.len() as u32; code.extend(c.iter().map(|&c| if c & DENSE != 0 { c + base } else { c })); pool.extend(p) }
        let mut nav = NavGrid { doors, code, pool, free: vec![], lake, level, queue: VecDeque::new(), queued: vec![false; (B * B) as usize], scratch: Default::default(), cells: vec![], comp_size: vec![], stalks: vec![] };
        nav.build_coarse(phys); nav
    }

    /// The world changed inside this box: queue the touched blocks for `update`.
    pub fn mark_dirty(&mut self, lo: Vec3, hi: Vec3) {
        let (lo, hi) = (sane(lo.min(hi) - R_TIGHT), sane(lo.max(hi) + R_TIGHT)); let (a, b) = ((col(lo.x) >> 2, col(lo.z) >> 2), (col(hi.x) >> 2, col(hi.z) >> 2));
        for z in a.1..=b.1 { for x in a.0..=b.0 { let i = (z * B + x) as usize; if !self.queued[i] { self.queued[i] = true; self.queue.push_back(i as u32) } } }
    }
    /// The surfaces of one 2 m square as text, to see what two versions of the code judge differently.
    pub fn describe(&self, square: usize) -> String {
        let Some(code) = self.code.get(square) else { return String::new() };
        let at = |v: usize| (v as i32 % B) as f32 * 2.0 - WORLD_HALF + 1.0;
        let place = format!("{:.0} {:.0}", at(square), at(square / B as usize));
        if code & DENSE == 0 {
            return format!("{place} plain {code}");
        }
        let dense = &self.pool[(code & !DENSE) as usize];
        let columns = dense.n.iter().zip(&dense.s).map(|(n, s)| format!("{:?}", &s[..*n as usize]));
        format!("{place} dense {}", columns.collect::<Vec<_>>().join(" "))
    }
    /// How many squares `describe` knows.
    pub fn squares(&self) -> usize {
        self.code.len()
    }
    /// One number for the whole walking map, to compare two versions of the code or two machines.
    pub fn digest(&self) -> u64 {
        let mut sum = 0xcbf2_9ce4_8422_2325u64;
        let mut add = |v: u64| sum = (sum ^ v).wrapping_mul(0x100_0000_01b3);
        for code in &self.code {
            let dense = (code & DENSE != 0).then(|| &self.pool[(code & !DENSE) as usize]);
            add(dense.map_or(*code as u64, |_| u64::MAX));
            for (n, surfaces) in dense.into_iter().flat_map(|d| d.n.iter().zip(&d.s)) {
                add(*n as u64);
                surfaces[..*n as usize].iter().for_each(|s| add(*s as u64));
            }
        }
        for c in &self.cells {
            c.link.iter().chain([&c.stair]).for_each(|l| add(*l as u64));
        }
        sum
    }
    /// Blocks still waiting for `update`.
    pub fn dirty(&self) -> usize { self.queue.len() }
    /// Re-rasterise up to `max_blocks` queued blocks (oldest first); returns how many were done.
    pub fn update(&mut self, phys: &PhysWorld, max_blocks: usize) -> usize {
        let mut con = std::mem::take(&mut self.scratch); let mut done = 0;
        while done < max_blocks { let Some(i) = self.queue.pop_front() else { break }; done += 1; let i = i as usize; self.queued[i] = false; let old = self.code[i];
            match raster(phys, &self.doors, i as i32 % B, i as i32 / B, self.level[self.lake[i] as usize], &mut con) {
                Ok(m) => { if old & DENSE != 0 { self.free.push(old & !DENSE) } self.code[i] = m }
                Err(d) => { let j = if old & DENSE != 0 { old & !DENSE } else if let Some(j) = self.free.pop() { j } else { self.pool.push(d); self.pool.len() as u32 - 1 }; self.pool[j as usize] = d; self.code[i] = DENSE | j }
            } }
        self.scratch = con; done
    }

    /// Highest surface of a column that is not above `top`.
    #[inline] fn probe(&self, phys: &PhysWorld, ix: i32, iz: i32, top: f32) -> Option<Hit> {
        if ix < 0 || iz < 0 || ix >= N || iz >= N { return None }
        let c = self.code[((iz >> 2) * B + (ix >> 2)) as usize]; let k = ((iz & 3) << 2 | (ix & 3)) as usize;
        if c & DENSE == 0 { let y = ground(&phys.hf, ix, iz); return (y <= top).then_some(Hit { y, flag: if c >> k & 1 == 1 { BAD } else { FREE }, layer: 0, open: true }) }
        let d = &self.pool[(c & !DENSE) as usize];
        for l in (0..d.n[k] as usize).rev() { let (y, flag) = dec(d.s[k][l]); if y <= top { return Some(Hit { y, flag, layer: l as u8, open: false }) } } None
    }
    #[inline] fn depth(&self, ix: i32, iz: i32, y: f32) -> f32 { self.level[self.lake[((iz >> 2) * B + (ix >> 2)) as usize] as usize] - y }
    /// Cost per metre of standing on this surface.
    #[inline] fn weight(&self, ix: i32, iz: i32, h: &Hit) -> f32 { 1.0 + if h.flag == FREE { 0.0 } else { 0.6 } + if self.depth(ix, iz, h.y) > 0.15 { 1.0 } else { 0.0 } + if self.in_stalks(ix, iz) { STALKS } else { 0.0 } }

    /// Straight walk from a to b: path cost, or None when something is in the way. Counts samples for budgeting.
    fn trace(&self, phys: &PhysWorld, a: Vec3, b: Vec3, work: &mut usize) -> Option<f32> {
        let (a, b) = (sane(a), sane(b)); let len = flat(a, b); let n = (len / 0.35).ceil().max(1.0) as i32; let mut h = a.y; let mut last: Option<(i32, i32, Hit)> = None; let mut cost = 0.0;
        for i in 0..=n { *work += 1; let p = a.lerp(b, i as f32 / n as f32); let (ix, iz) = (col(p.x), col(p.z));
            let hit = match last { Some((x, z, hit)) if (x, z) == (ix, iz) => hit, _ => { let t = self.probe(phys, ix, iz, h + STEP_OPEN)?;
                if let Some((x, z, l)) = last { if !walk_step(phys, &self.doors, at(x, z, h), at(ix, iz, t.y), t.open && l.open) { return None } cost += (t.y - h).abs() * CLIMB }
                last = Some((ix, iz, t)); h = t.y; t } };
            // the flag speaks for the column centre; next to obstacles the exact spot decides
            if hit.flag == BAD || (hit.flag != FREE && !clear(phys, &self.doors, vec3(p.x, h, p.z), R_LINE)) { return None }
            if i > 0 { cost += self.weight(ix, iz, &hit) * len / n as f32 } }
        ((h - b.y).abs() < 1.0).then_some(cost)
    }
    /// Text picture of the surfaces around a point, for debugging: north up, `r` columns each way, heights relative to p in decimetres.
    pub fn dump(&self, phys: &PhysWorld, p: Vec3, r: i32) -> String {
        let (cx, cz) = (col(p.x), col(p.z)); let mut o = format!("\n surfaces around {p:.2} (. free, ~ tight, ^ hop, # wall, ! bad)");
        for z in cz - r..=cz + r { o.push_str("\n "); for x in cx - r..=cx + r { let mut s = String::new(); let mut top = p.y + 5.0; while let Some(h) = self.probe(phys, x, z, top) { if h.y < p.y - 9.0 || h.open && !s.is_empty() { break } s += &format!("{:.0}{} ", (h.y - p.y) * 10.0, ['.', '~', '^', '#', '!'][h.flag as usize]); top = h.y - 0.01; if h.open { break } } o += &format!("{}{:18}", if (x, z) == (cx, cz) { '>' } else { '|' }, s) } }
        o
    }
    /// The same for the coarse squares: height of the point of each level and how many links it has.
    pub fn dump_cells(&self, p: Vec3, r: i32) -> String {
        let c = Self::cell_of(p); let mut o = format!("\n squares around {p:.0}: lower/upper level, links"); let one = |i: i32| { let q = &self.cells[i as usize]; if q.ok { format!("{:.0}:{}", q.p.y, (0..LINKS).filter(|k| link(&self.cells, i, *k).is_some()).count()) } else { "-".into() } };
        for z in (c / C - r).max(0)..=(c / C + r).min(C - 1) { o.push_str("\n "); for x in (c % C - r).max(0)..=(c % C + r).min(C - 1) { let i = z * C + x; o += &format!("{}{:>5}/{:5}", if i == c { '>' } else { ' ' }, one(i), one(i + CC)) } } o
    }
    /// Straight walk possible without jumps or drops.
    pub fn is_door(&self, o: Owner) -> bool { door(&self.doors, o) }
    pub fn line_walk(&self, phys: &PhysWorld, a: Vec3, b: Vec3) -> bool { self.trace(phys, a, b, &mut 0).is_some() }
    /// Standing at `p` (feet) is fine: on a surface, free, not steep, not in deep water.
    pub fn walkable(&self, phys: &PhysWorld, p: Vec3) -> bool {
        if p.x.abs() >= WORLD_HALF || p.z.abs() >= WORLD_HALF { return false } let p = sane(p);
        self.probe(phys, col(p.x), col(p.z), p.y + 0.6).is_some_and(|h| (h.y - p.y).abs() < 0.9 && h.flag != BAD && (h.flag == FREE || clear(phys, &self.doors, vec3(p.x, h.y, p.z), R_LINE)))
    }
    /// Height of the standing surface at (x, z) closest to `p.y`; the terrain where there is none. A route over a dam or bridge must not drop to the ground under it.
    fn level_at(&self, phys: &PhysWorld, p: Vec3) -> f32 { let (x, z) = (col(p.x), col(p.z)); let mut best: Option<f32> = None; let mut top = 1e6; while let Some(h) = self.probe(phys, x, z, top) { if h.stand() && best.is_none_or(|b| (h.y - p.y).abs() < (b - p.y).abs()) { best = Some(h.y) } if h.open { break } top = h.y - 0.01 } best.unwrap_or_else(|| phys.ground(p.x, p.z)) }
    /// Lake or sea deeper than wading depth over the TERRAIN here (true under bridges and docks too).
    pub fn deep_water(&self, phys: &PhysWorld, x: f32, z: f32) -> bool { let p = sane(vec3(x, 0.0, z)); self.depth(col(p.x), col(p.z), phys.ground(p.x, p.z)) > DEEP }
    /// Way out of deep water: shallow or dry ground in the cheapest of 16 directions, up to 160 m; `towards` breaks ties.
    pub fn shore(&self, phys: &PhysWorld, p: Vec3, towards: Vec2) -> Option<Vec2> { self.shore_except(phys, p, towards, None) }
    /// The same for somebody who could not get out at `shut`: nothing within 5 m of it.
    pub fn shore_except(&self, phys: &PhysWorld, p: Vec3, towards: Vec2, shut: Option<Vec2>) -> Option<Vec2> {
        let mut best: Option<(f32, Vec2)> = None; for k in 0..16 { let d = Vec2::from_angle(k as f32 * 0.3927); let mut r = 2.0; while r < 160.0 { let q = p.xz() + d * r; if q.abs().max_element() > WORLD_HALF - 4.0 { break } if !self.deep_water(phys, q.x, q.y) { let c = r - d.dot(towards) * 8.0; if shut.is_none_or(|s| s.distance(q) > 5.0) && best.map_or(true, |b| c < b.0) { best = Some((c, q)) } break } r += 2.0 + r * 0.06 } }
        best.map(|b| b.1)
    }
    /// Lies in a hole: well below the ground around it (bunker, cellar, cutting).
    pub fn sunken(&self, phys: &PhysWorld, p: Vec3) -> bool { p.y < Self::rim(phys, p) - 1.5 }
    /// Median height of the ground 16 m around.
    fn rim(phys: &PhysWorld, p: Vec3) -> f32 { let mut r = std::array::from_fn::<f32, 16, _>(|i| { let q = Vec2::from_angle(i as f32 * 0.3927) * 16.0; phys.ground(p.x + q.x, p.z + q.y) }); r.sort_by(f32::total_cmp); r[8] }
    /// Separate ways from here into the open, on foot: 0 none, 1 when a single spot 3.4 m wide can close them all, else 2. For checks at start-up, not for every tick.
    pub fn ways_out(&self, phys: &PhysWorld, p: Vec3) -> u8 {
        let Some((sx, sz, sh)) = self.snap(phys, p, 3.0) else { return 0 }; let rim = Self::rim(phys, p); const R: i32 = 56; let w = 2 * R + 1;
        let flood = |shut: Option<Vec3>| -> Option<Vec<Vec3>> {
            let mut from = vec![(u32::MAX, 0.0f32); (w * w) as usize * LAYERS]; let id = |x: i32, z: i32, l: u8| (((z - sz + R) * w + x - sx + R) as usize) * LAYERS + l as usize; let s0 = id(sx, sz, sh.layer); from[s0] = (s0 as u32, sh.y); let mut q = VecDeque::from([s0]);
            while let Some(i) = q.pop_front() { let c = (i / LAYERS) as i32; let (x, z, y) = (c % w + sx - R, c / w + sz - R, from[i].1);
                let open = self.probe(phys, x, z, 1e6).is_some_and(|t| (t.y - y).abs() < 0.1); if open && y > rim - 1.0 || (x - sx).abs().max((z - sz).abs()) == R {
                    let mut path = vec![]; let mut j = i; loop { let c = (j / LAYERS) as i32; path.push(at(c % w + sx - R, c / w + sz - R, from[j].1)); if j == s0 { return Some(path) } j = from[j].0 as usize } }
                for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] { let (nx, nz) = (x + dx, z + dz); if (nx - sx).abs() > R || (nz - sz).abs() > R { continue } let Some(h) = self.probe(phys, nx, nz, y + JUMP) else { continue }; if h.flag > HOP || h.y < y - MAX_DROP { continue }
                    if shut.is_some_and(|s| (s.y - h.y).abs() < 1.8 && flat(s, at(nx, nz, 0.0)) < 1.7) { continue } let j = id(nx, nz, h.layer); if from[j].0 == u32::MAX { from[j] = (i as u32, h.y); q.push_back(j) } } }
            None };
        let Some(path) = flood(None) else { return 0 }; let a = at(sx, sz, sh.y);
        if path.iter().step_by(2).any(|c| (flat(*c, a) > 2.2 || (c.y - a.y).abs() > 2.0) && c.y < rim - 0.3 && flood(Some(*c)).is_none()) { 1 } else { 2 }
    }
    /// Nearest free standing point; prefers the same floor and spots not behind a wall.
    pub fn nearest(&self, phys: &PhysWorld, p: Vec3, max_r: f32) -> Option<Vec3> { let (ix, iz, h) = self.snap(phys, p, max_r)?; let q = sane(p); Some(if (ix, iz) == (col(q.x), col(q.z)) && h.flag == FREE { vec3(q.x, if h.open { phys.ground(q.x, q.z) } else { h.y }, q.z) } else { at(ix, iz, h.y) }) }
    fn snap(&self, phys: &PhysWorld, p: Vec3, max_r: f32) -> Option<(i32, i32, Hit)> {
        let mut p = sane(p); let (cx, cz) = (col(p.x), col(p.z)); if let Some(h) = self.probe(phys, cx, cz, p.y + 0.6) { if h.stand() { return Some((cx, cz, h)) } p.y = p.y.min(h.y + 0.3) } // in the air: the floor below counts
        let max_r = max_r.clamp(0.0, 64.0); let mut best: Option<(i32, i32, Hit)> = None; let mut bd = f32::MAX;
        for r in 1..=(max_r / COL).ceil() as i32 + 1 { if (r - 1) as f32 * COL > bd { break }
            for z in -r..=r { let edge = z.abs() == r; let mut x = -r; while x <= r { let (ix, iz) = (cx + x, cz + z); x += if edge { 1 } else { 2 * r };
                let hd = vec2(cen(ix) - p.x, cen(iz) - p.z).length(); if hd > max_r || hd >= bd { continue }
                let mut top = p.y + 6.0; while let Some(h) = self.probe(phys, ix, iz, top) { top = h.y - 0.01; let d = hd + 2.0 * (h.y - p.y).abs();
                    if h.stand() && d < bd { let d = d + if phys.line_clear(p + Vec3::Y, at(ix, iz, h.y + 1.0), |o| door(&self.doors, o)) { 0.0 } else { 3.0 }; if d < bd { bd = d; best = Some((ix, iz, h)) } } if h.open || h.y < p.y - 40.0 { break } } } } }
        best
    }

    // ---- coarse level ----
    fn build_coarse(&mut self, phys: &PhysWorld) {
        let mut cells: Vec<Cell> = (0..CC).into_par_iter().map(|i| self.low_cell(phys, i)).collect();
        let upper: Vec<Cell> = (0..CC).into_par_iter().map(|i| self.high_cell(phys, i, &cells[i as usize])).collect(); cells.extend(upper);
        let links: Vec<([u16; 8], u16)> = (0..2 * CC).into_par_iter().map(|i| self.cell_links(phys, &cells, i)).collect();
        for (c, l) in cells.iter_mut().zip(links) { (c.link, c.stair) = l }
        self.cells = cells; self.join_cells();
    }
    /// How badly a column suits as the point of its square: the smaller the better.
    fn score(&self, x: i32, z: i32, x0: i32, z0: i32, roof: bool, h: &Hit) -> f32 { octile(2 * (x - x0) - 15, 2 * (z - z0) - 15) * 0.25 + if roof { 12.0 } else { 0.0 } + if h.flag == TIGHT { 2.0 } else { 0.0 } + if self.in_stalks(x, z) { 24.0 } else { 0.0 } }
    /// The lowest place to stand in square `i`, without links.
    fn low_cell(&self, phys: &PhysWorld, i: i32) -> Cell { let (x0, z0) = (i % C * 16, i / C * 16); let mut best: Option<(f32, Vec3)> = None; let (mut free, mut wet) = (0, 0);
            let mut low = vec![]; let mut floor = f32::MAX; for z in z0..z0 + 16 { for x in x0..x0 + 16 { if let Some((h, roof)) = self.lowest(phys, x, z) { floor = floor.min(h.y); low.push((x, z, h, roof)) } } }
            for (x, z, h, roof) in low { { free += 1; if self.depth(x, z, h.y) > 0.15 { wet += 1 }
                // prefer the middle, open air (rooms are often sealed off within one cell) and elbow room
                // and not the roof of a house whose rooms lie below
                let s = self.score(x, z, x0, z0, roof, &h) + if h.y > floor + 2.2 { 14.0 } else { 0.0 }; if best.is_none_or(|b| s < b.0) { best = Some((s, at(x, z, h.y))) } } }
            Cell { p: best.map_or(vec3(cen(x0 + 8), 0.0, cen(z0 + 8)), |b| b.1), ok: best.is_some(), w: 1.0 + 1.5 * (1.0 - free as f32 / 256.0) + wet as f32 / 256.0, link: [0; 8], stair: 0, comp: 0 } }
    /// The second level: something built, at least 2.2 m above the first point, open air preferred.
    fn high_cell(&self, phys: &PhysWorld, i: i32, low: &Cell) -> Cell { let (x0, z0) = (i % C * 16, i / C * 16); let mut best: Option<(f32, Vec3)> = None; let mut free = 0;
            if low.ok { for z in z0..z0 + 16 { for x in x0..x0 + 16 { let (mut top, mut n) = (1e6, 0); while let Some(h) = self.probe(phys, x, z, top) { if h.open || h.y < low.p.y + 2.2 { break } if h.stand() { if n == 0 { free += 1 } let s = self.score(x, z, x0, z0, n > 0, &h); if best.is_none_or(|b| s < b.0) { best = Some((s, at(x, z, h.y))) } } n += 1; top = h.y - 0.01 } } } }
            Cell { p: best.map_or(low.p, |b| b.1), ok: best.is_some(), w: 1.0 + 1.5 * (1.0 - free as f32 / 256.0), link: [0; 8], stair: 0, comp: 0 } }
    /// The ways out of square `i` that are kept with it, and the one between its two levels.
    fn cell_links(&self, phys: &PhysWorld, cells: &[Cell], i: i32) -> ([u16; 8], u16) { let mut l = [0; 8]; let mut stair = 0; let (x, z) = (i % CC % C, i % CC / C); let a = &cells[i as usize]; if !a.ok { return (l, 0) }
            let cost = |b: &Cell, lo: (i32, i32), hi: (i32, i32)| -> u16 { let Some(k) = self.stretch(phys, a.p, b.p, lo, hi) else { return 0 };
                ((flat(a.p, b.p).max(6.0) * k * (a.w + b.w) * 0.5 + CLIMB * (a.p.y - b.p.y).abs()) * 16.0) as u16 };
            for k in 0..8 { let (dx, dz) = DIRS8[k & 3]; let (nx, nz) = (x + dx, z + dz); if nx < 0 || nx >= C || nz >= C { continue } let b = &cells[(nz * C + nx + (k as i32 >> 2) * CC) as usize]; if !b.ok { continue }
                l[k] = cost(b, (x.min(nx) * 16 - 4, z * 16 - 4), (x.max(nx) * 16 + 20, nz * 16 + 20)) }
            if i < CC && cells[(i + CC) as usize].ok { stair = cost(&cells[(i + CC) as usize], (x * 16 - 4, z * 16 - 4), (x * 16 + 20, z * 16 + 20)) } (l, stair) }
    /// Connected components: lets a search be refused (or redirected) without flooding the island.
    fn join_cells(&mut self) {
        let mut cells = std::mem::take(&mut self.cells); for c in &mut cells { c.comp = 0 } self.comp_size = vec![0]; let mut st = vec![];
        for i in 0..cells.len() { if !cells[i].ok || cells[i].comp != 0 { continue } let id = self.comp_size.len() as u32; let mut n = 0; st.push(i); cells[i].comp = id;
            while let Some(c) = st.pop() { n += 1; for d in 0..LINKS { if let Some((j, _)) = link(&cells, c as i32, d) { if cells[j].comp == 0 { cells[j].comp = id; st.push(j) } } } } self.comp_size.push(n) }
        self.cells = cells;
    }
    /// Lowest standable surface of a column, and whether something is above it.
    fn lowest(&self, phys: &PhysWorld, ix: i32, iz: i32) -> Option<(Hit, bool)> { let mut top = 1e6; let mut best = None; let mut n = 0; while let Some(h) = self.probe(phys, ix, iz, top) { if h.stand() { best = Some((h, n > 0)) } n += 1; top = h.y - 0.01; if h.open { break } } best }
    /// Local flood between two standing points inside a column box, using only moves that work both ways; `lanes` = and never through stalks.
    fn linked(&self, phys: &PhysWorld, a: Vec3, b: Vec3, lo: (i32, i32), hi: (i32, i32), lanes: bool) -> bool {
        let w = hi.0 - lo.0; let mut seen = vec![0u16; (w * (hi.1 - lo.1)) as usize]; let goal = (col(b.x), col(b.z)); let mut st = VecDeque::from([(col(a.x), col(a.z), a.y)]);
        while let Some((x, z, y)) = st.pop_front() { if (x, z) == goal && (y - b.y).abs() < 0.5 { return true }
            for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] { let (nx, nz) = (x + dx, z + dz); if nx < lo.0 || nz < lo.1 || nx >= hi.0 || nz >= hi.1 || lanes && self.in_stalks(nx, nz) { continue } let Some(h) = self.probe(phys, nx, nz, y + JUMP) else { continue };
                if h.flag > HOP || h.y < y - JUMP { continue } let s = &mut seen[((nz - lo.1) * w + nx - lo.0) as usize]; if *s >> h.layer & 1 == 0 { *s |= 1 << h.layer; st.push_back((nx, nz, h.y)) } } }
        false
    }
    fn cell_of(p: Vec3) -> i32 { let p = sane(p); (col(p.z) >> 4) * C + (col(p.x) >> 4) }
    /// Closest coarse cell (by its point) that satisfies `f`, searching `max` cells around.
    fn near_cell(&self, p: Vec3, max: i32, f: impl Fn(&Cell) -> bool) -> Option<i32> {
        let pick = |i: i32| -> Option<i32> { let (a, b) = (&self.cells[i as usize], &self.cells[(i + CC) as usize]); match (f(a), b.ok && f(b)) { (true, true) => Some(if (b.p.y - p.y).abs() < (a.p.y - p.y).abs() { i + CC } else { i }), (true, _) => Some(i), (_, true) => Some(i + CC), _ => None } }; // of two levels the one at my height
        let c = Self::cell_of(p); let (cx, cz) = (c % C, c / C); if let Some(i) = pick(c) { return Some(i) } let mut best = None; let mut bd = f32::MAX;
        for r in 1..=max { if (r - 1) as f32 * 8.0 > bd { break } for z in (cz - r).max(0)..=(cz + r).min(C - 1) { let edge = (z - cz).abs() == r; let mut x = cx - r; while x <= cx + r { if x >= 0 && x < C { if let Some(i) = pick(z * C + x) { let q = &self.cells[i as usize]; let d = flat(p, q.p); if d < bd { bd = d; best = Some(i) } } } x += if edge { 1 } else { 2 * r } } } }
        best
    }
    /// (dense blocks, bytes used)
    pub fn stats(&self) -> (usize, usize) { (self.pool.len() - self.free.len(), self.code.len() * 6 + self.pool.capacity() * std::mem::size_of::<Dense>() + self.cells.len() * std::mem::size_of::<Cell>()) }
}

/// First four are the stored coarse links; `d ^ 4` is the opposite direction.
const DIRS8: [(i32, i32); 8] = [(1, 0), (0, 1), (1, 1), (-1, 1), (-1, 0), (0, -1), (-1, -1), (1, -1)];
const LINKS: usize = 17;
/// Link `k` of a cell: direction `k & 7` to the lower (k < 8) or upper level of that neighbour; 16 = the other level of the same square.
#[inline] fn link(cells: &[Cell], c: i32, k: usize) -> Option<(usize, f32)> {
    let (up, q) = (c / CC, c % CC); let (j, l) = if k == 16 { ((q + (1 - up) * CC) as usize, cells[q as usize].stair) } else { let d = k & 7; let to = (k >> 3) as i32;
        let (dx, dz) = DIRS8[d]; let (x, z) = (q % C + dx, q / C + dz); if x < 0 || z < 0 || x >= C || z >= C { return None } let j = (z * C + x + to * CC) as usize;
        (j, if d < 4 { cells[c as usize].link[d + 4 * to as usize] } else { cells[j].link[d - 4 + 4 * up as usize] }) }; (l != 0).then_some((j, l as f32 / 16.0))
}

/// How many metres of walking lie between any place and a circle: one flood over the coarse squares from inside the circle, spread over many ticks.
/// Straight-line distance says nothing in a canyon or across a river; this decides when somebody has to set off.
pub struct WayField { key: (Vec2, f32), len: Vec<f32>, cost: Vec<f32>, heap: BinaryHeap<Open>, pub done: bool }
impl WayField {
    pub fn new() -> Self { WayField { key: (Vec2::splat(f32::MAX), 0.0), len: vec![f32::MAX; 2 * CC as usize], cost: vec![f32::MAX; 2 * CC as usize], heap: BinaryHeap::with_capacity(4096), done: true } }
    /// Work on the flood for this circle (starting anew if it is another one), about `budget` squares.
    pub fn run(&mut self, nav: &NavGrid, c: Vec2, r: f32, mut budget: usize) {
        if self.key != (c, r) { self.key = (c, r); self.len.fill(f32::MAX); self.cost.fill(f32::MAX); self.heap.clear(); self.done = false;
            // everything walkable inside the circle; for a small one the nearest squares of the mainland
            for grow in [0.0, 8.0, 24.0, 60.0] { for (i, q) in nav.cells.iter().enumerate() { let d = vec2(q.p.x, q.p.z).distance(c); if q.ok && d <= r * 0.8 + grow && nav.comp_size[q.comp as usize] >= 24 { let out = (d - r * 0.8).max(0.0); self.len[i] = out; self.cost[i] = out; self.heap.push(Open { f: out, id: i as u32 }) } } if !self.heap.is_empty() { break } } }
        while budget > 0 && !self.done { let Some(Open { f, id }) = self.heap.pop() else { self.done = true; break }; if f > self.cost[id as usize] { continue } budget -= 1; let a = nav.cells[id as usize].p;
            for k in 0..LINKS { let Some((j, l)) = link(&nav.cells, id as i32, k) else { continue }; let g = f + l; if g < self.cost[j] { self.cost[j] = g; self.len[j] = self.len[id as usize] + flat(a, nav.cells[j].p) * 1.15 + (a.y - nav.cells[j].p.y).abs(); self.heap.push(Open { f: g, id: j as u32 }) } } }
    }
    /// Metres to walk from here into the circle; None = not known (yet), or no way.
    pub fn at(&self, nav: &NavGrid, p: Vec3) -> Option<f32> { let i = nav.near_cell(p, 1, |c| c.ok && nav.comp_size[c.comp as usize] >= 24)?; let l = *self.len.get(i as usize)?; (l < f32::MAX).then_some(l) }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind { /// walk these points directly
    Fine, /// a corridor: request Fine paths to points some 30 m along it
    Coarse }
/// `pts` leaves out the start position; the last point is the goal (when complete) or the reachable place closest to it. Empty only when there is nowhere to go.
#[derive(Clone, Debug)]
pub struct PathResult { pub complete: bool, pub pts: Vec<NavPt> }

#[derive(Clone, Copy, PartialEq)]
struct Open { f: f32, id: u32 }
impl Eq for Open {}
impl Ord for Open { fn cmp(&self, o: &Self) -> Ordering { o.f.total_cmp(&self.f).then(o.id.cmp(&self.id)) } }
impl PartialOrd for Open { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

struct Slot { from: Vec3, to: Vec3, ticket: u64, kind: PathKind, active: bool, res: Option<(PathKind, PathResult)> }

/// Fine window side in columns.
const W: i32 = 192;
const FINE_RANGE: f32 = 45.0;
const FINE_LIMIT: usize = 9000;
const SEALED_LIMIT: usize = 1500;
const NONE: u32 = u32::MAX;
#[derive(Clone, Copy, Default)]
struct Node { g: f32, y: f32, par: u32, gen: u16, flag: u8, /// low bits: length of the current jump in columns; bit 6: reached by jumping up; bit 7: closed
    run: u8 }
const CLOSED: u8 = 128;
const JUMPED: u8 = 64;

#[derive(Default)]
struct Fine { on: bool, who: u32, ticket: u64, from: Vec3, to: Vec3, ox: i32, oz: i32, start: u32, goal: u32, goal_ok: bool, goal_y: f32, best: u32, best_h: f32, pops: usize,
    heap: BinaryHeap<Open>, nodes: Vec<Node>, gen: u16, /// columns made expensive by `penalise`, stamped with gen
    pen: Vec<u16>, spots: Vec<Vec3>, /// flood marks for `sealed`: gen << 16 | layer bits
    mark: Vec<u32>, limit: usize, /// work done outside `search`, in expansions
    debt: usize,
    // string pulling
    smooth: bool, chain: Vec<(NavPt, f32)>, a: usize, lo: usize, step: usize, out: Vec<NavPt>, complete: bool }

#[derive(Default)]
struct Coarse { on: bool, who: u32, ticket: u64, from: Vec3, to: Vec3, start: u32, goal: u32, complete: bool, heap: BinaryHeap<Open>, nodes: Vec<Node>, gen: u16 }

#[derive(Default)]
pub struct PathService { slots: HashMap<u32, Slot>, qf: VecDeque<(u32, u64)>, qc: VecDeque<(u32, u64)>, ticket: u64, fine: Fine, coarse: Coarse, /// extra cost per coarse cell, metres
    pen: Vec<u8>, /// recent stuck places and the tick they expire
    stuck: VecDeque<(Vec3, u64)>, tick: u64 }

impl PathService {
    pub fn new() -> Self {
        PathService { fine: Fine { nodes: vec![Node::default(); (W * W) as usize * LAYERS], pen: vec![0; (W * W) as usize], mark: vec![0; (W * W) as usize], ..Default::default() }, coarse: Coarse { nodes: vec![Node::default(); (2 * CC) as usize], ..Default::default() }, pen: vec![0; (C * C) as usize], ..Default::default() }
    }
    /// Ask for a path. Replaces any request or untaken result of `who`; a request still in the queue keeps its place.
    pub fn request(&mut self, who: u32, from: Vec3, to: Vec3) {
        let (from, to) = (sane(from), sane(to)); let kind = if flat(from, to) <= FINE_RANGE { PathKind::Fine } else { PathKind::Coarse };
        if let Some(s) = self.slots.get_mut(&who) { if s.res.is_none() && !s.active && s.kind == kind { s.from = from; s.to = to; return } }
        self.enqueue(who, from, to, kind);
    }
    fn enqueue(&mut self, who: u32, from: Vec3, to: Vec3, kind: PathKind) { self.ticket += 1; self.slots.insert(who, Slot { from, to, ticket: self.ticket, kind, active: false, res: None }); if kind == PathKind::Fine { self.qf.push_back((who, self.ticket)) } else { self.qc.push_back((who, self.ticket)) } }
    pub fn pending(&self, who: u32) -> bool { self.slots.get(&who).is_some_and(|s| s.res.is_none()) }
    pub fn take(&mut self, who: u32) -> Option<(PathKind, PathResult)> { if self.pending(who) { return None } self.slots.remove(&who)?.res }
    pub fn cancel(&mut self, who: u32) { self.slots.remove(&who); }
    /// A bot got stuck here: this spot becomes expensive for everybody for a minute, the 8 m cell for the rest of the match.
    pub fn penalise(&mut self, p: Vec3) { let p = sane(p); let c = &mut self.pen[NavGrid::cell_of(p) as usize]; *c = c.saturating_add(6).min(60); if self.stuck.len() >= 64 { self.stuck.pop_front(); } self.stuck.push_back((p, self.tick + 3600)) }

    /// Advance the searches by about `node_budget` node expansions. Call once per tick.
    pub fn run(&mut self, nav: &NavGrid, phys: &PhysWorld, node_budget: usize) {
        self.tick += 1; while self.stuck.front().is_some_and(|s| s.1 < self.tick) { self.stuck.pop_front(); }
        let mut left = node_budget as isize; let mut f = std::mem::take(&mut self.fine); let mut c = std::mem::take(&mut self.coarse);
        // near paths first, but a third is reserved for the coarse search; whatever one side leaves goes to the other
        let mut share = if c.on || !self.qc.is_empty() { left / 3 } else { 0 };
        for _ in 0..2 { let l = self.run_fine(&mut f, nav, phys, left - share); left = share + l; share = 0; left = self.run_coarse(&mut c, nav, phys, left); if left <= 0 { break } }
        self.fine = f; self.coarse = c;
    }
    /// Next live request of a queue, marked active.
    fn pop(&mut self, kind: PathKind) -> Option<(u32, u64, Vec3, Vec3)> { let q = if kind == PathKind::Fine { &mut self.qf } else { &mut self.qc }; while let Some((who, t)) = q.pop_front() { if let Some(s) = self.slots.get_mut(&who) { if s.ticket == t { s.active = true; return Some((who, t, s.from, s.to)) } } } None }
    fn live(&self, who: u32, t: u64) -> bool { self.slots.get(&who).is_some_and(|s| s.ticket == t) }
    fn finish(&mut self, who: u32, kind: PathKind, complete: bool, pts: Vec<NavPt>) { if let Some(s) = self.slots.get_mut(&who) { s.active = false; s.res = Some((kind, PathResult { complete, pts })) } }

    fn run_fine(&mut self, f: &mut Fine, nav: &NavGrid, phys: &PhysWorld, mut left: isize) -> isize {
        while left > 0 {
            if f.on && !self.live(f.who, f.ticket) { f.on = false }
            if !f.on { let Some((who, ticket, from, to)) = self.pop(PathKind::Fine) else { return left }; left -= 15; (f.who, f.ticket, f.from, f.to) = (who, ticket, from, to); f.debt = 0; if f.begin(nav, phys, &self.stuck) { f.on = true; left -= f.debt as isize } else { self.finish(who, PathKind::Fine, false, vec![]); continue } }
            if !f.smooth { if !f.search(nav, phys, &mut left) { continue }
                // blocked by something bigger than the window (a cliff with a pass further along)? the coarse level knows the way round. A search that ran
                // dry early started on a roof or in a sealed room, where that would not help
                let best = &f.nodes[f.best as usize]; let (bx, bz) = f.xz(f.best); let far = flat(at(bx, bz, best.y), f.to) > 10.0 || (best.y - f.to.y).abs() > 2.5 && nav.way_up(f.from, f.to); // right below it is not there
                if !f.complete && far && f.pops >= SEALED_LIMIT && nav.same_land(f.from, f.to) { f.on = false; self.enqueue(f.who, f.from, f.to, PathKind::Coarse); continue }
                f.unwind(); }
            if f.pull(nav, phys, &mut left) { f.on = false; let o = std::mem::take(&mut f.out); self.finish(f.who, PathKind::Fine, f.complete, o) }
        }
        left
    }

    fn run_coarse(&mut self, c: &mut Coarse, nav: &NavGrid, phys: &PhysWorld, mut left: isize) -> isize {
        while left > 0 {
            if c.on && !self.live(c.who, c.ticket) { c.on = false }
            if !c.on { let Some((who, ticket, from, to)) = self.pop(PathKind::Coarse) else { return left }; left -= 15; (c.who, c.ticket, c.from, c.to) = (who, ticket, from, to); if c.begin(nav) { c.on = true } else { self.finish(who, PathKind::Coarse, false, vec![]); continue } }
            if !c.search(nav, &self.pen, &mut left) { continue }
            c.on = false; let pts = c.points(nav, phys, &mut left); self.finish(c.who, PathKind::Coarse, c.complete, pts);
        }
        left
    }
}

impl NavGrid {
    /// Start cell for coarse searches: the nearest one that belongs to a real landmass rather than a sealed room.
    fn land(&self, p: Vec3) -> Option<i32> { self.near_cell(p, 3, |c| c.ok && self.comp_size[c.comp as usize] >= 24).or_else(|| self.near_cell(p, 40, |c| c.ok)) }
    /// Does a road of the coarse level end near `to` at its height? If not, a deck above us stays out of reach however far we walk.
    fn way_up(&self, from: Vec3, to: Vec3) -> bool {
        let Some(start) = self.land(from) else { return false };
        let comp = self.cells[start as usize].comp;
        self.near_cell(to, 2, |c| c.ok && c.comp == comp && (c.p.y - to.y).abs() < 2.5).is_some()
    }
    fn same_land(&self, a: Vec3, b: Vec3) -> bool { let (Some(a), Some(b)) = (self.land(a), self.land(b)) else { return false }; a != b && self.cells[a as usize].comp == self.cells[b as usize].comp }
}

impl Fine {
    fn id(&self, ix: i32, iz: i32, layer: u8) -> Option<u32> { let (x, z) = (ix - self.ox, iz - self.oz); (x >= 0 && z >= 0 && x < W && z < W).then(|| ((z * W + x) as usize * LAYERS) as u32 + layer as u32) }
    fn xz(&self, id: u32) -> (i32, i32) { let c = id as i32 / LAYERS as i32; (c % W + self.ox, c / W + self.oz) }
    fn h(&self, id: u32, y: f32) -> f32 { let (a, b) = (self.xz(id), self.xz(self.goal)); let dy = (y - self.goal_y).abs(); octile(a.0 - b.0, a.1 - b.1) * COL + CLIMB * dy + STOREY * (dy - 3.0).max(0.0) }
    fn begin(&mut self, nav: &NavGrid, phys: &PhysWorld, stuck: &VecDeque<(Vec3, u64)>) -> bool {
        // swimming, or walled in: head for the closest coarse point instead
        let snap = |p: Vec3| nav.snap(phys, p, 3.0).map(|s| (s, true)).or_else(|| { let c = nav.near_cell(p, 6, |c| c.ok)?; nav.snap(phys, nav.cells[c as usize].p, 2.0).map(|s| (s, false)) });
        let (Some((s, _)), Some((g, gok))) = (snap(self.from), snap(self.to)) else { return false };
        self.gen = self.gen.wrapping_add(1); if self.gen == 0 { self.gen = 1; for n in &mut self.nodes { n.gen = 0 } self.pen.fill(0); self.mark.fill(0) }
        self.ox = (s.0 + g.0) / 2 - W / 2; self.oz = (s.1 + g.1) / 2 - W / 2; self.goal_ok = gok; self.goal_y = g.2.y;
        let (Some(si), Some(gi)) = (self.id(s.0, s.1, s.2.layer), self.id(g.0, g.1, g.2.layer)) else { return false };
        self.spots.clear(); for (p, _) in stuck { let n = self.spots.len(); let (cx, cz) = (col(p.x), col(p.z)); for z in -2..=2i32 { for x in -2..=2i32 { if x * x + z * z < 7 { if let Some(i) = self.id(cx + x, cz + z, 0) { self.pen[i as usize / LAYERS] = self.gen; self.spots.truncate(n); self.spots.push(*p) } } } } }
        (self.start, self.goal, self.best, self.pops, self.smooth, self.complete) = (si, gi, si, 0, false, false); self.best_h = f32::MAX; self.heap.clear();
        self.nodes[si as usize] = Node { g: 0.0, y: s.2.y, par: NONE, gen: self.gen, flag: s.2.flag, run: 0 }; self.heap.push(Open { f: 0.0, id: si });
        self.limit = if !g.2.open && g.2.layer > 0 && self.sealed(nav, phys, (g.0, g.1, g.2)) { SEALED_LIMIT } else { FINE_LIMIT + ((s.2.y - g.2.y).abs().min(48.0) * 400.0) as usize /* every storey between costs a floor's worth of search */ }; true
    }
    /// Raised goals (roofs, player towers) are often out of reach. Flood backwards from the goal with generous moves: if that runs dry quickly without meeting
    /// the start there is no way up, and the search may settle for a cheap best effort.
    fn sealed(&mut self, nav: &NavGrid, phys: &PhysWorld, g: (i32, i32, Hit)) -> bool {
        let mut st = vec![(g.0, g.1, g.2.y)]; let mut n = 0; self.mark[self.goal as usize / LAYERS] = (self.gen as u32) << 16 | 1 << g.2.layer;
        while let Some((x, z, y)) = st.pop() { n += 1; self.debt = n / 2; if n > 500 { return false }
            for (dx, dz) in DIRS8.into_iter().chain([(2, 0), (0, 2), (-2, 0), (0, -2)]) { let (nx, nz) = (x + dx, z + dz); let mut top = y + MAX_DROP; while let Some(h) = nav.probe(phys, nx, nz, top) { if h.y < y - JUMP { break } top = h.y - 0.01;
                if h.flag <= HOP { let Some(id) = self.id(nx, nz, h.layer) else { return false }; if id == self.start { return false } let m = &mut self.mark[id as usize / LAYERS]; if *m >> 16 != self.gen as u32 { *m = (self.gen as u32) << 16 } if *m >> h.layer & 1 == 0 { *m |= 1 << h.layer; st.push((nx, nz, h.y)) } } if h.open { break } } } }
        true
    }
    /// True when finished (goal reached, exhausted or over the limit).
    fn search(&mut self, nav: &NavGrid, phys: &PhysWorld, left: &mut isize) -> bool {
        while *left > 0 {
            let Some(Open { id, .. }) = self.heap.pop() else { return true }; let n = self.nodes[id as usize]; if n.run & CLOSED != 0 { continue }
            self.nodes[id as usize].run |= CLOSED; *left -= 1; self.pops += 1;
            if id == self.goal { self.best = id; self.complete = self.goal_ok; return true }
            if n.flag <= TIGHT { let s = self.h(id, n.y) + 0.02 * n.g; if s < self.best_h { self.best_h = s; self.best = id } }
            if self.pops > self.limit { return true }
            let (ix, iz) = self.xz(id); let open = nav.code.get(((iz >> 2) * B + (ix >> 2)) as usize).is_some_and(|c| c & DENSE == 0);
            // a run of hops is one jump: nothing in it may lie higher than one jump above the last place with room to stand
            let mut base = n.y; { let mut m = n; let mut k = 0; while m.flag > TIGHT && m.par != NONE && k < 6 { m = self.nodes[m.par as usize]; base = m.y; k += 1 } }
            // walkable straight neighbours E S W N, for the diagonals
            let mut side: [Option<Hit>; 4] = [None; 4];
            for (k, (dx, dz)) in [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().enumerate() { let (nx, nz) = (ix + dx, iz + dz); let Some(h) = nav.probe(phys, nx, nz, n.y + JUMP) else { continue };
                if h.y < n.y - LEDGE && h.flag != FREE && n.flag <= TIGHT {
                    // stepping off a ledge: the column at its foot is blocked by the ledge itself, so look one further
                    let (fx, fz) = (nx + dx, nz + dz); if let Some(f) = nav.probe(phys, fx, fz, n.y + JUMP) { if f.stand() && f.y < n.y - LEDGE && f.y > n.y - MAX_DROP && clear(phys, &nav.doors, at(nx, nz, n.y), R_BODY) && clear(phys, &nav.doors, at(fx, fz, n.y), R_BODY) {
                        self.relax(id, n.g + 2.0 * COL * nav.weight(fx, fz, &f) + CLIMB * (n.y - f.y) + if clear(phys, &nav.doors, at(ix, iz, n.y).midpoint(at(fx, fz, n.y)), R_LINE) && clear(phys, &nav.doors, at(ix, iz, n.y).midpoint(at(nx, nz, n.y)), R_LINE) { 1.5 } else { 3.0 }, fx, fz, f, 0) } } }
                if h.flag > HOP || h.y > base + JUMP { continue } let dh = h.y - n.y; let mut c = COL * nav.weight(nx, nz, &h) + CLIMB * dh.abs(); let mut run = 0;
                if h.flag == HOP { run = (n.run & 63) + 1; if run > 4 { continue } c += 1.5 }
                if walk_step(phys, &nav.doors, at(ix, iz, n.y), at(nx, nz, h.y), open && h.open) { if h.flag <= TIGHT && n.flag <= TIGHT { side[k] = Some(h) } } else if dh > 0.0 { c += 4.0; run |= JUMPED; if !clear(phys, &nav.doors, at(ix, iz, h.y), R_BODY) { continue } } // room to rise
                else { if dh < -MAX_DROP || !clear(phys, &nav.doors, at(nx, nz, n.y), R_BODY) { continue } c += 1.5 } // nothing (a wall above an opening) at the edge itself
                self.relax(id, n.g + c, nx, nz, h, run); }
            if n.flag > TIGHT { continue }
            for (a, b, dx, dz) in [(0, 1, 1, 1), (1, 2, -1, 1), (2, 3, -1, -1), (3, 0, 1, -1)] { if side[a].is_none() && side[b].is_none() { continue } let (nx, nz) = (ix + dx, iz + dz); let Some(h) = nav.probe(phys, nx, nz, n.y + JUMP) else { continue }; if !h.stand() { continue }
                // same as two straight steps past one of the corners
                if ![side[a], side[b]].into_iter().flatten().any(|s| (s.y - h.y).abs() <= STEP_OPEN) || !walk_step(phys, &nav.doors, at(ix, iz, n.y), at(nx, nz, h.y), open && h.open) { continue }
                self.relax(id, n.g + COL * 1.41421 * nav.weight(nx, nz, &h) + CLIMB * (h.y - n.y).abs(), nx, nz, h, 0); }
        }
        false
    }
    #[inline] fn relax(&mut self, par: u32, mut g: f32, ix: i32, iz: i32, h: Hit, run: u8) {
        let Some(id) = self.id(ix, iz, h.layer) else { return }; if self.pen[id as usize / LAYERS] == self.gen { g += 3.0 } let n = &mut self.nodes[id as usize];
        if n.gen == self.gen && (n.run & CLOSED != 0 || n.g <= g) { return } *n = Node { g, y: h.y, par, gen: self.gen, flag: h.flag, run }; let f = g + self.h(id, h.y) * 1.2; self.heap.push(Open { f, id });
    }
    /// Parent chain -> standing points with jump marks.
    fn unwind(&mut self) {
        self.chain.clear(); self.out.clear(); let mut ids = vec![]; let mut i = self.best; while i != NONE { ids.push(i); i = self.nodes[i as usize].par } let mut hop = false;
        for &i in ids.iter().rev() { let n = self.nodes[i as usize]; hop |= n.flag > TIGHT || n.run & JUMPED != 0; if n.flag > TIGHT { continue } let (x, z) = self.xz(i); self.chain.push((NavPt { p: at(x, z, n.y), hop }, n.g)); hop = false }
        // use the exact end points when they lie in the end columns
        self.debt = 0; let k = self.chain.len() - 1; let s = &mut self.chain[0].0; if (col(self.from.x), col(self.from.z)) == (col(s.p.x), col(s.p.z)) { s.p.x = self.from.x; s.p.z = self.from.z } else { let s = *s; self.out.push(s) }
        let e = &mut self.chain[k].0; if self.complete && (col(self.to.x), col(self.to.z)) == (col(e.p.x), col(e.p.z)) { e.p.x = self.to.x; e.p.z = self.to.z }
        (self.a, self.lo, self.step, self.smooth) = (0, 1, 2, true); if k == 0 { let e = self.chain[0].0; self.out.clear(); self.out.push(e) }
    }
    /// String pulling by galloping line tests, never accepting a line that costs more than the searched path (keeps clear of walls and water). True when done.
    fn pull(&mut self, nav: &NavGrid, phys: &PhysWorld, left: &mut isize) -> bool {
        let last = self.chain.len() - 1;
        while self.a < last { if *left <= 0 { return false }
            let end = (self.a + 1..=last).find(|&k| self.chain[k].0.hop).map_or(last, |k| k - 1);
            if self.lo < end && self.step > 0 { let j = (self.lo + self.step).min(end); let (p, q) = (self.chain[self.a], self.chain[j]); let mut work = 0;
                let ok = nav.trace(phys, p.0.p, q.0.p, &mut work).is_some_and(|c| c + self.spots.iter().map(|s| near_len(p.0.p, q.0.p, *s) * 6.0).sum::<f32>() <= (q.1 - p.1) * 1.02 + 0.6); *left -= 1 + work as isize / 6;
                if ok { self.step = if j == end { 0 } else { self.step * 2 }; self.lo = j } else { self.step = (j - self.lo) / 2 } continue }
            let j = self.lo.max(self.a + 1); self.out.push(self.chain[j].0); (self.a, self.lo, self.step) = (j, j + 1, 2);
        }
        true
    }
}

impl Coarse {
    fn begin(&mut self, nav: &NavGrid) -> bool {
        let Some(s) = nav.land(self.from) else { return false }; let comp = nav.cells[s as usize].comp; let Some(g) = nav.near_cell(self.to, C, |c| c.ok && c.comp == comp) else { return false };
        self.gen = self.gen.wrapping_add(1); if self.gen == 0 { self.gen = 1; for n in &mut self.nodes { n.gen = 0 } }
        self.start = s as u32; self.goal = g as u32; self.complete = flat(nav.cells[g as usize].p, self.to) < 20.0; self.heap.clear(); self.nodes[s as usize] = Node { par: NONE, gen: self.gen, ..Default::default() }; self.heap.push(Open { f: 0.0, id: s as u32 }); true
    }
    fn search(&mut self, nav: &NavGrid, pen: &[u8], left: &mut isize) -> bool {
        let (gx, gz) = (self.goal as i32 % CC % C, self.goal as i32 % CC / C);
        while *left > 0 {
            let Some(Open { id, .. }) = self.heap.pop() else { return true }; let n = &mut self.nodes[id as usize]; if n.run & CLOSED != 0 { continue } n.run |= CLOSED; let g = n.g; *left -= 1; if id == self.goal { return true }
            for d in 0..LINKS { let Some((j, c)) = link(&nav.cells, id as i32, d) else { continue }; let g = g + c + pen[j % CC as usize] as f32; let n = &mut self.nodes[j]; if n.gen == self.gen && (n.run & CLOSED != 0 || n.g <= g) { continue }
                *n = Node { g, y: 0.0, par: id, gen: self.gen, flag: 0, run: 0 }; self.heap.push(Open { f: g + octile(j as i32 % CC % C - gx, j as i32 % CC / C - gz) * 8.0 * 1.1, id: j as u32 }) }
        }
        false
    }
    /// Straighten over the cell graph, then drop a point at least every 16 m.
    fn points(&self, nav: &NavGrid, phys: &PhysWorld, left: &mut isize) -> Vec<NavPt> {
        let mut ids = vec![]; let mut i = self.goal; if self.nodes[i as usize].gen != self.gen { return vec![] } while i != NONE { ids.push(i as usize); i = self.nodes[i as usize].par } ids.reverse();
        let (mut out, mut a, mut p) = (vec![], 0, self.from); let last = ids.len() - 1;
        while a < last { let (mut lo, mut step) = (a + 1, 1);
            while step > 0 && lo < last { let j = (lo + step).min(last); let q = nav.cells[ids[j]].p; let n = (flat(p, q) / 2.5).ceil().max(1.0); let mut c = ids[a]; let mut cost = 0.0; let mut ok = true; *left -= 1 + n as isize / 16;
                for k in 1..=n as i32 { let m = p.lerp(q, k as f32 / n); let e = NavGrid::cell_of(m); if e != c as i32 % CC { let (dx, dz) = (e % C - c as i32 % CC % C, e / C - c as i32 % CC / C); let Some(d) = DIRS8.iter().position(|d| *d == (dx, dz)) else { ok = false; break };
                    // onto the level nearer to the line
                    let Some(e) = [d, d + 8].into_iter().filter_map(|k| link(&nav.cells, c as i32, k)).map(|l| l.0).min_by(|a, b| (nav.cells[*a].p.y - m.y).abs().total_cmp(&(nav.cells[*b].p.y - m.y).abs())) else { ok = false; break }; cost += CLIMB * (nav.cells[c].p.y - nav.cells[e].p.y).abs(); c = e } cost += (nav.cells[c].w + if nav.in_stalks(col(m.x), col(m.z)) { STALKS } else { 0.0 }) * flat(p, q) / n }
                ok &= c == ids[j];
                if ok && cost <= (self.nodes[ids[j]].g - self.nodes[ids[a]].g) * 1.03 + 4.0 { lo = j; step = if j == last { 0 } else { step * 2 } } else { step = (j - lo) / 2 } }
            let q = nav.cells[ids[lo]].p; let n = (flat(p, q) / 16.0).ceil().max(1.0) as i32;
            for k in 1..n { let mut m = p.lerp(q, k as f32 / n as f32); m.y = nav.level_at(phys, m); *left -= 3; out.push(NavPt { p: nav.nearest(phys, m, 5.0).unwrap_or(nav.cells[NavGrid::cell_of(m) as usize].p), hop: false }) }
            out.push(NavPt { p: q, hop: false }); p = q; a = lo; }
        if self.complete { let g = nav.nearest(phys, self.to, 3.0).unwrap_or(self.to); if out.last().is_some_and(|e: &NavPt| flat(e.p, g) < 8.0) { out.pop(); } out.push(NavPt { p: g, hop: false }) } else if out.is_empty() { out.push(NavPt { p: nav.cells[self.goal as usize].p, hop: false }) }
        out
    }
}
