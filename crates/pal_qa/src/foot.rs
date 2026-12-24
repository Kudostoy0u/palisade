//! Where a player gets on foot, tried out with the real controller: no building, no tools. Used by tests/onfoot.rs and tests/traps.rs.
use crate::{release_edges, standing};
use pal_core::phys::{HeightField, Owner, PhysWorld};
use pal_core::*;
use pal_move::*;
use std::collections::{BinaryHeap, HashSet};

/// The shipped island as the controller knows it: ground, everything solid, and the water.
pub struct Land {
    pub phys: PhysWorld,
    water: Vec<WaterBody>,
}

/// Headings tried from every place.
const HEADINGS: usize = 12;
/// Places closer together than this count as one, in metres.
const CELL: f32 = 0.35;
/// Ticks of a short run, and the longest a jump may take.
const RUN: usize = 14;
const JUMP: usize = 70;
/// Ticks of one try in the water, where he is slow and always counts as having ground under him.
const SWIM: usize = 45;
/// Ticks he may go on falling after a run over an edge.
const FALL: usize = 90;

impl Land {
    pub fn new(w: &WorldData, reg: &MeshRegistry) -> Self {
        let t = &w.terrain.hf;
        let mut phys = PhysWorld::new(HeightField { n: t.n, spacing: t.spacing, origin: t.origin, h: t.h.clone() });
        for (i, o) in w.objects.iter().enumerate().filter(|o| o.1.solid) {
            phys.add_all(&reg.asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32));
        }
        Land { phys, water: w.water.clone() }
    }

    /// Height of the water here, as `Sim` gives it to the controller: the highest lake over this spot, else the sea.
    pub fn water_level(&self, x: f32, z: f32) -> f32 {
        self.water.iter().filter(|b| (x - b.center.x).abs() < b.half.x && (z - b.center.y).abs() < b.half.y).map(|b| b.level).fold(0.0, f32::max)
    }

    /// Is a player with his feet at `q` swimming at the surface?
    pub fn afloat(&self, q: Vec3) -> bool {
        let float = self.water_level(q.x, q.z) - SWIM_DEPTH;
        (q.y - float).abs() < 0.15 && self.phys.ground(q.x, q.z) < float
    }

    /// Room for a standing player with his feet at `q`?
    pub fn free(&self, q: Vec3) -> bool {
        let mut touching = vec![];
        self.phys.capsule_contacts(q + Vec3::Y * (RADIUS + 0.08), q + Vec3::Y * (HEIGHT - RADIUS), RADIUS - 0.02, &mut touching, |_| false);
        touching.iter().all(|c| c.depth < 0.03)
    }

    fn tick(&self, s: &mut MoveState, i: &mut InputFrame) {
        s.water_level = self.water_level(s.pos.x, s.pos.z);
        step(s, i, &self.phys, &MoveMods::default(), 1.0 / 60.0, &mut vec![]);
        release_edges(i);
    }

    /// One short sprint or one sprinting jump from `from`, then he stands still until he has landed. `None`: still falling.
    fn hop(&self, from: &MoveState, yaw: f32, jump: bool) -> Option<MoveState> {
        let mut s = from.clone();
        s.vel = Vec3::ZERO;
        let mut i = InputFrame { yaw, mv: vec2(0.0, 1.0), sprint: true, jump, jump_pressed: jump, ..Default::default() };
        for t in 0..if s.swimming { SWIM } else if jump { JUMP } else { RUN } {
            self.tick(&mut s, &mut i);
            if jump && t > 6 && s.grounded && !s.swimming { break }
        }
        i.mv = Vec2::ZERO;
        for _ in 0..FALL {
            if s.grounded { break }
            self.tick(&mut s, &mut i);
        }
        s.grounded.then_some(s)
    }

    /// Goes to every place he can reach from `from`, best `score` first, as long as `inside` holds. `see` gets each place and ends the search with true.
    /// Returns how many places were tried (more than `cap`: the search ran out of steps and proves nothing) and whether `see` said yes.
    pub fn explore(&self, from: &[Vec3], cap: usize, inside: impl Fn(Vec3) -> bool, score: impl Fn(Vec3) -> f32, mut see: impl FnMut(Vec3) -> bool) -> (usize, bool) {
        let key = |q: Vec3| (q / CELL).round().as_ivec3();
        let rank = |q: Vec3| (score(q) * 1000.0) as i64;
        let (mut seen, mut next, mut at) = (HashSet::new(), BinaryHeap::new(), Vec::<MoveState>::new());
        for q in from {
            if seen.insert(key(*q)) {
                next.push((rank(*q), at.len()));
                at.push(standing(*q, 0.0));
            }
            if see(*q) { return (at.len(), true) }
        }
        let mut done = 0;
        while let Some((_, k)) = next.pop() {
            done += 1;
            if done > cap { return (done, false) }
            for h in 0..HEADINGS {
                for jump in [false, true] {
                    let Some(s) = self.hop(&at[k], h as f32 * std::f32::consts::TAU / HEADINGS as f32, jump) else { continue };
                    if !inside(s.pos) || !seen.insert(key(s.pos)) { continue }
                    if see(s.pos) { return (done, true) }
                    next.push((rank(s.pos), at.len()));
                    at.push(s);
                }
            }
        }
        (done, false)
    }
}
