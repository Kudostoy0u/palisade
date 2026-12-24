//! How long must the key be down before the second wall follows, and can an ordinary click ever buy two?
mod common;
use common::*;
use pal_core::{phys::HeightField, *};
use pal_sim::*;
use std::sync::Arc;
#[test] fn hold_time() {
    let r = reg(); let mut worst = vec![]; let kinds = [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid];
    // clicks by the number of ticks the button is seen down
    for n in 1..=16usize { let (mut twice, mut all, mut cover) = (0, 0, 0); for up in [0.0f32, 1.0, 2.0, 2.5, 3.0, 3.5] { let mut w = world(&r, false); w.terrain.hf = HeightField::flat(65, 32.0, up); let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 3, bots: 0, ground_start: true }); s.storm.active = false;
        for k in kinds { for pitch in [-0.6f32, -0.3, 0.0, 0.3] { for yaw in [0.0f32, 0.6, 1.2] { let mut ids: Vec<u32> = s.build.pieces.keys().copied().collect(); ids.sort(); for i in ids { s.build.destroy(i, &mut s.phys); }
            let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(2.5, up, 2.5), yaw, MoveMode::Ground); a.mv.pitch = pitch; a.mv.grounded = true; a.res = [900; 3]; a.build_piece = None; a.placement = None; s.events.clear();
            run(&mut s, 12, |_, t, i| if t == 0 { i[0].build_piece = Some(k) }); let ev = run(&mut s, 30, |_, t, i| { i[0].fire = t < n; i[0].fire_pressed = t == 0 }); let m = count(&ev, |e| matches!(e, GameEvent::PiecePlaced { .. })); all += 1; twice += (m > 1) as u32; if k == PieceKind::Wall && pitch == 0.0 { cover += (m > 1) as u32 } } } } }
        println!("hold: down for {n:>2} ticks ({:>3.0} ms): {twice:>3} of {all} placed more than one ({cover} level walls)", n as f32 * 1000.0 / 60.0); if twice == 0 { worst.push(n) } }
    assert!((1..=11).all(|n| worst.contains(&n)), "a click of up to 183 ms buys one piece: {worst:?}");
    println!("hold: longest click that is always one piece: {:?} ticks", worst.last());
    // a click of `ms` seen by frames at `fps`: press and release are noticed at the next frame, the simulation steps 60 times a second
    for fps in [120.0f64, 60.0, 45.0, 30.0] { let mut most = 0; for ph in 0..400 { for ms in [100.0f64, 130.0, 150.0] { let a = ph as f64 / 400.0 / fps; let see = |t: f64| (t * fps).ceil() / fps; let (d, u) = (see(a), see(a + ms / 1000.0)); let ticks = (u * 60.0 + 1e-6).floor() as i64 - (d * 60.0 + 1e-6).floor() as i64; most = most.max(ticks) } } println!("hold: a click of up to 150 ms at {fps} frames a second is seen for at most {most} ticks") }
}
