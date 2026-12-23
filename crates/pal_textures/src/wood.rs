//! Boards and bark. Boards run along V.
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, Vec3};

#[derive(Clone, Copy)]
pub struct Boards<'a> { pub n: i32, pub joints: i32, pub gap: f32, pub bev: f32, pub depth: f32, pub grain: f32, pub knots: f32, pub wobble: f32, pub nails: bool, pub pal: &'a [Vec3], pub var: f32, pub seed: u32,
    /// Gap colour as a multiple of its own board, before `finish` adds its cavity shading.
    pub gapc: Vec3 }
pub struct Board { pub x: f32, pub half: f32, pub d: f32, pub dend: f32, pub key: i32 }

/// Grain value and knot mask for a board. Returns (tone -1..1, dark line 0..1, knot 0..1). `x` texels across, v periodic.
pub fn grain(x: f32, v: f32, half: f32, key: i32, s: u32, knots: f32) -> (f32, f32, f32) {
    let r = |k: u32| hf(key, k as i32, s + 5); let (mut fx, mut kn, mut ring) = (x, 0.0f32, 0.0f32);
    for k in 0..2u32 { if r(k * 4) > knots { continue }
        let c = vec2((r(k * 4 + 1) - 0.5) * half * 1.1, r(k * 4 + 2)); let rad = half * (0.16 + 0.14 * r(k * 4 + 3)); let mut dv = v - c.y; dv -= dv.round(); let q = vec2((x - c.x) / rad, dv * NF / (rad * 2.6)); let l = q.length(); if l > 5.0 { continue }
        let e = (-l * l * 0.35).exp(); fx += (x - c.x) * -e * 0.75; let m = vec2(q.x, q.y * 2.0).length(); kn = kn.max(smoothstep(1.05, 0.75, m)); ring += (m * 9.0).sin() * smoothstep(1.7, 0.8, m) * 0.5; }
    let o = r(20) * 50.0; let y = v * 4.0; let ks = s + (key as u32 & 255) * 3; let w = gn(fx * 0.02 + o, v * 3.0, 0, 3, ks) * 9.0;
    let tone = gn((fx + w) * 0.055 + o, y * 0.5, 0, 2, ks + 1) * 0.65 + gn((fx + w) * 0.16 + o, y, 0, 4, ks + 2) * 0.45 + ring;
    let l1 = gn((fx + w) * 0.11 + o, v * 3.0, 0, 3, ks + 7); let l2 = gn((fx + w * 0.6) * 0.27 + o, v * 6.0, 0, 6, ks + 8);
    let line = smoothstep(0.10, 0.0, l1.abs()) * 0.75 * smoothstep(-0.5, 0.3, tone + 0.2) + smoothstep(0.30, 0.55, l2) * 0.6; (tone, line.min(1.0), kn)
}

impl Boards<'_> {
    pub fn at(&self, u: f32, v: f32) -> Board {
        let f = u * self.n as f32; let i = (f.floor() as i32).rem_euclid(self.n); let w = NF / self.n as f32; let half = w * 0.5; let x = (f.fract() - 0.5) * w;
        let r = |k: i32| hf(i, k, self.seed); let mut dend = 1e6f32; let mut seg = 0; let o = r(1);
        if self.joints > 0 { let q = (v + o + (i & 1) as f32 * 0.5 / self.joints as f32).rem_euclid(1.0) * self.joints as f32; seg = q as i32; let l = q.fract(); dend = l.min(1.0 - l) * NF / self.joints as f32; }
        let e = gn(v * 9.0, i as f32 * 2.0 + x.signum() * 0.4 + 0.5, 9, 0, self.seed + 3) + gn(v * 40.0, i as f32 * 2.0 + x.signum() * 0.4 + 0.5, 40, 0, self.seed + 4) * 0.35;
        let d = half - self.gap * 0.5 - x.abs() + e * self.wobble; let dd = dend - self.gap * 0.45; Board { x, half, d: d.min(dd), dend: dd, key: i * 7 + seg }
    }
    pub fn paint(&self, cv: &mut Canvas, rough: f32) {
        let sf = Strokes::get(); let s = self.seed;
        cv.each(|px, y, u, v, p| {
            let b = self.at(u, v); let r = |k: i32| hf(b.key, k, s + 40); let (tone, line, kn) = grain(b.x, v + r(9), b.half, b.key, s + 50, self.knots); let g = self.grain; let m = aa(b.d); let (ox, oy) = ((r(1) * 900.0) as usize, (r(2) * 900.0) as usize);
            let base = warm(ramp(self.pal, r(3) * 0.999) * (1.0 + (r(4) - 0.5) * self.var), (r(5) - 0.5) * self.var * 0.4);
            let k = 1.0 + tone * 0.085 * g + sf.vert(px + ox, y + oy) * 0.055 + tn(u, v, 3, 2, s + 41) * 0.05; let mut c = base * k; c = c * (Vec3::ONE - Vec3::new(0.20, 0.25, 0.30) * (line * g)); c = mix(c, base * Vec3::new(0.62, 0.52, 0.43), kn * 0.75 * g.min(1.0));
            let mut h = self.depth * crate::masonry::dome(b.d, self.bev) + (r(6) - 0.5) * self.depth * 0.5 + (r(7) - 0.5) * b.x / b.half * 1.8 + tone * 0.7 * g - line * 1.1 * g + kn * 0.8;
            if self.nails { let q = vec2(b.x.abs() - b.half * 0.52, b.dend - 17.0).length(); let nm = 1.0 - smoothstep(4.2, 5.6, q); c = c * (1.0 - 0.14 * (1.0 - smoothstep(5.0, 11.0, q)) * (1.0 - nm)); let hi = 0.5 - (b.x.abs() - b.half * 0.52) * 0.02; c = mix(c, grey(0.50 + 0.1 * hi), nm); h += nm * 1.6; }
            p.c = mix(base * self.gapc, c, m); p.h = lerp(-self.depth * 0.6, h, m); p.r = lerp(0.95, rough + line * 0.06, m);
        });
    }
}

/// Boards are often painted almost white: every wood layer keeps its gaps 25-30 L* below the board (`sheet` prints it) once `finish` has added its cavity shading
/// (which takes red out first, hence the warm factors).
const GAP: Vec3 = Vec3::new(1.03, 0.90, 0.78);
const GAP_ROUGH: Vec3 = Vec3::new(0.92, 0.82, 0.72);
const GAP_PAINTED: Vec3 = Vec3::new(1.00, 0.91, 0.82);

pub fn planks() -> Baked {
    let mut cv = Canvas::new(grey(0.8), 0.75); Boards { n: 8, joints: 1, gap: 5.0, bev: 6.0, depth: 6.0, grain: 1.0, knots: 0.34, wobble: 1.0, nails: true, pal: &[hex(0xD6C8B4), hex(0xE2D6C4), hex(0xDCCDB6), hex(0xE8DDCC)], var: 0.10, seed: 400, gapc: GAP }.paint(&mut cv, 0.74);
    finish(cv, Fin { edge: 0.12, cav: 0.16, light: 0.05, scale: 4.5, ao: 0.5, ..Default::default() })
}
pub fn rough() -> Baked {
    let mut cv = Canvas::new(grey(0.8), 0.85); Boards { n: 6, joints: 1, gap: 9.0, bev: 9.0, depth: 8.0, grain: 1.5, knots: 0.5, wobble: 3.4, nails: true, pal: &[hex(0xD2C3AF), hex(0xDED2C0), hex(0xD8D0C6), hex(0xE6D9C4)], var: 0.16, seed: 430, gapc: GAP_ROUGH }.paint(&mut cv, 0.86);
    let mut r = Rng::new(431); // splits opening along the grain
    for _ in 0..26 { let p = vec2(r.f(), r.f()) * NF; let l = r.range(40.0, 150.0); let w = r.range(1.0, 2.6); let dx = r.range(-4.0, 4.0); let h = cv.h[cv.at(p)] - 4.0; let c = cv.c[cv.at(p)] * Vec3::new(0.95, 0.82, 0.68); cv.ribbon([p, p + vec2(dx, l * 0.5), p + vec2(0.0, l)], 6, |t| w * (1.0 - (t * 2.0 - 1.0).powi(2)), |_, _| Px { c, h, r: 0.95 }) }
    finish(cv, Fin { edge: 0.13, cav: 0.18, light: 0.06, scale: 5.0, ao: 0.5, ..Default::default() })
}
pub fn painted() -> Baked {
    let b = Boards { n: 8, joints: 1, gap: 5.0, bev: 7.0, depth: 6.0, grain: 0.32, knots: 0.12, wobble: 0.8, nails: false, pal: &[hex(0xD9D6D1), hex(0xE0DDD8), hex(0xDCDAD6)], var: 0.05, seed: 460, gapc: GAP_PAINTED }; let mut cv = Canvas::new(grey(0.8), 0.55); b.paint(&mut cv, 0.56);
    cv.each(|_, _, u, v, p| { // paint worn off along some edges: pale timber shows, with a crisp chipped lip
        let q = b.at(u, v); let n = tn(u, v, 7, 3, 461) + tn(u * 1.0, v, 30, 2, 462) * 0.3; let w = n * 1.25 - q.d.max(0.0) * 0.045 - 0.26; let m = smoothstep(0.0, 0.05, w); let lip = smoothstep(-0.05, 0.0, w) * (1.0 - m); if q.d > 0.0 { p.c = mix(p.c * (1.0 + lip * 0.06), hex(0xC4B49C) * (1.0 + tn(u * 6.0, v, 6, 1, 463) * 0.05), m * 0.85); p.h -= m * 1.2; p.r = lerp(p.r, 0.82, m) } });
    finish(cv, Fin { edge: 0.11, cav: 0.15, light: 0.05, scale: 4.5, ao: 0.5, ..Default::default() })
}
pub fn floor() -> Baked {
    let mut cv = Canvas::new(grey(0.8), 0.5); Boards { n: 12, joints: 2, gap: 2.6, bev: 3.0, depth: 2.4, grain: 0.85, knots: 0.15, wobble: 0.25, nails: false, pal: &[hex(0xCFC0AC), hex(0xDFD2BF), hex(0xE6DAC8), hex(0xD8C8B0), hex(0xEADFCF)], var: 0.12, seed: 480, gapc: GAP }.paint(&mut cv, 0.46);
    finish(cv, Fin { edge: 0.10, cav: 0.15, light: 0.04, scale: 2.5, er: 2, ao: 0.5, ..Default::default() })
}

pub fn bark() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.7), 0.92);
    cv.each(|x, y, u, v, p| { // tall overlapping plates split by deep furrows; plate faces are chiselled, edges crisp
        let (wx, wy) = (tn(u, v, 3, 2, 501), tn(u, v, 6, 2, 502)); let a = vor(u * 9.0 + wx * 0.75 + tn(u, v, 12, 2, 509) * 0.14, v * 2.0 + wy * 0.10, 9, 2, 0.9, 503); let r = |k: u32| idf(a.id, k);
        let ends = smoothstep(0.0, 0.35, a.d.y.abs() - a.d.x.abs()); let e = a.edge * (1.0 + 2.2 * ends) + tn(u, v, 26, 2, 505) * 0.03 + wy * 0.03; let pl = smoothstep(0.02, 0.10, e); let core = smoothstep(0.05, 0.34, e); let (fh, fg, fi) = facets(u * 15.0 + wx * 0.5, v * 6.0 + wy * 0.2, 15, 6, 1.7, 0.62, 0.1, 504); let fib = fb(u * 54.0 + wx * 3.0, v * 5.0, 54, 5, 2, 506);
        let split = smoothstep(0.10, 0.02, gn(u * 21.0 + wx * 1.75, v * 2.0, 21, 2, 510).abs()) * smoothstep(-0.25, 0.15, tn(u, v, 6, 2, 511)) * pl; let lit = -fg.y * 0.10 - fg.x * 0.07 - a.d.x * 0.16;
        p.h = pl * 13.0 + core * 9.0 + fh * 7.0 * pl + fib * 1.5 + (r(1) - 0.5) * 7.0 * pl - split * 6.0; let k = 0.06 + pl * 0.42 + core * 0.20 + lit * pl + fib * 0.07 + (r(2) - 0.5) * 0.16 + (idf(fi, 2) - 0.5) * 0.08 + sf.vert(x, y) * 0.08 - split * 0.27;
        p.c = warm(ramp(&[hex(0x6F605E), hex(0xA2948A), hex(0xC8BCAF), hex(0xE2D8CB), hex(0xF3EBDF)], k), (r(3) - 0.5) * 0.04 + lit * 0.08); p.r = 0.94 - 0.08 * k;
    });
    cv.brush(&Brush { count: 2400, len: 80.0, wid: 13.0, op: 0.38, val: 0.05, hue: 0.02, relief: 1.0, seed: 507 }, |u, v| 1.57 + tn(u, v, 4, 2, 508) * 0.4);
    finish(cv, Fin { edge: 0.09, cav: 0.12, light: 0.04, ns: 0.75, scale: 6.0, er: 3, ..Default::default() })
}
