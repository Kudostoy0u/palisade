//! Push charge ("shockwave"), our own design: a short air bottle with a cream bell with a bare lip at each end, held round its ribbed waist. Pulling the coral tear strip bursts it: air, no
//! splinters. No yellow: that belongs to what explodes. Its double horn cannot be mistaken for the stout hexagonal grenade. Origin in the palm, long axis up, 0.19 m high: a fist covers the ribbed waist (9 cm), and both
//! bells stand clear of it above and below, so it is known in the hand from the player's camera.
use crate::style::*;
use crate::tk::*;
use crate::Built;
use pal_core::*;
use std::f32::consts::{PI, TAU};
const CORAL_P: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.34); const HORN: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.45); const IRON: Pt = pt(Mat::GunMetal, 0x42464B, 0.30); const LIP: Pt = pt(Mat::MetalBare, 0x7C8387, 0.40);
/// How far each bell is moved out from the first, short model.
const OUT: f32 = 0.028;
/// Own chain: the six spokes and the ring survive the first step.
pub fn lods() -> Vec<(MeshData, f32)> { let m = build().0; vec![(m.clone(), 12.0), (reduce(&m, 0.0100, 0.0008), 35.0), (reduce(&m, 0.0240, 0.0016), 60.0)] }
pub fn build() -> Built { (asm().done(0.12, 0.05, false), vec![]) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm {
    let mut a = Asm::default();
    for up in [true, false] { let f = |m: MeshData| { let m = m.at(Vec3::Y * OUT); if up { m } else { m.rx(PI) } };
        // bell (its seam towards the palm, away from the lettering), dark throat, guard with six spokes
        a.add(f(turn(&[(0.0, 0.0240), (0.0250, 0.0240), (0.0255, 0.0300), (0.0285, 0.0400), (0.0350, 0.0510), (0.0440, 0.0600), (0.0440, 0.0630), (0.0400, 0.0630), (0.0310, 0.0530), (0.0, 0.0470)], 0.0, 28).ry(PI * 0.5)).pt(HORN));
        a.add(f(hoop(0.0405, 0.0468, 0.0060, 0.0018, 28).at(Vec3::Y * 0.0625)).pt(LIP)); a.add(f(turn(&[(0.0, 0.0460), (0.0300, 0.0524), (0.0385, 0.0618), (0.0, 0.0490)], 0.0, 16)).pt(VOID));
        for i in 0..3 { a.add(f(block(0.0800, 0.0026, 0.0036, 0.0006).at(Vec3::Y * 0.0622).ry(i as f32 / 3.0 * PI)).pt(LIP)); } a.add(f(turn(&[(0.0, 0.0560), (0.0095, 0.0590), (0.0110, 0.0630), (0.0080, 0.0665), (0.0, 0.0680)], 0.0, 14)).pt(LIP));
        a.add(f(hoop(0.0250, 0.0305, 0.0060, 0.0, 24).at(Vec3::Y * 0.0265)).pt(LIP)); for y in [0.0104, 0.0190, 0.0276, 0.0362, 0.0448] { a.add(f(hoop(0.0255, 0.0292, 0.0058, 0.0, 20).at(Vec3::Y * (y - OUT))).pt(RUBBER)); }
    }
    a.add(rod(0.0262, 0.0520 + 2.0 * OUT, 0.0, 24).at(Vec3::Y * (-0.0260 - OUT)).pt(IRON));
    // tear strip with its tab and ring, on the side away from the palm
    a.add(hoop(0.0260, 0.0300, 0.0120, 0.0, 24).pt(CORAL_P)); a.add(block(0.0050, 0.0140, 0.0220, 0.0012).at(vec3(0.0, 0.0, -0.0370)).pt(CORAL_P)); a.add(hoop(0.0115, 0.0160, 0.0042, 0.0012, 20).rz(PI * 0.5).at(vec3(0.0, 0.0, -0.0605)).pt(LIP)); let _ = TAU;
    a
}
#[cfg(test)]
mod tests { use super::*; #[test] fn shockwave_size() { let m = build().0; let (a, b) = m.bounds(); println!("shockwave {} tris {a:?} {b:?}", m.tris()); 
    assert!((2_000..=6_000).contains(&m.tris())); // limit: 2-6k is the studio's budget for held items (CLAUDE.md); 4,774 since both bells stand clear of the fist
    let h = b.y - a.y; assert!((0.18..=0.20).contains(&h) && (a.y + b.y).abs() < 0.002, "{h}"); } }
