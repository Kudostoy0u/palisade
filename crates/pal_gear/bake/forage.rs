//! Surfaces of the wild food, metres. The shapes in src/forage.rs say where a point lies on its leaf, berry or cap; veins, spots and gills follow from that.
use super::*;
use pal_gear::forage as shape;
use std::f32::consts::{PI, TAU};

/// Veins of a leaf as 0..1: the midrib, `n` pairs of side veins that lean towards the tip, and the net between them.
fn veins(u: f32, t: f32, n: f32, lean: f32) -> (f32, f32, f32) {
    let rib = smoothstep(0.075 * (1.15 - t), 0.0, u.abs()); let k = (t * n - u.abs() * lean + 0.25 * u.signum()).rem_euclid(1.0); let side = smoothstep(0.075, 0.0, (k - 0.5).abs()) * smoothstep(1.0, 0.75, u.abs()) * smoothstep(0.02, 0.10, t);
    let (a, b, _) = worley2(vec2(u * 9.0, t * n * 2.6), 17); (rib, side, smoothstep(0.10, 0.0, b - a) * (1.0 - side))
}

pub fn apple(p: &PaintPart) -> Look<'static> {
    let back = shape::apple_pose().inverse(); let r = shape::APPLE_R;
    match p.col {
        // yellow ground, red where the sun was, drawn in fine flames from stem to flower; pale dots; russet in the hollow; one bruise
        0xCF3B26 => Look::new(0xD9A93A, 0.30, 0.0).mottle(0.10, 0.020, 3).with(move |s, o| {
            let q = back.transform_point3(s.p); let a = q.z.atan2(q.x); let d = vec2(q.x, q.z).length() / r; let ring = vec2(a.cos(), a.sin());
            let sun = smoothstep(-1.30, 0.05, (a - 0.6).cos() + 0.45 * (fb(q * 30.0, 3, 3) * 2.0 - 1.0)); let flame = fb(vec3(ring.x * 13.0, q.y * 14.0, ring.y * 13.0), 4, 5); let red = hex(0x8E1218).lerp(hex(0xD8301F), smoothstep(0.30, 0.65, flame)); let thin = smoothstep(0.52, 0.72, flame) * 0.35;
            o.col = hex(0xE0B844).lerp(red, sun * (1.0 - thin)); let (w, _, id) = worley2(vec2(a * r * 0.8, q.y) / 0.0085, 23); let dot = smoothstep(0.17, 0.09, w) * (0.4 + 0.6 * id); o.col = o.col.lerp(hex(0xF0D9A0), 0.48 * dot); o.h += 0.00006 * dot;
            let cave = smoothstep(0.50, 0.12, d) * if q.y > 0.0 { 1.0 } else { 0.7 } * smoothstep(0.25, 0.60, fb(vec3(ring.x * 5.0, d * 9.0, ring.y * 5.0), 3, 8) + 0.25 * (0.5 - d)); o.col = o.col.lerp(hex(0x8C6B34), 0.75 * cave); o.rough += 0.35 * cave;
            let b = smoothstep(0.017, 0.010, q.distance(vec3(-0.030, -0.018, 0.052)) + 0.004 * fb(q * 160.0, 2, 9)); o.col = o.col.lerp(hex(0x7A4322), 0.65 * b); o.rough += 0.15 * b; o.h -= 0.0005 * b
        }).light(0.4),
        0x6E4E30 => Look::new(0x5C4128, 0.85, 0.0).mottle(0.40, 0.004, 3).with(|s, o| { let k = fb(vec3(s.p.x * 900.0, s.p.y * 160.0, s.p.z * 900.0), 3, 4); o.col = tint(o.col, 0.35 * (k - 0.5)); o.h += 0.0003 * (k - 0.5) }).light(0.6).dirt(0x1E140C, 0.8),
        _ => { let l = [shape::apple_leaf()]; blade(l.to_vec(), 0x4F7D2E, 0x8DB04E, 9.0, 1.3, 0.55) }
    }
}
/// A green blade: lighter veins on top, paler below, browned at tip and margin; every leaf a little different.
fn blade(l: Vec<shape::Leaf>, dark: u32, pale: u32, n: f32, lean: f32, dry: f32) -> Look<'static> {
    Look::new(dark, 0.55, 0.0).with(move |s, o| {
        let (i, u, t) = shape::nearest(&l, s.p); let up = l[i].at.transform_vector3(Vec3::Y).dot(s.gn) > 0.0; let own = hash2(i as i32, 5, 3); let (rib, side, net) = veins(u, t, n, lean); let v = (rib + 0.7 * side).min(1.0);
        o.col = tint(hex(dark).lerp(hex(pale), 0.25 + 0.35 * t + 0.25 * (own - 0.5) + 0.25 * (fb(s.p * 60.0, 3, 4) - 0.5)), 0.22 * (own - 0.5)); if !up { o.col = o.col.lerp(hex(0xB9C89A), 0.45); o.rough += 0.20 }
        let between = 1.0 - (side * 1.0 + rib).min(1.0); o.col *= 1.0 - 0.10 * between * net; o.col = o.col.lerp(hex(pale) * 1.15, 0.65 * v); o.h += if up { -0.00050 * v - 0.00012 * net } else { 0.0007 * v };
        let rim = smoothstep(0.80, 1.0, u.abs()).max(smoothstep(0.86, 1.0, t)); let e = smoothstep(0.42, 0.75, fb(s.p * 120.0, 3, 6) * 0.6 + 0.4 * rim) * rim * dry; o.col = o.col.lerp(hex(0x8E6A36), 0.8 * e); o.rough += 0.2 * e;
        let (w, _, id) = worley2(vec2(u * 0.02, t * 0.08) / 0.012 + own * 9.0, 41); let hole = if id > 0.90 { smoothstep(0.30, 0.20, w) } else { 0.0 } * dry; o.col = o.col.lerp(hex(0x6B4E28), hole)
    }).light(0.7)
}

/// Full and picked bush alike.
pub fn saltberry(p: &PaintPart) -> Look<'static> {
    let b = shape::bush();
    match p.col {
        0x8E4C3A => Look::new(0x8A4334, 0.62, 0.0).mottle(0.30, 0.012, 3).with(|s, o| { let k = fb(vec3(s.p.x * 300.0, s.p.y * 60.0, s.p.z * 300.0), 3, 4); o.col = o.col.lerp(hex(0x5A5A34), smoothstep(0.10, 0.0, s.p.y) * 0.5); o.col = tint(o.col, 0.25 * (k - 0.5)); o.h += 0.0002 * (k - 0.5) }).light(0.7).dirt(0x24140E, 0.8),
        // thick and waxy, with a grey bloom; red towards foot and margin; salt dried on it in small crystals
        0x7F9C72 => { let l = b.leaves; Look::new(0x6B8E62, 0.42, 0.0).with(move |s, o| {
            let (i, u, t) = shape::nearest(&l, s.p); let own = hash2(i as i32, 5, 3); let up = l[i].at.transform_vector3(Vec3::Y).dot(s.gn) > 0.0; let rib = smoothstep(0.10, 0.0, u.abs()) * (1.0 - t); let n = fb(s.p * 70.0, 3, 4);
            o.col = tint(hex(0x4F7A4E).lerp(hex(0x8FB07E), 0.20 + 0.45 * t + 0.35 * (n - 0.5)), 0.25 * (own - 0.5)); if !up { o.col = o.col.lerp(hex(0xA9BC98), 0.45) } o.col = o.col.lerp(hex(0xB4C99C), 0.55 * rib); o.h -= 0.0006 * rib * if up { 1.0 } else { -1.0 };
            let blush = (smoothstep(0.70, 1.0, u.abs()) * 0.7).max(smoothstep(0.28, 0.02, t)).max(smoothstep(0.90, 1.0, t)) * smoothstep(0.25, 0.60, n + 0.4 * own); o.col = o.col.lerp(hex(0xA8503C), 0.62 * blush); let bloom = smoothstep(0.48, 0.70, fb(s.p * 38.0, 4, 9)) * if up { 1.0 } else { 0.4 }; o.col = o.col.lerp(hex(0xC4D2C4), 0.32 * bloom); o.rough += 0.25 * bloom;
            let (w, _, id) = worley2(vec2(u * 12.0, t * 34.0) + own * 31.0, 7); let salt = if id > 0.80 && up { smoothstep(0.26, 0.14, w) } else { 0.0 }; o.col = o.col.lerp(hex(0xF2F4EE), 0.80 * salt); o.h += 0.00025 * salt
        }).light(0.6) }
        // glassy skin with the light in it, seams from pole to pole, a dark star where the flower sat, bloom where nobody touched it
        _ => { let v = b.berries; Look::new(0xE2553F, 0.20, 0.0).with(move |s, o| {
            let mut best = (f32::MAX, 0usize); for (i, (c, r, _)) in v.iter().enumerate() { let d = (s.p.distance(*c) - r).abs(); if d < best.0 { best = (d, i) } } let (c, r, ripe) = v[best.1]; let q = (s.p - c) / r; let a = q.z.atan2(q.x); let lat = q.y;
            o.col = hex(0xF08A52).lerp(hex(0xC92A2E), smoothstep(0.05, 0.65, ripe + 0.25 * lat)); let seam = smoothstep(0.90, 1.0, (a * 4.0 + best.1 as f32).cos().abs()) * (1.0 - lat * lat).max(0.0); o.col = o.col.lerp(hex(0xF7A985), 0.14 * seam); o.h -= 0.00020 * seam;
            let d = (1.0 - lat).max(0.0).sqrt(); let star = smoothstep(0.05, -0.05, d - 0.20 - 0.16 * (a * 5.0).cos()); o.col = o.col.lerp(hex(0x4A1E18), 0.85 * star); o.rough += 0.5 * star; let bloom = smoothstep(0.45, 0.75, fb(s.p * 90.0, 3, 9) + 0.18 * lat) * (1.0 - star); o.col = o.col.lerp(hex(0xF3CDC0), 0.35 * bloom); o.rough += 0.30 * bloom
        }).light(0.4) }
    }
}

/// Place on the mushroom a point belongs to: in its own space, height and radius of it.
fn cap_at(p: Vec3, cap: bool) -> (Vec3, f32, f32, u32) {
    let mut best = (f32::MAX, (Vec3::ZERO, 1.0, 1.0, 0)); for (at, h, r, seed) in shape::caps() { let q = if cap { at * shape::tip() } else { at }.inverse().transform_point3(p); let e = vec2(q.x, q.z).length() / r; let d = if cap { (q.y - h * shape::dome(e.min(1.0))).abs().min((q.y - h * 0.82).abs()) + (e - 1.0).max(0.0) * r } else { (e - 0.45).max(0.0) * r + (q.y - h).max(0.0) }; if d < best.0 { best = (d, (q, h, r, seed)) } } best.1
}
pub fn tincap(p: &PaintPart) -> Look<'static> {
    match p.col {
        // skin that shines like old tin, rusting from the rim inwards, warts left from the veil, fibres from the middle outwards
        0x9DAEB6 => Look::new(0x93A5AE, 0.34, 0.25).with(|s, o| {
            let (q, h, r, seed) = cap_at(s.p, true); let a = q.z.atan2(q.x); let d = vec2(q.x, q.z).length() / r; let ring = vec2(a.cos(), a.sin()); let far = q.y < h * 0.80 && d < 0.95;
            o.col = hex(0xB4C2C8).lerp(hex(0x6F848F), smoothstep(0.0, 0.85, d + 0.20 * (fb(q * 50.0, 3, seed) - 0.5))); let fibre = fb(vec3(ring.x * 34.0, d * 3.0, ring.y * 34.0), 4, seed + 1); o.col = tint(o.col, 0.30 * (fibre - 0.5)); o.h += 0.00016 * (fibre - 0.5) * d;
            let rust = smoothstep(0.62, 0.98, d + 0.34 * (fb(vec3(ring.x * 7.0, d * 5.0, ring.y * 7.0), 4, seed + 2) - 0.5)); o.col = o.col.lerp(hex(0xA6532C).lerp(hex(0x6E3420), fb(q * 120.0, 3, seed + 3)), 0.90 * rust); o.rough = lerp(o.rough, 0.72, rust); o.metal *= 1.0 - rust;
            let (w, _, id) = worley2(vec2(q.x, q.z) / (r * 0.24), 50 + seed); let wart = if id > 0.42 && !far { smoothstep(0.34, 0.24, w + 0.10 * (fb(q * 260.0, 2, 4) - 0.5)) * smoothstep(0.98, 0.70, d) } else { 0.0 }; o.col = o.col.lerp(hex(0xEAE2CC), 0.92 * wart); o.rough = lerp(o.rough, 0.85, wart); o.metal *= 1.0 - wart; o.h += 0.0011 * wart
        }).light(0.6),
        // gills: two lengths, dark between them
        0xB9916F => Look::new(0xB9916F, 0.80, 0.0).with(|s, o| { let (q, _, r, _) = cap_at(s.p, true); let a = q.z.atan2(q.x); let d = vec2(q.x, q.z).length() / r; let k = |n: f32| (a / TAU * n).rem_euclid(1.0); let long = 1.0 - (k(38.0) - 0.5).abs() * 2.0; let short = (1.0 - ((k(38.0) + 0.5).rem_euclid(1.0) - 0.5).abs() * 2.0) * smoothstep(0.55, 0.65, d); let g = smoothstep(0.45, 0.85, long.max(short)); o.col = hex(0x5E4130).lerp(hex(0xD9B894), g); o.h += 0.0009 * g }).light(0.4).dirt(0x2A1A12, 0.7),
        // stalk and skirt: silky threads, soil at the foot
        _ => Look::new(0xE4D7BC, 0.78, 0.0).mottle(0.14, 0.012, 3).with(|s, o| { let (q, h, _, seed) = cap_at(s.p, false); let a = q.z.atan2(q.x); let t = fb(vec3(a.cos() * 26.0, q.y * 24.0, a.sin() * 26.0), 4, seed); o.col = tint(o.col, 0.34 * (t - 0.5)); o.h += 0.0004 * (t - 0.5); let low = smoothstep(0.26, 0.0, q.y / h + 0.22 * (fb(q * 90.0, 3, 8) - 0.5)); o.col = o.col.lerp(hex(0x5E4630), 0.75 * low); let scale = smoothstep(0.60, 0.72, fb(vec3(q.x * 120.0, q.y * 60.0, q.z * 120.0), 2, 12)) * smoothstep(0.55, 0.20, q.y / h); o.col = o.col.lerp(hex(0xA98A62), 0.5 * scale); o.ao = lerp(o.ao, 1.0, 0.55) /* thin flesh lets light through */ }).light(0.7).dirt(0x8A745A, 0.45),
    }
}

pub fn cabbage(p: &PaintPart) -> Look<'static> {
    let (wrap, open) = shape::cabbage_leaves();
    match p.col { 0xA9C676 => wax(wrap, 0x9DBD66, 0xDCE8AE, 6.0, 0.10), 0x6F9C63 => wax(open, 0x568551, 0xBAD09A, 7.0, 0.60),
        _ => Look::new(0xCFE09A, 0.50, 0.0).mottle(0.20, 0.030, 3).with(|s, o| { let q = s.p - Vec3::Y * shape::HEAD.1; let a = q.z.atan2(q.x); let k = ((a * 5.0 + 2.2 * fb(q * 12.0, 3, 2)) / PI).rem_euclid(1.0); let v = smoothstep(0.07, 0.0, (k - 0.5).abs()); o.col = o.col.lerp(hex(0xF0F4CE), 0.55 * v); o.h += 0.0008 * v; if s.p.y < 0.05 { o.col = o.col.lerp(hex(0xB9A878), 0.6) } }).light(0.7) }
}
/// Cabbage leaf: thick white rib that forks, blistered between the veins, blue-grey wax that has been rubbed off in places, caterpillar holes in the old leaves.
fn wax(l: Vec<shape::Leaf>, dark: u32, pale: u32, n: f32, old: f32) -> Look<'static> {
    Look::new(dark, 0.55, 0.0).with(move |s, o| {
        let (i, u, t) = shape::nearest(&l, s.p); let own = hash2(i as i32, 5, 3); let up = l[i].at.transform_vector3(Vec3::Y).dot(s.gn) > 0.0; let (_, side, net) = veins(u, t, n, 1.9); let rib = smoothstep(0.17 * (1.12 - t), 0.05 * (1.12 - t), u.abs()); let v = rib.max(0.8 * side);
        o.col = tint(hex(dark).lerp(hex(pale), 0.45 * (1.0 - t) + 0.40 * (fb(s.p * 24.0, 3, 4) - 0.5)), 0.20 * (own - 0.5)); o.col = o.col.lerp(hex(0xEDF1CF), 0.80 * v).lerp(hex(pale), 0.40 * net * (1.0 - v)); o.h += if up { -0.0008 * v + 0.0006 * (1.0 - net) * (1.0 - v) } else { 0.0016 * v };
        let bloom = smoothstep(0.35, 0.62, fb(s.p * 21.0, 4, 9)) * (1.0 - 0.6 * v); o.col = o.col.lerp(hex(0xA9C0BC), (0.18 + 0.26 * old) * bloom); o.rough += 0.18 * bloom;
        let rim = smoothstep(0.84, 1.0, u.abs()).max(smoothstep(0.90, 1.0, t)); let e = rim * smoothstep(0.40, 0.62, fb(s.p * 60.0, 3, 6)) * old; o.col = o.col.lerp(hex(0xA88A4A), 0.8 * e);
        let (w, _, id) = worley2(vec2(u * 6.0, t * 12.0) + own * 17.0, 41); let hole = if id > 0.95 { smoothstep(0.30, 0.22, w) } else { 0.0 } * (old * 1.6).min(1.0) * (1.0 - rib); let edge = if id > 0.95 { smoothstep(0.42, 0.30, w) } else { 0.0 } * (old * 1.6).min(1.0) * (1.0 - rib); o.col = o.col.lerp(hex(0xB79B5C), 0.7 * edge).lerp(hex(0x2C3A20), 0.85 * hole); o.h -= 0.0010 * hole
    }).light(0.6)
}
