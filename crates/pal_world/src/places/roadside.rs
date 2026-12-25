//! Along the open roads: six stops, each with a truck, a dish and a story of its own, two places where the road is being mended, two checkpoints and the billboards in between.
//! Author: metres along the road from a point on it (`x`) and metres away from its middle (`off`); fronts look at the road unless said otherwise. Wherever something stands on the tar, one side of the road stays free, at least 3 m wide.
use super::*;

/// Off switch: `false` leaves every road as it was.
pub const ROADSIDE: bool = true;
pub fn all(p: &mut Plan, seed: u64) { if !ROADSIDE { return } stops(p, seed); works(p, seed); checks(p, seed); boards(p, seed) }

/// A stretch of road: its middle at `c`, the way away from the road `out`, and the yaw that looks back at the road.
struct Verge<'a> { c: Vec2, out: Vec2, yaw: f32, /// half width of the tar
    half: f32, taken: Vec<(Vec2, Vec2)>, s: Site<'a> }
impl<'a> Verge<'a> {
    /// `near`: any point close to the road; `along` metres further down it; `side` +1 or -1 picks the verge. None when no such road exists.
    fn new(p: &'a mut Plan, name: &str, road: &str, near: Vec2, along: f32, side: f32, seed: u64) -> Option<Self> {
        let r = p.roads.iter().find(|r| r.name == road)?; let half = r.half; let l = crate::terrain::road_line(r); let mut best = (f32::MAX, 0usize, Vec2::ZERO);
        for (i, w) in l.windows(2).enumerate() { let (d, u) = crate::terrain::seg_dist(near, w[0], w[1]); if d < best.0 { best = (d, i, w[0].lerp(w[1], u)) } }
        let (_, mut i, mut c) = best; let mut left = along.abs(); let fwd = along >= 0.0;
        while left > 0.0 { let next = if fwd { *l.get(i + 1)? } else { *l.get(i)? }; let d = c.distance(next); if d >= left { c = c.lerp(next, left / d.max(1e-3)); break } left -= d; c = next; if fwd { i += 1 } else { i = i.checked_sub(1)? } }
        let u = (*l.get(i + 1)? - *l.get(i)?).normalize_or(Vec2::X); let out = u.perp() * side; let taken = p.claims.iter().map(|c| (c.lo, c.hi)).collect(); let mut s = Site::new(p, name, 0.0, 0.0, 1.0, 1.0, false, seed); s.c = Vec2::ZERO; if let Some(q) = s.p.pois.last_mut() { q.pos = c } Some(Verge { c, out, yaw: out.x.atan2(out.y), half, taken, s })
    }
    /// World place of `x` metres to the right of whoever looks away from the road, `off` metres from its middle.
    fn at(&self, x: f32, off: f32) -> Vec2 { self.c + vec2(self.yaw.cos(), -self.yaw.sin()) * x + self.out * off }
    fn free(&self, q: Vec2) -> bool { !self.taken.iter().any(|(a, b)| q.cmpge(*a).all() && q.cmple(*b).all()) }
    /// Keeps trees and other sites off a rectangle in front of us.
    fn claim(&mut self, x0: f32, x1: f32, o0: f32, o1: f32) { let q = [self.at(x0, o0), self.at(x1, o0), self.at(x0, o1), self.at(x1, o1)]; let lo = q.iter().fold(Vec2::MAX, |a, b| a.min(*b)); let hi = q.iter().fold(Vec2::MIN, |a, b| a.max(*b)); self.s.p.claim("roadside", lo, hi, false) }
    fn put(&mut self, m: &str, x: f32, off: f32, turn: f32, y: Y, tint: u32) { let q = self.at(x, off); if self.free(q) { let w = self.yaw + turn; self.s.put(m, q.x, q.y, w, y, 1.0, mesh::rgb(tint)) } }
    fn set(&mut self, m: &str, x: f32, off: f32, turn: f32) { self.put(m, x, off, turn, Y::Ground, 0xFFFFFF) }
    fn loot(&mut self, kind: LootKind, x: f32, off: f32, turn: f32) { let q = self.at(x, off); if self.free(q) { let w = self.yaw + turn; self.s.loot(kind, q.x, q.y, w) } }
}

/// The plot of a stop nearest to `along` on which no crop stands, through which no other road or track leads, and which nobody else has claimed: fields move when a farm is rebuilt, a stop moves with them.
fn plot(p: &mut Plan, road: &str, near: Vec2, along: f32, side: f32) -> Option<(f32, f32)> {
    let others: Vec<(f32, Vec<Vec2>)> = p.roads.iter().filter(|r| r.name != road).map(|r| (r.half + 1.0, crate::terrain::road_line(r))).collect(); let crossed = |c: Vec2| others.iter().any(|(h, l)| l.windows(2).any(|w| crate::terrain::seg_dist(c, w[0], w[1]).0 < *h));
    // its own side first, all the way: fuel stops are laid down later than we are and stand across the road
    for sd in [side, -side] { for k in 0..20 { for dir in [1.0f32, -1.0] { let a = along + dir * k as f32 * 6.0; let pois = p.pois.len(); let Some(v) = Verge::new(p, "", road, near, a, sd, 0) else { p.pois.truncate(pois); continue };
        let q: Vec<Vec2> = (0..35).map(|i| v.at((i % 7) as f32 * 3.4 - 10.2, v.half + (i / 7) as f32 * 3.4)).collect(); let free = q.iter().all(|c| v.free(*c)); drop(v); p.pois.truncate(pois); if free && !q.iter().any(|c| crossed(*c)) && !q.iter().any(|c| p.crops.iter().any(|f| f.depth(*c) > -1.0)) { return Some((a, sd)) } } } }
    None
}

/// One truck, its hatch to the road, tables and parasols between it and the traffic, and behind it whatever the cook does not want seen.
fn stops(p: &mut Plan, seed: u64) {
    struct Stop { name: &'static str, dish: &'static str, road: &'static str, near: Vec2, along: f32, side: f32, paint: u32, cloth: [u32; 2] }
    const STOPS: [Stop; 6] = [
        Stop { name: "Griddle stop", dish: "cakes", road: "bay road", near: Vec2::new(297.3, -55.3), along: 32.0, side: -1.0, paint: MUSTARD, cloth: [MUSTARD, 0xC2503E] },
        Stop { name: "Lemonade stop", dish: "lemonade", road: "plain road", near: Vec2::new(-386.8, 467.5), along: 64.0, side: 1.0, paint: 0xF2D978, cloth: [TEAL, MUSTARD] },
        Stop { name: "Soup stop", dish: "soup", road: "co-op road", near: Vec2::new(545.8, 404.0), along: 14.0, side: 1.0, paint: CORAL, cloth: [0xC2503E, 0xE9DDC3] },
        Stop { name: "Corn stop", dish: "corn", road: "north road", near: Vec2::new(193.2, -497.0), along: -10.0, side: 1.0, paint: TEAL, cloth: [TEAL, 0xE9DDC3] },
        Stop { name: "Pie stop", dish: "pies", road: "kerf road", near: Vec2::new(-230.0, 20.7), along: 38.0, side: -1.0, paint: PLUM, cloth: [PLUM, 0xEFB08C] },
        Stop { name: "Fish stop", dish: "fish", road: "ballast road", near: Vec2::new(697.6, 503.6), along: 0.0, side: 1.0, paint: 0x7FA3BD, cloth: [0x7FA3BD, 0xC2503E] }];
    for (i, q) in STOPS.iter().enumerate() {
        let Some((along, side)) = plot(p, q.road, q.near, q.along, q.side) else { continue }; let Some(mut v) = Verge::new(p, q.name, q.road, q.near, along, side, seed ^ 0x57_0B ^ (i as u64) << 24) else { continue }; let h = v.half; v.claim(-9.0, 9.0, h + 1.0, h + 13.0);
        v.put(&format!("clutter/food_truck_{}", q.dish), 0.0, h + 8.2, 0.0, Y::Tilt, q.paint); let turn = i as f32 * 0.17 - 0.4;
        for (k, (x, o)) in [(-4.4f32, 3.6f32), (0.4, 3.0), (5.0, 3.8)].into_iter().enumerate() { if k == 2 && i % 3 == 1 { continue } v.set("picnic_table", x, h + o, turn * (k as f32 - 1.0)); v.put("parasol", x + 1.55, h + o + 0.35, 0.1, Y::Ground, q.cloth[k % 2]) }
        v.set("trash_can", 3.7, h + 6.1, 0.0); v.set("sign_road", -8.0, h + 1.5, W); v.set("traffic_cone", 7.4, h + 1.2, 0.0); v.set("traffic_cone", -6.8, h + 1.0, 0.0);
        // behind the truck: stores, and the locker of whoever runs it
        v.set("crate_stack", 1.7, h + if i == 2 { 10.4 } else { 10.9 }, 0.3); v.set("barrel", 0.3, h + 10.8, 0.0); v.loot(LootKind::Chest, -1.6, h + 10.7, S); v.loot(LootKind::Floor, 0.4, h + 5.3, 0.0);
        match i { // what is different here
            0 => { v.put("car_sedan", 8.4, h + 6.6, 0.2, Y::Tilt, 0x7FA3BD); v.set("log_pile", -4.6, h + 11.0, 0.1) }
            1 => { for (x, o, c) in [(6.6f32, 4.4f32, CORAL), (7.5, 4.6, TEAL), (8.4, 4.5, MUSTARD)] { v.put("bicycle", x, h + o, W, Y::Ground, c) } v.set("milk_churns", -5.0, h + 8.8, 0.4) }
            2 => { v.set("wheelbarrow_loaded", 5.6, h + 9.2, 0.7); v.set("crate_wood", -5.0, h + 9.4, 0.2); v.set("crate_wood", -5.3, h + 10.5, 0.9) }
            3 => { v.set("campfire", 6.8, h + 8.0, 0.0); v.set("nature/log_a", 6.8, h + 10.2, W); v.set("log_pile", -4.8, h + 9.8, 1.4) }
            4 => { v.put("car_pickup", -8.0, h + 7.4, -0.3, Y::Tilt, 0xB8674F); v.set("bench", 6.6, h + 8.4, 0.2) }
            _ => { v.set("barrel", -4.9, h + 9.4, 0.0); v.set("barrel", -5.5, h + 10.1, 0.0); v.put("bucket", -4.4, h + 10.2, 0.0, Y::Ground, 0x7FA3BD); v.set("rope_coil_heavy", 5.0, h + 9.4, 0.0) }
        }
    }
}
/// The road is being mended. One half is dug up behind a slanted row of cones, the other one is free.
fn works(p: &mut Plan, seed: u64) {
    if let Some(mut v) = Verge::new(p, "Bay road works", "bay road", vec2(358.7, -82.6), 0.0, -1.0, seed ^ 0x3057) { let h = v.half; v.claim(-6.0, 8.0, h + 0.8, h + 4.0);
        for i in 0..5 { let k = i as f32; v.set("traffic_cone", -13.0 + k * 1.3, h - 0.5 - k * 0.62, k); v.set("traffic_cone", 13.0 - k * 1.3, h - 0.5 - k * 0.62, k * 2.0) } for i in 0..5 { v.set("traffic_cone", -5.2 + i as f32 * 2.6, 0.55, i as f32) }
        for x in [-7.2f32, 7.2] { v.set("barrier_road", x, 2.1, W) } v.set("road_roller", -3.4, 2.15, W); for (m, x, o, a) in [("asphalt_slab_a", 1.2, 2.0, 0.3), ("asphalt_slab_b", 2.9, 2.5, 1.4), ("asphalt_slab_c", 4.4, 1.7, 2.2), ("asphalt_slab_a", 3.6, 1.2, 4.0)] { v.set(m, x, o, a) }
        v.set("sand_heap", 0.6, h + 1.8, 0.0); v.set("sand_heap", 1.7, h + 2.3, 1.2); v.set("wheelbarrow_loaded", 3.4, h + 1.9, 0.6); v.set("barrel", -2.0, h + 1.8, 0.0); v.set("barrel", -2.8, h + 2.0, 0.0); v.set("sign_road", -18.0, h + 1.2, W); v.set("sign_road", 18.0, h + 1.2, -W); v.loot(LootKind::AmmoBox, -4.4, h + 2.2, 0.0); v.loot(LootKind::Floor, 5.4, h + 2.0, 0.0)
    }
    if let Some(mut v) = Verge::new(p, "Survey crew", "span road", vec2(-34.8, 460.2), 0.0, -1.0, seed ^ 0x5E_2C) { let h = v.half;
        v.set("survey_level", -5.0, 2.0, W); v.set("survey_staff", 6.0, 2.2, W); for (x, o) in [(-8.0f32, 1.4f32), (-6.4, 0.9), (-4.0, 0.7), (4.6, 0.7), (7.4, 1.0), (8.6, 1.7)] { v.set("traffic_cone", x, o, x) } v.put("van", 0.4, h + 2.6, W + 0.06, Y::Tilt, AMBER);
        v.set("crate_wood", -4.4, h + 2.0, 0.3); v.set("traffic_cone", -3.2, h + 1.6, 0.0); v.set("mark_arrow", 1.4, 1.6, W); v.loot(LootKind::Floor, -5.8, h + 2.2, 0.0)
    }
}
/// Two checkpoints of the survey: on the way to the dam one drives a zigzag, on the way to the array under a raised boom.
fn checks(p: &mut Plan, seed: u64) {
    if let Some(mut v) = Verge::new(p, "Dam checkpoint", "dam road", vec2(60.0, -232.0), 0.0, -1.0, seed ^ 0xDA_4C) { let h = v.half; v.claim(-6.0, 6.0, h + 0.8, h + 7.0);
        for (i, x) in [-11.0f32, 0.0, 11.0].into_iter().enumerate() { let s = if i == 1 { -1.0 } else { 1.0 }; v.set("barrier_road", x, s * (h - 0.9), s * W); v.set("traffic_cone", x + 0.3, s * (h - 2.3), 0.0); v.set("traffic_cone", x - 1.4, s * (h - 0.4), 1.0) }
        v.set("guard_hut", 0.0, h + 3.0, 0.0); v.set("lamp_post", 2.6, h + 1.2, 0.0); v.set("bench", -2.6, h + 2.6, 0.0); v.set("crate_stack", 3.2, h + 4.4, 0.4); v.set("sign_road", -17.0, h + 1.0, W); v.set("sign_road", 17.0, -h - 1.0, -W); v.loot(LootKind::Chest, -2.6, h + 4.6, 0.0); v.loot(LootKind::Floor, 1.6, h + 1.2, 0.0)
    }
    if let Some(mut v) = Verge::new(p, "Array checkpoint", "array road", vec2(632.1, -536.3), 0.0, 1.0, seed ^ 0xA4_4C) { let h = v.half; v.claim(-6.0, 6.0, h + 0.4, h + 7.0);
        v.set("boom_up", 0.0, h + 0.7, W); v.set("guard_hut", -3.6, h + 3.2, 0.0); v.set("barrier_road", 0.0, -(h - 0.9), -W); v.set("traffic_cone", 2.0, h + 0.4, 0.0); v.set("traffic_cone", -1.6, h + 0.3, 0.0); v.set("sign_road", 12.0, h + 1.0, -W); v.put("van", 4.6, h + 3.6, 0.3, Y::Tilt, 0xE9DDC3); v.loot(LootKind::Chest, -6.0, h + 4.0, 0.0); v.loot(LootKind::AmmoBox, 1.8, h + 2.4, 0.0)
    }
}
/// Billboards a little before the stops, turned toward the traffic.
fn boards(p: &mut Plan, seed: u64) {
    for (i, (road, near, along, side, turn)) in [("bay road", vec2(297.3, -55.3), 78.0, -1.0, 0.7f32), ("plain road", vec2(-386.8, 467.5), -110.0, -1.0, 0.7), ("co-op road", vec2(545.8, 404.0), -42.0, 1.0, -0.6), ("north road", vec2(193.2, -497.0), 48.0, 1.0, 0.7), ("ballast road", vec2(697.6, 503.6), 44.0, 1.0, 0.6)].into_iter().enumerate() {
        if let Some(mut v) = Verge::new(p, "Billboard", road, near, along, side, seed ^ 0xB0A_4D ^ i as u64) { let h = v.half; v.claim(-4.5, 4.5, h + 1.5, h + 9.0); v.set("billboard", 0.0, h + 5.6, turn) }
    }
}
