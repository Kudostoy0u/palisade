//! Placement: reads the finished island and decides where sandbox things go. Works from what stands there (trees, fields, shores), so it follows the
//! World lead's layout without any list to keep in step.
use crate::xz;
use pal_core::phys::*;
use pal_core::{math::*, *};

#[derive(Clone, Copy, Debug)]
pub struct FoodSpot { pub food: Food, pub pos: Vec3, pub yaw: f32, pub scale: f32 }
#[derive(Clone, Debug, Default)]
pub struct Sites { pub rifts: Vec<Vec3>, pub food: Vec<FoodSpot>, pub tanks: Vec<TankSpot>, /// brine works: middle on the ground and yaw
    pub works: Vec<(Vec3, f32)>, /// round brine pools that a place on the island draws itself, middle on the ground
    pub ponds: Vec<Vec3>, pub lines: Vec<crate::LineSpot>, /// good fishing spots on the surface; rod racks with their yaw, front away from the water
    pub ripples: Vec<Vec3>, pub racks: Vec<(Vec3, f32)>, /// objects a fuel blast leaves standing: the canopies over the pumps
    pub spare: Vec<u32>, /// the parts of a broken roof exist, so roofs may come down
    pub falls: bool, /// buried caches with the yaw of their stake
    pub caches: Vec<(Vec3, f32)>, /// trampolines and blowholes
    pub springs: Vec<crate::launch::SpringSpot>, /// driftwood fires with their yaw
    pub fires: Vec<(Vec3, f32)>, pub barrels: Vec<crate::barrel::BarrelSpot>, /// leaf heaps, wherever the island has their mesh
    pub heaps: Vec<crate::heap::Heap>, /// the Squall Table
    pub table: Option<crate::table::TableSpot> }
/// `object` = the world object this tank takes the place of.
#[derive(Clone, Copy, Debug)]
pub struct TankSpot { pub kind: crate::TankKind, pub pos: Vec3, pub rot: Quat, pub object: Option<u32> }

/// Most clusters per kind on the island, and the least distance between two of them (metres).
const CLUSTERS: [(Food, usize, f32); 4] = [(Food::Apple, 70, 13.0), (Food::Saltberry, 55, 42.0), (Food::Tincap, 60, 38.0), (Food::Cabbage, 26, 24.0)];
const TREE: f32 = 12.0;
const TN: i32 = (2.0 * WORLD_HALF / TREE) as i32 + 1;

/// What planning needs to know about the island.
struct Land<'a> { w: &'a WorldData, phys: &'a PhysWorld, /// (place, leafy, crown radius) of trees by 12 m cell
    trees: Vec<Vec<(Vec2, bool, f32)>>, /// everything green that stands taller than a person, same cells: (place, radius, height of its top)
    crowns: Vec<Vec<(Vec2, f32, f32)>>, /// bushes and ferns, which have no colliders: (place, radius)
    low: Vec<Vec<(Vec2, f32)>>, /// every way into a house
    doors: Vec<Vec3>, /// lamps of the runway
    runway: Vec<Vec3>, crops: pal_core::crops::CropMap, buf: Vec<Contact> }
impl Land<'_> {
    fn h(&self, p: Vec2) -> f32 { self.phys.ground(p.x, p.y) }
    fn wet(&self, p: Vec2) -> bool { let h = self.h(p); h < 0.25 || self.w.water.iter().any(|b| (p - b.center).abs().cmplt(b.half).all() && b.level + 0.1 > h) }
    /// Surface of the water at a point, if it is under water.
    fn level(&self, p: Vec2) -> Option<f32> { let h = self.h(p); self.w.water.iter().filter(|b| (p - b.center).abs().cmplt(b.half).all()).map(|b| b.level).chain([0.0]).filter(|l| *l > h).reduce(f32::max) }
    fn slope(&self, p: Vec2) -> f32 { let n = self.phys.hf.normal(p.x, p.y); (1.0 - n.y * n.y).max(0.0).sqrt() / n.y.max(0.05) }
    /// (splat_a, splat_b) at a point, zero when the world has none (tests).
    fn splat(&self, p: Vec2) -> ([u8; 4], [u8; 4]) {
        let t = &self.w.terrain; let q = ((p - t.hf.origin) / t.hf.spacing).round().clamp(Vec2::ZERO, Vec2::splat(t.hf.n as f32 - 1.0)); let i = q.y as usize * t.hf.n + q.x as usize;
        (t.splat_a.get(i).copied().unwrap_or([0; 4]), t.splat_b.get(i).copied().unwrap_or([0; 4]))
    }
    fn trees_near(&self, p: Vec2, r: f32) -> impl Iterator<Item = &(Vec2, bool, f32)> {
        let c = |v: f32| (((v + WORLD_HALF) / TREE) as i32).clamp(0, TN - 1); let (a, b) = ((c(p.x - r), c(p.y - r)), (c(p.x + r), c(p.y + r)));
        (a.1..=b.1).flat_map(move |z| (a.0..=b.0).map(move |x| (z * TN + x) as usize)).flat_map(move |k| self.trees[k].iter()).filter(move |t| t.0.distance_squared(p) < r * r)
    }
    /// A small thing can lie here: dry, gentle, and nothing solid within `r` or just above.
    fn open(&mut self, p: Vec2, r: f32) -> Option<Vec3> {
        if p.abs().max_element() > WORLD_HALF - 30.0 || self.wet(p) || self.slope(p) > 0.55 { return None }
        let (_, b) = self.splat(p); if b[2] > 90 || b[1] > 80 { return None } // no food on the road or in the snow
        self.clear(p, r)
    }
    /// Nothing solid in an upright capsule.
    fn air(&mut self, lo: Vec3, hi: Vec3, r: f32) -> bool { let mut buf = std::mem::take(&mut self.buf); self.phys.capsule_contacts(lo, hi, r, &mut buf, |o| o == Owner::Terrain); let ok = buf.is_empty(); self.buf = buf; ok }
    /// Room for a post and the people who come and go there: open ground, off the road.
    fn foot(&mut self, p: Vec2) -> Option<Vec3> { if p.abs().max_element() > WORLD_HALF - 40.0 || self.slope(p) > 0.32 || self.trees_near(p, 6.0).next().is_some() || self.splat(p).1[2] > 90 { return None } self.clear(p, 1.6) }
    /// Would leaves fill the picture of somebody hanging from a cable at `c`? No collider tells, so by size: 2 m beside the crown and a little below the feet stay free.
    fn leaves(&self, c: Vec3) -> bool {
        let p = xz(c); let k = |v: f32| (((v + WORLD_HALF) / TREE) as i32).clamp(0, TN - 1); let r = 14.0; let (a, b) = ((k(p.x - r), k(p.y - r)), (k(p.x + r), k(p.y + r)));
        (a.1..=b.1).any(|z| (a.0..=b.0).any(|x| self.crowns[(z * TN + x) as usize].iter().any(|t| t.2 > c.y - crate::line::HANG - 0.3 && t.0.distance_squared(p) < (t.1 + 2.0) * (t.1 + 2.0))))
    }
    /// Free air for cable and rider all the way.
    fn span(&mut self, a: Vec3, b: Vec3) -> bool {
        let (len, sag) = (a.distance(b), crate::line::sag(a, b)); let n = (len / 0.8) as i32; let deck = a.y - self.h(xz(a)) > 2.0; let at = |i: i32| crate::line::cable(a, b, sag, i as f32 / n as f32);
        // cheap checks for the whole way first
        for i in 3..n - 2 { let c = at(i); let h = c.y - self.h(xz(c)); if h < 3.2 { return false } }
        for i in (0..=n).step_by(3) { if self.leaves(at(i)) { return false } }
        for i in 1..n { let c = at(i); if (i as f32) < crate::line::END / 0.8 && !deck { continue } let near = deck && (i as f32) * 0.8 < 9.0; let r = if near { 0.37 } else { 0.5 }; if !self.air(c - Vec3::Y * (crate::line::HANG - r - if near { 0.02 } else { 0.0 }), c, r) { return false } }
        true
    }
    /// Something people do not expect here is in nobody's way: not on a road or its edge, not before a door, not where planes park and roll, not on top of loot.
    fn aside(&self, q: Vec3) -> bool {
        (0..8).all(|k| self.splat(xz(q) + Vec2::from_angle(k as f32 * 0.785) * 2.5).1[2] <= 60) && self.doors.iter().all(|d| (d.y - q.y).abs() > 3.5 || xz(*d - q).length_squared() > DOOR * DOOR) && self.runway.iter().all(|d| xz(*d - q).length_squared() > RUNWAY * RUNWAY) && self.w.loot.iter().all(|l| l.pos.distance_squared(q) > 9.0)
    }
    /// Hidden in a bush, a fern or a standing crop.
    fn hidden(&self, p: Vec2, r: f32) -> bool {
        let k = |v: f32| (((v + WORLD_HALF) / TREE) as i32).clamp(0, TN - 1); let d = r + 3.0; let (a, b) = ((k(p.x - d), k(p.y - d)), (k(p.x + d), k(p.y + d)));
        self.crops.height(p) > 0.4 || (a.1..=b.1).any(|z| (a.0..=b.0).any(|x| self.low[(z * TN + x) as usize].iter().any(|t| t.0.distance_squared(p) < (t.1 * 0.9 + r) * (t.1 * 0.9 + r))))
    }
    /// Dry, level enough to stand something on, in the open, and nothing solid within `r`.
    fn clear(&mut self, p: Vec2, r: f32) -> Option<Vec3> {
        if self.wet(p) || self.slope(p) > 0.55 || self.hidden(p, r.min(1.2)) { return None }
        let q = vec3(p.x, self.h(p), p.y); let mut buf = std::mem::take(&mut self.buf); self.phys.capsule_contacts(q + Vec3::Y * (r + 0.15), q + Vec3::Y * 1.7, r, &mut buf, |o| o == Owner::Terrain); let ok = buf.is_empty(); self.buf = buf;
        ok.then_some(q)
    }
}
/// Metres kept free around every way into a house.
const DOOR: f32 = 6.0;
/// And around the lamps along the runway: the planes stand 17 m from its middle.
const RUNWAY: f32 = 32.0;
fn is_way_in(mesh: &str) -> bool { let n = mesh.split('.').next().unwrap_or(mesh); ["wall_door", "wall_wide", "shutter_front", "water_door", "shell_door", "shell_wide", "door_glazed", "stairs_ext", "porch"].iter().any(|d| n.ends_with(d)) }
/// Keeps clusters apart.
struct Spread { d: f32, max: usize, v: Vec<Vec2> }
impl Spread { fn take(&mut self, p: Vec2) -> bool { if self.v.len() >= self.max || self.v.iter().any(|q| q.distance_squared(p) < self.d * self.d) { return false } self.v.push(p); true } }

impl Sites {
    pub fn plan(w: &WorldData, reg: &MeshRegistry, phys: &PhysWorld, seed: u64) -> Sites { Self::plan_for(w, reg, phys, seed, Some(seed)) }
    /// For matches against other people: everything one may know follows from `seed`; the buried caches follow from `secret`, and a machine that does not get it plans none.
    pub fn plan_for(w: &WorldData, reg: &MeshRegistry, phys: &PhysWorld, seed: u64, secret: Option<u64>) -> Sites {
        let mut l = Land { w, phys, trees: vec![vec![]; (TN * TN) as usize], crowns: vec![vec![]; (TN * TN) as usize], low: vec![vec![]; (TN * TN) as usize], doors: w.objects.iter().filter(|o| reg.meshes.get(o.mesh.0 as usize).is_some_and(|m| is_way_in(&m.name))).map(|o| o.pos).collect(), runway: w.objects.iter().filter(|o| reg.meshes.get(o.mesh.0 as usize).is_some_and(|m| m.name == "plain/runway_lamp")).map(|o| o.pos).collect(), crops: pal_core::crops::CropMap::new(w, reg), buf: vec![] };
        let c = |v: f32| (((v + WORLD_HALF) / TREE) as i32).clamp(0, TN - 1);
        for o in &w.objects { let Some(m) = reg.meshes.get(o.mesh.0 as usize) else { continue }; let Some(n) = m.name.strip_prefix("nature/") else { continue };
            let (r, top) = ((m.max.x - m.min.x).max(m.max.z - m.min.z) * 0.5 * o.scale, m.max.y * o.scale); if top > 2.5 && !["rock", "cliff", "arch", "sea_stack"].iter().any(|k| n.starts_with(k)) { l.crowns[(c(o.pos.z) * TN + c(o.pos.x)) as usize].push((xz(o.pos), r, o.pos.y + top)) }
            if n.starts_with("bush") || n.starts_with("fern") { l.low[(c(o.pos.z) * TN + c(o.pos.x)) as usize].push((xz(o.pos), r)) }
            let leafy = n.starts_with("oak_") && !n.contains("snow") || n.starts_with("maple"); if leafy || n.starts_with("pine") || n.starts_with("birch") { l.trees[(c(o.pos.z) * TN + c(o.pos.x)) as usize].push((xz(o.pos), leafy, (m.max.x - m.min.x) * 0.5 * o.scale)) } }
        let ponds = reg.get("south/salt_pool").map_or_else(Vec::new, |m| w.objects.iter().filter(|o| o.mesh == m).map(|o| o.pos).collect());
        let mut s = Sites { ponds, heaps: crate::heap::find(w, reg), table: crate::table::TableSpot::find(w, reg), ..Default::default() }; let mut rng = Rng::new(seed ^ 0xF00D); s.food(&mut l, &mut rng); s.tanks(&mut l, reg, &mut rng); s.works(&mut l); s.lines(&mut l, reg); if crate::kinds::LIVE { s.water(&mut l, reg, &mut rng) } if crate::launch::PLACED { s.flue(w, reg); s.springs(&mut l, &mut rng) } if crate::fire::PLACED { s.fires(&mut l, &mut rng) } if crate::barrel::PLACED { s.barrels(&mut l, reg, &mut rng) }
        // Public seed, separate stream so neither pickups nor hidden caches move.
        let mut sky = Rng::new(seed ^ 0x5A17);
        for _ in 0..1600 {
            if s.rifts.len() == 26 { break }
            let p = sky.in_disc() * (WORLD_HALF - 90.0);
            if l.wet(p) || s.rifts.iter().any(|q| xz(*q).distance_squared(p) < 185.0 * 185.0) { continue }
            let Some(q) = l.foot(p) else { continue };
            if l.aside(q) && l.air(q + Vec3::Y * 2.0, q + Vec3::Y * 9.0, 1.8)
                && !s.springs.iter().any(|d| d.pos.distance_squared(q) < 225.0)
                && !s.fires.iter().any(|d| d.0.distance_squared(q) < 36.0) {
                s.rifts.push(q);
            }
        }
        // last, and nothing above may look at them
        if let Some(k) = secret { s.caches(&mut l, &mut Rng::new(k ^ 0xCAC4E)) }
        let roof = reg.get("clutter/gas_canopy"); s.spare = w.objects.iter().enumerate().filter(|(_, o)| Some(o.mesh) == roof).map(|(i, _)| i as u32).collect(); s.falls = [crate::models::ROOF, crate::models::FRAME].iter().all(|k| reg.get(crate::models::NAMES[*k]).is_some()); s
    }
    /// Every pump the World lead put down becomes a live one; each group gets a few drums, close enough to go up with it, off the driving lane.
    fn tanks(&mut self, l: &mut Land, reg: &MeshRegistry, rng: &mut Rng) {
        use crate::TankKind::*; let pump = reg.get("clutter/gas_pump"); let mut groups: Vec<(Vec3, f32)> = vec![];
        for (i, o) in l.w.objects.iter().enumerate() { if Some(o.mesh) != pump { continue } self.tanks.push(TankSpot { kind: Pump, pos: o.pos, rot: o.rot, object: Some(i as u32) });
            match groups.iter_mut().find(|g| g.0.distance(o.pos) < 14.0) { Some(g) => g.0 = (g.0 * g.1 + o.pos) / (g.1 + 1.0), None => groups.push((o.pos, 1.0)) } if let Some(g) = groups.iter_mut().find(|g| g.0.distance(o.pos) < 14.0) { g.1 += 1.0 } }
        for (g, _) in groups { let a0 = rng.f() * 6.283;
            // the first direction with room for a cluster of three, 5 to 7.5 m out
            for k in 0..24 { let a = a0 + k as f32 * 2.4; let c = xz(g) + Vec2::from_angle(a) * rng.range(5.0, 7.5); let q = [vec2(0.0, 0.0), vec2(0.72, 0.1), vec2(0.3, 0.68)].map(|o| c + Vec2::from_angle(a).rotate(o));
                let v: Vec<Vec3> = q.iter().filter_map(|p| l.clear(*p, 0.42)).collect(); if v.len() == 3 { for p in v { self.tanks.push(TankSpot { kind: Drum, pos: p, rot: Quat::from_rotation_y(rng.f() * 6.283), object: None }) } break } } }
    }
    /// The clearing World keeps free for us east of the co-op: 40 x 30 m around this offset. If it is ever built over or no longer flat, there are no works
    /// rather than broken ones (the `island` example says so).
    fn works(&mut self, l: &mut Land) {
        let Some(c) = l.w.pois.iter().find(|p| p.name.starts_with("Glasswort")).map(|p| p.pos + vec2(85.0, -30.0)) else { return }; let y = l.h(c);
        for i in -9..=9 { for j in -6..=6 { let p = c + vec2(i as f32, j as f32) * 2.0; if (l.h(p) - y).abs() > 0.12 || l.clear(p, 0.6).is_none() { return } } }
        self.food.retain(|f| (xz(f.pos) - c).abs().cmpgt(vec2(21.0, 16.0)).any()); self.works.push((vec3(c.x, y, c.y), 0.0));
    }
    /// Cargo lines: from decks of cranes and towers first, then down from high ground. Every one is checked for free air along the whole way.
    /// The city's tower crane has a platform at the end of its walk, to both sides of the jib: from there, through the gate in its rail, the longest way down that is free. It counts before all others,
    /// for a fall from up there is deadly and the Squall waits for nobody.
    fn off_the_crane(l: &mut Land, reg: &MeshRegistry) -> Option<(f32, crate::LineSpot)> {
        let m = reg.get("crane/jib")?; let i = l.w.objects.iter().position(|o| o.mesh == m)?; let (pos, rot) = (l.w.objects[i].pos, l.w.objects[i].rot); let mut best: Option<(f32, crate::LineSpot)> = None;
        for side in [1.0f32, -1.0] { let a = pos + rot * vec3(1.55 * side, 36.35, -20.65); let out = xz(rot * Vec3::X * side);
            for k in 0..72 { let d = Vec2::from_angle(k as f32 / 72.0 * std::f32::consts::TAU); if out.dot(d) < 0.6 { continue }
                for len in [70.0, 80.0, 92.0, 105.0, 118.0, 130.0, 145.0, 160.0] { let score = 1000.0 + len; if best.is_some_and(|b| b.0 >= score) { continue } let Some(b) = l.foot(xz(a) + d * len) else { continue }; if a.y - b.y > 0.08 * len && l.span(a, b) { best = Some((score, crate::LineSpot { a, b, on: [Some(i as u32), None] })) } } } }
        best
    }
    fn lines(&mut self, l: &mut Land, reg: &MeshRegistry) {
        use crate::LineSpot; const GAP: f32 = 130.0; let mut found: Vec<(f32, LineSpot)> = vec![]; let turn = |k: i32, n: i32| Vec2::from_angle(k as f32 / n as f32 * std::f32::consts::TAU);
        // with the height of the deck people come out on, never a landing of the stairs; on small copies the stairs are too narrow to climb
        for (name, kind, deck_y) in [("crane", 200.0, 8.6), ("lighthouse", 180.0, 20.0), ("clock_tower", 140.0, 14.4), ("water_tower", 120.0, 9.2)] { let Some(m) = reg.get(&format!("clutter/{name}")) else { continue };
            for i in 0..l.w.objects.len() { let o = &l.w.objects[i]; if o.mesh != m || o.scale < 0.8 { continue } let (c, g) = (o.pos, l.h(xz(o.pos))); let own = Owner::Object(i as u32); let mut deck: Vec<Vec3> = vec![];
                for x in -10..=10 { for z in -10..=10 { let p = xz(c) + vec2(x as f32, z as f32) * 0.8; let mut top = g + 60.0;
                    // every storey: a flat metre with room for a post and a person
                    for _ in 0..6 { let Some(h) = l.phys.raycast(vec3(p.x, top, p.y), Vec3::NEG_Y, (top - g - 4.0).max(0.1), |_| false) else { break }; top = h.pos.y - 0.3; if top < g + 4.5 { break } if h.owner != own || h.nrm.y < 0.98 || ((h.pos.y - c.y) / o.scale - deck_y).abs() > 0.3 { continue }
                        let flat = [(0.4, 0.4), (-0.4, 0.4), (0.4, -0.4), (-0.4, -0.4)].iter().all(|q| l.phys.raycast(h.pos + vec3(q.0, 0.5, q.1), Vec3::NEG_Y, 0.8, |_| false).is_some_and(|r| (r.pos.y - h.pos.y).abs() < 0.06)); if flat && l.air(h.pos + Vec3::Y * 0.6, h.pos + Vec3::Y * 4.0, 0.4) { deck.push(h.pos) } } } }
                let mut best: Option<(f32, LineSpot)> = None;
                for k in 0..72 { let d = turn(k, 72); for len in [60.0, 70.0, 80.0, 92.0, 105.0, 118.0, 130.0, 145.0, 160.0] { let score = len + kind; if best.is_some_and(|b| b.0 >= score) { continue } let Some(b) = l.foot(xz(c) + d * len) else { continue };
                    let mut v: Vec<Vec3> = deck.iter().copied().filter(|p| p.y - b.y > 0.08 * len && [0.8, 1.5].iter().all(|r| { let q = *p + vec3(d.x, 0.0, d.y) * *r; l.phys.raycast(q + Vec3::Y * 0.5, Vec3::NEG_Y, 0.7, |_| false).is_some_and(|h| (h.pos.y - p.y).abs() < 0.35) })).collect(); v.sort_by(|p, q| xz(*q).dot(d).total_cmp(&xz(*p).dot(d))); if let Some(a) = v.into_iter().take(12).find(|a| l.span(*a, b)) { best = Some((score, LineSpot { a, b, on: [Some(i as u32), None] })) } } }
                found.extend(best) } }
        found.extend(Self::off_the_crane(l, reg));
        let n = (WORLD_HALF / 24.0) as i32;
        for x in -n..=n { for z in -n..=n { let p = vec2(x as f32, z as f32) * 24.0; if l.h(p) < 10.0 { continue } let Some(a) = l.foot(p) else { continue }; let mut best = 0.0; let mut spot = None;
            for k in 0..16 { for len in [70.0, 100.0, 130.0, 150.0] { let q = p + turn(k, 16) * len; let drop = a.y - l.h(q); if !(0.09 * len..46.0).contains(&drop) || len + drop * 1.5 <= best { continue } let Some(b) = l.foot(q) else { continue }; if l.span(a, b) { best = len + drop * 1.5; spot = Some(LineSpot { a, b, on: [None; 2] }) } } }
            if let Some(s) = spot { let home = l.w.pois.iter().map(|q| (q.pos.distance(xz(s.b)) - q.radius).max(0.0)).fold(f32::MAX, f32::min); found.push((best - home.min(400.0) * 0.4, s)) } } }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        // half from towers and cranes, half from cliffs and hills
        for (deck, max) in [(true, 7), (false, 14)] { for (_, s) in found.iter().filter(|f| f.1.on[0].is_some() == deck) { if self.lines.len() >= max { break } let m = xz(s.a + s.b) * 0.5; if self.lines.iter().all(|o| (xz(o.a + o.b) * 0.5).distance(m) > GAP) { self.lines.push(*s) } } }
        let v = &self.lines; self.food.retain(|f| v.iter().all(|s| f.pos.distance(s.a).min(f.pos.distance(s.b)) > 2.5));
    }
    /// Ripples a short cast from a dry, open place to stand, first where people live and where docks are; racks of rods beside the best of those places.
    fn water(&mut self, l: &mut Land, reg: &MeshRegistry, rng: &mut Rng) {
        let dock = reg.get("clutter/dock"); let docks: Vec<Vec2> = l.w.objects.iter().filter(|o| Some(o.mesh) == dock).map(|o| xz(o.pos)).collect(); let mut found: Vec<(f32, Vec3, Vec3)> = vec![];
        for _ in 0..40000 { let p = vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (WORLD_HALF - 60.0); let Some(w) = l.level(p) else { continue }; if !(0.4..9.0).contains(&(w - l.h(p))) { continue }
            let mut stand: Option<(f32, Vec3)> = None;
            for k in 0..12 { let d = Vec2::from_angle(k as f32 * 0.5236); for r in [6.0, 8.0, 10.0, 12.0, 13.5] { let q = p + d * r; if l.wet(q) { continue } let h = l.h(q); if !(0.05..2.6).contains(&(h - w)) || l.slope(q) > 0.45 { break } if stand.is_some_and(|s| s.0 <= r) { break }
                let Some(q) = l.clear(q, 0.6) else { break }; if l.phys.line_clear(q + Vec3::Y * 1.7, vec3(p.x, w + 0.4, p.y), |o| o == Owner::Terrain) { stand = Some((r, q)) } break } }
            let Some((_, q)) = stand else { continue }; let home = l.w.pois.iter().map(|o| (o.pos.distance(p) - o.radius).max(0.0)).chain(docks.iter().map(|d| (d.distance(p) - 15.0).max(0.0) * 0.6)).fold(400.0f32, f32::min); found.push((home + rng.f() * 90.0, vec3(p.x, w, p.y), q)) }
        found.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut s = Spread { d: 75.0, max: 64, v: vec![] }; let mut r = Spread { d: 130.0, max: 28, v: vec![] };
        for (_, p, q) in found { if !s.take(xz(p)) { continue } self.ripples.push(p);
            // the rack stands a few steps back from the water, to one side
            let back = xz(q - p).normalize_or(Vec2::X); for (b, a) in [(1.6, 2.2), (1.6, -2.2), (2.8, 0.0), (3.2, 2.6), (3.2, -2.6), (0.6, 3.0), (0.6, -3.0)] { let c = xz(q) + back * b + back.perp() * a; if l.slope(c) > 0.2 || (l.h(c) - q.y).abs() > 1.0 { continue } let Some(c) = l.clear(c, 0.9) else { continue }; if r.take(xz(c)) { self.racks.push((c, dir_to_yaw_pitch(vec3(back.x, 0.0, back.y)).0)) } break } }
        let v = &self.racks; self.food.retain(|f| v.iter().all(|s| f.pos.distance(s.0) > 1.6));
    }
    /// Out in the open between the places, where a walk otherwise brings nothing: 40 to 260 m from the edge of the nearest one.
    fn caches(&mut self, l: &mut Land, rng: &mut Rng) {
        let mut s = Spread { d: 170.0, max: 26, v: vec![] };
        for _ in 0..6000 { if s.v.len() >= s.max { break } let p = vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (WORLD_HALF - 70.0); let home = l.w.pois.iter().map(|q| q.pos.distance(p) - q.radius).fold(f32::MAX, f32::min); if !(40.0..260.0).contains(&home) || l.slope(p) > 0.28 || l.trees_near(p, 3.5).count() > 0 { continue }
            let Some(q) = l.clear(p, 0.9) else { continue }; if self.food.iter().any(|f| f.pos.distance(q) < 2.0) || self.lines.iter().any(|f| f.a.distance(q).min(f.b.distance(q)) < 4.0) || self.racks.iter().any(|f| f.0.distance(q) < 4.0) || self.tanks.iter().any(|f| f.pos.distance(q) < 4.0) || self.springs.iter().any(|f| f.pos.distance(q) < 5.0) || self.fires.iter().any(|f| f.0.distance(q) < 4.0) || self.barrels.iter().any(|f| f.pos.distance(q) < 4.0) { continue }
            if s.take(p) { self.caches.push((q, rng.f() * 6.283)) } }
    }
    /// Fires where people would camp: on level ground outside the places, not far from one, with an open sky.
    fn fires(&mut self, l: &mut Land, rng: &mut Rng) {
        let mut s = Spread { d: 190.0, max: 20, v: vec![] };
        for _ in 0..8000 { if s.v.len() >= s.max { break } let p = vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (WORLD_HALF - 60.0); let home = l.w.pois.iter().map(|q| q.pos.distance(p) - q.radius).fold(f32::MAX, f32::min); if !(8.0..220.0).contains(&home) || l.slope(p) > 0.09 || l.trees_near(p, 3.0).next().is_some() { continue }
            let Some(q) = l.clear(p, 1.7) else { continue }; if q.y < 1.0 || !l.aside(q) || !l.air(q + Vec3::Y * 1.5, q + Vec3::Y * 12.0, 0.8) || self.food.iter().any(|f| f.pos.distance(q) < 2.5) || self.lines.iter().any(|f| f.a.distance(q).min(f.b.distance(q)) < 5.0) || self.racks.iter().any(|f| f.0.distance(q) < 4.0) || self.tanks.iter().any(|f| f.pos.distance(q) < 12.0) || self.springs.iter().any(|f| f.pos.distance(q) < 6.0) || self.works.iter().any(|f| f.0.distance(q) < 26.0) { continue }
            if s.take(p) { self.fires.push((q, rng.f() * 6.283)) } }
    }
    /// Barrels where somebody would stand at night: among the containers of port and salvage yards, at road blocks and road works, building sites, under bridges.
    /// Not on a beach, which has its driftwood, and well away from fuel, hay and canvas.
    fn barrels(&mut self, l: &mut Land, reg: &MeshRegistry, rng: &mut Rng) {
        const WORK: [&str; 12] = ["clutter/shipping_container", "clutter/container_open", "clutter/barrier_road", "clutter/traffic_cone", "clutter/bridge_segment", "clutter/crane", "city/hoarding", "plain/sandbags", "plain/guard_post", "plain/gate_block", "north/brick_stack", "lantern/hand_crane"]; const BURNS: [&str; 9] = ["clutter/gas_pump", "clutter/hay_", "clutter/tent", "clutter/log_pile", "farm/rick", "farm/stook", "farm/hay_cart", "plain/fuel_store", "plain/balloon"];
        let find = |list: &[&str]| -> Vec<Vec3> { l.w.objects.iter().filter(|o| reg.meshes.get(o.mesh.0 as usize).is_some_and(|m| list.iter().any(|n| m.name.starts_with(n)))).map(|o| o.pos).collect() }; let (mut work, burns) = (find(&WORK), find(&BURNS)); for i in (1..work.len()).rev() { work.swap(i, rng.below(i + 1)) }
        let mut s = Spread { d: 55.0, max: 26, v: vec![] };
        for w in work { if s.v.len() >= s.max { break } if s.v.iter().any(|q| q.distance(xz(w)) < s.d - 7.0) { continue }
            for _ in 0..24 { let p = xz(w) + Vec2::from_angle(rng.f() * 6.283) * rng.range(2.6, 7.0); if l.slope(p) > 0.1 || l.splat(p).0[3] > 110 || l.trees_near(p, 3.0).next().is_some() { continue }
                let Some(q) = l.clear(p, 1.7) else { continue }; if q.y < 1.0 || !l.aside(q) || !l.air(q + Vec3::Y * 1.5, q + Vec3::Y * 3.6, 0.6) || burns.iter().any(|b| b.distance(q) < 6.0) || self.tanks.iter().any(|f| f.pos.distance(q) < 6.0) || self.food.iter().any(|f| f.pos.distance(q) < 2.5) || self.lines.iter().any(|f| f.a.distance(q).min(f.b.distance(q)) < 5.0) || self.racks.iter().any(|f| f.0.distance(q) < 4.0) || self.springs.iter().any(|f| f.pos.distance(q) < 6.0) || self.fires.iter().any(|f| f.0.distance(q) < 25.0) || self.works.iter().any(|f| f.0.distance(q) < 26.0) { continue }
                if s.take(p) { let lit = self.barrels.len() % 8 != 5; self.barrels.push(crate::barrel::BarrelSpot { pos: q, yaw: rng.f() * 6.283, lit }); break } } }
    }
    /// Trampolines on open flat ground beside houses, one or two to a place with a name; blowholes on low shore.
    /// The updraught stands wherever the island has the crown of the Long Flue.
    fn flue(&mut self, w: &WorldData, reg: &MeshRegistry) {
        use crate::launch::*; let Some(m) = reg.get("north/flue_crown") else { return }; for o in w.objects.iter().filter(|o| o.mesh == m) { let x = o.rot * Vec3::X; self.springs.push(SpringSpot { kind: Spring::Flue, pos: o.pos + o.rot * FLUE_MID, yaw: (-x.z).atan2(x.x) }) }
    }
    fn springs(&mut self, l: &mut Land, rng: &mut Rng) {
        use crate::launch::*; let v = |s: &Sites, q: Vec3, d: f32| !(s.food.iter().any(|f| f.pos.distance(q) < d) || s.lines.iter().any(|f| f.a.distance(q).min(f.b.distance(q)) < d + 2.0) || s.racks.iter().any(|f| f.0.distance(q) < d) || s.tanks.iter().any(|f| f.pos.distance(q) < d + 3.0) || s.works.iter().any(|f| f.0.distance(q) < 26.0) || s.springs.iter().any(|f| f.pos.distance(q) < 45.0));
        for i in 0..l.w.pois.len() { let (c, r) = (l.w.pois[i].pos, l.w.pois[i].radius); if !l.w.pois[i].named { continue } let mut n = 0; for _ in 0..120 { if n >= 1 + (r > 80.0) as i32 { break } let p = c + rng.in_disc() * r; if l.slope(p) > 0.05 || l.splat(p).1[2] > 60 || l.trees_near(p, 5.0).next().is_some() { continue }
            let Some(q) = l.clear(p, 2.1) else { continue }; if q.y < 1.5 || !l.aside(q) || !v(self, q, 3.0) || !l.air(q + Vec3::Y * 2.0, q + Vec3::Y * 14.0, 1.2) { continue } self.springs.push(SpringSpot { kind: Spring::Trampoline, pos: q, yaw: rng.f() * 6.283 }); n += 1 } }
        let mut s = Spread { d: 220.0, max: 9, v: vec![] };
        // right at the water, where a jet of it explains itself, on sand or rock and where nothing tall hides it; a green bank or farther up the shore only if there are too few such places
        for (near, bare, tries) in [(6.0f32, true, 60000), (6.0, false, 30000), (10.0, false, 20000)] { for _ in 0..tries { if s.v.len() >= s.max { break } let p = vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (WORLD_HALF - 50.0); if l.h(p) < 0.6 || l.slope(p) > 0.16 { continue }
            let Some(w) = (0..8).filter_map(|k| l.level(p + Vec2::from_angle(k as f32 * 0.785) * near)).reduce(f32::max) else { continue }; if !(0.35..2.2).contains(&(l.h(p) - w)) { continue } let (a, b) = l.splat(p); if bare && a[3].max(b[0]) < 110 { continue }
            if (0..16).any(|k| l.crops.height(p + Vec2::from_angle(k as f32 * 0.785) * if k < 8 { 3.5 } else { 7.0 }) > 0.4) { continue }
            let Some(q) = l.clear(p, 1.8) else { continue }; if !l.aside(q) || !v(self, q, 4.0) || !l.air(q + Vec3::Y * 2.0, q + Vec3::Y * 26.0, 1.5) || !s.take(p) { continue } self.springs.push(SpringSpot { kind: Spring::Blowhole, pos: q, yaw: rng.f() * 6.283 }) } }
    }
    fn food(&mut self, l: &mut Land, rng: &mut Rng) {
        let spread = |k: Food| { let c = CLUSTERS[k as usize]; Spread { d: c.2, max: c.1, v: vec![] } };
        // apples: leafy trees that stand free enough for light, first those near fields and houses (somebody planted them)
        let mut s = spread(Food::Apple); let mut cand: Vec<(f32, Vec2, f32)> = vec![];
        for t in l.trees.iter().flatten().filter(|t| t.1) { let near = l.trees_near(t.0, 9.0).count(); let (_, b) = l.splat(t.0 + vec2(14.0, 0.0)); let home = l.w.pois.iter().map(|p| p.pos.distance(t.0) - p.radius).fold(f32::MAX, f32::min);
            if near <= 6 { cand.push((rng.f() + home.clamp(0.0, 200.0) / 120.0 + near as f32 * 0.08 - (b[3] > 100) as u8 as f32, t.0, t.2)) } }
        cand.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, p, crown) in cand { if s.v.len() >= s.max { break } if !s.take(p) { continue }
            let want = 3 + rng.below(3); let mut n = 0; for _ in 0..16 { if n >= want { break } let a = rng.f() * 6.283; let d = rng.range(0.35, 0.9) * crown.clamp(1.6, 4.0);
                // the wind blows toward +X: more lie on that side
                let q = p + vec2(a.cos() * d + 0.5, a.sin() * d); if self.lay(l, rng, Food::Apple, q, 0.55, 0.1) { n += 1 } }
            if n == 0 { s.v.pop(); } }
        // tincaps: arcs on the shady (north) side of trunks in close woods
        let mut s = spread(Food::Tincap);
        for _ in 0..9000 { if s.v.len() >= s.max { break } let k = rng.below(l.trees.len()); let Some(t) = l.trees[k].first().copied() else { continue }; if l.trees_near(t.0, 12.0).count() < 6 || !s.take(t.0) { continue }
            let (a0, mut n) = (-1.57 + rng.range(-0.5, 0.5), 0); for i in 0..rng.below(2) + 3 { let a = a0 + (i as f32 - 1.5) * 0.5 + rng.range(-0.12, 0.12); let d = rng.range(1.0, 1.5); if self.lay(l, rng, Food::Tincap, t.0 + Vec2::from_angle(a) * d, 0.4, 0.1) { n += 1 } }
            if n == 0 { s.v.pop(); } }
        // saltberries: low scrub just above the tide line
        let mut s = spread(Food::Saltberry);
        for _ in 0..60000 { if s.v.len() >= s.max { break } let p = vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (WORLD_HALF - 40.0); let h = l.h(p); if !(1.2..7.0).contains(&h) || l.slope(p) > 0.4 { continue }
            if !(0..8).any(|k| l.h(p + Vec2::from_angle(k as f32 * 0.785) * 30.0) < -0.3) || !s.take(p) { continue }
            let mut n = 0; for _ in 0..9 { if n >= 3 { break } let q = p + rng.in_disc() * 2.6; if self.lay(l, rng, Food::Saltberry, q, 0.9, 0.35) { n += 1 } } if n == 0 { s.v.pop(); } }
        // cabbages: the end of a row in ploughed fields
        let mut s = spread(Food::Cabbage); let farm = |l: &Land, p: Vec2| l.splat(p).1[3] > 170;
        for _ in 0..60000 { if s.v.len() >= s.max { break } let p = vec2(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * (WORLD_HALF - 40.0); if !farm(l, p) || !s.take(p) { continue }
            let mut n = 0; for i in 0..6 { let q = p + vec2((i % 3) as f32 * 0.95, (i / 3) as f32 * 1.3) + rng.in_disc() * 0.1; if rng.chance(0.75) && farm(l, q) && self.lay(l, rng, Food::Cabbage, q, 0.7, 0.3) { n += 1 } } if n == 0 { s.v.pop(); } }
    }
    fn lay(&mut self, l: &mut Land, rng: &mut Rng, food: Food, p: Vec2, gap: f32, r: f32) -> bool {
        if self.food.iter().rev().take(12).any(|f| xz(f.pos).distance_squared(p) < gap * gap) { return false }
        let Some(pos) = l.open(p, r) else { return false }; self.food.push(FoodSpot { food, pos, yaw: rng.f() * 6.283, scale: rng.range(0.92, 1.12) }); true
    }
}
