//! The glint of a scope that is pointed at somebody: a small four-pointed star at the front lens, a fair warning that can be seen from afar.
use crate::*;
use pal_core::math::smoothstep;
use std::f32::consts::TAU;

/// Seconds from the scope coming up to the full star, and from its lowering to nothing: short enough for "at once", long enough that somebody walking behind a fence does not make it blink.
const RISE: f32 = 0.25; const FALL: f32 = 0.05;
/// One breath of the star, seconds, and how far it sinks between two.
const BEAT: f32 = 1.2; const LOW: f32 = 0.60;
/// Span of the star as a share of the picture's height: on 1600 x 1000 that is 10 pixels at 200 m and beyond, 16 from near; still 8 on 800 lines.
const FAR: f32 = 10.0 / 1000.0; const NEAR: f32 = 16.0 / 1000.0;
/// Pale warm white.
const LENS: u32 = 0xFFF1D6;
const MOST: usize = 100;

pub(crate) struct Glint { actor: u32, lens: Vec3, want: f32, k: f32, seen: bool }

impl Fx {
    /// `k` = how strongly the scope of `actor` glints for this camera, 0 to 1; `lens` = the middle of its front lens. Once per picture and actor, before `update`; whoever is not named goes out.
    pub fn glint(&mut self, actor: u32, lens: Vec3, k: f32) {
        if !ok(lens) || !k.is_finite() { return } let k = k.clamp(0.0, 1.0);
        if let Some(g) = self.glints.iter_mut().find(|g| g.actor == actor) { g.lens = lens; g.want = k; g.seen = true }
        else if k > 0.0 && self.glints.len() < MOST { self.glints.push(Glint { actor, lens, want: k, k: 0.0, seen: true }) }
    }
    pub(crate) fn step_glints(&mut self, dt: f32) {
        let mut all = std::mem::take(&mut self.glints); let half = (self.cam.fov_y * 0.5).tan(); let (right, up) = (self.cam.rot * Vec3::X, self.cam.rot * Vec3::Y);
        for g in &mut all {
            let want = if g.seen { g.want } else { 0.0 }; g.seen = false;
            g.k = if want > g.k { (g.k + dt / RISE).min(want) } else { (g.k - dt / FALL).max(want) }; if g.k < 0.01 { continue }
            let to = g.lens - self.cam.pos; let z = to.dot(self.view.fwd); if z < 1.0 { continue }
            // everybody breathes at his own time, or two scopes side by side would look like one lamp
            let beat = LOW + (1.0 - LOW) * (0.5 + 0.5 * ((self.time / BEAT + (g.actor % 7) as f32 * 0.37) * TAU).sin());
            let share = NEAR + (FAR - NEAR) * smoothstep(40.0, 200.0, z); let wide = share * 2.0 * half * z * (0.8 + 0.2 * beat);
            // the haze takes light away on the long way here; the star gives it back, so that it stands out just as well at 300 m
            let bright = beat * g.k * (1.0 + z / 220.0); let c = hex(LENS, 1.0); let at = g.lens - to.normalize_or_zero() * 0.12;
            // drawn last of all at its place: rain and dust between the two never cover it. The pool of light round it is wider and faint
            if self.view.depth(at, wide).is_none() { continue }
            // a star with four points: two crossed needles, the upright one longer, a small hot middle; the pool of light is only a breath, or all of it reads as a round lamp
            let arm = c * 5.0 * bright; let k = g.k; let mut put = |size: f32, sprite: u32, col: Vec3, a: f32, stretch: Vec3| self.now.push((0.05, Particle { pos: at.to_array(), size, color: [col.x, col.y, col.z, a], stretch: stretch.to_array(), rot: 0.0, sprite, additive: 0.95, lit: 0.0, soft: 0.0 }));
            put(wide * 1.5, spr::GLOW, c * 1.2 * bright, 0.12 * k, Vec3::ZERO); put(wide * 2.7, spr::SPARKLE, arm, k, Vec3::ZERO); put(wide * 0.11, spr::GLOW_CORE, arm, k, up * wide * 1.9); put(wide * 0.11, spr::GLOW_CORE, arm, k, right * wide * 1.4);
        }
        all.retain(|g| g.k >= 0.01 || g.want > 0.0); self.glints = all;
    }
}
