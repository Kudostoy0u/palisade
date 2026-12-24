mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;

fn builder() -> Sim { let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(300., 0., 0.)]); s.actors[0].res = [200, 0, 0]; s }
fn placed(ev: &[GameEvent]) -> usize { count(ev, |e| matches!(e, E::PiecePlaced { .. })) }

#[test] fn piece_key_and_click_in_one_tick_places() {
    let mut s = builder(); let ev = run(&mut s, 1, |_, _, i| { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true; });
    assert_eq!(placed(&ev), 1); assert_eq!((s.build.pieces.len(), s.actors[0].res[0]), (1, 190)); assert!(s.actors[0].placement.is_some());
}
#[test] fn fast_sequence_drops_nothing() {
    // wall, ramp, floor on consecutive ticks with the trigger never released
    let mut s = builder(); let k = [PieceKind::Wall, PieceKind::Ramp, PieceKind::Floor];
    let ev = run(&mut s, 3, |_, t, i| { i[0].build_piece = Some(k[t]); i[0].fire = true; }); let got: Vec<_> = ev.iter().filter_map(|e| if let E::PiecePlaced { kind, .. } = e { Some(*kind) } else { None }).collect();
    assert_eq!(got, k, "{ev:?}");
}
#[test] fn turbo_while_turning() {
    let mut s = builder(); run(&mut s, 1, |_, _, i| i[0].build_piece = Some(PieceKind::Wall));
    let ev = run(&mut s, 48, |_, t, i| { i[0].yaw = t as f32 * std::f32::consts::TAU / 48.0; i[0].fire = true; }); assert_eq!(placed(&ev), 4, "boxed in"); assert_eq!(count(&ev, |e| matches!(e, E::BuildDenied { .. })), 0);
}
#[test] fn materials_cycle_fall_back_and_deny() {
    let mut s = builder(); s.actors[0].res = [10, 0, 10];
    let ev = run(&mut s, 80, |_, t, i| { if t == 0 { i[0].build_piece = Some(PieceKind::Wall) } i[0].yaw = (t / 20) as f32 * 1.5708; i[0].fire = t % 20 == 5; });
    let mats: Vec<_> = ev.iter().filter_map(|e| if let E::PiecePlaced { res, .. } = e { Some(*res) } else { None }).collect(); assert_eq!(mats, [Resource::Wood, Resource::Metal]); assert_eq!(count(&ev, |e| matches!(e, E::BuildDenied { .. })), 2); assert!(!s.actors[0].placement.unwrap().valid);
}
#[test] fn build_then_shoot() {
    let mut s = builder(); arm(&mut s, 0, ItemKind::AssaultRifle); let ev = run(&mut s, 30, |_, t, i| { match t { 0 => { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true } 2 => { i[0].select_slot = Some(1); i[0].fire = true } _ => {} } });
    assert_eq!(placed(&ev), 1); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 1); assert_eq!(count(&ev, |e| matches!(e, E::PieceHit { .. })), 1); assert!(s.actors[0].build_piece.is_none());
}
#[test] fn edit_window_and_shoot_through() {
    let mut s = builder(); arm(&mut s, 0, ItemKind::AssaultRifle); s.actors[1].mv.pos = vec3(2.5, Y, -14.0);
    let ev = run(&mut s, 1, |_, _, i| { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true; }); assert_eq!(placed(&ev), 1); let id = *s.build.pieces.keys().next().unwrap(); run(&mut s, 30, |_, t, i| if t == 0 { i[0].select_slot = Some(1) });
    let quad = s.build.edit_cells(id)[4]; let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
    let ev = run(&mut s, 5, |s, t, i| { look_at(s, 0, mid, &mut i[0]); i[0].edit_pressed = t == 0 || t == 4; i[0].fire = t == 2; });
    assert_eq!((count(&ev, |e| matches!(e, E::EditStart { .. })), count(&ev, |e| matches!(e, E::EditSelect { .. })), count(&ev, |e| matches!(e, E::EditConfirm { .. }))), (1, 1, 1), "{ev:?}");
    assert_eq!(s.build.pieces[&id].mask, 1 << 4); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 0);
    let ev = run(&mut s, 1, |s, _, i| { look_at(s, 0, mid, &mut i[0]); i[0].fire = true; }); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 1, "can shoot the tick after confirming"); assert_eq!(count(&ev, |e| matches!(e, E::PieceHit { .. })), 0, "through the window");
    // re-enter through the open cell, reset with ADS, confirm
    run(&mut s, 5, |s, t, i| { look_at(s, 0, mid, &mut i[0]); i[0].edit_pressed = t == 0 || t == 4; i[0].ads = t == 2; }); assert_eq!(s.build.pieces[&id].mask, 0);
}
#[test] fn rocket_destroys_a_wall_and_loot_on_top_falls() {
    let mut s = builder(); s.actors[0].res = [0, 0, 100]; run(&mut s, 1, |_, _, i| { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true; }); run(&mut s, 60 * 16, |_, _, _| {}); arm(&mut s, 0, ItemKind::Launcher); s.actors[0].build_piece = None; s.actors[0].mv.pos.z += 12.0;
    let ev = run(&mut s, 60, |_, t, i| i[0].fire = t == 0); assert_eq!(count(&ev, |e| matches!(e, E::PieceDestroyed { .. })), 1); assert!(s.build.pieces.is_empty());
}
#[test] fn builds_fall_with_the_object_under_them() {
    let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("tree"), pos: vec3(2.5, Y, 2.5), rot: Quat::IDENTITY, scale: 1.4, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 60.0, yield_: 10 }), surface: Surface::Wood, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; for (i, z) in [(0, 12.0), (1, 200.0)] { s.actors[i].mv = pal_move::MoveState::spawn(vec3(2.5, Y, z), 0.0, MoveMode::Ground); } arm(&mut s, 0, ItemKind::AssaultRifle);
    // two floors held up by the tree alone, and a wall on the ground far enough away to stand by itself
    let mut put = |kind, cell, rot| s.build.place(&pal_build::Placement { key: pal_build::SlotKey { kind, cell, edge: 0 }, rot, valid: true }, Resource::Wood, 0, &mut s.phys).expect("placed");
    let f = [put(PieceKind::Floor, ivec3(0, 3, 0), 0), put(PieceKind::Floor, ivec3(1, 3, 0), 0)]; let alone = put(PieceKind::Wall, ivec3(6, 1, 0), 0);
    run(&mut s, 120, |_, _, _| {}); assert_eq!(s.build.pieces.len(), 3);
    let ev = run(&mut s, 180, |s, _, i| { look_at(s, 0, vec3(2.5, Y + 1.5, 2.5), &mut i[0]); i[0].fire = s.objects[0].alive; });
    assert!(!s.objects[0].alive); for id in f { assert!(!s.build.pieces.contains_key(&id)); assert_eq!(count(&ev, |e| matches!(e, E::PieceDestroyed { piece, .. } if *piece == id)), 1); } assert!(s.build.pieces.contains_key(&alone));
}
/// QA-015: a click lasts 60 to 150 ms. Aiming at one spot it builds one piece; holding on is turbo; turning during the click still builds the next side.
#[test] fn one_click_builds_one_piece() {
    for kind in [PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid] { for pitch in [-0.6, -0.3, 0.0, 0.3] { for yaw in [0.0, 0.6, 1.2] { for ticks in [1usize, 4, 7, 9] {
        let mut s = builder(); s.actors[0].mv.yaw = yaw; s.actors[0].mv.pitch = pitch; run(&mut s, 10, |_, t, i| if t == 0 { i[0].build_piece = Some(kind) }); let ev = run(&mut s, 40, |_, t, i| i[0].fire = t < ticks); assert!(placed(&ev) <= 1, "{kind:?} pitch {pitch} yaw {yaw}, {ticks} ticks: {}", placed(&ev));
        let ev = run(&mut s, 40, |_, t, i| i[0].fire = t < ticks || t >= 20 && t < 20 + ticks); assert!(placed(&ev) <= 2, "two clicks") } } } }
    let mut s = builder(); s.actors[0].mv.pitch = 0.3; run(&mut s, 10, |_, t, i| if t == 0 { i[0].build_piece = Some(PieceKind::Wall) }); assert!(placed(&run(&mut s, 60, |_, _, i| i[0].fire = true)) >= 2, "holding still builds on");
    let mut s = builder(); run(&mut s, 10, |_, t, i| if t == 0 { i[0].build_piece = Some(PieceKind::Wall) }); assert_eq!(placed(&run(&mut s, 9, |_, t, i| { i[0].yaw = if t < 4 { 0.0 } else { 1.5708 }; i[0].fire = true })), 2, "a flick within one click builds both sides");
}
/// The wall pushes back whoever stands close to its edge. On a slope the feet then sink below the height at which the target moves down a level (0.3 m under
/// the next one), and one click built that wall too: the 2001st of 2000 clicks in cover.rs.
#[test] fn a_wall_that_pushes_the_builder_is_still_one_piece() {
    let r = reg(); let (mut clicks, mut sank) = (0, 0); const FALL: f32 = 0.05;
    for mm in 0..12 { for edge in [0.32f32, 0.36, 0.40, 0.44] { for drift in [0.0f32, 0.008] { for ticks in [4usize, 6, 9] {
        let ground = |z: f32| 11.7 + mm as f32 * 0.001 - FALL * (z - edge); let mut w = world(&r, false); let hf = &mut w.terrain.hf; let n = hf.n; for j in 0..n { let y = ground(hf.origin.y + j as f32 * hf.spacing); hf.h[j * n..(j + 1) * n].fill(y) }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos.x = 300.0; let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(2.5, ground(edge), edge), 0.0, MoveMode::Ground); a.mv.grounded = true; a.res = [200; 3];
        run(&mut s, 12, |_, t, i| if t == 0 { i[0].build_piece = Some(PieceKind::Wall) }); let before = s.actors[0].placement.unwrap().key.cell.y;
        let ev = run(&mut s, 40, |_, t, i| { i[0].fire = t < ticks; i[0].yaw = drift * t.min(ticks) as f32 }); clicks += 1; sank += (s.actors[0].placement.unwrap().key.cell.y < before) as u32;
        assert_eq!(placed(&ev), 1, "{edge} m from the edge, {mm} mm above the limit, {ticks} ticks, drift {drift}: {:?}", s.build.pieces.values().map(|p| p.key).collect::<Vec<_>>());
    } } } }
    println!("{clicks} clicks, target one level lower afterwards in {sank}"); assert!(sank > 20, "the slope no longer shows the case: {sank} of {clicks}");
}
