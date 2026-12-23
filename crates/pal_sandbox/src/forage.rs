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

const CELL: f32 = 16.0;
const N: usize = (2.0 * WORLD_HALF / CELL) as usize;
fn cell(v: f32) -> usize { (((v + WORLD_HALF) / CELL) as i32).clamp(0, N as i32 - 1) as usize }
/// Fixed grid over the places where food grows (`start[c]..start[c + 1]` = items of cell c), plus a short list of pieces put down elsewhere.
pub struct Forage { pub items: Vec<Morsel>, start: Vec<u32>, loose: Vec<u32> }
impl Forage {
    pub fn new(spots: &[FoodSpot]) -> Forage {
        let mut v: Vec<&FoodSpot> = spots.iter().filter(|s| s.pos.is_finite()).collect(); let key = |s: &FoodSpot| cell(s.pos.z) * N + cell(s.pos.x);
        v.sort_by_key(|s| key(s)); let mut start = vec![0u32; N * N + 1]; for s in &v { start[key(s) + 1] += 1 } for i in 0..N * N { start[i + 1] += start[i] }
        Forage { items: v.iter().map(|s| Morsel { food: s.food, pos: s.pos, yaw: s.yaw, scale: s.scale, gone: false, moved: false }).collect(), start, loose: Vec::with_capacity(LOOSE) }
    }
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
            out.push(UseOffer { target: UseTarget { owner: UseOwner::Sandbox, id }, pos: m.pos + Vec3::Y * 0.1, reach: REACH, bias: if ok { 0.1 } else { 0.9 }, hold: 0.0, title: m.food.name(), verb: if ok { "Eat" } else if rule(m.food).shield { "Shield is full" } else { "Health is full" }, rarity: None, enabled: ok }) });
    }
    /// Closest food that would help: `health` / `shield` say what is missing.
    pub fn nearest(&self, p: Vec3, r: f32, health: bool, shield: bool) -> Option<(u32, Vec3)> {
        let mut best: Option<(f32, u32, Vec3)> = None;
        self.near(p, r, |k, m| if !m.gone && (if rule(m.food).shield { shield } else { health }) { let d = m.pos.distance_squared(p); if best.map_or(true, |b| d < b.0) { best = Some((d, k, m.pos)) } });
        best.map(|b| (b.1, b.2))
    }
    pub(crate) fn take(&mut self, k: u32) { self.items[k as usize].gone = true; self.loose.retain(|x| *x != k) }
    /// Back on the ground at the feet of whoever held it.
    pub(crate) fn put_down(&mut self, k: u32, feet: Vec3, phys: &PhysWorld) {
        let y = phys.raycast(feet + Vec3::Y * 0.6, Vec3::NEG_Y, 60.0, |o| matches!(o, Owner::Prop(_))).map_or_else(|| phys.ground(feet.x, feet.z), |h| h.pos.y);
        let m = &mut self.items[k as usize]; m.moved = true; m.pos = vec3(feet.x, y, feet.z);
        if self.loose.len() < LOOSE { m.gone = false; self.loose.push(k) }
    }
}
