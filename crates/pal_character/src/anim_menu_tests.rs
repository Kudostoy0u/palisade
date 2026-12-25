//! Every frame of every menu gesture: the tool stays clear of him and faces away, the feet stay put, nothing jumps, nobody raises his arms.
use super::*;
const DT: f32 = 1.0 / 60.0;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn still() -> AnimInput { AnimInput { grounded: true, hold: Hold::Pickaxe, aim_pitch: 0.04, yaw: 0.9, action_t: 1.0, ..Default::default() } }
fn pos(m: &Mat4) -> Vec3 { m.w_axis.truncate() }
fn rot(m: &Mat4) -> Quat { Quat::from_mat4(m).normalize() }
fn at(a: &Animator, j: J) -> Vec3 { pos(&a.joints[j as usize]) }
fn seg(p: Vec3, a: Vec3, b: Vec3) -> f32 { let d = b - a; p.distance(a + d * saturate((p - a).dot(d) / d.length_squared())) }
/// The pickaxe as it lies in pal_gear (guns/pickaxe.rs): haft from pommel to cap, maul with the rim of its face, pry blade to the tip. Point and half thickness.
fn tool() -> Vec<(Vec3, f32)> { let mut v = vec![]; for n in 0..=20 { v.push((vec3(0.0, lerp(-0.275, 0.56, n as f32 / 20.0), 0.0), 0.022)) } for n in 0..=6 { let z = lerp(0.05, 0.298, n as f32 / 6.0); for k in 0..8 { let a = k as f32 * TAU / 8.0; let r = if n < 3 { 0.045 } else { 0.065 }; v.push((vec3(a.cos() * r, 0.432 + a.sin() * r, z), 0.0)) } } for n in 0..=8 { let t = n as f32 / 8.0; v.push((vec3(0.0, lerp(0.43, 0.330, t * t), lerp(-0.05, -0.367, t)), lerp(0.035, 0.015, t))) } v }
const MAUL: Vec3 = vec3(0.0, 0.432, 0.298);
fn menu() -> Animator { let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); a.set_menu(true); a.menu.wear(0); for _ in 0..90 { a.update(&still(), DT, 0, &flat) } a }
/// Runs a gesture from both standing legs, calls `f` on every frame.
fn play(g: Option<MenuGesture>, mut f: impl FnMut(&Animator, f32, usize)) { for leg in 0..2 { let mut a = menu(); if leg == 1 { a.menu_play(MenuGesture::ShiftWeight); for _ in 0..121 { a.update(&still(), DT, 0, &flat) } } if let Some(g) = g { a.menu_play(g) }
    let n = g.map_or(120, |g| (g.seconds() / DT) as usize + 6); for k in 0..n { a.update(&still(), DT, 0, &flat); f(&a, k as f32 * DT, leg) } } }
fn all() -> Vec<(&'static str, Option<MenuGesture>)> { std::iter::once(("stand", None)).chain(MenuGesture::ALL.iter().map(|g| (g.name(), Some(*g)))).collect() }

/// Both ends and everything between: 15 cm to the head, 13 cm to the legs (the low carry he starts from has 13), and the maul looks away from the chest.
#[test] fn the_tool_stays_clear() { let t = tool(); let mut bad = vec![];
    for (name, g) in all() { let (mut head, mut legs, mut away, mut arm) = ((9.0f32, 0.0f32), (9.0f32, 0.0f32), (9.0f32, 0.0f32), (9.0f32, 0.0f32));
        play(g, |a, s, _| { let w = a.weapon_xform(); let h = at(a, J::Head) + Vec3::Y * 0.10; let bones = [(J::ThighL, J::ShinL, 0.08), (J::ShinL, J::FootL, 0.06), (J::ThighR, J::ShinR, 0.08), (J::ShinR, J::FootR, 0.06)];
            for (p, r) in &t { let q = w.transform_point3(*p); let m = |x: &mut (f32, f32), d: f32| if d < x.0 { *x = (d, s) }; m(&mut head, q.distance(h) - 0.11 - r); for b in bones { m(&mut legs, seg(q, at(a, b.0), at(a, b.1)) - b.2 - r) } if p.y > 0.2 { m(&mut arm, seg(q, at(a, J::UpArmR), at(a, J::ForeArmR)) - 0.06 - r) } }
            let mid = w.transform_point3(vec3(0.0, 0.432, 0.0)); let c = (mid - at(a, J::Chest)).normalize().dot((w.transform_point3(MAUL) - mid).normalize()); if c < away.0 { away = (c, s) } });
        println!("tool {name:<12} head {:.1} cm @{:.2}  legs {:.1} cm @{:.2}  upper arm {:.1} cm @{:.2}  maul away cos {:.2} @{:.2}", head.0 * 100.0, head.1, legs.0 * 100.0, legs.1, arm.0 * 100.0, arm.1, away.0, away.1);
        if head.0 < 0.15 || legs.0 < 0.13 || arm.0 < 0.06 || away.0 < 0.3 { bad.push(name) } }
    assert!(bad.is_empty(), "{bad:?}"); }

/// The same against the real clothes of every outfit in the menu, every vertex of the skinned mesh except his right arm and hand; and the free hand must not sink into the chest.
#[test] fn the_tool_clears_every_coat() { let t = tool(); let mut bad = vec![];
    for o in 0..crate::OUTFITS_READY { let mut kit = crate::build(o).finish(&crate::LOD_TRIS); let m = kit.swap_remove(1);
        let main = |s: &pal_core::mesh::SkinAttr| { let mut b = 0; for k in 1..4 { if s.weights[k] > s.weights[b] { b = k } } s.joints[b] as usize }; let part: Vec<usize> = m.skin.iter().map(main).collect(); let is = |j: usize| match j { 13 | 14 => 3, 15..=19 | 33.. => 9, 4 | 5 | 31 => 0, 20..=27 => 2, 6..=12 => 9, _ => 1 };
        for (name, g) in all() { let mut near = [(9.0f32, 0.0f32, 0usize); 4];
            play(g, |a, s, _| { let w = a.weapon_xform(); let inv = w.inverse(); for ((v, sk), j) in m.verts.iter().zip(&m.skin).zip(&part) { let c = is(*j); if c == 9 { continue } let mut p = Vec3::ZERO; for k in 0..4 { if sk.weights[k] > 0 { p += a.palette[sk.joints[k] as usize].transform_point3(v.p()) * (sk.weights[k] as f32 / 255.0) } }
                let q = inv.transform_point3(p); if q.distance_squared(vec3(0.0, 0.2, 0.0)) > 1.0 { continue } for (e, r) in &t { let d = q.distance(*e) - r; if d < near[c].0 { near[c] = (d, s, *j) } } } });
            println!("coat {o} {name:<12} head {:.1} cm @{:.2}  coat {:.1} cm @{:.2} ({})  legs {:.1} cm @{:.2} ({})  right shoulder and pad {:.1} cm @{:.2}", near[0].0 * 100.0, near[0].1, near[1].0 * 100.0, near[1].1, JOINTS[near[1].2].0, near[2].0 * 100.0, near[2].1, JOINTS[near[2].2].0, near[3].0 * 100.0, near[3].1); if near[0].0 < 0.18 || near[1].0 < 0.115 || near[2].0 < 0.135 || near[3].0 < 0.115 { bad.push(format!("{o} {name}")) } }
        // who has nothing to hold at the collar never puts a hand there, not even when asked
        let mut a = menu(); a.menu.wear(o as u8); if !a.menu.sling() { a.menu_play(MenuGesture::Straighten); a.update(&still(), DT, 0, &flat); if a.menu_gesture() == Some(MenuGesture::Straighten) { bad.push(format!("{o} hand at a collar without a sling")) } continue }
        // the free hand at the collar: how deep it goes into the cloth on the way and how far it is from it while it holds
        let (mut deep, mut hold) = ((9.0f32, 0.0f32), -9.0f32); play(Some(MenuGesture::Straighten), |a, s, _| { let skin = |v: Vec3, n: Vec3, sk: &pal_core::mesh::SkinAttr| { let (mut p, mut m) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { if sk.weights[k] > 0 { let (x, w) = (a.palette[sk.joints[k] as usize], sk.weights[k] as f32 / 255.0); p += x.transform_point3(v) * w; m += x.transform_vector3(n) * w } } (p, m) }; let (mut body, mut hand) = (vec![], vec![]);
            for ((v, sk), j) in m.verts.iter().zip(&m.skin).zip(&part) { if (9..=12).contains(j) { hand.push(skin(v.p(), v.n(), sk).0) } else if matches!(j, 2 | 3 | 4 | 6) { let (p, n) = skin(v.p(), v.n(), sk); if p.z < 0.0 { body.push((p, n)) } } }
            let gap = hand.iter().step_by(4).map(|h| { let near = body.iter().map(|b| h.distance(b.0)).fold(9.0f32, f32::min); if near > 0.12 { return near } body.iter().filter(|b| h.distance(b.0) < near + 0.015).map(|(p, n)| (*h - *p).dot(n.normalize_or_zero())).fold(-9.0f32, f32::max) }).fold(9.0f32, f32::min); if gap < deep.0 { deep = (gap, s) } if (1.05..2.65).contains(&s) { hold = hold.max(gap) } });
        println!("coat {o} free hand: deepest {:.1} cm @{:.2}, furthest from the cloth while it holds {:.1} cm", deep.0 * 100.0, deep.1, hold * 100.0); if deep.0 < -0.035 || hold > 0.015 { bad.push(format!("{o} free hand")) } }
    assert!(bad.is_empty(), "{bad:?}"); }

/// Three minutes of standing about, gestures in his own order: soles do not move, no joint jumps, arms stay down, and the same seed gives the same three minutes.
#[test] fn feet_stay_and_nothing_pops() { let mut a = menu(); let feet = [J::FootL, J::ToeL, J::FootR, J::ToeR]; let f0 = feet.map(|j| a.joints[j as usize]); let (mut slide, mut twist) = (0.0f32, 0.0f32); let mut spin = [(0.0f32, 0usize, 0usize); 2]; let mut prev: Option<(Vec<Quat>, Vec<Vec3>)> = None; let mut seen: Vec<(f32, MenuGesture)> = vec![]; let mut last = None; let mut hand = [-9.0f32; 2]; let mut hip = [0.0f32; 2]; let mut hp: Option<(Vec3, Vec3)> = None; let mut knee = 9.0f32;
    for n in 0..60 * 180 { if n == 3000 || n == 5000 { a.menu_react() } a.update(&still(), DT, 0, &flat); let g = a.menu_gesture(); if g != last { if let Some(g) = g { seen.push((n as f32 * DT, g)) } last = g }
        for (k, j) in feet.iter().enumerate() { let m = &a.joints[*j as usize]; slide = slide.max(pos(m).distance(pos(&f0[k]))); twist = twist.max(rot(m).angle_between(rot(&f0[k]))) }
        let l: Vec<Quat> = (1..JN).map(|j| rot(&a.joints[JOINTS[j].1 as usize]).conjugate() * rot(&a.joints[j])).collect(); let w: Vec<Vec3> = match &prev { Some((p, _)) => l.iter().zip(p).map(|(a, b)| { let d = *a * b.conjugate(); (if d.w < 0.0 { -d } else { d }).to_scaled_axis() / DT }).collect(), None => vec![Vec3::ZERO; JN - 1] };
        if let Some((_, pw)) = &prev { if n > 2 { for j in 0..JN - 1 { if w[j].length() > spin[0].0 { spin[0] = (w[j].length(), j + 1, n) } let d = (w[j] - pw[j]).length() / DT; if d > spin[1].0 { spin[1] = (d, j + 1, n) } } } }
        let p = at(&a, J::Hips); if let Some((q, v)) = hp { let nv = (p - q) / DT; hip[0] = hip[0].max(nv.length()); if n > 2 { hip[1] = hip[1].max((nv - v).length() / DT) } hp = Some((p, nv)) } else { hp = Some((p, Vec3::ZERO)) }
        for (k, (h, s)) in [(J::HandL, J::UpArmL), (J::HandR, J::UpArmR)].into_iter().enumerate() { hand[k] = hand[k].max(at(&a, h).y - at(&a, s).y) } for (t, s, f) in [(J::ThighL, J::ShinL, J::FootL), (J::ThighR, J::ShinR, J::FootR)] { knee = knee.min((at(&a, s) - at(&a, t)).angle_between(at(&a, f) - at(&a, s))) }
        prev = Some((l, w)); }
    println!("menu: feet move {:.2} mm, turn {:.3} deg; fastest joint {:.2} rad/s ({} frame {}), hardest change {:.0} rad/s2 ({} frame {}); hips {:.2} m/s, {:.1} m/s2; hands above the shoulder: left {:.2}, right {:.2} m; straightest knee {:.1} deg", slide * 1000.0, twist.to_degrees(), spin[0].0, JOINTS[spin[0].1].0, spin[0].2, spin[1].0, JOINTS[spin[1].1].0, spin[1].2, hip[0], hip[1], hand[0], hand[1], knee.to_degrees());
    println!("menu order: {}", seen.iter().map(|(t, g)| format!("{t:.1} {}", g.name())).collect::<Vec<_>>().join(", "));
    assert!(slide < 0.003 && twist < 0.01, "feet"); assert!(spin[0].0 < 4.0 && spin[1].0 < 60.0 && hip[1] < 2.0, "pop"); assert!(hand[0] < 0.05 && hand[1] < -0.10, "raised arms"); for g in MenuGesture::ALL { let (n, asked) = (seen.iter().filter(|s| s.1 == g).count(), matches!(g, MenuGesture::CheckTool | MenuGesture::Straighten)); if asked { assert_eq!(n, 0, "{g:?} without being asked") } else { assert!(n >= if g == MenuGesture::React { 2 } else { 4 }, "{g:?} is too rare") } } for w in seen.windows(2) { assert!(w[0].1 != w[1].1, "twice the same") }
    let two = [0, 1].map(|_| { let mut a = menu(); for _ in 0..3000 { a.update(&still(), DT, 0, &flat) } a.palette }); assert_eq!(two[0], two[1]); }

/// Switched off nothing is different: a match never sees any of this. And a reset keeps the menu on.
#[test] fn off_means_off() { let run = |touch: bool| { let mut a = Animator::new(); if touch { a.set_menu(true); a.set_menu(false); a.menu_react() } for n in 0..600 { a.update(&AnimInput { vel_local: vec3(0.0, 0.0, if n > 300 { 3.0 } else { 0.0 }), ..still() }, DT, 0, &flat) } a.palette }; assert_eq!(run(true), run(false)); let mut a = menu(); a.reset(); a.menu_play(MenuGesture::CheckTool); a.update(&still(), DT, 0, &flat); a.update(&still(), DT, 0, &flat); assert_eq!(a.menu_gesture(), Some(MenuGesture::CheckTool)); }

/// The player may click "next outfit" at any moment, also twice: every gesture is broken off every 0.2 s of its length, and nothing jumps and the tool stays clear on the way back.
#[test] fn a_click_never_pops() { let t = tool(); let mut top = [(0.0f32, "", 0.0f32, 0usize); 2]; let mut near = [(9.0f32, "", 0.0f32); 2];
    for g in MenuGesture::ALL { let mut cut = 0.1f32; while cut < g.seconds() { for twice in [false, true] { let mut a = menu(); a.menu_play(g); let mut prev: Option<(Vec<Quat>, Vec<Vec3>)> = None; let c = (cut / DT) as usize;
        for n in 0..c + 150 { if n == c || (twice && (n == c + 13 || n == c + 80)) { a.menu_react() } a.update(&still(), DT, 0, &flat); let l: Vec<Quat> = (1..JN).map(|j| rot(&a.joints[JOINTS[j].1 as usize]).conjugate() * rot(&a.joints[j])).collect();
            let w: Vec<Vec3> = match &prev { Some((p, _)) => l.iter().zip(p).map(|(a, b)| { let d = *a * b.conjugate(); (if d.w < 0.0 { -d } else { d }).to_scaled_axis() / DT }).collect(), None => vec![Vec3::ZERO; JN - 1] };
            if let Some((_, pw)) = &prev { if n > 2 { for j in 0..JN - 1 { let (v, d) = (w[j].length(), (w[j] - pw[j]).length() / DT); if v > top[0].0 { top[0] = (v, g.name(), cut, j + 1) } if d > top[1].0 { top[1] = (d, g.name(), cut, j + 1) } } } } prev = Some((l, w));
            let x = a.weapon_xform(); let h = at(&a, J::Head) + Vec3::Y * 0.10; for (p, r) in &t { let q = x.transform_point3(*p); let d = q.distance(h) - 0.11 - r; if d < near[0].0 { near[0] = (d, g.name(), cut) } for b in [(J::ThighL, J::ShinL, 0.08), (J::ShinL, J::FootL, 0.06), (J::ThighR, J::ShinR, 0.08), (J::ShinR, J::FootR, 0.06)] { let d = seg(q, at(&a, b.0), at(&a, b.1)) - b.2 - r; if d < near[1].0 { near[1] = (d, g.name(), cut) } } } } }
        cut += 0.2 } }
    println!("click: fastest {:.2} rad/s ({} cut at {:.1}, {}), hardest change {:.0} rad/s2 ({} cut at {:.1}, {}); tool to head {:.1} cm ({} {:.1}), legs {:.1} cm ({} {:.1})", top[0].0, top[0].1, top[0].2, JOINTS[top[0].3].0, top[1].0, top[1].1, top[1].2, JOINTS[top[1].3].0, near[0].0 * 100.0, near[0].1, near[0].2, near[1].0 * 100.0, near[1].1, near[1].2);
    assert!(top[0].0 < 6.0 && top[1].0 < 100.0, "pop"); assert!(near[0].0 > 0.15 && near[1].0 > 0.13, "tool"); }

/// Ten minutes in every outfit: by himself nobody puts a hand to his collar or holds the pickaxe up. Changing the outfit in the middle of the first takes the hand down softly.
#[test] fn nobody_touches_his_collar_by_himself() {
    for o in [None, Some(0u8), Some(1), Some(2), Some(3)] { let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); a.set_menu(true); let (mut n, mut others) = (0, [false; 5]); for _ in 0..36_000 { if let Some(o) = o { a.menu.wear(o) } a.update(&still(), DT, 2, &flat); if let Some(g) = a.menu_gesture() { others[g as usize] = true; if g == MenuGesture::Straighten { n += 1 } } }
        println!("collar, outfit {o:?}: {n} frames in ten minutes"); assert_eq!((n, &others[..4]), (0, &[true, true, false, false][..]), "{o:?}"); }
    for cut in [0.4f32, 1.0, 1.6, 2.4, 3.2] { let mut a = menu(); a.menu_play(MenuGesture::Straighten); let mut last = [Quat::IDENTITY; 3]; let mut top = 0.0f32; for k in 0..240 { a.menu.wear(if (k as f32) * DT < cut { 0 } else { 2 }); a.update(&still(), DT, 0, &flat); let now = [J::UpArmL, J::ForeArmL, J::HandL].map(|j| rot(&a.joints[j as usize])); if k > 0 { for (x, y) in now.iter().zip(&last) { top = top.max(2.0 * x.dot(*y).abs().min(1.0).acos() / DT) } } last = now }
        println!("collar, outfit changed at {cut}: fastest {top:.2} rad/s"); assert!(top < 8.0, "{top}"); assert_ne!(a.menu_gesture(), Some(MenuGesture::Straighten)); }
}

fn showing(outfit: u8, stance: f32) -> Animator { let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); a.menu_carry(MenuCarry::Shown); a.menu_stance(stance); a.set_menu(true); a.menu.wear(outfit); for _ in 0..60 { a.update(&still(), DT, 0, &flat) } a }
/// How far the middle of each fist is from the haft (m), and how far each wrist is bent (rad).
fn grips(a: &Animator) -> [(f32, f32); 2] { let w = a.weapon_xform(); let b = binds(); let thick = super::anim_upper::def(Hold::Pickaxe).thick;
    [L, R].map(|k| { let (f, h) = ([J::ForeArmL, J::ForeArmR][k], [J::HandL, J::HandR][k]); let q = rot(&a.joints[h as usize]); let fist = w.inverse().transform_point3(at(a, h) + q * (b.h0[k] * 0.078 + b.p0[k] * thick)); let bent = 0.95 * (fist.y + 0.055).min(0.0).powi(2); (vec2(fist.x, fist.z + bent).length(), (at(a, h) - at(a, f)).angle_between(q * b.h0[k])) }) }

/// Shown in front of him, whatever he does meanwhile: both fists on the haft, no wrist bent hard, the head clear of hair, face and clothes of every outfit, its striking face half towards the viewer.
#[test] fn the_pickaxe_is_shown_in_both_hands() { let t: Vec<_> = tool().into_iter().filter(|p| p.0.y > 0.28).collect(); let mut bad = vec![];
    for o in 0..crate::OUTFITS_READY { let m = crate::build(o).finish(&crate::LOD_TRIS).swap_remove(1); let trunk: Vec<_> = m.verts.iter().zip(&m.skin).filter(|(_, s)| { let k = (0..4).max_by_key(|k| s.weights[*k]).unwrap_or(0); let mut j = s.joints[k] as usize; while j != 0 && j != J::ForeArmL as usize && j != J::ForeArmR as usize { j = JOINTS[j].1 as usize } j == 0 }).collect();
        let (mut off, mut bend, mut near, mut face) = ([0.0f32; 2], [0.0f32; 2], 9.0f32, 9.0f32);
        for stance in [-1.0f32, 1.0] { let mut a = showing(o as u8, stance); for n in 0..900 { match n { 60 => a.menu_play(MenuGesture::ShiftWeight), 240 => a.menu_play(MenuGesture::LookRound), 600 => a.menu_react(), 720 => a.menu_look(Some(vec2(0.8, 0.3))), 800 => a.menu_look(Some(vec2(-0.8, -0.3))), _ => {} } a.update(&still(), DT, 0, &flat);
            for (k, (d, b)) in grips(&a).into_iter().enumerate() { off[k] = off[k].max(d); bend[k] = bend[k].max(b) } let w = a.weapon_xform(); face = face.min(-w.z_axis.z); if n % 45 != 0 { continue }
            let inv = w.inverse(); for (v, s) in &trunk { let mut p = Vec3::ZERO; for k in 0..4 { if s.weights[k] > 0 { p += a.palette[s.joints[k] as usize].transform_point3(v.p()) * (s.weights[k] as f32 / 255.0) } } let q = inv.transform_point3(p); for (e, r) in &t { near = near.min(q.distance(*e) - r) } } } }
        println!("shown, outfit {o}: fists {:.1} and {:.1} mm from the haft, wrists {:.0} and {:.0} deg, head {:.0} mm clear, face to the viewer {face:.2}", off[L] * 1000.0, off[R] * 1000.0, bend[L].to_degrees(), bend[R].to_degrees(), near * 1000.0); if off[L].max(off[R]) > 0.012 || bend[L].max(bend[R]) > 0.80 || near < 0.05 || face < 0.2 { bad.push(o) } }
    assert!(bad.is_empty(), "{bad:?}"); }

/// From every other way of carrying to the shown pickaxe and back: no arm jerks, the right fist stays at the haft, the head keeps clear of his own.
#[test] fn he_changes_his_carry_softly() { let t = tool(); let mut bad = vec![];
    for other in [MenuCarry::Low, MenuCarry::Shoulder] { for back in [false, true] { let (from, to) = if back { (MenuCarry::Shown, other) } else { (other, MenuCarry::Shown) }; let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); a.menu_carry(from); a.set_menu(true); for _ in 0..60 { a.update(&still(), DT, 0, &flat) }
        a.menu_carry(to); let arms = [J::UpArmL, J::ForeArmL, J::HandL, J::UpArmR, J::ForeArmR, J::HandR]; let mut last = arms.map(|j| rot(&a.joints[j as usize])); let (mut top, mut off, mut near) = (0.0f32, 0.0f32, 9.0f32);
        for _ in 0..70 { a.update(&still(), DT, 0, &flat); let now = arms.map(|j| rot(&a.joints[j as usize])); for (x, y) in now.iter().zip(&last) { top = top.max(2.0 * x.dot(*y).abs().min(1.0).acos() / DT) } last = now; off = off.max(grips(&a)[R].0); let (w, h) = (a.weapon_xform(), at(&a, J::Head) + Vec3::Y * 0.10); for (p, r) in &t { near = near.min(w.transform_point3(*p).distance(h) - 0.11 - r) } }
        println!("carry {from:?} to {to:?}: fastest {top:.1} rad/s, right fist {:.0} mm from the haft, head {:.0} mm clear", off * 1000.0, near * 1000.0); if top > 12.0 || off > 0.04 || near < 0.02 { bad.push((from, to)) } } }
    assert!(bad.is_empty(), "{bad:?}"); }
