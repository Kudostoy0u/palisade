//! Apple's GameController framework by direct messages. macOS only; everything that can be tested elsewhere lives in `pads.rs`.
//!
//! Buttons arrive through change handlers on a private queue, so a press shorter than a frame is never missed, even while the main
//! thread is busy. Sticks are read at the start of the frame, which is the freshest value there is. Connections are found by asking
//! for the controller list ten times a second: no notification can be missed, and a pad present before launch is no special case.
//! Vibration runs on its own thread because starting a haptic engine can take tens of milliseconds.
use crate::{keys::*, pads::*, rumble::Rumble};
use block2::{Block, RcBlock};
use glam::{vec2, Vec2};
use objc2::{msg_send, rc::{autoreleasepool, Allocated, Retained}, runtime::{AnyClass, AnyObject, Bool}, sel};
use objc2_foundation::{NSArray, NSString};
use std::{collections::VecDeque, ffi::{c_char, c_void}, sync::{mpsc, Arc, Mutex}, time::{Duration, Instant}};

type Obj = Retained<AnyObject>;
type Handler = dyn Fn(*mut AnyObject, f32, Bool);
struct Raw { pad: PadId, btn: PadBtn, value: f32, pressed: bool, at: Instant }
type Shared = Arc<Mutex<Vec<Raw>>>;

#[link(name = "GameController", kind = "framework")]
extern "C" { static GCHapticsLocalityDefault: *const AnyObject; }
#[link(name = "CoreHaptics", kind = "framework")]
extern "C" {
    static CHHapticEventTypeHapticContinuous: *const AnyObject; static CHHapticEventParameterIDHapticIntensity: *const AnyObject; static CHHapticEventParameterIDHapticSharpness: *const AnyObject;
}
extern "C" { fn dispatch_queue_create(label: *const c_char, attr: *const c_void) -> *mut AnyObject; }

/// `get!(object, property)` -> Option<Obj>; None for nil and for properties this macOS or this controller does not have.
macro_rules! get { ($o:expr, $p:ident) => { { let o: &AnyObject = $o; let has: bool = msg_send![o, respondsToSelector: sel!($p)]; if has { let v: Option<Obj> = msg_send![o, $p]; v } else { None } } } }
macro_rules! text { ($o:expr, $p:ident) => { get!($o, $p).and_then(|s| s.downcast::<NSString>().ok()).map(|s| s.to_string()) } }

struct Button { btn: PadBtn, obj: Obj, /// last state told to the game, and for how many polls the device has disagreed
    told: bool, odd: u8 }
struct Live { id: PadId, ctrl: Obj, buttons: Vec<Button>, axes: [Obj; 4] }
impl Live {
    /// # Safety
    /// `ctrl` must be a live GCController; main thread.
    unsafe fn attach(id: PadId, ctrl: Obj, queue: &AnyObject, shared: &Shared) -> Option<(Live, PadInfo)> {
        let pad = get!(&ctrl, extendedGamepad)?; let axes = |stick: Option<Obj>| -> Option<[Obj; 2]> { let s = stick?; Some([get!(&s, xAxis)?, get!(&s, yAxis)?]) };
        let ([lx, ly], [rx, ry]) = (axes(get!(&pad, leftThumbstick))?, axes(get!(&pad, rightThumbstick))?); let d = get!(&pad, dpad)?;
        use PadBtn as P;
        let all = [(P::South, get!(&pad, buttonA)), (P::East, get!(&pad, buttonB)), (P::West, get!(&pad, buttonX)), (P::North, get!(&pad, buttonY)), (P::L1, get!(&pad, leftShoulder)), (P::R1, get!(&pad, rightShoulder)), (P::L2, get!(&pad, leftTrigger)), (P::R2, get!(&pad, rightTrigger)),
            (P::L3, get!(&pad, leftThumbstickButton)), (P::R3, get!(&pad, rightThumbstickButton)), (P::Up, get!(&d, up)), (P::Down, get!(&d, down)), (P::Left, get!(&d, left)), (P::Right, get!(&d, right)), (P::Menu, get!(&pad, buttonMenu)), (P::View, get!(&pad, buttonOptions)),
            (P::Share, get!(&pad, buttonShare)), (P::Touchpad, get!(&pad, touchpadButton)), (P::Paddle1, get!(&pad, paddleButton1)), (P::Paddle2, get!(&pad, paddleButton2)), (P::Paddle3, get!(&pad, paddleButton3)), (P::Paddle4, get!(&pad, paddleButton4))];
        let _: () = msg_send![&*ctrl, setHandlerQueue: queue];
        let mut buttons = vec![];
        for (btn, obj) in all { let Some(obj) = obj else { continue };
            // Menu, View and Share also belong to system gestures; 1 = tell us at once as well.
            if matches!(btn, P::Menu | P::View | P::Share) { let has: bool = msg_send![&*obj, respondsToSelector: sel!(setPreferredSystemGestureState:)]; if has { let _: () = msg_send![&*obj, setPreferredSystemGestureState: 1isize]; } }
            let out = shared.clone(); let h: RcBlock<Handler> = RcBlock::new(move |_: *mut AnyObject, value: f32, pressed: Bool| { let mut q = out.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 512 { q.push(Raw { pad: id, btn, value, pressed: pressed.as_bool(), at: Instant::now() }) } });
            let _: () = msg_send![&*obj, setValueChangedHandler: &*h]; buttons.push(Button { btn, obj, told: false, odd: 0 });
        }
        let vendor = text!(&ctrl, vendorName).unwrap_or_default(); let category = text!(&ctrl, productCategory).unwrap_or_default();
        let info = PadInfo { id, family: Family::detect(&category, &vendor), name: if !vendor.is_empty() { vendor } else if !category.is_empty() { category } else { "Controller".into() }, rumble: get!(&ctrl, haptics).is_some() };
        Some((Live { id, ctrl, buttons, axes: [lx, ly, rx, ry] }, info))
    }
    fn sticks(&self) -> (Vec2, Vec2) {
        // SAFETY: the axes are retained GCControllerAxisInput objects; `value` is a plain float property.
        let v = |i: usize| -> f32 { unsafe { msg_send![&*self.axes[i], value] } }; (vec2(v(0), v(1)), vec2(v(2), v(3)))
    }
    fn detach(&self) {
        // SAFETY: nil is a valid handler; the framework releases the block it copied.
        for b in &self.buttons { unsafe { let _: () = msg_send![&*b.obj, setValueChangedHandler: None::<&Block<Handler>>]; } }
    }
}
impl Drop for Live { fn drop(&mut self) { self.detach() } }

pub struct GcSource { class: &'static AnyClass, queue: Obj, shared: Shared, live: Vec<Live>, next: PadId, asked: Option<Instant>, shaker: Option<mpsc::Sender<Shake>> }
impl GcSource {
    /// None when the framework is missing. Create it on the main thread.
    pub fn new() -> Option<GcSource> {
        let class = AnyClass::get(c"GCController")?;
        // SAFETY: a null attribute makes a serial queue; the call returns a +1 reference that `from_raw` takes over.
        let queue = unsafe { Retained::from_raw(dispatch_queue_create(c"palisade.controllers".as_ptr(), std::ptr::null())) }?;
        Some(GcSource { class, queue, shared: Shared::default(), live: vec![], next: 1, asked: None, shaker: None })
    }
    fn scan(&mut self, out: &mut Vec<PadEvent>) {
        // SAFETY: main thread; `controllers` returns an array of GCController.
        unsafe {
            let list: Option<Retained<NSArray<AnyObject>>> = msg_send![self.class, controllers]; let now: Vec<Obj> = list.map(|l| l.to_vec()).unwrap_or_default();
            self.live.retain(|p| { let there = now.iter().any(|c| Retained::as_ptr(c) == Retained::as_ptr(&p.ctrl)); if !there { out.push(PadEvent::Disconnected(p.id)) } there });
            for c in now { if self.live.iter().any(|p| Retained::as_ptr(&p.ctrl) == Retained::as_ptr(&c)) { continue }
                // Remotes and other devices without two sticks are skipped and asked about again next time; that costs one message.
                if let Some((l, info)) = Live::attach(self.next, c, &self.queue, &self.shared) { self.next += 1; out.push(PadEvent::Connected(info)); self.live.push(l) } }
        }
    }
}
impl PadSource for GcSource {
    fn poll(&mut self, out: &mut Vec<PadEvent>) { autoreleasepool(|_| {
        if self.asked.is_none_or(|t| t.elapsed() > Duration::from_millis(100)) { self.asked = Some(Instant::now()); self.scan(out) }
        let raw = std::mem::take(&mut *self.shared.lock().unwrap_or_else(|e| e.into_inner()));
        for r in raw { let Some(p) = self.live.iter_mut().find(|p| p.id == r.pad) else { continue }; if let Some(b) = p.buttons.iter_mut().find(|b| b.btn == r.btn) { b.told = r.pressed; b.odd = 0 } out.push(PadEvent::Button { pad: r.pad, btn: r.btn, value: r.value, pressed: r.pressed, at: r.at }) }
        for p in &mut self.live {
            for b in &mut p.buttons {
                // Belt and braces: if the device has disagreed with the handlers for a tenth of a second, believe the device.
                // SAFETY: retained GCControllerButtonInput; plain property reads.
                let is: bool = unsafe { msg_send![&*b.obj, isPressed] }; if is == b.told { b.odd = 0; continue } b.odd += 1; if b.odd < 8 { continue }
                let value: f32 = unsafe { msg_send![&*b.obj, value] }; b.told = is; b.odd = 0; out.push(PadEvent::Button { pad: p.id, btn: b.btn, value, pressed: is, at: Instant::now() })
            }
            let (left, right) = p.sticks(); out.push(PadEvent::Sticks { pad: p.id, left, right })
        }
    }) }
    fn rumble(&mut self, pad: PadId, r: Rumble) {
        let Some(p) = self.live.iter().find(|p| p.id == pad) else { return };
        if self.shaker.is_none() { let (tx, rx) = mpsc::channel(); if std::thread::Builder::new().name("pal-rumble".into()).spawn(move || shaker(rx)).is_ok() { self.shaker = Some(tx) } }
        if let Some(tx) = &self.shaker { if tx.send(Shake { pad, ctrl: Send_(p.ctrl.clone()), r }).is_err() { self.shaker = None } }
    }
}

struct Send_(Obj);
// SAFETY: only `haptics` is read from the controller on the other thread; Objective-C reference counts are atomic.
unsafe impl Send for Send_ {}
struct Shake { pad: PadId, ctrl: Send_, r: Rumble }
/// Owns the haptic engines, one per pad, created at its first rumble. A pad whose engine cannot start is left in peace.
fn shaker(rx: mpsc::Receiver<Shake>) {
    let mut engines: Vec<(PadId, Option<Obj>)> = vec![]; let mut playing: VecDeque<Obj> = VecDeque::new();
    while let Ok(mut s) = rx.recv() {
        // Only the newest matters if we fell behind.
        while let Ok(n) = rx.try_recv() { s = n }
        let ctrl = s.ctrl.0;
        autoreleasepool(|_| {
            let i = match engines.iter().position(|e| e.0 == s.pad) { Some(i) => i, None => { if engines.len() >= 4 { engines.remove(0); } let e = unsafe { get!(&ctrl, haptics).and_then(|h| { let e: Option<Obj> = msg_send![&*h, createEngineWithLocality: GCHapticsLocalityDefault]; e }) }; engines.push((s.pad, e)); engines.len() - 1 } };
            let Some(engine) = engines[i].1.clone() else { return };
            // SAFETY: types follow the CoreHaptics headers; error pointers may be null; nil results are checked.
            let player = unsafe { play(&engine, s.r) }; match player { Some(p) => { playing.push_back(p); if playing.len() > 6 { playing.pop_front(); } } None => engines[i].1 = None }
        })
    }
}
unsafe fn play(engine: &AnyObject, r: Rumble) -> Option<Obj> {
    let none = std::ptr::null_mut::<*mut AnyObject>(); let ok: bool = msg_send![engine, startAndReturnError: none]; if !ok { return None }
    let (param, event, pattern) = (AnyClass::get(c"CHHapticEventParameter")?, AnyClass::get(c"CHHapticEvent")?, AnyClass::get(c"CHHapticPattern")?);
    let p = |id: *const AnyObject, v: f32| -> Option<Obj> { let a: Allocated<AnyObject> = msg_send![param, alloc]; msg_send![a, initWithParameterID: id, value: v] };
    let mut events: Vec<Obj> = vec![];
    // Sharpness selects the motor: dull = heavy one, sharp = light one.
    for (strength, sharp) in [(r.low, 0.1f32), (r.high, 0.9)] { if strength < 0.01 { continue }
        let params = NSArray::from_retained_slice(&[p(CHHapticEventParameterIDHapticIntensity, strength)?, p(CHHapticEventParameterIDHapticSharpness, sharp)?]);
        let a: Allocated<AnyObject> = msg_send![event, alloc]; let e: Option<Obj> = msg_send![a, initWithEventType: CHHapticEventTypeHapticContinuous, parameters: &*params, relativeTime: 0.0f64, duration: r.secs as f64]; events.push(e?) }
    let (events, empty) = (NSArray::from_retained_slice(&events), NSArray::<AnyObject>::new()); let a: Allocated<AnyObject> = msg_send![pattern, alloc];
    let pat: Option<Obj> = msg_send![a, initWithEvents: &*events, parameters: &*empty, error: none]; let pat = pat?;
    let player: Option<Obj> = msg_send![engine, createPlayerWithPattern: &*pat, error: none]; let player = player?; let ok: bool = msg_send![&*player, startAtTime: 0.0f64, error: none]; ok.then_some(player)
}

/// Checks the whole path on a real Mac without a real controller: the framework can make a controller whose buttons are written by hand.
/// Returns a short report; Err says what does not work. Main thread.
pub fn self_test() -> Result<String, String> {
    let mut s = GcSource::new().ok_or("GameController framework not found")?; let mut ev = vec![]; s.poll(&mut ev); let real = ev.iter().filter(|e| matches!(e, PadEvent::Connected(_))).count();
    // SAFETY: snapshot controllers accept writes through the documented setters.
    unsafe {
        let c: Option<Obj> = msg_send![s.class, controllerWithExtendedGamepad]; let c = c.ok_or("no snapshot controller")?; let (live, info) = Live::attach(9999, c, &s.queue, &s.shared).ok_or("snapshot has no sticks or buttons")?;
        let n = live.buttons.len(); let south = live.buttons.iter().find(|b| b.btn == PadBtn::South).ok_or("no south button")?.obj.clone();
        for v in [1.0f32, 0.0] { let _: () = msg_send![&*south, setValue: v]; } let _: () = msg_send![&*live.axes[0], setValue: 0.5f32]; let (l, _) = live.sticks(); if (l.x - 0.5).abs() > 0.01 { return Err(format!("stick reads {} instead of 0.5", l.x)) }
        std::thread::sleep(Duration::from_millis(60)); let got: Vec<bool> = s.shared.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|r| r.pad == 9999 && r.btn == PadBtn::South).map(|r| r.pressed).collect();
        Ok(format!("{real} real controller(s); snapshot '{}' {:?} with {n} buttons; press and release inside one frame reported as {got:?} ({})", info.name, info.family, if got == [true, false] { "complete" } else { "INCOMPLETE: check with a real controller" }))
    }
}
