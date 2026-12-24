//! The beaches: every one has its own story (docs/DETAILS.md, block B). Things that roll, tip and crumble are pal_living's; here is only where they stand.
//! Author: `d` metres inland from the waterline, `z` along the shore. Fronts look at the water unless said otherwise.
use super::*;

/// Off switch: `false` leaves the sand of all seven beaches as it was.
pub const BEACHES: bool = true;
pub fn all(p: &mut Plan, seed: u64) { if !BEACHES { return } strand(p, seed); contest(p, seed); evening(p, seed); school(p, seed); bar(p, seed); cove(p, seed); pitch(p, seed) }

/// A waterline from point to point (world x, z), measured on the finished ground. Distances run along it from the first point; `d` counts inland, away from the water.
struct Shore<'a> { line: &'a [(f32, f32)], /// +1: the land lies on the right hand of whoever walks along the line (x east, z south), -1: on the left
    side: f32, taken: Vec<(Vec2, Vec2)>, s: Site<'a> }
impl<'a> Shore<'a> {
    fn new(p: &'a mut Plan, name: &str, line: &'a [(f32, f32)], side: f32, deep: f32, seed: u64) -> Self {
        let pts: Vec<Vec2> = line.iter().map(|q| vec2(q.0, q.1)).collect(); let taken = p.claims.iter().map(|c| (c.lo, c.hi)).collect(); let mut sh = Shore { line, side, taken, s: Site::new(p, name, 0.0, 0.0, 1.0, 1.0, false, seed) }; let (mut lo, mut hi) = (pts[0], pts[0]); let mut m = 0.0;
        while m <= sh.length() { for d in [0.0, deep] { let q = sh.at(m, d).0; lo = lo.min(q); hi = hi.max(q) } m += 4.0 } sh.s.c = Vec2::ZERO; sh.s.p.claim("beach", lo, hi, true); sh
    }
    fn length(&self) -> f32 { self.line.windows(2).map(|w| vec2(w[1].0 - w[0].0, w[1].1 - w[0].1).length()).sum() }
    /// Place in the world and the yaw that looks at the water.
    fn at(&self, m: f32, d: f32) -> (Vec2, f32) {
        let mut left = m; let n = self.line.len() - 1; for i in 0..n { let (a, b) = (vec2(self.line[i].0, self.line[i].1), vec2(self.line[i + 1].0, self.line[i + 1].1)); let l = a.distance(b); if left > l && i + 1 < n { left -= l; continue } let u = (b - a) / l.max(0.1); let inn = vec2(-u.y, u.x) * self.side; return (a + u * left + inn * d, inn.x.atan2(inn.y)) } (Vec2::ZERO, 0.0)
    }
    fn free(&self, q: Vec2) -> bool { !self.taken.iter().any(|(a, b)| q.cmpge(*a).all() && q.cmple(*b).all()) }
    /// `turn` is counted from the look at the water. Nothing is put on ground that somebody else has taken.
    fn put(&mut self, m: &str, along: f32, d: f32, turn: f32, y: Y, tint: u32) { let (q, w) = self.at(along, d); if self.free(q) { self.s.put(m, q.x, q.y, w + turn, y, 1.0, mesh::rgb(tint)) } }
    fn set(&mut self, m: &str, along: f32, d: f32, turn: f32) { self.put(m, along, d, turn, Y::Ground, 0xFFFFFF) }
    fn loot(&mut self, kind: LootKind, along: f32, d: f32) { let (q, w) = self.at(along, d); if self.free(q) { self.s.loot(kind, q.x, q.y, w) } }
}

/// South of the lagoon: a castle contest, minutes before the verdict. Nine plots in a row with a pail each, from proud to hopeless; the jury's table stands in the shade.
fn contest(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 5] = [(545., 279.), (568., 265.), (593., 254.), (622., 249.), (655., 260.)]; let mut s = Shore::new(p, "Contest shore", &LINE, 1.0, 40.0, seed ^ 0xC0_57E5);
    const PAIL: [u32; 5] = [TEAL, MUSTARD, 0xC2503E, 0x7FA3BD, 0xEFB08C];
    for i in 0..9 { let m = 14.0 + i as f32 * 8.2; let d = 7.0 + [0.0, 0.4, -0.3, 0.2, 0.0, 0.5, -0.2, 0.3, 0.1][i]; let c = PAIL[i * 2 % 5];
        match i { 3 => { s.set("sand_castle", m, d, 0.1); s.set("sand_castle", m - 1.5, d + 0.6, 1.9); s.set("sand_castle", m + 1.4, d + 0.8, 2.6) } 6 => s.set("sand_heap", m, d, 0.0), 8 => { s.set("sand_heap", m, d, 0.4); s.put("beach_ball", m + 0.3, d + 0.7, 0.0, Y::Ground, 0xC2503E) } _ => s.set("sand_castle", m, d, i as f32 * 0.8) }
        s.put("bucket", m + 1.7, d + 1.3, i as f32, Y::Ground, c); if i % 2 == 0 { s.put("spade", m - 1.6, d + 1.5, 0.4 * i as f32, Y::Ground, c) } if i != 6 { s.put("towel", m + 0.4, d + 4.2, 0.1 - 0.05 * i as f32, Y::Tilt, PAIL[(i * 2 + 2) % 5]) } }
    // the jury: a long table under two parasols, benches for the parents, and the cart that sells to all of them
    s.set("picnic_table", 46.0, 17.5, 0.0); s.put("parasol", 44.4, 18.9, 0.1, Y::Ground, MUSTARD); s.put("parasol", 48.0, 18.8, -0.1, Y::Ground, TEAL); for m in [28.0, 34.0, 60.0, 66.0] { s.set("bench", m, 19.0, 0.0) } s.put("ice_cart", 74.0, 20.0, 0.35, Y::Ground, 0xC2503E); s.set("trash_can", 71.6, 20.4, 0.0);
    s.put("windbreak", 20.0, 22.0, 0.2, Y::Ground, TEAL); s.set("lookout_chair", 88.0, 12.0, 0.0); s.loot(LootKind::Chest, 50.6, 19.4); s.loot(LootKind::Floor, 31.0, 20.6); s.loot(LootKind::AmmoBox, 90.0, 14.5);
}
/// The sands under the lantern town, laid out for the evening: three fires with logs round them, lamps between, and a table where somebody has begun to lay out supper.
fn evening(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 5] = [(760., -88.), (741., -62.), (716., -42.), (685., -34.), (655., -26.)]; let mut s = Shore::new(p, "Lantern sands", &LINE, 1.0, 34.0, seed ^ 0xE7E_519);
    for (k, (m, d)) in [(26.0f32, 14.0f32), (58.0, 17.0), (92.0, 13.0)].into_iter().enumerate() { s.set("campfire", m, d, 0.0); for i in 0..3 + k % 2 { let a = i as f32 * (std::f32::consts::TAU / (3 + k % 2) as f32) + k as f32 * 0.6; let (x, y) = (m + a.sin() * 3.4, d + a.cos() * 3.4); s.set("nature/log_a", x, y, a + std::f32::consts::FRAC_PI_2) } s.set("lamp_post", m + 13.0, d + 7.0, 0.0) }
    for (m, d, c) in [(23.0, 19.4, TEAL), (30.5, 18.6, 0x5C5A78), (62.0, 22.4, MUSTARD), (96.5, 17.8, 0xC2503E)] { s.put("towel", m, d, 0.7, Y::Tilt, c) } s.set("log_pile", 65.6, 21.0, 0.8); s.set("picnic_table", 74.0, 20.0, 0.1); s.set("picnic_table", 80.0, 20.6, -0.15); s.set("living/cool_box", 77.0, 18.4, 0.6);
    s.put("boat_small", 42.0, 6.5, 1.2, Y::Tilt, 0xF4EBD3); s.put("boat_small", 110.0, 7.0, -1.0, Y::Tilt, TEAL); s.loot(LootKind::Chest, 68.5, 23.4); s.loot(LootKind::Floor, 77.4, 21.6); s.loot(LootKind::Floor, 27.6, 10.4);
}
/// Swimming school on the south-west lagoon: the class has left its towels in one straight row, exactly as it was told to, and one that was not.
fn school(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 5] = [(-389., 759.), (-395., 733.), (-410., 705.), (-449., 645.), (-474., 621.)]; let mut s = Shore::new(p, "Swimming school", &LINE, 1.0, 34.0, seed ^ 0x5C_4001);
    for i in 0..10 { let (m, c) = (40.0 + i as f32 * 2.3, [TEAL, MUSTARD, 0xC2503E, 0x7FA3BD][i % 4]); if i == 7 { s.put("towel", m + 0.6, 12.6, 0.9, Y::Tilt, c); continue } s.put("towel", m, 11.0, 0.0, Y::Tilt, c); if i % 3 == 0 { s.put("bucket", m, 12.5, i as f32, Y::Ground, c) } }
    s.set("lookout_chair", 52.0, 6.5, 0.0); for i in 0..6 { s.set("traffic_cone", 41.0 + i as f32 * 4.2, 3.4, i as f32) } for (m, d) in [(37.0, 8.0), (38.1, 8.8), (66.5, 7.5)] { s.put("beach_ball", m, d, m, Y::Ground, MUSTARD) } s.set("bench", 44.0, 17.0, 0.0); s.set("bench", 58.0, 17.0, 0.0); s.put("windbreak", 51.0, 19.5, 0.0, Y::Ground, TEAL);
    for i in 0..4 { s.put("bicycle", 68.0 + i as f32 * 0.9, 21.0, 0.3, Y::Ground, [CORAL, TEAL, MUSTARD, 0x7FA3BD][i]) } s.loot(LootKind::Chest, 47.0, 21.0); s.loot(LootKind::Floor, 52.0, 9.0);
}
/// The sand bar, almost empty: one parasol, one towel, one locker that everybody can see from the shore.
fn bar(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 2] = [(-705., 561.), (-728., 525.)]; let mut s = Shore::new(p, "The bar", &LINE, 1.0, 38.0, seed ^ 0xBA4); s.put("parasol", 20.0, 18.0, 0.2, Y::Ground, 0xC2503E); s.put("towel", 21.4, 16.6, 0.3, Y::Tilt, MUSTARD); s.set("living/cool_box", 22.8, 18.2, 0.8); s.put("football", 13.0, 12.0, 0.0, Y::Ground, 0xFFFFFF); s.loot(LootKind::Chest, 18.0, 19.6);
}
/// A small cove in the north: a boat pulled far up, a cold fire, one tent. Somebody meant to come back.
fn cove(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 2] = [(-260., -783.), (-236., -785.)]; let mut s = Shore::new(p, "Ember cove", &LINE, 1.0, 24.0, seed ^ 0xE_3BE4); s.put("boat_small", 8.0, 9.0, 0.3, Y::Tilt, 0x7FA3BD); s.set("campfire", 15.0, 13.0, 0.0); s.set("nature/log_a", 15.0, 15.4, std::f32::consts::FRAC_PI_2); s.put("tent", 20.0, 17.0, 0.4, Y::Ground, 0xE8A93C); s.set("crate_wood", 11.8, 14.4, 0.5); s.loot(LootKind::Chest, 17.0, 19.5); s.loot(LootKind::Floor, 12.0, 11.6);
}
/// The shipwrights' pitch on the slipway sands: the score is even, the ball lies on the line, and nobody agreed whether it was over.
fn pitch(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 4] = [(-779., 75.), (-747., 72.), (-721., 53.), (-701., 35.)]; let mut s = Shore::new(p, "Slipway sands", &LINE, 1.0, 36.0, seed ^ 0x9_17C4);
    for m in [14.0, 50.0] { for d in [13.0, 17.4] { s.put("traffic_cone", m, d, 0.0, Y::Ground, 0xFFFFFF) } } for (m, d) in [(12.0, 6.5), (52.0, 6.5), (12.0, 25.0), (52.0, 25.0)] { s.put("bucket", m, d, m, Y::Ground, MUSTARD) } s.put("football", 49.4, 15.6, 0.0, Y::Ground, 0xFFFFFF);
    s.set("bench", 27.0, 28.0, 0.0); s.set("bench", 37.0, 28.0, 0.0); s.set("living/cool_box", 32.0, 28.2, 0.0); s.put("boat_small", 66.0, 8.0, 0.9, Y::Tilt, CORAL); s.put("boat_small", 71.0, 9.0, 0.6, Y::Tilt, TEAL); s.put("boat_small", 76.5, 9.6, 1.1, Y::Tilt, 0xF4EBD3); s.set("nature/log_a", 68.5, 12.5, 0.1); s.set("crate_stack", 79.0, 15.0, 0.2); s.loot(LootKind::Chest, 74.0, 16.0); s.loot(LootKind::Floor, 32.0, 26.0);
}

/// Waterline of the Strand (x at z), measured on the finished ground; the lagoon lies to the east.
const STRAND: [(f32, f32); 6] = [(77., 435.), (112., 430.), (147., 434.), (181., 445.), (212., 454.), (241., 459.)];
fn shore(line: &[(f32, f32)], z: f32) -> f32 { let i = line.windows(2).position(|w| z <= w[1].0).unwrap_or(line.len() - 2); let (a, b) = (line[i], line[i + 1]); a.1 + (b.1 - a.1) * ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) }

/// Saturday noon on the lagoon's west shore: everybody left in the middle of it. A ball game, a castle nobody finished, lunch in the cool boxes, an ice cart that
/// got stuck in the soft sand, and cones where cars must not drive down.
fn strand(p: &mut Plan, seed: u64) {
    p.claim("strand", vec2(398., 118.), vec2(462., 226.), false); let mut s = Site::new(p, "Strand", 440., 170., 1.0, 55.0, false, seed ^ 0x57A4D); let c = s.c;
    let mut put = |m: &str, z: f32, d: f32, yaw: f32, y: Y, t: u32| { let x = shore(&STRAND, z) - d; s.put(m, x - c.x, z - c.y, yaw, y, 1.0, mesh::rgb(t)) };
    // pitches in loose rows: shade behind, towels in front of it, something of the people who lay there
    const SUN: [u32; 6] = [TEAL, MUSTARD, 0xC2503E, 0x7FA3BD, 0xEFB08C, 0x5C5A78];
    for (i, (z, d)) in [(133., 13.), (142.5, 17.), (150., 11.5), (172., 14.), (180., 19.), (190., 13.), (199., 18.), (207., 12.), (168., 25.), (186., 27.), (203., 26.)].into_iter().enumerate() {
        let c = SUN[(i * 5 + 1) % 6]; let k = SUN[(i * 5 + 3) % 6]; let turn = [0.12, -0.2, 0.05, 0.3, -0.1, 0.18, -0.26, 0.08, -0.05, 0.22, -0.15][i]; put("parasol", z, d, turn, Y::Ground, c);
        put("towel", z - 0.85, d - 1.5, E + turn, Y::Tilt, k); if i % 3 != 2 { put("towel", z + 0.65, d - 1.7, E + turn - 0.12, Y::Tilt, SUN[(i * 5 + 4) % 6]) }
        match i % 4 { 0 => put("living/cool_box", z + 1.7, d - 0.2, E + turn, Y::Ground, 0xFFFFFF), 1 => { put("bucket", z - 2.0, d - 2.0, 1.0, Y::Ground, k); put("spade", z - 2.5, d - 1.6, 0.6, Y::Ground, k) } 2 => put("beach_ball", z + 1.6, d - 2.4, 0.4, Y::Ground, c), _ => put("living/tool_bag", z + 1.4, d + 0.1, 0.7, Y::Ground, 0xFFFFFF) } }
    // the tide line: a castle with a moat, two smaller ones, tools dropped on the spot
    for (i, (z, d)) in [(156., 5.5), (160.2, 6.6), (194., 5.8), (212.5, 6.2), (138., 6.0)].into_iter().enumerate() { put("sand_castle", z, d, i as f32 * 0.7, Y::Ground, 0xFFFFFF) } for (z, d, k) in [(157.4, 6.9, 0), (161.7, 5.6, 2), (195.4, 7.1, 1), (139.3, 7.2, 3)] { put("bucket", z, d, z, Y::Ground, SUN[k]) } for (z, d, k) in [(155.0, 7.2, 0), (193.0, 6.8, 1)] { put("spade", z, d, z, Y::Ground, SUN[k]) }
    // ball games
    put("beach_net", 126., 22., 0.0, Y::Ground, 0xFFFFFF); put("beach_ball", 127.8, 19.6, 0.9, Y::Ground, 0xC2503E); for (z, d) in [(121.6, 18.4), (121.6, 25.6), (130.4, 18.4), (130.4, 25.6)] { put("bucket", z, d, z + d, Y::Ground, 0xF0A93C) }
    put("football", 164., 20.5, 0.0, Y::Ground, 0xFFFFFF); put("football", 215., 21., 1.0, Y::Ground, 0xFFFFFF); put("beach_ball", 176., 7.5, 2.0, Y::Ground, MUSTARD); put("beach_ball", 201., 8.5, 1.3, Y::Ground, TEAL);
    put("lookout_chair", 166., 9.5, E, Y::Ground, 0xC2503E); put("windbreak", 146., 21.5, W + 0.2, Y::Ground, MUSTARD); put("windbreak", 195., 23.0, E + 0.25, Y::Ground, TEAL); put("ice_cart", 182., 31., E - 0.3, Y::Ground, TEAL);
    put("boat_small", 218., 8., E + 0.4, Y::Tilt, CORAL); put("boat_small", 221.6, 9.5, E + 0.2, Y::Tilt, 0xF4EBD3); put("bench", 160., 33., E, Y::Ground, 0xFFFFFF); put("trash_can", 163., 33.4, E, Y::Ground, 0xFFFFFF);
    // closed for cars: a row across the way down from Strand Road
    for i in 0..7 { put("traffic_cone", 170.5 + i as f32 * 1.9, 37.5 + (i % 2) as f32 * 0.25, i as f32, Y::Ground, 0xFFFFFF) } put("barrier_road", 185.4, 37.8, W, Y::Ground, 0xFFFFFF);
    let at = |z: f32, d: f32| (shore(&STRAND, z) - d - c.x, z - c.y); let (x, z) = at(182.0, 33.2); s.loot(LootKind::Floor, x, z, 0.0); let (x, z) = at(166.0, 12.5); s.loot(LootKind::Chest, x, z, E); let (x, z) = at(222.0, 13.0); s.loot(LootKind::AmmoBox, x, z, E);
}
