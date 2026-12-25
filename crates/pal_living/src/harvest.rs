//! The wheat falls behind the harvester. Every crop patch near its way is an object of the world and has one number: how far the harvester has driven when its reel
//! reaches it. So what is cut follows from that one distance alone: the same on every machine, and right at once for somebody who joins late.
use crate::{movers::{Movers, Way, PACE}, Drawn};
use pal_core::{crops::CropMap, glam::Vec3Swizzles, *};
use pal_sim::*;

/// One switch for the cutting. false: the harvester drives and the wheat stays.
pub const CUTS: bool = true;
/// Stalks go down over so many metres of the harvester's way. Shorter than the machine: the rest happens under it.
const FALLS: f32 = 1.4;
/// The windrow behind the machine lies in pieces of so many metres.
const ROW: f32 = 2.0;
/// A patch goes when its middle is this far behind the front of the reel, and at the latest so far behind that.
const INTO: f32 = 0.9; const DEEP: f32 = 2.6;
/// Stubble and straw are low: farther away the painted ground does it.
const LOW: f32 = 130.0;

#[derive(Clone, Copy, Debug)]
struct Patch { at: f32, object: u32, stubble: Option<MeshId> }
#[derive(Default)]
pub struct Harvest { /// the mover, and what it cuts, in the order it gets there
    by: Option<u32>, patches: Vec<Patch>, cells: Vec<(f32, u32)>, rows: Vec<(f32, Vec3, Quat)>, straw: Option<MeshId>, /// how far into these lists, and what was already told
    cut: usize, mown: std::ops::Range<usize>, laid: usize, told: usize, way: f32, puff: u8 }
impl Harvest {
    pub fn new(sim: &Sim, reg: &MeshRegistry, movers: &Movers) -> Harvest {
        let Some(m) = movers.all.iter().find(|m| CUTS && matches!(m.spec.way, Way::Rounds { .. })) else { return Harvest::default() }; let w = &sim.world; let (wide, front) = m.front(); let whole = m.whole();
        // crops that stand, in squares of 8 m, so that a step along the way asks only its neighbours
        let square = |p: Vec2| ((p + WORLD_HALF) / 8.0).floor().as_ivec2(); let mut near: std::collections::BTreeMap<(i32, i32), Vec<u32>> = Default::default();
        for (i, o) in w.objects.iter().enumerate() { let n = &reg.asset(o.mesh).name; if n.starts_with("nature/crop_") && !n.starts_with("nature/crop_stubble") { let q = square(o.pos.xz()); near.entry((q.x, q.y)).or_default().push(i as u32) } }
        let mut at: std::collections::BTreeMap<u32, f32> = Default::default(); let mut rows = vec![]; let mut from = 0.0f32;
        for k in 0..=(whole / PACE) as usize { let s = k as f32 * PACE; let (p, d) = (m.on(s), (m.on(s + 1.0) - m.on(s - 1.0)).normalize_or(Vec2::NEG_Y)); let side = vec2(-d.y, d.x); let q = square(p + d * front); let mut some = false;
            for z in -1..=1 { for x in -1..=1 { for &o in near.get(&(q.x + x, q.y + z)).into_iter().flatten() { if at.contains_key(&o) { continue } let Some(c) = w.objects.get(o as usize).map(|c| c.pos.xz() - p) else { continue }; let behind = front - c.dot(d); if (INTO..=DEEP).contains(&behind) && c.dot(side).abs() <= wide { at.insert(o, s); some = true } } } }
            if some { from = s } // where it cut something it leaves straw, a machine's length later
            if k % (ROW / PACE) as usize == 0 && s > 0.0 && s - from < 5.0 && from > 0.0 { let g = vec3(p.x, sim.phys.ground(p.x, p.y), p.y); let (a, b) = (p + d, p - d); let up = (sim.phys.ground(a.x, a.y) - sim.phys.ground(b.x, b.y)) * 0.5; let rot = Quat::from_rotation_y((-d.x).atan2(-d.y)) * Quat::from_rotation_x(up.atan()); rows.push((s + front, g, rot)) } }
        // a cell of the crop map is bare when the last patch over it is gone; one that stays keeps it
        let mut last: std::collections::BTreeMap<u32, f32> = Default::default(); for (i, o) in w.objects.iter().enumerate() { let n = &reg.asset(o.mesh).name; if n.starts_with("nature/crop_") && !n.starts_with("nature/crop_stubble") { let s = at.get(&(i as u32)).copied().unwrap_or(f32::INFINITY); if s.is_finite() || o.pos.xz().distance(m.on(0.0)) < 200.0 { CropMap::under(o, n, |c| { let l = last.entry(c).or_insert(0.0); *l = l.max(s) }) } } }
        let mut cells: Vec<(f32, u32)> = last.into_iter().filter(|c| c.1.is_finite()).map(|(c, s)| (s, c)).collect(); cells.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let stub = |n: &str| if n.ends_with("_a") { reg.get("nature/crop_stubble_a") } else if n.ends_with("_s") { reg.get("nature/crop_stubble_s") } else { None };
        let mut patches: Vec<Patch> = at.into_iter().filter_map(|(object, at)| w.objects.get(object as usize).map(|o| Patch { at, object, stubble: stub(&reg.asset(o.mesh).name) })).collect(); patches.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.object.cmp(&b.object)));
        Harvest { by: Some(m.object), patches, cells, rows, straw: reg.get("living/straw_row"), ..Default::default() }
    }
    /// After the movers have moved.
    pub fn step(&mut self, sim: &mut Sim, movers: &Movers) {
        self.mown = self.mown.end..self.mown.end; let Some(m) = self.by.and_then(|o| movers.by_object(o)) else { return }; self.way = m.at; let was = self.cut;
        while self.patches.get(self.cut).is_some_and(|p| p.at <= m.at) { self.cut += 1 } while self.cells.get(self.mown.end).is_some_and(|c| c.0 <= m.at) { self.mown.end += 1 } while self.rows.get(self.laid).is_some_and(|r| r.0 <= m.at) { self.laid += 1 }
        if self.cut > was { self.puff = 4 } // stalks run through for about a second
        if self.puff > 0 && !m.held && sim.tick % 15 == 0 { self.puff -= 1; let (wide, front) = m.front(); let dir = m.now.rot * Vec3::NEG_Z; sim.events.push(GameEvent::Living(LivingEvent::Mown { object: m.object, pos: m.now.pos + dir * (front - 0.7) + Vec3::Y * 0.9, dir, wide })) }
    }
    /// Cells of the crop map that were cut in the last step.
    pub fn mown(&self) -> impl Iterator<Item = &u32> + '_ { self.cells.get(self.mown.clone()).unwrap_or(&[]).iter().map(|c| &c.1) }
    /// (patches cut, patches it will cut in all)
    pub fn count(&self) -> (usize, usize) { (self.cut, self.patches.len()) }
    /// Every patch it will cut, and how far it has driven by then.
    pub fn plan(&self) -> impl Iterator<Item = (u32, f32)> + '_ { self.patches.iter().map(|p| (p.object, p.at)) }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for p in self.patches.get(self.told..self.cut).unwrap_or(&[]) { f(p.object, false) } self.told = self.cut }
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, mut f: impl FnMut(Drawn)) {
        for p in self.patches.get(..self.cut).unwrap_or(&[]) { let Some(o) = w.objects.get(p.object as usize) else { continue }; let d = o.pos.distance_squared(eye); let k = (self.way - p.at) / FALLS;
            if k < 1.0 { if d < range * range { f(Drawn { flat: [o.pos.y, 1.0 - 0.9 * k.max(0.0)], ..Drawn::new(p.object, o.mesh, o.pos, o.rot) }) } } else if d < LOW * LOW { if let Some(m) = p.stubble { f(Drawn::new(p.object, m, o.pos, o.rot)) } } }
        if let (Some(m), Some(by)) = (self.straw, self.by) { for (_, p, q) in self.rows.get(..self.laid).unwrap_or(&[]) { if p.distance_squared(eye) < LOW * LOW { f(Drawn::new(by, m, *p, *q)) } } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { u(self.cut as u64 | (self.mown.end as u64) << 32) }
}
