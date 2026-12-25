//! First aid: the enamel case with its knot, and the gauze roll in its coral tin. Our mark is a reef knot (docs/ART_BIBLE.md 7), never a cross.
//! Both keep the palm at the origin and the outer sizes that the healing animation (pal_character `use_hands`) works with.
use crate::items::ribbon;
use crate::style::VOID;
use crate::tk::*;
use crate::Built;
use pal_core::mesh::tube;
use pal_core::*;

/// Paints of this family; what they look like is in bake/aid.rs.
pub const CREAM: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.45);
pub const CORAL: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.34);
pub const IRON: Pt = pt(Mat::GunMetal, 0x42464B, 0.30);
pub const ZINC: Pt = pt(Mat::MetalBare, 0x7C8387, 0.40);
pub const HIDE: Pt = pt(Mat::Leather, 0x74482F, 0.20);
pub const GAUZE: Pt = pt(Mat::Fabric, 0xF3EBD8, 0.30);
pub const FOOT: Pt = pt(Mat::Rubber, 0x282A2C, 0.10);

/// Centre of the case below the palm, its width and height.
pub const CASE: (f32, f32, f32) = (-0.138, 0.312, 0.200);
/// Front view of the case grown by `g`: the corner at (+x, +y) is clipped, as on everything the Survey makes.
fn outline(g: f32) -> Vec<Vec2> {
    let (cy, w, h) = CASE; let (a, b, r, c) = (w * 0.5 + g, h * 0.5 + g, 0.020 + g, 0.052 + g * 0.6);
    rnd(&[(-a, cy - b, r), (a, cy - b, r), (a, cy + b - c, r * 0.5), (a - c, cy + b, r * 0.5), (-a, cy + b, r)], 3)
}

pub fn medkit() -> Built { (medkit_asm().done(0.12, 0.06, false), vec![]) }
pub fn medkit_asm() -> Asm {
    let mut a = Asm::default(); let (cy, w, h) = CASE; let top = cy + h * 0.5;
    // two pressed shells, each with a raised field; between them a rolled steel bead
    a.add(slab(&outline(0.0), &[], 0.060, 0.0085).at(vec3(0.0, 0.0, 0.0310)).pt(CREAM)); a.add(slab(&outline(0.0), &[], 0.050, 0.0085).at(vec3(0.0, 0.0, -0.0290)).pt(CREAM));
    for (z, d) in [(-0.0545f32, 0.0060f32), (0.0615, 0.0060)] { a.add(slab(&outline(-0.0170), &[], d, 0.0028).at(vec3(0.0, 0.0, z)).pt(CREAM)); }
    a.add(slab(&outline(0.0030), &[], 0.0062, 0.0018).at(vec3(0.0, 0.0, -0.0015)).pt(ZINC));
    // steel caps on the three square corners, over both shells
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0)] {
        let (x, y) = (sx * w * 0.5, cy + sy * h * 0.5); let q = |u: f32, v: f32, r: f32| (x - sx * u, y - sy * v, r);
        for (z, d) in [(0.0330f32, 0.0600f32), (-0.0310, 0.0500)] { a.add(slab(&rnd(&[q(-0.0022, -0.0022, 0.0210), q(0.0440, -0.0022, 0.0020), q(0.0440, 0.0060, 0.0060), q(0.0060, 0.0440, 0.0060), q(-0.0022, 0.0440, 0.0020)], 3), &[], d, 0.0085).pt(IRON).at(vec3(0.0, 0.0, z))); }
    }
    // toggle latches: hinged lever on the lid, wire bail over the bead, hook on the body
    for x in [-0.0950f32, 0.0700] {
        a.add(block(0.0300, 0.0030, 0.0360, 0.0008).at(vec3(x, top + 0.0012, -0.0290)).pt(IRON)); a.add(block(0.0240, 0.0050, 0.0290, 0.0016).rx(0.06).at(vec3(x, top + 0.0068, -0.0270)).pt(ZINC)); a.add(block(0.0240, 0.0032, 0.0090, 0.0012).rx(-0.45).at(vec3(x, top + 0.0092, -0.0445)).pt(ZINC));
        a.add(rod(0.0036, 0.0300, 0.0008, 10).right().at(vec3(x - 0.0150, top + 0.0048, -0.0165)).pt(IRON));
        let y = top + 0.0062; a.add(tube(&spline(&[vec3(x - 0.0115, y, -0.0200), vec3(x - 0.0115, y + 0.0006, 0.0000), vec3(x - 0.0105, y - 0.0004, 0.0150), vec3(x, y - 0.0008, 0.0175), vec3(x + 0.0105, y - 0.0004, 0.0150), vec3(x + 0.0115, y + 0.0006, 0.0000), vec3(x + 0.0115, y, -0.0200)], 2), &[0.0015], 6).pt(ZINC));
        a.add(block(0.0240, 0.0030, 0.0240, 0.0008).at(vec3(x, top + 0.0012, 0.0220)).pt(IRON)); a.add(plate(&rnd(&[(-0.0260, top, 0.0), (-0.0100, top, 0.0), (-0.0085, top + 0.0095, 0.0020), (-0.0150, top + 0.0105, 0.0020), (-0.0190, top + 0.0070, 0.0030)], 2), &[], 0.0150, 0.0010).at(vec3(x, 0.0, 0.0010)).pt(IRON));
    }
    // hinges below, and four feet to set it down on
    for x in [-0.0800f32, 0.0800] { for (dx, l) in [(-0.0225f32, 0.0140f32), (-0.0070, 0.0140), (0.0085, 0.0140)] { a.add(rod(0.0052, l, 0.0008, 12).right().at(vec3(x + dx, top - h - 0.0035, -0.0015)).pt(IRON)); } }
    for x in [-0.1080f32, 0.1080] { for z in [-0.0330f32, 0.0400] { a.add(rod(0.0075, 0.0060, 0.0015, 12).at(vec3(x, top - h - 0.0058, z)).pt(FOOT)); } }
    // handle: two folded lugs with a pin, steel rod, leather sewn round it
    for s in [-1.0f32, 1.0] { let x = s * 0.0690;
        a.add(block(0.0340, 0.0034, 0.0300, 0.0010).at(vec3(x, top + 0.0014, 0.0)).pt(IRON)); a.add(plate(&rnd(&[(-0.0110, top, 0.0), (0.0110, top, 0.0), (0.0085, 0.0040, 0.0080), (-0.0085, 0.0040, 0.0080)], 4), &[], 0.0050, 0.0014).at(vec3(x, 0.0, 0.0)).pt(IRON)); a.add(rod(0.0058, 0.0110, 0.0016, 12).right().at(vec3(x - 0.0055, -0.0040, 0.0)).pt(ZINC));
        for z in [-0.0100f32, 0.0100] { a.add(turn(&[(0.0, 0.0), (0.0036, 0.0), (0.0030, 0.0020), (0.0, 0.0024)], 0.0, 10).at(vec3(x + s * 0.0100, top + 0.0030, z)).pt(ZINC)); }
    }
    a.add(rod(0.0050, 0.1360, 0.0, 10).right().at(vec3(-0.0680, -0.0040, 0.0)).pt(ZINC));
    let r = |x: f32, u: f32, v: f32| (vec3(x, -0.0010, 0.0), u, v); a.add(grip(&[r(-0.0560, 0.0100, 0.0095), r(-0.0530, 0.0126, 0.0118), r(-0.0300, 0.0146, 0.0136), r(0.0, 0.0156, 0.0146), r(0.0300, 0.0146, 0.0136), r(0.0530, 0.0126, 0.0118), r(0.0560, 0.0100, 0.0095)], Vec3::Z, 2.3, 18).pt(HIDE));
    // back: webbing loop for the belt
    for x in [-0.0700f32, 0.0700] { a.add(block(0.0260, 0.0060, 0.0040, 0.0010).at(vec3(x, cy + 0.0500, 0.0655)).pt(IRON)); a.add(block(0.0260, 0.0060, 0.0040, 0.0010).at(vec3(x, cy - 0.0500, 0.0655)).pt(IRON)); a.add(ribbon(&spline(&[vec3(x, cy + 0.0510, 0.0660), vec3(x, cy + 0.0250, 0.0695), vec3(x, cy - 0.0250, 0.0695), vec3(x, cy - 0.0510, 0.0660)], 2), Vec3::X, 0.0220, 0.0022).pt(HIDE)); }
    a
}
/// Own chain: outline, clipped corner and the knot (it is painted) survive every step.
pub fn medkit_lods() -> Vec<(MeshData, f32)> { let m = medkit().0; vec![(m.clone(), 14.0), (reduce(&m, 0.0120, 0.0008), 40.0), (reduce(&m, 0.0300, 0.0025), 80.0)] }

/// Roll on its side in half a tin; the free end hangs over the saw edge in front.
pub fn bandage() -> Built { (bandage_asm().done(0.075, 0.03, false), vec![]) }
pub const ROLL: f32 = 0.0430;
pub fn bandage_asm() -> Asm {
    let mut a = Asm::default(); let r = ROLL;
    // the wound layers stand unevenly at both ends; the turns themselves are painted
    a.add(turn(&[(0.0135, -0.0330), (0.0180, -0.0345), (0.0225, -0.0338), (0.0290, -0.0358), (0.0345, -0.0350), (0.0390, -0.0368), (r, -0.0350), (r, 0.0352), (0.0395, 0.0366), (0.0340, 0.0346), (0.0280, 0.0360), (0.0230, 0.0340), (0.0180, 0.0350), (0.0135, 0.0332)], 0.0, 32).right().pt(GAUZE));
    a.add(turn(&[(0.0095, -0.0390), (0.0135, -0.0390), (0.0135, 0.0390), (0.0095, 0.0390)], 0.0008, 18).right().pt(CORAL)); a.add(turn(&[(0.0, -0.0300), (0.0098, -0.0300), (0.0098, 0.0300), (0.0, 0.0300)], 0.0, 12).right().pt(VOID));
    let tail = spline(&[vec3(0.0, 0.0360, 0.0270), vec3(0.0, 0.0446, 0.0040), vec3(0.0, 0.0405, -0.0260), vec3(0.0010, 0.0240, -0.0480), vec3(0.0020, 0.0010, -0.0585), vec3(0.0010, -0.0230, -0.0560), vec3(-0.0010, -0.0450, -0.0590), vec3(-0.0020, -0.0640, -0.0640)], 4);
    a.add(ribbon(&tail, Vec3::X, 0.0660, 0.0024).pt(GAUZE));
    let e = tail[tail.len() - 1]; for i in 0..9 { let l = 0.0060 + 0.0030 * (i * 5 % 4) as f32; a.add(block(0.0011, l, 0.0011, 0.0).rz(0.12 * ((i * 7 % 5) as f32 - 2.0)).at(vec3(e.x - 0.0312 + 0.0078 * i as f32, e.y - l * 0.40, e.z - 0.0010)).pt(GAUZE)); }
    // half tin with rolled rims, a cheek at each end that carries the core, and the saw edge the gauze is torn on
    let arc = |r0: f32, r1: f32, d0: f32, d1: f32, n: usize| { let q = |r: f32, i: usize| { let t = (d0 + (d1 - d0) * i as f32 / n as f32).to_radians(); vec2(t.cos() * r, t.sin() * r) }; let mut o: Vec<Vec2> = (0..=n).map(|i| q(r0, i)).collect(); o.extend((0..=n).rev().map(|i| q(r1, i))); o };
    a.add(plate(&arc(0.0505, 0.0468, 176.0, 342.0, 18), &[], 0.0800, 0.0010).pt(CORAL)); for x in [-0.0395f32, 0.0395] { a.add(plate(&arc(0.0524, 0.0462, 174.0, 344.0, 18), &[], 0.0050, 0.0016).at(Vec3::X * x).pt(ZINC)); }
    for x in [-0.0398f32, 0.0398] { let mut o = arc(0.0480, 0.0, 180.0, 360.0, 14); o.truncate(15); o.extend(pts(&[(0.0480, 0.0060), (0.0190, 0.0190), (-0.0190, 0.0190), (-0.0480, 0.0060)])); let hole = ngon(0.0, 0.0, 0.0140, 16, 0.5); a.add(plate(&o, &[hole], 0.0018, 0.0005).at(Vec3::X * x).pt(CORAL)); }
    a.add(plate(&rnd(&[(0.0455, -0.0180, 0.0), (0.0490, -0.0180, 0.0), (0.0545, -0.0060, 0.0010), (0.0530, -0.0050, 0.0005)], 1), &[], 0.0760, 0.0004).pt(ZINC)); for i in 0..15 { a.add(plate(&pts(&[(0.0528, -0.0060), (0.0546, -0.0062), (0.0560, -0.0018)]), &[], 0.0030, 0.0).at(Vec3::X * (0.0050 * (i as f32 - 7.0))).pt(ZINC)); }
    a
}
pub fn bandage_lods() -> Vec<(MeshData, f32)> { let m = bandage().0; vec![(m.clone(), 10.0), (reduce(&m, 0.0060, 0.0006), 30.0), (reduce(&m, 0.0160, 0.0015), 60.0)] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn aid_sizes() { for (n, m, lo, hi) in [("medkit", medkit().0, 2_500, 6_000), ("bandage", bandage().0, 1_500, 4_000)] { let (a, b) = m.bounds(); println!("{n} {} tris {a:?} {b:?}", m.tris()); assert!((lo..=hi).contains(&m.tris()), "{n} {}", m.tris()); } }
}
