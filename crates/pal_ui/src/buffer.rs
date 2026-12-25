//! The buffer of a match without building: a third strip above health and shield.
//!
//! It takes hits first and comes back by itself, so it looks like nothing one could pick up: a thin band of
//! sailcloth, on the same scale as the bars below it. 25 points are as wide as one stake of health.

use crate::{draw::*, *};

/// Points on one part of the strip, as on one stake of health.
const PART: f32 = 25.0;
/// Height of the strip, and the free height below it, design units.
const HEIGHT: f32 = 6.0;
const AWAY: f32 = 4.0;
/// Light and shaded side of the cloth, and what a hit has just torn off.
const LIGHT: u32 = 0xFFF1CF;
const SHADE: u32 = 0xE0BE86;
const LOST: u32 = 0xFFD8C8;
/// The number behind the strip: its size, and how far its middle lies above the bars, design units.
const NUMBER: f32 = 18.0;
const NUMBER_UP: f32 = 10.0;

impl Ui {
    /// Follows the points. A match with building has none, and the strip is gone at once.
    pub(crate) fn track_buffer(&mut self, points: Option<(f32, f32)>, dt: f32) {
        let now = points.map_or(0.0, |(now, _)| now.max(0.0));
        if points.is_none() || self.an.buffer_full == 0.0 {
            self.an.buffer.snap(now);
        }
        self.an.buffer_full = points.map_or(0.0, |(_, full)| full.max(0.0));
        self.an.buffer.update(now, dt);
        if self.still {
            self.an.buffer.rest();
        }
    }

    /// `foot` = left end of the strip's lower edge plus the free height; `part` and `gap` are those of the bars.
    pub(crate) fn buffer(&self, p: &mut Painter, foot: Vec2, part: f32, gap: f32) {
        let bar = &self.an.buffer;
        let mut from = 0.0;
        let mut x = foot.x;
        while from < self.an.buffer_full - 0.5 {
            let whole = (self.an.buffer_full - from).min(PART);
            let area = r(x, foot.y - AWAY - HEIGHT, part * whole / PART, HEIGHT);
            let share = |points: f32| ((points - from) / whole).clamp(0.0, 1.0) * area.w;
            p.shadow_cut(area, 6.0, 0.30, 3.0, Cut::Tr);
            p.shape(area, Bx { cut: 3.0, top: fade(pal::DEEP, 0.80), bot: fade(pal::DEEP, 0.80), ..Bx::S });
            p.set_clip(Some((area, 0.0, 3.0, Cut::Tr)));
            p.rect(R { w: share(bar.trail), ..area }, 0.0, fade(hex(LOST), 0.80));
            p.vgrad(R { w: share(bar.v), ..area }, hex(LIGHT), hex(SHADE));
            p.set_clip(None);
            x += part + gap;
            from += PART;
        }
        if self.an.buffer_full > 0.0 {
            let style = T::label(NUMBER).col(hex(LIGHT)).world();
            p.textc(style, x + 5.0, foot.y - NUMBER_UP, &format!("{}", bar.v.ceil().max(0.0) as u32));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(points: Option<(f32, f32)>) -> usize {
        let (mut ui, _) = Ui::new();
        let state = HudState {
            screen: Screen::Playing,
            size: vec2(1280.0, 832.0),
            dt: 1.0 / 60.0,
            build_off: points.is_some(),
            buffer: points,
            ..Default::default()
        };
        // the first frames ease things in; both kinds of match do that alike
        (0..30).fold(0, |_, _| {
            let mut list = UiDrawList::default();
            ui.frame(&state, &mut list);
            list.verts.len()
        })
    }

    /// The strip stands there full, half full and empty, and only in a match without building.
    #[test]
    fn the_strip_belongs_to_a_match_without_building() {
        let none = drawn(None);
        for points in [0.0, 20.0, 50.0] {
            assert_ne!(drawn(Some((points, 50.0))), none, "{points}");
        }
        drawn(Some((f32::NAN, f32::NAN)));
    }
}
