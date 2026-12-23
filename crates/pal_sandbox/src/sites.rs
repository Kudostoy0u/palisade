//! Placement: reads the finished island and decides where sandbox things go. Works from what stands there (trees, fields, shores), so it follows the
//! World lead's layout without any list to keep in step.
use crate::xz;
use pal_core::phys::*;
use pal_core::{math::*, *};

#[derive(Clone, Copy, Debug)]
pub struct FoodSpot { pub food: Food, pub pos: Vec3, pub yaw: f32, pub scale: f32 }
#[derive(Clone, Debug, Default)]
pub struct Sites { pub food: Vec<FoodSpot>, pub tanks: Vec<TankSpot>, /// brine works: middle on the ground and yaw
    pub works: Vec<(Vec3, f32)>, pub lines: Vec<crate::LineSpot> }
/// `object` = the world object this tank takes the place of.
#[derive(Clone, Copy, Debug)]
pub struct TankSpot { pub kind: crate::TankKind, pub pos: Vec3, pub rot: Quat, pub object: Option<u32> }

/// Most clusters per kind on the island, and the least distance between two of them (metres).
const CLUSTERS: [(Food, usize, f32); 4] = [(Food::Apple, 70, 13.0), (Food::Saltberry, 55, 42.0), (Food::Tincap, 60, 38.0), (Food::Cabbage, 26, 24.0)];
const TREE: f32 = 12.0;
const TN: i32 = (2.0 * WORLD_HALF / TREE) as i32 + 1;

/// What planning needs to know about the island.
struct Land<'a> { w: &'a WorldData, phys: &'a PhysWorld, /// (place, leafy, crown radius) of trees by 12 m cell
    trees: Vec<Vec<(Vec2, bool, f32)>>, buf: Vec<Contact> }
impl Land<'_> {
    fn h(&self, p: Vec2) -> f32 { self.phys.ground(p.x, p.y) }
    fn wet(&self, p: Vec2) -> bool { let h = self.h(p); h < 0.25 || self.w.water.iter().any(|b| (p - b.center).abs().cmplt(b.half).all() && b.level + 0.1 > h) }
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
    /// Free air for cable and rider all the way.
    fn span(&mut self, a: Vec3, b: Vec3) -> bool {
        let (len, sag) = (a.distance(b), crate::line::sag(a, b)); let n = (len / 1.2) as i32; let deck = a.y - self.h(xz(a)) > 2.0; let at = |i: i32| crate::line::cable(a, b, sag, i as f32 / n as f32);
        // cheap checks for the whole way first
        for i in 2..n - 1 { let c = at(i); let h = c.y - self.h(xz(c)); if h < 3.2 || h < 13.0 && self.trees_near(xz(c), 9.0).any(|t| t.0.distance(xz(c)) < t.2 + 0.8) { return false } }
        for i in 1..n { let c = at(i); if (i as f32) < crate::line::END / 1.2 && !deck { continue } if !self.air(c - Vec3::Y * (crate::line::HANG - 0.45), c, 0.5) { return false } }
        true
    }
    /// Dry, level enough to stand something on, and nothing solid within `r`.
    fn clear(&mut self, p: Vec2, r: f32) -> Option<Vec3> {
        if self.wet(p) || self.slope(p) > 0.55 { return None }
        let q = vec3(p.x, self.h(p), p.y); let mut buf = std::mem::take(&mut self.buf); self.phys.capsule_contacts(q + Vec3::Y * (r + 0.15), q + Vec3::Y * 1.7, r, &mut buf, |o| o == Owner::Terrain); let ok = buf.is_empty(); self.buf = buf;
        ok.then_some(q)
    }
}
/// Keeps clusters apart.
struct Spread { d: f32, max: usize, v: Vec<Vec2> }
impl Spread { fn take(&mut self, p: Vec2) -> bool { if self.v.len() >= self.max || self.v.iter().any(|q| q.distance_squared(p) < self.d * self.d) { return false } self.v.push(p); true } }

impl Sites {
    pub fn plan(w: &WorldData, reg: &MeshRegistry, phys: &PhysWorld, seed: u64) -> Sites {
        let mut l = Land { w, phys, trees: vec![vec![]; (TN * TN) as usize], buf: vec![] };
        let c = |v: f32| (((v + WORLD_HALF) / TREE) as i32).clamp(0, TN - 1);
        for o in &w.objects { let Some(m) = reg.meshes.get(o.mesh.0 as usize) else { continue }; let Some(n) = m.name.strip_prefix("nature/") else { continue };
            let leafy = n.starts_with("oak_") && !n.contains("snow") || n.starts_with("maple"); if leafy || n.starts_with("pine") || n.starts_with("birch") { l.trees[(c(o.pos.z) * TN + c(o.pos.x)) as usize].push((xz(o.pos), leafy, (m.max.x - m.min.x) * 0.5 * o.scale)) } }
        let mut s = Sites::default(); let mut rng = Rng::new(seed ^ 0xF00D); s.food(&mut l, &mut rng); s.tanks(&mut l, reg, &mut rng); s.works(&mut l); s.lines(&mut l, reg); s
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
    fn lines(&mut self, l: &mut Land, reg: &MeshRegistry) {
        use crate::LineSpot; const GAP: f32 = 130.0; let mut found: Vec<(f32, LineSpot)> = vec![]; let turn = |k: i32, n: i32| Vec2::from_angle(k as f32 / n as f32 * std::f32::consts::TAU);
        for (name, kind) in [("crane", 200.0), ("lighthouse", 180.0), ("clock_tower", 140.0), ("water_tower", 120.0), ("radio_mast", 40.0)] { let Some(m) = reg.get(&format!("clutter/{name}")) else { continue };
            for i in 0..l.w.objects.len() { let o = &l.w.objects[i]; if o.mesh != m { continue } let (c, g) = (o.pos, l.h(xz(o.pos))); let own = Owner::Object(i as u32); let mut deck: Vec<Vec3> = vec![];
                for x in -10..=10 { for z in -10..=10 { let p = xz(c) + vec2(x as f32, z as f32) * 0.8; let mut top = g + 60.0;
                    // every storey: a flat metre with room for a post and a person
                    for _ in 0..6 { let Some(h) = l.phys.raycast(vec3(p.x, top, p.y), Vec3::NEG_Y, (top - g - 4.0).max(0.1), |_| false) else { break }; top = h.pos.y - 0.3; if top < g + 4.5 { break } if h.owner != own || h.nrm.y < 0.98 { continue }
                        let flat = [(0.4, 0.4), (-0.4, 0.4), (0.4, -0.4), (-0.4, -0.4)].iter().all(|q| l.phys.raycast(h.pos + vec3(q.0, 0.5, q.1), Vec3::NEG_Y, 0.8, |_| false).is_some_and(|r| (r.pos.y - h.pos.y).abs() < 0.06)); if flat && l.air(h.pos + Vec3::Y * 0.6, h.pos + Vec3::Y * 4.0, 0.4) { deck.push(h.pos) } } } }
                let mut best: Option<(f32, LineSpot)> = None;
                for k in 0..24 { let d = turn(k, 24); for len in [60.0, 80.0, 105.0, 130.0] { let score = len + kind; if best.is_some_and(|b| b.0 >= score) { continue } let Some(b) = l.foot(xz(c) + d * len) else { continue };
                    let mut v: Vec<Vec3> = deck.iter().copied().filter(|p| p.y - b.y > 0.08 * len).collect(); v.sort_by(|p, q| xz(*q).dot(d).total_cmp(&xz(*p).dot(d))); if let Some(a) = v.into_iter().take(12).find(|a| l.span(*a, b)) { best = Some((score, LineSpot { a, b, on: [Some(i as u32), None] })) } } }
                found.extend(best) } }
        let n = (WORLD_HALF / 24.0) as i32;
        for x in -n..=n { for z in -n..=n { let p = vec2(x as f32, z as f32) * 24.0; if l.h(p) < 10.0 { continue } let Some(a) = l.foot(p) else { continue }; let mut best = 0.0; let mut spot = None;
            for k in 0..16 { for len in [70.0, 100.0, 130.0, 150.0] { let q = p + turn(k, 16) * len; let drop = a.y - l.h(q); if !(0.09 * len..46.0).contains(&drop) || len + drop * 1.5 <= best { continue } let Some(b) = l.foot(q) else { continue }; if l.span(a, b) { best = len + drop * 1.5; spot = Some(LineSpot { a, b, on: [None; 2] }) } } }
            if let Some(s) = spot { let home = l.w.pois.iter().map(|q| (q.pos.distance(xz(s.b)) - q.radius).max(0.0)).fold(f32::MAX, f32::min); found.push((best - home.min(400.0) * 0.4, s)) } } }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        // half from towers and cranes, half from cliffs and hills
        for (deck, max) in [(true, 7), (false, 14)] { for (_, s) in found.iter().filter(|f| f.1.on[0].is_some() == deck) { if self.lines.len() >= max { break } let m = xz(s.a + s.b) * 0.5; if self.lines.iter().all(|o| (xz(o.a + o.b) * 0.5).distance(m) > GAP) { self.lines.push(*s) } } }
        let v = &self.lines; self.food.retain(|f| v.iter().all(|s| f.pos.distance(s.a).min(f.pos.distance(s.b)) > 2.5));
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
