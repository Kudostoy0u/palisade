//! The tower crane on the plot of the unfinished block in the city (docs/DETAILS.md): mast foot (82, 4), jib over the cross street, the masons' yard round its foot.
//! The stair winds up to a ring with a cab; from there a walk runs out under the jib. In the cab waits a locker for whoever climbs 36 m.
use super::*;

pub const CRANE: bool = true;
const FOOT: Vec2 = vec2(82.0, 4.0);
const LOAD: Vec2 = vec2(52.0, -2.0);
/// The city's ground here, and the ring above it (`region_crane::WALK`).
const GROUND: f32 = 20.0;
const RING: f32 = GROUND + 36.35;

pub fn all(p: &mut Plan, seed: u64) {
    if !CRANE { return }
    let mut s = Site::new(p, "Tower crane", 0.0, 0.0, GROUND, 1.0, false, seed); s.c = Vec2::ZERO; if let Some(q) = s.p.pois.last_mut() { q.pos = FOOT }
    let d = (LOAD - FOOT).normalize(); let yaw = (-d.x).atan2(-d.y);
    let abs = |s: &mut Site, m: &str, q: Vec2, yaw: f32, y: f32, tint: [u8; 3]| s.put(m, q.x, q.y, yaw, Y::Abs(y), 1.0, tint);
    // the kit leaves the ring's corner (-X, -Z) open for the walk, so the mast stands turned by an eighth against the jib
    abs(&mut s, "crane/mast", FOOT, yaw - W * 0.5, GROUND, WHITE); abs(&mut s, "crane/jib", FOOT, yaw, GROUND, WHITE); let hook = FOOT + d * 30.6; abs(&mut s, "crane/load", hook, yaw + 0.35, GROUND, WHITE);
    // the yard: office in a container, beams waiting for their turn, everything one needs to hide behind on the way to the stair
    let near = |m: &str, x: f32, z: f32, yaw: f32, t: [u8; 3]| (format!("clutter/{m}"), vec2(x, z), yaw, t);
    for (m, q, w, t) in [near("shipping_container", 91.4, 13.6, 0.0, mesh::rgb(TEAL)), near("log_stack", 76.0, 14.2, 0.1, WHITE), near("crate_stack", 90.6, 4.6, 0.3, WHITE), near("pallet", 88.6, 7.4, 0.2, WHITE), near("barrel", 93.6, 5.0, 0.0, WHITE), near("barrel", 94.3, 5.7, 0.8, WHITE),
        near("wheelbarrow_loaded", 78.2, -4.4, 0.9, WHITE), near("pallet", 74.4, 0.2, 1.5, WHITE), near("crate_wood", 74.6, 5.8, 0.4, WHITE), near("barrier_road", 80.0, -6.8, 0.0, WHITE), near("barrier_road", 82.8, -6.8, 0.06, WHITE), near("traffic_cone", 77.8, -7.0, 0.0, WHITE), near("traffic_cone", 85.2, -6.9, 0.7, WHITE)] { s.put(&m, q.x, q.y, w, Y::Ground, 1.0, t) }
    // the locker stands in the cab, at the back wall of the mast's own +X side; something lies at the end of the walk
    let m = Quat::from_rotation_y(yaw - W * 0.5); let cab = m * vec3(3.75, 0.0, -0.55); let end = FOOT + d * 20.6;
    s.p.loot.push(LootAt { p: FOOT + vec2(cab.x, cab.z), kind: LootKind::Chest, yaw: yaw - W * 0.5 + W, y: Some(RING) }); s.p.loot.push(LootAt { p: end, kind: LootKind::Floor, yaw, y: Some(RING) });
    s.p.loot.push(LootAt { p: vec2(88.0, 12.0), kind: LootKind::AmmoBox, yaw: 0.4, y: Some(19.95) });
}
/// Steel and concrete: nobody shoots it down or chops it up.
pub fn info(name: &str) -> Option<crate::out::Info> { match name { "mast" | "jib" | "load" | "beam" => Some(crate::out::Info { harvest: None, surface: Surface::Metal, solid: true }), _ => None } }
