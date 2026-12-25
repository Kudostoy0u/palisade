//! The slide in numbers: in and out at any moment without a pop, nothing in the ground, the gun on its line, head and chest for the hit shapes.
use super::*;
const DT: f32 = 1.0 / 60.0;
/// Aiming takes this long, `pal_sim::lib`
const AIM: f32 = 0.12;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
/// Speed after `t` seconds on the flat, as pal_move makes it
fn speed(t: f32) -> f32 { (8.8 - 5.0 * t).max(4.0) }
fn go(hold: Hold, ads: f32, v: Vec3) -> AnimInput { AnimInput { hold, ads, grounded: true, vel_local: v, ..Default::default() } }

#[test] fn a_slide_keeps_its_line_and_stays_above_the_ground() { let mut bad = vec![];
    for (name, d) in [("ahead", vec3(0.0, 0.0, 1.0)), ("left", vec3(-0.8, 0.0, 0.6)), ("right", vec3(0.8, 0.0, 0.6)), ("back", vec3(0.0, 0.0, -1.0))] { for (hold, ads) in [(Hold::Empty, 0.0), (Hold::Pickaxe, 0.0), (Hold::Rifle, 0.0), (Hold::Rifle, 1.0), (Hold::Pistol, 1.0), (Hold::Launcher, 0.0)] { for hill in [0.0f32, 0.35] {
        let ground = move |_x: f32, z: f32| z * hill; let mut a = Animator::new(); for _ in 0..70 { a.update(&AnimInput { sprint: true, ..go(hold, 0.0, vec3(0.0, 0.0, 7.8)) }, DT, 0, &ground) }
        let mut which = J::Hips; let (mut low, mut off, mut head, mut chest, mut hips) = (9.0f32, 0.0f32, [Vec3::splat(9.0), Vec3::splat(-9.0)], [Vec3::splat(9.0), Vec3::splat(-9.0)], 0.0f32);
        for f in 0..90 { let t = (f + 1) as f32 * DT; a.update(&AnimInput { crouch: true, slide: t, slope: -hill.atan(), ..go(hold, ads, d * speed(t)) }, DT, 0, &ground); if f < 24 { continue }
            for j in [J::FootL, J::FootR, J::ToeL, J::ToeR, J::ShinL, J::ShinR, J::HandL, J::HandR, J::Hips] { let p = pos(&a.joints[j as usize]); let g = p.y - ground(p.x, p.z); if g < low { low = g; which = j } } hips = hips.max(pos(&a.joints[J::Hips as usize]).y);
            if ads > 0.5 { off = off.max(a.weapon_xform().transform_vector3(Vec3::NEG_Z).angle_between(Vec3::NEG_Z)) } let h = a.joints[J::Head as usize].transform_point3(Vec3::Y * 0.12); let c = pos(&a.joints[J::Chest as usize]); head = [head[0].min(h), head[1].max(h)]; chest = [chest[0].min(c), chest[1].max(c)] }
        let m = |r: [Vec3; 2]| (r[0] + r[1]) * 0.5; println!("slide {name:<6} {hold:?} {ads:.0} hill {hill:.2}: hips {hips:.2} m, lowest joint {which:?} {:.1} cm above ground, gun {:.1} deg off, head {:.2}, chest {:.2}", low * 100.0, off.to_degrees(), m(head), m(chest));
        if low < 0.015 { bad.push(format!("{name} {hold:?} {ads} hill {hill}: a joint {:.1} cm above ground", low * 100.0)) } if off > 0.05 { bad.push(format!("{name} {hold:?}: gun {:.1} deg off", off.to_degrees())) } if hill == 0.0 && hips > 0.40 { bad.push(format!("{name} {hold:?}: hips at {hips:.2}")) } } } } assert!(bad.is_empty(), "{bad:#?}");
}
#[test] fn in_and_out_of_a_slide_at_any_moment() { let mut bad = vec![];
    // the measure: the fastest step of getting from a crouch into a sprint without any slide, whatever foot is ahead
    let mut usual = 0.0f32; for n in 0..12 { let mut a = Animator::new(); for _ in 0..60 + n * 3 { a.update(&AnimInput { crouch: true, ..go(Hold::Rifle, 0.0, vec3(0.0, 0.0, 3.0)) }, DT, 0, &flat) } let mut was = a.joints.clone(); for f in 0..40 { a.update(&AnimInput { sprint: true, ..go(Hold::Rifle, 0.0, vec3(0.0, 0.0, (3.0 + 20.0 * f as f32 * DT).min(7.8))) }, DT, 0, &flat); for (j, m) in a.joints.iter().enumerate() { if j != J::Weapon as usize { usual = usual.max(pos(m).distance(pos(&was[j]))) } } was = a.joints.clone() } } println!("slide usual: from a crouch into a sprint the biggest step is {:.1} cm", usual * 100.0);
    for hold in [Hold::Empty, Hold::Pickaxe, Hold::Rifle] { for out in [2usize, 5, 12, 30, 57] { for then in ["sprint", "crouch", "jump"] { let mut a = Animator::new(); for n in 0..70 + out { let _ = n; a.update(&AnimInput { sprint: true, ..go(hold, 0.0, vec3(0.0, 0.0, 7.8)) }, DT, 0, &flat) }
        let mut was = a.joints.clone(); let mut worst = (0.0f32, 0usize, 0usize); for f in 0..out + 40 { let on = f < out; let t = (f + 1) as f32 * DT; let k = (f.saturating_sub(out)) as f32 * DT; let v = speed(t.min(out as f32 * DT));
            let mut i = AnimInput { slide: if on { t } else { 0.0 }, ..go(hold, 0.0, vec3(0.0, 0.0, v)) }; if on || then == "crouch" { i.crouch = true; if !on { i.vel_local.z = (v - 56.0 * k).max(3.0) } } else if then == "sprint" { i.sprint = true; i.vel_local.z = (v + 20.0 * k).min(7.8) } else { i.grounded = false; i.time_in_air = k; i.vel_local.y = 8.0 - 22.0 * k }
            a.update(&i, DT, 0, &flat); for (j, m) in a.joints.iter().enumerate() { assert!(m.is_finite()); if j == J::Weapon as usize { continue } let s = pos(m).distance(pos(&was[j])); if s > worst.0 { worst = (s, j, f) } } was = a.joints.clone(); }
        println!("slide {hold:?}, over after {out} frames, then {then}: biggest step {:.1} cm, joint {} in frame {}", worst.0 * 100.0, worst.1, worst.2); if worst.0 > 0.40f32.max(usual + 0.03) { bad.push(format!("{hold:?} {out} {then} {worst:?}")) } } } }
    let mut a = Animator::new(); for t in [f32::NAN, f32::INFINITY, -3.0, 1e9] { for v in [Vec3::ZERO, Vec3::splat(f32::NAN), Vec3::splat(1e9)] { for _ in 0..20 { a.update(&AnimInput { slide: t, ..go(Hold::Rifle, 0.0, v) }, DT, 0, &flat) } assert!(a.palette.iter().all(|m| m.is_finite())) } } assert!(bad.is_empty(), "{bad:#?}");
}

/// Low passages have 1.25 m (`pal_move::CROUCH_HEIGHT`): from 0.15 s on nothing of him is higher, and by then he is down.
#[test] fn he_is_down_in_time_and_fits_under() { let mut bad = vec![]; for hold in [Hold::Empty, Hold::Pickaxe, Hold::Rifle, Hold::Pistol, Hold::Sniper] { for ads in [0.0f32, 1.0] { let mut a = Animator::new(); for _ in 0..70 { a.update(&AnimInput { sprint: true, ..go(hold, 0.0, vec3(0.0, 0.0, 7.8)) }, DT, 0, &flat) }
    let (mut top, mut at, mut foot) = (0.0f32, 0.0f32, 0.0f32); for f in 1..=58 { let t = f as f32 * DT; a.update(&AnimInput { crouch: true, slide: t, ..go(hold, ads, vec3(0.0, 0.0, speed(t))) }, DT, 0, &flat); let h = a.joints[J::Head as usize].transform_point3(Vec3::Y * 0.12).y + 0.13; if t > 0.15 { top = top.max(h) } if f == 9 { at = pos(&a.joints[J::Hips as usize]).y; foot = -pos(&a.joints[J::FootR as usize]).z } }
    println!("slide down {hold:?} {ads}: after 0.15 s hips {at:.2} m, front foot {foot:.2} m ahead; highest afterwards {top:.2} m"); if top > 1.25 || at > 0.52 || foot < 0.45 { bad.push(format!("{hold:?} {ads}: {top} {at} {foot}")) } } } assert!(bad.is_empty(), "{bad:#?}") }
/// The same rule as in `anim_tests.rs`: head and chest as drawn stay within 10 cm of the shapes that shots can hit, 15 cm for 0.1 s while he goes down or gets up.
/// A slide starts out of a sprint straight ahead; to the side and backwards it goes by turning the view, half a turn in 0.3 s.
#[test] fn sliding_he_is_hit_where_he_is_seen() { use carried::*; let mut bad = vec![]; let mut worst: Vec<(f32, String)> = vec![];
    for hold in [Hold::Empty, Hold::Pickaxe, Hold::Rifle, Hold::Shotgun, Hold::Pistol, Hold::Sniper] { for ads in [0.0f32, 1.0] { for (way, turn) in [("ahead", 0.0f32), ("left", -0.8), ("right", 0.8), ("back", 3.1)] { for on in [false, true] { for pitch in [0.0f32, -0.5, 0.5] { if pitch != 0.0 && (way != "ahead" || on) || ads > 0.0 && matches!(hold, Hold::Empty | Hold::Pickaxe) { continue }
        let mut a = Animator::new(); let mut c = Change::default(); let mut cr = 0.0f32; let (mut most, mut calm, mut over, mut long) = ((-9.0f32, 0.0f32, Vec3::ZERO, ""), (-9.0f32, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO), 0, 0);
        for f in -70..100i32 { let t = f as f32 * DT; let slides = (0..58).contains(&f); let d = { let a = turn.signum() * (10.5 * t.max(0.0)).min(turn.abs()); vec3(a.sin(), 0.0, a.cos()) }; let mut i = AnimInput { sprint: true, aim_pitch: pitch, ..go(hold, 0.0, Vec3::Z * 7.8) }; if slides { i = AnimInput { crouch: true, slide: t + DT, aim_pitch: pitch, ..go(hold, ads * (t / AIM).min(1.0), d * speed(t)) } } if f >= 58 { let k = (f - 58) as f32 * DT; let down = (ads - k / AIM).max(0.0); i = if on { AnimInput { sprint: true, ..go(hold, down, d * 4.0 + (Vec3::Z * 7.8 - d * 4.0).clamp_length_max(40.0 * k)) } } else { AnimInput { crouch: true, aim_pitch: pitch, ..go(hold, ads, d * (4.0 - 56.0 * k).max(0.0)) } } }
            a.update(&i, DT, 0, &flat); cr = (cr + if i.crouch { DT * 8.0 } else { -DT * 8.0 }).clamp(0.0, 1.0); let vel = vec3(i.vel_local.x, 0.0, -i.vel_local.z); let w = if slides { Way::Slide } else { Way::Foot }; c = c.tick(w, vel, ActionKind::None, 0.0, DT).crouched(i.crouch, DT); if f < 0 { continue }
            let (h, b) = c.carried(Posture { way: w, crouch: cr, vel, fwd: Vec3::NEG_Z, pitch, aim: i.ads, pistol: hold == Hold::Pistol, action: ActionKind::None, t: 0.0, heal: Heal::Cell }); let (dh, dc) = (a.joints[J::Head as usize].transform_point3(Vec3::Y * 0.12), pos(&a.joints[J::Chest as usize])); let (x, y) = (dh.distance(h) + 0.12 - 0.185, dc.distance(b) + 0.15 - 0.25); let o = x.max(y);
            if (24..58).contains(&f) && o > calm.0 { calm = (o, dh, dc, if x > y { h - dh } else { b - dc }) } if o > most.0 { most = (o, t, if x > y { h - dh } else { b - dc }, if x > y { "head" } else { "chest" }) } over = if o > 0.10 { over + 1 } else { 0 }; long = long.max(over) }
        let line = format!("{hold:?} {ads} {way} then {} pitch {pitch}: sliding {:.0} cm (drawn head {:.2}, chest {:.2}, shape off by {:.2}); worst {:.0} cm {} at {:.2} s, off by {:.2}, {:.0} ms over 10 cm", if on { "sprint" } else { "crouch" }, calm.0 * 100.0, calm.1, calm.2, calm.3, most.0 * 100.0, most.3, most.1, most.2, long as f32 * DT * 1000.0); if calm.0 > 0.10 || most.0 > 0.15 || long > 6 { bad.push(line.clone()) } worst.push((most.0.max(calm.0 + 0.05), line)) } } } } }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0)); for w in worst.iter() { println!("slide shape {}", w.1) } assert!(bad.is_empty(), "{} of {}: {:#?}", bad.len(), worst.len(), &bad[..bad.len().min(6)]) }

/// Sliding fast he gives with the ground: hips 1 to 3 cm, head 2 to 6 cm in half a second, and never the same twice. Heel and dragging hand are told to the dust.
#[test]
fn he_gives_with_the_ground() {
    let v = vec3(0.0, 0.0, 8.0);
    let mut a = Animator::new();
    for _ in 0..70 { a.update(&AnimInput { sprint: true, ..go(Hold::Rifle, 0.0, v) }, DT, 0, &flat) }
    let (mut hips, mut head) = (vec![], vec![]);
    for f in 1..=90 {
        a.update(&AnimInput { crouch: true, slide: f as f32 * DT, ..go(Hold::Rifle, 0.0, v) }, DT, 0, &flat);
        if f <= 30 { continue }
        hips.push(pos(&a.joints[J::Hips as usize]).y);
        head.push(a.joints[J::Head as usize].transform_point3(Vec3::Y * 0.12).y);
        let (heel, hand) = a.slide_contacts().expect("he slides");
        assert!(heel.y == 0.0 && heel.z < -0.7 && hand.is_some_and(|h| h.x < -0.2), "{heel} {hand:?}");
    }
    let span = |v: &[f32]| (v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min)) * 100.0;
    // how alike two stretches of the same length are, whatever the distance between them: 1 = a wave that repeats
    let alike = (8..30).map(|by| { let m = hips.iter().sum::<f32>() / hips.len() as f32; let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0); for k in 0..30 { let (x, y) = (hips[k] - m, hips[k + by] - m); ab += x * y; aa += x * x; bb += y * y } ab / (aa * bb).sqrt().max(1e-9) }).fold(-1.0f32, f32::max);
    println!("slide gives: hips {:.1} cm, head {:.1} cm up and down in a second; most alike {alike:.2}", span(&hips), span(&head));
    assert!((1.0..3.0).contains(&span(&hips)) && (2.0..6.0).contains(&span(&head)) && alike < 0.95);
    a.update(&go(Hold::Rifle, 0.0, v), DT, 0, &flat);
    assert!(a.slide_contacts().is_none());
}
/// Out of the slide into the sprint he throws himself ahead: after 0.15 s the chest is before the hips and stays there, and no knee goes into the ground.
#[test]
fn into_the_sprint_he_goes_ahead_and_not_on_his_knees() {
    for hold in [Hold::Empty, Hold::Pickaxe, Hold::Rifle] {
        for long in [30, 58] {
            let mut a = Animator::new();
            for _ in 0..70 { a.update(&AnimInput { sprint: true, ..go(hold, 0.0, Vec3::Z * 7.8) }, DT, 0, &flat) }
            for f in 1..=long { let t = f as f32 * DT; a.update(&AnimInput { crouch: true, slide: t, ..go(hold, 0.0, Vec3::Z * speed(t)) }, DT, 0, &flat) }
            let (mut knee, mut least) = (9.0f32, 9.0f32);
            for f in 1..=30 {
                let t = f as f32 * DT;
                a.update(&AnimInput { sprint: true, ..go(hold, 0.0, Vec3::Z * (speed(long as f32 * DT) + 20.0 * t).min(7.8)) }, DT, 0, &flat);
                knee = knee.min(pos(&a.joints[J::ShinL as usize]).y).min(pos(&a.joints[J::ShinR as usize]).y);
                if t > 0.15 { let d = pos(&a.joints[J::Neck as usize]) - pos(&a.joints[J::Hips as usize]); least = least.min((-d.z).atan2(d.y).to_degrees()) }
            }
            println!("slide {hold:?} {long} frames, up into the sprint: knees at least {:.1} cm up, trunk at least {least:.0} deg ahead", knee * 100.0);
            assert!(knee > 0.055 && least > 5.0, "{hold:?} {long}: {knee} {least}");
        }
    }
}
/// CLO-002: the smith's two loose apron tails lie behind him, they do not go into the ground.
#[test]
fn apron_tails_trail_on_the_ground() {
    let mut reg = MeshRegistry::new();
    crate::register(&mut reg);
    let body = reg.asset(reg.id("outfit/2")).lods[0].clone();
    let tail = |j: &u8| [J::Back1 as u8, J::Back2 as u8, J::Back3 as u8].contains(j);
    let mut bad = vec![];
    for (hill, frames) in [(0.0f32, 90), (0.35, 90), (0.0, 30), (0.35, 30)] {
        let ground = move |_x: f32, z: f32| z * hill;
        let mut a = Animator::new();
        a.set_outfit(2);
        for _ in 0..70 { a.update(&AnimInput { sprint: true, ..go(Hold::Rifle, 0.0, vec3(0.0, 0.0, 7.8)) }, DT, 0, &ground) }
        for f in 0..frames {
            let t = (f + 1) as f32 * DT;
            a.update(&AnimInput { crouch: true, slide: t, slope: -hill.atan(), ..go(Hold::Rifle, 0.0, vec3(0.0, 0.0, speed(t))) }, DT, 0, &ground);
            if ![6, 12, 18, 24, 36, 60, 89].contains(&f) { continue }
            let (mut low, mut high, mut far, mut n) = (9.0f32, -9.0f32, 0.0f32, 0);
            for (v, s) in body.verts.iter().zip(&body.skin) {
                let share: f32 = (0..4).filter(|k| tail(&s.joints[*k])).map(|k| s.weights[k] as f32).sum::<f32>() / s.weights.iter().map(|w| *w as f32).sum::<f32>().max(1e-6);
                if share < 0.15 { continue }
                n += 1;
                let total = s.weights.iter().map(|w| *w as f32).sum::<f32>().max(1e-6);
                let p = (0..4).map(|k| a.palette[s.joints[k] as usize].transform_point3(Vec3::from(v.pos)) * (s.weights[k] as f32 / total)).sum::<Vec3>();
                let h = p.y - ground(p.x, p.z);
                (low, high, far) = (low.min(h), high.max(h), far.max(p.z));
            }
            println!("tails hill {hill:.2} at {t:.2} s: lowest {:.1} cm, highest {:.1} cm over the ground, reach {far:.2} m behind, {n} points", low * 100.0, high * 100.0);
            assert!(n > 100, "no tails found");
            if t > 0.25 && low < -0.04 { bad.push(format!("hill {hill} at {t:.2} s: {:.1} cm in the ground", low * 100.0)) }
        }
        // getting up, the tails swing back: no snap from one frame to the next
        let turn = |a: &Animator| a.joints[J::Back3 as usize].to_scale_rotation_translation().1;
        let (mut was, mut most) = (turn(&a), 0.0f32);
        for _ in 0..60 {
            a.update(&AnimInput { crouch: true, slope: -hill.atan(), ..go(Hold::Rifle, 0.0, Vec3::ZERO) }, DT, 0, &ground);
            let now = turn(&a);
            most = most.max(was.angle_between(now));
            was = now;
        }
        println!("tails hill {hill:.2}, getting up after {frames} frames: at most {:.0} degrees in a frame", most.to_degrees());
        if most > 0.20 { bad.push(format!("hill {hill}: the tails jump by {:.0} degrees", most.to_degrees())) }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
