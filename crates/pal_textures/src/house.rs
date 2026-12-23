//! Roofs, siding and interior finishes. All near-neutral: vertex colour tints them. "+V = down the roof / wall".
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};

pub fn shingle() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.88); let (nx, ny) = (7i32, 8i32); let ch = NF / ny as f32;
    cv.each(|x, y, u, v, p| {
        let wv = v + tn(u, v, 5, 2, 601) * 0.0028; let fy = wv * ny as f32; let iy = (fy.floor() as i32).rem_euclid(ny);
        // jittered butt line per shingle: test own course first, then the course beneath shows through
        let col = |iy: i32| { let fx = u * nx as f32 + if iy & 1 == 1 { 0.5 } else { 0.0 } + hf(iy, 3, 602) * 0.3; let i = fx.floor() as i32; let j = |k: i32| (hf((i + k).rem_euclid(nx), iy, 603) - 0.5) * 0.36; let f = fx - i as f32; let (a, b) = (j(0), 1.0 + j(1)); if f < a { (i - 1, j(-1) - 1.0, a, f) } else if f > b { (i + 1, b, 2.0 + j(2), f) } else { (i, a, b, f) } };
        let f = fy.fract(); let (i0, a, b, fx) = col(iy); let id = (i0.rem_euclid(nx), iy); let r = |k: i32| hf(id.0 * 31 + k, id.1, 604); let but = 0.985 - r(1) * 0.09; let (below, f2) = (f > but, f);
        let cw = NF / nx as f32; let (id, a, b, fx, along) = if below { let ny2 = (iy + 1).rem_euclid(ny); let (i, a, b, fx) = col(ny2); ((i.rem_euclid(nx), ny2), a, b, fx, f2 - 1.0) } else { (id, a, b, fx, f) };
        let r = |k: i32| hf(id.0 * 31 + k, id.1, 604); let ds = (fx - a).min(b - fx) * cw - 2.2 + tn(u, v, 30, 1, 605); let butd = if below { 99.0 } else { (but - f) * ch }; let sh = if below { 1.0 - smoothstep(0.0, 0.10, f - but) * 0.5 } else { 0.0 };
        let m = aa(ds); let g = fb((fx - a) * 12.0 + r(2) * 40.0, v * 6.0, 0, 6, 2, 606); let (ox, oy) = ((r(3) * 900.0) as usize, (r(4) * 900.0) as usize);
        let k = 0.80 + (r(5) - 0.5) * 0.15 + along * 0.07 + g * 0.05 + sf.vert(x + ox, y + oy) * 0.045 + sf.fine(x + ox, y + oy) * 0.03; let lip = smoothstep(9.0, 3.0, butd) * smoothstep(-0.5, 1.5, butd);
        p.c = warm(grey(k * (1.0 + lip * 0.10) * (1.0 - sh * 0.32)), (r(6) - 0.5) * 0.035 + 0.012); p.c = mix(p.c * vec3(0.48, 0.45, 0.46), p.c, m);
        p.h = 3.0 + along * 11.0 * 0.9 + (r(7) - 0.5) * 1.6 + g * 0.6; p.h = p.h * m + (1.0 - m) * (p.h - 4.0); p.h -= smoothstep(3.0, 0.0, butd) * 1.5; p.r = 0.88;
    });
    finish(cv, Fin { edge: 0.09, cav: 0.16, light: 0.05, scale: 5.0, soft: true, ..Default::default() })
}

pub fn roof_tile() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.7); let (nx, ny) = (8i32, 6i32); let ch = NF / ny as f32;
    cv.each(|x, y, u, v, p| {
        let ix = ((u * nx as f32).floor() as i32).rem_euclid(nx); let fx = (u * nx as f32).fract(); // S-profile pantile: wide barrel + narrow channel
        let prof = |fx: f32| if fx < 0.68 { let t = fx / 0.68 * 2.0 - 1.0; (1.0 - t * t).max(0.0).sqrt() } else { let t = (fx - 0.68) / 0.32 * 2.0 - 1.0; -0.28 * (1.0 - t * t).max(0.0).sqrt() }; let pr = prof(fx);
        let bow = if pr > 0.0 { pr * 0.075 } else { 0.0 }; let jit = (hf(ix, 9, 611) - 0.5) * 0.03; let fy = v * ny as f32 - bow + jit; let iy = (fy.floor() as i32).rem_euclid(ny); let f = fy.rem_euclid(1.0); let r = |k: i32| hf(ix * 31 + k, iy, 612); let (ox, oy) = ((r(1) * 900.0) as usize, (r(2) * 900.0) as usize);
        let sh = 1.0 - smoothstep(0.0, 0.13, f); let but = (1.0 - f) * ch; let lip = smoothstep(16.0, 7.0, but) * smoothstep(0.0, 2.5, but); let crev = smoothstep(0.05, 0.0, (fx - 0.68).abs().min(fx.min(1.0 - fx)) * 1.2); let n = tn(u, v, 6, 3, 613);
        let k = 0.79 + pr.max(0.0) * 0.10 - (-pr).max(0.0) * 0.22 + (r(3) - 0.5) * 0.12 + n * 0.06 + sf.fine(x + ox, y + oy) * 0.026 + sf.vert(x + ox, y + oy) * 0.025 + (0.35 - fx).max(0.0) * 0.08; p.c = warm(grey(k * (1.0 - sh * 0.30) * (1.0 + lip * 0.12) * (1.0 - crev * 0.20)), (r(4) - 0.5) * 0.035 + 0.015 - sh * 0.02);
        p.h = pr * 20.0 + f * 10.0 + (r(5) - 0.5) * 2.0 + n * 0.8 - smoothstep(3.0, 0.0, but) * 3.0; p.r = 0.70 + n * 0.08 + sh * 0.1;
    });
    finish(cv, Fin { edge: 0.08, cav: 0.13, light: 0.05, ns: 0.75, scale: 8.0, soft: true, ..Default::default() })
}

pub fn siding() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.84), 0.62); let n = 10i32; let bh = NF / n as f32;
    cv.each(|x, y, u, v, p| {
        let wob = tn(u, v, 4, 2, 621) * 0.9; let fy = v * n as f32 + wob / bh; let iy = (fy.floor() as i32).rem_euclid(n); let f = fy.rem_euclid(1.0); let r = |k: i32| hf(iy, k, 622); let jx = (u - r(1) + 0.5).rem_euclid(1.0) - 0.5; let j = jx.abs() * NF; let seg = 0; let rs = |k: i32| hf(iy * 2 + seg, k, 623);
        let but = (1.0 - f) * bh; let sh = 1.0 - smoothstep(0.0, 0.16, f); let lip = smoothstep(9.0, 4.0, but) * smoothstep(0.5, 2.5, but); let g = fb(u * 5.0, v * 90.0, 5, 90, 2, 624 + iy as u32 * 7 + seg as u32);
        let k = 0.845 + (rs(2) - 0.5) * 0.035 + f * 0.025 + g * 0.022 + sf.horz(x, y + (rs(3) * 900.0) as usize) * 0.022 + tn(u, v, 3, 3, 625) * 0.035; p.c = warm(grey(k), tn(u, v, 3, 2, 626) * 0.015 + 0.006) * (Vec3::ONE - vec3(0.36, 0.33, 0.27) * (sh * sh)) * (1.0 + lip * 0.07);
        let jm = 1.0 - smoothstep(0.8, 2.6, j); p.c *= 1.0 - jm * 0.35; p.h = f * 11.0 + g * 0.5 - smoothstep(2.5, 0.0, but) * 2.0 - jm * 2.5; let nl = vec2(j - 13.0, but - 18.0).length(); let nm = 1.0 - smoothstep(2.6, 4.0, nl); p.c *= 1.0 - nm * 0.14; p.h -= nm; p.r = 0.62 + g * 0.05;
    });
    finish(cv, Fin { edge: 0.08, cav: 0.12, light: 0.04, scale: 5.0, soft: true, ..Default::default() })
}

pub fn wallpaper() -> Baked {
    // Original motif: a drooping sprig between soft stripes, half-drop repeat.
    let mut cv = Canvas::new(grey(0.86), 0.8); let sf = Strokes::get();
    cv.each(|x, y, u, v, p| { let s = (u * 8.0).fract(); let st = smoothstep(0.44, 0.47, (s - 0.5).abs()); let b = smoothstep(0.02, 0.0, ((s - 0.5).abs() - 0.40).abs() - 0.004); p.c = warm(grey(0.865 - st * 0.05 - b * 0.04 + sf.fine(x, y) * 0.012 + tn(u, v, 2, 3, 631) * 0.018), 0.012); p.h = tn(u, v, 100, 1, 632) * 0.15; });
    let ink = hex(0xBDB6A8); let ink2 = hex(0xCBC5B6);
    for c in 0..8 { for r in 0..4 { let o = vec2((c as f32 + 0.5) * 128.0, r as f32 * 256.0 + if c & 1 == 1 { 128.0 } else { 0.0 } + 40.0); let mir = if c & 1 == 1 { -1.0 } else { 1.0 };
        cv.ribbon([o + vec2(-6.0 * mir, -78.0), o + vec2(22.0 * mir, -10.0), o + vec2(-8.0 * mir, 70.0)], 14, |t| 2.4 - t * 1.0, |_, _| Px { c: ink, h: 0.5, r: 0.7 });
        for i in 0..7 { let t = 0.08 + i as f32 / 7.5; let p = o + vec2(-6.0 * mir, -78.0) * ((1.0 - t) * (1.0 - t)) + vec2(22.0 * mir, -10.0) * (2.0 * t * (1.0 - t)) + vec2(-8.0 * mir, 70.0) * (t * t); let side = if i & 1 == 0 { 1.0 } else { -1.0 }; let l = 38.0 - (t - 0.4).abs() * 20.0; cv.leaf(&Leaf { base: p, ang: 1.57 - side * 0.95, len: l, hw: 9.0, bend: side * 0.12, shape: ovate }, |s, tt| Px { c: if tt.abs() < 0.10 && s < 0.85 { hex(0xDAD5C9) } else if tt > 0.0 { ink } else { ink2 }, h: 0.6, r: 0.7 }) }
        for k in 0..5 { let q = o + vec2(-8.0 * mir, 76.0) + Vec2::from_angle(k as f32 * 1.2566 + 0.3) * 6.5; cv.ribbon([q, q, q + Vec2::X * 0.1], 1, |_| 4.4, |_, _| Px { c: hex(0xD3C2AC), h: 0.6, r: 0.7 }) } } }
    finish(cv, Fin { edge: 0.03, cav: 0.05, light: 0.03, scale: 1.0, ..Default::default() })
}

pub fn tile_floor() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.84), 0.35); let n = 4i32; let c = NF / n as f32;
    cv.each(|x, y, u, v, p| {
        let (ix, iy) = ((u * n as f32) as i32, (v * n as f32) as i32); let q = (vec2((u * n as f32).fract(), (v * n as f32).fract()) - 0.5) * c; let e = q.abs() - (c * 0.5 - 4.0) + 7.0; let d = -(e.max(Vec2::ZERO).length() + e.x.max(e.y).min(0.0) - 7.0); let m = aa(d); let r = |k: i32| hf(ix * 9 + k, iy, 641); let (ox, oy) = ((r(1) * 900.0) as usize, (r(2) * 900.0) as usize);
        let vein = { let w = fb(u * 5.0, v * 5.0, 5, 5, 4, 642 + (ix * 4 + iy) as u32 * 5); smoothstep(0.045, 0.0, w.abs()) * smoothstep(-0.2, 0.3, tn(u, v, 4, 2, 643)) };
        let k = if (ix + iy) & 1 == 0 { 0.875 } else { 0.79 } + (r(4) - 0.5) * 0.025 + sf.broad(x + ox, y + oy) * 0.02 + sf.fine(x + ox, y + oy) * 0.012 - vein * 0.05 - (q.x + q.y) / c * 0.02; let t = warm(grey(k), (r(5) - 0.5) * 0.02 + 0.006); p.c = mix(grey(0.63) * vec3(1.0, 0.975, 0.94) * (1.0 + tn(u, v, 30, 2, 644) * 0.06), t, m);
        p.h = 2.6 * crate::masonry::dome(d, 5.0) + (r(6) - 0.5) * 0.5 + (r(7) - 0.5) * q.x / c * 0.8; p.r = lerp(0.9, 0.30 + sf.broad(x + ox, y + oy) * 0.05 + vein * 0.05, m);
    });
    finish(cv, Fin { edge: 0.10, cav: 0.12, light: 0.05, scale: 2.5, er: 2, ..Default::default() })
}

pub fn carpet() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.97);
    cv.each(|x, y, u, v, p| { let c = vor(u * 80.0, v * 80.0, 80, 80, 0.75, 651); let tuft = smoothstep(0.62, 0.05, c.f1); let nap = sf.broad(x, y); // brushed nap: broad lighter and darker sweeps
        let k = 0.79 + nap * 0.05 + sf.fine(x, y) * 0.025 + (tuft - 0.5) * 0.13 + (idf(c.id, 1) - 0.5) * 0.07 + tn(u, v, 3, 2, 652) * 0.03; p.c = warm(grey(k), nap * 0.015 + (idf(c.id, 2) - 0.5) * 0.03); p.h = tuft * 3.2 + nap * 0.8; });
    finish(cv, Fin { edge: 0.03, cav: 0.08, light: 0.05, ns: 0.6, scale: 3.0, er: 2, ..Default::default() })
}
