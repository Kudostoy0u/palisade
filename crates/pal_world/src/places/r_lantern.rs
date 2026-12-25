//! Region `lantern`: Lanternmouth, the lantern quarter. Area (x; z): 340..720; -200..60. Plan: docs/REGIONS.md. This file belongs to the region's designer. Checked on seed 1.
//! Twelve lines, one mast. Everything below is in world metres; the basin is a cut to -0.7 m, so people wade in it and never swim.
use crate::out::Info;
use crate::plan::*;
use pal_core::*;

/// Foot of the mast on the mole.
const MAST: Vec3 = vec3(560., 4.0, 0.);
/// Top of quay walls and mole; the pads lie at 3.9.
const QUAY: f32 = 3.96;
/// Where boats lie against stone.
const BERTHS: [(f32, f32); 7] = [(505., 0.), (522., 0.), (601., 0.), (622., 0.), (540., -40.), (540., -14.), (556., -50.)];
fn pad(p: &mut Plan, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, blend: f32) { p.pads.push(Pad { c: vec2(x0 + x1, z0 + z1) * 0.5, half: vec2(x1 - x0, z1 - z0).abs() * 0.5, y, blend }) }
fn put(p: &mut Plan, m: &str, x: f32, y: f32, z: f32, yaw: f32) { tinted(p, m, x, y, z, yaw, WHITE) }
/// `r` is given, so that long or hanging pieces do not claim the ground below them.
fn tinted(p: &mut Plan, m: &str, x: f32, y: f32, z: f32, yaw: f32, tint: [u8; 3]) { let mesh = if m.contains('/') { m.to_string() } else { format!("lantern/{m}") }; p.props.push(Prop { mesh, p: vec2(x, z), y: Y::Abs(y), yaw, scale: 1.0, tint, r: 0.01 }) }
/// Off: bamboo stands in all these places again, small enough for the arcade's ceiling, as before Nature's plants.
const POT_PLANTS: bool = true;
/// Sets a plant into every empty pot: canna at the quay, dwarf oranges before and in the shops; no two neighbours turned or grown alike.
fn plants(p: &mut Plan) {
    if !POT_PLANTS { for q in p.props.iter_mut().filter(|q| q.mesh == "lantern/pot") { q.mesh = "lantern/bamboo_tub".into(); q.scale *= 0.66 } return }
    let pots: Vec<(Vec2, f32, f32, f32)> = p.props.iter().filter(|q| q.mesh == "lantern/pot").filter_map(|q| if let Y::Abs(y) = q.y { Some((q.p, y, q.yaw, q.scale)) } else { None }).collect();
    for (i, (at, y, yaw, s)) in pots.into_iter().enumerate() { let g = s * [0.94, 1.08, 0.86, 1.02, 0.9][i % 5]; let m = if at.y > -12. { "nature/pot_canna" } else { "nature/pot_citrus" };
        // a larger plant would lift its foot out of the earth
        p.props.push(Prop { mesh: m.into(), p: at, y: Y::Abs(y - if g > 1.0 { 0.45 * (g - 1.0) } else { 0. }), yaw: yaw + i as f32 * 2.4, scale: g, tint: WHITE, r: 0.01 }) }
}
/// Run of 5 m wall panels from a to b (multiples of 5 m) whose exposed side lies to the LEFT of the way from a to b.
fn walls(p: &mut Plan, m: &str, y: f32, a: (f32, f32), b: (f32, f32)) { let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let d = b - a; let n = (d.length() / 5.0).round() as i32; let u = d.normalize_or(Vec2::X); let yaw = (-u.y).atan2(u.x); for i in 0..n { let q = a + u * (i as f32 + 0.5) * 5.0; let m = if m == "quay_wall" && BERTHS.iter().any(|c| q.distance(vec2(c.0, c.1)) < 4.6) { "quay_fender" } else { m }; put(p, m, q.x, y, q.y, yaw) } }

/// Everything this region puts on the island: still the old place, until the Island director switches the new one over.
pub fn region(p: &mut Plan, seed: u64) { super::coast::lanternmouth(p, seed); }
/// The new Lanternmouth. So far the slice "across the lagoon": quay, basin, mole, mast, lines, and stand-in houses in their final places and heights.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    p.claim("lantern", vec2(462., -192.), vec2(662., 14.), false); p.claim("lantern", vec2(483., -200.), vec2(628., -192.), false); p.claim("lantern", vec2(659., -144.), vec2(683., -122.), false); // the last two: tea and bamboo
    ground(p); slopes(p); Site::new(p, "Lanternmouth", 560., -75., 4., 110., true, seed); let solid = houses(p); harbour(p, &solid); super::r_lantern_walls::walls(p); plants(p); p.props.push(Prop { mesh: "lantern/wall_sign_lantern".into(), p: vec2(489.82, -80.), y: Y::Abs(13.6), yaw: W, scale: 0.6, tint: WHITE, r: 0.01 });
}
/// Where pads overlap the terrain takes the smallest one, `Site::bld` the last one: big ones first.
/// Terrain takes the smallest pad over a point, `Site::bld` the last one: water first, quay last, so the water houses stand at quay level.
fn ground(p: &mut Plan) {
    pad(p, 671., -89., 673., -87., MAST.y - 0.25, 4.); // under the far post of the lines, on free ground east of the gate
    pad(p, 475., 0., 645., 9., -0.9, 5.); // berth along the quay
    pad(p, 540., -50., 580., 9., -0.7, 0.); pad(p, 580., -50., 596., -10., -0.7, 0.); // basin, and the water under the houses on its east side
    pad(p, 543., -2.5, 562., 2.5, 3.6, 0.); // core of the mole, well inside its walls and below its paving: a coarse terrain LOD must not show at its foot
    // each terrace begins 2.5 to 3 m behind its wall and the paving bridges the gap: no earth may stand in front of a wall, not even in the coarse terrain
    pad(p, 475., -127., 645., -20., 3.9, 14.); pad(p, 492.5, -187., 622., -127.5, 11.9, 13.); /* its edge lies inside the walls, 2.5 m thick */ pad(p, 508., -188., 607., -160., 16.9, 9.); /* upper terrace, where the hill already climbs */ pad(p, 475., -127., 645., 0., 3.9, 3.); // whole quay as one pad: every house finds its footing on it, none digs a pad into the water below
    let mut pave = |x0: f32, z0: f32, x1: f32, z1: f32| p.paves.push(Pave { lo: vec2(x0, z0), hi: vec2(x1, z1), cover: Cover::Asphalt });
    pave(493., -121., 624., -52.); pave(481., -49., 539., 0.); pave(596., -52., 640., 0.); pave(580., -9., 645., 0.); pave(502., -148., 610., -126.); pave(464., -93.2, 478., -87.); pave(632., -92.8, 645.6, -87.2); // the last one takes the bank road through the east gate
    for (x0, z0, x1, z1) in [(484., -96., 494., -84.), (475., -95.5, 490., -84.5), (630., -95.5, 645., -92.8), (630., -87.2, 645., -84.5), (623., -97., 634., -83.), (486., -73., 494., -61.), (623., -74., 631., -63.), (488., -112., 494., -104.), (623., -116., 629., -106.), (478., -46., 482., -31.), (639., -47., 643., -36.)] { p.paves.push(Pave { lo: vec2(x0, z0), hi: vec2(x1, z1), cover: Cover::Dirt }) }
}
/// Within 20 m of the walls (the hill beyond belongs to the heights designer). What the town grows at its back: tea for the Tea Sheds in rows along the contour, bamboo for hoops, poles and racks. A gap to walk through after every fourth piece.
fn slopes(p: &mut Plan) {
    const ROWS: [&[(f32, f32)]; 6] = [
        &[(601., -191.4), (508., -191.6), (498., -193.), (493.4, -192.8), (489.5, -190.3), (488.1, -185.8), (487.4, -181.)],
        &[(599., -194.4), (507., -194.4), (497., -195.6), (491., -195.2), (486.6, -192.7), (484.6, -189.8)],
        &[(602., -197.4), (505., -197.5), (496., -198.4), (489.6, -197.5), (485.2, -195.2)],
        &[(663., -127.), (679., -127.)], &[(661.5, -130.2), (677.5, -130.2)], &[(664., -133.4), (680., -133.4)]];
    for row in ROWS { let v: Vec<Vec2> = row.iter().map(|q| vec2(q.0, q.1)).collect(); let len: f32 = v.windows(2).map(|w| w[0].distance(w[1])).sum();
        let at = |s: f32| { let mut s = s; for w in v.windows(2) { let d = w[0].distance(w[1]); if s <= d { return w[0].lerp(w[1], s / d) } s -= d } v[v.len() - 1] };
        let (mut s, mut n) = (0.0f32, 0); while s + 4.9 <= len + 0.1 { let (a, b) = (at(s), at(s + 4.9)); let u = b - a; p.props.push(Prop { mesh: "lantern/tea_row".into(), p: (a + b) * 0.5, y: Y::Span, yaw: (-u.y).atan2(u.x), scale: 1.0, tint: WHITE, r: 0.01 }); s += 4.88; n += 1; if n % 4 == 0 { s += 1.9 } } }
    for (x, z, a, c) in [(614.5, -178., 0., 1.), (612.9, -181.6, 2.2, 0.72), (617.5, -184.5, 1.3, 1.12), (621., -181.8, 5.2, 0.8), (613.2, -188.8, 2.4, 0.92), (621.5, -190.5, 4., 1.05), (617.2, -192.6, 0.4, 0.7), (608.5, -198., 5.1, 0.85), (626., -184., 0.7, 0.9), (491., -173.2, 2., 1.1), (496.4, -176.6, 3.6, 0.8), (489.2, -168.6, 5.4, 0.95), (497.4, -170.4, 0.9, 0.7), (660.8, -138.5, 1., 0.9), (664.2, -141.6, 2.7, 0.7), (668.6, -140.2, 3.1, 1.08), (681.2, -137.6, 4.6, 0.85)] { p.props.push(Prop { mesh: "lantern/bamboo_grove".into(), p: vec2(x, z), y: Y::Ground, yaw: a, scale: c, tint: WHITE, r: 0.01 }) }
    // behind the upper houses: kitchen gardens, and the trays on which the leaves wither
    for (m, x, z, a) in [("garden_bed", 517., -181., 0.), ("garden_bed", 517., -183.6, 0.), ("garden_bed", 521.6, -181., 0.), ("garden_bed", 567.5, -182.2, 0.), ("garden_bed", 567.5, -184.8, 0.), ("drying_trays", 541., -183.2, 0.1), ("drying_trays", 546.4, -183.6, -0.06), ("drying_trays", 588.5, -182.4, 0.05), ("clutter/wheelbarrow", 551.6, -182.2, 0.9), ("clutter/bench", 581.5, -183.4, 0.), ("clutter/barrel", 524.6, -179.4, 0.)] { let mesh = if m.contains('/') { m.to_string() } else { format!("lantern/{m}") }; p.props.push(Prop { mesh, p: vec2(x, z), y: Y::Ground, yaw: a, scale: 1.0, tint: WHITE, r: 0.01 }) }
}
/// One 5 m house of a street: storeys, tiled roof or walkable terrace, plaster (cream, celadon, rose clay, ink blue), whether the next house to the right shares its stairs, eave half a metre higher.
#[derive(Clone, Copy)]
struct Front { st: i32, tiled: bool, fin: usize, open: bool, up: bool, raw: bool }
/// Reads a row, left to right as one stands inside looking out: storeys, plaster a..d, then `^` raised eave, `_` terrace instead of a roof, `+` stairs shared with the next house, `~` still being built. A third floor always needs a lower partner.
fn read(row: &str) -> Vec<Front> {
    row.split_whitespace().map(|t| { let mut f = Front { st: 2, tiled: true, fin: 0, open: false, up: false, raw: false }; for c in t.chars() { match c { '1'..='3' => f.st = c as i32 - '0' as i32, 'a'..='d' => f.fin = c as usize - 'a' as usize, '^' => f.up = true, '_' => f.tiled = false, '+' => f.open = true, '~' => { f.raw = true; f.tiled = false } _ => {} } } f }).collect()
}
/// A row of houses, 5 m each and 10 m deep: left end of the front wall at (x, z), looking along `yaw`, floor at `y`.
struct Row {
    x: f32, z: f32, y: f32, yaw: f32, v: &'static str,
    /// covered walk with a gallery on top
    walk: bool,
    /// what the terraces carry: `drydeck`, `drydeck_long`, or nothing
    deck: &'static str,
    /// storey of a door in the left and right end wall (front half)
    door: [Option<i32>; 2],
    /// end walls somebody else builds, left and right: 1 = front half, 2 = back half
    bare: [u8; 2],
    /// ground storey stands in the water: boat halls
    water: bool,
    /// plinth below the end walls; not where the wall stands on a quay's edge
    plinth: bool,
    /// what a free end wall shows, left and right: 0 = plain, 1 = outline of a house that was pulled down, 2 = rain pipe with barrel (solid, keep it off alleys) and a blind window,
    /// 3 = corner shop: open shutters, tiled awning, windows above, 4 = windows on every floor under an awning. The sides one arrives at are fronts, never bare walls.
    ends: [u8; 2],
    /// people arrive on this side: windows, awnings, lanterns and tubs on the back wall too
    back: bool,
    /// first trade of the row, and whether its shops are fully furnished
    trade: usize, rich: bool }
const ROW: Row = Row { x: 0., z: 0., y: 4., yaw: 0., v: "", walk: true, deck: "drydeck", door: [None; 2], bare: [0; 2], water: false, plinth: true, ends: [0; 2], back: false, trade: 0, rich: false };
const F: f32 = std::f32::consts::FRAC_PI_2;
/// Ground floors by hand, one trade each, told by its goods: x from the middle of the front, d from the front wall, turn. The middle stays free from the opening to the stairs. The first three say it all; busy streets get the rest too.
const TRADES: [&[(&str, f32, f32, f32)]; 9] = [
    /* tinsmith */ &[("clutter/stove", -2., 3.4, -F), ("clutter/desk", 1.9, 3.4, F), ("clutter/barrel", 1.8, 0.7, 0.), ("clutter/shelf_store", -2.1, 1.6, -F), ("clutter/crate_wood", 1.8, 5.2, 0.2)],
    /* greengrocer */ &[("clutter/counter", 1.7, 3., F), ("clutter/crate_wood", -1.8, 0.9, 0.1), ("clutter/crate_wood", -1.9, 2., -0.2), ("clutter/barrel", 1.8, 0.8, 0.), ("clutter/shelf_store", -2.1, 3.6, -F)],
    /* tea seller */ &[("clutter/cabinet", -2.1, 1.6, -F), ("clutter/cabinet", -2.1, 3.2, -F), ("clutter/counter", 1.7, 3., F), ("pot", 1.8, 0.8, 0.), ("clutter/shelf_store", 2.1, 8.4, F)],
    /* kitchen */ &[("clutter/stove", 2., 2.2, F), ("clutter/sink", 2., 3.8, F), ("clutter/shelf_store", -2.1, 3., -F), ("clutter/barrel", -1.9, 0.8, 0.), ("clutter/shelf_store", 2.1, 8.4, F)],
    /* eating room */ &[("clutter/table", 1.6, 2.2, F), ("clutter/bench", 0.9, 2.2, -F), ("clutter/bench", 2.2, 2.2, F), ("clutter/cabinet", -2.1, 2.2, -F), ("clutter/barrel", -2., 4.2, 0.)],
    /* carpenter */ &[("clutter/desk", -1.8, 2.8, -F), ("clutter/pallet", 1.7, 3.8, 0.), ("clutter/wheelbarrow", 1.5, 1.6, F), ("clutter/floor_lamp", -2.1, 4.4, 0.), ("clutter/shelf_store", 2.1, 8.4, F)],
    /* net mender */ &[("net_rack", -1.7, 3., -F), ("fish_boxes", 1.9, 2.4, F), ("clutter/barrel", 1.9, 0.8, 0.), ("fish_boxes", 1.9, 3.8, F), ("clutter/shelf_store", 2.1, 8.4, F)],
    /* apothecary */ &[("clutter/cabinet", 2.1, 1.4, F), ("clutter/cabinet", 2.1, 2.8, F), ("clutter/desk", -1.8, 3., -F), ("clutter/cabinet", 2.1, 4.2, F), ("clutter/bench", -2.1, 1., -F)],
    /* boat goods */ &[("clutter/crate_stack", -1.9, 1.4, -F), ("fish_boxes", -2., 3.6, -F), ("clutter/barrel", 1.9, 4.4, 0.), ("clutter/shelf_store", 2.1, 1.2, F), ("clutter/crate_wood", 1.8, 2.8, 0.3)]];
/// The stall that shows each trade, in the same order.
const STALLS: [&str; 9] = ["stall_tin", "stall_greens", "stall_tea", "stall_food", "stall_food_b", "stall_wood", "stall_nets", "stall_herbs", "stall_boats"];
/// Three more, for every second shop of their kind: pots for the tinsmith, fish for the net mender, cloth for the apothecary.
const SHOPS: [(usize, &str); 3] = [(0, "shop_pots"), (6, "shop_fish"), (7, "shop_cloth")];
/// What the busy streets' shops hold besides, in the same order: deeper in, along both walls, clear of the stairs.
const MORE: [[(&str, f32, f32, f32); 3]; 9] = [
    [("clutter/shelf_store", -2.1, 6.2, -F), ("clutter/crate_stack", 1.9, 6.8, F), ("clutter/barrel", -1.9, 4.8, 0.)], [("clutter/crate_stack", 1.9, 5.2, F), ("clutter/crate_wood", -1.9, 5.6, 0.3), ("clutter/barrel", -1.9, 6.8, 0.)],
    [("clutter/cabinet", -2.1, 4.8, -F), ("clutter/crate_stack", 1.9, 5.2, F), ("clutter/barrel", 1.9, 6.6, 0.)], [("clutter/stove", 2., 5.4, F), ("clutter/barrel", -2., 5., 0.), ("clutter/crate_wood", -1.9, 6.4, 0.1)],
    [("clutter/shelf_store", 2.1, 5.2, F), ("clutter/barrel", -2., 5.4, 0.), ("clutter/floor_lamp", -2.1, 6.4, 0.)], [("clutter/pallet", -1.7, 1., 0.1), ("clutter/crate_wood", 1.9, 5.6, 0.2), ("clutter/crate_stack", -1.9, 6., -F)],
    [("clutter/barrel", 1.9, 5.2, 0.), ("clutter/crate_wood", 1.9, 6.3, -0.1), ("clutter/bench", -2.1, 6.8, -F)], [("clutter/shelf_store", -2.1, 5.2, -F), ("clutter/cabinet", 2.1, 5.6, F), ("clutter/floor_lamp", -2.1, 6.6, 0.)],
    [("fish_boxes", -2., 5.2, -F), ("clutter/barrel", 1.9, 5.6, 0.), ("clutter/crate_wood", 1.8, 6.6, 0.2)]];
/// Living floors: four households, told apart by what fills the room.
const HOMES: [&[(&str, f32, f32)]; 4] = [&[("bed", 1.5, 0.2), ("cabinet", 2.1, 1.85), ("chair", 1.9, 3.1)], &[("sofa", 1.8, 0.2), ("bookshelf", 2.15, 1.85), ("floor_lamp", 2., 3.1)], &[("table", 1.7, 0.2), ("chair", 1.8, 1.85), ("shelf_store", 2.1, 3.1)], &[("bed", 1.5, 0.2), ("bookshelf", 2.15, 1.85), ("chair", 1.9, 3.1)]];
/// Half the length along the wall and half the depth of what stands in a shop, turned as `TRADES` turns it.
fn half(m: &str) -> (f32, f32) {
    match m { "shop_cloth" | "shop_fish" | "shop_pots" => (1.35, 0.42), "clutter/stove" => (0.39, 0.33), "clutter/desk" => (0.75, 0.35), "clutter/barrel" => (0.31, 0.31), "clutter/shelf_store" => (1.2, 0.45), "clutter/counter" => (0.8, 0.33), "clutter/cabinet" => (0.55, 0.25), "clutter/sink" => (0.35, 0.25), "clutter/crate_stack" => (1.1, 0.52),
        "clutter/bench" => (0.9, 0.27), "clutter/wheelbarrow" => (0.8, 0.35), "clutter/floor_lamp" => (0.2, 0.2), "net_rack" => (2.6, 0.55), "fish_boxes" => (0.87, 0.34), "pot" => (0.4, 0.4), _ => (0.55, 0.55) }
}
/// Moves goods along their wall until every gap is either wide enough to walk into (1 m) or shut: a player is 0.76 m wide, and in a gap of just that width he gets caught.
/// `open`: no wall on the left, on the right, because two houses share the room. There the goods stand back to back on the line between the houses.
fn along_walls(mut goods: Vec<(&'static str, f32, f32, f32)>, open: [bool; 2]) -> Vec<(&'static str, f32, f32, f32)> {
    goods.sort_by(|a, b| a.2.total_cmp(&b.2));
    for (side, sg) in [(0, -1.0f32), (1, 1.0)] {
        let mut end = 0.11; // inner face of the shop front
        for (m, x, d, _) in goods.iter_mut().filter(|g| g.1 * sg > 1.65 && g.0 != "clutter/pallet") {
            let (l, w) = half(m); let gap = *d - l - end;
            if gap < 0.05 { *d = end + l + 0.05 } else if gap > 0.25 && gap < 0.95 { *d = end + l + if gap < 0.6 { 0.15 } else { 1.0 } }
            *d = d.min(9.75 - l); end = *d + l; if open[side] { *x = sg * (2.45 - w) }
        }
    }
    goods
}
/// Builds a row from `kit/shophouse`. The first flight stands in the back half, the second in the front half of the taller neighbour, so that one walks on without turning back.
/// Where an upper floor adjoins a terrace, a wide door leads out to it, and from the terrace a drying deck reaches over the street: the way up to the roofs. Returns the ground it covers.
fn row(p: &mut Plan, r: Row) -> (Vec2, Vec2) {
    let v = read(r.v); let n = v.len(); let q = Quat::from_rotation_y(r.yaw); let mut loot: Vec<(Vec3, LootKind)> = vec![];
    let mut raw = |m: &str, l: Vec3, a: f32| { let w = q * l; put(p, m, r.x + w.x, r.y + w.y, r.z + w.z, r.yaw + a) };
    for (i, h) in v.iter().enumerate() { let bx = i as f32 * 5. + 2.5; let f = ["", ".b", ".c", ".d"][h.fin % 4]; let top = h.st as f32 * 4.; let y1 = top + if h.up { 0.5 } else { 0. }; let tiles = ["", ".b"][(i + h.fin) % 2];
        let mut at = |m: &str, l: Vec3, a: f32| if m.starts_with("lantern/") || m.starts_with("clutter/") { raw(m, l, a) } else { raw(&format!("kit/{m}"), l, a) };
        let (prev, next) = (i.checked_sub(1).map(|k| v[k]), v.get(i + 1).copied()); let left = prev.is_some_and(|a| a.open); let mate = if h.open { next } else if left { prev } else { None };
        // in a pair the lower house holds the first flight, the taller one the second
        let first = mate.is_none_or(|m| h.st < m.st); let second = !first && h.st == 3;
        for s in 0..=h.st { let well = s == 1 && first || s == 2 && second; let flat = s == h.st && !h.tiled; if s == h.st && h.tiled { continue }
            for bz in [2.5f32, 7.5] { let hole = well && (bz > 5.) == first; at(if hole { "brick/floor_stairwell" } else if flat { "brick/roof_flat" } else { "brick/floor" }, vec3(bx, s as f32 * 4. - if flat && !hole { 0.25 } else { 0. }, bz), if hole && !first { PI } else { 0. }) } }
        if first { at("brick/stairs", vec3(bx, 0., 7.5), 0.) } if second { at("brick/stairs", vec3(bx, 4., 2.5), PI) }
        if r.plinth && (i == 0 || i == n - 1) { for bz in [2.5f32, 7.5] { at("brick/foundation", vec3(bx, -0.05, bz), 0.) } }
        if r.walk { at(&format!("shophouse/arcade{f}"), vec3(bx, 0., 0.), 0.); at("shophouse/gallery_rail", vec3(bx, 4., -2.43), 0.) } else { at(&format!("shophouse/skirt_roof{tiles}"), vec3(bx, 3.25, -0.125), 0.) }
        for s in 0..h.st { let y = s as f32 * 4.; let up = ["upper_a", "upper_b", "upper_c"][(r.trade + i) % 3]; let m = if s == 0 { if r.water { "water_door" } else { "shutter_front" } } else if s == 1 && r.walk && h.fin % 2 == 0 { "shutter_front" } else { up }; at(&format!("shophouse/{m}{f}"), vec3(bx, y, 0.), 0.);
            if s == 0 && !first && !r.water { at("brick/wall_door.b", vec3(bx, y, 10.), PI) } else { at(&format!("shophouse/{}{f}", if s > 0 { "upper_a" } else if first && r.back { ["upper_b", "upper_c"][i % 2] } else if first { "side_wall" } else { "water_door" }), vec3(bx, y, 10.), PI) } }
        if r.back { if i % 3 != 2 { at(&format!("shophouse/skirt_roof{tiles}"), vec3(bx, 3.25, 10.125), PI) } match i % 3 { 0 => { at("lantern/house_lantern", vec3(bx + 1.7, 2.0, 10.85), PI); at("clutter/bench", vec3(bx - 0.2, 0., 10.5), PI) } 1 => at(if i % 2 == 0 { "lantern/bamboo_tub" } else { "lantern/pot" }, vec3(bx + 1.9, -0.1, 10.75), i as f32), _ => at("lantern/pot", vec3(bx - 1.9, -0.1, 10.75), i as f32) } }
        if h.up { for (d, a) in [(0., 0.), (10., PI)] { at(&format!("shophouse/wall_step{f}"), vec3(bx, top, d), a) } }
        if h.tiled { for (d, a) in [(2.5, 0.), (7.5, PI)] { at(&format!("shophouse/roof_slope{tiles}"), vec3(bx, y1, d), a) } at(&format!("shophouse/roof_ridge{tiles}"), vec3(bx, y1 + 2.5, 5.), 0.) }
        else if h.raw { at("lantern/scaffold", vec3(bx, top, 0.9), PI); at("clutter/pallet", vec3(bx - 1.3, top, 6.5), 0.1); at("clutter/crate_stack", vec3(bx + 1.4, top, 8.2), 0.2); at("clutter/crate_wood", vec3(bx + 1.2, top, 5.4), -0.2) }
        else { if (r.trade + i) % 3 != 1 { at("lantern/garden_bed", vec3(bx, top, 9.0), 0.); at("lantern/bamboo_tub", vec3(bx - 1.9, top, 5.2), i as f32) } if r.deck.is_empty() { at("shophouse/gallery_rail", vec3(bx, top, 0.2), 0.) } else { at(&format!("shophouse/{}", r.deck), vec3(bx, top + 0.24, 0.), 0.) } at("shophouse/gallery_rail", vec3(bx, top, 9.8), 0.) }
        // one wall between two houses, built by the higher one (else by the tiled one, else by the left one) in its own plaster, and a party wall above its tiles
        for (e, (o, sg, shared)) in [(prev, -1.0f32, left), (next, 1.0, h.open)].into_iter().enumerate() { let a = if sg > 0. { E } else { W }; let sx = bx + 2.5 * sg; let rank = |q: &Front| (q.st, q.up, q.tiled); if o.is_some_and(|b| rank(&b) > rank(h) || rank(&b) == rank(h) && sg < 0.) { continue }
            for bz in [2.5f32, 7.5] { if o.is_none() && r.bare[e] & if bz < 5. { 1 } else { 2 } != 0 { continue }
                for s in 0..h.st { if shared && o.is_some_and(|b| s < b.st) { continue } let out = shared && o.is_some_and(|b| s == b.st && (bz > 5.) == (s > 1));
                    if out { at(&format!("shophouse/shutter_front{f}"), vec3(sx, s as f32 * 4., bz), a) } else if o.is_none() && r.door[e] == Some(s) && bz < 5. { at("brick/wall_door.b", vec3(sx, s as f32 * 4., bz), a) } else { let l = (bz < 5.) == (sg > 0.); let w = if o.is_some() { "side_wall" } else { match (r.ends[e], s) { (1, 1) => if l { "side_scar_l" } else { "side_scar_r" }, (1, 0) => "side_band", (2, 1) if bz > 5. => "side_pipe", (2, 0) if bz > 5. => "side_barrel", (2, 1) => "side_shut", (3, 0) if bz < 5. => "shutter_front", (3, 0) => "side_band", (3 | 4, 1) => "upper_a", (3 | 4, 2) => "upper_b", (4, 0) => "upper_b", _ => "side_wall" } }; at(&format!("shophouse/{w}{f}"), vec3(sx, s as f32 * 4., bz), a) } }
                if o.is_none() && (r.ends[e] == 4 || r.ends[e] == 3 && bz < 5.) { at(&format!("shophouse/skirt_roof{tiles}"), vec3(sx + 0.125 * sg, 3.25, bz), a); at("lantern/house_lantern", vec3(sx + 0.85 * sg, 2.0, if bz < 5. { 0.8 } else { 9.2 }), a) }
                if h.up { at(&format!("shophouse/wall_step{f}"), vec3(sx, top, bz), a) }
                if h.tiled { at(&format!("shophouse/{}{f}", if (bz < 5.) == (sg > 0.) { "party_l" } else { "party_r" }), vec3(sx, y1, bz), a) } } }
        // the stall that shows the trade stands across the room, facing the street, with a dark screen up to the ceiling behind it: from outside and from the water one sees goods, not an empty hall. A way of 1 m stays free on both sides of it, so nothing else stands between 3.6 and 5 m. No goods in front of a corner shop's side opening.
        let t = if r.water { 8 } else { (r.trade + i) % 9 }; let corner = [i == 0 && r.ends[0] == 3, i == n - 1 && r.ends[1] == 3]; if !r.water { let stand = SHOPS.iter().find(|q| q.0 == t && ((r.x + r.z) as i32 / 10 + i as i32) % 2 == 0).map_or(STALLS[t], |q| q.1); raw(stand, vec3(bx, 0., 4.3), 0.); if first && !r.back { raw("shop_panel", vec3(bx, 0., 9.87), 0.) } for (e, open) in [left, h.open].into_iter().enumerate() { let sg = e as f32 * 2. - 1.; if !open && !corner[e] && !(r.ends[e] == 4 && [i == 0, i == n - 1][e]) && r.door[e] != Some(0) { raw("shop_panel", vec3(bx + sg * 2.37, 0., 2.3), sg * F); raw("shop_panel", vec3(bx + sg * 2.37, 0., 7.0), sg * F) } } }
        let goods = TRADES[t].iter().take(if r.rich { 5 } else { 3 }).chain(MORE[t].iter().take(if r.rich && !r.water { 3 } else { 0 })).filter(|g| !(corner[0] && g.1 < 0. || corner[1] && g.1 > 0.) || g.2 > 5.);
        for (m, lx, d, a) in along_walls(goods.copied().collect(), [left, h.open]) { let l = half(m).0; if r.water || d + l < 3.6 || d - l > 5. { raw(m, vec3(bx + lx, 0., d), a) } }
        // furniture keeps to the side away from the partner's door, so that the ways to stairs, terrace and gallery stay free
        let u = if left { 1.0f32 } else { -1. };
        for s in 1..h.st { let y = s as f32 * 4.; let k = (r.trade + s as usize * 2 + i) % 4; for &(m, lx, d) in HOMES[k] { raw(&format!("clutter/{m}"), vec3(bx + u * lx, y, d + if first { 1.3 } else { 6.3 }), u * F) }
            if s == 2 && (r.trade + i) % 2 == 0 { loot.push((vec3(bx - u * 1.7, y, 8.9), LootKind::Chest)) } else if (r.trade + i + s as usize) % 3 == 0 { loot.push((vec3(bx - u * 1.7, y, if first { 3.8 } else { 8.9 }), LootKind::Floor)) } }
    }
    for (l, kind) in loot { let w = q * l; p.loot.push(LootAt { p: vec2(r.x + w.x, r.z + w.z), kind, yaw: r.yaw + PI, y: Some(r.y + w.y) }) }
    let (a, b) = (vec2(r.x, r.z), vec2(r.x, r.z) + { let w = q * vec3(5. * n as f32, 0., 10.); vec2(w.x, w.z) }); (a.min(b), a.max(b))
}
/// The tea house at the head of the basin: four floors of tables, open on every side of the stairs, the only glazed roof in town and the only lifted eaves. Front at z -70, x 550..570.
fn tea_house(p: &mut Plan) {
    let mut raw = |m: &str, l: Vec3, a: f32| put(p, m, 570. - l.x, 4. + l.y, -70. - l.z, S + a); let mut at = |m: &str, l: Vec3, a: f32| raw(&format!("kit/{m}"), l, a);
    for i in 0..4 { let bx = i as f32 * 5. + 2.5;
        for s in 0..4 { let y = s as f32 * 4.; for bz in [2.5f32, 7.5] { let hole = s == 1 && i == 0 && bz > 5. || s == 2 && i == 1 && bz < 5. || s == 3 && i == 0 && bz > 5.; at(if hole { "brick/floor_stairwell" } else { "brick/floor" }, vec3(bx, y, bz), if hole && s == 2 { PI } else { 0. }) }
            at(&format!("shophouse/{}", if s < 2 { "shutter_front.b" } else if i % 3 == 0 { "upper_c.b" } else { "upper_b.b" }), vec3(bx, y, 0.), 0.); at(if s == 0 && i == 2 { "brick/wall_door.b" } else if s == 0 { "shophouse/side_wall.b" } else { "shophouse/upper_a.b" }, vec3(bx, y, 10.), PI);
            if s == 2 { at("shophouse/skirt_roof.c", vec3(bx, 7.4, -0.125), 0.) } }
        at("shophouse/arcade.b", vec3(bx, 0., 0.), 0.); at("shophouse/gallery_rail", vec3(bx, 4., -2.43), 0.);
        let e = |l: i32, r: i32| if i == l { "eave_end_l" } else if i == r { "eave_end_r" } else { "roof_slope" }; at(&format!("shophouse/{}.c", e(0, 3)), vec3(bx, 16., 2.5), 0.); at(&format!("shophouse/{}.c", e(3, 0)), vec3(bx, 16., 7.5), PI); at(&format!("shophouse/{}.c", if i == 0 { "ridge_end_l" } else if i == 3 { "ridge_end_r" } else { "roof_ridge" }), vec3(bx, 18.5, 5.), 0.) }
    for (sx, a) in [(0., W), (20., E)] { for bz in [2.5f32, 7.5] { for s in 0..4 { at("shophouse/side_wall.b", vec3(sx, s as f32 * 4., bz), a) } at(if (bz < 5.) == (sx > 0.) { "brick/gable_l.b" } else { "brick/gable_r.b" }, vec3(sx, 16., bz), a) } }
    at("brick/stairs", vec3(2.5, 0., 7.5), 0.); at("brick/stairs", vec3(7.5, 4., 2.5), PI); at("brick/stairs", vec3(2.5, 8., 7.5), 0.);
    // tables by the windows, stoves and shelves at the back; the top floor belongs to the lamplighters: desks at the windows, bunks, a bench for lamps and oil, a cold stove, and a rack for lines
    for s in 0..3 { let y = s as f32 * 4.; for (x, d) in [(17.3f32, 2.6f32), (12.5, 2.6), (17.3, 6.8)].into_iter().take(3 - s) { raw("clutter/table", vec3(x, y, d), 0.); raw("clutter/bench", vec3(x, y, d + 1.), 0.); raw("clutter/bench", vec3(x, y, d - 1.), PI) } if s < 2 { raw(if s == 0 { "stall_food" } else { "stall_food_b" }, vec3(8.4, y, 9.45), 0.); raw(if s == 0 { "stall_food_b" } else { "stall_tea" }, vec3(17.45, y, 9.45), 0.); raw("shop_panel", vec3(19.87, y, 2.3), F); raw("shop_panel", vec3(0.13, y, 2.3), -F); if s == 0 { raw("stall_tea", vec3(12.5, 0., 5.9), 0.); for x in [2.5f32, 7.5, 17.5] { raw("shop_panel", vec3(x, 0., 9.87), 0.) } } } else { raw("clutter/stove", vec3(8.4, y, 9.3), 0.); raw("clutter/shelf_store", vec3(10.4, y, 9.4), 0.) } }
    raw("clutter/counter", vec3(8.8, 0., 6.4), 0.); raw("line_rack", vec3(19.75, 12., 5.), F); raw("clutter/bookshelf", vec3(19.6, 12., 7.7), F); raw("cold_stove", vec3(0.75, 12., 2.6), -F); raw("clutter/crate_stack", vec3(19.2, 12., 1.9), F); raw("clutter/rug", vec3(12.4, 12., 4.6), 0.); raw("clutter/table", vec3(12.4, 12., 4.6), 0.); raw("clutter/bench", vec3(12.4, 12., 5.6), 0.); raw("clutter/bench", vec3(12.4, 12., 3.6), PI); raw("oil_bench", vec3(7.7, 12., 4.4), 0.); raw("mend_rack", vec3(12.9, 12., 4.6), 0.); for x in [2.5f32, 7.5, 12.5, 17.5] { raw("clutter/desk", vec3(x, 12., 0.95), 0.); raw("clutter/chair", vec3(x, 12., 1.95), 0.) }
    for (x, y, d, kind) in [(18.75, 12., 9.3, LootKind::Chest), (14.6, 0., 5., LootKind::Floor), (12.4, 4., 7., LootKind::Floor), (14.8, 8., 5., LootKind::Floor)] { p.loot.push(LootAt { p: vec2(570. - x, -70. - d), kind, yaw: S, y: Some(4. + y) }) }
    // six double bunks: the twelve who light the town sleep under its highest roof
    for (i, c) in [0x7C8B9Cu32, 0xB0563C, 0xC9B48A, 0x7C8B9C, 0x6F8A6A, 0xB0563C].into_iter().enumerate() { tinted(p, "bunk", 570. - 7.2 - 2.05 * i as f32, 16., -78.75, S, mesh::rgb(c)) }
}
/// Every house of the town, by hand. Lines end on ridges: see `LINES` in region_lantern.rs before changing storeys at x 505 and 610 (z -80), 545 and 605 (z -100), 530 (z -140), 545 (z -170), 512 (z -15), 617 (z -27), 585 (z -17).
/// Returns the ground they cover.
fn houses(p: &mut Plan) -> Vec<(Vec2, Vec2)> {
    let mut o = vec![(vec2(550., -80.), vec2(570., -70.))]; tea_house(p); let mut add = |r: Row| o.push(row(p, r));
    // Row A: south houses on the basin walk, north houses on Market Lane, a 5 m light well between them. The tea house builds the walls it shares with them.
    add(Row { x: 550., z: -60., yaw: S, v: "2a 2b^ 2c_+ 3a 2b 2a^ 2b 2c^ 3a+ 2b_ 2c 2a^", ends: [0, 1], trade: 2, ..ROW }); add(Row { x: 630., z: -60., yaw: S, v: "2b^ 2a 3c+ 2a_ 2b", trade: 5, ..ROW }); add(Row { x: 600., z: -60., yaw: S, v: "2a 2b_+ 3a 2c 2a^ 2b", trade: 11, ..ROW });
    // the pair at the west gate is the first thing one sees: celadon with the painted lantern in its gable on the left, rose clay on the right
    add(Row { x: 490., z: -85., yaw: N, v: "2b^ 2c 2a 2b 2c_+ 3b 2a", deck: "drydeck_long", ends: [3, 0], trade: 1, ..ROW }); add(Row { x: 530., z: -85., yaw: N, v: "2b 3a+ 2c_ 2a", deck: "drydeck_long", bare: [0, 2], trade: 9, ..ROW }); add(Row { x: 570., z: -85., yaw: N, v: "2b 2a^ 3c+ 2b_ 2a 2c^ 2b 2a 2c 2b_+ 3a", deck: "drydeck_long", bare: [2, 0], ends: [0, 3], trade: 7, ..ROW });
    // Row B, under the terrace: south houses on Market Lane, north houses on the lane below the wall
    add(Row { x: 550., z: -95., yaw: S, v: "2c 2a 2b^ 2a_+ 3c 1a~ 2b 2c^ 3a+ 2b_ 2a 2c^", deck: "drydeck_long", ends: [0, 4], trade: 3, ..ROW }); add(Row { x: 620., z: -95., yaw: S, v: "2a 2c^ 2b 2a 3c+ 2b_ 2a 2c^ 2b 2a^", deck: "drydeck_long", ends: [4, 0], trade: 6, ..ROW });
    add(Row { x: 495., z: -120., yaw: N, v: "2a^ 2c 2a 2b^ 2c 3a+ 2b_ 2c 2a^ 2b 2a", walk: false, deck: "", trade: 4, ..ROW }); add(Row { x: 570., z: -120., yaw: N, v: "2c 2a^ 2b 2c_+ 3a 2b 2c^ 2a 2b 2c^", walk: false, deck: "", trade: 8, ..ROW });
    // net loft and garden on the west quay, ice hall behind the harbour street
    add(Row { x: 525., z: -10., yaw: S, v: "3c+ 2a_ 2b 2a^ 2c 2b^", trade: 6, ..ROW }); add(Row { x: 640., z: -45., yaw: E, v: "3c+ 2b_ 2a^ 1a~", walk: false, trade: 8, ..ROW });
    // up the hill: Upper Row on the terrace, Captains' Row on the one above it, so the roofs climb behind the mast
    add(Row { x: 545., z: -135., y: 12., yaw: S, v: "2b^ 2c 2a 2b 2c_+ 3a 2b^ 2a 2c 2a^", ends: [0, 4], back: true, trade: 1, ..ROW }); add(Row { x: 615., z: -135., y: 12., yaw: S, v: "2a^ 2b 3c+ 2a_ 2b 2c^ 2a 2b^ 2a", ends: [4, 0], back: true, trade: 4, ..ROW });
    for (x, v, trade) in [(530., "2a^ 2c 2b^ 2a", 3), (555., "2b_+ 3a 3c+ 2a_", 0), (580., "2c 2a_+ 3b 2a^", 6), (605., "2a 2b^ 2c 2a^", 2)] { add(Row { x, z: -165., y: 17., yaw: S, v, back: true, trade, ..ROW }) }
    // water houses. Two groups stand in the basin: boat halls at the water, the next floor level with the quay. The two houses between them stand on piles, open below: the way through to the well.
    add(Row { x: 580., z: -10., y: 0.1, yaw: W, v: "2a 3c+ 2b_", walk: false, door: [Some(1); 2], water: true, plinth: false, trade: 1, ..ROW }); add(Row { x: 580., z: -35., y: 0.1, yaw: W, v: "3c+ 2a_ 2b^", walk: false, door: [Some(1); 2], water: true, plinth: false, trade: 2, ..ROW });
    add(Row { x: 580., z: -25., yaw: W, v: "1a_+ 2b", walk: false, deck: "", bare: [3; 2], plinth: false, trade: 6, ..ROW });
    // Fishhook Lane: 7.5 m from wall to wall, x 605..612.5, covered walk on the west side only, so 5 m lie under open sky; decks at z -42.5 and -32.5 leave 2.5 m to jump
    add(Row { x: 605., z: -55., yaw: E, v: "2c^ 3a+ 2b_ 2a 2c_+ 3b^", plinth: false, rich: true, ..ROW }); add(Row { x: 612.5, z: -25., yaw: W, v: "3c+ 2a_ 2b 2c_+ 3a 2b^", walk: false, trade: 3, rich: true, ..ROW });
    // harbour street: a row looking at the water, long decks over the walk, and the mast straight ahead
    add(Row { x: 642.5, z: -10., yaw: S, v: "2b_+ 3c 2a 2d_+ 3b 2c^", deck: "drydeck_long", trade: 2, rich: true, ..ROW }); add(Row { x: 605., z: -10., yaw: S, v: "3a+ 2b_", deck: "drydeck_long", door: [None, Some(0)], plinth: false, trade: 6, rich: true, ..ROW });
    for (m, x, a) in [("roof_walk", 605., E), ("roof_walk_r", 612.5, W)] { put(p, m, x, 12., -45., a) }
    // lanterns under the walks, always half way between two posts: over a post the cross beam and the braces would run through the paper
    for z in [-52.5f32, -42.5, -37.5, -27.5] { put(p, "house_lantern", 606.25, 6.33, z, E) } for x in [635f32, 630., 620., 615., 597.5, 517.5, 507.5, 497.5] { put(p, "house_lantern", x, 6.33, -8.75, S) }
    for x in [492.5f32, 502.5, 517.5, 532.5, 542.5, 552.5, 562.5, 577.5, 592.5, 607.5, 622.5] { put(p, "house_lantern", x, 6.33, if x > 550. && x < 570. { -68.75 } else { -58.75 }, S) } for x in [502.5f32, 517.5, 532.5, 547.5, 582.5, 602.5, 617.5] { put(p, "house_lantern", x, 6.33, -86.25, N); /* the dark line ends at x 545, house 545 to 550: the only house of the street without a lantern, and what the town waits for lies on its upper floor */ if x != 547.5 { put(p, "house_lantern", x, 6.33, -93.75, S) } } p.loot.push(LootAt { p: vec2(547.5, -99.6), kind: LootKind::Chest, yaw: S, y: Some(8.) });
    for (m, x, z, a) in [("clutter/bench", 605.7, -45.2, E), ("clutter/barrel", 605.8, -39.8, 0.), ("clutter/crate_stack", 606., -30.1, E), ("bamboo_tub", 606.9, -48.8, 0.), ("pot", 605.55, -34.3, 2.), ("pot", 611.9, -49.9, 1.), ("clutter/bench", 612., -40., W), ("clutter/crate_wood", 611.8, -35., 0.2), ("bamboo_tub", 611.9, -29.9, 3.), ("clutter/barrel", 612., -45., 0.), ("clutter/bench", 632.5, -9.3, S), ("clutter/crate_stack", 627.5, -9.2, S), ("clutter/barrel", 617.4, -9.3, 0.), ("pot", 636.2, -8.2, 0.), ("bamboo_tub", 613.9, -8.2, 1.)] { put(p, m, x, if x < 607.5 || z > -20. { 4.0 } else { 3.94 }, z, a) }
    // the locker: at the mast's foot, on the open mole
    p.loot.push(LootAt { p: vec2(555.6, 1.6), kind: LootKind::Chest, yaw: E, y: Some(4.0) }); o
}
fn harbour(p: &mut Plan, solid: &[(Vec2, Vec2)]) {
    put(p, "mast", MAST.x, QUAY, MAST.z, 0.0); for m in ["fan", "fan_lines"] { put(p, m, MAST.x, MAST.y, MAST.z, 0.0) }
    // faces: water lies to the left of every run
    walls(p, "quay_wall", QUAY, (540., 0.), (475., 0.)); walls(p, "quay_wall", QUAY, (645., 0.), (580., 0.)); walls(p, "quay_wall", QUAY, (475., 0.), (475., -20.)); walls(p, "quay_wall", QUAY, (645., -20.), (645., 0.));
    walls(p, "quay_wall", QUAY, (540., -50.), (540., -5.)); walls(p, "quay_wall", QUAY, (595., -50.), (540., -50.)); walls(p, "quay_wall", QUAY, (580., 0.), (580., -10.)); walls(p, "quay_wall", QUAY, (580., -10.), (595., -10.)); walls(p, "quay_wall", QUAY, (595., -10.), (595., -50.));
    walls(p, "quay_wall", QUAY, (565., 5.), (540., 5.)); walls(p, "quay_wall", QUAY, (540., 5.), (540., 0.)); walls(p, "quay_wall", QUAY, (540., -5.), (565., -5.)); walls(p, "quay_wall", QUAY, (565., -5.), (565., 5.)); walls(p, "high_wall", 11.96, (620., -125.), (490., -125.)); walls(p, "high_wall", 11.96, (490., -125.), (490., -145.)); walls(p, "high_wall", 16.96, (610., -157.), (505., -157.)); walls(p, "high_wall", 16.96, (505., -157.), (505., -187.)); walls(p, "high_wall", 16.96, (610., -187.), (610., -157.));
    put(p, "great_stair", 560., 11.96, -125., S); put(p, "upper_stair", 560., 16.96, -157., S);
    // ways out of the water: north, west, mole
    put(p, "quay_stair", 560., QUAY, -50., S); put(p, "quay_stair", 540., QUAY, -28., E); put(p, "quay_stair", 549., QUAY, -5., N);
    // out of the water under the houses: through the well between them, north into Fishhook Lane, south to the bridge
    put(p, "quay_stair_l", 595., QUAY, -44.8, W); put(p, "quay_stair", 595., QUAY, -15.2, W);
    put(p, "bridge_leaf", 565., QUAY, 0., 0.); put(p, "bridge_leaf", 580., QUAY, 0., S);
    for (z, n) in [(-35., 2)] { for i in 0..n { for x in [582.5, 587.5] { put(p, "stilts", x, 3.9, z + 2.5 + 5. * i as f32, 0.) } } }
    // boats: at the back doors, along the quay, one coming in
    for (x, z, a, c) in [(577., -44., 0.05, 0x3F8F7Cu32), (577.2, -31., PI - 0.04, 0xE6D9BE), (577., -17., 0.03, 0x4C5F86), (543., -40., PI, 0xE6D9BE), (543.2, -14., 0.06, 0x3F8F7C), (556., -46.6, W + 0.03, 0x4C5F86), (505., 3., W, 0x3F8F7C), (601., 3., W + 0.04, 0x4C5F86), (622., 3.1, E, 0x3F8F7C), (551., 7.8, W, 0xE6D9BE), (573., 26., S + 0.35, 0x3F8F7C)] { tinted(p, "work_boat", x, 0.0, z, a, mesh::rgb(c)) }
    for i in 0..5 { let x = 542.5 + 5. * i as f32; put(p, "mole_deck", x, 4.0, 0., 0.); if i < 4 { put(p, "parapet", x, 4.0, 4.7, 0.) } }
    // slate over the whole quay; panels that would lie entirely under a house are left out
    let mut lay = |m: &str, x: f32, z: f32, hx: f32| { let c = vec2(x, z); if !solid.iter().any(|r| (c - vec2(hx, 5.)).cmpge(r.0).all() && (c + vec2(hx, 5.)).cmple(r.1).all()) { put(p, m, x, if z > -125. { 3.94 } else if z > -157. { 11.94 } else { 16.94 }, z, 0.) } };
    for j in 0..6 { let z = -5. - 10. * j as f32; if j < 2 { lay("slate_5", 477.5, z, 2.5) } for i in 0..6 { lay(if j % 3 == 0 { "slate_drain" } else { "slate_10" }, 485. + 10. * i as f32, z, 5.) } for i in 0..4 { if i == 3 && j > 1 { continue } lay(if j % 3 == 0 { "slate_drain" } else { "slate_10" }, 610. + 10. * i as f32, z, 5.) } if j == 0 || j == 5 { lay("slate_10", 585., z, 5.); lay("slate_10", 595., z, 5.); lay("slate_5", 602.5, z, 2.5) } if j == 5 { for i in 0..4 { lay("slate_drain", 545. + 10. * i as f32, z, 5.) } } }
    // Market Lane, the way up to the great stair, the terrace lanes, the rim of the upper terrace
    for i in 1..15 { lay("slate_drain", 485. + 10. * i as f32, -90., 5.) } for x in [555., 565.] { for z in [-100., -110.] { lay("slate_10", x, z, 5.) } } for i in 0..13 { for z in [-130., -150.] { if z < -140. && (i == 0 || i == 12) { continue } lay("slate_10", 495. + 10. * i as f32, z, 5.) } }
    for i in 0..9 { lay("slate_10", 515. + 10. * i as f32, -162., 5.) } lay("slate_5", 602.5, -162., 2.5); for z in [-162., -172., -182.] { for x in [507.5, 607.5] { lay("slate_5", x, z, 2.5) } }
    // courts and back lanes: the light wells between the rows, both sides of the tea house, the lane below the terrace wall, the middle of the upper lane. Slabs meet edge to edge or under a house, never on top of each other in the open.
    for (x, z) in [(555., -65.), (565., -65.), (495., -75.), (505., -75.), (515., -75.), (535., -75.), (545., -75.), (575., -75.), (585., -75.), (595., -75.), (610., -75.), (620., -75.), (555., -80.), (565., -80.), (600., -20.), (550., -140.), (560., -140.), (555., -120.), (565., -120.)] { lay("slate_10", x, z, 5.) }
    for (x, z) in [(602.5, -65.), (522.5, -75.), (527.5, -70.), (527.5, -80.), (602.5, -75.), (567.5, -140.), (622.5, -100.)] { lay("slate_5", x, z, 2.5) }
    for z in [-110., -120.] { for x in [500f32, 510., 520., 530., 540., 575., 585., 595., 605., 615.] { lay("slate_10", x, z, 5.) } for x in [492.5f32, 547.5, 622.5] { lay("slate_5", x, z, 2.5) } }
    // where the paving runs out into earth: whole slabs on the town side, single ones beyond
    for (x, z, a) in [(477.5, -22.5, S), (477.5, -27.5, S), (477.5, -37.5, S), (477.5, -47.5, S), (477.5, -57.5, S), (637.5, -22.5, 0.), (637.5, -32.5, 0.), (642.5, -27.5, 0.), (637.5, -42.5, 0.), (637.5, -52.5, 0.), (497.5, -147.5, S), (497.5, -152.5, S), (612.5, -147.5, 0.), (612.5, -152.5, 0.)] { put(p, "slate_broken", x, if z < -125. { 11.94 } else { 3.94 }, z, a) }
    // both gates: whole slabs through the gate, a worn edge where they meet the road
    for (x, z) in [(487.5, -90.), (482.5, -90.), (632.5, -90.), (637.5, -90.)] { put(p, "slate_5", x, 3.94, z, 0.) } for (x, z, a) in [(477.5, -87.5, S), (477.5, -92.5, S), (642.5, -87.5, 0.), (642.5, -92.5, 0.)] { put(p, "slate_worn", x, 3.94, z, a) }
    edge(p); market(p);
    // goods: what the boats brought and what goes out again
    for (x, z, a) in [(501., -1.7, 0.), (509., -1.7, 0.), (518., -1.7, 0.), (526., -1.7, 0.), (597., -1.7, 0.), (605., -1.7, 0.), (618., -1.7, 0.), (626., -1.7, 0.), (538.3, -17., W), (538.3, -43., W), (553., -51.7, S), (547., 3.2, 0.)] { put(p, "bollard", x, 3.95, z, a) }
    put(p, "boat_frame", 522.5, 3.94, -42.2, W + 0.08); /* the twelfth boat, for the twelfth ring */ for (x, z, a) in [(503.5, -4.2, 0.1), (505.4, -4.6, 1.4), (520.5, -4., -0.2), (599.5, -4.4, 0.15), (621.4, -2.6, 0.), (623.6, -2.3, 1.7), (536., -20.3, W), (536.2, -39.6, 1.8), (557.5, -53.6, 0.), (551.4, -3.3, 0.1), (533.6, -25.2, 0.3)] { put(p, "fish_boxes", x, 3.94, z, a) }
    for (x, z, a) in [(480., -14., 0.1), (484.5, -14.3, -0.05), (489., -13.9, 0.), (533.5, -5.5, W), (629.5, -3.2, 0.1), (608.7, -3.4, -0.1), (643.8, -30., E), (643.8, -35., E), (548., -55.8, 0.), (571.5, -55.8, 0.)] { put(p, "drying_trays", x, 3.94, z, a) }
    for (m, x, z, a) in [("clutter/crate_wood", 498., -3.8, 0.2), ("clutter/crate_stack", 511.5, -5.2, 0.1), ("clutter/barrel", 513.6, -4.7, 0.), ("clutter/barrel", 514.4, -5.4, 1.), ("clutter/crate_stack", 614.5, -3.4, -0.1), ("clutter/barrel", 612.6, -3.2, 0.), ("clutter/wheelbarrow", 530., -8.5, 0.7), ("clutter/crate_wood", 532.6, -3.4, 0.3), ("clutter/bench", 536.8, -10.8, W), ("clutter/bench", 565.5, -52.6, S)] { put(p, m, x, 3.94, z, a) }
    // the quay at work: lanterns between the berths, nets drying, sails over the stalls
    for (x, z, a) in [(480., -1.2, S), (495., -1.2, S), (513.5, -1.2, S), (531., -1.2, S), (591.5, -1.2, S), (611.5, -1.2, S), (632., -1.2, S), (538.8, -9., E), (538.8, -21., E), (538.8, -38., E), (546., -51.2, S), (573., -51.2, S)] { put(p, "lantern_stand", x, 3.96, z, a) }
    for (x, z, a) in [(480.5, -8., 0.08), (487., -8.6, -0.05)] { put(p, "net_rack", x, 3.9, z, a) }
    for (x, z, a, c) in [(534., -14., W, 0xC4593Au32), (534., -26., W, 0x5E77A0), (534., -33., W, 0xB9CDBF), (534., -44.5, W, 0xE3A44C)] { tinted(p, "sail_awning", x, 3.9, z, a, mesh::rgb(c)) }
    for (x, z, a, c) in [(504.2, 3., W, 0xC4593Au32), (601.8, 3., W, 0x5E77A0), (543.2, -13.2, 0.06, 0xE3A44C)] { tinted(p, "drying_sail", x, 0.1, z, a, mesh::rgb(c)) }
    for (x, z, a) in [(486., 0., 0.), (514., 0., 0.), (527., 0., 0.), (587., 0., 0.), (612., 0., 0.), (635., 0., 0.), (540., -34., E), (540., -47., E), (566., -50., S), (574., -50., S), (543., 5., S)] { put(p, "creeper", x, 3.98, z, if a == 0. { S } else { a }) }
    // green along the walks
    for (i, (x, z)) in [(538., -6.), (538., -30.), (538., -48.), (544., -52.8), (549., -52.8), (571., -52.8), (577., -52.8), (497., -3.), (529., -3.), (586., -3.), (598., -3.), (638.5, -2.6), (478., -3.)].into_iter().enumerate() { let m = if i % 2 == 0 { "bamboo_tub" } else { "pot" }; put(p, m, x, 3.9, z, i as f32 * 2.3); if let Some(q) = p.props.last_mut() { q.scale = [1.0, 0.94, 0.88, 1.04][i / 2 % 4] } }
    put(p, "screen_wall", 545., 3.9, -90., E); put(p, "screen_wall", 575., 3.9, -90., E);
}
/// The square at the foot of the great stair, x 550..570: the town's market, where people meet. Seven stands in two rows, a cook with a table under a sail against the tea house, benches round the maple.
/// Free lines: the lane (z -92.5..-87.5) and from it to the stair (x 558..562); 2 m between any two things, cover within 12 m of every way in.
fn market(p: &mut Plan) {
    for (m, x, z, a) in [("shop_fish", 553.9, -101.95, S), ("shop_cloth", 553.9, -102.75, 0.), 
        ("stall_food", 552.9, -80.68, 0.), ("clutter/picnic_table", 552.9, -84.1, 0.),
        ("clutter/bench", 565.8, -104.25, 0.), ("clutter/bench", 565.8, -101.75, S), ("clutter/bench", 567.05, -103., E), ("clutter/bench", 564.55, -103., W),
        ("clutter/hand_cart", 560.6, -84.9, 1.2), ("wall_baskets", 563.9, -84.6, 0.4), /* cover for whoever comes along the lane from the east */ ("clutter/hand_cart", 551.7, -94.2, -0.4), ("clutter/wheelbarrow_loaded", 556.9, -104.6, 0.5), ("lantern_stand", 557., -95.6, 0.), ("lantern_stand", 563., -95.6, 0.)] { put(p, m, x, 3.94, z, a) }
    tinted(p, "sail_awning", 552.9, 3.9, -84.1, 0., mesh::rgb(0xE3A44C));
    for (m, x, z, a, c) in [("booth_fruit", 553.6, -97.6, E, 0xC4593Au32), ("booth_lamps", 553.4, -107., E, 0x3F8F7C), ("booth_lamps", 566.4, -97.6, W, 0xE3A44C), ("booth_fruit", 566.6, -108., W, 0x5E77A0)] { tinted(p, m, x, 3.94, z, a, mesh::rgb(c)) }
    for (x, z, a) in [(553.6, -99.02, 0.), (566.4, -96.18, S), (553.4, -105.58, S)] { put(p, "wall_baskets", x, 3.94, z, a) } // stacked against the end of a counter
    p.props.push(Prop { mesh: "nature/maple_b".into(), p: vec2(565.8, -103.), y: Y::Abs(3.86), yaw: 0.6, scale: 0.8, tint: WHITE, r: 0.01 });
}
/// The town's rim: gates over both ends of Market Lane, walled gardens and yards, trees; and what lies about on the quay, so that nobody crosses it without cover. The line from (640, -7) to the mast stays open.
fn edge(p: &mut Plan) {
    put(p, "street_gate", 486.5, 3.94, -90., W); put(p, "street_gate", 634., 3.94, -90., E);
    for (x, z, a) in [(477.5, -79.5, W), (477.5, -74.5, W), (477.5, -64.5, W), (480., -82., 0.), (485., -82., 0.), (480., -62., 0.), (485., -62., 0.), (478.5, -101., W), (478.5, -106., W), (478.5, -116., W), (481., -98.5, 0.), (486., -98.5, 0.), (642.5, -80., W), (642.5, -75., W), (642.5, -65., W), (640., -82.5, 0.), (635., -82.5, 0.), (640., -62.5, 0.), (641., -101., W), (641., -106., W), (638.5, -98.5, 0.), (628.5, -98.5, 0.), (641., -116., W)] { put(p, "yard_wall", x, 3.86, z, a) }
    for (x, z, a) in [(481., -78.5, 0.), (481., -75.8, 0.), (485.5, -78.5, 0.), (485.5, -75.8, 0.), (638., -78.5, 0.), (638., -75.6, 0.), (633.4, -70., W), (629.6, -78.5, W), (629.6, -73., W), (489., -71., W), (489., -101.2, W)] { put(p, "garden_bed", x, 3.86, z, a) }
    for (m, x, z, a) in [("nature/maple_b", 527.5, -79.5, 0.6), ("nature/oak_b", 482.5, -67.5, 1.), ("nature/maple_b", 483.5, -106., 2.), ("nature/oak_c", 482., -114., 4.), ("nature/birch_a", 488., -112.5, 0.), ("nature/oak_c", 638., -68., 2.), ("nature/maple_b", 634.5, -105., 3.), ("nature/oak_b", 636., -113.5, 5.), ("nature/birch_a", 628., -103., 1.), ("nature/maple_b", 642., -48., 4.), ("nature/birch_a", 478., -52.5, 2.)] { put(p, m, x, 3.86, z, a) }
    for (m, x, z, a) in [("nature/maple_b", 602.5, -65.5, 2.5), ("clutter/bench", 602.5, -61.2, S), ("garden_bed", 602.5, -68.6, 0.), ("clutter/bench", 527.5, -84., S), ("clutter/bench", 489.2, -78.4, W), ("clutter/barrel", 489.2, -76.2, 0.), ("drying_trays", 488.8, -97.8, W), ("net_rack", 632.2, -66.3, W), ("clutter/wheelbarrow", 484., -72.5, 0.8), ("drying_trays", 608.9, -37.5, W), ("clutter/wheelbarrow", 609.6, -46.4, 0.5), /* halfway down the shop street, where the eye looks for something */ ("clutter/wheelbarrow", 636.5, -72., 2.2), ("clutter/crate_stack", 625.68, -77., F), ("hull_upturned", 480.5, -34., W), ("net_rack", 480., -44., W), ("bale_stack", 640.8, -53.5, 0.1), ("sail_awning", 482., -55.5, W), ("clutter/crate_stack", 481.6, -56.5, 0.1)] { put(p, m, x, 3.88, z, a) }
    for (m, x, z, a) in [("hand_crane", 516.3, -1.9, S), ("hand_crane", 609., -1.9, S), ("hull_upturned", 507.5, -7.6, 0.12), ("hull_upturned", 592., -6., -0.15), ("hull_upturned", 485., -4.4, 0.1), ("bale_stack", 493., -5.6, 0.2), ("bale_stack", 523.8, -6.6, -0.1), ("bale_stack", 526.6, -7.2, 0.3), ("bale_stack", 634.6, -2.6, 0.08), ("bale_stack", 602.4, -2.1, 0.), ("clutter/crate_stack", 623.2, -1.9, 0.1), ("bale_stack", 535.6, -49., W), ("hull_upturned", 530.5, -39.5, W), ("clutter/crate_stack", 526.5, -29., 0.2), ("bale_stack", 517., -32., 0.4), ("net_rack", 508., -36., 0.2), ("clutter/crate_stack", 496., -31., 0.), ("bale_stack", 489.5, -42., W), ("clutter/crate_stack", 502., -48., 0.3), ("fish_boxes", 518.5, -46.5, 0.4), ("net_rack", 524., -50.5, 0.)] { put(p, m, x, 3.94, z, a) }
}
const PI: f32 = std::f32::consts::PI;

/// Harvest, surface and solidity of this region's own meshes (`lantern/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    let i = |harvest, surface, solid| Some(Info { harvest, surface, solid }); let hv = |res, hp, yield_| Some(Harvest { res, hp, yield_ });
    match name { "mast" | "bridge_leaf" | "stilts" | "street_gate" | "hand_crane" => i(None, Surface::Wood, true), "fan" => i(None, Surface::Wood, false), "quay_wall" | "quay_fender" | "high_wall" | "quay_stair" | "mole_deck" | "quay_stair_l" | "great_stair" | "upper_stair" | "slate_10" | "slate_5" | "slate_drain" | "bollard" =>  i(None, Surface::Rock, true), "screen_wall" | "parapet" | "yard_wall" => i(hv(Resource::Brick, 260., 34), Surface::Concrete, true),
        "house_lantern" | "lantern_stand" | "net_rack" | "booth_fruit" | "booth_lamps" | "sail_awning" | "fish_boxes" | "drying_trays" => i(hv(Resource::Wood, 20., 3), Surface::Fabric, false), "work_boat" => i(hv(Resource::Wood, 260., 40), Surface::Wood, true), "creeper" => i(None, Surface::Foliage, false), "slate_broken" | "slate_worn" => i(None, Surface::Rock, false), "drying_sail" => i(hv(Resource::Wood, 80., 10), Surface::Fabric, true), "stall_tin" | "stall_greens" | "stall_tea" | "stall_food" | "stall_food_b" | "stall_wood" | "stall_nets" | "stall_herbs" | "stall_boats" | "shop_cloth" | "shop_fish" | "shop_pots" | "shop_panel" | "bunk" | "oil_bench" | "mend_rack" => i(hv(Resource::Wood, 90., 14), Surface::Wood, true), "cold_stove" => i(hv(Resource::Metal, 120., 16), Surface::Metal, true), "bamboo_tub" | "pot" => i(hv(Resource::Wood, 60., 8), Surface::Foliage, true), "wall_pipe" => i(None, Surface::Metal, false), "wall_leanto" => i(hv(Resource::Wood, 160., 20), Surface::Wood, true), "wall_baskets" => i(hv(Resource::Wood, 40., 6), Surface::Wood, true), "wall_firewood" => i(hv(Resource::Wood, 120., 24), Surface::Wood, true),
        "wall_wash" | "wall_wash_long" | "wall_nets" => i(hv(Resource::Wood, 20., 3), Surface::Fabric, false), "wall_win" | "wall_win_shut" => i(hv(Resource::Wood, 40., 4), Surface::Wood, false), "wall_sign_boat" | "wall_sign_teapot" | "wall_sign_lantern" | "wall_sign_fish" => i(None, Surface::Concrete, false), "tea_row" => i(hv(Resource::Wood, 100., 10), Surface::Foliage, true), "bamboo_grove" => i(hv(Resource::Wood, 220., 30), Surface::Wood, true), "boat_frame" => i(hv(Resource::Wood, 320., 45), Surface::Wood, true), _ => None }
}

// MOVERS (all of them make sense standing still)
//   bridge   lantern/bridge_leaf x 2; hinges (565, 3.96, 0) and (580, 3.96, 0), axis z; states down (as placed), up (80 deg); 6 s; trigger: use at either frame, never by itself; people: waits while anybody stands on a leaf; bell and shaking ropes 1.5 s before.
//   lantern  a travelling lantern on the running rope above each of lines 1..11, from the wheel (560, 36, -0.85) to the house end in `LINES` of region_lantern.rs; 12 m/s; trigger: use at the belaying rail; hangs still at the wheel otherwise. Line 12 has no running rope.
// BOTS start at (480, -90) bay road, (640, -90) lantern lane, (560, -160) terrace; should reach the mast (557, 3), the tea house (560, -60), the basin floor (560, -30) and, wading, (587, -30) under the water houses, and get out by each of the five stairs: north, west, mole, and the two in the well at x 595.

// FROM REAL LIFE: everything here that has a model in the world, what it is, what it was for. Written from general knowledge, no source looked up; nobody who knows such towns has checked it yet.
// Towns of this kind stood along the coasts of southern China and south-east Asia. No street, building or landmark is copied. No lettering, no religious object, no festival dress anywhere.
// BUILDINGS (all built from Architecture's shophouse parts)
//   shophouse row        narrow houses wall to wall, trade below, family above. Rows A and B. Fishhook Lane x 605..612.5, harbour street z -10, Rows A and B. Southern China, Malaysia, Singapore, Vietnam.
//   covered walk         the ground floor stands back and the storey above shelters whoever walks past, from sun and rain. A gallery runs on top of it.
//   shutters, lattice    louvred leaves folded beside the shop opening, a lattice above it: air without sun.
//   skirt roof           small tiled roof between two floors, keeps rain off the wall below.
//   clay roofs, ridge    weathered clay tiles, plain plastered ridge, no figures on it. Only the tea house has glazed tiles and eaves that lift at the ends. TO CHECK: green glaze once marked rank or temples in some places
//   party walls          the wall between two houses rises above the tiles and stops fire. Its iron wall anchors, which hold the floor beams, are plain round plates.
//   end walls            rain pipe and barrel, a blind window, and the outline a pulled-down neighbour left in the plaster.
//   drying deck          timber platform over the roof edge for laundry and food. Real ones stand on the roof; that they reach over the street towards each other is ours, for the jump.
//   roof terrace         flat roof used as a yard.
//   lamplighters' floor  top of the tea house: desks at the windows towards the mast, a rack with one peg for each line. Invented for this town, no custom of any people.
// TRADES (told by goods only, no signs): tinsmith, net mender, tea seller, kitchen, eating room, greengrocer, carpenter, apothecary (cabinets with drawers; nothing shown as medicine), boat goods.
//   street gate          roofed timber gate over a street or yard entrance, closed at night against thieves; found in farm villages and market towns of many countries. No writing, one plain clay roof. TO CHECK: that it does not read as a memorial or temple arch
//   scaffold             cane poles tied with rope, in use on building sites in southern China to this day.
//   garden walls, beds, upturned boats, hand crane, bales: ordinary yards and quays, found the world over.
//   light well           open strip between front and back houses, for air, light and rain water. Here the 5 m gap in Row A.
//   tea house            several floors of tables above a landing place; people met, ate and did business. x 550..570, z -80..-70.
//   water houses         dwellings over a tidal basin: boat halls with steps into the water, two houses on timber piles. x 580..590.
//   net loft             long dry upper floor for mending and storing nets. West block, x 495..525, z -20..-10.
//   ice hall             thick-walled store for ice to pack fish in. x 625..640, z -45..-25.
//   terraced hillside    dry level ground won with stone walls and joined by broad stairs. z -125 and -157.
// STRUCTURES
//   quay wall, stairs into the water, mole, mooring rings, fender posts, slate paving with drains: ordinary harbour masonry, found the world over.
//   screen_wall          free-standing wall just inside an entrance: stops wind and curious eyes. Chinese. Also held to keep bad luck out: we show no emblem on it and make no use of that meaning. TO CHECK
//   tiled wall cap       glazed tiles keep rain out of a wall. parapet, screen_wall, mast cap. Chinese and Vietnamese; the green is our island's roof colour. TO CHECK: green glaze once marked rank or temples in some places
//   bridge_leaf          bascule bridge, two leaves balanced by weights, opened for boats. European harbours, mostly Dutch: the one building part from another tradition. TO CHECK: does it sit well here
//   mast, belaying rail  lower mast, topmast, caps, platform and pins as on a sailing ship, for hoisting. Standing on a mole with twelve lines to the houses: our own invention, not a custom of any people.
// OBJECTS
//   lanterns             bamboo ribs under oiled paper, for light outdoors. China, Vietnam, Korea, Japan. The net-float shape, persimmon colour and blank tags are ours; plain, no writing. TO CHECK: no accidental likeness to a festival or funeral lantern
//   work_boat            flat-bottomed harbour boat with a hooped mat shelter, driven by one long scull over the stern: ferrying, fishing, living aboard. Of the sampan family, southern China and Vietnam.
//   drying_sail          a lug sail hoisted to dry, so that it does not rot. Cut plainly, without the battens of a junk's sail.
//   net_rack, fish_boxes, bollard with coiled rope, barrels, crates, wheelbarrow: working gear of any fishing harbour.
//   sail_awning          old sailcloth on bamboo poles, shade for a stall.
//   drying_trays         split-cane trays, here with persimmons laid out to dry for the winter. China, Korea, Japan.
//   bamboo_tub: glazed garden pot with tall bamboo, for the open quay. pot: the same pot with earth only, `plants` sets a small orange tree or canna into it.
//   house tallies        painted tags at the rail, one colour per house. Ours; made plain on purpose so that they cannot be taken for writing.
