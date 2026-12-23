//! Everything that keeps one state from cutting hard into the next: a full-screen veil for changes of place, camera moves for changes of subject.
use pal_core::{math::*, scene::*, *};

/// A quick dip to ink. Closing covers a swap; opening reveals what came after.
#[derive(Default)]
pub struct Veil { pub a: f32, close: bool, hold: f32 }
const CLOSE: f32 = 0.20;
const OPEN: f32 = 0.42;
impl Veil {
    pub fn close(&mut self) { self.close = true }
    pub fn open(&mut self) { self.close = false }
    pub fn shut(&self) -> bool { self.close && self.a >= 1.0 && self.hold > 0.03 }
    pub fn clear(&mut self) { *self = Veil::default() }
    pub fn update(&mut self, dt: f32) {
        // A long frame right after a swap (first use of new content) must not swallow the fade.
        let dt = dt.min(1.0 / 30.0); self.a = (self.a + if self.close { dt / CLOSE } else { -dt / OPEN }).clamp(0.0, 1.0); self.hold = if self.a >= 1.0 { self.hold + dt } else { 0.0 };
    }
    pub fn draw(&self, size: Vec2, out: &mut UiDrawList) {
        if self.a <= 0.0 { return } let a = smoothstep(0.0, 1.0, self.a); let (w, h) = (size.x, size.y); let first = out.verts.len() as u32; let c = [0x0A, 0x10, 0x20, (a * 255.0) as u8];
        for (x, y) in [(0., 0.), (w, 0.), (w, h), (0., 0.), (w, h), (0., h)] { out.verts.push(UiVertex { pos: [x, y], uv: [0.0; 2], color: c, mode: 0, rect: [x - w * 0.5, y - h * 0.5, w, h], extra: [0.0; 4] }) }
        out.cmds.push(UiCmd { tex: UiTex::None, first, count: 6, scissor: None });
    }
}

pub fn mix(a: &Camera, b: &Camera, t: f32) -> Camera { Camera { pos: a.pos.lerp(b.pos, t), rot: a.rot.slerp(b.rot, t), fov_y: lerp(a.fov_y, b.fov_y, t), near: a.near.min(b.near) } }

/// Moves the camera from where it was to a new subject instead of cutting. Rises on the way so it clears walls between the two.
#[derive(Default)]
pub struct Fly(Option<(Camera, f32, f32)>);
impl Fly {
    pub fn start(&mut self, from: Camera, dist: f32) { self.0 = Some((from, 0.0, (0.55 + dist * 0.006).min(1.3))) }
    pub fn active(&self) -> bool { self.0.is_some() }
    pub fn apply(&mut self, to: Camera, dt: f32) -> Camera {
        let Some((from, t, dur)) = &mut self.0 else { return to }; *t += dt / *dur; if *t >= 1.0 { self.0 = None; return to }
        let k = smoothstep(0.0, 1.0, *t); let mut c = mix(from, &to, k); c.pos.y += (std::f32::consts::PI * k).sin() * (from.pos.distance(to.pos) * 0.10).min(9.0); c
    }
}

/// "Outlast the squall" made visible: once the match is won the wall rolls back out to sea and is gone.
pub fn clearing_squall(radius: f32, won: Option<f32>) -> Option<f32> { let Some(t) = won else { return Some(radius) }; (t < 3.6).then(|| radius + 1100.0 * smoothstep(0.4, 3.6, t).powi(2)) }

#[cfg(test)]
mod t { use super::*;
    #[test] fn veil_covers_before_it_reports_shut() { let mut v = Veil::default(); v.close(); let mut n = 0; while !v.shut() { v.update(1.0 / 60.0); n += 1; assert!(n < 40) } assert_eq!(v.a, 1.0); v.open(); for _ in 0..40 { v.update(1.0 / 60.0) } assert_eq!(v.a, 0.0); let mut d = UiDrawList::default(); v.draw(vec2(10., 10.), &mut d); assert!(d.cmds.is_empty()) }
    #[test] fn fly_starts_at_the_old_view_and_ends_at_the_new() { let a = Camera::default(); let mut b = a; b.pos += vec3(30.0, 0.0, 0.0); let mut f = Fly::default(); f.start(a, 30.0); assert!(f.apply(b, 1e-4).pos.distance(a.pos) < 0.1); for _ in 0..120 { f.apply(b, 1.0 / 60.0); } assert!(!f.active()); assert_eq!(f.apply(b, 0.01).pos, b.pos) }
}
