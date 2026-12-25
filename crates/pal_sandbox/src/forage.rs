//! Food in the landscape: where it lies, who may take it, what it does.
use crate::*;
use pal_core::phys::*;

/// What one piece of food does. It is little, so it may fill up to 100.
#[derive(Clone, Copy, Debug)]
pub struct FoodRule { pub secs: f32, pub amount: f32, pub shield: bool }
/// For comparison: a Field Wrap gives 15 health in 3 s anywhere. Food is quicker but tied to its place; two or three pieces are worth one wrap or cell.
pub const fn rule(f: Food) -> FoodRule { match f { Food::Apple => FoodRule { secs: 1.0, amount: 7.0, shield: false }, Food::Saltberry => FoodRule { secs: 0.9, amount: 5.0, shield: true },
    Food::Tincap => FoodRule { secs: 1.0, amount: 8.0, shield: true }, Food::Cabbage => FoodRule { secs: 1.4, amount: 12.0, shield: false } } }
const REACH: f32 = 2.3;
/// At most this many pieces lie away from where they grew; past that a dropped piece is lost.
const LOOSE: usize = 64;

#[derive(Clone, Copy, Debug)]
pub struct Morsel { pub food: Food, pub pos: Vec3, pub yaw: f32, pub scale: f32, /// eaten, or in somebody's hand
    pub gone: bool, /// lies somewhere else than where it grew
    pub moved: bool }

fn at(m: &Morsel) -> Vec3 { m.pos + Vec3::Y * 0.1 }
/// Size on the ground. Fruit is drawn larger than life: it has to be found from ten metres, in grass.
pub fn show(f: Food) -> f32 { match f { Food::Apple => 1.5, Food::Tincap => 1.7, Food::Saltberry => 1.15, Food::Cabbage => 1.0 } }
/// From the middle of a fruit to its edge as it is drawn at scale 1, metres (tests/forage.rs compares it with the mesh).
fn edge(f: Food) -> f32 { match f { Food::Apple => 0.10, Food::Tincap => 0.28, Food::Saltberry => 0.48, Food::Cabbage => 0.37 } }
const CELL: f32 = 16.0;
const N: usize = (2.0 * WORLD_HALF / CELL) as usize;
fn cell(v: f32) -> usize { (((v + WORLD_HALF) / CELL) as i32).clamp(0, N as i32 - 1) as usize }
/// Fixed grid over the places where food grows (`start[c]..start[c + 1]` = items of cell c), plus a short list of pieces put down elsewhere.
pub struct Forage { pub items: Vec<Morsel>, start: Vec<u32>, loose: Vec<u32>, /// counts up whenever something was eaten, taken or put down
    pub version: u32 }
impl Forage {
    pub fn new(spots: &[FoodSpot]) -> Forage {
        let mut v: Vec<&FoodSpot> = spots.iter().filter(|s| s.pos.is_finite()).collect(); let key = |s: &FoodSpot| cell(s.pos.z) * N + cell(s.pos.x);
        v.sort_by_key(|s| key(s)); let mut start = vec![0u32; N * N + 1]; for s in &v { start[key(s) + 1] += 1 } for i in 0..N * N { start[i + 1] += start[i] }
        Forage { items: v.iter().map(|s| Morsel { food: s.food, pos: s.pos, yaw: s.yaw, scale: s.scale, gone: false, moved: false }).collect(), start, loose: Vec::with_capacity(LOOSE), version: 0 }
    }
    /// Everything that can be eaten now, as bots want it: (id of the use target, position, reach, health it gives, shield it gives). Pressing the key is enough.
    /// Make the list again when `version` has changed; the bot needs `Sandbox::claim` on the tick it presses.
    pub fn uses(&self, mut f: impl FnMut(u32, Vec3, f32, f32, f32)) { for (i, m) in self.items.iter().enumerate() { if !m.gone { let r = rule(m.food); f(i as u32, at(m), REACH, if r.shield { 0.0 } else { r.amount }, if r.shield { r.amount } else { 0.0 }) } } }
    /// Where the mark for piece `k` is drawn: beside the fruit as the player sees it, never over it. What the key takes is still decided at the fruit itself.
    pub(crate) fn mark(&self, k: u32, yaw: f32) -> Option<Vec3> { let m = self.items.get(k as usize)?; Some(m.pos + yaw_right(yaw) * (edge(m.food) * m.scale + 0.06).max(0.34) + Vec3::Y * 0.34) }
    /// Visit everything within `r` of `p` (horizontally), eaten things included.
    pub fn near(&self, p: Vec3, r: f32, mut f: impl FnMut(u32, &Morsel)) {
        let hit = |m: &Morsel| xz(m.pos).distance_squared(xz(p)) < r * r;
        for z in cell(p.z - r)..=cell(p.z + r) { let (a, b) = (self.start[z * N + cell(p.x - r)], self.start[z * N + cell(p.x + r) + 1]);
            for i in a..b { let m = &self.items[i as usize]; if !m.moved && hit(m) { f(i, m) } } }
        for &i in &self.loose { let m = &self.items[i as usize]; if hit(m) { f(i, m) } }
    }
    /// Use offers for everything in reach. Food that would do nothing is offered disabled, behind anything useful.
    pub fn offers(&self, a: &Actor, out: &mut Vec<UseOffer>) {
        self.near(a.mv.pos, REACH, |id, m| if !m.gone { let ok = useful(m.food, a);
            out.push(UseOffer { target: UseTarget { owner: UseOwner::Sandbox, id }, pos: at(m), reach: REACH, bias: if ok { 0.1 } else { 0.9 }, hold: 0.0, title: m.food.name(), verb: if ok { "Eat" } else if rule(m.food).shield { "Shield is full" } else { "Health is full" }, rarity: None, enabled: ok }) });
    }
    /// Closest food that would help: `health` / `shield` say what is missing.
    pub fn nearest(&self, p: Vec3, r: f32, health: bool, shield: bool) -> Option<(u32, Vec3)> {
        let mut best: Option<(f32, u32, Vec3)> = None;
        self.near(p, r, |k, m| if !m.gone && (if rule(m.food).shield { shield } else { health }) { let d = m.pos.distance_squared(p); if best.map_or(true, |b| d < b.0) { best = Some((d, k, m.pos)) } });
        best.map(|b| (b.1, b.2))
    }
    pub(crate) fn take(&mut self, k: u32) { self.items[k as usize].gone = true; self.version += 1; self.loose.retain(|x| *x != k) }
    /// Where a piece is now, as another machine says.
    pub(crate) fn hear(&mut self, k: usize, gone: bool, to: Option<Vec3>) {
        let Some(m) = self.items.get_mut(k) else { return }; m.gone = gone; if let Some(p) = to { m.pos = p; m.moved = true } self.version += 1; let k = k as u32; self.loose.retain(|x| *x != k); if to.is_some() && !gone && self.loose.len() < LOOSE { self.loose.push(k) }
    }
    /// Back on the ground at the feet of whoever held it.
    pub(crate) fn put_down(&mut self, k: u32, feet: Vec3, phys: &PhysWorld) {
        let y = phys.raycast(feet + Vec3::Y * 0.6, Vec3::NEG_Y, 60.0, |o| matches!(o, Owner::Prop(_))).map_or_else(|| phys.ground(feet.x, feet.z), |h| h.pos.y);
        let m = &mut self.items[k as usize]; m.moved = true; self.version += 1; m.pos = vec3(feet.x, y, feet.z);
        if self.loose.len() < LOOSE { m.gone = false; self.loose.push(k) }
    }
}
