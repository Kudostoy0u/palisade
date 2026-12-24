mod common;
use common::*;
use pal_core::*;
use pal_sim::*;

/// Boxed in, looking at one wall or just over its top: Edit must open that wall and not the one beside the player.
#[test] fn edit_opens_the_wall_in_front() {
    let (mut wrong, mut none, mut n) = (vec![], 0, 0);
    for x in [-1.5f32, -1.0, 0.0, 1.0, 1.5] { for z in [-1.0f32, 0.0, 1.0] { for over in [-1.0f32, -0.3, 0.05, 0.2, 0.4, 0.6] {
        let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(300., 0., 0.)]); s.actors[0].res = [500, 0, 0];
        run(&mut s, 60, |_, t, i| { if t == 0 { i[0].build_piece = Some(PieceKind::Wall) } i[0].yaw = (t / 15) as f32 * std::f32::consts::FRAC_PI_2; i[0].fire = t % 15 == 5; });
        assert_eq!(s.build.pieces.len(), 4); s.actors[0].mv.pos += vec3(x, 0.0, z); let top = Y + 4.0 + over;
        run(&mut s, 1, |s, _, i| { look_at(s, 0, vec3(s.actors[0].mv.pos.x, top, 0.0), &mut i[0]); }); run(&mut s, 2, |s, t, i| { look_at(s, 0, vec3(s.actors[0].mv.pos.x, top, 0.0), &mut i[0]); i[0].edit_pressed = t == 0; });
        n += 1; match s.actors[0].edit.as_ref().and_then(|e| s.build.pieces.get(&e.piece)) { None => { println!("refused at {x} {z} {over}"); none += 1 } Some(p) if (s.build.xform(p.id).w_axis.z).abs() > 0.5 => wrong.push((x, z, over)), _ => {} }
    } } }
    println!("edit aim: {n} cases, {} wrong wall, {none} refused; {wrong:?}", wrong.len()); assert!(wrong.is_empty() && none <= 1);
}
