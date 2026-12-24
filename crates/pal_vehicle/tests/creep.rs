//! A car held still on a slope stays there, whatever lever the tyre forces have (`Spec::tip`). Uses the free functions of `drive` with changed copies of the numbers.
use pal_core::{phys::*, *};
use pal_vehicle::{drive::*, tune::*};
/// Metres it moves in 30 s on a slope of 0.3, after 5 s to settle.
fn creep(base: &Spec, tip: f32, bar: f32, droop: f32) -> f32 {
    let s = Spec { tip, bar, droop, ..*base }; let mut hf = HeightField::flat(65, 4.0, 0.0); for j in 0..65 { for i in 0..65 { hf.h[j * 65 + i] = 50.0 + i as f32 * 1.2 } }
    let y = hf.height(0.0, 0.0); let mut b = Body::new(&s, vec3(0.0, y + 0.05, 0.0), Quat::from_rotation_arc(Vec3::Y, hf.normal(0.0, 0.0))); let mut t = [Tyre::default(); 4]; let d = Drive { engine: 1.0, gas: 0.0, steer: 0.0, hand: false, parked: false, level: None }; let mut p = Vec3::ZERO; let h = 1.0 / 180.0;
    for k in 0..6300 { if k == 900 { p = b.pos } fall(&mut b, h); roll(&s, &mut b, &mut t, &d, &hf, &[], h); advance(&mut b, h) } b.pos.distance(p)
}
#[test] fn held_still_on_a_slope() { for (n, s) in [("truck", &TRUCK), ("buggy", &BUGGY)] { for (tip, bar, droop) in [(0.24, 0.45, 0.15), (0.50, 0.05, 0.20), (1.0, 0.05, 0.20)] { let d = creep(s, tip, bar, droop); println!("{n} tip {tip} bar {bar} droop {droop}: creeps {d:.4} m in 30 s"); assert!(d < 0.02, "{n} tip {tip}: {d} m") } } }
