//! Small loose things on tables: glass bottles and tins that hop when they are shot (pal_living/src/loose.rs). Never solid, never loot.
use super::*;
use pal_core::math::Rng;

/// Height of a picnic table's top, its middle to the places where things stand, and how many tables in ten have something on them.
const TOP: f32 = 0.7785; const REACH: Vec2 = Vec2::new(0.72, 0.24); const LAID: f32 = 0.7;
pub fn lay_tables(objs: &mut Vec<WorldObject>, reg: &MeshRegistry, seed: u64) {
    let (Some(table), Some(bottle), Some(tin)) = (reg.get("clutter/picnic_table"), reg.get("clutter/bottle"), reg.get("clutter/tin")) else { return }; let mut r = Rng::new(seed ^ 0xB077_1E); let mut new = vec![];
    const GLASS: [u32; 4] = [0x7FB08A, 0xB98A4E, 0x8FB9C4, 0xD8E2DC]; const PAINT: [u32; 4] = [0xEE6345, 0xE8A93C, 0x3F9C98, 0xEFE6D2];
    for o in objs.iter().filter(|o| o.mesh == table) { if !r.chance(LAID) { continue } let mut had: [Vec2; 4] = [Vec2::splat(9.0); 4]; let n = 2 + r.below(3);
        for k in 0..n { let p = vec2(r.range(-REACH.x, REACH.x), r.range(-REACH.y, REACH.y)); if p.distance(vec2(-0.3, 0.152)) < 0.2 || had.iter().any(|q| q.distance(p) < 0.16) { continue } had[k % 4] = p; let glass = r.chance(0.55); let c = mesh::rgb(if glass { *r.pick(&GLASS) } else { *r.pick(&PAINT) });
            new.push(WorldObject { mesh: if glass { bottle } else { tin }, pos: o.pos + o.rot * (vec3(p.x, TOP, p.y) * o.scale), rot: o.rot * Quat::from_rotation_y(r.range(0.0, std::f32::consts::TAU)), scale: 1.0, tint: [c[0], c[1], c[2], 255], harvest: None, surface: if glass { Surface::Glass } else { Surface::Metal }, solid: false }) } }
    objs.append(&mut new)
}
