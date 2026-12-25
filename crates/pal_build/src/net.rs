//! Online play: a client's copy of the builds. The server decides what stands; these calls put it there without asking the rules again.
//! Nothing here is used offline.
use crate::*;

impl BuildWorld {
    /// Put a piece where the server says it stands, whatever is in the slot now. No support check. Returns its id in this copy.
    pub fn insert(&mut self, key: SlotKey, rot: u8, res: Resource, mask: u16, hp: f32, built: f32, owner: ActorId, phys: &mut PhysWorld) -> u32 {
        if let Some(id) = self.slots.get(&key).copied() { self.take(id, phys); }
        // the wall above reaches down into this slot only here: on the server it does not, or this piece would not stand
        if let Some(id) = self.legs.get(&key).copied() { if let Some(mut w) = self.take(id, phys) { w.legs = 0.0; self.put_back(w, phys); } }
        let legs = self.legs_for(&key, phys);
        self.next += 1; let id = self.next; let (max_hp, ..) = build_stats(res); let mask = if Self::edit_legal(key.kind, mask) { mask } else { 0 };
        self.put_back(Piece { id, key, rot: norm_rot(&key, rot), res, mask, legs, sink: 0.0, hp: hp.clamp(0.0, max_hp), max_hp, owner, built: built.clamp(0.0, 1.0), hit_flash: 0.0, kept: true, leaving: 0.0, colliders: vec![] }, phys);
        // a wall may have taken its level from this one, and have come here before it
        if key.kind == PieceKind::Wall { for k in ground::beside(&key) { let Some(n) = self.at(&k).filter(|n| n.legs <= 0.0).map(|n| n.id) else { continue }; let legs = self.legs_for(&k, phys); if legs > 0.0 { if let Some(mut w) = self.take(n, phys) { w.legs = legs; self.put_back(w, phys); } } } }
        id
    }
    /// Remove a piece without a collapse: whatever else falls is told by the server too.
    pub fn take(&mut self, id: u32, phys: &mut PhysWorld) -> Option<Piece> {
        let mut p = self.pieces.get(&id)?.clone(); p.colliders.clear(); self.unlink(id, phys)?; self.active.retain(|a| *a != id); self.graph.remove(id); self.falling.clear(); Some(p)
    }
    /// Put a piece that was taken back exactly as it was, with its id. False if the slot is occupied.
    pub fn put_back(&mut self, mut p: Piece, phys: &mut PhysWorld) -> bool {
        if self.slots.contains_key(&p.key) || self.legs.contains_key(&p.key) || self.pieces.contains_key(&p.id) || p.id > self.next { return false }
        let id = p.id; let mut anchor = support::anchor(&p.key, p.rot, phys, None); anchor.terrain |= p.legs > 0.0 || self.hangs_low(&p.key, phys);
        p.colliders = solid(id, &p.key, p.rot, p.mask, p.legs, phys); for k in ground::leg_slots(&p.key, p.legs) { self.legs.insert(k, id); }
        self.graph.add(id, &p.key, p.rot, anchor); if p.key.kind == PieceKind::Ramp && p.mask != 0 { self.graph.ramp_exits(id, &p.key, p.rot, p.mask); }
        if p.built < 1.0 || p.hit_flash > 0.0 { self.active.push(id) } self.slots.insert(p.key, id); self.pieces.insert(id, p); true
    }
    /// Shape, strength and how far it is built, as the server has them: strength alone would leave it wrong for good, because it grows with the building.
    /// False for a piece that is not here or a shape that does not exist.
    pub fn set_state(&mut self, id: u32, mask: u16, hp: f32, built: f32, phys: &mut PhysWorld) -> bool {
        let Some(p) = self.pieces.get(&id) else { return false }; if !Self::edit_legal(p.key.kind, mask) { return false }
        if p.mask != mask { let Some(mut p) = self.take(id, phys) else { return false }; p.mask = mask; if !self.put_back(p, phys) { return false } }
        if let Some(p) = self.pieces.get_mut(&id) { if hp < p.hp - 0.6 { p.hit_flash = 1.0; match self.recent.iter_mut().find(|r| r.0 == id) { Some(r) => r.1 = 0.0, None => self.recent.push((id, 0.0)) } } p.hp = hp.clamp(0.0, p.max_hp); p.built = built.clamp(0.0, 1.0); if (p.built < 1.0 || p.hit_flash > 0.0) && !self.active.contains(&id) { self.active.push(id) } }
        true
    }
    /// `tick` for a copy: pieces go on being built and stop flashing, but nothing falls by itself.
    pub fn tick_copy(&mut self, dt: f32, phys: &mut PhysWorld) { self.falling.clear(); self.tick(dt, phys); }
}
#[cfg(test)]
mod t { use super::*;
    const DT: f32 = 1.0 / 60.0;
    /// A copy that took over a piece while it was going up must end as strong as the original, damaged on the way or not.
    #[test] fn copy_of_a_growing_piece_ends_equal() {
        let mut reg = MeshRegistry::new(); register(&mut reg); let ph = || PhysWorld::new(pal_core::phys::HeightField::flat(65, 2.0, 0.0));
        for res in [Resource::Wood, Resource::Brick, Resource::Metal] { for hit in [0.0, 40.0] { for off in [0u32, 7, 30] {
            let (mut a, mut b, mut pa, mut pb) = (BuildWorld::new(&reg), BuildWorld::new(&reg), ph(), ph()); let key = SlotKey::flat(PieceKind::Floor, IVec3::ZERO); let (max, start, _) = build_stats(res);
            let i = a.insert(key, 0, res, 0, max * start, 0.0, 0, &mut pa); let j = b.insert(key, 0, res, 0, max * start, 0.0, 0, &mut pb);
            // the copy is ahead by `off` ticks when the word comes
            for _ in 0..off { b.tick_copy(DT, &mut pb); } for _ in 0..40 { a.tick(DT, &mut pa); b.tick_copy(DT, &mut pb); }
            if hit > 0.0 { a.damage(i, hit, &mut pa); } let p = a.pieces[&i].clone(); assert!(b.set_state(j, p.mask, p.hp, p.built, &mut pb));
            for _ in 0..60 * 20 { a.tick(DT, &mut pa); b.tick_copy(DT, &mut pb); } let (x, y) = (&a.pieces[&i], &b.pieces[&j]);
            assert_eq!((x.built, y.built), (1.0, 1.0)); assert!((x.hp - y.hp).abs() < 0.01, "{res:?} hit {hit} off {off}: {} against {}", x.hp, y.hp); assert!(b.active.is_empty());
        } } }
    }
    /// The part of a wall below its foot is not sent: a copy works it out from the ground and the walls it has, in whatever order they come.
    #[test] fn copies_close_walls_down_to_the_ground() {
        let slope = || { let mut h = pal_core::phys::HeightField::flat(65, 2.0, 0.0); for z in 0..65 { for x in 0..65 { h.h[z * 65 + x] = 3.0 + (x as f32 * 0.31).sin() * 1.6 + z as f32 * 0.12 } } PhysWorld::new(h) };
        let mut r = math::Rng::new(48); let (mut walls, mut with, mut wrong, mut late) = (0, 0, 0, 0);
        for _ in 0..200 {
            let (mut a, mut pa) = (BuildWorld { keep_walls: true, ..Default::default() }, slope()); let mut made = vec![]; let mut at = vec3(r.range(-30.0, 30.0), 0.0, r.range(-30.0, 30.0));
            for _ in 0..8 { at += vec3(r.range(-3.0, 3.0), 0.0, r.range(-3.0, 3.0)); at.y = pa.ground(at.x, at.z); let kind = if r.range(0.0, 1.0) < 0.75 { PieceKind::Wall } else { PieceKind::Ramp };
                let t = a.target(at + Vec3::Y * 1.62, r.range(-3.1, 3.1), 0.0, at, kind, 0, &pa); if t.valid { made.extend(a.place(&t, Resource::Wood, 0, &mut pa)) } }
            if let Some(id) = made.iter().copied().find(|i| a.pieces[i].legs > 0.0) { assert!(a.apply_edit(id, 0b010_010, &mut pa)) }
            for shuffled in [false, true] { let mut order = made.clone(); if shuffled { for i in (1..order.len()).rev() { order.swap(i, (r.range(0.0, 1.0) * (i + 1) as f32) as usize % (i + 1)) } }
                let (mut b, mut pb) = (BuildWorld { keep_walls: true, ..Default::default() }, slope()); for i in &order { let p = &a.pieces[i]; b.insert(p.key, p.rot, p.res, p.mask, p.hp, p.built, p.owner, &mut pb); }
                for p in a.pieces.values() { let q = b.at(&p.key).unwrap(); let bad = (p.legs - q.legs).abs() > 1e-3 || p.colliders.len() != q.colliders.len(); if shuffled { late += bad as u32 } else { wrong += bad as u32; walls += (p.key.kind == PieceKind::Wall) as u32; with += (p.legs > 0.0) as u32 } }
                // taken and put back it is the same, and nothing is left when all is gone
                let ids: Vec<u32> = { let mut v: Vec<u32> = b.pieces.keys().copied().collect(); v.sort_unstable(); v };
                for i in &ids { let n = b.legs.len(); let p = b.take(*i, &mut pb).unwrap(); let k = p.key; assert!(b.put_back(p, &mut pb) && b.legs.len() == n && b.slots[&k] == *i) } for i in ids { b.take(i, &mut pb); } assert!(b.legs.is_empty() && b.slots.is_empty());
            }
        }
        println!("{walls} walls, {with} closed below; different in a copy: {wrong}, for one who joins late: {late}"); assert!(with > 200 && wrong == 0 && late * 50 <= with, "{with} {wrong} {late}");
    }
}
