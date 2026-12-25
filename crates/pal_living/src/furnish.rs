//! Hangs a door in every doorway of a finished island and sets out the small things of `stock`. The leaves are ordinary WorldObjects, so they are drawn, shot, harvested and cached like walls.
use crate::leaf::*;
use pal_core::phys::*;
use pal_core::{math::*, *};
use std::collections::BTreeMap;

/// `kit/<style>/<part>[.<finish>]` split up.
fn kit(name: &str) -> Option<(&str, &str, &str)> { let (style, p) = name.strip_prefix("kit/")?.split_once('/')?; let (part, fin) = p.split_once('.').unwrap_or((p, "")); Some((style, part, fin)) }
pub fn is_door(name: &str) -> bool { kit(name).is_some_and(|k| matches!(k.1, "door_panel" | "door_inner" | "door_inner_b")) }
fn is_doorway(name: &str) -> bool { kit(name).is_some_and(|k| matches!(k.1, "wall_door" | "inner_door" | "door_glazed")) }
/// The style whose leaf hangs in a doorway: the glazed bricks of the kilnhouse have none of their own. (Its `shell_door` and `shell_wide` are ruins and stay empty.)
fn leaf_style<'a>(style: &'a str, part: &str) -> &'a str { if part == "door_glazed" { "brick" } else { style } }
/// The mesh of a leaf: rooms inside have two of their own, where the style has them; which one follows from the place. Else the leaf of the front door.
fn leaf_mesh(reg: &MeshRegistry, style: &str, part: &str, fin: &str, p: Vec3) -> Option<MeshId> {
    let find = |leaf: &str| { let full = format!("kit/{style}/{leaf}"); (if fin.is_empty() { None } else { reg.get(&format!("{full}.{fin}")) }).or_else(|| reg.get(&full)) }; if part != "inner_door" { return find("door_panel") }
    let odd = ((p.x * 2.0).round() as i64 + (p.z * 2.0).round() as i64 * 3 + (p.y * 0.25).round() as i64).rem_euclid(5) >= 3; let two = if odd { ["door_inner_b", "door_inner"] } else { ["door_inner", "door_inner_b"] }; two.into_iter().find_map(find).or_else(|| find("door_panel"))
}
/// Where the leaf of a doorway hangs.
fn hinge_of(o: &WorldObject) -> Hinge { let x = o.rot * Vec3::X; Hinge { pos: o.pos - x * (WIDTH * 0.5), yaw: (-x.z).atan2(x.x) } }
fn cell(p: Vec3) -> (i32, i32, i32) { let q = (p / 0.5).floor().as_ivec3(); (q.x, q.y, q.z) }

/// All doorways, findable by hinge position.
pub(crate) struct Frames { at: BTreeMap<(i32, i32, i32), u32> }
impl Frames {
    pub fn find(w: &WorldData, reg: &MeshRegistry) -> Frames { let way: Vec<bool> = reg.meshes.iter().map(|m| is_doorway(&m.name)).collect();
        let mut at = BTreeMap::new(); for (i, o) in w.objects.iter().enumerate() { if way.get(o.mesh.0 as usize) == Some(&true) { at.entry(cell(hinge_of(o).pos)).or_insert(i as u32); } } Frames { at } }
    /// The wall whose doorway has its hinge edge at `p`.
    pub fn host(&self, w: &WorldData, p: Vec3) -> Option<(u32, Hinge)> {
        let c = cell(p); let mut best: Option<(f32, u32, Hinge)> = None;
        for y in -1..=1 { for z in -1..=1 { for x in -1..=1 { let Some(&i) = self.at.get(&(c.0 + x, c.1 + y, c.2 + z)) else { continue }; let h = hinge_of(&w.objects[i as usize]); let d = h.pos.distance(p); if d < 0.12 && best.is_none_or(|b| d < b.0) { best = Some((d, i, h)) } } } }
        best.map(|b| (b.1, b.2))
    }
}
/// A doorway without room for a leaf: how far it could swing out and in, and the first thing met on each side.
#[derive(Clone, Debug)]
pub struct Cramped { pub pos: Vec3, pub yaw: f32, pub inner: bool, pub free: [f32; 2], pub by: [Option<Owner>; 2] }
/// What `furnish` did, for tests and tuning.
#[derive(Clone, Debug, Default)]
pub struct Report { pub doorways: u32, pub hung: u32, pub open: u32, /// free on one side only
    pub one_way: u32, /// no room to swing on either side: left without a door
    pub cramped: Vec<Cramped>, /// styles without a leaf mesh
    pub no_mesh: u32, pub stock: crate::stock::Stock }

/// Call once after `pal_world::generate` (the result can be cached with the world). Doors that already hang in a doorway are hung afresh, so that every
/// one of them has room to swing and a state of its own; doors without a doorway are left alone. Calling it twice changes nothing.
pub fn furnish(w: &mut WorldData, reg: &MeshRegistry, seed: u64) -> Report {
    let mut rep = Report::default(); let way: Vec<bool> = reg.meshes.iter().map(|m| is_doorway(&m.name)).collect(); let door: Vec<bool> = reg.meshes.iter().map(|m| is_door(&m.name)).collect();
    let is = |t: &[bool], o: &WorldObject| t.get(o.mesh.0 as usize) == Some(&true);
    let frames = Frames::find(w, reg); let old: Vec<bool> = w.objects.iter().map(|o| is(&door, o) && frames.host(w, o.pos).is_some()).collect(); let mut k = 0; w.objects.retain(|_| { k += 1; !old[k - 1] });
    let mut taken: std::collections::BTreeSet<(i32, i32, i32)> = Default::default(); for o in w.objects.iter().filter(|o| is(&door, o)) { taken.insert(cell(o.pos)); }
    // only what stands near a doorway matters for the swing
    let t = &w.terrain.hf; let mut phys = PhysWorld::new(HeightField { n: t.n, spacing: t.spacing, origin: t.origin, h: t.h.clone() });
    let mut busy: std::collections::BTreeSet<(i32, i32)> = Default::default(); let big = |p: Vec3| ((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32);
    for o in w.objects.iter().filter(|o| is(&way, o)) { let c = big(o.pos); for z in -1..=1 { for x in -1..=1 { busy.insert((c.0 + x, c.1 + z)); } } }
    for (i, o) in w.objects.iter().enumerate() { if !o.solid || is(&door, o) { continue } let Some(m) = reg.meshes.get(o.mesh.0 as usize) else { continue }; let r = m.min.abs().max(m.max.abs()).max_element() * o.scale; if r < 8.0 && !busy.contains(&big(o.pos)) { continue } for s in &m.shapes { phys.add(s, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } }
    for l in w.loot.iter().filter(|l| l.kind != LootKind::Floor) { if busy.contains(&big(l.pos)) { phys.add(&Shape::boxy(Vec3::Y * 0.38, vec3(1.1, 0.75, 0.65)), l.pos, Quat::from_rotation_y(l.yaw), 1.0, Owner::Prop(0)); } }
    let mut near = Vec::new(); let mut new = vec![];
    for (i, o) in w.objects.iter().enumerate() {
        if !is(&way, o) { continue } rep.doorways += 1; let Some((style, part, fin)) = kit(&reg.meshes[o.mesh.0 as usize].name) else { continue };
        let h = hinge_of(o); let c = cell(h.pos); if (-1..=1).any(|y| (-1..=1).any(|z| (-1..=1).any(|x| taken.contains(&(c.0 + x, c.1 + y, c.2 + z))))) { continue }
        let Some(mesh) = leaf_mesh(reg, leaf_style(style, part), part, fin, h.pos) else { rep.no_mesh += 1; continue };
        let own = |q: Owner| q == Owner::Object(i as u32); let lim = [h.sweep(0.0, OPEN, &phys, &mut near, own), h.sweep(0.0, -OPEN, &phys, &mut near, own)];
        let room = lim.map(|a| a.abs() >= MIN_OPEN); if !room[0] && !room[1] { let by = [0, 1].map(|k| h.blocker(if lim[k] == 0.0 { 0.0 } else { lim[k] + if k == 0 { 0.08 } else { -0.08 } }, &phys, &mut near, own)); rep.cramped.push(Cramped { pos: o.pos, yaw: h.yaw, inner: part == "inner_door", free: lim, by }); continue } if room[0] != room[1] { rep.one_way += 1 }
        // the same door has the same story in every match on this island; rooms inside are left open more often than the front
        let mut rng = Rng::new(seed ^ 0xD00B ^ ((h.pos.x * 8.0).round() as i64 as u64).wrapping_mul(0x9E37_79B9) ^ ((h.pos.z * 8.0).round() as i64 as u64).wrapping_mul(0x85EB_CA6B) ^ ((h.pos.y * 4.0).round() as i64 as u64) << 40);
        let inner = part == "inner_door"; let open = rng.chance(if inner { 0.42 } else { 0.2 }); let side = if room[0] && room[1] { rng.chance(if inner { 0.5 } else { 0.25 }) as usize ^ 1 } else { room[1] as usize };
        let angle = if open { rep.open += 1; lim[side] } else { 0.0 }; let metal = style == "industrial"; rep.hung += 1; taken.insert(c);
        new.push(WorldObject { mesh, pos: h.pos, rot: h.rot(angle), scale: 1.0, tint: o.tint, harvest: Some(Harvest { res: if metal { Resource::Metal } else { Resource::Wood }, hp: 60.0, yield_: 8 }), surface: if metal { Surface::Metal } else { Surface::Wood }, solid: true });
    }
    w.objects.extend(new); let ways: Vec<Vec3> = w.objects.iter().filter(|o| is(&door, o)).map(|o| o.pos).collect(); rep.stock = crate::stock::stock(w, reg, seed, &ways); rep
}
/// The counter a till at `p` stands on.
pub(crate) fn stand_on(w: &WorldData, reg: &MeshRegistry, p: Vec3) -> Option<u32> { let c = reg.get("clutter/counter")?; w.objects.iter().position(|o| o.mesh == c && (o.pos.y + 0.925 * o.scale - p.y).abs() < 0.15 && (o.pos.x - p.x).powi(2) + (o.pos.z - p.z).powi(2) < 0.16).map(|i| i as u32) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn a_doorway_without_a_leaf_of_its_own_borrows_one() {
        assert!(is_doorway("kit/kilnhouse/door_glazed") && is_doorway("kit/kilnhouse/door_glazed.b") && !is_doorway("kit/kilnhouse/shell_door") && !is_doorway("kit/kilnhouse/shell_wide"));
        assert_eq!((leaf_style("kilnhouse", "door_glazed"), leaf_style("suburb", "wall_door"), leaf_style("brick", "inner_door")), ("brick", "suburb", "brick"));
    }
}
