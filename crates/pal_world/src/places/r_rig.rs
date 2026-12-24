//! Region `rig`: "Soundings", the salvage rig in the sea south-west of the island, 60 m round (-880, 615). Plan: docs/AVIATION.md 5. This file belongs to the region's designer.
use super::*;
use crate::out::Info;

/// Heights of the floors; the same numbers as in `pal_props::region_rig`.
const LAND: f32 = 1.3; const DIVE: f32 = 6.0; const MAIN: f32 = 10.0; const ROOF: f32 = 14.0; const WALK: f32 = 22.0;
const LEG: f32 = 16.2; const CRANE: f32 = 9.5;

/// The name on the map and on arrival. Off until ground starts only use places on dry land (row for Combat, Island director 23 Dec): named places are drawn as starts.
const NAMED: bool = false;
/// Four ranging poles in deep water, and between them people who lift what others dropped.
pub fn region_new(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Soundings", -880., 615., MAIN, 26., NAMED, seed); let c = s.c; s.p.claim("rig", c - 30., c + 30., false);
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| s.put(m, x, z, yaw, Y::Abs(y), 1.0, WHITE);
    for (x, z, y) in [(-LEG, -LEG, 0.0f32), (-LEG, LEG, 0.0), (LEG, LEG, 0.0), (LEG, -LEG, -10.75)] { abs(&mut s, "rig/leg", x, z, 0.0, y) }
    for i in 0..4 { abs(&mut s, "rig/brace", 0.0, 0.0, W * i as f32, 0.0) }
    for m in ["rig/deck_dive", "rig/deck_main", "rig/crew", "rig/pump", "rig/helipad", "rig/landing", "rig/dive_gear", "rig/crew_kit", "rig/pump_kit", "rig/deck_kit"] { abs(&mut s, m, 0.0, 0.0, 0.0, 0.0) } abs(&mut s, "rig/landing", 0.0, 0.0, S, 0.0);
    abs(&mut s, "rig/crane_mast", CRANE, CRANE, 0.0, 0.0); abs(&mut s, "rig/crane_jib", CRANE, CRANE, W * 0.5, 0.0); abs(&mut s, "rig/wreck", -2.0, -2.0, 0.0, 0.0);
    abs(&mut s, "rig/beacon", -LEG, -LEG, 0.0, 0.0);
    // landings: the island's own docks, so that the skiffs know them
    for x in [-16.5f32, 16.5] { for z in [-5.0f32, 0.0, 5.0] { abs(&mut s, "clutter/dock", x, z, if x < 0.0 { W } else { E }, LAND) } }
    let loot = |s: &mut Site, kind: LootKind, x: f32, z: f32, yaw: f32, y: f32| { let p = s.w(x, z); s.p.loot.push(LootAt { p, kind, yaw, y: Some(y) }) };
    // five lockers, the one in the wreck, and the bonded one
    for (x, z, yaw, y) in [(-13.6f32, -13.9f32, S, MAIN), (-6.2, 3.9, N, MAIN), (-9.0, 11.6, N, MAIN), (13.6, 3.0, W, MAIN), (13.6, 13.6, W, MAIN), (-2.0, -3.4, S, DIVE - 0.3)] { loot(&mut s, LootKind::Chest, x, z, yaw, y) }
    loot(&mut s, LootKind::Bonded, -10.0, -3.0, E, MAIN);
    for (x, z, y) in [(-9.0f32, -9.0f32, DIVE), (9.0, 9.0, DIVE), (-9.0, 8.0, DIVE), (-8.0, -4.0, ROOF), (14.0, -17.0, ROOF), (11.4, 7.6, WALK)] { loot(&mut s, LootKind::Floor, x, z, 0.0, y) }
}
/// Harvest, surface and solidity of this region's own meshes (`rig/...`, name without the prefix).
pub fn info(name: &str) -> Option<Info> { match name { "" => None, _ => Some(Info { harvest: None, surface: Surface::Metal, solid: true }) } }
/// Without "rig" in `places::NEW_ON` there is only sea here.
pub fn region(_: &mut Plan, _: u64) {}
