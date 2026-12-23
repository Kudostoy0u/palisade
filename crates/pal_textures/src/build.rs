//! Player-structure hero tiles, 5 m per repeat (204.8 units per metre). u 0..1 spans one piece; v 0 = top of a wall, 0.8 = its foot, and the last
//! 0.2 completes the 5 m floor tile. Designs follow ART_BIBLE section 7: paling wall, kiln blocks, hull plate. Faces are also seen from behind with u
//! mirrored, so nothing here may read wrong in a mirror (numerals use only 0, 1 and 8).
use crate::canvas::*;
use crate::masonry::{dome, Bond};
use crate::metal::rivet;
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};

/// Signed offset to the nearest repeat of `c`, in units.
fn off(a: f32, c: f32) -> f32 { ((a - c + 0.5).rem_euclid(1.0) - 0.5) * NF }
/// Distance to segment ab.
fn seg(p: Vec2, a: Vec2, b: Vec2) -> f32 { let ab = b - a; (p - a - ab * ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)).length() }
/// Inside distance of a box with its upper right corner clipped at 45 degrees by `cut` units (y grows downward).
fn clipped(q: Vec2, half: Vec2, cut: f32) -> f32 { let e = half - q.abs(); e.x.min(e.y).min((half.x - cut + half.y - q.x + q.y) * std::f32::consts::FRAC_1_SQRT_2) }

/// Timber member shading: `a` across (units from the centre line), `half` half-width, `l` along 0..1. Returns its coverage.
fn beam(p: &mut Px, a: f32, half: f32, l: f32, key: i32, pal: &[Vec3], z: f32, sv: f32, d: f32) -> f32 {
    let m = aa(d); if m <= 0.0 { let s = smoothstep(-15.0, 0.0, d); p.c = p.c * (Vec3::ONE - vec3(0.42, 0.42, 0.34) * s * s); return 0.0 }
    let (t, line, kn) = crate::wood::grain(a, l, half, key, 1040, 0.35); let base = ramp(pal, hf(key, 3, 1041)); let c = base * (1.0 + t * 0.10 + sv * 0.05) * (Vec3::ONE - vec3(0.20, 0.26, 0.32) * line * 0.9); let c = mix(c, base * vec3(0.62, 0.50, 0.40), kn * 0.8); p.c = mix(p.c, c, m); p.h = lerp(p.h, z + 5.0 * dome(d, 6.0) + t * 0.6 - line * 1.0, m); p.r = lerp(p.r, 0.72, m); m
}
fn nail(p: &mut Px, q: Vec2) { let l = q.length(); if l > 14.0 { return } p.c *= 1.0 - 0.22 * smoothstep(13.0, 6.0, (q - vec2(0.0, 1.5)).length()); let m = aa(5.6 - l); let hi = smoothstep(4.0, 0.8, (q + vec2(1.6, 2.0)).length()); p.c = mix(p.c, mix(hex(0x6F6E78), hex(0xC9CBD0), hi), m); p.h += m * 2.2; p.r = lerp(p.r, 0.42, m) }

/// Paling wall: salvaged boards in five widths with clipped tops, two unbroken rails, hemp lashings. The coral rail ends belong to the mesh: only it knows where a wall ends.
pub fn wood() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0xB98450), 0.75);
    const W: [f32; 10] = [0.50, 0.36, 0.64, 0.44, 0.56, 0.36, 0.64, 0.50, 0.56, 0.44]; // metres, sums to 5
    let mut edge = [0.0f32; 11]; for i in 0..10 { edge[i + 1] = edge[i] + W[i] / 5.0 }
    let pal = [hex(0xBC8951), hex(0xC4935B), hex(0xCB9C64), hex(0xBF8D56), hex(0xC69E6C), hex(0xD0A670)]; let fr = [hex(0x9A6E47), hex(0xA97B50), hex(0xA1744B)]; let rope = hex(0xCBAA78);
    // (rail centre v, lashings at these board gaps)
    let rails: [(f32, [usize; 2]); 2] = [(0.150, [3, 8]), (0.630, [2, 6])];
    cv.each(|x, y, u, v, p| {
        let i = (0..10).rfind(|&i| u >= edge[i]).unwrap_or(0); let half = W[i] / 5.0 * NF * 0.5; let r = |k: i32| hf(i as i32, k, 1002); let sv = sf.vert(x + (r(1) * 900.0) as usize, y); let side = |a: f32| i as f32 * 2.0 + if a > 0.0 { 1.5 } else { 0.5 };
        let a = (u - (edge[i] + edge[i + 1]) * 0.5) * NF; let e = gn(v * 3.0, side(a), 3, 0, 1007) * 2.6 + gn(v * 13.0, side(a), 13, 0, 1001) * 1.5; let yt = v * NF; let clip = (half - a) * 0.707 + (yt - half * 0.62) * 0.707; let d = (half - 3.0 - a.abs() + e).min(clip); let m = aa(d);
        let (t, line, kn) = crate::wood::grain(a, v + r(9), half, i as i32, 1003, 0.42); let base = warm(ramp(&pal, r(3) * 0.999) * (0.96 + 0.08 * r(4)), (r(5) - 0.5) * 0.06); let fib = fb(u * 260.0, v * 9.0, 260, 9, 2, 1008);
        let c = base * (1.0 + t * 0.105 + sv * 0.06 + fib * 0.035 + tn(u, v, 4, 2, 1004) * 0.05) * (Vec3::ONE - vec3(0.20, 0.26, 0.32) * line); let c = mix(c, base * vec3(0.60, 0.48, 0.38), kn * 0.8);
        // grey, bleached timber at the weathered foot of some boards
        let c = mix(c, vec3(0.70, 0.64, 0.57) * (1.0 + t * 0.08), smoothstep(0.50, 0.80, v) * smoothstep(0.86, 0.80, v) * r(7) * 0.35);
        p.c = mix(hex(0x5A3F3C), c, m); p.h = lerp(-7.0, 6.0 * dome(d, 6.5) + (r(6) - 0.5) * 5.0 + t * 0.7 - line * 1.1 + fib * 0.4, m); p.r = lerp(0.95, 0.76, m);
        for (k, (rv, lash)) in rails.iter().enumerate() {
            let q = vec2(off(u, 0.5), off(v, *rv) + gn(u * 3.0, k as f32 + 0.5, 3, 0, 1005) * 4.5 + gn(u * 11.0, k as f32 + 0.5, 11, 0, 1006) * 1.0); let h = vec2(NF, 27.0); let d = h.y - q.y.abs(); if d < -48.0 { continue } // unbroken: a rail that ends inside the tile reads as a row of dashes from afar
            let m = beam(p, q.y, h.y, u + 0.31 * k as f32, 40 + k as i32, &fr, 9.0, sf.horz(x, y), d);
            if m > 0.0 { nail(p, vec2(a.abs() - half * 0.45, q.y - if (i + k) & 1 == 0 { 9.0 } else { -9.0 })) }
            for &g in lash { let lx = off(u, edge[g]) + q.y * 0.10; let len = h.y + 8.0; let s = lx / 8.4; if s.abs() >= 2.6 || q.y.abs() > len + 14.0 { continue }
                let f = (s + 2.0).fract() - 0.5; let turn = (s + 2.0).floor(); let on = if s.abs() < 2.0 { aa((0.47 - f.abs()) * 8.4) * aa(len + gn(turn, 0.5, 0, 0, 1012) * 5.0 - q.y.abs()) } else { 0.0 }; let sh = smoothstep(2.6, 1.9, s.abs()) * smoothstep(len + 12.0, len - 2.0, q.y.abs()) * (1.0 - on); p.c *= Vec3::ONE - vec3(0.45, 0.45, 0.36) * sh;
                let tw = ((q.y * 0.62 + f * 5.0) + turn).sin(); let round = 1.0 - f * f * 3.4; let hs = smoothstep(len, len - 9.0, q.y.abs()); p.c = mix(p.c, warm(rope * (0.80 + 0.17 * round + tw * 0.055), -tw * 0.02), on); p.h = lerp(p.h, 13.0 + 6.0 * round * hs + tw * 0.9, on); p.r = lerp(p.r, 0.93, on); }
        }
    });
    finish(cv, Fin { edge: 0.12, cav: 0.15, light: 0.05, scale: 5.0, ..Default::default() })
}

/// Kiln blocks: 0.5 x 0.25 m clay, one in five cream, thick cream mortar; some blocks scored for plaster, some with a cast panel. Cream stone quoins and coping.
pub fn brick() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(grey(0.5), 0.85); let bond = Bond { nx: 10, ny: 20, gap: 10.5, round: 8.0, jit: 1.6, rough: 0.9, seed: 1100 };
    let clay = [hex(0xC67C5F), hex(0xCF8566), hex(0xD79273), hex(0xCB7F60), hex(0xDC9F7E), hex(0xC27A62)]; let cream = [hex(0xD5AB85), hex(0xDAB48E), hex(0xDEBC98)]; let mortar = hex(0xDFC6A2);
    // cream blocks: two per course, never touching the ones above, dealt from a fixed seed so they neither clump nor line up
    let mut deal = Rng::new(1137); let mut creams = [[false; 10]; 20]; for y in 0..20 { for half in 0..2 { let mut x = half * 5 + deal.below(5); for _ in 0..12 { let up = |d: usize| y > 0 && creams[y - 1][(x + d) % 10]; let near = creams[y][(x + 1) % 10] || creams[y][(x + 9) % 10] || up(0) || up(1) || up(9) || (y > 1 && creams[y - 2][x]); if !near { break } x = half * 5 + deal.below(5); } creams[y][x] = true; } } let stone = [hex(0xD2B28C), hex(0xD8BB96), hex(0xD5B691), hex(0xDBC09C)];
    cv.each(|x, y, u, v, p| {
        let b = bond.at(u, v); let chip = (tn(u, v, 15, 2, 1120) - 0.40).max(0.0) * 26.0 * smoothstep(18.0, 0.0, b.d); let d = b.d - chip; let m = aa(d); let (ox, oy) = ((b.r(1) * 900.0) as usize, (b.r(2) * 900.0) as usize); let is_cream = creams[b.iy.rem_euclid(20) as usize][b.ix.rem_euclid(10) as usize]; let g = b.p / b.half; let body = tn(u, v, 12, 3, 1121); let sand = tn(u, v, 120, 1, 1123);
        let base = if is_cream { ramp(&cream, b.r(0)) } else { ramp(&clay, b.r(0) * 0.999) }; let mut k = 1.0 + (b.r(3) - 0.5) * 0.10 - g.y * 0.035 + sf.fine(x + ox, y + oy) * 0.05 + sf.horz(x + ox, y + oy) * 0.03 + sf.dab(x + ox, y + oy) * 0.025 + body * 0.06 + sand * 0.02;
        let mut h = 7.0 * dome(d, 8.0) + (b.r(7) - 0.5) * 3.0 + (b.r(5) - 0.5) * g.y * 1.8 + (b.r(6) - 0.5) * g.x * 1.8 + body * 1.2 + sand * 0.35; let style = hf(b.ix, b.iy, 1138);
        if style < 0.17 { // five scored flutes
            let f = ((g.y * 0.5 + 0.5) * 6.0 + 0.5).fract() - 0.5; let row = (g.y * 0.5 + 0.5) * 6.0; let s = smoothstep(3.4, 1.6, f.abs() * b.half.y / 3.0) * smoothstep(8.0, 13.0, b.half.x - b.p.x.abs()) * ((0.6..5.4).contains(&row)) as i32 as f32; h -= s * 3.6; k -= s * 0.13 }
        else if style > 0.93 { let e = clipped(b.p, b.half - vec2(15.0, 10.0), 11.0); let s = smoothstep(-1.5, 1.5, e); h -= s * 3.0; k -= smoothstep(3.0, 0.0, (e - 0.5).abs()) * 0.10 * if b.p.y < 0.0 { 1.0 } else { -0.4 } }
        let mut bc = warm(base * k, (b.r(4) - 0.5) * 0.06 - g.y * 0.02); // kiln flash: one end fired darker and plum
        let fl = smoothstep(0.1, 1.1, g.x * if b.r(9) > 0.5 { 1.0 } else { -1.0 } + body * 0.5) * smoothstep(0.45, 0.9, b.r(10)); if !is_cream { bc = mix(bc, bc * vec3(0.80, 0.72, 0.80), fl * 0.8) }
        let mc = mortar * (0.95 + sf.fine(x, y) * 0.05 + sf.dab(x, y) * 0.03 + tn(u, v, 7, 3, 1122) * 0.07) * (Vec3::ONE - vec3(0.10, 0.12, 0.10) * smoothstep(-3.5, 0.0, b.d)); let hm = 1.2 + tn(u, v, 40, 2, 1124) * 1.0 + sf.dab(x, y) * 0.4;
        p.c = mix(mc, bc, m); p.h = lerp(hm, h.max(hm), m); p.r = lerp(0.94, 0.82 + body * 0.05, m);
        // dressed stone: half-metre quoins on the shared vertical edges, one-metre coping slabs along the top (one of them clipped)
        let blk = |q: Vec2, half: Vec2, cut: f32, z: f32, key: i32, p: &mut Px| { let r = |k: i32| hf(key, k, 1130); let rad = 8.0; let e = q.abs() - half + 5.0 + rad; let mut d = -(e.max(Vec2::ZERO).length() + e.x.max(e.y).min(0.0) - rad); if cut > 0.0 { d = d.min(clipped(q, half - 5.0, cut)) } d += tn(u, v, 24, 2, 1131) * 1.4; if q.x.abs() > half.x || q.y.abs() > half.y { return } let m = aa(d); let (ox, oy) = ((r(1) * 900.0) as usize, (r(2) * 900.0) as usize); let n = tn(u, v, 12, 3, 1132);
            let tool = fb((u + v) * 90.0, (v - u) * 14.0, 90, 14, 1, 1133) * smoothstep(12.0, 18.0, d); let c = warm(ramp(&stone, r(3) * 0.999) * (1.0 + n * 0.06 + tool * 0.045 + sf.fine(x + ox, y + oy) * 0.05 - q.y / half.y * 0.035 + (r(4) - 0.5) * 0.05), (r(5) - 0.5) * 0.03); p.c = mix(mc, c, m); p.h = lerp(hm, z + 9.0 * dome(d, 9.0) + n * 1.2 + tool * 0.9 + (r(6) - 0.5) * 2.0, m); p.r = 0.84; };
        let ch = NF / 20.0; let two = (v * 10.0) as i32; let qy = ((v * 10.0).fract() - 0.5) * ch * 2.0; let qx = off(u, 0.0); let hx = if two & 1 == 0 { ch * 2.0 } else { ch }; if qx.abs() < hx { blk(vec2(qx, qy), vec2(hx, ch), 0.0, 3.0, two, p) }
        let cv0 = v * NF; if cv0 < ch { let i = (u * 5.0) as i32; let w = NF / 5.0; blk(vec2(((u * 5.0).fract() - 0.5) * w, cv0 - ch * 0.5), vec2(w * 0.5, ch * 0.5), if i == 2 { 24.0 } else { 0.0 }, 6.0, 100 + i, p) } else if cv0 < ch + 20.0 { p.c *= Vec3::ONE - vec3(0.34, 0.34, 0.26) * smoothstep(20.0, 0.0, cv0 - ch) }
    });
    finish(cv, Fin { edge: 0.09, cav: 0.10, light: 0.05, scale: 5.0, ..Default::default() })
}

/// Hull plate: overlapped strakes with a double-riveted lap, worn teal paint over zinc, one pressed diagonal rib, cream draught numerals.
pub fn metal() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x4C8F95), 0.55);
    let teal = [hex(0x35727B), hex(0x43848B), hex(0x4F9298), hex(0x63A5A8), hex(0x7DB8B7)]; let zinc = [hex(0x5D6877), hex(0x8D9BA3), hex(0xB9C4C6)]; let cream = hex(0xEDE2CA);
    const V: [f32; 5] = [0.0, 0.27, 0.535, 0.8, 1.0]; const BUTT: [[f32; 2]; 4] = [[0.36, 0.83], [0.14, 0.60], [0.40, 0.93], [0.22, 0.70]];
    let (ra, rb) = (vec2(0.075, 0.742) * NF, vec2(0.925, 0.062) * NF); let rd = (rb - ra).normalize(); let rl = (rb - ra).length();
    // glyph strokes in a unit cell, y down
    let one: &[(Vec2, Vec2)] = &[(vec2(0.5, 0.0), vec2(0.5, 1.0))]; let ring = |y0: f32, y1: f32, c: f32| -> Vec<(Vec2, Vec2)> { let p = [vec2(c, y0), vec2(1.0 - c, y0), vec2(1.0, y0 + c), vec2(1.0, y1 - c), vec2(1.0 - c, y1), vec2(c, y1), vec2(0.0, y1 - c), vec2(0.0, y0 + c)]; (0..8).map(|i| (p[i], p[(i + 1) % 8])).collect() };
    let zero = ring(0.0, 1.0, 0.24); let eight: Vec<_> = ring(0.0, 0.48, 0.20).into_iter().chain(ring(0.48, 1.0, 0.22)).collect(); let glyphs: [(&[(Vec2, Vec2)], Vec2); 3] = [(one, vec2(0.752, 0.437)), (&zero, vec2(0.806, 0.437)), (&eight, vec2(0.806, 0.605))]; let gs = vec2(46.0, 76.0);
    cv.each(|x, y, u, v, p| {
        let s = (0..4).rfind(|&i| v >= V[i]).unwrap_or(0); let hgt = (V[s + 1] - V[s]) * NF; let up = (v - V[s]) * NF; let dn = hgt - up; let (b0, b1) = (off(u, BUTT[s][0]), off(u, BUTT[s][1])); let bx = if b0.abs() < b1.abs() { b0 } else { b1 }; let left = b0 > 0.0 && (b1 < 0.0 || b1 > b0); let pid = s as i32 * 2 + left as i32; let r = |k: i32| hf(pid, k, 1201); let (ox, oy) = ((r(1) * 900.0) as usize, (r(2) * 900.0) as usize);
        let n = tn(u, v, 5, 3, 1202); let dish = tn(u, v, 3, 2, 1203); let hb = sf.horz(x + ox, y + oy); let k = 0.44 + (r(3) - 0.5) * 0.18 + n * 0.20 + sf.broad(x + ox, y + oy) * 0.09 + sf.fine(x + ox, y + oy) * 0.05 + hb * 0.05 + sf.dab(x, y) * 0.03 - (up / hgt - 0.5) * 0.10;
        let mut c = warm(ramp(&teal, k), n * 0.03); let mut h = up / hgt * 9.0 + dish * 3.5 + n * 0.8; let mut ro = 0.56 + n * 0.08 + sf.broad(x, y) * 0.04; let mut raise = 0.0f32; // raise: how proud (and so how worn) this spot is
        // lap: the upper strake overhangs the next one
        raise = raise.max(smoothstep(6.0, 1.0, dn)); let sh = smoothstep(17.0, 0.0, up); c *= Vec3::ONE - vec3(0.50, 0.44, 0.32) * sh * sh; let lip = smoothstep(4.5, 2.0, dn); h -= lip * lip * 2.0; let weld = smoothstep(47.0, 45.0, dn) * smoothstep(43.0, 45.0, dn); h -= weld * 0.8; c *= 1.0 - weld * 0.10;
        // flush butt joint with a strap line either side
        let g = 1.0 - smoothstep(0.9, 2.6, bx.abs()); h -= g * 3.4; c *= 1.0 - g * 0.42; raise = raise.max(smoothstep(6.0, 3.0, bx.abs()) * (1.0 - g) * 0.8);
        // the rib: one bold pressed diagonal across the piece, clipped ends, riveted flange
        let q = vec2(u, v) * NF - ra; let (t, w) = (q.dot(rd), rd.perp_dot(q)); let ends = (t - w * 0.6).min(rl - t + w * 0.6); let fd = (40.0 - w.abs()).min(ends); let fm = aa(fd); let above = w < 0.0; let sd = smoothstep(-15.0, 0.0, fd) * (1.0 - fm) * if above { 0.35 } else { 1.0 }; c *= Vec3::ONE - vec3(0.46, 0.41, 0.30) * sd; 
        if fm > 0.0 { let rk = 0.52 + n * 0.16 + sf.fine(x, y) * 0.06 + sf.broad(x, y) * 0.06; let crown = smoothstep(21.0, 12.0, w.abs()) * smoothstep(10.0, 24.0, ends); let face = if w.abs() > 11.0 && w.abs() < 22.0 { if above { 0.16 } else { -0.20 } } else { 0.0 } * smoothstep(10.0, 24.0, ends); let fc = warm(ramp(&teal, rk + face + crown * 0.06), n * 0.03); c = mix(c, fc, fm); h = lerp(h, 10.0 + 3.0 * dome(fd, 4.0) + crown * 11.0, fm); raise = lerp(raise, (smoothstep(5.0, 1.0, fd) * 0.7).max(smoothstep(5.0, 1.0, (w.abs() - 11.5).abs()) * crown), fm) }
        // draught numerals and their tick scale
        let mut paint = 0.0f32; for (gl, o) in &glyphs { let q = vec2(u, v) * NF - *o * NF; if q.x > -14.0 && q.y > -14.0 && q.x < gs.x + 14.0 && q.y < gs.y + 14.0 { let mut d = 99.0f32; for (a, b) in gl.iter() { d = d.min(seg(q, *a * gs, *b * gs)) } paint = paint.max(aa(7.6 - d)) } }
        let tq = vec2(off(u, 0.895), (v - 0.437) * NF); if tq.y > -3.0 && tq.y < 262.0 { let i = (tq.y / 21.5).round(); let l = if i as i32 % 4 == 0 { 24.0 } else { 13.0 }; paint = paint.max(aa(2.6 - (tq.y - i * 21.5).abs()).min(aa(l - tq.x)).min(aa(tq.x))) }
        let pw = smoothstep(-0.62, -0.46, tn(u, v, 34, 3, 1204)) * (1.0 - fm); c = mix(c, cream * (0.96 + n * 0.10 + hb * 0.05) * (1.0 - 0.28 * sh), paint * pw * 0.95); h += paint * pw * 0.4;
        p.c = c; p.h = h; p.r = ro; // rivets: staggered pair on every lap, single rows at butts and along the rib
        if fm < 0.5 { let px = |s: f32, o: f32| { let a = u * NF / s + o; (a - a.round()) * s }; let pt = NF / 26.0; for (o, y) in [(0.0, 14.0), (0.5, 32.0)] { let q = px(pt, o); let c = u - q / NF; let near = off(c, BUTT[s][0]).abs().min(off(c, BUTT[s][1]).abs()); let k = vec2(c, v + (dn - y) / NF) * NF - ra; let on_rib = rd.perp_dot(k).abs() < 50.0 && k.dot(rd) > -14.0 && k.dot(rd) < rl + 14.0; if near > 11.0 && !on_rib { rivet(p, vec2(q, dn - y), 5.8) } } { let (y0, y1) = (24.0, hgt - 64.0); let m = ((y1 - y0) / 42.0).round(); let sy = (y1 - y0) / m; let i = ((up - y0) / sy).round().clamp(0.0, m); let qy = up - y0 - i * sy; let k = vec2(u, v) * NF - vec2((bx.abs() - 14.0) * bx.signum(), qy) - ra; if !(rd.perp_dot(k).abs() < 50.0 && k.dot(rd) > -14.0 && k.dot(rd) < rl + 14.0) { rivet(p, vec2(bx.abs() - 14.0, qy), 5.4) } } }
        else if w.abs() > 24.0 { let a = t / 44.0 + if above { 0.0 } else { 0.5 }; if ends > 18.0 { rivet(p, vec2((a - a.round()) * 44.0, w.abs() - 31.0), 5.2) } }
        // wear in broken dashes: lighter paint, then cream undercoat, then zinc
        let wn = tn(u, v, 13, 3, 1205) + tn(u, v, 60, 1, 1206) * 0.25; let wr = raise * smoothstep(-0.12, 0.30, wn); p.c = mix(p.c, p.c * 1.2 + 0.03, raise * 0.4); let under = smoothstep(0.42, 0.52, wr); let bare = smoothstep(0.58, 0.68, wr); p.c = mix(p.c, cream * 0.92, under * 0.75); p.c = mix(p.c, ramp(&zinc, 0.62 + sf.fine(x, y) * 0.3), bare); ro = lerp(p.r, 0.40, bare); p.r = ro;
        // a few chips on the open plate and short rust weeps under some laps
        let ch = tn(u, v, 17, 4, 1207) - 0.60; let cm = smoothstep(0.0, 0.02, ch) * (1.0 - fm); p.c = mix(p.c, ramp(&zinc, 0.5 + n), cm * 0.85); p.c *= 1.0 + 0.10 * smoothstep(-0.04, 0.0, ch) * (1.0 - cm) * (1.0 - fm); p.h -= cm * 0.8;
        let rust = fb(u * 64.0, v * 3.0, 64, 3, 2, 1208).max(0.0) * smoothstep(52.0, 6.0, up) * smoothstep(0.05, 0.4, tn(u, v, 6, 2, 1209)); p.c = mix(p.c, hex(0xA9552F), (rust * 1.1).min(0.45)); p.r += rust * 0.4;
    });
    finish(cv, Fin { edge: 0.09, cav: 0.12, light: 0.07, scale: 5.0, ..Default::default() })
}
