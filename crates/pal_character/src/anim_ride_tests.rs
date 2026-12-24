//! Hanging under a cargo line, in numbers: the hand stays on the handle, the gun on its line, nothing pops when he takes hold or lets go.
use super::*;
use pal_core::sandbox::BodyPose;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
fn line(d: Vec3, speed: f32) -> Option<BodyPose> { Some(BodyPose::Ride { grip: vec3(0.0, 1.95, 0.0), dir: d, speed }) }
const WAYS: [(&str, Vec3); 5] = [("ahead", vec3(0.0, 0.0, -1.0)), ("right", vec3(1.0, 0.0, 0.0)), ("left", vec3(-1.0, 0.0, 0.0)), ("behind", vec3(0.0, 0.0, 1.0)), ("down", vec3(0.0, -0.5, -0.866))];
/// middle of the fist
fn fist(a: &Animator) -> Vec3 { let m = &a.joints[J::HandL as usize]; let b = binds(); pos(m) + m.transform_vector3(b.h0[L] * 0.075 + b.p0[L] * 0.02) }

#[test] fn the_hand_stays_on_the_handle_and_the_gun_on_its_line() {
    for (n, d) in WAYS { for speed in [1.5, 6.0, 15.0] { for (hold, ads) in [(Hold::Empty, 0.0), (Hold::Pickaxe, 0.0), (Hold::Rifle, 0.0), (Hold::Rifle, 1.0), (Hold::Pistol, 1.0), (Hold::Sniper, 1.0)] {
        let go = AnimInput { hold, ads, grounded: true, vel_local: vec3(0.0, 0.0, 5.6), ..Default::default() }; let mut a = Animator::new(); for _ in 0..70 { a.update(&go, DT, 0, &flat) }
        let on = AnimInput { hold, ads, grounded: false, vel_local: vec3(d.x, d.y, -d.z) * speed, ..Default::default() }; let mut slip = 0.0f32; let mut off = 0.0f32; let mut low = 9.0f32; let mut head = [Vec3::splat(9.0), Vec3::splat(-9.0)]; let mut chest = head;
        for f in 0..240 { a.set_body_pose(line(d, speed)); a.update(&on, DT, 0, &flat); if f >= 18 { slip = slip.max(fist(&a).distance(vec3(0.0, 1.95, 0.0))); low = low.min(pos(&a.joints[J::FootL as usize]).y).min(pos(&a.joints[J::FootR as usize]).y); if ads > 0.5 { off = off.max((a.weapon_xform().transform_vector3(Vec3::NEG_Z)).angle_between(Vec3::NEG_Z)) } }
            if f >= 60 { let m = &a.joints[J::Head as usize]; let h = pos(m) + m.transform_vector3(Vec3::Y * 0.10); let c = pos(&a.joints[J::Chest as usize]); head = [head[0].min(h), head[1].max(h)]; chest = [chest[0].min(c), chest[1].max(c)]; } }
        let mid = |r: [Vec3; 2]| (r[0] + r[1]) * 0.5; let w = |r: [Vec3; 2]| (r[1] - r[0]).max_element() * 50.0; let (h, c) = (mid(head), mid(chest));
        println!("ride {n:<7}{speed:4.1} {hold:?} {ads:.0}: head {:.2} {:.2} {:.2} +-{:.0} cm, chest {:.2} {:.2} {:.2} +-{:.0} cm, fist off by {:.1} cm, gun off by {:.1} deg, lowest ankle {:.2}", h.x, h.y, h.z, w(head), c.x, c.y, c.z, w(chest), slip * 100.0, off.to_degrees(), low);
        assert!(slip < 0.012, "{n} {speed} {hold:?}: the fist leaves the handle by {slip:.3} m"); assert!(off < 0.035, "{n} {speed} {hold:?}: the gun points {:.1} degrees away", off.to_degrees()); assert!(low > 0.05, "{n} {speed} {hold:?}: an ankle hangs at {low:.2}"); } } }
}
/// On at a run, off at any moment, shot dead on the line, and bad numbers from outside.
#[test] fn taking_hold_and_letting_go_do_not_pop() {
    for hold in [Hold::Empty, Hold::Rifle] { for off in [3usize, 9, 20, 90] { for dead in [false, true] { let mut a = Animator::new(); let go = AnimInput { hold, grounded: true, vel_local: vec3(0.0, 0.0, 5.6), ..Default::default() }; for _ in 0..70 { a.update(&go, DT, 0, &flat) }
        let mut was = a.joints.clone(); let mut worst = (0.0f32, 0usize, 0usize); for f in 0..off + 40 { let up = f < off; a.set_body_pose(if up { line(Vec3::NEG_Z, 13.0) } else { None });
            let i = AnimInput { hold: if dead && !up { Hold::Empty } else { hold }, mode: if dead && !up { MoveMode::Dead } else { MoveMode::Ground }, grounded: false, time_in_air: if up { 0.0 } else { (f - off) as f32 * DT }, vel_local: vec3(0.0, 0.0, 13.0), ..Default::default() }; a.update(&i, DT, 0, &flat);
            for (j, m) in a.joints.iter().enumerate() { assert!(m.is_finite()); if j == J::Weapon as usize { continue } let s = pos(m).distance(pos(&was[j])); if s > worst.0 { worst = (s, j, f) } } was = a.joints.clone(); }
        println!("ride {hold:?}, off after {off} frames, dead {dead}: biggest step {:.1} cm, joint {} in frame {}", worst.0 * 100.0, worst.1, worst.2); assert!(worst.0 < 0.40, "{hold:?} {off} {dead}: {worst:?}"); } } }
    let mut a = Animator::new(); for p in [Vec3::NAN, Vec3::splat(f32::INFINITY), Vec3::splat(1e9), Vec3::ZERO] { for s in [f32::NAN, 1e9, -5.0] { a.set_body_pose(Some(BodyPose::Ride { grip: p, dir: p, speed: s })); for _ in 0..20 { a.update(&AnimInput::default(), DT, 0, &flat) } assert!(a.palette.iter().all(|m| m.is_finite())) } }
}
