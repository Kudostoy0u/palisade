//! The library's example buildings, resolved to mesh names and helpers for checking them.
#![allow(dead_code)]
use pal_core::*;
use pal_props::kit;
pub use pal_props::kit::example::LAYOUTS;
pub struct Placed { pub name: String, pub pos: Vec3, pub yaw: f32, pub tint: [u8; 4] }
pub struct House { pub parts: Vec<Placed>, pub lights: Vec<Vec3>, pub half: Vec2, pub tall: bool, pub ex: kit::example::Example }
/// A finished building, front to the north, ground floor at y = 0.
/// Set to leave out the splash bands and window states: the "before" of a cost comparison.
#[allow(dead_code)] pub static PLAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn house(style: &str, finish: u8, seed: u32, layout: u8) -> House { let plain = PLAIN.load(std::sync::atomic::Ordering::Relaxed); let look = kit::scheme(seed, 0); let ex = kit::example::example(style, layout); let mut parts: Vec<Placed> = ex.parts.iter().map(|p| Placed { name: if p.pos.y < 0.5 && !plain { kit::ground_name(style, p.part, finish) } else { ex.mesh(p, finish) }, pos: p.pos, yaw: p.yaw, tint: ex.tint(p, &look) }).collect();
    for p in ex.parts.iter().filter(|p| !plain && kit::dress::PARTS.contains(&p.part)) { let (col, floor) = (((p.pos.x + p.pos.z) / 5.0 + 20.0).round() as u32, (p.pos.y / 4.0).round() as u32); if let Some(s) = kit::dress::pick(seed, col, floor).filter(|s| *s == "plant" || *s == "lit" && !p.part.starts_with("wall_window")) { let c = kit::dress::CLOTH; let tint = if s == "blind" { c[4] } else { c[((seed / 7 + floor) % 6) as usize] }; if let Some(name) = kit::dress(style, p.part, s) { parts.push(Placed { name, pos: p.pos, yaw: p.yaw, tint }) } } }
    House { parts, lights: ex.lights.clone(), half: vec2(ex.size.0 as f32, ex.size.1 as f32) * 2.5, tall: ex.storeys > 1, ex } }
impl House {
    pub fn mesh(&self, reg: &MeshRegistry, lod: usize, glass: bool) -> MeshData { let mut o = MeshData::new(); for p in &self.parts { let l = &reg.asset(reg.id(&p.name)).lods; let mut m = l[lod.min(l.len() - 1)].clone().transform(Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.pos)); for v in &mut m.verts { if v.flags & 1 != 0 { for k in 0..3 { v.col[k] = (v.col[k] as f32 * p.tint[k] as f32 / 255.0) as u8 } } } if !glass { m.idx = m.idx.chunks(3).filter(|c| m.verts[c[0] as usize].mat != Mat::Glass as u8).flatten().copied().collect() } o.append(&m); } o }
    pub fn phys(&self, reg: &MeshRegistry, ground: f32) -> phys::PhysWorld { let mut w = phys::PhysWorld::new(phys::HeightField::flat(65, 4.0, ground)); for (i, p) in self.parts.iter().enumerate() { w.add_all(&reg.asset(reg.id(&p.name)).shapes, p.pos, Quat::from_rotation_y(p.yaw), 1.0, phys::Owner::Object(i as u32)); } w }
}

/// A row of narrow shophouses, 5 m each and 10 m deep, fronts towards -Z along z = 0, floor at y = 0, middle of the row at x = 0: `put(name, position, yaw)`.
#[allow(dead_code)]
pub fn shop_row(put: &mut dyn FnMut(&str, Vec3, f32)) {
    use std::f32::consts::PI; let sfx = |f: usize| ["", ".b", ".c", ".d"][f % 4]; let k = |p: &str, f: usize| format!("kit/shophouse/{p}{}", sfx(f)); let (e, w) = (pal_props::kit::yaw_facing('E'), pal_props::kit::yaw_facing('W'));
    // plaster, upper front, roof finish, storeys, eave half a metre up; the last house is the tea house
    let row: [(usize, &str, usize, i32, bool); 6] = [(1, "upper_b", 0, 2, false), (0, "upper_a", 1, 2, true), (2, "upper_c", 0, 3, false), (3, "upper_a", 0, 2, false), (0, "upper_b", 1, 2, true), (1, "upper_c", 2, 2, false)];
    let top = |h: &(usize, &str, usize, i32, bool)| h.3 as f32 * 4.0 + if h.4 { 0.5 } else { 0.0 }; let n = row.len();
    for (i, h) in row.iter().enumerate() { let x = (i as f32 - (n as f32 - 1.0) * 0.5) * 5.0; let y = top(h); put(&k("shutter_front", h.0), vec3(x, 0.0, 0.0), 0.0); put(&k("arcade", h.0), vec3(x, 0.0, 0.0), 0.0); put(&k("side_wall", h.0), vec3(x, 0.0, 10.0), PI);
        for s in 1..h.3 { put(&k(h.1, h.0), vec3(x, s as f32 * 4.0, 0.0), 0.0); put(&k("upper_a", h.0), vec3(x, s as f32 * 4.0, 10.0), PI) } for s in 0..h.3 { for z in [2.5f32, 7.5] { put("kit/brick/floor", vec3(x, s as f32 * 4.0, z), 0.0) } }
        if h.4 { put(&k("wall_step", h.0), vec3(x, y - 0.5, 0.0), 0.0); put(&k("wall_step", h.0), vec3(x, y - 0.5, 10.0), PI) }
        put(&k("roof_slope", h.2), vec3(x, y, 2.5), 0.0); put(&k("roof_slope", h.2), vec3(x, y, 7.5), PI); put(&k("roof_ridge", h.2), vec3(x, y + 2.5, 5.0), 0.0); if i != 2 { put("kit/shophouse/gallery_rail", vec3(x, 4.0, -2.43), 0.0) } }
    // party walls: as high as the higher neighbour
    for i in 0..=n { let x = (i as f32 - n as f32 * 0.5) * 5.0; let own = if i == 0 { &row[0] } else if i == n || top(&row[i - 1]) >= top(&row[i]) { &row[i - 1] } else { &row[i] }; let y = top(own); let yaw = if i > 0 && std::ptr::eq(own, &row[i - 1]) { e } else { w }; let f = own.0;
        for s in 0..own.3 { for z in [2.5f32, 7.5] { put(&k("side_wall", f), vec3(x, s as f32 * 4.0, z), yaw) } } if own.4 { for z in [2.5f32, 7.5] { put(&k("wall_step", f), vec3(x, y - 0.5, z), yaw) } }
        for z in [2.5f32, 7.5] { let g = pal_props::kit::gable_for(yaw, vec2(0.0, 5.0 - z)); put(&k(if g == "gable_l" { "party_l" } else { "party_r" }, f), vec3(x, y, z), yaw) } }
}
