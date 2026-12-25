//! Puts tills on shop counters and leaves tool bags and cool boxes where somebody was working or resting. Same island, same places.
use pal_core::phys::*;
use pal_core::{math::*, *};
use std::collections::BTreeSet;

/// What people leave beside things: (mesh next to it, chance of a tool bag, chance of a cool box)
const BESIDE: [(&str, f32, f32); 17] = [("tractor", 0.8, 0.0), ("windpump", 1.0, 0.0), ("car_pickup", 0.4, 0.15), ("van", 0.4, 0.1), ("crane", 1.0, 0.0), ("solar_panel", 0.15, 0.0), ("power_pole", 0.12, 0.0), ("water_tower", 0.8, 0.0), ("radio_mast", 0.8, 0.0), ("greenhouse", 0.4, 0.0), ("crate_stack", 0.07, 0.0),
    ("picnic_table", 0.0, 0.6), ("tent", 0.1, 0.5), ("boat_small", 0.1, 0.25), ("campfire", 0.0, 0.35), ("market_stall", 0.0, 0.5), ("swing_set", 0.0, 0.6)];
#[derive(Clone, Copy, Debug, Default)]
pub struct Stock { pub tills: u32, pub bags: u32, pub boxes: u32, /// wanted, but no free level spot
    pub no_room: u32 }
fn big(p: Vec3) -> (i32, i32) { ((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32) }

/// Runs after the doors are hung. `ways` = hinge positions: nothing may stand where a leaf swings.
pub fn stock(w: &mut WorldData, reg: &MeshRegistry, seed: u64, ways: &[Vec3]) -> Stock {
    let mut out = Stock::default(); let (Some(till), Some(bag), Some(ice)) = (reg.get("living/till"), reg.get("living/tool_bag"), reg.get("living/cool_box")) else { return out }; w.objects.retain(|o| o.mesh != till && o.mesh != bag && o.mesh != ice);
    let id = |n: &str| reg.get(&format!("clutter/{n}")); let beside: Vec<(MeshId, f32, f32)> = BESIDE.iter().flat_map(|b| { let whole = format!("clutter/{}", b.0); reg.meshes.iter().enumerate().filter(move |(_, m)| crate::undressed(&m.name) == whole).map(|(i, _)| (MeshId(i as _), b.1, b.2)) }).collect(); let mut new: Vec<WorldObject> = vec![];
    let make = |mesh: MeshId, pos: Vec3, rot: Quat, res: Resource, surface: Surface| WorldObject { mesh, pos, rot, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res, hp: 30.0, yield_: 3 }), surface, solid: true };
    // tills: a counter is a shop's when shelves of goods stand near it; one till per shop front
    if let (Some(counter), Some(shelf)) = (id("counter"), id("shelf_store")) { let shelves: Vec<Vec3> = w.objects.iter().filter(|o| o.mesh == shelf).map(|o| o.pos).collect();
        for o in w.objects.iter().filter(|o| o.mesh == counter) { let level = |p: &Vec3, r: f32| (p.y - o.pos.y).abs() < 1.5 && p.distance_squared(o.pos) < r * r; if !shelves.iter().any(|p| level(p, 7.0)) || new.iter().any(|n| level(&n.pos, 5.0)) { continue }
            new.push(make(till, o.pos + o.rot * (vec3(-0.05, 0.925, -0.05) * o.scale), o.rot, Resource::Metal, Surface::Metal)); out.tills += 1 } }
    // the rest stands on the ground or a floor
    let mut cells = BTreeSet::new(); for o in w.objects.iter().filter(|o| beside.iter().any(|b| b.0 == o.mesh)) { let c = big(o.pos); for z in -1..=1 { for x in -1..=1 { cells.insert((c.0 + x, c.1 + z)); } } }
    let t = &w.terrain.hf; let mut phys = PhysWorld::new(HeightField { n: t.n, spacing: t.spacing, origin: t.origin, h: t.h.clone() });
    for (i, o) in w.objects.iter().enumerate() { if !o.solid { continue } let Some(m) = reg.meshes.get(o.mesh.0 as usize) else { continue }; let r = m.min.abs().max(m.max.abs()).max_element() * o.scale; if r < 8.0 && !cells.contains(&big(o.pos)) { continue } for s in &m.shapes { phys.add(s, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } }
    let mut hit = vec![];
    for o in &w.objects { let Some(b) = beside.iter().find(|b| b.0 == o.mesh) else { continue }; let q = |v: f32| (v * 4.0).round() as i64 as u64; let mut r = Rng::new(seed ^ 0x57_0C4 ^ q(o.pos.x).wrapping_mul(0x9E37_79B9) ^ q(o.pos.z).wrapping_mul(0x85EB_CA6B) << 8);
        let roll = r.f(); let mesh = if roll < b.1 { bag } else if roll < b.1 + b.2 { ice } else { continue }; let a = reg.asset(o.mesh); let mut placed = false;
        for _ in 0..24 { let edge = r.range(-0.8, 0.8); let gap = r.range(0.4, 1.0); let (lo, hi) = (a.min * o.scale, a.max * o.scale); let l = match r.below(4) { 0 => vec3(lo.x - gap, 0.0, edge * hi.z), 1 => vec3(hi.x + gap, 0.0, edge * hi.z), 2 => vec3(edge * hi.x, 0.0, lo.z - gap), _ => vec3(edge * hi.x, 0.0, hi.z + gap) };
            let p = o.pos + o.rot * l; let Some(h) = phys.raycast(p + Vec3::Y * 1.2, Vec3::NEG_Y, 1.8, |_| false) else { continue }; let p = h.pos;
            if h.nrm.y < 0.97 || (p.y - o.pos.y).abs() > 0.5 || p.y < 0.15 || w.water.iter().any(|v| p.y < v.level + 0.05 && (p.x - v.center.x).abs() < v.half.x && (p.z - v.center.y).abs() < v.half.y) { continue }
            if ways.iter().any(|d| d.distance_squared(p) < 1.7 * 1.7) || w.loot.iter().any(|l| l.pos.distance_squared(p) < 1.0) || new.iter().any(|n| n.pos.distance_squared(p) < 36.0) { continue }
            hit.clear(); phys.capsule_contacts(p + Vec3::Y * 0.4, p + Vec3::Y * 0.6, 0.36, &mut hit, |_| false); if !hit.is_empty() { continue }
            let away = p - o.pos; let yaw = (-away.x).atan2(-away.z) + r.range(-0.5, 0.5); new.push(if mesh == bag { make(bag, p, Quat::from_rotation_y(yaw), Resource::Wood, Surface::Fabric) } else { make(ice, p, Quat::from_rotation_y(yaw), Resource::Metal, Surface::Metal) });
            if mesh == bag { out.bags += 1 } else { out.boxes += 1 } placed = true; break }
        if !placed { out.no_room += 1 } }
    w.objects.extend(new); out
}
