//! The library's example buildings, resolved to mesh names and helpers for checking them.
#![allow(dead_code)]
use pal_core::*;
use pal_props::kit;
pub use pal_props::kit::example::LAYOUTS;
pub struct Placed { pub name: String, pub pos: Vec3, pub yaw: f32, pub tint: [u8; 4] }
pub struct House { pub parts: Vec<Placed>, pub lights: Vec<Vec3>, pub half: Vec2, pub tall: bool, pub ex: kit::example::Example }
/// A finished building, front to the north, ground floor at y = 0.
pub fn house(style: &str, finish: u8, seed: u32, layout: u8) -> House { let look = kit::scheme(seed, 0); let ex = kit::example::example(style, layout); House { parts: ex.parts.iter().map(|p| Placed { name: ex.mesh(p, finish), pos: p.pos, yaw: p.yaw, tint: ex.tint(p, &look) }).collect(), lights: ex.lights.clone(), half: vec2(ex.size.0 as f32, ex.size.1 as f32) * 2.5, tall: ex.storeys > 1, ex } }
impl House {
    pub fn mesh(&self, reg: &MeshRegistry, lod: usize, glass: bool) -> MeshData { let mut o = MeshData::new(); for p in &self.parts { let l = &reg.asset(reg.id(&p.name)).lods; let mut m = l[lod.min(l.len() - 1)].clone().transform(Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.pos)); for v in &mut m.verts { if v.flags & 1 != 0 { for k in 0..3 { v.col[k] = (v.col[k] as f32 * p.tint[k] as f32 / 255.0) as u8 } } } if !glass { m.idx = m.idx.chunks(3).filter(|c| m.verts[c[0] as usize].mat != Mat::Glass as u8).flatten().copied().collect() } o.append(&m); } o }
    pub fn phys(&self, reg: &MeshRegistry, ground: f32) -> phys::PhysWorld { let mut w = phys::PhysWorld::new(phys::HeightField::flat(65, 4.0, ground)); for (i, p) in self.parts.iter().enumerate() { w.add_all(&reg.asset(reg.id(&p.name)).shapes, p.pos, Quat::from_rotation_y(p.yaw), 1.0, phys::Owner::Object(i as u32)); } w }
}
