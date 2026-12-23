//! Alpha-cut foliage cards. Drawn leaf by leaf, back to front, with contact shadows between layers.
//! Greys are bright and near-neutral (vertex colour supplies the green); hue drifts warm on lit leaves, cool in the depths.
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

const SHADOW: Vec3 = Vec3::new(0.40, 0.50, 0.56);
/// Tone ramp shared by all foliage: deep cool shade to sunlit warm.
fn tone(k: f32) -> Vec3 { ramp(&[vec3(0.34, 0.45, 0.46), vec3(0.52, 0.63, 0.55), vec3(0.72, 0.80, 0.66), vec3(0.88, 0.92, 0.74), vec3(0.985, 0.985, 0.82)], k) }

/// One broad leaf: folded along the midrib, side veins, bright rim. `k` = tone 0..1.
fn broad_leaf(cv: &mut Canvas, l: &Leaf, k: f32, z: f32, shadow: f32, hue: f32) {
    cv.leaf_shadow(l, vec2(5.0, 11.0), 15.0, shadow, SHADOW);
    let up = -l.ang.sin(); let side = if l.ang.cos() > 0.0 { -1.0 } else { 1.0 }; let len = l.len;
    cv.leaf(l, |s, t| {
        let a = t.abs(); let lit = if t * side > 0.0 { 0.085 } else { -0.075 }; let rib = smoothstep(0.075 - 0.045 * s, 0.03 - 0.02 * s, a) * smoothstep(1.0, 0.86, s);
        let vp = (s * 6.2 - a * 1.35 + 0.15).fract(); let vein = smoothstep(0.10, 0.02, (vp - 0.5).abs()) * smoothstep(0.98, 0.6, a) * smoothstep(0.03, 0.12, s) * smoothstep(0.97, 0.8, s); let rim = smoothstep(0.80, 0.97, a);
        let puff = 1.0 - ((vp - 0.5).abs() * 2.0 - 0.0).min(1.0); let kk = k + lit + (s - 0.45) * 0.20 + up * 0.03 - vein * 0.055 + rim * 0.07 + rib * 0.16 - puff * 0.035 - smoothstep(0.22, 0.0, s) * 0.16;
        Px { c: warm(tone(kk), hue), h: z + (1.0 - a) * -len * 0.055 + (s * PI).sin() * len * 0.05 - rib * 1.2 - vein * 0.5, r: 0.58 + rib * 0.1 + (1.0 - k) * 0.15 }
    });
}

pub fn leaves() -> Baked {
    let mut cv = Canvas::cutout(tone(0.25), 0.65); let mut r = Rng::new(700); let c0 = vec2(512.0, 512.0);
    let rim = |a: f32| 512.0 * (0.985 + 0.05 * (a * 3.0 + 0.6).sin() + 0.04 * (a * 5.0 + 2.1).sin() + 0.03 * (a * 9.0).sin());
    // twigs: seen through the gaps
    for i in 0..9 { let a = i as f32 / 9.0 * TAU + r.range(-0.2, 0.2); let d = Vec2::from_angle(a); let l = rim(a) * r.range(0.62, 0.8); cv.ribbon([c0 + vec2(0.0, 30.0), c0 + d * l * 0.5 + d.perp() * r.range(-50.0, 50.0), c0 + d * l], 12, |t| 8.0 - 5.5 * t, |_, s| Px { c: vec3(0.55, 0.47, 0.38) * (1.0 - s * 0.2), h: 0.0, r: 0.9 }) }
    // (count, inner radius, outer radius, tone, length range, shadow)
    let layers = [(38, 0.62, 1.02, 0.10, (168.0, 214.0), 0.0), (36, 0.42, 1.03, 0.33, (160.0, 206.0), 0.50), (32, 0.14, 0.95, 0.57, (150.0, 196.0), 0.62), (19, 0.0, 0.74, 0.79, (140.0, 182.0), 0.66)];
    for (li, &(n, r0, r1, k, (l0, l1), sh)) in layers.iter().enumerate() {
        let off = r.f() * TAU; let mut ls: Vec<(f32, Leaf, f32)> = (0..n).map(|i| {
            let f = (i as f32 + 0.5) / n as f32; let a = off + i as f32 * 2.399963 + r.range(-0.2, 0.2); let rr = lerp(r0, r1, f.sqrt()); let len = r.range(l0, l1) * if li == 3 { 0.95 } else { 1.0 };
            let rad = rim(a); let tipr = (rad * rr).max(len * 0.35); let out = Vec2::from_angle(a); let tip = c0 + out * tipr; let mut ang = a + r.range(-0.55, 0.55); let dv = Vec2::from_angle(ang) + vec2(0.0, 0.22 + if rr < 0.35 { 0.5 } else { 0.0 }); ang = dv.y.atan2(dv.x);
            let base = tip - Vec2::from_angle(ang) * len; let lightk = 0.10 * (-out.y * 0.8 - out.x * 0.45) * rr; (rr, Leaf { base, ang, len, hw: len * r.range(0.29, 0.37), bend: r.range(-0.16, 0.16), shape: ovate }, k + lightk + r.range(-0.075, 0.075)) }).collect();
        ls.sort_by(|a, b| b.0.total_cmp(&a.0)); // outer first so inner leaves overlap their stems
        for (rr, mut l, k) in ls { // keep the tip inside the card
            let tip = l.base + Vec2::from_angle(l.ang) * l.len + Vec2::from_angle(l.ang).perp() * l.bend * l.len; let over = vec2((tip.x - 1012.0).max(0.0) + (tip.x - 12.0).min(0.0), (tip.y - 1012.0).max(0.0) + (tip.y - 12.0).min(0.0)); l.base -= over; let _ = rr;
            let hue = r.range(-0.045, 0.05); broad_leaf(&mut cv, &l, k, li as f32 * 9.0, sh, hue) }
    }
    finish(cv, Fin { ns: 0.9, ..Default::default() })
}

pub fn needles() -> Baked {
    let mut cv = Canvas::cutout(tone(0.25), 0.7); let mut r = Rng::new(720); let stem = |t: f32| vec2(512.0 + (t * 2.4).sin() * 16.0, 1023.0 - t * 985.0);
    let env = |t: f32| 490.0 * ((t + 0.16).min(1.0).powf(0.42) * (1.02 - t).powf(0.80) * 1.62).min(1.0); // half-width of the bough at height t
    // one feathered branchlet: twig then two ranks of needles, base to tip
    fn spray(cv: &mut Canvas, r: &mut Rng, a: Vec2, dir: f32, len: f32, k: f32, z: f32, nl: f32, bend: f32) {
        let d = Vec2::from_angle(dir); let at = |t: f32| a + d * (len * t) + d.perp() * (bend * len * t * t); let sh = Leaf { base: a, ang: dir, len: len + nl * 0.6, hw: nl * 0.72, bend, shape: lance }; if z > 1.0 { cv.leaf_shadow(&sh, vec2(4.0, 12.0), 16.0, 0.46, SHADOW) }
        cv.ribbon([a, at(0.5), at(1.0)], 8, |t| 4.8 - 3.0 * t, |_, s| Px { c: vec3(0.60, 0.50, 0.38) * (0.8 + k * 0.35 - s * 0.15), h: z + 1.0, r: 0.9 });
        let n = (len / 7.6) as i32; for i in 0..=n { let t = i as f32 / n as f32; for side in [-1.0f32, 1.0] { let l = nl * (0.72 + 0.28 * (t * PI).sin()) * r.range(0.86, 1.12) * (1.0 - 0.52 * t * t); let ad = dir + side * (0.98 - 0.55 * t * t) + r.range(-0.12, 0.12) + 2.0 * bend * t * 0.8; let v = Vec2::from_angle(ad); let p = at(t); let kk = k + 0.10 * t + r.range(-0.10, 0.10) + if v.y < 0.0 { 0.06 } else { -0.05 }; let hue = r.range(-0.03, 0.03);
            cv.ribbon([p, p + v * l * 0.55, p + v * l + d * l * 0.16], 3, |t| 4.9 * (1.0 - t * t * 0.86), |t, s| Px { c: warm(tone(kk - 0.13 * (1.0 - t) + if s.abs() < 0.3 { 0.05 } else { -0.03 * s * side }), hue), h: z + (1.0 - s * s) * 2.2 + t * 2.0, r: 0.6 }) } }
        for k2 in -2..=2 { let v = Vec2::from_angle(dir + k2 as f32 * 0.26 + 2.0 * bend * 0.8); let p = at(1.0); cv.ribbon([p, p + v * nl * 0.28, p + v * nl * 0.56], 2, |t| 4.6 * (1.0 - t * t * 0.86), |t, _| Px { c: tone(k + 0.14 + t * 0.06), h: z + 3.0, r: 0.6 }) }
    }
    for (layer, (k, z, cnt, sc)) in [(0.16f32, 0.0f32, 11, 1.0f32), (0.42, 5.0, 11, 0.93), (0.68, 11.0, 9, 0.70)].into_iter().enumerate() {
        for i in 0..cnt { let t = 0.05 + (i as f32 + layer as f32 * 0.37) / cnt as f32 * 0.86; if t > 0.93 { continue } for side in [-1.0f32, 1.0] {
            let tt = (t + if side > 0.0 { 0.032 } else { 0.0 } + r.range(-0.012, 0.012)).min(0.95); let a = stem(tt); let up = 0.36 + 0.42 * tt + r.range(-0.09, 0.09); let dir = if side > 0.0 { -up } else { PI + up }; let w = env(tt) * sc * r.range(0.9, 1.05); let nl = 62.0 - 14.0 * tt; let len = ((w - nl * 0.5) / up.cos()).max(46.0);
            let len = if side > 0.0 { len.min((1008.0 - a.x - nl * 0.6) / dir.cos().abs()) } else { len.min((a.x - 16.0 - nl * 0.6) / dir.cos().abs()) }; let len = len.min((a.y - 96.0) / (up.sin() * 1.1 + up.cos() * 0.62)).max(26.0); let (dk, bd) = (r.range(-0.05, 0.05), r.range(0.04, 0.16)); spray(&mut cv, &mut r, a, dir, len, k + dk + tt * 0.06, z, nl, side * bd); } }
    }
    let p = [stem(0.0) + vec2(0.0, 6.0), stem(0.5), stem(0.86)]; cv.ribbon(p, 24, |t| 11.0 - 7.0 * t, |_, s| Px { c: vec3(0.70, 0.58, 0.44) * (0.95 - s * 0.18), h: 16.0, r: 0.9 });
    spray(&mut cv, &mut r, stem(0.80), -PI * 0.5, 178.0, 0.76, 16.0, 48.0, 0.02);
    finish(cv, Fin { ns: 0.6, ..Default::default() })
}

/// Broad arching grass blade with a centre crease.
fn blade(cv: &mut Canvas, p: [Vec2; 3], w: f32, k: f32, z: f32, hue: f32) {
    let side = if p[2].x > p[0].x { 1.0 } else { -1.0 };
    cv.ribbon(p, 22, |t| w * (0.62 + 0.75 * t.min(0.45)) * (1.0 - t * t * t).max(0.0).powf(0.8), |t, s| { let cr = smoothstep(0.16, 0.04, s.abs()); Px { c: warm(tone(k - 0.30 * (1.0 - t).powi(2) + 0.15 * t + if s * side > 0.0 { 0.055 } else { -0.05 } + cr * 0.10 + smoothstep(0.75, 0.98, s.abs()) * 0.05), hue + 0.02 * t), h: z - (1.0 - s.abs()) * 3.0, r: 0.6 } });
}
pub fn fern() -> Baked {
    let mut cv = Canvas::cutout(tone(0.3), 0.7); let mut r = Rng::new(740);
    let shoot = |r: &mut Rng, f: f32, h: f32, lean: f32| { let b = vec2(512.0 + f * 200.0 + r.range(-16.0, 16.0), 1023.0); let tip = vec2((512.0 + f * lean).clamp(22.0, 1002.0), 1023.0 - h); let m = vec2(lerp(b.x, tip.x, 0.24), 1023.0 - h * r.range(0.70, 0.86)); [b, m, tip] };
    for i in 0..25 { let f = (i as f32 + 0.5) / 25.0 * 2.0 - 1.0; let h = (1010.0 - f.abs().powf(1.7) * 560.0) * r.range(0.82, 1.02); let p = shoot(&mut r, f, h, 500.0); let k = 0.30 + r.range(-0.07, 0.07); let w = r.range(14.0, 19.0); let hue = r.range(-0.03, 0.02); blade(&mut cv, p, w, k, 0.0, hue) }
    // fern fronds arching out through the grass
    for (f, h, lean, k) in [(-0.95f32, 420.0f32, 480.0f32, 0.40f32), (0.95, 450.0, 480.0, 0.42), (-0.55, 700.0, 640.0, 0.50), (0.60, 660.0, 620.0, 0.52)] {
        let p = shoot(&mut r, f, h, lean); let at = |t: f32| p[0] * ((1.0 - t) * (1.0 - t)) + p[1] * (2.0 * t * (1.0 - t)) + p[2] * (t * t); let n = 24;
        for i in 3..n { let t = i as f32 / n as f32; let d = (at(t + 0.01) - at(t - 0.01)).normalize(); let l = 118.0 * ((t * 1.25).min(1.0).powf(0.7) * (1.0 - t).powf(0.65) * 1.3).min(1.0) + 12.0; for side in [-1.0f32, 1.0] { let ang = d.y.atan2(d.x) + side * (1.12 - 0.35 * t); let b = at(t); let e = b + Vec2::from_angle(ang) * l; if e.x < 8.0 || e.x > 1016.0 { continue }
            let lf = Leaf { base: b, ang, len: l, hw: 11.5 * (1.0 - t * 0.35), bend: -side * 0.14, shape: lance }; cv.leaf_shadow(&lf, vec2(3.0, 7.0), 9.0, 0.35, SHADOW); let kk = k + t * 0.18 + if e.y < b.y { 0.07 } else { -0.05 } + r.range(-0.04, 0.04); cv.leaf(&lf, |s, tt| Px { c: tone(kk + (s - 0.5) * 0.12 + if tt * side < 0.0 { 0.05 } else { -0.04 } + smoothstep(0.2, 0.06, tt.abs()) * 0.10), h: 6.0 - (1.0 - tt.abs()) * 2.5, r: 0.62 }) } }
        cv.ribbon(p, 24, |t| 5.6 - 3.8 * t, |t, s| Px { c: tone(k + 0.24 + 0.1 * t - s * 0.08), h: 9.0, r: 0.7 });
    }
    for (lo, hi, n, k, z) in [(0.55, 0.90, 19, 0.50, 10.0), (0.32, 0.68, 14, 0.70, 16.0)] { for i in 0..n { let f = (i as f32 + r.range(0.2, 0.8)) / n as f32 * 2.0 - 1.0; let h = (960.0 - f.abs().powf(1.5) * 440.0) * r.range(lo, hi); let p = shoot(&mut r, f, h, 440.0); let k = k + r.range(-0.08, 0.08); let w = r.range(13.0, 18.0); let hue = r.range(-0.03, 0.04);
        let sh = Leaf { base: p[0], ang: (p[2] - p[0]).y.atan2((p[2] - p[0]).x), len: h * 0.95, hw: w * 0.9, bend: 0.0, shape: lance }; cv.leaf_shadow(&sh, vec2(8.0, 6.0), 14.0, 0.28, SHADOW); blade(&mut cv, p, w, k, z, hue) } }
    finish(cv, Fin { ns: 0.6, ..Default::default() })
}

pub fn flower() -> Baked {
    let mut cv = Canvas::cutout(vec3(0.62, 0.74, 0.50), 0.7); let mut r = Rng::new(760);
    let green = |k: f32| ramp(&[hex(0x47703F), hex(0x6B9A4C), hex(0x93BD5E), hex(0xC0DB86)], k);
    // basal foliage
    for i in 0..26 { let f = r.range(-1.0, 1.0); let h = r.range(230.0, 520.0) * (1.0 - f.abs() * 0.35); let b = vec2(512.0 + f * 210.0, 1023.0); let tip = vec2((512.0 + f * 470.0 + r.range(-40.0, 40.0)).clamp(16.0, 1008.0), 1023.0 - h); let k = 0.15 + 0.55 * i as f32 / 26.0; let w = r.range(12.0, 19.0); let sd = if f > 0.0 { 1.0 } else { -1.0 };
        cv.ribbon([b, vec2(lerp(b.x, tip.x, 0.3), 1023.0 - h * 0.75), tip], 16, |t| w * (0.6 + t.min(0.5)) * (1.0 - t * t * t).powf(0.8), |t, s| Px { c: green(k + t * 0.25 - 0.1 + if s * sd > 0.0 { 0.07 } else { -0.06 } + smoothstep(0.16, 0.04, s.abs()) * 0.12), h: k * 10.0 - (1.0 - s.abs()) * 2.5, r: 0.65 }) }
    let heads = [(0.50f32, 0.115f32, 98.0f32, 0.0f32), (0.22, 0.20, 88.0, -0.25), (0.79, 0.19, 90.0, 0.25), (0.36, 0.36, 82.0, -0.1), (0.65, 0.35, 84.0, 0.12), (0.105, 0.43, 70.0, -0.4), (0.895, 0.42, 72.0, 0.4), (0.50, 0.52, 76.0, 0.05), (0.26, 0.59, 64.0, -0.2), (0.75, 0.59, 66.0, 0.2)];
    for &(x, y, rad, _) in &heads { let h = vec2(x, y) * NF; let b = vec2(512.0 + (x - 0.5) * 230.0, 1023.0); let m = vec2(lerp(b.x, h.x, 0.35), lerp(b.y, h.y, 0.7)); cv.ribbon([b, m, h], 16, |t| 7.0 - 2.4 * t, |t, s| Px { c: green(0.42 + 0.35 * t - s * 0.14), h: 8.0, r: 0.7 });
        let at = |t: f32| b * ((1.0 - t) * (1.0 - t)) + m * (2.0 * t * (1.0 - t)) + h * (t * t); for (t, sd) in [(0.42, 1.0f32), (0.60, -1.0)] { let l = Leaf { base: at(t), ang: -PI * 0.5 + sd * 0.85, len: rad * 1.25, hw: rad * 0.21, bend: sd * 0.2, shape: lance }; cv.leaf(&l, |s, tt| Px { c: green(0.5 + s * 0.3 + if tt * sd < 0.0 { 0.08 } else { -0.08 } + smoothstep(0.16, 0.04, tt.abs()) * 0.12), h: 9.0, r: 0.65 }) } }
    let mut ord: Vec<usize> = (0..heads.len()).collect(); ord.sort_by(|&a, &b| heads[b].1.total_cmp(&heads[a].1)); // low flowers first? draw far (high) last so tops stay clean
    for i in ord { let (x, y, rad, tilt) = heads[i]; let c = vec2(x, y) * NF; let n = 11 + (i % 3) * 2; let sq = 0.80; let rot = Vec2::from_angle(tilt); let map = |p: Vec2| c + vec2(p.x, p.y * sq).rotate(rot); let a0 = r.f() * TAU;
        cv.leaf_shadow(&Leaf { base: c - vec2(rad, 0.0), ang: 0.0, len: rad * 2.0, hw: rad * 0.8, bend: 0.0, shape: petal }, vec2(4.0, 14.0), 14.0, 0.4, vec3(0.5, 0.55, 0.6));
        for ring in 0..2 { for j in 0..n { let a = a0 + (j as f32 + ring as f32 * 0.5) * TAU / n as f32 + r.range(-0.07, 0.07); let e = map(Vec2::from_angle(a) * rad * if ring == 0 { 1.0 } else { 0.86 } * r.range(0.93, 1.05)); let b = map(Vec2::from_angle(a) * rad * 0.16); let d = e - b; let l = Leaf { base: b, ang: d.y.atan2(d.x), len: d.length(), hw: rad * 0.185, bend: r.range(-0.06, 0.06), shape: petal };
            if ring == 1 { cv.leaf_shadow(&l, vec2(1.5, 4.0), 5.0, 0.16, vec3(0.62, 0.66, 0.82)) } let kb = if ring == 0 { 0.86 } else { 0.94 } + r.range(-0.03, 0.03);
            cv.leaf(&l, |s, t| { let g = smoothstep(0.5, 0.0, s); let groove = smoothstep(0.10, 0.0, (t.abs() - 0.36).abs()) * 0.04 * smoothstep(1.0, 0.5, s); Px { c: vec3(kb, kb * 0.99, kb * 1.0) * (1.0 - groove) * mix(Vec3::ONE, vec3(0.90, 0.86, 0.90), g) + s * 0.05 - t * 0.02, h: 14.0 + ring as f32 * 2.0 + s * 3.0 - t * t * 2.0, r: 0.7 } }) } }
        let cr = rad * 0.27; let e = cr as i32 + 2; for yy in -e..=e { for xx in -e..=e { let q = vec2(xx as f32, yy as f32 / 0.88); let l = q.length() / cr; if l > 1.0 { continue } let ix = cv.at(c + vec2(xx as f32, yy as f32)); let v = vor(xx as f32 * 0.22, yy as f32 * 0.22, 0, 0, 0.7, 770 + i as u32); let dot = smoothstep(0.55, 0.1, v.f1); let k = (1.0 - l * l).sqrt(); cv.c[ix] = mix(hex(0xC98420), hex(0xFFDC6A), k * 0.45 + dot * 0.4 - q.y / cr * 0.22); cv.h[ix] = 18.0 + k * cr * 0.4 + dot * 1.5; cv.a[ix] = 1.0; cv.r[ix] = 0.8; } } }
    finish(cv, Fin { ns: 0.6, ..Default::default() })
}
