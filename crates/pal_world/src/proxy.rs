//! Stand-in meshes with on-spec dimensions and colliders, for developing and testing the world before (or without) the real props.
//! Only used by examples and tests; the game passes the real registry.
use pal_core::mesh::*;
use pal_core::*;

const STYLES: [(&str, u32); 6] = [("suburb", 0xEFE3C8), ("brick", 0xB8674F), ("barn", 0xA8443A), ("modern", 0xF1ECE0), ("industrial", 0x4C9C9B), ("cabin", 0xB07A45)];
/// (name, width x, height y, depth z, colour) with the origin at the base centre.
#[rustfmt::skip]
const BOXES: &[(&str, f32, f32, f32, u32)] = &[
    ("clutter/fence_wood", 5.00, 1.80, 0.22, 0xA67F54), ("clutter/fence_picket", 2.50, 1.57, 0.18, 0xF4EBD3), ("clutter/fence_chain", 5.01, 2.74, 0.13, 0x8D9BA3), ("clutter/hedge", 5.59, 1.97, 1.36, 0x3F7340), ("clutter/wall_stone", 5.00, 1.78, 0.61, 0x8E8791),
    ("clutter/bale_stack", 3.76, 1.90, 1.74, 0xE3BE64), ("clutter/bale_rounds", 2.92, 2.70, 1.60, 0xE3BE64), ("clutter/farm_trailer", 2.45, 1.73, 4.88, 0xF4EBD3), ("clutter/stone_heap", 3.74, 1.45, 3.07, 0x8E8791), ("clutter/root_clamp", 4.40, 1.45, 2.46, 0x9E8A70), ("clutter/log_stack", 3.69, 1.45, 2.81, 0xA67F54), ("clutter/sandbags", 3.07, 1.32, 0.86, 0xCDBB95),
    ("clutter/car_sedan", 1.9, 1.5, 4.6, 0xffffff), ("clutter/car_pickup", 2.0, 1.9, 5.3, 0xffffff), ("clutter/van", 2.1, 2.3, 5.2, 0xffffff), ("clutter/tractor", 2.2, 2.7, 3.8, 0xD9993A), ("clutter/boat_small", 2.0, 1.1, 5.0, 0xE9DDC3), ("clutter/bench", 1.8, 0.9, 0.6, 0xA67F54), ("clutter/lamp_post", 0.74, 5.08, 0.60, 0x26345A), ("clutter/power_pole", 2.40, 9.80, 0.92, 0x6E5242),
    ("clutter/mailbox", 0.56, 1.36, 0.55, 0xEE6345), ("clutter/dumpster", 2.0, 1.4, 1.3, 0x2B9A98), ("clutter/trash_can", 0.6, 1.0, 0.6, 0x5D6877), ("clutter/crate_wood", 1.1, 1.1, 1.1, 0xA67F54), ("clutter/crate_stack", 2.1, 2.0, 1.1, 0xA67F54), ("clutter/pallet", 1.2, 0.16, 1.0, 0xC9A67A), ("clutter/barrel", 0.62, 0.92, 0.62, 0xEE6345), ("clutter/hay_bale", 1.43, 0.75, 0.83, 0xE3BE63), ("clutter/hay_round", 1.53, 1.49, 1.53, 0xE3BE63),
    ("clutter/water_tower", 10.10, 16.72, 9.93, 0xB9C4C6), ("clutter/silo", 7.65, 14.90, 6.85, 0xB9C4C6), ("clutter/windpump", 5.32, 11.35, 4.59, 0xB9C4C6), ("clutter/billboard", 7.76, 7.48, 3.49, 0xE9DDC3), ("clutter/gas_pump", 1.40, 2.20, 1.00, 0xEE6345), ("clutter/gas_canopy", 10.06, 6.22, 7.06, 0xE9DDC3), ("clutter/shipping_container", 2.44, 2.6, 6.1, 0xffffff), ("clutter/container_open", 3.53, 2.61, 6.08, 0xffffff),
    ("clutter/dock_post", 0.35, 3.5, 0.35, 0x6E5242), ("clutter/lighthouse", 11.61, 28.70, 9.31, 0xF4EBD3), ("clutter/radio_mast", 13.20, 35.40, 14.13, 0xEE6345), ("clutter/crane", 11.06, 26.85, 30.00, 0xE8593C), ("clutter/greenhouse", 5.30, 4.38, 7.35, 0xB9E4E6), ("clutter/sofa", 2.1, 0.9, 0.95, 0x2B9A98), ("clutter/armchair", 1.0, 0.95, 0.95, 0xD9993A), ("clutter/bed", 1.77, 1.21, 2.13, 0x7FA3BD), ("clutter/table", 1.69, 0.95, 1.01, 0xA67F54), ("clutter/chair", 0.5, 0.95, 0.5, 0xA67F54), ("clutter/fridge", 0.8, 1.9, 0.75, 0xE9DDC3), ("clutter/stove", 0.79, 1.15, 0.72, 0xE9DDC3), ("clutter/counter", 1.62, 1.19, 0.66, 0xE9DDC3), ("clutter/cabinet", 1.0, 1.9, 0.5, 0xA67F54), ("clutter/bookshelf", 1.2, 2.0, 0.4, 0x6E5242), ("clutter/tv_stand", 1.60, 1.58, 0.46, 0x26345A), ("clutter/toilet", 0.49, 1.01, 0.75, 0xF4EEDF), ("clutter/sink", 0.7, 0.95, 0.55, 0xF4EEDF), ("clutter/bathtub", 1.75, 0.76, 0.85, 0xF4EEDF), ("clutter/floor_lamp", 0.45, 1.7, 0.45, 0xF5C15C), ("clutter/desk", 1.51, 1.21, 0.73, 0xA67F54), ("clutter/shelf_store", 2.4, 1.8, 0.9, 0x8D9BA3),
    ("clutter/picnic_table", 1.91, 1.04, 1.73, 0xA67F54), ("clutter/slide", 0.95, 3.01, 4.28, 0xEE6345), ("clutter/swing_set", 3.6, 2.5, 1.8, 0x2B9A98), ("clutter/basketball_hoop", 1.84, 4.15, 1.63, 0x5D6877), ("clutter/tent", 3.34, 1.99, 4.13, 0xE0A83A), ("clutter/campfire", 1.4, 0.5, 1.4, 0x6E5242), ("clutter/traffic_cone", 0.4, 0.7, 0.4, 0xEE6345), ("clutter/barrier_road", 2.0, 1.0, 0.5, 0xE9DDC3), ("clutter/market_stall", 3.0, 2.6, 2.2, 0xffffff), ("clutter/fountain", 5.73, 3.88, 5.73, 0xE1D2B4), ("clutter/statue_surveyor", 3.20, 5.26, 3.20, 0xD9993A), ("clutter/clock_tower", 6.76, 24.75, 7.33, 0xB8674F), ("clutter/planter", 1.6, 0.9, 0.7, 0xE1D2B4), ("clutter/sign_road", 1.06, 2.96, 0.30, 0x2B9A98), ("clutter/antenna_dish", 2.51, 3.09, 1.56, 0xE8EEF0), ("clutter/solar_panel", 2.2, 1.6, 1.8, 0x26345A),
    ("nature/rock_s_a", 1.2, 0.8, 1.1, 0x8E8791), ("nature/rock_s_b", 1.0, 0.7, 1.3, 0x8E8791), ("nature/rock_m_a", 2.6, 1.8, 2.3, 0x8E8791), ("nature/rock_m_b", 2.4, 1.6, 2.8, 0x8E8791), ("nature/rock_l_a", 5.0, 3.8, 4.4, 0x8E8791), ("nature/rock_l_b", 4.6, 4.2, 5.2, 0x8E8791), ("nature/rock_snow_a", 3.0, 2.2, 2.8, 0xE9F1F6), ("nature/cliff_a", 12.0, 9.0, 5.0, 0x857E8B), ("nature/cliff_b", 15.0, 11.0, 6.0, 0x857E8B), ("nature/cliff_c", 10.0, 13.0, 5.0, 0x857E8B), ("nature/arch_a", 16.0, 11.0, 5.0, 0x857E8B), ("nature/sea_stack_a", 7.0, 15.0, 7.0, 0x857E8B), ("nature/log_a", 4.0, 0.6, 0.6, 0x6E5242), ("nature/stump_a", 0.9, 0.6, 0.9, 0x6E5242),
    ("gear/chest_closed", 1.1, 0.75, 0.7, 0x2B9A98), ("gear/ammo_box", 0.5, 0.35, 0.35, 0x5D6877),
];
/// (name, height, crown radius, crown colour, conifer)
const TREES: &[(&str, f32, f32, u32, bool)] = &[("oak_a", 8.5, 3.4, 0x76A83E, false), ("oak_young", 4.8, 1.8, 0x7FB044, false), ("oak_old", 10.5, 5.2, 0x5F9036, false), ("maple_c", 8.5, 3.1, 0xB8423A, false), ("maple_young", 4.6, 1.6, 0xE8A040, false), ("maple_old", 10.5, 4.6, 0xA83C34, false), ("birch_young", 4.8, 1.2, 0xA6C258, false), ("birch_old", 12.0, 3.4, 0x9ABA58, false), ("poplar_a", 12.0, 1.7, 0x769F48, false), ("poplar_young", 6.0, 0.9, 0x86AC50, false), ("poplar_old", 15.5, 2.3, 0x6E9644, false), ("pine_young", 4.1, 1.7, 0x4C8A5E, true), ("pine_old", 14.0, 3.6, 0x3F7A54, true), ("pine_c_young", 5.6, 1.7, 0x5A8A56, true), ("pine_c_old", 14.4, 4.0, 0x4C7A4C, true), ("pine_snow_young", 3.5, 1.4, 0xC4D9E0, true), ("palm_young", 2.6, 1.8, 0x7DB04A, false), ("dead_tree_b", 8.0, 1.8, 0x8A7A68, false), ("oak_b", 7.0, 3.0, 0x6FA83A, false), ("oak_c", 10.0, 4.0, 0x669B3A, false), ("maple_a", 8.0, 3.0, 0x8DBB45, false), ("maple_b", 8.5, 3.2, 0xE08A34, false), ("birch_a", 8.5, 2.0, 0x9CC24A, false), ("birch_b", 7.0, 1.7, 0x9CC24A, false), ("pine_a", 12.0, 2.6, 0x4C8A5E, true), ("pine_b", 10.0, 2.3, 0x3F7A54, true), ("pine_c", 14.0, 2.8, 0x4C8A5E, true), ("pine_snow_a", 11.0, 2.5, 0xC8DCE4, true), ("pine_snow_b", 9.0, 2.2, 0xC8DCE4, true), ("oak_snow_a", 7.5, 3.0, 0xD6E4EA, false), ("palm_a", 8.0, 2.6, 0x7DB04A, false), ("palm_b", 6.5, 2.4, 0x7DB04A, false), ("dead_tree", 6.5, 0.8, 0x8A7A66, false)];
const PLANTS: &[(&str, f32, f32, u32)] = &[("bush_a", 1.2, 0.9, 0x5E9438), ("bush_b", 0.9, 0.8, 0x6FA83A), ("bush_c", 1.6, 1.1, 0x4F8636), ("bush_snow", 1.1, 0.9, 0xD6E4EA), ("fern_a", 0.6, 0.6, 0x5E9438), ("flowers_a", 0.45, 0.5, 0xE8C24C), ("flowers_b", 0.45, 0.5, 0xF0F0F0), ("reeds_a", 1.6, 0.6, 0xB9A65A), ("grass_tuft_a", 0.5, 0.4, 0x8FC24A), ("mushroom_a", 0.25, 0.25, 0xD98A5A)];

fn boxes(b: &[(Vec3, Vec3)], c: u32, flag: u8) -> (MeshData, Vec<Shape>) { let mut m = MeshData::new(); let mut s = vec![]; for (p, z) in b { m.append(&bbox(*z, 0.03, 1).at(*p).paint(Mat::Flat, rgb(c)).flag(flag)); s.push(Shape::boxy(*p, *z)) } (m, s) }
fn add(reg: &mut MeshRegistry, n: &str, m: MeshData, s: Vec<Shape>) { if reg.get(n).is_none() { reg.add(n, m, s); } }
/// The island without the real props: plain boxes for the names below. With the feature `props` (tests of pal_ai, pal_sim and pal_vehicle switch it on)
/// every other name of pal_props comes with its real size and colliders, so a new region is in those tests from its first day.
pub fn fill(reg: &mut MeshRegistry) {
    boxes_for(reg);
    #[cfg(feature = "props")]
    fill_from(reg, real_props());
}

/// The props as the game registers them, made once per process.
#[cfg(feature = "props")]
fn real_props() -> &'static MeshRegistry {
    static REAL: std::sync::OnceLock<MeshRegistry> = std::sync::OnceLock::new();
    REAL.get_or_init(|| {
        let mut r = MeshRegistry::new();
        pal_props::register(&mut r);
        r
    })
}

/// Every name of `real` that `reg` lacks: a box to look at, its size and its colliders as in the game.
pub fn fill_from(reg: &mut MeshRegistry, real: &MeshRegistry) {
    for m in &real.meshes {
        if reg.get(&m.name).is_some() { continue }
        let look = bbox((m.max - m.min).max(Vec3::splat(0.02)), 0.0, 1).at((m.min + m.max) * 0.5).paint(Mat::Flat, rgb(0xB9B2A6));
        let id = reg.add(&m.name, look, m.shapes.clone());
        let a = &mut reg.meshes[id.0 as usize];
        (a.min, a.max) = (m.min, m.max);
    }
    crate::register(reg); // the numbers on the painted rocks are made from the rocks
}

/// Things on the island that other crates make: name, colliders as (middle, size).
const FROM_OTHERS: [(&str, &[(Vec3, Vec3)]); 2] = [
    ("living/cool_box", &[(vec3(0.0, 0.19, 0.0), vec3(0.57, 0.38, 0.35))]),
    ("living/tool_bag", &[(vec3(0.0, 0.14, 0.0), vec3(0.47, 0.28, 0.26))]),
];

/// Boxes for the names the world has used since its beginning, and for what other crates bring.
pub fn boxes_for(reg: &mut MeshRegistry) { crate::register(reg);
    for (name, b) in FROM_OTHERS { let (m, s) = boxes(b, 0xE9DDC3, 1); add(reg, name, m, s) }
    add(reg, "gear/courier", bbox(vec3(3.0, 3.0, 21.0), 0.0, 1).paint(Mat::Flat, rgb(0xE9DDC3)), vec![]); // the parked one has no colliders in the game either
    for (n, h, c) in [("wheat", 1.2, 0xD9B65C), ("barley", 1.2, 0xDCC884), ("maize", 1.2, 0x6F9438), ("maze", 2.4, 0x5C8036), ("sunflower", 1.2, 0xE0B030), ("lavender", 0.6, 0x9A80C8), ("poppy", 0.6, 0xE0604A), ("reed", 1.2, 0x9EA85C), ("stubble", 0.2, 0xC8AC70)] { for (s, w) in [("a", 4.0f32), ("s", 2.0)] { let mut m = MeshData::new(); for i in 0..w as i32 { m.append(&bbox(vec3(0.5, h, w), 0.03, 1).at(vec3(i as f32 + 0.5 - w * 0.5, h * 0.5, 0.0)).paint(Mat::Flat, rgb(c))); } add(reg, &format!("nature/crop_{n}_{s}"), m, vec![]) } }
    let v = vec3; const T: f32 = 0.25;
    for (st, c) in STYLES { let k = |p: &str| format!("kit/{st}/{p}");
        // wall with an opening (width, sill, head)
        let hole = |w: f32, lo: f32, hi: f32, full: f32| { let mut b = vec![]; let side = (full - w) * 0.5; for s in [-1.0, 1.0] { b.push((v(s * (w + side) * 0.5, 2.0, 0.), v(side, 4.0, T))) } if lo > 0.0 { b.push((v(0., lo * 0.5, 0.), v(w, lo, T))) } b.push((v(0., (hi + 4.0) * 0.5, 0.), v(w, 4.0 - hi, T))); b };
        for (p, b) in [("wall", vec![(v(0., 2., 0.), v(5., 4., T))]), ("wall_window", hole(1.5, 1.0, 2.5, 5.0)), ("wall_window2", hole(2.8, 0.9, 2.6, 5.0)), ("wall_door", hole(1.3, 0.0, 2.5, 5.0)), ("wall_wide", hole(3.2, 0.0, 3.0, 5.0)), ("wall_half", vec![(v(1.25, 2., 0.), v(2.5, 4., T))]), ("inner_wall", vec![(v(0., 2., 0.), v(5., 4., 0.16))]), ("inner_door", hole(1.3, 0.0, 2.5, 5.0).into_iter().map(|(p, s)| (p, v(s.x, s.y, 0.16))).collect()), ("corner", vec![(v(0., 2., 0.), v(0.35, 4., 0.35))]), ("parapet", vec![(v(0., 0.45, 0.), v(5., 0.9, 0.3))]), ("parapet_corner", vec![(v(0., 0.5, 0.), v(0.38, 1.0, 0.38))]), ("sign_blank", vec![(v(0., 0.4, 0.), v(3., 0.8, 0.12))])] { let (m, s) = boxes(&b, if p.starts_with("inner") { 0xE9DDC3 } else { c }, (!p.starts_with("inner")) as u8); add(reg, &k(p), m, s) }
        if st == "brick" { for p in ["wall_drapes", "wall_blind", "wall_ajar", "wall_bricked", "wall_plain"] { let (m, s) = boxes(&[(v(0., 2., 0.), v(5., 4., T))], c, 1); add(reg, &k(p), m, s) } }
        for (p, b, col) in [("floor", v(5., T, 5.), 0xC9A67A), ("foundation", v(5., 1.5, 5.), 0xB9B2A6)] { let (m, s) = boxes(&[(v(0., -b.y * 0.5, 0.), b)], col, 0); add(reg, &k(p), m, s) }
        let (m, s) = boxes(&[(v(0., 0.125, 0.), v(5., 0.25, 5.))], 0x9A8F8A, 1); add(reg, &k("roof_flat"), m, s);
        let (m, s) = boxes(&[(v(-1.85, -T * 0.5, 0.), v(1.3, T, 5.)), (v(1.85, -T * 0.5, 0.), v(1.3, T, 5.)), (v(0., -T * 0.5, 2.4), v(2.4, T, 0.2)), (v(0., -T * 0.5, -2.4), v(2.4, T, 0.2))], 0xC9A67A, 0); add(reg, &k("floor_stairwell"), m, s);
        let slab = |w: f32, run: f32, rise: f32, over: f32, t: f32| { let a = rise.atan2(run); let l = (run * run + rise * rise).sqrt() + over; let c = v(0., rise * 0.5 - t * 0.5 * a.cos() - over * 0.5 * a.sin(), -over * 0.5 * a.cos() + t * 0.5 * a.sin()); (c, v(w, t, l), Quat::from_rotation_x(-a)) };
        let (c0, z, q) = slab(5.0, 5.0, 2.5, 0.5, 0.2); add(reg, &k("roof_slope"), bbox(z, 0.03, 1).rot(q).at(c0).paint(Mat::Flat, rgb(0x5C5A78)).flag(2), vec![Shape::Box { c: c0, h: z * 0.5, rot: q }]);
        let (c1, z, q) = slab(2.0, 5.0, 4.0, 0.0, 0.25); let (c1, q) = (v(0., c1.y, -c1.z), Quat::from_rotation_y(std::f32::consts::PI) * q); add(reg, &k("stairs"), bbox(z, 0.03, 1).rot(q).at(c1).paint(Mat::Flat, rgb(0xA67F54)), vec![Shape::Box { c: c1, h: z * 0.5, rot: q }]);
        add(reg, &k("roof_ridge"), bbox(v(5., 0.18, 0.5), 0.05, 1).paint(Mat::Flat, rgb(0x5C5A78)).flag(2), vec![]);
        for (p, s) in [("gable_l", 1.0f32), ("gable_r", -1.0)] { let m = extrude(&[vec2(-2.5 * s, 0.), vec2(2.5 * s, 0.), vec2(2.5 * s, 2.5)], T, 0.0).paint(Mat::Flat, rgb(c)).flag(1); add(reg, &k(p), m, (0..4).map(|i| { let h = 0.3 + 0.625 * i as f32; Shape::boxy(v(s * (-1.875 + 1.25 * i as f32), h * 0.5, 0.), v(1.25, h, T)) }).collect()) }
        let (m, s) = boxes(&[(v(0., -0.1, -1.25), v(5., 0.2, 2.5)), (v(-2.3, 1.4, -2.3), v(0.2, 2.8, 0.2)), (v(2.3, 1.4, -2.3), v(0.2, 2.8, 0.2)), (v(0., 2.95, -1.25), v(5., 0.2, 2.7))], 0xF4EBD3, 0); add(reg, &k("porch"), m, s);
        let (m, s) = boxes(&[(v(0., 1.4, 0.), v(0.9, 2.8, 0.9))], 0xB8674F, 0); add(reg, &k("chimney"), m, s);
        let (m, _) = boxes(&[(v(0., 0., -0.7), v(4.6, 0.15, 1.4))], 0xffffff, 1); add(reg, &k("awning"), m, vec![]);
        let (m, s) = boxes(&[(v(0., 1.22, 0.), v(1.2, 2.44, 0.06))], 0xEE6345, 1); add(reg, &k("door_panel"), m, s);
    }
    for st in ["suburb", "brick", "modern"] { for m in ["bed", "study", "living", "kitchen", "hall", "store"] { for p in ["wall", "wall_window", "wall_window2", "wall_door", "wall_wide", "wall_bay", "inner_wall", "inner_door"] { let (m2, _) = boxes(&[(v(0.0, 1.7, 0.15), v(5.0, 1.5, 0.01))], 0xE8DCC0, 0); add(reg, &format!("kit/{st}/lining_{m}_{p}"), m2, vec![]); } } }
    for (hung, p) in crate::building::rooms::PIECES.iter().map(|p| (false, p)).chain(crate::building::rooms::HUNG.iter().map(|p| (true, p))) { let y = if hung { 0.0 } else { p.2 * 0.5 }; let (m, s) = boxes(&[(v(0.0, y, if hung { -p.3 * 0.5 } else { 0.0 }), v(p.1, p.2, p.3))], 0xB98A56, 0); add(reg, p.0, m, if hung || p.0.contains("rug_") { vec![] } else { s }) }
    for (n, w, h, d, c) in BOXES { let (m, s) = boxes(&[(v(0., h * 0.5, 0.), v(*w, *h, *d))], *c, 1); if n.starts_with("clutter/greenhouse") || n.starts_with("clutter/gas_canopy") || n.starts_with("clutter/container_open") || n.starts_with("clutter/crane") || n.starts_with("clutter/market_stall") || n.starts_with("nature/arch") { let (mut mm, mut ss) = (MeshData::new(), vec![]); for (sx, sz) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.0f32)] { let (m, s) = boxes(&[(v(sx * (w * 0.5 - 0.15), h * 0.5, sz * (d * 0.5 - 0.15)), v(0.3, *h, 0.3))], *c, 1); mm.append(&m); ss.extend(s) } let (m, s) = boxes(&[(v(0., h - 0.15, 0.), v(*w, 0.3, *d))], *c, 1); mm.append(&m); ss.extend(s); add(reg, n, mm, ss) } else { add(reg, n, m, s) } }
    let (m, s) = boxes(&[(v(0., -0.15, 0.), v(5., 0.3, 5.))], 0xC9A67A, 0); add(reg, "clutter/dock", m, s);
    let (m, s) = boxes(&[(v(0., -0.3, 0.), v(10., 0.6, 6.)), (v(0., 0.5, -2.9), v(10., 1.0, 0.2)), (v(0., 0.5, 2.9), v(10., 1.0, 0.2))], 0xB9B2A6, 0); add(reg, "clutter/bridge_segment", m, s);
    let (m, _) = boxes(&[(v(0., 0.01, 0.), v(2.6, 0.02, 1.8))], 0xEE6345, 1); add(reg, "clutter/rug", m, vec![]);
    for (n, h, r, c, con) in TREES { let tr = cylinder(0.32, 0.2, h * 0.6, 8, 0.0).paint(Mat::Flat, rgb(0x7A5C44)); let cr = if *con { cylinder(*r, 0.1, h * 0.82, 9, 0.0).at(v(0., h * 0.18, 0.)) } else { sphere(1.0, 10).scaled(v(*r, h * 0.28, *r)).at(v(0., h * 0.7, 0.)) }; add(reg, &format!("nature/{n}"), tr.with(cr.paint(Mat::Flat, rgb(*c)).flag(1)).at(v(0., -0.15, 0.)), vec![Shape::Cyl { c: Vec3::ZERO, r: 0.35, h: h * 0.7 }]) }
    for (n, h, r, c) in PLANTS { add(reg, &format!("nature/{n}"), sphere(1.0, 6).scaled(v(*r, h * 0.5, *r)).at(v(0., h * 0.45, 0.)).paint(Mat::Flat, rgb(*c)).flag(1), vec![]) }
}
/// Says in plain words when the cached props are missing or older than the sources: other shapes, so tests can fail for reasons that are not in the island.
pub fn cache_note() -> Option<String> { let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")); let how = "Renew it: tools/remote.sh cargo run --release -p pal_world --features props --example cache_props";
    if std::env::var_os("PAL_PROXY").is_some() { return Some("NOTE: PAL_PROXY is set, plain boxes stand in for all props.".into()) } let Some(t) = std::fs::metadata(root.join("target/pal_world_props.bin")).and_then(|m| m.modified()).ok() else { return Some(format!("NOTE: no props cache, plain boxes stand in for all props. {how}")) };
    let mut new: Vec<String> = std::fs::read_dir(root.join("crates/pal_props/src")).ok()?.flatten().filter(|e| e.metadata().and_then(|m| m.modified()).is_ok_and(|m| m > t)).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".rs")).collect(); new.sort();
    (!new.is_empty()).then(|| format!("NOTE: the props cache is older than {}{}: shapes may differ from the game. {how}", new.iter().take(4).cloned().collect::<Vec<_>>().join(", "), if new.len() > 4 { format!(" and {} more", new.len() - 4) } else { String::new() })) }
/// Registry for development: cached real props when available (see example cache_props), proxies for the rest.
pub fn dev_registry() -> MeshRegistry { let p = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/pal_world_props.bin")); let mut r = if std::env::var_os("PAL_PROXY").is_some() { None } else { MeshRegistry::load(p) }.unwrap_or_default(); crate::register(&mut r); let n = r.meshes.len(); fill(&mut r); println!("registry: {n} real + {} proxy meshes", r.meshes.len() - n); if let Some(s) = cache_note() { println!("{s}") } r }
