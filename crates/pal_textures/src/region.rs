//! Ground that only one region has: stubble (grain country), leaf litter (south), wet mud (delta), salt crust (pans), cinder (kiln country).
//! Large calm shapes carry the look; small detail stays close in tone so the ground does not flicker or repeat from the air.
use crate::canvas::*;
use crate::masonry::{bricks, Bond, BrickLook};
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Cut straw: 16 rows of stalk ends along V on pale earth, loose straw combed along the rows. 4 m tile.
pub fn stubble() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x9C7443), 0.93); const R: f32 = 16.0;
    let bend = |u: f32, v: f32| u + tn(u, v, 2, 2, 1701) * 0.010; let row = move |u: f32, v: f32| { let s = bend(u, v) * R; ((s.fract() - 0.5) * 2.0, s.floor() as i32) };
    cv.each(|x, y, u, v, p| { let (f, _) = row(u, v); let ridge = 0.5 + 0.5 * (f * PI).cos(); let w = tn(u, v, 5, 3, 1702); let k = 0.34 + ridge * 0.22 + w * 0.30 + sf.vert(x, y) * 0.07 + tn(u, v, 40, 2, 1703) * 0.12; p.c = ramp(&[hex(0x6B5131), hex(0x8B6E43), hex(0xAA8D59), hex(0xC2A872)], k); p.h = ridge * 5.0 + w * 3.0 + tn(u, v, 30, 2, 1704) * 1.5; });
    let gold = [hex(0xAD8B42), hex(0xCAA957), hex(0xDEC26E), hex(0xECD690)]; let mut r = Rng::new(1705);
    // loose straw: mostly along the rows, some thrown across; more of it where the harvester turned out its swath
    for i in 0..5200 { let p = vec2(r.f(), r.f()); let sw = 0.5 + tn(p.x, p.y, 3, 2, 1706); if !r.chance(sw.clamp(0.25, 1.0)) { continue } let a = PI * 0.5 + r.range(-0.38, 0.38) + if r.chance(0.13) { r.range(-1.2, 1.2) } else { 0.0 }; let d = Vec2::from_angle(a) * r.range(20.0, 58.0) * 0.5; let c = p * NF; let k = 0.25 + i as f32 / 5200.0 * 0.45 + tn(p.x, p.y, 4, 2, 1707) * 0.22 + r.range(-0.14, 0.14); let col = warm(ramp(&gold, k), r.range(-0.03, 0.03)); let w = r.range(1.0, 1.9); let z = 4.0 + i as f32 / 5200.0 * 4.0;
        cv.ribbon([c - d, c + d.perp() * r.range(-0.12, 0.12), c + d], 3, |_| w, |t, s| Px { c: col * (0.95 + 0.07 * t - s * 0.07), h: z + (1.0 - s * s) * 1.0, r: 0.80 }) }
    // the cut stalks: clumps of short bright ends with a dark foot, dense along each row
    for iy in 0..150 { for ix in 0..R as i32 { let (jx, jy) = (r.range(-0.17, 0.17), r.range(-0.5, 0.5)); let v = (iy as f32 + 0.5 + jy) / 150.0; let u0 = (ix as f32 + 0.5 + jx) / R; let u = (u0 - tn(u0, v, 2, 2, 1701) * 0.010).rem_euclid(1.0); if r.chance(0.14) { continue } let c = vec2(u, v) * NF; let e = r.range(5.0, 8.5);
        cv.stamp(c + vec2(1.2, 2.2), e * 1.25, |q, p| { let k = smoothstep(e * 1.2, e * 0.4, q.length()); p.c *= Vec3::ONE - Vec3::new(0.30, 0.31, 0.28) * k; });
        for _ in 0..r.below(4) + 4 { let o = c + r.in_disc() * e * 0.8; let d = (Vec2::from_angle(-PI * 0.5 + r.range(-0.95, 0.95))) * r.range(6.0, 15.0); let col = warm(ramp(&gold, 0.62 + r.range(-0.2, 0.3)), r.range(-0.03, 0.03)); let w = r.range(0.75, 1.25); cv.ribbon([o, o + d * 0.5, o + d], 3, |_| w, |t, s| Px { c: col * (0.62 + 0.40 * t - s * 0.06), h: 7.0 + t * 4.0, r: 0.8 }) } } }
    finish(cv, Fin { edge: 0.05, cav: 0.15, light: 0.05, ns: 0.5, scale: 7.0, ..Default::default() })
}

fn lobed(s: f32) -> f32 { let b = ovate(s); (b * (0.74 + 0.26 * (s * TAU * 2.6 - 0.9).cos().abs().powf(0.7))).min(1.0) }
/// Fallen leaves, copper to rust, lying in drifts over dark soil. 4 m tile.
pub fn litter() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x5A3D2A), 0.92); let drift = |u: f32, v: f32| tn(u, v, 3, 3, 1721);
    cv.each(|x, y, u, v, p| { p.c = ramp(&[hex(0x553824), hex(0x6B4830), hex(0x80593B)], 0.5 + tn(u, v, 7, 3, 1722) * 0.5 + sf.dab(x, y) * 0.12); p.h = drift(u, v) * 7.0 + tn(u, v, 40, 2, 1723) * 1.4; });
    let mut r = Rng::new(1724); let hues = [hex(0x713A30), hex(0x94452B), hex(0xAE5930), hex(0xC0743A), hex(0xCB9250)]; let n = 7400;
    for i in 0..n { let q = i as f32 / n as f32; let p = vec2(r.f(), r.f()); let d = drift(p.x, p.y); if r.f() > 0.92 + d * 0.5 { continue } let a = r.f() * TAU; let len = r.range(21.0, 37.0); let shape: fn(f32) -> f32 = if r.chance(0.55) { lobed } else { ovate };
        // colour follows the drift, not the single leaf: rust in the hollows, copper on top, now and then a pale one
        let k = 0.30 + q * 0.28 + d * 0.16 + tn(p.x, p.y, 7, 2, 1725) * 0.26 + r.range(-0.11, 0.11) + if r.chance(0.035) { 0.35 } else { 0.0 }; let col = warm(ramp(&hues, k), r.range(-0.03, 0.03)); let l = Leaf { base: p * NF, ang: a, len, hw: len * r.range(0.30, 0.40), bend: r.range(-0.22, 0.22), shape }; let z = d * 7.0 + 2.0 + q * 7.0; let (cup, tl) = (r.range(-1.6, 2.4), r.range(-1.5, 1.5));
        cv.leaf_shadow(&l, vec2(1.6, 2.8), 3.0, 0.42, vec3(0.52, 0.46, 0.50));
        cv.leaf(&l, |s, t| { let rib = smoothstep(0.13, 0.03, t.abs()) * (1.0 - s * 0.5); let side = smoothstep(0.10, 0.02, ((s * 5.0 + t.abs() * 0.8).fract() - 0.5).abs()) * 0.5; Px { c: col * (0.97 + t * 0.07 + (s - 0.5) * 0.08 - side * 0.035) + Vec3::splat(0.045) * rib, h: z + t * t * cup + t * tl + rib * 0.8, r: 0.72 } }) }
    for _ in 0..90 { let p = vec2(r.f(), r.f()) * NF; let d = Vec2::from_angle(r.f() * TAU) * r.range(20.0, 48.0); let w = r.range(1.2, 2.4); cv.ribbon([p - d, p + d.perp() * r.range(-0.2, 0.2), p + d], 5, |t| w * (1.0 - t * 0.5), |_, s| Px { c: hex(0x6B5140) * (1.0 - s * 0.15), h: 12.0 - s * s * 2.0, r: 0.85 }) }
    finish(cv, Fin { edge: 0.05, cav: 0.17, light: 0.05, ns: 0.6, scale: 6.0, ..Default::default() })
}

/// Delta mud: kneaded clods with a wet skin, water standing in the hollows, a few reed stems. Lows are the wet part (alpha low, roughness low). 3 m tile.
pub fn mud() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x4A3C30), 0.7);
    cv.each(|x, y, u, v, p| {
        let w = tn(u, v, 7, 3, 1743) ; let (wx, wy) = (tn(u, v, 9, 3, 1744) * 0.9, tn(u, v, 9, 3, 1745) * 0.9); let a = vor(u * 13.0 + wx, v * 13.0 + wy, 13, 13, 1.0, 1746); let b = vor(u * 38.0 + wx * 1.6, v * 38.0 + wy * 1.6, 38, 38, 1.0, 1749);
        let la = smoothstep(0.0, 0.40, a.edge) * (0.3 + 0.7 * idf(a.id, 1)); let lb = smoothstep(0.0, 0.42, b.edge) * (0.2 + 0.8 * idf(b.id, 1)); let hh = w * 0.75 + (la - 0.4) * 0.42 + (lb - 0.4) * 0.16 + tn(u, v, 80, 2, 1747) * 0.035;
        let pool = tn(u + wx * 0.022, v + wy * 0.022, 3, 2, 1750) + hh * 0.16; let water = smoothstep(-0.275, -0.300, pool); let hh = hh.max(-0.22) - smoothstep(-0.05, -0.28, pool) * 0.12; let rim = smoothstep(0.07, 0.0, (pool + 0.26).abs()) * (1.0 - water); let k = 0.40 + hh * 0.62 + sf.dab(x, y) * 0.07 + (idf(a.id, 2) - 0.5) * 0.12; let c = warm(ramp(&[hex(0x382D23), hex(0x4B3D2F), hex(0x62503D), hex(0x7D6951)], k), w * 0.03);
        p.c = mix(c * (1.0 - rim * 0.12), hex(0x3B342E), water * 0.8); p.h = lerp(hh * 30.0 + sf.dab(x, y) * 0.5, -11.0, water); p.r = lerp(0.88 - rim * 0.16, 0.27, water);
    });
    let mut r = Rng::new(1748); for _ in 0..46 { let p = vec2(r.f(), r.f()) * NF; let a = 0.7 + r.range(-0.8, 0.8); let d = Vec2::from_angle(a) * r.range(22.0, 62.0); let w = r.range(1.4, 2.8); let z = cv.h[cv.at(p)].max(-5.0) + 2.0; let col = ramp(&[hex(0x64583A), hex(0x7E7049), hex(0x96875B)], r.f());
        cv.ribbon([p - d + vec2(1.5, 3.0), p + vec2(1.5, 3.0) + d.perp() * 0.05, p + d + vec2(1.5, 3.0)], 6, |t| w * 1.2 * (1.0 - t * 0.6), |_, _| Px { c: hex(0x2E261E), h: z - 2.0, r: 0.6 }); cv.ribbon([p - d, p + d.perp() * r.range(-0.1, 0.1), p + d], 6, |t| w * (1.0 - t * 0.6), |t, s| Px { c: col * (0.92 + 0.1 * t - s * 0.13), h: z + (1.0 - s * s) * 2.0, r: 0.6 }) }
    finish(cv, Fin { edge: 0.07, cav: 0.16, light: 0.10, ns: 0.8, scale: 8.0, ..Default::default() })
}

/// Dry pan: white plates pushed up at their rims, rosy brine in the cracks, powder drifts. 4 m tile.
pub fn salt() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0xE6E0D8), 0.72);
    cv.each(|x, y, u, v, p| {
        let w = tn(u, v, 4, 3, 1761); let q = vor(u * 8.0 + tn(u, v, 10, 3, 1762) * 0.30, v * 8.0 + tn(u, v, 10, 3, 1763) * 0.30, 8, 8, 0.85, 1764); let i = |n: u32| idf(q.id, n); let e = q.edge; let crack = smoothstep(0.022, 0.006, e + tn(u, v, 60, 2, 1765) * 0.010); let rim = smoothstep(0.20, 0.03, e) * (0.5 + i(1) * 0.7) * (1.0 - crack);
        let sub = vor(u * 30.0 + tn(u, v, 24, 2, 1766) * 0.5, v * 30.0 + tn(u, v, 24, 2, 1767) * 0.5, 30, 30, 0.95, 1768); let hair = smoothstep(0.05, 0.01, sub.edge) * smoothstep(-0.05, 0.25, w + (i(2) - 0.5) * 0.4); let grain = tn(u, v, 130, 2, 1769); let tilt = q.d.dot(vec2(i(3) - 0.5, i(4) - 0.5));
        let k = 0.55 + w * 0.22 + (i(5) - 0.5) * 0.22 + rim * 0.22 + sf.dab(x, y) * 0.05 + grain * 0.08; let mut c = ramp(&[hex(0xC2B4AC), hex(0xD6C8BD), hex(0xE6DBD0), hex(0xF2EBE2)], k); c = mix(c, hex(0xDDBFB4), smoothstep(0.30, 0.0, e) * 0.24 + hair * 0.24); c = mix(c, hex(0xCB9385), crack * 0.85);
        p.c = c; p.h = w * 3.0 + rim * rim * 6.5 + tilt * 5.0 - crack * 4.0 - hair * 0.9 + grain * 0.7; p.r = 0.72 + crack * -0.32 + w * 0.05 - rim * 0.08;
    });
    finish(cv, Fin { edge: 0.05, cav: 0.055, light: 0.06, ns: 0.7, scale: 6.0, ..Default::default() })
}

/// Kiln ash and clinker trodden flat: charcoal fines, porous lumps, now and then a rusty or pale burnt piece. 3 m tile.
pub fn cinder() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x4A4647), 0.93); let pal = [hex(0x343235), hex(0x444144), hex(0x565256), hex(0x67615F)];
    cv.each(|x, y, u, v, p| {
        let w = tn(u, v, 4, 3, 1781); let ash = smoothstep(0.05, 0.42, w + tn(u, v, 15, 2, 1782) * 0.3); let (mut c, mut h, mut ro) = (ramp(&[hex(0x3B383A), hex(0x4C484A), hex(0x625D5D), hex(0x7B7573)], 0.36 + ash * 0.34 + tn(u, v, 36, 3, 1783) * 0.35 + sf.dab(x, y) * 0.08), tn(u, v, 50, 2, 1784) * 1.2, 0.95);
        for (f, s, chance, high) in [(76i32, 1785u32, 0.72f32, 2.6f32), (34, 1786, 0.17, 6.0)] {
            let k = f as f32; let q = vor(u * k + tn(u, v, f, 2, s + 10) * 0.45, v * k + tn(u, v, f, 2, s + 20) * 0.45, f, f, 1.0, s); let i = |n: u32| idf(q.id, n); if i(1) > chance * (1.0 - ash * 0.75) { continue } let body = smoothstep(0.05, 0.10, q.edge - i(2) * 0.07); let dome = smoothstep(0.04, 0.38, q.edge); let pore = smoothstep(0.10, 0.35, tn(u, v, f * 5, 2, s + 30)) * dome; let tilt = q.d.dot(vec2(i(3) - 0.5, i(4) - 0.5));
            let mut col = ramp(&pal, i(5)) * (0.94 + i(6) * 0.14 + tilt * 0.12); if i(7) < 0.045 { col = mix(col, hex(0x96543A), 0.75) } else if i(7) > 0.975 { col = mix(col, hex(0x8F8883), 0.55) } c = mix(c, col * (1.0 - pore * 0.22), body); h = lerp(h, high * (0.4 + 0.6 * dome) + tilt * 3.0 - pore * 1.6, body); ro = lerp(ro, 0.80, body); }
        p.c = c; p.h = h + w * 4.0; p.r = ro;
    });
    finish(cv, Fin { edge: 0.07, cav: 0.14, light: 0.07, ns: 0.75, scale: 5.0, ..Default::default() })
}

/// City paving: small granite setts in rows, tops worn smooth, sandy joints with a little moss. 2 m tile.
pub fn setts() -> Baked {
    let mut cv = Canvas::new(grey(0.5), 0.8); let pal = [hex(0x8A8380), hex(0x9A918B), hex(0xA89D94), hex(0x958E90), hex(0xB3A79B), hex(0x8E847C)];
    bricks(&mut cv, &BrickLook { bond: Bond { nx: 14, ny: 18, gap: 5.5, round: 12.0, jit: 3.0, rough: 1.3, seed: 1801 }, pal: &pal, mortar: hex(0x8D7F6A), depth: 8.0, var: 0.13, rough: 0.64 });
    cv.each(|_, _, u, v, p| { let g = vor(u * 210.0, v * 210.0, 210, 210, 1.0, 1802); let on = smoothstep(1.5, 4.0, p.h); p.c *= 1.0 + on * ((idf(g.id, 1) - 0.5) * 0.12 + if idf(g.id, 2) < 0.10 { -0.10 } else { 0.0 }); let moss = smoothstep(0.05, 0.40, tn(u, v, 9, 3, 1803)) * (1.0 - on); p.c = mix(p.c, hex(0x6E7B45), moss * 0.55); });
    finish(cv, Fin { edge: 0.08, cav: 0.15, light: 0.06, ns: 0.8, scale: 6.0, ..Default::default() })
}

/// Lantern quarter paving: large split slate, uneven sizes in courses, damp shining joints. 3 m tile.
pub fn slate() -> Baked {
    let mut r = Rng::new(1821); let mut rows = vec![]; let mut v0 = 0.0; for h in [0.21f32, 0.17, 0.24, 0.16, 0.22] { let n = if h > 0.2 { 3 } else { 4 }; let off = r.f(); let mut w: Vec<f32> = (0..n).map(|_| r.range(0.7, 1.5)).collect(); let t: f32 = w.iter().sum(); let mut a = 0.0; for x in &mut w { let k = *x / t; *x = a; a += k } w.push(1.0); rows.push((v0, h, off, w)); v0 += h }
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x4A535D), 0.6); let pal = [hex(0x47515C), hex(0x4E5863), hex(0x555F69), hex(0x4D5461), hex(0x596266)];
    cv.each(|x, y, u, v, p| {
        let (mut iy, mut row) = (0, &rows[0]); for (i, q) in rows.iter().enumerate() { if v >= q.0 { iy = i; row = q } } let uu = (u + row.2).fract(); let ix = (0..row.3.len() - 1).rfind(|&i| uu >= row.3[i]).unwrap_or(0); let (a, b) = (row.3[ix], row.3[ix + 1]); let half = vec2(b - a, row.1) * 0.5 * NF; let q0 = vec2(uu - (a + b) * 0.5, v - row.0 - row.1 * 0.5) * NF; let h = |k: u32| hf(ix as i32, iy as i32, 1822 + k);
        let e = q0.abs() - (half - 4.0) + 8.0; let d = -(e.max(Vec2::ZERO).length() + e.x.max(e.y).min(0.0) - 8.0) + tn(u, v, 16, 3, 1830) * 4.5 - (tn(u, v, 11, 2, 1831) - 0.30).max(0.0) * 34.0 * smoothstep(30.0, 0.0, d_edge(q0, half)); let m = aa(d);
        // split faces: terraces a few millimetres high whose borders wander
        let t = tn(u + h(1), v + h(2), 5, 4, 1832) * 2.4 + h(3) * 3.0; let step = t.floor() + smoothstep(0.80, 0.96, t.fract()); let ledge = smoothstep(0.78, 0.88, t.fract()) * smoothstep(1.0, 0.95, t.fract()); let n = tn(u, v, 9, 3, 1833); let worn = smoothstep(4.0, 30.0, d);
        let c = ramp(&pal, h(4)) * (1.0 + (h(5) - 0.5) * 0.07 + n * 0.09 + sf.broad(x, y) * 0.04 + sf.dab(x, y) * 0.03 + ledge * 0.10); let c = warm(c, (h(6) - 0.5) * 0.06); let joint = mix(hex(0x23272C), hex(0x3B3D38), 0.5 + n);
        p.c = mix(joint, c, m); p.h = lerp(-1.0, 5.0 * smoothstep(0.0, 7.0, d) + step * 1.7 + (h(7) - 0.5) * 3.0 + n * 1.2, m); p.r = lerp(0.24, 0.62 - worn * 0.06 + n * 0.14 - smoothstep(0.05, -0.3, n) * 0.12, m);
    });
    finish(cv, Fin { edge: 0.05, cav: 0.14, light: 0.06, ns: 0.6, scale: 6.0, ..Default::default() })
}
fn d_edge(q: Vec2, half: Vec2) -> f32 { (half - q.abs()).min_element() }

/// Frozen tarn: clear dark ice with white cracks at two depths, trapped bubbles and blown snow. 5 m tile.
pub fn ice() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0x9CC4CF), 0.12);
    cv.each(|x, y, u, v, p| {
        let w = tn(u, v, 3, 3, 1841); let wr = |s: u32| tn(u, v, 4, 2, s) * 0.30; let a = vor(u * 5.0 + wr(1842), v * 5.0 + wr(1843), 5, 5, 1.0, 1844); let b = vor(u * 11.0 + wr(1845), v * 11.0 + wr(1846), 11, 11, 1.0, 1847); let deep = smoothstep(0.030, 0.0, b.edge) * smoothstep(-0.1, 0.25, tn(u, v, 5, 2, 1848)); let top = smoothstep(0.009, 0.002, a.edge) * smoothstep(-0.18, 0.12, tn(u, v, 6, 2, 1852)); let hairs = smoothstep(0.006, 0.001, b.edge) * smoothstep(0.0, 0.25, tn(u, v, 7, 2, 1853)) * 0.6; let top = top.max(hairs); let veil = smoothstep(0.13, 0.0, a.edge) * (0.4 + 0.6 * idf(a.id, 1));
        let bub = vor(u * 46.0, v * 46.0, 46, 46, 1.0, 1849); let bubble = smoothstep(0.24, 0.17, bub.f1 + idf(bub.id, 2) * 0.12) * (idf(bub.id, 1) < 0.16) as u32 as f32 * smoothstep(0.0, 0.3, tn(u, v, 7, 2, 1850)); let snow = smoothstep(-0.10, 0.45, fb(u * 7.0 + tn(u, v, 6, 3, 1854) * 0.6, v * 7.0 + tn(u, v, 6, 3, 1855) * 0.6, 7, 7, 4, 1851) + sf.fine(x, y) * 0.06) * 0.34;
        let c = ramp(&[hex(0x4F6A74), hex(0x64808A), hex(0x7D979F), hex(0x98AEB2)], 0.45 + w * 0.5 + (idf(a.id, 3) - 0.5) * 0.16 + sf.broad(x, y) * 0.05); let c = mix(c, hex(0xC9DBE0), deep * 0.35 + veil * 0.22 + bubble * 0.45); let c = mix(c, hex(0xF4FAFB), top * 0.8);
        p.c = mix(c, hex(0xEDF4F8), snow * 0.9); p.h = snow * 3.0 - top * 1.2 + w * 1.0; p.r = lerp(0.10 + top * 0.35 + veil * 0.05, 0.82, snow);
    });
    finish(cv, Fin { edge: 0.02, cav: 0.05, light: 0.04, ns: 0.6, scale: 5.0, ..Default::default() })
}

/// Lagoon rim: pale limestone pavement, weathered joints with sand in them, shells set in the stone. 3 m tile.
pub fn pavement() -> Baked {
    let sf = Strokes::get(); let mut cv = Canvas::new(hex(0xD8CCB6), 0.85);
    cv.each(|x, y, u, v, p| {
        let w = tn(u, v, 4, 3, 1861); let q = vor(u * 4.0 + tn(u, v, 9, 3, 1862) * 0.13, v * 6.0 + tn(u, v, 9, 3, 1863) * 0.13, 4, 6, 0.62, 1864); let i = |n: u32| idf(q.id, n); let e = q.edge + tn(u, v, 40, 2, 1865) * 0.010; let stone = smoothstep(0.016, 0.034, e + (tn(u, v, 12, 2, 1870) - 0.25).max(0.0) * -0.10); let shoulder = smoothstep(0.02, 0.10, e); let pits = smoothstep(0.15, 0.55, tn(u, v, 76, 3, 1866)) * smoothstep(-0.1, 0.25, tn(u, v, 7, 2, 1871)) * shoulder; let run = smoothstep(0.03, 0.0, (tn(u, v, 6, 3, 1867)).abs()) * shoulder * (i(1) < 0.5) as u32 as f32;
        let c = ramp(&[hex(0xBDAF98), hex(0xD0C3AC), hex(0xDED3BE), hex(0xEAE1CF)], 0.5 + w * 0.30 + (i(2) - 0.5) * 0.30 + sf.broad(x, y) * 0.06 + sf.dab(x, y) * 0.05); let c = warm(c, (i(3) - 0.5) * 0.05) * (1.0 - pits * 0.10 - run * 0.07); let sand = mix(hex(0xC9B48C), hex(0xDCC9A4), 0.5 + tn(u, v, 50, 2, 1868));
        p.c = mix(sand, c, stone); p.h = lerp(0.0, 4.0 + shoulder * 3.5 + w * 2.5 + q.d.dot(vec2(i(4) - 0.5, i(5) - 0.5)) * 3.0 - pits * 1.4 - run * 0.8, stone); p.r = lerp(0.94, 0.80 - shoulder * 0.06, stone);
    });
    // fan shells: ribs, growth lines, a dark outline where they sit in the rock
    let mut r = Rng::new(1869); let cols = [hex(0xF1E3CF), hex(0xEBC9B4), hex(0xE2B3A0), hex(0xF4EDE0)]; for _ in 0..110 { let c = vec2(r.f(), r.f()) * NF; if cv.h[cv.at(c)] < 6.0 { continue } let s = r.range(5.0, 14.0); let d = Vec2::from_angle(r.f() * TAU); let col = *r.pick(&cols); let z = cv.h[cv.at(c)];
        cv.stamp(c, s * 1.35, |q, p| { let l = vec2(q.dot(d.perp()), q.dot(d) + s * 0.55); let a = l.x.atan2(l.y); let rr = l.length(); let out = s * 1.30 * (1.0 - (a.abs() / 1.15).powi(4) * 0.35) + (a * 22.0).cos() * s * 0.022; let e = (out - rr).min((1.15 - a.abs()) * rr.max(1.0)); if e < 0.0 { p.c *= 1.0 - 0.20 * smoothstep(-2.5, 0.0, e); return } let m = aa(e); let rib = (a * 22.0).cos() * smoothstep(0.1, 0.5, rr / out); let ring = smoothstep(0.35, 0.5, ((rr / out * 5.0).fract() - 0.5).abs()); p.c = mix(p.c, col * (0.95 + rib * 0.06 - ring * 0.05), m); p.h = lerp(p.h, z + 1.0 + rib * 0.8 + smoothstep(0.0, s * 0.5, e) * 1.8, m); p.r = lerp(p.r, 0.55, m); }) }
    finish(cv, Fin { edge: 0.07, cav: 0.13, light: 0.07, ns: 0.75, scale: 7.0, ..Default::default() })
}

/// Leaves or chaff blown against an edge, neutral so that the tint makes them copper, straw or green. Laid like the other Edge strips.
pub fn drift() -> Baked {
    let mut cv = Canvas::cutout(vec3(0.62, 0.58, 0.54), 0.8); cv.wrapx = true; let mut r = Rng::new(1881); let n = 1500;
    for i in 0..n { let q = i as f32 / n as f32; let u = r.f(); let v = r.f() * 0.96 + 0.01; let reach = 0.42 + fb(u * 5.0, 0.5, 5, 0, 3, 1882) * 0.55; if r.f() > smoothstep(reach + 0.42, reach - 0.12, v) { continue } let len = r.range(40.0, 74.0) * (1.0 - v * 0.25); let a = r.f() * TAU; let base = vec2(u, v) * NF; let tip = base + Vec2::from_angle(a) * len; if tip.y < 4.0 || tip.y > NF - 6.0 || base.y > NF - 40.0 { continue }
        let l = Leaf { base, ang: a, len, hw: len * r.range(0.28, 0.38), bend: r.range(-0.22, 0.22), shape: if r.chance(0.6) { lobed } else { ovate } }; let k = 0.62 + q * 0.22 + r.range(-0.11, 0.11) - (1.0 - v).powi(3) * 0.06; let col = warm(grey(k), r.range(-0.02, 0.07)); let (cup, tl) = (r.range(-3.0, 4.5), r.range(-2.5, 2.5));
        cv.leaf_shadow(&l, vec2(2.5, 4.5), 5.0, 0.40, vec3(0.50, 0.44, 0.48)); cv.leaf(&l, |s, t| { let rib = smoothstep(0.11, 0.02, t.abs()) * (1.0 - s * 0.5); let side = smoothstep(0.10, 0.02, ((s * 5.0 + t.abs() * 0.8).fract() - 0.5).abs()) * 0.5; Px { c: col * (0.97 + t * 0.08 + (s - 0.5) * 0.10 - side * 0.04) + Vec3::splat(0.05) * rib, h: q * 10.0 + t * t * cup + t * tl + rib, r: 0.74 } }) }
    finish(cv, Fin { ns: 0.6, ..Default::default() })
}
