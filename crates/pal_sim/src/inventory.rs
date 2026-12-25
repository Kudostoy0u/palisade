//! Loot tables, pickups, chests, slots and interaction.
use crate::*;

/// Hidden things skipped before the use key gives up for this tick.
const TRIES: u32 = 12;
// Never allocate a slot or replace an item when walking over loot.
fn top_up(slots: &mut [Option<Stack>], st: &mut Stack) {
    let max = stack_max(st.item);
    for s in slots.iter_mut().flatten() {
        if s.item == st.item && s.rarity == st.rarity && s.count < max {
            let n = st.count.min(max - s.count);
            s.count += n;
            st.count -= n;
            if st.count == 0 { break }
        }
    }
}
#[test]
fn walking_over_medkits_only_fills_existing_slots() {
    let kit = |n| Stack::new(Medkit, Rarity::Uncommon, n);
    let mut slots = [Some(kit(1)), None];
    let mut loot = kit(3);
    top_up(&mut slots, &mut loot);
    assert_eq!((slots[0].unwrap().count, slots[1].is_none(), loot.count), (3, true, 1));
}
const AUTO_R: f32 = 1.5;
use ItemKind::*;

/// Rarity weights: floor, chest, supply, bonded locker.
const RARITY: [[f32; 5]; 4] = [[33.0, 26.0, 33.0, 5.5, 2.5], [20.0, 32.0, 37.5, 7.5, 3.0], [0.0, 0.0, 15.0, 50.0, 35.0], [0.0, 8.0, 47.0, 32.0, 13.0]];
/// `tier` of a bonded locker. What may lie in it is what lies in a locker; only the odds differ.
const BONDED: usize = 3;
/// Bonded lockers in one match, and the distance between any two of them.
pub const BONDS: usize = 3; const BOND_GAP: f32 = 450.0;
const RAR: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];

/// Everything finished that may lie in place `tier` (0 floor, 1 locker, 2 supply crate) and passes `ok`, with its share, in table order.
fn pool(tier: usize, classes: &[ItemClass], ok: impl Fn(&ItemDef) -> bool) -> Vec<(ItemKind, f32)> {
    let t = if tier == BONDED { 1 } else { tier.min(2) }; classes.iter().flat_map(|c| ITEMS.iter().filter(move |d| d.class == *c)).filter(|d| d.ready && d.odds[t] > 0.0 && ok(d)).map(|d| (d.kind, d.odds[t])).collect()
}
fn draw(rng: &mut math::Rng, p: &[(ItemKind, f32)]) -> Option<ItemKind> { if p.is_empty() { return None } p.get(rng.weighted(&p.iter().map(|x| x.1).collect::<Vec<_>>())).map(|x| x.0) }
/// The rarity is rolled first, then a gun that exists in it, so that more high-end guns never make high rarities more common, and one that ends at Rare
/// leaves Epic rolls to its better sister. Sniper and launcher are the exception: they take part in every roll and are lifted to Rare.
pub fn roll_gun(rng: &mut math::Rng, tier: usize) -> Stack {
    let r = RAR[rng.weighted(&RARITY[tier.min(3)])];
    let p = pool(tier, &[ItemClass::Gun], |d| r <= d.rarity.1 && (r >= d.rarity.0 || matches!(d.kind, Sniper | Launcher)));
    let k = draw(rng, &p).unwrap_or(AssaultRifle); Stack::new(k, r.max(k.def().rarity.0), 1)
}
/// One pickup worth of ammo.
pub fn ammo_pack(i: usize) -> Stack { Stack::new(ammo_item(i), Rarity::Common, [60, 40, 8, 10, 2][i.min(4)]) }
/// What lies beside a found gun, whose own magazine is full: two more magazines, or three where two are less than a loose pile (pistol).
/// In a supply crate three magazines, and never less than three piles; in a bonded locker half way between the two.
fn gun_ammo(g: &Stack, tier: usize) -> Stack {
    let mut p = ammo_pack(gun(g.item, g.rarity).map_or(0, |s| s.ammo));
    p.count = if tier == 2 { 3 * g.mag.max(p.count) } else if tier == BONDED { 5 * g.mag.max(p.count) / 2 } else if 2 * g.mag < p.count { 3 * g.mag } else { 2 * g.mag }; p
}
fn roll_heal(rng: &mut math::Rng, tier: usize) -> Stack {
    let mut p = pool(tier, &[ItemClass::Heal], |_| true); p.extend(pool(tier, &[ItemClass::Throwable, ItemClass::Gadget], |_| true));
    let d = draw(rng, &p).unwrap_or(Bandage).def(); Stack::new(d.kind, d.rarity.0, d.found)
}
fn roll_ammo(rng: &mut math::Rng) -> Stack { ammo_pack(rng.weighted(&[30.0, 32.0, 9.0, 24.0, 5.0])) }
fn roll_res(rng: &mut math::Rng, n: u32) -> Stack { Stack::new([Wood, Brick, Metal][rng.below(3)], Rarity::Common, n) }
/// Share of lockers that hold a fishing rod on top of their normal contents.
const ROD_SHARE: f32 = 0.04;
fn chest_loot(rng: &mut math::Rng, tier: usize, out: &mut Vec<Stack>) {
    let guns = |rng: &mut math::Rng, out: &mut Vec<Stack>| { let mut g = roll_gun(rng, tier); for _ in 0..8 { if out.iter().all(|s| s.item != g.item) { break } g = roll_gun(rng, tier) } out.push(g); // a crate never holds the same gun twice
        out.push(gun_ammo(&g, tier)); };
    guns(rng, out);
    if tier == 2 { guns(rng, out); out.push(Stack::new(ShieldBig, Rarity::Rare, 2)); out.push(Stack::new(Medkit, Rarity::Uncommon, 1)); for k in [Wood, Brick, Metal] { out.push(Stack::new(k, Rarity::Common, 80)) } }
    else if tier == BONDED { out.push(Stack::new(ShieldBig, Rarity::Rare, 1)); out.push(roll_res(rng, 60)) }
    else { out.push(roll_heal(rng, tier)); out.push(roll_res(rng, 30)); }
}

/// Which of the places hold a bonded locker in this match. Its own dice, so that the rest of the loot does not depend on how many places there are.
fn bonded(loot: &[LootSpot], seed: u64) -> [Option<usize>; BONDS] {
    let mut c: Vec<usize> = (0..loot.len()).filter(|i| loot[*i].kind == LootKind::Bonded).collect(); let mut r = math::Rng::new(seed ^ 0xB04D_ED5E_A15E_A1ED); for i in (1..c.len()).rev() { c.swap(i, r.below(i + 1)) }
    let mut out = [None; BONDS]; let mut n = 0; for i in c { if n < BONDS && out[..n].iter().flatten().all(|k: &usize| loot[*k].pos.distance(loot[i].pos) >= BOND_GAP) { out[n] = Some(i); n += 1 } } out
}
impl Sim {
    pub(crate) fn spawn_loot(&mut self, seed: u64) {
        let w = self.world.clone(); let bonds = bonded(&w.loot, seed);
        for (n, l) in w.loot.iter().enumerate() {
            match l.kind {
                LootKind::Floor => {
                    let mut v = vec![]; let rng = &mut self.rng;
                    match rng.weighted(&[50.0, 24.0, 14.0, 12.0]) { 0 => { let g = roll_gun(rng, 0); v.push(g); v.push(gun_ammo(&g, 0)); } 1 => v.push(roll_heal(rng, 0)), 2 => v.push(roll_ammo(rng)), _ => v.push(roll_res(rng, 30)) }
                    for (k, s) in v.into_iter().enumerate() {
                        let p = if k == 0 { l.pos } else { let start = self.rng.f() * 6.28; self.beside(l.pos, start, if matches!(s.item, AmmoHeavy | AmmoRockets) { 0.8 } else { 0.68 }) };
                        self.add_pickup(s, p, Vec3::ZERO, true);
                    }
                }
                k => {
                    let id = self.chests.len() as u32; let ammo = k == LootKind::AmmoBox;
                    self.chests.push(Chest { id, pos: l.pos, yaw: l.yaw, ammo, opened: false, bonded: bonds.contains(&Some(n)) });
                    let cols = self.phys.add_all(&self.chest_shapes[ammo as usize], l.pos, Quat::from_rotation_y(l.yaw), 1.0, Owner::Prop(id));
                    self.chest_cols.push(cols);
                }
            }
        }
    }
    /// A place `gap` metres from `c` on the same floor with nothing in between: the first free direction from `start` round, else a little farther, else the
    /// longest way that is free.
    fn beside(&self, c: Vec3, start: f32, gap: f32) -> Vec3 {
        let up = Vec3::Y * 0.4; let floor = |p: Vec3| self.phys.raycast(p + up, -Vec3::Y, 0.9, |_| false).map(|h| h.pos.y); let here = floor(c); let mut best = (0.0f32, c);
        for d in [gap, gap + 0.3] { for k in 0..16 {
            let dir = math::yaw_dir(start + k as f32 * std::f32::consts::TAU / 16.0); let free = self.phys.raycast(c + up, dir, d + 0.15, |_| false).map_or(d, |h| (h.t - 0.15).max(0.0));
            if free <= best.0 { continue } let mut p = c + dir * free;
            match (here, floor(p)) { (Some(a), Some(b)) if (a - b).abs() < 0.3 => p.y += b - a, (None, _) => {} _ => continue }
            if free >= d { return p } best = (free, p);
        } }
        best.1
    }
    fn add_pickup(&mut self, stack: Stack, pos: Vec3, vel: Vec3, resting: bool) -> u32 {
        if self.ghost() { return 0 }
        let stack = self.loot_for_mode(stack); let id = self.next_id; self.next_id += 1; self.pickups.push(Pickup { id, stack, pos, vel, resting }); id
    }
    /// Drop an item into the world with a little pop.
    pub fn spawn_pickup(&mut self, stack: Stack, pos: Vec3, vel: Vec3) -> u32 { self.add_pickup(stack, pos, vel, false) }
    /// Throw items out so that each one gets its own free place on the ground: nearest first, in a fan in front of a locker (`yaw`), else all round.
    /// They land one after another, 60 ms apart when there are few, and all at rest after about a second. `middle` = where the heap lies, else right below `pos`.
    fn burst(&mut self, items: &[Stack], pos: Vec3, yaw: Option<f32>, middle: Option<Vec3>) {
        let n = items.len().max(1) as f32; let start = self.rng.f() * 6.28; let floor = middle.or_else(|| self.floor_below(pos)); let mut full = false;
        let bodies = floor.map_or(0, |c| self.fallen_near(c).count()); let mut taken = floor.map_or(vec![], |c| self.taken(c, None)); let mut from = 0.0f32; let mut free = floor.map_or([0.0; 32], |c| self.clear_ways(c));
        for (k, s) in items.iter().enumerate() {
            let (a, more) = (self.rng.range(-0.5, 0.5), self.rng.range(0.0, 0.25)); let r = footprint(s.item);
            let least = if yaw.is_some() { 1.0 + more } else if k == 0 { 0.45 } else { 0.6 + more }; let (toward, fan) = yaw.map_or((start + k as f32 * 2.4 + a, std::f32::consts::PI), |y| (y + a, 1.1));
            let mut to = floor.and_then(|c| self.spot(c, toward, fan, from.max(least), r, &taken, &mut free, false));
            // no room farther out: a gap farther in, then close to an edge or on the fallen himself, before anything goes over it
            if let (Some(c), None, false) = (floor, to, full) { to = [(0, false), (0, true), (bodies, true)].into_iter().find_map(|(skip, edges)| self.spot(c, toward, fan, least, r, &taken[skip..], &mut self.clear_ways(c), edges)); full = to.is_none(); }
            // farther in it is full by now; and where one found nothing, the next will not either
            if let (Some(c), Some(t)) = (floor, to) { from = from.max(vec2(t.x - c.x, t.z - c.z).length() - 0.6) } else if full { free = [0.0; 32] }
            let Some(to) = to else { // nowhere to lie: over the edge of something, or a full room
                let a = yaw.map_or(start + k as f32 / n * 6.283, |y| y + (k as f32 + 0.5) / n * 2.2 - 1.1); self.add_pickup(*s, pos, math::yaw_dir(a) * 2.0 + Vec3::Y * 3.0, false); continue };
            taken.push((to, r)); let t = (((pos.y - to.y).max(0.0) / 9.0).sqrt() + 0.05).max(0.3) + k as f32 * (0.36 / n).min(0.06);
            let mut first = to.lerp(pos, 0.18); first.y = to.y; let id = self.add_pickup(*s, pos, throw(pos, first, t), false); self.aims.push(Aim { id, to: Some(to), bounce: true, hops: 0 });
        }
    }
    pub(crate) fn floor_below(&self, p: Vec3) -> Option<Vec3> { self.phys.raycast(p + Vec3::Y * 0.1, -Vec3::Y, 300.0, loose).map(|h| h.pos) }
    /// Where items lie or are about to lie around `c`, and the room each needs.
    fn taken(&self, c: Vec3, skip: Option<u32>) -> Vec<(Vec3, f32)> {
        self.fallen_near(c).chain(self.pickups.iter().filter(|p| Some(p.id) != skip && p.pos.distance_squared(c) < 60.0)
            .filter_map(|p| { let at = if p.resting { p.pos } else { self.aims.iter().find(|a| a.id == p.id)?.to? }; Some((at, footprint(p.stack.item))) })).collect()
    }
    /// The free place nearest to `c`, from `from` metres on, up to `fan` to either side of `yaw`, that can be reached without passing through anything.
    /// `edges`: right at the edge of a floor will do. `free` from `clear_ways(c)`: a direction ends at the first place where there is no floor or no way.
    fn spot(&self, c: Vec3, yaw: f32, fan: f32, from: f32, r: f32, taken: &[(Vec3, f32)], free: &mut [f32; 32], edges: bool) -> Option<Vec3> {
        let up = Vec3::Y * 0.4; let wet = self.under_water(c);
        for j in 0..22 { let d = from + j as f32 * 0.28; if d > REACH { break } let n = ((2.0 * fan * d / 0.36) as i32).clamp(4, 64);
            for k in 0..n {
                let side = (k + 1) / 2 * if k % 2 == 0 { 1 } else { -1 }; let turn = yaw + fan * 2.0 * side as f32 / n as f32; let way = &mut free[(turn / std::f32::consts::TAU * 32.0).round().rem_euclid(32.0) as usize % 32]; if *way < d + 0.18 { continue }
                let p = c + math::yaw_dir(turn) * d;
                if taken.iter().any(|t| (t.0.y - p.y).abs() < 1.0 + d && vec2(t.0.x - p.x, t.0.z - p.z).length_squared() < (r + t.1) * (r + t.1)) { continue }
                let Some(h) = self.phys.raycast(p + Vec3::Y * 1.3, -Vec3::Y, 2.0 + 0.7 * d, loose).filter(|h| h.nrm.y > 0.6 && (h.pos.y - c.y).abs() < 0.3 + 0.7 * d) else { *way = d; continue };
                let v = h.pos - c; let l = v.length(); if self.phys.raycast(c + up, v / l, l + 0.18, loose).is_none() && (wet || !self.under_water(h.pos)) && (edges || !self.at_edge(h.pos, turn)) { return Some(h.pos) } *way = d;
            }
        }
        None
    }
    /// How far from `c` things can go in 32 directions, following the ground when `c` is on it.
    fn clear_ways(&self, c: Vec3) -> [f32; 32] {
        let on_ground = (self.phys.ground(c.x, c.z) - c.y).abs() < 0.3; let o = c + Vec3::Y * 0.4;
        std::array::from_fn(|k| { let mut p = c + math::yaw_dir(k as f32 / 32.0 * std::f32::consts::TAU) * REACH; if on_ground { p.y = self.phys.ground(p.x, p.z).clamp(c.y - 5.0, c.y + 5.0) } let v = p - c; let l = v.length(); self.phys.raycast(o, v / l, l, loose).map_or(REACH + 1.0, |h| h.t / l * REACH) })
    }
    /// The slope an item lies on, None while it moves. A ray each time (about a microsecond): keep the answer while `pos` stays the same.
    pub fn rest_normal(&self, p: &Pickup) -> Option<Vec3> { if !p.resting { return None } Some(self.phys.raycast(p.pos + Vec3::Y * 0.3, -Vec3::Y, 0.6, loose).map_or(Vec3::Y, |h| h.nrm)) }
    pub(crate) fn step_pickups(&mut self) {
        let mut down = [usize::MAX; 32]; let mut nd = 0;
        for k in 0..self.pickups.len() {
            if self.pickups[k].resting { continue }
            let p = &mut self.pickups[k]; p.vel.y = (p.vel.y - 18.0 * DT).max(-30.0);
            let mv = p.vel * DT; let len = mv.length(); if len < 1e-6 { continue }
            let d = mv / len;
            // the last hop ends where it was meant to: at a flat angle the ray below meets the ground a step or two late, past an edge or farther down a slope
            let there = self.aims.iter().find(|a| a.id == p.id && !a.bounce).and_then(|a| a.to).filter(|to| p.vel.y < 0.0 && p.pos.y + mv.y < to.y + 0.03 && p.pos.distance(*to) < 0.3);
            // never sink under the terrain
            let g = self.phys.ground(p.pos.x, p.pos.z); if p.pos.y < g { p.pos.y = g + 0.02 }
            let hit = there.and_then(|to| self.phys.raycast(to + Vec3::Y * 0.12, -Vec3::Y, 0.24, loose)).or_else(|| self.phys.raycast(p.pos + Vec3::Y * 0.12, d, len + 0.12, loose));
            let Some(h) = hit else { p.pos += mv; continue };
            let aim = self.aims.iter_mut().find(|a| a.id == p.id); let vn = p.vel.dot(h.nrm); let floor = h.nrm.y > 0.6;
            match aim {
                Some(Aim { to: Some(to), bounce, .. }) if floor && h.pos.distance(*to) < 1.6 => {
                    if std::mem::take(bounce) { p.pos = h.pos + Vec3::Y * 0.02; p.vel = throw(p.pos, *to, 0.2); }
                    else { p.pos = if h.pos.distance(*to) < 0.3 { *to } else { h.pos }; p.vel = Vec3::ZERO; p.resting = true; }
                }
                a => { // something was in the way, or nobody chose a place
                    if let Some(a) = a { a.to = None }
                    p.pos += d * (h.t - 0.12).max(0.0); let n = h.nrm * vn; p.vel = (p.vel - n) * 0.55 - n * 0.3;
                    if floor && p.vel.length() < 1.1 { p.resting = true; p.vel = Vec3::ZERO; p.pos.y = h.pos.y; }
                }
            }
            let p = self.pickups[k]; if p.resting && nd < down.len() { down[nd] = k; nd += 1; }
            if floor { let surface = self.surface_at(h.owner, h.pos); self.events.push(GameEvent::ItemLanded { id: p.id, item: p.stack.item, pos: h.pos, nrm: h.nrm, speed: -vn, surface }) }
        }
        for &k in &down[..nd] { self.settle(k) }
        if !self.aims.is_empty() { let v = &self.pickups; self.aims.retain(|a| v.iter().any(|p| p.id == a.id && !p.resting)); }
    }
    /// An item that came to rest on another one hops to the nearest free place, three times at most.
    fn settle(&mut self, k: usize) {
        let me = self.pickups[k]; let r = footprint(me.stack.item); let taken = self.taken(me.pos, Some(me.id)); let bodies = self.fallen_near(me.pos).count();
        if taken[bodies..].iter().all(|t| t.0.distance(me.pos) >= r + t.1 - 0.01) { return }
        let hops = self.aims.iter().find(|a| a.id == me.id).map_or(0, |a| a.hops); if hops >= 3 { return }
        let hop = |skip: usize, edges: bool| self.spot(me.pos, me.id as f32 * 2.4, std::f32::consts::PI, 0.3, r, &taken[skip..], &mut self.clear_ways(me.pos), edges);
        let Some(to) = hop(0, false).or_else(|| hop(bodies, true)) else { return };
        let p = &mut self.pickups[k]; p.pos.y += 0.02; p.vel = throw(p.pos, to, 0.3); p.resting = false;
        self.aims.retain(|a| a.id != me.id); self.aims.push(Aim { id: me.id, to: Some(to), bounce: false, hops: hops + 1 });
    }

    // ---------------- slots ----------------
    pub(crate) fn equip(&mut self, i: usize, slot: u8, k: f32) {
        let a = &mut self.actors[i];
        if slot > 0 && slot != a.selected { a.last_slot = slot }
        a.selected = slot; a.bloom = 0.0; a.reload_want = false; a.fire_lock = false;
        let item = a.held().unwrap_or(Pickaxe); let t = a.gun().map_or(0.2, |g| g.equip) * k;
        a.begin(ActionKind::Swap, t);
        let pos = a.center(); self.events.push(GameEvent::Swap { actor: i as u32, item, pos });
    }
    /// The slot the buttons ask for this tick, if any: 0 or one that holds something.
    pub(crate) fn wanted_slot(&self, i: usize) -> Option<u8> {
        let a = &self.actors[i]; let inp = a.input;
        let mut want = inp.select_slot.filter(|s| *s == 0 || (*s <= 5 && a.slots[*s as usize - 1].is_some()));
        if want.is_none() && inp.slot_delta != 0 {
            let has = |s: i32| s == 0 || a.slots[s as usize - 1].is_some(); let mut s = a.selected as i32;
            for _ in 0..(inp.slot_delta as i32).abs().min(6) { for _ in 0..6 { s = (s + inp.slot_delta.signum() as i32).rem_euclid(6); if has(s) { break } } }
            want = Some(s as u8);
        }
        want
    }
    pub(crate) fn select(&mut self, i: usize) {
        let inp = self.actors[i].input;
        if let Some(s) = self.wanted_slot(i) {
            if self.actors[i].edit.is_some() { self.edit_over(i) } // the key of the gun that was in hand before the edit just ends the edit
            let a = &mut self.actors[i]; let busy = a.build_piece.is_some();
            a.build_piece = None; a.placement = None;
            if s != self.actors[i].selected { self.equip(i, s, 1.0) } else if busy { self.equip(i, s, 0.5) }
        }
        if inp.drop_pressed && self.actors[i].build_piece.is_none() { let s = self.actors[i].selected; self.drop_slot(i as u32, s); }
    }
    /// Inventory screen: exchange two slots (1..=5).
    pub fn swap_slots(&mut self, id: ActorId, x: u8, y: u8) {
        let Some(a) = self.actors.get_mut(id as usize).filter(|a| a.alive) else { return };
        if x == y || !(1..=5).contains(&x) || !(1..=5).contains(&y) { return }
        a.slots.swap(x as usize - 1, y as usize - 1); a.slot_cd.swap(x as usize, y as usize);
        if a.selected == x || a.selected == y { let s = if a.selected == x { y } else { x }; if a.slots[s as usize - 1].is_some() { a.selected = s; a.last_slot = s } }
    }
    /// Throw the whole stack of a slot (1..=5) in front of the actor.
    pub fn drop_slot(&mut self, id: ActorId, slot: u8) {
        let i = id as usize; let Some(a) = self.actors.get_mut(i).filter(|a| a.alive) else { return };
        if !(1..=5).contains(&slot) { return }
        let Some(s) = a.slots[slot as usize - 1].take() else { return };
        let pos = a.center() + math::yaw_dir(a.mv.yaw) * 0.35; let vel = math::yaw_dir(a.mv.yaw) * 3.2 + Vec3::Y * 2.2;
        self.add_pickup(s, pos, vel, false); self.events.push(GameEvent::Dropped { pos });
        if self.actors[i].selected == slot { self.after_empty(i); }
    }
    /// The held slot became empty: bring up the nearest other item, else the pickaxe.
    fn after_empty(&mut self, i: usize) {
        let a = &self.actors[i]; let s = a.selected as i32;
        let next = (1..5).map(|k| (s - 1 + k).rem_euclid(5) + 1).find(|k| a.slots[*k as usize - 1].is_some_and(|s| s.item.is_gun())).unwrap_or(0);
        self.equip(i, next as u8, 1.0);
    }
    pub(crate) fn take_one(&mut self, i: usize) {
        let a = &mut self.actors[i]; let Some(s) = (a.selected as usize).checked_sub(1) else { return };
        if let Some(st) = &mut a.slots[s] { st.count = st.count.saturating_sub(1); if st.count == 0 { a.slots[s] = None; self.after_empty(i); } }
    }
    /// Put a stack into an inventory. Returns what did not fit (including an item that was swapped out).
    pub fn give(&mut self, id: ActorId, mut st: Stack) -> Option<Stack> {
        let i = id as usize; let a = self.actors.get_mut(i)?;
        if let Some((ammo, k)) = bulk_index(st.item) {
            let v = if ammo { &mut a.ammo[k] } else { &mut a.res[k] }; let n = st.count.min(if ammo { AMMO_CAP[k] } else { BULK_CAP }.saturating_sub(*v)); *v += n; st.count -= n;
            return (st.count > 0).then_some(st)
        }
        let max = stack_max(st.item); let n0 = st.count;
        if max > 1 { top_up(&mut a.slots, &mut st); if st.count == 0 { return None } }
        if let Some(k) = a.slots.iter().position(|s| s.is_none()) { a.slots[k] = Some(st); return None }
        if st.count < n0 { return Some(st) } // topped up a stack: the rest is no reason to throw something out
        let k = if a.selected > 0 { a.selected } else { a.last_slot.clamp(1, 5) };
        let old = a.slots[k as usize - 1].replace(st); a.slot_cd[k as usize] = 0.0;
        if a.selected == k { self.equip(i, k, 1.0); }
        old
    }

    // Keep a gun within reach even at start sites without any rolled floor loot.
    pub(crate) fn practice_guns(&mut self) {
        if self.ghost() { return }
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            if a.bot || !a.alive { continue }
            let pos = self.beside(a.mv.pos, a.mv.yaw, 0.8);
            let item = [AssaultRifle, BurstRifle, Smg, PumpShotgun][i % 4];
            self.add_pickup(Stack::new(item, Rarity::Common, 1), pos, Vec3::ZERO, true);
        }
    }

    // ---------------- interaction ----------------
    pub(crate) fn interact(&mut self, i: usize) {
        let a = &self.actors[i]; let inp = a.input;
        if !matches!(a.mv.mode, MoveMode::Ground) || self.phase == Phase::Over || (self.waiting() && a.bot) { let a = &mut self.actors[i]; a.interact = None; a.offer = None; a.stop_use(); return }
        if let Some(h) = a.helps { let o = self.help_offer(h.mate as usize); let a = &mut self.actors[i]; a.interact = Some(Interact::Other(o.target)); a.offer = Some(o); return }
        let slot = (self.tick + i as u64) % 4 == 0;
        if !self.waiting() && (slot || !self.actors[i].bot) && self.actors[i].down.is_none() { self.auto_pickup(i); }
        // bots without a finger on the key refresh their prompt less often
        if !self.actors[i].bot || slot || inp.use_pressed || inp.use_held {
            let (t, o) = self.find_target(i).map_or((None, None), |(t, o)| (Some(t), o)); let a = &mut self.actors[i];
            if t != a.interact { a.interact = t; a.stop_use(); } a.offer = o;
        } else if let Some(Interact::Other(t)) = self.actors[i].interact {
            // the thing may have moved, changed its words or gone since the last search
            let o = self.offers.iter().find(|o| o.0 == i as u32 && o.1.target == t).map(|o| o.1); let a = &mut self.actors[i];
            a.offer = o; if o.is_none() { a.interact = None; a.stop_use(); }
        }
        if inp.use_pressed || !inp.use_held { self.actors[i].use_lock = false }
        let a = &mut self.actors[i];
        let hold = match a.interact { Some(Interact::Pickup(id)) => { if inp.use_pressed { self.take_pickup(i, id) } return } Some(Interact::Chest(c)) => if self.chests.get(c as usize).is_some_and(|c| c.bonded) { BONDED_HOLD } else { CHEST_HOLD }, Some(Interact::Supply(_)) => SUPPLY_HOLD,
            Some(Interact::Other(target)) if target.owner == UseOwner::Sim => { if inp.use_held && !a.use_lock { self.start_helping(i, target.id) } return }
            Some(Interact::Other(target)) => {
                let o = a.offer.filter(|o| o.enabled);
                if o.is_none() { a.stop_use(); if inp.use_pressed { self.events.push(GameEvent::BuildDenied { actor: i as u32 }) } return }
                let hold = o.map_or(0.0, |o| o.hold);
                if hold > 0.0 && hold.is_finite() { hold } else { if inp.use_pressed { a.stop_use(); a.use_lock = true; self.used.push(UseDone { actor: i as u32, target }) } return }
            }
            None => { a.stop_use(); return } };
        if !inp.use_held && !inp.use_pressed || a.use_lock { a.stop_use(); return }
        if a.interact_t == 0.0 && a.action.kind == ActionKind::None { a.begin(ActionKind::Open, hold); a.use_open = true; }
        a.interact_t = (a.interact_t + DT / hold).min(1.0);
        if a.interact_t >= 1.0 - 1e-4 {
            if let Some(Interact::Other(target)) = a.interact { a.stop_use(); a.use_lock = true; self.used.push(UseDone { actor: i as u32, target }); return }
            let t = a.interact.take(); a.interact_t = 0.0; let mut v = vec![];
            match t {
                Some(Interact::Chest(c)) => {
                    let Some(ch) = self.chests.get_mut(c as usize) else { return }; if ch.opened { return }
                    ch.opened = true; let ch = *ch; self.events.push(GameEvent::ChestOpened { pos: ch.pos });
                    if ch.ammo { for _ in 0..2 { v.push(roll_ammo(&mut self.rng)) } } else { chest_loot(&mut self.rng, if ch.bonded { BONDED } else { 1 }, &mut v); if self.fishing && self.rng.chance(ROD_SHARE) { v.push(Stack::new(ItemKind::TideRod, Rarity::Common, 1)) } }
                    let what = if ch.ammo { Container::AmmoCase } else if ch.bonded { Container::Bonded } else { Container::Locker }; self.events.push(GameEvent::Opened { actor: i as u32, what, best: best_rarity(&v), pos: ch.pos });
                    self.burst(&v, ch.pos + Vec3::Y * 0.55, Some(ch.yaw), None);
                }
                Some(Interact::Supply(s)) => {
                    let Some(su) = self.supplies.get_mut(s as usize) else { return }; if su.opened { return }
                    su.opened = true; let p = su.pos; self.events.push(GameEvent::ChestOpened { pos: p });
                    for c in std::mem::take(&mut self.supply_cols[s as usize]) { self.phys.remove(c) }
                    chest_loot(&mut self.rng, 2, &mut v); self.events.push(GameEvent::Opened { actor: i as u32, what: Container::SupplyCrate, best: best_rarity(&v), pos: p }); self.burst(&v, p + Vec3::Y * 0.7, None, None);
                }
                _ => {}
            }
        }
    }
    fn auto_pickup(&mut self, i: usize) {
        let p = self.actors[i].mv.pos;
        let mut k = 0;
        while k < self.pickups.len() {
            let q = self.pickups[k];
            if (q.pos - p).length_squared() < AUTO_R * AUTO_R && (q.resting || q.vel.y < 0.0) {
                let left = if q.stack.item.is_ammo_or_res() {
                    self.give(i as u32, q.stack)
                } else {
                    let mut rest = q.stack;
                    if stack_max(rest.item) <= 1 || !self.actors[i].slots.iter().flatten().any(|s| s.item == rest.item && s.rarity == rest.rarity && s.count < stack_max(rest.item))
                        || !self.phys.line_clear(self.actors[i].center(), q.pos + Vec3::Y * 0.15, |o| matches!(o, Owner::Prop(_))) {
                        k += 1;
                        continue;
                    }
                    top_up(&mut self.actors[i].slots, &mut rest);
                    (rest.count > 0).then_some(rest)
                };
                if left.map_or(true, |l| l.count < q.stack.count) { self.events.push(GameEvent::Pickup { actor: i as u32, item: q.stack.item, rarity: q.stack.rarity, pos: q.pos }) }
                match left { None => { self.pickups.swap_remove(k); continue } Some(l) => self.pickups[k].stack = l }
            }
            k += 1;
        }
    }
    /// (target, the offer behind it if a feature crate made it). Lowest score first; whatever has no line of sight is skipped, so an item behind a wall never hides the door in front of it.
    fn find_target(&self, i: usize) -> Option<(Interact, Option<UseOffer>)> {
        let a = &self.actors[i]; let down = a.down.is_some(); let eye = a.mv.eye(); let view = UseView::new(a.center(), eye, a.mv.yaw, a.mv.pitch, pal_move::shoulder_of(&a.mv, 0.0).0);
        let mut last = (f32::NEG_INFINITY, 0u32);
        for _ in 0..TRIES {
            let mut best: Option<((f32, u32), Interact, Vec3, Option<UseOffer>)> = None; let mut n = 0;
            // ties go to the one listed first, so the order is the same every time
            let mut try_ = |p: Vec3, reach: f32, it: Interact, bias: f32, o: Option<UseOffer>| {
                n += 1; let help = o.is_some_and(|o| o.target.owner == UseOwner::Sim);
                let Some(s) = (if help { down::help_score(&view, p, reach, bias) } else { view.score(p, reach, bias) }) else { return }; let key = (s, n);
                if key > last && best.as_ref().is_none_or(|b| key < b.0) { best = Some((key, it, p, o)) }
            };
            if !down { for p in &self.pickups { if !p.stack.item.is_ammo_or_res() && (!self.waiting() || p.stack.item.is_gun()) { try_(p.pos, USE_REACH, Interact::Pickup(p.id), 0.0, None) } }
            if !self.waiting() { for ch in self.chests.iter().filter(|c| !c.opened) { try_(ch.pos + Vec3::Y * 0.35, USE_REACH, Interact::Chest(ch.id), -0.2, None) }
            for s in self.supplies.iter().filter(|s| s.landed && !s.opened) { try_(s.pos + Vec3::Y * 0.7, USE_REACH + 0.6, Interact::Supply(s.id), -0.3, None) } } }
            for (_, o) in self.offers.iter().filter(|o| !self.waiting() && o.0 == i as u32 && (!down || down::within_reach(&o.1))) { try_(o.pos, o.reach, Interact::Other(o.target), o.bias, Some(*o)) }
            let (key, it, p, o) = best?;
            // low clutter in front of an item must not hide it: any of three sight lines will do
            if [0.25, 0.7, 0.05].into_iter().any(|h| self.phys.line_clear(eye, p + Vec3::Y * h, |o| matches!(o, Owner::Prop(_)))) { return Some((it, o)) }
            last = key;
        }
        None
    }
    fn take_pickup(&mut self, i: usize, id: u32) {
        let a = &self.actors[i]; if a.action.kind == ActionKind::Swap && a.action.t < 0.25 && a.slots.iter().all(|s| s.is_some()) { return } // hands are still busy with the last swap
        let Some(k) = self.pickups.iter().position(|p| p.id == id) else { return };
        let p = self.pickups.swap_remove(k); let pos = p.pos;
        let taking = self.actors[i].slots.iter().position(Option::is_none);
        let left = self.give(i as u32, p.stack);
        if self.waiting() {
            if let Some(g) = gun(p.stack.item, p.stack.rarity) {
                self.actors[i].ammo[g.ammo] = self.actors[i].ammo[g.ammo].max(3*g.mag);
                if let Some(k) = taking { self.equip(i, k as u8 + 1, 1.0); }
            }
        }
        self.events.push(GameEvent::Pickup { actor: i as u32, item: p.stack.item, rarity: p.stack.rarity, pos });
        match left {
            Some(l) if stack_max(l.item) > 1 && l.item == p.stack.item => { self.pickups.push(Pickup { stack: l, ..p }); }
            Some(l) => { let v = math::yaw_dir(self.actors[i].mv.yaw) * 2.0 + Vec3::Y * 2.5; let from = self.actors[i].center(); self.add_pickup(l, from, v, false); self.events.push(GameEvent::Dropped { pos: from }); }
            None => {}
        }
        self.actors[i].interact = None;
    }
    /// Everything an eliminated player carried, from the height of the hands and with the speed of the body; what was in hand goes first.
    pub(crate) fn drop_everything(&mut self, i: usize, vel: Vec3) {
        let a = &mut self.actors[i]; let held = (a.selected as usize).checked_sub(1).and_then(|s| a.slots.get_mut(s)?.take());
        let mut v: Vec<Stack> = a.slots.iter_mut().filter_map(|s| s.take()).collect(); v.sort_by(best_first);
        if let Some(h) = held { v.insert(v.partition_point(|s| s.rarity as u8 > h.rarity as u8), h) }
        for (k, n) in std::mem::take(&mut a.ammo).into_iter().enumerate() { if n > 0 { v.push(Stack::new(ammo_item(k), Rarity::Common, n)) } }
        for (k, n) in std::mem::take(&mut a.res).into_iter().enumerate() { if n > 0 { v.push(Stack::new([Wood, Brick, Metal][k], Rarity::Common, n)) } }
        let pos = a.mv.pos + Vec3::Y * math::lerp(1.15, 0.8, a.crouch_t); a.selected = 0;
        if v.is_empty() { return }
        // the best thing beside the body, the rest where the heap comes to lie
        let middle = self.loot_middle(i, pos, vel); let near = self.beside_body(i, middle);
        self.burst(&v[..1], pos, None, near); self.burst(&v[1..], pos, None, middle);
        self.events.push(GameEvent::Dropped { pos });
    }
}

/// The best thing first, so that it lands beside the body: by rarity, then by worth. What he held goes before others of its rarity.
fn best_first(a: &Stack, b: &Stack) -> std::cmp::Ordering {
    let worth = |s: &Stack| s.item.def().worth(s.rarity, s.count);
    (b.rarity as u8).cmp(&(a.rarity as u8)).then(worth(b).total_cmp(&worth(a)))
}

/// Loot lies on the world and on builds, not on lockers or vehicles.
pub(crate) fn loose(o: Owner) -> bool { matches!(o, Owner::Prop(_)) }
/// Where a falling item is going, whether it still bounces once, and how often it had to move on.
#[derive(Clone)]
pub(crate) struct Aim { id: u32, to: Option<Vec3>, bounce: bool, hops: u8 }
/// How far from its middle a heap of loot can spread, metres.
const REACH: f32 = 6.8;
/// Speed that takes an item from `a` to `b` in `t` seconds.
fn throw(a: Vec3, b: Vec3, t: f32) -> Vec3 { let v = (b - a) / t; vec3(v.x, v.y + 9.0 * (t + DT), v.z) }
/// Radius an item needs on the ground at the size it is drawn, metres.
fn footprint(k: ItemKind) -> f32 { match k { Sniper | Launcher | BattleRifle | Minigun | HeavyShotgun | CombatShotgun | PumpShotgun | LaunchPad | HeavySniper | DrumLauncher => 0.42, k if k.is_gun() => 0.38, _ => 0.31 } }
fn best_rarity(v: &[Stack]) -> Rarity { v.iter().map(|s| s.rarity).max_by_key(|r| *r as u8).unwrap_or(Rarity::Common) }

#[cfg(test)]
mod tests {
    #[test] fn containers_never_hold_fishing_things() {
        let mut r = math::Rng::new(9); let mut v = vec![]; for k in 0..30_000 { chest_loot(&mut r, k % 3, &mut v) } assert!(v.len() > 50_000 && v.iter().all(|s| s.item != ItemKind::TideRod && !s.item.is_fish()));
    }
    use super::*;
    #[test] fn loot_tables() {
        let mut rng = math::Rng::new(4); let mut n = [[0u32; 5]; 3];
        for t in 0..3 { for _ in 0..4000 { let g = roll_gun(&mut rng, t); n[t][g.rarity as usize] += 1; assert!(g.item.is_gun() && g.mag == gun(g.item, g.rarity).unwrap().mag); if matches!(g.item, Sniper | Launcher) { assert!(g.rarity >= Rarity::Rare) } } }
        assert!(n[0][0] > n[0][4] * 8 && n[1][4] > n[0][4] && n[2][0] == 0 && n[2][4] > 1000);
        let mut v = vec![]; chest_loot(&mut rng, 1, &mut v); assert_eq!(v.len(), 4); assert!(v[0].item.is_gun() && bulk_index(v[1].item).unwrap().0);
    }
    /// Lockers: two or three magazines beside the gun. Supply crates: at least three, at least three piles, and all of it fits into one bag.
    #[test] fn a_found_gun_brings_its_ammunition() {
        let mut r = math::Rng::new(21); let mut v = vec![];
        for n in 0..6000 { let tier = 1 + n % 2; v.clear(); chest_loot(&mut r, tier, &mut v);
            for w in v.windows(2).filter(|w| w[0].item.is_gun()) { let g = gun(w[0].item, w[0].rarity).unwrap(); assert_eq!((w[0].mag, w[1].item), (g.mag, ammo_item(g.ammo)));
                let (n, pile) = (w[1].count, ammo_pack(g.ammo).count); if tier == 1 { assert!(n == 2 * g.mag || n == 3 * g.mag, "{:?} {n}", g.name) } else { assert!(n >= 3 * g.mag && n >= 3 * pile, "{:?} {n}", g.name) } }
            for k in 0..5 { let all: u32 = v.iter().filter(|s| s.item == ammo_item(k)).map(|s| s.count).sum(); assert!(all <= BULK_CAP, "{all} {:?}", ammo_item(k)) }
        }
    }
    #[test] fn containers_hold_finished_items_only() { let mut r = math::Rng::new(8); let mut v = vec![]; for k in 0..30_000 { chest_loot(&mut r, k % 3, &mut v); v.push(roll_ammo(&mut r)); v.push(roll_heal(&mut r, k % 3)) } for s in &v { assert!(s.item.def().ready, "{:?}", s.item) } }
    /// Same dice, same loot as the table of seven guns that was here before: sniper and launcher lifted to Rare.
    #[test] fn loot_is_unchanged_while_no_new_gun_is_ready() {
        if ITEMS.iter().any(|d| d.ready && d.class == ItemClass::Gun && d.kind as u8 > 7) { return } use ItemKind::*;
        let old = [AssaultRifle, PumpShotgun, TacShotgun, Smg, Pistol, Sniper, Launcher]; let share = [[27.0, 18.0, 13.0, 17.0, 14.0, 7.0, 3.0], [27.0, 18.0, 13.0, 17.0, 14.0, 7.0, 3.0], [30.0, 18.0, 8.0, 12.0, 0.0, 18.0, 14.0]];
        let rar = RARITY; let (mut a, mut b) = (math::Rng::new(77), math::Rng::new(77));
        for n in 0..30_000 { let t = n % 3; let r = Rarity::ALL[a.weighted(&rar[t])]; let k = old[a.weighted(&share[t])]; let r = if matches!(k, Sniper | Launcher) { r.max(Rarity::Rare) } else { r }; let g = roll_gun(&mut b, t); assert_eq!((g.item, g.rarity), (k, r), "roll {n}") }
    }
    /// The unfinished stay out, and rarity is always inside the row's range.
    #[test] fn only_finished_things_in_the_range_of_their_row() {
        let mut r = math::Rng::new(5); for n in 0..60_000 { let s = roll_gun(&mut r, n % 3); let d = s.item.def(); assert!(d.ready && d.odds[n % 3] > 0.0 && d.rarity.0 <= s.rarity && s.rarity <= d.rarity.1) }
    }
    /// Better than a locker, below a supply crate: gold and purple by the table, never grey, always one gun, its ammunition, a big shield and material.
    #[test] fn bonded_lockers_lie_between_locker_and_crate() {
        let mut r = math::Rng::new(12); let mut n = [[0u32; 5]; 4]; let mut v = vec![]; for _ in 0..60_000 { for t in [1, 2, BONDED] { v.clear(); chest_loot(&mut r, t, &mut v); let g = v.iter().find(|s| s.item.is_gun()).unwrap(); n[t][g.rarity as usize] += 1; if t == BONDED { assert!(v.iter().filter(|s| s.item.is_gun()).count() == 1 && v.iter().any(|s| s.item == ShieldBig) && v.iter().all(|s| s.item.def().ready)) } } }
        println!("locker {:?} crate {:?} bonded {:?}", n[1], n[2], n[BONDED]); let top = |t: usize| n[t][3] + n[t][4]; assert!(n[BONDED][0] == 0 && top(1) * 2 < top(BONDED) && top(BONDED) * 3 < top(2) * 2);
    }
    /// Three in a match wherever the places allow it, 450 m apart, the same for the same seed, and not always the same three.
    #[test] fn a_match_picks_three_bonded_lockers() {
        let loot: Vec<LootSpot> = (0..12).map(|i| LootSpot { pos: vec3((i % 4) as f32 * 460.0, 0.0, (i / 4) as f32 * 460.0), yaw: 0.0, kind: if i == 5 { LootKind::Chest } else { LootKind::Bonded } }).collect(); let mut used = [0u32; 12];
        for seed in 0..2000 { let b = bonded(&loot, seed); assert_eq!(b, bonded(&loot, seed)); for (k, i) in b.iter().enumerate() { let i = i.expect("three"); assert!(i != 5); used[i] += 1; for j in b[..k].iter().flatten() { assert!(loot[*j].pos.distance(loot[i].pos) >= BOND_GAP) } } } assert!(used.iter().enumerate().all(|(i, u)| i == 5 || *u > 300), "{used:?}");
        assert_eq!(bonded(&[], 1), [None; BONDS]);
    }
    #[test] fn a_bonded_locker_brings_more_rounds_than_a_locker_and_fewer_than_a_crate() {
        for d in ITEMS.iter().filter(|d| d.class == ItemClass::Gun) { let g = Stack::new(d.kind, d.rarity.0, 1); if g.mag == 0 { continue } let n = [1, BONDED, 2].map(|t| gun_ammo(&g, t).count); assert!(n[0] < n[1] && n[1] < n[2], "{}: {n:?}", d.name) }
    }
}
