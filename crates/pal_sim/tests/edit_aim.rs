mod common;
use common::*;
use pal_build::{Placement, SlotKey};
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

/// Pieces on the plain (kind, direction or 0, cells east and south of the player's cell, owner), the player in the middle of his cell; which piece Edit opens.
fn pressed(pieces: &[(PieceKind, u8, i32, i32, ActorId)], at: Vec3, yaw: f32, pitch: f32) -> Option<usize> { pressed_after(pieces, at, yaw, pitch, 30) }
/// The same, `wait` ticks after the last piece was placed.
fn pressed_after(pieces: &[(PieceKind, u8, i32, i32, ActorId)], at: Vec3, yaw: f32, pitch: f32, wait: usize) -> Option<usize> {
    let mut s = arena(&[vec3(2.5, 0., 2.5) + at, vec3(300., 0., 0.)]); let level = (Y / GRID_H).round() as i32;
    let ids: Vec<u32> = pieces.iter().map(|&(kind, dir, x, z, owner)| { let cell = ivec3(x, level, z); let key = if kind == PieceKind::Wall { SlotKey::wall(cell, dir) } else { SlotKey::flat(kind, cell) };
        s.build.place_as(&Placement { key, rot: 0, valid: true }, Resource::Wood, owner, false, &mut s.phys).expect("placed") }).collect();
    run(&mut s, wait + 2, |_, t, i| { i[0].yaw = yaw; i[0].pitch = pitch; i[0].edit_pressed = t == wait; });
    let open = s.actors[0].edit.as_ref()?.piece; ids.iter().position(|id| *id == open)
}
/// The look goes past the end of the wall one has just built, or under it: Edit takes that wall, and nothing the player cannot have meant.
#[test] fn edit_finds_the_wall_beside_the_crosshair() {
    use PieceKind::*; let north = (Wall, 0, 0, 0, 0); let near_end = vec3(2.2, 0.0, 1.5);
    for yaw in [-0.75f32, -0.6, -0.5] { assert_eq!(pressed(&[north], near_end, yaw, 0.0), Some(0), "past the end of the wall, yaw {yaw}"); }
    assert_eq!(pressed(&[north], near_end, -0.6, -0.35), Some(0), "past its end, looking down");
    assert_eq!(pressed(&[north, (Wall, 0, 1, 0, 0)], near_end, -0.6, 0.0), Some(1), "his other wall lies under the crosshair");
    assert_eq!(pressed(&[north, (Wall, 0, 1, 0, 1)], near_end, -0.6, 0.0), None, "he looks at somebody else's wall");
    // he looks through the gap between two of his walls: about as far beside both the newer wall while it goes up, else the nearer one
    let (left, right) = ((Wall, 0, -1, 0, 0), (Wall, 0, 1, 0, 0)); let both = |a, b, x: f32| (pressed_after(&[a, b], vec3(x, 0.0, 0.0), 0.0, 0.0, 30), pressed_after(&[a, b], vec3(x, 0.0, 0.0), 0.0, 0.0, 1200));
    assert_eq!(both(left, right, -1.0), (Some(1), Some(0)), "the newer wall, then the nearer"); assert_eq!(both(right, left, -1.0), (Some(1), Some(1)));
    assert_eq!(both(left, right, -1.6), (Some(0), Some(0)), "the newer wall stands much further from the crosshair");
    assert_eq!(pressed(&[(Wall, 0, 0, 0, 1)], near_end, -0.6, 0.0), None, "the wall beside the crosshair is not his");
    assert_eq!(pressed(&[north], Vec3::ZERO, std::f32::consts::PI, 0.0), None, "his wall is behind him");
    assert_eq!(pressed(&[north], vec3(0.0, 0.0, 9.0), -0.6, 0.0), None, "out of reach");
}
