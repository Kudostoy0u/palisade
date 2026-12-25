//! The authored island: water, the country roads, and the order in which places are laid down (see `places`).
use crate::places;
use crate::plan::*;
use pal_core::*;

fn road(p: &mut Plan, name: &str, half: f32, cover: Cover, pts: &[(f32, f32)], pins: &[(f32, f32, f32)], bridges: &[(f32, f32, f32, f32, f32)]) {
    p.roads.push(Road { pts: pts.iter().map(|q| vec2(q.0, q.1)).collect(), half, cover, pins: pins.iter().map(|q| (vec2(q.0, q.1), q.2)).collect(), bridges: bridges.iter().map(|b| (vec2(b.0, b.1), vec2(b.2, b.3), b.4)).collect(), street: false, name: name.into() }) }

pub fn author(seed: u64) -> Plan { author_with(seed, places::NEW_ON) }
/// As `author`, with the new version of exactly the regions named in `on`.
pub fn author_with(seed: u64, on: &[&str]) -> Plan {
    let mut p = Plan::default(); water(&mut p); country_roads(&mut p); use places::*;
    for (_, region) in layout(on) { region(&mut p, seed) }
    beaches::all(&mut p, seed); r_kerf::jam(&mut p, seed); if r_high::TILE_HILL_ON { r_high::tile_hill(&mut p, seed, on.contains(&"lantern")) } r_farm::bee_hill(&mut p, seed);
    roadside::all(&mut p, seed);
    sites::all(&mut p, seed);
    ruins::all(&mut p, seed);
    if towns::ON && !on.contains(&"south") { towns::dress(&mut p, seed) } // the new south brings its own port
    towns::meadows(&mut p, seed);
    if on.contains(&"city") { crane::all(&mut p, seed) }
    landmarks::all(&mut p);
    footings(&mut p); road_ends(&mut p);
    p
}
fn water(p: &mut Plan) {
    p.river = [(-95., -292., 13.), (-112., -200., 14.), (-95., -110., 15.), (-110., -20., 16.), (-70., 90., 17.), (20., 170., 19.), (75., 270., 21.), (110., 385., 25.), (165., 470., 32.), (200., 560., 45.), (210., 680., 70.), (210., 800., 95.)].iter().map(|q| (vec2(q.0, q.1), q.2)).collect();
    p.lakes.push(Lake { c: vec2(-95., -400.), r: vec2(62., 92.), level: 20.6, depth: 9.0 });
    p.lakes.push(Lake { c: vec2(325., -665.), r: vec2(40., 30.), level: 18.4, depth: 4.0 });
    p.lakes.push(Lake { c: vec2(-585., -335.), r: vec2(34., 26.), level: 60.4, depth: 5.0 });
    p.quarry = Some(Quarry { c: vec2(235., -380.), floor_r: 38., floor_y: 7.9, steps: 5, bench: 9. });
    p.dam = Some(Dam { x0: -165., x1: -25., z: -300., crest: 23.9 });
}
/// Country network. Every named place's internal streets touch one of these end points.
fn country_roads(p: &mut Plan) { use Cover::*;
    road(p, "bay road", 3.6, Asphalt, &[(476., -90.), (440., -93.), (400., -100.), (310., -60.), (230., -35.), (165., -30.)], &[], &[]);
    road(p, "kerf road", 3.4, Asphalt, &[(-25., -30.), (-55., -22.), (-80., -20.), (-140., -20.), (-190., -5.), (-260., 40.), (-340., 80.), (-400., 110.), (-470., 110.), (-540., 110.)], &[(-260., 40., 23.6)], &[(-80., -20., -140., -20., 11.)]);
    road(p, "north road", 3.6, Asphalt, &[(100., -145.), (125., -210.), (140., -290.), (128., -380.), (160., -470.), (250., -530.), (330., -585.), (390., -600.)], &[], &[]);
    road(p, "quarry road", 3.4, Gravel, &[(140., -290.), (190., -292.), (232., -300.), (236., -325.), (235., -350.), (235., -375.)], &[(235., -352., 7.9), (235., -375., 7.9)], &[]);
    road(p, "array road", 3.4, Asphalt, &[(550., -600.), (610., -565.), (655., -500.), (690., -455.)], &[], &[]);
    road(p, "cape road", 3.4, Asphalt, &[(700., -345.), (712., -280.), (680., -205.), (645., -178.), (620., -163.)], &[], &[]);
    road(p, "dam road", 3.2, Asphalt, &[(125., -210.), (60., -232.), (10., -272.), (-25., -305.), (-165., -305.)], &[(-25., -305., 23.9), (-95., -305., 23.9), (-165., -305., 23.9)], &[]);
    road(p, "summit road", 2.8, Gravel, &[(-165., -305.), (-230., -285.), (-310., -292.), (-352., -330.), (-305., -362.), (-238., -378.), (-215., -415.), (-262., -442.), (-335., -432.), (-378., -455.), (-345., -485.)], &[], &[]);
    road(p, "ember road", 2.8, Gravel, &[(128., -380.), (80., -455.), (42., -540.), (8., -610.), (-10., -650.)], &[], &[]);
    road(p, "shore track", 2.4, Dirt, &[(35., -700.), (110., -695.), (190., -640.), (235., -580.), (250., -530.)], &[], &[]);
    road(p, "slip road", 3.0, Asphalt, &[(-540., 110.), (-572., 98.), (-600., 82.), (-612., 60.), (-601., 34.)], &[], &[]);
    road(p, "field road", 3.4, Asphalt, &[(-470., 110.), (-470., 165.), (-485., 230.), (-520., 285.), (-545., 330.)], &[], &[]);
    road(p, "plain road", 3.4, Asphalt, &[(-545., 330.), (-520., 390.), (-440., 440.), (-340., 490.), (-270., 520.), (-190., 520.), (-110., 520.)], &[], &[]);
    road(p, "span road", 3.4, Asphalt, &[(-110., 520.), (-60., 490.), (-10., 430.), (40., 392.), (70., 385.), (150., 385.), (210., 380.), (285., 370.)], &[], &[(70., 385., 150., 385., 8.)]);
    road(p, "marsh track", 2.6, Dirt, &[(-10., 430.), (-55., 385.), (-60., 330.)], &[], &[]);
    road(p, "fen track", 2.6, Dirt, &[(-90., 240.), (-160., 180.), (-225., 100.), (-260., 40.)], &[], &[]);
    road(p, "co-op road", 3.4, Asphalt, &[(445., 370.), (520., 392.), (580., 420.), (640., 430.)], &[], &[]);
    road(p, "ballast road", 3.4, Asphalt, &[(700., 430.), (700., 480.), (690., 525.), (655., 562.), (641., 592.), (640.2, 612.), (640.2, 633.)], &[], &[]);
    road(p, "russet road", 3.4, Asphalt, &[(100., 25.), (130., 90.), (190., 170.), (262., 245.), (330., 290.), (365., 310.)], &[], &[]);
    road(p, "strand road", 3.0, Gravel, &[(480., -40.), (425., 5.), (385., 90.), (392., 185.), (412., 250.), (365., 310.)], &[], &[]);
    road(p, "lantern lane", 2.6, Gravel, &[(645., -90.), (710., -130.), (775., -178.), (825., -215.)], &[], &[]);
    road(p, "bank road", 2.8, Asphalt, &[(620., -163.), (648., -150.), (658., -118.), (646., -90.)], &[], &[]);
    road(p, "steep lane", 2.0, Gravel, &[(498., -150.), (484., -152.), (468., -146.), (462., -118.), (474., -90.)], &[], &[]);
    road(p, "terrace road", 2.6, Asphalt, &[(-550., 24.), (-553., 52.), (-566., 78.), (-590., 90.)], &[], &[]);
    road(p, "dock ramp", 3.2, Asphalt, &[(672., 633.), (700., 645.), (708., 675.), (688., 700.)], &[], &[]);
    road(p, "south track", 2.4, Dirt, &[(-190., 590.), (-182., 660.), (-135., 730.), (-85., 780.)], &[], &[]);
    road(p, "west track", 2.4, Dirt, &[(-620., -65.), (-685., -160.), (-745., -260.), (-752., -400.), (-720., -520.)], &[], &[]);
}

/// No asphalt ends in the open. With nothing beyond, a turning place closed by barriers; where a track goes on, a gate pulled aside and a sign.
fn road_ends(p: &mut Plan) {
    for (i, e, start, beyond) in crate::terrain::open_ends(p) { let r = &p.roads[i]; if r.cover != Cover::Asphalt || p.claimed(e) { continue } let half = r.half; let l = crate::terrain::road_line(r); let n = l.len(); if n < 2 { continue } let from = if start { l[1] } else { l[n - 2] }; let u = (e - from).normalize_or(Vec2::X); let v = u.perp(); let face = (-u.x).atan2(-u.y);
        let mut put = |m: &str, a: f32, b: f32, yaw: f32| p.props.push(Prop { mesh: format!("clutter/{m}"), p: e + u * a + v * b, y: Y::Ground, yaw: face + yaw, scale: 1.0, tint: WHITE, r: 0.0 });
        if beyond == 0 { for (b, y) in [(-4.4f32, 0.35f32), (-2.1, 0.12), (0.2, 0.0), (2.5, -0.1), (4.8, -0.3)] { put("barrier_road", 10.5 - 0.10 * b * b, b, y) } put("sign_road", -3.0, half + 1.3, 3.14); put("traffic_cone", 7.6, 5.9, 0.0); put("traffic_cone", 6.2, -6.0, 0.0); put("pallet", 8.0, -6.8, 0.6); p.paves.push(Pave { lo: e + u * 3.5 - 7.0, hi: e + u * 3.5 + 7.0, cover: Cover::Gravel }) }
        else { put("barrier_road", 1.0, half + 1.5, 1.25); put("barrier_road", 1.4, -half - 1.6, -1.1); put("sign_road", -4.0, half + 1.4, 3.14); put("traffic_cone", -1.4, half + 0.8, 0.0); put("traffic_cone", -0.6, -half - 0.8, 0.0) } }
}

/// Every building stands on ground of its own: where no pad carries the whole footprint at its floor level, one is added with a bank around it, so terrain can never fill a house (QA-009).
fn footings(p: &mut Plan) {
    // a house on a timber deck has no stone block under it
    for b in &mut p.blds { let (lo, hi) = b.rect(); if p.decks.iter().any(|d| lo.cmpge(d.0 - 0.1).all() && hi.cmple(d.1 + 0.1).all()) { b.piles = true } }
    // a house on a deck stands on the deck's piles: with a stone foot of its own, the stones hung out below the planks (BASICS 45). Off: take out the assignment
    let mut add = vec![]; for b in &mut p.blds { let (lo, hi) = b.rect(); if p.decks.iter().any(|d| lo.cmpge(d.0 - 0.1).all() && hi.cmple(d.1 + 0.1).all()) { b.piles = true } if b.piles { continue } let y = b.y - 0.1; let ok = p.pads.iter().any(|q| (q.y - y).abs() < 0.02 && lo.cmpge(q.c - q.half + 1.0).all() && hi.cmple(q.c + q.half - 1.0).all()); if !ok { add.push(Pad { c: (lo + hi) * 0.5, half: (hi - lo) * 0.5 + 1.5, y, blend: 9.0 }) } } p.pads.extend(add);
}
