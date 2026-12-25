//! The beaches: every one has its own story (docs/DETAILS.md, block B). Things that roll, tip and crumble are pal_living's; here is only where they stand.
//! Author: `d` metres inland from the waterline, `z` along the shore. Fronts look at the water unless said otherwise.
use super::*;

/// Portable radios in four camps (they play until they are shot).
const RADIOS: bool = true;
/// Off switch: `false` leaves the sand of all seven beaches as it was.
pub const BEACHES: bool = true;
pub fn all(p: &mut Plan, seed: u64) { if !BEACHES { return } strand(p, seed); contest(p, seed); evening(p, seed); school(p, seed); bar(p, seed); cove(p, seed); pitch(p, seed) }

/// A waterline from point to point (world x, z), measured on the finished ground. Distances run along it from the first point; `d` counts inland, away from the water.
struct Shore<'a> { line: &'a [(f32, f32)], /// +1: the land lies on the right hand of whoever walks along the line (x east, z south), -1: on the left
    side: f32, taken: Vec<(Vec2, Vec2)>, s: Site<'a> }
impl<'a> Shore<'a> {
    fn new(p: &'a mut Plan, name: &str, line: &'a [(f32, f32)], side: f32, deep: f32, seed: u64) -> Self {
        let pts: Vec<Vec2> = line.iter().map(|q| vec2(q.0, q.1)).collect(); let taken = p.claims.iter().map(|c| (c.lo, c.hi)).collect(); let mut sh = Shore { line, side, taken, s: Site::new(p, name, 0.0, 0.0, 1.0, 1.0, false, seed) }; let (mut lo, mut hi) = (pts[0], pts[0]); let mut m = 0.0;
        while m <= sh.length() { for d in [0.0, deep] { let q = sh.at(m, d).0; lo = lo.min(q); hi = hi.max(q) } m += 4.0 } sh.s.c = Vec2::ZERO; sh.s.p.claim("beach", lo, hi, true); if let Some(q) = sh.s.p.pois.last_mut() { q.pos = (lo + hi) * 0.5 } sh
    }
    fn length(&self) -> f32 { self.line.windows(2).map(|w| vec2(w[1].0 - w[0].0, w[1].1 - w[0].1).length()).sum() }
    /// Place in the world and the yaw that looks at the water.
    fn at(&self, m: f32, d: f32) -> (Vec2, f32) {
        let mut left = m; let n = self.line.len() - 1; for i in 0..n { let (a, b) = (vec2(self.line[i].0, self.line[i].1), vec2(self.line[i + 1].0, self.line[i + 1].1)); let l = a.distance(b); if left > l && i + 1 < n { left -= l; continue } let u = (b - a) / l.max(0.1); let inn = vec2(-u.y, u.x) * self.side; return (a + u * left + inn * d, inn.x.atan2(inn.y)) } (Vec2::ZERO, 0.0)
    }
    fn free(&self, q: Vec2) -> bool { !self.taken.iter().any(|(a, b)| q.cmpge(*a).all() && q.cmple(*b).all()) }
    /// `turn` is counted from the look at the water. Nothing is put on ground that somebody else has taken; what was meant to stand here is written down either way, and a test looks for it on the finished island (pal_qa shore_climb.rs).
    fn put(&mut self, m: &str, along: f32, d: f32, turn: f32, y: Y, tint: u32) { let (q, w) = self.at(along, d); self.s.p.meant.push((format!("{}{m}", if m.contains('/') { "" } else { "clutter/" }), q)); if self.free(q) { self.s.put(m, q.x, q.y, w + turn, y, 1.0, mesh::rgb(tint)) } }
    fn set(&mut self, m: &str, along: f32, d: f32, turn: f32) { self.put(m, along, d, turn, Y::Ground, 0xFFFFFF) }
    /// Somebody walked here: steps from (m, d) to (m, d), a strip of four every 2.7 m, swaying a little.
    fn steps(&mut self, a: (f32, f32), b: (f32, f32)) { let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let n = (a.distance(b) / 2.7).floor().max(1.0) as i32; let u = (b - a).normalize_or(Vec2::X); for i in 0..n { let q = a.lerp(b, (i as f32 + 0.5) / n as f32) + u.perp() * (i as f32 * 1.7).sin() * 0.25; let turn = (-u.x).atan2(-u.y); self.put("footprints", q.x, q.y, turn + 0.09 * (i as f32 * 2.3).cos(), Y::Lie, 0xFFFFFF) } }
    /// People have settled here. Everything lies round (m, d) within four metres: a parasol over two towels, a windbreak behind them, a cool box, a bag, and in front, towards the water, the castle they are building.
    fn camp(&mut self, m: f32, d: f32, turn: f32, c: [u32; 3]) {
        let (cs, sn) = (turn.cos(), turn.sin()); let mut at = |s: &mut Self, n: &str, x: f32, z: f32, a: f32, y: Y, t: u32| s.put(n, m + x * cs - z * sn, d + x * sn + z * cs, a - turn, y, t);
        at(self, "parasol", 0.0, 0.0, 0.12, Y::Ground, c[0]); at(self, "towel", -0.85, -0.7, 0.06, Y::Lie, c[1]); at(self, "towel", 0.8, -0.8, -0.14, Y::Lie, c[2]); at(self, "windbreak", 0.0, 2.3, 0.0, Y::Ground, c[0]);
        at(self, "living/cool_box", 1.9, 0.5, 0.4, Y::Ground, 0xFFFFFF); at(self, "living/tool_bag", -1.7, 0.7, 1.1, Y::Ground, 0xFFFFFF); at(self, "sand_castle", 0.5, -3.3, 0.7, Y::Ground, 0xFFFFFF); at(self, "bucket", 1.5, -2.8, 0.0, Y::Ground, c[1]); at(self, "spade", -0.4, -2.7, 0.8, Y::Ground, c[1]); at(self, "sandal", -1.3, -1.9, 0.9, Y::Lie, c[2]);
    }
    /// The line of the last tide, from m to m, with gaps as the sea makes them.
    fn tide(&mut self, a: f32, b: f32) { let mut m = a; let mut i = 0; while m < b { self.put("drift_line", m, 4.2 + 0.5 * (m * 0.21).sin(), 0.08 * (m * 0.9).sin(), Y::Lie, 0xFFFFFF); m += if i % 3 == 2 { 11.0 } else { 5.4 }; i += 1 } }
    /// Keel marks from the water up to where the boat lies now.
    fn drag(&mut self, m: f32, d0: f32, d1: f32) { let n = ((d1 - d0) / 2.9).ceil().max(1.0) as i32; for i in 0..n { self.put("keel_mark", m, d0 + (i as f32 + 0.5) * 2.9, 0.0, Y::Lie, 0xFFFFFF) } }
    /// On something that stands in the water: `up` metres above it.
    fn loot_at(&mut self, kind: LootKind, along: f32, d: f32, up: f32) { let (q, w) = self.at(along, d); self.s.p.meant.push(("loot".into(), q)); self.s.p.loot.push(LootAt { p: q, kind, yaw: w, y: Some(up) }) }
    fn loot(&mut self, kind: LootKind, along: f32, d: f32) { let (q, w) = self.at(along, d); self.s.p.meant.push(("loot".into(), q)); if self.free(q) { self.s.loot(kind, q.x, q.y, w) } }
}

/// South of the lagoon: a castle contest, minutes before the verdict. Nine plots in a row with a pail each, from proud to hopeless; the jury's table stands in the shade.
fn contest(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 10] = [(545., 279.), (568., 265.), (593., 254.), (622., 249.), (655., 260.), (688., 273.), (712., 279.), (736., 270.), (760., 257.), (776., 236.)]; let mut s = Shore::new(p, "Contest shore", &LINE, 1.0, 40.0, seed ^ 0xC0_57E5);
    const PAIL: [u32; 5] = [TEAL, MUSTARD, 0xC2503E, 0x7FA3BD, 0xEFB08C];
    for i in 0..9 { let m = 14.0 + i as f32 * 8.2; let d = 7.0 + [0.0, 0.4, -0.3, 0.2, 0.0, 0.5, -0.2, 0.3, 0.1][i]; let c = PAIL[i * 2 % 5];
        match i { 3 => { s.set("sand_castle", m, d, 0.1); s.set("sand_castle", m - 1.5, d + 0.6, 1.9); s.set("sand_castle", m + 1.4, d + 0.8, 2.6) } 6 => s.set("sand_heap", m, d, 0.0), 8 => { s.set("sand_heap", m, d, 0.4); s.put("beach_ball", m + 0.3, d + 0.7, 0.0, Y::Ground, 0xC2503E) } _ => s.set("sand_castle", m, d, i as f32 * 0.8) }
        s.put("bucket", m + 1.7, d + 1.3, i as f32, Y::Ground, c); if i % 2 == 0 { s.put("spade", m - 1.6, d + 1.5, 0.4 * i as f32, Y::Ground, c) } } // the builders' towels lie together, at either end of the row
    for (m, d, a, c) in [(26.4f32, 12.8f32, 0.15f32, 1usize), (28.6, 13.1, -0.1, 3), (27.8, 15.6, 1.4, 4), (71.0, 12.4, 0.1, 0), (73.2, 12.8, -0.2, 2), (75.3, 12.2, 0.3, 1)] { s.put("towel", m, d, a, Y::Lie, PAIL[c]) } s.put("parasol", 27.5, 13.8, 0.1, Y::Ground, 0xC2503E); s.put("windbreak", 73.4, 15.4, 0.05, Y::Ground, TEAL); if RADIOS { s.put("camp_radio", 74.4, 14.2, 0.2, Y::Ground, 0xFFFFFF); } s.set("living/cool_box", 71.4, 14.2, 0.5);
    // one entry went too far: a castle as big as a hut, seen from the road, with two gates and what the winner left inside. The jury sits before it and does not know what to do
    s.set("sand_fort", 47.0, 25.0, 0.0); s.loot(LootKind::Chest, 46.2, 26.0); s.loot(LootKind::Floor, 45.6, 23.8); s.set("picnic_table", 46.4, 16.0, 0.0); s.put("parasol", 44.6, 17.0, 0.1, Y::Ground, MUSTARD); s.put("parasol", 48.6, 17.0, -0.1, Y::Ground, TEAL); s.steps((47.0, 14.6), (47.0, 9.0));
    // the parents sit at the edge of the grass and look at the sea; the cart that sells to all of them stands beside
    for (m, t) in [(30.0, 0.05), (33.0, -0.05), (62.0, 0.04)] { s.set("bench", m, 27.0, t) } s.put("ice_cart", 66.0, 25.6, 0.35, Y::Ground, 0xC2503E); s.set("trash_can", 63.9, 27.2, 0.0); s.set("lookout_chair", 88.0, 12.0, 0.0); s.loot(LootKind::AmmoBox, 90.0, 14.5);
    // one came too late: the bicycle dropped at the edge of the sand, steps straight to a free spot, and a castle that never got further than its heap
    s.set("bicycle_lying", 3.4, 21.0, 0.7); s.steps((4.0, 19.0), (6.2, 9.4)); s.set("sand_heap", 6.4, 7.2, 0.9); s.put("bucket", 7.7, 8.4, 0.5, Y::Ground, 0x5C5A78); s.put("spade", 5.2, 8.6, 0.3, Y::Ground, 0x5C5A78); s.set("nature/log_a", 9.0, 14.0, 0.5); s.set("nature/rock_m_b", 1.5, 12.5, 0.8);
    // the verdict is in: first, second and third have their rosettes; everybody else's does not
    for (i, c) in [(1usize, 0xE8B03Cu32), (4, 0xC9D2D6), (7, 0xB97A4A)] { s.put("award_peg", 14.0 + i as f32 * 8.2 + 1.1, 5.6, 0.0, Y::Ground, c) }
    // three camps on the long rest of the shore, and between them nothing but steps and what the tide left
    s.tide(96.0, 250.0); s.steps((88.0, 9.0), (106.0, 9.6)); s.camp(111.0, 14.0, 0.1, [0x7FA3BD, MUSTARD, TEAL]);
    s.put("boat_small", 124.0, 9.0, 0.4, Y::Tilt, 0xF4EBD3); s.drag(124.0, 1.0, 6.8); s.put("bath_hut", 131.0, 21.0, 0.1, Y::Ground, MUSTARD); s.put("bath_hut", 134.2, 21.6, -0.06, Y::Ground, 0x7FA3BD); s.set("nature/log_a", 128.4, 18.4, 0.5); s.steps((131.0, 18.0), (127.0, 5.0)); s.loot(LootKind::Chest, 132.6, 24.4);
    s.steps((136.0, 8.0), (172.0, 9.0)); s.put("boat_small", 160.0, 11.0, -0.7, Y::Tilt, TEAL); s.drag(160.0, 1.0, 8.6); s.camp(183.0, 15.0, -0.12, [0xC2503E, 0xEFB08C, 0x7FA3BD]); s.set("picnic_table", 187.0, 16.6, 0.3); s.put("swim_ring", 179.6, 12.6, 0.0, Y::Lie, MUSTARD); s.loot(LootKind::Floor, 186.2, 14.0);
    s.set("nature/rock_m_a", 208.0, 13.0, 1.2); s.set("nature/rock_s_a", 209.8, 11.4, 0.2); s.put("kite", 211.0, 15.0, 0.4, Y::Lie, TEAL); s.steps((190.0, 9.0), (232.0, 11.0));
    s.camp(238.0, 13.0, 0.2, [TEAL, 0x5C5A78, 0xC2503E]); s.set("log_pile", 242.6, 14.8, 0.9); s.set("barrel", 243.8, 12.0, 0.0); s.put("beach_ball", 234.6, 10.6, 0.7, Y::Ground, 0xC2503E); s.put("boat_small", 247.0, 9.0, 1.2, Y::Tilt, CORAL); s.drag(247.0, 1.0, 6.8); s.loot(LootKind::Floor, 239.4, 16.8);
}
/// The sands under the lantern town, laid out for the evening: a dance floor with three fires close round it and lamps between, and a table where somebody has begun to lay out supper.
fn evening(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 5] = [(760., -88.), (741., -62.), (716., -42.), (685., -34.), (655., -26.)]; let mut s = Shore::new(p, "Lantern sands", &LINE, 1.0, 34.0, seed ^ 0xE7E_519);
    for (k, (m, d)) in [(34.0f32, 13.4f32), (46.0, 24.4), (58.4, 13.8)].into_iter().enumerate() { s.set("campfire", m, d, 0.0); for i in 0..3 + k % 2 { let a = i as f32 * (std::f32::consts::TAU / (3 + k % 2) as f32) + k as f32 * 0.6; let (x, y) = (m + a.sin() * 3.4, d + a.cos() * 3.4); s.set("nature/log_a", x, y, a + std::f32::consts::FRAC_PI_2) } } for (m, d) in [(38.6, 20.6), (53.4, 20.8)] { s.set("lamp_post", m, d, 0.0) }
    for (m, d, c) in [(31.4, 18.0, TEAL), (33.6, 18.4, 0x5C5A78), (60.4, 18.6, MUSTARD), (62.6, 18.2, 0xC2503E)] { s.put("towel", m, d, 0.7, Y::Lie, c) } s.set("log_pile", 56.8, 24.0, 0.8); s.set("picnic_table", 66.4, 20.4, 0.1); s.set("picnic_table", 70.6, 20.8, -0.15); s.set("living/cool_box", 72.8, 19.4, 0.6);
    for (m, d, t) in [(35.6f32, 23.4f32, -0.4f32), (56.4, 20.2, 0.35), (68.5, 23.2, 0.05)] { s.set("lamp_string", m, d, t) } s.put("boat_small", 42.0, 6.5, 1.2, Y::Tilt, 0xF4EBD3); s.put("boat_small", 110.0, 7.0, -1.0, Y::Tilt, TEAL); s.loot(LootKind::Chest, 59.6, 25.2); s.loot(LootKind::Floor, 68.4, 21.8); s.loot(LootKind::Floor, 29.4, 9.4);
    // the floor somebody nailed together this afternoon, a line of lamps on each side of it, and the boat party that has just come in to dance
    s.put("dance_floor", 46.0, 14.4, 0.06, Y::Lie, 0xFFFFFF); if RADIOS { s.set("crate_wood", 50.8, 14.6, 0.3); s.put("camp_radio", 50.8, 14.6, 0.5, Y::Up(1.03), 0xFFFFFF); } s.set("lamp_string", 46.0, 11.0, 0.06); s.set("lamp_string", 46.0, 17.9, 0.06); s.set("crate_wood", 107.4, 10.8, 0.4); s.set("living/cool_box", 108.9, 11.6, 1.0); s.put("swim_ring", 112.4, 10.4, 0.0, Y::Lie, 0xC2503E); s.put("beach_ball", 111.2, 12.6, 0.5, Y::Ground, MUSTARD);  s.steps((106.0, 11.0), (64.0, 11.0));
    // out of the party, both ways along the shore: whoever came by boat, whoever went for a walk, whoever lost a kite
    s.drag(42.0, 0.8, 4.8); s.drag(110.0, 1.0, 5.2); s.steps((106.0, 10.0), (117.0, 8.5)); s.tide(72.0, 104.0); s.set("nature/rock_m_a", 86.0, 8.6, 1.1); s.set("nature/rock_s_a", 87.9, 7.4, 0.3); s.set("nature/log_a", 84.0, 10.8, 0.9); s.steps((22.0, 11.0), (3.0, 9.0)); s.put("sandal", 114.5, 9.6, 0.7, Y::Lie, 0xC2503E); s.put("sandal", 117.2, 8.1, 2.1, Y::Lie, 0xC2503E);
    s.set("nature/rock_m_a", 114.6, 13.4, 0.6); s.put("kite", 112.6, 11.6, 0.8, Y::Lie, MUSTARD); s.put("windbreak", 110.0, 15.0, 0.1, Y::Ground, 0xEFB08C); s.set("nature/log_a", 8.0, 12.0, 0.4); s.set("nature/rock_m_b", 5.6, 13.4, 1.9);
}
/// Swimming school on the south-west lagoon: the class has left its towels in one straight row, exactly as it was told to, and one that was not.
fn school(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 5] = [(-389., 759.), (-395., 733.), (-410., 705.), (-449., 645.), (-474., 621.)]; let mut s = Shore::new(p, "Swimming school", &LINE, 1.0, 34.0, seed ^ 0x5C_4001);
    for i in 0..10 { let (m, c) = (40.0 + i as f32 * 2.3, [TEAL, MUSTARD, 0xC2503E, 0x7FA3BD][i % 4]); if i == 7 { s.put("towel", m + 0.6, 12.6, 0.9, Y::Lie, c); continue } s.put("towel", m, 11.0, 0.0, Y::Lie, c); if i % 3 == 0 { s.put("bucket", m, 12.5, i as f32, Y::Ground, c) } }
    s.set("swim_board", 47.6, 15.2, 0.0); s.set("lookout_chair", 52.0, 6.5, 0.0); for i in 0..6 { s.set("traffic_cone", 41.0 + i as f32 * 4.2, 3.4, i as f32) } for (m, d) in [(37.0, 8.0), (38.1, 8.8), (66.5, 7.5)] { s.put("beach_ball", m, d, m, Y::Ground, MUSTARD) } s.set("bench", 49.6, 21.0, 0.0); s.set("bench", 52.8, 21.0, 0.05); s.put("windbreak", 51.2, 23.0, 0.0, Y::Ground, TEAL);
    for i in 0..4 { s.put("bicycle", 68.0 + i as f32 * 0.9, 21.0, 0.3, Y::Ground, [CORAL, TEAL, MUSTARD, 0x7FA3BD][i]) } s.loot(LootKind::Chest, 47.0, 21.0); s.loot(LootKind::Floor, 52.0, 9.0);
    // the water part of the lesson: three lanes and the raft with the slide one swims to, out where the water is deep enough to swim (1.1 m; the beach is very flat); two huts to change in
    for m in [42.0, 47.0, 52.0, 57.0] { s.put("lane_rope", m, -23.0, std::f32::consts::FRAC_PI_2, Y::Abs(0.0), 0xFFFFFF) } s.put("raft_slide", 49.5, -31.5, 0.0, Y::Abs(0.0), 0xFFFFFF); s.put("swim_ring", 48.2, -30.0, 0.0, Y::Abs(0.43), MUSTARD); s.loot_at(LootKind::Floor, 50.6, -32.0, 2.4); s.put("swim_ring", 45.2, 9.0, 0.0, Y::Lie, 0xC2503E); s.put("swim_ring", 46.1, 8.4, 0.0, Y::Lie, TEAL); s.put("swim_ring", 54.6, 8.2, 0.0, Y::Lie, MUSTARD);
    s.put("bath_hut", 61.0, 21.5, 0.08, Y::Ground, TEAL); s.put("bath_hut", 64.0, 21.8, -0.05, Y::Ground, 0xC2503E); s.put("buoy", 132.0, 5.0, 1.0, Y::Ground, 0xFFFFFF); s.steps((61.0, 18.5), (55.0, 6.0));
    // one pupil did not stay in the row: his steps lead 90 m up the shore, past everything that was more interesting than swimming
    s.steps((62.0, 9.0), (86.0, 7.5)); s.steps((90.0, 8.0), (112.0, 11.0)); s.steps((115.0, 11.5), (138.0, 9.0)); s.put("sandal", 74.0, 9.4, 0.5, Y::Lie, 0x7FA3BD); s.put("sandal", 101.0, 10.6, 2.6, Y::Lie, 0x7FA3BD);
    s.tide(74.0, 160.0); s.put("boat_small", 88.0, 9.0, 0.5, Y::Tilt, CORAL); s.drag(88.0, 1.0, 6.8); s.camp(114.0, 14.0, 0.1, [0xC2503E, 0xEFB08C, MUSTARD]); s.set("nature/log_a", 110.2, 16.4, 1.1); s.loot(LootKind::Floor, 116.8, 16.0);
    // the second camp is the fishermen's: a boat on the sand, their barrel, their wood, and a ball that is not theirs
    s.put("boat_small", 143.0, 13.0, 1.4, Y::Tilt, 0xF4EBD3); s.drag(143.0, 1.0, 10.6); s.set("barrel", 146.0, 14.6, 0.0); s.set("log_pile", 147.4, 11.6, 0.4); s.set("nature/rock_m_a", 140.2, 16.2, 0.3); s.put("beach_ball", 141.0, 9.6, 1.0, Y::Ground, TEAL); s.put("kite", 145.0, 17.6, -0.6, Y::Lie, 0xC2503E);
    s.set("nature/rock_m_b", 16.0, 11.0, 0.8); s.set("nature/log_a", 18.6, 12.6, 0.5); s.steps((36.0, 9.0), (19.0, 8.0));
}
/// The sand bar, almost empty: one parasol, one towel, one locker that everybody can see from the shore.
fn bar(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 2] = [(-705., 561.), (-728., 525.)]; let mut s = Shore::new(p, "The bar", &LINE, 1.0, 38.0, seed ^ 0xBA4); 
    // close to the water and to the near end: inland of it begins the tall grass, and that ground belongs to the plain
    s.put("parasol", 7.0, 11.0, 0.2, Y::Ground, 0xC2503E); s.put("towel", 8.4, 9.6, 0.3, Y::Lie, MUSTARD); s.set("living/cool_box", 9.8, 11.2, 0.8); s.put("football", 14.0, 8.0, 0.0, Y::Ground, 0xFFFFFF); s.loot(LootKind::Chest, 5.0, 12.6);
}
/// A small cove in the north: a boat pulled far up, a cold fire, one tent. Somebody meant to come back.
fn cove(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 2] = [(-260., -783.), (-236., -785.)]; let mut s = Shore::new(p, "Ember cove", &LINE, 1.0, 24.0, seed ^ 0xE_3BE4); s.put("boat_small", 8.0, 9.0, 0.3, Y::Tilt, 0x7FA3BD); s.set("campfire", 15.0, 13.0, 0.0); s.set("nature/log_a", 15.0, 15.4, std::f32::consts::FRAC_PI_2); s.put("tent", 18.8, 17.2, 0.4, Y::Ground, 0xE8A93C); s.set("crate_wood", 12.4, 14.4, 0.5); s.loot(LootKind::Chest, 15.6, 18.6); s.loot(LootKind::Floor, 12.0, 11.6);
    // his radio still plays beside the cold fire; his bag lies in the boat; his steps go from the boat to the fire and up to the tent, and none lead away
    s.put("living/tool_bag", 8.0, 9.0, 0.9, Y::Up(0.32), 0xFFFFFF); if RADIOS { s.put("night_radio", 17.0, 13.6, -0.6, Y::Ground, 0xFFFFFF); } s.drag(8.0, 0.8, 6.8); s.steps((10.0, 10.0), (14.0, 12.0)); s.put("sandal", 17.0, 15.2, 0.4, Y::Lie, INK); s.set("log_pile", 19.4, 12.0, 1.2);
}
/// The shipwrights' penalty shoot-out on the slipway sands: one goal, for the rest of the beach is full of timber (`r_kerf`, "the beach"). The ball lies just before the line, and whoever rolls it over hears the bell.
fn pitch(p: &mut Plan, seed: u64) {
    const LINE: [(f32, f32); 5] = [(-779., 75.), (-747., 72.), (-721., 53.), (-701., 35.), (-689., 6.)]; let mut s = Shore::new(p, "Slipway sands", &LINE, 1.0, 36.0, seed ^ 0x9_17C4);
    s.set("oar_goal", 13.2, 15.2, -std::f32::consts::FRAC_PI_2); for (m, d) in [(12.4, 8.0), (24.5, 8.0), (12.4, 23.0), (24.5, 23.0)] { s.put("bucket", m, d, m, Y::Ground, MUSTARD) } s.put("football", 14.7, 15.8, 0.0, Y::Ground, 0xFFFFFF); s.put("football", 22.6, 15.2, 0.4, Y::Ground, 0xFFFFFF); s.steps((26.0, 15.6), (23.4, 15.2));
    // behind the west goal: where the balls end up that nobody stopped, and the barrels the reserves sat on
    s.put("football", 6.5, 5.2, 0.8, Y::Ground, 0xFFFFFF); s.steps((11.0, 12.0), (7.2, 6.4)); s.set("barrel", 7.0, 16.0, 0.0); s.set("barrel", 7.9, 17.0, 0.6); s.set("crate_wood", 6.3, 17.4, 0.3); s.set("nature/log_a", 4.0, 10.5, 1.3);
    s.set("bench", 16.0, 26.5, 0.0); s.set("bench", 20.4, 26.6, 0.1); s.set("living/cool_box", 18.2, 26.9, 0.0); s.set("nature/rock_m_b", 37.0, 8.4, 0.7); s.set("nature/rock_s_a", 39.0, 7.6, 1.9); s.put("boat_small", 66.0, 8.0, 0.9, Y::Tilt, CORAL); s.put("boat_small", 71.0, 9.0, 0.6, Y::Tilt, TEAL); s.put("boat_small", 76.5, 9.6, 1.1, Y::Tilt, 0xF4EBD3); s.set("nature/log_a", 68.5, 12.5, 0.1); s.set("crate_stack", 79.0, 15.0, 0.2); s.loot(LootKind::Chest, 74.0, 16.0); s.loot(LootKind::Floor, 18.2, 24.6);
    // a boat on its way up over rollers, left when the whistle blew; steps of the crowd; and further along what the tide and the yard have lost
    s.put("boat_small", 86.0, 13.0, 0.0, Y::Tilt, MUSTARD); for i in 0..4 { s.set("nature/log_a", 90.5 + (i % 2) as f32 * 0.3, 10.0 + i as f32 * 1.9, 0.05 * i as f32) } s.drag(86.0, 1.0, 9.8); s.steps((79.0, 13.0), (54.0, 17.0)); s.steps((30.0, 26.5), (30.0, 20.0)); s.steps((34.0, 26.5), (35.0, 20.0));
    s.put("buoy", 94.0, 5.0, 0.4, Y::Ground, 0xFFFFFF); s.set("log_pile", 99.0, 19.0, 0.3); s.put("sandal", 96.0, 9.0, 1.0, Y::Lie, MUSTARD); s.set("nature/rock_m_a", 95.0, 24.0, 0.9); s.set("barrel", 97.0, 13.0, 0.0); s.put("windbreak", 3.0, 20.0, 0.2, Y::Ground, 0x7FA3BD); s.set("living/tool_bag", 4.6, 18.4, 0.5);
}

/// Waterline of the Strand (x at z), measured on the finished ground; the lagoon lies to the east.
const STRAND: [(f32, f32); 6] = [(77., 435.), (112., 430.), (147., 434.), (181., 445.), (212., 454.), (241., 459.)];
fn shore(line: &[(f32, f32)], z: f32) -> f32 { let i = line.windows(2).position(|w| z <= w[1].0).unwrap_or(line.len() - 2); let (a, b) = (line[i], line[i + 1]); a.1 + (b.1 - a.1) * ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) }

/// Saturday noon on the lagoon's west shore: everybody left in the middle of it. A ball game, a castle nobody finished, lunch in the cool boxes, an ice cart that
/// got stuck in the soft sand, and cones where cars must not drive down.
fn strand(p: &mut Plan, seed: u64) {
    p.claim("strand", vec2(398., 118.), vec2(462., 226.), false); let mut s = Site::new(p, "Strand", 440., 170., 1.0, 55.0, false, seed ^ 0x57A4D); let c = s.c;
    let mut put = |m: &str, z: f32, d: f32, yaw: f32, y: Y, t: u32| { let x = shore(&STRAND, z) - d; s.p.meant.push((format!("{}{m}", if m.contains('/') { "" } else { "clutter/" }), vec2(x, z))); s.put(m, x - c.x, z - c.y, yaw, y, 1.0, mesh::rgb(t)) };
    // pitches in loose rows: shade behind, towels in front of it, something of the people who lay there
    const SUN: [u32; 6] = [TEAL, MUSTARD, 0xC2503E, 0x7FA3BD, 0xEFB08C, 0x5C5A78];
    for (i, (z, d)) in [(133., 13.), (142.5, 17.), (150., 11.5), (172., 14.), (180., 19.), (190., 13.), (199., 18.), (207., 12.), (168., 25.), (186., 27.), (203., 26.)].into_iter().enumerate() {
        let c = SUN[(i * 5 + 1) % 6]; let k = SUN[(i * 5 + 3) % 6]; let turn = [0.12, -0.2, 0.05, 0.3, -0.1, 0.18, -0.26, 0.08, -0.05, 0.22, -0.15][i]; put("parasol", z, d, turn, Y::Ground, c);
        put("towel", z - 0.85, d - 1.5, E + turn, Y::Lie, k); if i % 3 != 2 { put("towel", z + 0.65, d - 1.7, E + turn - 0.12, Y::Lie, SUN[(i * 5 + 4) % 6]) }
        match i % 4 { 0 => put("living/cool_box", z + 1.7, d - 0.2, E + turn, Y::Ground, 0xFFFFFF), 1 => { put("bucket", z - 2.0, d - 2.0, 1.0, Y::Ground, k); put("spade", z - 2.5, d - 1.6, 0.6, Y::Ground, k) } 2 => put("beach_ball", z + 1.6, d - 2.4, 0.4, Y::Ground, c), _ => put("living/tool_bag", z + 1.4, d + 0.1, 0.7, Y::Ground, 0xFFFFFF) } }
    // the tide line: a castle with a moat, two smaller ones, tools dropped on the spot
    for (i, (z, d)) in [(156., 5.5), (160.2, 6.6), (194., 5.8), (212.5, 6.2), (138., 6.0)].into_iter().enumerate() { put("sand_castle", z, d, i as f32 * 0.7, Y::Ground, 0xFFFFFF) } for (z, d, k) in [(157.4, 6.9, 0), (161.7, 5.6, 2), (195.4, 7.1, 1), (139.3, 7.2, 3)] { put("bucket", z, d, z, Y::Ground, SUN[k]) } for (z, d, k) in [(155.0, 7.2, 0), (193.0, 6.8, 1)] { put("spade", z, d, z, Y::Ground, SUN[k]) }
    if RADIOS { put("camp_radio", 144.2, 15.4, 1.9, Y::Ground, 0xFFFFFF); }
    // ball games
    put("beach_net", 126., 22., 0.0, Y::Ground, 0xFFFFFF); put("beach_ball", 127.8, 19.6, 0.9, Y::Ground, 0xC2503E); for (z, d) in [(121.6, 18.4), (121.6, 25.6), (130.4, 18.4), (130.4, 25.6)] { put("bucket", z, d, z + d, Y::Ground, 0xF0A93C) }
    put("football", 164., 20.5, 0.0, Y::Ground, 0xFFFFFF); put("football", 215., 21., 1.0, Y::Ground, 0xFFFFFF); put("beach_ball", 176., 7.5, 2.0, Y::Ground, MUSTARD); put("beach_ball", 201., 8.5, 1.3, Y::Ground, TEAL);
    put("lookout_chair", 166., 9.5, E, Y::Ground, 0xC2503E); put("windbreak", 146., 21.5, W + 0.2, Y::Ground, MUSTARD); put("windbreak", 195., 23.0, E + 0.25, Y::Ground, TEAL); put("ice_cart", 182., 31., E - 0.3, Y::Ground, TEAL);
    put("boat_small", 218., 8., E + 0.4, Y::Tilt, CORAL); put("boat_small", 221.6, 9.5, E + 0.2, Y::Tilt, 0xF4EBD3); put("bench", 160., 33., E, Y::Ground, 0xFFFFFF); put("trash_can", 163., 33.4, E, Y::Ground, 0xFFFFFF);
    // closed for cars: a row across the way down from Strand Road
    for i in 0..7 { put("traffic_cone", 170.5 + i as f32 * 1.9, 37.5 + (i % 2) as f32 * 0.25, i as f32, Y::Ground, 0xFFFFFF) } put("barrier_road", 185.4, 37.8, W, Y::Ground, 0xFFFFFF);
    let at = |z: f32, d: f32| (shore(&STRAND, z) - d - c.x, z - c.y); let (x, z) = at(182.0, 33.2); s.loot(LootKind::Floor, x, z, 0.0); let (x, z) = at(166.0, 12.5); s.loot(LootKind::Chest, x, z, E); let (x, z) = at(222.0, 13.0); s.loot(LootKind::AmmoBox, x, z, E);
}
