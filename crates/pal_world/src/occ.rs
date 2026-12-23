//! 1 m occupancy raster used to keep scatter off roads, buildings and authored props.
use pal_core::*;
const N: usize = 2048;
/// Bit 0: solid thing here, bit 1: road/paved, bit 2: authored yard (keep trees sparse).
pub struct Occ { pub m: Vec<u8> }
pub const SOLID: u8 = 1; pub const ROAD: u8 = 2; pub const YARD: u8 = 4;
impl Occ {
    pub fn new() -> Self { Occ { m: vec![0; N * N] } }
    fn ix(x: f32, z: f32) -> Option<usize> { let (i, j) = ((x + WORLD_HALF).floor() as i32, (z + WORLD_HALF).floor() as i32); (i >= 0 && j >= 0 && i < N as i32 && j < N as i32).then(|| j as usize * N + i as usize) }
    pub fn at(&self, x: f32, z: f32) -> u8 { Self::ix(x, z).map_or(SOLID, |i| self.m[i]) }
    /// Union of flags inside a disc.
    pub fn disc(&self, p: Vec2, r: f32) -> u8 { let k = r.ceil() as i32; let mut f = 0; for j in -k..=k { for i in -k..=k { if ((i * i + j * j) as f32) <= (r + 0.5) * (r + 0.5) { f |= self.at(p.x + i as f32, p.y + j as f32) } } } f }
    pub fn mark_disc(&mut self, p: Vec2, r: f32, f: u8) { let k = r.ceil() as i32; for j in -k..=k { for i in -k..=k { if ((i * i + j * j) as f32) <= (r + 0.5) * (r + 0.5) { if let Some(q) = Self::ix(p.x + i as f32, p.y + j as f32) { self.m[q] |= f } } } } }
    pub fn mark_rect(&mut self, lo: Vec2, hi: Vec2, f: u8) { for z in lo.y.floor() as i32..hi.y.ceil() as i32 { for x in lo.x.floor() as i32..hi.x.ceil() as i32 { if let Some(q) = Self::ix(x as f32 + 0.5, z as f32 + 0.5) { self.m[q] |= f } } } }
    /// Footprint of a placed mesh (oriented rectangle from its bounds) grown by `grow`.
    pub fn mark_obj(&mut self, o: &WorldObject, reg: &MeshRegistry, grow: f32, f: u8) { let a = reg.asset(o.mesh); let c = (a.min + a.max) * 0.5; let h = (a.max - a.min) * 0.5 * o.scale + grow; let w = o.pos + o.rot * (c * o.scale); let (r, b) = (o.rot * Vec3::X, o.rot * Vec3::Z); let (u, v) = (vec2(r.x, r.z).normalize_or(Vec2::X), vec2(b.x, b.z).normalize_or(Vec2::Y));
        let k = (h.x + h.z).ceil() as i32; for j in -k..=k { for i in -k..=k { let q = vec2(i as f32, j as f32); if q.dot(u).abs() <= h.x + 0.4 && q.dot(v).abs() <= h.z + 0.4 { if let Some(q) = Self::ix(w.x + q.x, w.z + q.y) { self.m[q] |= f } } } } }
}
impl Default for Occ { fn default() -> Self { Self::new() } }
