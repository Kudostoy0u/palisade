//! A free arm and a pack on the back.
use super::anim_pack::BackRoom;
use super::*;


const DT: f32 = 1.0 / 60.0;
/// The largest a back piece may be: the rule of pal_gear's back pieces, moved to where they sit.
const ROOM: BackRoom = BackRoom { min: vec3(-0.36, -0.32, 0.14), max: vec3(0.32, 0.45, 0.32) };
/// Half a forearm with its sleeve.
const THICK: f32 = 0.04;

/// Distance from the box, 0 inside.
fn apart(q: Vec3) -> f32 {
    (q - q.clamp(ROOM.min, ROOM.max)).length()
}

/// Nearest that elbow, forearm and hand come to the box in two strides, and how far they move in a frame at most.
fn stride(i: &AnimInput, room: Option<BackRoom>, arms: &[[J; 3]]) -> (f32, f32) {
    let mut a = Animator::new();
    a.set_back(room);
    for _ in 0..90 {
        a.update(i, DT, 0, &|_, _| 0.0)
    }
    let (mut near, mut step, mut last) = (9.0f32, 0.0f32, None);
    for _ in 0..80 {
        a.update(i, DT, 0, &|_, _| 0.0);
        let inv = a.joints[J::Chest as usize].inverse();
        let at = |j: J| inv.transform_point3(a.joints[j as usize].w_axis.truncate());
        for [elbow, hand, fingers] in arms {
            let (e, h, f) = (at(*elbow), at(*hand), at(*fingers));
            for n in 0..=6 {
                near = near.min(apart(e.lerp(h, n as f32 / 6.0)));
            }
            near = near.min(apart(f));
            if *hand == J::HandL {
                step = step.max(last.map_or(0.0, |l: Vec3| l.distance(h)));
                last = Some(h);
            }
        }
    }
    (near, step)
}

#[test]
fn a_free_arm_swings_past_the_pack() {
    let left = [J::ForeArmL, J::HandL, J::FingersL];
    let right = [J::ForeArmR, J::HandR, J::FingersR];
    let mut bad = vec![];
    let ways = [
        ("sprint", vec3(0.0, 0.0, 7.8), true, false),
        ("run", vec3(0.0, 0.0, 5.6), false, false),
        ("run left", vec3(-5.6, 0.0, 0.0), false, false),
        ("run right", vec3(5.6, 0.0, 0.0), false, false),
        ("run back", vec3(0.0, 0.0, -5.0), false, false),
        ("walk", vec3(0.0, 0.0, 1.5), false, false),
        ("sneak", vec3(0.0, 0.0, 3.0), false, true),
        ("stand", Vec3::ZERO, false, false),
    ];
    for (name, vel_local, sprint, crouch) in ways {
        for hold in [Hold::Empty, Hold::Pickaxe] {
            let i = AnimInput { hold, vel_local, sprint, crouch, grounded: true, ..Default::default() };
            let arms: &[[J; 3]] = if hold == Hold::Empty { &[left, right] } else { &[left] };
            let (bare, was) = stride(&i, None, arms);
            let (near, step) = stride(&i, Some(ROOM), arms);
            println!("pack {name:9} {hold:?}: {:.1} cm from the box (without the rule {:.1}), hand at most {:.1} cm a frame ({:.1})", near * 100.0, bare * 100.0, step * 100.0, was * 100.0);
            if near < THICK {
                bad.push(format!("{name} {hold:?}: {:.1} cm", near * 100.0))
            }
            if step > was.max(0.05) * 1.35 {
                bad.push(format!("{name} {hold:?}: the hand jumps {:.1} cm", step * 100.0))
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
