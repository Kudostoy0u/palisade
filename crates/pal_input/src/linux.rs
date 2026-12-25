//! Controllers on Linux, straight from the kernel (`/dev/input/event*`, "evdev"): no library. Linux only; everything that can be tested elsewhere lives in `pads.rs`.
//!
//! The kernel keeps every press in the device's own queue, so one shorter than a frame is never missed. New devices are looked for once a second.
//! A desktop lets the person at the screen read their controller; without that right it is simply not there.
use crate::{keys::*, pads::*, rumble::Rumble};
use glam::Vec2;
use std::{collections::HashMap, ffi::{c_int, c_ulong, c_void}, fs::File, io::{Read, Write}, os::{fd::AsRawFd, unix::fs::OpenOptionsExt}, path::PathBuf, time::{Duration, Instant}};

extern "C" { fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int; }
const NONBLOCK: c_int = 0o4000;
/// linux/input.h: how a question to a device is numbered.
const fn ask(write: bool, nr: u32, size: usize) -> c_ulong { (((if write { 1 } else { 2 }) << 30) | ((size as u32) << 16) | ((b'E' as u32) << 8) | nr) as c_ulong }
// linux/input-event-codes.h
const SYN: u16 = 0; const KEY: u16 = 1; const ABS: u16 = 3; const FF: u16 = 0x15;
const DROPPED: u16 = 3;
const X: u16 = 0; const Y: u16 = 1; const Z: u16 = 2; const RX: u16 = 3; const RY: u16 = 4; const RZ: u16 = 5; const GAS: u16 = 9; const BRAKE: u16 = 10; const HAT_X: u16 = 16; const HAT_Y: u16 = 17;
const AXES: [u16; 10] = [X, Y, Z, RX, RY, RZ, GAS, BRAKE, HAT_X, HAT_Y];
const SOUTH: u16 = 0x130;
const RUMBLE: usize = 0x50;
/// One event of a 64-bit kernel: time (16 bytes), kind, code, value.
const EVENT: usize = 24;

/// What one device means by its codes.
struct Map { /// Microsoft's driver calls X "north" and Y "west", every other one names the place
    swapped: bool, /// triggers and right stick: (Z, RZ) with (RX, RY), or (BRAKE, GAS) with (Z, RZ)
    apart: bool, analog: bool, low: HashMap<u16, (f32, f32)>, left: Vec2, right: Vec2, hat: [i32; 2] }
impl Map {
    fn button(&self, code: u16) -> Option<PadBtn> {
        use PadBtn::*;
        Some(match code { 0x130 => South, 0x131 => East, 0x133 => if self.swapped { West } else { North }, 0x134 => if self.swapped { North } else { West }, 0x136 => L1, 0x137 => R1,
            0x138 if !self.analog => L2, 0x139 if !self.analog => R2, 0x13a => View, 0x13b => Menu, 0x13d => L3, 0x13e => R3, 0x220 => Up, 0x221 => Down, 0x222 => Left, 0x223 => Right,
            0x2c0 => Paddle1, 0x2c1 => Paddle2, 0x2c2 => Paddle3, 0x2c3 => Paddle4, 0xa7 => Share, _ => return None })
    }
    /// One event of the device as events of ours. True: the sticks moved, their place is told once per call of `poll`.
    fn take(&mut self, pad: PadId, kind: u16, code: u16, value: i32, at: Instant, out: &mut Vec<PadEvent>) -> bool {
        let press = |btn, v: f32, out: &mut Vec<PadEvent>| out.push(PadEvent::Button { pad, btn, value: v, pressed: v > 0.5, at });
        if kind == KEY { if let (Some(b), 0 | 1) = (self.button(code), value) { press(b, value as f32, out) } return false }
        if kind != ABS { return false }
        if code == HAT_X || code == HAT_Y {
            let i = (code == HAT_Y) as usize; let (old, new) = (self.hat[i], value.signum()); self.hat[i] = new; let of = [[PadBtn::Left, PadBtn::Right], [PadBtn::Up, PadBtn::Down]][i];
            if old != new { if old != 0 { press(of[(old > 0) as usize], 0.0, out) } if new != 0 { press(of[(new > 0) as usize], 1.0, out) } } return false
        }
        let Some(&(min, max)) = self.low.get(&code) else { return false }; let part = ((value as f32 - min) / (max - min)).clamp(0.0, 1.0); let both = part * 2.0 - 1.0;
        let (l2, r2, rx, ry) = if self.apart { (Z, RZ, RX, RY) } else { (BRAKE, GAS, Z, RZ) };
        if code == l2 { press(PadBtn::L2, part, out) } else if code == r2 { press(PadBtn::R2, part, out) }
        // y points down in the kernel, up in the game
        else if code == X { self.left.x = both } else if code == Y { self.left.y = -both } else if code == rx { self.right.x = both } else if code == ry { self.right.y = -both } else { return false }
        code != l2 && code != r2
    }
}

struct Dev { id: PadId, path: PathBuf, file: File, map: Map, effect: Option<i16> }
impl Dev {
    /// None: no controller, or not ours to read.
    fn open(path: PathBuf, id: PadId) -> Option<(Dev, PadInfo)> {
        let way = |w: bool| std::fs::OpenOptions::new().read(true).write(w).custom_flags(NONBLOCK).open(&path);
        let (file, writes) = match way(true) { Ok(f) => (f, true), Err(_) => (way(false).ok()?, false) }; let fd = file.as_raw_fd();
        let bits = |kind: u16| { let mut b = [0u8; 96]; /* SAFETY: the kernel writes at most the size named in the question. */ unsafe { ioctl(fd, ask(false, 0x20 + kind as u32, 96), b.as_mut_ptr()) }; b };
        let has = |b: &[u8; 96], n: usize| b[n / 8] >> (n % 8) & 1 == 1;
        let (keys, abs) = (bits(KEY), bits(ABS)); if !has(&keys, SOUTH as usize) || !has(&abs, X as usize) { return None }
        let (mut name, mut ident) = ([0u8; 128], [0u16; 4]);
        // SAFETY: as above; `ident` is bus, maker, product, version.
        unsafe { ioctl(fd, ask(false, 0x06, 128), name.as_mut_ptr()); ioctl(fd, ask(false, 0x02, 8), ident.as_mut_ptr()); }
        let name = String::from_utf8_lossy(&name).trim_end_matches('\0').trim().to_string(); let family = match ident[1] { 0x054c => Family::Shapes, 0x057e => Family::Mirrored, _ => Family::detect(&name, "") };
        let mut low = HashMap::new();
        for a in AXES { if has(&abs, a as usize) { let mut i = [0i32; 6]; /* SAFETY: struct input_absinfo is six numbers: value, min, max, fuzz, flat, resolution. */ if unsafe { ioctl(fd, ask(false, 0x40 + a as u32, 24), i.as_mut_ptr()) } >= 0 && i[2] > i[1] { low.insert(a, (i[1] as f32, i[2] as f32)); } } }
        let apart = low.contains_key(&RX); let analog = low.contains_key(if apart { &Z } else { &BRAKE }); let n = name.to_lowercase(); // the driver decides, not the maker: many pads of other makers run on `xpad`; the other two are for Bluetooth, where another driver speaks the same way
        let xpad = path.file_name().and_then(|f| std::fs::read_link(std::path::Path::new("/sys/class/input").join(f).join("device/device/driver")).ok()).is_some_and(|d| d.ends_with("xpad"));
        let swapped = xpad || ident[1] == 0x045e || n.contains("x-box") || n.contains("xbox");
        let rumble = writes && has(&bits(FF), RUMBLE); let info = PadInfo { id, name: if name.is_empty() { "Controller".into() } else { name }, family, rumble };
        Some((Dev { id, path, file, map: Map { swapped, apart, analog, low, left: Vec2::ZERO, right: Vec2::ZERO, hat: [0; 2] }, effect: None }, info))
    }
    /// Where every button and stick stands now, for when the kernel's queue ran over. Not after connecting: until its first report a device may answer 0
    /// for a stick that goes from 0 to 255, and the player would walk off by himself.
    fn state(&mut self, at: Instant, out: &mut Vec<PadEvent>) {
        let fd = self.file.as_raw_fd(); let mut keys = [0u8; 96];
        // SAFETY: the kernel writes at most the 96 bytes named in the question.
        if unsafe { ioctl(fd, ask(false, 0x18, 96), keys.as_mut_ptr()) } >= 0 { for c in (SOUTH..0x13f).chain(0x220..0x224).chain(0x2c0..0x2c4) { self.map.take(self.id, KEY, c, (keys[c as usize / 8] >> (c % 8) & 1) as i32, at, out); } }
        // SAFETY: six numbers, see `open`.
        for a in AXES { let mut i = [0i32; 6]; if self.map.low.contains_key(&a) && unsafe { ioctl(fd, ask(false, 0x40 + a as u32, 24), i.as_mut_ptr()) } >= 0 { self.map.take(self.id, ABS, a, i[0], at, out); } }
        out.push(PadEvent::Sticks { pad: self.id, left: self.map.left, right: self.map.right });
    }
    /// False: the device is gone.
    fn read(&mut self, out: &mut Vec<PadEvent>) -> bool {
        let (mut buf, at, mut moved) = ([0u8; EVENT * 64], Instant::now(), false);
        loop {
            let n = match self.file.read(&mut buf) { Ok(0) => return false, Ok(n) => n, Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break, Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue, Err(_) => return false };
            for e in buf[..n].chunks_exact(EVENT) { let (kind, code, value) = event(e); if (kind, code) == (SYN, DROPPED) { self.state(at, out) } else { moved |= self.map.take(self.id, kind, code, value, at, out) } }
        }
        if moved { out.push(PadEvent::Sticks { pad: self.id, left: self.map.left, right: self.map.right }) } true
    }
    fn shake(&mut self, r: Rumble) {
        #[repr(C, align(8))] struct Effect { kind: u16, id: i16, rest: [u16; 3], ms: u16, wait: u16, pad: u16, strong: u16, weak: u16, more: [u16; 14] }
        const _: () = assert!(std::mem::size_of::<Effect>() == 48);
        let f = |v: f32| (v.clamp(0.0, 1.0) * 65535.0) as u16;
        let mut e = Effect { kind: RUMBLE as u16, id: self.effect.unwrap_or(-1), rest: [0; 3], ms: (r.secs.clamp(0.0, 5.0) * 1000.0) as u16, wait: 0, pad: 0, strong: f(r.low), weak: f(r.high), more: [0; 14] };
        // SAFETY: struct ff_effect of a 64-bit kernel, 48 bytes; the kernel fills in `id`.
        if unsafe { ioctl(self.file.as_raw_fd(), ask(true, 0x80, 48), &mut e as *mut Effect as *mut c_void) } < 0 { return }
        self.effect = Some(e.id); let mut b = [0u8; EVENT]; b[16..18].copy_from_slice(&FF.to_ne_bytes()); b[18..20].copy_from_slice(&(e.id as u16).to_ne_bytes()); b[20..24].copy_from_slice(&1i32.to_ne_bytes()); let _ = self.file.write_all(&b);
    }
}
fn event(e: &[u8]) -> (u16, u16, i32) { (u16::from_ne_bytes([e[16], e[17]]), u16::from_ne_bytes([e[18], e[19]]), i32::from_ne_bytes([e[20], e[21], e[22], e[23]])) }

pub struct EvdevSource { devs: Vec<Dev>, /// looked at and no controller
    others: Vec<PathBuf>, next: Instant, ids: PadId }
impl EvdevSource {
    #[allow(clippy::new_without_default)]
    pub fn new() -> EvdevSource { EvdevSource { devs: vec![], others: vec![], next: Instant::now(), ids: 0 } }
    fn look(&mut self, out: &mut Vec<PadEvent>) {
        let mut all: Vec<PathBuf> = std::fs::read_dir("/dev/input").into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("event"))).collect(); all.sort();
        self.others.retain(|p| all.contains(p));
        for p in all {
            if self.others.contains(&p) || self.devs.iter().any(|d| d.path == p) { continue }
            let Some((d, info)) = Dev::open(p.clone(), self.ids) else {
                // a device that has just come may be readable a moment later: asked again as long as it is young
                let young = p.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a < Duration::from_secs(5))); if !young { self.others.push(p) } continue
            };
            self.ids += 1; out.push(PadEvent::Connected(info)); self.devs.push(d);
        }
    }
}
impl PadSource for EvdevSource {
    fn poll(&mut self, out: &mut Vec<PadEvent>) {
        if Instant::now() >= self.next { self.next = Instant::now() + Duration::from_secs(1); self.look(out) }
        self.devs.retain_mut(|d| { let there = d.read(out); if !there { out.push(PadEvent::Disconnected(d.id)) } there });
    }
    fn rumble(&mut self, id: PadId, r: Rumble) { if let Some(d) = self.devs.iter_mut().find(|d| d.id == id) { d.shake(r) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    fn map(swapped: bool, apart: bool) -> Map { let mut low: HashMap<u16, (f32, f32)> = [(X, (-32768.0, 32767.0)), (Y, (-32768.0, 32767.0)), (Z, (0.0, 255.0)), (RZ, (0.0, 255.0))].into(); if apart { low.insert(RX, (-32768.0, 32767.0)); low.insert(RY, (-32768.0, 32767.0)); } else { low.insert(BRAKE, (0.0, 1023.0)); low.insert(GAS, (0.0, 1023.0)); } Map { swapped, apart, analog: true, low, left: Vec2::ZERO, right: Vec2::ZERO, hat: [0; 2] } }
    fn run(m: &mut Map, all: &[(u16, u16, i32)]) -> Vec<(PadBtn, f32, bool)> { let mut o = vec![]; for &(k, c, v) in all { m.take(1, k, c, v, Instant::now(), &mut o); } o.into_iter().filter_map(|e| match e { PadEvent::Button { btn, value, pressed, .. } => Some((btn, value, pressed)), _ => None }).collect() }
    #[test]
    fn buttons_are_named_by_their_place() {
        assert_eq!(run(&mut map(false, true), &[(KEY, 0x133, 1), (KEY, 0x134, 1), (KEY, 0x134, 2)]), [(PadBtn::North, 1.0, true), (PadBtn::West, 1.0, true)]);
        assert_eq!(run(&mut map(true, true), &[(KEY, 0x133, 1), (KEY, 0x134, 0)]), [(PadBtn::West, 1.0, true), (PadBtn::North, 0.0, false)]);
        assert!(run(&mut map(true, true), &[(KEY, 0x138, 1), (KEY, 0x110, 1), (4, 4, 9)]).is_empty(), "the trigger's own axis speaks for it");
    }
    #[test]
    fn sticks_triggers_and_cross() {
        for apart in [true, false] {
            let mut m = map(false, apart); let (l, r, rx, ry, full, top) = if apart { (Z, RZ, RX, RY, 255, 32767) } else { (BRAKE, GAS, Z, RZ, 1023, 255) };
            assert_eq!(run(&mut m, &[(ABS, l, full), (ABS, r, 0), (ABS, X, 32767), (ABS, Y, -32768), (ABS, rx, top), (ABS, ry, top)]), [(PadBtn::L2, 1.0, true), (PadBtn::R2, 0.0, false)]);
            assert_eq!((m.left, m.right), (vec2(1.0, 1.0), vec2(1.0, -1.0)));
        }
        assert_eq!(run(&mut map(false, true), &[(ABS, HAT_X, -1), (ABS, HAT_X, 1), (ABS, HAT_Y, 1), (ABS, HAT_X, 0)]), [(PadBtn::Left, 1.0, true), (PadBtn::Left, 0.0, false), (PadBtn::Right, 1.0, true), (PadBtn::Down, 1.0, true), (PadBtn::Right, 0.0, false)]);
    }
    #[test]
    fn bytes_become_events() { let mut b = [0u8; EVENT]; b[16] = 1; b[18] = 0x30; b[19] = 1; b[20..24].copy_from_slice(&(-5i32).to_ne_bytes()); if cfg!(target_endian = "little") { assert_eq!(event(&b), (KEY, SOUTH, -5)) } }
    #[test]
    fn a_machine_without_controllers_is_quiet() { let mut s = EvdevSource::new(); let mut o = vec![]; s.poll(&mut o); s.poll(&mut o); s.rumble(99, Rumble { low: 1.0, high: 1.0, secs: 0.1 }); assert!(o.iter().all(|e| !matches!(e, PadEvent::Disconnected(_)))) }
}
