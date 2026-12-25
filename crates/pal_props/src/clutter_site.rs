//! Mid-size place-makers: silo, windpump, greenhouse, fountain, surveyor statue.
use super::landmarks::*;
use super::util::*;
use super::{px, Prop};
use pal_core::math::{fbm3, lerp, sdf, Rng};
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[px("silo", silo, 7.5, 1.2, true, false), px("windpump", windpump, 5.5, 1.0, true, false), px("greenhouse", greenhouse, 4.5, 1.2, true, false), px("fountain", fountain, 3.2, 0.7, true, false), px("statue_surveyor", statue, 3.2, 0.7, true, false)];

fn silo(k: &mut K) {
    let sheet = s(Mat::Corrugated, 0xC3CCCE); let r = 2.75; let u = Vec3::Y;
    k.c(vec3(0.0, -0.5, 0.0), 3.2, 3.1, 0.95, 20, 0.08, CONC); k.sc(vec3(0.0, -0.5, 0.0), 3.12, 0.95);
    // rings of curved sheets with raised laps; oxblood seed-company band
    for i in 0..6 { let y = 0.45 + i as f32 * 1.92; let p = if i == 4 { OXBLOOD.mat(Mat::Corrugated) } else { sheet.k(1.0 - 0.05 * (i % 2) as f32) }; k.lathe(Vec3::ZERO, &[(r + 0.03, y), (r, y + 0.1), (r, y + 1.86), (r - 0.04, y + 1.92)], 28, p); k.ring(vec3(0.0, y + 0.03, 0.0), r + 0.03, 0.045, 28, STEEL) }
    let lap = if k.hi() { 14 } else { 7 }; k.around(lap, |k, i| if k.lod < 2 { k.b(vec3(r + 0.02, 6.1, 0.0), vec3(0.07, 11.4, 0.13), 0.0, sheet.k(0.86)); if k.hi() { for j in 0..6 { k.bolt(vec3(r + 0.055, 1.0 + j as f32 * 1.92 + (i % 2) as f32 * 0.4, 0.0), Vec3::X, 0.035, STEEL) } } });
    k.sc(vec3(0.0, 0.4, 0.0), r + 0.03, 11.6);
    // ribbed cone roof, cap, vent
    k.lathe(Vec3::ZERO, &[(r - 0.1, 11.9), (r + 0.24, 11.93), (r + 0.24, 12.05), (0.75, 13.5), (0.62, 13.55), (0.62, 13.95), (0.8, 13.98), (0.8, 14.06), (0.0, 14.4)], 28, s(Mat::MetalPainted, 0xE9DDC3)); k.around(14, |k, _| k.beam(vec3(r + 0.2, 12.1, 0.0), vec3(0.72, 13.56, 0.0), 0.09, 0.07, 0.0, CREAM.k(0.85))); k.sc(vec3(0.0, 12.0, 0.0), r + 0.2, 0.12); k.sc(vec3(0.0, 12.12, 0.0), 1.9, 0.6); k.sc(vec3(0.0, 12.7, 0.0), 1.0, 1.4);
    // sign: four seeds in a row over the name
    if k.lod < 2 { let hi = k.hi(); k.put(wrap(lettering("DUNNOCK", 0.95, 0.075, 1.3, hi).at(u * 9.05), r + 0.03), s(Mat::MetalPainted, 0xE3BE63)); for j in 0..4 { let a = -PI * 0.5 + (j as f32 - 1.5) * 0.2; k.at(pol(a) * t(r + 0.02, 7.55, 0.0) * rz(-PI * 0.5), |k| k.c(Vec3::ZERO, 0.2, 0.18, 0.06, 10, 0.02, s(Mat::MetalPainted, 0xE3BE63))) } }
    // hopper hatch, plate
    k.at(t(0.0, 0.0, -r), |k| { k.b(vec3(0.0, 1.45, -0.05), vec3(1.5, 2.1, 0.3), 0.04, STEEL); k.ex(&clipped(1.15, 1.75, 0.25), 0.1, 0.02, t(0.0, 1.45, -0.22), OXBLOOD); for y in [0.95, 1.95] { k.b(vec3(0.5, y, -0.29), vec3(0.24, 0.09, 0.06), 0.01, INK) } k.rod(vec3(-0.42, 1.2, -0.33), vec3(-0.42, 1.7, -0.33), 0.03, 7, AMBER); k.b(vec3(0.0, 0.2, -0.5), vec3(1.6, 0.4, 0.8), 0.05, CONC); k.sb(vec3(0.0, 0.8, -0.2), vec3(1.6, 1.9, 0.5)); plate(k, vec3(1.25, 1.9, 0.02), "F 9") });
    // caged ladder on +X
    k.at(t(r + 0.28, 0.0, 0.0), |k| { for z in [-0.24, 0.24] { k.b(vec3(0.0, 6.6, z), vec3(0.06, 12.4, 0.06), 0.0, INK) } if k.lod < 2 { for i in 0..if k.hi() { 40 } else { 14 } { let y = 0.6 + i as f32 * if k.hi() { 0.3 } else { 0.86 }; k.b(vec3(0.0, y, 0.0), vec3(0.04, 0.04, 0.46), 0.0, STEEL) } for i in 0..7 { let y = 2.8 + i as f32 * 1.6; k.b(vec3(-0.15, y, 0.0), vec3(0.34, 0.05, 0.5), 0.0, INK); let p: Vec<Vec3> = (0..=6).map(|j| { let a = -PI * 0.5 + j as f32 / 6.0 * PI; vec3(a.cos() * 0.6, y, a.sin() * 0.36) }).collect(); for w in p.windows(2) { k.beam(w[0], w[1], 0.05, 0.05, 0.0, AMBER) } } for z in [-0.26, 0.0, 0.26f32] { k.b(vec3(0.6 * (1.0 - (z / 0.37).powi(2)).max(0.0).sqrt(), 7.6, z), vec3(0.035, 9.7, 0.035), 0.0, AMBER) } } });
    // filling pipe with a clipped receiving hopper on -X
    let px_ = -(r + 0.75); k.pipe(&[vec3(px_, 0.7, 0.4), vec3(px_, 13.0, 0.4), vec3(-0.9, 13.75, 0.1)], 0.7, 0.19, 12, TEAL); k.sb(vec3(px_, 6.4, 0.4), vec3(0.4, 12.8, 0.4)); for y in [3.2, 6.4, 9.6] { k.b(vec3(px_ + 0.4, y, 0.36), vec3(0.8, 0.12, 0.2), 0.02, INK); k.c(vec3(px_, y - 0.1, 0.4), 0.25, 0.25, 0.2, 12, 0.02, INK) } k.bands(vec3(px_, 1.35, 0.4), vec3(px_, 2.75, 0.4), 0.2, 12); k.b(vec3(px_, 0.5, 0.4), vec3(1.0, 1.0, 1.0), 0.06, TEAL); k.b(vec3(px_, 0.3, -0.45), vec3(0.95, 0.75, 0.8), 0.05, STEEL); k.sb(vec3(px_, 0.45, 0.1), vec3(1.0, 1.1, 1.8));
}

fn windpump(k: &mut K) {
    let leg = |i: usize, y: f32| { let f = lerp(0.95, 0.2, y / 8.7); let a = i as f32 * PI * 0.5 + PI * 0.25; at_ang(a, f * 1.4, y) };
    for i in 0..4 { k.b(leg(i, 0.0), vec3(0.5, 0.5, 0.5), 0.06, CONC); sbeam(k, leg(i, 0.1), leg(i, 8.7), 0.13, 0.13, 0.015, GALV); let j = (i + 1) % 4; let ys = [0.5, 2.6, 4.5, 6.1, 7.4]; for (n, w) in ys.windows(2).enumerate() { k.beam(leg(i, w[1]), leg(j, w[1]), 0.08, 0.08, 0.0, GALV); if k.lod < 2 { k.rod(leg(i, w[0]), leg(j, w[1]), 0.022, 5, if n % 2 == 0 { STEEL } else { GALV }); k.rod(leg(j, w[0]), leg(i, w[1]), 0.022, 5, STEEL) } } }
    for y in [1.0, 3.4] { k.rod(vec3(0.0, y - 1.0, 0.0), vec3(0.0, y + 2.2, 0.0), 0.045, 7, CORAL) } k.rod(vec3(0.0, 5.0, 0.0), vec3(0.0, 8.9, 0.0), 0.04, 6, STEEL); k.c(vec3(0.0, -0.1, 0.0), 0.3, 0.26, 0.5, 12, 0.04, CONC); k.c(vec3(0.0, 0.4, 0.0), 0.15, 0.13, 0.7, 12, 0.03, TEAL); k.sc(vec3(0.0, -0.1, 0.0), 0.3, 1.2);
    // work platform
    deck(k, vec3(0.0, 6.9, 0.0), vec2(1.7, 1.7), 0.1, TIMBER_G.mat(Mat::WoodPlanks)); if k.hi() { for z in [-0.6, -0.2, 0.2, 0.6] { k.b(vec3(z, 6.91, 0.0), vec3(0.36, 0.05, 1.74), 0.01, TIMBER) } }
    // ladder up to a hatch in the platform: two rails from the ground, lying on the cross beams of the tower, rungs between them
    let on_face = |x: f32, y: f32| { let p = leg(0, y).lerp(leg(1, y), 0.5); vec3(x, y, p.z + 0.055) };
    if k.lod < 2 { for x in [-0.2f32, 0.2] { k.beam(on_face(x, -0.1), on_face(x, 6.85), 0.035, 0.055, 0.0, STEEL) } k.b(vec3(0.0, 6.955, 0.46), vec3(0.56, 0.02, 0.50), 0.0, TIMBER_D) }
    for i in 0..if k.hi() { 20 } else { 0 } { let y = 0.35 + i as f32 * 0.33; k.b(on_face(0.0, y), vec3(0.4, 0.032, 0.032), 0.0, STEEL) }
    // head and tail
    k.c(vec3(0.0, 8.6, 0.0), 0.24, 0.2, 0.4, 10, 0.03, INK); k.b(vec3(0.0, 9.2, -0.05), vec3(0.42, 0.5, 0.95), 0.07, CORAL); k.sb(vec3(0.0, 9.1, 0.0), vec3(0.5, 0.9, 1.0)); k.ex(&[vec2(-0.26, 0.0), vec2(0.26, 0.0), vec2(0.0, 0.2)], 0.95, 0.02, t(0.0, 9.44, -0.05), INK);
    k.beam(vec3(0.0, 9.25, 0.4), vec3(0.0, 9.35, 2.3), 0.09, 0.12, 0.01, GALV); k.beam(vec3(0.0, 8.8, 0.3), vec3(0.0, 9.1, 1.9), 0.06, 0.06, 0.0, GALV); k.at(t(0.0, 9.35, 2.65) * ry(PI * 0.5), |k| { let q = [vec2(-0.85, -0.35), vec2(0.75, -0.62), vec2(0.75, 0.62), vec2(-0.45, 0.62), vec2(-0.85, 0.3)].map(|v| vec2(-v.x, v.y)); k.ex(&q, 0.05, 0.012, Mat4::IDENTITY, CREAM); for z in [-0.03, 0.03] { k.b(vec3(0.0, 0.0, z), vec3(1.5, 0.08, 0.03), 0.0, INK); k.b(vec3(-0.45, 0.0, z), vec3(0.28, 1.1, 0.03), 0.0, CORAL) } }); k.sb(vec3(0.0, 9.35, 1.95), vec3(0.12, 1.2, 2.3));
    // rotor: 14 clipped, pitched vanes on two hoops
    k.at(t(0.0, 9.22, -0.78), |k| { k.rod(vec3(0.0, 0.0, 0.4), vec3(0.0, 0.0, -0.1), 0.07, 8, INK); k.at(rx(-PI * 0.5), |k| { k.c(vec3(0.0, -0.08, 0.0), 0.22, 0.14, 0.26, 12, 0.03, AMBER); for q in [0.75, 1.5] { k.ring(vec3(0.0, -0.03, 0.0), q, 0.022, 28, STEEL) } });
        let n = 14; for i in 0..n { k.at(rz(i as f32 / n as f32 * TAU), |k| { if i % 2 == 0 { k.b(vec3(0.0, 0.8, 0.05), vec3(0.04, 1.5, 0.04), 0.0, STEEL) } let v = [vec2(-0.13, 0.55), vec2(0.13, 0.55), vec2(0.3, 1.72), vec2(0.16, 1.88), vec2(-0.3, 1.88)]; let m = t(0.0, 0.0, 0.0) * ry(0.5); k.ex(&v, 0.025, 0.006, m, if i % 7 == 3 { CORAL } else { GALV }) }) } }); k.sb(vec3(0.0, 9.22, -0.8), vec3(2.7, 2.7, 0.16));
    // stock tank fed by the pump
    k.at(t(2.35, 0.0, 0.3), |k| { k.lathe(Vec3::ZERO, &[(1.02, -0.15), (1.02, 0.6), (1.08, 0.64), (1.08, 0.7), (0.96, 0.7), (0.95, 0.1)], 20, s(Mat::Corrugated, 0xB9C4C6)); k.c(vec3(0.0, 0.0, 0.0), 0.96, 0.96, 0.52, 20, 0.0, s(Mat::Glass, 0x3E9FA0)); k.ring(vec3(0.0, 0.25, 0.0), 1.03, 0.025, 20, STEEL); k.sc(vec3(0.0, -0.1, 0.0), 1.05, 0.72) }); k.pipe(&[vec3(0.1, 0.95, 0.0), vec3(1.5, 0.95, 0.2), vec3(1.7, 0.75, 0.25)], 0.12, 0.05, 8, STEEL);
}

fn greenhouse(k: &mut K) {
    let fr = s(Mat::WoodPainted, 0xF1ECE0); let pane = s(Mat::Glass, 0xBFE3E0); let brick = s(Mat::Brick, 0xFFF0E4); let (w, d, h0, h1, top) = (2.5, 3.0, 0.65, 2.3, 3.55); let u = Vec3::Y; let dw = 0.65;
    // slab, dwarf walls, coping
    k.b(vec3(0.0, -0.13, 0.0), vec3(5.2, 0.3, 6.2), 0.03, TRIM); k.sb(vec3(0.0, -0.13, 0.0), vec3(5.2, 0.3, 6.2));
    let walls = [(vec3(-w, h0 * 0.5, 0.0), vec3(0.22, h0, d * 2.0 + 0.22)), (vec3(w, h0 * 0.5, 0.0), vec3(0.22, h0, d * 2.0 + 0.22)), (vec3(0.0, h0 * 0.5, d), vec3(w * 2.0 - 0.22, h0, 0.22)), (vec3(-(w + dw) * 0.5, h0 * 0.5, -d), vec3(w - dw, h0, 0.22)), (vec3((w + dw) * 0.5, h0 * 0.5, -d), vec3(w - dw, h0, 0.22))];
    for (c, z) in walls { k.b(c, z, 0.02, brick); k.b(vec3(c.x, h0 + 0.03, c.z), vec3(z.x + 0.08, 0.08, z.z + 0.08), 0.02, TRIM); k.sb(vec3(c.x, h1 * 0.5, c.z), vec3(z.x.max(0.12), h1, z.z.max(0.12))) }
    // side walls and roof share the same bay rhythm
    let n = 6; for q in [-1.0, 1.0] { let x = w * q; k.beam(vec3(x, h1, -d), vec3(x, h1, d), 0.14, 0.14, 0.02, fr); let nr = vec3((top - h1) * q, w, 0.0).normalize();
        for i in 0..=n { let z = lerp(-d, d, i as f32 / n as f32); let e = i == 0 || i == n; let g = if e { 0.14 } else { 0.07 }; k.b(vec3(x, (h0 + h1) * 0.5, z), vec3(g, h1 - h0, g), 0.0, fr); k.beam(vec3(x, h1, z), vec3(0.0, top, z), g, 0.09, 0.0, fr);
            if i < n { let zc = z + d / n as f32; let l = d * 2.0 / n as f32 - 0.05; k.b(vec3(x, (h0 + h1) * 0.5, zc), vec3(0.025, h1 - h0, l), 0.0, pane); let open = q > 0.0 && (i == 1 || i == 4) || q < 0.0 && i == 2; let (a, b) = (vec3(x, h1, zc) + nr * 0.01, vec3(0.0, top, zc) + nr * 0.01); k.beam(a, a.lerp(b, if open { 0.62 } else { 1.0 }), l, 0.025, 0.0, pane);
                if open { let p = a.lerp(b, 0.98) + nr * 0.06; let dn = (a - b).normalize(); let tip = p + Quat::from_rotation_z(0.5 * q) * dn * 1.05; k.beam(p, tip, l, 0.03, 0.0, pane); for zz in [-l * 0.5, l * 0.5] { k.beam(p + Vec3::Z * zz, tip + Vec3::Z * zz, 0.05, 0.05, 0.0, fr) } k.beam(tip - Vec3::Z * l * 0.5, tip + Vec3::Z * l * 0.5, 0.06, 0.05, 0.0, fr); k.rod(tip, a.lerp(b, 0.45), 0.014, 5, STEEL) } } }
        k.beam(vec3(x, 1.5, -d), vec3(x, 1.5, d), 0.05, 0.05, 0.0, fr); k.beam((vec3(x, h1, -d) + vec3(0.0, top, -d)) * 0.5, (vec3(x, h1, d) + vec3(0.0, top, d)) * 0.5, 0.05, 0.05, 0.0, fr);
        k.sramp(vec3(x * 1.03, h1 + 0.03, 0.0), vec3(0.0, top + 0.06, 0.0), d * 2.0 + 0.1, 0.12) }
    k.beam(vec3(0.0, top + 0.05, -d - 0.08), vec3(0.0, top + 0.05, d + 0.08), 0.2, 0.16, 0.03, TEAL); for z in [-d, d] { k.beam(vec3(0.0, top, z), vec3(0.0, top + 0.42, z), 0.09, 0.09, 0.015, TEAL); k.ball(vec3(0.0, top + 0.46, z), 0.09, 8, AMBER) }
    // gable glazing
    for z in [-d, d] { for q in [-1.0, 1.0] { let pts = [vec2(0.05 * q, h1 + 0.05), vec2(w * q * 0.96, h1 + 0.03), vec2(0.05 * q, top - 0.06)]; k.ex(&pts, 0.025, 0.0, t(0.0, 0.0, z), pane); k.b(vec3(q * w * 0.5, h1 + 0.32, z), vec3(0.06, 0.62, 0.06), 0.0, fr) } k.b(vec3(0.0, (h1 + top) * 0.5, z), vec3(0.08, top - h1, 0.08), 0.0, fr); k.b(vec3(0.0, h1, z), vec3(w * 2.0, 0.13, 0.14), 0.02, fr) } for x in [-1.25, 0.0, 1.25] { k.b(vec3(x, (h0 + h1) * 0.5, d), vec3(0.07, h1 - h0, 0.07), 0.0, fr) } k.b(vec3(0.0, (h0 + h1) * 0.5, d), vec3(w * 2.0 - 0.1, h1 - h0, 0.025), 0.0, pane);
    for q in [-1.0, 1.0] { let xc = q * (w + dw) * 0.5; k.b(vec3(xc, (h0 + h1) * 0.5, -d), vec3(w - dw - 0.08, h1 - h0, 0.025), 0.0, pane); k.b(vec3(q * dw, h1 * 0.5, -d), vec3(0.13, h1, 0.16), 0.02, fr); k.b(vec3(xc, 1.5, -d), vec3(w - dw, 0.05, 0.05), 0.0, fr) }
    // open door leaf with a clipped teal kick panel
    k.at(t(-dw, 0.0, -d - 0.05) * ry(1.9), |k| { let c = vec3(0.6, 1.12, 0.0); for x in [0.04, 1.16] { k.b(vec3(x, 1.12, 0.0), vec3(0.09, 2.15, 0.06), 0.0, fr) } for y in [0.08, 0.85, 2.15] { k.b(vec3(0.6, y, 0.0), vec3(1.2, 0.09, 0.06), 0.0, fr) } k.ex(&clipped(1.05, 0.7, 0.16), 0.04, 0.01, t(0.6, 0.46, 0.0), TEAL); k.b(vec3(c.x, 1.5, 0.0), vec3(1.05, 1.25, 0.02), 0.0, pane); k.b(vec3(1.05, 1.0, -0.05), vec3(0.05, 0.18, 0.05), 0.01, AMBER) }); plate(k, vec3(1.6, 0.36, -d - 0.12), "G 6");
    // potting benches, pots, plants
    let mut g = Rng::new(19); for q in [-1.0, 1.0] { let x = q * 1.93; k.b(vec3(x, 0.82, 0.25), vec3(0.85, 0.07, 5.0), 0.012, TIMBER.mat(Mat::WoodPlanks)); k.b(vec3(x - q * 0.42, 0.88, 0.25), vec3(0.04, 0.14, 5.0), 0.0, TIMBER_D); k.sb(vec3(x, 0.44, 0.25), vec3(0.85, 0.86, 5.0)); for z in [-2.1, 0.25, 2.6] { k.b(vec3(x - q * 0.33, 0.4, z), vec3(0.09, 0.82, 0.09), 0.0, TIMBER_D); k.b(vec3(x + q * 0.33, 0.4, z), vec3(0.09, 0.82, 0.09), 0.0, TIMBER_D) } k.b(vec3(x, 0.28, 0.25), vec3(0.7, 0.05, 4.8), 0.0, TIMBER_G);
        for i in 0..7 { let z = -1.95 + i as f32 * 0.72 + g.range(-0.08, 0.08); let r = g.range(0.13, 0.2); let hh = r * 1.5; let px_ = x + g.range(-0.12, 0.12); let clay = if i % 3 == 1 { s(Mat::Plaster, 0x4FA6A0) } else { s(Mat::Plaster, 0xC97D5B) }; k.lathe(vec3(px_, 0.855, z), &[(r * 0.68, 0.0), (r * 0.95, hh * 0.78), (r * 1.1, hh * 0.8), (r * 1.1, hh), (r * 0.9, hh), (r * 0.86, hh * 0.86), (0.0, hh * 0.86)], 9, clay);
            if k.lod < 2 { let (m, c) = *g.pick(&[(Mat::Fern, [122u8, 176, 78]), (Mat::Leaves, [104, 164, 70]), (Mat::Flower, [240, 150, 110]), (Mat::Leaves, [150, 178, 72])]); let s0 = g.range(0.55, 0.85); let a0 = g.f() * PI; let nc = if k.hi() { 3 } else { 2 }; for j in 0..nc { k.raw(card(s0, s0).ry(a0 + j as f32 * PI / nc as f32).at(vec3(px_, 0.8 + hh, z)).card_paint(m, c, 60)) } } } }
    k.b(vec3(1.9, 0.42, -1.4), vec3(0.6, 0.3, 0.8), 0.03, TIMBER_D); k.c(vec3(-1.85, 0.31, 0.9), 0.2, 0.22, 0.34, 12, 0.02, GALV); k.pipe(&[vec3(-1.85, 0.4, 1.05), vec3(-1.85, 0.42, 1.3), vec3(-1.85, 0.62, 1.5)], 0.08, 0.03, 7, GALV); if k.hi() { k.rod(vec3(0.0, top, 0.4), vec3(0.0, 2.75, 0.4), 0.012, 5, INK); k.cone(vec3(0.0, 2.5, 0.4), vec3(0.0, 2.75, 0.4), 0.2, 0.06, 12, AMBER); k.ball(vec3(0.0, 2.51, 0.4), 0.07, 8, LAMP) } let _ = u;
}

fn fountain(k: &mut K) {
    let q8 = PI / 8.0; let water = s(Mat::Glass, 0x3FB5B2); let st = TRIM.mat(Mat::Concrete);
    k.at(ry(q8), |k| { let oct = |k: &mut K, p: &[(f32, f32)], c: S| { let q: Vec<Vec2> = p.iter().map(|a| vec2(a.0, a.1)).collect(); k.put(lathe(&q, 8), c) };
        oct(k, &[(3.1, -0.3), (3.1, 0.12), (3.02, 0.18), (2.75, 0.18)], STONE); oct(k, &[(2.72, 0.1), (2.62, 0.2), (2.55, 0.42)], STONE); oct(k, &[(2.55, 0.42), (2.72, 0.46), (2.76, 0.5), (2.76, 0.6), (2.7, 0.65), (2.25, 0.65), (2.2, 0.6)], st); oct(k, &[(0.0, 0.1), (2.2, 0.1)].map(|p| p), TEAL.mat(Mat::TileFloor)); oct(k, &[(2.2, 0.6), (2.2, 0.1)], TEAL.mat(Mat::TileFloor)); oct(k, &[(2.21, 0.46), (0.0, 0.461)], water);
        k.around(8, |k, _| { k.b(vec3(2.52, 0.34, 0.0), vec3(0.42, 0.7, 0.36), 0.04, st); k.b(vec3(2.52, 0.71, 0.0), vec3(0.5, 0.1, 0.44), 0.03, STONE) }) });
    k.around(8, |k, i| { let ap = 2.5 * q8.cos(); k.sb(vec3(ap - 0.02, 0.17, 0.0), vec3(0.5, 0.98, 2.1)); if k.lod < 2 { let d = if i % 2 == 0 { CORAL } else { AMBER }; k.at(t(ap + 0.09, 0.31, 0.0) * ry(PI * 0.5) * ry(PI), |k| { k.ex(&clipped(0.4, 0.22, 0.07), 0.05, 0.012, Mat4::IDENTITY, d) }) } }); k.sc(vec3(0.0, -0.3, 0.0), 2.95, 0.45);
    // centre: four stone stakes 5:7:4:6 bound by a bronze ring that feeds the jets
    k.at(ry(q8), |k| { let p: Vec<Vec2> = [(1.0, 0.0), (1.0, 0.62), (0.94, 0.72), (0.78, 0.74), (0.72, 0.8), (0.0, 0.82)].iter().map(|a| vec2(a.0, a.1)).collect(); k.put(lathe(&p, 8), STONE) }); k.sc(vec3(0.0, 0.0, 0.0), 0.95, 0.78);
    for (i, (x, z)) in [(-0.27, -0.27), (0.27, -0.27), (0.27, 0.27), (-0.27, 0.27f32)].iter().enumerate() { let h = [2.0, 2.8, 1.6, 2.4][i]; let w = 0.23; let cut = if i % 2 == 0 { [0.42, 0.0] } else { [0.0, 0.42] }; let q = [vec2(-w * 1.1, 0.0), vec2(w * 1.1, 0.0), vec2(w, h - cut[1]), vec2(-w, h - cut[0])]; k.ex(&q, 0.48, 0.035, t(*x, 0.78, *z), if i == 1 { TRIM } else { STONE }); k.sb(vec3(*x, 0.78 + h * 0.5 - 0.1, *z), vec3(0.48, h - 0.2, 0.48)); let cap = [vec2(-w - 0.012, h - cut[0] - 0.24), vec2(w + 0.012, h - cut[1] - 0.24), vec2(w + 0.012, h - cut[1] - 0.12), vec2(-w - 0.012, h - cut[0] - 0.12)]; k.ex(&cap, 0.505, 0.0, t(*x, 0.78, *z), CORAL.mat(Mat::Concrete)) }
    k.ring(vec3(0.0, 1.78, 0.0), 0.8, 0.075, 24, BRONZE); k.around(4, |k, _| k.b(vec3(0.66, 1.78, 0.0), vec3(0.3, 0.1, 0.12), 0.02, BRONZE));
    let jet = s(Mat::Glass, 0xDDF6F4); k.around(8, |k, _| if k.lod < 2 { k.cone(vec3(0.82, 1.78, 0.0), vec3(1.0, 1.88, 0.0), 0.06, 0.04, 8, BRONZE); let p: Vec<Vec3> = (0..=8).map(|j| { let f = j as f32 / 8.0; vec3(0.98 + f * 0.85, 1.87 + f * 0.75 - f * f * 2.15, 0.0) }).collect(); k.tube(&p, &[0.022, 0.026, 0.03, 0.033, 0.037, 0.042, 0.046, 0.052, 0.06], 6, jet); if k.hi() { k.ring(vec3(1.83, 0.468, 0.0), 0.13, 0.016, 10, jet); k.ring(vec3(1.83, 0.466, 0.0), 0.24, 0.01, 12, jet) } });
    if k.hi() { let mut g = Rng::new(4); for _ in 0..14 { let a = g.f() * TAU; let r = g.range(1.15, 2.05); k.c(at_ang(a, r, 0.1), 0.05, 0.05, 0.012, 7, 0.0, AMBER) } }
}

/// Bronze surveyor, 1.8 m tall in model space, facing -Z: long field coat, braided bun, chart tube on the back, one arm sighting along the horizon.
fn figure(p: Vec3) -> f32 {
    use sdf::*; let c = |a: [f32; 3], b: [f32; 3], r0: f32, r1: f32| cone(p, a.into(), b.into(), r0, r1);
    let ang = p.x.atan2(-p.z); let low = ((1.0 - p.y) * 1.6).clamp(0.0, 1.0);
    // coat: flared, open at the front, soft folds
    let q = vec3(p.x, p.y, (p.z - 0.01) * 1.28); let fold = (ang * 7.0 + p.y * 2.0).sin() * 0.017 * low; let mut coat = cone(q, vec3(0.0, 1.22, 0.0), vec3(0.0, 0.56, 0.03), 0.165, 0.275) + fold; coat = coat.max(0.5 - p.y); let slit = (p.x.abs() - 0.035 - low * 0.05).max(p.y - 0.92).max(p.z); coat = ss(coat, slit, 0.03);
    let mut d = su(coat, c([-0.15, 1.4, 0.0], [0.15, 1.4, 0.0], 0.1, 0.1), 0.12); d = su(d, ellipsoid(p, vec3(0.0, 1.27, -0.02), vec3(0.19, 0.2, 0.14)), 0.08); d = su(d, torus(p, vec3(0.0, 1.0, 0.0), Vec3::Y, 0.185, 0.02) - 0.004, 0.02);
    // legs and boots
    for (sx, kz, fz) in [(1.0f32, -0.1, -0.12), (-1.0, 0.04, 0.09)] { let (h, kn, an) = ([0.09 * sx, 0.92, 0.0], [0.12 * sx, 0.52, kz], [0.14 * sx, 0.14, fz]); d = su(d, c(h, kn, 0.1, 0.075), 0.03); d = su(d, c(kn, an, 0.078, 0.062), 0.02); d = su(d, rbox(p, vec3(0.145 * sx, 0.055, fz - 0.06), vec3(0.062, 0.055, 0.15), 0.04), 0.035); d = su(d, torus(p, vec3(0.13 * sx, 0.36, lerp(kz, fz, 0.42)), Vec3::Y, 0.07, 0.022), 0.015) }
    // right arm sighting forward, left hand on the instrument
    d = su(d, c([0.2, 1.42, 0.0], [0.36, 1.45, -0.24], 0.085, 0.07), 0.05); d = su(d, c([0.36, 1.45, -0.24], [0.4, 1.6, -0.5], 0.07, 0.052), 0.02); d = su(d, torus(p, vec3(0.39, 1.57, -0.45), vec3(0.13, 0.5, -0.85).normalize(), 0.052, 0.018), 0.012); d = su(d, ellipsoid(p, vec3(0.405, 1.635, -0.565), vec3(0.036, 0.045, 0.055)), 0.02); d = su(d, c([0.4, 1.65, -0.6], [0.405, 1.69, -0.72], 0.016, 0.013), 0.012);
    d = su(d, c([-0.2, 1.42, 0.0], [-0.38, 1.2, -0.12], 0.085, 0.068), 0.05); d = su(d, c([-0.38, 1.2, -0.12], [-0.36, 1.25, -0.4], 0.066, 0.05), 0.02); d = su(d, ellipsoid(p, vec3(-0.36, 1.27, -0.47), vec3(0.045, 0.032, 0.06)), 0.02);
    // collar, neck
    d = su(d, c([0.0, 1.45, 0.0], [0.0, 1.57, -0.015], 0.062, 0.055), 0.03); d = su(d, torus(p, vec3(0.0, 1.5, 0.005), vec3(0.0, 1.0, -0.35).normalize(), 0.088, 0.03), 0.02);
    // chart tube slung across the back
    let tb = c([-0.27, 1.02, 0.19], [0.25, 1.62, 0.2], 0.052, 0.052); su(d, tb, 0.02)
}
fn head(p: Vec3) -> f32 {
    use sdf::*; let m = vec3(p.x.abs(), p.y, p.z); let v = |x: f32, y: f32, z: f32| vec3(x, y, z);
    let mut d = su(ellipsoid(p, v(0.0, 1.715, 0.0), v(0.077, 0.097, 0.092)), ellipsoid(p, v(0.0, 1.655, -0.033), v(0.059, 0.074, 0.063)), 0.04); d = su(d, sphere(p, v(0.0, 1.598, -0.066), 0.023), 0.03); d = su(d, cone(p, v(0.0, 1.5, 0.0), v(0.0, 1.64, -0.005), 0.056, 0.052), 0.03);
    d = su(d, sphere(m, v(0.036, 1.673, -0.068), 0.022), 0.022); d = ss(d, sphere(m, v(0.031, 1.7, -0.105), 0.021), 0.014); d = su(d, sphere(m, v(0.031, 1.701, -0.0755), 0.0165), 0.003); d = su(d, cone(m, v(0.052, 1.722, -0.074), v(0.013, 1.72, -0.094), 0.0075, 0.009), 0.01);
    d = su(d, cone(p, v(0.0, 1.712, -0.089), v(0.0, 1.673, -0.114), 0.0075, 0.012), 0.012); d = su(d, sphere(m, v(0.0105, 1.669, -0.1), 0.0085), 0.006); d = su(d, capsule(m, v(0.0, 1.643, -0.0935), v(0.018, 1.64, -0.086), 0.0062), 0.006); d = su(d, capsule(m, v(0.0, 1.63, -0.0915), v(0.013, 1.631, -0.087), 0.0072), 0.006); d = ss(d, capsule(m, v(0.0, 1.6365, -0.1), v(0.021, 1.636, -0.092), 0.0028), 0.003); d = su(d, ellipsoid(m, v(0.079, 1.69, 0.012), v(0.012, 0.028, 0.018)), 0.008);
    let a = p.x.atan2(p.z - 0.1); let hair = ellipsoid(p, v(0.0, 1.73, 0.014), v(0.092, 0.099, 0.102)) + (a * 16.0).sin() * 0.0022; let hair = si(hair, -(p.y - 1.712 + p.z * 0.78) / 1.27, 0.012); let bun = ellipsoid(p, v(0.0, 1.785, 0.108), v(0.046, 0.043, 0.04)) + ((p.y - p.x * 0.6) * 190.0).sin() * 0.0018; su(d, hair, 0.004).min(su(hair, bun, 0.01))
}
fn statue(k: &mut K) {
    // stepped plinth with one clipped corner, inscription, ranging band
    for (h0, h1, w, p) in [(-0.4, 0.22, 3.2, STONE), (0.22, 0.44, 2.7, STONE), (0.44, 0.62, 2.15, TRIM), (0.62, 1.42, 1.85, STONE), (1.42, 1.6, 2.15, TRIM)] { let q = clipped(w, w, w * 0.16); k.ex(&q, h1 - h0, 0.035, t(0.0, (h0 + h1) * 0.5, 0.0) * rx(PI * 0.5), p); k.sb(vec3(0.0, (h0 + h1) * 0.5, 0.0), vec3(w, h1 - h0, w)) }
    k.board(vec3(0.05, 1.02, -0.94), 1.5, 0.52, 0.05, BRONZE, None); k.text(vec3(0.05, 1.13, -0.965), "SHE MEASURED", 0.105, 0.014, CREAM); k.text(vec3(0.05, 0.93, -0.965), "ALL OF IT", 0.105, 0.014, CREAM); k.at(ry(PI) * t(0.0, 1.02, -0.93), |k| k.mark(Vec3::ZERO, 0.5, 0.05, BRONZE)); for (y, p) in [(0.67, CORAL), (0.735, CREAM), (0.77, INK)] { let h = if y < 0.7 { 0.1 } else { 0.034 }; k.ex(&clipped(1.87, 1.87, 0.3), h, 0.0, t(0.0, y, 0.0) * rx(PI * 0.5), p.mat(Mat::Concrete)) }
    k.at(t(0.0, 1.6, 0.0) * Mat4::from_scale(Vec3::splat(1.12)) * t(0.0, -1.6, 0.0), |k| {
    // figure, 1.6x life
    let place = Mat4::from_translation(vec3(0.12, 1.58, 0.28)) * Mat4::from_scale(Vec3::splat(1.6)); let patina = |m: MeshData| m.map(|v| { let n = v.n(); let w = fbm3(v.p() * 5.0, 3, 3) * 0.6 + 0.35 - n.y * 0.35; let c = mix_rgb([142, 98, 54], [82, 134, 118], (w * 1.1 - 0.25).clamp(0.0, 0.75)); v.col[..3].copy_from_slice(&c); v.mat = Mat::MetalBare as u8 });
    let l = k.lod as usize; let cut = |m: MeshData, tris: f32| { let q = (tris / m.tris().max(1) as f32).min(1.0); m.simplified(q, if l == 0 { 0.008 } else { 0.03 }) };
    let body = |p: Vec3| if l == 2 { figure(p).min(sdf::ellipsoid(p, vec3(0.0, 1.7, 0.0), vec3(0.085, 0.12, 0.1))) } else { figure(p) }; k.raw(patina(cut(sdf_mesh(vec3(-0.52, -0.02, -0.8), vec3(0.52, 1.9, 0.4), [0.014, 0.028, 0.055][l], body, |_, _, _| {}), [4500.0, 1300.0, 620.0][l])).transform(place));
    if l < 2 { k.raw(patina(cut(sdf_mesh(vec3(-0.13, 1.5, -0.16), vec3(0.13, 1.86, 0.18), [0.0062, 0.014][l], head, |_, _, _| {}), [2600.0, 500.0][l])).transform(place)); let on = |x: f32, y: f32| { let mut z = -0.6; for _ in 0..60 { let d = figure(vec3(x, y, z)); if d < 0.001 { break } z += d.max(0.002) * 0.7 } vec3(x, y, z) };
        k.at(place, |k| { let p: Vec<Vec3> = (0..=9).map(|i| { let f = i as f32 / 9.0; on(lerp(-0.165, 0.135, f), lerp(1.06, 1.455, f)) - Vec3::Z * 0.004 }).collect(); k.tube(&p, &[0.016], 6, BRONZE.k(0.8)); if k.hi() { for y in [1.1, 1.19, 1.28] { for x in [-0.055, 0.055] { k.ball(on(x, y), 0.012, 8, AMBER) } } k.b(on(0.0, 1.0) - Vec3::Z * 0.004, vec3(0.055, 0.045, 0.02), 0.006, AMBER) } }) }
    k.sc(vec3(0.12, 1.6, 0.28), 0.42, 2.8);
    // tripod and theodolite under her left hand
    let hd = vec3(-0.47, 3.34, -0.5); for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.5; let f = vec3(hd.x + a.cos() * 0.42, 1.6, hd.z + a.sin() * 0.36); let (p0, p1) = (hd + vec3(a.cos() * 0.07, 0.0, a.sin() * 0.07), f); k.beam(p0, p0.lerp(p1, 0.55), 0.085, 0.06, 0.01, BRONZE); k.beam(p0.lerp(p1, 0.5), p1, 0.05, 0.045, 0.008, BRONZE.k(0.85)); k.b(p0.lerp(p1, 0.54), vec3(0.11, 0.07, 0.11), 0.015, AMBER) }
    k.c(hd, 0.12, 0.13, 0.06, 14, 0.012, BRONZE); k.c(hd + Vec3::Y * 0.06, 0.07, 0.09, 0.06, 12, 0.01, AMBER); for x in [-0.09, 0.09] { k.b(hd + vec3(x, 0.23, 0.0), vec3(0.035, 0.26, 0.09), 0.01, BRONZE) } k.rod(hd + vec3(0.0, 0.29, 0.2), hd + vec3(0.0, 0.33, -0.2), 0.055, 12, BRONZE); k.rod(hd + vec3(0.0, 0.33, -0.2), hd + vec3(0.0, 0.34, -0.28), 0.075, 12, AMBER); k.rod(hd + vec3(0.12, 0.3, 0.0), hd + vec3(0.15, 0.3, 0.0), 0.09, 14, AMBER); k.sc(vec3(hd.x, 1.6, hd.z), 0.22, 2.0);
    });
}
