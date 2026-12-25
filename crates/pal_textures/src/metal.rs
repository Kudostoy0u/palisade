//! Metals and gun finishes.
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2};

/// Long hairline scratches, wrapped.
pub fn scratches(cv: &mut Canvas, seed: u64, n: usize, len: (f32, f32), ang: Option<f32>, bright: f32) {
    let mut r = Rng::new(seed); for _ in 0..n { let p = vec2(r.f(), r.f()) * NF; let a = ang.map_or(r.f() * 6.283, |a| a + r.range(-0.25, 0.25)); let d = Vec2::from_angle(a); let l = r.range(len.0, len.1); let w = r.range(0.7, 1.3); cv.hairline(p, p + d * l, w, bright * r.range(0.4, 1.0), -0.05); }
}
/// Domed rivet at texel offset q: applies highlight, contact shadow and height.
#[inline]
pub fn rivet(p: &mut Px, q: Vec2, rad: f32) {
    let l = q.length(); if l > rad * 2.2 { return } let m = aa(rad - l); let sh = smoothstep(rad * 2.0, rad * 0.9, (q - vec2(0.0, rad * 0.35)).length()) * (1.0 - m); p.c *= 1.0 - sh * 0.24;
    if m > 0.0 { let k = (1.0 - (l / rad).powi(2)).max(0.0).sqrt(); let hi = (-(q.x * 0.5 + q.y) / rad * 0.10) + smoothstep(rad * 0.42, rad * 0.1, (q - vec2(-0.3, -0.4) * rad).length()) * 0.12; p.c = mix(p.c, p.c * (1.02 + hi) + hi.max(0.0) * 0.12, m); p.h += m * k * rad * 0.55; p.r = lerp(p.r, p.r - 0.06, m) }
}

pub fn panel() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.45);
    cv.each(|x, y, u, v, p| { // offset sheet layout: 2 columns, staggered horizontal seams
        let ix = (u * 2.0) as i32; let vv = (v + ix as f32 * 0.5 + 0.12).fract(); let q = vec2((u * 2.0).fract() * 512.0, vv * NF); let e = vec2(q.x.min(512.0 - q.x), q.y.min(NF - q.y)); let d = e.x.min(e.y); let r = |k: i32| hf(ix, k, 801); let n = tn(u, v, 3, 3, 802); let (ox, oy) = ((r(1) * 900.0) as usize, (r(2) * 900.0) as usize);
        let k = 0.80 + (r(3) - 0.5) * 0.05 + n * 0.055 + sf.broad(x + ox, y + oy) * 0.028 + sf.vert(x + ox, y + oy) * 0.022 - (q.y / NF - 0.5) * 0.03; p.c = warm(vec3(0.985, 1.0, 1.015) * k, n * 0.03); p.r = 0.44 + n * 0.12 + sf.broad(x, y) * 0.05; p.h = n * 1.8 + crate::masonry::dome(d - 2.0, 4.0) * 3.5;
        let g = 1.0 - smoothstep(1.0, 3.0, d); p.c *= 1.0 - g * 0.45; p.r += g * 0.3; let fold = smoothstep(32.0, 29.0, d) * smoothstep(0.0, 3.0, d); p.h += fold * 1.6; p.c *= 1.0 + 0.035 * fold;
        for (a, b) in [(q.x, q.y), (512.0 - q.x, q.y)] { if a < 32.0 { rivet(p, vec2(a - 16.0, b.rem_euclid(64.0) - 32.0), 5.6) } } if e.y < 32.0 && e.x > 40.0 { rivet(p, vec2((q.x + 32.0).rem_euclid(64.0) - 32.0, e.y - 16.0), 5.6) }
        let drip = fb(u * 40.0, v * 2.0, 40, 2, 2, 803) * smoothstep(140.0, 0.0, q.y); p.c *= 1.0 - drip.max(0.0) * 0.14;
    });
    scratches(&mut cv, 804, 90, (25.0, 120.0), None, 0.10); finish(cv, Fin { edge: 0.10, cav: 0.14, light: 0.05, scale: 3.5, er: 2, ..Default::default() })
}
pub fn corrugated() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.45); let n = 14.0;
    cv.each(|x, y, u, v, p| {
        let w = (u * n * 6.2831853).cos(); let w = w * (1.0 + 0.25 * (1.0 - w * w)); let ph = (u * n).fract(); let s = tn(u, v, 3, 3, 811); let streak = fb(u * 42.0, v * 2.0, 42, 2, 3, 812); let lap = (v * NF - 6.0).rem_euclid(NF); let under = smoothstep(46.0, 0.0, lap); let lip = smoothstep(1010.0, 1018.0, lap);
        let side = (ph * 6.2831853).sin(); let k = 0.79 + w * 0.085 - side * 0.045 + s * 0.05 + streak * 0.045 + sf.vert(x, y) * 0.025 - under * 0.13 + lip * 0.07; p.c = warm(vec3(0.985, 1.0, 1.015) * k, s * 0.04 + streak.max(0.0) * 0.05); p.h = w * 13.0 + lap / NF * 5.0 + s * 1.5; p.r = 0.42 + s * 0.12 + streak * 0.08 + under * 0.15;
        for row in [0.955f32, 0.46] { let c = ((u * n * 0.5).fract() - 0.5) * NF / n * 2.0; let c = c.abs() - NF / n; let dy = v * NF - row * NF; if dy.abs() < 16.0 { rivet(p, vec2(c, dy), 5.4) } if dy > 0.0 && dy < 120.0 { let rs = smoothstep(5.0, 1.0, c.abs()) * smoothstep(120.0, 6.0, dy); p.c = mix(p.c, p.c * vec3(0.90, 0.80, 0.70), rs * 0.45) } }
    });
    finish(cv, Fin { edge: 0.06, cav: 0.08, light: 0.05, ns: 0.8, scale: 12.0, ..Default::default() })
}
pub fn painted() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.84), 0.38);
    cv.each(|x, y, u, v, p| {
        let n = tn(u, v, 2, 3, 821); p.c = warm(grey(0.845 + n * 0.035 + sf.broad(x, y) * 0.016 + sf.fine(x, y) * 0.009), n * 0.014); p.h = n * 2.0 + tn(u, v, 40, 1, 822) * 0.22; p.r = 0.36 + n * 0.08 + sf.broad(x, y) * 0.03;
        // Chips flake off in whole splinters: cells just under 1 cm that go or stay, so outlines are angular. Many are single splinters down to the pale
        // primer; only where several go together does bare metal show in the middle. They keep to loose groups with clean paint between: the tile repeats
        // every 2 m, also over a ship's side, and evenly spread dark chips look like confetti there. Rust at edges and seams belongs to the mesh.
        let k = vor(u * 230.0, v * 230.0, 230, 230, 0.95, 823); let (cu, cv_) = (u - k.d.x / 230.0, v - k.d.y / 230.0); let grp = smoothstep(0.16, 0.34, tn(cu, cv_, 3, 2, 824));
        let c = tn(cu, cv_, 19, 3, 827) + (idf(k.id, 3) - 0.5) * 0.22 - 0.83 + 0.42 * grp; let on = (c > 0.0) as u32 as f32; let core = smoothstep(0.11, 0.13, c);
        p.c = mix(p.c, mix(vec3(0.935, 0.925, 0.905), vec3(0.735, 0.725, 0.715), core), on); p.h -= on * (0.35 + 0.35 * core); p.r = lerp(p.r, 0.62 - 0.17 * core, on); let dust = fb(u * 30.0, v * 2.0, 30, 2, 2, 825).max(0.0); p.c *= 1.0 - dust * 0.035;
    });
    scratches(&mut cv, 826, 40, (20.0, 90.0), None, 0.06); finish(cv, Fin { edge: 0.09, cav: 0.12, light: 0.05, scale: 2.5, er: 2, ..Default::default() })
}
pub fn bare() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.35);
    cv.each(|x, y, u, v, p| { let n = tn(u, v, 3, 3, 831); let br = fb(u * 3.0, v * 170.0, 3, 170, 2, 832); let c = vor(u * 5.0 + tn(u, v, 5, 2, 833) * 0.3, v * 5.0, 5, 5, 0.9, 834); let k = 0.80 + n * 0.07 + br * 0.045 + sf.horz(x, y) * 0.03 + (idf(c.id, 1) - 0.5) * 0.035 * smoothstep(0.0, 0.15, c.edge); p.c = warm(vec3(0.985, 1.0, 1.02) * k, n * 0.02); p.h = n * 1.5 + br * 0.35; p.r = 0.33 + n * 0.10 - br * 0.05 + sf.broad(x, y) * 0.05; });
    scratches(&mut cv, 835, 120, (30.0, 160.0), None, 0.09); finish(cv, Fin { edge: 0.05, cav: 0.08, light: 0.05, scale: 2.5, er: 2, ..Default::default() })
}
pub fn gun_metal() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.4);
    cv.each(|x, y, u, v, p| { let n = tn(u, v, 3, 3, 841); let br = fb(u * 4.0, v * 120.0, 4, 120, 2, 842); let k = 0.80 + n * 0.05 + br * 0.028 + sf.fine(x, y) * 0.022 + sf.horz(x, y) * 0.018; p.c = warm(vec3(0.99, 1.0, 1.015) * k, n * 0.025); p.h = n * 1.0 + br * 0.22 + tn(u, v, 90, 1, 843) * 0.15; p.r = 0.38 + n * 0.10 + br * 0.04 + sf.broad(x, y) * 0.05; });
    scratches(&mut cv, 844, 60, (18.0, 90.0), None, 0.12); finish(cv, Fin { edge: 0.05, cav: 0.08, light: 0.04, scale: 2.0, er: 2, ..Default::default() })
}
pub fn gun_polymer() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.65);
    cv.each(|x, y, u, v, p| { let c = vor(u * 128.0, v * 128.0, 128, 128, 0.85, 851); let st = smoothstep(0.6, 0.15, c.f1); let n = tn(u, v, 3, 3, 852); p.c = warm(grey(0.80 + (st - 0.5) * 0.045 + n * 0.035 + sf.broad(x, y) * 0.022 + sf.fine(x, y) * 0.012), n * 0.015); p.h = st * 1.3 + n * 0.8; p.r = 0.66 - st * 0.08 + n * 0.06; });
    scratches(&mut cv, 853, 26, (15.0, 70.0), None, 0.07); finish(cv, Fin { edge: 0.03, cav: 0.07, light: 0.03, ns: 0.7, scale: 2.0, er: 2, ..Default::default() })
}
