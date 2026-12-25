//! The second way into the vault under the dish: stair, recorders' room, passage, lookout. Part of the mesh `east/dish_base`.
//! The ground is cut away for it in `r_east.rs` (`cut`): change both together.
use super::*;

/// Second way into the vault: a stair down inside the plinth, the recorders' room, a passage to the lip of the terraces. What one sees from above is a limestone promenade to a lookout; its paving is the roof.
/// The ground under it is cut away in r_east.rs (`cut`).
pub(super) fn passage(k: &mut K) { let hi = k.lod == 0; let bx = |k: &mut K, x: (f32, f32), y: (f32, f32), z: (f32, f32), solid: bool, p: S| { let (c, d) = (vec3(x.0 + x.1, y.0 + y.1, z.0 + z.1) * 0.5, vec3(x.1 - x.0, y.1 - y.0, z.1 - z.0)); k.b(c, d, 0.0, p); if solid && k.lod == 0 { k.sb(c, d) } };
    // stair, 16 steps
    let n = if hi { 16 } else { 5 }; for i in 0..n { let f = i as f32 / n as f32; let y = lerp(0.14, -3.3, f); k.b(vec3(-8.55 - (f + 0.5 / n as f32) * 5.0, y - 0.3, 0.0), vec3(5.0 / n as f32 + 0.01, 0.6, 2.5), 0.0, LIME_D) } if hi { k.sramp(vec3(-8.4, 0.14, 0.0), vec3(-13.6, -3.3, 0.0), 2.5, 0.3); k.beam(vec3(-8.7, 1.05, 1.18), vec3(-13.4, -2.35, 1.18), 0.06, 0.06, 0.0, AMBER) }
    k.at(ry(-DISH_YAW), |k| {
        // recorders' room
        let (y0, y1) = (-3.3f32, -0.36f32); bx(k, (12.6, 21.8), (y0 - 0.25, y0), (-9.5, -1.7), true, LIME_D); let w = (y0 - 0.2, y1 + 0.05);
        bx(k, (12.8, 13.1), w, (-9.5, -4.75), true, LIME); bx(k, (12.8, 21.8), w, (-9.5, -9.2), true, LIME); bx(k, (12.8, 21.8), w, (-2.0, -1.7), true, LIME); bx(k, (21.5, 21.8), w, (-9.5, -8.2), true, LIME); bx(k, (21.5, 21.8), w, (-5.8, -1.7), true, LIME); bx(k, (21.5, 21.8), (y0 + 2.45, w.1), (-8.2, -5.8), true, BOOT);
        bx(k, (12.75, 24.6), (y1, 0.04), (-5.2, 0.4), true, LIME); bx(k, (11.0, 24.6), (y1, 0.04), (-12.4, -5.2), true, LIME); for x in [15.6f32, 19.4] { k.c(vec3(x, y1 - 0.1, -5.4), 0.2, 0.12, 0.16, 10, 0.0, AMBER); k.ball(vec3(x, y1 - 0.2, -5.4), 0.12, 8, LAMP) }
        // passage: ten metres under the lookout, then the cut
        let e = |x: f32, y: f32, z: f32| vec3(x, y, z); { let (a, b) = (21.5f32, 31.4f32); let (fa, fb) = (low(a), low(b)); prism(k, [e(a, fa + 2.85, -8.4), e(a, fa + 2.85, -5.6), e(b, fb + 2.85, -5.6), e(b, fb + 2.85, -8.4)], 0.25, LINING.k(1.1));
            for z in [-8.35f32, -5.65] { bx(k, (a, b), (fb - 0.3, fa + 2.75), (z - 0.15, z + 0.15), true, LIME); let c = if z < -7.0 { z + 0.16 } else { z - 0.16 }; k.beam(e(a, fa + 1.1, c), e(b, fb + 1.1, c), 0.03, 0.14, 0.0, PINK) } k.c(vec3(26.4, -1.14, -7.0), 0.16, 0.1, 0.14, 10, 0.0, AMBER); k.ball(vec3(26.4, -1.2, -7.0), 0.1, 8, LAMP) }
        for q in [21.5f32, 31.0, 40.0, 51.0, 58.0].windows(2) { let (a, b) = (q[0], q[1]); let (fa, fb) = (low(a), low(b)); prism(k, [e(a, fa, -8.6), e(a, fa, -5.4), e(b, fb, -5.4), e(b, fb, -8.6)], 0.25, LIME_D); if hi { k.sramp(e(a, fa, -7.0), e(b, fb, -7.0), 3.2, 0.25) } }
        // lookout over the door
        bx(k, (24.6, 31.4), (-0.36, 0.04), (-10.4, -3.6), true, LIME); for z in [-10.4f32, -3.6] { bx(k, (24.6, 31.4), (-0.3, 0.2), (z - 0.16, z + 0.16), false, LIME_D) }
        bx(k, (31.0, 31.4), (-4.2, 1.1), (-10.4, -8.2), true, LIME); bx(k, (31.0, 31.4), (-4.2, 1.1), (-5.8, -3.6), true, LIME); bx(k, (31.0, 31.4), (-1.3, 1.1), (-8.2, -5.8), true, LIME); bx(k, (30.9, 31.5), (1.1, 1.22), (-10.6, -3.4), false, LIME_D);
        for z in [-8.2f32, -5.8] { bx(k, (30.92, 31.5), (low(31.0), -1.24), (z - 0.09, z + 0.09), false, BOOT) } bx(k, (30.92, 31.5), (-1.38, -1.2), (-8.29, -5.71), false, BOOT);
        // side stair from the cut up to the lawn
        let n = if hi { 17 } else { 5 }; for i in 0..n { let f = (i + 1) as f32 / n as f32; let y = lerp(low(37.0), 0.04, f); bx(k, (35.9, 38.1), (y - 0.7, y), (-8.6 - f * 6.0, -8.6 - (f - 1.0 / n as f32) * 6.0), false, if i % 2 == 0 { LIME_D } else { LIME }) } if hi { k.sramp(vec3(37.0, low(37.0), -8.5), vec3(37.0, 0.04, -14.6), 2.2, 0.3) }
        for x in [35.25f32, 38.75] { bx(k, (x - 0.65, x + 0.65), (-4.5, 0.5), (-14.6, -9.9), true, LIME); bx(k, (x - 0.72, x + 0.72), (0.5, 0.62), (-14.7, -9.9), false, LIME_D) }
        // broad walls of the cut, stepping down with the hill
        for (a, b, y) in [(31.4f32, 36.0f32, 0.5f32), (36.0, 40.5, 0.5), (40.5, 46.0, 0.05), (46.0, 52.0, -0.95), (52.0, 57.5, -1.85)] { for z in [-1.0f32, 1.0] { let (a, b) = if z < 0.0 && a == 31.4 { (a, 35.9) } else if z < 0.0 && a == 36.0 { (38.1, b) } else { (a, b) }; bx(k, (a, b), (low(b) - 0.5, y), (-7.0 + z * 2.25 - 0.65, -7.0 + z * 2.25 + 0.65), true, LIME); bx(k, (a - 0.05, b + 0.05), (y, y + 0.12), (-7.0 + z * 2.25 - 0.72, -7.0 + z * 2.25 + 0.72), false, LIME_D) } }
        if hi { // seams of the paving; a seat; the sight on the parapet: a brass bar that points at the wreck
            for i in 1..8 { let x = 11.8 + i as f32 * 2.35; bx(k, (x, x + 0.05), (0.03, 0.052), (-10.2, -3.8), false, LIME_D.k(0.95)) } bx(k, (27.2, 27.8), (0.04, 0.46), (-8.6, -5.4), true, LIME_D); k.at(t(31.2, 1.3, -7.0) * ry(-2.998), |k| { k.c(vec3(0.0, 0.0, 0.0), 0.09, 0.07, 0.16, 10, 0.0, AMBER); k.b(vec3(0.0, 0.1, 0.0), vec3(0.05, 0.05, 0.8), 0.0, AMBER); for z in [-0.36f32, 0.36] { k.b(vec3(0.0, 0.17, z), vec3(0.02, 0.1, 0.02), 0.0, STEEL) } });
            // four recorders: paper drum behind glass, a curve in ink; the last one has run to the end of its paper
            for i in 0..4 { k.at(t(14.9 + i as f32 * 1.55, y0, -8.75) * ry(PI), |k| { k.b(vec3(0.0, 0.5, 0.0), vec3(1.3, 1.0, 0.7), 0.03, BOOT); k.sb(vec3(0.0, 0.7, 0.0), vec3(1.3, 1.4, 0.7)); k.b(vec3(0.0, 1.02, 0.0), vec3(1.36, 0.05, 0.76), 0.01, HULL); k.rod(vec3(-0.5, 1.26, 0.05), vec3(0.5, 1.26, 0.05), 0.2, 14, s(Mat::Flat, 0xF5EEDC)); for x in [-0.55f32, 0.55] { k.b(vec3(x, 1.24, 0.05), vec3(0.05, 0.46, 0.46), 0.0, AMBER) }
                let p: Vec<Vec2> = (0..15).map(|j| { let q = j as f32 / 14.0; vec2(-0.46 + 0.92 * q, 0.05 * (q * (9.0 + 3.0 * i as f32) + i as f32).sin() * if i == 3 { 1.0 - q } else { 1.0 }) }).collect(); k.line(&p, 0.014, 0.004, t(0.0, 1.27, -0.153) * ry(PI), CORAL); k.beam(vec3(0.3, 1.52, 0.2), vec3(0.3, 1.36, -0.12), 0.02, 0.02, 0.0, STEEL); for j in 0..3 { k.rod(vec3(-0.35 + j as f32 * 0.35, 0.62, -0.35), vec3(-0.35 + j as f32 * 0.35, 0.62, -0.39), 0.06, 10, if j == 1 { CORAL } else { HULL }) } }) } } }) }
