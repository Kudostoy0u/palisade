//! Standing crops, read back from the placed `nature/crop_*` patches: how tall is the plant cover here, and how much of a sight line runs through it.
use crate::{asset::MeshRegistry, world::*};
use glam::*;

const N: usize = 1024;
/// 2 m grid over the island, plant height in decimetres.
pub struct CropMap { cell: Vec<u8> }
impl CropMap {
    pub fn new(w: &WorldData, reg: &MeshRegistry) -> Self { let mut cell = vec![0u8; N * N];
        for o in &w.objects { let a = reg.asset(o.mesh); /* a torn border (`_e`) slopes down to the ground: it hides nobody */ if !a.name.starts_with("nature/crop_") || a.name.ends_with("_e") { continue } let h = (a.max.y * o.scale * 10.0).clamp(0.0, 255.0) as u8; Self::under(o, &a.name, |k| if let Some(k) = cell.get_mut(k as usize) { *k = (*k).max(h) }) }
        CropMap { cell } }
    /// The cells that a placed patch `nature/crop_*` named `name` covers.
    pub fn under(o: &WorldObject, name: &str, mut f: impl FnMut(u32)) { let r = if name.ends_with("_s") { 1.0 } else { 2.0 }; let u = (o.rot * Vec3::X).xz().normalize_or(Vec2::X); let v = u.perp(); let c = o.pos.xz();
        let q = |v: Vec2| ((v + WORLD_HALF) * 0.5).floor().clamp(Vec2::ZERO, Vec2::splat(N as f32 - 1.0)).as_ivec2(); let (lo, hi) = (q(c - r * 1.42), q(c + r * 1.42));
        for z in lo.y..=hi.y { for x in lo.x..=hi.x { let d = vec2(x as f32, z as f32) * 2.0 + 1.0 - WORLD_HALF - c; if d.dot(u).abs() <= r + 0.2 && d.dot(v).abs() <= r + 0.2 { f((z as usize * N + x as usize) as u32) } } } }
    /// Nothing stands in this cell any more (`under`): a harvester came by.
    pub fn mow(&mut self, cell: u32) { if let Some(k) = self.cell.get_mut(cell as usize) { *k = 0 } }
    /// height in metres of the crop standing at (x, z), 0 on open ground
    pub fn height(&self, p: Vec2) -> f32 { let q = (p + WORLD_HALF) * 0.5; if q.x < 0.0 || q.y < 0.0 || q.x >= N as f32 || q.y >= N as f32 { return 0.0 } self.cell[q.y as usize * N + q.x as usize] as f32 * 0.1 }
    /// metres of the line from `eye` to `to` that run through standing crop
    pub fn depth(&self, eye: Vec3, to: Vec3, ground: impl Fn(Vec2) -> f32) -> f32 { let l = eye.distance(to); if l.is_nan() { return 0.0 } let n = l.min(400.0).ceil().max(1.0) as i32; let step = l / n as f32; (0..n).filter(|i| { let p = eye.lerp(to, (*i as f32 + 0.5) / n as f32); let h = self.height(p.xz()); h > 0.0 && p.y < ground(p.xz()) + h }).count() as f32 * step }
}
