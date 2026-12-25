//! The view through a rifle scope: housing, moving shadow of the tube, reflection and reticle.
//!
//! Every mark is a measurement, not a decoration. A mark below the centre shows where a round lands at
//! its range, a mark beside the centre how far to lead somebody who crosses. Both follow from what the
//! game says about the round ([`Glass`]) and from the zoom of the moment, so they stay true while the
//! view zooms in. The cross itself never leaves the middle of the screen: that is where the round
//! starts to fall from. Only the shadow of the tube moves.
//!
//! The renderer blurs and splits the colours of the outer part of the glass; it uses the same radius,
//! [`GLASS`], in `post.metal`.

use crate::{draw::*, *};
use std::f32::consts::TAU;

/// Radius of the glass as a part of the screen height. The same number stands in `post.metal`.
pub const GLASS: f32 = 0.40;
/// Free space between the rim and the rest of the HUD, design units.
const RIM_ROOM: f32 = 12.0;
/// Lines up to this width are pale with a dark edge, wider ones dark with a pale edge; design units.
const THIN: f32 = 2.0;
/// Strength of the edge along a thin line, and along a post.
const THIN_EDGE: f32 = 0.80;
const POST_EDGE: f32 = 0.40;
/// Ranges of the marks below the centre, metres.
pub const RANGES: [f32; 5] = [100.0, 150.0, 200.0, 250.0, 300.0];
/// Width of a standing player, metres. Every mark is open in the middle by this width at its range: whoever stands
/// there fills the gap, and nothing covers him.
pub const SHOULDERS: f32 = 0.60;

/// Marks closer to the centre or to each other than this say nothing, design units.
const LEAST_GAP: f32 = 2.5;
/// Size of the range numbers (their digits are at least 14 pixels high on a picture of 1600 x 1040) and the
/// way from one to the next that they need, design units.
const NUMBER: f32 = 16.0;
const NUMBER_ROOM: f32 = 13.0;
/// From the middle to the numbers, so that they do not cover whoever stands on the mark.
const NUMBER_AWAY: f32 = 25.0;
/// Length of the two strokes of the first mark, and how much shorter those of each next one are, design units.
const FIRST_STROKE: f32 = 8.0;
const SHORTER: f32 = 1.0;
/// Strength of the pale edge along the strokes of a mark: they stay visible on dark ground.
const STROKE_EDGE: f32 = 0.50;
/// Radius of the dot in the middle of a mark, pixels.
const DOT: f32 = 1.0;
/// From the chest of a standing player to the ground, metres: that much stays free below the last mark at its range.
const TO_THE_FEET: f32 = 1.35;
const INK: u32 = 0x07090D;
/// The shadow of the tube moves this much further with the second magnification step.
const STEP_SWAY: f32 = 1.5;
/// So many times the scope names the key for the second step.
const KEY_TIMES: u32 = 3;
/// Free height between the housing and the line with that key, design units.
const KEY_BELOW: f32 = 46.0;

/// The reticles of the game. Drawn by us; none is a maker's.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Reticle {
    /// thin cross with three posts, marks with numbers
    #[default]
    Bolt,
    /// posts on all sides
    Heavy,
    /// short cross and a dot
    Marksman,
    /// Electronic sight, open centre with a fine aiming dot
    Thermal,
}

/// What the game knows about the scoped gun in hand. Set it every frame while a scope is up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glass {
    pub reticle: Reticle,
    /// metres a round has fallen at each of [`RANGES`]; 0 = it does not fall, no mark
    pub fall: [f32; RANGES.len()],
    /// metres to lead per metre of range for somebody who runs and who sprints across
    pub lead: [f32; 2],
    /// direction towards the sun, unit length; zero = no reflection
    pub sun: Vec3,
}

impl Glass {
    /// The bolt-action glass for a round of this `speed` (m/s) and `gravity` (m/s²), against somebody
    /// who crosses at 5.6 or 7.8 m/s, without sun.
    pub fn of_round(speed: f32, gravity: f32) -> Glass {
        let fall = RANGES.map(|metres| 0.5 * gravity * (metres / speed) * (metres / speed));
        Glass { reticle: Reticle::Bolt, fall, lead: [5.6 / speed, 7.8 / speed], sun: Vec3::ZERO }
    }
}

impl Default for Glass {
    /// The sniper's round, for samples and tests. The game sends the values of the gun in hand.
    fn default() -> Self {
        Glass::of_round(400.0, 26.0)
    }
}

/// How the shadow of the tube follows the view, design units.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sway {
    shift: Vec2,
    last: Option<(Quat, Vec3)>,
    clock: f32,
}

impl Sway {
    /// Largest way of the shadow from the middle.
    const REACH: f32 = 26.0;

    /// One frame: the eye stays behind a turn of the view, moves with steps, and breathes.
    fn step(&mut self, cam: &pal_core::scene::Camera, dt: f32) {
        /// design units per radian per second of turning
        const TURN: f32 = 26.0;
        /// design units of breath, and its time from one breath to the next in seconds
        const BREATH: (f32, f32) = (2.6, 3.8);
        /// seconds the eye needs to come back behind the glass
        const RETURN: f32 = 0.11;
        let dt = dt.clamp(0.0, 0.1);
        self.clock = (self.clock + dt) % (BREATH.1 * 2.0);
        let (last_rot, last_pos) = self.last.replace((cam.rot, cam.pos)).unwrap_or((cam.rot, cam.pos));
        if dt <= 0.0 {
            return;
        }
        let ahead = last_rot.inverse() * cam.fwd();
        let turn = vec2(ahead.x, -ahead.y) / dt;
        let pace = (cam.pos.distance(last_pos) / dt / 5.6).clamp(0.0, 1.0);
        let phase = self.clock / BREATH.1 * TAU;
        let breath = vec2((phase * 0.5).sin() * 0.6, phase.sin()) * BREATH.0 * (1.0 + 1.5 * pace);
        let goal = (breath - turn * TURN).clamp_length_max(Self::REACH);
        if goal.is_finite() {
            self.shift += (goal - self.shift) * (1.0 - (-dt / RETURN).exp());
        }
    }
}

/// Counts how often the scope came up, for the line that names the key.
#[derive(Clone, Copy, Default)]
pub(crate) struct Raises {
    up: bool,
    count: u32,
}

impl Raises {
    /// `scope` = how far it is raised, 0 to 1. True as long as the line belongs there.
    fn step(&mut self, scope: f32) -> bool {
        if scope > 0.9 && !self.up {
            self.up = true;
            self.count = self.count.saturating_add(1);
        } else if scope < 0.1 {
            self.up = false;
        }
        self.up && self.count <= KEY_TIMES
    }
}

/// Design units on the screen for a distance across the view as a part of the range.
fn units_per_part(half_height: f32, fov_y: f32) -> f32 {
    half_height / (fov_y * 0.5).tan().max(0.01)
}

impl Ui {
    /// The whole scope, over the world and under the rest of the HUD.
    pub(crate) fn scope(&mut self, cx: &mut Cx) {
        let up = ease(cx.h.scope.clamp(0.0, 1.0));
        let c = vec2(cx.w, cx.hh) * 0.5;
        let radius = cx.hh * GLASS * if self.still { 1.0 } else { 1.18 - 0.18 * up };
        self.sway.step(&cx.h.cam, cx.dt);
        let closer = self.scope_step.clamp(0.0, 1.0);
        let shift = if self.still { Vec2::ZERO } else { self.sway.shift * (1.0 + (STEP_SWAY - 1.0) * closer) };
        let name_key = self.raises.step(cx.h.scope);
        let before = cx.p.alpha;
        cx.p.alpha = before * up;
        reticle(cx, c, radius, &self.glass);
        housing(cx, c, radius, shift);
        if self.glass.reticle == Reticle::Thermal {
            let ice = hex(0x7EF1FF);
            let label = T::label(14.0).col(ice).world();
            let width = cx.p.tw(label, "THERMAL");
            let y = c.y - radius * 0.78;
            cx.p.textc(label, c.x - width * 0.5, y, "THERMAL");
            for side in [-1.0, 1.0] {
                let start = vec2(c.x + side * (width * 0.5 + 9.0), y);
                cx.p.line(start, start + vec2(side * radius * 0.11, 0.0), 1.2, fade(ice, 0.72));
            }
            for quadrant in 0..4 {
                let a = quadrant as f32 * TAU / 4.0;
                cx.p.arc(c, radius - 7.0, 1.5, a - 0.20, a + 0.20, 16, |_| fade(ice, 0.75));
            }
        } else {
            reflection(cx, c, radius, self.glass.sun);
        }
        // a hint, such as "Reload", has the same place and comes first
        if name_key && !self.keys.sprint.is_empty() && self.an.hint_k < 0.01 {
            cx.p.alpha = before * up * (1.0 - closer);
            key_line(cx, vec2(c.x, below_glass(cx.hh)), &self.keys.sprint);
        }
        cx.p.alpha = before;
    }
}

/// Middle of a line of words under the glass, so that nothing lies over the marks and the opponent.
pub(crate) fn below_glass(height: f32) -> f32 {
    height * (0.5 + GLASS) + KEY_BELOW
}

/// The key that looks closer, and what it does; `at` = middle of the line.
fn key_line(cx: &mut Cx, at: Vec2, key: &str) {
    const SIZE: f32 = 24.0;
    const AWAY: f32 = 9.0;
    let words = T::label(18.0).col(pal::CHALK).world();
    let cap = key_w(&cx.p, SIZE, key);
    let left = at.x - (cap + AWAY + cx.p.tw(words, "Look closer")) * 0.5;
    cx.p.key(vec2(left + cap * 0.5, at.y), SIZE, key, 0.0);
    cx.p.textc(words, left + cap + AWAY, at.y, "Look closer");
}

/// Black surround, edge of the tube and the soft shadow that slides over the glass.
fn housing(cx: &mut Cx, c: Vec2, radius: f32, shift: Vec2) {
    /// rings of the shadow: start and width as parts of the radius, and darkness
    const SHADOW: [(f32, f32, f32); 3] = [(0.80, 0.26, 0.34), (0.88, 0.17, 0.46), (0.94, 0.09, 0.62)];
    const SIDES: usize = 96;
    let far = c.length() + 60.0;
    for (start, width, dark) in SHADOW {
        cx.p.mask_ring(c + shift, radius * start, far, radius * width, SIDES, fade(hex(INK), dark));
    }
    cx.p.mask_ring(c, radius - 2.5, far, 2.5, SIDES, hex(INK));
    // the metal around the lens: light from above on its inner edge, a dull second step outside
    let lit = |t: f32| 0.5 + 0.5 * (t * TAU).cos();
    cx.p.arc(c, radius + 1.5, 1.6, 0.0, TAU, SIDES, |t| fade(hex(0x8FA0B4), 0.10 + 0.34 * lit(t)));
    cx.p.arc(c, radius + 12.0, 17.0, 0.0, TAU, SIDES, |t| fade(hex(0x2A323D), 0.30 + 0.45 * lit(t)));
    cx.p.arc(c, radius + 21.5, 1.4, 0.0, TAU, SIDES, |t| fade(hex(0x8FA0B4), 0.03 + 0.16 * lit(t)));
}

/// Light of the sun on the lens: a crescent on its side and two pale discs across the middle.
fn reflection(cx: &mut Cx, c: Vec2, radius: f32, sun: Vec3) {
    /// how far the view looks towards the sun when the light begins and when it is full (cosine)
    const FROM_TO: (f32, f32) = (0.30, 0.95);
    let seen = cx.h.cam.rot.inverse() * sun;
    let k = ((-seen.z - FROM_TO.0) / (FROM_TO.1 - FROM_TO.0)).clamp(0.0, 1.0);
    let Some(side) = vec2(seen.x, -seen.y).try_normalize() else { return };
    if k <= 0.0 {
        return;
    }
    let angle = side.x.atan2(-side.y);
    let warm = hex(0xFFE9C4);
    for (width, inner, light) in [(16.0, 12.0, 0.10), (7.0, 7.0, 0.20)] {
        let half = 0.75;
        let (from, to) = (angle - half, angle + half);
        cx.p.arc(c, radius - inner, width, from, to, 40, |t| fade(warm, k * light * (t * TAU * 0.5).sin()));
    }
    let blue = hex(0xA9D4FF);
    cx.p.disc(c - side * radius * 0.52, radius * 0.13, 0.0, radius * 0.08, fade(blue, 0.055 * k));
    cx.p.disc(c - side * radius * 0.74, radius * 0.06, 0.0, radius * 0.03, fade(warm, 0.08 * k));
}

/// The lines of a reticle: from, to and width.
type Lines = Vec<(Vec2, Vec2, f32)>;

/// Core and edge of a line of this width. A thin line is pale with a dark edge: one of the two stands out
/// against forest, snow and sky alike. A post is wide enough to be dark.
fn colours(width: f32) -> (Col, Col) {
    if width <= THIN {
        (fade(pal::WHITE, 0.95), fade(hex(INK), THIN_EDGE))
    } else {
        (fade(hex(INK), 0.94), fade(pal::WHITE, POST_EDGE))
    }
}

/// Draws them with an edge of one pixel. All edges come first: none may cut through a line that it crosses.
fn draw_lines(p: &mut Painter, lines: &Lines) {
    let pixel = 1.0 / p.u;
    for (a, b, width) in lines {
        let along = (*b - *a).normalize_or_zero() * pixel;
        p.line(*a - along, *b + along, width + 2.0 * pixel, colours(*width).1);
    }
    for (a, b, width) in lines {
        p.line(*a, *b, *width, colours(*width).0);
    }
}

/// Where a line of the HUD may begin, right of the glass: `x`, or as far to the right as its upper left corner at
/// height `top` needs to keep clear of the rim. `up` is how far the scope is raised, 0 to 1.
pub(crate) fn beside_glass(screen: Vec2, x: f32, top: f32, up: f32) -> f32 {
    let radius = screen.y * GLASS + RIM_ROOM;
    let level = top - screen.y * 0.5;
    let half = (radius * radius - level * level).max(0.0).sqrt();
    x + (screen.x * 0.5 + half - x).max(0.0) * ease(up.clamp(0.0, 1.0))
}

/// Where the marks stand below the centre: index into [`RANGES`] and design units.
fn marks(glass: &Glass, per_part: f32, room: f32) -> Vec<(usize, f32)> {
    let mut last = 0.0;
    let mut out = vec![];
    for (i, metres) in RANGES.iter().enumerate() {
        let y = glass.fall[i] / metres * per_part;
        // a round that does not fall has no marks; NaN fails the comparison too
        if y >= last + LEAST_GAP && y < room {
            out.push((i, y));
            last = y;
        }
    }
    out
}

fn reticle(cx: &mut Cx, c: Vec2, radius: f32, glass: &Glass) {
    let per_part = units_per_part(cx.hh * 0.5, cx.h.cam.fov_y);
    let (right, down) = (Vec2::X, Vec2::Y);
    // (from, to, width) of the pieces of one arm, as parts of the radius
    let (arms, top): (&[(f32, f32, f32)], bool) = match glass.reticle {
        Reticle::Bolt => (&[(0.0, 0.24, 0.7), (0.24, 0.56, 1.3), (0.56, 0.99, 4.2)], false),
        Reticle::Heavy => (&[(0.02, 0.30, 0.8), (0.30, 0.46, 2.0), (0.46, 0.99, 7.0)], true),
        Reticle::Thermal => (&[(0.036, 0.115, 1.0), (0.134, 0.154, 1.0)], true),
        Reticle::Marksman => (&[(0.03, 0.16, 1.0), (0.80, 0.99, 3.0)], true),
    };
    let found = marks(glass, per_part, radius * 0.9);
    // no line hangs through the marks: one aims at a person there, not at a line
    let below = found.last().map_or(0.0, |(i, y)| y + TO_THE_FEET / RANGES[*i] * per_part);
    let mut lines = Lines::new();
    for dir in [right, -right, down, -down] {
        let thin = dir == -down && !top;
        let free = if dir == down { below } else { 0.0 };
        for (from, to, width) in arms {
            let (from, to) = ((radius * from).max(free), radius * to);
            if from < to {
                lines.push((c + dir * from, c + dir * to, if thin { width.min(1.3) } else { *width }));
            }
        }
    }
    let numbered = !matches!(glass.reticle, Reticle::Marksman | Reticle::Thermal);
    for (lead, tall) in glass.lead.iter().zip([3.5, 6.0]) {
        let x = lead * per_part;
        if numbered && x >= LEAST_GAP && x < radius * 0.9 {
            lines.extend([c - right * x, c + right * x].map(|at| (at - down * tall, at + down * tall, 0.9)));
        }
    }
    draw_lines(&mut cx.p, &lines);
    for (i, y) in &found {
        mark(&mut cx.p, c + down * *y, stroke(*i, per_part));
    }
    if numbered {
        // one column, right of the widest mark
        let widest = found.iter().map(|(i, _)| stroke(*i, per_part).1).fold(0.0, f32::max);
        let away = (widest + 4.5).max(NUMBER_AWAY);
        for (i, y) in with_number(&found).into_iter().filter_map(|mark| found.get(mark)) {
            number(cx, c + vec2(away, *y), RANGES[*i]);
        }
    }
    if glass.reticle == Reticle::Thermal {
        cx.p.circle(c, 2.5, hex(INK));
        cx.p.circle(c, 1.5, hex(0x7EF1FF));
        return;
    }
    cx.p.circle(c, 2.0, fade(pal::WHITE, 0.45));
    cx.p.circle(c, 1.4, pal::CORAL);
}

/// Which of these marks (index into [`RANGES`] and height) carry a number: the full hundreds, as far as there is
/// room.
fn with_number(marks: &[(usize, f32)]) -> Vec<usize> {
    let mut last = f32::MIN;
    let mut out = vec![];
    for (mark, (range, y)) in marks.iter().enumerate() {
        if range.is_multiple_of(2) && *y >= last + NUMBER_ROOM {
            last = *y;
            out.push(mark);
        }
    }
    out
}

/// Where the strokes of a mark begin and end, left and right of its middle, design units. Between them there is
/// room for a player at that range.
fn stroke(mark: usize, per_part: f32) -> (f32, f32) {
    let gap = SHOULDERS * 0.5 / RANGES[mark] * per_part;
    (gap, gap + FIRST_STROKE - SHORTER * mark as f32)
}

/// Two dark strokes, exactly one pixel high, with a pale edge of one pixel, and a dot between them where the round
/// lands. The gap stays free of both.
fn mark(p: &mut Painter, at: Vec2, (from, to): (f32, f32)) {
    let ink = fade(hex(INK), 0.94);
    let row = vec2(at.x, ((at.y * p.u).floor() + 0.5) / p.u);
    let pixel = 1.0 / p.u;
    for side in [Vec2::NEG_X, Vec2::X] {
        p.line(row + side * from, row + side * (to + pixel), 3.0 * pixel, fade(pal::WHITE, STROKE_EDGE));
        p.line(row + side * from, row + side * to, pixel, ink);
    }
    p.circle(at, DOT / p.u, ink);
}

/// Moves what was drawn since vertex `first`, the number of a hit, from the target to the centre of the scope: at
/// the target it would cover the numbers of the marks.
pub(crate) fn hit_to_centre(cx: &mut Cx, first: usize) {
    let newest = cx.h.numbers.iter().filter(|hit| hit.age >= 0.0).min_by(|a, b| a.age.total_cmp(&b.age));
    let Some(target) = newest.and_then(|hit| cx.h.cam.project(hit.pos, cx.h.size)) else { return };
    let centre = vec2(cx.w, cx.hh) * 0.5 * cx.p.u;
    let way = (centre - vec2(target.x, target.y)) * ease(cx.h.scope.clamp(0.0, 1.0));
    for vertex in cx.p.out.verts.iter_mut().skip(first) {
        vertex.pos[0] += way.x;
        vertex.pos[1] += way.y;
    }
}

/// The range, right of its mark.
fn number(cx: &mut Cx, at: Vec2, metres: f32) {
    let text = format!("{metres:.0}");
    let style = T::ui(NUMBER).col(fade(pal::WHITE, 0.95)).halo(fade(hex(INK), 0.85), 1.2, 1.0);
    cx.p.textc(style, at.x, at.y, &text);
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f32 = 416.0;

    #[test]
    fn a_mark_lies_where_the_round_lands() {
        // the same point, once through the camera of the game and once through the marks
        for (fov_y, speed) in [(0.11f32, 400.0), (0.13, 400.0), (0.22, 400.0), (0.40, 260.0)] {
            let glass = Glass::of_round(speed, 26.0);
            let cam = pal_core::scene::Camera { fov_y, ..Default::default() };
            for (i, y) in marks(&glass, units_per_part(HALF, fov_y), 1e6) {
                let lands = cam.fwd() * RANGES[i] - Vec3::Y * glass.fall[i];
                let seen = cam.rot.inverse() * lands;
                let on_screen = -seen.y / -seen.z / (fov_y * 0.5).tan() * HALF;
                assert!((on_screen - y).abs() < 0.05, "{} m at {fov_y}: {on_screen} and {y}", RANGES[i]);
            }
        }
    }

    #[test]
    fn five_marks_at_the_zoom_of_the_game_and_none_for_a_round_that_does_not_fall() {
        let glass = Glass::default();
        let per_part = units_per_part(HALF, 0.27);
        assert_eq!(marks(&glass, per_part, 300.0).len(), RANGES.len());
        for fall in [0.0, f32::NAN, f32::INFINITY, -1.0] {
            assert!(marks(&Glass { fall: [fall; 5], ..glass }, per_part, 300.0).is_empty(), "{fall}");
        }
    }

    /// At the zoom of the game the sniper's round spreads its marks; one that falls less leaves
    /// no room for all.
    #[test]
    fn full_hundreds_carry_numbers_where_they_have_room() {
        let per_part = units_per_part(HALF, 0.22);
        let numbers = |speed, gravity| {
            let marks = marks(&Glass::of_round(speed, gravity), per_part, 300.0);
            with_number(&marks).into_iter().map(|mark| RANGES[marks[mark].0]).collect::<Vec<_>>()
        };
        assert_eq!(numbers(400.0, 26.0), [100.0, 200.0, 300.0]);
        assert_eq!(numbers(400.0, 9.8), [100.0, 300.0]);
    }

    #[test]
    fn a_player_fits_between_the_strokes_of_his_range() {
        for fov_y in [0.11, 0.22] {
            let per_part = units_per_part(HALF, fov_y);
            let strokes: Vec<(f32, f32)> = (0..RANGES.len()).map(|mark| stroke(mark, per_part)).collect();
            for ((from, to), metres) in strokes.iter().zip(RANGES) {
                let wide = 2.0 * from / per_part * metres;
                assert!((wide - SHOULDERS).abs() < 1e-3 && *to > from + 3.0, "{metres} m: {wide} m, to {to}");
            }
            assert!(strokes.windows(2).all(|pair| pair[1].1 < pair[0].1), "{fov_y}: {strokes:?}");
        }
    }

    #[test]
    fn a_line_under_the_glass_stays_on_the_screen() {
        for height in [832.0, 1040.0] {
            let middle = below_glass(height);
            assert!(middle - 14.0 > height * (0.5 + GLASS) + 21.5 && middle + 14.0 < height, "{height}");
        }
    }

    #[test]
    fn the_key_is_named_three_times() {
        let mut raises = Raises::default();
        let mut named = 0;
        for _ in 0..6 {
            named += [0.0, 0.5, 1.0, 1.0].map(|scope| raises.step(scope) as u32).iter().max().unwrap_or(&0);
        }
        assert_eq!(named, KEY_TIMES);
    }

    #[test]
    fn the_shadow_stays_near_the_middle_and_comes_back() {
        let mut sway = Sway::default();
        let mut cam = pal_core::scene::Camera::default();
        for i in 0..60 {
            cam.rot = Quat::from_rotation_y(i as f32 * 0.4);
            sway.step(&cam, 1.0 / 60.0);
            assert!(sway.shift.length() <= Sway::REACH + 1e-3);
        }
        assert!(sway.shift.length() > 15.0, "a fast turn shows: {}", sway.shift);
        for _ in 0..60 {
            sway.step(&cam, 1.0 / 60.0);
        }
        assert!(sway.shift.length() < 6.0, "only breath is left: {}", sway.shift);
        cam.rot = Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
        sway.step(&cam, 1.0 / 60.0);
        assert!(sway.shift.is_finite());
    }

    #[test]
    fn the_rounds_stand_beside_the_glass() {
        for (wide, x) in [(1280.0, 768.0), (1479.0, 967.0), (2300.0, 1788.0)] {
            let (screen, top) = (vec2(wide, 832.0), 654.0);
            let moved = beside_glass(screen, x, top, 1.0);
            let away = (vec2(moved, top) - screen * 0.5).length();
            assert!(moved >= x && away > screen.y * GLASS + 5.0, "{wide}: {moved} {away}");
            assert_eq!(beside_glass(screen, x, top, 0.0), x, "nothing moves while the scope is down");
        }
    }
}
