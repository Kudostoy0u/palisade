//! The mixer's three inner loops, four samples or four voices at a time. NEON by hand because the compiler does not reliably
//! find it; the portable versions below define the behaviour and are tested against them.
pub const BLOCK: usize = 64;
/// source scratch: power of two so indexing can be masked; needs 4 * BLOCK + 80
pub const SCR: usize = 512;
pub type Buf = [f32; BLOCK];
#[derive(Clone, Copy)] pub struct Lane { pub a: f32, pub s1: f32, pub s2: f32 }
impl Default for Lane { fn default() -> Self { Lane { a: 1.0, s1: 0.0, s2: 0.0 } } }

/// Linear-interpolating read of one block starting at `base`, advancing `inc` per sample.
#[inline] pub fn resample(t: &mut Buf, src: &[f32; SCR], base: f32, inc: f32) {
    if (inc - 1.0).abs() < 1e-6 { let i = (base as usize).min(SCR - BLOCK - 1); let u = base - i as f32; let q = &src[i..i + BLOCK + 1]; for (o, w) in t.iter_mut().zip(q.windows(2)) { *o = w[0] + (w[1] - w[0]) * u } return }
    // 16.16 phase: integer adds and masked indices, no float-to-int round trips
    let q = (base * 65_536.0) as u32; let dq = (inc * 65_536.0) as u32;
    #[cfg(target_arch = "aarch64")] unsafe {
        use std::arch::aarch64::*; let mut q = q; let k = vdupq_n_f32(1.0 / 65_536.0); let s = src.as_ptr(); const M: usize = SCR - 2; // i and i + 1 both stay inside
        let mut ph = vmlaq_u32(vdupq_n_u32(q), vdupq_n_u32(dq), vld1q_u32([0u32, 1, 2, 3].as_ptr())); let step = vdupq_n_u32(dq.wrapping_mul(4)); let low = vdupq_n_u32(0xffff);
        for o in t.chunks_exact_mut(4) {
            let i = |n: u32| (((q.wrapping_add(dq.wrapping_mul(n))) >> 16) as usize).min(M); let p = |n: u32| vld1_f32(s.add(i(n))); // each load brings a sample and its neighbour
            let (x, y) = (vcombine_f32(p(0), p(1)), vcombine_f32(p(2), p(3))); let (a, b) = (vuzp1q_f32(x, y), vuzp2q_f32(x, y));
            vst1q_f32(o.as_mut_ptr(), vfmaq_f32(a, vsubq_f32(b, a), vmulq_f32(vcvtq_f32_u32(vandq_u32(ph, low)), k))); ph = vaddq_u32(ph, step); q = q.wrapping_add(dq.wrapping_mul(4));
        }
    }
    #[cfg(not(target_arch = "aarch64"))] resample_ref(t, src, q, dq)
}
#[allow(dead_code)] fn resample_ref(t: &mut Buf, src: &[f32; SCR], mut q: u32, dq: u32) { for o in t { let i = ((q >> 16) as usize).min(SCR - 2); let u = (q & 0xffff) as f32 * (1.0 / 65_536.0); *o = src[i] + (src[i + 1] - src[i]) * u; q = q.wrapping_add(dq) } }

/// Two-pole low-pass on up to four lanes. A recursive filter waits for its own last output, so one lane costs nearly as much as four.
#[inline] pub fn filter4(w: &mut [Buf], l: &mut [Lane]) {
    let n = w.len().min(l.len()).min(4); let mut p = [Lane::default(); 4]; p[..n].copy_from_slice(&l[..n]); let c = p.map(|p| 1.0 - p.a); let g = p.map(|p| p.a * p.a); let mut s1 = p.map(|p| p.s1 * p.a); let mut s2 = p.map(|p| p.s2);
    #[cfg(target_arch = "aarch64")] unsafe {
        use std::arch::aarch64::*; let mut spare = [[0.0f32; BLOCK]; 3]; let mut it = w[..n].iter_mut().chain(spare.iter_mut()).map(|b| b.as_mut_ptr()); let r: [*mut f32; 4] = std::array::from_fn(|_| it.next().unwrap_or(std::ptr::null_mut())); if r[3].is_null() { return }
        let (c, g) = (vld1q_f32(c.as_ptr()), vld1q_f32(g.as_ptr())); let (mut a, mut b) = (vld1q_f32(s1.as_ptr()), vld1q_f32(s2.as_ptr()));
        for k in (0..BLOCK).step_by(4) {
            let m = r.map(|r| vld1q_f32(r.add(k))); let (x0, x1, x2, x3) = (vtrn1q_f32(m[0], m[1]), vtrn2q_f32(m[0], m[1]), vtrn1q_f32(m[2], m[3]), vtrn2q_f32(m[2], m[3]));
            let d = |v| vreinterpretq_f64_f32(v); let f = |v| vreinterpretq_f32_f64(v); // one sample of every lane per vector
            let y = [f(vtrn1q_f64(d(x0), d(x2))), f(vtrn1q_f64(d(x1), d(x3))), f(vtrn2q_f64(d(x0), d(x2))), f(vtrn2q_f64(d(x1), d(x3)))].map(|x| { a = vfmaq_f32(vmulq_f32(x, g), a, c); b = vfmaq_f32(a, b, c); b });
            let (x0, x1, x2, x3) = (vtrn1q_f32(y[0], y[1]), vtrn2q_f32(y[0], y[1]), vtrn1q_f32(y[2], y[3]), vtrn2q_f32(y[2], y[3]));
            let z = [f(vtrn1q_f64(d(x0), d(x2))), f(vtrn1q_f64(d(x1), d(x3))), f(vtrn2q_f64(d(x0), d(x2))), f(vtrn2q_f64(d(x1), d(x3)))]; for j in 0..4 { vst1q_f32(r[j].add(k), z[j]) }
        }
        vst1q_f32(s1.as_mut_ptr(), a); vst1q_f32(s2.as_mut_ptr(), b);
    }
    #[cfg(not(target_arch = "aarch64"))] for (k, w) in w[..n].iter_mut().enumerate() { filter_ref(w, c[k], g[k], &mut s1[k], &mut s2[k]) }
    for k in 0..n { l[k].s1 = s1[k] / p[k].a; l[k].s2 = s2[k] }
}
#[allow(dead_code)] fn filter_ref(w: &mut Buf, c: f32, g: f32, s1: &mut f32, s2: &mut f32) { for x in w { *s1 = *s1 * c + *x * g; *s2 = *s2 * c + *s1; *x = *s2 } }

/// bus += t * ramp, send += t * ramp * wet; returns the peak that was added. Gain runs from `g` by `d` per sample.
#[inline] pub fn mix(t: &Buf, bus: &mut Buf, send: &mut Buf, g: f32, d: f32, wet: f32) -> f32 {
    #[cfg(target_arch = "aarch64")] unsafe {
        use std::arch::aarch64::*; let mut gv = vmlaq_n_f32(vdupq_n_f32(g), vld1q_f32([0.0f32, 1.0, 2.0, 3.0].as_ptr()), d); let dv = vdupq_n_f32(d * 4.0); let mut pk = vdupq_n_f32(0.0); let (t, b, s) = (t.as_ptr(), bus.as_mut_ptr(), send.as_mut_ptr());
        for k in (0..BLOCK).step_by(4) { let y = vmulq_f32(vld1q_f32(t.add(k)), gv); gv = vaddq_f32(gv, dv); pk = vmaxq_f32(pk, vabsq_f32(y)); vst1q_f32(b.add(k), vaddq_f32(vld1q_f32(b.add(k)), y)); if wet > 0.0 { vst1q_f32(s.add(k), vfmaq_n_f32(vld1q_f32(s.add(k)), y, wet)) } }
        vmaxvq_f32(pk)
    }
    #[cfg(not(target_arch = "aarch64"))] mix_ref(t, bus, send, g, d, wet)
}
#[allow(dead_code)] fn mix_ref(t: &Buf, bus: &mut Buf, send: &mut Buf, g: f32, d: f32, wet: f32) -> f32 { let mut pk = 0.0f32; for k in 0..BLOCK { let y = t[k] * (g + d * k as f32); bus[k] += y; send[k] += y * wet; pk = pk.max(y.abs()) } pk }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn hand_written_loops_match_the_plain_ones() {
        let mut r = pal_core::math::Rng::new(4); let mut src = [0.0f32; SCR]; for x in &mut src { *x = r.range(-3e4, 3e4) } let near = |a: &Buf, b: &Buf, e: f32| for (a, b) in a.iter().zip(b) { assert!((a - b).abs() <= e, "{a} {b}") };
        for _ in 0..200 {
            let (base, inc) = (r.range(5.0, 44.0), r.range(0.05, 3.95)); let (mut a, mut b) = ([0.0; BLOCK], [0.0; BLOCK]); resample(&mut a, &src, base, inc); resample_ref(&mut b, &src, (base * 65_536.0) as u32, (inc * 65_536.0) as u32); near(&a, &b, 0.05);
            let n = 1 + r.below(4); let mut w = vec![a; n]; let mut l: Vec<Lane> = (0..n).map(|_| Lane { a: r.range(0.02, 1.0), s1: r.range(-1e3, 1e3), s2: r.range(-1e3, 1e3) }).collect(); let l0 = l.clone(); filter4(&mut w, &mut l);
            for k in 0..n { let mut x = b; let (mut s1, mut s2) = (l0[k].s1 * l0[k].a, l0[k].s2); filter_ref(&mut x, 1.0 - l0[k].a, l0[k].a * l0[k].a, &mut s1, &mut s2); near(&w[k], &x, 0.2); assert!((l[k].s2 - s2).abs() < 0.2) }
            let (g, d, wet) = (r.f(), r.range(-0.01, 0.01), if r.chance(0.5) { 0.3 } else { 0.0 }); let (mut b0, mut b1, mut s0, mut s1) = ([1.0; BLOCK], [1.0; BLOCK], [2.0; BLOCK], [2.0; BLOCK]); let (p, q) = (mix(&a, &mut b0, &mut s0, g, d, wet), mix_ref(&a, &mut b1, &mut s1, g, d, wet)); near(&b0, &b1, 0.1); near(&s0, &s1, 0.1); assert!((p - q).abs() < 0.1);
        }
    }
}
