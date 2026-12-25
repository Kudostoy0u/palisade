//! What hangs on a wall goes with the wall: wallpaper (`kit/<style>/lining_*`), curtains and flower boxes (`win_*`), and pictures, shelves and clocks without a collider (`clutter/wall_*`, `room/hang_*`).
//! Which thing belongs to which wall follows from the world alone, so it is the same on every machine and for a world read from the cache.
use pal_core::*;
use std::collections::BTreeMap;

/// The one switch. false: such things stay in the air when their wall is gone.
pub const GO_WITH_WALL: bool = true;
/// A thing belongs to a wall in whose frame it lies: so far from the middle, from the plane, and above the foot. Panels are 5 m x 4 m.
const ALONG: f32 = 2.5; const OFF: f32 = 0.35; const HIGH: f32 = 4.0; const SLACK: f32 = 0.02;

fn part(name: &str) -> Option<&str> { let p = name.strip_prefix("kit/")?.split_once('/')?.1; Some(p.split_once('.').map_or(p, |p| p.0)) }
fn is_wall(name: &str) -> bool { part(name).is_some_and(|p| p.starts_with("wall") || p == "inner_wall" || p == "inner_door") }
fn hangs(name: &str) -> bool { part(name).is_some_and(|p| p.starts_with("lining_") || p.starts_with("win_")) || name.starts_with("clutter/wall_") || name.starts_with("room/hang_") }
fn cell(p: Vec3) -> (i32, i32) { ((p.x / 3.0).floor() as i32, (p.z / 3.0).floor() as i32) }
/// How badly a thing fits a wall: its distance from the plane, then from the middle. None: it does not hang there.
fn fit(wall: &WorldObject, thing: &WorldObject) -> Option<f32> {
    let q = wall.rot.inverse() * (thing.pos - wall.pos); if q.x.abs() > ALONG + SLACK || q.z.abs() > OFF || q.y < -SLACK || q.y > HIGH - SLACK { return None }
    // flat on it, not on the wall round the corner
    if (thing.rot * Vec3::Z).dot(wall.rot * Vec3::Z).abs() < 0.8 { return None } Some(q.z.abs() + q.x.abs() * 0.004)
}

#[derive(Default)]
pub struct Hung { /// (wall, thing), ascending
    pub all: Vec<(u32, u32)>, gone: Vec<u32>, /// hidden so far, and to be shown again
    away: Vec<u32>, back: Vec<u32> }
impl Hung {
    pub fn new(w: &WorldData, reg: &MeshRegistry) -> Hung {
        if !GO_WITH_WALL { return Hung::default() } let wall: Vec<bool> = reg.meshes.iter().map(|m| is_wall(&m.name)).collect(); let thing: Vec<bool> = reg.meshes.iter().map(|m| m.shapes.is_empty() && hangs(&m.name)).collect(); let is = |t: &[bool], o: &WorldObject| t.get(o.mesh.0 as usize) == Some(&true);
        let mut at: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new(); for (i, o) in w.objects.iter().enumerate() { if is(&wall, o) { at.entry(cell(o.pos)).or_default().push(i as u32) } }
        let mut all = vec![]; for (i, o) in w.objects.iter().enumerate() { if !is(&thing, o) { continue } let c = cell(o.pos); let mut best: Option<(f32, u32)> = None;
            for z in -1..=1 { for x in -1..=1 { for &k in at.get(&(c.0 + x, c.1 + z)).into_iter().flatten() { if let Some(f) = w.objects.get(k as usize).and_then(|v| fit(v, o)) { if best.is_none_or(|b| (f, k) < b) { best = Some((f, k)) } } } } } if let Some((_, k)) = best { all.push((k, i as u32)) } }
        all.sort_unstable(); let n = all.len(); Hung { all, gone: Vec::with_capacity(n), away: Vec::with_capacity(n), back: vec![] }
    }
    /// What hangs on this wall.
    pub fn on(&self, wall: u32) -> impl Iterator<Item = u32> + '_ { let a = self.all.partition_point(|x| x.0 < wall); self.all[a..].iter().take_while(move |x| x.0 == wall).map(|x| x.1) }
    /// Once per destroyed object. `broke`: nothing draws or lights these any more.
    pub(crate) fn fell(&mut self, wall: u32, broke: &mut [bool]) { let a = self.all.partition_point(|x| x.0 < wall); for x in self.all.get(a..).unwrap_or(&[]).iter().take_while(|x| x.0 == wall) { if let Some(b) = broke.get_mut(x.1 as usize).filter(|b| !**b) { *b = true; self.gone.push(x.1); self.away.push(x.1); } } }
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for o in self.gone.drain(..) { f(o, false) } for o in self.back.drain(..) { f(o, true) } }
    /// The walls stand again: so does what hung on them.
    pub fn restore(&mut self) { self.gone.clear(); self.back.append(&mut self.away); }
}
