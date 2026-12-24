//! Hand-placed regions of the island, shared by ground colours, vegetation and the map.
use pal_core::math::*;
use pal_core::*;

/// Weights 0..1 (not normalised). `snow` comes from altitude.
#[derive(Clone, Copy, Default, Debug)]
pub struct Biome { pub pine: f32, pub broad: f32, pub autumn: f32, pub wet: f32, pub farm: f32, pub palm: f32, pub meadow: f32, pub snow: f32 }

const fn dirs() -> [(f32, f32); 16] { // unit vectors every 22.5 degrees
    const A: f32 = 0.923_879_5; const B: f32 = 0.382_683_43; const C: f32 = 0.707_106_77;
    [(1., 0.), (A, B), (C, C), (B, A), (0., 1.), (-B, A), (-C, C), (-A, B), (-1., 0.), (-A, -B), (-C, -C), (-B, -A), (0., -1.), (B, -A), (C, -C), (A, -B)]
}
const DIRS: [(f32, f32); 16] = dirs();
/// Table-driven gradient noise in about [-1, 1]; several times faster than `math::noise2`, for per-vertex work.
#[inline]
pub fn gn(p: Vec2, seed: u32) -> f32 {
    let (fx, fy) = (p.x.floor(), p.y.floor()); let (x, y) = (p.x - fx, p.y - fy); let (ix, iy) = (fx as i32 as u32, fy as i32 as u32);
    let g = |dx: u32, dy: u32| { let mut h = ix.wrapping_add(dx).wrapping_mul(0x8da6_b343) ^ iy.wrapping_add(dy).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f); h ^= h >> 15; h = h.wrapping_mul(0x2c1b_3c6d); h ^= h >> 13;
        let d = DIRS[(h >> 20) as usize & 15]; d.0 * (x - dx as f32) + d.1 * (y - dy as f32) };
    let (u, v) = (x * x * x * (x * (x * 6.0 - 15.0) + 10.0), y * y * y * (y * (y * 6.0 - 15.0) + 10.0));
    let (a, b) = (g(0, 0), g(0, 1)); let (a, b) = (a + (g(1, 0) - a) * u, b + (g(1, 1) - b) * u); (a + (b - a) * v) * 1.5
}
/// Fractal sum of `gn`, normalised to about [-1, 1].
#[inline]
pub fn gfb(mut p: Vec2, oct: u32, seed: u32) -> f32 { let (mut a, mut s, mut n) = (1.0, 0.0, 0.0); for o in 0..oct { s += a * gn(p, seed.wrapping_add(o * 17)); n += a; a *= 0.5; p = vec2(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 11.3 } s / n }

fn blob(p: Vec2, x: f32, z: f32, rx: f32, rz: f32) -> f32 { let q = (p - vec2(x, z)) / vec2(rx, rz); let l = q.length_squared(); if l > 1.26 { return 0.0 } 1.0 - smoothstep(0.62, 1.12, l.sqrt()) }
/// `h` = terrain height at p. Snow by altitude alone; regions with a snowline of their own are in [`biome_with`].
pub fn biome(p0: Vec2, h: f32) -> Biome { biome_with(&[], p0, h) }
/// As `biome`, with the local snowlines of the plan.
pub fn biome_with(lines: &[crate::plan::Snowline], p0: Vec2, h: f32) -> Biome {
    let p = p0 + vec2(gfb(p0 / 130.0, 3, 901), gfb(p0 / 130.0, 3, 902)) * 60.0;
    let b = |x, z, rx, rz| blob(p, x, z, rx, rz);
    let mut o = Biome {
        pine: b(-470., 110., 250., 190.).max(b(-450., -420., 400., 340.)).max(b(-770., -330., 170., 260.)),
        broad: b(20., -640., 300., 190.).max(b(500., -590., 260., 190.)).max(b(690., -390., 200., 170.)).max(b(300., -260., 170., 130.) * 0.8).max(b(-180., 730., 250., 130.) * 0.9),
        autumn: b(360., 370., 215., 165.), wet: b(-20., 275., 150., 140.), farm: b(-210., 520., 240., 170.).max(b(690., 440., 130., 120.) * 0.7),
        palm: 0.0, meadow: b(230., 0., 330., 210.).max(b(-650., 330., 260., 170.)).max(b(560., 40., 300., 260.) * 0.5), snow: { let (mut lo, mut z) = (78.0f32, 0.0f32); for l in lines { let k = 1.0 - smoothstep(0.0, l.fade.max(1.0), (l.lo - p0).max(p0 - l.hi).max(Vec2::ZERO).length()); let y = lerp(78.0, l.line, k); if y < lo { lo = y; z = k } } if h < lo - 18.0 { 0.0 } else { smoothstep(lo, lo + 15.0 - 6.0 * z, h + gfb(p0 / 28.0, 3, 77) * (10.0 - 5.0 * z)) } } };
    o.palm = (1.0 - smoothstep(4.0, 8.0, h)) * smoothstep(-100., 240., p.y + p.x * 0.25) * (1.0 - o.wet);
    o.wet *= 1.0 - smoothstep(5.0, 10.0, h); o.pine *= 1.0 - 0.75 * o.snow;
    o
}
