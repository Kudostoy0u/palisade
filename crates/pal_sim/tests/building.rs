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
/// With `GROUND_WALLS` the level on open ground comes from the ground under the wall, not from the feet: the target must then stay where it is.
#[test] fn a_wall_that_pushes_the_builder_is_still_one_piece() {
    let r = reg(); let (mut clicks, mut sank, mut pushed) = (0, 0, 0); const FALL: f32 = 0.05;
    for mm in 0..12 { for edge in [0.32f32, 0.36, 0.40, 0.44] { for drift in [0.0f32, 0.008] { for ticks in [4usize, 6, 9] {
        let ground = |z: f32| 11.7 + mm as f32 * 0.001 - FALL * (z - edge); let mut w = world(&r, false); let hf = &mut w.terrain.hf; let n = hf.n; for j in 0..n { let y = ground(hf.origin.y + j as f32 * hf.spacing); hf.h[j * n..(j + 1) * n].fill(y) }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos.x = 300.0; let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(2.5, ground(edge), edge), 0.0, MoveMode::Ground); a.mv.grounded = true; a.res = [200; 3];
        run(&mut s, 12, |_, t, i| if t == 0 { i[0].build_piece = Some(PieceKind::Wall) }); let before = s.actors[0].placement.unwrap().key.cell.y; let stood = s.actors[0].mv.pos;
        let ev = run(&mut s, 40, |_, t, i| { i[0].fire = t < ticks; i[0].yaw = drift * t.min(ticks) as f32 }); clicks += 1; sank += (s.actors[0].placement.unwrap().key.cell.y < before) as u32; let m = s.actors[0].mv.pos - stood; pushed += (vec2(m.x, m.z).length() > 0.01) as u32;
        assert_eq!(placed(&ev), 1, "{edge} m from the edge, {mm} mm above the limit, {ticks} ticks, drift {drift}: {:?}", s.build.pieces.values().map(|p| p.key).collect::<Vec<_>>());
    } } } }
    println!("{clicks} clicks, the wall moved the builder in {pushed}, target one level lower afterwards in {sank}"); assert!(pushed >= 20, "the wall no longer pushes the builder: {pushed} of {clicks}"); 
    if pal_build::GROUND_WALLS { assert_eq!(sank, 0, "the level comes from the ground, so it must not follow the feet") } else { assert!(sank > 20, "the slope no longer shows the case: {sank} of {clicks}") }
}
/// The same push near the top of the builder's own ramp, where the level does not come from the ground. Tried 0.28 to 0.39 m before the top, up the ramp and to
/// the sides, on 24 December: the target never dropped a level during the click (0 of 84), so this proves one piece per click there, not the QA-045 repair itself.
#[test] fn a_wall_clicked_near_the_top_of_a_ramp_is_one_piece() {
    let (mut clicks, mut sank, mut none) = (0, 0, 0);
    for before_top in [0.28f32, 0.30, 0.32, 0.34, 0.36, 0.37, 0.39] { for yaw in [0.0f32, 0.5, 1.5708, -1.5708] { for ticks in [4usize, 6, 9] {
        let mut s = builder(); let ramp = pal_build::Placement { key: pal_build::SlotKey { kind: PieceKind::Ramp, cell: ivec3(0, (Y / 4.0).round() as i32, 0), edge: 0 }, rot: 0, valid: true }; let foot = (Y / 4.0).round() * 4.0; s.build.place(&ramp, Resource::Wood, 0, &mut s.phys).expect("placed");
        let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(2.5, foot + 4.0 - before_top * 0.8 + 0.08, before_top), yaw, MoveMode::Ground); a.mv.grounded = true; run(&mut s, 12, |_, t, i| { i[0].yaw = yaw; if t == 0 { i[0].build_piece = Some(PieceKind::Wall) } });
        let Some(before) = s.actors[0].placement.map(|p| p.key.cell.y) else { none += 1; continue }; let ev = run(&mut s, 40, |_, t, i| { i[0].yaw = yaw; i[0].fire = t < ticks }); clicks += 1; sank += s.actors[0].placement.is_some_and(|p| p.key.cell.y < before) as u32;
        assert!(placed(&ev) <= 1, "{before_top} m before the top, yaw {yaw}, {ticks} ticks: {:?}", s.build.pieces.values().map(|p| p.key).collect::<Vec<_>>());
    } } }
    println!("on a ramp: {clicks} clicks, no target {none}, target one level lower afterwards in {sank}"); assert!(clicks > 40);
}
/// What a bot left behind goes without a word when nobody is near for a while; what a person built stays, and so does a bot's wall that he has changed.
#[test] fn a_bots_wall_goes_quietly_and_a_persons_stays() {
    for changed in [false, true] { let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(42.5, 0., 2.5)]); for a in &mut s.actors { a.res = [200, 0, 0] }
        let ev = run(&mut s, 1, |_, _, i| for i in i { i.build_piece = Some(PieceKind::Wall); i.fire = true }); assert_eq!(placed(&ev), 2);
        let of = |s: &Sim, who: ActorId| s.build.pieces.values().find(|p| p.owner == who).map(|p| (p.id, p.kept)); let ((mine, true), (his, false)) = (of(&s, 0).unwrap(), of(&s, 1).unwrap()) else { panic!("a person's wall is kept, a bot's is not") };
        if changed { s.actors[0].edit = Some(EditSession { piece: his, mask: 0b010_010, drag: None, hover: None }); let (at, me) = (s.actors[1].mv.pos, &mut s.actors[0]); me.mv.pos = at + Vec3::X; run(&mut s, 1, |_, _, _| {}); run(&mut s, 2, |_, t, i| i[0].edit_pressed = t == 0); assert_eq!(s.build.pieces[&his].mask, 0b010_010, "not edited"); }
        let top = s.build.bounds(his).map(|(c, h)| c + Vec3::Y * h.y).unwrap(); let loot = s.spawn_pickup(Stack::new(ItemKind::AmmoLight, Rarity::Common, 10), top + Vec3::Y * 0.3, Vec3::ZERO); run(&mut s, 60, |_, _, _| {});
        for (k, a) in s.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(vec3(300.0, top.y, k as f32 * 20.0), 0.0, MoveMode::Ground) }
        let ev = run(&mut s, 60 * 66, |_, _, _| {}); assert_eq!(count(&ev, |e| matches!(e, E::PieceDestroyed { .. })), 0, "it is told to nobody"); assert!(s.build.pieces.contains_key(&mine)); assert_eq!(s.build.pieces.contains_key(&his), changed);
        if !changed { let p = s.pickups.iter().find(|p| p.id == loot).unwrap(); assert!(p.pos.y < top.y - 2.0, "loot hangs at {} where the wall was {}", p.pos.y, top.y) } }
}
