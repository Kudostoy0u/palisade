//! Small unnamed places: something to see, stand behind and loot roughly every 150 m between the towns.
//! `SITES` is authored data (position, floor height, facing, kind); every kind is one scene with a reason, mirrored and recoloured per site.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Kind { Cabin, Fuel, Overlook, Mast, Salvage, Ruin, Boathouse, Hayfield, Camp, Watch, Plot, Pumphouse, Orchard, Croft, Wreck }
pub struct Spot { pub x: f32, pub z: f32, pub y: f32, pub face: u8, pub kind: Kind }
const fn s(x: f32, z: f32, y: f32, face: u8, kind: Kind) -> Spot { Spot { x, z, y, face, kind } }
include!("sites_data.rs");

/// Site-local helper: everything is authored with the approach (road, shore, view) toward -Z.
struct L<'a, 'b> { s: &'a mut Site<'b>, f: Frame, m: f32 }
impl L<'_, '_> {
    fn put(&mut self, m: &str, x: f32, z: f32, yaw: f32, y: Y, k: f32, t: [u8; 3]) { let p = self.f.at(x * self.m, z); self.s.put(m, p.0, p.1, self.f.yaw(yaw * self.m), y, k, t) }
    fn p(&mut self, m: &str, x: f32, z: f32, yaw: f32) { self.put(m, x, z, yaw, Y::Ground, 1.0, WHITE) }
    fn t(&mut self, m: &str, x: f32, z: f32, yaw: f32, c: u32) { self.put(m, x, z, yaw, Y::Ground, 1.0, mesh::rgb(c)) }
    fn b(&mut self, x: f32, z: f32, turn: u8, b: Bld) { let p = self.f.at(x * self.m, z); let turn = if self.m < 0.0 && turn % 2 == 1 { 4 - turn } else { turn }; self.s.bld(p.0, p.1, (self.f.q + turn) % 4, b); }
    fn pave(&mut self, x0: f32, z0: f32, x1: f32, z1: f32, c: Cover) { let (a, b) = (self.f.at(x0 * self.m, z0), self.f.at(x1 * self.m, z1)); self.s.pave(a.0, a.1, b.0, b.1, c) }
    fn fence(&mut self, m: &str, a: (f32, f32), b: (f32, f32), gaps: &[f32]) { let (a, b) = (self.f.at(a.0 * self.m, a.1), self.f.at(b.0 * self.m, b.1)); self.s.fence(m, 5.0, a, b, gaps) }
    fn loot(&mut self, k: LootKind, x: f32, z: f32, yaw: f32) { let p = self.f.at(x * self.m, z); self.s.loot(k, p.0, p.1, self.f.yaw(yaw * self.m)) }
    fn stores(&mut self, x: f32, z: f32) { let p = self.f.at(x * self.m, z); self.s.stores(p.0, p.1) }
    fn hull(&mut self, x: f32, z: f32, yaw: f32, k: f32, c: u32) { let p = self.f.at(x * self.m, z); self.s.hull(p.0, p.1, self.f.yaw(yaw * self.m), k, c) }
}

pub fn all(p: &mut Plan, seed: u64) {
    let segs: Vec<(Vec2, Vec2, f32)> = p.roads.iter().filter(|r| !r.street && r.bridges.is_empty()).flat_map(|r| crate::terrain::road_line(r).windows(2).map(|w| (w[0], w[1], r.half)).collect::<Vec<_>>()).collect();
    for (i, q) in SITES.iter().enumerate() { if p.claimed(vec2(q.x, q.z)) { continue } site(p, seed, i, q);
        // a worn track from the nearest road, unless the site is remote on purpose
        let c = vec2(q.x, q.z); let v = math::yaw_dir(q.face as f32 * std::f32::consts::FRAC_PI_2); let gate = c + vec2(v.x, v.z) * 13.0; let Some((d, to)) = segs.iter().map(|s| { let (d, t) = crate::terrain::seg_dist(gate, s.0, s.1); (d - s.2, s.0.lerp(s.1, t)) }).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
        if !(3.0..125.0).contains(&d) || q.y > 60.0 { continue } let mid = gate.lerp(to, 0.5) + (to - gate).perp() * if i % 2 == 0 { 0.12 } else { -0.12 }; p.roads.push(Road { pts: vec![gate, mid, to], half: 1.35, cover: if q.kind == Kind::Fuel { Cover::Asphalt } else { Cover::Dirt }, pins: vec![], bridges: vec![], street: false, name: "track".into() }) }
}
/// Reed roofs on the small houses that stand near the river and its delta. Off: the roofs of their own kits.
pub const THATCH_ON: bool = true;
fn by_the_reeds(plan: &Plan, p: Vec2) -> bool { plan.river.windows(2).any(|w| crate::terrain::seg_dist(p, w[0].0, w[1].0).0 < w[0].1.max(w[1].1) + 60.0) }
fn site(plan: &mut Plan, seed: u64, i: usize, q: &Spot) {
    let first = plan.blds.len(); let reed = THATCH_ON && q.y < 40.0 && matches!(q.kind, Kind::Croft | Kind::Cabin | Kind::Boathouse) && by_the_reeds(plan, vec2(q.x, q.z));
    build_site(plan, seed, i, q);
    if reed { for b in &mut plan.blds[first..] { if b.roof == Roof::Gable { b.roof_style = Some("thatch") } } }
}
fn build_site(plan: &mut Plan, seed: u64, i: usize, q: &Spot) {
    use Kind::*; let name = format!("{:?} {}", q.kind, i + 1); let mut s = Site::new(plan, &name, q.x, q.z, q.y, 22.0, false, seed ^ i as u64); let f = Frame { c: Vec2::ZERO, q: q.face }; let snow = q.y > 70.0;
    let wall = [0xFFFFFF, 0xFFE9C4, 0xF0D8B8, MINT, BLUE, PEACH][i % 6]; let roof = if snow { 0xF0F4FA } else { [0xE0A070, 0x9FC0A8, 0xE0C890, 0x9FB8D8, 0xD88868][i % 5] }; let col = [CORAL, TEAL, MUSTARD, PLUM][i % 4];
    let mut l = L { s: &mut s, f, m: if i % 2 == 0 { 1.0 } else { -1.0 } }; let (hx, hz) = match q.kind { Overlook | Camp | Salvage | Wreck => (0.0, 0.0), Fuel | Croft => (18.0, 15.0), Hayfield | Orchard | Plot => (16.0, 14.0), _ => (11.0, 11.0) }; if hx > 0.0 { let (hx, hz) = if q.face % 2 == 0 { (hx, hz) } else { (hz, hx) }; l.s.pad(0., 0., hx, hz, 13.0) }
    let bed = Bld::new("cabin", Use::Cabin, 3, 2, 1, Roof::Gable).tint(wall).roof_tint(roof);
    match q.kind {
        Cabin => { l.b(0., 1.5, 0, if i % 3 == 0 { Bld::new("cabin", Use::Cabin, 2, 2, 2, Roof::Gable).tint(wall).roof_tint(roof) } else { bed.porch() }); l.p("picnic_table", -8.5, -5., 0.3); for k in 0..3 { for j in 0..(3 - k) { let t = (j * 2 + k * 3 + i) % 5; l.put("nature/log_a", 9.6 + j as f32 * 0.62 + k as f32 * 0.31, 2. + t as f32 * 0.09 - 0.18, if (j + k) % 2 == 0 { W } else { E } + (t as f32 - 2.0) * 0.02, Y::Up(k as f32 * 0.44), 0.68 + t as f32 * 0.025, [[255, 250, 240], [236, 226, 214], [250, 236, 214]][t % 3]) } } l.p("nature/stump_a", 8.6, -4., 0.4); l.p("barrel", -8.6, 3., 0.); l.fence("fence_wood", (-11., -10.), (11., -10.), &[11.]); l.loot(LootKind::Floor, -8.5, -7.4, 0.) }
        // pumps are live in play: World Systems turns every clutter/gas_pump into a fuel point
        Fuel => { l.pave(-18., -15., 18., 1., Cover::Asphalt); l.p("gas_canopy", 0., -7., W); l.p("gas_pump", -2.4, -7., W); l.p("gas_pump", 2.4, -7., E); l.b(0., 7.5, 0, Bld::new("modern", Use::Shop, 4, 2, 1, Roof::Flat).roof_access().accent(col)); l.t("car_sedan", -1., -11.4, E, col); l.p("billboard", 15., -11., 0.4); l.p("dumpster", 13.5, 6., W); l.stores(-14., 4.); l.t("van", -13., -5., 0.2, 0xF4EBD3); l.p("trash_can", 6., -2., 0.); l.loot(LootKind::Chest, -14.5, 9., 0.) }
        Overlook => { l.p("bench", -2.2, -3., N); l.p("bench", 2.2, -3., N); l.p("statue_surveyor", 0., 3., N); l.p("picnic_table", -5.5, 3., 0.5); l.p("sign_road", 5., 5., S); l.fence("wall_stone", (-7.5, -6.), (7.5, -6.), &[]); l.p("planter", 4.6, 1., 0.); l.loot(LootKind::Chest, 0., 5.4, S); l.loot(LootKind::Floor, -5.5, 5.6, 0.) }
        Mast => { l.p("radio_mast", 8.5, 6., 0.); l.b(-5., 2.5, 0, Bld::new("modern", Use::Lab, 2, 2, 1, Roof::Flat).accent(col)); l.p("solar_panel", 6., -4., 0.); l.p("solar_panel", 9., -4., 0.); l.put("antenna_dish", -8., -7., 0.4, Y::Ground, 1.3, WHITE); l.fence("fence_chain", (-12., -11.), (12., -11.), &[12.]); l.fence("fence_chain", (12., -11.), (16.5, -11.), &[]); l.fence("fence_chain", (16.5, -11.), (16.5, 9.), &[]); l.p("crate_wood", 1.5, 5.5, 0.2); l.loot(LootKind::Floor, 2.6, 8., 0.) }
        Salvage => { l.put("container_open", 0., 0., 0.35, Y::Tilt, 1.0, mesh::rgb(col)); l.put("shipping_container", 6.5, 3., 1.3, Y::Tilt, 1.0, mesh::rgb([MUSTARD, 0xF4EBD3, TEAL][i % 3])); l.stores(-5.5, 1.5); l.stores(3., -5.); l.p("pallet", -3., -5., 0.6); l.p("tent", -7.5, 6., 0.9); l.loot(LootKind::Chest, -2.7, 0.8, 0.35 + W); l.loot(LootKind::AmmoBox, -4.4, 4.2, 0.) }
        Ruin => { l.b(0., 0., 0, Bld::new("brick", Use::Ruin, 3, 2, 2, Roof::Flat).tint(0xF0E4D0)); l.fence("wall_stone", (-10., -9.), (10., -9.), &[9., 14.]); l.fence("wall_stone", (-10., -9.), (-10., 6.), &[8.]); l.p("nature/rock_m_a", 9.6, 0., 0.7); l.p("nature/rock_s_a", 8.4, 4., 0.2); l.p("nature/rock_m_b", -4., 8., 1.7); l.p("nature/bush_a", 8.5, -6., 0.); l.p("campfire", -7.5, -4., 0.); l.loot(LootKind::Floor, -7., -6., 0.) }
        Boathouse => { l.b(0., 4., 0, Bld::new("barn", Use::Garage, 3, 2, 1, Roof::Gable).tint(wall).roof_tint(roof)); l.hull(-7.5, -6., 0.1, 1.2, col); l.p("barrel", 6., -4., 0.); l.stores(8., 2.); l.p("bench", 3., -9., N); let a = l.f.at(0., -9.); let d = l.f.at(0., -1.); let n = i32::from(i % 2 == 0); l.s.dock(a.0, a.1, d, 4, n, 3); l.loot(LootKind::Floor, -10., -4., 0.) }
        Hayfield => { l.pave(-15., -4., 15., 13., Cover::Field); l.put("windpump", -12., -9., 0.5, Y::Ground, 1.0, WHITE); for (x, z) in [(-9., 2.), (-3., 6.), (4., 1.), (9., 8.), (11., -1.)] { l.p("hay_round", x, z, x) } l.t("tractor", 5., -9., 0.8, col); l.fence("fence_wood", (-16., -5.5), (16., -5.5), &[16.]); l.fence("fence_wood", (-16., 14.), (16., 14.), &[8.]); for k in 0..4 { l.put("hay_bale", 10. + (k % 2) as f32 * 1.5, -10., 0., Y::Up((k / 2) as f32 * 0.64), 1.0, WHITE) } l.loot(LootKind::Chest, -8.5, -9., 0.); l.loot(LootKind::Floor, 4., 4., 0.) }
        Camp => { for (k, (x, z, r)) in [(-4.5, 1., 0.9f32), (0.5, 5., 0.), (5.2, 1.5, -0.9)].into_iter().enumerate() { l.t("tent", x, z, r, [0xFFFFFF, col, 0xF0D8B8][k]) } l.p("campfire", 0., -0.6, 0.); l.put("nature/log_a", 0., -3.4, 0., Y::Ground, 0.6, WHITE); l.p("crate_wood", -3.4, -4.6, 0.3); l.p("barrel", 5., -3., 0.); l.p("picnic_table", 6.8, -6., 0.4); l.loot(LootKind::Floor, -1.8, 2.6, 0.); l.loot(LootKind::Chest, 3., 6.5, 0.2) }
        Watch => { l.b(0., 0., 0, Bld::new("cabin", Use::Cabin, 3, 3, 3, Roof::Flat).roof_access().tint(wall).accent(AMBER)); l.stores(-9.6, -4.); l.p("bench", 9., -4., N); l.p("barrel", 9., 3., 0.); l.t("car_pickup", -9.8, 5., 0.1, col) }
        Plot => { l.pave(-15., -4., 6., 13., Cover::Dirt); for (x, z) in [(-11., 0.), (-11., 7.), (-3.5, 3.)] { l.p("greenhouse", x, z, 0.) } for k in 0..4 { l.p("planter", 3., 0. + k as f32 * 2.4, 0.); l.p("planter", 4.8, 0. + k as f32 * 2.4, 0.) } l.b(11., 5., 0, Bld::new("barn", Use::Garage, 2, 2, 1, Roof::Gable).tint(wall).roof_tint(roof)); l.fence("hedge", (-16., -8.), (16., -8.), &[20.]); l.p("barrel", 6., -5., 0.); l.loot(LootKind::Chest, -3.5, 3., 0.); l.loot(LootKind::Floor, -11., 3.6, 0.) }
        Pumphouse => { l.p("water_tower", 6., 4., 0.); l.b(-5., 1., 0, Bld::new("brick", Use::Garage, 2, 2, 1, Roof::Flat).accent(col)); l.fence("fence_chain", (-11., -9.), (11., -9.), &[11.]); l.p("barrel", 0.8, 3., 0.); l.p("barrel", 1., 4.1, 0.); l.p("crate_stack", 6., -5., 0.3); l.loot(LootKind::Chest, 6., 8.6, S) }
        Orchard => { for (x, z) in [(-11., 0.), (-4., 1.), (3., -0.5), (-10., 8.), (-3., 8.5), (4., 8.)] { l.put("nature/oak_b", x, z, x, Y::Ground, 0.72, if i % 2 == 0 { [255, 226, 170] } else { [255, 255, 236] }) } l.b(12., 5., 1, Bld::new("barn", Use::Barn, 2, 2, 1, Roof::Gable).tint(wall).roof_tint(roof)); l.t("market_stall", 0., -8., N, col); l.p("crate_wood", 2.8, -8., 0.1); l.p("crate_wood", 4.2, -7.7, 0.5); l.fence("hedge", (-15., -5.), (7., -5.), &[14.]); l.fence("hedge", (-15., 13.), (5., 13.), &[]); l.t("car_pickup", 9., -9., E, col); l.loot(LootKind::Floor, 0., -6.2, 0.); l.loot(LootKind::Floor, -7., 4.5, 0.) }
        Croft => { l.b(-6., 1., 0, house(i).tint([CREAM, MINT, PEACH, BLUE, STRAW][i % 5]).roof_tint(roof)); l.b(11., 4., 0, Bld::new("barn", Use::Garage, 2, 2, 1, Roof::Gable).tint(wall)); l.fence("wall_stone", (-17., -13.), (17., -13.), &[11., 28.]); l.fence("wall_stone", (-17., -13.), (-17., 12.), &[]); l.t("car_pickup", 11., -5., 0., col); l.p("mailbox", -4., -12., N); l.p("swing_set", 3., 11., 0.1); l.stores(6., -1.) }
        Wreck => { l.hull(0., 0., 0.5, 1.9, col); l.stores(-6., 2.); l.p("nature/log_a", 5.5, -2., 0.8); l.p("crate_wood", 4., 4., 0.5); l.p("campfire", -4., -5., 0.); l.p("tent", 6.5, 6.5, -0.6); l.loot(LootKind::Chest, -3.2, 4.4, 0.4); l.loot(LootKind::Floor, -4., -7., 0.) }
    }
}
