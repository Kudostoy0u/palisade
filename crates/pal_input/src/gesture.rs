//! The gesture button: a tap repeats the last gesture, holding it opens a wheel of eight, letting go starts the chosen one.
//!
//! Only the button and the pointer live here, as a small machine that `Input` feeds: in a match from `Input::tick` and `Input::look`, on
//! Home from `Input::menu`.
use glam::*;

/// Directions of the wheel. 0 is up, then clockwise.
pub const GESTURE_SLOTS: usize = 8;
/// The button must be down this long to open the wheel; anything shorter is a tap.
const HOLD: f32 = 0.18;
/// Length of one simulation tick (pal_sim works at 60 a second).
pub(crate) const DT: f32 = 1.0 / 60.0;
/// How far the captured mouse travels from the middle to the rim, in points, and the share of the way that chooses nothing yet.
const REACH: f32 = 90.0; const MIDDLE: f32 = 0.35;
/// On Home the cursor may lie anywhere when the wheel opens: it chooses once it has moved this far, in pixels.
const STIR: f32 = 4.0;

/// The open wheel, for drawing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GestureWheel { /// the direction that letting go would start
    pub pick: Option<usize>, /// inside the unit circle, x right, y up
    pub pointer: Vec2 }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum State { #[default] Idle, /// seconds since the button went down
    Down(f32), Open }
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Chosen { Again, Slot(usize), Nothing }
#[derive(Default)]
pub(crate) struct Gestures { state: State, pointer: Vec2, /// cursor when the wheel opened (None once it has moved), and a frame ago
    cursor_from: Option<Vec2>, cursor: Option<Vec2> }
impl Gestures {
    pub fn is_open(&self) -> bool { self.state == State::Open }
    pub fn wheel(&self) -> Option<GestureWheel> { self.is_open().then(|| GestureWheel { pick: self.pick(), pointer: self.pointer }) }
    /// Nothing starts, and the button does nothing until it is pressed again.
    pub fn close(&mut self) { self.state = State::Idle }
    /// `dt` later. `pressed`: the button went down since the last call; `down`: it still is.
    pub fn step(&mut self, dt: f32, pressed: bool, down: bool) -> Option<Chosen> {
        if !pal_core::EMOTES_ON { return None }
        let ended = pressed || !down;
        let out = match self.state { State::Down(_) if ended => Some(Chosen::Again), State::Open if ended => Some(self.pick().map_or(Chosen::Nothing, Chosen::Slot)), _ => None };
        // Pressed and let go between two calls is a tap too.
        if pressed && !down { self.close(); return out.or(Some(Chosen::Again)) }
        self.state = match self.state {
            _ if pressed => State::Down(0.0), _ if !down => State::Idle,
            State::Down(t) if t + dt >= HOLD - 1e-4 => { *self = Gestures::default(); State::Open }
            State::Down(t) => State::Down(t + dt), s => s,
        };
        out
    }
    /// The captured mouse, travel in points (y down), and the right stick (y up). A stick that goes back to rest keeps its choice, because the
    /// thumb often leaves it before the other one lets go of the button.
    pub fn point(&mut self, mouse: Vec2, stick: Vec2) {
        if stick.length() > MIDDLE { self.pointer = stick.clamp_length_max(1.0) } else if mouse.is_finite() { self.pointer = (self.pointer + vec2(mouse.x, -mouse.y) / REACH).clamp_length_max(1.0) }
    }
    /// The free cursor of Home, seen from the middle of the drawn wheel, both in pixels, and the right stick.
    pub fn point_at(&mut self, cursor: Vec2, centre: Vec2, radius: f32, stick: Vec2) {
        let from = *self.cursor_from.get_or_insert(cursor); let moved = self.cursor.replace(cursor).is_some_and(|c| c != cursor);
        if stick.length() > MIDDLE { self.pointer = stick.clamp_length_max(1.0) }
        else if moved && cursor.distance(from) > STIR { self.cursor_from = Some(Vec2::INFINITY); let p = (cursor - centre) / radius.max(1.0); if p.is_finite() { self.pointer = vec2(p.x, -p.y).clamp_length_max(1.0) } }
    }
    fn pick(&self) -> Option<usize> {
        let p = self.pointer; if p.length() < MIDDLE { return None } let turn = p.x.atan2(p.y) / std::f32::consts::TAU;
        Some((turn * GESTURE_SLOTS as f32).round().rem_euclid(GESTURE_SLOTS as f32) as usize % GESTURE_SLOTS)
    }
}

#[cfg(test)]
mod t { use super::*;
    use crate::{actions::Act, input::*, keys::*}; use pal_core::{Emote, InputFrame};
    const FOOT: Context = Context { building: false, editing: false, turbo: true, near: false, crouched: false, auto_crouch: false, driving: false, scoped: false };
    fn k(s: &str) -> Btn { Btn::parse(s).unwrap() }
    fn tick(i: &mut Input) -> InputFrame { i.tick(0.0, 0.0, Gate::Full, FOOT) }
    /// A player who holds the gesture button until the wheel is open.
    fn opened(b: Btn) -> Input { let mut i = Input::new(); i.button(b, true); for n in 0..12 { assert!(i.gesture_wheel().is_none(), "{n}"); assert_eq!(tick(&mut i).emote, None) } assert!(i.gesture_wheel().is_some()); i }
    fn look(i: &mut Input) -> Vec2 { i.look(DT, &LookCx::default()) }
    const MID: Vec2 = Vec2::new(800.0, 500.0);
    fn home() -> Input { let mut i = Input::new(); i.in_menu = true; i.gesture_home = Some((MID, 200.0)); i.mouse = vec2(100.0, 900.0); i }
    fn frame(i: &mut Input) -> (MenuFrame, Option<Emote>) { let m = i.menu(DT); i.end_frame(); (m, i.take_gesture()) }

    #[test] fn eight_directions_clockwise_from_the_top() {
        let mut g = Gestures { state: State::Open, ..Default::default() }; assert_eq!(g.wheel().unwrap().pick, None);
        for n in 0..8 { for off in [-20.0f32, 0.0, 20.0] { let a = (n as f32 * 45.0 + off).to_radians(); g.pointer = Vec2::ZERO; g.point(vec2(a.sin(), -a.cos()) * 60.0, Vec2::ZERO); assert_eq!(g.pick(), Some(n), "mouse {n} {off}"); g.point(Vec2::ZERO, vec2(a.sin(), a.cos())); assert_eq!(g.pick(), Some(n), "stick {n} {off}") } }
        g.point(Vec2::ZERO, Vec2::ZERO); assert_eq!(g.pick(), Some(7), "a stick at rest keeps the choice"); g.point(Vec2::splat(f32::NAN), Vec2::ZERO); assert!(g.pointer.is_finite());
    }
    #[test] fn a_tap_repeats_the_last_one() {
        for held in [0, 1, 5, 9] { let mut i = Input::new(); i.last_gesture = Some(Emote::DustOff); let mut got = vec![]; i.button(k("KeyN"), true);
            for n in 0..30 { if n == held { i.button(k("KeyN"), false) } got.extend(tick(&mut i).emote); assert!(i.gesture_wheel().is_none()) } assert_eq!(got, [Emote::DustOff], "held {held}") }
        // Nothing performed yet, or not in the wheel any more: the first one that is there.
        for last in [None, Some(Emote::Dowsing)] { let mut i = Input::new(); i.last_gesture = last; i.gesture_slots = [None; 8]; i.gesture_slots[3] = Some(Emote::StakeIt); i.button(k("KeyN"), true); i.button(k("KeyN"), false); assert_eq!(tick(&mut i).emote, Some(Emote::StakeIt)) }
        let mut i = Input::new(); i.gesture_slots = [None; 8]; i.button(k("KeyN"), true); i.button(k("KeyN"), false); assert_eq!(tick(&mut i).emote, None);
    }
    #[test] fn a_tap_joins_a_mate() { let mut i = Input::new(); i.last_gesture = Some(Emote::DustOff); i.gesture_near = Some(Emote::BellBuoy); i.button(k("KeyN"), true); i.button(k("KeyN"), false); assert_eq!(tick(&mut i).emote, Some(Emote::BellBuoy)) }
    #[test] fn two_taps_are_two() { let mut i = Input::new(); for _ in 0..2 { i.button(k("KeyN"), true); i.button(k("KeyN"), false) } assert_eq!((0..6).filter(|_| tick(&mut i).emote.is_some()).count(), 2) }
    #[test] fn holding_opens_pointing_chooses_letting_go_starts() {
        let mut i = opened(k("KeyN")); i.motion(80.0, 0.0); assert_eq!(look(&mut i), Vec2::ZERO, "the view stands still"); assert_eq!(i.gesture_wheel().unwrap().pick, Some(2)); assert_eq!(tick(&mut i).emote, None);
        i.button(k("KeyN"), false); let want = i.gesture_slots[2]; assert!(want.is_some()); assert_eq!(tick(&mut i).emote, want); assert!(i.gesture_wheel().is_none()); assert_eq!(i.last_gesture, want); assert_eq!(tick(&mut i).emote, None);
        i.motion(80.0, 0.0); assert!(look(&mut i).x < 0.0, "and turns again");
        for empty in [false, true] { let mut i = opened(k("KeyN")); if empty { i.motion(0.0, -80.0); look(&mut i); i.gesture_slots[0] = None } i.button(k("KeyN"), false); assert_eq!(tick(&mut i).emote, None); assert_eq!(i.last_gesture, None) }
    }
    #[test] fn the_pad_points_with_the_right_stick() {
        let left = Btn::Pad(PadBtn::Left); let mut i = opened(left); i.sticks(Vec2::ZERO, vec2(0.0, -1.0), Family::Letters); assert_eq!(look(&mut i), Vec2::ZERO); assert_eq!(i.gesture_wheel().unwrap().pick, Some(4));
        i.button(left, false); let want = i.gesture_slots[4]; assert!(want.is_some()); assert_eq!(tick(&mut i).emote, want); assert_eq!(look(&mut i), Vec2::ZERO, "a stick still pushed does not turn the view");
        i.sticks(Vec2::ZERO, Vec2::ZERO, Family::Letters); look(&mut i); i.sticks(Vec2::ZERO, Vec2::X, Family::Letters); assert!(look(&mut i).x < 0.0);
    }
    #[test] fn escape_and_b_close_it_and_do_nothing_else() {
        for (hold, stop) in [(k("KeyN"), k("Escape")), (k("KeyN"), k("KeyB")), (Btn::Pad(PadBtn::Left), Btn::Pad(PadBtn::East)), (Btn::Pad(PadBtn::Left), Btn::Pad(PadBtn::Menu))] {
            let mut i = opened(hold); i.motion(80.0, 0.0); look(&mut i); i.end_frame(); i.button(stop, true); assert!(i.gesture_wheel().is_none()); assert!(!i.hit(Act::Menu) && !i.hit(Act::BuildMode), "{stop:?}");
            for _ in 0..30 { let f = tick(&mut i); assert!(f.emote.is_none() && !f.build_toggle && i.gesture_wheel().is_none()) } i.button(hold, false); i.button(stop, false); assert_eq!(tick(&mut i).emote, None);
            i.end_frame(); i.button(stop, true); assert!(i.hit(Act::Menu) || i.hit(Act::BuildMode), "the next press works again");
        }
    }
    #[test] fn no_shot_while_it_is_open_nor_from_a_button_held_since() {
        let mut i = Input::new(); let (n, m) = (k("KeyN"), k("Mouse1")); i.button(m, true); assert!(tick(&mut i).fire); i.button(n, true); for _ in 0..12 { tick(&mut i); } assert!(i.gesture_wheel().is_some());
        assert!(!tick(&mut i).fire); i.button(m, false); i.button(m, true); let f = tick(&mut i); assert!(!f.fire && !f.fire_pressed); i.button(n, false); for _ in 0..3 { assert!(!tick(&mut i).fire) }
        i.button(m, false); i.button(m, true); let f = tick(&mut i); assert!(f.fire && f.fire_pressed);
    }
    #[test] fn leaving_the_situation_closes_it() {
        type Leave = fn(&mut Input) -> Option<Emote>;
        let ways: [Leave; 5] = [|i| i.tick(0.0, 0.0, Gate::Full, Context { driving: true, ..FOOT }).emote, |i| i.tick(0.0, 0.0, Gate::None, FOOT).emote, |i| i.tick(0.0, 0.0, Gate::MoveOnly, FOOT).emote, |i| { i.release_all(); None }, |i| { i.drop_edges(); None }];
        for b in [k("KeyN"), Btn::Script(Act::Gesture)] { for w in ways { let mut i = opened(b); i.motion(80.0, 0.0); look(&mut i); assert_eq!(w(&mut i), None); assert!(i.gesture_wheel().is_none()); for _ in 0..20 { assert_eq!(tick(&mut i).emote, None) } i.button(b, false); assert_eq!(tick(&mut i).emote, None) } }
    }
    #[test] fn on_home_the_cursor_points_from_the_middle_of_the_wheel() {
        let mut i = home(); i.button(k("KeyN"), true); for _ in 0..12 { assert_eq!(frame(&mut i).1, None) } assert_eq!(i.gesture_wheel().unwrap().pick, None, "a cursor that lies somewhere chooses nothing");
        for (p, n) in [(vec2(0.0, -150.0), Some(0)), (vec2(150.0, 0.0), Some(2)), (vec2(-900.0, 0.0), Some(6)), (vec2(10.0, 10.0), None), (vec2(0.0, 190.0), Some(4))] { i.mouse = MID + p; assert_eq!(frame(&mut i).1, None); assert_eq!(i.gesture_wheel().unwrap().pick, n, "{p}") }
        i.button(k("Mouse1"), true); assert!(!i.ui_clicked, "no click on what lies under the wheel"); i.button(k("Mouse1"), false); let want = i.gesture_slots[4]; i.button(k("KeyN"), false); assert_eq!(frame(&mut i).1, want); assert_eq!(frame(&mut i).1, None);
        i.button(k("KeyN"), true); i.button(k("KeyN"), false); assert_eq!(frame(&mut i).1, want, "a tap repeats it");
    }
    #[test] fn on_home_the_stick_click_opens_it_and_the_menu_rests() {
        let r3 = Btn::Pad(PadBtn::R3); let mut i = home(); i.button(r3, true); for _ in 0..12 { frame(&mut i); } assert!(i.gesture_wheel().is_some());
        i.sticks(Vec2::X, Vec2::X, Family::Letters); let m = frame(&mut i).0; assert_eq!((m.nav, m.scroll, i.gesture_wheel().unwrap().pick), (IVec2::ZERO, 0.0, Some(2))); i.sticks(Vec2::ZERO, Vec2::ZERO, Family::Letters); frame(&mut i); assert_eq!(i.gesture_wheel().unwrap().pick, Some(2));
        let mut j = home(); j.button(r3, true); for _ in 0..12 { frame(&mut j); } j.button(Btn::Pad(PadBtn::East), true); let (m, e) = frame(&mut j); assert!(!m.back && e.is_none() && j.gesture_wheel().is_none());
        let want = i.gesture_slots[2]; i.button(r3, false); assert_eq!(frame(&mut i).1, want); assert!(want.is_some());
        // Left on the cross still walks through the menu.
        i.button(Btn::Pad(PadBtn::Left), true); assert_eq!(frame(&mut i).0.nav, IVec2::NEG_X); assert_eq!(frame(&mut i).1, None);
    }
    #[test] fn other_menus_have_no_wheel() { let mut i = home(); i.gesture_home = None; i.button(k("KeyN"), true); for _ in 0..30 { assert_eq!(frame(&mut i).1, None); assert!(i.gesture_wheel().is_none()) } i.button(k("KeyN"), false); assert_eq!(frame(&mut i).1, None) }
    #[test] fn on_foot_only_and_free_by_default() {
        use crate::{Bindings, Device, layer::*}; let b = Bindings::default(); assert_eq!(b.conflicts(), vec![]); let left = Btn::Pad(PadBtn::Left);
        for l in [FIGHT, NEAR, BUILD, EDIT] { assert!(b.resolve(k("KeyN"), l).has(Act::Gesture) && b.resolve(left, l).has(Act::Gesture)) } assert!(!b.resolve(k("KeyN"), DRIVE).has(Act::Gesture) && !b.resolve(left, DRIVE).has(Act::Gesture)); assert!(!b.resolve(left, MENU).has(Act::Gesture));
        assert_eq!(b.on(Act::Gesture, Device::Keys).count(), 1); assert_eq!(Input::new().gesture_slots.iter().flatten().filter(|e| e.def().free).count(), 8);
    }
}
