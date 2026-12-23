//! Cloth, skin, plastics and other quiet surfaces.
use crate::canvas::*;
use pal_core::math::*;
use pal_core::vec3;

/// Plain painted surface. Faint long brush grain along V (kit boards lay V along their length); no joints, because trim runs across many tiles.
pub fn flat() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.85), 0.8);
    cv.each(|x, y, u, v, p| { let n = tn(u, v, 2, 3, 901); let hair = gn(u * 150.0, v * 4.0, 150, 4, 902) + gn(u * 64.0, v * 3.0, 64, 3, 903) * 0.7; let g = sf.vert(x, y) * 0.018 + hair * 0.015;
        p.c = warm(grey(0.85 + n * 0.020 + sf.broad(x, y) * 0.010 + g), n * 0.01 + sf.broad(x + 200, y) * 0.005); p.h = sf.broad(x, y) * 0.2 + sf.vert(x, y) * 0.32 + hair * 0.24; p.r = 0.76 + sf.vert(x, y) * 0.04 - hair * 0.05; });
    finish(cv, Fin { edge: 0.02, cav: 0.03, light: 0.05, scale: 2.0, ..Default::default() })
}
pub fn fabric() -> Baked { // 2x2 twill, oversized threads so it still reads at arm's length
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.92); let n = 96i32;
    cv.each(|x, y, u, v, p| { let (fx, fy) = (u * n as f32, v * n as f32); let (ix, iy) = (fx as i32, fy as i32); let warp = (ix + iy).rem_euclid(4) < 2; let (a, b) = (fx.fract() - 0.5, fy.fract() - 0.5); let (ac, id) = if warp { (a, ix) } else { (b, iy + 500) }; let th = 1.0 - (ac * 2.0).powi(2); let al = if warp { ((iy + ix).rem_euclid(2) as f32 + b + 0.5) * 0.5 } else { ((ix + iy).rem_euclid(2) as f32 + a + 0.5) * 0.5 }; let arch = (al * 3.14159).sin().abs();
        let fold = tn(u, v, 2, 3, 911); let slub = hf(id, warp as i32, 912) - 0.5; let k = 0.79 + (th - 0.6) * 0.085 + (arch - 0.6) * 0.055 + slub * 0.045 + fold * 0.05 + sf.broad(x, y) * 0.018 + if warp { 0.014 } else { -0.014 }; p.c = warm(grey(k), slub * 0.02 + fold * 0.018); p.h = th * 1.7 + arch * 1.5 + fold * 4.0; });
    finish(cv, Fin { edge: 0.03, cav: 0.08, light: 0.04, ns: 0.7, scale: 3.0, er: 2, ..Default::default() })
}
pub fn knit() -> Baked { // stockinette: columns of V stitches
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.95); let (nx, ny) = (20i32, 28i32);
    cv.each(|x, y, u, v, p| { let fx = u * nx as f32 + tn(u, v, 4, 2, 921) * 0.05; let ix = (fx.floor() as i32).rem_euclid(nx); let a = fx.rem_euclid(1.0) - 0.5; let s = a.abs() * 2.0; let fy = v * ny as f32 + s * 0.95 + tn(u, v, 5, 2, 922) * 0.08; let iy = (fy.floor() as i32).rem_euclid(ny); let b = fy.rem_euclid(1.0) - 0.5; // each leg is a slanted capsule
        let across = ((s - 0.5) * 2.0).abs(); let body = (1.0 - (b * 2.0).powi(2) * 0.95).max(0.0).sqrt() * (1.0 - across.powi(3)).max(0.0).sqrt(); let ply = ((b * 1.0 + s * 0.9) * 18.0).sin() * 0.5 + 0.5; let id = hf(ix, iy, 923) - 0.5; let fz = fb(u * 60.0, v * 60.0, 60, 60, 2, 924);
        let k = 0.55 + body * 0.31 + (ply - 0.5) * 0.045 * body + id * 0.035 + fz * 0.03 + tn(u, v, 2, 2, 925) * 0.04 + sf.broad(x, y) * 0.012 - b * 0.06; p.c = warm(grey(k), (body - 0.6) * 0.03 + id * 0.02); p.h = body * 11.0 + ply * 1.0 + fz * 0.7; });
    finish(cv, Fin { edge: 0.04, cav: 0.10, light: 0.04, ns: 0.6, scale: 7.0, ..Default::default() })
}
pub fn leather() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.5);
    cv.each(|x, y, u, v, p| { let (wx, wy) = (tn(u, v, 6, 2, 931) * 0.5, tn(u, v, 6, 2, 932) * 0.5); let c = vor(u * 78.0 + wx, v * 78.0 + wy, 78, 78, 0.95, 933); let g = smoothstep(-0.10, 0.30, c.edge) * 0.4 + (1.0 - c.f1 * c.f1 * 2.2).max(0.0) * 0.6; let big = vor(u * 5.0 + wx, v * 5.0 + wy, 5, 5, 1.0, 934); let cre = smoothstep(0.045, 0.0, big.edge) * smoothstep(-0.1, 0.25, tn(u, v, 3, 2, 935)); let n = tn(u, v, 2, 3, 936);
        let k = 0.80 + (g - 0.7) * 0.05 + (idf(c.id, 1) - 0.5) * 0.02 + n * 0.045 - cre * 0.022 + sf.broad(x, y) * 0.025; p.c = warm(grey(k), n * 0.015 + (idf(c.id, 2) - 0.5) * 0.02 + 0.01); p.h = g * 1.5 - cre * 1.0 + n * 3.0; p.r = 0.50 - g * 0.05 + n * 0.08 + cre * 0.15; });
    finish(cv, Fin { edge: 0.03, cav: 0.05, light: 0.05, ns: 0.7, scale: 3.0, er: 2, soft: true, ..Default::default() })
}
pub fn skin() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.86), 0.55);
    cv.each(|x, y, u, v, p| { let n = tn(u, v, 3, 3, 941); let m = tn(u, v, 7, 2, 942); p.c = vec3(0.875, 0.858, 0.85) * (1.0 + n * 0.022 + sf.broad(x, y) * 0.012) + vec3(0.016, -0.006, -0.010) * m; p.h = n * 1.2 + tn(u, v, 70, 2, 943) * 0.25; p.r = 0.54 + n * 0.05; });
    finish(cv, Fin { edge: 0.01, cav: 0.02, light: 0.03, scale: 2.0, ..Default::default() })
}
pub fn hair() -> Baked { // painted locks along V, not individual wires
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.5);
    cv.each(|x, y, u, v, p| { let w = tn(u, v, 2, 2, 951) * 0.045 + (v * 6.2831853).sin() * 0.008; let a = u + w; let f = a * 9.0 + fb(a * 9.0, v, 9, 1, 2, 957) * 0.35; let i = (f.floor() as i32).rem_euclid(9); let q = f.fract().min(1.0); let q = if q < 0.0 { q + 1.0 } else { q }; let lock = (1.0 - (q * 2.0 - 1.0).powi(2)).max(0.0).powf(0.55); let st = fb(a * 64.0, v * 2.0, 64, 2, 2, 952); let fine = fb(a * 160.0, v * 3.0, 160, 3, 1, 953);
        let k = 0.60 + lock * 0.21 + st * 0.13 + fine * 0.04 + (hf(i, 0, 954) - 0.5) * 0.09 + sf.vert(x, y) * 0.03 + tn(u, v, 2, 2, 955) * 0.05; p.c = warm(grey(k), (hf(i, 1, 956) - 0.5) * 0.04 + st * 0.02); p.h = lock * 13.0 + st * 3.0 + fine * 0.7; p.r = 0.50 - st * 0.08 - lock * 0.05; });
    finish(cv, Fin { edge: 0.05, cav: 0.08, light: 0.02, ns: 0.6, scale: 8.0, ..Default::default() })
}
pub fn plastic() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.86), 0.38);
    cv.each(|x, y, u, v, p| { let n = tn(u, v, 2, 3, 961); p.c = warm(grey(0.86 + n * 0.02 + sf.broad(x, y) * 0.010), n * 0.008); p.h = n * 1.0 + tn(u, v, 60, 1, 962) * 0.18; p.r = 0.36 + n * 0.06 + sf.broad(x, y) * 0.035; });
    crate::metal::scratches(&mut cv, 963, 36, (18.0, 80.0), None, -0.05); finish(cv, Fin { edge: 0.02, cav: 0.03, light: 0.04, scale: 2.0, ..Default::default() })
}
pub fn rubber() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.8), 0.88);
    cv.each(|x, y, u, v, p| { let n = tn(u, v, 3, 3, 971); let s = fb(u * 90.0, v * 90.0, 90, 90, 2, 972); let rib = smoothstep(0.42, 0.47, ((v * 16.0).fract() - 0.5).abs()); let k = 0.80 + n * 0.055 + s * 0.03 + sf.broad(x, y) * 0.028 + sf.fine(x, y) * 0.015 - rib * 0.06; p.c = warm(grey(k), n * 0.02); p.h = n * 1.5 + s * 0.8 - rib * 2.6; p.r = 0.88 + n * 0.05; });
    finish(cv, Fin { edge: 0.05, cav: 0.08, light: 0.04, scale: 3.0, er: 2, ..Default::default() })
}
pub fn glass() -> Baked { // clean pane with a couple of soft painted glints and faint grime
    let mut cv = Canvas::new(grey(0.9), 0.08); let sf = Strokes::get();
    cv.each(|x, y, u, v, p| { let d = u + v; let gl = |c: f32, w: f32| { let q = ((d - c + 0.5).rem_euclid(1.0) - 0.5).abs(); smoothstep(w, w * 0.72, q) }; let g = gl(0.30, 0.085) * 0.6 + gl(0.46, 0.028) * 0.5; let n = tn(u, v, 2, 3, 981); p.c = vec3(0.835, 0.875, 0.885) + g * vec3(0.10, 0.085, 0.08) + n * 0.02 + sf.broad(x, y) * 0.007; p.h = n * 1.5; p.r = 0.07 + n.max(0.0) * 0.08 + g * 0.02; });
    finish(cv, Fin { edge: 0.0, cav: 0.0, light: 0.0, ns: 0.6, scale: 4.0, ..Default::default() })
}
pub fn emissive() -> Baked {
    let mut cv = Canvas::new(grey(0.96), 0.5); cv.each(|_, _, u, v, p| { p.c = grey(0.955 + tn(u, v, 3, 2, 991) * 0.025); p.h = 0.0; });
    finish(cv, Fin { edge: 0.0, cav: 0.0, light: 0.0, ..Default::default() })
}
