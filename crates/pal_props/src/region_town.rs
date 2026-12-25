//! Props that only today's towns use (`pal_world::places::towns`). Registered as `town/<name>`.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS. Contract: origin at ground centre, metres, front = -Z.
//! The two stacks and the forklift are cover: 1.2 m or higher, a metre wide, no slit, one object each, so that nothing is left hanging when it breaks.
use crate::clutter::{pallet, px, tub, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;

const IRON: S = s(Mat::MetalPainted, 0x4A5160);
const SEAM: S = s(Mat::Rubber, 0x2B3040);
const TYRE: S = s(Mat::Rubber, 0x34363F);

pub const PROPS: &[Prop] = &[px("tub", plain_tub, 1.0, 0.9, true, false), px("tub_stack", tub_stack, 1.2, 0.9, true, false), px("pallet_stack", pallet_stack, 1.1, 0.9, true, false), px("forklift", forklift, 1.8, 0.9, true, false),
    px("screen", screen, 10.0, 9.0, false, true), px("lorry", lorry, 4.0, 1.6, true, false), px("popcorn", popcorn, 2.0, 9.0, true, false), px("speaker", speaker, 0.8, 9.0, true, false), px("tub_seat", tub_seat, 1.0, 0.9, true, false), px("marquee", marquee, 3.0, 1.5, true, false), px("snack_hut", snack_hut, 3.4, 1.5, true, false), px("boat_shed", boat_shed, 3.4, 1.5, true, false), px("stall_board", stall_board, 1.2, 9.0, false, false),
    px("ashore", ashore, 4.0, 2.0, true, false), px("boot_row", boot_row, 2.7, 9.0, true, false), px("boot_trail", boot_trail, 2.8, 9.0, true, false), px("wind_shelter", wind_shelter, 2.8, 1.5, true, false), px("bean_boat", bean_boat, 2.0, 9.0, true, false)];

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

// ---------- the drive-in behind the port ----------
const BOARD: S = s(Mat::WoodPainted, 0xF7F3EA);
const BULB: S = s(Mat::Emissive, 0xFFDFA0).glow(60);
const CORN: S = s(Mat::Fabric, 0xF8E9B8);
const CLOTH: S = s(Mat::Fabric, 0xF1E7D2);
const PETROL: S = s(Mat::WoodPainted, 0x2F6E78);
/// Middle of the hole in the screen; `gone` gives its outline. The lorry is 2.3 m wide and 3.15 m high, 5.2 m with the bag.
const HOLE: f32 = 4.5;

/// Turns a surface so that its triangles look away from `c` (`out`) or towards it. `grid` leaves the winding to whoever draws the shape.
fn facing(mut m: MeshData, c: Vec3, out: bool) -> MeshData {
    let sum: f32 = m.idx.chunks(3).map(|t| { let q = |i: usize| m.verts[t[i] as usize].p(); (q(1) - q(0)).cross(q(2) - q(0)).dot((q(0) + q(1) + q(2)) / 3.0 - c) }).sum();
    if (sum > 0.0) != out { for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } m
}

/// The screen, 18 x 8.4 m of white boards on seven posts, 9.4 m high; the audience is at -Z. The popcorn lorry went through it right of the middle (+X) and took two posts and a rail along: the hole has the outline of the lorry with the big popcorn bag on its roof, torn boards all round, planks in the grass on both sides.
fn screen(k: &mut K) {
    let lo = k.lod == 2; let hx = HOLE; k.jit = 0.035; let (y0, h, rows) = (0.5f32, 0.3f32, 28usize); let step = match k.lod { 0 => 1, 1 => 2, _ => 4 }; let raw = s(Mat::WoodRough, 0xC98F55);
    for j in (0..rows).step_by(step) { let hh = h * step as f32; let y = y0 + j as f32 * h + hh * 0.5; let gap = if lo { 0.0 } else { 0.014 }; let hw = gone(y);
        if hw <= 0.0 { let c = -3.0 + 1.5 * ((j * 7) % 5) as f32; for (a, b) in [(-9.0, c - gap * 0.5), (c + gap * 0.5, 9.0)] { k.b(vec3((a + b) * 0.5, y, 0.0), vec3(b - a, hh - gap, 0.05), 0.0, BOARD) } continue }
        for sg in [-1.0f32, 1.0] { let long = (j as i32 + (sg > 0.0) as i32) % 2 == 0; let rag = if lo { 0.0 } else if long { -0.12 - 0.34 * hash2(j as i32, sg as i32, 41) } else { 0.10 + 0.30 * hash2(j as i32, sg as i32, 43) };
            let e = hx + sg * (hw + rag); let far = 9.0 * sg; k.b(vec3((e + far) * 0.5, y, 0.0), vec3((far - e).abs(), hh - gap, 0.05), 0.0, BOARD);
            if lo { continue } // the torn end shows raw wood, and a splinter points the way the lorry went
            k.b(vec3(e - sg * 0.05, y - 0.03, 0.004), vec3(0.14, (hh - gap) * 0.62, 0.045), 0.0, raw); if long { let a = vec3(e + sg * 0.05, y, 0.03); k.beam(a, a + vec3(-sg * (0.22 + 0.2 * hash2(j as i32, 5, 6)), 0.10 * (hash2(j as i32, 7, 6) - 0.5), 0.42), 0.035, 0.12, 0.0, raw) } } }
    // two boards hang by their last nail
    if !lo { for (x, y, a, l) in [(hx - 1.55f32, 5.1f32, 1.15f32, 1.5f32), (hx + 1.7, 4.7, -1.32, 1.2)] { let d = vec3(a.cos() * a.signum(), -a.abs().sin(), 0.0) * l; k.br(vec3(x, y, -0.06) + d * 0.5, vec3(l, 0.27, 0.04), 0.004, Quat::from_rotation_z(d.y.atan2(d.x)), BOARD) } }
    // ink frame, broken below; a row of bulbs along the top, one of them dead
    let yt = y0 + rows as f32 * h; k.b(vec3(0.0, yt + 0.13, -0.01), vec3(18.7, 0.28, 0.16), 0.02, INK); for x in [-9.17f32, 9.17] { k.b(vec3(x, (y0 + yt) * 0.5, -0.01), vec3(0.34, yt - y0 + 0.1, 0.16), 0.02, INK) }
    let g = gone(1.0); for (a, b) in [(-9.3f32, hx - g - 0.3), (hx + g + 0.4, 9.3)] { k.b(vec3((a + b) * 0.5, y0 - 0.12, -0.01), vec3(b - a, 0.26, 0.16), 0.02, INK) }
    if !lo { for i in 0..19 { k.ball(vec3(-9.0 + i as f32, yt + 0.33, -0.02), 0.07, 8, if i == 13 { SEAM } else { BULB }) } }
    // posts, rails and struts at the back; where the lorry passed, two posts are stumps and hang from the rail
    for i in 0..7 { let x = -9.0 + 3.0 * i as f32; let top = 8.9f32; if (x - hx).abs() < 2.0 { let c = 4.55 + 0.25 * (i % 2) as f32; k.b(vec3(x, (top + c) * 0.5, 0.17), vec3(0.26, top - c, 0.24), 0.02, TIMBER_D); k.b(vec3(x, -0.72, 0.17), vec3(0.26, 1.96, 0.24), 0.02, TIMBER_D);
            if !lo { for (yy, sg) in [(c, -1.0f32), (0.26, 1.0)] { for q in 0..3 { let u = -0.08 + 0.08 * q as f32; k.beam(vec3(x + u, yy, 0.17), vec3(x + u * 1.3, yy + sg * (0.10 + 0.07 * ((q + i) % 3) as f32), 0.24), 0.07, 0.16, 0.0, raw) } } } }
        else { k.b(vec3(x, 3.45, 0.17), vec3(0.26, 10.9, 0.24), 0.02, TIMBER_D) }
        let (a, b) = (vec3(x, 7.0, 0.3), vec3(x, -1.6, 4.6)); k.beam(a, b, 0.2, 0.2, 0.015, TIMBER_D.k(1.1)); let d = b - a; k.sbr((a + b) * 0.5, vec3(0.2, 0.2, d.length()), Quat::from_rotation_arc(Vec3::Z, d.normalize())) }
    for y in [6.6f32, 8.5] { k.b(vec3(0.0, y, 0.36), vec3(18.2, 0.16, 0.14), 0.01, TIMBER_D.k(1.05)) } for (a, b) in [(-9.1f32, hx - gone(4.6) - 0.15), (hx + gone(4.6) + 0.1, 9.1)] { k.b(vec3((a + b) * 0.5, 4.6, 0.36), vec3(b - a, 0.16, 0.14), 0.01, TIMBER_D.k(1.05)) }
    if !lo { for x in [-9.0f32, -3.0] { k.beam(vec3(x, 0.9, 0.4), vec3(x + 3.0, 4.4, 0.4), 0.05, 0.14, 0.0, TIMBER_D) } }
    // boards that came off: most flew along with the lorry, some fell on the side of the audience
    if !lo { for (i, (x, z, a)) in [(1.2f32, -1.3f32, 0.5f32), (2.3, -2.7, -0.7), (6.9, -1.1, 1.9), (7.6, -2.6, 0.2), (6.3, -3.1, -0.4), (0.2, -0.7, 0.1), (1.6, 2.2, 1.2), (7.3, 2.4, 0.5), (8.1, 4.4, -0.8)].into_iter().enumerate() { let l = 0.9 + 0.22 * (i % 4) as f32; k.at(t(x, 0.035 + 0.02 * (i % 2) as f32, z) * ry(a), |k| { k.br(Vec3::ZERO, vec3(l, 0.045, 0.27), 0.004, Quat::from_rotation_z(0.03), BOARD); k.b(vec3(l * 0.5 + 0.05, 0.0, 0.03), vec3(0.16, 0.035, 0.17), 0.0, raw) }) } }
    // solid where there are boards: two sides, the shoulders beside the bag, the part above
    let (w0, w1, y1, y2) = (gone(1.0), gone(4.4), 3.3f32, 5.6f32); for sg in [-1.0f32, 1.0] { let (a, b) = (hx + sg * (w0 + 0.05), 9.3 * sg); k.sb(vec3((a + b) * 0.5, 3.6, 0.1), vec3((b - a).abs(), 10.6, 0.3)); k.sb(vec3(hx + sg * (w0 + w1 + 0.05) * 0.5, (y1 + 8.9) * 0.5, 0.1), vec3(w0 - w1 + 0.05, 8.9 - y1, 0.3)) }
    k.sb(vec3(hx, (y2 + 8.9) * 0.5, 0.1), vec3(w1 * 2.0 + 0.1, 8.9 - y2, 0.3));
}
/// Half the width of the hole at a height; 0 = the boards are whole there.
fn gone(y: f32) -> f32 { if y < 3.3 { 2.15 } else if y < 5.6 { 1.55 } else { 0.0 } }


/// Popcorn lorry, 7.4 m long, 2.3 m wide, 3.15 m high, front -Z. The back doors stand open and the load bed can be walked into; two boards of the screen are still on its nose. The body takes the tint.
fn lorry(k: &mut K) {
    let lo = k.lod == 2; let white = s(Mat::MetalPainted, 0xF4EFE3);
    // frame, bonnet, cab
    k.b(vec3(0.0, 0.62, 0.0), vec3(0.95, 0.24, 7.0), 0.02, INK); k.rb(vec3(0.0, 1.08, -2.95), vec3(2.16, 1.0, 1.5), 0.10, 2, PAINT); k.rb(vec3(0.0, 1.95, -2.72), vec3(2.04, 1.0, 1.05), 0.12, 2, PAINT); k.b(vec3(0.0, 2.47, -2.72), vec3(1.9, 0.08, 0.95), 0.03, white);
    k.b(vec3(0.0, 1.96, -3.25), vec3(1.72, 0.66, 0.03), 0.01, GLASS_D); if !lo { k.mir(|k| { k.b(vec3(1.025, 1.96, -2.78), vec3(0.03, 0.58, 0.72), 0.01, GLASS_D); k.b(vec3(1.09, 1.3, -2.46), vec3(0.03, 0.04, 0.16), 0.0, CHROME); k.rod(vec3(1.0, 1.75, -3.2), vec3(1.26, 1.8, -3.3), 0.014, 6, INK); k.b(vec3(1.29, 1.85, -3.3), vec3(0.05, 0.32, 0.18), 0.02, INK) }) }
    // face: grille, a bumper that hangs on one side, one lamp out
    k.b(vec3(0.0, 1.02, -3.715), vec3(1.2, 0.5, 0.05), 0.01, INK); if !lo { for i in 0..5 { k.b(vec3(0.0, 0.85 + 0.09 * i as f32, -3.745), vec3(1.12, 0.03, 0.03), 0.0, CHROME) } } k.br(vec3(0.05, 0.56, -3.80), vec3(2.2, 0.2, 0.12), 0.02, Quat::from_rotation_z(0.07), white);
    for (x, p) in [(-0.84f32, LAMP), (0.84, SEAM)] { k.at(t(x, 1.06, -3.70) * rx(-1.5708), |k| { k.c(Vec3::ZERO, 0.17, 0.17, 0.05, 16, 0.01, CHROME); k.c(vec3(0.0, 0.045, 0.0), 0.13, 0.12, 0.03, 14, 0.0, p) }) }
    // the box: floor, two sides, roof, front; the doors stand open at the back
    let (z0, z1) = (-1.85f32, 3.65f32); let (zc, len) = ((z0 + z1) * 0.5, z1 - z0);
    k.b(vec3(0.0, 0.87, zc), vec3(2.3, 0.16, len), 0.02, TIMBER_G); k.mir(|k| k.b(vec3(1.12, 2.0, zc), vec3(0.06, 2.1, len), 0.01, PAINT)); k.b(vec3(0.0, 3.09, zc), vec3(2.32, 0.10, len + 0.04), 0.03, white); k.b(vec3(0.0, 2.0, z0 + 0.03), vec3(2.24, 2.1, 0.06), 0.0, PAINT);
    for sg in [-1.0f32, 1.0] { k.at(t(1.13 * sg, 2.0, z1) * ry(0.85 * sg), |k| { for i in 0..4 { k.b(vec3(0.0, 0.0, 0.14 + 0.265 * i as f32), vec3(0.05, 2.04, 0.265), 0.0, if i % 2 == 0 { CORAL } else { white }) } if !lo { k.rod(vec3(0.05 * sg, -0.95, 0.85), vec3(0.05 * sg, 0.95, 0.85), 0.016, 6, GALV) } k.sb(vec3(0.0, 0.0, 0.54), vec3(0.08, 2.04, 1.06)) }) }
    k.mir(|k| k.b(vec3(1.155, 1.12, zc), vec3(0.02, 0.16, len), 0.0, CORAL)); for sg in [-1.0f32, 1.0] { k.at(t(1.155 * sg, 2.15, zc) * ry(-1.5708 * sg), |k| { k.text(vec3(0.0, 0.36, 0.0), "BUTTERFIELD", 0.40, 0.006, INK); k.text(vec3(0.0, -0.28, 0.0), "POPCORN", 0.58, 0.006, CORAL) }) }
    // the back in the colours of the bag, and the bag itself on the roof: it is what one sees from the last row
    k.b(vec3(0.0, 3.05, z1 + 0.03), vec3(2.4, 0.26, 0.08), 0.01, CORAL); k.mir(|k| k.b(vec3(1.15, 1.95, z1 + 0.02), vec3(0.10, 2.2, 0.08), 0.01, CORAL));
    k.at(t(0.0, 3.14, z1 - 1.15), |k| { let n = 5; for side in 0..4 { k.at(ry(side as f32 * 1.5708), |k| for i in 0..n { let (a, b) = (-1.0 + 2.0 * i as f32 / n as f32, -1.0 + 2.0 * (i + 1) as f32 / n as f32); let q = |u: f32, v: f32| vec3(u * lerp(0.72, 1.0, v), 1.45 * v, -lerp(0.72, 1.0, v));
            let g = grid(&[a, b], &[0.0, 1.0], 60.0, |u, v| q(u, v)); k.put(facing(g, vec3(0.0, 0.7, 0.0), true), if i % 2 == 0 { CORAL } else { white }) }) }
        k.dome(vec3(0.0, 1.36, 0.0), 1.12, 0.62, 16, CORN); let m = match k.lod { 0 => 50, 1 => 20, _ => 0 }; for i in 0..m { let a = i as f32 * 2.39996; let q = ((i as f32 + 0.5) / m as f32).sqrt(); k.ball(vec3(a.cos() * q * 1.06, 1.40 + 0.60 * (1.0 - q * q).max(0.0).sqrt(), a.sin() * q * 1.06), 0.13 + 0.06 * hash2(i, 3, 9), 8, s(Mat::Fabric, if i % 5 == 0 { 0xF3CF72 } else { 0xFFF6DC })) }
        k.sb(vec3(0.0, 0.95, 0.0), vec3(1.8, 1.9, 1.8)) });
    // what has not run out yet lies against the front
    let slope = Quat::from_rotation_x(0.35); k.rbr(vec3(0.0, 1.35, -0.95), vec3(2.1, 0.95, 1.6), 0.25, 2, slope, CORN); k.rb(vec3(0.0, 0.98, 1.4), vec3(1.5, 0.16, 4.3), 0.07, 1, CORN);
    k.mir(|k| for (z, w) in [(-2.75f32, 0.26f32), (2.35, 0.44)] { k.rod(vec3(1.12 - w, 0.46, z), vec3(1.12, 0.46, z), 0.46, 24, TYRE); k.rod(vec3(1.08, 0.46, z), vec3(1.135, 0.46, z), 0.26, 18, white); if k.hi() { k.rod(vec3(1.13, 0.46, z), vec3(1.17, 0.46, z), 0.09, 10, IRON) } });
    k.mir(|k| k.b(vec3(0.9, 0.70, z1 - 0.02), vec3(0.24, 0.12, 0.06), 0.01, TAIL));
    if !lo { k.br(vec3(0.15, 1.64, -3.62), vec3(2.7, 0.28, 0.045), 0.006, Quat::from_rotation_z(0.16) * Quat::from_rotation_x(-0.25), BOARD); k.br(vec3(-0.35, 2.53, -2.95), vec3(1.7, 0.045, 0.28), 0.006, Quat::from_rotation_y(0.5), BOARD) }
    k.sb(vec3(0.0, 1.05, -2.95), vec3(2.2, 1.6, 1.6)); k.sb(vec3(0.0, 2.17, -2.72), vec3(2.04, 0.7, 1.06)); k.sb(vec3(0.0, 0.5, 0.9), vec3(2.24, 0.9, 5.5)); for x in [-1.12f32, 1.12] { k.sb(vec3(x, 2.0, zc), vec3(0.1, 2.2, len)) } k.sb(vec3(0.0, 3.09, zc), vec3(2.32, 0.12, len)); k.sb(vec3(0.0, 2.0, z0 + 0.03), vec3(2.24, 2.1, 0.1)); k.sb(vec3(0.0, 1.35, -1.0), vec3(2.2, 0.8, 1.7));
}

/// Popcorn run out on the grass: a heap of 3.4 x 2.6 m, 0.8 m high, with flakes around it. One can climb it, and from it into the lorry.
fn popcorn(k: &mut K) {
    let (n, m) = match k.lod { 0 => (22, 8), 1 => (12, 5), _ => (7, 3) }; let high = |q: f32| 0.82 * (1.0 - (q * q).min(1.0)).powf(1.15);
    let heap = grid(&lin(0.0, std::f32::consts::TAU, n), &lin(0.0, 1.0, m), 80.0, |a, v| { let e = 1.0 - 0.10 * (a * 3.0).sin() - 0.07 * (a * 5.0 + 1.0).cos(); let q = 1.0 - v; vec3(a.cos() * 1.7 * e * q, high(q) + 0.2 * v * q * (a * 7.0).sin() * 0.5 - 0.02, a.sin() * 1.3 * e * q) }); k.put(facing(heap, vec3(0.0, -2.0, 0.0), true), CORN);
    let flakes = match k.lod { 0 => 110, 1 => 40, _ => 0 }; for i in 0..flakes { let a = i as f32 * 2.39996; let q = 1.22 * ((i as f32 + 0.5) / flakes as f32).sqrt(); let r = 0.07 + 0.06 * hash2(i, 2, 8); k.ball(vec3(a.cos() * 1.7 * q, high(q) + r * 0.35, a.sin() * 1.3 * q), if q > 1.0 { r * 0.6 } else { r }, 8, s(Mat::Fabric, if i % 5 == 0 { 0xF3CF72 } else { 0xFFF6DC })) }
    k.sc(Vec3::ZERO, 1.25, 0.3); k.sc(Vec3::ZERO, 0.8, 0.6);
}

/// Loudspeaker post, 1.3 m: one speaker for the car on each side, cables looped back to the hook.
fn speaker(k: &mut K) {
    k.c(vec3(0.0, -0.3, 0.0), 0.16, 0.14, 0.38, 10, 0.01, CONC_D); k.rod(vec3(0.0, 0.05, 0.0), vec3(0.0, 1.22, 0.0), 0.035, 10, INK); k.c(vec3(0.0, 1.2, 0.0), 0.06, 0.03, 0.07, 10, 0.005, CORAL);
    k.mir(|k| { k.b(vec3(0.14, 1.05, 0.0), vec3(0.18, 0.26, 0.13), 0.02, CREAM); if k.lod < 2 { for i in 0..4 { k.b(vec3(0.14, 0.97 + 0.045 * i as f32, -0.068), vec3(0.12, 0.018, 0.01), 0.0, SEAM) } k.tube(&[vec3(0.14, 0.92, 0.02), vec3(0.18, 0.62, 0.03), vec3(0.09, 0.5, 0.02), vec3(0.03, 0.7, 0.01)], &[0.009], 5, SEAM) } });
    k.sc(Vec3::ZERO, 0.08, 1.25);
}

/// The best seat of the drive-in: a bathtub with cushions, a striped blanket over the rim and a cone of popcorn on the soap board. Whoever sits in it looks to -Z. The tub takes the tint.
fn tub_seat(k: &mut K) {
    k.at(ry(-1.5708), |k| { tub(k, PAINT); let (red, gold, blue) = (s(Mat::Fabric, 0xD9573F), s(Mat::Fabric, 0xE9B44C), s(Mat::Fabric, 0x2F6E78));
        k.rb(vec3(0.05, 0.30, 0.0), vec3(1.05, 0.18, 0.46), 0.08, 2, gold); k.rbr(vec3(0.58, 0.56, 0.0), vec3(0.20, 0.50, 0.50), 0.09, 2, Quat::from_rotation_z(-0.32), red); if k.lod > 1 { return }
        for (i, p) in [blue, CLOTH, blue, red, blue].into_iter().enumerate() { let x = -0.12 + 0.13 * i as f32; k.b(vec3(x, 0.612, 0.36), vec3(0.13, 0.022, 0.14), 0.0, p); k.b(vec3(x, 0.44, 0.43), vec3(0.13, 0.36, 0.02), 0.0, p) }
        k.b(vec3(-0.42, 0.625, 0.0), vec3(0.22, 0.025, 0.86), 0.005, TIMBER); k.lathe(vec3(-0.42, 0.637, -0.12), &[(0.055, 0.0), (0.095, 0.2), (0.088, 0.2), (0.0, 0.17)], 12, CORAL); for i in 0..9 { let a = i as f32 * 2.4; let q = 0.02 * (i as f32).sqrt(); k.br(vec3(-0.42 + a.cos() * q, 0.845 + 0.02 * hash2(i, 4, 4), -0.12 + a.sin() * q), Vec3::splat(0.045), 0.0, Quat::from_rotation_y(a), CORN) } })
}
/// A board in front of the counter of `clutter/market_stall`, same origin and direction: what is too much here this year.
fn stall_board(k: &mut K) {
    k.mir(|k| k.b(vec3(0.78, 0.36, -0.66), vec3(0.06, 0.78, 0.05), 0.005, TIMBER_D)); k.board(vec3(0.0, 0.54, -0.72), 2.0, 0.44, 0.05, CREAM, Some(INK)); k.text(vec3(0.0, 0.54, -0.752), "TOO MANY PLUMS", 0.128, 0.008, INK);
}

/// Programme board where the lane begins, 5 m wide, 3.9 m high, readable from both sides; the wooden box below hides a crouching man.
fn marquee(k: &mut K) {
    let lo = k.lod == 2; k.b(vec3(0.0, 0.30, 0.0), vec3(4.6, 1.95, 0.55), 0.03, PETROL); k.b(vec3(0.0, 1.30, 0.0), vec3(4.72, 0.09, 0.68), 0.015, CREAM); if !lo { for x in [-1.5f32, 0.0, 1.5] { for z in [-0.28f32, 0.28] { k.b(vec3(x, 0.62, z), vec3(0.07, 1.25, 0.03), 0.0, CREAM) } } }
    for x in [-2.0f32, 2.0] { k.b(vec3(x, 1.6, 0.0), vec3(0.18, 0.7, 0.18), 0.02, INK) }
    for a in [0.0f32, std::f32::consts::PI] { k.at(ry(a), |k| { k.board(vec3(0.0, 2.85, -0.09), 5.0, 2.0, 0.16, CREAM, Some(INK)); k.text(vec3(0.0, 3.42, -0.185), "TONIGHT", 0.32, 0.012, CORAL); k.text(vec3(0.0, 2.72, -0.185), "NO BRAKES", 0.56, 0.012, INK); k.text(vec3(0.0, 2.14, -0.185), "BATHS IN FRONT", 0.22, 0.012, INK) }) }
    if !lo { for i in 0..11 { let x = -2.4 + 0.48 * i as f32; k.ball(vec3(x, 1.74, 0.0), 0.06, 8, BULB); if x.abs() < 2.0 { k.ball(vec3(x, 4.0, 0.0), 0.06, 8, BULB) } } }
    k.sb(vec3(0.0, 0.40, 0.0), vec3(4.6, 1.86, 0.6)); k.sb(vec3(0.0, 2.85, 0.0), vec3(5.0, 2.0, 0.36)); for x in [-2.0f32, 2.0] { k.sb(vec3(x, 1.6, 0.0), vec3(0.18, 0.6, 0.18)) }
}

/// Snack hut, 4.2 x 2.8 m: counter with a lifted hatch to the front (-Z), door in the back; one can go in and stand behind the counter. A popcorn box twice a man's height grows out of the roof. The boards take the tint.
fn snack_hut(k: &mut K) {
    let lo = k.lod == 2; let board = s(Mat::WoodPainted, 0xF4F1EA).tint(); let (hx, hz) = (2.1f32, 1.4f32); k.jit = 0.04;
    k.b(vec3(0.0, -0.12, 0.0), vec3(4.4, 0.36, 3.0), 0.02, TIMBER_G); k.mir(|k| k.b(vec3(hx, 1.3, 0.0), vec3(0.08, 2.5, hz * 2.0), 0.01, board));
    for (x, w) in [(-1.35f32, 1.5f32), (1.35, 1.5)] { k.b(vec3(x, 1.3, hz), vec3(w, 2.5, 0.08), 0.01, board) } k.b(vec3(0.0, 2.42, hz), vec3(1.2, 0.26, 0.08), 0.0, board);
    k.b(vec3(0.0, 0.62, -hz), vec3(4.2, 1.14, 0.08), 0.01, board); k.b(vec3(0.0, 2.42, -hz), vec3(4.2, 0.26, 0.08), 0.01, board); k.mir(|k| k.b(vec3(1.92, 1.74, -hz), vec3(0.36, 1.10, 0.08), 0.01, board)); if !lo { for i in 0..13 { let x = -1.92 + 0.32 * i as f32; k.b(vec3(x, 0.62, -hz - 0.045), vec3(0.03, 1.1, 0.02), 0.0, CREAM) } }
    k.b(vec3(0.0, 1.21, -hz - 0.12), vec3(3.7, 0.06, 0.46), 0.01, TIMBER); k.at(t(0.0, 2.28, -hz - 0.05) * rx(0.30), |k| { k.b(vec3(0.0, 0.0, -0.55), vec3(3.5, 0.05, 1.1), 0.006, CORAL); if !lo { for x in [-1.6f32, -0.96, -0.32, 0.32, 0.96, 1.6] { k.b(vec3(x, 0.03, -0.55), vec3(0.32, 0.012, 1.1), 0.0, CREAM) } } }); if !lo { k.mir(|k| k.rod(vec3(1.7, 1.75, -hz - 0.04), vec3(1.7, 2.5, -hz - 0.95), 0.015, 6, GALV)) }
    k.b(vec3(0.0, 2.62, 0.0), vec3(4.7, 0.12, 3.3), 0.02, INK);
    // the popcorn box on the roof, striped, with a heap that never gets less
    k.at(t(-1.0, 2.68, 0.1), |k| { let n = 4; for side in 0..4 { k.at(ry(side as f32 * 1.5708), |k| for i in 0..n { let (a, b) = (-1.0 + 2.0 * i as f32 / n as f32, -1.0 + 2.0 * (i + 1) as f32 / n as f32); let q = |u: f32, top: bool| if top { vec3(u * 0.80, 1.7, -0.80) } else { vec3(u * 0.58, 0.0, -0.58) };
            let g = grid(&[a, b], &[0.0, 1.0], 60.0, |u, v| q(u, false).lerp(q(u, true), v)); k.put(facing(g, vec3(0.0, 0.8, 0.0), true), if (i + side) % 2 == 0 { CORAL } else { CREAM }) }) }
        k.dome(vec3(0.0, 1.55, 0.0), 0.98, 0.62, 16, CORN); let m = match k.lod { 0 => 60, 1 => 24, _ => 0 }; for i in 0..m { let a = i as f32 * 2.39996; let q = ((i as f32 + 0.5) / m as f32).sqrt() * 0.92; k.br(vec3(a.cos() * q, 1.6 + 0.60 * (1.0 - q * q).max(0.0).sqrt(), a.sin() * q), Vec3::splat(0.17), 0.02, Quat::from_euler(EulerRot::XYZ, a, q * 7.0, a * 1.3), CORN.k(0.92 + 0.12 * hash2(i, 5, 8))) } });
    k.board(vec3(1.05, 3.06, -1.55), 1.9, 0.62, 0.07, CREAM, Some(INK)); k.text(vec3(1.05, 3.06, -1.6), "SNACKS", 0.34, 0.01, INK);
    if !lo { k.b(vec3(1.2, 1.30, -1.45), vec3(0.34, 0.12, 0.26), 0.01, GALV); k.lathe(vec3(-0.9, 1.24, -1.5), &[(0.055, 0.0), (0.085, 0.18), (0.078, 0.18), (0.0, 0.15)], 12, CORAL); k.lathe(vec3(-0.68, 1.24, -1.46), &[(0.055, 0.0), (0.085, 0.18), (0.078, 0.18), (0.0, 0.15)], 12, CREAM); k.b(vec3(-1.78, 0.5, 0.5), vec3(0.56, 0.9, 1.7), 0.02, STEEL) }
    k.sb(vec3(0.0, -0.12, 0.0), vec3(4.4, 0.36, 3.0)); for x in [-hx, hx] { k.sb(vec3(x, 1.3, 0.0), vec3(0.1, 2.6, hz * 2.0)) } for x in [-1.35f32, 1.35] { k.sb(vec3(x, 1.3, hz), vec3(1.5, 2.6, 0.1)) } k.sb(vec3(0.0, 2.44, hz), vec3(1.2, 0.3, 0.1));
    k.sb(vec3(0.0, 0.63, -hz - 0.03), vec3(4.2, 1.22, 0.16)); k.sb(vec3(0.0, 2.44, -hz), vec3(4.2, 0.3, 0.1)); for x in [-1.92f32, 1.92] { k.sb(vec3(x, 1.74, -hz), vec3(0.36, 1.12, 0.1)) } k.sb(vec3(0.0, 2.62, 0.0), vec3(4.7, 0.12, 3.3)); k.sb(vec3(-1.0, 3.6, 0.1), vec3(1.4, 1.9, 1.4)); k.sb(vec3(-1.78, 0.5, 0.5), vec3(0.56, 0.9, 1.7));
}

// ---------- boats that became garden sheds ----------
/// Height of the walls under the upturned boat.
const EAVES: f32 = 1.12;
/// Half width of the hull at `z` (-3 stern .. 3 bow), and how high its keel lies above the walls.
fn beam_at(z: f32) -> f32 { let u = ((z + 3.0) / 6.0).clamp(0.0, 1.0); if u < 0.35 { 1.42 - 0.14 * ((0.35 - u) / 0.35).powi(2) } else { 1.39 * (1.0 - ((u - 0.35) / 0.65).powf(2.7)).max(0.0) + 0.03 } }
fn rise_at(z: f32) -> f32 { let u = ((z + 3.0) / 6.0).clamp(0.0, 1.0); 1.12 - 0.30 * u.powi(3) }

/// A 6 m boat, keel up, on plank walls: somebody's garden shed. Door in the stern (-Z), 1.15 m wide and 2 m high, folded back; one can walk in. The bow sticks out behind over a trestle. Stovepipe, porthole, beans on strings up the sunny side (+X). The topsides take the tint.
fn boat_shed(k: &mut K) {
    let lo = k.lod == 2; let under = s(Mat::WoodPainted, 0x7E3B33); let plank = s(Mat::WoodRough, 0xA98F6E); let inner = s(Mat::WoodPlanks, 0x9A7B58); let pi = std::f32::consts::PI; k.jit = 0.06;
    // hull in two paints, bare wood inside
    let (nz, na) = match k.lod { 0 => (20, 6), 1 => (10, 4), _ => (6, 2) }; let zs = lin(-3.0, 3.0, nz); let mid = vec3(0.0, 0.9, 0.0); let hull = |z: f32, a: f32, off: f32| { let c = a.cos(); vec3(c.signum() * c.abs().powf(0.85) * (beam_at(z) - off).max(0.0), EAVES + (rise_at(z) - off) * a.sin().max(0.0).powf(0.8), z) };
    for (a0, a1, p, n) in [(0.0f32, 0.62f32, PAINT, na / 2), (0.62, pi - 0.62, under, na + 1), (pi - 0.62, pi, PAINT, na / 2)] { k.put(facing(grid(&zs, &lin(a0, a1, n), 60.0, |z, a| hull(z, a, 0.0)), mid, true), p) } if !lo { k.put(facing(grid(&zs, &lin(0.0, pi, na * 2), 60.0, |z, a| hull(z, a, 0.05)), mid, false), inner) }
    let n = if lo { 3 } else { 8 }; for i in 0..n { let (z, w) = (-3.0 + 6.0 * i as f32 / n as f32, -3.0 + 6.0 * (i + 1) as f32 / n as f32); k.beam(vec3(0.0, EAVES + rise_at(z) + 0.05, z), vec3(0.0, EAVES + rise_at(w) + 0.05, w), 0.09, 0.16, 0.0, under.k(0.8)); if !lo { for sg in [-1.0f32, 1.0] { k.beam(vec3(sg * (beam_at(z) + 0.02), EAVES + 0.03, z), vec3(sg * (beam_at(w) + 0.02), EAVES + 0.03, w), 0.07, 0.10, 0.0, CREAM) } } }
    // plank walls that follow the boat and reach 0.4 m into the ground, a back wall, the bow on its trestle
    let n = if lo { 3 } else { 14 }; let seam = if lo { 0.0 } else { 0.012 }; for i in 0..n { let (z, w) = (-2.95 + 4.85 * i as f32 / n as f32, -2.95 + 4.85 * (i + 1) as f32 / n as f32); for sg in [-1.0f32, 1.0] { let (a, b) = (vec3(sg * (beam_at(z) - 0.07), 0.36, z), vec3(sg * (beam_at(w) - 0.07), 0.36, w)); let d = b - a; k.br((a + b) * 0.5, vec3(0.05, 1.56, d.length() - seam), 0.004, Quat::from_rotation_y(d.x.atan2(d.z)), plank) } }
    let bw = beam_at(1.9) - 0.05; k.b(vec3(0.0, 0.38, 1.9), vec3(bw * 2.0, 1.56, 0.05), 0.0, plank); k.b(vec3(0.0, 1.39, 1.9), vec3(bw * 1.66, 0.52, 0.05), 0.0, plank); for sg in [-1.0f32, 1.0] { k.rod(vec3(sg * 0.55, -0.4, 2.7), vec3(0.0, 1.25, 2.5), 0.045, 6, TIMBER_D) }
    // stern: boards left and right of the door up to the curve of the hull, a beam over it, the door folded back
    k.mir(|k| { k.ex(&[vec2(0.59, -0.4), vec2(1.20, -0.4), vec2(1.24, 1.15), vec2(1.06, 1.72), vec2(0.59, 2.08)], 0.05, 0.0, t(0.0, 0.0, -2.96), plank); k.b(vec3(0.62, 0.80, -3.0), vec3(0.09, 2.45, 0.10), 0.008, CREAM) }); k.b(vec3(0.0, 2.07, -2.99), vec3(1.30, 0.12, 0.10), 0.008, CREAM);
    k.at(t(-0.64, 0.0, -3.05) * ry(2.75), |k| { k.b(vec3(0.54, 0.99, 0.0), vec3(1.06, 1.90, 0.05), 0.006, s(Mat::WoodPainted, 0xE2A93B)); if !lo { for y in [0.35f32, 1.6] { for z in [-0.035f32, 0.035] { k.b(vec3(0.54, y, z), vec3(1.0, 0.09, 0.02), 0.0, TIMBER_D) } } for z in [-0.06f32, 0.06] { k.ball(vec3(0.98, 0.95, z), 0.035, 8, IRON) } } k.sb(vec3(0.54, 0.99, 0.0), vec3(1.06, 1.9, 0.08)) });
    if !lo { k.at(t(0.94, 1.2, -2.99) * rx(-1.5708), |k| { k.c(Vec3::ZERO, 0.17, 0.17, 0.03, 18, 0.006, AMBER); k.c(vec3(0.0, 0.026, 0.0), 0.12, 0.12, 0.012, 16, 0.0, GLASS_D) }) }
    k.c(vec3(-0.62, EAVES + 0.55, 0.9), 0.085, 0.085, 1.15, 12, 0.0, IRON); k.c(vec3(-0.62, EAVES + 1.72, 0.9), 0.16, 0.03, 0.12, 12, 0.0, IRON); if !lo { k.c(vec3(-0.62, EAVES + 0.72, 0.9), 0.14, 0.10, 0.07, 12, 0.0, GALV) }
    // inside: floor, a bench with pots
    k.b(vec3(0.0, 0.02, -1.15), vec3(2.3, 0.05, 3.6), 0.0, inner.k(0.85)); k.b(vec3(0.0, 0.02, 1.25), vec3(1.5, 0.05, 1.25), 0.0, inner.k(0.85)); if !lo { k.b(vec3(-0.94, 0.78, -0.7), vec3(0.42, 0.05, 2.4), 0.005, TIMBER); for z in [-1.75f32, 0.35] { k.b(vec3(-0.94, 0.38, z), vec3(0.36, 0.76, 0.06), 0.0, TIMBER_D) } for (i, z) in [-1.5f32, -1.1, -0.7, 0.0].into_iter().enumerate() { k.lathe(vec3(-0.94, 0.805, z), &[(0.055, 0.0), (0.085, 0.13 + 0.02 * i as f32), (0.07, 0.13), (0.0, 0.11)], 12, RUST) } }
    // beans: strings from pegs to the keel, leaves thick at the bottom, some plants further up than others
    let mut lf = MeshData::new(); let (g, w) = match k.lod { 0 => (46, 0.17), 1 => (20, 0.26), _ => (9, 0.42) }; for i in 0..7 { let z = -2.2 + 0.55 * i as f32; let (a, m, b) = (vec3(2.0, 0.0, z), vec3(beam_at(z) + 0.12, EAVES + 0.25, z), vec3(0.35, EAVES + rise_at(z) + 0.02, z)); if k.hi() { k.rod(a, m, 0.008, 4, TIMBER); k.rod(m, b, 0.008, 4, TIMBER) }
        let tall = 0.62 + 0.38 * hash2(i, 5, 9); for j in 0..g { let u = (j as f32 + 0.5) / g as f32 * tall; let q = if u < 0.6 { a.lerp(m, u / 0.6) } else { m.lerp(b, (u - 0.6) / 0.4) }; let (sn, cs) = (hash2(j, i, 6) * 6.283).sin_cos(); let e = vec3(cs, 0.25, sn) * 0.08;
            frond(&mut lf, q + e, vec3(cs, -0.45, sn).normalize(), vec3(0.75, 0.6, 0.2 * sn).normalize(), w, mul_rgb([0x6F, 0x9E, 0x4A], 0.78 + 0.34 * hash2(j, i, 7))); if k.hi() && j % 9 == 4 { k.ball(q + e * 1.3, 0.035, 8, s(Mat::Flat, 0xE8573C)) } } } k.raw(two_sided(lf));
    // solid: walls in three steps along the curve, the roof in two slopes a side
    for sg in [-1.0f32, 1.0] { for (z, l) in [(-2.15f32, 1.65f32), (-0.5, 1.65), (1.12, 1.6)] { let (a, b) = (beam_at(z - l * 0.5) - 0.07, beam_at(z + l * 0.5) - 0.07); let d = vec3((b - a) * sg, 0.0, l); k.sbr(vec3(sg * (a + b) * 0.5, 0.36, z), vec3(0.1, 1.6, d.length()), Quat::from_rotation_y(d.x.atan2(d.z))) }
        k.sb(vec3(sg * 0.93, 0.7, -2.97), vec3(0.68, 2.2, 0.1)); for (a, b) in [(vec2(1.36, 1.1), vec2(1.02, 1.86)), (vec2(1.02, 1.86), vec2(0.0, 2.24))] { let d = b - a; let c = (a + b) * 0.5; k.sbr(vec3(sg * c.x, c.y, -0.5), vec3(d.length() + 0.04, 0.08, 5.0), Quat::from_rotation_z((sg * d.y).atan2(sg * d.x))) } }
    k.sb(vec3(0.0, 0.72, 1.9), vec3(bw * 2.0, 2.3, 0.1)); k.sb(vec3(0.0, 1.55, 2.4), vec3(0.8, 0.9, 1.1)); k.sb(vec3(0.0, -0.05, -1.15), vec3(2.3, 0.19, 3.6)); k.sb(vec3(0.0, -0.05, 1.25), vec3(1.5, 0.19, 1.25)); k.sb(vec3(-0.94, 0.42, -0.7), vec3(0.42, 0.8, 2.4));
}
/// One leaf: a kite of two triangles from `q` along `d`, looking to `n`.
fn frond(m: &mut MeshData, q: Vec3, d: Vec3, n: Vec3, l: f32, c: [u8; 3]) {
    let u = d.cross(n).normalize_or(Vec3::X) * l * 0.30; let o = m.verts.len() as u32;
    for p in [q, q + d * l * 0.42 + u, q + d * l, q + d * l * 0.42 - u] { let mut v = Vertex::new(p, n, Vec2::ZERO); v.col = [c[0], c[1], c[2], 255]; v.mat = Mat::Flat as u8; v.wind = 10; m.verts.push(v) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
}

// ---------- a beach full of left boots ----------
const BOOT: S = s(Mat::Rubber, 0xF4F1EA).tint();
const DAMP: S = s(Mat::Sand, 0xDFD6BC);
/// The colours of the lot; a row in the sand has one colour, a heap has all of them.
const LOT: [S; 5] = [s(Mat::Rubber, 0xE8593B), s(Mat::Rubber, 0x2B9A98), s(Mat::Rubber, 0xE9AE3A), s(Mat::Rubber, 0x34466E), s(Mat::Rubber, 0xF1E7D2)];

/// One rubber boot, toe to -Z, 0.40 m high. `side` -1 = left, 1 = right: the toe bends inwards, the pull strap sits on the outside.
fn boot(k: &mut K, side: f32, p: S) {
    if k.lod == 2 { k.b(vec3(0.0, 0.06, -0.06), vec3(0.12, 0.12, 0.36), 0.0, p); k.b(vec3(0.0, 0.25, 0.06), vec3(0.13, 0.28, 0.14), 0.0, p); return }
    k.b(vec3(-side * 0.008, 0.02, -0.06), vec3(0.125, 0.04, 0.37), 0.0, SEAM); k.rb(vec3(-side * 0.016, 0.088, -0.125), vec3(0.118, 0.11, 0.24), 0.045, 1, p); k.c(vec3(0.0, 0.04, 0.06), 0.066, 0.076, 0.33, 10, 0.0, p);
    k.c(vec3(0.0, 0.365, 0.06), 0.081, 0.081, 0.028, 10, 0.0, CREAM); k.c(vec3(0.0, 0.392, 0.06), 0.066, 0.066, 0.004, 10, 0.0, SEAM); k.b(vec3(side * 0.078, 0.29, 0.06), vec3(0.014, 0.14, 0.05), 0.0, CREAM);
}
/// A boot that lies on its side somewhere, `i` decides how.
fn dropped(k: &mut K, at: Vec3, i: i32) { let a = hash2(i, 3, 71) * std::f32::consts::TAU; let lie = if hash2(i, 5, 71) > 0.25 { if i % 2 == 0 { 1.45 } else { -1.45 } } else { 0.0 }; k.at(t(at.x, at.y + if lie == 0.0 { 0.0 } else { 0.07 }, at.z) * ry(a) * rz(lie), |k| boot(k, -1.0, LOT[(hash2(i, 7, 71) * 4.99) as usize])) }

/// A row in the sand, 5 m along X: eight left boots in one colour, and beside each of them the place where the right one will stand.
fn boot_row(k: &mut K) {
    for i in 0..8 { let x = -2.25 + 0.62 * i as f32; let a = 0.10 * (hash2(i, 1, 73) - 0.5); k.at(t(x, 0.0, 0.05 * (hash2(i, 2, 73) - 0.5)) * ry(a), |k| boot(k, -1.0, BOOT)); if k.lod < 2 { k.b(vec3(x + 0.21, 0.0, -0.06), vec3(0.12, 0.024, 0.36), 0.0, DAMP) } }
}
/// Boots lost on the way, 5 m along X, thicker towards -X.
fn boot_trail(k: &mut K) { for i in 0..11 { let u = i as f32 / 10.0; dropped(k, vec3(-2.5 + 5.0 * u.powf(1.3), 0.0, 1.8 * (hash2(i, 9, 72) - 0.5)), i) } }

/// The container that came ashore: sunk in the sand, tilted, open at both ends; one walks through beside a heap of boots. The landward end (-Z) lies lower. The walls take the tint.
fn ashore(k: &mut K) {
    let lo = k.lod == 2; k.at(t(0.0, -0.17, 0.0) * rz(0.085) * rx(-0.045), |k| {
        k.b(vec3(0.0, 0.09, 0.0), vec3(2.36, 0.16, 6.0), 0.0, TIMBER_G); k.b(vec3(0.0, 2.54, 0.0), vec3(2.44, 0.1, 6.06), 0.01, PAINT); k.mir(|k| k.b(vec3(1.17, 1.31, 0.0), vec3(0.05, 2.36, 5.9), 0.0, PAINT));
        if !lo { let n = if k.hi() { 17 } else { 9 }; for i in 0..n { let z = -2.7 + 5.4 * i as f32 / (n - 1) as f32; k.mir(|k| k.b(vec3(1.205, 1.31, z), vec3(0.04, 2.18, 0.15), 0.0, PAINT)); if i % 2 == 0 { k.b(vec3(0.0, 2.6, z), vec3(2.2, 0.03, 0.16), 0.0, PAINT) } } }
        for z in [-2.95f32, 2.95] { k.mir(|k| k.b(vec3(1.14, 1.31, z), vec3(0.17, 2.6, 0.17), 0.012, PAINT.k(0.86))); k.b(vec3(0.0, 2.47, z), vec3(2.2, 0.22, 0.12), 0.01, PAINT.k(0.86)); k.b(vec3(0.0, 0.05, z), vec3(2.2, 0.18, 0.12), 0.01, RUST) } k.mir(|k| k.b(vec3(1.19, 0.12, 0.0), vec3(0.09, 0.22, 5.9), 0.0, RUST));
        // four leaves, every one open to another width
        for (sx, sz, a) in [(-1.0f32, -1.0f32, 0.55f32), (1.0, -1.0, 1.15), (-1.0, 1.0, 1.0), (1.0, 1.0, 0.40)] { let th = (sx * a.sin()).atan2(sz * a.cos()); k.at(t(1.16 * sx, 1.31, 3.03 * sz) * ry(th), |k| { k.b(vec3(0.0, 0.0, 0.56), vec3(0.06, 2.3, 1.1), 0.01, PAINT); if !lo { for z in [0.35f32, 0.8] { k.rod(vec3(0.045 * sx * sz, -1.1, z), vec3(0.045 * sx * sz, 1.1, z), 0.018, 6, GALV) } } k.sb(vec3(0.0, 0.0, 0.56), vec3(0.08, 2.3, 1.1)) }) }
        for sg in [-1.0f32, 1.0] { k.at(t(1.23 * sg, 1.35, 0.0) * ry(-1.5708 * sg), |k| { k.b(vec3(0.0, 0.05, 0.0), vec3(4.3, 1.72, 0.012), 0.0, CREAM); k.text(vec3(0.0, 0.34, -0.011), "BOOTS", 0.80, 0.006, INK); k.text(vec3(0.0, -0.50, -0.011), "LOT 1 OF 2 - LEFT", 0.28, 0.006, CORAL) }) }
        // what is still inside lies along one wall and leaves the way through free
        k.rb(vec3(0.70, 0.27, 0.0), vec3(0.86, 0.22, 5.3), 0.09, 1, LOT[3]); let n = match k.lod { 0 => 34, 1 => 14, _ => 0 }; for i in 0..n { let u = (i as f32 + 0.5) / n as f32; dropped(k, vec3(0.44 + 0.34 * hash2(i, 11, 74), 0.33, -2.5 + 5.0 * u), i + 40) }
        k.sb(vec3(0.0, 0.09, 0.0), vec3(2.4, 0.16, 6.0)); k.sb(vec3(0.0, 2.54, 0.0), vec3(2.44, 0.12, 6.06)); for x in [-1.17f32, 1.17] { k.sb(vec3(x, 1.31, 0.0), vec3(0.12, 2.5, 6.06)) } k.sb(vec3(0.70, 0.30, 0.0), vec3(0.88, 0.30, 5.9)) });
    let n = match k.lod { 0 => 9, 1 => 6, _ => 3 }; for i in 0..n { dropped(k, vec3(1.6 * (hash2(i, 13, 75) - 0.5), 0.02, -3.5 - 1.7 * hash2(i, 14, 75)), i + 80) }
}

/// Where he sits and waits for the second container: a wind shelter of planks, open to -Z, with a tally board. Behind it stands a flowerpot. It is a right boot; he has not noticed.
fn wind_shelter(k: &mut K) {
    let lo = k.lod == 2; k.jit = 0.05; let n = if lo { 3 } else { 12 }; let w = 3.4 / n as f32;
    for i in 0..n { let x = -1.7 + w * (i as f32 + 0.5); let h = 2.14 + if lo { 0.0 } else { 0.19 * hash2(i, 1, 76) }; let c = match (hash2(i, 2, 76) * 5.0) as i32 { 0 => TEAL, 1 => CREAM, 2 => TIMBER, _ => TIMBER_G }; k.b(vec3(x, h * 0.5 - 0.1, 0.9), vec3(w - 0.015, h + 0.2, 0.045), 0.0, c) }
    let m = if lo { 2 } else { 5 }; let d = 1.4 / m as f32; for sg in [-1.0f32, 1.0] { for i in 0..m { let z = 0.88 - d * (i as f32 + 0.5); let h = 1.85 - 0.11 * i as f32 * 5.0 / m as f32; k.b(vec3(1.72 * sg, h * 0.5 - 0.1, z), vec3(0.045, h + 0.2, d - 0.015), 0.0, if (i + (sg > 0.0) as i32) % 3 == 0 { TIMBER } else { TIMBER_G }) } }
    for y in [0.5f32, 1.6] { k.b(vec3(0.0, y, 0.94), vec3(3.5, 0.1, 0.05), 0.0, TIMBER_D) }
    // sailcloth over the back half, on two poles
    let cloth = s(Mat::Fabric, 0xF1E7D2); k.br(vec3(0.0, 2.46, 0.33), vec3(3.7, 0.035, 1.42), 0.0, Quat::from_rotation_x(0.10), cloth); if !lo { for x in [-1.23f32, 0.0, 1.23] { k.br(vec3(x, 2.481, 0.33), vec3(0.42, 0.012, 1.42), 0.0, Quat::from_rotation_x(0.10), CORAL) } } for x in [-1.66f32, 1.66] { k.rod(vec3(x, -0.2, -0.32), vec3(x, 2.56, -0.32), 0.035, 7, TIMBER_D) }
    // the bench from wall to wall, blanket, mug and kettle
    k.b(vec3(0.0, 0.42, 0.55), vec3(3.36, 0.06, 0.62), 0.008, TIMBER); k.b(vec3(0.0, 0.19, 0.30), vec3(3.36, 0.42, 0.04), 0.0, TIMBER_G); if !lo { k.b(vec3(-0.95, 0.47, 0.55), vec3(0.95, 0.05, 0.58), 0.01, s(Mat::Knit, 0xE8593B)); k.rb(vec3(-1.35, 0.57, 0.62), vec3(0.42, 0.18, 0.34), 0.07, 1, s(Mat::Knit, 0xE9AE3A)); k.lathe(vec3(0.75, 0.45, 0.5), &[(0.0, 0.0), (0.10, 0.0), (0.12, 0.07), (0.07, 0.17), (0.02, 0.19), (0.0, 0.21)], 12, TEAL); k.lathe(vec3(0.42, 0.45, 0.42), &[(0.04, 0.0), (0.045, 0.09), (0.038, 0.09), (0.0, 0.07)], 10, CREAM) }
    // the tally
    for x in [2.05f32, 3.25] { k.b(vec3(x, 0.55, -0.42), vec3(0.09, 1.5, 0.07), 0.0, TIMBER_D) } k.board(vec3(2.65, 1.22, -0.48), 1.7, 0.86, 0.05, CREAM, Some(INK)); k.text(vec3(2.65, 1.40, -0.512), "PAIRS FOUND", 0.145, 0.008, INK); k.text(vec3(2.65, 1.04, -0.512), "0", 0.36, 0.008, CORAL);
    // the flowerpot behind the wall
    k.at(t(0.95, 0.0, 1.35) * ry(2.6), |k| { boot(k, 1.0, LOT[0]); if !lo { for (x, z, h) in [(0.0f32, 0.06f32, 0.68f32), (0.05, 0.03, 0.58), (-0.05, 0.09, 0.55)] { k.rod(vec3(0.0, 0.38, 0.06), vec3(x * 1.8, h, z), 0.007, 5, s(Mat::Leaves, 0x5C8A62)); k.ball(vec3(x * 1.8, h, z), 0.045, 8, s(Mat::Flower, 0xF6C945)) } } });
    k.sb(vec3(0.0, 1.12, 0.92), vec3(3.5, 2.44, 0.12)); for x in [-1.72f32, 1.72] { k.sb(vec3(x, 0.78, 0.18), vec3(0.1, 1.7, 1.42)) } k.sb(vec3(0.0, 0.20, 0.58), vec3(3.4, 0.5, 0.66)); k.sb(vec3(0.0, 2.46, 0.33), vec3(3.7, 0.08, 1.42)); k.sb(vec3(2.60, 0.80, -0.45), vec3(1.76, 1.75, 0.14));
}

/// A rowing boat that will not float again, dug in to its waterline and filled with earth: greens along both sides, beans climb the rigging. Bow at +Z, 3.6 m long. Chest high and full of soil, so it stops a shot; mast and beans only hide.
fn bean_boat(k: &mut K) {
    let lo = k.lod == 2; let pi = std::f32::consts::PI; let under = s(Mat::WoodPainted, 0x7E3B33); let soil = s(Mat::Dirt, 0x5B4433); k.jit = 0.05;
    let hb = |z: f32| { let u = ((z + 1.8) / 3.6).clamp(0.0, 1.0); if u < 0.4 { 0.74 - 0.10 * ((0.4 - u) / 0.4).powi(2) } else { 0.72 * (1.0 - ((u - 0.4) / 0.6).powf(2.6)).max(0.0) + 0.02 } }; let gy = |z: f32| 1.27 + if z > 0.0 { 0.20 * (z / 1.8).powi(2) } else { 0.05 * (z / 1.8).powi(2) };
    let (nz, na) = match k.lod { 0 => (16, 5), 1 => (9, 3), _ => (5, 2) }; let zs = lin(-1.8, 1.8, nz); let mid = vec3(0.0, 0.5, 0.0); let hull = |z: f32, a: f32, off: f32| { let c = a.cos(); vec3(c.signum() * c.abs().powf(0.42) * (hb(z) - off).max(0.0), gy(z) - (gy(z) + 0.35) * a.sin().max(0.0).powf(0.8), z) };
    for (a0, a1, p) in [(0.0f32, 0.36f32, PAINT), (0.36, pi * 0.5, under), (pi * 0.5, pi - 0.36, under), (pi - 0.36, pi, PAINT)] { k.put(facing(grid(&zs, &lin(a0, a1, na), 60.0, |z, a| hull(z, a, 0.0)), mid, true), p) }
    if !lo { for (a0, a1) in [(0.0f32, 0.12f32), (pi - 0.12, pi)] { k.put(facing(grid(&zs, &lin(a0, a1, 1), 60.0, |z, a| hull(z, a, 0.05)), mid, false), TIMBER) } }
    k.put(facing(grid(&[0.0, 1.0], &lin(0.0, pi, na * 4), 60.0, |r, a| vec3(0.0, 0.7, -1.8).lerp(hull(-1.8, a, 0.0), r)), mid, true), PAINT.k(0.9)); k.b(vec3(0.0, 0.60, 1.80), vec3(0.09, 1.90, 0.10), 0.0, under.k(0.8)); // stern board cut to the hull, stem post over the seam of the bow
    let n = if lo { 3 } else { 9 }; for i in 0..n { let (z, w) = (-1.8 + 3.6 * i as f32 / n as f32, -1.8 + 3.6 * (i + 1) as f32 / n as f32); for sg in [-1.0f32, 1.0] { k.beam(vec3(sg * hb(z), gy(z), z), vec3(sg * hb(w), gy(w), w), 0.08, 0.06, 0.0, CREAM) } }
    k.b(vec3(0.0, 1.08, -0.585), vec3(1.22, 0.2, 2.36), 0.0, soil); k.b(vec3(0.0, 1.08, 0.9), vec3(0.84, 0.2, 0.62), 0.0, soil); if !lo { k.b(vec3(0.0, 1.25, -1.25), vec3(1.34, 0.045, 0.24), 0.006, TIMBER) }
    // mast, stays and shrouds; the beans have not reached the top yet
    let top = vec3(0.0, 3.0, -0.1); k.rod(vec3(0.0, 0.9, -0.1), top + Vec3::Y * 0.12, 0.034, if lo { 4 } else { 7 }, TIMBER_D); if !lo { k.b(top + vec3(0.0, 0.0, -0.2), vec3(0.012, 0.18, 0.34), 0.0, CORAL) }
    let mut lf = MeshData::new(); let (g, w) = match k.lod { 0 => (40, 0.17), 1 => (17, 0.26), _ => (7, 0.44) };
    let stays = [vec3(0.0, 1.42, 1.62), vec3(0.0, 1.22, -1.66), vec3(-0.62, 1.2, -0.95), vec3(0.62, 1.2, -0.95), vec3(-0.66, 1.2, -0.1), vec3(0.66, 1.2, -0.1), vec3(-0.52, 1.2, 0.72), vec3(0.52, 1.2, 0.72)];
    for (i, a) in stays.into_iter().enumerate() { let i = i as i32; if !lo { k.rod(a, top, 0.009, 4, TIMBER) } let reach = 0.62 + 0.3 * hash2(i, 5, 91);
        for j in 0..g { let q = a.lerp(top, (j as f32 + 0.5) / g as f32 * reach); let (sn, cs) = (hash2(j, i, 92) * 6.283).sin_cos(); let e = vec3(cs, 0.2, sn) * 0.08; frond(&mut lf, q + e, vec3(cs, -0.45, sn).normalize(), vec3(0.6 * cs, 0.7, 0.6 * sn).normalize(), w, mul_rgb([0x6F, 0x9E, 0x4A], 0.78 + 0.34 * hash2(j, i, 93))); if k.hi() && j % 9 == 4 { k.ball(q + e * 1.3, 0.035, 8, s(Mat::Flat, 0xE8573C)) } } }
    let m = match k.lod { 0 => 9, 1 => 5, _ => 0 }; for i in 0..10 { let c = vec3(if i % 2 == 0 { -0.38 } else { 0.38 }, 1.19, -1.55 + 0.52 * (i / 2) as f32); for j in 0..m { let (sn, cs) = (j as f32 * 2.4).sin_cos(); let e = j as f32 / m as f32; frond(&mut lf, c + vec3(cs, 0.0, sn) * 0.05, vec3(cs * (0.35 + e), 1.0 - 0.6 * e, sn * (0.35 + e)).normalize(), vec3(-cs, 0.7, -sn).normalize(), 0.21, mul_rgb([0x86, 0xB4, 0x6A], 0.78 + 0.3 * hash2(i, j, 94))) } }
    k.raw(two_sided(lf));
    k.sb(vec3(0.0, 0.56, -0.60), vec3(1.34, 1.36, 2.42)); k.sb(vec3(0.0, 0.56, 0.92), vec3(0.98, 1.36, 0.62)); k.sb(vec3(0.0, 0.60, 1.45), vec3(0.44, 1.44, 0.44));
}
