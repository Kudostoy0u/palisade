//! BC7 mode-6 encoder/decoder (RGBA 7.7.7.7 + p-bit endpoints, 4-bit indices). PCA line fit + least-squares refinement,
//! written as plain fixed-size array loops so LLVM vectorises them.
use rayon::prelude::*;
const W: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];
const WF: [f32; 16] = { let mut o = [0.0; 16]; let mut i = 0; while i < 16 { o[i] = W[i] as f32 / 64.0; i += 1 } o };

type Soa = [[f32; 16]; 4];

/// Snap an endpoint to 7 bits + shared p-bit. Returns (7-bit values, p, reconstructed 8-bit values).
#[inline(always)]
fn quant(e: [f32; 4], w: &[f32; 4]) -> ([u32; 4], u32, [f32; 4]) {
    let mut best = ([0; 4], 0, [0.0; 4]); let mut be = f32::MAX;
    for p in 0..2u32 {
        let mut q = [0u32; 4]; let mut r = [0.0f32; 4]; let mut err = 0.0;
        for c in 0..4 { let k = ((e[c] - p as f32) * 0.5 + 0.5).clamp(0.0, 127.0) as u32; q[c] = k; r[c] = (k * 2 + p) as f32; err += w[c] * (r[c] - e[c]) * (r[c] - e[c]); }
        if err < be { be = err; best = (q, p, r) }
    }
    best
}

#[inline(always)]
fn assign(b: &Soa, w: &[f32; 4], e0: &[f32; 4], e1: &[f32; 4]) -> ([f32; 16], f32) {
    let mut d = [0.0f32; 4]; let mut l2 = 0.0;
    for c in 0..4 { d[c] = e1[c] - e0[c]; l2 += w[c] * d[c] * d[c]; }
    let k = if l2 > 1e-6 { 15.0 / l2 } else { 0.0 };
    let mut t = [0.0f32; 16];
    for c in 0..4 { let s = w[c] * d[c] * k; for i in 0..16 { t[i] += (b[c][i] - e0[c]) * s; } }
    for i in 0..16 { t[i] = (t[i].clamp(0.0, 15.0) + 0.5).floor(); }
    // Index weights are k/64 with k = round(64 i / 15); t/15 is within 0.4% of them, good enough for the error estimate.
    let mut e = [0.0f32; 16];
    for c in 0..4 { let s = d[c] / 15.0; for i in 0..16 { let q = e0[c] + t[i] * s - b[c][i]; e[i] += w[c] * q * q; } }
    let mut s = 0.0; for i in 0..16 { s += e[i] }
    (t, s)
}

/// Encode 16 RGBA texels (row-major). `w` = per-channel error weights.
pub fn encode_block(px: &[[u8; 4]; 16], w: &[f32; 4]) -> [u8; 16] {
    let mut b: Soa = [[0.0; 16]; 4];
    for i in 0..16 { for c in 0..4 { b[c][i] = px[i][c] as f32 } }
    let mut mean = [0.0f32; 4]; let (mut lo, mut hi) = ([255.0f32; 4], [0.0f32; 4]);
    for c in 0..4 { let mut s = 0.0; for i in 0..16 { s += b[c][i]; lo[c] = lo[c].min(b[c][i]); hi[c] = hi[c].max(b[c][i]) } mean[c] = s / 16.0; }
    let range = (0..4).map(|c| hi[c] - lo[c]).fold(0.0, f32::max);
    if range < 0.5 { let (q, p, _) = quant(mean, w); return pack(q, q, p, p, &[0; 16]); }
    // PCA in weighted space
    let sw = [w[0].sqrt(), w[1].sqrt(), w[2].sqrt(), w[3].sqrt()];
    let mut z: Soa = [[0.0; 16]; 4];
    for c in 0..4 { for i in 0..16 { z[c][i] = (b[c][i] - mean[c]) * sw[c]; } }
    let mut cov = [[0.0f32; 4]; 4];
    for a in 0..4 { for c in a..4 { let mut s = 0.0; for i in 0..16 { s += z[a][i] * z[c][i] } cov[a][c] = s; cov[c][a] = s; } }
    let m = (0..4).max_by(|&a, &c| cov[a][a].total_cmp(&cov[c][c])).unwrap_or(0);
    let mut v = cov[m];
    for _ in 0..5 {
        let mut n = [0.0f32; 4]; for a in 0..4 { for c in 0..4 { n[a] += cov[a][c] * v[c] } }
        let l = n.iter().fold(1e-20f32, |s, x| s.max(x.abs())); for a in 0..4 { v[a] = n[a] / l }
    }
    let l = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9); for a in 0..4 { v[a] /= l }
    let mut t = [0.0f32; 16]; for c in 0..4 { for i in 0..16 { t[i] += z[c][i] * v[c] } }
    let (mut t0, mut t1) = (f32::MAX, f32::MIN); for i in 0..16 { t0 = t0.min(t[i]); t1 = t1.max(t[i]) }
    let ep = |t: f32| { let mut o = [0.0; 4]; for c in 0..4 { o[c] = (mean[c] + v[c] * t / sw[c].max(1e-6)).clamp(0.0, 255.0) } o };
    let (mut e0, mut e1) = (ep(t0), ep(t1));
    let mut best = ([0u32; 4], [0u32; 4], 0, 0, [0.0f32; 16]); let mut be = f32::MAX;
    for it in 0..3 {
        let (q0, p0, r0) = quant(e0, w); let (q1, p1, r1) = quant(e1, w);
        let (idx, err) = assign(&b, w, &r0, &r1);
        if err < be { let gain = be - err; be = err; best = (q0, q1, p0, p1, idx); if it > 0 && gain < err * 0.02 { break } } else { break }
        if it == 2 || err < 4.0 { break }
        // least squares endpoints for these indices
        let (mut aa, mut ab, mut bb) = (0.0f32, 0.0, 0.0); let mut wt = [0.0f32; 16];
        for i in 0..16 { let k = WF[idx[i] as usize & 15]; wt[i] = k; aa += (1.0 - k) * (1.0 - k); ab += k * (1.0 - k); bb += k * k; }
        let det = aa * bb - ab * ab; if det.abs() < 1e-4 { break }
        for c in 0..4 {
            let (mut xa, mut xb) = (0.0f32, 0.0f32); for i in 0..16 { xa += (1.0 - wt[i]) * b[c][i]; xb += wt[i] * b[c][i]; }
            e0[c] = ((xa * bb - xb * ab) / det).clamp(0.0, 255.0); e1[c] = ((xb * aa - xa * ab) / det).clamp(0.0, 255.0);
        }
    }
    let mut idx = [0u32; 16]; for i in 0..16 { idx[i] = best.4[i] as u32 }
    pack(best.0, best.1, best.2, best.3, &idx)
}

fn pack(mut q0: [u32; 4], mut q1: [u32; 4], mut p0: u32, mut p1: u32, idx: &[u32; 16]) -> [u8; 16] {
    let flip = idx[0] >= 8; // anchor index must have a zero MSB
    if flip { std::mem::swap(&mut q0, &mut q1); std::mem::swap(&mut p0, &mut p1); }
    let mut v: u128 = 1 << 6; let mut s = 7;
    for c in 0..4 { v |= (q0[c] as u128) << s; v |= (q1[c] as u128) << (s + 7); s += 14; }
    v |= (p0 as u128) << 63; v |= (p1 as u128) << 64; s = 65;
    for (i, &k) in idx.iter().enumerate() { let k = if flip { 15 - k } else { k }; v |= (k as u128) << s; s += if i == 0 { 3 } else { 4 }; }
    v.to_le_bytes()
}

/// Reference decoder for mode 6 blocks (tests, previews). Other modes decode to magenta.
pub fn decode_block(b: &[u8]) -> [[u8; 4]; 16] {
    let mut a = [0u8; 16]; a.copy_from_slice(&b[..16]); let v = u128::from_le_bytes(a);
    if v & 0x7f != 0x40 { return [[255, 0, 255, 255]; 16] }
    let g = |s: usize, n: u32| ((v >> s) & ((1u128 << n) - 1)) as i32;
    let (p0, p1) = (g(63, 1), g(64, 1)); let mut e = [[0i32; 4]; 2];
    for c in 0..4 { e[0][c] = g(7 + c * 14, 7) * 2 + p0; e[1][c] = g(14 + c * 14, 7) * 2 + p1; }
    let mut o = [[0u8; 4]; 16]; let mut s = 65;
    for i in 0..16 { let n = if i == 0 { 3 } else { 4 }; let w = W[g(s, n) as usize]; s += n as usize; for c in 0..4 { o[i][c] = (((64 - w) * e[0][c] + w * e[1][c] + 32) >> 6) as u8 } }
    o
}

/// Encode a square RGBA8 image into `out` (max(1,n/4)^2 * 16 bytes).
pub fn encode(px: &[[u8; 4]], n: usize, w: &[f32; 4], out: &mut [u8]) {
    let bn = n.div_ceil(4);
    out.par_chunks_mut(bn * 16).with_min_len(8).enumerate().for_each(|(by, row)| for bx in 0..bn {
        let mut t = [[0u8; 4]; 16];
        for y in 0..4 { for x in 0..4 { t[y * 4 + x] = px[(by * 4 + y).min(n - 1) * n + (bx * 4 + x).min(n - 1)] } }
        row[bx * 16..bx * 16 + 16].copy_from_slice(&encode_block(&t, w));
    });
}
pub fn decode(b: &[u8], n: usize) -> Vec<[u8; 4]> {
    let bn = n.div_ceil(4); let mut o = vec![[0u8; 4]; n * n];
    for by in 0..bn { for bx in 0..bn { let t = decode_block(&b[(by * bn + bx) * 16..]); for y in 0..4 { for x in 0..4 { let (px, py) = (bx * 4 + x, by * 4 + y); if px < n && py < n { o[py * n + px] = t[y * 4 + x] } } } } }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() {
        let mut r = pal_core::math::Rng::new(3); let w = [1.0; 4];
        for _ in 0..500 { // colours on a line must survive almost exactly
            let a: Vec<f32> = (0..4).map(|_| r.range(0.0, 255.0)).collect(); let b: Vec<f32> = (0..4).map(|_| r.range(0.0, 255.0)).collect();
            let mut t = [[0u8; 4]; 16]; for i in 0..16 { let k = r.f(); for c in 0..4 { t[i][c] = (a[c] + (b[c] - a[c]) * k) as u8 } }
            let d = decode_block(&encode_block(&t, &w)); for i in 0..16 { for c in 0..4 { assert!((d[i][c] as i32 - t[i][c] as i32).abs() <= 14, "{:?} {:?}", d[i], t[i]) } }
        }
        let s = [[128, 128, 200, 255]; 16]; let d = decode_block(&encode_block(&s, &w)); for i in 0..16 { for c in 0..4 { assert!((d[i][c] as i32 - s[i][c] as i32).abs() <= 1) } }
    }
}
