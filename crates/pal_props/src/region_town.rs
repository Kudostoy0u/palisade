//! Props that only today's towns use (`pal_world::places::towns`). Registered as `town/<name>`.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS. Contract: origin at ground centre, metres, front = -Z.
//! The two stacks and the forklift are cover: 1.2 m or higher, a metre wide, no slit, one object each, so that nothing is left hanging when it breaks.
use crate::clutter::{pallet, px, tub, util::*, Prop};
use pal_core::math::*;
use pal_core::*;

const IRON: S = s(Mat::MetalPainted, 0x4A5160);
const SEAM: S = s(Mat::Rubber, 0x2B3040);
const TYRE: S = s(Mat::Rubber, 0x34363F);

pub const PROPS: &[Prop] = &[px("tub", plain_tub, 1.0, 0.9, true, false), px("tub_stack", tub_stack, 1.2, 0.9, true, false), px("pallet_stack", pallet_stack, 1.1, 0.9, true, false), px("forklift", forklift, 1.8, 0.9, true, false)];

/// A bathtub straight from the factory; the outside takes the tint. Size, feet and colliders are those of `clutter/bathtub`.
fn plain_tub(k: &mut K) { tub(k, PAINT) }

/// White, as most of the order was.
const WHITE_OUT: S = s(Mat::MetalPainted, 0xFBF8F2);

/// Two tubs still packed: pallet, tub, pallet, tub, pallet as a lid, 1.53 m. The upper one takes the tint, the lower one is white. The feet stand between the boards, so the belly rests on the wood.
fn tub_stack(k: &mut K) {
    for (y, turn) in [(0.0f32, 0.0f32), (0.69, 0.05), (1.38, -0.04)] { k.at(t(0.0, y, 0.0) * ry(turn), pallet) }
    k.jit = 0.05; for (y, turn, out) in [(0.08f32, 0.0f32, WHITE_OUT), (0.77, 0.05, PAINT)] { k.at(t(0.0, y, 0.0) * ry(turn), |k| tub(k, out)) }
}

/// Nine empty pallets, put down in a hurry: 1.35 m. Only the lowest and the top one have their bevels and small parts.
fn pallet_stack(k: &mut K) {
    for i in 0..9i32 { let a = hash2(i, 3, 17) - 0.5; let b = hash2(i, 9, 17) - 0.5; let lod = k.lod; if !matches!(i, 0 | 8) { k.lod = lod.max(1) } k.at(t(a * 0.07, i as f32 * 0.15, b * 0.07) * ry(a * 0.16), pallet); k.lod = lod }
}

/// Small yard forklift, forks down: 1.1 m wide, 1.95 m without the forks, 2.16 m high. Body takes the tint; ink weight at the back, coral guard over the seat.
fn forklift(k: &mut K) {
    let hi = k.hi(); let lo = k.lod == 2;
    // body: floor, bonnet, the cast weight behind the driver
    k.b(vec3(0.0, 0.40, 0.06), vec3(0.94, 0.30, 1.50), 0.04, PAINT); k.b(vec3(0.0, 0.76, 0.36), vec3(0.84, 0.46, 0.72), 0.05, PAINT);
    k.rb(vec3(0.0, 0.76, 0.88), vec3(1.06, 0.96, 0.46), 0.13, 2, INK); if !lo { k.b(vec3(0.0, 0.62, 1.10), vec3(0.62, 0.05, 0.05), 0.0, SEAM); k.b(vec3(0.0, 0.70, 1.10), vec3(0.62, 0.05, 0.05), 0.0, SEAM); k.text_b(vec3(0.0, 0.93, 1.115), "BALLAST 3", 0.12, 0.006, CREAM) }
    // dashboard, wheel, levers, seat
    k.b(vec3(0.0, 0.86, -0.60), vec3(0.86, 0.72, 0.13), 0.03, PAINT); if !lo { k.b(vec3(0.0, 0.565, -0.27), vec3(0.84, 0.03, 0.52), 0.0, GALV) }
    k.rb(vec3(0.0, 1.04, 0.36), vec3(0.50, 0.12, 0.48), 0.04, 1, SEAM); k.rbr(vec3(0.0, 1.30, 0.60), vec3(0.46, 0.46, 0.10), 0.04, 1, Quat::from_rotation_x(0.12), SEAM);
    if !lo { k.rod(vec3(0.0, 0.98, -0.52), vec3(0.0, 1.20, -0.28), 0.022, 8, INK); k.at(t(0.0, 1.21, -0.27) * rx(0.82), |k| { k.ring(Vec3::ZERO, 0.16, 0.014, 18, SEAM); k.rod(vec3(-0.16, 0.0, 0.0), vec3(0.16, 0.0, 0.0), 0.010, 6, SEAM) }); for x in [0.26f32, 0.33] { k.rod(vec3(x, 1.18, -0.56), vec3(x, 1.36, -0.48), 0.010, 6, CHROME); k.ball(vec3(x, 1.37, -0.475), 0.024, 8, CORAL) } }
    // guard: four posts, a frame, bars over the driver's head, a lamp
    k.mir(|k| { k.beam(vec3(0.44, 0.86, -0.60), vec3(0.42, 2.08, -0.36), 0.06, 0.06, 0.01, CORAL); k.beam(vec3(0.44, 1.18, 0.82), vec3(0.42, 2.08, 0.62), 0.06, 0.06, 0.01, CORAL); k.beam(vec3(0.42, 2.10, -0.42), vec3(0.42, 2.10, 0.68), 0.07, 0.07, 0.012, CORAL) });
    let bars = if lo { 3 } else { 6 }; for i in 0..bars { let n = (bars - 1) as f32; k.b(vec3(0.0, 2.10, -0.40 + 1.06 * i as f32 / n), vec3(0.80, 0.045, if lo { 0.12 } else { 0.05 }), 0.008, CORAL) }
    if !lo { k.c(vec3(0.0, 2.12, 0.56), 0.05, 0.045, 0.09, 10, 0.008, AMBER) }
    // mast with its chains, carriage and the two forks on the ground
    k.mir(|k| { k.b(vec3(0.33, 1.08, -0.84), vec3(0.09, 2.04, 0.12), 0.01, INK); if !lo { k.b(vec3(0.24, 1.02, -0.86), vec3(0.06, 1.90, 0.08), 0.0, IRON); k.rod(vec3(0.10, 0.30, -0.84), vec3(0.10, 1.96, -0.84), 0.014, 6, IRON) } });
    for y in [0.24f32, 1.30, 2.06] { k.b(vec3(0.0, y, -0.82), vec3(0.72, 0.09, 0.08), 0.01, INK) } if !lo { k.rod(vec3(0.0, 0.26, -0.82), vec3(0.0, 1.28, -0.82), 0.038, 10, CHROME) }
    for y in [0.22f32, 0.50] { k.b(vec3(0.0, y, -0.945), vec3(0.86, 0.08, 0.05), 0.008, SEAM) }
    k.mir(|k| { k.b(vec3(0.25, 0.34, -0.99), vec3(0.11, 0.60, 0.045), 0.006, IRON); k.b(vec3(0.25, 0.055, -1.50), vec3(0.11, 0.04, 1.06), 0.006, IRON); if hi { k.b(vec3(0.25, 0.055, -1.98), vec3(0.112, 0.042, 0.10), 0.0, CORAL) } });
    // wheels: the big ones carry the load
    k.mir(|k| for (z, r, w) in [(-0.52f32, 0.29f32, 0.20f32), (0.72, 0.23, 0.17)] { let x = 0.45; k.rod(vec3(x - w * 0.5, r, z), vec3(x + w * 0.5, r, z), r, 20, TYRE); k.rod(vec3(x + w * 0.5 - 0.02, r, z), vec3(x + w * 0.5 + 0.012, r, z), r * 0.58, 14, CREAM); if hi { k.rod(vec3(x + w * 0.5, r, z), vec3(x + w * 0.5 + 0.03, r, z), r * 0.2, 8, IRON) } });
    if !lo { k.mir(|k| { k.at(t(0.34, 1.12, -0.68) * rx(-1.5708), |k| k.c(Vec3::ZERO, 0.06, 0.065, 0.05, 12, 0.006, CREAM)); k.b(vec3(0.40, 0.98, 1.115), vec3(0.10, 0.06, 0.02), 0.0, TAIL) }) }
    k.sb(vec3(0.0, 0.60, 0.88), vec3(1.06, 1.26, 0.46)); k.sb(vec3(0.0, 0.62, -0.72), vec3(0.94, 1.20, 0.36)); k.sb(vec3(0.0, 0.55, 0.06), vec3(0.94, 0.98, 1.40)); k.sb(vec3(0.0, 1.62, -0.84), vec3(0.76, 0.96, 0.14)); k.sb(vec3(0.0, 2.10, 0.13), vec3(0.92, 0.08, 1.16)); k.sb(vec3(0.0, 0.04, -1.50), vec3(0.62, 0.08, 1.06));
}
