//! Crops taller than a person: no wall, but slow going and blind, so whoever walks somewhere takes the lanes.
//!
//! `NavGrid` keeps one bit for each 2 m block, and that is also the cell of the `CropMap`. A metre through stalks costs
//! `1 + STALKS` metres of open ground, in the fine search, in the straightening of paths and in the links of the
//! 8 m squares. Nothing here ever forbids a step: somebody who has to get out of the storm or out of a fight still can.
use super::*;

/// What a metre through stalks costs on top of a metre of open ground.
pub(super) const STALKS: f32 = 3.0;
/// A straight walk may cut through this much of them (metres), as one brushes past a corner.
const BRUSH: f32 = 1.0;
/// Distance of the samples along a line, metres.
const SAMPLE: f32 = 0.35;
/// Two squares count as joined by a lane when the straight line between their points crosses less than this (metres).
const LANE: f32 = 0.5;

impl NavGrid {
    /// Tells the grid where crops stand that are taller than a person; `tall` is asked for the middle of each 2 m block.
    /// Only the squares around a change are worked out again.
    pub fn set_stalks(&mut self, phys: &PhysWorld, tall: impl Fn(Vec2) -> bool) {
        let mut stalks = vec![0u64; (B * B) as usize / 64];
        let mut touched = vec![false; CC as usize];
        for block in 0..B * B {
            let (x, z) = (block % B, block / B);
            let now = tall(vec2(x as f32, z as f32) * 2.0 + 1.0 - WORLD_HALF);
            if now {
                stalks[block as usize / 64] |= 1u64 << (block % 64);
            }
            if now != self.in_stalks(x * 4, z * 4) {
                touched[((z >> 2) * C + (x >> 2)) as usize] = true;
            }
        }
        if stalks.iter().all(|word| *word == 0) {
            stalks.clear();
        }
        self.stalks = stalks;
        self.renew_squares(phys, &touched);
    }

    /// This block (= cell of the crop map) was cut down. The links of the big squares keep their cost.
    pub fn fell(&mut self, block: u32) {
        if let Some(word) = self.stalks.get_mut(block as usize / 64) {
            *word &= !(1u64 << (block % 64));
        }
    }

    /// Does this column stand among stalks?
    #[inline]
    pub(super) fn in_stalks(&self, ix: i32, iz: i32) -> bool {
        let block = ((iz >> 2) * B + (ix >> 2)) as usize;
        self.stalks.get(block / 64).is_some_and(|word| word >> (block % 64) & 1 == 1)
    }

    /// Metres of the straight line from `a` to `b` that run through stalks.
    pub fn stalks_between(&self, a: Vec3, b: Vec3) -> f32 {
        if self.stalks.is_empty() {
            return 0.0;
        }
        let (a, b) = (sane(a), sane(b));
        let samples = (flat(a, b) / SAMPLE).ceil().max(1.0);
        let inside = (0..samples as i32).filter(|i| {
            let p = a.lerp(b, (*i as f32 + 0.5) / samples);
            self.in_stalks(col(p.x), col(p.z))
        });
        inside.count() as f32 * flat(a, b) / samples
    }

    /// Straight walk without jumps, drops or a way through the stalks: nothing a path search could do better.
    pub fn direct(&self, phys: &PhysWorld, a: Vec3, b: Vec3) -> bool {
        self.stalks_between(a, b) <= BRUSH && self.line_walk(phys, a, b)
    }

    /// How much longer than the straight line the walk between the points of two squares is, None = no way.
    /// `lo` and `hi` bound the columns that belong to both.
    pub(super) fn stretch(&self, phys: &PhysWorld, a: Vec3, b: Vec3, lo: (i32, i32), hi: (i32, i32)) -> Option<f32> {
        let straight = self.line_walk(phys, a, b);
        if straight && self.stalks_between(a, b) < LANE {
            return Some(1.0);
        }
        if self.linked(phys, a, b, lo, hi, true) {
            return Some(1.4);
        }
        if straight {
            return Some(1.0 + STALKS);
        }
        (!self.stalks.is_empty() && self.linked(phys, a, b, lo, hi, false)).then_some(1.4 * (1.0 + STALKS))
    }

    /// Works out the touched 8 m squares and their neighbours again, on both levels.
    fn renew_squares(&mut self, phys: &PhysWorld, touched: &[bool]) {
        let near = |i: &i32| {
            let around = |c: i32| (c - 1).max(0)..=(c + 1).min(C - 1);
            around(i / C).any(|z| around(i % C).any(|x| touched[(z * C + x) as usize]))
        };
        let squares: Vec<i32> = (0..CC).filter(near).collect();
        if squares.is_empty() {
            return;
        }
        let low: Vec<Cell> = squares.par_iter().map(|i| self.low_cell(phys, *i)).collect();
        let high: Vec<Cell> = squares.par_iter().zip(&low).map(|(i, low)| self.high_cell(phys, *i, low)).collect();
        for ((i, low), high) in squares.iter().zip(low).zip(high) {
            self.cells[*i as usize] = low;
            self.cells[(*i + CC) as usize] = high;
        }
        let both: Vec<i32> = squares.iter().flat_map(|i| [*i, *i + CC]).collect();
        let links: Vec<_> = both.par_iter().map(|i| self.cell_links(phys, &self.cells, *i)).collect();
        for (i, (link, stair)) in both.into_iter().zip(links) {
            let cell = &mut self.cells[i as usize];
            (cell.link, cell.stair) = (link, stair);
        }
        self.join_cells();
    }
}
