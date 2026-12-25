//! Leaves out what stands behind solid walls, on the processor, before anything is sent to the graphics chip.
//!
//! Three steps, start reading at the first:
//! 1. [`solid_faces`], once per mesh while content is baked ([`save`], [`load`]): which parts of its
//!    collider boxes really stop every look. Colliders are only the hint; rays against the drawn triangles
//!    decide, so windows, doorways and one-sided walls never count as solid.
//! 2. [`Walls::new`], once per world: faces of neighbouring pieces in one plane become the largest
//!    rectangles that fit. [`Walls::set_visible`] cuts a broken piece out of them.
//!    [`Hills::new`] does the same for the ground.
//! 3. [`Hidden::look`], once per frame: the walls that fill most of the view are drawn into a small depth
//!    picture, and the ground gives a horizon for every distance (`hills.rs`). [`Hidden::hides`] then
//!    answers for the box around an object.
//!
//! Everything errs to the side of drawing: a small pixel counts as covered only when one wall covers all of
//! it, with the farthest depth it has there. No result comes back from the graphics chip, so there is no
//! frame of delay.
mod hills;
mod solid;
#[cfg(test)]
mod tests;
pub use hills::Hills;
pub use solid::{load, save, solid_faces, Face, VERSION};

use glam::*;
use hills::Horizon;
use solid::{largest_rectangles, plane_axes, worth_having, SKIN};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Edges closer than this are the same edge, metres. A real joint of two centimetres between two walls
/// stays open.
const SNAP: f32 = 0.002;
/// Planes closer than this may be one, metres.
const SAME_PLANE: f32 = 0.02;
/// Pieces are joined inside squares of this size, metres, so a broken piece never costs more than one square.
const TILE: f32 = 64.0;

/// One piece of a plane: which object it belongs to, and its rectangle there.
#[derive(Clone, Copy)]
struct Part {
    object: u32,
    lo: Vec2,
    hi: Vec2,
    reach: f32,
    away: f32,
}

/// Pieces in one plane, looked at from one side, inside one square of the map.
#[derive(Clone)]
struct Plane {
    n: Vec3,
    u: Vec3,
    v: Vec3,
    offset: f32,
    half: f32,
    parts: Vec<Part>,
}

/// Where the rectangles of a plane are, to pass over far ones without looking at each.
#[derive(Clone, Copy)]
struct Reach {
    n: Vec3,
    /// Position of the plane along `n` with half its thickness.
    front: f32,
    middle: Vec3,
    radius: f32,
    /// Area of the largest rectangle.
    area: f32,
}

/// A joined rectangle in the world.
#[derive(Clone, Copy)]
struct Rect {
    middle: Vec3,
    radius: f32,
    area: f32,
    reach: f32,
    away: f32,
    lo: Vec2,
    hi: Vec2,
}

/// All solid walls of a world.
#[derive(Default, Clone)]
pub struct Walls {
    planes: Vec<Plane>,
    /// The joined rectangles of each plane, and all of them together.
    rects: Vec<Vec<Rect>>,
    reaches: Vec<Reach>,
    /// Object to the planes it is part of.
    planes_of: HashMap<u32, Vec<u32>>,
    broken: HashSet<u32>,
}

impl Walls {
    /// `objects`: number, faces of the mesh, position, rotation, scale.
    pub fn new<'a>(objects: impl Iterator<Item = (u32, &'a [Face], Vec3, Quat, f32)>) -> Walls {
        /// Directions, position of the plane, thickness, square of the map.
        type Key = ([i32; 3], [i32; 3], i32, i32, [i32; 2]);
        let mut planes: BTreeMap<Key, Plane> = BTreeMap::new();
        for (object, faces, pos, rot, scale) in objects {
            for f in faces {
                let n = rot * f.n;
                let (u, v) = plane_axes(n, rot * f.u, rot * f.v);
                let at = (f.lo + f.hi) * 0.5;
                let middle = pos + rot * (f.u * at.x + f.v * at.y + f.n * f.offset) * scale;
                let size = (f.hi - f.lo) * 0.5 * scale;
                let size = if u.dot(rot * f.u).abs() < 0.5 { size.yx() } else { size };
                let (at, half, offset) = (vec2(middle.dot(u), middle.dot(v)), f.half * scale, middle.dot(n));
                let round = |d: Vec3| (d * 10_000.0).round().as_ivec3().to_array();
                let tile = (at / TILE).floor().as_ivec2().to_array();
                let depth = ((offset / SAME_PLANE).round() as i32, (half * 50.0).round() as i32);
                let key = (round(n), round(u), depth.0, depth.1, tile);
                let plane = planes.entry(key).or_insert(Plane { n, u, v, offset, half, parts: vec![] });
                // The one farthest from the eye speaks for all of them.
                plane.half = plane.half.max(half) + (offset - plane.offset).abs();
                plane.offset = plane.offset.min(offset);
                let (reach, away) = (f.reach * scale, f.away * scale);
                plane.parts.push(Part { object, lo: at - size, hi: at + size, reach, away });
            }
        }
        let mut walls = Walls::default();
        for (i, plane) in planes.into_values().enumerate() {
            for part in &plane.parts {
                let list = walls.planes_of.entry(part.object).or_default();
                if list.last() != Some(&(i as u32)) {
                    list.push(i as u32);
                }
            }
            walls.rects.push(plane.join());
            walls.reaches.push(plane.reach(&walls.rects[i]));
            walls.planes.push(plane);
        }
        walls
    }

    /// An object broke: it is cut out of the rectangles it was part of, in a few thousandths of a
    /// millisecond. Nothing is joined anew in the middle of a match, so what stands again hides nothing
    /// until `show_all`. That is the safe side: too little is hidden, never too much.
    pub fn set_visible(&mut self, object: u32, visible: bool) {
        let Some(planes) = self.planes_of.get(&object) else { return };
        if visible || !self.broken.insert(object) {
            return;
        }
        for &i in planes {
            let i = i as usize;
            let plane = &self.planes[i];
            for part in plane.parts.iter().filter(|p| p.object == object) {
                self.rects[i].retain_mut(|rect| plane.cut(rect, part));
            }
            self.reaches[i] = plane.reach(&self.rects[i]);
        }
    }

    /// Everything stands again: joins the planes anew in which something had broken.
    pub fn show_all(&mut self) {
        let broken = std::mem::take(&mut self.broken);
        let damaged: BTreeSet<&u32> = broken.iter().filter_map(|o| self.planes_of.get(o)).flatten().collect();
        for &i in damaged {
            let i = i as usize;
            self.rects[i] = self.planes[i].join();
            self.reaches[i] = self.planes[i].reach(&self.rects[i]);
        }
    }

    /// Number of planes and of joined rectangles.
    pub fn count(&self) -> (usize, usize) {
        (self.planes.len(), self.rects.iter().map(Vec::len).sum())
    }
}

impl Plane {
    fn reach(&self, rects: &[Rect]) -> Reach {
        let (lo, hi) = rects.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), r| (lo.min(r.lo), hi.max(r.hi)));
        let at = if rects.is_empty() { Vec2::ZERO } else { (lo + hi) * 0.5 };
        Reach {
            n: self.n,
            front: self.offset + self.half + SKIN * 2.0,
            middle: self.u * at.x + self.v * at.y + self.n * self.offset,
            radius: if rects.is_empty() { 0.0 } else { lo.distance(hi) * 0.5 },
            area: rects.iter().map(|r| r.area).fold(0.0, f32::max),
        }
    }

    /// Takes a broken part out of a rectangle. Of the up to four strips around the hole the largest stays,
    /// and `false` says that none is worth keeping.
    fn cut(&self, rect: &mut Rect, part: &Part) -> bool {
        let (lo, hi) = (part.lo - SNAP, part.hi + SNAP);
        if !(lo.cmplt(rect.hi).all() && hi.cmpgt(rect.lo).all()) {
            return true;
        }
        let strips = [
            (rect.lo, vec2(lo.x, rect.hi.y)),
            (vec2(hi.x, rect.lo.y), rect.hi),
            (rect.lo, vec2(rect.hi.x, lo.y)),
            (vec2(rect.lo.x, hi.y), rect.hi),
        ];
        let area = |(lo, hi): &(Vec2, Vec2)| (*hi - *lo).max(Vec2::ZERO).element_product();
        let largest = strips.into_iter().max_by(|a, b| area(a).total_cmp(&area(b)));
        let Some((lo, hi)) = largest.filter(|s| worth_having(s.1 - s.0)) else { return false };
        *rect = self.rect(lo, hi, rect.reach, rect.away);
        true
    }

    fn rect(&self, lo: Vec2, hi: Vec2, reach: f32, away: f32) -> Rect {
        let (at, size) = ((lo + hi) * 0.5, hi - lo);
        let middle = self.u * at.x + self.v * at.y + self.n * self.offset;
        Rect { middle, radius: size.length() * 0.5, area: size.x * size.y, reach, away, lo, hi }
    }

    fn join(&self) -> Vec<Rect> {
        let parts = &self.parts;
        let edges = |pick: fn(&Part) -> [f32; 2]| {
            let mut all: Vec<f32> = parts.iter().flat_map(pick).collect();
            all.sort_by(f32::total_cmp);
            all.dedup_by(|b, a| *b - *a < SNAP);
            all
        };
        let (xs, ys) = (edges(|p| [p.lo.x, p.hi.x]), edges(|p| [p.lo.y, p.hi.y]));
        if xs.len() < 2 || ys.len() < 2 {
            return vec![];
        }
        let nx = xs.len() - 1;
        let mut covered = vec![false; nx * (ys.len() - 1)];
        let find = |list: &[f32], x: f32| list.partition_point(|e| *e < x - SNAP).min(list.len() - 1);
        for p in parts {
            let (first, last) = (find(&xs, p.lo.x), find(&xs, p.hi.x));
            for j in find(&ys, p.lo.y)..find(&ys, p.hi.y) {
                covered[j * nx + first..j * nx + last.max(first)].fill(true);
            }
        }
        let rect = |(lo, hi): (Vec2, Vec2)| {
            let touching = |p: &&Part| p.lo.cmplt(hi).all() && p.hi.cmpgt(lo).all();
            let reach = parts.iter().filter(touching).map(|p| p.reach).fold(f32::MAX, f32::min);
            let away = parts.iter().filter(touching).map(|p| p.away).fold(0.0, f32::max);
            self.rect(lo, hi, reach, away)
        };
        largest_rectangles(&covered, &xs, &ys).into_iter().map(rect).collect()
    }
}

/// Size of the small depth picture. Must be divisible by 2 to the power of `LEVELS - 1`.
const W: usize = 256;
const H: usize = 160;
const LEVELS: usize = 5;
/// Walls drawn per frame, and the smallest part of the view worth one (solid angle, steradians).
const MAX_WALLS: usize = 128;
const MIN_ANGLE: f32 = 0.002;
/// Room around an object for things that stick out of their bounds, metres.
const ROOM: f32 = 0.05;

/// The view of one frame with its walls. Depths are stored as 1 / distance along the view, 0 = nothing there.
pub struct Hidden {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    /// Half width and half height of the view at distance 1.
    tan: Vec2,
    levels: Vec<Vec<f32>>,
    /// Size in the view, plane, rectangle.
    chosen: Vec<(f32, u32, u32)>,
    horizon: Horizon,
}

impl Default for Hidden {
    fn default() -> Hidden {
        let levels = (0..LEVELS).map(|l| vec![0.0; (W >> l) * (H >> l)]).collect();
        let (right, up, forward) = (Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let horizon = Horizon::default();
        Hidden { eye: Vec3::ZERO, right, up, forward, tan: Vec2::ONE, levels, chosen: vec![], horizon }
    }
}

/// A line that the renderer keeps free by letting things in the way fade: from, to, radius.
pub type Clear = (Vec3, Vec3, f32);

impl Hidden {
    /// Draws the walls seen from `eye`. `tan`: half width and height of the view at distance 1. `zoom`:
    /// factor on distances when the renderer picks simpler shapes. `hills`: the ground, and its height
    /// under the eye.
    pub fn look(
        &mut self,
        walls: &Walls,
        hills: (&Hills, f32),
        eye: Vec3,
        rot: Quat,
        tan: Vec2,
        zoom: f32,
        clear: Option<Clear>,
    ) {
        self.horizon.look(hills.0, hills.1, eye, rot, tan);
        (self.eye, self.tan) = (eye, tan);
        (self.right, self.up, self.forward) = (rot * Vec3::X, rot * Vec3::Y, rot * Vec3::NEG_Z);
        self.levels[0].fill(0.0);
        self.choose(walls, zoom, clear);
        for k in 0..self.chosen.len() {
            let (_, plane, rect) = self.chosen[k];
            self.draw(&walls.planes[plane as usize], &walls.rects[plane as usize][rect as usize]);
        }
        self.shrink();
    }

    /// Walls drawn in this frame.
    pub fn walls(&self) -> usize {
        self.chosen.len()
    }

    fn choose(&mut self, walls: &Walls, zoom: f32, clear: Option<Clear>) {
        self.chosen.clear();
        for (i, all) in walls.reaches.iter().enumerate() {
            let above = all.n.dot(self.eye) - all.front;
            if above <= 0.0 {
                continue;
            }
            let to = all.middle - self.eye;
            let near = (to.length() - all.radius).max(above).max(0.5);
            if all.area < MIN_ANGLE * near * near || to.dot(self.forward) < -all.radius {
                continue;
            }
            let plane = &walls.planes[i];
            let height = plane.n.dot(self.eye) - plane.offset;
            for (k, r) in walls.rects[i].iter().enumerate() {
                let to = r.middle - self.eye;
                let far = to.length();
                if to.dot(self.forward) < -r.radius || (far + r.radius + r.away) * zoom > r.reach {
                    continue;
                }
                let near = (far - r.radius * 0.5).max(height).max(0.5);
                let angle = r.area * height / (near * near * near);
                if angle < MIN_ANGLE || clear.is_some_and(|c| fades(plane, r, c)) {
                    continue;
                }
                self.chosen.push((angle, i as u32, k as u32));
            }
        }
        if self.chosen.len() > MAX_WALLS {
            self.chosen.select_nth_unstable_by(MAX_WALLS, |a, b| b.0.total_cmp(&a.0));
            self.chosen.truncate(MAX_WALLS);
        }
    }

    fn view(&self, p: Vec3) -> Vec3 {
        let d = p - self.eye;
        vec3(d.dot(self.right), d.dot(self.up), d.dot(self.forward))
    }

    fn draw(&mut self, plane: &Plane, r: &Rect) {
        // A flat look enters the wall long before it reaches the middle plane, and must enter it inside the
        // rectangle.
        let height = plane.n.dot(self.eye) - plane.offset;
        let share = (plane.half + SKIN) / height;
        let at = vec2(self.eye.dot(plane.u), self.eye.dot(plane.v));
        let lo = r.lo.max((r.lo - at * share) / (1.0 - share));
        let hi = r.hi.min((r.hi - at * share) / (1.0 - share));
        if lo.cmpge(hi).any() {
            return;
        }
        let corner = |x: f32, y: f32| self.view(plane.u * x + plane.v * y + plane.n * plane.offset);
        let corners = [corner(lo.x, lo.y), corner(hi.x, lo.y), corner(hi.x, hi.y), corner(lo.x, hi.y)];
        let middle = corners.iter().sum::<Vec3>() * 0.25;
        let half = self.tan / vec2(W as f32, H as f32);
        // Each edge and the eye make a plane; a pixel counts when all of it is inside all four.
        let edges: [Vec3; 4] = std::array::from_fn(|k| {
            let e = corners[k].cross(corners[(k + 1) % 4]);
            let e = if e.dot(middle) < 0.0 { -e } else { e };
            vec3(e.x, e.y, e.z - e.x.abs() * half.x - e.y.abs() * half.y)
        });
        // 1 / distance is linear over the picture; the smallest value in the pixel is taken.
        let n = vec3(plane.n.dot(self.right), plane.n.dot(self.up), plane.n.dot(self.forward)) / -height;
        let depth = vec3(n.x, n.y, n.z - n.x.abs() * half.x - n.y.abs() * half.y);
        let to_column = |x: f32| (x / self.tan.x + 1.0) * 0.5 * W as f32 - 0.5;
        for j in 0..H {
            let y = (1.0 - (2 * j + 1) as f32 / H as f32) * self.tan.y;
            let (mut from, mut to) = (-self.tan.x, self.tan.x);
            for e in &edges {
                let rest = e.y * y + e.z;
                if e.x > 1e-9 {
                    from = from.max(-rest / e.x);
                } else if e.x < -1e-9 {
                    to = to.min(-rest / e.x);
                } else if rest < 0.0 {
                    to = f32::MIN;
                }
            }
            if from >= to {
                continue;
            }
            let first = to_column(from).ceil().max(0.0) as usize;
            let last = (to_column(to).floor() + 1.0).clamp(0.0, W as f32) as usize;
            if first >= last {
                continue;
            }
            let x = (2.0 * (first as f32 + 0.5) / W as f32 - 1.0) * self.tan.x;
            let (start, step) = (depth.y * y + depth.z + depth.x * x, depth.x * 2.0 * half.x);
            for (k, d) in self.levels[0][j * W + first..j * W + last].iter_mut().enumerate() {
                *d = d.max(start + step * k as f32);
            }
        }
    }

    /// Each level holds the farthest depth of four pixels of the one before.
    fn shrink(&mut self) {
        for l in 1..LEVELS {
            let (w, h) = (W >> l, H >> l);
            let (fine, coarse) = self.levels.split_at_mut(l);
            let (fine, coarse) = (&fine[l - 1], &mut coarse[0]);
            for j in 0..h {
                let (a, b) = fine[j * 4 * w..(j + 1) * 4 * w].split_at(2 * w);
                for (i, d) in coarse[j * w..(j + 1) * w].iter_mut().enumerate() {
                    *d = a[2 * i].min(a[2 * i + 1]).min(b[2 * i]).min(b[2 * i + 1]);
                }
            }
        }
    }

    /// Is the box around `middle` with half sizes `half` wholly behind walls or hills? `sway`: how far wind
    /// may move it, metres.
    pub fn hides(&self, middle: Vec3, half: Vec3, sway: f32) -> bool {
        let half = half + ROOM + sway;
        if self.horizon.hides(middle, half) {
            return true;
        }
        let c = self.view(middle);
        let e = vec3(self.right.abs().dot(half), self.up.abs().dot(half), self.forward.abs().dot(half));
        let (near, far) = (c.z - e.z, c.z + e.z);
        if near < 0.3 {
            return false;
        }
        let low = |x: f32| if x < 0.0 { x / near } else { x / far };
        let high = |x: f32| if x > 0.0 { x / near } else { x / far };
        let column = |x: f32| (x / self.tan.x + 1.0) * 0.5 * W as f32;
        let line = |y: f32| (1.0 - y / self.tan.y) * 0.5 * H as f32;
        let limit = |x: f32, n: usize| x.clamp(0.0, (n - 1) as f32) as usize;
        // A little more than half a small pixel of room: the picture's own jitter is far below that.
        let (x0, x1) = (limit(column(low(c.x - e.x)) - 0.6, W), limit(column(high(c.x + e.x)) + 0.6, W));
        let (y0, y1) = (limit(line(high(c.y + e.y)) - 0.6, H), limit(line(low(c.y - e.y)) + 0.6, H));
        let span = (x1 - x0).max(y1 - y0);
        let level = (0..LEVELS - 1).find(|l| span >> l <= 4).unwrap_or(LEVELS - 1);
        let (w, nearest) = (W >> level, 1.0 / near);
        (y0 >> level..=y1 >> level).all(|j| {
            let row = &self.levels[level][j * w + (x0 >> level)..=j * w + (x1 >> level)];
            row.iter().all(|d| *d > nearest)
        })
    }
}

/// Does the renderer let this wall fade because it stands between the camera and the player?
fn fades(plane: &Plane, r: &Rect, (from, to, radius): Clear) -> bool {
    let line = to - from;
    let t = ((r.middle - from).dot(line) / line.length_squared().max(1e-4)).clamp(0.0, 1.0);
    let p = from + line * t;
    let inside = vec2(p.dot(plane.u), p.dot(plane.v)).clamp(r.lo, r.hi);
    let nearest = plane.u * inside.x + plane.v * inside.y + plane.n * plane.offset;
    nearest.distance(p) < radius + plane.half + line.length() * 0.5
}
