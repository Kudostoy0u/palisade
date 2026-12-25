//! The way down, in numbers: nothing under the ground, nothing pops.
use super::*;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn g() -> AnimInput { AnimInput { grounded: true, ..Default::default() } }
fn run(a: &mut Animator, i: &AnimInput, n: usize) { for _ in 0..n { a.update(i, DT, 0, &flat) } }
fn rot(m: &Mat4) -> Quat { Quat::from_mat4(m).normalize() }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
fn angle(q: Quat) -> f32 { 2.0 * q.w.abs().min(1.0).acos() }

/// Every way down: how long until the body is down and until it lies still, no joint jumping, nothing under the ground on the way, also out of a jump and at 20 Hz.
#[test] fn falls_take_their_time() {
    let hits = [("front", Some(vec3(0.0, 0.0, -1.0))), ("back", Some(vec3(0.0, 0.0, 1.0))), ("left", Some(vec3(-1.0, 0.0, 0.0))), ("right", Some(vec3(1.0, 0.0, 0.2))), ("none", None)];
    let mut bad: Vec<String> = vec![]; let q = |a: &Animator| (0..JN).map(|j| if j == 0 { Quat::IDENTITY } else { rot(&a.joints[JOINTS[j].1 as usize]).conjugate() * rot(&a.joints[j]) }).collect::<Vec<_>>();
    for (hn, hit) in hits { for (mn, speed, h0) in [("still", 0.0f32, 0.0f32), ("run", 5.6, 0.0), ("sprint", 7.8, 0.0), ("jump", 5.6, 1.35), ("high", 3.0, 6.0)] { for hz in [60.0f32, 20.0] { for keep in [false, true] {
        let dt = 1.0 / hz; let mut a = Animator::new(); let live = AnimInput { hold: Hold::Rifle, vel_local: vec3(0.0, 0.0, speed), grounded: h0 == 0.0, time_in_air: if h0 > 0.0 { 0.5 } else { 0.0 }, ..Default::default() }; for _ in 0..(hz * 1.2) as usize { a.update(&live, dt, 0, &|_, _| -h0) } if let Some(d) = hit { a.flinch(d, 0.7) }
        let land = (h0 / 12.0).sqrt(); let mut p = q(&a); let mut hp = pos(&a.joints[1]); let (mut step, mut hips, mut deep) = ((0.0f32, 0, 0.0f32), 0.0f32, (0.0f32, 0, 0.0f32)); let mut head = vec![]; let n = (hz * 2.6) as usize; let mut go = if keep { speed } else { 0.0 };
        for f in 0..n { let t = f as f32 * dt; let y = (h0 - 12.0 * t * t).max(0.0); let up = y > 0.0; if !up { go = (go - (18.0 * go + 30.0) * dt).max(0.0) } let i = AnimInput { mode: MoveMode::Dead, grounded: !up, vel_local: vec3(0.0, if up { -24.0 * t } else { 0.0 }, go), ..Default::default() }; a.update(&i, dt, 0, &|_, _| -y);
            let r = q(&a); for j in 1..J::Weapon as usize { let d = angle(p[j].conjugate() * r[j]); if d > step.0 { step = (d, j, t) } } p = r; let h = pos(&a.joints[1]); hips = hips.max(h.distance(hp)); hp = h; for j in 1..24usize.min(JN) { if j == J::Weapon as usize { continue } let d = -(pos(&a.joints[j]).y + y); if d > deep.0 { deep = (d, j, t) } } head.push(pos(&a.joints[J::Chest as usize]) + Vec3::Y * y) }
        let end = head[n - 1]; let down = head.iter().position(|p| p.y < 0.26).map_or(9.0, |f| f as f32 * dt); let still = (head.iter().rposition(|p| p.distance(end) > 0.02).unwrap_or(0) + 1) as f32 * dt;
        if hz > 50.0 { println!("fall {hn:<6}{mn:<7}{} {:?}: down {down:.2} s, still {still:.2} s (feet land at {land:.2}); biggest step {:.2} rad ({} at {:.2} s), hips {:.0} cm; deepest {:.1} cm ({})", if keep { "keeps speed" } else { "stops      " }, a.modes.fall.kind, step.0, JOINTS[step.1].0, step.2, hips * 100.0, deep.0 * 100.0, JOINTS[deep.1].0) }
        if deep.0 >= 0.04 { bad.push(format!("{hn} {mn}: {} {:.3} m under the ground at {:.2} s", JOINTS[deep.1].0, deep.0, deep.2)) } if step.0 >= 0.8 * (60.0 / hz) { bad.push(format!("{hn} {mn} {hz} Hz: {} jumps {:.2} rad at {:.2} s", JOINTS[step.1].0, step.0, step.2)) }
        if h0 == 0.0 { if !(0.38..0.86).contains(&down) || still >= 1.25 { bad.push(format!("{hn} {mn}: down {down}, still {still}")) } } else { if down < land - dt || down >= land + 0.30 || still >= land + 0.75 { bad.push(format!("{hn} {mn}: feet {land}, down {down}, still {still}")) } } } } } }
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}


/// The hips go with the hit after the stride has been fitted to the legs: a loaded foot has to hold the ground all the same, whatever the leg is doing when he is hit.
#[test] fn a_hit_slides_no_loaded_foot() {
    let mut bad = vec![]; for (n, v, sp, low) in [("stand", Vec3::ZERO, false, false), ("run", vec3(0.0, 0.0, 5.6), false, false), ("side", vec3(5.6, 0.0, 0.0), false, false), ("back", vec3(0.0, 0.0, -5.0), false, false), ("sprint", vec3(0.0, 0.0, 7.8), true, false), ("crouch", Vec3::ZERO, false, true), ("sneak", vec3(0.0, 0.0, 2.8), false, true)] { for (hn, ads) in [("carried", 0.0f32), ("aimed", 1.0)] { if sp && ads > 0.0 { continue } let mut worst = [(0.0f32, "", 0, 0); 2]; let mut jerk = 0.0f32;
        for (dn, d) in [("no hit", Vec3::ZERO), ("front", vec3(0.0, 0.0, -1.0)), ("back", vec3(0.0, 0.0, 1.0)), ("left", vec3(-1.0, 0.0, 0.0)), ("right", vec3(1.0, 0.0, 0.0))] { for ph in 0..8 { for shy in [false, true] { for every in [99, 6] {
            let i = AnimInput { hold: Hold::Rifle, ads, crouch: low, sprint: sp, vel_local: v, ..g() }; let mut a = Animator::new(); run(&mut a, &i, 90 + ph * 4); if shy { a.flinch(d, 0.0) } let mut b = a.clone(); let mut was = Vec3::ZERO; let mut w = Vec3::ZERO; let mut on: [Option<Vec3>; 2] = [None; 2];
            for f in 0..40 { if f == 2 || f > 2 && f < 32 && (f - 2) % every == 0 { a.flinch(d, (d != Vec3::ZERO) as u8 as f32) } w += vec3(v.x, 0.0, -v.z) * DT; a.update(&i, DT, 0, &flat); b.update(&i, DT, 0, &flat); let o = pos(&a.joints[1]) - pos(&b.joints[1]); jerk = jerk.max(o.distance(was)); was = o; let pl = a.feet_planted(); for s in 0..2 { let x = w + pos(&a.joints[[J::ToeL, J::ToeR][s] as usize]); if pl[s] { let e = *on[s].get_or_insert(x); let m = x.distance(e); let k = (d != Vec3::ZERO) as usize; if m > worst[k].0 { worst[k] = (m, dn, ph, f) } } else { on[s] = None } } } } } } }
        println!("foot {n:<7}{hn:<8}: a loaded foot moves {:.1} cm without a hit, {:.1} cm with one ({}, stride {}, frame {}); hips pushed {:.1} cm a frame at most", worst[0].0 * 100.0, worst[1].0 * 100.0, worst[1].1, worst[1].2, worst[1].3, jerk * 100.0); if worst[1].0 > worst[0].0.max(0.015) + 0.005 { bad.push(format!("{n} {hn}: {:.1} cm", worst[1].0 * 100.0)) } } }
    assert!(bad.is_empty(), "a hit makes a loaded foot slide: {bad:?}");
}

/// Whoever is hit while he fires from the hip: once the gun is up (0.2 s after the first shot of a carried one) and until 0.2 s after the last shot no hit turns the barrel by more than 5 degrees.
#[test] fn a_hit_leaves_a_firing_gun_on_its_line() {
    let mut bad = vec![]; for (n, v) in [("stand", Vec3::ZERO), ("run", vec3(0.0, 0.0, 5.6)), ("side", vec3(5.6, 0.0, 0.0))] { for hold in [Hold::Rifle, Hold::Shotgun, Hold::Smg, Hold::Pistol, Hold::Sniper, Hold::Launcher] { let mut worst = (0.0f32, 0i32, 0i32, 0.0f32); let mut rise = [0.0f32; 12];
        for d in [vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0), vec3(-1.0, 0.0, 0.0)] { for at in -8i32..30 { for shy in [false, true] {
            let base = AnimInput { hold, vel_local: v, aim_pitch: 0.15, ..g() }; let mut a = Animator::new(); run(&mut a, &base, 90); if shy { a.flinch(d, 0.0) } let mut b = a.clone();
            // eight shots a second for half a second, the first one in frame 0
            for f in -8i32..46 { if f == at { a.flinch(d, 1.0) } let (k, last) = (f.max(0) / 7, 3); let i = if f < 0 { base } else if k <= last && f - k * 7 < 6 { AnimInput { action: ActionKind::Fire, action_t: (f - k * 7) as f32 / 6.0, action_seq: k as u32 + 1, ..base } } else { AnimInput { action_seq: k.min(last) as u32 + 1, ..base } }; a.update(&i, DT, 0, &flat); b.update(&i, DT, 0, &flat);
                if (0..=last * 7 + 12).contains(&f) { let line = vec3(0.0, 0.15f32.sin(), -0.15f32.cos()); let off = |a: &Animator| (rot(&a.weapon_xform()) * Vec3::NEG_Z).angle_between(line); let e = angle(rot(&a.weapon_xform()).conjugate() * rot(&b.weapon_xform())); if f >= 12 && e > worst.0 { worst = (e, at, f, worst.3) } if f < 12 { rise[f as usize] = off(&b); worst.3 = worst.3.max(off(&a) - off(&b)) } } } } } }
        println!("line {n:<6}{hold:?}: a hit turns the firing gun by {:.1} deg at most (hit in frame {}, seen in frame {}), while it still comes up by {:.1}; without a hit it is off the line by {}", worst.0.to_degrees(), worst.1, worst.2, worst.3.to_degrees(), rise.iter().map(|r| format!("{:.0}", r.to_degrees())).collect::<Vec<_>>().join(" ")); if worst.0.to_degrees() > 5.0 { bad.push(format!("{n} {hold:?} {:.1}", worst.0.to_degrees())) } } }
    assert!(bad.is_empty(), "{bad:?}");
}

/// A body that has come to rest is not worked out again: no joint jumps when that starts, it gets up for a new life, and it falls on when the floor goes.
#[test] fn who_lies_still_costs_nothing() {
    let kerb = |_: f32, z: f32| if z > 0.45 { 0.20 } else { 0.0 }; let lands: [&dyn Fn(f32, f32) -> f32; 2] = [&flat, &kerb];
    for (n, land) in lands.into_iter().enumerate() { for detail in 0..3u8 { for shot in [Some(Vec3::Z), Some(Vec3::NEG_Z), Some(Vec3::X), None] {
        let mut a = Animator::new(); run(&mut a, &g(), 60); if let Some(d) = shot { a.set_hit(d) } let dead = AnimInput { mode: MoveMode::Dead, ..g() }; let mut last = a.palette.clone(); let mut quick = 0.0f32; let mut still = None;
        for f in 0..300 { a.update(&dead, DT, detail, land); if f > 175 { quick = quick.max(a.palette.iter().zip(&last).map(|(p, q)| p.w_axis.distance(q.w_axis)).fold(0.0, f32::max)) } if a.laid.is_some() && still.is_none() { still = Some(f) } last.copy_from_slice(&a.palette) }
        println!("still: land {n}, detail {detail}, shot {shot:?}: from picture {still:?} on, quickest joint after 2.9 s {:.2} mm a picture", quick * 1e3); assert!(still.is_some_and(|f| f < 200), "{still:?}"); assert!(quick < 1e-3, "{quick}");
        let count = std::cell::Cell::new(0); a.update(&dead, DT, detail, &|x, z| { count.set(count.get() + 1); land(x, z) }); assert_eq!(count.get(), 0, "asks for the ground"); assert_eq!(a.palette, last);
        let other = (detail + 1) % 3; a.update(&dead, DT, other, land); assert_eq!(a.laid, Some(other)); let mut b = a.clone(); b.update(&AnimInput { grounded: false, vel_local: vec3(0.0, -3.0, 0.0), ..dead }, DT, detail, land); assert!(b.laid.is_none());
        run(&mut a, &g(), 90); assert!(pos(&a.joints[J::Hips as usize]).y > 0.8, "he stands again");
    } } }
}

/// The strength of the last hit reaches the fall: a heavy hit throws him farther than a graze.
#[test] fn a_heavy_hit_throws_him_farther() {
    let thrown = |strength: f32| { let mut a = Animator::new(); let mut i = AnimInput { grounded: true, ..Default::default() }; for _ in 0..30 { a.update(&i, 1.0 / 60.0, 0, &|_, _| 0.0) }
        a.flinch(Vec3::Z, strength); i.mode = MoveMode::Dead; for _ in 0..150 { a.update(&i, 1.0 / 60.0, 0, &|_, _| 0.0) } let h = a.joints[J::Hips as usize].w_axis; vec2(h.x, h.z).length() };
    let (graze, heavy) = (thrown(0.1), thrown(1.0)); assert!(heavy > graze + 0.08, "graze {graze:.2} m, heavy {heavy:.2} m");
}
