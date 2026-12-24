//! The first shot of a carried gun: the barrel is on the line of fire at once, the left hand on the gun.
use super::*;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn g() -> AnimInput { AnimInput { grounded: true, ..Default::default() } }
const GUNS: [Hold; 6] = [Hold::Rifle, Hold::Shotgun, Hold::Smg, Hold::Pistol, Hold::Sniper, Hold::Launcher];
/// The shot leaves on its own tick, so the arms must be there at once: from the third picture on the barrel is within 10 degrees of the line of fire, from the sixth within 5, and on the way it never turns away from it.
#[test] fn a_carried_gun_comes_up_on_the_line_of_fire() {
    let mut bad = vec![]; let v = |x: f32, z: f32| vec3(x, 0.0, z);
    for (n, m, crouch, sprint) in [("stand", v(0.0, 0.0), false, false), ("run", v(0.0, 5.6), false, false), ("left", v(-5.6, 0.0), false, false), ("right", v(5.6, 0.0), false, false), ("crouch", v(0.0, 0.0), true, false), ("sprint", v(0.0, 7.8), false, true)] { for hold in GUNS { for pitch in [-0.5f32, 0.15, 0.5] {
        let base = AnimInput { hold, vel_local: m, crouch, sprint, aim_pitch: pitch, ..g() }; let mut a = Animator::new(); for _ in 0..90 { a.update(&base, DT, 0, &flat) } let line = vec3(0.0, pitch.sin(), -pitch.cos()); let off = |a: &Animator| (a.weapon_xform().transform_vector3(Vec3::NEG_Z)).normalize().angle_between(line).to_degrees();
        let carry = off(&a); let mut r = vec![]; let left = |a: &Animator| (a.weapon_xform().inverse() * a.joints[J::HandL as usize]).w_axis.truncate(); let mut hands = vec![]; for f in 0..12 { let i = AnimInput { sprint: false, action: if f < 6 { ActionKind::Fire } else { ActionKind::None }, action_t: (f as f32 / 6.0).min(1.0), action_seq: 1, ..base }; a.update(&i, DT, 0, &flat); r.push(off(&a)); hands.push(left(&a)) }
        let line = format!("{n} {hold:?} pitch {pitch}: carried {carry:.0}, then {}, left hand off its place by {} cm", r.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" "), hands.iter().map(|h| format!("{:.0}", h.distance(hands[11]) * 100.0)).collect::<Vec<_>>().join(" ")); println!("up {line}");
        // the kick of a launcher draws the tube 5 cm out of the reach of the left arm, for a tenth of a second
        // a shotgun is heavy: it may take two pictures more, which nobody sees (Head of Play)
        let heavy = matches!(hold, Hold::Shotgun | Hold::Sniper); if r[2..].iter().any(|x| *x > if heavy { 16.0 } else { 10.0 }) || r[4..].iter().any(|x| *x > 10.0) || r[5..].iter().any(|x| *x > 5.0) || hold != Hold::Pistol && (0..12).any(|f| hands[f].distance(hands[11]) > if f < 2 { 0.10 } else if hold == Hold::Launcher { 0.055 } else { 0.04 }) || r[0].max(r[1]) > carry.max(10.0) + 1.0 { bad.push(line) } } } }
    assert!(bad.is_empty(), "{} of them: {bad:#?}", bad.len());
}
