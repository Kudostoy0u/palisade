//! Guns in the hands, in numbers: a broken-off reload, the magazine that falls.
use super::*;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn g() -> AnimInput { AnimInput { grounded: true, ..Default::default() } }
const GUNS: [Hold; 6] = [Hold::Rifle, Hold::Shotgun, Hold::Smg, Hold::Pistol, Hold::Sniper, Hold::Launcher];
/// A reload that is broken off anywhere brings the hands back to the hold within half a second.
#[test] fn a_broken_reload_returns_to_the_hold() {
    for hold in GUNS { let base = AnimInput { hold, ..g() }; let mut still = Animator::new(); for _ in 0..90 { still.update(&base, DT, 0, &flat) }
        for at in [0.1f32, 0.3, 0.5, 0.7, 0.9] { let mut a = Animator::new(); for _ in 0..60 { a.update(&base, DT, 0, &flat) } let n = (at * 120.0) as usize; for f in 0..n { a.update(&AnimInput { action: ActionKind::Reload, action_t: f as f32 / 120.0, action_seq: 1, ..base }, DT, 0, &flat) } for _ in 0..30 { a.update(&AnimInput { action_seq: 1, ..base }, DT, 0, &flat) }
            for j in [J::HandL, J::HandR] { let w = |a: &Animator| (a.weapon_xform().inverse() * a.joints[j as usize]).w_axis.truncate(); let d = w(&a).distance(w(&still)); assert!(d < 0.02, "{hold:?} broken off at {at}: {j:?} is {d:.3} m from its place on the gun") } } }
}
/// The old magazine falls once per reload, downwards, and not at all when the reload is broken off before he has let it go.
#[test] fn the_old_magazine_falls_once() {
    let rig = GunRig { left: vec3(0.0, 0.02, -0.21), sight: 0.12, parts: [Some(RigPart { role: Role::Mag, pivot: Vec3::ZERO, axis: Vec3::NEG_Y, travel: 0.17, hand: Some(vec3(-0.012, -0.06, -0.12)) }), None, None, None, None, None], ..Default::default() }; let base = AnimInput { hold: Hold::Rifle, ..g() };
    for (stop, want) in [(1.0f32, 3), (0.30, 0)] { let mut a = Animator::new(); a.set_gun(Some(rig)); let mut n = 0; for round in 1..=3u32 { for f in 0..60 { a.update(&AnimInput { action_seq: round - 1, ..base }, DT, 0, &flat); assert!(a.take_dropped().is_none(), "frame {f}") } for f in 0..(138.0 * stop) as usize { a.update(&AnimInput { action: ActionKind::Reload, action_t: f as f32 / 138.0, action_seq: round, ..base }, DT, 0, &flat); if let Some(d) = a.take_dropped() { n += 1; println!("magazine let go at {:.2}, {:.2} m high, speed {:.2}", f as f32 / 138.0, d.xf.w_axis.y, d.vel); assert!(d.part == 0 && d.vel.y < 0.0) } } } assert_eq!(n, want) }
}
