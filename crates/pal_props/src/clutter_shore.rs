//! One large thing per beach, seen from the road: a sand castle as big as a hut, and a bathing raft with a slide. And the line the tide leaves behind.
use super::util::*;
use super::{px, Prop};
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const SAND: S = s(Mat::Sand, 0xF3DDAE);
const WET: S = s(Mat::Sand, 0xD8BC86);
const WEED: S = s(Mat::LeafLitter, 0x5E6B3A);

/// A thin sheet with a back of its own half a centimetre behind it: two faces in one plane would flicker.
fn sheet(m: MeshData) -> MeshData { let mut o = m.clone(); for v in &mut o.verts { let n = v.n(); let q = v.p() - n * 0.005; v.pos = q.to_array(); v.set_n(-n) } for c in o.idx.chunks_mut(3) { c.swap(1, 2) } m.with(o) }

/// The castle's measures: middle of the walls, their thickness, their top; the gate's half width and height.
const E: f32 = 2.75; const T: f32 = 0.8; const TOP: f32 = 2.4; const GATE: (f32, f32) = (0.8, 2.2);
/// Everything goes this far into the ground, for no beach is level.
const DEEP: f32 = 0.7;

/// A tower as it comes out of a pail: wider at its foot, the pail's two rings pressed into it, teeth on top.
fn tower(k: &mut K, x: f32, z: f32, r: f32, h: f32, teeth: u32) {
    k.lathe(vec3(x, 0.0, z), &[(r * 1.12, -DEEP), (r * 1.1, 0.0), (r * 1.05, h * 0.3), (r * 1.09, h * 0.32), (r * 1.09, h * 0.36), (r * 1.03, h * 0.38), (r * 0.98, h * 0.74), (r * 1.02, h * 0.76), (r * 1.02, h * 0.8), (r * 0.96, h * 0.82), (r * 0.93, h), (0.0, h)], if k.hi() { 22 } else { 12 }, SAND);
    k.sc(vec3(x, -DEEP, z), r, h + DEEP); if k.lod > 1 { return }
    for i in 0..teeth { let a = (i as f32 + 0.5) / teeth as f32 * TAU; k.br(vec3(x + a.cos() * r * 0.76, h + 0.17, z + a.sin() * r * 0.76), vec3(0.3, 0.38, 0.36), 0.05, Quat::from_rotation_y(-a), SAND.k(1.03)) }
}
/// One entry of the castle contest went too far: four towers, a gate in front (-Z) and one at the side (+X), steps up to the wall, a moat with a plank. 7.4 m wide, open to the sky.
fn sand_fort(k: &mut K) {
    k.jit = 0.02; let wall = |k: &mut K, c: Vec3, d: Vec3| { k.b(c, d, 0.06, SAND.k(0.97)); k.sb(c, d) }; let (mid, tall) = ((TOP - DEEP) * 0.5, TOP + DEEP);
    // moat: the rim of wet sand they threw up, reaching into the ground on every side
    k.lathe(Vec3::ZERO, &[(4.95, -DEEP), (4.7, -0.02), (4.52, 0.07), (4.36, 0.04), (4.1, -0.2), (4.0, -DEEP)], 44, WET); if k.lod < 2 { let c = vec3(0.0, 0.1, -4.4); k.b(c, vec3(1.0, 0.07, 1.7), 0.012, TIMBER_G) }
    for (i, (x, z)) in [(-E, -E), (E, -E), (E, E), (-E, E)].into_iter().enumerate() { tower(k, x, z, 0.92, [3.3, 3.15, 3.5, 3.05][i], 8) }
    // back and left wall in one piece; front and right wall with a gate in the middle, a thick lintel over it
    wall(k, vec3(0.0, mid, E), vec3(2.0 * E - 1.2, tall, T)); wall(k, vec3(-E, mid, 0.0), vec3(T, tall, 2.0 * E - 1.2));
    for yaw in [0.0f32, -PI * 0.5] { k.at(ry(yaw), |k| { let half = E - 0.6; for q in [-1.0f32, 1.0] { let w = half - GATE.0; wall(k, vec3(q * (GATE.0 + w * 0.5), mid, -E), vec3(w, tall, T)) }
        wall(k, vec3(0.0, (GATE.1 + TOP + 0.35) * 0.5, -E), vec3(2.0 * GATE.0 + 0.5, TOP + 0.35 - GATE.1, T + 0.08)) }) }
    // teeth along the outer edge of the walls, to kneel behind
    if k.lod < 2 { for (i, gate) in [(0, true), (1, false), (2, false), (3, true)] { k.at(ry(i as f32 * PI * 0.5), |k| for q in [-1.65f32, -1.0, -0.35, 0.35, 1.0, 1.65] { let y = if gate && q.abs() < 1.05 { TOP + 0.35 } else { TOP }; k.b(vec3(q, y + 0.22, -E - 0.24), vec3(0.4, 0.46, 0.3), 0.05, SAND.k(1.03)) }) } }
    for (c, d) in [(vec3(0.0, TOP + 0.22, E + 0.24), vec3(3.7, 0.46, 0.3)), (vec3(-E - 0.24, TOP + 0.22, 0.0), vec3(0.3, 0.46, 3.7))] { k.sb(c, d) }
    // seven steps along the back wall up to its top, coming from the right
    for i in 0..7 { let h = TOP * (i as f32 + 1.0) / 7.0; let c = vec3(1.32 - 0.42 * i as f32, h * 0.5 - 0.1, E - T * 0.5 - 0.42); let d = vec3(0.44, h + 0.2, 0.9); k.b(c, d, 0.03, SAND.k(0.93 + 0.02 * (i % 2) as f32)); k.sb(c, d) }
    // the back and the left wall, which one sees from the road: three blind windows pressed in with a pail, a sill of shells under each, and a corner that has begun to slide
    if k.lod < 2 { for yaw in [PI, PI * 0.5] { k.at(ry(yaw), |k| { let z = -E - T * 0.5; for q in [-1.05f32, 0.0, 1.05] { let h = if q == 0.0 { 1.5 } else { 1.3 }; k.b(vec3(q, h, z), vec3(0.42, 0.66, 0.05), 0.02, WET.k(0.62)); k.at(t(q, h + 0.33, z + 0.025) * rx(-PI * 0.5), |k| k.dome(Vec3::ZERO, 0.21, 0.05, 12, WET.k(0.62)));
        k.b(vec3(q, h - 0.38, z - 0.05), vec3(0.6, 0.1, 0.16), 0.03, SAND.k(1.04)); for i in 0..4 { k.ball(vec3(q - 0.21 + 0.14 * i as f32, h - 0.31, z - 0.07), 0.05, 7, s(Mat::Plaster, [0xF4E6D2, 0xE9C6B2, 0xD9D3C6][i % 3])) } }
        k.b(vec3(0.0, 0.62, z - 0.02), vec3(3.6, 0.09, 0.08), 0.03, SAND.k(1.04)) }) }
        for (x, y, z, r) in [(-E + 0.75, 0.0f32, E + 0.75, 0.5f32), (-E + 1.35, 0.0, E + 0.6, 0.36), (-E + 0.3, 0.0, E + 1.05, 0.34), (-E + 0.95, 0.0, E + 1.15, 0.24)] { k.dome(vec3(x, y - 0.03, z), r, r * 0.75, 12, SAND.k(0.97)) } }
    if k.lod > 1 { return }
    // what they decorated it with: shells round the gate, a row of stones, a flag of driftwood and a bathing towel
    for i in 0..9 { let a = PI * i as f32 / 8.0; k.at(t(a.cos() * 1.06, 1.42 + a.sin() * 1.06, -E - T * 0.5 - 0.03) * rx(-PI * 0.5), |k| k.dome(Vec3::ZERO, 0.075, 0.05, 8, s(Mat::Plaster, [0xF4E6D2, 0xE9C6B2, 0xD9D3C6][i % 3]))) }
    for q in [-1.0f32, 1.0] { for i in 0..5 { k.ball(vec3(q * (1.15 + 0.2 * i as f32), 0.5, -E - T * 0.5), 0.07, 8, s(Mat::Rock, [0x7E8A90, 0x9AA3A2, 0x6C7478][i % 3])) } }
    k.rod(vec3(E, 3.3, E), vec3(E + 0.12, 5.7, E - 0.05), 0.035, 7, TIMBER_G); let f = grid(&lin(0.0, 1.25, 6), &lin(0.0, 1.0, 3), 180.0, |u, v| vec3(E + 0.12 + u, 5.6 - v * 0.8 - u * 0.12, E - 0.05 + (u * 4.2).sin() * 0.09)); k.put(sheet(f), s(Mat::Fabric, 0xEE6345));
    // and what they built it with: a spade as tall as a child, stuck in beside the gate, and the pail that made the teeth
    k.rod(vec3(1.9, 0.35, -E - 1.0), vec3(2.05, 1.45, -E - 0.86), 0.028, 7, TIMBER); k.br(vec3(1.86, 0.12, -E - 1.03), vec3(0.3, 0.5, 0.04), 0.01, Quat::from_rotation_x(0.12), TEAL); k.rod(vec3(1.92, 1.46, -E - 0.86), vec3(2.18, 1.46, -E - 0.86), 0.026, 7, TIMBER);
    k.at(t(-1.95, 0.02, -E - 1.05) * rx(0.05), |k| k.lathe(Vec3::ZERO, &[(0.17, 0.0), (0.24, 0.42), (0.26, 0.42), (0.26, 0.45), (0.22, 0.45), (0.15, 0.04), (0.0, 0.04)], 16, s(Mat::Plastic, 0xE8A93C)));
}
/// Bathing raft on two drums, held by two piles in the sea floor, with stairs, a platform 2.3 m above the water and a slide that ends over deep water (-Z). y = 0 is the water.
fn raft_slide(k: &mut K) {
    let (w, l) = (4.4f32, 5.6f32); let n = [14, 7, 1][k.lod.min(2) as usize]; for i in 0..n { let d = l / n as f32; k.b(vec3(0.0, 0.4, -l * 0.5 + (i as f32 + 0.5) * d), vec3(w, 0.06, d - 0.025), 0.006, TIMBER_G.k(1.0 - 0.08 * (i % 2) as f32)) } k.sb(vec3(0.0, 0.08, 0.0), vec3(w, 0.7, l));
    k.mir(|k| { k.rod(vec3(1.6, 0.1, -2.6), vec3(1.6, 0.1, 2.6), 0.3, 14, TEAL); k.b(vec3(w * 0.5 - 0.04, 0.3, 0.0), vec3(0.08, 0.16, l), 0.008, TIMBER) }); for z in [-l * 0.5 + 0.04, l * 0.5 - 0.04] { k.b(vec3(0.0, 0.3, z), vec3(w, 0.16, 0.08), 0.008, TIMBER) }
    // two piles hold it in its place; rings of rope run up and down on them with the waves
    for (x, z) in [(-w * 0.5 - 0.16, -1.9f32), (w * 0.5 + 0.16, 1.3)] { k.rod(vec3(x, -3.2, z), vec3(x, 1.25, z), 0.12, 10, TIMBER_G); k.sb(vec3(x, -0.95, z), vec3(0.24, 4.4, 0.24)); if k.lod < 2 { for y in [0.38f32, 0.44] { k.ring(vec3(x, y, z), 0.15, 0.03, 12, s(Mat::Fabric, 0xD8C7A0)) } k.dome(vec3(x, 1.25, z), 0.13, 0.05, 10, CORAL) } }
    // ladder out of the water at the shore side
    for x in [-1.75f32, -1.2] { k.pipe(&[vec3(x, -0.8, 2.9), vec3(x, 1.15, 2.9), vec3(x, 1.15, 2.5), vec3(x, 0.42, 2.5)], 0.14, 0.025, 7, CHROME) } if k.lod < 2 { for i in 0..4 { k.rod(vec3(-1.75, -0.6 + i as f32 * 0.28, 2.9), vec3(-1.2, -0.6 + i as f32 * 0.28, 2.9), 0.02, 6, CHROME) } }
    // stairs from the back of the raft up to the platform
    let deck = 2.4f32; let base = 0.43; for i in 0..6 { let y = base + (deck - base) * (i as f32 + 1.0) / 7.0; let z = 2.35 - 0.33 * i as f32; let c = vec3(0.75, y - 0.03, z); k.b(c, vec3(1.1, 0.06, 0.36), 0.008, TIMBER); k.sb(vec3(0.75, (y + base) * 0.5, z), vec3(1.1, y - base, 0.34)) }
    for x in [0.18f32, 1.32] { k.rod(vec3(x, base, 2.62), vec3(x, deck - 0.1, 0.42), 0.05, 7, TEAL); k.rod(vec3(x, base + 0.95, 2.45), vec3(x, deck + 0.95, 0.32), 0.03, 7, CORAL) }
    let (z0, z1) = (-0.95f32, 0.5f32); let c = vec3(0.35, deck - 0.05, (z0 + z1) * 0.5); let d = vec3(2.1, 0.1, z1 - z0); k.b(c, d, 0.01, TIMBER); k.sb(c, d); for x in [-0.6f32, 1.3] { for z in [z0 + 0.1, z1 - 0.1] { k.rod(vec3(x, 0.4, z), vec3(x, deck + 1.0, z), 0.05, 8, TEAL); k.sb(vec3(x, (deck + 1.0) * 0.5 + 0.2, z), vec3(0.1, deck + 0.6, 0.1)) } }
    for h in [0.5f32, 1.0] { k.rod(vec3(1.3, deck + h, z0 + 0.1), vec3(1.3, deck + h, z1 - 0.1), 0.03, 7, CORAL); k.rod(vec3(-0.6, deck + h, z1 - 0.1), vec3(0.18, deck + h, z1 - 0.1), 0.03, 7, CORAL); k.rod(vec3(-0.6, deck + h, z0 + 0.1), vec3(-0.6, deck + h, z1 - 0.1), 0.03, 7, CORAL) } for x in [-0.6f32, 1.3] { k.sb(vec3(x, deck + 0.5, (z0 + z1) * 0.5), vec3(0.06, 1.0, z1 - z0)) }
    // the slide: a trough in the colour of a lifebelt, steep first, flat over the water
    let path = [vec2(z0, deck), vec2(-1.5, 2.1), vec2(-2.4, 1.38), vec2(-3.3, 0.82), vec2(-4.0, 0.66), vec2(-4.5, 0.66)]; let x = 0.35; let half = 0.55f32;
    let prof = [vec2(-half - 0.06, 0.34), vec2(-half, 0.36), vec2(-half + 0.04, 0.1), vec2(-half + 0.15, 0.0), vec2(half - 0.15, 0.0), vec2(half - 0.04, 0.1), vec2(half, 0.36), vec2(half + 0.06, 0.34)]; let v: Vec<f32> = (0..path.len()).map(|i| i as f32).collect(); let u: Vec<f32> = (0..prof.len()).map(|i| i as f32).collect();
    let m = grid(&u, &v, 40.0, |a, b| { let (p, q) = (prof[(a.round() as usize).min(prof.len() - 1)], path[(b.round() as usize).min(path.len() - 1)]); vec3(x + p.x, q.y + p.y, q.x) }); k.put(sheet(m), CORAL);
    for i in 0..path.len() - 1 { let (a, b) = (path[i], path[i + 1]); let e = b - a; let q = Quat::from_rotation_arc(Vec3::NEG_Z, vec3(0.0, e.y, e.x).normalize()); let c = (a + b) * 0.5; k.sbr(vec3(x, c.y - 0.04, c.x), vec3(2.0 * half, 0.08, e.length() + 0.04), q) } // the rims are only drawn: as colliders at knee height they pressed people in (pal_qa prop_walk.rs)
    for q in [-0.4f32, 0.4] { k.rod(vec3(x + q, 0.4, -2.4), vec3(x + q, 1.36, -2.4), 0.045, 7, TEAL) }
    // a pennant pole that one sees from the road
    k.rod(vec3(-1.9, 0.4, 0.6), vec3(-1.9, 4.6, 0.6), 0.045, 8, CREAM); let f = grid(&lin(0.0, 1.0, 5), &lin(0.0, 1.0, 2), 180.0, |u, v| vec3(-1.86 + u * 1.5, 4.1 - (v - 0.5) * 0.8 * (1.0 - u), 0.6 + (u * 5.0).sin() * 0.1)); k.put(sheet(f), s(Mat::Fabric, 0xE8A93C));
}
/// What the last tide left, 5 m of it along X: ribbons of weed, driftwood, shells. Lies on the sand.
fn drift_line(k: &mut K) {
    let n = [44, 18, 8][k.lod.min(2) as usize]; for i in 0..n { let a = i as f32 * 2.399; let x = -2.4 + 4.8 * (i as f32 + 0.5) / n as f32; let z = (x * 1.7).sin() * 0.16 + a.sin() * 0.19; let l = 0.2 + 0.2 * (a * 1.3).sin().abs(); k.at(t(x, 0.012, z) * ry(a), |k| { let m = grid(&lin(-l, l, 4), &[-0.022, 0.022], 180.0, |u, v| vec3(u, 0.012 + 0.012 * (u * 17.0 + a).sin(), v + 0.07 * (u * 9.0 + a).sin())); k.put(sheet(m), WEED.k(0.8 + 0.1 * (i % 5) as f32)) }) }
    for (x, z, l, a) in [(-1.7f32, 0.1f32, 0.7f32, 0.3f32), (0.4, -0.14, 0.95, -0.2), (1.9, 0.12, 0.5, 0.9)] { let d = vec3(a.cos(), 0.0, a.sin()) * l * 0.5; k.rod(vec3(x, 0.03, z) - d, vec3(x, 0.05, z) + d, 0.035, 7, TIMBER_G) }
    if k.hi() { for i in 0..10 { let a = i as f32 * 1.9; k.dome(vec3(-2.2 + 0.48 * i as f32, 0.0, a.sin() * 0.3), 0.035, 0.025, 7, s(Mat::Plaster, [0xF4E6D2, 0xE9C6B2, 0xD9D3C6][i % 3])) } }
}
/// A portable radio in a surveyor's instrument case: one big speaker, a dial as wide as the case, a bent aerial with a rag on it. Front -Z. It plays (`places.rs` in pal_audio); a hit in its lit dial ends that (`lamps.rs` in pal_living), so the dial is as wide as the case.
fn radio(k: &mut K, case: S, trim: S) {
    k.rb(vec3(0.0, 0.17, 0.0), vec3(0.46, 0.28, 0.17), 0.03, 3, case); k.sb(vec3(0.0, 0.17, 0.0), vec3(0.46, 0.3, 0.17)); k.b(vec3(0.0, 0.025, 0.0), vec3(0.38, 0.03, 0.13), 0.004, BLACK); if k.lod > 1 { return }
    // speaker: a ring, a cloth, three bars across it
    let f = -0.086; k.at(t(-0.1, 0.135, f) * rx(-PI * 0.5), |k| { k.c(Vec3::ZERO, 0.092, 0.088, 0.012, 24, 0.003, trim); k.c(vec3(0.0, 0.006, 0.0), 0.074, 0.07, 0.009, 22, 0.0, s(Mat::Fabric, 0x4A4438)) }); for y in [-0.036f32, 0.0, 0.036] { k.b(vec3(-0.1, 0.135 + y, f - 0.017), vec3(0.15 - y.abs() * 0.8, 0.008, 0.005), 0.001, trim) }
    // the dial along the whole top, its needle, two knobs and a switch under it
    k.b(vec3(0.0, 0.262, f), vec3(0.39, 0.05, 0.01), 0.002, trim); k.b(vec3(0.0, 0.262, f - 0.004), vec3(0.36, 0.032, 0.008), 0.001, LAMP); k.b(vec3(0.07, 0.262, f - 0.009), vec3(0.005, 0.036, 0.003), 0.0, CORAL); if k.hi() { for i in 0..9 { k.b(vec3(-0.16 + i as f32 * 0.04, 0.27, f - 0.0085), vec3(0.003, 0.012, 0.002), 0.0, INK) } }
    for x in [0.075f32, 0.165] { k.at(t(x, 0.165, f) * rx(-PI * 0.5), |k| { k.c(Vec3::ZERO, 0.033, 0.029, 0.026, 16, 0.004, CREAM); k.c(vec3(0.0, 0.024, 0.0), 0.012, 0.01, 0.005, 10, 0.0, trim) }) } k.b(vec3(0.12, 0.085, f - 0.003), vec3(0.12, 0.022, 0.012), 0.003, BLACK);
    // handle, corners of brass, aerial with a rag so that nobody walks into it
    k.pipe(&[vec3(-0.17, 0.3, 0.0), vec3(-0.17, 0.37, 0.0), vec3(0.17, 0.37, 0.0), vec3(0.17, 0.3, 0.0)], 0.03, 0.011, 8, BLACK); k.pipe(&[vec3(0.19, 0.3, 0.05), vec3(0.21, 0.52, 0.07), vec3(0.3, 0.74, 0.09)], 0.05, 0.005, 6, CHROME); k.ball(vec3(0.3, 0.74, 0.09), 0.011, 8, CHROME);
    let rag = grid(&lin(0.0, 1.0, 4), &lin(0.0, 1.0, 2), 180.0, |u, v| vec3(0.292 + u * 0.13, 0.72 - v * 0.075 * (1.0 - u * 0.4) - u * 0.02, 0.088 + (u * 6.0).sin() * 0.014)); k.put(sheet(rag), s(Mat::Fabric, 0xC2503E));
    if k.hi() { for x in [-0.217f32, 0.217] { for y in [0.05f32, 0.29] { k.rb(vec3(x * 0.985, if y < 0.1 { 0.046 } else { 0.294 }, -0.073), vec3(0.034, 0.03, 0.03), 0.01, 2, AMBER) } } }
}
fn camp_radio(k: &mut K) { radio(k, TEAL, CREAM) }
fn night_radio(k: &mut K) { radio(k, OXBLOOD, AMBER) }
pub static PROPS: &[Prop] = &[px("camp_radio", camp_radio, 0.5, 0.4, true, false), px("night_radio", night_radio, 0.5, 0.4, true, false), px("sand_fort", sand_fort, 7.5, 5.0, true, true), px("raft_slide", raft_slide, 6.0, 4.0, true, true), px("drift_line", drift_line, 2.5, 1.5, false, false)];
