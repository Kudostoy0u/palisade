//! The flinch in numbers: seen by the one who fired, small, gone after 0.2 s, no tremble in a burst, aim and head untouched, nothing while he swings or builds.
use super::*;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn g(hold: Hold) -> AnimInput { AnimInput { grounded: true, hold, ..Default::default() } }
fn rot(m: &Mat4) -> Quat { Quat::from_mat4(m).normalize() }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
fn angle(q: Quat) -> f32 { 2.0 * q.w.abs().min(1.0).acos() }
/// The same man hit and not hit, `n` pictures long; hits at the pictures `when` says, along `d` (z forward).
fn both(i: &AnimInput, d: Vec3, k: f32, n: usize, when: impl Fn(usize) -> bool) -> Vec<(Animator, Animator)> {
    let mut a = Animator::new(); for _ in 0..90 { a.update(i, DT, 0, &flat) } let mut b = a.clone();
    (0..n).map(|f| { if when(f) { a.flinch(d, k) } a.update(i, DT, 0, &flat); b.update(i, DT, 0, &flat); (a.clone(), b.clone()) }).collect()
}
fn turned(p: &(Animator, Animator), j: J) -> f32 { angle(rot(&p.0.joints[j as usize]).conjugate() * rot(&p.1.joints[j as usize])) }
fn moved(p: &(Animator, Animator), j: J) -> Vec3 { pos(&p.0.joints[j as usize]) - pos(&p.1.joints[j as usize]) }
fn gun(p: &(Animator, Animator)) -> f32 { angle(rot(&p.0.weapon_xform()).conjugate() * rot(&p.1.weapon_xform())) }
fn ways() -> [(&'static str, AnimInput); 5] {
    [("empty", g(Hold::Empty)), ("carried", g(Hold::Rifle)), ("aimed", AnimInput { ads: 1.0, ..g(Hold::Rifle) }), ("crouched", AnimInput { crouch: true, ..g(Hold::Rifle) }), ("run", AnimInput { vel_local: vec3(0.0, 0.0, 5.6), ..g(Hold::Rifle) })]
}
const FROM: [(&str, Vec3); 4] = [("front", vec3(0.0, 0.0, -1.0)), ("behind", vec3(0.0, 0.0, 1.0)), ("left", vec3(1.0, 0.0, 0.0)), ("right", vec3(-1.0, 0.0, 0.0))];
const MOST: f32 = 8.0; // degrees, Head of play

#[test] fn one_hit_is_seen_and_gone() { let mut bad = vec![];
    for (n, i) in ways() { for (dn, d) in FROM {
        let c = both(&i, d, 1.0, 30, |f| f == 0); let top = |v: &dyn Fn(&(Animator, Animator)) -> f32| c.iter().map(v).enumerate().fold((0, 0.0f32), |p, x| if x.1 > p.1 { x } else { p });
        let (at, chest) = top(&|p| turned(p, J::Chest)); let head = top(&|p| turned(p, J::Head)).1; let off = top(&|p| moved(p, J::Head).length()).1; let hips = top(&|p| moved(p, J::Hips).length()).1; let sh = top(&|p| moved(p, J::UpArmL).length().max(moved(p, J::UpArmR).length())).1;
        let late = c[12..].iter().map(|p| turned(p, J::Chest)).fold(0.0f32, f32::max).to_degrees(); let feet = top(&|p| moved(p, J::FootL).length().max(moved(p, J::FootR).length())).1; let g = top(&gun).1.to_degrees(); let ms = (at + 1) as f32 * DT * 1e3;
        println!("flinch {n:<9}{dn:<7}: chest {:.1} deg at {ms:.0} ms, {late:.1} after 200 ms; head {:.1} deg {:.1} cm; hips {:.1} cm, shoulder {:.1} cm; feet {:.1} cm; gun {g:.2} deg", chest.to_degrees(), head.to_degrees(), off * 100.0, hips * 100.0, sh * 100.0, feet * 100.0);
        let (chest, head) = (chest.to_degrees(), head.to_degrees()); if chest > MOST || head > MOST { bad.push(format!("{n} {dn}: too far, chest {chest:.1} head {head:.1}")) } if late > 1.2 { bad.push(format!("{n} {dn}: {late:.1} deg left after 200 ms")) } if ms > 90.0 { bad.push(format!("{n} {dn}: late, {ms:.0} ms")) }
        if hips.max(sh) < 0.035 * if i.vel_local.z > 0.0 || i.crouch { 0.7 } else { 1.0 } { bad.push(format!("{n} {dn}: nobody will see it, {:.1} cm", hips.max(sh) * 100.0)) } if off > 0.03 { bad.push(format!("{n} {dn}: head {:.1} cm away", off * 100.0)) } if feet > 0.02 { bad.push(format!("{n} {dn}: feet {:.1} cm", feet * 100.0)) } if i.ads > 0.0 && g > 0.2 { bad.push(format!("{n} {dn}: aim turned {g:.2}")) }
    } }
    assert!(bad.is_empty(), "{bad:#?}");
}
#[test] fn a_burst_holds_him_and_does_not_shake_him() { let mut bad = vec![];
    for (n, i) in ways() { for (dn, d) in FROM { for every in [5, 6, 8] {
        let c = both(&i, d, 0.7, 100, |f| f < 72 && f % every == 0); let held: Vec<f32> = c[18..72].iter().map(|p| turned(p, J::Chest).to_degrees()).collect(); let (lo, hi) = held.iter().fold((99.0f32, 0.0f32), |p, x| (p.0.min(*x), p.1.max(*x))); let head = c.iter().map(|p| moved(p, J::Head).length()).fold(0.0f32, f32::max) * 100.0; let all = c.iter().map(|p| turned(p, J::Chest).to_degrees()).fold(0.0f32, f32::max);
        // which way the shoulders are turned: never to and fro
        let side: Vec<f32> = c[18..72].iter().map(|p| { let y = (rot(&p.1.joints[J::Chest as usize]).conjugate() * rot(&p.0.joints[J::Chest as usize])).to_scaled_axis().y; y.to_degrees() }).collect(); let swap = side.windows(2).filter(|w| w[0] * w[1] < 0.0 && (w[0] - w[1]).abs() > 0.2).count(); let end = turned(&c[72 - 72 % every + 14], J::Chest).to_degrees();
        if every == 6 { println!("burst {n:<9}{dn:<7}: chest {lo:.1} to {hi:.1} deg, sides changed {swap} times, head {head:.1} cm, {end:.1} deg left 0.2 s after the last") }
        if all > MOST || hi - lo > 4.0 || swap > 0 || head > 3.0 || end > 1.2 { bad.push(format!("{n} {dn} every {every}: {lo:.1}..{hi:.1}, most {all:.1}, sides {swap}, head {head:.1} cm, left {end:.1}")) }
    } } }
    assert!(bad.is_empty(), "{bad:#?}");
}
#[test] fn nothing_shakes_him_at_work() {
    for (n, i) in [("building", g(Hold::BuildPlan)), ("swinging", AnimInput { action: ActionKind::Swing, action_t: 0.2, action_seq: 1, ..g(Hold::Pickaxe) }), ("seated", AnimInput { mode: MoveMode::Vehicle, ..g(Hold::Empty) })] { for (dn, d) in FROM {
        let c = both(&i, d, 1.0, 20, |f| f % 6 == 0); let m = c.iter().map(|p| (0..JN).map(|j| (pos(&p.0.joints[j]) - pos(&p.1.joints[j])).length()).fold(0.0f32, f32::max)).fold(0.0f32, f32::max); assert!(m < 1e-3, "{n} {dn}: moved {:.1} cm", m * 100.0) } }
}
fn run(a: &mut Animator, i: &AnimInput, n: usize) { for _ in 0..n { a.update(i, DT, 0, &flat) } }
fn shapes(low: bool) -> (Vec3, [(Vec3, Vec3, f32); 2]) { if low { (vec3(0.0, 1.12, -0.16), [(vec3(0.0, 0.55, 0.0), vec3(0.0, 0.86, -0.08), 0.25), (vec3(0.0, 0.2, 0.0), vec3(0.0, 0.5, 0.0), 0.26)]) } else { (vec3(0.0, 1.68, -0.02), [(vec3(0.0, 1.02, 0.0), vec3(0.0, 1.36, 0.0), 0.25), (vec3(0.0, 0.2, 0.0), vec3(0.0, 0.92, 0.0), 0.19)]) } }
/// A hit adds 2 cm at the head and 4 cm at the chest at most to what the pose does by itself: right after a hit the next shots arrive. Measured like Animation does: the head
/// is a ball of 11 cm, 10 cm above its joint, the chest a ball of 15 cm.
#[test] fn a_hit_keeps_the_body_in_its_shapes() {
    let seg = |p: Vec3, a: Vec3, b: Vec3| { let e = b - a; (p - a - e * ((p - a).dot(e) / e.length_squared()).clamp(0.0, 1.0)).length() }; let mut bad = vec![];
    for (n, v, sp, low, air) in [("stand", Vec3::ZERO, false, false, false), ("run", vec3(0.0, 0.0, 5.6), false, false, false), ("side", vec3(5.6, 0.0, 0.0), false, false, false), ("back", vec3(0.0, 0.0, -5.0), false, false, false), ("slant", vec3(-4.0, 0.0, 4.0), false, false, false), ("rise", vec3(0.0, 4.0, 5.6), false, false, true), ("sink", vec3(0.0, -7.0, 5.6), false, false, true), ("hop", vec3(0.0, -4.0, 0.0), false, false, true), ("sprint", vec3(0.0, 0.0, 7.8), true, false, false), ("crouch", Vec3::ZERO, false, true, false), ("sneak", vec3(0.0, 0.0, 2.8), false, true, false)] { for (hn, hold, ads) in [("carried", Hold::Rifle, 0.0f32), ("aimed", Hold::Rifle, 1.0), ("pickaxe", Hold::Pickaxe, 0.0)] { if sp && ads > 0.0 { continue }
        let (sh, caps) = shapes(low); let out = |a: &Animator| { let (h, c) = (pos(&a.joints[J::Head as usize]) + rot(&a.joints[J::Head as usize]) * Vec3::Y * 0.10, pos(&a.joints[J::Chest as usize])); let all = |q: Vec3| caps.iter().map(|(a, b, k)| seg(q, *a, *b) - k).fold(q.distance(sh) - 0.185, f32::min); [h.distance(sh) - 0.185 + 0.11, all(h) + 0.11, all(c) + 0.15] };
        for (bn, every, count) in [("one", 99usize, 1usize), ("5 a second", 12, 6), ("10 a second", 6, 12)] { let (mut rest, mut hit, mut more, mut off) = ([-9.0f32; 3], [-9.0f32; 3], [-9.0f32; 3], [0.0f32; 2]); let mut at = "";
            for (dn, d) in [("front", vec3(0.0, 0.0, -1.0)), ("back", vec3(0.0, 0.0, 1.0)), ("left", vec3(-1.0, 0.0, 0.0)), ("right", vec3(1.0, 0.0, 0.0)), ("oblique", vec3(0.7, 0.0, -0.7))] { for ph in 0..6 { let i = AnimInput { hold, ads, crouch: low, sprint: sp, vel_local: v, grounded: !air, time_in_air: if air { 0.4 } else { 0.0 }, ..g(hold) }; let mut a = Animator::new(); run(&mut a, &AnimInput { vel_local: vec3(v.x, 0.0, v.z), grounded: true, time_in_air: 0.0, ..i }, 90 + ph * 5); if air { run(&mut a, &i, 12 + ph) } let mut b = a.clone(); if ph % 2 == 1 { a.flinch(d, 0.0) }
                for f in 0..(every.min(12) * count + 18) { if f % every == 0 && f / every < count { a.flinch(d, 1.0) } a.update(&i, DT, 0, &flat); b.update(&i, DT, 0, &flat); let (x, y) = (out(&a), out(&b)); if x[0] > hit[0] { at = dn } for k in 0..3 { hit[k] = hit[k].max(x[k]); rest[k] = rest[k].max(y[k]); more[k] = more[k].max(x[k] - y[k]) } for (k, j) in [J::Head, J::Chest].into_iter().enumerate() { off[k] = off[k].max(pos(&a.joints[j as usize]).distance(pos(&b.joints[j as usize]))) } } } }
            let c = |v: [f32; 3]| format!("{:4.1} {:4.1} {:4.1}", v[0] * 100.0, v[1] * 100.0, v[2] * 100.0);
            println!("out {n:<7}{hn:<8}{bn:<12}: head/ball head/all chest/all, cm: pose {} | hit {} ({at}) | a frame gains {} | head moves {:.1}, chest {:.1}", c(rest), c(hit), c(more), off[0] * 100.0, off[1] * 100.0);
            if more[0] > 0.02 || more[2] > 0.04 { bad.push(format!("{n} {hn} {bn}: the hit adds {:.1} cm at the head, {:.1} at the chest", more[0] * 100.0, more[2] * 100.0)) } } } }
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}
