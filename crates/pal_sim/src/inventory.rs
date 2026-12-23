//! Loot tables, pickups, chests, slots and interaction.
use crate::*;

/// Hidden things skipped before the use key gives up for this tick.
const TRIES: u32 = 12;
const AUTO_R: f32 = 1.5;
use ItemKind::*;

/// Rarity weights: floor, chest, supply.
const RARITY: [[f32; 5]; 3] = [[40.0, 31.0, 18.0, 8.5, 2.5], [14.0, 32.0, 31.0, 17.0, 6.0], [0.0, 0.0, 15.0, 50.0, 35.0]];
const RAR: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];
const GUNS: [(ItemKind, f32); 7] = [(AssaultRifle, 27.0), (PumpShotgun, 18.0), (TacShotgun, 13.0), (Smg, 17.0), (Pistol, 14.0), (Sniper, 7.0), (Launcher, 3.0)];
const HEALS: [(ItemKind, f32, u32); 5] = [(Bandage, 27.0, 5), (Medkit, 14.0, 1), (ShieldSmall, 28.0, 3), (ShieldBig, 17.0, 1), (Grenade, 14.0, 3)];

pub fn roll_gun(rng: &mut math::Rng, tier: usize) -> Stack {
    let r = RAR[rng.weighted(&RARITY[tier.min(2)])];
    let mut w = GUNS.map(|g| g.1); if tier == 2 { w = [30.0, 18.0, 8.0, 12.0, 0.0, 18.0, 14.0]; }
    let k = GUNS[rng.weighted(&w)].0;
    let r = if matches!(k, Sniper | Launcher) { r.max(Rarity::Rare) } else { r };
    Stack::new(k, r, 1)
}
/// One pickup worth of ammo.
pub fn ammo_pack(i: usize) -> Stack { Stack::new(ammo_item(i), Rarity::Common, [24, 20, 6, 8, 2][i.min(4)]) }
fn roll_heal(rng: &mut math::Rng) -> Stack {
    let (k, _, n) = HEALS[rng.weighted(&HEALS.map(|h| h.1))];
    Stack::new(k, match k { Medkit => Rarity::Uncommon, ShieldSmall => Rarity::Uncommon, ShieldBig => Rarity::Rare, _ => Rarity::Common }, n)
}
fn roll_ammo(rng: &mut math::Rng) -> Stack { ammo_pack(rng.weighted(&[30.0, 32.0, 9.0, 24.0, 5.0])) }
fn roll_res(rng: &mut math::Rng, n: u32) -> Stack { Stack::new([Wood, Brick, Metal][rng.below(3)], Rarity::Common, n) }
fn chest_loot(rng: &mut math::Rng, tier: usize, out: &mut Vec<Stack>) {
    let guns = |rng: &mut math::Rng, out: &mut Vec<Stack>| { let g = roll_gun(rng, tier); let a = gun(g.item, g.rarity).map_or(0, |s| s.ammo); out.push(g); let mut p = ammo_pack(a); if tier == 2 { p.count *= 3 } out.push(p); };
    guns(rng, out);
    if tier == 2 { guns(rng, out); out.push(Stack::new(ShieldBig, Rarity::Rare, 2)); out.push(Stack::new(Medkit, Rarity::Uncommon, 1)); for k in [Wood, Brick, Metal] { out.push(Stack::new(k, Rarity::Common, 80)) } }
    else { out.push(roll_heal(rng)); out.push(roll_res(rng, 30)); }
}

impl Sim {
    pub(crate) fn spawn_loot(&mut self) {
        let w = self.world.clone();
        for l in &w.loot {
            match l.kind {
                LootKind::Floor => {
                    let mut v = vec![]; let rng = &mut self.rng;
                    match rng.weighted(&[50.0, 24.0, 14.0, 12.0]) { 0 => { let g = roll_gun(rng, 0); let a = gun(g.item, g.rarity).map_or(0, |s| s.ammo); v.push(g); v.push(ammo_pack(a)); } 1 => v.push(roll_heal(rng)), 2 => v.push(roll_ammo(rng)), _ => v.push(roll_res(rng, 30)) }
                    for (k, s) in v.into_iter().enumerate() {
                        let off = if k == 0 { Vec3::ZERO } else { math::yaw_dir(self.rng.f() * 6.28) * 0.55 };
                        let mut p = l.pos + off; if off != Vec3::ZERO && !self.phys.line_clear(l.pos + Vec3::Y * 0.4, p + Vec3::Y * 0.4, |_| false) { p = l.pos }
                        self.add_pickup(s, p, Vec3::ZERO, true);
                    }
                }
                k => {
                    let id = self.chests.len() as u32; let ammo = k == LootKind::AmmoBox;
                    self.chests.push(Chest { id, pos: l.pos, yaw: l.yaw, ammo, opened: false });
                    let cols = self.phys.add_all(&self.chest_shapes[ammo as usize], l.pos, Quat::from_rotation_y(l.yaw), 1.0, Owner::Prop(id));
                    self.chest_cols.push(cols);
                }
            }
        }
    }
    fn add_pickup(&mut self, stack: Stack, pos: Vec3, vel: Vec3, resting: bool) -> u32 {
        let id = self.next_id; self.next_id += 1; self.pickups.push(Pickup { id, stack, pos, vel, resting }); id
    }
    /// Drop an item into the world with a little pop.
    pub fn spawn_pickup(&mut self, stack: Stack, pos: Vec3, vel: Vec3) -> u32 { self.add_pickup(stack, pos, vel, false) }
    fn burst(&mut self, items: &[Stack], pos: Vec3, yaw: Option<f32>) {
        let n = items.len().max(1) as f32; let start = self.rng.f() * 6.28;
        for (k, s) in items.iter().enumerate() {
            // chests throw forward in a fan, everything else in a ring
            let a = match yaw { Some(y) => y + (k as f32 + 0.5) / n * 2.2 - 1.1, None => start + k as f32 / n * 6.283 };
            let sp = self.rng.range(1.7, 2.7); let v = math::yaw_dir(a) * sp + Vec3::Y * self.rng.range(3.4, 4.6);
            self.add_pickup(*s, pos, v, false);
        }
    }
    pub(crate) fn step_pickups(&mut self) {
        for p in self.pickups.iter_mut().filter(|p| !p.resting) {
            p.vel.y = (p.vel.y - 18.0 * DT).max(-30.0);
            let mv = p.vel * DT; let len = mv.length(); if len < 1e-6 { continue }
            let d = mv / len;
            // never sink under the terrain
            let g = self.phys.ground(p.pos.x, p.pos.z); if p.pos.y < g { p.pos.y = g + 0.02 }
            match self.phys.raycast(p.pos + Vec3::Y * 0.12, d, len + 0.12, |o| matches!(o, Owner::Prop(_))) {
                Some(h) => {
                    p.pos += d * (h.t - 0.12).max(0.0);
                    let vn = p.vel.dot(h.nrm); let n = h.nrm * vn; p.vel = (p.vel - n) * 0.55 - n * 0.3;
                    if h.nrm.y > 0.6 && p.vel.length() < 1.1 { p.resting = true; p.vel = Vec3::ZERO; p.pos.y = h.pos.y; }
                }
                None => p.pos += mv,
            }
        }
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
            let a = &mut self.actors[i]; let busy = a.build_piece.is_some() || a.edit.is_some();
            a.edit = None; a.build_piece = None; a.placement = None;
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
            let v = if ammo { &mut a.ammo[k] } else { &mut a.res[k] }; let n = st.count.min(BULK_CAP.saturating_sub(*v)); *v += n; st.count -= n;
            return (st.count > 0).then_some(st)
        }
        let max = stack_max(st.item); let n0 = st.count;
        if max > 1 { for s in a.slots.iter_mut().flatten() { if s.item == st.item && s.rarity == st.rarity && s.count < max { let n = st.count.min(max - s.count); s.count += n; st.count -= n; if st.count == 0 { return None } } } }
        if let Some(k) = a.slots.iter().position(|s| s.is_none()) { a.slots[k] = Some(st); return None }
        if st.count < n0 { return Some(st) } // topped up a stack: the rest is no reason to throw something out
        let k = if a.selected > 0 { a.selected } else { a.last_slot.clamp(1, 5) };
        let old = a.slots[k as usize - 1].replace(st); a.slot_cd[k as usize] = 0.0;
        if a.selected == k { self.equip(i, k, 1.0); }
        old
    }

    // ---------------- interaction ----------------
    pub(crate) fn interact(&mut self, i: usize) {
        let a = &self.actors[i]; let inp = a.input;
        if !matches!(a.mv.mode, MoveMode::Ground) || self.phase == Phase::Over { let a = &mut self.actors[i]; a.interact = None; a.offer = None; a.stop_use(); return }
        let slot = (self.tick + i as u64) % 4 == 0;
        if slot { self.auto_pickup(i); }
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
        let hold = match a.interact { Some(Interact::Pickup(id)) => { if inp.use_pressed { self.take_pickup(i, id) } return } Some(Interact::Chest(_)) => CHEST_HOLD, Some(Interact::Supply(_)) => SUPPLY_HOLD,
            Some(Interact::Other(target)) => {
                let o = a.offer.filter(|o| o.enabled);
                if o.is_none() { a.stop_use(); if inp.use_pressed { self.events.push(GameEvent::BuildDenied { actor: i as u32 }) } return }
                let hold = o.map_or(0.0, |o| o.hold);
                if hold > 0.0 && hold.is_finite() { hold } else { if inp.use_pressed { a.stop_use(); a.use_lock = true; self.used.push(UseDone { actor: i as u32, target }) } return }
            }
            None => { a.stop_use(); return } };
        if !inp.use_held && !inp.use_pressed || a.use_lock { a.stop_use(); return }
        if a.interact_t == 0.0 && a.action.kind == ActionKind::None { a.begin(ActionKind::Open, hold); a.use_open = matches!(a.interact, Some(Interact::Other(_))); }
        a.interact_t = (a.interact_t + DT / hold).min(1.0);
        if a.interact_t >= 1.0 - 1e-4 {
            if let Some(Interact::Other(target)) = a.interact { a.stop_use(); a.use_lock = true; self.used.push(UseDone { actor: i as u32, target }); return }
            let t = a.interact.take(); a.interact_t = 0.0; let mut v = vec![];
            match t {
                Some(Interact::Chest(c)) => {
                    let Some(ch) = self.chests.get_mut(c as usize) else { return }; if ch.opened { return }
                    ch.opened = true; let ch = *ch; self.events.push(GameEvent::ChestOpened { pos: ch.pos });
                    if ch.ammo { for _ in 0..2 { v.push(roll_ammo(&mut self.rng)) } } else { chest_loot(&mut self.rng, 1, &mut v) }
                    let what = if ch.ammo { Container::AmmoCase } else { Container::Locker }; self.events.push(GameEvent::Opened { actor: i as u32, what, best: best_rarity(&v), pos: ch.pos });
                    self.burst(&v, ch.pos + Vec3::Y * 0.55, Some(ch.yaw));
                }
                Some(Interact::Supply(s)) => {
                    let Some(su) = self.supplies.get_mut(s as usize) else { return }; if su.opened { return }
                    su.opened = true; let p = su.pos; self.events.push(GameEvent::ChestOpened { pos: p });
                    for c in std::mem::take(&mut self.supply_cols[s as usize]) { self.phys.remove(c) }
                    chest_loot(&mut self.rng, 2, &mut v); self.events.push(GameEvent::Opened { actor: i as u32, what: Container::SupplyCrate, best: best_rarity(&v), pos: p }); self.burst(&v, p + Vec3::Y * 0.7, None);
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
            if q.stack.item.is_ammo_or_res() && (q.pos - p).length_squared() < AUTO_R * AUTO_R && (q.resting || q.vel.y < 0.0) {
                let left = self.give(i as u32, q.stack);
                if left.map_or(true, |l| l.count < q.stack.count) { self.events.push(GameEvent::Pickup { actor: i as u32, item: q.stack.item, rarity: q.stack.rarity, pos: q.pos }) }
                match left { None => { self.pickups.swap_remove(k); continue } Some(l) => self.pickups[k].stack = l }
            }
            k += 1;
        }
    }
    /// (target, the offer behind it if a feature crate made it). Lowest score first; whatever has no line of sight is skipped, so an item behind a wall never hides the door in front of it.
    fn find_target(&self, i: usize) -> Option<(Interact, Option<UseOffer>)> {
        let a = &self.actors[i]; let eye = a.mv.eye(); let view = UseView::new(a.center(), eye, a.mv.yaw, a.mv.pitch, pal_move::shoulder_offset(a.mv.crouch).0);
        let mut last = (f32::NEG_INFINITY, 0u32);
        for _ in 0..TRIES {
            let mut best: Option<((f32, u32), Interact, Vec3, Option<UseOffer>)> = None; let mut n = 0;
            // ties go to the one listed first, so the order is the same every time
            let mut try_ = |p: Vec3, reach: f32, it: Interact, bias: f32, o: Option<UseOffer>| {
                n += 1; let Some(s) = view.score(p, reach, bias) else { return }; let key = (s, n);
                if key > last && best.as_ref().is_none_or(|b| key < b.0) { best = Some((key, it, p, o)) }
            };
            for p in &self.pickups { if !p.stack.item.is_ammo_or_res() { try_(p.pos, USE_REACH, Interact::Pickup(p.id), 0.0, None) } }
            for ch in self.chests.iter().filter(|c| !c.opened) { try_(ch.pos + Vec3::Y * 0.35, USE_REACH, Interact::Chest(ch.id), -0.2, None) }
            for s in self.supplies.iter().filter(|s| s.landed && !s.opened) { try_(s.pos + Vec3::Y * 0.7, USE_REACH + 0.6, Interact::Supply(s.id), -0.3, None) }
            for (_, o) in self.offers.iter().filter(|o| o.0 == i as u32) { try_(o.pos, o.reach, Interact::Other(o.target), o.bias, Some(*o)) }
            let (key, it, p, o) = best?;
            // low clutter in front of an item must not hide it: any of three sight lines will do
            if [0.25, 0.7, 0.05].into_iter().any(|h| self.phys.line_clear(eye, p + Vec3::Y * h, |o| matches!(o, Owner::Prop(_)))) { return Some((it, o)) }
            last = key;
        }
        None
    }
    fn take_pickup(&mut self, i: usize, id: u32) {
        let Some(k) = self.pickups.iter().position(|p| p.id == id) else { return };
        let p = self.pickups.swap_remove(k); let pos = p.pos;
        let left = self.give(i as u32, p.stack);
        self.events.push(GameEvent::Pickup { actor: i as u32, item: p.stack.item, rarity: p.stack.rarity, pos });
        match left {
            Some(l) if stack_max(l.item) > 1 && l.item == p.stack.item => { self.pickups.push(Pickup { stack: l, ..p }); }
            Some(l) => { let v = math::yaw_dir(self.actors[i].mv.yaw) * 2.0 + Vec3::Y * 2.5; let from = self.actors[i].center(); self.add_pickup(l, from, v, false); self.events.push(GameEvent::Dropped { pos: from }); }
            None => {}
        }
        self.actors[i].interact = None;
    }
    pub(crate) fn drop_everything(&mut self, i: usize) {
        let a = &mut self.actors[i]; let mut v: Vec<Stack> = a.slots.iter_mut().filter_map(|s| s.take()).collect();
        for (k, n) in std::mem::take(&mut a.ammo).into_iter().enumerate() { if n > 0 { v.push(Stack::new(ammo_item(k), Rarity::Common, n)) } }
        for (k, n) in std::mem::take(&mut a.res).into_iter().enumerate() { if n > 0 { v.push(Stack::new([Wood, Brick, Metal][k], Rarity::Common, n)) } }
        a.selected = 0; let pos = a.mv.pos + Vec3::Y * 0.9;
        if !v.is_empty() { self.burst(&v, pos, None); self.events.push(GameEvent::Dropped { pos }); }
    }
}

fn best_rarity(v: &[Stack]) -> Rarity { v.iter().map(|s| s.rarity).max_by_key(|r| *r as u8).unwrap_or(Rarity::Common) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn loot_tables() {
        let mut rng = math::Rng::new(4); let mut n = [[0u32; 5]; 3];
        for t in 0..3 { for _ in 0..4000 { let g = roll_gun(&mut rng, t); n[t][g.rarity as usize] += 1; assert!(g.item.is_gun() && g.mag == gun(g.item, g.rarity).unwrap().mag); if matches!(g.item, Sniper | Launcher) { assert!(g.rarity >= Rarity::Rare) } } }
        assert!(n[0][0] > n[0][4] * 8 && n[1][4] > n[0][4] && n[2][0] == 0 && n[2][4] > 1000);
        let mut v = vec![]; chest_loot(&mut rng, 1, &mut v); assert_eq!(v.len(), 4); assert!(v[0].item.is_gun() && bulk_index(v[1].item).unwrap().0);
    }
}
