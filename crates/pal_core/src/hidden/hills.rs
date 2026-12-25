//! The ground as cover: for each direction of the view and each distance, how high the ground surely reaches.
//!
//! [`Hills`] keeps the lowest height of every block of the height field, in blocks of 2, 4, 8... cells. The
//! renderer draws far ground from coarser cells, but never below the lowest height of the block one step
//! coarser than what it draws. [`Horizon`] is made anew for each frame. A line of sight that is below the
//! ground at some distance has gone through the ground before it, so everything behind that distance and
//! below that line is hidden.
use crate::phys::HeightField;
use glam::*;

/// Lowest heights of the island in blocks.
#[derive(Default, Clone)]
pub struct Hills {
    spacing: f32,
    origin: Vec2,
    /// Up to this distance the ground is drawn from the finest cells, metres; it doubles with every coarser
    /// level.
    fine_until: f32,
    /// Lowest and highest height of all.
    lowest: f32,
    highest: f32,
    /// Blocks per side and the lowest height of each; the first level has blocks of two cells.
    blocks: Vec<(usize, Vec<f32>)>,
}

impl Hills {
    /// `fine_until`: up to this distance (metres) the renderer draws the finest cells, up to twice as far
    /// cells of double size, and so on.
    pub fn new(field: &HeightField, fine_until: f32) -> Hills {
        let mut blocks: Vec<(usize, Vec<f32>)> = vec![];
        if field.n < 3 || field.h.len() != field.n * field.n {
            return Hills::default();
        }
        let side = (field.n - 1).div_ceil(2);
        let corners = |b: usize| b * 2..=(b * 2 + 2).min(field.n - 1);
        let first = |i: usize| {
            let row = |y: usize| corners(i % side).map(move |x| field.h[y * field.n + x]);
            let heights = corners(i / side).flat_map(row);
            heights.fold(f32::MAX, f32::min)
        };
        blocks.push((side, (0..side * side).map(first).collect()));
        while let Some((side, fine)) = blocks.last().filter(|b| b.0 > 1) {
            let half = side.div_ceil(2);
            let pair = |b: usize| b * 2..(b * 2 + 2).min(*side);
            let lowest = |i: usize| {
                let heights = pair(i / half).flat_map(|y| pair(i % half).map(move |x| fine[y * side + x]));
                heights.fold(f32::MAX, f32::min)
            };
            let coarse = (0..half * half).map(lowest).collect();
            blocks.push((half, coarse));
        }
        let lowest = blocks.last().map_or(0.0, |b| b.1[0]);
        let highest = field.h.iter().copied().fold(lowest, f32::max);
        Hills { spacing: field.spacing, origin: field.origin, fine_until, lowest, highest, blocks }
    }

    /// The ground between `a` and `b` is nowhere lower than this. `level`: blocks at least as long as the
    /// way.
    fn lowest_between(&self, a: Vec2, b: Vec2, level: usize) -> f32 {
        let Some((side, heights)) = self.blocks.get(level) else { return f32::MIN };
        let size = self.spacing * (2 << level) as f32;
        let first = ((a.min(b) - self.origin) / size).floor().as_ivec2();
        let last = ((a.max(b) - self.origin) / size).floor().as_ivec2();
        if first.cmplt(IVec2::ZERO).any() || last.cmpge(IVec2::splat(*side as i32)).any() {
            return f32::MIN;
        }
        let mut lowest = f32::MAX;
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                lowest = lowest.min(heights[y as usize * side + x as usize]);
            }
        }
        lowest
    }
}

/// Directions of the view, left to right, and distances, near to far.
const DIRECTIONS: usize = 192;
const STEPS: usize = 72;
/// The first distance, and how much farther each next one is.
const NEAR: f32 = 4.0;
const GROW: f32 = 1.085;
/// Widest view that is looked at, as sideways way per way ahead. What lies outside counts as visible.
const WIDEST: f32 = 2.5;

/// How high the ground reaches in one view. Everything is measured in the level plane: `ahead` along the
/// view, `right` across it.
pub struct Horizon {
    on: bool,
    eye: Vec3,
    ahead: Vec2,
    right: Vec2,
    /// Half width of the view at distance 1 in the level plane.
    wide: f32,
    /// For each distance and direction the steepest line (rise per way ahead) that the ground up to there
    /// still stops.
    stops: Vec<f32>,
}

impl Default for Horizon {
    fn default() -> Horizon {
        let stops = vec![f32::MIN; DIRECTIONS * STEPS];
        Horizon { on: false, eye: Vec3::ZERO, ahead: Vec2::NEG_Y, right: Vec2::X, wide: 1.0, stops }
    }
}

impl Horizon {
    /// `ground`: height of the drawn ground under the eye. From below it the ground hides nothing.
    pub fn look(&mut self, hills: &Hills, ground: f32, eye: Vec3, rot: Quat, tan: Vec2) {
        let forward = rot * Vec3::NEG_Z;
        let level = forward.xz().length();
        // Upper and lower edge of the view spread wider in the level plane than its middle.
        let shortest = level - tan.y * forward.y.abs();
        self.on = !hills.blocks.is_empty() && eye.y > ground && shortest > 0.0 && tan.x / shortest < WIDEST;
        if !self.on {
            return;
        }
        self.eye = eye;
        self.ahead = forward.xz() / level;
        self.right = vec2(-self.ahead.y, self.ahead.x);
        self.wide = tan.x / shortest * 1.02;
        let slant = (1.0 + self.wide * self.wide).sqrt();
        // The ground may lie this far below or above the eye.
        let height = (eye.y - hills.lowest).max(hills.highest - eye.y);
        let mut way = NEAR;
        for step in 0..STEPS {
            let piece = way * 2.0 * self.wide / DIRECTIONS as f32;
            // The coarsest cells that may be drawn at this distance, and blocks long enough for the piece.
            let far = (way * slant).hypot(height) / hills.fine_until;
            let drawn = if far < 1.0 { 0 } else { far.log2() as usize + 1 };
            let long = (piece / (hills.spacing * 2.0)).max(1.0).log2().ceil() as usize;
            let level = drawn.max(long);
            let at = |k: usize| {
                let side = (2.0 * k as f32 / DIRECTIONS as f32 - 1.0) * self.wide;
                self.eye.xz() + (self.ahead + self.right * side) * way
            };
            let (before, row) = self.stops[..(step + 1) * DIRECTIONS].split_at_mut(step * DIRECTIONS);
            let mut from = at(0);
            for (k, stop) in row.iter_mut().enumerate() {
                let to = at(k + 1);
                *stop = (hills.lowest_between(from, to, level) - eye.y) / way;
                if step > 0 {
                    *stop = stop.max(before[(step - 1) * DIRECTIONS + k]);
                }
                from = to;
            }
            way *= GROW;
        }
    }

    /// Is the box wholly behind the ground?
    pub fn hides(&self, middle: Vec3, half: Vec3) -> bool {
        if !self.on {
            return false;
        }
        let to = middle.xz() - self.eye.xz();
        let (x, z) = (to.dot(self.right), to.dot(self.ahead));
        let (dx, dz) = (self.right.abs().dot(half.xz()), self.ahead.abs().dot(half.xz()));
        let (near, far) = (z - dz, z + dz);
        if near < NEAR {
            return false;
        }
        let (left, right) = (x - dx, x + dx);
        let left = left / if left < 0.0 { near } else { far };
        let right = right / if right > 0.0 { near } else { far };
        if left <= -self.wide || right >= self.wide {
            return false;
        }
        let direction = |side: f32| ((side / self.wide + 1.0) * 0.5 * DIRECTIONS as f32) as usize;
        let rise = middle.y + half.y - self.eye.y;
        let rise = rise / if rise > 0.0 { near } else { far };
        // A little less than the exact step, for rounding.
        let step = (((near / NEAR).ln() / GROW.ln() - 0.01).max(0.0) as usize).min(STEPS - 1);
        let row = &self.stops[step * DIRECTIONS..(step + 1) * DIRECTIONS];
        row[direction(left)..=direction(right).min(DIRECTIONS - 1)].iter().all(|stop| *stop > rise)
    }
}
