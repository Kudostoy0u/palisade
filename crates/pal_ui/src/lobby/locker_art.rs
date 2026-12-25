//! The backdrops of the Locker as small drawings.
use crate::draw::*;
use crate::icons::Icon;
use pal_core::{vec2, Vec2};

/// Draws the backdrop with this id into `field`; false if there is no drawing of it.
pub(super) fn place(p: &mut Painter, field: R, id: &str, alpha: f32) -> bool {
    let (above, low, draw): (u32, u32, fn(&mut Scene)) = match id {
        "backdrop.0" => (0x4F8FD0, 0xCBE6EE, meadow),
        "backdrop.1" => (0xE08A4A, 0xF8DC9C, city),
        "backdrop.2" => (0x1E2A55, 0xC46A7C, lanterns),
        "backdrop.3" => (0x6FA9D2, 0xE2F0EE, rig),
        "backdrop.4" => (0x6C96D0, 0xE4ECF6, camp),
        _ => return false,
    };
    p.shape(field, Bx { cut: 16.0, top: fade(hex(above), alpha), bot: fade(hex(low), alpha), ..Bx::S });
    draw(&mut Scene { p, field, alpha });
    true
}

/// A picture in parts of its field: 0, 0 is its upper left corner, 1, 1 its lower right one.
struct Scene<'a, 'b> {
    p: &'a mut Painter<'b>,
    field: R,
    alpha: f32,
}

impl Scene<'_, '_> {
    fn at(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.field.x + x * self.field.w, self.field.y + y * self.field.h)
    }

    fn block(&mut self, [x, y, w, h]: [f32; 4], colour: u32) {
        let at = self.at(x, y);
        self.p.rect(r(at.x, at.y, w * self.field.w, h * self.field.h), 0.0, fade(hex(colour), self.alpha));
    }

    /// A gable, a tent or a mountain: its tip and half its width, down to `foot`.
    fn peak(&mut self, x: f32, y: f32, half: f32, foot: f32, colour: u32) {
        let corners = [self.at(x - half, foot), self.at(x, y), self.at(x + half, foot)];
        self.p.poly(&corners, fade(hex(colour), self.alpha));
    }

    fn pole(&mut self, from: (f32, f32), to: (f32, f32), wide: f32, colour: u32) {
        let (from, to) = (self.at(from.0, from.1), self.at(to.0, to.1));
        self.p.line(from, to, wide * self.field.h, fade(hex(colour), self.alpha));
    }

    fn light(&mut self, x: f32, y: f32, wide: f32, soft: f32, colour: u32) {
        let (at, high) = (self.at(x, y), self.field.h);
        self.p.disc(at, wide * high, 0.0, soft * high, fade(hex(colour), self.alpha));
    }
}

fn meadow(s: &mut Scene) {
    s.block([0.0, 0.66, 1.0, 0.34], 0x86B84E);
    s.block([0.0, 0.62, 1.0, 0.05], 0x5E9470);
    for (x, high) in [(0.12, 0.26), (0.24, 0.20), (0.90, 0.30)] {
        s.peak(x, 0.68 - high, 0.07, 0.70, 0x2F7050);
    }
    let courier = s.at(0.58, 0.30);
    s.p.icon(Icon::Courier, courier, s.field.h * 0.34, fade(pal::INK, s.alpha));
}

fn city(s: &mut Scene) {
    s.light(0.72, 0.42, 0.13, 0.05, 0xFFF0C8);
    for [x, y, w] in [[0.04, 0.48, 0.18], [0.24, 0.38, 0.16], [0.46, 0.50, 0.20], [0.80, 0.44, 0.16]] {
        s.block([x, y, w, 0.80 - y], 0x8E4636);
        for window in 0..6 {
            let (column, line) = ((window % 2) as f32, (window / 2) as f32);
            s.block([x + w * (0.20 + 0.40 * column), y + 0.06 + 0.08 * line, w * 0.20, 0.04], 0xFFD98A);
        }
    }
    s.block([0.68, 0.24, 0.07, 0.56], 0x6E3430);
    s.peak(0.715, 0.10, 0.045, 0.25, 0x3E5A5E);
    s.block([0.0, 0.78, 1.0, 0.22], 0x2C4468);
}

fn lanterns(s: &mut Scene) {
    for (x, y, half) in [(0.16, 0.42, 0.16), (0.50, 0.50, 0.21), (0.85, 0.38, 0.15)] {
        s.peak(x, y, half, y + 0.22, 0x2A2140);
        s.block([x - half * 0.8, y + 0.22, half * 1.6, 0.78 - y], 0x3A2C4C);
    }
    for (x, y) in [(0.10, 0.24), (0.30, 0.31), (0.50, 0.33), (0.70, 0.30), (0.90, 0.22)] {
        s.light(x, y, 0.055, 0.10, 0xFF9A3C);
        s.light(x, y, 0.026, 0.01, 0xFFE9A8);
    }
}

fn rig(s: &mut Scene) {
    s.block([0.0, 0.72, 1.0, 0.28], 0x2A7391);
    for x in [0.28, 0.44, 0.60, 0.74] {
        s.pole((x, 0.50), (x, 0.84), 0.035, 0x33405A);
    }
    s.pole((0.28, 0.80), (0.44, 0.54), 0.018, 0x33405A);
    s.pole((0.60, 0.54), (0.74, 0.80), 0.018, 0x33405A);
    s.block([0.20, 0.46, 0.62, 0.07], 0xE8784A);
    s.block([0.26, 0.32, 0.20, 0.14], 0xF1E6CE);
    s.pole((0.62, 0.46), (0.62, 0.14), 0.035, 0x33405A);
    s.pole((0.58, 0.20), (0.92, 0.12), 0.025, 0x33405A);
    s.pole((0.88, 0.13), (0.88, 0.34), 0.012, 0x33405A);
}

fn camp(s: &mut Scene) {
    s.peak(0.32, 0.14, 0.32, 0.80, 0x7D93B8);
    s.peak(0.32, 0.14, 0.107, 0.36, 0xFFFFFF);
    s.peak(0.76, 0.26, 0.24, 0.80, 0x94A8C8);
    s.peak(0.76, 0.26, 0.08, 0.44, 0xFFFFFF);
    s.block([0.0, 0.74, 1.0, 0.26], 0xF4F8FC);
    s.peak(0.42, 0.58, 0.15, 0.86, 0xE8644A);
    s.peak(0.42, 0.68, 0.045, 0.86, 0x3A2C3C);
    for x in [0.70, 0.84] {
        s.pole((x, 0.88), (x, 0.60), 0.025, 0x33405A);
    }
}
