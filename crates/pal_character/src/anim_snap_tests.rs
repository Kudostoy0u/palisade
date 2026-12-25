//! The chalk line in numbers: every piece is one pull its own way, fast building never jumps, feet and eyes know nothing of it.
use super::*;
const DT: f32 = 1.0 / 60.0;
const PIECES: [PieceKind; 4] = [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid];
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn at(a: &Animator, j: J) -> Vec3 { a.joints[j as usize].w_axis.truncate() }
/// `every` = seconds from piece to piece, from t = 0 on; `f` sees the animator after every frame.
fn build(piece: PieceKind, every: f32, ahead: f32, secs: f32, f: impl FnMut(&Animator, f32)) { build_with(false, piece, every, ahead, secs, f) }
fn build_with(off: bool, piece: PieceKind, every: f32, ahead: f32, secs: f32, f: impl FnMut(&Animator, f32)) { build_at(off, piece, every, ahead, secs, 0.0, f) }
#[allow(clippy::too_many_arguments)]
fn build_at(off: bool, piece: PieceKind, every: f32, ahead: f32, secs: f32, aim_pitch: f32, mut f: impl FnMut(&Animator, f32)) { let mut a = Animator::new(); a.snap.off = off; a.set_piece(piece); for k in -90..(secs / DT) as i32 { let t = k as f32 * DT; let n = if t < 0.0 { 0 } else { 1 + (t / every + 1e-3) as u32 }; let since = t - (n.max(1) - 1) as f32 * every;
    let on = n > 0 && since < 0.2; a.update(&AnimInput { grounded: true, aim_pitch, vel_local: vec3(0.0, 0.0, ahead), hold: Hold::BuildPlan, action: if on { ActionKind::PlacePiece } else { ActionKind::None }, action_t: if on { since / 0.2 } else { 0.0 }, action_seq: n, ..Default::default() }, DT, 0, &flat); if t >= 0.0 { f(&a, t) } } }

/// The hand goes where the piece stands, is there within 0.12 s, and is back a moment later; the reel stays at the hip.
#[test] fn every_piece_pulls_its_own_way() { for p in PIECES { let mut rest = Vec3::ZERO; let mut far = Vec3::ZERO; let mut top = 0.0f32; let mut end = Vec3::ZERO; let mut reel = 0.0f32; let mut tight = 0.0f32; build(p, 9.0, 0.0, 0.8, |a, t| { let h = at(a, J::HandR); if t < DT * 0.5 { rest = h } let d = h - rest; top = top.max(d.y); if (t - 0.117).abs() < DT * 0.5 { far = d } end = d;
        let (r, _, k) = a.chalk_line().unwrap(); reel = reel.max(r.distance(at(a, J::HandL))); tight = tight.max(k) });
    println!("pull {p:?}: hand at 0.12 s {:.0} {:.0} {:.0} cm from rest, highest {:.0} cm, left over {:.1} cm; reel at most {:.0} cm from the wrist, tight {tight:.2}", far.x * 100.0, far.y * 100.0, far.z * 100.0, top * 100.0, end.length() * 100.0, reel * 100.0);
    assert!(end.length() < 0.03 && reel < 0.12 && tight > 0.95); match p { PieceKind::Wall => assert!(far.y > 0.40), PieceKind::Floor => assert!(far.x > 0.18 && far.y.abs() < 0.20), PieceKind::Ramp => assert!(far.y > 0.15 && far.y < 0.36 && far.z < -0.05), PieceKind::Pyramid => assert!(top > 0.12 && far.y < top - 0.10 && far.x > 0.15) } } }

/// Six a second, or as fast as the game lets him: no more than six pulls, no joint jumps, and the feet do exactly what they do without it.
#[test] fn building_fast_runs_smoothly() { for p in PIECES { for every in [0.05f32, 1.0 / 6.0, 0.3] { for ahead in [0.0f32, 5.6] { let mut was: Option<Vec<Mat4>> = None; let mut most = (0.0f32, 0usize, 0.0f32); let mut pulls = 0; let mut tight = false; let mut span = [Vec3::splat(9.0), Vec3::splat(-9.0)]; build(p, every, ahead, 2.0, |a, t| { if let Some(w) = &was { for (j, (m, o)) in a.joints.iter().zip(w).enumerate() { assert!(m.is_finite()); let d = (m.w_axis - o.w_axis).truncate().length(); if d > most.0 { most = (d, j, t) } } } was = Some(a.joints.to_vec()); if t > 0.5 { let h = at(a, J::HandR) - at(a, J::UpArmR); span = [span[0].min(h), span[1].max(h)] }
        let k = a.chalk_line().unwrap().2 > 0.5; if k && !tight { pulls += 1 } tight = k }); println!("build {p:?} every {every:.2} s at {ahead}: {pulls} pulls in 2 s, hand goes {:.0} cm to and fro, biggest step {:.1} cm (joint {} at {:.2})", span[0].distance(span[1]) * 100.0, most.0 * 100.0, most.1, most.2); assert!(pulls <= 13 && most.0 < 0.30 && span[0].distance(span[1]) > 0.15, "{p:?} {every} {ahead}"); } } } }

/// Against today's arms in the same moment: head and chest within a few centimetres, feet exactly where they were. Hit shapes and steps need not know.
#[test] fn head_chest_and_feet_do_not_care() { for ahead in [0.0f32, 5.6] { for p in PIECES {
    let play = |off: bool| { let mut v = vec![]; build_with(off, p, 1.0 / 6.0, ahead, 1.0, |a, _| v.push([J::Head, J::Chest, J::FootL, J::FootR].map(|j| at(a, j)))); v };
    let (plain, new) = (play(true), play(false)); let mut off = [0.0f32; 4]; for (a, b) in new.iter().zip(&plain) { for k in 0..4 { off[k] = off[k].max(a[k].distance(b[k])) } }
    println!("build {p:?} at {ahead}: head {:.1}, chest {:.1}, feet {:.1} {:.1} cm from where they are today", off[0] * 100.0, off[1] * 100.0, off[2] * 100.0, off[3] * 100.0); assert!(off[0] < 0.03 && off[1] < 0.03 && off[2] < 0.005 && off[3] < 0.005); } } }

/// Seen by the game's own camera at 1080p (0.72 m right of him, 1.76 m up, 5.1 m back while building, 82 degrees wide): fist and line stay 60 pixels away from the
/// crosshair and off the price beside it, looking up, level and down, standing and running.
#[test] fn the_crosshair_stays_free() { const EYE: Vec3 = vec3(0.72, 1.76, 0.0); let scale = 540.0 * 1.6 / (41.2f32.to_radians()).tan(); let mut bad = vec![];
    for p in PIECES { let mut near = (999.0f32, 0.0f32, 0.0f32); let mut each = [999.0f32; 3]; let mut price = 999.0f32; for (n, pitch) in [-0.5f32, 0.0, 0.4].into_iter().enumerate() { for ahead in [0.0f32, 5.6] {
        let see = |w: Vec3| { let q = Quat::from_rotation_x(pitch); let c = q.conjugate() * (w - EYE) - Vec3::Z * 5.1; vec2(c.x, -c.y) * scale / -c.z };
        build_at(false, p, 1.0 / 6.0, ahead, 1.0, pitch, |a, t| { let (r, h, _) = a.chalk_line().unwrap(); let mut dots: Vec<(Vec3, f32)> = (0..=20).map(|k| (r.lerp(h, k as f32 / 20.0), 0.003)).collect();
            for j in [J::HandR, J::FingersR, J::Fingers2R] { let m = &a.joints[j as usize]; let b = binds(); dots.push((m.w_axis.truncate() + m.transform_vector3(b.h0[R] * if j == J::HandR { 0.03 } else { 0.02 }), 0.045)) }
            for (w, r) in dots { let s = see(w); let r = r * scale / 5.1; let d = s.length() - r; each[n] = each[n].min(d); if d < near.0 { near = (d, t, pitch) } let q = (s - vec2(65.0, 34.0)).abs() - vec2(45.0, 16.0); price = price.min(q.max(Vec2::ZERO).length() - r) } }) } }
        println!("crosshair {p:?}: nearest {:.0} px at {:.2} s looking {:.1} (down, level, up: {each:.0?}); price {price:.0} px away", near.0, near.1, near.2); if near.0 < 60.0 || price < 0.0 { bad.push(p) } } assert!(bad.is_empty(), "{bad:?}") }
/// Editing looks as it always did: the plan in both hands, no line.
#[test] fn editing_keeps_the_plan() { let play = |off: bool| { let mut a = Animator::new(); a.snap.off = off; let mut v = vec![]; for k in 0..120 { let edit = k >= 60; a.update(&AnimInput { grounded: true, hold: Hold::BuildPlan, action: if edit { ActionKind::EditPiece } else { ActionKind::None }, action_t: if edit { (k - 60) as f32 / 60.0 } else { 0.0 }, action_seq: edit as u32, ..Default::default() }, DT, 0, &flat); assert_eq!(a.chalk_line().is_some(), !edit && !off); v.push([J::HandL, J::HandR].map(|j| at(&a, j))) } v };
    let (new, old) = (play(false), play(true)); let off = (80..120).map(|k| new[k][0].distance(old[k][0]).max(new[k][1].distance(old[k][1]))).fold(0.0f32, f32::max); println!("editing: hands {:.2} cm from today's a third of a second in", off * 100.0); assert!(off < 0.005); }
