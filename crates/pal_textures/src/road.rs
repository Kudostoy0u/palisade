//! Roads that fade instead of stopping: single wheel ruts and broken tar edges, cutout strips with u along the road (4 m per tile).
//! Each layer holds several variants stacked in v. Near u = 0 and u = 1 all of them share one pattern, so any piece joins any other and World can pick at random.
use crate::canvas::*;
use crate::edge::stone;
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

/// Units per metre and metres per tile.
const M: f32 = NF / 4.0;
const L: f32 = 4.0;
/// 0 where the pattern is shared by all variants (the ends), 1 where a variant is on its own.
fn own(u: f32) -> f32 { smoothstep(0.22, 0.62, u.min(1.0 - u) * L) }
/// Variant `k`: noise over metres, `f` features per tile, periodic along u only.
fn nz(k: u32, u: f32, y: f32, f: i32, oct: u32, s: u32) -> f32 { let g = |s: u32| fb(u * f as f32, y * f as f32 / L + 0.37, f, 0, oct, s); let (w, o) = (own(u), s + 977 * (k + 1)); if w <= 0.0 { g(s) } else if w >= 1.0 { g(o) } else { lerp(g(s), g(o), w) } }
struct Cell { edge: f32, id: u32, c: Vec2 }
/// Voronoi cells in metres (u along, y across), `f` cells per tile; cells at the ends are shared by all variants. `c` = site in metres.
fn cells(k: u32, u: f32, y: f32, f: i32, jit: f32, s: u32) -> Cell {
    let p = vec2(u * f as f32, y * f as f32 / L); let (ix, iy) = (p.x.floor() as i32, p.y.floor() as i32);
    let site = |i: i32, j: i32| { let x = (ix + i).rem_euclid(f); let e = x.min(f - 1 - x) as f32 / f as f32 * L; let h = hs(x, iy + j, if e < 0.35 { s } else { s + 31 * (k + 1) }); (h, vec2((ix + i) as f32 + 0.5 + ((h & 0xffff) as f32 / 65535.0 - 0.5) * jit, (iy + j) as f32 + 0.5 + ((h >> 16) as f32 / 65535.0 - 0.5) * jit)) };
    let (mut b, mut bh, mut bs, mut bi) = (9.0f32, 0, Vec2::ZERO, (0, 0)); for j in -1..=1 { for i in -1..=1 { let (h, q) = site(i, j); let l = (q - p).length_squared(); if l < b { b = l; bh = h; bs = q; bi = (i, j) } } }
    let mut e = 9.0f32; for j in -2..=2 { for i in -2..=2 { if (i, j) == bi { continue } let (_, q) = site(i, j); let d = q - bs; let l = d.length(); if l > 1e-4 { e = e.min(((bs + q) * 0.5 - p).dot(d) / l) } } }
    Cell { edge: e * L / f as f32, id: bh, c: bs * L / f as f32 }
}
/// Which stones to strew: `per_m2`, radius range in metres, colours, roundness.
struct Strew<'a> { seed: u64, per_m2: f32, rad: (f32, f32), pal: &'a [Vec3], soft: f32 }
/// Stones of variant `k` between `y0` and `y1` metres of the tile; `keep(y in metres from y0, u)` = chance.
fn strew(cv: &mut Canvas, k: u32, (y0, y1): (f32, f32), t: &Strew, keep: impl Fn(f32, f32) -> f32) {
    let n = (t.per_m2 * L * (y1 - y0)) as usize; for shared in [true, false] { let mut r = Rng::new(t.seed + if shared { 0 } else { 7919 * (k as u64 + 1) }); for i in 0..n {
        let (u, y, s, roll, pick, hue, val, q) = (r.f(), r.f() * (y1 - y0), r.range(t.rad.0, t.rad.1), r.f(), r.f(), r.range(-0.03, 0.04), r.range(0.90, 1.08), r.u32()); let end = u.min(1.0 - u) * L < 0.42;
        if end != shared || y < s * 1.4 || y > y1 - y0 - s * 1.4 || roll > keep(y, u) { continue } let mut q = Rng::new(q as u64 ^ ((i as u64) << 32)); stone(cv, &mut q, vec2(u * NF, (y0 + y) * M), s * M, warm(ramp(t.pal, pick) * val, hue), t.soft, 1.5) } }
}
fn alpha(cv: &mut Canvas, f: impl Fn(f32, f32) -> f32 + Sync) { let n = N * scale(); let (nf, k) = (n as f32, scale()); cv.a.par_chunks_mut(n).enumerate().for_each(|(y, r)| with_scale(k, || for (x, a) in r.iter_mut().enumerate() { *a = aa(f((x as f32 + 0.5) / nf, (y as f32 + 0.5) / nf * L) * M) })) }

/// Distance across from the wandering middle of the rut, and its half width there. `y` in metres inside the 1 m variant.
fn rut(k: u32, u: f32, y: f32) -> (f32, f32) { let c = 0.5 + nz(k, u, 0.0, 2, 2, 1501) * 0.075 * own(u); (y - c, (0.165 + (nz(k, u, 0.0, 6, 3, 1502) * 0.17 + nz(k, u, 0.0, 3, 1, 1503) * 0.12) * own(u)).max(0.07) * (1.0 - fade(k, u) * 0.45)) }
/// The fourth rut dies away towards u = 1: there it joins nothing.
fn fade(k: u32, u: f32) -> f32 { if k == 3 { ((u - 0.10) / 0.76).clamp(0.0, 1.0) } else { 0.0 } }
/// One wheel rut: pressed pale floor with faint tyre marks, crumbled lips, earth breaking up into whatever grows beside it.
pub fn ruts() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::cutout(hex(0xB8976A), 0.93); cv.wrapx = true; let at = |v: f32| { let y = v * L; let k = (y as u32).min(3); (k, y - k as f32) };
    cv.each(|x, _, u, v, p| {
        let (k, y) = at(v); let (d, w) = rut(k, u, y); let yy = (y * M) as usize * scale(); let a = d.abs(); let n1 = nz(k, u, y, 9, 3, 1511); let floor = smoothstep(w + 0.045, w - 0.045, a + n1 * 0.07); let lip = smoothstep(0.10, 0.0, (a - w - 0.055 - n1 * 0.03).abs());
        let t = 0.50 + n1 * 0.34 + sf.dab(x, yy) * 0.08 + nz(k, u, y, 40, 2, 1512) * 0.14 + nz(k, u, y, 190, 2, 1516) * 0.16; let earth = ramp(&[hex(0x7E5F3B), hex(0x9A784C), hex(0xB18F5F), hex(0xC4A575)], t); let floorc = ramp(&[hex(0x9C7B50), hex(0xB59364), hex(0xC8A87A), hex(0xD6BB90)], t + 0.04);
        // tyre lugs: slanted bars, only where the ground took a print
        let print = smoothstep(0.02, 0.30, nz(k, u, y * 0.4, 5, 2, 1513)) * floor * own(u); let lug = ((u * 44.0 + a * 9.0).fract() - 0.5).abs(); let lug = smoothstep(0.20, 0.30, lug) * print * smoothstep(0.02, 0.04, a);
        let damp = smoothstep(0.16, 0.50, nz(k, u, y, 7, 3, 1514) + nz(k, u, y, 2, 1, 1518) * 0.25) * floor * 0.7 * own(u) * (1.0 - fade(k, u)); let c = mix(earth, floorc, floor); p.c = warm(c, n1 * 0.03) * (1.0 - lug * 0.09 + lip * 0.03) * (Vec3::ONE - Vec3::new(0.20, 0.21, 0.19) * damp);
        p.h = -5.5 * floor + lip * 3.2 + n1 * 3.0 * (1.0 - floor * 0.6) + nz(k, u, y, 34, 3, 1515) * 2.2 * (1.0 - floor * 0.5) - lug * 1.1 + nz(k, u, y, 150, 2, 1517) * 0.7; p.r = 0.93 - floor * 0.05 - damp * 0.28;
    });
    alpha(&mut cv, |u, v| { let (k, y) = ((v as u32).min(3), v.fract()); let (d, w) = rut(k, u, y); let rag = nz(k, u, y, 6, 3, 1521) * 0.24 + nz(k, u, y, 24, 2, 1522) * 0.10 + nz(k, u, y, 90, 2, 1523) * 0.045; let f = fade(k, u); (w + 0.075 - d.abs() + rag * (1.0 + f * 0.4)).min(if f > 0.0 { (0.62 + nz(k, u, y, 22, 5, 1524) * 0.95 + nz(k, u, y, 64, 3, 1525) * 0.55 - f * 1.25) * 0.10 } else { 1.0 }).min(lerp(1.0, (0.22 + nz(k, u, y, 6, 3, 1526) * 1.05 + nz(k, u, y, 26, 5, 1527) * 0.45) * 0.12, (own(u) * 1.6).min(1.0))).min(y - 0.012).min(0.988 - y) });
    let pal = [hex(0x927B5E), hex(0xA98F6D), hex(0xBCA382), hex(0x9A8C80)];
    for k in 0..4u32 { let y0 = k as f32; let near = |y: f32, u: f32| { let (d, w) = rut(k, u, y); d.abs() - w };
        strew(&mut cv, k, (y0, y0 + 1.0), &Strew { seed: 1531, per_m2: 260.0, rad: (0.006, 0.013), pal: &pal, soft: 0.6 }, |y, u| { let e = near(y, u); if e < -0.03 { 0.05 } else { smoothstep(0.22, 0.05, e) * 0.75 * (1.0 - fade(k, u) * 0.8) } });
        strew(&mut cv, k, (y0, y0 + 1.0), &Strew { seed: 1532, per_m2: 22.0, rad: (0.016, 0.028), pal: &pal, soft: 0.55 }, |y, u| { let e = near(y, u); if e < 0.0 { 0.0 } else { smoothstep(0.24, 0.08, e) * 0.8 * (1.0 - fade(k, u)) } });
        stalks(&mut cv, k, y0, 170, |y, u| { let e = near(y, u); smoothstep(-0.02, 0.09, e) * smoothstep(0.30, 0.18, e) });
    }
    finish_strip(cv, Fin { edge: 0.07, cav: 0.18, light: 0.08, ns: 0.8, scale: 5.0, ..Default::default() })
}
/// Dry stalks trodden flat over the rim of a strip: hide the cut and belong to any grass.
fn stalks(cv: &mut Canvas, k: u32, y0: f32, n: usize, keep: impl Fn(f32, f32) -> f32) {
    for shared in [true, false] { let mut r = Rng::new(1541 + if shared { 0 } else { 613 * (k as u64 + 1) }); for _ in 0..n {
        let (u, y, a, l, b, w, t, roll) = (r.f(), r.range(0.1, 0.9), r.f() * TAU, r.range(0.05, 0.13), r.range(-0.25, 0.25), r.range(0.0028, 0.005), r.f(), r.f()); if (u.min(1.0 - u) * L < 0.42) != shared || roll > keep(y, u) { continue }
        let c = vec2(u * NF, (y0 + y) * M); let d = Vec2::from_angle(a) * l * M; let col = ramp(&[hex(0x7F8F3E), hex(0xA79B4E), hex(0xCDB770), hex(0xB59A62)], t); let w = w * M;
        cv.ribbon([c - d * 0.5, c + d.perp() * b, c + d * 0.5], 5, |t| w * (t * PI).sin().max(0.1).sqrt(), |t, s| Px { c: col * (0.92 + 0.14 * t + s * 0.07), h: 4.0, r: 0.82 }) } }
}

/// Depth of a broken road side, metres.
const S: f32 = 0.75;
/// Variant, metres from the sound road, is it the road's end.
fn side(y: f32) -> (u32, f32, bool) { if y < 2.0 * S { let k = (y / S) as u32; (k, y - k as f32 * S, false) } else { (2, y - 2.0 * S, true) } }
/// Tar of the asphalt layer, in metres so that the strip continues it.
fn tar(k: u32, u: f32, y: f32) -> (Vec3, f32) {
    let w = nz(k, u, y, 4, 3, 1601); let s = cells(k, u, y, 150, 0.9, 1602); let r = |q: u32| idf(s.id, q); let st = smoothstep(0.003, 0.007, s.edge) * smoothstep(0.30, 0.85, r(1));
    let c = warm(ramp(&[hex(0x44454E), hex(0x51525A), hex(0x5E5F67), hex(0x6B6A70)], 0.5 + w * 0.30 + nz(k, u, y, 30, 2, 1603) * 0.14), w * 0.03); (mix(c, warm(hex(0x86858C), r(2) * 0.08 - 0.03), st * 0.27) * vec3(0.955, 0.955, 0.960), st * 1.3 + w * 1.5)
}
/// The slab at this place, and whether it is still there: the tar always ends along a crack.
fn slab(u: f32, y: f32) -> (Cell, bool) {
    let (k, y, end) = side(y); let wu = (u + nz(k, u, y, 18, 2, 1621) * 0.012).rem_euclid(1.0); let c = cells(k, wu, y + nz(k, u, y, 18, 2, 1622) * 0.05, if end { 13 } else { 26 }, 0.95, 1623); let uc = (c.c.x / L).rem_euclid(1.0); let (r5, r6) = (idf(c.id, 5), idf(c.id, 6));
    let on = if end { let e = (0.80 + nz(k, uc, 0.0, 3, 2, 1611) * 1.35) * smoothstep(-0.02, 0.24, uc) - 0.10; c.c.y < 0.22 || c.c.y + r5 * 0.55 < e || (r6 < 0.34 && c.c.y < 1.55) } else { let e = 0.30 + nz(k, uc, 0.0, 6, 2, 1612) * 0.24; c.c.y < 0.10 || c.c.y + r5 * 0.12 < e }; (c, on)
}
/// Broken tar: whole at the lowest v, then slabs along cracks, then loose pieces on gravel that thins out. v 0..0.375 two road sides, v 0.375..1 half the end of a road:
/// u = 0 is its crumbled outer corner, u = 1 the middle, where the mirrored other half joins.
pub fn broken() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::cutout(hex(0x8E8378), 0.92); cv.wrapx = true;
    cv.each(|x, py, u, v, p| {
        let y = v * L; let (k, yb, end) = side(y); let depth = if end { 2.5 } else { S }; let n1 = nz(k, u, yb, 8, 3, 1631); let far = yb / depth;
        // bed: dust and fines between the stones
        let g = ramp(&[hex(0x766A60), hex(0x8F8276), hex(0xA89A8A)], 0.45 + n1 * 0.4 + sf.dab(x, py) * 0.12); let (mut c, mut h) = (g, n1 * 2.5 + nz(k, u, yb, 60, 2, 1632) * 1.6);
        let (s, on) = slab(u, y); let e = s.edge; let (tc, th) = tar(k, u, yb); let r = |q: u32| idf(s.id, q);
        // cracks open with distance from the sound road; the first centimetres stay whole
        let open = smoothstep(0.02, 0.45, if end { yb * 0.55 } else { yb * 1.4 }) * (0.55 + r(3)); let gap = 0.002 + open * if end { 0.016 } else { 0.010 }; let whole = if on { smoothstep(0.10, 0.02, yb) } else { 0.0 }; let m = if on { aa((e - gap) * M).max(whole) } else { 0.0 };
        // shadow the slabs throw on the bed, broken shoulder with pale fresh stone on the slabs
        let sh = if on { smoothstep(gap + 0.004, gap - 0.012, e) } else { smoothstep(0.045, 0.0, e) * 0.5 }; c *= Vec3::ONE - Vec3::new(0.34, 0.33, 0.28) * sh; let lip = smoothstep(gap + 0.012 + 0.010 * r(7), gap, e) * open.min(1.0) * (1.0 - whole);
        let tilt = ((vec2(u * L, yb) - s.c).dot(Vec2::from_angle(r(8) * TAU)) * 14.0 + (r(9) - 0.6) * 5.0) * open.min(1.0); let dusty = smoothstep(0.35, 1.0, far + n1 * 0.4) * 0.45; let tone = 1.0 + (r(4) - 0.5) * 0.16 * open.min(1.0);
        c = mix(c, mix(mix(tc * tone, hex(0x8A888C), lip * 0.42), g, dusty), m); h = lerp(h, 8.0 + th + tilt - lip * 4.5, m); p.c = c; p.h = if yb > depth - 0.07 { 8.0 } else { h }; p.r = lerp(0.93, 0.90, m);
    });
    alpha(&mut cv, |u, y| { let (k, yb, end) = side(y); let rag = nz(k, u, yb, 6, 3, 1641) + nz(k, u, yb, 40, 2, 1642) * 0.3; let bed = if end { (1.55 + rag * 0.75) * smoothstep(-0.05, 0.30, u + rag * 0.04) - yb } else { 0.47 + rag * 0.16 - yb }; let (s, on) = slab(u, y); bed.max(if on { s.edge } else { -1.0 }).min(if end { 2.47 } else { S - 0.02 } - yb) });
    let pal = [hex(0x8F8680), hex(0xA89C90), hex(0xBFB2A2), hex(0x9C9AA2), hex(0xC9BCA8)]; let tarp = [hex(0x4A4B53), hex(0x5C5D65), hex(0x6C6B71)];
    for (k, y0, y1) in [(0, 0.0, S), (1, S, 2.0 * S), (2, 2.0 * S, L)] { let end = k == 2; let d = y1 - y0;
        let off = |y: f32, u: f32| { let (s, on) = slab(u, y0 + y); if on && s.edge > 0.0 { 0.0 } else { 1.0 } }; let thin = |y: f32| smoothstep(0.98, if end { 0.42 } else { 0.5 }, y / d);
        strew(&mut cv, k, (y0, y1), &Strew { seed: 1651, per_m2: 620.0, rad: (0.009, 0.020), pal: &pal, soft: 0.55 }, |y, u| off(y, u) * thin(y) * 0.85); strew(&mut cv, k, (y0, y1), &Strew { seed: 1652, per_m2: 120.0, rad: (0.020, 0.040), pal: &pal, soft: 0.45 }, |y, u| off(y, u) * thin(y) * 0.7);
        strew(&mut cv, k, (y0, y1), &Strew { seed: 1653, per_m2: 30.0, rad: (0.025, if end { 0.075 } else { 0.05 }), pal: &tarp, soft: 0.10 }, |y, u| off(y, u) * smoothstep(0.95, 0.6, y / d) * 0.8); }
    finish_strip(cv, Fin { edge: 0.06, cav: 0.17, light: 0.06, ns: 0.8, scale: 5.0, ..Default::default() })
}

/// Signed distance into a rounded box (metres), positive inside.
fn boxed(q: Vec2, half: Vec2, rad: f32) -> f32 { let e = q.abs() - half + rad; -(e.max(Vec2::ZERO).length() + e.x.max(e.y).min(0.0) - rad) }
/// What years leave on tar: a polished wheel line, a crack with weeds, two repairs and a pothole. Most of a road stays bare: use sparingly.
pub fn wear() -> Baked {
    let mut cv = Canvas::cutout(hex(0x55565E), 0.9); cv.wrapx = true;
    // crack: a wandering line with side branches along the slab pattern
    let line = |u: f32| 0.5 + nz(1, u, 0.0, 3, 3, 1661) * 0.24 + nz(1, u, 0.0, 20, 2, 1662) * 0.035; let wide = |u: f32| 0.007 + 0.010 * smoothstep(-0.2, 0.4, nz(1, u, 0.0, 5, 2, 1663));
    let crack = move |u: f32, y: f32| { let d = (y - line(u)).abs(); let c = cells(1, (u + nz(1, u, y, 14, 2, 1664) * 0.012).rem_euclid(1.0), y + nz(1, u, y, 14, 2, 1665) * 0.05, 11, 0.95, 1666); let b = c.edge + smoothstep(0.05, 0.30, d) * 0.02 + if idf(c.id, 3) < 0.5 { 0.02 } else { 0.0 }; (wide(u) - d).max(0.005 - b).min(0.40 - (y - 0.5).abs()) };
    let (pa, ha) = (vec2(1.2, 3.0), vec2(1.06, 0.88)); let (pb, hb) = (vec2(3.2, 2.52), vec2(0.66, 0.42)); let pc = vec2(3.2, 3.52);
    let hole = move |q: Vec2| { let a = q.y.atan2(q.x); 0.33 + 0.07 * (a * 2.0 + 0.7).sin() + 0.035 * (a * 5.0).sin() + gn(q.x * 7.0, q.y * 7.0, 0, 0, 1671) * 0.045 - (q * vec2(0.72, 1.0)).length() };
    cv.each(|_, _, u, v, p| {
        let y = v * L; let q = vec2(u * L, y); let k = if y < 2.0 { y as u32 } else { 2 }; let (t, th) = tar(k, u, y);
        if y < 1.0 { let s = cells(0, u, y, 150, 0.9, 1602); p.c = mix(t, hex(0x74747A), 0.04 + idf(s.id, 4) * 0.10); p.h = th * 0.4; p.r = 0.82 }
        else if y < 2.0 { let e = crack(u, y - 1.0); let m = smoothstep(-0.004, 0.004, e); p.c = mix(t * 0.93, mix(hex(0x2E2A28), hex(0x57493A), smoothstep(0.004, 0.012, e)), m); p.h = -6.0 * m; p.r = 0.93 }
        else { // repairs: finer, slightly lighter and warmer tar, rolled along x, with a black sealing seam
            let hn = nz(2, u, y, 26, 3, 1672); let e1 = boxed(q - pa + hn * 0.008, ha, 0.07); let e2 = boxed(q - pb + hn * 0.008, hb, 0.05); let e3 = hole(q - pc); let e = e1.max(e2);
            if y > 3.05 && u > 0.6 { let deep = smoothstep(0.0, 0.10, e3); let bed = ramp(&[hex(0x5F574F), hex(0x82786C), hex(0x9C9082)], 0.45 + hn * 0.5); let lip = smoothstep(0.05, 0.015, (e3 - 0.01).abs()); p.c = mix(mix(t, hex(0x3A3A40), lip * 0.6), bed, smoothstep(0.02, 0.06, e3)); p.h = -7.0 * deep + hn * 2.0; p.r = 0.92 }
            else { let g = if e1 > e2 { hex(0x606168) } else { hex(0x4A4B52) }; let roll = nz(2, u * 0.0 + 0.5, y, 30, 2, 1673) * 0.05; let c = g * (1.0 + hn * 0.10 + roll + nz(2, u, y, 170, 2, 1674) * 0.14); let seam = smoothstep(0.045, 0.022, e + hn * 0.012); p.c = mix(c, hex(0x37373C) * (1.0 + hn * 0.12), seam * 0.85); p.h = 2.0 + nz(2, u, y, 170, 2, 1674) * 0.8 + seam * 1.2; p.r = 0.86 - seam * 0.26 } }
    });
    alpha(&mut cv, |u, y| { let q = vec2(u * L, y);
        if y < 1.0 { let d = (y - 0.5 + nz(0, u, 0.0, 2, 2, 1675) * 0.05).abs(); let keep = smoothstep(0.38, 0.04, d) * 0.62 + nz(0, u, y, 9, 3, 1676) * 0.42; let s = cells(0, u, y, 150, 0.9, 1602); if idf(s.id, 7) < keep { s.edge + 0.001 } else { -0.01 } }
        else if y < 2.0 { crack(u, y - 1.0) + 0.006 } else if y > 3.05 && u > 0.6 { hole(q - pc) + 0.015 } else { let hn = nz(2, u, y, 26, 3, 1672) * 0.008; boxed(q - pa + hn, ha, 0.07).max(boxed(q - pb + hn, hb, 0.05)) } });
    let pal = [hex(0x7A736C), hex(0x958B80), hex(0xAEA294)]; strew(&mut cv, 2, (3.05, 3.98), &Strew { seed: 1677, per_m2: 420.0, rad: (0.010, 0.026), pal: &pal, soft: 0.4 }, |y, u| smoothstep(-0.03, 0.08, hole(vec2(u * L, y + 3.05) - pc)) * (u > 0.6) as u32 as f32);
    // weeds: small rosettes and blades where the crack is widest
    for shared in [true, false] { let mut r = Rng::new(if shared { 1678 } else { 1679 }); for _ in 0..46 { let (u, a0, n, big) = (r.f(), r.f() * TAU, r.below(5) + 5, r.range(0.6, 1.25)); if (u.min(1.0 - u) * L < 0.42) != shared || wide(u) < 0.0105 { continue } let c = vec2(u * NF, (1.0 + line(u)) * M);
        for i in 0..n { let a = a0 + i as f32 / n as f32 * TAU + r.range(-0.35, 0.35); let d = Vec2::from_angle(a) * r.range(0.04, 0.095) * big * M; let col = ramp(&[hex(0x567A2C), hex(0x759A38), hex(0x98B54C), hex(0xB4AE5C)], r.f()); let w = r.range(0.0035, 0.0065) * M; cv.ribbon([c, c + d * 0.5 + d.perp() * r.range(-0.2, 0.2), c + d], 5, |t| w * (1.0 - t).powf(0.5) * (0.6 + t), |t, s| Px { c: col * (0.72 + 0.4 * t + s * 0.07), h: 2.0 + 5.0 * t, r: 0.8 }) } } }
    finish_strip(cv, Fin { edge: 0.05, cav: 0.14, light: 0.05, ns: 0.75, scale: 5.0, ..Default::default() })
}
