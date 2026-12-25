//! Buried survey caches: a leaning stake with a rag marks soft ground. Three blows with the pickaxe bring a tin up. With it comes a torn chart that
//! shows whoever dug where another one lies, so one find leads to the next.
use crate::*;
use pal_core::phys::*;
use ItemKind::*;

pub const CACHES: u32 = SANDBOX_PROP + (5 << 16);
/// blows until the tin is up
pub const DIGS: u8 = 3;
/// The chart shows a cache this far from the last one: a walk, not a march.
const NEXT: (f32, f32) = (110.0, 520.0);
const GUNS: [(ItemKind, f32); 5] = [(AssaultRifle, 30.0), (PumpShotgun, 20.0), (Smg, 20.0), (BurstRifle, 14.0), (Sniper, 16.0)];
const RARE: [(Rarity, f32); 4] = [(Rarity::Uncommon, 18.0), (Rarity::Rare, 46.0), (Rarity::Epic, 28.0), (Rarity::Legendary, 8.0)];

pub struct Cache { pub pos: Vec3, pub yaw: f32, tilt: Quat, pub digs: u8, /// 1 right after a blow, then falling
    pub shake: f32, /// false: a place kept free for one this machine has not heard of
    pub there: bool, cols: Vec<ColliderId> }
impl Cache { pub fn open(&self) -> bool { self.digs >= DIGS }
    fn new(sim: &mut Sim, k: usize, p: Vec3, yaw: f32) -> Cache { let n = sim.phys.hf.normal(p.x, p.z); let tilt = Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y)); let cols = sim.phys.add_all(&mound_shapes(), p, tilt * Quat::from_rotation_y(yaw), 1.0, Owner::Prop(CACHES + k as u32)); Cache { pos: p, yaw, tilt, digs: 0, shake: 0.0, there: true, cols } } }
pub struct Caches { pub list: Vec<Cache>, /// per actor: the cache on the chart, seconds since the last blow, blows it made
    who: Vec<(Option<(u16, Vec3)>, f32, u8)> }
impl Caches {
    pub fn new(sim: &mut Sim, spots: &[(Vec3, f32)]) -> Caches {
        let list = spots.iter().enumerate().map(|(k, (p, yaw))| Cache::new(sim, k, *p, *yaw)).collect();
        Caches { list, who: vec![(None, 9.0, 0); sim.actors.len()] }
    }
    /// Where the chart of an actor points.
    pub fn chart(&self, id: ActorId) -> Option<Vec3> { self.who.get(id as usize)?.0.map(|c| c.1) }
    pub(crate) fn since(&self, id: usize) -> (f32, u8) { self.who.get(id).map_or((9.0, 0), |w| (w.1, w.2)) }
    pub(crate) fn hear_chart(&mut self, id: usize, chart: Option<Vec3>, since: f32, digs: u8) { if let Some(w) = self.who.get_mut(id) { *w = (chart.map(|p| (u16::MAX, p)), since, digs) } }
    /// A cache that came into view, or was dug at.
    pub(crate) fn hear(&mut self, sim: &mut Sim, k: usize, pos: Vec3, yaw: f32, digs: u8) {
        while self.list.len() <= k { self.list.push(Cache { pos: Vec3::ZERO, yaw: 0.0, tilt: Quat::IDENTITY, digs: DIGS, shake: 0.0, there: false, cols: vec![] }) } if !self.list[k].there { self.list[k] = Cache::new(sim, k, pos, yaw) }
        let c = &mut self.list[k]; if digs > c.digs { c.digs = digs; c.shake = 1.0 } if c.open() { for c in c.cols.drain(..) { sim.phys.remove(c) } }
    }
    pub(crate) fn coast(&mut self) { for w in &mut self.who { w.1 = (w.1 + DT).min(9.0) } for c in &mut self.list { c.shake = (c.shake - DT * 5.0).max(0.0) } }
    /// Share dug, for a moment after a blow of one's own.
    pub fn progress(&self, id: ActorId) -> Option<f32> { self.who.get(id as usize).filter(|w| w.1 < 1.2).map(|w| w.2 as f32 / DIGS as f32) }
    pub fn listen(&mut self, sim: &mut Sim, rng: &mut Rng) {
        self.coast();
        // only the pickaxe digs: bullets and blasts leave the ground as it is
        for j in 0..sim.prop_hits.len() { let h = sim.prop_hits[j]; let Some(k) = h.prop.checked_sub(CACHES).map(|k| k as usize).filter(|k| *k < self.list.len()) else { continue }; let Some(by) = h.by else { continue };
            if self.list[k].open() || !sim.actors.get(by as usize).is_some_and(|a| a.held() == Some(Pickaxe) && a.action.kind == ActionKind::Swing) { continue }
            let c = &mut self.list[k]; c.digs += 1; c.shake = 1.0; let (pos, left) = (c.pos, DIGS - c.digs); if let Some(w) = self.who.get_mut(by as usize) { w.1 = 0.0; w.2 = c.digs } sim.events.push(GameEvent::Sandbox(SandboxEvent::Dig { actor: by, pos, left })); if left > 0 { continue }
            for c in self.list[k].cols.drain(..) { sim.phys.remove(c) }
            sim.events.push(GameEvent::Sandbox(SandboxEvent::CacheOpen { actor: by, pos })); loot(sim, rng, pos, by);
            // the chart: the nearest one still in the ground, but not next door
            let to = self.list.iter().enumerate().filter(|(_, o)| !o.open()).map(|(i, o)| (xz(o.pos).distance(xz(pos)), i)).filter(|d| (NEXT.0..NEXT.1).contains(&d.0)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for w in &mut self.who { if w.0.is_some_and(|c| c.0 == k as u16) { w.0 = None } }
            if let (Some((_, i)), Some(w)) = (to, self.who.get_mut(by as usize)) { let at = self.list[i].pos; w.0 = Some((i as u16, at)); sim.events.push(GameEvent::Sandbox(SandboxEvent::ChartFound { actor: by, pos: at })) } }
        if sim.tick % 30 == 0 { for (w, a) in self.who.iter_mut().zip(&sim.actors) { if !a.alive { w.0 = None } } }
    }
    pub fn draw(&self, eye: Vec3, range: f32, time: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for (k, c) in self.list.iter().enumerate() { if !c.there || c.pos.distance_squared(eye) > range * range * 6.0 { continue } let q = c.tilt * Quat::from_rotation_y(c.yaw);
            f(models::SOIL + c.digs.min(DIGS) as usize, c.pos, q, 1.0);
            // every blow makes the stake tremble; the rag hangs in the wind that blows towards +X
            let lean = Quat::from_rotation_y(c.yaw) * Quat::from_rotation_x(0.15 + (time * 47.0).sin() * 0.05 * c.shake) * Quat::from_rotation_z(0.07); let foot = c.pos + Quat::from_rotation_y(c.yaw) * vec3(0.34, -0.05, 0.42); f(models::STAKE, foot, lean, 1.0);
            let t = time + k as f32 * 1.7; let y = std::f32::consts::FRAC_PI_2 + (t * 1.3).sin() * 0.25 + (t * 3.7).sin() * 0.09; f(models::RAG, foot + lean * vec3(0.0, 1.08, 0.0), Quat::from_rotation_y(y) * Quat::from_rotation_x(0.25 + (t * 2.6).sin() * 0.12), 1.0) }
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for c in &self.list { u(c.digs as u64) } for w in &self.who { u(w.0.map_or(0, |k| k.0 as u64 + 1)) } }
}
/// Low mound; only its top shows.
pub fn mound_shapes() -> [Shape; 1] { [Shape::boxy(vec3(0.0, 0.05, 0.0), vec3(1.05, 0.34, 1.05))] }
/// Better than a locker: a good gun with ammunition, something to heal, material. It pops up and lands around the hole, on the side of the digger.
fn loot(sim: &mut Sim, rng: &mut Rng, pos: Vec3, by: ActorId) {
    let k = GUNS[rng.weighted(&GUNS.map(|g| g.1))].0; let r = RARE[rng.weighted(&RARE.map(|g| g.1))].0; let r = if k == Sniper { r.max(Rarity::Rare) } else { r }; let k = if r < Rarity::Epic { k } else { match k {
        AssaultRifle => BattleRifle, PumpShotgun => HeavyShotgun, Smg => CompactSmg, BurstRifle => BullpupRifle, _ => k,
    } };
    let a = gun(k, r).map_or(0, |g| g.ammo);
    let heal = match rng.below(4) { 0 => Stack::new(Medkit, Rarity::Uncommon, 1), 1 => Stack::new(ShieldBig, Rarity::Rare, 1), _ => Stack::new(ShieldSmall, Rarity::Uncommon, 3) };
    let set = [Stack::new(k, r, 1), Stack::new(ammo_item(a), Rarity::Common, [120, 80, 16, 20, 3][a.min(4)]), heal, Stack::new([Wood, Brick, Metal][rng.below(3)], Rarity::Common, 60)];
    let to = sim.actors.get(by as usize).map_or(Vec2::X, |a| xz(a.mv.pos - pos)).normalize_or(Vec2::X);
    for (i, s) in set.into_iter().enumerate() { let d = to.rotate(Vec2::from_angle((i as f32 - 1.5) * 0.75)) * rng.range(1.3, 1.9); sim.spawn_pickup(s, pos + Vec3::Y * 0.4, vec3(d.x, 4.6, d.y)); }
}
