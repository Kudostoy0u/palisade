//! Natural ground layers. All carry their own colour (DESIGN colour script).
use crate::canvas::*;
use pal_core::math::*;
use pal_core::{vec2, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Scatter fanned tufts of tapered blades; colour comes from `col(u, v, rnd)` at the root and brightens to the tip.
fn blades(cv: &mut Canvas, seed: u64, tufts: usize, per: usize, len: (f32, f32), wid: f32, spread: f32, relief: f32, col: impl Fn(f32, f32, &mut Rng) -> (Vec3, Vec3)) {
    let mut r = Rng::new(seed); let g = (tufts as f32).sqrt().ceil() as usize; let mut ord: Vec<usize> = (0..g * g).collect(); for i in (1..ord.len()).rev() { let j = r.below(i + 1); ord.swap(i, j) }
    let n = ord.len().min(tufts);
    for (k, &o) in ord.iter().take(n).enumerate() {
        let c = vec2((o % g) as f32 + r.f(), (o / g) as f32 + r.f()) / g as f32 * NF; let (u, v) = (c.x / NF, c.y / NF);
        let dir = tn(u, v, 2, 2, 71) * 2.6 - PI * 0.5; let z = k as f32 / n as f32 * 1.5; let m = (per as f32 * r.range(0.7, 1.3)) as usize;
        for i in 0..m {
            let f = (i as f32 + 0.5) / m as f32 * 2.0 - 1.0; let a = dir + f * spread + r.range(-0.2, 0.2); let l = r.range(len.0, len.1) * (1.0 - f.abs() * 0.3); let d = vec2(a.cos(), a.sin());
            let p0 = c + r.in_disc() * 9.0; let p1 = p0 + d * l * 0.55; let p2 = p0 + d * l + d.perp() * f * l * 0.3; let (root, tip) = col(u, v, &mut r); let w = wid * r.range(0.75, 1.25);
            cv.ribbon([p0, p1, p2], 5, |t| w * (1.0 - t).powf(0.55) * (0.65 + 0.7 * t.min(0.5)), |t, s| Px { c: mix(root, tip, t * 1.15) * (1.0 + s * 0.07), h: z + relief * (0.25 + 0.75 * (t * PI * 0.8).sin()) * (1.0 - s * s * 0.5), r: 0.82 - 0.12 * t });
        }
    }
}

pub fn grass() -> Baked {
    let (deep, a, b, lite) = (hex(0x3F7322), hex(0x5F9E2C), hex(0x7DB636), hex(0xA2CC48));
    // hue drifts from tuft to tuft: cool blue-green, warm yellow-green, a few straw blades. Bigger patches belong to the shader (they would repeat here)
    let hue = |u: f32, v: f32, c: Vec3, r: &mut Rng| { let t = tn(u, v, 11, 2, 7) * 1.5 + r.range(-0.22, 0.22); let c = if t > 0.0 { mix(c, hex(0xA5BC30), (t * 0.75).min(0.6)) } else { mix(c, hex(0x3C9440), (-t * 0.75).min(0.6)) }; if r.chance(0.035) { mix(c, hex(0xD6BE62), 0.75) } else { c } };
    let mut cv = Canvas::new(deep, 0.9);
    cv.each(|_, _, u, v, p| { p.c = mix(hex(0x4A7A2C), hex(0x639837), 0.5 + tn(u, v, 4, 3, 1)); p.h = tn(u, v, 8, 2, 2) * 1.5; });
    blades(&mut cv, 5, 1500, 6, (42.0, 78.0), 5.2, 0.75, 4.0, |u, v, r| {
        let k = 0.5 + tn(u, v, 5, 2, 3) * 0.55 + r.range(-0.16, 0.16); let base = ramp(&[hex(0x5C9434), a, b, hex(0x95C54E)], k);
        let base = hue(u, v, base, r); (mix(deep, base, 0.45), if r.chance(0.12) { mix(base, lite, 0.75) } else { mix(base, lite, 0.22) })
    });
    blades(&mut cv, 6, 900, 4, (24.0, 46.0), 2.6, 0.9, 3.0, |u, v, r| { let b = ramp(&[a, b, hex(0x95C54E)], 0.5 + tn(u, v, 7, 2, 4) * 0.5 + r.range(-0.2, 0.2)); let b = hue(u, v, b, r); (mix(deep, b, 0.6), mix(b, lite, 0.35)) });
    finish(cv, Fin { edge: 0.05, cav: 0.14, light: 0.05, ao: 0.6, ns: 0.45, scale: 6.0, ..Default::default() })
}

pub fn meadow() -> Baked {
    let mut cv = Canvas::new(hex(0x8F8440), 0.9);
    cv.each(|_, _, u, v, p| { p.c = mix(hex(0x86803A), hex(0xA99A4C), 0.5 + tn(u, v, 4, 3, 21)); p.h = tn(u, v, 8, 2, 22) * 1.5; });
    blades(&mut cv, 15, 1500, 6, (55.0, 105.0), 4.0, 0.6, 3.6, |u, v, r| {
        let k = 0.5 + tn(u, v, 5, 2, 23) * 0.6 + r.range(-0.18, 0.18); let c = warm(ramp(&[hex(0x94A048), hex(0xB4AC54), hex(0xC8B65E), hex(0xDCC574)], k), r.range(-0.04, 0.05));
        (mix(hex(0x85793A), c, 0.45), mix(c, hex(0xEBDB98), if r.chance(0.15) { 0.7 } else { 0.2 }))
    });
    let mut r = Rng::new(77); // seed heads and tiny wild flowers
    for i in 0..170 { let p = vec2(r.f(), r.f()) * NF; let a = tn(p.x / NF, p.y / NF, 2, 2, 71) * 2.6 - PI * 0.5 + r.range(-0.5, 0.5); let d = vec2(a.cos(), a.sin());
        if i % 5 == 0 { let c = if r.chance(0.5) { hex(0xF6EBC4) } else { hex(0xF0B93E) }; for k in 0..5 { let q = p + Vec2::from_angle(k as f32 * TAU / 5.0) * 5.0; cv.ribbon([q, q, q + Vec2::X * 0.1], 1, |_| 3.8, |_, _| Px { c, h: 7.0, r: 0.8 }) } cv.ribbon([p, p, p + Vec2::X * 0.1], 1, |_| 2.6, |_, _| Px { c: hex(0xA96A22), h: 8.0, r: 0.8 }) }
        else { cv.ribbon([p, p + d * 16.0, p + d * 32.0 + d.perp() * 5.0], 4, |t| 3.4 * (t * PI).sin().max(0.1).sqrt(), |t, s| Px { c: mix(hex(0xC79F4C), hex(0xF2DE9A), 0.5 + 0.14 * (t * 34.0).sin() - s * 0.25 + t * 0.15), h: 6.5, r: 0.85 }) } }
    finish(cv, Fin { edge: 0.05, cav: 0.14, light: 0.05, ao: 0.6, ns: 0.45, scale: 6.0, ..Default::default() })
}

/// Rounded pebble: irregular soft polygon dome with painted top light.
fn pebble(cv: &mut Canvas, r: &mut Rng, c: Vec2, rad: f32, z: f32, col: Vec3, shadow: f32) {
    let m = r.range(5.0, 8.0) as usize; let a0 = r.f() * TAU; let sq = r.range(0.68, 1.0); let rot = Vec2::from_angle(r.f() * TAU); let mut pl = [(Vec2::ZERO, 0.0f32); 8]; let sm = 4.0 + rad * 0.12;
    for (i, p) in pl.iter_mut().enumerate().take(m) { *p = (Vec2::from_angle(a0 + (i as f32 + r.range(-0.25, 0.25)) * TAU / m as f32), rad * r.range(0.8, 1.0)) }
    let tilt = r.in_disc() * 0.25; let ph = r.range(0.0, 50.0);
    cv.stamp(c, rad * 1.35 + 2.0, |q, p| {
        let l = q.rotate(rot) * vec2(1.0, 1.0 / sq); let mut d = -9.0f32; for e in &pl[..m] { let v = l.dot(e.0) - e.1; let h = (sm - (d - v).abs()).max(0.0); d = d.max(v) + h * h * 0.25 / sm; }
        if d > 0.5 { if d < rad * 0.3 { p.c *= 1.0 - shadow * (1.0 - d / (rad * 0.3)).powi(2) } return }
        let t = (-d / (rad * 0.55)).clamp(0.0, 1.0); let g = gn(q.x * 0.16 + ph, q.y * 0.30, 0, 0, 48); let h = z + rad * 0.32 * (1.0 - (1.0 - t).powi(2)) + q.dot(tilt) * 0.5 + g * 0.35; let cov = aa(-d);
        let lit = 1.0 - 0.10 * (q.y * 0.8 + q.x * 0.4) / rad - tilt.y * 0.3 + g * 0.05; p.c = mix(p.c, col * lit * (0.9 + 0.12 * t), cov); p.h = lerp(p.h, h, cov); p.r = lerp(p.r, 0.78, cov);
    });
}
/// Pebbles on a jittered grid: even cover, no lone landmark stone.
fn scatter(cv: &mut Canvas, r: &mut Rng, n: usize, size: (f32, f32), pal: &[Vec3], shadow: f32) {
    let g = (n as f32).sqrt().ceil() as usize; let mut ord: Vec<usize> = (0..g * g).collect(); for i in (1..ord.len()).rev() { let j = r.below(i + 1); ord.swap(i, j) }
    for o in ord.into_iter().take(n) { let c = vec2((o % g) as f32 + r.f(), (o / g) as f32 + r.f()) / g as f32 * NF; let s = r.range(size.0, size.1); let col = warm(ramp(pal, r.f()), r.range(-0.05, 0.03)); let z = cv.h[cv.at(c)]; pebble(cv, r, c, s, z, col, shadow) }
}

pub fn dirt() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0xC6A676), 0.93);
    cv.each(|x, y, u, v, p| { // trodden earth: soft hummocks, crumbs in the hollows, fine drying cracks everywhere rather than one big one
        let w = tn(u, v, 5, 3, 31); let k = 0.52 + w * 0.36 + tn(u, v, 11, 2, 42) * 0.22 + sf.broad(x, y) * 0.10 + sf.dab(x, y) * 0.07; let mut c = warm(ramp(&[hex(0x9C7A50), hex(0xB99768), hex(0xCCAC7C), hex(0xDDC297)], k), tn(u, v, 7, 2, 33) * 0.05);
        let q = vor(u * 11.0 + tn(u, v, 12, 2, 35) * 0.35, v * 11.0 + tn(u, v, 12, 2, 36) * 0.35, 11, 11, 0.9, 34); let dry = smoothstep(-0.15, 0.35, tn(u, v, 6, 2, 37)); let cr = (1.0 - smoothstep(0.004, 0.035, q.edge)) * dry;
        let b = vor(u * 58.0 + tn(u, v, 70, 2, 44) * 0.55, v * 58.0 + tn(u, v, 70, 2, 45) * 0.55, 58, 58, 1.0, 43); let crumb = smoothstep(0.02, 0.22, b.edge) * smoothstep(0.50, 0.95, idf(b.id, 1)) * smoothstep(0.20, -0.20, w);
        p.h = w * 8.0 + tn(u, v, 14, 3, 38) * 4.5 + sf.fine(x, y) * 0.6 + sf.dab(x, y) * 0.5 - cr * 2.6 + crumb * 1.9; c = c * (1.0 - cr * 0.17) * (1.0 + (idf(q.id, 1) - 0.5) * 0.05 * dry) * (1.0 + crumb * (idf(b.id, 2) - 0.35) * 0.18); p.c = c; p.r = 0.93 - crumb * 0.04;
    });
    cv.brush(&Brush { count: 3400, len: 62.0, wid: 19.0, op: 0.5, val: 0.05, hue: 0.025, relief: 0.7, seed: 32 }, |u, v| tn(u, v, 3, 2, 39) * 3.0);
    let mut r = Rng::new(40); let pal = [hex(0x9A8871), hex(0xB6A48C), hex(0xCBB99E)]; scatter(&mut cv, &mut r, 520, (2.6, 5.5), &pal, 0.25); scatter(&mut cv, &mut r, 110, (6.0, 11.5), &pal, 0.28);
    finish(cv, Fin { edge: 0.07, cav: 0.17, light: 0.09, ns: 0.8, scale: 5.0, ..Default::default() })
}

pub fn sand() -> Baked {
    let mut cv = Canvas::new(hex(0xE3C98F), 0.92); let sf = Strokes::get();
    cv.each(|x, y, u, v, p| {
        // wind ripples: warped sine with asymmetric crests, fading in and out over patches
        let w = tn(u, v, 2, 2, 51) * 0.10 + tn(u, v, 5, 2, 52) * 0.03; let ph = (v * 13.0 + u * 2.0 + w * 13.0).fract(); let crest = if ph < 0.68 { smoothstep(0.0, 0.68, ph) } else { 1.0 - smoothstep(0.68, 1.0, ph) };
        let m = smoothstep(-0.42, 0.25, tn(u, v, 3, 2, 53)); let big = tn(u, v, 2, 3, 54);
        p.h = crest * 6.5 * m + big * 12.0 + tn(u, v, 24, 2, 55) * 0.8; let k = 0.52 + big * 0.35 + (crest - 0.5) * 0.24 * m + sf.fine(x, y) * 0.05 + sf.dab(x, y) * 0.03 + sf.broad(x + 300, y) * 0.05;
        p.c = warm(ramp(&[hex(0xC6A268), hex(0xDBBE82), hex(0xE8CF97), hex(0xF5E3B6)], k), big * 0.04 + sf.fine(x + 77, y + 5) * 0.012); let g = hf(x as i32, y as i32, 56); if g > 0.992 { p.c *= if g > 0.997 { 1.07 } else { 0.88 } } p.r = 0.93 - crest * 0.05;
    });
    let mut r = Rng::new(57); for _ in 0..46 { let c = vec2(r.f(), r.f()) * NF; let z = cv.h[cv.at(c)]; let col = *r.pick(&[hex(0xF7EFDE), hex(0xC7AE8C), hex(0xEBCFB4), hex(0xAF9A80)]); let s = r.range(2.5, 6.5); pebble(&mut cv, &mut r, c, s, z, col, 0.22) }
    finish(cv, Fin { edge: 0.05, cav: 0.12, light: 0.12, ns: 0.75, scale: 6.0, er: 5, ..Default::default() })
}

pub fn rock() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x8E8791), 0.86); let ld = vec2(-0.40, -0.92);
    // fracture planes > chisel facets > chips > flakes, each lit as a flat plane so the picture reads as cut stone
    let warp = |u: f32, v: f32| (u + tn(u, v, 6, 3, 61) * 0.012, v + tn(u, v, 6, 3, 62) * 0.012);
    let planes = |a: f32, b: f32| { let f1 = facets(a * 5.0, b * 4.0, 5, 4, 2.0, 0.60, 0.12, 64); let f2 = facets(a * 12.0 + f1.1.x * 0.4, b * 8.0 + f1.1.y * 0.4, 12, 8, 2.0, 0.62, 0.12, 65); (f1, f2) };
    cv.each(|x, y, u, v, p| {
        let (a, b) = warp(u, v); let ((h1, g1, i1), (h2, g2, i2)) = planes(a, b); let (h3, g3, i3) = facets(a * 26.0, b * 19.0, 26, 19, 1.7, 0.6, 0.1, 66); let (h4, g4, _) = facets(a * 58.0, b * 45.0, 58, 45, 1.5, 0.6, 0.1, 63); let chips = smoothstep(-0.25, 0.30, tn(u, v, 7, 2, 67));
        let c = vor(a * 9.0 + tn(u, v, 8, 2, 73) * 0.2, b * 6.0, 9, 6, 1.0, 68); let open = smoothstep(0.12, 0.40, tn(u, v, 7, 2, 69)); let cr = (1.0 - smoothstep(0.003, 0.020, c.edge)) * open; let grit = tn(u, v, 90, 2, 70);
        p.h = h1 * 58.0 + h2 * 32.0 + h3 * 11.0 * chips + h4 * 1.7 * chips + grit * 0.6 + sf.dab(x, y) * 0.3 - cr * 1.6;
        let lit = g1.dot(ld) * 0.15 + g2.dot(ld) * 0.15 + (g3.dot(ld) * 0.095 + g4.dot(ld) * 0.028) * chips; let k = 0.50 + lit * 1.25 + (idf(i1, 5) - 0.5) * 0.03 + (idf(i2, 7) - 0.5) * 0.045 + (idf(i3, 7) - 0.5) * 0.05 * chips + sf.broad(x, y) * 0.04 + sf.fine(x, y) * 0.045 + sf.dab(x, y) * 0.035 + grit * 0.03;
        let col = ramp(&[hex(0x5E5867), hex(0x7B7480), hex(0x948C94), hex(0xAFA6A6), hex(0xC3BAB3), hex(0xD0C6BC)], k); p.c = warm(col, lit * 0.10 + (idf(i2, 6) - 0.5) * 0.045 + 0.012) * (1.0 - cr * 0.14); p.r = 0.88 - 0.08 * k;
    });
    let ang: Vec<f32> = (0..128 * 128).map(|i| { let (a, b) = warp((i % 128) as f32 / 128.0, (i / 128) as f32 / 128.0); let (f1, f2) = planes(a, b); let g = f1.1 * 0.6 + f2.1; g.y.atan2(g.x) + PI * 0.5 }).collect();
    cv.brush(&Brush { count: 4200, len: 48.0, wid: 14.0, op: 0.42, val: 0.045, hue: 0.02, relief: 1.0, seed: 74 }, |u, v| ang[((v * 128.0) as usize & 127) * 128 + ((u * 128.0) as usize & 127)]);
    finish(cv, Fin { edge: 0.05, cav: 0.07, light: 0.05, ns: 0.7, scale: 5.0, er: 5, soft: true, ..Default::default() })
}

/// Wind-packed snow: long soft ripples a few centimetres high that come and go, calm snow between them, now and then a crusted patch that shines. 5 m tile.
pub fn snow() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0xEEF4FA), 0.76);
    cv.each(|x, y, u, v, p| {
        let b = tn(u + tn(u, v, 2, 2, 81) * 0.08, v, 2, 4, 82); let calm = smoothstep(-0.12, 0.20, tn(u, v, 4, 3, 83) + b * 0.25);
        // crests run along U, bend, fork and die out: long gentle windward side, short steep lee side
        let ph = (v * 13.0 + tn(u, v, 3, 2, 86) * 2.1 + tn(u, v, 8, 2, 87) * 0.42).rem_euclid(1.0); let rip = if ph < 0.70 { smoothstep(0.0, 0.70, ph) } else { 1.0 - smoothstep(0.70, 1.0, ph) }; let amp = calm * (0.60 + 0.55 * tn(u, v, 7, 2, 88)).max(0.0); let lee = smoothstep(0.70, 0.86, ph) * smoothstep(1.0, 0.86, ph) * amp;
        let cn = tn(u + tn(u, v, 5, 2, 90) * 0.10, v + tn(u, v, 5, 2, 91) * 0.10, 4, 3, 89) + tn(u, v, 17, 3, 92) * 0.10; let crust = smoothstep(0.16, 0.40, cn) * (1.0 - calm * 0.7);
        // close to: soft lumps where the wind has dropped loose snow, and fine grain in between
        let crumb = smoothstep(0.02, 0.40, tn(u, v, 40, 3, 93)) * smoothstep(-0.10, 0.25, tn(u, v, 5, 2, 96)); let grain = tn(u, v, 150, 2, 97); let pit = smoothstep(0.16, 0.42, tn(u, v, 46, 2, 98)) * (1.0 - crust);
        p.h = b * 12.0 + rip * amp * 7.5 + tn(u, v, 34, 3, 84) * 0.9 * (1.0 - crust * 0.8) + crust * 0.6 + crumb * 2.0 + grain * 0.45 * (1.0 - crust * 0.6) - pit * 0.5; let k = 0.66 + b * 0.22 + (rip - 0.45) * amp * 0.24 + sf.broad(x, y) * 0.05 + sf.fine(x, y) * 0.02 + crumb * 0.08 + grain * 0.08 - pit * 0.12;
        p.c = mix(ramp(&[hex(0xC9D9ED), hex(0xDCE8F5), hex(0xEBF2F9), hex(0xF8FAFB), hex(0xFDFBF6)], k), hex(0xC4D4EC), lee * 0.42); p.c = mix(p.c, hex(0xE2EDF5), crust * 0.35); p.r = 0.78 - 0.06 * k - crust * 0.40;
    });
    finish(cv, Fin { edge: 0.04, cav: 0.08, light: 0.07, ns: 0.9, scale: 8.0, er: 6, ..Default::default() })
}

/// Road and roof gravel: crushed stone of 1-3 cm packed flat, close in tone, fines filling patches, a few larger pieces. 2.5 m tile.
pub fn gravel() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x8A7F75), 0.92); let pal = [hex(0x857B74), hex(0x938A80), hex(0xA0968A), hex(0x8E8B90), hex(0xA89E90), hex(0x978675)];
    cv.each(|x, y, u, v, p| {
        let w = tn(u, v, 5, 3, 91); let fines = smoothstep(-0.02, 0.38, w + tn(u, v, 18, 2, 92) * 0.35); let dust = mix(hex(0x7C7067), hex(0x988B7E), 0.5 + tn(u, v, 34, 3, 93) * 0.7 + sf.dab(x, y) * 0.10); let (mut c, mut h, mut r) = (dust, tn(u, v, 60, 2, 94) * 1.0, 0.94);
        // two sizes of crushed stone: the cell is the stone, its own tilt gives each one a lit side
        for (f, s, chance, high, a) in [(104i32, 95u32, 0.94f32, 2.6f32, 0.075f32), (54, 96, 0.26, 4.6, 0.085)] {
            let k = f as f32; let q = vor(u * k + tn(u, v, f, 1, s + 10) * 0.30, v * k + tn(u, v, f, 1, s + 20) * 0.30, f, f, 0.92, s); let i = |n: u32| idf(q.id, n); if i(1) > chance { continue }
            let sink = fines * (0.55 + i(2) * 0.6) * if f > 60 { 1.0 } else { 0.35 }; let body = smoothstep(a * 0.7, a * 0.7 + 0.03, q.edge - i(3) * 0.06); let dome = smoothstep(a * 0.6, 0.36, q.edge); let tilt = q.d.dot(vec2(i(4) - 0.5, i(5) - 0.5)) * 2.4;
            let m = body * smoothstep(0.75, 0.25, sink); let col = warm(ramp(&pal, i(6)) * (0.94 + i(7) * 0.13 + tilt * 0.05), (i(8) - 0.5) * 0.05); c = mix(c * (1.0 - 0.20 * smoothstep(0.0, a, q.edge) * (1.0 - body)), col, m); h = lerp(h, high * (0.45 + 0.55 * dome) + tilt * 1.1 - sink * 1.2, m); r = lerp(r, 0.86, m); }
        p.c = c * (1.0 + w * 0.06); p.h = h + w * 1.6; p.r = r;
    });
    let mut r = Rng::new(97); for _ in 0..70 { let c = vec2(r.f(), r.f()) * NF; let s = r.range(7.0, 12.0); let col = warm(*r.pick(&pal) * r.range(0.98, 1.10), r.range(-0.03, 0.03)); pebble(&mut cv, &mut r, c, s, 2.5, col, 0.22) }
    finish(cv, Fin { edge: 0.05, cav: 0.13, light: 0.06, ns: 0.7, scale: 4.0, ..Default::default() })
}

pub fn asphalt() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x55565E), 0.88);
    cv.each(|x, y, u, v, p| { // rolled aggregate in two sizes, wheel-polished tops, faint even crazing; big cracks and patches belong to decals
        let w = tn(u, v, 4, 3, 101); let s = vor(u * 256.0 + tn(u, v, 300, 1, 111) * 0.4, v * 256.0 + tn(u, v, 300, 1, 112) * 0.4, 256, 256, 0.9, 102); let st = smoothstep(0.52, 0.30, s.f1) * smoothstep(0.30, 0.85, idf(s.id, 1)); let s2 = vor(u * 150.0, v * 150.0, 150, 150, 1.0, 108); let big = smoothstep(0.36, 0.22, s2.f1 + tn(u, v, 220, 1, 109) * 0.16) * smoothstep(0.74, 0.84, idf(s2.id, 1));
        let k = 0.5 + w * 0.30 + sf.broad(x, y) * 0.10 + sf.fine(x, y) * 0.08 + sf.dab(x, y) * 0.07; let mut c = warm(ramp(&[hex(0x44454E), hex(0x51525A), hex(0x5E5F67), hex(0x6B6A70)], k), w * 0.03); c = mix(c, warm(hex(0x86858C), idf(s.id, 2) * 0.08 - 0.03), st * 0.20); c = mix(c, warm(hex(0x7E7C81), idf(s2.id, 2) * 0.10 - 0.04) * (0.88 + 0.2 * idf(s2.id, 3)), big * 0.30);
        let q = vor(u * 9.0 + tn(u, v, 14, 2, 104) * 0.22, v * 9.0 + tn(u, v, 14, 2, 105) * 0.22, 9, 9, 0.95, 106); let cr = (1.0 - smoothstep(0.003, 0.011, q.edge)) * smoothstep(0.10, 0.30, tn(u, v, 8, 2, 107)) * 0.5;
        p.c = c * (1.0 - cr * 0.22); p.h = st * 1.0 + big * 1.2 + w * 2.0 + tn(u, v, 20, 2, 103) * 1.0 - cr * 2.2; p.r = 0.90 - st * 0.12 - big * 0.14;
    });
    finish(cv, Fin { edge: 0.05, cav: 0.14, light: 0.04, ns: 0.7, scale: 4.0, ..Default::default() })
}

pub fn farmland() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x7A5234), 0.95);
    cv.each(|x, y, u, v, p| { // four furrows across U, 1 m apart like the crop rows, clods broken along V
        let s = (u + tn(u, v, 3, 3, 111) * 0.013) * 4.0; let f = (s.fract() - 0.5) * 2.0; let ridge = (1.0 - f.abs().powf(1.7)).max(0.0); let c = vor(u * 24.0 + tn(u, v, 12, 2, 112) * 0.5, v * 20.0, 24, 20, 0.95, 113); let cl = smoothstep(0.0, 0.32, c.edge) * (0.4 + 0.6 * idf(c.id, 1));
        p.h = ridge * 30.0 + cl * 7.0 * (0.35 + ridge * 0.65) + tn(u, v, 30, 2, 114) * 2.0; let k = 0.16 + ridge * 0.55 + cl * 0.16 + sf.vert(x, y) * 0.07 + tn(u, v, 3, 2, 115) * 0.2;
        p.c = warm(ramp(&[hex(0x4F3422), hex(0x6E482D), hex(0x8C5F3B), hex(0xA97A4E)], k), (idf(c.id, 2) - 0.5) * 0.07);
    });
    cv.brush(&Brush { count: 2600, len: 60.0, wid: 22.0, op: 0.45, val: 0.07, hue: 0.03, relief: 1.5, seed: 116 }, |u, v| PI * 0.5 + tn(u, v, 4, 2, 117));
    let mut r = Rng::new(118); // straw flecks
    for _ in 0..260 { let p = vec2(r.f(), r.f()) * NF; let d = Vec2::from_angle(r.f() * TAU) * r.range(8.0, 22.0); let z = cv.h[cv.at(p)] + 1.5; let c = mix(hex(0xB8935A), hex(0xD9BC80), r.f()); cv.ribbon([p - d, p + d.perp() * 0.15, p + d], 3, |_| 1.7, |_, s| Px { c: c * (1.0 + s * 0.08), h: z, r: 0.85 }) }
    finish(cv, Fin { edge: 0.06, cav: 0.16, light: 0.08, ns: 0.6, scale: 9.0, ..Default::default() })
}

pub fn hay() -> Baked {
    let mut cv = Canvas::new(hex(0xA67C32), 0.92); cv.each(|_, _, u, v, p| { p.c = mix(hex(0x8E6727), hex(0xB58A3C), 0.5 + tn(u, v, 4, 3, 121)); p.h = tn(u, v, 6, 2, 122) * 5.0; });
    let mut r = Rng::new(123); let n = 5200;
    for i in 0..n {
        let z = i as f32 / n as f32; let p = vec2(r.f(), r.f()) * NF; let a = tn(p.x / NF, p.y / NF, 3, 2, 124) * 0.9 + r.range(-0.42, 0.42) + if r.chance(0.1) { 1.1 } else { 0.0 }; let d = Vec2::from_angle(a); let l = r.range(45.0, 130.0); let w = r.range(2.0, 4.6);
        let k = 0.18 + 0.55 * z + tn(p.x / NF, p.y / NF, 5, 2, 125) * 0.25 + r.range(-0.2, 0.2); let c = warm(ramp(&[hex(0xA07630), hex(0xC89B43), hex(0xDDB658), hex(0xF0D383)], k), r.range(-0.03, 0.04));
        cv.ribbon([p - d * l * 0.5, p + d.perp() * l * r.range(-0.1, 0.1), p + d * l * 0.5], 4, |t| w * (1.0 - (t * 2.0 - 1.0).powi(6) * 0.6), |t, s| Px { c: c * (1.0 - s * 0.10 + if s.abs() < 0.25 { 0.03 } else { 0.0 }) * (0.94 + 0.09 * t), h: z * 9.0 + (1.0 - s * s) * 2.2, r: 0.8 });
    }
    finish(cv, Fin { edge: 0.07, cav: 0.17, light: 0.06, ns: 0.5, scale: 6.0, ..Default::default() })
}
