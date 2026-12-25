//! The tower crane of the unfinished city block. Registered as `crane/<name>`. Origin of mast and jib: the mast's axis at street level.
//! Mast and stair come from the crane kit of the rig (`region_rig::mast`); jib, cab glass and ballast are its own. Floors: slab 0.35, ring and walk 36.35, ridge of the jib about 40.5.
//! Story: the masons went home at noon and left their last load of floor beams hanging over the street.
use crate::clutter::{px, util::*, Prop};
use crate::region_rig::{bar, mast, rail, wire};
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::PI;

const GRATE: S = s(Mat::Flat, 0x6E958D); const GLASS: S = s(Mat::Glass, 0x9FC9CF);
const PAINT: S = s(Mat::Flat, 0xD9A23A);
const SLAB: S = s(Mat::Concrete, 0xB9B4A8);
/// Top of the slab: here the stair begins. Eighteen flights of 2 m lead to the ring.
const BASE: f32 = 0.35;
const FLIGHTS: usize = 18;
pub const WALK: f32 = BASE + 2.0 * FLIGHTS as f32;
/// The jib from the axis, the end of its walk, and the trolley.
const LEN: f32 = 36.0;
/// The arm to the rear, a third of the front one, with four slabs of concrete in it.
const BACK: f32 = 12.4;
const END: f32 = 22.0;
const TROLLEY: f32 = 30.6;
/// The platform at the end of the walk: half its width, and its depth along the jib.
const WING: (f32, f32) = (3.7, 2.7);
/// Underside of the trolley and top of the slings.
const HOOK: (f32, f32) = (WALK + 2.62, 16.4);

/// Slab, a wall of ballast blocks round three sides of the stair (it begins at the open corner, +X -Z), the mast, and the glass and paint of its cab.
fn crane_mast(k: &mut K) {
    const HALF: f32 = 4.0; let c = vec3(0.0, BASE * 0.5 - 0.2, 0.0); let d = vec3(2.0 * HALF, BASE + 0.4, 2.0 * HALF); k.b(c, d, 0.04, SLAB); k.sb(c, d);
    // two layers, laid in bond, an iron eye in every upper block
    let (at, th, h) = (3.3f32, 0.95f32, 0.62f32); for (side, from, to) in [(0usize, -HALF + 0.2, HALF - 0.2), (1, -2.75, 2.75), (2, -2.75, 0.4)] {
        let place = |u: f32, y: f32| match side { 0 => vec3(-at, y, u), 1 => vec3(u, y, at), _ => vec3(u, y, -at) }; let dims = |l: f32| if side == 0 { vec3(th, h - 0.02, l - 0.03) } else { vec3(l - 0.03, h - 0.02, th) };
        for j in 0..2usize { let n = ((to - from) / 1.35).round().max(1.0) as usize - j; let l = (to - from) / (n + j) as f32; let off = from + l * 0.5 * j as f32; for i in 0..n { let u = off + l * (i as f32 + 0.5); let y = BASE + h * (j as f32 + 0.5); k.b(place(u, y), dims(l), 0.035, SLAB.k(0.86 + 0.045 * ((i * 2 + j + side) % 4) as f32)); if j == 1 && k.hi() { let e = place(u, y + h * 0.5 + 0.05); k.b(e, vec3(0.16, 0.1, 0.03), 0.0, INK) } } }
        let m = (from + to) * 0.5; k.sb(place(m, BASE + h), if side == 0 { vec3(th, 2.0 * h, to - from) } else { vec3(to - from, 2.0 * h, th) }) }
    mast(k, BASE, FLIGHTS, PAINT);
    // the kit's cab is open above its sill. Three windows hinged at the top stand open: glass that shows from the street and stops no bullet, in or out. Coral all round below, a hood
    let (x0, x1, y) = (2.5f32, 4.7f32, WALK); for (c, yaw, w) in [(vec3(x1, y + 2.26, 0.0), -PI * 0.5, 2.1f32), (vec3((x0 + x1) * 0.5, y + 2.26, 1.2), PI, 1.9), (vec3((x0 + x1) * 0.5, y + 2.26, -1.2), 0.0, 1.9)] {
        k.at(Mat4::from_translation(c) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(0.95), |k| { k.b(vec3(0.0, -0.62, -0.03), vec3(w - 0.1, 1.14, 0.025), 0.0, GLASS); for x in [-0.5f32, 0.5] { k.b(vec3(x * (w - 0.05), -0.62, -0.03), vec3(0.06, 1.24, 0.06), 0.0, INK) } for v in [-0.03f32, -1.21] { k.b(vec3(0.0, v, -0.03), vec3(w, 0.06, 0.06), 0.0, INK) } }) }
    k.b(vec3(x1 + 0.015, y + 0.4, 0.0), vec3(0.03, 1.14, 2.46), 0.0, CORAL); for z in [-1.215f32, 1.215] { k.b(vec3((x0 + x1) * 0.5, y + 0.4, z), vec3(x1 - x0, 1.14, 0.03), 0.0, CORAL) } k.b(vec3(x1 + 0.036, y + 0.52, 0.0), vec3(0.012, 0.16, 2.46), 0.0, CREAM);
    k.b(vec3(x1 - 0.85, y + 2.55, 0.0), vec3(2.6, 0.1, 2.8), 0.02, CORAL); for z in [-1.0f32, 1.0] { k.rod(vec3(1.2, y - 2.4, z), vec3(x1 - 0.2, y - 0.15, z), 0.06, 7, PAINT) }
    if CAB_ROOM && k.lod < 2 { cab_room(k, y) }
}
pub const CAB_ROOM: bool = true;
/// Inside the cab (its shell comes from the kit): painted metal, the coral of the outside running over the sills, a seat that looks out over +X, a console with two levers at the driver's right hand, a board with three gauges.
/// The locker stands at z = -0.55; the floor from the door to the seat stays free, 1.2 x 1.2 m. Only the seat has a collider, low enough to step on.
fn cab_room(k: &mut K, y: f32) {
    const INNER: S = s(Mat::MetalPainted, 0xA9BDB2); const CUSHION: S = s(Mat::Fabric, 0x9A4438); let v = |x: f32, h: f32, z: f32| vec3(x, y + h, z);
    for (c, d) in [(v(4.574, 0.5, 0.0), vec3(0.012, 1.0, 2.16)), (v(3.6, 0.5, 1.074), vec3(1.96, 1.0, 0.012)), (v(3.6, 0.5, -1.074), vec3(1.96, 1.0, 0.012)), (v(2.626, 0.5, 0.64), vec3(0.012, 1.0, 0.88))] { k.b(c, d, 0.0, INNER) }
    // coral over every edge: sills, corner posts, the end of the wall beside the door and its side towards the ring
    for (c, d) in [(v(4.64, 1.012, 0.0), vec3(0.16, 0.03, 2.44)), (v(3.6, 1.012, 1.14), vec3(2.2, 0.03, 0.16)), (v(3.6, 1.012, -1.14), vec3(2.2, 0.03, 0.16)), (v(2.56, 1.012, 0.7), vec3(0.16, 0.03, 1.04)), (v(2.56, 0.5, 0.193), vec3(0.14, 1.0, 0.014)), (v(2.493, 0.5, 0.7), vec3(0.014, 1.0, 1.0))] { k.b(c, d, 0.0, CORAL) }
    for x in [2.56f32, 4.64] { for z in [-1.14f32, 1.14] { k.b(v(x, 1.66, z), vec3(0.14, 1.27, 0.14), 0.0, CORAL) } } if !k.hi() { return }
    // frames of the windows, a lining under the roof with a round lamp, a rubber mat
    for h in [1.045f32, 2.27] { k.b(v(4.57, h, 0.0), vec3(0.03, 0.04, 2.14), 0.0, INK); for z in [-1.07f32, 1.07] { k.b(v(3.6, h, z), vec3(1.94, 0.04, 0.03), 0.0, INK) } } k.b(v(3.6, 2.294, 0.0), vec3(1.96, 0.012, 2.1), 0.0, CREAM); k.at(t(3.3, y + 2.288, 0.1) * rx(PI), |k| { k.c(Vec3::ZERO, 0.11, 0.1, 0.03, 16, 0.0, INK); k.dome(vec3(0.0, 0.028, 0.0), 0.085, 0.04, 14, LAMP) });
    k.b(v(3.25, 0.006, 0.45), vec3(1.15, 0.012, 1.1), 0.0, BLACK); for i in 0..9 { k.b(v(2.75 + 0.125 * i as f32, 0.015, 0.45), vec3(0.03, 0.008, 1.04), 0.0, BLACK.k(1.5)) }
    // the seat: a cushion sat hollow and rubbed pale, the back leaning, one arm rest
    let (sx, sz) = (4.14f32, 0.5f32); k.c(v(sx, 0.0, sz), 0.17, 0.14, 0.03, 16, 0.006, INK); k.rod(v(sx, 0.02, sz), v(sx, 0.36, sz), 0.045, 10, CHROME); k.b(v(sx, 0.37, sz), vec3(0.4, 0.03, 0.4), 0.006, INK); k.rb(v(sx, 0.43, sz), vec3(0.46, 0.11, 0.46), 0.045, 3, CUSHION); k.rb(v(sx + 0.02, 0.482, sz), vec3(0.3, 0.014, 0.3), 0.006, 2, CUSHION.k(1.45));
    let lean = Quat::from_rotation_z(0.16); k.rbr(v(sx - 0.25, 0.78, sz), vec3(0.1, 0.56, 0.44), 0.045, 3, lean, CUSHION); k.rbr(v(sx - 0.198, 0.79, sz), vec3(0.012, 0.36, 0.28), 0.005, 2, lean, CUSHION.k(1.4)); k.rod(v(sx - 0.18, 0.4, sz), v(sx - 0.27, 0.66, sz), 0.025, 7, INK); k.rb(v(sx - 0.02, 0.68, sz - 0.25), vec3(0.32, 0.045, 0.06), 0.018, 2, BLACK); k.rod(v(sx - 0.12, 0.38, sz - 0.24), v(sx - 0.06, 0.67, sz - 0.25), 0.015, 6, INK); k.sb(v(sx, 0.24, sz), vec3(0.46, 0.48, 0.46));
    // the console and its two levers, one pushed forward, one pulled back; two buttons before them
    k.b(v(4.2, 0.32, 0.975), vec3(0.62, 0.64, 0.19), 0.015, TEAL); k.b(v(4.2, 0.646, 0.975), vec3(0.64, 0.016, 0.21), 0.003, INK); for (x, d, c) in [(4.08f32, 0.09f32, CORAL), (4.32, -0.07, CREAM)] { k.b(v(x, 0.658, 0.975), vec3(0.15, 0.01, 0.05), 0.0, BLACK); k.cone(v(x, 0.65, 0.975), v(x + d, 0.87, 0.965), 0.013, 0.01, 8, CHROME); k.ball(v(x + d * 1.06, 0.885, 0.964), 0.032, 10, c) } for (x, c) in [(4.18f32, CORAL), (4.23, AMBER)] { k.c(v(x, 0.654, 0.91), 0.016, 0.014, 0.014, 10, 0.003, c) }
    // the board under the front window
    k.at(t(4.5, y + 1.13, 0.5) * rz(-0.28), |k| { k.b(Vec3::ZERO, vec3(0.05, 0.2, 0.62), 0.01, INK); for (i, turn) in [0.9f32, -0.4, 2.2].into_iter().enumerate() { let z = -0.2 + 0.2 * i as f32; k.at(t(-0.025, 0.0, z) * rz(PI * 0.5), |k| { k.c(Vec3::ZERO, 0.08, 0.078, 0.012, 18, 0.003, CHROME); k.c(vec3(0.0, 0.01, 0.0), 0.066, 0.066, 0.005, 18, 0.0, CREAM); k.at(ry(turn), |k| k.b(vec3(0.0, 0.0165, 0.02), vec3(0.008, 0.003, 0.07), 0.0, CORAL)); for j in 0..7 { k.at(ry(-1.9 + 0.63 * j as f32), |k| k.b(vec3(0.0, 0.016, 0.055), vec3(0.005, 0.002, 0.014), 0.0, INK)) } }) } });
    // what he drank from
    k.c(v(4.63, 1.027, -0.72), 0.045, 0.045, 0.2, 14, 0.006, AMBER); k.c(v(4.63, 1.227, -0.72), 0.04, 0.036, 0.06, 14, 0.006, CREAM);
}
/// Width of what is thinner than a hand, by detail level: true to life near by, wider far away, where it would break up into dots.
fn thin(k: &K, w: f32) -> f32 { w * [1.0, 2.0, 3.6][k.lod.min(2) as usize] }
/// The jib: three chords with a zigzag between them, ties from the mast's head, slabs in the rear arm; the walk is a grating one sees the sky through, railed at its end.
fn crane_jib(k: &mut K) {
    let (u, d, w) = (WALK + 4.1, WALK + 2.9, 0.62f32); let tip = vec3(0.0, d + 0.35, -LEN); for x in [-w, w] { bar(k, vec3(x, d, BACK), vec3(x, d, -LEN), 0.18, 0.18, false, PAINT) } bar(k, vec3(0.0, u, BACK - 0.6), vec3(0.0, u, -3.0), 0.2, 0.2, false, PAINT); bar(k, vec3(0.0, u, -3.0), tip, 0.2, 0.2, false, PAINT);
    let n = [18, 9, 5][k.lod.min(2) as usize]; let top = |z: f32| if z > -3.0 { u } else { lerp(u, tip.y, (-3.0 - z) / (LEN - 3.0)) }; for i in 0..n { let at = |f: f32| lerp(BACK - 0.6, -LEN, f / n as f32); let (z0, m, z1) = (at(i as f32), at(i as f32 + 0.5), at(i as f32 + 1.0));
        for x in [-w, w] { wire(k, vec3(x, d, z0), vec3(0.0, top(m), m), 0.1, PAINT); wire(k, vec3(0.0, top(m), m), vec3(x, d, z1), 0.1, PAINT) } if k.lod < 2 { wire(k, vec3(-w, d, z0), vec3(w, d, z1), 0.08, PAINT) } }
    for z in [-LEN * 0.68, BACK - 1.0] { for x in [-0.5f32, 0.5] { let w = thin(k, 0.14); wire(k, vec3(x, WALK + 5.1, 0.0), vec3(x * 0.4, top(z), z), w, INK) } } k.sb(vec3(0.0, WALK + 3.45, (BACK - LEN) * 0.5), vec3(1.3, 1.3, BACK + LEN));
    // counterweight: four slabs side by side, each on its own two hooks over the chords
    for i in 0..4 { let z = BACK - 0.75 - 0.78 * i as f32; k.b(vec3(0.0, WALK + 1.95, z), vec3(1.9, 2.5, 0.6), 0.05, SLAB.k([0.94, 0.82, 1.0, 0.88][i])); for x in [-w, w] { k.b(vec3(x, d + 0.12, z), vec3(0.3, 0.3, 0.2), 0.0, INK) } } k.sb(vec3(0.0, WALK + 1.95, BACK - 1.92), vec3(1.9, 2.5, 2.94));
    // the walk: two side beams, long bars, and rungs; far away one plate
    let (a, e) = (-3.0f32, -END); let mid = (a + e) * 0.5; if k.lod > 1 { k.b(vec3(0.0, WALK - 0.05, mid), vec3(1.2, 0.08, a - e), 0.0, GRATE) } else {
        for x in [-0.55f32, 0.55] { k.b(vec3(x, WALK - 0.1, mid), vec3(0.1, 0.2, a - e), 0.0, GRATE) } let m = if k.hi() { 7 } else { 3 }; for i in 0..m { let x = -0.5 + (i as f32 + 0.5) / m as f32; k.b(vec3(x, WALK - 0.03, mid), vec3(0.05, 0.06, a - e), 0.0, GRATE) } let n = if k.hi() { 38 } else { 12 }; for i in 0..=n { let z = lerp(a - 0.05, e + 0.05, i as f32 / n as f32); k.b(vec3(0.0, WALK - 0.05, z), vec3(1.04, 0.05, 0.07), 0.0, GRATE.k(0.9)) } }
    k.sb(vec3(0.0, WALK - 0.1, mid), vec3(1.2, 0.2, a - e)); let (back, front) = (WING.1 - END, 0.06 - END); for x in [-0.56f32, 0.56] { rail(k, vec3(x, WALK, back), vec3(x, WALK, -4.4)); for z in [-END * 0.72, -END * 0.44] { wire(k, vec3(x, WALK, z), vec3(x, d, z), 0.09, INK) } }
    // at its end a platform to both sides, clear of the jib overhead: here the cargo line begins (pal_sandbox sites.rs, `off_the_crane`)
    let zm = (back + front) * 0.5; for q in [-1.0f32, 1.0] { let c = vec3(q * (WING.0 + 0.6) * 0.5, WALK - 0.1, zm); let size = vec3(WING.0 - 0.6, 0.2, back - front + 0.12); if k.lod > 1 { k.b(c, size, 0.0, GRATE) } else { for z in [back, front] { k.b(vec3(c.x, WALK - 0.1, z), vec3(size.x, 0.2, 0.1), 0.0, GRATE) } k.b(vec3(q * (WING.0 - 0.05), WALK - 0.1, zm), vec3(0.1, 0.2, size.z), 0.0, GRATE); let n = if k.hi() { 12 } else { 6 }; for i in 0..n { let z = lerp(front, back, (i as f32 + 0.5) / n as f32); k.b(vec3(c.x, WALK - 0.03, z), vec3(size.x, 0.06, 0.07), 0.0, GRATE.k(0.95)) } }
        k.sb(c, size); let o = q * (WING.0 - 0.06); /* a loading gate: no rail, a coral edge */ rail(k, vec3(o, WALK, front), vec3(o, WALK, front + 0.45)); rail(k, vec3(o, WALK, back - 0.45), vec3(o, WALK, back)); k.b(vec3(q * (WING.0 - 0.14), WALK + 0.008, zm), vec3(0.26, 0.016, back - front - 0.9), 0.0, CORAL); rail(k, vec3(q * 0.56, WALK, back), vec3(o, WALK, back)); for z in [front, back] { wire(k, vec3(o, WALK, z), vec3(q * w, d, z), 0.09, INK) } } rail(k, vec3(-WING.0 + 0.06, WALK, front), vec3(WING.0 - 0.06, WALK, front));
    let y = WALK + 2.72; k.b(vec3(0.0, y, -TROLLEY), vec3(1.6, 0.2, 0.9), 0.03, INK); for x in [-0.62f32, 0.62] { for z in [-0.3f32, 0.3] { k.rod(vec3(x - 0.13, y + 0.11, z - TROLLEY), vec3(x + 0.13, y + 0.11, z - TROLLEY), 0.1, 8, CHROME) } }
    k.rod(vec3(-0.4, WALK + 3.3, 2.4), vec3(0.4, WALK + 3.3, 2.4), 0.3, 12, INK); k.rod(vec3(0.0, WALK + 3.55, 2.4), vec3(0.0, y + 0.1, -TROLLEY), thin(k, 0.03), 4, INK);
    k.rod(vec3(0.0, HOOK.0, -TROLLEY), vec3(0.0, HOOK.1 + 0.5, -TROLLEY), thin(k, 0.06), 5, INK);
}
/// The last load: hook, slings, and two layers of floor beams on timbers. Origin on the rope's axis at street level. A mesh of its own: a shot through the rope lets it fall (pal_living loads.rs has its measures).
fn load(k: &mut K) {
    let top = HOOK.1;
    k.rb(vec3(0.0, top + 0.42, 0.0), vec3(0.3, 0.5, 0.2), 0.05, 2, CORAL); k.rod(vec3(0.0, top + 0.2, 0.0), vec3(0.0, top - 0.02, 0.0), 0.05, 7, CHROME);
    let y = top - 2.2; for x in [-1.3f32, 1.3] { for z in [-0.8f32, 0.8] { k.rod(vec3(0.0, top, 0.0), vec3(x, y, z), 0.018, 4, INK) } k.b(vec3(x, y - 0.98, 0.0), vec3(0.14, 0.14, 1.7), 0.01, TIMBER_D); for z in [-0.81f32, 0.81] { k.b(vec3(x, y - 0.45, z), vec3(0.09, 0.95, 0.02), 0.0, INK) } k.b(vec3(x, y + 0.02, 0.0), vec3(0.09, 0.02, 1.64), 0.0, INK) }
    for (j, w) in [(0usize, 0.86f32), (1, 1.0)] { let yy = y - 0.69 + 0.46 * j as f32; for i in 0..4 { let z = -0.6 + 0.4 * i as f32; let c = vec3(0.05 * (i as f32 - 1.5) * w, yy, z); k.b(c, vec3(4.2, 0.4, 0.37), 0.02, SLAB.k(0.9 + 0.05 * ((i + j) % 3) as f32)); if k.hi() { for e in [-2.102f32, 2.102] { k.b(c + Vec3::X * e, vec3(0.012, 0.16, 0.14), 0.0, INK) } } } }
    k.sb(vec3(0.0, y - 0.48, 0.0), vec3(4.3, 1.0, 1.66));
}
/// One floor beam, as it lies about after the fall.
fn beam(k: &mut K) { k.b(Vec3::ZERO, vec3(4.2, 0.4, 0.37), 0.02, SLAB.k(0.95)); for e in [-2.102f32, 2.102] { k.b(Vec3::X * e, vec3(0.012, 0.16, 0.14), 0.0, INK) } }
pub const PROPS: &[Prop] = &[px("load", load, 42.0, 5.0, false, true), px("beam", beam, 42.0, 5.0, false, false), px("mast", crane_mast, 42.0, 4.2, false, true), px("jib", crane_jib, 42.0, 5.0, false, true)];
