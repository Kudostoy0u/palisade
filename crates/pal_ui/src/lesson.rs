//! The hint for newcomers: keys and words on one chip, right below the crosshair and beside the player. What it says and when it comes is decided
//! in pal_app (connect/guide.rs). The game's own short hints (`hint` in hud.rs) have the same place and go first.
use crate::draw::*;
use crate::motion::{ease, step, BASE};
use crate::{Cx, Ui};
use glam::vec2;
use pal_core::options::LessonPart;

/// Height of the chip and of a key on it; free space between two parts and at both ends; design units.
const HIGH: f32 = 36.0;
const KEY: f32 = 22.0;
const GAP: f32 = 8.0;
const END: f32 = 14.0;
/// Below the crosshair, one line lower than the short hints, and how far it reaches to the left of the middle.
const BELOW: f32 = 74.0;
const LEFT: f32 = 14.0;

/// What is on show; it keeps its words while it fades.
#[derive(Default)]
pub(crate) struct State { parts: Vec<LessonPart>, k: f32 }

impl Ui {
    pub(crate) fn lesson(&mut self, cx: &mut Cx) {
        let want = &cx.h.lesson;
        let other = self.an.hint_k > 0.0 || cx.h.edit.is_some() || cx.h.ending.is_some() || cx.h.spectating.is_some();
        let on = !want.is_empty() && !other && (*want == self.learn.parts || self.learn.k == 0.0);
        if on && *want != self.learn.parts { self.learn.parts.clone_from(want) }
        step(&mut self.learn.k, on, BASE, cx.dt);
        let k = ease(self.learn.k);
        if k < 0.01 { return }
        let words = T::label(LAB);
        let width = |p: &Painter, part: &LessonPart| match part { LessonPart::Key(key) => key_w(p, KEY, key), LessonPart::Text(text) => p.tw(words, text) };
        let inner: f32 = self.learn.parts.iter().map(|part| width(&cx.p, part) + GAP).sum::<f32>() - GAP;
        let rise = if self.still { 0.0 } else { 6.0 * (1.0 - k) };
        let chip = r(cx.w * 0.5 - LEFT, cx.hh * 0.5 + BELOW + rise, inner + 2.0 * END, HIGH);
        let solid = std::mem::replace(&mut cx.p.alpha, k);
        cx.p.panel(chip, 9.0, Cut::Tr, 1.1);
        cx.p.rect(r(chip.x, chip.y, 3.0, chip.h), 0.0, pal::AMBER);
        let mut x = chip.x + END;
        for part in &self.learn.parts {
            let w = width(&cx.p, part);
            match part {
                LessonPart::Key(key) => { cx.p.key(vec2(x + w * 0.5, chip.cy()), KEY, key, 0.0); }
                LessonPart::Text(text) => { cx.p.textc(words, x, chip.cy(), text); }
            }
            x += w + GAP;
        }
        cx.p.alpha = solid;
    }
}
