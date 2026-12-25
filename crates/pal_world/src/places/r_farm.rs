//! Region `farm`: Barrowmead, the grain country. Area (x; z): -480..0; 360..950 and the high fields -480..-200; 120..360. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! The village and its six old fields come from `inland::barrowmead`; everything here fills the green between them. The harvest is still running.
use super::*;
use crate::out::Info;

/// Everything this region puts on the island.
pub fn region(p: &mut Plan, seed: u64) {
    super::inland::barrowmead(p, seed); old_fields(p);
    // a second pen on the same drawing: `Site::new` would register the place twice
    let mut s = Site { c: vec2(-190., 520.), y: 8., rng: math::Rng::new(seed ^ 0xFA12), name: "Barrowmead".into(), p };
    lawns(&mut s); half_cut(&mut s); far_fields(&mut s); maze(&mut s); high_fields(&mut s); barrow_run(&mut s);
}
/// Harvest, surface and solidity of this region's own meshes (`farm/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> { grain::info(name) }
/// The new farm. It lands switched off: `places::REGIONS` still names `region`; putting `region_new` there turns it on.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) { grain::region(p, seed) }

/// The six fields of `barrowmead` grow to 1 m from their hedge; both red barns keep their oxblood instead of drawing a colour by seed.
fn old_fields(p: &mut Plan) {
    for (x0, z0, x1, z1) in [(-278., 388., -186., 446.), (-172., 392., -98., 448.), (-366., 460., -290., 562.), (-370., 582., -282., 644.), (-166., 598., -78., 652.), (-264., 604., -208., 670.)] {
        let c = vec2((x0 + x1) * 0.5, (z0 + z1) * 0.5); if let Some(f) = p.crops.iter_mut().find(|f| { let (a, b) = f.bounds(); ((a + b) * 0.5).distance(c) < 1.0 }) {
            let (lo, hi) = (vec2(x0 - 0.5, z0 - 0.5), vec2(x1 + 0.5, z1 + 0.5)); f.poly = vec![lo, vec2(hi.x, lo.y), hi, vec2(lo.x, hi.y)]; if f.kind == Crop::Wheat { f.height = TALL }
            f.gaps = vec![(vec2(c.x, lo.y - 5.), vec2(c.x, hi.y + 5.), 1.5), (vec2(lo.x - 5., c.y), vec2(hi.x + 5., c.y), 1.2)] } }
    for b in p.blds.iter_mut().filter(|b| b.style == "barn" && b.tint == [255; 3] && b.finish == 255) { let (lo, hi) = b.rect(); let c = (lo + hi) * 0.5; if (-250. ..-185.).contains(&c.x) && (470. ..570.).contains(&c.y) { b.finish = 0 } }
}

// ---------------------------------------------------------------- helpers, world metres
type R = (f32, f32, f32, f32); // x0, z0, x1, z1
type Lane = (f32, f32, f32, f32, f32); // from, to, half width
fn crop(s: &mut Site, poly: &[(f32, f32)], kind: Crop, height: f32, rows: f32, lanes: &[Lane]) { s.p.crops.push(CropField { poly: poly.iter().map(|q| vec2(q.0, q.1)).collect(), kind, height, rows, gaps: lanes.iter().map(|l| (vec2(l.0, l.1), vec2(l.2, l.3), l.4)).collect() }) }
fn plot(s: &mut Site, r: R, kind: Crop, height: f32, rows: f32, lanes: &[Lane]) { crop(s, &[(r.0, r.1), (r.2, r.1), (r.2, r.3), (r.0, r.3)], kind, height, rows, lanes) }
/// Ploughed headland around a plot.
fn headland(s: &mut Site, r: R, m: f32) { s.p.paves.push(Pave { lo: vec2(r.0 - m, r.1 - m), hi: vec2(r.2 + m, r.3 + m), cover: Cover::Field }) }
fn at(s: &Site, x: f32, z: f32) -> (f32, f32) { (x - s.c.x, z - s.c.y) }
fn put(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32) { let q = at(s, x, z); s.prop(m, q.0, q.1, yaw) }
fn pay(s: &mut Site, k: LootKind, x: f32, z: f32, yaw: f32) { let q = at(s, x, z); s.loot(k, q.0, q.1, yaw) }
fn line(s: &mut Site, m: &str, a: (f32, f32), b: (f32, f32), gaps: &[f32]) { let (a, b) = (at(s, a.0, a.1), at(s, b.0, b.1)); s.fence(m, 5., a, b, gaps) }
fn ring(s: &mut Site, m: &str, r: R, gaps: [&[f32]; 4]) { let (a, b) = (at(s, r.0, r.1), at(s, r.2, r.3)); s.fence_rect(m, 5., a.0, a.1, b.0, b.1, gaps) }

/// Hides a crouched player (1.25 m) with a hand to spare.
const TALL: f32 = 1.5;
/// The two fenced lawns of the yard become a wheat plot and a sunflower garden; the garden's bales lie in its lane.
fn lawns(s: &mut Site) {
    let k = (-265.5, 566.5, -201.5, 580.5); headland(s, k, 0.); plot(s, k, Crop::Wheat, TALL, W, &[(-236., 562., -236., 586., 1.4)]);
    let g = (-177.5, 560.5, -138.5, 579.5); headland(s, g, 0.); plot(s, g, Crop::Sunflower, 1.9, W, &[(-182., 572., -134., 572., 2.6), (-170., 556., -170., 584., 1.3)]);
}
/// East of the yard: half of the field is down. The tractor stands on the edge of the cut, its bales behind it.
fn half_cut(s: &mut Site) {
    let r = (-105., 533., -53., 591.); headland(s, r, 1.); s.p.claim("farm", vec2(-110., 528.), vec2(-48., 595.), false);
    plot(s, (-79., 533., -53., 591.), Crop::Wheat, TALL, 0., &[(-84., 562., -48., 562., 1.4)]); plot(s, (-105., 533., -79., 591.), Crop::Stubble, 0.2, 0., &[]);
    let q = at(s, -81.5, 570.); s.tint("tractor", q.0, q.1, S, mesh::rgb(0xA8443A));
    for (x, z, y) in [(-84., 541., 0.1), (-84.5, 553., 0.), (-92., 547., 0.2), (-92.5, 562., 0.), (-100., 539., 0.1), (-100.5, 556., 0.), (-100., 574., 0.2)] { put(s, "hay_round", x, z, y) } pay(s, LootKind::Floor, -66., 562., 0.);
}
/// Along the river side: sunflowers by the road, barley above them, and a cart track between the two old fields.
fn far_fields(s: &mut Site) {
    s.p.claim("farm", vec2(-110., 452.), vec2(-40., 510.), false); s.p.claim("farm", vec2(-90., 376.), vec2(-38., 432.), false); s.p.claim("farm", vec2(-184., 384.), vec2(-174., 516.), false);
    crop(s, &[(-100., 458.), (-46., 458.), (-66., 482.), (-104., 504.)], Crop::Sunflower, 1.9, W, &[(-86., 454., -86., 500., 1.3)]);
    let b = (-85., 381., -44., 427.); headland(s, b, 1.); plot(s, b, Crop::Barley, 1.0, 0., &[(-64., 377., -64., 431., 1.3)]); ring(s, "fence_wood", (-87., 379., -42., 429.), [&[22.], &[], &[22.], &[25.]]); pay(s, LootKind::Floor, -64., 404., 0.);
    s.p.paves.push(Pave { lo: vec2(-181.2, 386.), hi: vec2(-176.8, 516.), cover: Cover::Dirt });
    for (x, z, y) in [(-184., 455.5, 0.3), (-182.2, 458.3, 1.2), (-119., 585., 0.4), (-116.6, 587., 1.5), (-283., 574., 0.2), (-281., 576.6, 1.1), (-195.5, 588., 0.8), (-114., 508., 0.2)] { put(s, "hay_round", x, z, y) }
    for (x, z) in [(-173.8, 459.), (-198.5, 590.), (-112., 470.)] { put(s, "crate_wood", x, z, 0.4); put(s, "crate_wood", x + 1.35, z + 0.3, 0.1) }
}
/// Blindman's Maze: no straight longer than 32 m, clearings, five mouths. The stalks are no wall, only a blindfold.
fn maze(s: &mut Site) {
    s.p.claim("farm", vec2(-434., 368.), vec2(-316., 458.), false);
    let paths: &[&[(f32, f32)]] = &[&[(-404., 368.), (-404., 384.), (-418., 384.), (-418., 404.), (-400., 404.), (-400., 420.), (-384., 420.), (-384., 408.), (-368., 408.), (-368., 392.), (-352., 392.), (-352., 380.), (-336., 380.), (-336., 412.), (-350., 412.), (-350., 440.), (-334., 440.), (-334., 458.)],
        &[(-336., 380.), (-316., 380.)], &[(-350., 426.), (-366., 426.), (-366., 440.), (-380., 440.), (-380., 456.)], &[(-418., 404.), (-418., 418.), (-434., 418.)], &[(-334., 446.), (-316., 446.)]];
    let mut lanes: Vec<Lane> = paths.iter().flat_map(|q| q.windows(2)).map(|w| (w[0].0, w[0].1, w[1].0, w[1].1, 1.5)).collect();
    for (x, z) in [(-400., 404.), (-368., 392.), (-336., 397.), (-350., 426.), (-380., 440.), (-334., 446.), (-418., 418.)] { lanes.push((x, z, x + 0.1, z, 4.2)) }
    crop(s, &[(-430., 372.), (-320., 372.), (-320., 455.), (-372., 455.), (-430., 428.)], Crop::Maize, 2.4, 0., &lanes);
    pay(s, LootKind::Chest, -350., 428., N); pay(s, LootKind::Floor, -368., 392., 0.); pay(s, LootKind::Floor, -334., 446., 0.); pay(s, LootKind::AmmoBox, -400., 404., 0.); put(s, "crate_wood", -353., 424.5, 0.3); put(s, "hay_bale", -347., 424., 0.5); put(s, "hay_bale", -338.5, 397., 1.4); put(s, "bench", -382.6, 440., W);
}
/// The harvest race: everyone dropped the barrow where they stood. Wheels point the way they ran.
fn barrow_run(s: &mut Site) {
    for (k, (x, z, yaw)) in [(-179.6, 392., S + 0.1), (-178., 408., S - 0.2), (-180.2, 424., 0.9), (-177.8, 441., S + 0.15), (-179.4, 465., -2.0), (-178.3, 484., S - 0.4), (-200.5, 474., S - 0.5), (-198., 497., 2.1), (-193., 512., S - 0.1), (-197., 529., S + 0.4), (-184.5, 541., 0.4), (-185.5, 559., S), (-184.5, 579., S + 0.2), (-188., 596., 1.1)].into_iter().enumerate() {
        let q = at(s, x, z); s.tint(["wheelbarrow", "wheelbarrow_loaded", "wheelbarrow_tipped"][k % 3], q.0, q.1, yaw, mesh::rgb([TEAL, 0xA8443A, MUSTARD, 0xF4EBD3, BLUE][k % 5])) }
}
/// Cut by hand: strips along the contour, and a wide stubble field above them.
fn high_fields(s: &mut Site) {
    s.p.claim("farm", vec2(-472., 183.), vec2(-203., 337.), false);
    for k in 0..6 { let x = -323. + k as f32 * 20.; let r = (x, if k == 5 { 204. } else { 188. }, x + 16., 332.); let gap = [(x - 4., 240., x + 20., 240., 1.4), (x - 4., 292., x + 20., 292., 1.4)]; let (c, h) = [(Crop::Stubble, 0.2), (Crop::Barley, 1.0), (Crop::Wheat, TALL), (Crop::Stubble, 0.2), (Crop::Barley, 1.0), (Crop::Stubble, 0.2)][k]; plot(s, r, c, h, 0., &gap) }
    plot(s, (-470., 186., -376., 290.), Crop::Stubble, 0.2, W, &[(-474., 240., -372., 240., 1.4)]);
    for i in 0..6 { for j in 0..7 { put(s, "hay_round", -462. + i as f32 * 15.5 + (j % 2) as f32 * 6., 193. + j as f32 * 15., i as f32 + j as f32 * 0.7) } }
    line(s, "wall_stone", (-374., 184.), (-374., 294.), &[32., 56.]); line(s, "wall_stone", (-470., 293.), (-375., 293.), &[22., 62.]); pay(s, LootKind::Floor, -423., 246., 0.); pay(s, LootKind::Floor, -255., 240., 0.);
}

/// The farm of stage B, complete in itself: nothing here uses a helper of the old farm above, so that one can be deleted as it stands.
#[allow(dead_code)]
mod grain {
use super::super::*;
use crate::out::Info;

/// Everything this region puts on the island.
pub fn region(p: &mut Plan, seed: u64) {
    let from = p.props.len(); let mut s = Site::new(p, "Barrowmead", -190., 520., 8., 110., true, seed);
    yard(&mut s); supper(&mut s); green(&mut s); meadow(&mut s); pasture(&mut s); fields(&mut s); barrow_run(&mut s); launder(&mut s); shelter(&mut s); cover(&mut s); mend(p, from);
}
/// Harvest, surface and solidity of this region's own meshes (`farm/...`, name without the prefix). None = breakable wood of middling strength.
/// Carts, stooks and ricks stand seven rifle hits, so the open fields have cover that belongs there.
pub fn info(name: &str) -> Option<Info> { let straw = |hp, yield_, surface| Some(Info { harvest: Some(Harvest { res: Resource::Wood, hp, yield_ }), surface, solid: true }); match name { "great_mill" => return straw(500., 80, Surface::Wood), "wall_stone_end" => return Some(Info { harvest: Some(Harvest { res: Resource::Brick, hp: 200., yield_: 20 }), surface: Surface::Rock, solid: true }), "rick" => return straw(340., 50, Surface::Grass), "hive_terrace" | "hive_mill" | "hive_tower" | "hive_light" => return straw(230., 24, Surface::Wood), "hive_cottage" => return straw(210., 16, Surface::Wood), "bee_shed" => return straw(420., 60, Surface::Wood), "stook" => return straw(210., 14, Surface::Grass), "hay_cart" => return straw(260., 40, Surface::Wood), _ => {} }
    let i = |surface, solid| Some(Info { harvest: None, surface, solid }); match name { "patience" | "patience_reel" | "patience_front" | "patience_rear" | "launder_bay" => i(Surface::Metal, true), "wall_post" | "launder_pier" | "dew_pond" | "hive_peak" => i(Surface::Rock, true), "mast_ball" | "mast_cones" => i(Surface::Wood, true), "model_road" | "model_beach" => i(Surface::Sand, false), "model_field" | "model_hedge" => i(Surface::Grass, false), "model_bridge" => i(Surface::Wood, true), "race_flag" | "field_lunch" | "puddle" | "ducks" | "hens" => i(Surface::Wood, false), _ => None } }

/// The farm village around the great barn, local metres around (-190, 520).
fn yard(s: &mut Site) {
    s.pad(0., 7., 80., 69., 34.); // bare earth only where the work is: before the doors, along the sheds, under the table; everything between is grass with ways worn through it
    for (a, b, c, d) in [(-48., -21., -13., -11.5), (-16., -48., -7., -20.), (-48., -53., -13., -50.), (-55., 15., -48., 41.), (-35., 23., -5., 29.5), (-41., 11., -21., 22.5), (58., -36., 78., -4.)] { s.pave(a, b, c, d, Cover::Dirt) }
    s.bld(-30., -34., 2, Bld::new("barn", Use::Barn, 6, 6, 2, Roof::Gable).front_gable().hall(3).finish(0)); s.bld(-60., 28., 3, Bld::new("barn", Use::Barn, 5, 2, 1, Roof::Gable).tint(0xF6E0C8)); s.bld(-20., 34., 0, Bld::new("barn", Use::Garage, 5, 2, 1, Roof::Gable).roof_tint(0xE0C890).finish(0)); s.bld(68., -24., 1, Bld::new("barn", Use::Garage, 3, 2, 1, Roof::Gable));
    s.home(34., -24., 2, Bld::new("suburb", Use::House, 4, 3, 2, Roof::Gable).front_gable().porch().tint(CREAM).roof_tint(0xC98A6A), 7., 12., 12., Fence::Picket, Yard::Orchard); s.home(38., 24., 0, house(2).tint(STRAW), 5., 10., 7., Fence::None, Yard::Veg);
    // its fence: open at the drive, closed at the back by the sunflowers' own fence
    dyke(s, (-165., 530.6), (-154.8, 530.6), &[]); dyke(s, (-165., 531.), (-165., 559.), &[]); dyke(s, (-135., 531.), (-135., 559.), &[]);
    for (x, z, k) in [(-66., -36., 1.1f32), (-60.5, -31., 0.9), (-67., -28.5, 0.72)] { s.put("silo", x, z, 0., Y::Ground, k, WHITE) } s.put("windpump", 62., 22., 0.3, Y::Ground, 1.35, WHITE); s.prop("water_tower", 66., 46., 0.);
    s.prop("tractor", -8., -9., 0.9); s.tint("car_pickup", 6., 8.5, E, mesh::rgb(CORAL)); s.tint("tractor", -38., 24., 0.3, mesh::rgb(TEAL));
    for (x, z) in [(-44., -8.), (-41.5, -8.), (-43., -5.9), (-6., 21.), (-3.8, 20.6), (12., -12.)] { s.prop("hay_round", x, z, x) } for k in 0..3 { for i in 0..(5 - k) { s.put("hay_bale", -52. + i as f32 * 1.5 + k as f32 * 0.75, 9.5, 0., Y::Up(k as f32 * 0.64), 1.0, WHITE) } } s.stores(-14., 9.); s.stores(-2., -20.); s.loot(LootKind::Chest, -47., 7.6, S);
    line(s, "fence_wood", (-178., 560.), (-138., 560.), &[8.]); dyke(s, (-138., 560.5), (-138., 580.), &[]); dyke(s, (-178., 580.), (-138., 580.), &[9.]); dyke(s, (-178., 560.5), (-178., 580.), &[10.]);
}

// ---------------------------------------------------------------- helpers, world metres
type R = (f32, f32, f32, f32); // x0, z0, x1, z1
type Lane = (f32, f32, f32, f32, f32); // from, to, half width
fn crop(s: &mut Site, poly: &[(f32, f32)], kind: Crop, height: f32, rows: f32, lanes: &[Lane]) { s.p.crops.push(CropField { poly: poly.iter().map(|q| vec2(q.0, q.1)).collect(), kind, height, rows, gaps: lanes.iter().map(|l| (vec2(l.0, l.1), vec2(l.2, l.3), l.4)).collect() }) }
fn plot(s: &mut Site, r: R, kind: Crop, height: f32, rows: f32, lanes: &[Lane]) { crop(s, &[(r.0, r.1), (r.2, r.1), (r.2, r.3), (r.0, r.3)], kind, height, rows, lanes) }
/// Ploughed headland around a plot.
fn headland(s: &mut Site, r: R, m: f32) { s.p.paves.push(Pave { lo: vec2(r.0 - m, r.1 - m), hi: vec2(r.2 + m, r.3 + m), cover: Cover::Field }) }
fn at(s: &Site, x: f32, z: f32) -> (f32, f32) { (x - s.c.x, z - s.c.y) }
fn put(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32) { let q = at(s, x, z); s.put(m, q.0, q.1, yaw, lie(m), 1.0, WHITE) }
/// What stands on wheels or lies on the ground follows the slope; posts and tables stay upright.
fn lie(m: &str) -> Y { if ["wheelbarrow", "tractor", "cart", "bicycle", "hay_", "lunch", "log_pile"].iter().any(|k| m.contains(k)) { Y::Tilt } else { Y::Ground } }
fn pay(s: &mut Site, k: LootKind, x: f32, z: f32, yaw: f32) { let q = at(s, x, z); s.loot(k, q.0, q.1, yaw) }
fn line(s: &mut Site, m: &str, a: (f32, f32), b: (f32, f32), gaps: &[f32]) { let (a, b) = (at(s, a.0, a.1), at(s, b.0, b.1)); s.fence(m, 5., a, b, gaps) }
/// A swath: up to 7 m of stubble with one row of plants down its middle, so the cut reads as stripes and costs one patch per 4 m.
/// `place::crops` moves its grid by a metre at some sizes, which would split the row into small patches: take the widest size it leaves alone.
fn swath(s: &mut Site, a: Vec2, b: Vec2) {
    let d = (b - a).normalize_or(Vec2::Y); let (c, half) = ((a + b) * 0.5, a.distance(b) * 0.5); let skew = 2.0 * (d.x * d.y).abs(); let still = |x: f32, y: f32| (x + y * skew + 0.12).rem_euclid(2.0) < 0.98;
    let (mut w, mut l) = (2.6, half); 'pick: for i in 0..if half < 5.0 { 1 } else { 20 } { let l1 = half - i as f32 * 0.05; for j in 0..32 { let w1 = 3.5 - j as f32 * 0.05; if still(w1, l1) && (half > 12.0 || still(l1, w1)) { (w, l) = (w1, l1); break 'pick } } }
    let (n, d1) = (d.perp() * w, d * l); crop(s, &[c - d1 - n, c + d1 - n, c + d1 + n, c - d1 + n].map(|q| (q.x, q.y)), Crop::Stubble, 0.2, d.x.atan2(d.y), &[]) }
fn along(a: (f32, f32), b: (f32, f32)) -> Vec<Vec2> { let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let n = (a.distance(b) / 0.5).ceil().max(1.0) as i32; (0..=n).map(|i| a.lerp(b, i as f32 / n as f32)).collect() }
/// A field whose edges run aslant to its rows: the 4 m tiles would end in steps there, so the block stays back and one row of small patches follows the edge.
fn field(s: &mut Site, poly: &[(f32, f32)], kind: Crop, h: f32, rows: f32, lanes: &[Lane]) {
    let v: Vec<Vec2> = poly.iter().map(|q| vec2(q.0, q.1)).collect(); let n = v.len(); let mid = v.iter().fold(Vec2::ZERO, |a, b| a + *b) / n.max(1) as f32; let mut block = v.clone();
    for i in 0..n { let (a, b) = (v[i], v[(i + 1) % n]); let len = a.distance(b); let d = (b - a).normalize_or(Vec2::X); let turn = (2.0 * (d.x.atan2(d.y) - rows)).sin().abs(); if turn < 0.1 || len < 8.0 { continue }
        let inn = if d.perp().dot(mid - a) > 0.0 { d.perp() } else { -d.perp() }; edge_row(s, a + inn * 0.95 + d, b + inn * 0.95 - d, kind, h, lanes); let side = |q: Vec2| (q - a).dot(inn) - 1.3;
        let mut out = vec![]; for k in 0..block.len() { let (p, q) = (block[k], block[(k + 1) % block.len()]); let (x, y) = (side(p), side(q)); if x >= 0.0 { out.push(p) } if (x >= 0.0) != (y >= 0.0) { out.push(p.lerp(q, x / (x - y))) } } if out.len() > 2 { block = out } }
    let q: Vec<(f32, f32)> = block.iter().map(|q| (q.x, q.y)).collect(); crop(s, &q, kind, h, rows, lanes) }
/// One straight row of 2 m patches, whatever the angle. `place::crops` centres small patches on the line only when its grid is shifted by a metre: find a width that shifts it.
fn edge_row(s: &mut Site, a: Vec2, b: Vec2, kind: Crop, h: f32, lanes: &[Lane]) {
    let d = (b - a).normalize_or(Vec2::X); let (c, half) = ((a + b) * 0.5, a.distance(b) * 0.5); let skew = 2.0 * (d.x * d.y).abs(); let (mut w, mut l) = (0.95, half); 'pick: for i in 0..24 { for j in 0..19 { let (w1, l1) = (0.9 + j as f32 * 0.05, half - i as f32 * 0.05); if (0.02..0.98).contains(&((w1 + l1 * skew + 0.12).rem_euclid(2.0) - 1.0)) { (w, l) = (w1, l1); break 'pick } } }
    let (n, d1) = (d.perp() * w, d * l); crop(s, &[c - d1 - n, c + d1 - n, c + d1 + n, c - d1 + n].map(|q| (q.x, q.y)), kind, h, d.x.atan2(d.y), lanes) }
/// A field does not end like a table: outside its edge stand thinner, lower stalks in short runs, with trampled gaps between them. `skip`: sides without one, where a path runs.
fn fringe(s: &mut Site, poly: &[(f32, f32)], kind: Crop, h: f32, lanes: &[Lane], skip: &[usize]) {
    let v: Vec<Vec2> = poly.iter().map(|q| vec2(q.0, q.1)).collect(); let n = v.len(); let mid = v.iter().fold(Vec2::ZERO, |a, b| a + *b) / n.max(1) as f32;
    for i in (0..n).filter(|i| !skip.contains(i)) { let (a, b) = (v[i], v[(i + 1) % n]); let len = a.distance(b); let d = (b - a).normalize_or(Vec2::X); let out = if d.perp().dot(mid - a) > 0.0 { -d.perp() } else { d.perp() }; let (mut t, mut k) = (0.5f32, 0i32);
        while t + 2.5 < len && k < 60 { let r = |m: i32| math::hash2(k + i as i32 * 64, m, (mid.x.abs() + mid.y.abs()) as u32); let l = (4.0 + 5.0 * r(1)).min(len - t); let o = out * (0.75 + 0.6 * r(2)); if r(3) > 0.2 { edge_row(s, a + d * t + o, a + d * (t + l) + o, kind, h * (0.42 + 0.3 * r(4)), lanes) } t += l + 0.6 + 2.0 * r(5); k += 1 } } }
/// Dry ground between the plants is straw, not brick: the plain soil colour is multiplied, grass hardly changes.
fn straw(s: &mut Site, r: R) { s.p.looks.push(Look { lo: vec2(r.0, r.1), hi: vec2(r.2, r.3), fade: 4.0, tint: [0.94, 1.0, 1.10], grass: 1.0 }) }
/// Rail fence the way it is after some years: here a panel down, there one missing, and a stile where people climb over.
fn rails(s: &mut Site, a: (f32, f32), b: (f32, f32), gaps: &[f32], stile: f32) {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let d = (b - a).normalize_or(Vec2::X); let yaw = (-d.y).atan2(d.x); let n = (a.distance(b) / 5.0).round() as i32;
    for i in 0..n { let l = (i as f32 + 0.5) * 5.0; let gate = gaps.iter().any(|g| ((g / 5.0).floor() - i as f32).abs() < 0.5); let h = math::hash2(i, (a.x + a.y) as i32, 78); let q = a + d * l; let q = at(s, q.x, q.y); let over = (stile - l).abs() < 2.5; if over { s.put("stile", q.0, q.1, yaw, Y::Ground, 1.0, WHITE) } if gate { s.put("field_gate_wide_open", q.0, q.1, yaw, Y::Ground, 1.0, WHITE); continue } if h < 0.08 && !over { continue }
        s.put(if h < 0.24 && !over { "farm/fence_fallen" } else { "farm/fence_rail" }, q.0, q.1, yaw, Y::Span, 1.0, WHITE) } }
/// Field wall a crouched player can shoot over and a standing one can jump (1.35 m): never scaled above 1.04. The panels fill the way from `a` to `b` exactly, so corners meet. `gaps` in metres from `a`, each wide enough for a cart.
/// It stands in runs of two, four or six panels (near the yard two or four), swings a little with the ground, and between two runs one panel has come down: whoever stands on the
/// wrong side gets through there. In the middle of a long run people climb over a stile. `mend` gives every open end its steps, so only the ends with a gate post stay square.
fn dyke(s: &mut Site, a: (f32, f32), b: (f32, f32), gaps: &[f32]) {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let u = (b - a).normalize_or(Vec2::X); let full = a.distance(b); let n = (full / 5.15).ceil().max(1.0) as i32; let len = full / n as f32; let big = (len / 4.94).max(0.97); let h = |i: i32, k: i32| math::hash2(i, k + a.x as i32, 85);
    let sway = if n < 6 { 0.0 } else { 0.7 }; let way = |l: f32| a + u * l + u.perp() * sway * ((l * 0.13 + h(0, 40) * 6.28).sin() * (l / 9.0).min((full - l) / 9.0).clamp(0.0, 1.0)); let gate = |i: i32| gaps.iter().any(|g| (g - (i as f32 + 0.5) * len).abs() < len * 0.5 + 0.9);
    let near = ((a + b) * 0.5).distance(vec2(-190., 520.)) < 125.; let long = |i: i32| match h(i, 6) { x if x < 0.3 => 2, x if x < 0.7 || near => 4, _ => 6 }; let (mut run, mut most) = (0, long(0));
    for i in 0..n { let (p0, p1) = (way(i as f32 * len), way((i + 1) as f32 * len)); let q = (p0 + p1) * 0.5; let d = (p1 - p0).normalize_or(u); let yaw = (-d.y).atan2(d.x);
        if gate(i) { for (at_end, e) in [(i > 0 && !gate(i - 1), p0 + d * 0.24), (i + 1 < n && !gate(i + 1), p1 - d * 0.24)] { if at_end { let e = at(s, e.x, e.y); s.put("farm/wall_post", e.0, e.1, yaw, Y::Ground, 1.0, WHITE) } } run = 0; most = long(i); continue }
        if run >= most && i + 2 < n && !gate(i + 1) && !gate(i + 2) { run = 0; most = long(i); for k in 0..3 { let g = q + d * (k as f32 * 1.1 - 1.1) + d.perp() * (1.7 * h(i, 7 + k) - 0.85); let g = at(s, g.x, g.y); s.put(if k % 2 == 0 { "nature/rock_s_a" } else { "nature/rock_s_b" }, g.0, g.1, h(i, 11 + k) * 6.28, Y::Ground, 0.36, WHITE) } continue }
        run += 1; let w = at(s, q.x, q.y); s.put("wall_stone", w.0, w.1, yaw, Y::Span, big, WHITE); if run == 3 && most == 6 { s.put("stile", w.0, w.1, yaw, Y::Ground, 1.12, WHITE) }
        if h(i, 1) < 0.22 { let g = q + d.perp() * if h(i, 2) < 0.5 { 1.1 } else { -1.1 }; let g = at(s, g.x, g.y); s.put(["nature/fern_a", "nature/fern_a", "nature/flowers_b"][(h(i, 3) * 2.99) as usize], g.0, g.1, h(i, 4) * 6.28, Y::Ground, 0.6 + 0.3 * h(i, 5), WHITE) } } }
/// The last panel of every wall that ends in the open steps down to the ground, with the fallen stones before it. An end is closed when another wall meets it or a gate post stands there.
/// Looks at everything placed since `from`; a panel open on both sides stays whole on one.
fn mend(p: &mut Plan, from: usize) {
    let ends = |q: &Prop| { let e = vec2(q.yaw.cos(), -q.yaw.sin()) * 2.5 * q.scale; (q.p - e, q.p + e) }; let near = |a: Vec2, b: Vec2, q: Vec2| q.distance(a + (b - a) * ((q - a).dot(b - a) / (b - a).length_squared().max(0.01)).clamp(0.0, 1.0));
    let walls: Vec<(usize, Vec2, Vec2)> = p.props.iter().enumerate().skip(from).filter(|(_, q)| q.mesh == "clutter/wall_stone").map(|(i, q)| { let (a, b) = ends(q); (i, a, b) }).collect(); let posts: Vec<Vec2> = p.props.iter().skip(from).filter(|q| q.mesh == "farm/wall_post").map(|q| q.p).collect();
    for &(i, a, b) in &walls { let open = |e: Vec2| !walls.iter().any(|w| w.0 != i && near(w.1, w.2, e) < 0.9) && !posts.iter().any(|q| q.distance(e) < 1.0); let turn = if open(b) { 0.0 } else if open(a) { std::f32::consts::PI } else { continue }; let q = &mut p.props[i]; q.mesh = "farm/wall_stone_end".into(); q.yaw += turn } }
/// Cover between the fields: what somebody working there left behind. Never two equal pieces within 40 m; only where no rick, heap or wall of ours stands.
fn cover(s: &mut Site) {
    for (m, x, z, yaw, c) in [
        // fields: straw and carts on the stubble, clamps on ploughed ground, stones where the plough turned them up
        ("bale_rounds", -268., 383., 0.5, WHITE), ("stone_heap", -232., 441., 0.8, WHITE), ("bale_stack", -95., 470., 0.6, WHITE), ("farm_trailer", -92., 520., 1.25, mesh::rgb(TEAL)), ("root_clamp", -98., 545., 1.3, WHITE), ("stone_heap", -240., 634., 0.3, WHITE), ("farm_trailer", -196., 598., 0.25, mesh::rgb(CORAL)),
        ("bale_rounds", -188., 481., 1.2, WHITE), ("bale_stack", -185., 543., 0.2, WHITE), ("log_stack", -210., 569., 0.1, WHITE), ("farm_trailer", -128., 630., 0.05, mesh::rgb(MUSTARD)), ("bale_rounds", -40., 612., 0.9, WHITE), ("farm_trailer", -18., 514., 0.9, mesh::rgb(CORAL)), ("log_stack", -15., 474., 0.4, WHITE),
        // the village: what the yards, the orchard and the vegetable plots need this week
        ("root_clamp", -88., 492., 0.4, WHITE), ("bale_stack", -138., 601., 0.2, WHITE), ("stone_heap", -158., 611., 0.7, WHITE), ("root_clamp", -157., 566., 0.0, WHITE), ("bale_rounds", -180., 617., 0.8, WHITE), ("bale_stack", -254., 507., 0.6, WHITE), ("log_stack", -242., 452., 0.1, WHITE),
        ("log_stack", -114., 573., 1.4, WHITE), ("bale_rounds", -114., 481., 0.3, WHITE), ("farm_trailer", -168., 482., 0.3, mesh::rgb(BLUE)), ("root_clamp", -250., 573., 0.2, WHITE),
        // the meadows and the edge of the woods
        ("stone_heap", -380., 542., 1.1, WHITE), ("bale_stack", -426., 478., 0.4, WHITE), ("stone_heap", -424., 512., 0.2, WHITE), ("log_stack", -345., 605., 0.7, WHITE), ("log_stack", -290., 660., 1.2, WHITE), ("log_stack", -88., 655., 0.5, WHITE), ("stone_heap", -98., 700., 0.6, WHITE), ("log_stack", -343., 672., 0.2, WHITE),
        ("stone_heap", -328., 703., 0.9, WHITE), ("log_stack", -226., 732., 1.0, WHITE), ("log_stack", -184., 767., 0.3, WHITE), ("stone_heap", -18., 716., 0.4, WHITE), ("stone_heap", -92., 846., 1.4, WHITE)] { let q = at(s, x, z); s.put(m, q.0, q.1, yaw, Y::Tilt, 1.0, c) } }
fn rick(s: &mut Site, x: f32, z: f32, yaw: f32, c: u32) { let q = at(s, x, z); s.put("farm/rick", q.0, q.1, yaw, Y::Tilt, 1.0, mesh::rgb(c)) }
/// Stones the plough turned up in a hundred years, carried to one heap where it cannot go anyway.
fn cairn(s: &mut Site, x: f32, z: f32, yaw: f32) { for (m, dx, dz, k) in [("nature/rock_m_a", 0.0f32, 0.0f32, 1.12f32), ("nature/rock_s_a", 1.5, 0.7, 1.1), ("nature/rock_s_b", -1.3, 0.9, 1.0), ("nature/rock_s_a", -0.6, -1.4, 0.8)] { let q = vec2(x, z) + Vec2::from_angle(yaw).rotate(vec2(dx, dz)); let q = at(s, q.x, q.y); s.put(m, q.0, q.1, yaw + dx, Y::Ground, k, WHITE) } }
/// Two wheel ruts, painted only.
fn ruts(s: &mut Site, pts: &[(f32, f32)]) { for e in [-0.85f32, 0.85] { let n = pts.len(); let q: Vec<(f32, f32)> = (0..n).map(|i| { let v = |k: usize| vec2(pts[k].0, pts[k].1); let d = (v((i + 1).min(n - 1)) - v(i.saturating_sub(1))).normalize_or(Vec2::X); let q = v(i) + d.perp() * e; (q.x, q.y) }).collect(); trod(s, &q, 0.42) } }
/// A piece fastened to a wall: its height belongs to the building (all of them stand on the yard's level), not to the ground below.
fn on_wall(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32) { let q = at(s, x, z); s.put(m, q.0, q.1, yaw, Y::Abs(7.9), 1.0, WHITE) }
fn hues(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, c: u32) { let q = at(s, x, z); s.put(m, q.0, q.1, yaw, lie(m), 1.0, mesh::rgb(c)) }
/// Foot path trodden into the ground: painted, never graded.
fn trod(s: &mut Site, pts: &[(f32, f32)], half: f32) { s.p.paths.push(Road { pts: pts.iter().map(|q| vec2(q.0, q.1)).collect(), half, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "trodden path".into() }) }

/// The yard on the evening of the harvest: the table is being laid between the two barns, everything else stands where work stopped.
fn supper(s: &mut Site) {
    put(s, "farm/supper_table", -221., 536.5, 0.12); for (x, z, y) in [(-221.5, 532.2, 0.12), (-220.4, 541., 0.12)] { put(s, "farm/bunting", x, z, y) } put(s, "campfire", -212., 541.5, 0.); put(s, "bench", -209.4, 542.4, -W); put(s, "barrel", -227.4, 535.6, 0.3); put(s, "barrel", -227.6, 537., 1.0); put(s, "log_pile", -212.6, 546.4, 0.1);
    // weighing-in by the barn's doors: the barrow race ends its first leg here
    hues(s, "farm/hay_cart", -199., 487., 0.5, BLUE); for (x, z, y) in [(-201.2, 497.6, 0.2), (-190.6, 489.5, 1.4), (-217., 503.4, 2.9), (-198., 547.6, 0.7)] { put(s, "farm/grain_sacks", x, z, y) } put(s, "pallet", -189., 494.5, 0.1); hues(s, "wheelbarrow_loaded", -194.6, 494.4, 2.3, CORAL); hues(s, "wheelbarrow_leaning", -204.2, 484., W, TEAL);
    // the ground tells the work: wheels from the road to every door, feet from the well to the table and the house, dark earth where animals and barrels stand
    for q in [&[(-204., 517.), (-209., 511.), (-216.5, 500.6)][..], &[(-212., 517.), (-219., 510.), (-223., 500.6)], &[(-236., 517.), (-232., 509.), (-229.5, 500.6)], &[(-204., 523.), (-207., 534.), (-210., 549.)], &[(-232., 523.), (-237., 532.), (-243., 546.)]] { ruts(s, q) }
    for (q, half) in [(&[(-194., 516.), (-198., 506.), (-200., 492.), (-199.5, 472.)][..], 2.3f32), (&[(-192., 515.), (-184., 507.), (-176., 500.), (-168., 497.)], 1.1), (&[(-184., 526.), (-185., 532.), (-196., 537.), (-212., 537.)], 1.2), (&[(-185., 534.), (-192., 543.), (-201., 547.)], 0.9), (&[(-183., 534.), (-180., 546.), (-175., 557.), (-169., 560.)], 0.8), (&[(-200., 486.), (-190., 484.), (-184., 483.)], 1.0)] { trod(s, q, half) }
    for (r, fade, tint) in [((-231., 500., -215., 502.6), 2.4f32, [0.66f32, 0.62, 0.60]), ((-218., 546.6, -202., 549.), 2.2, [0.68, 0.64, 0.62]), ((-245., 540., -243., 552.), 2.0, [0.70, 0.66, 0.62]), ((-209., 506., -204., 510.), 2.0, [0.68, 0.64, 0.62]), ((-186., 481., -180., 487.), 1.6, [0.74, 0.70, 0.66]), ((-204.6, 474., -199.5, 483.), 1.6, [1.10, 1.06, 0.78]), ((-229., 531., -213., 542.), 2.0, [0.86, 0.82, 0.78])] { s.p.looks.push(Look { lo: vec2(r.0, r.1), hi: vec2(r.2, r.3), fade, tint, grass: 0.25 }) }
    put(s, "farm/puddle", -206.4, 508., 0.5); put(s, "farm/ducks", -206.2, 508.2, 0.9); put(s, "farm/hen_run", -182.6, 484.2, W); put(s, "farm/hens", -191., 486.4, 0.6); put(s, "farm/hens", -199.6, 543.6, 2.1); hues(s, "washing_line", -177.6, 543., 0.35, 0xF4EBD3);
    for (x, z) in [(-211.6, 501.), (-210.7, 501.3), (-206.4, 501.), (-198.4, 548.2)] { put(s, "barrel", x, z, x) }
    // green along the tool barn's back: where plants stand the dressing puts no skip, and nobody gets caught between one and the wall
    for i in 0..9 { let q = at(s, -221.2 + i as f32 * 2.8, 560.0 + 0.25 * (i % 2) as f32); s.put(["nature/fern_a", "nature/flowers_b", "nature/bush_b"][i % 3], q.0, q.1, i as f32 * 1.9, Y::Ground, if i % 3 == 2 { 0.5 } else { 0.95 }, WHITE) }
    // the well stands where every path of the yard comes by; a milestone and a finger post where the road leaves
    put(s, "well", -184., 533.5, 0.3); put(s, "finger_post", -183.6, 526., 0.6); put(s, "milestone", -250., 525.4, 0.);
    // milk for the morning: churns by the road, the hand cart that brought them, a second cart at the field gate
    put(s, "milk_churns", -172.5, 525.8, S); hues(s, "hand_cart", -175.8, 528., 0.9, CORAL); put(s, "milk_churns", -188.2, 460.2, N); hues(s, "hand_cart", -185.4, 462.6, 2.0, TEAL);
    // water where two paths meet
    put(s, "trough", -192.6, 473., W); put(s, "trough", -254.6, 559.6, 0.2);
    // the back of the great barn is where people come from the wheat: shed, ladder, loft hatch with a hoist, a climber on the corner
    put(s, "farm/lean_to", -226.2, 468.3, 0.); on_wall(s, "farm/loft_hoist", -221.7, 469.72, 0.); put(s, "farm/wall_ladder", -214.6, 469., 0.); put(s, "farm/grain_sacks", -218.3, 468.8, 0.4); put(s, "barrel", -211.6, 469.1, 0.);
    // and its long side, which everybody sees from the road
    put(s, "farm/lean_to", -203.35, 478.4, E); on_wall(s, "farm/loft_hoist", -204.75, 487.6, E); put(s, "farm/wall_ladder", -235.95, 480., W);
    // mending corner behind the low barn
    put(s, "pallet", -243., 556., 0.2); put(s, "crate_stack", -246.6, 545.5, W); hues(s, "wheelbarrow_tipped", -240.5, 560.6, 0.9, MUSTARD); put(s, "hay_round", -228.5, 560.4, 0.5); put(s, "hay_bale", -225.6, 560.8, 0.2);
    // one rider went into the house, one went into the wheat and left the bicycle where it fell
    hues(s, "bicycle", -146.5, 550.1, W, TEAL); hues(s, "bicycle_lying", -231.6, 404.6, 0.7, CORAL); trod(s, &[(-225., 400.), (-231., 401.2), (-240., 403.6)], 0.6); hues(s, "bicycle", -219.9, 389., 0.06, MUSTARD); put(s, "field_gate_wide_open", -234.8, 401.4, -1.503);
}
/// Paths first, they lead people; then the grass between them: mown lanes, flowers where nobody walks.
fn meadow(s: &mut Site) {
    for q in [&[(-205., 486.), (-196., 474.), (-192., 462.), (-196., 456.)][..], &[(-138., 545.), (-131., 556.), (-126., 562.)], &[(-126., 502.), (-124., 488.), (-128., 470.), (-119., 459.)], &[(-144., 497.), (-130., 498.), (-122., 499.)], &[(-168., 495.), (-182., 494.), (-192., 492.)],
        &[(-226., 459.8), (-190., 461.6), (-150., 462.4), (-121., 461.6), (-96., 461.)], &[(-245., 568.), (-262., 560.), (-284., 566.), (-291., 590.), (-286., 620.)], &[(-196., 584.), (-205., 584.5), (-246., 591.8), (-286., 597.)], &[(-124., 575.), (-114., 570.), (-107., 560.), (-107., 536.), (-112., 526.)], &[(-124., 575.), (-116., 590.), (-108., 602.), (-104., 630.)], &[(-259., 540.), (-276., 538.), (-292., 541.)], &[(-152., 538.), (-152., 524.)]] { trod(s, q, 0.75) }
    // the road's shoulders, trodden wider and narrower: no ruler edge where yard meets asphalt
    for e in [-1.0f32, 1.0] { let q: Vec<(f32, f32)> = (0..24).map(|i| (-242. + i as f32 * 4.4, 520. + e * (4.2 + 1.5 * math::hash2(i, e as i32, 79)))).collect(); trod(s, &q, 1.1) }
    let mown = |s: &mut Site, r: R, across: bool, n: usize| for i in 0..n { let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let mix = |x: f32, y: f32, t: f32| x + (y - x) * t; let q = if across { (r.0, mix(r.1, r.3, a), r.2, mix(r.1, r.3, b)) } else { (mix(r.0, r.2, a), r.1, mix(r.0, r.2, b), r.3) }; let light = i % 2 == 0; s.p.looks.push(Look { lo: vec2(q.0, q.1), hi: vec2(q.2, q.3), fade: 0.5, tint: if light { [1.12, 1.07, 0.92] } else { [0.90, 0.95, 0.94] }, grass: if light { 0.35 } else { 0.6 } }) };
    mown(s, (-162., 601., -100., 656.), false, 14); mown(s, (-140., 464., -100., 484.), true, 5); mown(s, (-190., 577., -158., 595.), true, 4);
    // single trees, each where it means something: at the oval's gate, over both troughs, on two field corners, and one by the orchard
    for (m, x, z, k) in [("nature/maple_a", -180., 465.6, 1.0f32), ("nature/oak_c", -188.6, 476.6, 0.85), ("nature/oak_c", -203.8, 336.4, 0.85), ("nature/oak_a", -59., 488., 0.9), ("nature/maple_a", -195., 645., 1.0), ("nature/oak_a", -112., 586., 1.0)] { let q = at(s, x, z); s.put(m, q.0, q.1, x, Y::Ground, k, WHITE) }
    // the purple house: planters along the way to the gate, a bench in the evening sun
    for (x, z) in [(-155., 532.2), (-149., 532.2), (-155., 535.6), (-149., 535.6)] { put(s, "planter", x, z, W) } put(s, "bench", -160.5, 537.4, S);
    for (n, (x, z, r)) in [(-160.0f32, 532.0f32, 3.0f32), (-143.5, 533., 3.), (-133., 474., 5.), (-108., 490., 5.), (-183., 470., 4.), (-119., 545., 4.), (-114., 582., 4.), (-190., 596., 3.), (-276., 548., 6.), (-165., 581., 4.), (-271., 480., 7.)].into_iter().enumerate() {
        for i in 0..7 { let a = i as f32 * 2.4; let e = r * (0.25 + 0.75 * math::hash2(i, n as i32, 80)); let q = at(s, x + a.cos() * e, z + a.sin() * e); s.put(if (i as usize + n) % 3 == 0 { "nature/flowers_a" } else { "nature/flowers_b" }, q.0, q.1, a, Y::Ground, 0.9 + 0.3 * math::hash2(i, n as i32, 81), WHITE) } }
}

/// North of the track's end, below the launder: a pasture that the path crosses. Stands on its own, whatever becomes of the high fields.
fn pasture(s: &mut Site) {
    rails(s, (-216., 354.), (-151., 354.), &[7.5], 42.5); rails(s, (-216., 299.), (-216., 354.), &[], 27.5); rails(s, (-216., 299.), (-151., 299.), &[47.5], 12.5);
    for q in [&[(-226., 366.), (-222., 356.), (-208., 351.), (-198., 338.), (-186., 322.), (-170., 304.), (-166., 292.), (-158., 270.)][..], &[(-198., 338.), (-206., 329.), (-216., 326.), (-236., 330.)], &[(-173., 352.), (-180., 340.), (-192., 330.)]] { trod(s, q, 0.8) }
    put(s, "trough", -200.5, 332.5, 0.9); put(s, "milk_churns", -203.6, 352.2, S); hues(s, "farm/hay_cart", -184., 311., 2.6, TEAL); put(s, "log_pile", -218.8, 340., W); put(s, "farm/field_lunch", -176., 331., 0.6); hues(s, "farm/coat_post", -217.2, 318.6, 1.2, CORAL); hues(s, "bicycle", -154., 355.2, W, TEAL); put(s, "finger_post", -224.2, 354., 0.4);
    for (x, z) in [(-190., 345.), (-187.4, 347.6), (-182., 344.), (-205., 312.), (-202., 309.), (-164., 336.), (-161.4, 333.), (-166., 317.)] { put(s, "farm/stook", x, z, x) } for (x, z, y) in [(-194., 306., 0.4), (-158., 345., 1.8)] { put(s, "hay_round", x, z, y) }
    for i in 0..9 { let light = i % 2 == 0; s.p.looks.push(Look { lo: vec2(-216. + i as f32 * 7.2, 299.), hi: vec2(-216. + (i + 1) as f32 * 7.2, 354.), fade: 0.6, tint: if light { [1.10, 1.06, 0.92] } else { [0.92, 0.96, 0.94] }, grass: if light { 0.45 } else { 0.8 } }) }
    for (a, b) in [((-213., 356.6), (-190., 356.6)), ((-218., 302.), (-218., 316.))] { edge_row(s, vec2(a.0, a.1), vec2(b.0, b.1), Crop::Poppy, 0.55, &[]) }
}

/// What people left lying between the houses.
fn green(s: &mut Site) {
    s.p.claim("farm", vec2(-272., 452.), vec2(-110., 600.), false);
    // sunflower garden behind the bunkhouse, its bales rolled to the lane's ends
    let g = (-177.5, 560.5, -138.5, 579.5); headland(s, g, 0.); let lanes = [(-182., 571., -134., 571., 1.), (-169., 556., -169., 584., 1.)]; let g = (-175.5, 562.5, -140.5, 577.5); plot(s, g, Crop::Sunflower, 1.9, W, &lanes); // weeds along the bed, single plants: rows of low patches look like boxes from above
    for i in 0..52 { let h = |n: i32| math::hash2(i, n, 83); let (w, d) = (g.2 - g.0, g.3 - g.1); let t = (i as f32 + h(1)) / 52. * 2. * (w + d); let o = 0.35 + 1.1 * h(2) * h(2); let (x, z) = if t < w { (g.0 + t, g.1 - o) } else if t < w + d { (g.2 + o, g.1 + t - w) } else if t < 2. * w + d { (g.2 - (t - w - d), g.3 + o) } else { (g.0 - o, g.3 - (t - 2. * w - d)) };
        if (z - 571.).abs() < 1.6 || (x + 169.).abs() < 1.6 { continue } let q = at(s, x, z); s.put(if i % 3 == 0 { "nature/grass_dry_a" } else { "nature/grass_tall_a" }, q.0, q.1, h(3) * 6.28, Y::Ground, 0.8 + 0.6 * h(4), WHITE) }
    for (x, z, y) in [(-181., 574.6, 0.1), (-180.8, 567.4, 0.3), (-135.4, 574.8, 1.4)] { put(s, "hay_round", x, z, y) }
    // dew pond under the water tower, reeds on its lee side
    put(s, "farm/dew_pond", -148., 587.4, 0.2); put(s, "farm/jetty", -145.6, 591.6, 0.35); put(s, "farm/ducks", -150.2, 586., 2.2);
    for i in 0..18 { let h = |n: i32| math::hash2(i, n, 82); let a = if i < 12 { 2.5 + i as f32 * 0.14 } else { -0.5 + (i - 12) as f32 * 0.15 }; let r = 1.16 + 0.28 * h(1); let q = at(s, -148. + a.cos() * 5. * r, 587.4 + a.sin() * 4.1 * r); s.put(if i % 3 == 0 { "nature/reeds_b" } else { "nature/reeds_a" }, q.0, q.1, a, Y::Ground, 0.85 + 0.4 * h(2), WHITE) }
    hues(s, "washing_line", -130.5, 556.5, 0.9, 0xF4EBD3); hues(s, "farm/hay_cart", -207., 462.5, 2.2, 0xA8443A); hues(s, "farm/hay_cart", -174.5, 594., 0.5, TEAL); hues(s, "farm/hay_cart", -89., 548., -0.6, BLUE);
    for (i, c) in [TEAL, MUSTARD, 0xF4EBD3, CORAL].into_iter().enumerate() { hues(s, "beehive", -165. + i as f32 * 2.3, 598. + 0.3 * (i % 2) as f32, 0.1 * i as f32, c) } put(s, "beehive_skep", -155.6, 598.2, 0.2);
    put(s, "market_stall", -136., 528.5, N); put(s, "crate_wood", -132.6, 528., 0.3); hues(s, "wheelbarrow_loaded", -139.4, 527.6, 0.4, MUSTARD); put(s, "picnic_table", -137., 584.5, 0.5); put(s, "bench", -147., 581.4, S);
    for (x, z, y, c) in [(-64., 566., 0.3, CORAL), (-262., 404., -0.4, 0xE8B04A), (-158., 575.2, 0.2, MUSTARD), (-66., 408., 0.8, TEAL)] { hues(s, if c == 0xE8B04A { "scarecrow_felt" } else { "scarecrow" }, x, z, y, c) }
    trod(s, &[(-150., 552.), (-139., 556.), (-134., 570.), (-137., 580.), (-142., 584.)], 0.7); trod(s, &[(-136., 526.), (-131., 540.), (-133., 556.), (-130., 566.)], 0.7); trod(s, &[(-181., 571.), (-190., 568.)], 0.8); trod(s, &[(-184., 588.), (-172., 595.), (-155., 596.), (-144., 595.6), (-126., 588.), (-124., 574.)], 0.8); trod(s, &[(-156., 510.), (-156., 517.)], 0.8);
    // worn ground along the walls of the two houses, then the ways off the road: ruts that swing into the yard on both sides
    trod(s, &[(-168., 486.5), (-144., 486.5), (-144., 506.), (-168., 506.), (-168., 486.5)], 1.3); trod(s, &[(-163., 535.5), (-141., 535.5), (-141., 552.5), (-163., 552.5), (-163., 535.5)], 1.2);
    for q in [&[(-236., 522.), (-228., 523.), (-220., 527.), (-214., 534.), (-212., 546.)][..], &[(-168., 518.), (-176., 517.), (-184., 512.), (-190., 503.), (-196., 497.)], &[(-168., 522.), (-178., 523.), (-187., 528.), (-194., 537.), (-196., 548.)], &[(-222., 518.), (-214., 516.), (-206., 509.), (-203., 498.)], &[(-138., 518.), (-131., 516.), (-125., 510.), (-122.5, 504.)], &[(-146., 522.), (-140., 524.), (-137., 529.), (-136.5, 541.)]] { ruts(s, q) }
    // what they put down when the bell went
    for (x, z, y, c) in [(-141.6, 460.6, 0.4, BLUE), (-196.5, 583., 2.6, CORAL), (-117., 560.5, 1.1, MUSTARD), (-104.5, 470., 0.2, TEAL)] { hues(s, "farm/coat_post", x, z, y, c) }
    for (x, z, y) in [(-134., 466.5, 0.3), (-168., 612.5, 1.2), (-119.5, 578.5, 0.8), (-240., 590.5, 2.0)] { put(s, "farm/field_lunch", x, z, y) }
    for (x, z) in [(-150., 464.), (-147.2, 466.4), (-127., 465.), (-112., 463.), (-109.6, 465.8), (-118., 596.)] { put(s, "farm/stook", x, z, x) }
    for (a, b) in [((-186., 460.6), (-166., 460.6)), ((-146., 460.8), (-122., 460.8)), ((-114., 460.6), (-98., 460.6)), ((-283., 592.), (-254., 588.)), ((-167., 600.4), (-151., 600.4))] { let run = along(a, b); for (i, bit) in run.chunks(13).enumerate() { if i % 3 == 2 { continue } let o = Vec2::Y * (math::hash2(i as i32, a.0 as i32, 82) - 0.5) * 1.6; if let (Some(a), Some(b)) = (bit.first(), bit.last()) { edge_row(s, *a + o, *b + o, Crop::Poppy, 0.55, &[]) } } }
}

/// Hides a crouched player (1.25 m) with a hand to spare.
const TALL: f32 = 1.5;
fn fields(s: &mut Site) {
    // nothing wild in the planted country: a tree in a field reads as a field nobody tends
    for (x0, z0, x1, z1) in [(-322., 366., -38., 458.), (-432., 370., -318., 484.), (-472., 183., -203., 337.), (-284., 560., -196., 652.), (-110., 526., -48., 596.), (-108., 452., -40., 510.), (-62., 350., -46., 370.), (-274., 338., -258., 354.)] { s.p.claim("farm", vec2(x0, z0), vec2(x1, z1), false) }
    great_wheat(s); maze(s); high_fields(s); chores(s);
    for r in [(-314., 374., -237., 450.), (-219., 370., -91., 458.), (-88., 382., -42., 428.), (-278., 590., -206., 644.), (-264., 565., -206., 586.), (-104., 532., -52., 592.), (-324., 190., -206., 330.), (-468., 186., -378., 290.)] { straw(s, r) }
    // second wheat: skewed to the slope, sown on the diagonal
    let q = [(-316., 381.), (-240., 372.), (-235., 440.), (-300., 453.)]; field(s, &q, Crop::Wheat, TALL, 0.55, &[(-314., 420., -232., 402., 1.2), (-280., 368., -266., 456., 1.2)]);
    for (i, g) in [&[36.0f32][..], &[32.5], &[34.], &[40.]].into_iter().enumerate() { let c = |p: (f32, f32)| (p.0 + if p.0 < -270. { -3. } else { 3. }, p.1 + if p.1 < 410. { -3. } else { 3. }); dyke(s, c(q[i]), c(q[(i + 1) % 4]), g) } pay(s, LootKind::Floor, -273.5, 411., 0.);
    field(s, &[(-100., 458.), (-46., 458.), (-66., 482.), (-104., 504.)], Crop::Sunflower, 1.9, W, &[(-86., 454., -86., 500., 1.)]);
    field(s, &[(-88., 380.), (-46., 386.), (-42., 428.), (-80., 424.)], Crop::Barley, 1.0, -0.14, &[(-70., 376., -60., 432., 1.)]); rails(s, (-91., 377.), (-43., 383.), &[22.], 38.); dyke(s, (-83., 427.), (-39., 431.), &[22.]); pay(s, LootKind::Floor, -64.8, 404., 0.);
    // south and west of the yard
    field(s, &[(-280., 597.), (-214., 588.), (-203., 636.), (-268., 647.)], Crop::Barley, 1.0, 0.2, &[(-247., 588., -235., 646., 1.2)]); fringe(s, &[(-280., 597.), (-214., 588.), (-203., 636.), (-268., 647.)], Crop::Barley, 1.0, &[(-247., 586., -235., 650., 1.6)], &[0]); dyke(s, (-283., 594.), (-212., 584.5), &[18., 40.]); dyke(s, (-211., 585.), (-199.5, 638.), &[28.]); pay(s, LootKind::Floor, -241., 617., 0.);
    field(s, &[(-362., 527.), (-298., 513.), (-287., 570.), (-350., 583.)], Crop::Maize, 2.3, 0.2, &[(-334., 516., -321., 582., 1.2), (-360., 556., -286., 540., 1.2)]); dyke(s, (-352., 587.), (-286., 573.5), &[26., 50.]); pay(s, LootKind::Floor, -327., 549., 0.);
    field(s, &[(-266., 563.), (-207., 567.), (-204., 582.), (-262., 588.)], Crop::Wheat, TALL, W, &[(-236., 558., -234., 592., 1.)]); fringe(s, &[(-266., 563.), (-207., 567.), (-204., 582.), (-262., 588.)], Crop::Wheat, TALL, &[(-236., 556., -234., 594., 1.6)], &[2]);
    // half cut: the machine that stands here is the old one, the barrow people had to finish by hand
    field(s, &[(-79., 531.), (-50., 536.), (-54., 593.), (-79., 591.)], Crop::Wheat, TALL, 0., &[(-84., 561., -46., 565., 1.2)]); for x in [-83.5, -92., -100.5] { swath(s, vec2(x, 533. + (x + 83.5) * -0.3), vec2(x, 591.)) } hues(s, "tractor", -80.5, 572., S, 0xA8443A); for (x, z, y) in [(-84., 541., 0.1), (-84.5, 584., 0.), (-92.5, 562., 0.), (-100., 541., 0.1), (-100.5, 574., 0.)] { put(s, "hay_round", x, z, y) } pay(s, LootKind::Floor, -65., 563., 0.);
    // pears: a strict grid on mown grass, so nobody takes it for trees in a field
    s.p.claim("farm", vec2(-206., 596.), vec2(-92., 664.), false); s.p.claim("farm", vec2(-264., 334.), vec2(-206., 372.), false);
    for i in 0..8 { for j in 0..8 { if (i, j) == (3, 2) || (i, j) == (6, 5) { continue } let q = at(s, -158. + i as f32 * 7.6, 605. + j as f32 * 7.6); s.put("nature/oak_b", q.0, q.1, (i * 5 + j * 3) as f32, Y::Ground, 0.72, [255, 250, 214]) } }
    for (x, z) in [(-134., 622.), (-107., 649.), (-152., 617.)] { put(s, "crate_wood", x, z, 0.4); put(s, "crate_wood", x + 1.3, z + 0.3, 0.1) } pay(s, LootKind::Floor, -132., 626., 0.);
}
/// Middle of the great wheat and the oval Patience drives (metres along x and z).
const RINGS: Vec2 = vec2(-155., 414.); const TRACK: Vec2 = vec2(48., 28.);
fn oval(r: Vec2, a: f32) -> Vec2 { RINGS + vec2(a.cos() * r.x, a.sin() * r.y) }
/// An oval of wheat 85 x 45 m, two cut rings round it, uncut corners where the machine cannot turn, and the bales it dropped.
fn great_wheat(s: &mut Site) {
    const T: f32 = std::f32::consts::TAU; let ring_of = |r: Vec2, n: usize| -> Vec<Vec2> { (0..=n).map(|i| oval(r, i as f32 / n as f32 * T)).collect() }; let flat = |v: Vec<Vec2>| -> Vec<(f32, f32)> { v[1..].iter().map(|q| (q.x, q.y)).collect() };
    // the whole cut ground in one piece: a field that is all lane, so it is painted and bears nothing; the strips on it can never show a gap
    crop(s, &flat(ring_of(TRACK + 12.5, 28)), Crop::Stubble, 0.2, 0., &[(-300., 414., -10., 414., 120.)]);
    crop(s, &flat(ring_of(TRACK - 7.2, 28)), Crop::Wheat, TALL, W, &[(-154., 386., -154., 442., 1.)]); let lane = |q: &Vec2| (q.x + 154.).abs() < 1.9; let edge = ring_of(TRACK - 6.4, 1200); for half in edge.split(lane) { for bit in half.chunks(40) { if let (Some(a), Some(b)) = (bit.first(), bit.last()) { let d = (*b - *a).normalize_or(Vec2::X) * 0.5; if a.distance(*b) > 2.0 { edge_row(s, *a - d, *b + d, Crop::Wheat, TALL, &[]) } } } }
    for r in [TRACK, TRACK + 8.] { let run = ring_of(r, 2400); let mut from = run[0]; for (i, q) in run.iter().enumerate().skip(1) { let a = i as f32 / 2400. * T; let bend = (r.x * r.x * a.sin().powi(2) + r.y * r.y * a.cos().powi(2)).powf(1.5) / (r.x * r.y); if from.distance(*q) >= if bend > 30. { 7.9 } else { 3.9 } { swath(s, from, *q); from = *q } } }
    for (x, z) in [(-1.0f32, -1.0f32), (1., -1.), (1., 1.), (-1., 1.)] { let q = [(62., 42.), (62., 23.), (39., 42.)].map(|c| (RINGS.x + x * c.0, RINGS.y + z * c.1)); field(s, &q, Crop::Wheat, TALL, 0., &[]) }
    for (k, a) in [0.35f32, 0.8, 1.25, 1.75, 2.2, 2.75, 3.4, 3.9, 4.5, 5.0, 5.6].into_iter().enumerate() { let q = oval(TRACK + 8.5, a); put(s, "hay_round", q.x, q.y, a + k as f32) }
    // stands in the south of its ring, looking east, wheat on its left hand
    let c = oval(TRACK, T * 0.25); let y = 7.82; /* low enough that all four wheels touch: the ground rises 7 cm along her */ for (m, z, h) in [("patience", 0.0f32, 0.0f32), ("patience_reel", -4.05, 1.32), ("patience_front", -0.95, 0.98), ("patience_rear", 2.75, 0.56)] { let q = at(s, c.x - z, c.y); s.put(&format!("farm/{m}"), q.0, q.1, E, Y::Abs(y + h), 1.0, WHITE) }
    dyke(s, (-219., 370.), (-91., 370.), &[62., 122.]); dyke(s, (-91., 370.), (-91., 458.), &[22., 47., 66.]); dyke(s, (-219., 458.), (-91., 458.), &[27., 72., 100.]); dyke(s, (-157.4, 396.), (-157.4, 431.), &[]); dyke(s, (-219., 370.), (-219., 458.), &[7., 43., 85.]); pay(s, LootKind::Chest, -155., 414., S); pay(s, LootKind::Floor, -99., 430., 0.);
}
/// Blindman's Maze: no straight longer than 36 m, eight clearings, six mouths. The stalks are no wall, only a blindfold.
/// Its plants stand in cells of 2 m whose middles lie on odd metres, in x and in z (that is why the south-east corner lies at 481.445). A lane on an odd metre comes out 1.9 m wide, on an even
/// one 4 m. Two lanes side by side stay at least 6 m apart, so 4 m of stalks stand between them: bots see through anything thinner than 2.5 m.
fn maze(s: &mut Site) {
    let paths: &[&[(f32, f32)]] = &[&[(-403., 368.), (-403., 381.), (-415., 381.), (-415., 393.), (-421., 393.), (-421., 405.), (-401., 405.), (-401., 417.), (-385., 417.), (-385., 407.), (-371., 407.), (-371., 393.), (-357., 393.), (-357., 381.), (-343., 381.), (-343., 393.), (-335., 393.), (-335., 405.), (-349., 405.), (-349., 429.), (-349., 441.), (-335., 441.), (-335., 453.), (-327., 453.), (-327., 465.), (-333., 465.), (-333., 484.)],
        &[(-343., 381.), (-329., 381.), (-329., 377.), (-316., 377.)], &[(-349., 429.), (-363., 429.), (-363., 441.), (-377., 441.), (-377., 460.)], &[(-421., 405.), (-421., 417.), (-434., 417.)], &[(-335., 447.), (-316., 447.)], &[(-385., 417.), (-385., 429.), (-395., 429.)]];
    let mut lanes: Vec<Lane> = paths.iter().flat_map(|q| q.windows(2)).map(|w| (w[0].0, w[0].1, w[1].0, w[1].1, 1.0)).collect();
    // the plants along the slanting south side stand askew, their corners reach 0.28 m into a lane: both mouths there are cut wider
    lanes.extend([(-333., 473., -333., 484., 1.3), (-377., 451.6, -377., 460., 1.3)]);
    for (x, z, r) in [(-401., 405., 4.), (-371., 394., 4.2), (-331., 399., 3.6), (-350., 427., 4.4), (-379., 441., 4.), (-329., 466., 4.2), (-419., 416., 3.6), (-395., 429., 3.)] { lanes.push((x, z, x + 0.1, z, r)) }
    let outline = [(-430., 372.), (-320., 372.), (-320., 481.445), (-430., 428.)]; field(s, &outline, if TALL_MAZE { Crop::Maze } else { Crop::Maize }, 2.4, 0., &lanes);
    pay(s, LootKind::Chest, -350., 428., N); pay(s, LootKind::Floor, -371., 393., 0.); pay(s, LootKind::Floor, -329., 466., 0.); pay(s, LootKind::AmmoBox, -401., 406.6, 0.); pay(s, LootKind::Floor, -395.6, 429., 0.); put(s, "crate_wood", -352.6, 425.6, 0.3); put(s, "hay_bale", -347.4, 425.4, 0.5); put(s, "hay_bale", -331.6, 397.2, 1.4); put(s, "bench", -381.8, 440., W);
    for (x, z, y) in [(-414.6, 381.4, 0.4), (-371.4, 407.4, 2.), (-334.6, 442.2, 1.)] { put(s, "farm/stray_hat", x, z, y) }
    // two mouths, 134 m apart, show over the stalks: a coral ball in the north, teal cones in the south
    put(s, "farm/mast_ball", -399.6, 365.8, 0.4); put(s, "farm/mast_cones", -337.2, 484.6, 2.2);
    if TALL_MAZE { roped(s, &outline, &lanes) }
}
/// The edge of the maze, so that nobody takes it for a field: posts 2 m apart with a rope and pennants, half a metre outside the stalks. Open wherever a path runs out.
fn roped(s: &mut Site, poly: &[(f32, f32)], lanes: &[Lane]) {
    const OUT: f32 = 0.5; let v: Vec<Vec2> = poly.iter().map(|q| vec2(q.0, q.1)).collect(); let n = v.len(); if n < 3 { return } let mid = v.iter().fold(Vec2::ZERO, |a, b| a + *b) / n as f32;
    let out = |i: usize| { let o = (v[(i + 1) % n] - v[i]).normalize_or(Vec2::X).perp(); if o.dot(v[i] - mid) > 0.0 { o } else { -o } };
    let rim: Vec<Vec2> = (0..n).map(|i| { let (a, b) = (out((i + n - 1) % n), out(i)); v[i] + (a + b) * (OUT / (1.0 + a.dot(b)).max(0.3)) }).collect(); // corners stay corners
    let path = |p: Vec2| lanes.iter().any(|l| { let (a, d) = (vec2(l.0, l.1), vec2(l.2 - l.0, l.3 - l.1)); let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (a + d * t).distance(p) < l.4 + 0.1 });
    let mut posts: Vec<Vec2> = vec![];
    for i in 0..n { let (a, b) = (rim[i], rim[(i + 1) % n]); let d = b - a; let yaw = (-d.y).atan2(d.x); let cnt = (d.length() / 2.0).round().max(1.0); let long = d.length() / cnt;
        for k in 0..cnt as usize { let p = |t: f32| a + d * ((k as f32 + t) / cnt); if (0..=8).any(|j| path(p(j as f32 / 8.0))) { continue }
            let q = p(0.5); let q = at(s, q.x, q.y); s.put("nature/maze_rope", q.0, q.1, yaw, Y::Span, long / 2.0, WHITE);
            for e in [p(0.0), p(1.0)] { if posts.iter().all(|o| o.distance(e) > 0.3) { posts.push(e); let q = at(s, e.x, e.y); s.put("nature/maze_post", q.0, q.1, 0., Y::Ground, 1.0, WHITE) } } } }
}
const RACE_START: (f32, f32) = (-309., 216.);
/// The harvest race from the mill to the sea: everyone dropped the barrow where they stood. A banded pole with pennants marks the course.
fn barrow_run(s: &mut Site) {
    let way: Vec<Vec2> = [RACE_START, (-308., 236.), (-300., 300.), (-250., 350.), (-225., 370.), (-225., 452.), (-215., 463.), (-199.5, 470.), (-197.5, 500.), (-196., 520.), (-191., 545.), (-186., 566.), (-184., 588.), (-175., 604.), (-170., 632.), (-150., 672.), (-118., 720.)].iter().map(|q| vec2(q.0, q.1)).collect();
    s.p.paths.push(Road { pts: way.clone(), half: 2.1, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "barrow run".into() }); ruts(s, &way.iter().map(|q| (q.x, q.y)).collect::<Vec<_>>());
    let (mut walked, mut k) = (0.0f32, 0usize); let mut next = 6.0f32;
    for w in way.windows(2) { let l = w[0].distance(w[1]); let d = (w[1] - w[0]) / l; while next < walked + l { let c = w[0] + d * (next - walked);  let near = (-300. ..-165.).contains(&c.x) && (300. ..640.).contains(&c.y); next += if near { 11. } else { 30. }; k += 1; let j = |n: i32| math::hash2(k as i32, n, 77); if (c.y - 520.).abs() < 7. { continue }
            let side = if k % 2 == 0 { 1. } else { -1. }; let q = c + d.perp() * side * (0.9 + 1.1 * j(1)); let yaw = (-d.x).atan2(-d.y) + (j(2) - 0.5) * 1.3; let hue = [CORAL, TEAL, MUSTARD, 0xF4EBD3, BLUE, 0xA8443A][k % 6]; if (q.y - 458.).abs() > 1.9 { hues(s, ["wheelbarrow", "wheelbarrow_loaded", "wheelbarrow_tipped"][k % 3], q.x, q.y, yaw, hue) }
            if k % 3 == 0 && !(446. ..512.).contains(&c.y) { let q = c - d.perp() * side * 3.2; hues(s, "farm/race_flag", q.x, q.y, 0.5 + j(3), [CORAL, TEAL, MUSTARD][(k / 3) % 3]) } } walked += l }
}
/// The Launder: the water channel, a pale half-pipe on oxblood brick piers, 120 m in one steady fall. Walk it.
fn launder(s: &mut Site) {
    for i in 0..15 { let (x, y) = (-210. + i as f32 * 8., 12.9 - i as f32 * 0.37); let q = at(s, x, 364.); s.put("farm/launder_bay", q.0, q.1, 0., Y::Abs(y), 1.0, WHITE); let q = at(s, x + 4., 364.); s.put("farm/launder_pier", q.0, q.1, 0., Y::Abs(y - 0.82), 1.0, WHITE) } let q = at(s, -213.6, 364.); s.put("farm/launder_pier", q.0, q.1, 0., Y::Abs(12.27), 1.0, WHITE);
}
/// Where the great mill stands. East of the barn's long side, so that the yard and the road see it past the barn's corner, and on a knoll, so that its sails turn against the sky.
const MILL: Vec2 = Vec2::new(-326., 192.);
const KNOLL: f32 = 27.0;
const MILL_YAW: f32 = S + 0.785;
/// World x, z of a point given in the mill's own metres (door on -z).
fn by_mill(x: f32, z: f32) -> (f32, f32) { let q = MILL + vec2(x * MILL_YAW.cos() + z * MILL_YAW.sin(), -x * MILL_YAW.sin() + z * MILL_YAW.cos()); (q.x, q.y) }
fn great_mill(s: &mut Site) {
    let q = at(s, MILL.x, MILL.y); s.pad_y(q.0, q.1, 11., 11., 28., KNOLL); s.put("farm/great_mill", q.0, q.1, MILL_YAW, Y::Up(-0.15), 1.0, WHITE);
    // carts turn before the door, the old stones lean at the wall, flour waits; one way leads round to the back
    let (door, turn) = (by_mill(0., -7.5), by_mill(3.5, -15.)); ruts(s, &[door, turn, by_mill(3., -22.), RACE_START]); trod(s, &[by_mill(-7., -9.), by_mill(0., -8.5), by_mill(7., -9.)], 2.4); trod(s, &[by_mill(-7., -9.), by_mill(-9.5, 0.), by_mill(-8., 9.), by_mill(0., 9.)], 0.8);
    let (a, b) = (vec2(door.0, door.1), vec2(turn.0, turn.1)); s.p.looks.push(Look { lo: a.min(b) - 2., hi: a.max(b) + 2., fade: 2.5, tint: [0.80, 0.76, 0.72], grass: 0.3 });
    let mut by = |m: &str, x: f32, z: f32, yaw: f32| { let q = by_mill(x, z); put(s, m, q.0, q.1, MILL_YAW + yaw) }; by("farm/millstone", -5.0, -6.6, 0.); by("farm/grain_sacks", 4.6, -7.0, 0.); by("farm/hens", 5.5, -12., 1.); by("trough", -8.2, -8.5, W);
    let q = by_mill(8.5, -11.); hues(s, "farm/hay_cart", q.0, q.1, 2.4, TEAL);
    // whoever brings grain waits his turn down the slope, and flowers stand where no wheel goes
    for (x, z, turn, c) in [(-1.6f32, -23.5f32, 0.15f32, CORAL), (-2.6, -31., -0.1, BLUE)] { let q = by_mill(x, z); hues(s, "farm/hay_cart", q.0, q.1, MILL_YAW + turn, c) } let q = by_mill(-5.5, -25.); put(s, "farm/field_lunch", q.0, q.1, 0.8);
    for i in 0..16 { let h = |n: i32| math::hash2(i, n, 84); let side = if i % 2 == 0 { 11. } else { -11. }; let q = by_mill(side + 7. * (h(1) - 0.5), -14. - 14. * h(2)); let q = at(s, q.0, q.1); s.put(if i % 3 == 0 { "nature/flowers_a" } else { "nature/flowers_b" }, q.0, q.1, h(3) * 6.28, Y::Ground, 0.9 + 0.4 * h(4), WHITE) }
    // sacks below; above, the miller's room: bed under the window, table, rug, books. A find lies out on the gallery, where the view is
    let mut inside = |m: &str, x: f32, y: f32, z: f32, yaw: f32| { let q = by_mill(x, z); let q = at(s, q.0, q.1); s.put(m, q.0, q.1, MILL_YAW + yaw, Y::Abs(KNOLL + y), 1.0, WHITE) };
    for (m, x, y, z, yaw) in [("farm/grain_sacks", -1.4f32, 0.02f32, 4.3f32, 0.2f32), ("farm/grain_sacks", 5.1, 0.02, -3.9, W), ("farm/grain_sacks", 0.6, 6.65, 4.4, 0.), ("bed", 5.1, 6.65, -4.1, N), ("table", 1.9, 6.65, -4.2, 0.), ("chair", 1.9, 6.65, -3.2, N), ("bookshelf", -3.2, 6.65, -4.9, S), ("rug", 3.6, 6.66, -2.2, 0.)] { inside(m, x, y, z, yaw) }
    let q = by_mill(4.6, -6.6); s.p.loot.push(LootAt { p: vec2(q.0, q.1), kind: LootKind::Floor, yaw: 0., y: Some(KNOLL + 6.75) });
    let q = by_mill(3.6, 3.6); s.p.loot.push(LootAt { p: vec2(q.0, q.1), kind: LootKind::Chest, yaw: MILL_YAW, y: Some(KNOLL + 6.65) }); let q = by_mill(-1.5, 3.6); pay(s, LootKind::Floor, q.0, q.1, 0.);
}
/// Cut by hand: strips along the contour, and a wide stubble field above them, set with stooks. The mill's yard cuts the first two short.
fn high_fields(s: &mut Site) {
    great_mill(s);
    for k in 0..6 { let x = -323. + k as f32 * 20.; let z0 = if k < 2 { 226. } else if k == 5 { 204. } else { 188. }; if k % 2 == 1 { let gap = [(x - 4., 240., x + 20., 240., 1.2), (x - 4., 292., x + 20., 292., 1.2)]; let c = if k == 3 { (Crop::Wheat, TALL) } else { (Crop::Barley, 1.0) }; crop(s, &[(x, z0), (x + 14., z0 + 6.), (x + 18., 332.), (x + 4., 326.)], c.0, c.1, 0., &gap) } else { for e in [3.5, 11.5] { swath(s, vec2(x + e, z0 + 4.), vec2(x + e + 4., 328.)) } for j in 0..5 { let z = z0 + 16. + j as f32 * 26.; if z < 322. { put(s, "farm/stook", x + 9. + (j % 2) as f32 * 2., z, k as f32 + j as f32) } } } }
    for i in 0..10 { let x = -466. + i as f32 * 9.; swath(s, vec2(x, 186. + i as f32), vec2(x + 6., 290. - i as f32)) }
    for i in 0..4 { for j in 0..4 { put(s, "farm/stook", -457.5 + i as f32 * 22. + (j % 2) as f32 * 6., 200. + j as f32 * 25., i as f32 + j as f32 * 0.7) } }
    dyke(s, (-372., 184.), (-372., 294.), &[32., 56.]); dyke(s, (-470., 293.), (-375., 293.), &[22., 62.]); pay(s, LootKind::Floor, -423., 246., 0.); pay(s, LootKind::Floor, -255., 240., 0.);
}
/// Nowhere in the grain country may somebody run 60 m without a thing to get behind (measured with `cover_gaps`, 24 Dec). What stands there is the farm's own: walls between the
/// fields, straw ricks on the stubble, stones cleared from the ground, an old fold on the hill.
fn shelter(s: &mut Site) {
    // walls: along the maze and the road, round the maize, on the balks of the high fields, across the sheep slope under them
    dyke(s, (-434., 368.), (-434., 428.), &[14., 49.]); dyke(s, (-430., 369.), (-322., 369.), &[27., 70.]); dyke(s, (-431., 432.), (-320., 486.5), &[30., 60., 108.]);
    dyke(s, (-363., 523.), (-300., 509.), &[28.]); dyke(s, (-294., 512.), (-283., 570.), &[26.]); dyke(s, (-366., 528.), (-354., 585.), &[30.]);
    dyke(s, (-326., 228.), (-321., 326.), &[34., 74.]); dyke(s, (-266., 198.), (-262., 330.), &[42., 94.]); dyke(s, (-226., 210.), (-221., 330.), &[30., 82.]); dyke(s, (-473., 186.), (-471., 293.), &[22., 78.]);
    dyke(s, (-472., 338.), (-400., 330.), &[20., 56.]); dyke(s, (-392., 330.), (-324., 338.), &[36.]); dyke(s, (-478., 350.), (-472., 408.), &[30.]); dyke(s, (-300., 340.), (-262., 356.), &[18.]);
    dyke(s, (-108., 462.), (-108., 510.), &[24.]); dyke(s, (-44., 460.), (-64., 486.), &[14.]); dyke(s, (-284., 523.5), (-254., 530.), &[14.]); dyke(s, (-226., 526.4), (-208., 526.4), &[]); dyke(s, (-208., 526.4), (-208., 536.6), &[]); dyke(s, (-273., 505.), (-262., 512.4), &[]); dyke(s, (-262., 512.4), (-244., 514.), &[]); dyke(s, (-46., 534.), (-50., 594.), &[30.]);
    // the rickyard behind the silos; the wall before the white house; the half-cut field's own wall and the sunflowers' one along the road; the old wall between the two lanes south
    dyke(s, (-277., 461.), (-243., 461.), &[]); dyke(s, (-277., 461.5), (-277., 484.), &[]); dyke(s, (-171., 513.4), (-159.8, 513.4), &[]); dyke(s, (-152., 513.4), (-140.8, 513.4), &[]);
    dyke(s, (-106., 528.5), (-50., 531.), &[30.]); dyke(s, (-111., 532.), (-111.5, 560.), &[]); dyke(s, (-67., 485.), (-103., 506.), &[]); dyke(s, (-182., 604.), (-173., 650.), &[]); dyke(s, (-201.5, 565.), (-201.5, 582.), &[]);
    // salt pasture on the south-west shore: its corner, one wall from the beach inland and one along the slope, the cart that brings the stones
    dyke(s, (-376., 712.), (-342., 722.), &[]); dyke(s, (-342., 722.), (-334., 757.), &[19.]); hues(s, "farm/hay_cart", -356., 712., 1.9, BLUE);
    // the old fold: a square of wall on the sheep slope, one side open, a trough inside
    let f = (-436., 306., 14.); dyke(s, (f.0, f.1), (f.0 + f.2, f.1), &[]); dyke(s, (f.0, f.1), (f.0, f.1 + f.2), &[]); dyke(s, (f.0 + f.2, f.1), (f.0 + f.2, f.1 + f.2), &[]); put(s, "trough", f.0 + 2.6, f.1 + 6., E); pay(s, LootKind::AmmoBox, f.0 + 8., f.1 + 4., S); s.p.looks.push(Look { lo: vec2(f.0 + 1., f.1 + 1.), hi: vec2(f.0 + f.2 - 1., f.1 + f.2), fade: 2.0, tint: [0.78, 0.72, 0.62], grass: 0.25 });
    // ricks: where the machine has been, and beside the ways the carts take
    for (x, z, y, c) in [(-112., 443., 0.7, CORAL), (-199., 443., -0.7, TEAL), (-112., 385., -0.7, 0xF4EBD3), (-199., 385., 0.7, MUSTARD), (-452., 222., 0.1, TEAL), (-421., 212., 0.3, CORAL), (-436., 262., -0.2, 0xF4EBD3), (-402., 262., 0.4, MUSTARD), (-396., 224., -0.3, BLUE), (-284., 262., 1.4, CORAL), (-244., 232., 1.5, TEAL), (-240., 286., 1.5, MUSTARD), (-94., 551., 1.4, TEAL), (-95., 584., 1.6, CORAL), (-452., 408., 0.5, 0xF4EBD3), (-250., 477., 0.2, TEAL), (-128., 512.4, 0.1, MUSTARD), (-298., 474., -0.5, CORAL), (-272.5, 577., 1.4, BLUE), (-264., 469., 1.5, MUSTARD), (-272., 550., 0.8, TEAL), (-118., 550.5, 0.2, 0xF4EBD3)] { rick(s, x, z, y, c) }
    // cleared stones: in the clearings of the maze, in the standing corn, on field corners
    for (x, z, y) in [(-399.6, 402.9, 0.4), (-373.6, 391.6, 1.1), (-329.4, 400.8, 2.), (-346.2, 429.4, 0.7), (-381., 443., 2.6), (-329.4, 469., 0.2), (-417.2, 417.4, 1.8), (-395.4, 431.6, 0.9), (-355., 375., 2.2), (-416., 374., 0.6), (-186., 414., 0.3), (-124., 414., 1.7), (-276., 412.5, 0.8), (-324.6, 551.6, 1.4), (-347., 540., 0.5), (-308., 560., 2.3), (-256., 615., 0.4), (-226., 624., 1.9), (-66., 407., 1.0), (-76., 474., 0.2), (-64., 548., 1.2), (-62., 580., 2.7), (-230., 575., 0.7), (-338., 300., 1.1), (-350., 270., 2.0), (-370., 350., 0.3), (-250., 426., 1.3), (-230., 605., 0.5), (-376., 690., 0.9), (-373., 752., 2.1), (-351., 790., 1.4), (-272., 838., 0.6), (-244., 838., 2.3), (-430., 638., 1.2), (-398., 655., 0.2), (-404., 684., 2.6)] { cairn(s, x, z, y) }
}
/// Use for the lawns: whatever stands on open ground shows that somebody was busy there.
fn chores(s: &mut Site) {
    // by the road, right before whoever comes into the yard: harness off, horse watered, wheel ruts full of rain
    let q = at(s, -192.2, 511.2); s.put("farm/gear_sign", q.0, q.1, -2.32, Y::Ground, 1.0, WHITE); put(s, "trough", -183.4, 511.4, 0.9); put(s, "farm/puddle", -187.4, 510.2, 1.1); put(s, "farm/hens", -181., 509.6, 0.4);
    // a racer took the turn off the road too fast
    hues(s, "wheelbarrow_tipped", -180.4, 515.3, 0.9, MUSTARD);
    // wood is split between the hen run and the trees; the hens bathe in the dust of it
    put(s, "log_pile", -175.4, 473.2, W); put(s, "crate_wood", -178.6, 472., 0.4); hues(s, "wheelbarrow_loaded", -179.4, 476.4, 1.9, TEAL); s.p.looks.push(Look { lo: vec2(-186., 471.), hi: vec2(-179., 477.), fade: 2.2, tint: [0.92, 0.82, 0.70], grass: 0.15 }); put(s, "farm/hens", -184., 472.6, 2.6);
    // the pen west of the silos: gate open, trampled inside, and the way they took to the barn
    let (a, b) = ((-289.9, 488.1), (-273., 505.)); dyke(s, a, (b.0, a.1), &[]); dyke(s, a, (a.0, b.1), &[]); dyke(s, (a.0, b.1), b, &[]); line(s, "fence_wood", (b.0, a.1 + 6.9), b, &[]); put(s, "field_gate_wide_open", b.0, a.1 + 4.2, W);
    s.p.looks.push(Look { lo: vec2(a.0 + 1., a.1 + 1.), hi: vec2(b.0 - 1., b.1 - 1.), fade: 2.0, tint: [0.72, 0.66, 0.60], grass: 0.15 }); put(s, "trough", -285.4, 498., E); put(s, "hay_bale", -280., 502.6, 0.3); put(s, "hay_bale", -278.2, 503., 0.1); trod(s, &[(-283., 498.5), (-278., 497.)], 2.0); trod(s, &[(-278., 493.5), (-272., 492.5), (-262., 498.), (-250., 504.), (-240., 509.)], 1.3);
    // round the pen: fodder put down, a hurdle to mend, dung wheeled out, nettles along the rails where no hoof comes
    hues(s, "wheelbarrow_loaded", -269.4, 499.4, 1.1, 0xA8443A); put(s, "log_pile", -290.6, 497., W); put(s, "farm/fence_fallen", -280.5, 487.4, 0.1); hues(s, "hand_cart", -268., 487.4, 2.4, BLUE); put(s, "milk_churns", -270.4, 505.6, 0.4); put(s, "farm/hens", -266.4, 502.6, 1.9); put(s, "farm/grain_sacks", -265.4, 490.4, 0.7);
    for i in 0..34 { let h = |n: i32| math::hash2(i, n, 86); let t = h(1) * 60.; let o = 0.5 + 0.9 * h(2) * h(2); let (x, z) = if t < 15. { (a.0 + t, a.1 - o) } else if t < 30. { (a.0 - o, a.1 + t - 15.) } else if t < 45. { (a.0 + t - 30., b.1 + o) } else { (b.0 + o, a.1 + 5. + (t - 45.) * 0.66) }; let q = at(s, x, z); s.put(["nature/grass_tall_a", "nature/grass_dry_a", "nature/flowers_a", "nature/fern_a"][i as usize % 4], q.0, q.1, h(3) * 6.28, Y::Ground, 0.8 + 0.6 * h(4), WHITE) }
    // bales go on the cart one by one, on the lawn between the tool barn and the sunflowers
    hues(s, "farm/hay_cart", -194.6, 576., 0.25, BLUE); for (x, z, y) in [(-191.8, 578.6, 0.4), (-191.4, 576.6, 0.1), (-192.4, 581., 1.2)] { put(s, "hay_bale", x, z, y) } ruts(s, &[(-188., 566.), (-192., 570.), (-194.4, 575.)]);
    // the race starts under bunting
    put(s, "farm/bunting", RACE_START.0, RACE_START.1 + 6., -0.05);
}

// ---------------------------------------------------------------- the beekeeper's hill, west bank of the river, across from the city
/// Off switch: `false` leaves the slope between the Kerfwood road and the river as it was.
pub const BEE_HILL_ON: bool = true;
/// There is a place where you walk through the whole island as a giant: every house is a hive, its storeys are the boxes, and all water, sea, river and lagoon, is lavender.
/// Towns stand where the real ones stand (1 : 26), the houses are 1 : 6. Called once, behind the regions, as the beaches are.
pub fn bee_hill(p: &mut Plan, seed: u64) {
    if !BEE_HILL_ON { return } const C: (f32, f32) = (-178.0, 60.0);
    let mut s = Site::new(p, "The Beekeeper's Hill", C.0, C.1, 12.0, 44.0, false, seed ^ 0xBEE); s.c = Vec2::ZERO; let s = &mut s; let w = |x: f32, z: f32| (C.0 + x, C.1 + z);
    s.p.claim("farm", vec2(C.0 - 54., C.1 - 44.), vec2(C.0 + 45., C.1 + 50.), false); s.p.no_poles.push((vec2(C.0, C.1), 46.)); s.p.looks.push(Look { lo: vec2(C.0 - 28., C.1 - 28.), hi: vec2(C.0 + 28., C.1 + 28.), fade: 9., tint: [0.80, 1.0, 0.92], grass: 0.25 });
    // the coast, traced from the island's own map at 1 : 26 from the northern cape clockwise, bays, lagoon and delta included
    const COAST: [(f32, f32); 58] = [(-1.7, -36.3), (1.4, -33.2), (2.7, -30.), (5.6, -27.3), (9., -28.2), (10.7, -32.4), (13.5, -32.4), (17.4, -30.1), (21.7, -29.8), (25.6, -34.6), (26.6, -33.2), (25., -28.7), (28.2, -22.5), (33.2, -20.8), (34.1, -15.8), (36.6, -8.7), (31., -3.9), (25.3, -0.6), (18.6, 0.), (16.9, 3.4), (16.3, 5.8), (17.6, 9.1), (20.3, 11.), (24.2, 9.6), (28.2, 10.7), (31.2, 7.4), (30.6, 0.2), (33., 0.), (34.4, 5.), (34.1, 14.1), (35.2, 19.2), (32.8, 21.4), (32.9, 25.9), (30.4, 29.), (25.9, 29.9), (20.3, 29.3), (16.3, 31.8), (13., 28.7), (10.7, 23.1), (8.4, 19.7), (5.7, 21.4), (3.4, 24.2), (2.3, 29.3), (-2.8, 36.9), (-6.2, 34.9), (-12.4, 31.), (-15.2, 25.3), (-18.6, 22.), (-28.2, 19.1), (-33.2, 16.3), (-36., 11.3), (-33.5, 7.3), (-32.4, 3.4), (-27.6, 2.5), (-26.6, -3.4), (-32.2, -11.3), (-36.4, -13.4), (-34., -21.)];
    const NORTH: [(f32, f32); 9] = [(-35.6, -27.), (-26.6, -29.6), (-24.2, -27.6), (-23.4, -32.1), (-19.7, -33.2), (-16.3, -29.), (-14.1, -32.1), (-7.9, -29.), (-4.4, -33.)];
    let shore: Vec<Vec2> = { let k: Vec<Vec2> = COAST.iter().chain(&NORTH).map(|q| vec2(q.0, q.1)).collect(); let n = k.len(); (0..n * 6).map(|i| { let (j, f) = (i / 6, (i % 6) as f32 / 6.0); let (a, b, c, d) = (k[(j + n - 1) % n], k[j], k[(j + 1) % n], k[(j + 2) % n]); (b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * f * f + (b * 3.0 - a - c * 3.0 + d) * f * f * f) * 0.5 }).collect() };
    let land = |q: Vec2| { let mut hit = false; for i in 0..shore.len() { let (a, b) = (shore[i], shore[(i + 1) % shore.len()]); if (a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x { hit = !hit } } hit };
    // the sea: two rows of lavender along every bay and cape, three fords through it, and the lagoon full to its mouth
    let mut wet: Vec<Vec2> = vec![]; let mut bed = |s: &mut Site, q: Vec2, along: Vec2, near: f32| { if [vec2(-30., 2.6), vec2(0.6, 32.6), vec2(4.2, -29.)].iter().any(|f| f.distance(q) < 3.4) || wet.iter().any(|e| e.distance(q) < near) { return } wet.push(q); let g = w(q.x, q.y); s.put("nature/crop_lavender_s", g.0, g.1, (-along.x).atan2(-along.y) + if wet.len() % 2 == 0 { 0.0 } else { S }, Y::Tilt, 1.0 + 0.12 * math::hash2(wet.len() as i32, 3, 85), WHITE) };
    for off in [1.25f32, 3.1] { let mut left = 0.0; for i in 0..shore.len() { let (a, b) = (shore[i], shore[(i + 1) % shore.len()]); let d = b - a; let u = d.normalize_or(Vec2::X); left -= d.length(); if left > 0.0 { continue } left += 1.9; let q = a + vec2(u.y, -u.x) * off; if !land(q) && !land(q + vec2(u.y, -u.x) * 0.7) { bed(s, q, u, 1.55) } } }
    for j in 0..6 { for i in 0..8 { let q = vec2(18.6 + i as f32 * 1.9, 1.2 + j as f32 * 1.9); if !land(q) && q.x < 31. && q.y < 10.2 { bed(s, q, Vec2::Y, 1.5) } } }
    // the river from the dam to the delta, wider as it goes; two places to step over
    const RIVER: [(f32, f32); 9] = [(-3.7, -10.7), (-3.8, -5.6), (-3.7, -0.6), (-2.3, 3.4), (1.1, 6.8), (3.1, 11.3), (4.5, 15.8), (6.2, 19.7), (7.6, 23.6)];
    for (i, q) in RIVER.windows(2).enumerate() { let (a, b) = (vec2(q[0].0, q[0].1), vec2(q[1].0, q[1].1)); let u = (b - a).normalize_or(Vec2::Y); let n = (a.distance(b) / 1.8).round().max(1.0) as i32; for k in 0..n { if (i == 1 && k == 1) || (i == 5 && k == 0) { continue } let c = a.lerp(b, k as f32 / n as f32); if i < 5 { bed(s, c, u, 1.5) } else { for e in [-0.8f32, 0.8] { bed(s, c + u.perp() * e, u, 1.4) } } } }
    for q in [vec2(-5.4, -15.8), vec2(-3.5, -15.8), vec2(-5.2, -13.9), vec2(-3.3, -13.9), vec2(-4.4, -17.6)] { bed(s, q, Vec2::Y, 1.5) }
    // the same water on the ground and on the map: strips too narrow for a patch, so that they only paint
    let mut paint = |a: Vec2, b: Vec2, h: f32| { let n = (b - a).normalize_or(Vec2::X).perp() * h; let k = |v: Vec2| { let g = w(v.x, v.y); vec2(g.0, g.1) }; s.p.crops.push(CropField { poly: vec![k(a - n), k(b - n), k(b + n), k(a + n)], kind: Crop::Lavender, height: 0.6, rows: 0.0, gaps: vec![] }) };
    for i in (0..shore.len()).step_by(6) { let (a, b) = (shore[i], shore[(i + 6) % shore.len()]); let u = (b - a).normalize_or(Vec2::X); let o = vec2(u.y, -u.x) * 2.1; paint(a + o, b + o, 0.8) } for q in RIVER.windows(2) { paint(vec2(q[0].0, q[0].1), vec2(q[1].0, q[1].1), 0.8) }
    let tint = |c: u32| mesh::rgb(c);
    // the land is one mown lawn, cut to the coast in strips two metres wide
    for j in -19..19 { let z = j as f32 * 2.0 + 1.0; let mut from: Option<f32> = None; for i in -78..=78 { let x = i as f32 * 0.5; let on = i < 78 && land(vec2(x, z)); match (on, from) { (true, None) => from = Some(x), (false, Some(a)) => { from = None; if x - a > 3.0 { let (lo, hi) = (w(a + 0.8, z - 1.3), w(x - 1.3, z + 1.3)); s.p.paves.push(Pave { lo: vec2(lo.0, lo.1), hi: vec2(hi.0, hi.1), cover: Cover::Lawn }) } } _ => {} } } }
    // a beach all the way round, two strides wide, with a rope of straw where the sea begins
    { let q: Vec<Vec2> = shore.iter().chain(shore.first()).map(|v| Vec2::from(w(v.x, v.y))).collect(); lay(s, "farm/model_beach", &q, 0.8, 1.6, -0.15) }
    { let mut q: Vec<(f32, f32)> = shore.iter().step_by(2).map(|v| { let v = *v * 0.985; w(v.x, v.y) }).collect(); q.push(q[0]); s.p.paths.push(Road { pts: q.iter().map(|q| vec2(q.0, q.1)).collect(), half: 0.7, cover: Cover::Sand, pins: vec![], bridges: vec![], street: false, name: "trodden path".into() }) }
    // roads of the island, a stride wide: crushed shell between boards, over worn ground so that no grass comes through; both river crossings have their bridge
    let ways: [&[(f32, f32)]; 6] = [&[(-29., 2.6), (-17., 3.), (-12., 3.1), (-11.4, -1.6), (-8., -3.7), (-5.4, -3.93), (-0.2, -3.93), (1.6, -1.6), (4., 0.4), (9., 0.), (11., -1.4), (14.4, -1.8), (15.6, -5.4), (21., -5.6), (31., -6.4)],
        &[(8.7, 1.2), (8.7, 4.), (9.4, 8.), (9.6, 12.6), (12.9, 13.6), (14.2, 17.), (17.6, 20.4), (21.8, 23.6)], &[(-12., 4.2), (-10.6, 8.), (-9.6, 13.), (-8., 21.), (-6.8, 24.), (-6.8, 28.), (-2.4, 30.4), (0.4, 32.)],
        &[(3.1, -1.), (3.1, -7.6), (8., -14.), (8.4, -17.), (11.6, -21.8), (15.2, -23.2)], &[(2.6, -8.6), (0., -26.), (0.4, -29.5)], &[(-8.6, 12.9), (-4.6, 12.2), (0.9, 11.7), (3.1, 11.35), (5.4, 11.), (8.8, 9.9)]];
    let bridges = [(Vec2::from(w(-3.8, -3.93)), 0.0f32), (Vec2::from(w(3.1, 11.35)), 0.17)];
    for r in ways { let q: Vec<(f32, f32)> = r.iter().map(|v| w(v.0, v.1)).collect(); trod(s, &q, 0.8); model_way(s, &rounded(&q), &bridges) }
    for (c, yaw) in bridges { s.put("farm/model_bridge", c.x, c.y, yaw, Y::Span, 1.0, WHITE) }
    // what the real regions grow between the towns: corn, maize, vines and turned earth, a hand high, with clipped hedges along them
    for (x, z, yaw, c) in [(-6.3f32, 16.3f32, 0.1f32, 0xE8B83Cu32), (-19.8, 17.2, 0.0, 0x5F9A3A), (-17.2, 17.2, 0.0, 0xE8B83C), (-14.6, 17.2, 0.0, 0xC9A24A), (-18.4, 14.6, 0.0, 0xE8B83C), (-15.8, 14.6, 0.0, 0x7FB04A), (-19.6, 9.6, 0.1, 0xF0C850), (-17., 9.8, 0.1, 0x8A6440), (20.4, -14.4, -0.1, 0x7FB04A), (23., -14.7, -0.1, 0xE8B83C), (25.6, -15., -0.1, 0x8A6440), (22.2, 14.4, 0.1, 0x9C4F6E), (24.8, 14.1, 0.1, 0x9C4F6E), (22.4, 16.4, 0.1, 0x7FB04A), (25., 16.1, 0.1, 0xE8B83C), (-30.6, 13.2, 0.2, 0xE8B83C), (-29.6, -20.6, 0.3, 0x7FB04A), (-27., -21.4, 0.3, 0xE8B83C)] { let q = w(x, z); s.put("farm/model_field", q.0, q.1, yaw, Y::Lie, 1.0, tint(c)) }
    for r in [&[(-21.4f32, 15.9f32), (-13., 15.9)][..], &[(-21.4, 18.6), (-13., 18.6)], &[(-21.6, 11.1), (-15.6, 11.3)], &[(18.8, -12.9), (27.2, -13.7)], &[(20.6, 12.6), (26.4, 12.4)], &[(21., 17.8), (26.6, 17.4)], &[(-31., -18.8), (-25.6, -19.6)], &[(-8., 17.6), (-4.8, 17.4)], &[(-11., -23.6), (-7., -22.)]] { let q: Vec<Vec2> = r.iter().map(|v| Vec2::from(w(v.0, v.1))).collect(); lay(s, "farm/model_hedge", &q, 0.88, 1.76, 0.0) }
    // towns: middle, houses as (x, z, turn, storeys?), colours of their own
    const PAINTS: [u32; 7] = [0xF2E6CC, 0xF0C9A8, 0xBFD6D2, 0xF6DD9A, 0xE9B8A4, 0xDDE3D0, 0xF4F1EA];
    let mut n = 0usize; let mut house = |s: &mut Site, x: f32, z: f32, turn: f32, tall: bool| { let q = w(x, z); n += 1; s.put(if tall { "farm/hive_terrace" } else { "farm/hive_cottage" }, q.0, q.1, turn, Y::Up(0.1), if tall { 1.08 } else { 1.3 }, tint(PAINTS[(n * 5 + n / 7) % 7])) };
    // Carillon: a street grid of town houses round the bell tower
    for (x, z, t) in [(1.6f32, -6.2f32, S), (4.6, -6.6, S), (7.6, -6.2, S), (10.6, -5.4, S), (1.4, 2.6, N), (4.2, 3., N), (7.2, 3., N), (10.2, 2.6, N), (12.6, -3.6, W), (12.8, 0.4, W)] { house(s, x, z, t, true) } let q = w(5.8, -1.8); s.put("farm/hive_tower", q.0, q.1, S, Y::Ground, 1.0, WHITE);
    // Kerfwood among its firs, the Slipway along the harbour, Zenith below the peaks
    for (x, z, t) in [(-19.6f32, 0.2f32, S), (-16.8, 0., S), (-14., 0.4, S), (-19., 5.8, N), (-16., 6., N), (-13.2, 5.4, N), (-25.4, -6.4, E), (-24.2, -3.2, E), (-24.4, 6., N), (-28.4, 5.8, N), (-9.6, -18.2, W), (-10., -13.4, S), (-25.6, 13., N), (-22.2, 14.4, N)] { house(s, x, z, t, false) }
    // Barrowmead round the great mill, Stiltmere on the marsh
    for (x, z, t) in [(-11.6f32, 19.4f32, E), (-11.4, 22.6, E), (-5.2, 19., W), (-4.8, 22.2, W), (-8.6, 25.8, N), (-5., 26., N), (-2.6, 10., E), (0., 13., N), (-3., 14.6, E)] { house(s, x, z, t, false) }
    let q = w(-13.6, 10.6); s.p.pads.push(Pad { c: vec2(q.0, q.1), half: vec2(1.9, 1.7), y: 12.5, blend: 2.2 }); s.put("farm/hive_mill", q.0, q.1, E, Y::Abs(12.5), 1.0, WHITE);
    // Emberside in the north, Quillhaven, Gritstone
    for (x, z, t, h) in [(-4.2f32, -25.6f32, E, false), (-4., -28.6, E, false), (3.6, -26., W, false), (3.8, -29., W, false), (13., -25.6, S, true), (16., -26.2, S, true), (19., -25.8, S, false), (13.4, -20.6, N, false), (17.6, -20.8, N, false), (10.4, -13.4, W, false), (11.2, -10.2, W, false)] { house(s, x, z, t, h) }
    // Lanternmouth on the north shore of the lagoon with Cape Light, Copperleaf, Port Ballast
    for (x, z, t, h) in [(18.2f32, -2.8f32, S, true), (21.2, -3., S, true), (24.2, -3., S, false), (18., -8., S, false), (21.4, -8.6, S, false), (24.6, -8., S, false), (11.4, 11.2, S, false), (14.6, 10.8, S, false), (10.6, 15.4, E, false), (16.2, 16.4, W, false), (20.4, 20.8, S, true), (23.6, 20.2, S, true), (19., 26., N, false), (23., 26.4, N, false), (15.4, 27., N, false)] { house(s, x, z, t, h) }
    let q = w(32.4, -8.2); s.put("farm/hive_light", q.0, q.1, E, Y::Ground, 1.0, WHITE);
    // the mountains of the north-west, and firs, maples and hedges out of the shears
    for (x, z, k, t) in [(-14.2f32, -22.4f32, 1.15f32, 0.3f32), (-18.6, -19.4, 1.05, 2.1), (-21., -24.2, 0.85, 4.0), (-23.6, -14.4, 0.9, 1.2), (-17.4, -13.4, 0.7, 5.1), (29.4, -15.8, 0.75, 0.8)] { let q = w(x, z); s.put("farm/hive_peak", q.0, q.1, t, Y::Ground, k, WHITE) }
    for (i, (x, z)) in [(-22.6f32, -9.0f32), (-20.2, -7.4), (-17.8, -8.6), (-15.6, -7.), (-13.4, -8.8), (-29.8, 9.6), (-10.8, 2.4), (-23.8, 10.8), (6.8, -19.), (4.4, -16.4), (7.4, -23.2), (16.2, -15.6), (18.4, -13.2), (14.4, -13.8), (8.2, 8.4), (18.8, 13.6), (8., 13.), (13.2, 19.8), (12.8, 23.), (-14.6, 26.), (-12.4, 28.4), (28.6, 14.6), (27.8, 18.), (0.4, 24.), (-1.8, 28.6)].into_iter().enumerate() { let q = w(x, z); s.put(["nature/bush_a", "nature/bush_c", "nature/bush_b"][i % 3], q.0, q.1, i as f32 * 1.7, Y::Ground, 0.42 + 0.05 * (i % 4) as f32, if (14..=18).contains(&i) { tint(0xE08A4A) } else { WHITE }) }
    // garden wall of field stone round the sea, open to the river and at the fords
    let corner = |i: usize| { let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU; let r = [53., 53., 46., 48., 55., 53.5, 47., 48.][i % 8]; w(a.cos() * r, a.sin() * r) }; for i in [1usize, 2, 3, 4, 5, 6] { let (a, b) = (corner(i - 1), corner(i)); garden_wall(s, a, b, if i % 2 == 0 { 0.0 } else { 1.7 }) }
    // his shed on the brow, looking over all of it; a bench for whoever comes up the track
    s.p.pads.push(Pad { c: vec2(-234., 62.), half: vec2(2.6, 4.2), y: 22.1, blend: 3.5 }); s.put("farm/bee_shed", -234., 62., E, Y::Ground, 1.0, WHITE); s.put("hand_cart", -231.4, 55.6, 0.7, Y::Ground, 1.0, WHITE); s.put("bench", -229.6, 63.4, E, Y::Ground, 1.0, WHITE); pay(s, LootKind::Chest, -233.6, 62.4, E); pay(s, LootKind::Floor, -232.2, 58.4, 0.);
    for (x, z, k) in [(-19.8f32, -16.4f32, LootKind::Chest), (5.8, 0.6, LootKind::Floor), (-10.8, 13.8, LootKind::AmmoBox), (22., -5.2, LootKind::Floor), (17., 23.2, LootKind::Floor)] { let q = w(x, z); pay(s, k, q.0, q.1, 0.) }
    // his chair stands on the model where the hill itself lies on the island: he sits exactly where he is
    let q = w(-7.4, 4.4); s.put("chair", q.0, q.1, E, Y::Ground, 1.0, WHITE); s.put("farm/stray_hat", q.0 + 0.9, q.1 + 0.5, 0.6, Y::Ground, 1.0, WHITE);
    // out in the meadows round about: bees wintering in the lee of short walls, two panels and three straw hives each
    for (x, z, yaw) in [(-256.0f32, 84.0f32, 0.3f32), (-244., 112., -0.5), (-216., 124., 0.2), (-186., 122., 0.9), (-158., 126., -0.3), (-132., 112., 0.6), (-124., 66., 1.4), (-128., 34., 1.2), (-150., 6., 0.2), (-262., 118., 1.1), (-206., 0., -0.4), (12., 381., 0.3), (47., 410., -0.7)] { bole(s, x, z, yaw) }
    // beyond the marsh he has the last two, and hay for the pony
    for (x, z, t) in [(-25., 396., 0.4), (-19., 391.6, 1.1)] { s.put("farm/rick", x, z, t, Y::Tilt, 1.0, WHITE) }
}
/// The same way with its corners cut twice, so that short straight pieces follow it without a kink; both ends stay.
fn rounded(q: &[(f32, f32)]) -> Vec<Vec2> { let mut v: Vec<Vec2> = q.iter().map(|q| vec2(q.0, q.1)).collect(); for _ in 0..2 { let (Some(&a), Some(&z)) = (v.first(), v.last()) else { return v }; v = std::iter::once(a).chain(v.windows(2).flat_map(|w| [w[0].lerp(w[1], 0.25), w[0].lerp(w[1], 0.75)])).chain([z]).collect() } v }
/// Lays pieces of `mesh` along a line, the first `start` from its beginning, then one every `step`, `aside` to its right (negative: left); every second one a finger lower so that no two tops lie in one plane.
fn lay(s: &mut Site, mesh: &str, pts: &[Vec2], start: f32, step: f32, aside: f32) {
    let mut left = start; let mut n = 0;
    for q in pts.windows(2) {
        let d = q[1] - q[0]; let l = d.length(); if l < 1e-3 { continue } let u = d / l;
        while left < l { let c = q[0] + u * left - u.perp() * aside; left += step; n += 1; s.put(mesh, c.x, c.y, (-u.y).atan2(u.x), if mesh == "farm/model_hedge" { Y::Tilt } else { Y::Lie }, if n % 2 == 0 { 1.0 } else { 1.012 }, WHITE) }
        left -= l;
    }
}
/// A road of the model. It is cut at every bridge (centre, yaw) it crosses, and each part is filled from end to end, so that its last piece touches the bridge.
fn model_way(s: &mut Site, pts: &[Vec2], bridges: &[(Vec2, f32)]) {
    const BRIDGE: f32 = 1.6; const PIECE: f32 = 0.78; // half lengths; a piece is laid two centimetres over its end
    let ends: Vec<Vec2> = bridges.iter().flat_map(|&(c, yaw)| { let u = vec2(yaw.cos(), -yaw.sin()) * BRIDGE; [c - u, c + u] }).collect();
    let touching = |q: Vec2| ends.iter().copied().find(|e| e.distance(q) < 0.45);
    let fine = pts.windows(2).flat_map(|q| { let n = (q[0].distance(q[1]) / 0.1).ceil().max(1.0) as i32; (0..n).map(move |i| q[0].lerp(q[1], i as f32 / n as f32)) }).chain(pts.last().copied());
    let mut parts: Vec<Vec<Vec2>> = vec![vec![]];
    for q in fine { if bridges.iter().any(|b| b.0.distance(q) < BRIDGE + 0.2) { if parts.last().is_some_and(|p| !p.is_empty()) { parts.push(vec![]) } } else if let Some(p) = parts.last_mut() { p.push(q) } }
    for mut p in parts {
        if let Some(e) = p.first().and_then(|q| touching(*q)) { p.insert(0, e) } if let Some(e) = p.last().and_then(|q| touching(*q)) { p.push(e) }
        let long: f32 = p.windows(2).map(|q| q[0].distance(q[1])).sum(); if long < 0.4 { continue }
        let room = long - 2.0 * PIECE; if room < 0.2 { lay(s, "farm/model_road", &p, long * 0.5, long, 0.0) } else { lay(s, "farm/model_road", &p, PIECE, room / (room / 1.4).ceil() * 0.9999, 0.0) }
    }
}
/// Field-stone wall without a break from corner to corner, but for one gate of `gate` metres either side of the middle, where stones have rolled out.
fn garden_wall(s: &mut Site, a: (f32, f32), b: (f32, f32), gate: f32) {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let m = (a + b) * 0.5; let u = (b - a).normalize_or(Vec2::X); let yaw = (-u.y).atan2(u.x);
    for (p, q) in if gate > 0.0 { vec![(a, m - u * gate), (m + u * gate, b)] } else { vec![(a, b)] } { let n = (p.distance(q) / 5.15).ceil().max(1.0); for i in 0..n as i32 { let c = p.lerp(q, (i as f32 + 0.5) / n); s.put("wall_stone", c.x, c.y, yaw, Y::Span, (p.distance(q) / n / 4.94).max(0.93), WHITE) } }
    if gate > 0.0 { for (k, e) in [-1.0f32, 1.0].into_iter().enumerate() { let c = m + u * e * (gate - 0.35) + u.perp() * 0.7 * e; s.put(["nature/rock_s_a", "nature/rock_s_b"][k], c.x, c.y, e, Y::Ground, 0.4, WHITE) } }
}
/// Two panels of wall with a short return at one end and three straw hives in the lee of the corner.
fn bole(s: &mut Site, x: f32, z: f32, yaw: f32) {
    let u = vec2(yaw.cos(), -yaw.sin()); let f = vec2(-yaw.sin(), -yaw.cos()); let c = vec2(x, z); let (l, r) = (c - u * 5.7, c + u * 5.7); garden_wall(s, (l.x, l.y), (r.x, r.y), 0.0); let e = l + f * 4.6; garden_wall(s, (l.x, l.y), (e.x, e.y), 0.0);
    for (i, d) in [-3.2f32, -0.4, 2.6].into_iter().enumerate() { let q = c + u * d + f * (1.15 + 0.12 * i as f32); let g = at(s, q.x, q.y); s.put(if i == 1 { "beehive" } else { "beehive_skep" }, g.0, g.1, yaw + 0.15 * (i as f32 - 1.0), Y::Ground, 1.0, WHITE) } let q = c - f * 1.3 + u * 1.5; let g = at(s, q.x, q.y); s.put("nature/flowers_b", g.0, g.1, yaw, Y::Ground, 0.8, WHITE);
}

// MOVER farm/patience: Old Patience, the driverless harvester.
//   path: oval, centre (-155, 414), radius 48 m along x and 28 m along z, 243 m round, follows the ground. Seen from above it goes against the clock: north on the east side, wheat on its left.
//   start: (-155, 442) looking east. Speed 1.15 m/s, one round in 3 min 31 s. The body faces -Z, origin on the ground in the middle.
//   turning parts, all round X, places on the body: farm/patience_reel (0, 1.32, -4.05) r 0.72, 0.5 turns/s; farm/patience_front (0, 0.98, -0.95) r 0.98; farm/patience_rear (0, 0.56, 2.75) r 0.56. Wheels roll with the ground.
//   states: driving, waiting. Trigger: none, it was left in gear. It only ever drives on stubble; the crop does not change.
//   people: wait. It looks 6 m ahead across its full 7 m, sounds the horn, stops, and goes on 1.5 s after the way is clear; horn every 6 s while it waits. It never pushes and never hurts.
//   the horn gives a hider away: that is intended. It drives on the cut ring, so it only meets people who left the wheat.
//   bullets: sparks and a clank, nothing else. It has no health, drops nothing and cannot be chopped, so it is moving cover that nobody can take away.
//   a wall or any build piece in its way: it waits like for a person, as long as the piece stands. It never breaks one. Blocking it is a fair trick, but the horn tells everybody where.
//   a player on its roof: until carrying works it treats a rider like somebody in the way. It stops while anyone stands on it, silently, and drives on 1.5 s after they step off. So nobody slides off or falls through. Once carrying works: the rider rides and it keeps driving.
//   if it never moves: it stands with its ring cut behind it and reads as stopped for lunch; there is a lunch box on the seat's right.
}
pub use grain::{bee_hill, BEE_HILL_ON};
