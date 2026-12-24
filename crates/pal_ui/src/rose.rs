//! The compass of the big map: a rose in the corner of the chart and the bearing line to the player's marker.
//! Rose, bearing line and the tape under the small map all read their angles from the functions at the top of
//! this file, so they always agree. Bearings are in radians, clockwise from north.
use crate::{draw::*, *};
use std::f32::consts::{PI, TAU};

/// Width of the rose in design units.
const SIZE: f32 = 96.0;
/// Room between the rose and the corner of the chart.
const MARGIN: f32 = 11.0;
/// Ticks round the dial, the same as on the tape.
const TICKS: usize = 72;
/// How much of the rose is left while the pointer is over it, so the chart below can be read.
const PALE: f32 = 0.22;
/// Shortest bearing line that still carries its plate, in design units beyond the width of the plate.
const PLATE_ROOM: f32 = 64.0;

/// Direction from one place to another. World coordinates are (x, z) and north is -z.
pub(crate) fn bearing(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    d.x.atan2(-d.y)
}

/// Direction the player looks in. Yaw turns to the left, bearings to the right.
pub(crate) fn heading(yaw: f32) -> f32 {
    -yaw
}

/// The shorter way round, -PI..PI.
pub(crate) fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Whole degrees, 0..=359. North is 0.
pub(crate) fn degrees(bearing: f32) -> i32 {
    (bearing.to_degrees().round() as i32).rem_euclid(360)
}

/// Unit vector on a dial or a chart with north up. Screen y points down.
pub(crate) fn on_dial(bearing: f32) -> Vec2 {
    vec2(bearing.sin(), -bearing.cos())
}

/// Place on the tape, measured from its middle. `scale` is design units per radian.
pub(crate) fn on_tape(bearing: f32, heading: f32, scale: f32) -> f32 {
    wrap(bearing - heading) * scale
}

/// "047°, 312 m"
pub(crate) fn reading(from: Vec2, to: Vec2) -> String {
    format!("{:03}°, {} m", degrees(bearing(from, to)), (to - from).length().round() as i32)
}

impl Ui {
    /// The rose in the upper left corner of the chart `area`: the player's arrow for where the player looks, amber for the
    /// marker.
    pub(crate) fn rose(&mut self, cx: &mut Cx, area: R) {
        let h = cx.h;
        let q = r(area.x + MARGIN, area.y + MARGIN + cx.s[1], SIZE, SIZE);
        let me = vec2(h.player_pos.x, h.player_pos.z);
        let before = cx.p.alpha;
        cx.p.alpha *= self.rose_alpha(cx.dt, q);
        dial(&mut cx.p, q.c());
        crate::team::team_on_rose(cx, q.c());
        if let Some(marker) = h.marker {
            pointer(&mut cx.p, q.c(), bearing(me, marker), 1.0, pal::AMBER);
        }
        arrow(&mut cx.p, q.c(), heading(h.yaw));
        cx.p.alpha = before;
    }

    /// Eases to pale while the pointer is over the rose.
    fn rose_alpha(&mut self, dt: f32, q: R) -> f32 {
        let over = q.grow(6.0).has(self.ptr.p) && !self.ghost;
        let goal = if over { PALE } else { 1.0 };
        let ease = if self.still { 1.0 } else { 1.0 - (-dt * 14.0).exp() };
        self.rose_k += (goal - self.rose_k) * ease;
        self.rose_k
    }
}

/// Ink disc, 72 ticks and the four letters.
fn dial(p: &mut Painter, c: Vec2) {
    let rim = SIZE * 0.5;
    p.disc(c, rim + 2.0, 0.0, 9.0, fade(pal::DEEP, 0.40));
    p.disc(c, rim, 0.0, 0.0, fade(pal::INK, 0.90));
    p.arc(c, rim - 0.8, 1.6, 0.0, TAU, 72, |_| fade(pal::CHALK, 0.85));
    for i in 0..TICKS {
        let along = on_dial(i as f32 * TAU / TICKS as f32);
        // long every 45 degrees, middle every 15, short every 5
        let (length, width, alpha) = match i {
            _ if i % 9 == 0 => (8.0, 2.0, 0.95),
            _ if i % 3 == 0 => (5.5, 1.3, 0.70),
            _ => (3.0, 1.0, 0.45),
        };
        p.line(c + along * (rim - 3.5 - length), c + along * (rim - 3.5), width, fade(pal::CHALK, alpha));
    }
    for (letter, turn) in [("N", 0.0), ("E", 0.25), ("S", 0.5), ("W", 0.75)] {
        let at = c + on_dial(turn * TAU) * (rim - 20.0);
        let col = if letter == "N" { hex(0xFF8A6C) } else { pal::TEXT };
        p.textc(T::label(15.0).mid().col(col), at.x, at.y + 0.5, letter);
    }
}

/// The player's own arrow, as it stands on the chart: where the player looks. Not a needle, because the red
/// end of a needle means north to everybody; north is the coral N on the dial.
fn arrow(p: &mut Painter, c: Vec2, bearing: f32) {
    let along = on_dial(bearing);
    let side = vec2(-along.y, along.x);
    let half = |grow: f32, sign: f32| {
        let wing = c - along * (15.0 + grow) + side * sign * (13.0 + grow);
        [c + along * (25.0 + grow * 1.9), wing, c - along * (7.5 - grow * 0.4)]
    };
    for sign in [-1.0, 1.0] {
        p.poly(&half(2.2, sign), pal::DEEP);
    }
    // one lit and one shaded face
    p.poly(&half(0.0, -1.0), hex(0xFFC766));
    p.poly(&half(0.0, 1.0), hex(0xE89A2C));
}

/// Wedge on the rim, pointing outwards to a marker or a mate. `size` 1 is that of the player's own marker.
pub(crate) fn pointer(p: &mut Painter, c: Vec2, bearing: f32, size: f32, colour: Col) {
    let along = on_dial(bearing);
    let side = vec2(-along.y, along.x);
    let wedge = |grow: f32| {
        let tip = c + along * (SIZE * 0.5 + 4.0 * size + grow * 1.5);
        let base = c + along * (SIZE * 0.5 - 9.0 * size - grow);
        [tip, base + side * (6.0 * size + grow), base - side * (6.0 * size + grow)]
    };
    p.poly(&wedge(1.6), pal::DEEP);
    p.poly(&wedge(0.0), colour);
}

/// Thin line from the player to the marker with its reading at the middle. Both ends are places on the screen.
pub(crate) fn bearing_line(p: &mut Painter, from: Vec2, to: Vec2, reading: &str) {
    const HEIGHT: f32 = 21.0;
    let run = to - from;
    let length = run.length();
    if !length.is_finite() || length < 30.0 {
        return;
    }
    let along = run / length;
    // it starts beside the player's arrow and ends at the ring of the marker
    let (a, b) = (from + along * 17.0, to - along * 9.0);
    p.line(a, b, 4.0, fade(pal::DEEP, 0.55));
    p.line(a, b, 1.7, pal::AMBER);
    let text = T::label(14.5).mid();
    let width = p.tw(text, reading) + 18.0;
    if length < width + PLATE_ROOM {
        return;
    }
    let c = (a + b) * 0.5;
    let q = r(c.x - width * 0.5, c.y - HEIGHT * 0.5, width, HEIGHT);
    p.shape(q, Bx { cut: 6.0, top: fade(pal::INK, 0.94), bot: fade(pal::INK, 0.94), ..Bx::S });
    p.shape(q, Bx { cut: 6.0, border: 1.2, top: pal::AMBER, bot: pal::AMBER, ..Bx::S });
    p.textc(text, c.x, c.y + 0.5, reading);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// For a marker in each of 16 directions, the rose, the line on the chart and the tape show the same bearing.
    #[test]
    fn rose_line_and_tape_agree() {
        let me = vec2(-310.0, 145.0);
        for i in 0..16 {
            let want = i as f32 * TAU / 16.0;
            let marker = me + vec2(want.sin(), -want.cos()) * 240.0;
            let found = bearing(me, marker);
            assert!(wrap(found - want).abs() < 1e-4, "bearing {i}");
            assert!((degrees(found) as f32 - i as f32 * 22.5).abs() < 0.51, "degrees {i}");
            // the chart has north up and one scale for both axes, so the line on it is the run itself
            let line = (marker - me).normalize();
            assert!((on_dial(found) - line).length() < 1e-4, "rose and line {i}");
            // looking straight at the marker puts it in the middle of the tape, and the arrow on the wedge
            let yaw = -want;
            assert!(on_tape(found, heading(yaw), 100.0).abs() < 0.05, "tape {i}");
            assert!((on_dial(heading(yaw)) - on_dial(found)).length() < 1e-4, "arrow {i}");
        }
    }

    #[test]
    fn a_marker_to_the_right_is_right_on_the_tape() {
        assert!(on_tape(bearing(Vec2::ZERO, vec2(10.0, -100.0)), heading(0.0), 100.0) > 0.0);
        assert_eq!(reading(Vec2::ZERO, vec2(0.0, -312.0)), "000°, 312 m");
        assert_eq!(degrees(-0.001), 0);
    }
}
