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
/// Strength of the pale edge along the lines of the reticle.
const EDGE: f32 = 0.40;
/// Ranges of the marks below the centre, metres.
pub const RANGES: [f32; 5] = [100.0, 150.0, 200.0, 250.0, 300.0];
/// Width of a player's shoulders, metres: the marks of the heavy rifle are this wide at their range.
pub const SHOULDERS: f32 = 0.55;

/// Marks closer to the centre or to each other than this say nothing, design units.
const LEAST_GAP: f32 = 2.5;
/// Height of the range numbers and the room each needs on its side, design units.
const NUMBER: f32 = 9.5;
const NUMBER_ROOM: f32 = 7.5;
/// From the middle to the numbers, so that they do not cover whoever stands on the mark.
const NUMBER_AWAY: f32 = 20.0;
const INK: u32 = 0x07090D;

/// The three reticles of the game. Drawn by us; none is a maker's.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Reticle {
    /// thin cross with three posts, marks with numbers
    #[default]
    Bolt,
    /// posts on all sides and marks as wide as a player at their range
    Heavy,
    /// short cross and a dot
    Marksman,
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

impl Default for Glass {
    /// The bolt-action rifle at 400 m/s and 9.8 m/s², against 5.6 and 7.8 m/s, without sun.
    fn default() -> Self {
        let fall = RANGES.map(|metres| 0.5 * 9.8 * (metres / 400.0) * (metres / 400.0));
        Glass { reticle: Reticle::Bolt, fall, lead: [5.6 / 400.0, 7.8 / 400.0], sun: Vec3::ZERO }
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
        let shift = if self.still { Vec2::ZERO } else { self.sway.shift };
        let before = cx.p.alpha;
        cx.p.alpha = before * up;
        reticle(cx, c, radius, &self.glass);
        housing(cx, c, radius, shift);
        reflection(cx, c, radius, self.glass.sun);
        cx.p.alpha = before;
    }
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

/// Draws them with a pale edge of one pixel, so that they can be read on a dark opponent as well; on snow the edge
/// cannot be seen. All edges come first: none may cut through a line that it crosses.
fn draw_lines(p: &mut Painter, lines: &Lines) {
    let pixel = 1.0 / p.u;
    for (a, b, width) in lines {
        let along = (*b - *a).normalize_or_zero() * pixel;
        p.line(*a - along, *b + along, width + 2.0 * pixel, fade(pal::WHITE, EDGE));
    }
    for (a, b, width) in lines {
        p.line(*a, *b, *width, fade(hex(INK), 0.94));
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
        Reticle::Marksman => (&[(0.03, 0.16, 1.0), (0.80, 0.99, 3.0)], true),
    };
    let mut lines = Lines::new();
    for dir in [right, -right, down, -down] {
        let thin = dir == -down && !top;
        for (from, to, width) in arms {
            let width = if thin { width.min(1.3) } else { *width };
            lines.push((c + dir * radius * *from, c + dir * radius * *to, width));
        }
    }
    let found: Vec<(usize, Vec2, f32)> = marks(glass, per_part, radius * 0.9)
        .into_iter()
        .map(|(i, y)| (i, c + down * y, mark_half(glass.reticle, i, per_part)))
        .collect();
    lines.extend(found.iter().map(|(_, at, half)| (*at - right * *half, *at + right * *half, 0.9)));
    let numbered = glass.reticle != Reticle::Marksman;
    for (lead, tall) in glass.lead.iter().zip([3.5, 6.0]) {
        let x = lead * per_part;
        if numbered && x >= LEAST_GAP && x < radius * 0.9 {
            lines.extend([c - right * x, c + right * x].map(|at| (at - down * tall, at + down * tall, 0.9)));
        }
    }
    draw_lines(&mut cx.p, &lines);
    // full hundreds stand on the right, the halves between them on the left
    let mut free = [f32::MIN; 2];
    for (i, at, half) in found.into_iter().filter(|_| numbered) {
        let side = i % 2;
        if at.y >= free[side] + NUMBER_ROOM {
            free[side] = at.y;
            number(cx, at, half, side == 0, RANGES[i]);
        }
    }
    cx.p.circle(c, 2.0, fade(pal::WHITE, 0.45));
    cx.p.circle(c, 1.4, pal::CORAL);
}

/// Half the width of a mark; on the heavy rifle it is that of a pair of shoulders at this range.
fn mark_half(kind: Reticle, mark: usize, per_part: f32) -> f32 {
    match kind {
        Reticle::Heavy => SHOULDERS * 0.5 / RANGES[mark] * per_part,
        _ if mark.is_multiple_of(2) => 7.0,
        _ => 4.5,
    }
}

/// The range beside its mark.
fn number(cx: &mut Cx, at: Vec2, half: f32, on_right: bool, metres: f32) {
    let text = format!("{metres:.0}");
    let style = T::ui(NUMBER).col(fade(hex(INK), 0.86)).halo(fade(pal::WHITE, 0.62), 0.9, 1.0);
    let gap = (half + 4.0).max(NUMBER_AWAY);
    if on_right {
        cx.p.textc(style, at.x + gap, at.y, &text);
    } else {
        cx.p.textc(style.right(), at.x - gap, at.y, &text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f32 = 416.0;

    #[test]
    fn a_mark_lies_where_the_round_lands() {
        // the same point, once through the camera of the game and once through the marks
        let glass = Glass::default();
        for fov_y in [0.13f32, 0.27, 0.40] {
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
