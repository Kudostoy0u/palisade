//! Clutter, vehicles, furniture and landmarks. Everything is original, authored in code, metres, front = -Z.
//!
//! Paint flagged with bit0 is near-white and takes `WorldObject.tint`; [`tints`] lists palettes that suit each prop.
//! Placement contract (all origins at ground centre, y = 0 unless noted):
//! * long things run along X like kit walls: fence_*, hedge, wall_stone, barrier_road, bench, sofa, counter, shelf_store, market_stall, billboard.
//! * cover for open fields (bale_stack, stone_heap, farm_trailer...): sizes and places in clutter_cover.rs.
//! * vehicles, boats, containers, beds, slide and bridge_segment run along Z (nose / entry toward -Z).
//! * wall furniture (cabinet, bookshelf, fridge, stove, counter, tv_stand, sink, toilet...) has its back at +Z, doors toward -Z, origin at footprint centre.
//! * dock, bridge_segment: walkable top is exactly y = 0; structure hangs below. dock_post: y = 0 at deck level, pile below.
use pal_core::*;
use rayon::prelude::*;
#[path = "clutter_util.rs"]
pub mod util;
#[path = "clutter_block.rs"]
mod block;
#[path = "clutter_vehicles.rs"]
mod vehicles;
#[path = "clutter_landmarks.rs"]
mod landmarks;
#[path = "clutter_site.rs"]
mod site;
#[path = "clutter_home.rs"]
mod home;
pub(crate) use home::tub;
#[path = "clutter_street.rs"]
mod street;
pub(crate) use street::{field_courses, field_stone, FIELD_CORE};
#[path = "clutter_yard.rs"]
mod yard;
pub(crate) use yard::pallet;
#[path = "clutter_wayside.rs"]
mod wayside;
#[path = "clutter_cover.rs"]
mod cover;
#[path = "clutter_stops.rs"]
mod stops;
#[path = "clutter_shore.rs"]
mod shore;
#[path = "clutter_beach.rs"]
mod beach;
#[path = "clutter_wall.rs"]
pub mod wall;
#[path = "clutter_ground.rs"]
mod ground;
use util::*;

/// Every name promised in docs/DESIGN.md.
pub const NAMES: &[&str] = &["camp_radio", "night_radio", "sand_fort", "raft_slide", "drift_line", "food_truck_cakes", "food_truck_lemonade", "food_truck_soup", "food_truck_corn", "food_truck_pies", "food_truck_fish", "road_roller", "guard_hut", "boom_up", "survey_level", "survey_staff", "lamp_string", "swim_board", "footprints", "keel_mark", "sandal", "kite", "dance_floor", "lane_rope", "pontoon", "swim_ring", "award_peg", "oar_goal", "bath_hut", "buoy",
    "bottle", "tin", "beach_ball", "football", "bucket", "spade", "sand_castle", "sand_heap", "parasol", "towel", "windbreak", "lookout_chair", "ice_cart", "beach_net",
    "fence_wood", "fence_picket", "fence_chain", "hedge", "wall_stone", "wall_stone.b", "wall_stone.c", "car_sedan", "car_sedan.b", "car_sedan.c", "car_sedan.d", "car_sedan.e", "car_pickup", "car_pickup.b", "car_pickup.c", "van", "tractor", "boat_small", "bench", "lamp_post", "power_pole", "mailbox", "dumpster", "trash_can",
    "shipping_container.b", "shipping_container.c", "shipping_container.d", "shipping_container.e", "shipping_container.f", "shipping_container.g", "shipping_container.h", "container_open.b", "container_open.c", // the same boxes with other numbers
    "crate_wood", "crate_stack", "crate_stack.b", "crate_stack.c", "pallet", "barrel", "hay_bale", "hay_round", "water_tower", "silo", "windpump", "billboard", "gas_pump", "gas_canopy", "shipping_container", "container_open", "dock", "dock_inner", "dock_side", "dock_end", "dock_post", "lighthouse",
    "radio_mast", "crane", "greenhouse", "sofa", "armchair", "bed", "table", "chair", "fridge", "stove", "counter", "cabinet", "bookshelf", "tv_stand", "toilet", "sink", "bathtub", "floor_lamp", "rug", "desk", "shelf_store",
    "picnic_table", "slide", "swing_set", "basketball_hoop", "tent", "campfire", "traffic_cone", "barrier_road", "bridge_segment", "market_stall", "fountain", "statue_surveyor", "clock_tower", "planter", "sign_road", "antenna_dish", "solar_panel", "wheelbarrow", "wheelbarrow_loaded", "wheelbarrow_tipped",
    "wheelbarrow_leaning", "bicycle", "bicycle_lying", "scarecrow", "scarecrow_felt", "hand_cart", "well", "stile", "mark_lane", "mark_lane_end", "mark_hatch", "mark_arrow", "mark_puddle", "mark_oil", "drain_cover", "rope_coil_heavy", "hand_trolley", "asphalt_slab_a", "asphalt_slab_b", "asphalt_slab_c", "milestone", "trough", "milk_churns", "beehive", "beehive_skep", "log_pile", "washing_line", "field_gate", "field_gate_open", "field_gate_wide", "field_gate_wide_open", "finger_post", "gas_canopy_roof", "gas_canopy_frame",
    "bale_stack", "bale_rounds", "farm_trailer", "stone_heap", "root_clamp", "log_stack", "sandbags"];

/// One prop. `r` = overall radius (drives LOD distances, part culling and AO reach), `tess` = longest edge at LOD0,
/// `ground` = stands on terrain (contact AO + grime), `far` = landmark, visible to the horizon.
pub struct Prop { pub name: &'static str, pub f: fn(&mut K), pub r: f32, pub tess: f32, pub ground: bool, pub far: bool }
pub const fn p(name: &'static str, f: fn(&mut K), r: f32) -> Prop { Prop { name, f, r, tess: r * 0.4, ground: true, far: false } }
pub const fn px(name: &'static str, f: fn(&mut K), r: f32, tess: f32, ground: bool, far: bool) -> Prop { Prop { name, f, r, tess, ground, far } }

/// Finished props first; anything still missing falls back to a correctly sized block-out.
pub fn all() -> Vec<&'static Prop> {
    let mut v: Vec<&'static Prop> = [vehicles::PROPS, landmarks::PROPS, site::PROPS, home::PROPS, street::PROPS, yard::PROPS, wall::PROPS, wayside::PROPS, ground::PROPS, beach::PROPS, stops::PROPS, shore::PROPS, cover::PROPS].into_iter().flatten().collect();
    for b in block::PROPS { if !v.iter().any(|q| q.name == b.name) { v.push(b) } } v
}
/// Names that are still block-outs.
pub fn unfinished() -> Vec<&'static str> { all().into_iter().filter(|q| block::PROPS.iter().any(|b| std::ptr::eq(*q, b))).map(|q| q.name).collect() }
/// Tints (WorldObject.tint) that suit a prop with bit0 paint. Empty = fixed colours, leave the tint white.
pub fn tints(name: &str) -> &'static [[u8; 4]] {
    let name = name.split('.').next().unwrap_or(name); // `.b`, `.c`... are the same thing in another dress
    const CAR: &[[u8; 4]] = &[[43, 154, 152, 255], [217, 153, 58, 255], [127, 163, 189, 255], [233, 221, 195, 255], [184, 103, 79, 255], [124, 74, 107, 255], [169, 205, 176, 255], [238, 99, 69, 255]];
    const BOX: &[[u8; 4]] = &[[43, 154, 152, 255], [216, 160, 56, 255], [124, 74, 107, 255], [233, 221, 195, 255], [232, 89, 60, 255]];
    const CLOTH: &[[u8; 4]] = &[[43, 154, 152, 255], [224, 168, 58, 255], [168, 68, 58, 255], [127, 163, 189, 255], [239, 176, 140, 255], [92, 90, 120, 255]];
    const MARK: &[[u8; 4]] = &[[255, 255, 255, 255], [238, 178, 62, 255], [232, 104, 72, 255]];
    match name { "food_truck_cakes" | "food_truck_lemonade" | "food_truck_soup" | "food_truck_corn" | "food_truck_pies" | "food_truck_fish" => CAR, "kite" | "sandal" | "swim_ring" | "award_peg" | "bath_hut" => CLOTH,
        "mark_lane" | "mark_lane_end" | "mark_hatch" | "mark_arrow" => MARK, "car_sedan" | "car_pickup" | "van" => CAR, "shipping_container" | "container_open" | "boat_small" => BOX, "parasol" | "towel" | "windbreak" | "lookout_chair" | "ice_cart" | "beach_ball" | "bucket" | "spade" | "tent" | "market_stall" | "sofa" | "armchair" | "bed" | "rug" => CLOTH, "wheelbarrow" | "wheelbarrow_loaded" | "wheelbarrow_tipped" | "wheelbarrow_leaning" | "bicycle" | "bicycle_lying" | "hand_cart" | "scarecrow" | "scarecrow_felt" | "beehive" | "washing_line" | "farm_trailer" => &[[43, 154, 152, 255], [168, 68, 58, 255], [217, 153, 58, 255], [233, 221, 195, 255], [91, 127, 166, 255]], _ => &[] }
}
pub fn build(q: &Prop) -> (Vec<(MeshData, f32)>, Vec<Shape>) {
    let mut shapes = vec![]; let mut l: Vec<(MeshData, f32)> = vec![];
    let d = [if q.far { q.r * 8.0 } else { (q.r * 14.0).max(12.0) }, (q.r * 40.0).max(35.0), if q.far { 5000.0 } else { (q.r * 160.0).clamp(60.0, 1600.0) }];
    for lod in 0..3u8 { let mut k = K::new(lod, q.r); k.tl = q.tess; (q.f)(&mut k); if lod == 0 { shapes = std::mem::take(&mut k.shapes) } if k.m.idx.is_empty() { continue }
        let m = finish(k.m, lod, q.r, f32::MAX, q.ground); if l.last().is_some_and(|e| m.tris() * 10 > e.0.tris() * 8) { continue } l.push((m, d[lod as usize])) }
    if let Some(e) = l.last_mut() { e.1 = d[2] } // whichever level is coarsest carries the cull distance
    (l, shapes)
}
pub fn register(reg: &mut MeshRegistry) {
    let ps = all(); let built: Vec<_> = ps.par_iter().map(|q| build(q)).collect();
    for (q, (l, s)) in ps.iter().zip(built) { reg.add_lods(&format!("clutter/{}", q.name), l, s); }
    crate::region_city_far::improve_group(reg, "clutter"); // the city's vans, cars and stalls
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_design_name_registers() { let mut r = MeshRegistry::new(); register(&mut r); for n in NAMES { let id = r.get(&format!("clutter/{n}")).unwrap_or_else(|| panic!("missing {n}")); let a = r.asset(id); assert!(a.lods[0].tris() > 0 && a.lod_dist.windows(2).all(|w| w[0] < w[1]), "{n}"); assert!(!a.shapes.is_empty() || n.starts_with("mark_") || matches!(*n, "rug" | "gas_canopy_roof" | "gas_canopy_frame" | "drain_cover" | "asphalt_slab_c" | "towel" | "sand_heap" | "footprints" | "keel_mark" | "sandal" | "kite" | "lane_rope" | "swim_ring" | "award_peg" | "drift_line"), "{n} has no collider");
        for v in &a.lods[0].verts { assert!(v.p().is_finite(), "{n} has a bad vertex") } } assert_eq!(r.meshes.len(), NAMES.len() + wall::PROPS.len()); }
}
