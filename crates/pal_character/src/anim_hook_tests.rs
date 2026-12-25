//! On the grappler line, in numbers.
use super::*;
use pal_core::sandbox::BodyPose;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
/// the hook in direction `d`, at first 30 m away, the pull up to 25 m/s in 0.3 s; it stops 3 m before the hook
fn pull(a: &mut Animator, d: Vec3, f: usize, hold: Hold) { let v = d * 25.0 * saturate(f as f32 * DT / 0.3); a.set_body_pose(Some(BodyPose::Hook { to: Vec3::Y * 1.2 + d * (30.0 - 25.0 * (f as f32 * DT - 0.15).max(0.0)).max(3.0), pull: true })); a.update(&AnimInput { hold, ads: 1.0, grounded: false, time_in_air: f as f32 * DT, vel_local: vec3(v.x, v.y, -v.z), ..Default::default() }, DT, 0, &flat) }

#[test] fn both_hands_on_the_gun_and_the_gun_on_the_hook() {
    for (n, d) in [("ahead", vec3(0.0, 0.3, -0.95)), ("level", Vec3::NEG_Z), ("up", vec3(0.0, 0.97, -0.24)), ("down", vec3(0.0, -0.4, -0.92)), ("right", vec3(0.9, 0.3, -0.3)), ("left", vec3(-0.9, 0.3, -0.3)), ("behind", vec3(0.1, 0.3, 0.95))] { let d = d.normalize(); let mut a = Animator::new(); a.set_left_hand(Some(vec3(0.0, 0.0165, -0.240))); for _ in 0..60 { a.update(&AnimInput { hold: Hold::Rifle, ads: 1.0, grounded: true, ..Default::default() }, DT, 0, &flat) }
        // the left hand stays where it holds the gun when he aims
        let grip = |a: &Animator| a.weapon_xform().inverse().transform_point3(pos(&a.joints[J::HandL as usize])); let held = grip(&a);
        let mut on = 99; let mut far = 0.0f32; let mut worst = 0.0f32; for f in 0..90 { pull(&mut a, d, f, Hold::Rifle); let e = a.weapon_xform().transform_vector3(Vec3::NEG_Z).angle_between(d); if e < 0.09 && on == 99 { on = f } if f > 40 { worst = worst.max(e) }
            if f > 40 { far = far.max(grip(&a).distance(held)) } }
        let j = |k: J| pos(&a.joints[k as usize]); let bend = |s: usize| { let (u, l, h) = if s == L { (J::UpArmL, J::ForeArmL, J::HandL) } else { (J::UpArmR, J::ForeArmR, J::HandR) }; (j(l) - j(u)).angle_between(j(h) - j(l)).to_degrees() }; let h = &a.joints[J::Head as usize]; let head = pos(h) + h.transform_vector3(Vec3::Y * 0.10);
        println!("hook {n:<7}: gun on the hook after {on} frames, later {:.1} deg off, left hand {:.1} cm from its grip, elbows bent {:.0} {:.0}, head {:.2}, chest {:.2}, feet {:.2} {:.2}", worst.to_degrees(), far * 100.0, bend(L), bend(R), head, j(J::Chest), j(J::FootL), j(J::FootR));
        assert!(on < 24, "{n}: the gun comes round too late"); assert!(worst < 0.09, "{n}: the gun points away from the hook"); assert!(far < 0.03, "{n}: the left hand is off the gun"); assert!(bend(L) < 55.0 && bend(R) < if n == "up" { 110.0 } else { 95.0 }, "{n}: the arms are not long (straight up the left hand is 24 cm further along the gun, so the right arm cannot be)"); }
}
/// Cut at any moment, on the ground, in the air, dead; the hook right above, right here, nowhere.
#[test] fn a_line_that_goes_does_not_pop() {
    for off in [1usize, 5, 12, 40] { for dead in [false, true] { let mut a = Animator::new(); let go = AnimInput { hold: Hold::Rifle, ads: 1.0, grounded: true, vel_local: vec3(0.0, 0.0, 5.6), ..Default::default() }; for _ in 0..70 { a.update(&go, DT, 0, &flat) }
        let mut was = a.joints.clone(); let mut worst = (0.0f32, 0usize, 0usize); for f in 0..off + 40 { if f < off { pull(&mut a, vec3(0.3, 0.4, -0.86), f, Hold::Rifle) } else { a.set_body_pose(None); a.update(&AnimInput { hold: if dead { Hold::Empty } else { Hold::Rifle }, mode: if dead { MoveMode::Dead } else { MoveMode::Ground }, grounded: false, time_in_air: f as f32 * DT, vel_local: vec3(3.0, 3.0, 15.0), ..Default::default() }, DT, 0, &flat) }
            for (j, m) in a.joints.iter().enumerate() { assert!(m.is_finite()); if j == J::Weapon as usize { continue } let s = pos(m).distance(pos(&was[j])); if s > worst.0 { worst = (s, j, f) } } was = a.joints.clone(); }
        println!("hook cut after {off} frames, dead {dead}: biggest step {:.1} cm, joint {} in frame {}", worst.0 * 100.0, worst.1, worst.2); assert!(worst.0 < if off > 11 && !dead { 0.20 } else { 0.35 }, "{off} {dead}: {worst:?}"); } }
    let mut a = Animator::new(); for to in [Vec3::NAN, Vec3::ZERO, Vec3::Y * 1.2, Vec3::Y * 40.0, Vec3::NEG_Y * 40.0, Vec3::splat(1e30)] { a.set_body_pose(Some(BodyPose::Hook { to, pull: true })); for _ in 0..30 { a.update(&AnimInput { hold: Hold::Rifle, ..Default::default() }, DT, 0, &flat) } assert!(a.palette.iter().all(|m| m.is_finite()), "{to}") }
}
/// Head and chest as drawn against the shapes shots can hit (`pal_sim::combat`: he counts as on foot, at the speed of the pull).
#[test] fn on_the_line_he_is_hit_where_he_is_seen() { use pal_core::carried::*; let mut bad = vec![];
    for (n, d) in [("ahead", vec3(0.0, 0.3, -0.95)), ("level", Vec3::NEG_Z), ("up", vec3(0.0, 0.97, -0.24)), ("down", vec3(0.0, -0.4, -0.92)), ("right", vec3(0.9, 0.3, -0.3)), ("behind", vec3(0.1, 0.3, 0.95))] { let d = d.normalize(); let mut a = Animator::new(); let mut ch = Change::default(); let go = AnimInput { hold: Hold::Rifle, grounded: true, aim_pitch: d.y.asin().min(1.3), ads: 1.0, ..Default::default() }; for _ in 0..40 { a.update(&go, DT, 0, &flat) }
        let mut worst = [(-9.0f32, 0usize); 2]; let mut over = 0; let mut last = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO); for f in 0..90 { pull(&mut a, d, f, Hold::Rifle); let vel = d * 25.0 * saturate(f as f32 * DT / 0.3); ch = ch.tick(Way::Foot, vel, ActionKind::None, 0.0, DT);
            let at = ch.carried(Posture { way: Way::Foot, crouch: 0.0, vel, fwd: Vec3::NEG_Z, pitch: d.y.asin(), aim: 0.0, pistol: false, action: ActionKind::None, t: 0.0, heal: Heal::default() }); let (h, c) = (a.joints[J::Head as usize].transform_point3(Vec3::Y * 0.12), pos(&a.joints[J::Chest as usize]));
            let seg = |p: Vec3, a: Vec3, b: Vec3| { let e = b - a; (p - a - e * ((p - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0)).length() }; let out = |p: Vec3, r: f32| (p.distance(at.0) - 0.185).min(seg(p, Vec3::Y * 1.02, at.1) - 0.25).min(seg(p, Vec3::Y * 0.2, Vec3::Y * 0.92) - 0.19) + r; for (w, (p, r)) in worst.iter_mut().zip([(h, 0.12f32), (c, 0.15)]) { let o = out(p, r); over += (o > 0.10) as u32; if o > w.0 { *w = (o, f) } } last = (h, c, at.0, at.1) }
        println!("hook shape {n}: more than 10 cm outside in {over} pictures of 1/60 s, head {:.0} cm outside at {}, chest {:.0} at {}; at the end head {:.2} (shape {:.2}), chest {:.2} (shape {:.2})", worst[0].0 * 100.0, worst[0].1, worst[1].0 * 100.0, worst[1].1, last.0, last.2, last.1, last.3); if worst[0].0.max(worst[1].0) > 0.15 { bad.push(n) } }
    assert!(bad.is_empty(), "more than 15 cm outside: {bad:?}") }
