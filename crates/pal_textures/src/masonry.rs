//! Brick, stone, concrete, plaster.
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};

/// Running-bond unit lookup shared by brick-like layers.
#[derive(Clone, Copy)]
pub struct Bond { pub nx: i32, pub ny: i32, pub gap: f32, pub round: f32, pub jit: f32, pub rough: f32, pub seed: u32 }
pub struct Unit { pub ix: i32, pub iy: i32, pub p: Vec2, pub half: Vec2, pub d: f32 }
impl Unit { pub fn r(&self, k: u32) -> f32 { hf(self.ix, self.iy, 0x900 + k) } }
impl Bond {
    /// d > 0 inside the unit (texels to its edge).
    pub fn at(&self, u: f32, v: f32) -> Unit {
        let fy = v * self.ny as f32; let iy = (fy.floor() as i32).rem_euclid(self.ny); let fx = u * self.nx as f32 + 0.5 * (iy & 1) as f32; let ix = (fx.floor() as i32).rem_euclid(self.nx);
        let cell = vec2(NF / self.nx as f32, NF / self.ny as f32); let r = |k: u32| hf(ix, iy, self.seed + k) - 0.5; let mut p = (vec2(fx.fract(), fy.fract()) - 0.5) * cell;
        p += vec2(r(1), r(2)) * self.jit * 1.5; let rot = r(3) * self.jit * 0.012; p = vec2(p.x - p.y * rot, p.y + p.x * rot);
        let half = cell * 0.5 - self.gap * 0.5 - vec2(r(4) + 0.5, r(5) + 0.5) * self.jit;
        let e = (tn(u, v, 24, 2, self.seed + 9) * 1.6 + tn(u, v, 80, 1, self.seed + 10) * 0.6) * self.rough; let q = p.abs() - half + self.round; let d = -(q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - self.round) + e;
        Unit { ix, iy, p, half, d }
    }
}
/// Rounded shoulder profile, 0 at the edge to 1 inside.
pub fn dome(d: f32, w: f32) -> f32 { let t = (d / w).clamp(0.0, 1.0); 1.0 - (1.0 - t) * (1.0 - t) }

pub struct BrickLook<'a> { pub bond: Bond, pub pal: &'a [Vec3], pub mortar: Vec3, pub depth: f32, pub var: f32, pub rough: f32 }
pub fn bricks(cv: &mut Canvas, l: &BrickLook) {
    let sf = Strokes::get(); let s = l.bond.seed;
    cv.each(|x, y, u, v, p| {
        let b = l.bond.at(u, v); let chip = (tn(u, v, 16, 2, s + 20) - 0.37).max(0.0) * 30.0 * smoothstep(20.0, 0.0, b.d); let d = b.d - chip; let m = aa(d); let (ox, oy) = ((b.r(1) * 900.0) as usize, (b.r(2) * 900.0) as usize);
        let body = tn(u, v, 10, 3, s + 21); let base = ramp(l.pal, b.r(0) * 0.999); let grad = -b.p.y / b.half.y;
        let k = 1.0 + (b.r(3) - 0.5) * l.var + grad * 0.045 + sf.fine(x + ox, y + oy) * 0.055 + sf.horz(x + ox, y + oy) * 0.035 + body * 0.07; let bc = warm(base * k, (b.r(4) - 0.5) * l.var * 0.4 + grad * 0.02);
        let mc = l.mortar * (1.0 + sf.fine(x, y) * 0.05 + tn(u, v, 6, 3, s + 22) * 0.12) * (0.90 + 0.10 * smoothstep(-1.0, -5.0, b.d));
        let tilt = (b.r(5) - 0.5) * b.p.y / b.half.y * 1.6 + (b.r(6) - 0.5) * b.p.x / b.half.x * 1.6;
        let hb = l.depth * dome(d, 7.0) + (b.r(7) - 0.5) * l.depth * 0.45 + tilt + body * 1.1 + sf.fine(x + ox, y + oy) * 0.35; let hm = tn(u, v, 40, 2, s + 23) * 0.8;
        p.c = mix(mc, bc, m); p.h = lerp(hm, hb.max(hm), m); p.r = lerp(0.95, l.rough + body * 0.05, m);
    });
}

pub fn brick() -> Baked {
    let mut cv = Canvas::new(grey(0.5), 0.85);
    bricks(&mut cv, &BrickLook { bond: Bond { nx: 6, ny: 16, gap: 8.0, round: 7.0, jit: 2.6, rough: 1.0, seed: 200 }, pal: &[hex(0x9C4A3A), hex(0xB5583F), hex(0xC4674A), hex(0xB05A4A), hex(0xCE7A56), hex(0x8E4A44)], mortar: hex(0xCDBBA2), depth: 6.5, var: 0.16, rough: 0.84 });
    finish(cv, Fin { edge: 0.11, cav: 0.17, light: 0.05, scale: 5.0, ..Default::default() })
}
pub fn brick_painted() -> Baked {
    let mut cv = Canvas::new(grey(0.5), 0.7);
    bricks(&mut cv, &BrickLook { bond: Bond { nx: 6, ny: 16, gap: 7.0, round: 8.0, jit: 2.2, rough: 0.8, seed: 230 }, pal: &[hex(0xD2CFCA), hex(0xDAD7D2), hex(0xD6D2CB), hex(0xDEDCD7)], mortar: hex(0xCFCBC6), depth: 3.2, var: 0.06, rough: 0.66 }); // paint and limewash run into the joints
    finish(cv, Fin { edge: 0.06, cav: 0.06, light: 0.05, scale: 5.0, ..Default::default() })
}

pub fn stone_block() -> Baked {
    // Coursed ashlar: courses of different heights, each split into irregular blocks.
    let mut r = Rng::new(260); let hs = [0.17f32, 0.13, 0.20, 0.15, 0.19, 0.16]; let mut rows = vec![]; let mut v0 = 0.0;
    for h in hs { let n = if h > 0.18 { 3 } else { 4 }; let off = r.f(); let mut w: Vec<f32> = (0..n).map(|_| r.range(0.7, 1.4)).collect(); let t: f32 = w.iter().sum(); let mut a = 0.0; for x in &mut w { let k = *x / t; *x = a; a += k } w.push(1.0); rows.push((v0, h, off, w)); v0 += h }
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.5), 0.88);
    let pal = [hex(0x9A938E), hex(0xB0A79C), hex(0xA39CA0), hex(0xBFB4A2), hex(0xA89A8C), hex(0xC4BBAE)];
    cv.each(|x, y, u, v, p| {
        let (mut iy, mut row) = (0, &rows[0]); for (i, q) in rows.iter().enumerate() { if v >= q.0 { iy = i; row = q } } let uu = (u + row.2).fract(); let ix = (0..row.3.len() - 1).rfind(|&i| uu >= row.3[i]).unwrap_or(0);
        let (a, b) = (row.3[ix], row.3[ix + 1]); let half = vec2(b - a, row.1) * 0.5 * NF; let q0 = vec2(uu - (a + b) * 0.5, v - row.0 - row.1 * 0.5) * NF; let (jx, jy) = (ix as i32, iy as i32); let h = |k: u32| hf(jx, jy, 270 + k);
        let rad = 14.0 + h(1) * 12.0; let e = q0.abs() - (half - 5.5) + rad; let d = -(e.max(Vec2::ZERO).length() + e.x.max(e.y).min(0.0) - rad) + tn(u, v, 14, 3, 261) * 5.0; let m = aa(d);
        let (fh, fg, fi) = facets(u * 11.0 + tn(u, v, 6, 2, 262) * 0.3, v * 11.0, 11, 11, 1.5, 0.6, 0.15, 263); let lit = -fg.y * 0.05 - fg.x * 0.025; let n = tn(u, v, 7, 3, 264); let (ox, oy) = ((h(2) * 900.0) as usize, (h(3) * 900.0) as usize);
        let k = 1.0 + (h(4) - 0.5) * 0.12 + lit * 1.6 + n * 0.10 + sf.fine(x + ox, y + oy) * 0.06 - q0.y / half.y * 0.035 + (idf(fi, 1) - 0.5) * 0.04; let c = warm(ramp(&pal, h(0) * 0.999) * k, lit * 0.25 + (h(5) - 0.5) * 0.05);
        let mc = hex(0x857A6E) * (1.0 + tn(u, v, 8, 3, 265) * 0.2 + sf.fine(x, y) * 0.05); p.c = mix(mc, c, m); p.h = lerp(tn(u, v, 40, 2, 266), 9.0 * dome(d, 13.0) + fh * 7.0 + (h(6) - 0.5) * 5.0 + n * 2.0, m); p.r = 0.88 - 0.05 * n;
    });
    finish(cv, Fin { edge: 0.12, cav: 0.18, light: 0.06, scale: 6.0, er: 4, soft: true, ..Default::default() })
}

pub fn concrete() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.84);
    cv.each(|x, y, u, v, p| { // floated surface: cloudy cement skin, fine pores, a few exposed stones. Panel joints and tie holes are geometry's job, a tile has no landmarks.
        let n = tn(u, v, 4, 4, 281); let st = tn(u, v, 9, 3, 282); let streak = fb(u * 34.0, v * 5.0, 34, 5, 3, 283); let fine = tn(u, v, 70, 2, 285);
        let k = 0.815 + n * 0.055 + st * 0.04 + sf.broad(x, y) * 0.026 + sf.fine(x, y) * 0.020 + sf.dab(x, y) * 0.018 - streak.max(0.0) * 0.05 + fine * 0.012; let mut c = warm(vec3(1.0, 0.985, 0.965) * k, n * 0.03 + st * 0.025); let mut h = n * 2.6 + st * 1.4 + fine * 0.35 + sf.broad(x, y) * 0.35 + sf.dab(x, y) * 0.22;
        let pit = vor(u * 40.0, v * 40.0, 40, 40, 1.0, 286); let pr = 0.05 + 0.13 * idf(pit.id, 2).powi(2); if idf(pit.id, 1) > 0.66 { let q = smoothstep(pr, pr * 0.55, pit.f1); h -= q * 2.2; c *= 1.0 - q * 0.15; c *= 1.0 + 0.03 * smoothstep(pr * 1.6, pr * 1.1, pit.f1) * (1.0 - q) }
        let ag = vor(u * 58.0 + 0.4, v * 58.0, 58, 58, 1.0, 287); let am = smoothstep(0.36, 0.26, ag.f1) * smoothstep(0.80, 0.90, idf(ag.id, 1)) * smoothstep(-0.1, 0.25, st); c = mix(c, warm(grey(0.70 + 0.16 * idf(ag.id, 3)), idf(ag.id, 4) * 0.08 - 0.03), am * 0.55); h += am * 0.7;
        p.c = c; p.h = h; p.r = 0.84 + st * 0.08 - am * 0.1;
    });
    finish(cv, Fin { edge: 0.07, cav: 0.12, light: 0.07, scale: 4.0, ..Default::default() })
}

pub fn plaster() -> Baked {
    let mut cv = Canvas::new(grey(0.83), 0.85);
    // broad trowel sweeps, felt more than seen: tint and what hangs on the wall carry the room. No bristles: they read as scratches
    cv.each(|_, _, u, v, p| { let n = tn(u, v, 2, 3, 301); let (wx, wy) = (tn(u, v, 2, 2, 304) * 0.9, tn(u, v, 2, 2, 306) * 0.9); let a = fb(u * 3.0 + wx, v * 8.0 + wy * 2.0, 3, 8, 2, 303); let b = fb(u * 7.0 + wy, v * 3.0 + wx * 2.0, 7, 3, 2, 305); let sweep = lerp(a, b, smoothstep(-0.15, 0.15, tn(u, v, 3, 2, 307)));
        let grit = tn(u, v, 90, 2, 302); /* sand in the top coat, only where the float has not closed it */ let open = smoothstep(-0.10, 0.45, sweep + n * 0.6);
        p.c = warm(grey(0.835 + n * 0.030 + sweep * 0.026 - open * 0.018 + grit * open * 0.020), n * 0.022); p.h = n * 3.0 + sweep * 1.2 + grit * lerp(0.25, 0.65, open); p.r = 0.80 + sweep * 0.08 + open * 0.08; });
    finish(cv, Fin { edge: 0.03, cav: 0.05, light: 0.05, scale: 3.0, er: 4, ..Default::default() })
}
