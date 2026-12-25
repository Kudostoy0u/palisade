//! Fishing in numbers: hands on the rod in every stage, feet still, head where it is hit, nothing pops however short a stage is cut.
use super::*;
use pal_core::sandbox::{BodyPose, FishStage::{self, *}};
const DT: f32 = 1.0 / 60.0;
const STAGES: [(FishStage, f32); 7] = [(Charge, 0.95), (Fly, 0.9), (Wait, 1.6), (Bite, 0.7), (Reel, 2.6), (Land, 0.55), (Show, 1.1)];
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
fn rot(m: &Mat4) -> Quat { Quat::from_mat4(m).normalize() }
fn base() -> AnimInput { AnimInput { hold: Hold::Pickaxe, grounded: true, ..Default::default() } }
fn fish(stage: FishStage, t: f32) -> Option<BodyPose> { let k = match stage { Charge => saturate(t / 0.9), Reel => 0.5 + 0.5 * (t * 2.0).sin(), _ => 0.0 }; Some(BodyPose::Fish { stage, t, k, lure: vec3(1.5, -1.0, -9.0) }) }
fn head(a: &Animator) -> Vec3 { let m = &a.joints[J::Head as usize]; pos(m) + m.transform_vector3(Vec3::Y * 0.10) }
/// Left palm to the line of the rod between butt and front grip.
fn off(a: &Animator) -> f32 { let (p, q) = (a.held_point(Vec3::Z * 0.27), a.held_point(Vec3::NEG_Z * 0.34)); let c = a.left_palm(); let e = q - p; c.distance(p + e * ((c - p).dot(e) / e.length_squared()).clamp(0.0, 1.0)) }

#[test] fn hands_feet_and_head_in_every_stage() {
    let mut a = Animator::new(); for _ in 0..90 { a.update(&base(), DT, 0, &flat) } let stood = head(&a); let feet = [J::FootL, J::FootR].map(|j| pos(&a.joints[j as usize]));
    let mut bad = vec![]; for (stage, len) in STAGES { let mut to = Vec3::ZERO; let (mut far, mut slid, mut gone, mut clear, mut wrist) = (0.0f32, 0.0f32, 0.0f32, 9.0f32, 0.0f32); let mut tip = [Vec3::splat(9.0), Vec3::splat(-9.0)]; let n = (len / DT) as usize;
        for f in 0..n { a.set_body_pose(fish(stage, f as f32 * DT)); a.update(&base(), DT, 0, &flat); let h = head(&a); if h.distance(stood) > far { far = h.distance(stood); to = h - stood } for (j, p) in [J::FootL, J::FootR].into_iter().zip(feet) { slid = slid.max(pos(&a.joints[j as usize]).distance(p)) }
            if f * 3 > n * 2 { if stage != Show { gone = gone.max(off(&a)) } for (h, fo) in [(J::HandL, J::ForeArmL), (J::HandR, J::ForeArmR)] { let q = rot(&a.joints[fo as usize]).conjugate() * rot(&a.joints[h as usize]); wrist = wrist.max(2.0 * q.w.abs().min(1.0).acos()) } }
            for k in 0..=20 { clear = clear.min(a.held_point(vec3(0.0, 0.0, 0.30 - 1.88 * k as f32 / 20.0)).distance(h)) } let t = a.held_point(vec3(0.0, 0.119, -1.585)); tip = [tip[0].min(t), tip[1].max(t)]; }
        println!("fish {stage:?}: head off by {:.1} cm ({to:.2}), feet {:.1} cm, left palm to rod {:.1} cm, rod to middle of head {:.1} cm, wrist {:.2} rad, tip {:.2} .. {:.2}", far * 100.0, slid * 100.0, gone * 100.0, clear * 100.0, wrist, tip[0], tip[1]);
        for (ok, what) in [(far < 0.10, "head is not where it is hit"), (slid < 0.02, "a foot slides"), (gone < 0.045, "the left hand misses the rod"), (clear > 0.13, "the rod goes through the head")] { if !ok { bad.push((stage, what)) } } }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Crouched he bends over the rod, and his head is where the simulation has the head of a man who crouches.
#[test] fn crouched_he_bends_and_his_head_is_where_it_is_hit() {
    let low = AnimInput { crouch: true, ..base() }; let mut a = Animator::new(); for _ in 0..90 { a.update(&low, DT, 0, &flat) } let hit = pal_core::carried::carried(pal_core::carried::Posture { way: pal_core::carried::Way::Foot, crouch: 1.0, vel: Vec3::ZERO, fwd: Vec3::NEG_Z, pitch: 0.0, aim: 0.0, pistol: false, action: ActionKind::None, t: 0.0, heal: pal_core::carried::Heal::Cell }).0;
    let mut bad = vec![]; for (stage, len) in STAGES { let n = (len / DT) as usize; let (mut far, mut to, mut clear) = (0.0f32, Vec3::ZERO, 9.0f32); let mut back = [9.0f32, 0.0];
        for f in 0..n { a.set_body_pose(fish(stage, f as f32 * DT)); a.update(&low, DT, 0, &flat); let h = head(&a); if f * 3 < n { continue } if h.distance(hit) > far { far = h.distance(hit); to = h - hit } let d = pos(&a.joints[J::Head as usize]) - pos(&a.joints[J::Hips as usize]); let b = (-d.z).atan2(d.y).to_degrees(); back = [back[0].min(b), back[1].max(b)]; for k in 0..=20 { clear = clear.min(a.held_point(vec3(0.0, 0.0, 0.30 - 1.88 * k as f32 / 20.0)).distance(h)) } }
        println!("fish low {stage:?}: head off by {:.1} cm ({to:.2}), hips to head leans {:.0} to {:.0} deg, rod to middle of head {:.1} cm", far * 100.0, back[0], back[1], clear * 100.0); if far > 0.10 || clear < 0.13 { bad.push((stage, far, clear)) } }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Any stage after any other, cut short anywhere, on foot and in the air, rod in and out of the hands, and bad numbers from outside. The limits of the big fuzz test.
#[test] fn cut_short_anywhere_nothing_pops() {
    let mut worst = (0.0f32, 0usize, 0u64, 0usize, Wait, 0.0f32); let mut hips = 0.0f32;
    for seed in 0..24u64 { let mut r = Rng::new(seed * 77 + 5); let mut a = Animator::new(); let mut i = base(); let (mut st, mut t, mut left, mut on) = (Charge, 0.0f32, 0i32, false); let mut was: Option<(Vec<Quat>, Vec3)> = None;
        for n in 0..2400 { left -= 1; if left < 0 { left = r.range(2.0, 70.0) as i32; on = r.f() < 0.8; st = STAGES[(r.f() * 6.99) as usize].0; t = 0.0; let go = r.f() < 0.4; i.vel_local = if go { vec3(r.range(-1.5, 1.5), 0.0, r.range(-1.0, 3.0)) } else { Vec3::ZERO }; i.hold = if on || r.f() < 0.5 { Hold::Pickaxe } else { Hold::Rifle }; i.crouch = r.f() < 0.1; i.grounded = r.f() < 0.93; } t += DT; i.time_in_air = if i.grounded { 0.0 } else { i.time_in_air + DT };
            a.set_body_pose(if on { fish(st, t) } else { None }); a.update(&i, DT, 0, &flat); assert!(a.palette.iter().all(|m| m.is_finite()));
            let q: Vec<Quat> = (0..JN).map(|j| if j == 0 { Quat::IDENTITY } else { rot(&a.joints[JOINTS[j].1 as usize]).conjugate() * rot(&a.joints[j]) }).collect(); let h = pos(&a.joints[1]);
            if let Some((p, o)) = &was { for j in 1..J::Weapon as usize { let d = 2.0 * (p[j].conjugate() * q[j]).w.abs().min(1.0).acos(); if d > worst.0 { worst = (d, j, seed, n, st, t) } } hips = hips.max(o.distance(h)) } was = Some((q, h)); } }
    println!("fish fuzz: biggest joint step {:.2} rad ({}), hips {hips:.3} m, {worst:?}", worst.0, JOINTS[worst.1].0); assert!(worst.0 < 0.8, "{worst:?}"); assert!(hips < 0.16, "{hips}");
    let mut a = Animator::new(); for v in [f32::NAN, f32::INFINITY, 1e9, -3.0] { for (stage, _) in STAGES { a.set_body_pose(Some(BodyPose::Fish { stage, t: v, k: v, lure: Vec3::splat(v) })); for _ in 0..10 { a.update(&base(), DT, 0, &flat); assert!(a.palette.iter().all(|m| m.is_finite())) } } }
}
