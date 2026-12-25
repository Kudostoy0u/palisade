//! Turns device events into one `InputFrame` per simulation tick without losing, doubling or reordering a press.
//!
//! * A press is queued when it arrives and consumed by the next tick, so a click shorter than a frame still acts, in that very tick.
//! * Each tick takes at most one press per action; the second click of a fast double click acts one tick later.
//! * A press that follows a change of situation (build mode, then a piece) waits one tick if its meaning depends on that situation.
//! * What a button means is decided by `Bindings::resolve` at the tick, never at the event.
use crate::{actions::*, gesture::*, keys::*, layer, prefs::*, stick};
use glam::{DVec2, Vec2, IVec2, dvec2, ivec2, vec2};
use pal_core::{math, Emote, InputFrame, PieceKind};
use std::time::Instant;

/// What the current screen lets through to the player's body.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gate { /// normal play
    Full, /// map or backpack open: feet only
    MoveOnly, None }
/// Facts about the controlled actor that decide what a shared button means.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Context { pub building: bool, pub editing: bool, /// keep placing while held
    pub turbo: bool, /// something to pick up or open is in reach (`Actor::interact.is_some()`)
    pub near: bool, pub crouched: bool, /// crouched only because of a low ceiling
    pub auto_crouch: bool, /// at the wheel, not a passenger
    pub driving: bool, /// a scope is up: Sprint and the wheel change its step instead (`Input::take_zoom`)
    pub scoped: bool }
/// What the player asked of the scope.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zoom { Closer, Back, /// to the other of the two steps
    Other }
/// What the look speed depends on this frame.
#[derive(Clone, Copy, Debug)]
pub struct LookCx { /// 0..1
    pub ads: f32, /// field-of-view factor of the held gun while aiming (0.78 = none in particular)
    pub zoom: f32, pub scoped: bool, /// building or editing
    pub building: bool, /// result of `aim::slowdown`, 1 = none; acts on the stick only
    pub slow: f32 }
impl Default for LookCx { fn default() -> Self { LookCx { ads: 0.0, zoom: 0.78, scoped: false, building: false, slow: 1.0 } } }
impl LookCx {
    /// The factor of this situation out of the player's three settings: aiming, through a scope, building.
    fn speed(&self, aim: f32, scope: f32, build: f32) -> f32 { let zoom = self.zoom.clamp(0.1, 1.0) / 0.78; if self.building { build } else { math::lerp(1.0, if self.scoped { scope } else { aim } * zoom, math::saturate(self.ads)) } }
}
/// The device touched last: prompts show its buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Using { #[default] Keys, Pad(Family) }
impl Using { pub fn device(self) -> Device { if self == Using::Keys { Device::Keys } else { Device::Pad } } pub fn family(self) -> Family { match self { Using::Pad(f) => f, _ => Family::Letters } } }
/// Menu control for this frame, from keys and pad alike.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MenuFrame { /// focus steps: x right, y down; held directions repeat
    pub nav: IVec2, pub accept: bool, /// the button that chooses is down: for what takes holding
    pub holding: bool, pub back: bool, /// secondary action, e.g. reset the focused option
    pub alt: bool, /// -1 previous page, 1 next page
    pub tab: i8, /// right stick, -1..1 up: scroll speed
    pub scroll: f32, /// left stick after its dead zone, y up: moves the map cursor
    pub pointer: Vec2 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Captured { Button { act: Act, slot: usize, btn: Btn }, Cancelled }
/// Time from the arrival of a press to the tick that used it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Latency { pub presses: u64, pub total_ms: f64, pub worst_ms: f32, /// presses that were passed over by a tick on purpose (double clicks, situation changes)
    pub deferred: u64 }

struct Held { btn: Btn, /// actions given at the press; None until a tick has taken it
    acts: Option<ActSet>, /// ignored until released (screen changed while down)
    dead: bool }
struct Press { btn: Btn, at: Instant }

/// Actions that act once per press: two presses must never merge.
const ONCE: ActSet = ActSet::of(&[Act::Jump, Act::Crouch, Act::Fire, Act::Ads, Act::Sprint, Act::Reload, Act::Use, Act::NextItem, Act::PrevItem, Act::Drop, Act::BuildMode, Act::Rotate, Act::Material, Act::Edit, Act::Gesture]);
const SLOTS: ActSet = ActSet::of(&[Act::Pickaxe, Act::Slot1, Act::Slot2, Act::Slot3, Act::Slot4, Act::Slot5]);
const PIECES: ActSet = ActSet::of(&[Act::Wall, Act::Floor, Act::Ramp, Act::Pyramid]);
const CHANGES: ActSet = ActSet(PIECES.0 | ActSet::of(&[Act::BuildMode, Act::Edit]).0);
/// What the wheel does by itself. With a scope up it changes the step instead; another choice of the player stays.
const WHEEL: ActSet = ActSet::of(&[Act::NextItem, Act::PrevItem]);
const LEAVES: ActSet = ActSet(SLOTS.0 | ActSet::of(&[Act::NextItem, Act::PrevItem]).0);
fn piece(a: ActSet) -> Option<PieceKind> { [(Act::Wall, PieceKind::Wall), (Act::Floor, PieceKind::Floor), (Act::Ramp, PieceKind::Ramp), (Act::Pyramid, PieceKind::Pyramid)].into_iter().find(|(k, _)| a.has(*k)).map(|x| x.1) }
/// The wheel of somebody who has not chosen: what everybody owns.
fn free_gestures() -> [Option<Emote>; GESTURE_SLOTS] { pal_core::FIRST_WHEEL.map(|e| Some(e).filter(|e| e.ready())) }
/// Mouse travel to radians at sensitivity 1.
const MOUSE: f64 = 0.0021;
/// Full stick, sensitivity 1: radians per second sideways; up and down is slower because the world is wide, not tall.
const STICK_YAW: f32 = 3.5; const STICK_PITCH: f32 = 0.68;
const NAV_DELAY: f32 = 0.34; const NAV_REPEAT: f32 = 0.085;

pub struct Input {
    pub mouse: Vec2, pub ui_down: bool, pub ui_clicked: bool, /// the host sets this every frame: any screen but the playing one. Pad buttons then act on the menu only
    pub in_menu: bool, pub latency: Latency, /// the gestures in the wheel: 0 is up, then clockwise. The host sets them
    pub gesture_slots: [Option<Emote>; GESTURE_SLOTS], /// what a tap repeats; may be saved and set again
    pub last_gesture: Option<Emote>, /// what somebody next to him performs: a tap joins in. The host sets it every frame
    pub gesture_near: Option<Emote>, /// on Home: middle and radius of the wheel in pixels, like `mouse`. None in every other menu, which then have no gestures
    pub gesture_home: Option<(Vec2, f32)>,
    prefs: Prefs, held: Vec<Held>, queue: Vec<Press>, frame: Vec<Btn>, layer: u8, look: DVec2, wheel: f32, using: Using, moved: f32,
    stick_l: Vec2, stick_r: Vec2, trig: [f32; 2], rim_t: f32, slow: f32,
    via_pad: ActSet, sprint_on: bool, sprint_idle: u8, ads_on: bool, crouch_want: bool, slide_pending: u8, edit_open: bool, tile_drag: bool, last_piece: Option<PieceKind>, zoom: Option<Zoom>,
    gestures: Gestures, /// chosen on Home
    picked: Option<Emote>, /// the right stick pointed in the wheel and has not been at rest since
    stick_spent: bool,
    nav_dir: IVec2, nav_t: f32, capture: Option<(Act, Device, usize)>, captured: Option<Captured>,
}
impl Default for Input { fn default() -> Self { Self::new() } }
impl Input {
    pub fn new() -> Self { Self::with(Prefs::default()) }
    pub fn with(prefs: Prefs) -> Self {
        Input { mouse: Vec2::ZERO, ui_down: false, ui_clicked: false, in_menu: false, latency: Latency::default(), gesture_slots: free_gestures(), last_gesture: None, gesture_near: None, gesture_home: None, gestures: Gestures::default(), picked: None, stick_spent: false, prefs, held: vec![], queue: vec![], frame: vec![], layer: layer::FIGHT, look: DVec2::ZERO, wheel: 0.0, using: Using::Keys, moved: 0.0, stick_l: Vec2::ZERO, stick_r: Vec2::ZERO, trig: [0.0; 2], rim_t: 0.0, slow: 1.0,
            via_pad: ActSet::default(), sprint_on: false, sprint_idle: 0, ads_on: false, crouch_want: false, slide_pending: 0, edit_open: false, tile_drag: false, last_piece: None, zoom: None, nav_dir: IVec2::ZERO, nav_t: 0.0, capture: None, captured: None }
    }
    /// Call after every change of the settings. Held buttons stay held.
    pub fn configure(&mut self, p: &Prefs) { if self.prefs != *p { self.prefs = p.clone() } }
    pub fn prefs(&self) -> &Prefs { &self.prefs }
    pub fn binds(&self) -> &Bindings { &self.prefs.binds }
    pub fn using(&self) -> Using { self.using }

    // ---- events ----
    /// A button went down or up. Key repeat may be passed on; it is ignored.
    pub fn button(&mut self, b: Btn, pressed: bool) { self.button_at(b, pressed, Instant::now()) }
    pub fn button_at(&mut self, b: Btn, pressed: bool, at: Instant) {
        if b == Btn::Mouse(1) { self.ui_clicked |= pressed && !self.ui_down && !self.gestures.is_open(); self.ui_down = pressed }
        if !pressed { self.held.retain(|h| h.btn != b); return }
        if self.held.iter().any(|h| h.btn == b) && !matches!(b, Btn::Script(_)) { return }
        if !b.is_pad() && !matches!(b, Btn::Script(_)) { self.using = Using::Keys; self.moved = 0.0 }
        if self.catch(b) { return }
        if matches!(b, Btn::Script(_)) { self.held.retain(|h| h.btn != b) }
        if self.gestures.is_open() {
            // The open wheel takes these: they reach neither the match nor a menu, and count again after they have been let go.
            let a = self.prefs.binds.resolve(b, if self.in_menu { layer::MENU } else { self.layer }); let close = b == Btn::Pad(PadBtn::East) || [Act::Menu, Act::MenuBack, Act::BuildMode].iter().any(|x| a.has(*x));
            if close { self.gestures.close() } if close || a.has(Act::Fire) { self.held.push(Held { btn: b, acts: None, dead: true }); return }
        }
        if !self.held.iter().any(|h| h.btn == b) { self.held.push(Held { btn: b, acts: None, dead: false }) }
        self.frame.push(b);
        // After a stall nobody wants ten old clicks: two per button is what a human can mean.
        if self.queue.iter().filter(|p| p.btn == b).count() < 2 { self.queue.push(Press { btn: b, at }) }
    }
    /// Automation: an action as if its button went down, whatever it is bound to.
    pub fn press(&mut self, a: Act) { self.button(Btn::Script(a), true) }
    pub fn release(&mut self, a: Act) { self.button(Btn::Script(a), false) }
    /// Wheel travel in lines; each full line is one press.
    pub fn wheel(&mut self, lines: f32) {
        if !lines.is_finite() { return }
        // Turning back starts afresh: the first notch the other way must not vanish into what was left over.
        if self.wheel * lines < 0.0 { self.wheel = 0.0 } self.wheel += lines.clamp(-20.0, 20.0);
        while self.wheel.abs() >= 1.0 { let b = if self.wheel > 0.0 { self.wheel -= 1.0; Btn::WheelUp } else { self.wheel += 1.0; Btn::WheelDown }; self.button(b, true); self.button(b, false) }
    }
    /// Raw mouse travel in points, unrounded: pass the device's f64 values on.
    pub fn motion(&mut self, dx: f64, dy: f64) { if dx.is_finite() && dy.is_finite() { self.look += dvec2(dx, dy); self.moved += (dx.abs() + dy.abs()) as f32; if self.moved > 12.0 { self.using = Using::Keys; self.moved = 0.0 } } }
    /// Newest stick positions of the active pad, raw, y up. Called by `Pads::update`.
    pub fn sticks(&mut self, l: Vec2, r: Vec2, f: Family) {
        let ok = |v: Vec2| if v.is_finite() { v } else { Vec2::ZERO }; self.stick_l = ok(l); self.stick_r = ok(r);
        if self.stick_l.length().max(self.stick_r.length()) > 0.4 { self.using = Using::Pad(f); self.moved = 0.0 }
    }
    pub fn triggers(&mut self, l: f32, r: f32) { self.trig = [l, r].map(|v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }) }
    pub fn pad_button(&mut self, b: PadBtn, pressed: bool, at: Instant, f: Family) { if pressed { self.using = Using::Pad(f); self.moved = 0.0 } self.button_at(Btn::Pad(b), pressed, at) }
    /// The active pad is gone or another one took over: nothing of it may stay pressed.
    pub fn release_pad(&mut self) { self.held.retain(|h| !h.btn.is_pad()); self.queue.retain(|p| !p.btn.is_pad()); self.stick_l = Vec2::ZERO; self.stick_r = Vec2::ZERO; self.trig = [0.0; 2]; self.rim_t = 0.0 }

    // ---- rebinding ----
    /// The next button on that device goes to `take_capture` instead of the game. Esc or the pad's Menu button cancels.
    pub fn begin_capture(&mut self, act: Act, d: Device, slot: usize) { self.capture = Some((act, d, slot)); self.captured = None }
    pub fn capturing(&self) -> Option<(Act, Device, usize)> { self.capture }
    pub fn cancel_capture(&mut self) { self.capture = None }
    pub fn take_capture(&mut self) -> Option<Captured> { self.captured.take() }
    fn catch(&mut self, b: Btn) -> bool {
        let Some((act, d, slot)) = self.capture else { return false }; if matches!(b, Btn::Script(_)) { return false }
        let cancel = Some(b) == Btn::key("Escape") || b == Btn::Pad(PadBtn::Menu);
        if cancel && act != Act::Menu { self.captured = Some(Captured::Cancelled); self.capture = None }
        else if b.is_pad() == (d == Device::Pad) { self.captured = Some(Captured::Button { act, slot, btn: b }); self.capture = None }
        true
    }

    // ---- frame ----
    /// Mouse travel since the last call, in points. For callers that do their own scaling; `look` is the full path.
    pub fn take_look(&mut self) -> Vec2 { std::mem::take(&mut self.look).as_vec2() }
    /// The turn that one count of the mouse to the right and one down give in this situation: radians to add to (yaw, pitch).
    pub fn count(&self, cx: &LookCx) -> DVec2 { let s = &self.prefs.base; let k = MOUSE * (s.sens * cx.speed(s.ads_sens, s.scope_sens, s.build_sens)) as f64; dvec2(-k, if s.invert_y { k } else { -k }) }
    /// View change for this rendered frame: radians to ADD to (yaw, pitch). Mouse exact and unsmoothed, sticks by `dt`.
    pub fn look(&mut self, dt: f32, cx: &LookCx) -> Vec2 {
        let p = &self.prefs.pad; let mut v = stick::shape(self.stick_r, p.inner_r, p.outer, p.curve); let rest = v == Vec2::ZERO;
        if self.gestures.is_open() { let m = self.take_look(); self.gestures.point(m, v); self.stick_spent = !rest; return Vec2::ZERO }
        if self.stick_spent { self.stick_spent = !rest; v = Vec2::ZERO }
        let mut d = std::mem::take(&mut self.look) * self.count(cx); let p = &self.prefs.pad;
        // A stall must not whip the view around: the stick is believed for at most 50 ms.
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.05) } else { 0.0 };
        self.slow = math::damp(self.slow, if cx.slow.is_finite() { cx.slow.clamp(0.1, 1.0) } else { 1.0 }, 28.0, dt);
        self.rim_t = if v.length() > 0.97 && cx.ads < 0.3 { (self.rim_t + dt).min(1.0) } else { 0.0 };
        if v != Vec2::ZERO {
            let boost = 1.0 + p.boost * math::smoothstep(0.08, 0.35, self.rim_t); let k = STICK_YAW * p.sens * cx.speed(p.ads, p.scope, p.build) * self.slow * dt;
            d += dvec2((-v.x * k * boost) as f64, (v.y * k * STICK_PITCH * if p.invert_y { -1.0 } else { 1.0 }) as f64);
        }
        d.as_vec2()
    }
    /// Movement the look stick asks for right now (yaw, pitch direction), for `aim::slowdown`. Zero = stick at rest.
    pub fn stick_turn(&self) -> Vec2 { let p = &self.prefs.pad; let v = stick::shape(self.stick_r, p.inner_r, p.outer, p.curve); vec2(-v.x, if p.invert_y { -v.y } else { v.y }) }
    /// Pressed since the last rendered frame (menus, screen toggles).
    pub fn hit(&self, a: Act) -> bool { let l = if self.in_menu { layer::MENU } else { self.layer }; self.frame.iter().any(|b| self.prefs.binds.resolve(*b, l).has(a)) }
    pub fn end_frame(&mut self) { self.frame.clear(); self.ui_clicked = false }
    /// Focus lost: nothing may stay stuck down.
    pub fn release_all(&mut self) { self.held.clear(); self.queue.clear(); self.frame.clear(); self.look = DVec2::ZERO; self.wheel = 0.0; self.ui_down = false; self.release_pad(); self.forget_modes(); self.nav_dir = IVec2::ZERO; self.capture = None }
    /// Screen changed: forget presses. Movement keys that are still down keep working, everything else needs a new press.
    pub fn drop_edges(&mut self) {
        self.queue.clear(); self.look = DVec2::ZERO; self.ads_on = false; self.edit_open = false; self.tile_drag = false; self.gestures.close(); self.picked = None;
        let stay = ActSet::of(&[Act::Forward, Act::Back, Act::Left, Act::Right, Act::Sprint, Act::Crouch, Act::Jump]); let b = &self.prefs.binds;
        for h in &mut self.held { let a = b.resolve(h.btn, layer::FIGHT); if h.btn.is_pad() || a.0 & !stay.0 != 0 { h.dead = true } else if h.acts.is_none() { h.acts = Some(a) } }
    }
    fn forget_modes(&mut self) { self.sprint_on = false; self.ads_on = false; self.crouch_want = false; self.slide_pending = 0; self.edit_open = false; self.tile_drag = false; self.last_piece = None; self.gestures.close() }

    // ---- menus ----
    /// Focus movement and buttons for menus. Call once per frame before `end_frame`; empty while playing.
    pub fn menu(&mut self, dt: f32) -> MenuFrame {
        if !self.in_menu { self.nav_dir = IVec2::ZERO; return MenuFrame::default() }
        if self.gesture_on_home(dt) { self.nav_dir = IVec2::ZERO; return MenuFrame::default() }
        let b = &self.prefs.binds; let m = |x: &Btn| b.resolve(*x, layer::MENU); let hit = |a: Act| self.frame.iter().any(|x| m(x).has(a));
        let l = stick::shape(self.stick_l, self.prefs.pad.inner_l, self.prefs.pad.outer, stick::Curve::Linear); let r = stick::shape(self.stick_r, self.prefs.pad.inner_r, self.prefs.pad.outer, stick::Curve::Steady);
        // The stick counts as a direction beyond half way and lets go a little later, along its stronger axis.
        let gate = |on: bool| if on { 0.35 } else { 0.55 }; let sx = if l.x.abs() >= l.y.abs() && l.x.abs() > gate(self.nav_dir.x != 0) { l.x.signum() as i32 } else { 0 }; let sy = if l.y.abs() > l.x.abs() && l.y.abs() > gate(self.nav_dir.y != 0) { -l.y.signum() as i32 } else { 0 };
        let down = |a: Act| self.held.iter().any(|h| !h.dead && m(&h.btn).has(a)) as i32;
        let dir = ivec2((down(Act::MenuRight) - down(Act::MenuLeft) + sx).signum(), (down(Act::MenuDown) - down(Act::MenuUp) + sy).signum());
        let edge = ivec2(hit(Act::MenuRight) as i32 - hit(Act::MenuLeft) as i32, hit(Act::MenuDown) as i32 - hit(Act::MenuUp) as i32);
        let mut nav = edge;
        if dir == IVec2::ZERO { self.nav_t = 0.0 } else if dir != self.nav_dir { if nav == IVec2::ZERO { nav = dir } self.nav_t = NAV_DELAY } else { self.nav_t -= dt.clamp(0.0, 0.1); if self.nav_t <= 0.0 { self.nav_t += NAV_REPEAT; if nav == IVec2::ZERO { nav = dir } } }
        self.nav_dir = dir;
        MenuFrame { nav, accept: hit(Act::MenuAccept), holding: down(Act::MenuAccept) > 0, back: hit(Act::MenuBack) || hit(Act::Menu), alt: hit(Act::MenuAlt), tab: hit(Act::MenuNext) as i8 - hit(Act::MenuPrev) as i8, scroll: r.y, pointer: l }
    }

    /// The wheel on Home. True while it is open: the menu rests.
    fn gesture_on_home(&mut self, dt: f32) -> bool {
        let Some((centre, radius)) = self.gesture_home else { self.gestures.close(); return false };
        let (b, p) = (&self.prefs.binds, &self.prefs.pad); let ours = |x: Btn| { let a = b.resolve(x, layer::MENU); a.has(Act::Gesture) || a.has(Act::GestureMenu) };
        let (pressed, down) = (self.frame.iter().any(|x| ours(*x)), self.held.iter().any(|h| !h.dead && ours(h.btn)));
        let stick = stick::shape(self.stick_r, p.inner_r, p.outer, stick::Curve::Linear); let was_open = self.gestures.is_open();
        if was_open { self.gestures.point_at(self.mouse, centre, radius, stick) }
        if let Some(c) = self.gestures.step(dt.clamp(0.0, 0.1), pressed, down) { self.picked = self.start_gesture(c) }
        // From here on the cursor is watched: where it lies now chooses nothing, moving it does.
        if !was_open && self.gestures.is_open() { self.gestures.point_at(self.mouse, centre, radius, stick) }
        self.gestures.is_open()
    }
    /// The gesture that a tap or a choice in the wheel stands for.
    fn start_gesture(&mut self, c: Chosen) -> Option<Emote> {
        let slots = &self.gesture_slots;
        let e = match c { Chosen::Nothing => None, Chosen::Slot(n) => slots.get(n).copied().flatten(), Chosen::Again => self.gesture_near.or(self.last_gesture.filter(|e| slots.contains(&Some(*e))).or_else(|| slots.iter().copied().flatten().next())) };
        if e.is_some() { self.last_gesture = e } e
    }
    /// The gesture chosen on Home since the last call. In a match it is in `InputFrame::emote`.
    pub fn take_gesture(&mut self) -> Option<Emote> { self.picked.take() }
    /// The wheel while it is open, for drawing. In a match the view stands still meanwhile and nothing is fired; on Home the menu rests.
    pub fn gesture_wheel(&self) -> Option<GestureWheel> { self.gestures.wheel() }

    // ---- tick ----
    /// What the last ticks asked of the scope. Empties it.
    pub fn take_zoom(&mut self) -> Option<Zoom> { self.zoom.take() }
    fn mode(&self, a: Act) -> &Modes { if self.via_pad.has(a) { &self.prefs.pad_modes } else { &self.prefs.key_modes } }
    /// Consume one tick of intent.
    pub fn tick(&mut self, yaw: f32, pitch: f32, gate: Gate, cx: Context) -> InputFrame {
        let mut f = InputFrame { yaw, pitch, ..Default::default() };
        let l = if cx.driving { layer::DRIVE } else if cx.editing { layer::EDIT } else if cx.building { layer::BUILD } else if cx.near { layer::NEAR } else { layer::FIGHT }; self.layer = l;
        if gate == Gate::None {
            self.queue.clear(); self.forget_modes(); let b = &self.prefs.binds;
            for h in &mut self.held { if h.btn.is_pad() { h.dead = true } else if h.acts.is_none() { h.acts = Some(b.resolve(h.btn, l)) } } return f
        }
        // --- presses ---
        let now = Instant::now(); let queue = std::mem::take(&mut self.queue); let (mut edges, mut wait) = (ActSet::default(), false); let mut quick = false;
        for p in queue {
            if self.in_menu && p.btn.is_pad() { continue }
            let a = self.prefs.binds.resolve(p.btn, l);
            if cx.scoped && a.meets(WHEEL) && matches!(p.btn, Btn::WheelUp | Btn::WheelDown) { self.zoom = Some(if p.btn == Btn::WheelUp { Zoom::Closer } else { Zoom::Back }); continue }
            let clash = a.meets(ActSet(edges.0 & ONCE.0)) || (a.meets(SLOTS) && edges.meets(SLOTS)) || (a.meets(PIECES) && edges.meets(PIECES));
            if clash || (wait && self.prefs.binds.varies(p.btn)) || self.queue.iter().any(|q| q.btn == p.btn) { self.latency.deferred += 1; self.queue.push(p); continue }
            edges.0 |= a.0; let pad = p.btn.is_pad(); if pad { self.via_pad.0 |= a.0 } else { self.via_pad.0 &= !a.0 }
            quick |= a.meets(PIECES) && (pad || self.prefs.quick_place);
            wait |= a.meets(CHANGES) || (a.meets(LEAVES) && (cx.building || cx.editing));
            if let Some(h) = self.held.iter_mut().find(|h| h.btn == p.btn) { h.acts = Some(a) }
            let ms = now.saturating_duration_since(p.at).as_secs_f64() * 1e3; self.latency.presses += 1; self.latency.total_ms += ms; self.latency.worst_ms = self.latency.worst_ms.max(ms as f32);
        }
        // A pad button keeps the meaning it had when it went down, so letting go of build mode with a trigger held does not fire a shot.
        let (binds, held_btns, menu) = (&self.prefs.binds, &self.held, self.in_menu);
        let down = |a: Act| held_btns.iter().any(|h| !h.dead && !(menu && h.btn.is_pad()) && h.acts.is_some_and(|p| !h.btn.is_pad() || p.has(a)) && binds.resolve(h.btn, l).has(a));
        let on = |a: Act| edges.has(a) || down(a);
        // --- body ---
        let ax = |p: Act, n: Act| on(p) as i32 as f32 - on(n) as i32 as f32; let mut mv = vec2(ax(Act::Right, Act::Left), ax(Act::Forward, Act::Back));
        let pad = &self.prefs.pad; let st = if menu { Vec2::ZERO } else { stick::shape(self.stick_l, pad.inner_l, pad.outer, stick::Curve::Linear) };
        if cx.driving {
            // Triggers are analog pedals; a pedal bound to a plain button is all or nothing.
            let pedal = |a: Act| if !on(a) { 0.0 } else { binds.on(a, Device::Pad).map(|b| match b { Btn::Pad(PadBtn::L2) => self.trig[0], Btn::Pad(PadBtn::R2) => self.trig[1], _ => 1.0 }).fold(0.0, f32::max).max(0.15) };
            mv += vec2(st.x, pedal(Act::Accelerate) - pedal(Act::Brake)); f.mv = mv.clamp(Vec2::NEG_ONE, Vec2::ONE); // wheel and pedal are separate: steering must not take away throttle
        } else { f.mv = (mv + st).clamp_length_max(1.0) }
        let toggles = |a: Act, pick: fn(&Modes) -> bool| pick(self.mode(a));
        let (ts, ta, tc, te) = (toggles(Act::Sprint, |m| m.sprint), toggles(Act::Ads, |m| m.aim), toggles(Act::Crouch, |m| m.crouch), toggles(Act::Edit, |m| m.edit));
        let (e_sprint, e_ads, d_sprint, d_ads, d_crouch, d_edit, d_fire) = (edges.has(Act::Sprint), edges.has(Act::Ads), down(Act::Sprint), down(Act::Ads), on(Act::Crouch), on(Act::Edit), on(Act::Fire)); let (e_gesture, d_gesture) = (edges.has(Act::Gesture), down(Act::Gesture));
        f.jump = on(Act::Jump); f.jump_pressed = edges.has(Act::Jump); let (use_held, last_quick) = (on(Act::Use), self.held.iter().rev().find_map(|h| { let a = h.acts?; (!h.dead && (h.btn.is_pad() || self.prefs.quick_place) && binds.resolve(h.btn, l).meets(PIECES)).then(|| piece(a)).flatten() }));
        let (e_sprint, d_sprint) = if cx.scoped { if e_sprint { self.zoom = Some(Zoom::Other) } self.sprint_on = false; (false, false) } else { (e_sprint, d_sprint) };
        let auto = !cx.scoped && !cx.driving && ((self.prefs.run_default && !cx.crouched && f.mv.y > 0.2 && !d_ads) || (pad.auto_sprint && st.length() > 0.95 && st.y > 0.6));
        if ts { if e_sprint { self.sprint_on = !self.sprint_on } } else { self.sprint_on = false }
        // A toggled sprint ends when the player stops running forward, not on a flick of the stick.
        self.sprint_idle = if f.mv.y > 0.2 { 0 } else { self.sprint_idle.saturating_add(1) }; if self.sprint_on && !e_sprint && self.sprint_idle > 8 { self.sprint_on = false }
        f.sprint = auto || if ts { self.sprint_on } else { e_sprint || (d_sprint && (!cx.crouched || cx.auto_crouch || cx.driving)) };
        // Keyboard toggle mode distinguishes a tap from a sustained slide request.
        // Resolve it before sending the ordinary crouch/sprint bits to the server.
        const SLIDE_HOLD_TICKS: u8 = 10; // 167 ms at the fixed 60 Hz tick
        if !tc || cx.driving || self.via_pad.has(Act::Crouch) { self.slide_pending = 0; }
        if tc {
            self.crouch_want = false;
            let pressed = edges.has(Act::Crouch);
            let can_slide = !cx.driving && !cx.crouched && !self.via_pad.has(Act::Crouch)
                && f.sprint && f.mv.y > 0.1 && f.mv.y >= 0.6*f.mv.length();
            if pressed && can_slide { self.slide_pending = SLIDE_HOLD_TICKS; }
            if self.slide_pending > 0 {
                if !down(Act::Crouch) || !can_slide {
                    self.slide_pending = 0;
                    f.crouch_pressed = !cx.crouched;
                    f.sprint = false;
                    self.sprint_on = false;
                } else {
                    self.slide_pending -= 1;
                    f.crouch_pressed = self.slide_pending == 0;
                }
            } else { f.crouch_pressed = pressed; }
        } else {
            let was = std::mem::replace(&mut self.crouch_want, d_crouch);
            f.crouch_pressed = if d_crouch && !was { !cx.crouched || cx.auto_crouch } else { !d_crouch && was && cx.crouched && !cx.auto_crouch };
        }
        if gate == Gate::MoveOnly { self.queue.clear(); self.ads_on = false; self.gestures.close(); return f }
        // --- hands ---
        f.fire = d_fire; f.fire_pressed = edges.has(Act::Fire);
        if cx.building || cx.editing || edges.meets(LEAVES) || (e_sprint && self.sprint_on) { self.ads_on = false }
        f.ads = if ta && !cx.editing { if e_ads { self.ads_on = !self.ads_on } self.ads_on } else { e_ads || d_ads };
        f.reload_pressed = edges.has(Act::Reload); f.rotate_pressed = edges.has(Act::Rotate); f.cycle_material = edges.has(Act::Material);
        f.use_held = use_held; f.use_pressed = edges.has(Act::Use); f.drop_pressed = edges.has(Act::Drop);
        f.select_slot = [Act::Pickaxe, Act::Slot1, Act::Slot2, Act::Slot3, Act::Slot4, Act::Slot5].iter().position(|a| edges.has(*a)).map(|i| i as u8);
        f.slot_delta = edges.has(Act::NextItem) as i8 - edges.has(Act::PrevItem) as i8; f.build_toggle = edges.has(Act::BuildMode);
        // --- editing: a press opens; the next press, letting go, or the end of a tile drag confirms, as the player prefers ---
        let e_edit = edges.has(Act::Edit); f.edit_pressed = e_edit;
        if !te { if e_edit { self.edit_open = !cx.editing } else if self.edit_open && !d_edit { self.edit_open = false; f.edit_pressed = cx.editing } } else { self.edit_open = false }
        if self.prefs.edit_release { if cx.editing && self.tile_drag && !f.fire { f.edit_pressed = true } self.tile_drag = cx.editing && f.fire } else { self.tile_drag = false }
        // --- pieces: a quick piece button chooses and places in the same tick, and keeps placing while held ---
        f.build_piece = piece(edges); if f.build_piece.is_some() { self.last_piece = f.build_piece }
        if quick { f.fire = true; f.fire_pressed = true }
        else if let (true, false, true, None, Some(k)) = (cx.building, cx.editing, cx.turbo, f.build_piece, last_quick) { f.fire = true; if self.last_piece != Some(k) { f.build_piece = Some(k); self.last_piece = Some(k) } }
        if (cx.building || f.build_piece.is_some()) && !cx.editing && !cx.turbo { f.fire = f.fire_pressed }
        if cx.driving { self.gestures.close() } else if let Some(c) = self.gestures.step(DT, e_gesture, d_gesture) { f.emote = self.start_gesture(c) }
        if self.gestures.is_open() {
            f.fire = false; f.fire_pressed = false; let b = &self.prefs.binds;
            for h in &mut self.held { if b.resolve(h.btn, l).has(Act::Fire) { h.dead = true } }
        }
        f
    }
}
