//! The path from device events to `InputFrame`.
use crate::{actions::*, input::*, keys::*, pads::*, prefs::*, rumble::Rumble};
use glam::*;
use pal_core::{InputFrame, PieceKind};
use std::time::{Duration, Instant};

const CX: Context = Context { building: false, editing: false, turbo: true, near: false, crouched: false, auto_crouch: false, driving: false, scoped: false };
const BUILD: Context = Context { building: true, ..CX }; const EDIT: Context = Context { editing: true, building: true, ..CX };
fn k(s: &str) -> Btn { Btn::parse(s).unwrap() } fn p(b: PadBtn) -> Btn { Btn::Pad(b) }
fn tap(i: &mut Input, b: Btn) { i.button(b, true); i.button(b, false) }
fn t(i: &mut Input, cx: Context) -> InputFrame { i.tick(0.0, 0.0, Gate::Full, cx) }

// ---- kept from pal_app/src/input.rs ----
#[test] fn click_between_ticks_fires_once() { let mut i = Input::new(); tap(&mut i, k("Mouse1")); i.end_frame(); let a = t(&mut i, CX); assert!(a.fire && a.fire_pressed); let c = t(&mut i, CX); assert!(!c.fire && !c.fire_pressed) }
#[test] fn double_click_in_one_tick_is_two() { let mut i = Input::new(); for _ in 0..2 { tap(&mut i, k("Mouse1")) } assert!((0..2).all(|_| t(&mut i, CX).fire_pressed)); assert!(!t(&mut i, CX).fire_pressed) }
#[test] fn repeat_and_focus_loss() { let mut i = Input::new(); let w = k("KeyW"); i.button(w, true); i.button(w, true); assert_eq!(t(&mut i, CX).mv.y, 1.0); assert_eq!(t(&mut i, CX).mv.y, 1.0); i.release_all(); i.button(w, false); assert_eq!(t(&mut i, CX).mv.y, 0.0) }
#[test] fn shared_buttons_follow_context() { let mut i = Input::new(); let r = k("KeyR"); i.button(r, true); let f = t(&mut i, CX); assert!(f.reload_pressed && !f.rotate_pressed); i.button(r, false); i.button(r, true); let f = t(&mut i, BUILD); assert!(!f.reload_pressed && f.rotate_pressed) }
#[test] fn slot_order_and_two_keys_one_action() {
    let mut i = Input::new(); i.button(k("Digit3"), true); i.button(k("Digit1"), true); assert_eq!(t(&mut i, CX).select_slot, Some(3)); assert_eq!(t(&mut i, CX).select_slot, Some(1)); assert_eq!(t(&mut i, CX).select_slot, None);
    i.button(k("KeyW"), true); i.button(k("ArrowUp"), true); i.button(k("KeyW"), false); assert_eq!(t(&mut i, CX).mv.y, 1.0)
}

// ---- short presses, order, latency ----
#[test] fn every_short_press_acts_in_the_next_tick() {
    for a in ACTS.iter().filter(|a| a.layers(Device::Keys) & 15 != 0) { for b in Bindings::default().on(*a, Device::Keys) { for cx in [CX, Context { near: true, ..CX }, BUILD, EDIT] {
        let mut i = Input::new(); let quiet = format!("{:?}", t(&mut i, cx)); tap(&mut i, b); let hit = i.hit(*a); i.end_frame(); let f = t(&mut i, cx); let ui = matches!(a, Act::Map | Act::Inventory | Act::Menu | Act::Fullscreen | Act::Perf | Act::Screenshot);
        let l = if cx.editing { crate::layer::EDIT } else if cx.building { crate::layer::BUILD } else if cx.near { crate::layer::NEAR } else { crate::layer::FIGHT };
        if Bindings::default().resolve(b, l).has(*a) { assert!(hit); assert!(ui || format!("{f:?}") != quiet, "{a:?} on {b:?} did nothing in {cx:?}"); assert_eq!(i.latency.deferred, 0) } } } }
}
#[test] fn no_press_is_lost_or_doubled_at_any_frame_rate() {
    let mut r = pal_core::math::Rng::new(5);
    for ticks_per_frame in [0.3f32, 1.0, 2.6] { let mut i = Input::new(); let (mut sent, mut got, mut acc) = (0, 0, 0.0); let run = |i: &mut Input, got: &mut u32| *got += t(i, CX).jump_pressed as u32;
        for _ in 0..4000 { if r.chance(0.15) { tap(&mut i, k("Space")); sent += 1 } acc += ticks_per_frame; while acc >= 1.0 { acc -= 1.0; run(&mut i, &mut got) } i.end_frame() } for _ in 0..4 { run(&mut i, &mut got) }
        // At 0.3 ticks per frame three taps can fall between two ticks; only two are kept, on purpose.
        if ticks_per_frame >= 1.0 { assert_eq!(sent, got) } else { assert!(got <= sent && got as f32 > sent as f32 * 0.95, "{got}/{sent}") } }
}
#[test] fn mode_change_then_meaning() {
    // B, then right mouse, within one tick: the click changes the material of the build mode just entered; it does not aim.
    let mut i = Input::new(); tap(&mut i, k("KeyB")); tap(&mut i, k("Mouse2")); let f = t(&mut i, CX); assert!(f.build_toggle && !f.ads && !f.cycle_material); let f = t(&mut i, BUILD); assert!(f.cycle_material && !f.ads);
    // The same on a pad: East, then the right trigger, is a ramp and not a shot.
    let mut i = Input::new(); tap(&mut i, p(PadBtn::East)); tap(&mut i, p(PadBtn::R2)); let f = t(&mut i, CX); assert!(f.build_toggle && !f.fire); let f = t(&mut i, BUILD); assert_eq!(f.build_piece, Some(PieceKind::Ramp)); assert!(f.fire && f.fire_pressed);
}
#[test] fn added_latency_is_zero_ticks() {
    let mut i = Input::new(); let n = 200_000; let t0 = Instant::now(); let mut late = 0;
    for j in 0..n { i.button(k("Mouse1"), true); let f = t(&mut i, CX); late += !f.fire_pressed as u32; i.button(k("Mouse1"), false); if j % 7 == 0 { t(&mut i, CX); } i.end_frame() }
    let us = t0.elapsed().as_secs_f64() * 1e6 / n as f64; println!("press -> InputFrame: 0 ticks late in {n} presses; {us:.2} us of work per press and tick; mean wait {:.4} ms", i.latency.total_ms / i.latency.presses as f64); assert_eq!((late, i.latency.deferred, i.latency.presses), (0, 0, n)); assert!(us < 100.0);
}
#[test] fn stall_does_not_replay_old_clicks() { let mut i = Input::new(); for _ in 0..30 { tap(&mut i, k("Mouse1")) } assert_eq!((0..40).filter(|_| t(&mut i, CX).fire_pressed).count(), 2) }

// ---- look ----
#[test] fn mouse_is_exact() {
    let mut i = Input::new(); let (mut a, mut n) = (0.0f64, 0.0f64); let mut r = pal_core::math::Rng::new(2);
    for _ in 0..200_000 { let d = r.range(-0.4, 0.6) as f64; n += d; i.motion(d, 0.0); if r.chance(0.3) { a += i.look(1.0 / 60.0, &LookCx::default()).x as f64 } } a += i.look(0.0, &LookCx::default()).x as f64;
    assert!((a + n * 0.0021).abs() < 1e-4, "{a} {}", -n * 0.0021); i.motion(f64::NAN, 1.0); assert_eq!(i.look(0.1, &LookCx::default()), Vec2::ZERO);
}
#[test] fn mouse_speed_matches_the_old_formula_and_new_options() {
    let mut pr = Prefs::default(); pr.base.sens = 1.5; pr.base.ads_sens = 0.7; pr.base.scope_sens = 0.4; pr.base.build_sens = 2.0; let mut i = Input::with(pr.clone()); let mut go = |cx: LookCx| { i.motion(10.0, 10.0); i.look(0.016, &cx) }; let old = |ads: f32, zoom: f32, s: f32| 10.0 * 0.0021 * 1.5 * pal_core::math::lerp(1.0, s * zoom.clamp(0.2, 1.0) / 0.78, ads);
    for (cx, w) in [(LookCx::default(), old(0.0, 0.78, 0.7)), (LookCx { ads: 1.0, zoom: 0.7, ..Default::default() }, old(1.0, 0.7, 0.7)), (LookCx { ads: 0.5, ..Default::default() }, old(0.5, 0.78, 0.7)), (LookCx { ads: 1.0, zoom: 0.28, scoped: true, ..Default::default() }, old(1.0, 0.28, 0.4)), (LookCx { building: true, ..Default::default() }, 10.0 * 0.0021 * 3.0)] { let d = go(cx); assert!((d.x + w).abs() < 1e-6 && (d.y + w).abs() < 1e-6, "{d} {w}") }
}
#[test] fn stick_look_is_frame_rate_independent_and_never_moves_alone() {
    let run = |hz: f32| { let mut i = Input::new(); i.sticks(Vec2::ZERO, vec2(0.7, 0.3), Family::Letters); let mut d = Vec2::ZERO; for _ in 0..hz as u32 { d += i.look(1.0 / hz, &LookCx::default()) } d }; let (a, b) = (run(30.0), run(120.0)); assert!((a - b).length() < 0.01 && a.x < -0.3 && a.y > 0.05, "{a} {b}");
    let mut i = Input::new(); i.sticks(vec2(0.05, 0.0), vec2(0.06, -0.07), Family::Letters); for s in [1.0, 0.4, f32::NAN] { assert_eq!(i.look(0.016, &LookCx { slow: s, ..Default::default() }), Vec2::ZERO, "a resting stick stays at rest, aim help or not") } assert_eq!(i.stick_turn(), Vec2::ZERO);
    // Slowing scales the stick, never the mouse.
    let mut i = Input::new(); i.motion(10.0, 0.0); let a = i.look(0.016, &LookCx { slow: 0.4, ..Default::default() }); assert!((a.x + 0.021).abs() < 1e-6); i.sticks(Vec2::ZERO, vec2(0.6, 0.0), Family::Letters); for _ in 0..60 { i.look(0.016, &LookCx::default()); } let f = i.look(0.016, &LookCx::default()).x; for _ in 0..60 { i.look(0.016, &LookCx { slow: 0.4, ..Default::default() }); } let s = i.look(0.016, &LookCx { slow: 0.4, ..Default::default() }).x; assert!((s / f - 0.4).abs() < 0.01, "{}", s / f);
}
#[test] fn a_stall_does_not_whip_the_view() { let mut i = Input::new(); i.sticks(Vec2::ZERO, Vec2::X, Family::Letters); assert!(i.look(3.0, &LookCx::default()).x.abs() < 0.3) }

// ---- hold and toggle ----
#[test]
fn default_run_never_boosts() {
    let mut i = Input::with(Prefs::default());
    i.button(k("KeyW"), true);
    assert!(t(&mut i,CX).sprint);
    assert!(!t(&mut i, Context {driving:true,..CX}).sprint);
}
fn modes(pad: bool, f: impl Fn(&mut Modes)) -> Input { let mut p = Prefs::default(); p.run_default = false; f(if pad { &mut p.pad_modes } else { &mut p.key_modes }); Input::with(p) }
#[test] fn aim_toggle() { let mut i = modes(false, |m| m.aim = true); let r = k("Mouse2"); tap(&mut i, r); assert!(t(&mut i, CX).ads); assert!((0..5).all(|_| t(&mut i, CX).ads)); tap(&mut i, r); assert!(!t(&mut i, CX).ads); tap(&mut i, r); assert!(t(&mut i, CX).ads); tap(&mut i, k("Digit2")); assert!(!t(&mut i, CX).ads, "another item ends aiming"); tap(&mut i, r); t(&mut i, CX); i.drop_edges(); assert!(!t(&mut i, CX).ads) }
#[test] fn sprint_toggle_ends_with_the_run() { let mut i = modes(false, |m| m.sprint = true); i.button(k("KeyW"), true); tap(&mut i, k("ShiftLeft")); assert!((0..30).all(|_| t(&mut i, CX).sprint)); i.button(k("KeyW"), false); let n = (0..30).filter(|_| t(&mut i, CX).sprint).count(); assert!(n < 12, "{n}"); i.button(k("KeyW"), true); assert!(!t(&mut i, CX).sprint) }
#[test] fn crouch_hold_uses_the_same_single_press() {
    let mut i = modes(false, |m| m.crouch = false); let c = k("KeyC"); let mut crouched = false; let mut n = 0; let mut run = |i: &mut Input, ticks: u32| { for _ in 0..ticks { let f = t(i, Context { crouched, ..CX }); if f.crouch_pressed { crouched = !crouched; n += 1 } } crouched };
    i.button(c, true); assert!(run(&mut i, 20)); i.button(c, false); assert!(!run(&mut i, 20)); tap(&mut i, c); assert!(!run(&mut i, 3), "a tap ducks for a tick and stands again"); assert_eq!(n, 4);
    // Under a low ceiling the body stays down by itself; pressing keeps it down when leaving.
    i.button(c, true); assert!(t(&mut i, Context { crouched: true, auto_crouch: true, ..CX }).crouch_pressed);
}
#[test] fn edit_hold_and_release_options() {
    let mut i = modes(false, |m| m.edit = false); let g = k("KeyG"); i.button(g, true); assert!(t(&mut i, BUILD).edit_pressed); assert!((0..5).all(|_| !t(&mut i, EDIT).edit_pressed)); i.button(g, false); assert!(t(&mut i, EDIT).edit_pressed); assert!(!t(&mut i, BUILD).edit_pressed);
    tap(&mut i, g); assert!(t(&mut i, BUILD).edit_pressed); assert!(t(&mut i, EDIT).edit_pressed, "a short tap opens and confirms"); i.button(g, true); t(&mut i, BUILD); i.button(g, false); assert!(!t(&mut i, BUILD).edit_pressed, "nothing opened, nothing to confirm");
    let mut p = Prefs::default(); p.edit_release = true; let mut i = Input::with(p); i.button(k("Mouse1"), true); let f = t(&mut i, EDIT); assert!(f.fire && !f.edit_pressed); assert!(!t(&mut i, EDIT).edit_pressed); i.button(k("Mouse1"), false); let f = t(&mut i, EDIT); assert!(f.edit_pressed && !f.fire); assert!(!t(&mut i, BUILD).edit_pressed);
}

// ---- pad ----
#[test] fn pad_builds_with_one_press_per_piece() {
    let mut i = Input::new(); i.button(p(PadBtn::R2), true); let f = t(&mut i, BUILD); assert!(f.build_piece == Some(PieceKind::Ramp) && f.fire && f.fire_pressed); let f = t(&mut i, BUILD); assert!(f.fire && !f.fire_pressed && f.build_piece.is_none(), "held keeps placing");
    // Wall while the ramp stays held, then back to ramps when the wall is let go: run up a slope and cover it.
    i.button(p(PadBtn::L2), true); let f = t(&mut i, BUILD); assert!(f.build_piece == Some(PieceKind::Wall) && f.fire_pressed && !f.ads); i.button(p(PadBtn::L2), false); let f = t(&mut i, BUILD); assert!(f.build_piece == Some(PieceKind::Ramp) && f.fire);
    // Leaving build mode with the trigger down must not shoot.
    let f = t(&mut i, CX); assert!(!f.fire && !f.fire_pressed); i.button(p(PadBtn::R2), false); i.button(p(PadBtn::R2), true); assert!(t(&mut i, CX).fire);
    let mut i = Input::new(); i.button(p(PadBtn::R2), true); t(&mut i, Context { turbo: false, ..BUILD }); assert!(!t(&mut i, Context { turbo: false, ..BUILD }).fire, "one piece per press when that is asked for");
    let mut i = Input::new(); tap(&mut i, k("KeyX")); let f = t(&mut i, CX); assert!(f.build_piece == Some(PieceKind::Ramp) && !f.fire, "keys choose only, by default");
}
#[test] fn pad_west_picks_up_or_reloads() { let mut i = Input::new(); let w = p(PadBtn::West); i.button(w, true); let f = t(&mut i, Context { near: true, ..CX }); assert!(f.use_pressed && f.use_held && !f.reload_pressed); let f = t(&mut i, CX); assert!(!f.reload_pressed, "opening something never turns into a reload"); i.button(w, false); tap(&mut i, w); let f = t(&mut i, CX); assert!(f.reload_pressed && !f.use_pressed) }
#[test] fn pad_walks_analog_and_drives_with_triggers() {
    let mut i = Input::new(); i.sticks(vec2(0.0, 0.5), Vec2::ZERO, Family::Shapes); let f = t(&mut i, CX); assert!(f.mv.y > 0.3 && f.mv.y < 0.7 && f.mv.x == 0.0); assert_eq!(i.using(), Using::Pad(Family::Shapes)); i.sticks(vec2(0.9, 0.9), Vec2::ZERO, Family::Shapes); assert!(t(&mut i, CX).mv.length() < 1.0001);
    let drive = Context { driving: true, ..CX }; i.sticks(vec2(-1.0, 0.0), Vec2::ZERO, Family::Shapes); i.button(p(PadBtn::R2), true); i.triggers(0.0, 0.6); let f = t(&mut i, drive); assert!(!f.fire && f.mv.y > 0.4 && f.mv.x < -0.7, "{:?}", f.mv); i.button(p(PadBtn::R2), false); i.sticks(Vec2::ZERO, Vec2::ZERO, Family::Shapes); i.button(p(PadBtn::L2), true); i.triggers(1.0, 0.0); assert!(t(&mut i, drive).mv.y < -0.9); i.sticks(Vec2::X, Vec2::ZERO, Family::Shapes); let f = t(&mut i, drive); assert!(f.mv.x > 0.95 && f.mv.y < -0.95, "full lock keeps the full pedal: {}", f.mv);
    let mut i = Input::new(); i.button(k("KeyW"), true); assert_eq!(t(&mut i, drive).mv.y, 1.0); tap(&mut i, k("KeyE")); assert!(t(&mut i, drive).use_pressed);
}
fn hub() -> (Pads, Scripted, Input) { let s = Scripted::default(); (Pads::with(Box::new(s.clone())), s, Input::new()) }
fn info(id: u32, family: Family) -> PadEvent { PadEvent::Connected(PadInfo { id, name: format!("Pad {id}"), family, rumble: true }) }
fn b(pad: u32, btn: PadBtn, value: f32) -> PadEvent { PadEvent::Button { pad, btn, value, pressed: value > 0.5, at: Instant::now() } }
#[test] fn hot_plug_and_several_pads() {
    let (mut h, s, mut i) = hub(); assert!(h.update(&mut i, 0.016).is_empty() && h.active().is_none()); s.push(info(1, Family::Letters)); s.push(info(2, Family::Shapes)); assert_eq!(h.update(&mut i, 0.016), [PadNotice::Connected("Pad 1".into()), PadNotice::Connected("Pad 2".into())]); assert!(h.active().is_none(), "lying on the table is not in use");
    s.push(b(2, PadBtn::South, 1.0)); h.update(&mut i, 0.016); assert_eq!(h.active().unwrap().id, 2); assert!(t(&mut i, CX).jump_pressed); assert_eq!(i.using(), Using::Pad(Family::Shapes));
    // The other pad takes over; nothing of the first stays pressed.
    s.push(b(1, PadBtn::R2, 0.9)); h.update(&mut i, 0.016); let f = t(&mut i, CX); assert!(f.fire && !f.jump); assert_eq!(h.active().unwrap().id, 1);
    s.push(PadEvent::Sticks { pad: 1, left: vec2(0.0, 1.0), right: Vec2::ZERO }); h.update(&mut i, 0.016); assert!(t(&mut i, CX).mv.y > 0.9); s.push(PadEvent::Disconnected(1)); assert_eq!(h.update(&mut i, 0.016), [PadNotice::Disconnected { name: "Pad 1".into(), in_use: true }]); let f = t(&mut i, CX); assert!(!f.fire && f.mv == Vec2::ZERO, "unplugged pads do not keep running");
    i.button(k("KeyW"), true); s.push(PadEvent::Disconnected(2)); assert_eq!(h.update(&mut i, 0.016), [PadNotice::Disconnected { name: "Pad 2".into(), in_use: false }]); s.push(b(2, PadBtn::South, 1.0)); s.push(PadEvent::Disconnected(77)); assert!(h.update(&mut i, 0.016).is_empty() && !t(&mut i, CX).jump_pressed);
}
#[test] fn pad_press_shorter_than_a_frame() { let (mut h, s, mut i) = hub(); s.push(info(1, Family::Letters)); for v in [1.0, 0.0] { s.push(b(1, PadBtn::South, v)) } for v in [0.2, 0.7, 0.9, 0.3, 0.0] { s.push(b(1, PadBtn::R2, v)) } h.update(&mut i, 0.016); i.end_frame(); let f = t(&mut i, CX); assert!(f.jump_pressed && f.fire_pressed && f.fire); let f = t(&mut i, CX); assert!(!f.jump && !f.fire) }
#[test] fn rumble_goes_to_the_pad_in_hand() { let (mut h, s, mut i) = hub(); s.push(info(1, Family::Letters)); h.update(&mut i, 0.0); let r = Rumble { low: 0.5, high: 0.5, secs: 0.1 }; h.rumble(r, &i); assert!(s.shaken.lock().unwrap().is_empty()); s.push(b(1, PadBtn::South, 1.0)); h.update(&mut i, 0.0); h.rumble(r, &i); assert_eq!(s.shaken.lock().unwrap().len(), 1); i.button(k("KeyW"), true); h.update(&mut i, 1.0); h.rumble(r, &i); assert_eq!(s.shaken.lock().unwrap().len(), 1, "a pad on the desk stays quiet while the keyboard plays"); }

// ---- screens ----
#[test] fn what_opens_a_screen_also_closes_it() {
    for a in [Act::Map, Act::Inventory, Act::Menu, Act::Perf, Act::Fullscreen, Act::Screenshot] { for d in [Device::Keys, Device::Pad] { for b in Bindings::default().on(a, d).collect::<Vec<_>>() { for menu in [false, true] {
        // The one exception: D-pad up opens the backpack but moves the focus inside it; Back closes it, so the host must listen to `MenuFrame::back`.
        if menu && b == p(PadBtn::Up) { let mut i = Input::new(); i.in_menu = true; tap(&mut i, p(PadBtn::East)); assert!(i.menu(0.016).back); continue }
        let mut i = Input::new(); i.in_menu = menu; tap(&mut i, b); assert!(i.hit(a), "{a:?} on {b:?}, menu {menu}"); if menu { let m = i.menu(0.016); assert!(m.nav == IVec2::ZERO && !m.accept && m.tab == 0, "{a:?} on {b:?} also steers the menu: {m:?}") } } } } }
}
#[test] fn screen_changes_leak_nothing() {
    let mut i = Input::new(); i.button(k("KeyW"), true); i.button(k("Mouse1"), true); i.button(p(PadBtn::South), true); i.drop_edges(); let f = t(&mut i, CX); assert_eq!(f.mv.y, 1.0); assert!(!f.fire && !f.jump, "the click that closed the menu does not shoot"); i.button(k("Mouse1"), false); i.button(k("Mouse1"), true); assert!(t(&mut i, CX).fire);
    let mut i = Input::new(); i.tick(0.0, 0.0, Gate::None, CX); i.button(k("KeyW"), true); i.button(k("Mouse1"), true); i.tick(0.0, 0.0, Gate::None, CX); let f = t(&mut i, CX); assert!(f.mv.y == 1.0 && !f.fire_pressed);
    // Map open: feet move, hands do not, and the pad steers the map instead of the feet.
    let mut i = Input::new(); i.in_menu = true; i.button(k("KeyW"), true); i.button(k("Mouse1"), true); i.button(p(PadBtn::South), true); i.sticks(Vec2::X, Vec2::ZERO, Family::Letters); let f = i.tick(0.0, 0.0, Gate::MoveOnly, CX); assert_eq!(f.mv, Vec2::Y); assert!(!f.fire && !f.jump); let m = i.menu(0.016); assert!(m.accept && m.pointer.x > 0.9); i.end_frame(); assert!(!i.menu(0.016).accept);
}
#[test] fn menu_focus_repeats() {
    let mut i = Input::new(); i.in_menu = true; let steps = |i: &mut Input, secs: f32| { let mut n = IVec2::ZERO; for _ in 0..(secs * 60.0) as u32 { n += i.menu(1.0 / 60.0).nav; i.end_frame() } n };
    i.button(p(PadBtn::Down), true); assert_eq!(steps(&mut i, 0.3), IVec2::Y); let n = steps(&mut i, 0.5).y; assert!((4..=7).contains(&n), "{n}"); i.button(p(PadBtn::Down), false); assert_eq!(steps(&mut i, 0.5), IVec2::ZERO); tap(&mut i, k("ArrowRight")); assert_eq!(steps(&mut i, 0.5), IVec2::X, "a tap is one step");
    i.sticks(vec2(0.1, 0.8), Vec2::ZERO, Family::Letters); assert_eq!(steps(&mut i, 0.2), -IVec2::Y); i.sticks(vec2(0.1, 0.45), Vec2::ZERO, Family::Letters); assert!(steps(&mut i, 0.1).y == 0 && i.menu(0.0).nav == IVec2::ZERO); i.sticks(Vec2::ZERO, Vec2::ZERO, Family::Letters); steps(&mut i, 0.1);
    tap(&mut i, p(PadBtn::R1)); let m = i.menu(0.016); assert_eq!((m.tab, m.back), (1, false)); i.end_frame(); tap(&mut i, k("Escape")); assert!(i.menu(0.016).back && i.hit(Act::Menu)); i.in_menu = false; assert_eq!(i.menu(0.016), MenuFrame::default());
}
#[test] fn capture_for_rebinding() {
    let mut i = Input::new(); i.in_menu = true; i.begin_capture(Act::Jump, Device::Keys, 1); i.button(p(PadBtn::South), true); assert_eq!(i.take_capture(), None, "waits for the right device"); tap(&mut i, k("KeyJ")); assert_eq!(i.take_capture(), Some(Captured::Button { act: Act::Jump, slot: 1, btn: k("KeyJ") })); assert!(i.capturing().is_none() && !i.menu(0.0).accept, "a captured button does nothing else");
    i.begin_capture(Act::Jump, Device::Pad, 0); tap(&mut i, k("Escape")); assert_eq!(i.take_capture(), Some(Captured::Cancelled)); i.begin_capture(Act::NextItem, Device::Keys, 0); i.wheel(1.2); assert_eq!(i.take_capture(), Some(Captured::Button { act: Act::NextItem, slot: 0, btn: Btn::WheelUp }));
}
#[test] fn automation_presses_actions() { let mut i = Input::new(); i.press(Act::Forward); i.press(Act::Reload); let f = t(&mut i, CX); assert!(f.mv.y == 1.0 && f.reload_pressed); assert_eq!(t(&mut i, CX).mv.y, 1.0); i.press(Act::Perf); assert!(i.hit(Act::Perf)); i.release(Act::Forward); assert_eq!(t(&mut i, CX).mv.y, 0.0); assert_eq!(i.using(), Using::Keys) }
#[test] fn wheel_keeps_fractions() { let mut i = Input::new(); for _ in 0..5 { i.wheel(-0.25) } assert_eq!(t(&mut i, CX).slot_delta, 1); assert_eq!(t(&mut i, CX).slot_delta, 0); i.wheel(f32::NAN); i.wheel(1.0); assert_eq!(t(&mut i, CX).slot_delta, -1) }
#[test] fn prompts_follow_the_device() { let mut i = Input::new(); i.pad_button(PadBtn::South, true, Instant::now(), Family::Mirrored); assert_eq!(i.using(), Using::Pad(Family::Mirrored)); i.motion(1.0, 1.0); assert_eq!(i.using().device(), Device::Pad, "a nudged desk does not flip the prompts"); i.motion(20.0, 0.0); assert_eq!(i.using(), Using::Keys) }
#[test] fn latency_is_measured() { let mut i = Input::new(); i.button_at(k("Space"), true, Instant::now() - Duration::from_millis(8)); t(&mut i, CX); assert!(i.latency.presses == 1 && i.latency.worst_ms >= 8.0 && i.latency.worst_ms < 200.0) }
#[test] fn random_noise_never_panics_and_ends_released() {
    let mut r = pal_core::math::Rng::new(77); let mut i = Input::new(); let all: Vec<Btn> = Key::all().map(Btn::Key).chain((1..8).map(Btn::Mouse)).chain(PadBtn::ALL.map(Btn::Pad)).collect();
    for _ in 0..60_000 { let b = *r.pick(&all); i.button(b, r.chance(0.5)); if r.chance(0.02) { i.drop_edges() } if r.chance(0.01) { i.release_all() } i.in_menu = r.chance(0.1); i.sticks(vec2(r.range(-1.2, 1.2), r.range(-1.2, 1.2)), Vec2::ZERO, Family::Letters);
        if r.chance(0.4) { let cx = Context { building: r.chance(0.4), editing: r.chance(0.2), turbo: r.chance(0.8), near: r.chance(0.3), crouched: r.chance(0.3), auto_crouch: false, driving: r.chance(0.1), scoped: false }; let f = i.tick(0.0, 0.0, *r.pick(&[Gate::Full, Gate::MoveOnly, Gate::None]), cx); assert!(f.mv.is_finite() && if cx.driving { f.mv.abs().max_element() <= 1.0 } else { f.mv.length() < 1.0001 }) } i.menu(0.016); if r.chance(0.5) { i.end_frame() } }
    i.release_all(); i.in_menu = false; for _ in 0..3 { t(&mut i, CX); } assert_eq!(format!("{:?}", t(&mut i, CX)), format!("{:?}", InputFrame::default()));
}
#[test] fn sprint_and_wheel_change_the_step_of_a_scope() {
    let scope = Context { scoped: true, ..CX };
    for toggle in [false, true] {
        let mut pr = Prefs::default(); if toggle { pr.key_modes.sprint = true; pr.key_modes.aim = true }
        let mut i = Input::with(pr); if toggle { i.press(Act::Ads); assert!(t(&mut i, CX).ads); i.release(Act::Ads) }
        i.press(Act::Sprint); let f = t(&mut i, scope); assert!(!f.sprint && f.ads == toggle, "Sprint neither runs nor lowers the gun"); assert_eq!((i.take_zoom(), i.take_zoom()), (Some(Zoom::Other), None));
        assert!(!t(&mut i, scope).sprint); assert_eq!(i.take_zoom(), None, "holding it is not a second press"); i.release(Act::Sprint);
        i.wheel(1.0); assert_eq!((t(&mut i, scope).slot_delta, i.take_zoom()), (0, Some(Zoom::Closer))); i.wheel(-1.0); assert_eq!((t(&mut i, scope).slot_delta, i.take_zoom()), (0, Some(Zoom::Back)));
        i.press(Act::NextItem); assert_eq!((t(&mut i, scope).slot_delta, i.take_zoom()), (1, None), "a button for the next item still works"); i.release(Act::NextItem);
        i.wheel(-1.0); assert_eq!((t(&mut i, CX).slot_delta, i.take_zoom()), (1, None), "without a scope all is as before");
    }
}

#[test]
fn sprint_tap_crouches_and_hold_requests_one_slide() {
    let mut i = Input::with(Prefs::default());
    let ctrl = k("ControlLeft");
    i.button(k("KeyW"), true);
    assert!(t(&mut i,CX).sprint);
    i.button(ctrl,true);
    for _ in 0..5 { assert!(!t(&mut i,CX).crouch_pressed); }
    i.button(ctrl,false);
    let tap_frame = t(&mut i,CX);
    assert!(tap_frame.crouch_pressed && !tap_frame.sprint);
    let low = Context { crouched:true,..CX };
    assert!(!t(&mut i,low).sprint);
    tap(&mut i,ctrl);
    assert!(t(&mut i,low).crouch_pressed);
    i.button(ctrl,true);
    for _ in 0..9 { assert!(!t(&mut i,CX).crouch_pressed); }
    let hold_frame = t(&mut i,CX);
    assert!(hold_frame.crouch_pressed && hold_frame.sprint);
    for _ in 0..75 { assert!(!t(&mut i,low).crouch_pressed); }
    i.button(ctrl,false);
    assert!(!t(&mut i,CX).crouch_pressed);
    tap(&mut i,ctrl);
    let fast = t(&mut i,CX);
    assert!(fast.crouch_pressed && !fast.sprint);
}

#[test]
fn pause_discards_pending_slide() {
    let mut i = Input::with(Prefs::default());
    i.button(k("KeyW"),true);
    i.button(k("ControlLeft"),true);
    assert!(!t(&mut i,CX).crouch_pressed);
    i.tick(0.,0.,Gate::None,CX);
    for _ in 0..15 { assert!(!t(&mut i,CX).crouch_pressed); }
}
