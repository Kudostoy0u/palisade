//! Ground skirts: cutout strips that lie on the terrain where it meets something built. u runs along the wall, road or cliff and tiles; v = 0 touches it
//! (fully covered), and towards v = 1 the strip breaks up into single stones and blades, so no straight line is left. One card is 2 m of strip.
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

/// Cover everything above a ragged line at depth `at` (fraction of the card), `amp` units of wander.
fn cover(cv: &mut Canvas, at: f32, amp: f32, seed: u32) {
    let k = scale(); let n = N * k; let nf = n as f32; // workers have their own scale: hand ours over, `aa` depends on it
    cv.a.par_chunks_mut(n).enumerate().for_each(|(y, row)| with_scale(k, || for (x, a) in row.iter_mut().enumerate() { let (u, v) = ((x as f32 + 0.5) / nf, (y as f32 + 0.5) / nf); *a = aa((at - v) * NF + (fb(u * 3.0, 0.5, 3, 0, 3, seed) * 1.1 + tn(u, v, 9, 4, seed + 1) * 1.5 + tn(u, v, 60, 2, seed + 2) * 0.25) * amp) }));
}
/// Angular or rounded stone that brings its own coverage: flat lit top, shaded lower face, contact shadow on whatever is already there.
pub fn stone(cv: &mut Canvas, r: &mut Rng, c: Vec2, rad: f32, col: Vec3, soft: f32, z: f32) {
    cv.stamp(c + vec2(rad * 0.10, rad * 0.22), rad * 1.3, |q, p| { let k = smoothstep(rad * 1.25, rad * 0.75, q.length()); p.c *= Vec3::ONE - Vec3::new(0.42, 0.42, 0.33) * k; });
    let m = r.range(5.0, 7.99) as usize; let a0 = r.f() * TAU; let mut pl = [(Vec2::ZERO, 0.0f32); 8]; for (i, p) in pl.iter_mut().enumerate().take(m) { *p = (Vec2::from_angle(a0 + (i as f32 + r.range(-0.3, 0.3)) * TAU / m as f32), rad * r.range(0.72, 0.98)) }
    let inside = |q: Vec2| { let mut d = f32::MAX; let mut e0 = Vec2::Y; for e in &pl[..m] { let v = e.1 - q.dot(e.0); if v < d { d = v; e0 = e.0 } } let cut = (rad - q.length()) * soft + d * (1.0 - soft); (d.min(cut + rad * 0.15), e0) };
    let n = N as i32 * scale() as i32; let k = scale() as f32; let e = rad.ceil() as i32 * scale() as i32 + 1; let g0 = r.range(0.0, 40.0); let f1 = Vec2::from_angle(r.f() * TAU); let o1 = r.range(-0.25, 0.3) * rad; let f2 = Vec2::from_angle(r.f() * TAU); let o2 = r.range(0.0, 0.45) * rad; let (t0, t1, t2) = (r.in_disc() * 0.5, r.in_disc() * 0.8, r.in_disc() * 0.8);
    for yy in -e..=e { for xx in -e..=e {
        let q = vec2(xx as f32, yy as f32) / k; let (d, e0) = inside(q); let d = d + gn(q.x * 2.6 / rad + g0, q.y * 2.6 / rad, 0, 0, 1312) * rad * 0.13; let m = aa(d); if m <= 0.0 { continue } let i = cv.at(c + q); let y = (c.y * k) as i32 + yy; if y < 0 || y >= n { continue }
        let bev = smoothstep(rad * 0.30, rad * 0.10, d) * 0.85; let (s1, s2) = (q.dot(f1) - o1, q.dot(f2) - o2); let pl = if s2 > 0.0 { t2 } else if s1 > 0.0 { t1 } else { t0 }; let face = -pl.y * 0.16 - pl.x * 0.07; let slope = pl.dot(q) * 0.22 - s1.max(0.0) * 0.10 - s2.max(0.0) * 0.14; let lit = -e0.y * 0.17 - e0.x * 0.08; let gr = gn(q.x * 3.4 / rad + g0, q.y * 4.6 / rad, 0, 0, 1311) * 0.7 + gn(q.x * 0.17 + g0, q.y * 0.21, 0, 0, 1313) * 0.35; let cc = col * (1.01 + lit * bev + face * (1.0 - bev) + gr * 0.07); let a = cv.a[i]; let na = m + a * (1.0 - m); let f = m / na.max(1e-4);
        cv.a[i] = na; cv.c[i] = mix(cv.c[i], warm(cc, lit * bev * -0.25), f); cv.h[i] = lerp(cv.h[i], z + rad * 0.30 * (1.0 - bev * 0.8) + slope * (1.0 - bev) + gr * 0.6, f); cv.r[i] = lerp(cv.r[i], 0.82, f);
    } }
}
/// Stones by size class, small first; `dens(v, size)` = chance of a stone at that depth.
fn stones(cv: &mut Canvas, seed: u64, classes: &[(usize, f32, f32)], pal: &[Vec3], soft: f32, dens: impl Fn(f32, f32) -> f32) {
    let mut r = Rng::new(seed); for &(cnt, lo, hi) in classes { let g = (cnt as f32).sqrt().ceil() as usize; let mut ord: Vec<usize> = (0..g * g).collect(); for i in (1..ord.len()).rev() { let j = r.below(i + 1); ord.swap(i, j) }
        for o in ord { let c = vec2((o % g) as f32 + r.f(), (o / g) as f32 + r.f()) / g as f32; let (s, roll, pick, hue, val) = (r.range(lo, hi), r.f(), r.f(), r.range(-0.03, 0.04), r.range(0.90, 1.07)); if roll > dens(c.y, (lo + hi) * 0.5) || c.y * NF + s > NF - 6.0 || c.y * NF < s * 0.4 { continue } stone(cv, &mut r, c * NF, s, warm(ramp(pal, pick) * val, hue), soft, 2.0) } }
}
/// Loose straws and leaves lying flat on the strip and just outside it (standing grass is real geometry, drawn by the renderer).
fn straws(cv: &mut Canvas, seed: u64, n: usize, v: (f32, f32), pal: &[Vec3]) {
    let mut r = Rng::new(seed); for i in 0..n { let c = vec2((i as f32 + r.f()) / n as f32, r.range(v.0, v.1)) * NF; let d = Vec2::from_angle(r.f() * TAU); let l = r.range(16.0, 44.0); let b = d.perp() * r.range(-0.22, 0.22) * l; let col = warm(ramp(pal, r.f()), r.range(-0.04, 0.05)); let w = r.range(1.8, 3.4);
        cv.stamp(c + vec2(1.0, 3.0), l * 0.5, |q, p| { let k = smoothstep(4.5, 1.0, q.dot(d.perp()).abs()) * smoothstep(l * 0.5, l * 0.4, q.length()); p.c *= Vec3::ONE - Vec3::new(0.30, 0.30, 0.22) * k; });
        cv.ribbon([c - d * l * 0.5, c + b, c + d * l * 0.5], 6, |t| w * (t * PI).sin().max(0.12).sqrt(), |t, s| Px { c: col * (0.92 + 0.16 * t + s * 0.08), h: 6.0, r: 0.8 }) }
}

/// Wall foot: trodden soil, damp (smoother, hardly darker: the ground layer beside it must match) against the wall, small stones, grass creeping back in.
pub fn soil() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::cutout(hex(0xB8976A), 0.93);
    cv.each(|x, y, u, v, p| { let w = tn(u, v, 5, 3, 1301); let k = 0.55 + w * 0.32 + sf.broad(x, y) * 0.10 + sf.dab(x, y) * 0.07 + tn(u, v, 24, 2, 1302) * 0.10; let damp = smoothstep(0.16, 0.0, v + w * 0.05); let c = warm(ramp(&[hex(0x94734C), hex(0xB49263), hex(0xC8A878), hex(0xD8BC90)], k), w * 0.04); p.c = c * (Vec3::ONE - Vec3::new(0.07, 0.075, 0.065) * damp); p.h = w * 4.0 + tn(u, v, 30, 2, 1303) * 2.2 + sf.dab(x, y) * 0.5; p.r = 0.93 - damp * 0.10; });
    cover(&mut cv, 0.70, 165.0, 1304);
    stones(&mut cv, 1305, &[(620, 3.5, 7.0), (150, 8.0, 14.0), (34, 15.0, 22.0)], &[hex(0x9C8C78), hex(0xB6A68E), hex(0xCBBCA2), hex(0xA39C9C)], 0.6, |v, s| if s > 12.0 { if v < 0.45 { 0.7 } else { 0.1 } } else { smoothstep(0.92, 0.55, v) * 0.6 });
    straws(&mut cv, 1306, 60, (0.10, 0.93), &[hex(0x7FA83A), hex(0xB9AE55), hex(0xD9C578), hex(0xA98A56)]);
    finish(cv, Fin { ns: 0.7, ..Default::default() })
}
/// Road shoulder: compacted pale gravel that thins out into single stones.
pub fn gravel() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::cutout(hex(0xB3A083), 0.92);
    cv.each(|x, y, u, v, p| { let w = tn(u, v, 6, 3, 1321); p.c = ramp(&[hex(0x958367), hex(0xB09D80), hex(0xC6B597)], 0.5 + w * 0.4 + sf.dab(x, y) * 0.12) * (1.0 - 0.05 * smoothstep(0.10, 0.0, v)); p.h = w * 3.0 + tn(u, v, 40, 2, 1322) * 1.5; });
    cover(&mut cv, 0.50, 150.0, 1323);
    stones(&mut cv, 1325, &[(2600, 5.0, 9.0), (900, 9.0, 15.0), (190, 15.0, 23.0)], &[hex(0x9A8F86), hex(0xB4A898), hex(0xCBBEA8), hex(0xA6A2A8), hex(0xD6CAB2)], 0.65, |v, s| smoothstep(0.97, 0.34, v + (s - 12.0) * 0.006) * 0.92);
    straws(&mut cv, 1326, 22, (0.35, 0.95), &[hex(0x8FA944), hex(0xD9C578), hex(0xB59A62)]);
    finish(cv, Fin { ns: 0.75, ..Default::default() })
}
/// Cliff foot: angular rubble, big against the rock and small at the rim, over grit.
pub fn scree() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::cutout(hex(0x7E7780), 0.9);
    cv.each(|x, y, u, v, p| { let w = tn(u, v, 6, 3, 1341); p.c = ramp(&[hex(0x5F5966), hex(0x787079), hex(0x928A8E)], 0.45 + w * 0.4 + sf.dab(x, y) * 0.12) * (1.0 - 0.22 * smoothstep(0.12, 0.0, v)); p.h = w * 4.0 + tn(u, v, 34, 2, 1342) * 2.0; });
    cover(&mut cv, 0.46, 150.0, 1343);
    stones(&mut cv, 1345, &[(1500, 6.0, 12.0), (420, 14.0, 26.0), (95, 28.0, 46.0), (24, 50.0, 74.0)], &[hex(0x7B7480), hex(0x8A838D), hex(0x99929A), hex(0xAAA29F)], 0.12, |v, s| smoothstep(0.98 - s * 0.007, 0.30 - s * 0.002, v) * 0.9);
    straws(&mut cv, 1346, 20, (0.35, 0.95), &[hex(0x7FA83A), hex(0xCDBB6C), hex(0x9C8458)]);
    finish(cv, Fin { ns: 0.85, ..Default::default() })
}
