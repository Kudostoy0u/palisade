//! Controllers: which are there, which one is in use, and their events. Works the same with Apple's framework, with none, and in tests.
use crate::{input::*, keys::*, rumble::*, stick};
use glam::Vec2;
use std::time::Instant;

/// One connection of one device; a pad that comes back gets a new id.
pub type PadId = u32;
#[derive(Clone, PartialEq, Debug)]
pub struct PadInfo { pub id: PadId, /// as the maker names it, for "Controller connected: ..."
    pub name: String, pub family: Family, pub rumble: bool }
#[derive(Clone, PartialEq, Debug)]
pub enum PadEvent { Connected(PadInfo), Disconnected(PadId), /// `value` 0..1 for triggers; the device's own opinion in `pressed`
    Button { pad: PadId, btn: PadBtn, value: f32, pressed: bool, at: Instant }, /// newest positions, y up
    Sticks { pad: PadId, left: Vec2, right: Vec2 } }
pub trait PadSource {
    /// Append everything since the last call, in order. Main thread, once per frame, must not block.
    fn poll(&mut self, out: &mut Vec<PadEvent>);
    fn rumble(&mut self, _: PadId, _: Rumble) {}
}
/// No controllers: systems without a source, automation.
pub struct NoPads;
impl PadSource for NoPads { fn poll(&mut self, _: &mut Vec<PadEvent>) {} }
/// What the player should be told.
#[derive(Clone, PartialEq, Debug)]
pub enum PadNotice { Connected(String), /// `in_use`: the player was holding it; pause the match
    Disconnected { name: String, in_use: bool } }

struct Pad { info: PadInfo, trig: [bool; 2], value: [f32; 2], l: Vec2, r: Vec2 }
pub struct Pads { src: Box<dyn PadSource>, pads: Vec<Pad>, active: Option<PadId>, buf: Vec<PadEvent>, mix: Mixer }
impl Default for Pads { fn default() -> Self { Self::system() } }
impl Pads {
    /// Apple's GameController framework on macOS, the kernel's devices on Linux, nothing elsewhere.
    pub fn system() -> Pads {
        #[cfg(target_os = "macos")] if let Some(s) = crate::mac::GcSource::new() { return Pads::with(Box::new(s)) }
        #[cfg(target_os = "linux")] let src = Box::new(crate::linux::EvdevSource::new());
        #[cfg(not(target_os = "linux"))] let src = Box::new(NoPads);
        Pads::with(src)
    }
    pub fn with(src: Box<dyn PadSource>) -> Pads { Pads { src, pads: vec![], active: None, buf: vec![], mix: Mixer::default() } }
    pub fn list(&self) -> impl Iterator<Item = &PadInfo> { self.pads.iter().map(|p| &p.info) }
    /// The pad last used.
    pub fn active(&self) -> Option<&PadInfo> { self.pads.iter().find(|p| Some(p.info.id) == self.active).map(|p| &p.info) }
    fn take_over(&mut self, id: PadId, input: &mut Input) { if self.active != Some(id) { self.active = Some(id); input.release_pad() } }
    /// Call at the start of every frame, before anything reads `input`.
    pub fn update(&mut self, input: &mut Input, dt: f32) -> Vec<PadNotice> {
        let mut out = vec![]; self.mix.update(dt); let mut buf = std::mem::take(&mut self.buf); buf.clear(); self.src.poll(&mut buf); let point = input.prefs().pad.trigger;
        for e in buf.drain(..) { match e {
            PadEvent::Connected(info) => { self.pads.retain(|p| p.info.id != info.id); out.push(PadNotice::Connected(info.name.clone())); self.pads.push(Pad { info, trig: [false; 2], value: [0.0; 2], l: Vec2::ZERO, r: Vec2::ZERO }) }
            PadEvent::Disconnected(id) => if let Some(i) = self.pads.iter().position(|p| p.info.id == id) { let p = self.pads.remove(i); let in_use = self.active == Some(id) && input.using().device() == crate::Device::Pad; if self.active == Some(id) { self.active = None; input.release_pad() } out.push(PadNotice::Disconnected { name: p.info.name, in_use }) }
            PadEvent::Button { pad, btn, value, pressed, at } => {
                let Some(p) = self.pads.iter_mut().find(|p| p.info.id == pad) else { continue }; let f = p.info.family;
                let (now, was) = if btn.is_trigger() { let i = (btn == PadBtn::R2) as usize; let was = p.trig[i]; p.value[i] = value; p.trig[i] = stick::trigger(value, was, point); (p.trig[i], was) } else { (pressed, !pressed) };
                if now == was { continue } if now { self.take_over(pad, input) } if self.active == Some(pad) { input.pad_button(btn, now, at, f) }
            }
            PadEvent::Sticks { pad, left, right } => { let Some(p) = self.pads.iter_mut().find(|p| p.info.id == pad) else { continue }; p.l = left; p.r = right; if left.length().max(right.length()) > 0.5 { let quiet = self.pads.iter().find(|q| Some(q.info.id) == self.active).is_none_or(|q| q.l.length().max(q.r.length()) < 0.5); if quiet { self.take_over(pad, input) } } }
        } }
        self.buf = buf;
        if let Some(p) = self.pads.iter().find(|p| Some(p.info.id) == self.active) { input.sticks(p.l, p.r, p.info.family); input.triggers(p.value[0], p.value[1]) }
        out
    }
    /// Shake the pad in use, if the player is using one.
    pub fn rumble(&mut self, r: Rumble, input: &Input) { if input.using().device() != crate::Device::Pad { return } if let (Some(id), Some(r)) = (self.active, self.mix.offer(r, input.prefs().pad.rumble)) { self.src.rumble(id, r) } }
}
/// A source fed by hand: tests and automation.
#[derive(Clone, Default)]
pub struct Scripted { pub queue: std::sync::Arc<std::sync::Mutex<Vec<PadEvent>>>, pub shaken: std::sync::Arc<std::sync::Mutex<Vec<(PadId, Rumble)>>> }
impl Scripted { pub fn push(&self, e: PadEvent) { self.queue.lock().unwrap_or_else(|e| e.into_inner()).push(e) } }
impl PadSource for Scripted { fn poll(&mut self, out: &mut Vec<PadEvent>) { out.append(&mut self.queue.lock().unwrap_or_else(|e| e.into_inner())) } fn rumble(&mut self, id: PadId, r: Rumble) { self.shaken.lock().unwrap_or_else(|e| e.into_inner()).push((id, r)) } }
