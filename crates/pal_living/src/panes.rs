//! A glass roof that goes pane after pane: the first one that breaks takes its neighbours along, one after the other, to both ends of the row. Noise and shards, no harm.
use pal_core::{glam::Vec3Swizzles, phys::Owner, *};
use pal_sim::*;

/// The one switch. false: a pane breaks alone.
pub const CHAIN: bool = true;
/// Every pane is an object of its own of this mesh, all of a roof in one straight row.
pub const PANE: &str = "grove/roof_pane";
/// What carries the panes: each one lies on the nearest of these, no farther than `REACH` from its middle, and falls with it.
pub const FRAME: &str = "grove/long_house";
const REACH: f32 = 8.0;
/// Panes a second, to each side: slow enough that the eye runs along with it
pub const RATE: f32 = 6.0;
/// Panes farther apart than this many widths of the row's usual step are not neighbours: the row has an end there
const GAP: f32 = 1.6;

#[derive(Default)]
pub struct Panes { /// object, and its neighbours before and after it in the row
    pub all: Vec<(u32, [Option<u32>; 2])>, /// seconds until it goes, which one, and to which side the crack runs
    due: Vec<(f32, u32, usize)>, /// which of them were whole a tick ago; empty: not looked yet, as after a jump in time
    whole: Vec<bool>, /// for each pane the frame under it
    under: Vec<Option<u32>> }
impl Panes {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Panes {
        let Some(mesh) = reg.get(PANE).filter(|_| CHAIN) else { return Panes::default() }; let mut at: Vec<(u32, Vec2)> = sim.world.objects.iter().enumerate().filter(|(_, o)| o.mesh == mesh).map(|(i, o)| (i as u32, o.pos.xz())).collect(); if at.len() < 2 { return Panes::default() }
        // along the longer side of the ground they cover
        let (lo, hi) = at.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p.1), h.max(p.1))); let far = |q: Vec2| at.iter().map(|p| p.1).max_by(|a, b| a.distance_squared(q).total_cmp(&b.distance_squared(q))).unwrap_or(q); let a = far((lo + hi) * 0.5); let d = (far(a) - a).normalize_or(Vec2::X);
        at.sort_by(|x, y| x.1.dot(d).total_cmp(&y.1.dot(d)).then(x.0.cmp(&y.0))); let mut steps: Vec<f32> = at.windows(2).map(|w| w[0].1.distance(w[1].1)).collect(); steps.sort_by(f32::total_cmp); let most = steps.get(steps.len() / 2).copied().unwrap_or(0.0).max(0.3) * GAP;
        let next = |k: usize, j: Option<usize>| j.and_then(|j| at.get(j)).filter(|q| at.get(k).is_some_and(|p| p.1.distance(q.1) <= most)).map(|q| q.0); let mut all: Vec<_> = (0..at.len()).map(|k| (at[k].0, [next(k, k.checked_sub(1)), next(k, Some(k + 1))])).collect(); all.sort_by_key(|p| p.0); let n = all.len();
        let frames: Vec<(u32, Vec2)> = reg.get(FRAME).map_or(vec![], |f| sim.world.objects.iter().enumerate().filter(|(_, o)| o.mesh == f).map(|(i, o)| (i as u32, o.pos.xz())).collect());
        let under = all.iter().map(|p| { let q = sim.world.objects.get(p.0 as usize)?.pos.xz(); frames.iter().map(|f| (f.1.distance(q), f.0)).filter(|f| f.0 <= REACH).min_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1) }).collect();
        Panes { under, all, due: Vec::with_capacity(n), whole: Vec::with_capacity(n) }
    }
    fn row(&self, object: u32) -> Option<[Option<u32>; 2]> { self.all.binary_search_by_key(&object, |p| p.0).ok().map(|k| self.all[k].1) }
    fn on(&mut self, object: u32, side: usize) { if let Some(o) = self.row(object).and_then(|r| r.get(side).copied().flatten()) { if self.due.len() < self.all.len() && !self.due.iter().any(|d| d.1 == o) { self.due.push((1.0 / RATE, o, side)) } } }
    /// After the sim's step, before the remains are laid out. It looks at the panes themselves, so it does not matter what broke them, or when in the tick.
    pub fn step(&mut self, sim: &mut Sim) {
        let up = |sim: &Sim, o: u32| sim.objects.get(o as usize).is_some_and(|s| s.alive); if self.whole.len() != self.all.len() { self.whole.clear(); self.whole.extend(self.all.iter().map(|p| up(sim, p.0))) }
        for k in 0..self.all.len() { let o = self.all[k].0; if self.whole[k] && self.under.get(k).copied().flatten().is_some_and(|f| !up(sim, f)) && up(sim, o) { let p = sim.world.objects.get(o as usize).map_or(Vec3::ZERO, |o| o.pos); sim.harm_solid(Owner::Object(o), 1e6, p) }
            let now = up(sim, o); if self.whole[k] && !now && !self.due.iter().any(|d| d.1 == o) { self.on(o, 0); self.on(o, 1) } self.whole[k] = now }
        let mut i = 0; while i < self.due.len() { self.due[i].0 -= DT; let (left, o, side) = self.due[i]; if left > 0.0 { i += 1; continue } self.due.remove(i);
            // one that is broken already lets the crack run on, one that cannot break stops it
            if up(sim, o) { let p = sim.world.objects.get(o as usize).map_or(Vec3::ZERO, |o| o.pos); sim.harm_solid(Owner::Object(o), 1e6, p); if up(sim, o) { continue } } if let Ok(k) = self.all.binary_search_by_key(&o, |p| p.0) { if let Some(w) = self.whole.get_mut(k) { *w = false } } self.on(o, side) }
    }
    pub fn restore(&mut self) { self.due.clear(); self.whole.clear() }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for d in &self.due { u(d.0.to_bits() as u64 | (d.1 as u64) << 32) } }
}
