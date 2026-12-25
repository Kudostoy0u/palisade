//! Surfaces of the first aid case and the gauze roll (x right, y up, front at -z), metres.
use super::finish::{pad, parkerised};
use super::grappler::enamel;
use super::*;
use pal_gear::aid::{CASE, ROLL};
use pal_gear::tk::spline;

pub fn medkit(p: &PaintPart) -> Look<'static> {
    let (cy, w, h) = CASE; let (lo, hi) = (cy - h * 0.5, cy + h * 0.5);
    match p.col {
        // the case: cream enamel, chipped to the steel along its folds, a scuffed foot, grey under the latches and round the caps
        0xE9DDC3 => { let l = enamel(0xE2D7BE, 0xA8977A, lo, hi).grain(0.0016, 0.7, 3);
            // pressed step round the raised field collects dirt; long scuffs where it is pushed across a floor
            let l = l.with(move |s, o| { let low = smoothstep(lo + 0.050, lo, s.p.y) * smoothstep(0.42, 0.70, fb(vec3(s.p.x * 30.0, s.p.y * 160.0, s.p.z * 30.0), 3, 71)); o.col = o.col.lerp(hex(0x6E604C), 0.55 * low); o.rough += 0.15 * low });
            let l = knot(l, vec2(0.0, cy + 0.0120), 1.62); let l = lettering(l, "FIRST AID", vec2(0.0, cy - 0.0610), 0.0170, -1.0, 0xC24A30);
            let l = lettering(lettering(l, "SHOALS SURVEY", vec2(0.0, cy + 0.0080), 0.0100, 1.0, 0x3B4668), "CASE 7  LOT 12", vec2(0.0, cy - 0.0110), 0.0075, 1.0, 0x3B4668);
            l.chip(0x53585B, 0.50, 0.7, 0.46, 21).strike(0x53585B, 0.50, 0.7, 0.36, 22).rub(vec![(vec3(-0.0950, hi, -0.0480), 0.012), (vec3(0.0700, hi, -0.0480), 0.012)], 0x53585B, 0.45, 0.7, 0.5).dirt(0x3A2E20, 0.95) }
        // corner caps and fittings: dark steel, rubbed bright at the very corners, each cap held by three rivets
        0x42464B => { let c: Vec<(Vec3, f32)> = [(-1.0f32, lo), (1.0, lo), (-1.0, hi)].iter().flat_map(|(s, y)| [-0.050f32, 0.058].map(|z| (vec3(s * w * 0.5, *y, z), 0.013))).collect();
            let r: Vec<Vec2> = [(-1.0f32, lo, 1.0f32), (1.0, lo, 1.0), (-1.0, hi, -1.0)].iter().flat_map(|(s, y, u)| [(0.0310, 0.0050), (0.0050, 0.0310), (0.0120, 0.0120)].map(|(a, b)| vec2(s * (w * 0.5 - a), y + u * b))).collect();
            rivets(parkerised(lo, 0.0).rub(c, 0x8A8F92, 0.36, 1.0, 0.60), r, 0.0030).chip(0x7E8285, 0.40, 1.0, 0.56, 25).dirt(0x1D1812, 0.9) }
        0x7C8387 => super::grappler::steel_grey(lo, 0.0).with(|_, o| o.col *= 1.22),
        // handle and belt loops: saddle leather, sewn along the underside, dark and shiny where it is carried
        0x74482F => leather(-0.02, 0.02).with(|s, o| if s.p.z > 0.05 { o.col *= 0.85 }).thread(|q| if q.z < 0.05 && q.y < -0.006 { Some((q.z, q.x)) } else { None }, Stitch::saddle(0xD8C49A)).hands(vec![(vec3(0.0, 0.010, 0.0), 0.040)], 1.0).chip(0x9A6A46, 0.6, 0.0, 0.50, 4).dirt(0x20130C, 0.85),
        _ if p.mat == Mat::Rubber => pad(),
        _ => other(p),
    }
}

pub fn bandage(p: &PaintPart) -> Look<'static> {
    match p.col {
        // gauze: open weave; the ends show the wound turns, the free end is folded once and a little grey from handling
        0xF3EBD8 => Look::new(0xE4DAC6, 0.92, 0.0).mottle(0.16, 0.020, 4).weave(Weave::Plain, 0.0016, 1.0).with(|s, o| {
                let e = vec2(s.p.z, s.p.y); let r = e.length(); if s.gn.x.abs() > 0.5 && r < ROLL + 0.001 { let t = r / 0.00155 + e.y.atan2(e.x) / std::f32::consts::TAU + 0.35 * fb(s.p * 90.0, 2, 5); let f = t - t.floor(); let gap = smoothstep(0.62, 0.95, f) * (1.0 - smoothstep(0.95, 1.0, f)); let n = hash2(t.floor() as i32, 3, 8); o.col = o.col.lerp(hex(0x8E7F68), 0.75 * gap); o.col = tint(o.col, 0.14 * (n - 0.5)); o.ao *= 1.0 - 0.45 * gap; o.h -= 0.0003 * gap }
                let edge = smoothstep(0.0300, 0.0325, s.p.x.abs()) * (s.gn.x.abs() < 0.5) as u32 as f32; o.col = o.col.lerp(hex(0xCFC2A8), 0.35 * edge); let use_ = smoothstep(-0.030, -0.070, s.p.y) * fb(s.p * 45.0, 3, 9); o.col = o.col.lerp(hex(0xA6977C), 0.35 * use_) })
            // woven coral edge, 1 cm on both sides, so that the roll is no white dot on the ground
            .with(|s, o| { if s.gn.x.abs() > 0.5 { return } let k = cov(0.0230 - s.p.x.abs(), s.px * 0.7); o.col = o.col.lerp(hex(0xD9583C) * lerp(0.86, 1.08, fb(s.p * 300.0, 2, 14)), 0.94 * k) })
            .fall(0xC4B79E, -0.060, 0.040, 0.35).light(0.6).dirt(0x7D6D55, 0.7),
        0xEE6345 => { let l = enamel(0xD9583C, 0x96381F, -0.050, 0.010).grain(0.0012, 0.6, 3); let l = l.with(|s, o| { if s.gn.x.abs() > 0.5 { return } let a = (-s.p.y).atan2(s.p.z).to_degrees(); let band = cov((a - 90.0).abs() - 26.0, 0.8) * (1.0 - cov((a - 90.0).abs() - 24.0, 0.8)); o.col = o.col.lerp(hex(0xE9DDC3), 0.9 * band) });
            wrapped(l, "GAUZE", 0.0094, 0xE9DDC3).chip(0x5A5E61, 0.50, 0.7, 0.58, 24).strike(0x5A5E61, 0.50, 0.7, 0.44, 26).dirt(0x2E1710, 0.9) }
        0x7C8387 => super::grappler::steel_grey(-0.060, 0.020).with(|_, o| o.col *= 1.22),
        _ => other(p),
    }
}

// ---------- marks ----------
/// The reef knot in coral enamel on the front, centred at `c`, `k` times 0.12 m wide. Two bights that pass over and under each other in turn.
fn knot(l: Look<'static>, c: Vec2, k: f32) -> Look<'static> {
    let half = |m: f32| -> Vec<Vec2> { spline(&[(-0.0600, 0.0118), (-0.0280, 0.0118), (-0.0020, 0.0186), (0.0180, 0.0206), (0.0300, 0.0110), (0.0300, -0.0110), (0.0180, -0.0206), (-0.0020, -0.0186), (-0.0280, -0.0118), (-0.0600, -0.0118)].map(|(x, y)| vec3(x * m, y, 0.0)), 6).iter().map(|q| q.truncate() * k).collect() };
    let (a, b) = (half(1.0), half(-1.0)); let over = [(-0.0285, 0.0118, true), (0.0, 0.0190, false), (0.0285, 0.0118, true), (0.0285, -0.0118, false), (0.0, -0.0190, true), (-0.0285, -0.0118, false)];
    l.with(move |s, o| {
        if s.gn.z > -0.6 { return } let q = vec2(c.x - s.p.x, s.p.y - c.y); if q.x.abs() > 0.072 * k || q.y.abs() > 0.032 * k { return }
        let near = |p: &[Vec2]| p.windows(2).map(|w| { let e = w[1] - w[0]; let t = ((q - w[0]).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); q.distance(w[0] + e * t) }).fold(f32::MAX, f32::min) - 0.0064 * k;
        let (da, db) = (near(&a), near(&b)); let first = over.iter().min_by(|m, n| q.distance(vec2(m.0, m.1) * k).total_cmp(&q.distance(vec2(n.0, n.1) * k))).is_some_and(|m| m.2);
        let (upper, lower) = if first { (da, db) } else { (db, da) }; let d = upper.min(lower.max(0.0020 * k - upper)).max(q.x.abs() - 0.0585 * k);
        let t = cov(d, s.px * 0.7) * lerp(0.72, 1.0, smoothstep(0.10, 0.34, fb(s.p * 110.0, 3, 77))); o.col = o.col.lerp(hex(0xD9583C), t); o.h += 0.00012 * t; o.rough -= 0.03 * t
    })
}
/// Stencilled words centred at `at` on the front (`face` = -1) or the back (1), `h` metres tall.
pub fn lettering(l: Look<'static>, t: &'static str, at: Vec2, h: f32, face: f32, col: u32) -> Look<'static> {
    let half = t.chars().count() as f32 * 0.39; l.with(move |s, o| { if s.gn.z * face < 0.6 { return } let u = vec2((s.p.x - at.x) * face / h + half, (s.p.y - at.y) / h); if u.y < -0.3 || u.y > 1.3 || u.x < -0.5 || u.x > half * 2.0 + 0.5 { return } let k = cov(stencil(t, u, 0.085) * h, s.px * 0.7); o.col = o.col.lerp(hex(col), k * lerp(0.55, 1.0, smoothstep(0.10, 0.35, fb(s.p * 120.0, 3, 77)))); o.h -= 0.00010 * k })
}
/// The same round the belly of the tin, read from below the front.
fn wrapped(l: Look<'static>, t: &'static str, h: f32, col: u32) -> Look<'static> {
    let half = t.chars().count() as f32 * 0.39; l.with(move |s, o| { if s.gn.x.abs() > 0.5 { return } let a = (-s.p.y).atan2(-s.p.z); let u = vec2(-s.p.x / h + half, (0.80 - a) * 0.0505 / h + 0.5); if u.y < -0.3 || u.y > 1.3 || u.x < -0.5 || u.x > half * 2.0 + 0.5 { return } let k = cov(stencil(t, u, 0.085) * h, s.px * 0.7); o.col = o.col.lerp(hex(col), k * lerp(0.6, 1.0, smoothstep(0.10, 0.35, fb(s.p * 120.0, 3, 78)))) })
}
/// Round rivet heads on front and back at the given (x, y).
fn rivets(l: Look<'static>, v: Vec<Vec2>, r: f32) -> Look<'static> { l.with(move |s, o| { if s.gn.z.abs() < 0.6 { return } for c in &v { let d = s.p.truncate().distance(*c); if d > r * 1.8 { continue } let k = cov(d - r, s.px * 0.7); o.h += 0.0006 * smoothstep(r, r * 0.4, d); o.col = o.col.lerp(hex(0x6E7376), 0.6 * k); let ring = (-((d - r * 1.10) / (r * 0.18)).powi(2)).exp(); o.col = o.col.lerp(hex(0x17130F), 0.75 * ring); o.ao *= 1.0 - 0.4 * ring } }) }
