//! One description per message, used three ways: a struct's `visit` names every field once, and from that come its packed form, its widths and the way back.
//! Packed forms are lists of small numbers, so a message can be sent as "what changed since the one you confirmed".
use crate::bits::*;
use pal_core::*;

/// `Get`: numbers, how many have been read, and who reads (see [`swap`]).
pub enum Cx<'a> { Put(&'a mut Vec<u32>), Get(&'a [u32], usize, u32), Width(&'a mut Vec<u8>) }
/// On their own screen every player is actor 0, as in an offline match; the actor who is 0 on the server gets the number that became free.
pub fn swap(id: u32, me: u32) -> u32 { if id == me { 0 } else if id == 0 { me } else { id } }
/// Positions: 1/64 m. The island is 2 km across, heights go from the sea floor to the Courier.
const XZ: (f32, u8) = (1024.0 * 1.6, 18);
const Y: (f32, f32, u8) = (-100.0, 924.0, 16);
impl Cx<'_> {
    pub fn u(&mut self, v: &mut u32, bits: u8) { match self { Cx::Put(o) => o.push(*v & (((1u64 << bits) - 1) as u32)), Cx::Get(s, k, _) => { *v = s.get(*k).copied().unwrap_or(0); *k += 1 } Cx::Width(w) => w.push(bits) } }
    pub fn u8(&mut self, v: &mut u8, bits: u8) { let mut x = *v as u32; self.u(&mut x, bits); *v = x as u8 }
    pub fn u16(&mut self, v: &mut u16, bits: u8) { let mut x = *v as u32; self.u(&mut x, bits); *v = x as u16 }
    pub fn b(&mut self, v: &mut bool) { let mut x = *v as u32; self.u(&mut x, 1); *v = x == 1 }
    /// Exact. Nonsense arrives as 0.
    pub fn raw(&mut self, v: &mut f32) { let mut x = v.to_bits(); self.u(&mut x, 32); *v = Some(f32::from_bits(x)).filter(|f| f.is_finite()).unwrap_or(0.0) }
    pub fn q(&mut self, v: &mut f32, lo: f32, hi: f32, bits: u8) {
        // between -x and x nothing must stay nothing: a stick at rest would creep, a car would never stop
        let around_zero = (lo == -hi) as u64;
        let top = ((1u64 << bits) - 1 - around_zero) as f32;
        let mut x = if v.is_finite() { ((v.clamp(lo, hi) - lo) / (hi - lo) * top).round() as u32 } else { 0 };
        self.u(&mut x, bits);
        *v = lo + (x as f32 / top).min(1.0) * (hi - lo)
    }
    pub fn angle(&mut self, v: &mut f32, bits: u8) { let n = (1u64 << bits) as f32; let mut x = ((math::wrap_angle(*v) / std::f32::consts::TAU + 0.5) * n).round() as i64 as u32 & (((1u64 << bits) - 1) as u32); self.u(&mut x, bits); *v = (x as f32 / n - 0.5) * std::f32::consts::TAU }
    pub fn pos(&mut self, v: &mut Vec3) { self.q(&mut v.x, -XZ.0, XZ.0, XZ.1); self.q(&mut v.y, Y.0, Y.1, Y.2); self.q(&mut v.z, -XZ.0, XZ.0, XZ.1) }
    pub fn raw3(&mut self, v: &mut Vec3) { self.raw(&mut v.x); self.raw(&mut v.y); self.raw(&mut v.z) }
    pub fn dir(&mut self, v: &mut Vec3) { for k in 0..3 { self.q(&mut v[k], -1.0, 1.0, 11) } if matches!(self, Cx::Get(..)) { *v = v.normalize_or(Vec3::Y) } }
    pub fn vel(&mut self, v: &mut Vec3) { for k in 0..3 { self.q(&mut v[k], -100.0, 100.0, 12) } }
    pub fn actor(&mut self, v: &mut u32) { self.u(v, 8); if let Cx::Get(_, _, me) = self { *v = swap(*v, *me) } }
    pub fn someone(&mut self, v: &mut Option<u32>) { let mut x = v.map_or(0, |a| a + 1); self.u(&mut x, 8); *v = x.checked_sub(1); if let Cx::Get(_, _, me) = self { *v = v.map(|a| swap(a, *me)) } }
    /// An enum by its place in a list of all its values; unknown numbers become the first.
    pub fn e<T: Copy + PartialEq>(&mut self, v: &mut T, all: &[T], bits: u8) { let mut x = all.iter().position(|a| a == v).unwrap_or(0) as u32; self.u(&mut x, bits); if let Some(t) = all.get(x as usize).or(all.first()) { *v = *t } }
}
pub trait Fields: Default { fn visit(&mut self, c: &mut Cx);
    fn pack(&self) -> Vec<u32> where Self: Clone { let mut v = Vec::with_capacity(64); self.clone().visit(&mut Cx::Put(&mut v)); v }
    fn unpack(v: &[u32]) -> Self { Self::unpack_for(v, 0) }
    /// As this player numbers the actors.
    fn unpack_for(v: &[u32], me: u32) -> Self { let mut s = Self::default(); s.visit(&mut Cx::Get(v, 0, me)); s }
    fn widths() -> Vec<u8> { let mut w = vec![]; Self::default().visit(&mut Cx::Width(&mut w)); w } }
/// Everything, no comparison.
pub fn put_all(w: &mut Writer, widths: &[u8], v: &[u32]) { for (x, n) in v.iter().zip(widths) { w.bits(*x, *n as u32) } }
pub fn get_all(r: &mut Reader, widths: &[u8]) -> Option<Vec<u32>> { widths.iter().map(|n| r.bits(*n as u32)).collect() }
/// Only what differs from `base` (empty = from nothing): one bit per group of six fields, one per field in a changed group.
pub fn put_delta(w: &mut Writer, widths: &[u8], base: &[u32], v: &[u32]) {
    let old = |k: usize| base.get(k).copied().unwrap_or(0);
    for g in (0..v.len()).step_by(6) { let end = (g + 6).min(v.len()); let any = (g..end).any(|k| v[k] != old(k)); w.bit(any); if !any { continue }
        for k in g..end { let c = v[k] != old(k); w.bit(c); if c { w.bits(v[k], widths[k] as u32) } } } }
pub fn get_delta(r: &mut Reader, widths: &[u8], base: &[u32]) -> Option<Vec<u32>> {
    let mut v: Vec<u32> = (0..widths.len()).map(|k| base.get(k).copied().unwrap_or(0)).collect();
    for g in (0..widths.len()).step_by(6) { if !r.bit()? { continue } for k in g..(g + 6).min(widths.len()) { if r.bit()? { v[k] = r.bits(widths[k] as u32)? } } } Some(v) }
use glam::*;
