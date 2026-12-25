//! The levelling staff beside the view: height in free fall, under the glider and in the plane, and the speed of
//! the plane. It slides past a pointer; the number stands beside it, always at the same place.

use crate::{draw::*, motion::ease};
use pal_core::*;

/// From the middle of the view to the middle of a staff, design units.
pub(crate) const AWAY: f32 = 270.0;
const TALL: f32 = 240.0;
const WIDE: f32 = 16.0;
/// The same staff beside a target: its width, and how much of the bands and of their ground is left.
const QUIET_WIDE: f32 = 8.0;
const QUIET_BANDS: f32 = 0.50;
const QUIET_GROUND: f32 = 0.35;
/// Design units for one metre or one km/h.
const PER_UNIT: f32 = 1.6;
/// The bands repeat after this many: coral up to 15, white up to 20, ink up to 25.
const REPEAT: f32 = 25.0;
const BANDS: [(f32, f32, Col); 3] = [(0.0, 15.0, pal::CORAL), (15.0, 20.0, pal::TEXT), (20.0, 25.0, pal::INK)];
/// A number at every fifty, but not under the plate.
const NUMBERED: f32 = 50.0;
const PLATE: f32 = 22.0;

pub(crate) struct Staff<'a> {
    /// Middle of the staff.
    pub at: Vec2,
    /// Where the plate stands: -1 left, 1 right.
    pub side: f32,
    pub value: f32,
    pub unit: &'a str,
    /// Colour of number and pointer.
    pub tone: Col,
    /// A value that matters now, with its word.
    pub mark: Option<(f32, &'a str)>,
    /// Beside something to aim at: narrow and faint, only the number stays strong.
    pub quiet: bool,
}

impl Staff<'_> {
    pub fn draw(&self, p: &mut Painter) {
        let wide = if self.quiet { QUIET_WIDE } else { WIDE };
        let q = r(self.at.x - wide * 0.5, self.at.y - TALL * 0.5, wide, TALL);
        if self.quiet {
            p.rect(q.grow(1.5), 0.0, fade(pal::DEEP, QUIET_GROUND));
        } else {
            p.shadow(q, 10.0, 0.4);
            p.rect(q.grow(2.0), 0.0, fade(pal::DEEP, 0.85));
        }
        self.bands(p, q);
        self.numbers(p);
        if let Some((value, word)) = self.mark {
            self.scale(p, value, word, 2.4, pal::AMBER);
        }
        self.plate(p);
    }

    fn y(&self, value: f32) -> f32 {
        self.at.y - (value - self.value) * PER_UNIT
    }

    /// Distance from the middle of the staff, on the side of the plate or (negative) on the other one.
    fn x(&self, away: f32) -> f32 {
        self.at.x + self.side * away
    }

    fn bands(&self, p: &mut Painter, q: R) {
        let first = ((self.value - TALL * 0.5 / PER_UNIT) / REPEAT).floor() as i32;
        let count = (TALL / PER_UNIT / REPEAT).ceil() as i32 + 1;
        for base in (first..=first + count).map(|i| i as f32 * REPEAT) {
            for (from, to, colour) in BANDS {
                let (top, foot) = (self.y(base + to).max(q.y), self.y(base + from).min(q.b()));
                if foot > top {
                    // below zero the staff is dark
                    let colour = if base + from < 0.0 { pal::INK } else { colour };
                    p.rect(r(q.x, top, q.w, foot - top), 0.0, if self.quiet { fade(colour, QUIET_BANDS) } else { colour });
                }
            }
        }
    }

    fn numbers(&self, p: &mut Painter) {
        let half = TALL * 0.5 / PER_UNIT;
        let first = ((self.value - half) / NUMBERED).ceil().max(0.0) as i32;
        let last = ((self.value + half) / NUMBERED).floor().max(-1.0) as i32;
        for value in (first..=last).map(|i| i as f32 * NUMBERED) {
            self.scale(p, value, &format!("{value:.0}"), 1.4, pal::TEXT);
        }
    }

    /// A short line on the side of the plate with a word beside it; fades towards the ends, gives way to the plate.
    fn scale(&self, p: &mut Painter, value: f32, word: &str, thick: f32, colour: Col) {
        let y = self.y(value);
        let away = (y - self.at.y).abs();
        let seen = ease((TALL * 0.5 - away) / 26.0);
        if away <= PLATE || seen <= 0.0 {
            return;
        }
        p.line(vec2(self.x(WIDE * 0.5 + 4.0), y), vec2(self.x(WIDE * 0.5 + 11.0), y), thick, fade(colour, seen));
        let style = T::ui(CAP).col(colour).world().a(seen);
        let start = self.x(WIDE * 0.5 + 15.0);
        p.textc(style, if self.side < 0.0 { start - p.tw(style, word) } else { start }, y, word);
    }

    fn plate(&self, p: &mut Painter) {
        let (y, tip) = (self.at.y, self.x(-WIDE * 0.5 - 3.0));
        let back = tip - self.side * 10.0;
        p.poly(&[vec2(tip, y), vec2(back, y - 7.0), vec2(back, y + 7.0)], self.tone);
        p.line(vec2(self.x(-WIDE * 0.5 - 2.0), y), vec2(self.x(WIDE * 0.5 + 8.0), y), 2.0, pal::DEEP);
        let (number, small) = (T::disp(28.0).col(self.tone), T::ui(CAP).col(pal::DIM));
        let text = format!("{}", self.value.max(0.0) as i32);
        let wide = p.tw(number, &text);
        let room = wide + p.tw(small, self.unit) + 24.0;
        let near = self.x(WIDE * 0.5 + 8.0);
        let q = r(if self.side < 0.0 { near - room } else { near }, y - 17.0, room, 34.0);
        p.panel(q, 9.0, Cut::Tr, 1.1);
        p.textc(number, q.x + 10.0, q.cy() + 0.5, &text);
        p.textc(small, q.x + 14.0 + wide, q.cy() + 4.0, self.unit);
    }
}
