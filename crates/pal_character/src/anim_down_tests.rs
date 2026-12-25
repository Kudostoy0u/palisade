//! The figure on the ground against the shapes `pal_sim` hits, hands that do not slide, and two who find each other.
use super::*;
use pal_core::DownPose::*;

const DT: f32 = 1.0 / 60.0;

fn on_ground(pose: DownPose, v: Vec2) -> AnimInput {
    AnimInput { grounded: true, hold: Hold::Rifle, down: Some(pose), vel_local: vec3(v.x, 0.0, v.y), ..Default::default() }
}

fn joint(a: &Animator, j: J) -> Vec3 {
    a.joints[j as usize].w_axis.truncate()
}

/// Distance from a segment.
fn off(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    p.distance(a + ab * saturate((p - a).dot(ab) / ab.length_squared()))
}

/// How far a point is outside `lying_shapes` on flat ground (m).
fn outside(p: Vec3) -> f32 {
    let (head, chest) = (vec3(0.0, 0.45, -0.55), vec3(0.0, 0.35, -0.25));
    let (hips, feet) = (vec3(0.0, 0.28, 0.35), vec3(0.0, 0.12, 1.05));
    (p.distance(head) - 0.185).min(off(p, hips, chest) - 0.22).min(off(p, feet, hips) - 0.14)
}

/// The furthest that any joint but the knees, a knee, and any vertex of head, body and legs down to the ankle, is outside.
fn excess(a: &Animator, body: &MeshData) -> (f32, f32, [f32; 2]) {
    let arm = |j: usize| (J::ClavL as usize..J::ThighL as usize).contains(&j);
    let bones = [J::Hips, J::Spine, J::Chest, J::Neck, J::Head, J::ThighL, J::FootL, J::ThighR, J::FootR];
    let knee = outside(joint(a, J::ShinL)).max(outside(joint(a, J::ShinR)));
    let joints = bones.map(|j| outside(joint(a, j))).into_iter().fold(f32::MIN, f32::max);
    let mut skin = [f32::MIN; 2]; // head, rest
    for (v, s) in body.verts.iter().zip(&body.skin) {
        let first = (0..4).max_by_key(|&k| s.weights[k]).map_or(0, |k| s.joints[k] as usize);
        // toes lie behind the ankles, where the shapes end
        let toes = [J::FootL, J::ToeL, J::FootR, J::ToeR].iter().any(|&j| j as usize == first);
        if arm(first) || toes || first >= J::Back1 as usize {
            continue;
        }
        let p: Vec3 = (0..4).map(|k| a.palette[s.joints[k] as usize].transform_point3(v.pos.into()) * (s.weights[k] as f32 / 255.0)).sum();
        let part = &mut skin[(first != J::Head as usize) as usize];
        *part = part.max(outside(p));
    }
    (joints, knee, skin)
}

#[test]
fn he_lies_inside_the_shapes_that_are_hit() {
    let mut reg = MeshRegistry::new();
    crate::register(&mut reg);
    let mut bad = false;
    let body = reg.asset(reg.id("outfit/0")).lods[0].clone();
    for (name, pose, v) in [("lying", Lying, Vec2::ZERO), ("ahead", Crawling, vec2(0.0, 1.2)), ("aside", Crawling, vec2(1.2, 0.0)), ("back", Crawling, vec2(0.0, -1.2)), ("helped", Revived { t: 0.7 }, Vec2::ZERO)] {
        let mut a = Animator::new();
        a.set_mate(Some((vec3(0.75, 0.0, -0.25), 0.9)));
        let (mut joints, mut knee, mut skin, mut skull, mut low) = (f32::MIN, f32::MIN, [f32::MIN; 2], 0.0f32, f32::MAX);
        let mut most = (f32::MIN, 0);
        for n in 0..360 {
            a.update(&on_ground(pose, v), DT, 0, &|_, _| 0.0);
            if n < 60 {
                continue;
            }
            for b in [J::Hips, J::Spine, J::Chest, J::Neck, J::Head, J::ThighL, J::ShinL, J::FootL, J::ThighR, J::ShinR, J::FootR] {
                let o = outside(joint(&a, b));
                if o > most.0 {
                    most = (o, b as usize);
                }
            }
            let (j, k, s) = if n % 3 == 0 { excess(&a, &body) } else { (joints, knee, skin) };
            (joints, knee, skin) = (joints.max(j), knee.max(k), [skin[0].max(s[0]), skin[1].max(s[1])]);
            let top = a.joints[J::Head as usize].transform_point3(vec3(0.0, 0.10, 0.0));
            skull = skull.max(top.distance(vec3(0.0, 0.45, -0.55)));
            low = low.min(joint(&a, J::ShinL).y).min(joint(&a, J::ShinR).y).min(joint(&a, J::Hips).y);
        }
        let worst = [J::ThighL, J::ShinL, J::FootL, J::ThighR, J::ShinR, J::FootR, J::Hips, J::Spine, J::Chest, J::Neck].map(|j| (j as usize, (outside(joint(&a, j)) * 100.0).round()));
        println!("{name}: {worst:?} cm\n{name}: joints {joints:.3}, knees {knee:.3} outside, skin of the head with hat and hair {:.3}, of the rest {:.3}, middle of the skull {skull:.3} from the shape's, lowest knee or hip {low:.3}", skin[0], skin[1]);
        // limit: 9.4 cm measured, PLAY.md allows 10, QA yes (only the knee, only crawling ahead; everything else 5 cm)
        let knees = if name == "ahead" { 0.10 } else { 0.05 };
        println!("{name}: largest {:.1} cm, joint {} (21 and 25 are the knees)", most.0 * 100.0, most.1);
        bad |= !(joints < 0.05 && knee < knees && skull < 0.12 && low > 0.05);
    }
    assert!(!bad);
}

#[test]
fn a_hand_on_the_ground_does_not_slide() {
    for v in [Vec2::ZERO, vec2(0.0, 1.2), vec2(0.8, 0.8)] {
        let mut a = Animator::new();
        let (mut was, mut slip, mut steps, mut still) = ([Vec3::ZERO; 2], 0.0f32, 0, [0; 2]);
        for n in 0..480 {
            a.update(&on_ground(if v == Vec2::ZERO { Lying } else { Crawling }, v), DT, 0, &|_, _| 0.0);
            let go = vec3(v.x, 0.0, -v.y) * DT * n as f32;
            for (s, j) in [J::HandL, J::HandR].into_iter().enumerate() {
                let p = joint(&a, j) + go;
                if p.y < 0.062 {
                    still[s] += 1;
                    if n > 60 && still[s] > 6 {
                        slip = slip.max((p - was[s]).length() / DT);
                    }
                } else {
                    steps += (still[s] > 0) as u32;
                    still[s] = 0;
                }
                was[s] = p;
            }
        }
        println!("{v}: hands on the ground move at {slip:.3} m/s at most, {steps} steps in 8 s");
        assert!(slip < 0.10 && (v == Vec2::ZERO || steps > 12), "{v}");
    }
}

#[test]
fn the_helper_has_his_arm_from_every_side() {
    let mut bad = false;
    for from in 0..8 {
        let a = from as f32 * TAU / 8.0 + 0.2;
        let (at, yaw) = (vec3(a.sin() * 0.75, 0.0, -0.25 - a.cos() * 0.75), 0.7 * from as f32);
        let turn = Quat::from_rotation_y(yaw);
        let (mut down, mut helper) = (Animator::new(), Animator::new());
        let (mut far, mut when, mut quick, mut was) = ([0.0f32; 2], [0.0f32; 2], 0.0f32, [Vec3::ZERO; 2]);
        for n in 0..360 {
            let t = n as f32 / 360.0;
            down.set_mate(Some((at, yaw)));
            helper.set_mate(Some((turn.conjugate() * -at, -yaw)));
            down.update(&on_ground(Revived { t }, Vec2::ZERO), DT, 0, &|_, _| 0.0);
            helper.update(&on_ground(Reviving { t }, Vec2::ZERO), DT, 0, &|_, _| 0.0);
            let limbs = [[J::UpArmL, J::ForeArmL], [J::UpArmR, J::ForeArmR]].map(|l| l.map(|j| joint(&down, j)));
            let hand = [J::FingersL, J::FingersR].map(|j| at + turn * joint(&helper, j));
            let gap = limbs.map(|[up, fore]| hand.map(|h| off(h, up, fore)));
            let near = if gap[0][0] + gap[0][1] < gap[1][0] + gap[1][1] { gap[0] } else { gap[1] };
            let heads = [joint(&down, J::Head), at + turn * joint(&helper, J::Head)];
            // from t = 0.92 on he lets go
            if n > 30 && t < 0.90 {
                for k in 0..2 { if near[k] > far[k] { (far[k], when[k]) = (near[k], t) } }
                quick = quick.max((0..2).map(|k| heads[k].distance(was[k]) / DT).fold(0.0, f32::max));
                assert!(heads[0].distance(heads[1]) > 0.28, "side {from}, {t:.2}: heads {:.2} m apart", heads[0].distance(heads[1]));
            }
            was = heads;
        }
        println!("side {from}: left hand {:.3} m from his arm, right {:.3}, at {when:.2?} of the help, heads move at {quick:.2} m/s at most", far[0], far[1]);
        bad |= !(far[0].min(far[1]) < 0.16 && far[0].max(far[1]) < 0.235 && quick < 1.5);
    }
    assert!(!bad);
}

#[test]
fn rubbish_does_no_harm() {
    let mut a = Animator::new();
    for n in 0..200 {
        a.set_mate(Some((Vec3::splat(if n % 3 == 0 { f32::NAN } else { 0.0 }), f32::INFINITY)));
        let pose = [Lying, Revived { t: f32::NAN }, Reviving { t: 7.0 }, Crawling, Reviving { t: -1.0 }][n / 7 % 5];
        a.update(&on_ground(pose, vec2(f32::NAN, 400.0)), DT, 0, &|_, _| f32::NAN);
        assert!(a.joints.iter().all(|m| m.is_finite()), "frame {n}");
    }
}

/// Knocked down out of a run or standing: no stop on the way, one hand catches him, the gun stays in the other one until then.
#[test]
fn he_falls_without_a_stop() {
    for speed in [0.0f32, 5.6] {
        let mut a = Animator::new();
        for _ in 0..60 {
            a.update(&AnimInput { grounded: true, hold: Hold::Rifle, vel_local: vec3(0.0, 0.0, speed), ..Default::default() }, DT, 0, &|_, _| 0.0);
        }
        let mut hips = joint(&a, J::Hips).y;
        let (mut slow, mut flat, mut caught, mut gun) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for n in 1..=60 {
            a.update(&on_ground(Lying, Vec2::ZERO), DT, 0, &|_, _| 0.0);
            let t = n as f32 * DT;
            let y = joint(&a, J::Hips).y;
            if hips > 0.32 && t > 0.05 {
                slow = slow.max(1.2 - (hips - y) / DT);
            }
            hips = y;
            if y > 0.185 { flat = t }
            if joint(&a, J::HandL).y > 0.10 { caught = t }
            if joint(&a, J::Weapon).distance(joint(&a, J::HandR)) < 0.15 { gun = t }
        }
        println!("falling at {speed} m/s: hips sink at {:.2} m/s at least, down after {flat:.2} s, left hand after {caught:.2} s, gun in the hand for {gun:.2} s", 1.2 - slow);
        assert!(slow < 1.0 && (0.35..0.62).contains(&flat) && caught < 0.40, "{speed}");
    }
}

/// While both rise their chests keep apart, as they are drawn.
#[test]
fn two_who_rise_have_room() {
    let (mut worst, mut soon) = (f32::MAX, false);
    for from in 0..8 {
        let a = from as f32 * TAU / 8.0 + 0.2;
        let (at, yaw) = (vec3(a.sin() * 0.75, 0.0, -0.25 - a.cos() * 0.75), 0.7 * from as f32);
        let turn = Quat::from_rotation_y(yaw);
        let (mut down, mut helper) = (Animator::new(), Animator::new());
        let (mut chests, mut when, mut after_it, mut behind, mut barrel, mut when_gun) = (f32::MAX, 0.0, f32::MAX, 0.0f32, [f32::MAX; 2], 0.0);
        for n in 0..=400 {
            let t = n as f32 / 360.0;
            down.set_mate(Some((at, yaw)));
            helper.set_mate(Some((turn.conjugate() * -at, -yaw)));
            // the rule makes both stand up then
            let after = AnimInput { grounded: true, hold: Hold::Rifle, ..Default::default() };
            down.update(&if t < 1.0 { on_ground(Revived { t }, Vec2::ZERO) } else { after.clone() }, DT, 0, &|_, _| 0.0);
            helper.update(&if t < 1.0 { on_ground(Reviving { t }, Vec2::ZERO) } else { after }, DT, 0, &|_, _| 0.0);
            let d = joint(&down, J::Chest).distance(at + turn * joint(&helper, J::Chest));
            // a wall right behind the helper: no joint may come nearer to the edge of his cylinder (0.38 m) than his flesh is thick
            for j in [J::Hips, J::Spine, J::Chest, J::Head] {
                behind = behind.max(-joint(&helper, j).dot((turn.conjugate() * -at).normalize()));
            }
            // barrels: from the grip half a metre ahead, against the other one's trunk
            for (a, b, to) in [(&down, &helper, Mat4::from_rotation_translation(turn, at).inverse()), (&helper, &down, Mat4::from_rotation_translation(turn, at))] {
                let gun = to * a.weapon_xform();
                for k in 0..6 {
                    let p = gun.transform_point3(vec3(0.0, 0.0, -0.1 * k as f32));
                    let near = off(p, joint(b, J::Hips), joint(b, J::Neck));
                    if t > 1.0 { barrel[1] = barrel[1].min(near) } else if t > 0.75 && near < barrel[0] { barrel[0] = near; when_gun = t }
                }
            }
            if t > 1.0 {
                after_it = after_it.min(d);
            } else if t > 0.90 && d < chests {
                (chests, when) = (d, t);
            }
        }
        println!("side {from}: chests {chests:.2} m apart at the least, at {when:.2} of the help; {after_it:.2} m once both are up, their places {:.2} m; back at most {behind:.2} m behind his place; barrels {barrel:.2?} m from the other's spine until then ({when_gun:.2}) and after", at.length());
        // beside the legs the rule puts them only half a metre apart: there the guns come closer
        soon |= barrel[0] < if at.length() > 0.60 { 0.20 } else { 0.12 };
        assert!(behind < 0.26, "side {from}");
        // up again they stand where the rule has put them
        assert!(after_it > at.length() - 0.12, "side {from}");
        worst = worst.min(chests);
    }
    assert!(worst > 0.60 && !soon, "{worst}");
}

/// Crawling, a foot comes along with the hand of its side, stays on the ground and pushes; the knee goes out for it.
#[test]
fn his_legs_push_by_turns() {
    let v = vec2(0.0, 1.2);
    let mut a = Animator::new();
    let (mut was, mut span, mut slip) = ([Vec3::ZERO; 2], [(f32::MAX, f32::MIN); 2], 0.0f32);
    let (mut out, mut under, mut both, mut drawn) = (f32::MIN, f32::MAX, 0, [0; 2]);
    for n in 0..480 {
        a.update(&on_ground(Crawling, v), DT, 0, &|_, _| 0.0);
        let feet = [J::FootL, J::FootR].map(|j| joint(&a, j));
        if n > 60 {
            let up = feet.map(|p| 1.067 - p.z);
            for s in 0..2 {
                span[s] = (span[s].0.min(up[s]), span[s].1.max(up[s]));
                drawn[s] += (up[s] > 0.075) as u32;
                // on its way back and still well drawn up: it is standing
                let go = (feet[s] - was[s]).z / DT;
                if up[s] > 0.065 && up[s] < 0.10 && go > 0.0 {
                    slip = slip.max((go - v.y).abs());
                }
                let knee = joint(&a, [J::ShinL, J::ShinR][s]);
                (out, under) = (out.max(outside(knee)), under.min(knee.y));
            }
            both += (up[0] > 0.075 && up[1] > 0.075) as u32;
        }
        was = feet;
    }
    println!("feet drawn up {span:.3?} m, for {drawn:?} of 420 pictures, both at once {both}; a pushing foot slides at {slip:.2} m/s at most; knee {out:.3} m outside the legs that are hit, {under:.3} m above the ground at the least");
    assert!(span.iter().all(|s| s.1 - s.0 > 0.05) && both == 0 && under > 0.045 && out < 0.10, "the legs of the crawl");
}

/// The one on the ground looks round while he is helped: no hand jumps, neither his own nor the helper's.
#[test]
fn he_may_turn_under_the_helping_hands() {
    for spin in [1.5f32, -1.5, 4.0] {
        let (mut down, mut helper) = (Animator::new(), Animator::new());
        let (mut was, mut quick) = ([Vec3::ZERO; 4], [0.0f32; 2]);
        for n in 0..300 {
            // the helper kneels 0.8 m from him and faces him; `yaw` is where the other one looks
            let yaw = 0.6 + spin * (n as f32 * DT - 1.0).max(0.0);
            let turn = Quat::from_rotation_y(yaw);
            let place = vec3(0.0, 0.0, -0.8);
            down.set_mate(Some((turn.conjugate() * -place, -yaw)));
            helper.set_mate(Some((place, yaw)));
            down.update(&on_ground(Revived { t: 0.4 }, Vec2::ZERO), DT, 0, &|_, _| 0.0);
            helper.update(&on_ground(Reviving { t: 0.4 }, Vec2::ZERO), DT, 0, &|_, _| 0.0);
            // seen from the chest: turning with it is no jump
            let from = |a: &Animator, j: J| a.joints[J::Chest as usize].inverse().transform_point3(joint(a, j));
            let now = [from(&down, J::HandL), from(&down, J::HandR), from(&helper, J::HandL), from(&helper, J::HandR)];
            if n > 45 {
                for (k, (a, b)) in now.iter().zip(&was).enumerate() {
                    quick[k / 2] = quick[k / 2].max(a.distance(*b) / DT);
                }
            }
            was = now;
        }
        println!("turning at {spin} rad/s: his hands move at {:.1} m/s at most, the helper's at {:.1} m/s", quick[0], quick[1]);
        assert!(quick[0] < 6.0 && quick[1] < 6.0, "{spin}");
    }
}
