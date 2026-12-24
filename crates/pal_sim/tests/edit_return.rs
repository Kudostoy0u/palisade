mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;

/// How an edit ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End { Cut, NoChange, WallGone, WalkedOff }
/// What came of it: (shots, clicks that built or were refused for the place, piece in hand) on the ticks after the edit is over.
fn play(piece: Option<PieceKind>, end: End, held: bool) -> (usize, usize, Option<PieceKind>) {
    let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(300., 0., 0.)]); s.actors[0].res = [500, 0, 0]; arm(&mut s, 0, ItemKind::AssaultRifle);
    run(&mut s, 1, |_, _, i| { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true; }); let id = *s.build.pieces.keys().next().expect("a wall");
    run(&mut s, 40, |_, t, i| if t == 1 { match piece { None => i[0].select_slot = Some(1), k => i[0].build_piece = k } });
    let q = s.build.edit_cells(id)[4]; let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    run(&mut s, 12, |s, t, i| { look_at(s, 0, mid, &mut i[0]); i[0].edit_pressed = t == 0; i[0].fire = end != End::NoChange && t >= 6; });
    assert_eq!(s.actors[0].edit.as_ref().map(|e| e.piece), Some(id), "the edit is open");
    match end {
        End::Cut | End::NoChange => { run(&mut s, 1, |s, _, i| { look_at(s, 0, mid, &mut i[0]); i[0].edit_pressed = true; i[0].fire = held; }); }
        End::WallGone => { let sim = &mut s; sim.build.damage(id, 1e6, &mut sim.phys); run(&mut s, 1, |s, _, i| { look_at(s, 0, mid, &mut i[0]); i[0].fire = held; }); }
        End::WalkedOff => { s.actors[0].mv.pos.z += 40.0; run(&mut s, 1, |_, _, i| i[0].fire = held); }
    }
    assert!(s.actors[0].edit.is_none(), "{end:?}: the edit is over"); let hand = s.actors[0].build_piece;
    let ev = if held { run(&mut s, 20, |_, _, i| i[0].fire = true) } else { run(&mut s, 3, |_, t, i| i[0].fire = t == 1) };
    let denied = count(&ev, |e| matches!(e, E::BuildDenied { .. })); if denied > 0 { println!("{piece:?} {end:?}: place refused {denied}") }
    (count(&ev, |e| matches!(e, E::Shot { .. })), count(&ev, |e| matches!(e, E::PiecePlaced { .. })) + denied, hand)
}
const ENDS: [End; 4] = [End::Cut, End::NoChange, End::WallGone, End::WalkedOff];

/// A gun before the edit is a gun after it, and the first click fires it.
#[test] fn gun_comes_back() { let bad: Vec<_> = ENDS.into_iter().map(|e| (e, play(None, e, false))).filter(|x| x.1 != (1, 0, None)).collect(); assert!(bad.is_empty(), "{bad:?}"); }
/// A piece before the edit is the same piece after it, and the first click builds it.
#[test] fn piece_comes_back() { let mut bad = vec![]; for k in [PieceKind::Ramp, PieceKind::Floor] { for e in ENDS { let r = play(Some(k), e, false); if r != (0, 1, Some(k)) { bad.push((k, e, r)) } } } assert!(bad.is_empty(), "{bad:?}"); }
/// The trigger still held from marking neither fires nor builds, however the edit ended.
#[test] fn held_trigger_does_nothing() { let mut bad = vec![]; for k in [None, Some(PieceKind::Ramp)] { for e in [End::Cut, End::WallGone, End::WalkedOff] { let r = play(k, e, true); if r.0 + r.1 > 0 { bad.push((k, e, r)) } } } assert!(bad.is_empty(), "{bad:?}"); }

/// One wall with an open edit session, begun with whatever `before` puts into the hand. Returns the middle of the wall as well.
fn editing(before: impl Fn(&mut InputFrame)) -> (Sim, Vec3) {
    let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(300., 0., 0.)]); s.actors[0].res = [500, 0, 0]; arm(&mut s, 0, ItemKind::AssaultRifle);
    run(&mut s, 1, |_, _, i| { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true; }); let id = *s.build.pieces.keys().next().expect("a wall");
    run(&mut s, 40, |_, t, i| if t == 1 { before(&mut i[0]) }); let q = s.build.edit_cells(id)[4]; let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    run(&mut s, 12, |s, t, i| { look_at(s, 0, mid, &mut i[0]); i[0].edit_pressed = t == 0; i[0].fire = (6..9).contains(&t); }); assert!(s.actors[0].edit.is_some(), "the edit is open"); (s, mid)
}
/// The pickaxe in hand before the edit is in hand after it, and the first click swings, however the edit ended.
#[test] fn pickaxe_comes_back() {
    for end in ENDS {
        let (mut s, mid) = editing(|i| i.select_slot = Some(0)); assert_eq!(s.actors[0].held(), Some(ItemKind::Pickaxe)); let id = s.actors[0].edit.as_ref().map_or(0, |e| e.piece);
        match end { End::Cut => {} End::NoChange => { run(&mut s, 1, |s, _, i| { look_at(s, 0, mid, &mut i[0]); i[0].ads = true; }); run(&mut s, 1, |s, _, i| look_at(s, 0, mid, &mut i[0])); } End::WallGone => { let sim = &mut s; sim.build.damage(id, 1e6, &mut sim.phys); } End::WalkedOff => s.actors[0].mv.pos.z += 40.0 }
        run(&mut s, 1, |_, _, i| i[0].edit_pressed = matches!(end, End::Cut | End::NoChange)); assert!(s.actors[0].edit.is_none(), "{end:?}: the edit is over");
        assert_eq!((s.actors[0].held(), s.actors[0].build_piece), (Some(ItemKind::Pickaxe), None), "{end:?}");
        let ev = run(&mut s, 3, |_, t, i| i[0].fire = t == 1); assert_eq!((count(&ev, |e| matches!(e, E::Swing { .. })), count(&ev, |e| matches!(e, E::PiecePlaced { .. }))), (1, 0), "{end:?}: {ev:?}");
    }
}
/// A key pressed during the edit wins over what was in the hand before: the edit closes uncut and the player holds what he asked for.
#[test] fn own_key_wins() {
    let hands: [(&str, fn(&mut InputFrame)); 3] = [("gun", |i| i.select_slot = Some(1)), ("pickaxe", |i| i.select_slot = Some(0)), ("ramp", |i| i.build_piece = Some(PieceKind::Ramp))];
    for (was, before) in hands { for (want, key) in [("gun", hands[0].1), ("pickaxe", hands[1].1), ("floor", |i: &mut InputFrame| i.build_piece = Some(PieceKind::Floor))] {
        let (mut s, _) = editing(before); let ev = run(&mut s, 45, |_, t, i| if t == 0 { key(&mut i[0]) }); let a = &s.actors[0]; let what = format!("{was} before, {want} pressed");
        assert!(a.edit.is_none(), "{what}: the edit is over"); assert!(s.build.pieces.values().all(|p| p.mask == 0) && count(&ev, |e| matches!(e, E::EditConfirm { .. })) == 0, "{what}: nothing was cut");
        let have = match (a.build_piece, a.held()) { (Some(PieceKind::Floor), _) => "floor", (None, Some(ItemKind::Pickaxe)) => "pickaxe", (None, Some(ItemKind::AssaultRifle)) => "gun", _ => "something else" }; assert_eq!(have, want, "{what}");
    } }
}
/// Two more keys that end an edit: leaving build mode closes it with the build mode, and the key of the gun in hand gives the gun back without a swap.
#[test] fn other_keys_end_an_edit() {
    for piece in [None, Some(PieceKind::Ramp)] { for toggle in [true, false] {
        let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(300., 0., 0.)]); s.actors[0].res = [500, 0, 0]; arm(&mut s, 0, ItemKind::AssaultRifle); run(&mut s, 1, |_, _, i| { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true; }); let id = *s.build.pieces.keys().next().expect("a wall");
        run(&mut s, 40, |_, t, i| if t == 1 { match piece { None => i[0].select_slot = Some(1), k => i[0].build_piece = k } }); let q = s.build.edit_cells(id)[4]; let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
        run(&mut s, 12, |s, t, i| { look_at(s, 0, mid, &mut i[0]); i[0].edit_pressed = t == 0; }); assert!(s.actors[0].edit.is_some());
        run(&mut s, 1, |_, _, i| if toggle { i[0].build_toggle = true } else { i[0].select_slot = Some(1) }); let a = &s.actors[0]; let why = format!("{piece:?}, build key {toggle}"); assert!(a.edit.is_none(), "{why}: still editing");
        assert_eq!(a.build_piece, if piece.is_none() && toggle { Some(PieceKind::Wall) } else { None }, "{why}");
        if piece.is_none() && !toggle { let ev = run(&mut s, 1, |_, _, i| i[0].fire = true); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 1, "{why}: ready at once") }
    } }
}
