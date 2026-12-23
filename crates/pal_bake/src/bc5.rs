//! BC5 (two BC4 channels) for tangent-space normals.
use rayon::prelude::*;

fn palette(a: u8, b: u8) -> [f32; 8] { let (x, y) = (a as f32, b as f32); let mut p = [x, y, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]; if a > b { for i in 1..7 { p[i + 1] = ((7 - i) as f32 * x + i as f32 * y) / 7.0 } } else { for i in 1..5 { p[i + 1] = ((5 - i) as f32 * x + i as f32 * y) / 5.0 } p[7] = 255.0 } p }
fn fit(v: &[f32; 16], a: u8, b: u8) -> (f32, [u8; 16]) { let p = palette(a, b); let mut e = 0.0; let mut ix = [0u8; 16]; for i in 0..16 { let mut best = (f32::MAX, 0); for (k, q) in p.iter().enumerate() { let d = (q - v[i]).powi(2); if d < best.0 { best = (d, k as u8) } } e += best.0; ix[i] = best.1 } (e, ix) }
/// One 8-byte channel block.
pub fn encode4(v: &[f32; 16]) -> [u8; 8] {
    let (lo, hi) = v.iter().fold((255.0f32, 0.0f32), |a, x| (a.0.min(*x), a.1.max(*x))); let r = |x: f32| x.round().clamp(0.0, 255.0) as u8; let (mut a, mut b) = (r(hi), r(lo)); if a == b { if a < 255 { a += 1 } else { b -= 1 } }
    let mut best = (fit(v, a, b), a, b);
    // least-squares refit of the end points
    for _ in 0..2 { let (mut xx, mut xy, mut yy, mut xv, mut yv) = (0.0f32, 0.0, 0.0, 0.0, 0.0); for i in 0..16 { let k = best.0.1[i]; let t = match k { 0 => 0.0, 1 => 1.0, k => (k - 1) as f32 / 7.0 }; let s = 1.0 - t; xx += s * s; xy += s * t; yy += t * t; xv += s * v[i]; yv += t * v[i] }
        let d = xx * yy - xy * xy; if d.abs() < 1e-6 { break } let (p, q) = (r((xv * yy - yv * xy) / d), r((yv * xx - xv * xy) / d)); if p <= q { break } let f = fit(v, p, q); if f.0 < best.0.0 { best = (f, p, q) } else { break } }
    let mut o = [0u8; 8]; o[0] = best.1; o[1] = best.2; let mut bits = 0u64; for i in 0..16 { bits |= (best.0.1[i] as u64) << (3 * i) } o[2..8].copy_from_slice(&bits.to_le_bytes()[..6]); o
}
pub fn decode4(b: &[u8]) -> [f32; 16] { let p = palette(b[0], b[1]); let mut t = [0u8; 8]; t[..6].copy_from_slice(&b[2..8]); let x = u64::from_le_bytes(t); std::array::from_fn(|i| p[(x >> (3 * i) & 7) as usize]) }
/// `xy` in 0..1, row-major, n x n.
pub fn encode(xy: &[[f32; 2]], n: usize) -> Vec<u8> {
    let bn = n.div_ceil(4); let mut o = vec![0u8; bn * bn * 16];
    o.par_chunks_mut(bn * 16).enumerate().for_each(|(by, row)| for bx in 0..bn { for c in 0..2 { let v: [f32; 16] = std::array::from_fn(|i| xy[(by * 4 + i / 4).min(n - 1) * n + (bx * 4 + i % 4).min(n - 1)][c] * 255.0); row[bx * 16 + c * 8..][..8].copy_from_slice(&encode4(&v)) } });
    o
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn round_trip() { let mut r = pal_core::math::Rng::new(9); let mut worst = 0.0f32; for _ in 0..3000 { let c = r.range(0.0, 255.0); let s = r.range(0.0, 40.0); let v: [f32; 16] = std::array::from_fn(|_| (c + r.range(-s, s)).clamp(0.0, 255.0)); let d = decode4(&encode4(&v)); for i in 0..16 { worst = worst.max((d[i] - v[i]).abs()) } } assert!(worst < 9.0, "{worst}"); let d = decode4(&encode4(&[128.0; 16])); assert!(d.iter().all(|x| *x == 128.0)); } }
