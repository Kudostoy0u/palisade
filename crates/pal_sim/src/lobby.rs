//! The wait for the Courier. Everything can be harvested, broken and built with exactly as in the match, but nobody is hurt, no locker
//! opens and practice guns stay behind. At departure the island is as it was: whatever the wait changes is noted here at the first touch and
//! put back, down to the order in which the colliders were made, so that a match after a wild wait is the same as after a quiet one.
//!
//! Feature crates that take an object apart themselves call `Sim::take_colliders` and `Sim::take_down`, and tidy up their own state when
//! they see that `phase` is no longer `Phase::Lobby`.
use crate::{inventory::Aim, *};
use pal_core::phys::Lifted;
use std::collections::BTreeMap;

/// One object the wait has changed.
struct Kept {
    alive: bool,
    hp: f32,
    /// its colliders, once somebody took them out of the world
    lifted: Option<Vec<Lifted>>,
}

/// What has to be put back at departure. Empty outside the wait.
pub(crate) struct Wait {
    begun: bool,
    rng: math::Rng,
    /// loot from this number on fell out of something broken during the wait
    first_id: u32,
    aims: Vec<Aim>,
    objects: BTreeMap<u32, Kept>,
    chests: BTreeMap<u32, (Chest, Vec<Lifted>)>,
    // Taking a gun swap-removes it. Restore order as well as contents.
    pickups: Vec<Pickup>,
    kits: Vec<([Option<Stack>; 5], [u32; 5])>,
    /// what hung on walls that came down: index into `Sim::hung`, and the list
    hung: Vec<(usize, Vec<(u32, Vec3)>)>,
    /// the empty one for the match
    build: BuildWorld,
}

impl Wait {
    pub(crate) fn new(reg: &MeshRegistry) -> Wait {
        Wait {
            begun: false,
            rng: math::Rng::new(0),
            first_id: 0,
            aims: vec![],
            objects: BTreeMap::new(),
            chests: BTreeMap::new(),
            pickups: vec![], kits: vec![],
            hung: vec![],
            build: BuildWorld::new(reg),
        }
    }
}

impl Sim {
    pub(crate) fn waiting(&self) -> bool {
        self.phase == Phase::Lobby
    }

    /// First tick of the wait: feature crates have set up their things by now.
    pub(crate) fn begin_wait(&mut self) {
        if self.wait.begun || !self.waiting() {
            return;
        }
        self.wait.begun = true;
        self.wait.rng = self.rng.clone();
        self.wait.first_id = self.next_id;
        self.wait.aims = self.aims.clone();
        self.wait.pickups.clone_from(&self.pickups);
        self.wait.kits = self.actors.iter().map(|a| (a.slots, a.ammo)).collect();
        self.practice_guns();
    }

    /// Before anything about this object changes.
    pub(crate) fn note_object(&mut self, object: u32) {
        if !self.waiting() {
            return;
        }
        if let Some(o) = self.objects.get(object as usize) {
            self.wait.objects.entry(object).or_insert(Kept { alive: o.alive, hp: o.hp, lifted: None });
        }
    }

    /// Take an object's colliders out of the world: a door swings open, a wall breaks. During the wait they come back at departure,
    /// whatever has been given to the object since. True when it had any.
    pub fn take_colliders(&mut self, object: u32) -> bool {
        self.note_object(object);
        let Some(o) = self.objects.get_mut(object as usize) else {
            return false;
        };
        let mut cols = std::mem::take(&mut o.colliders);
        let had = !cols.is_empty();
        match self.wait.objects.get_mut(&object).filter(|_| self.phase == Phase::Lobby) {
            Some(k) if k.lifted.is_none() => {
                k.lifted = Some(cols.drain(..).filter_map(|c| self.phys.lift(c)).collect());
            }
            _ => cols.drain(..).for_each(|c| self.phys.remove(c)),
        }
        // the empty list keeps its memory for the next colliders
        if let Some(o) = self.objects.get_mut(object as usize) {
            o.colliders = cols;
        }
        had
    }

    /// Break an object that nobody hit (a leaf whose wall is gone): out of the world, and builds that stood on it start to fall.
    /// `GameEvent::ObjectDestroyed` is left to the caller, who knows where its middle is. False when it was gone already.
    pub fn take_down(&mut self, object: u32) -> bool {
        if !self.objects.get(object as usize).is_some_and(|o| o.alive) {
            return false;
        }
        self.take_colliders(object);
        if let Some(o) = self.objects.get_mut(object as usize) {
            o.alive = false;
            o.hp = 0.0;
        }
        for a in &mut self.actors {
            if a.weak_point.is_some_and(|w| w.0 == object) { a.weak_point = None }
        }
        self.build.object_removed(object, &self.phys);
        self.houses.removed(object, self.tick);
        true
    }

    /// The things that hung on a broken wall, for the last time.
    pub(crate) fn take_hangings(&mut self, wall: u32) -> Vec<(u32, Vec3)> {
        let Ok(k) = self.hung.binary_search_by_key(&wall, |h| h.0) else {
            return vec![];
        };
        let list = std::mem::take(&mut self.hung[k].1);
        if self.waiting() {
            self.wait.hung.push((k, list.clone()));
        }
        list
    }

    /// A locker is about to fall: its colliders move with it from now on.
    pub(crate) fn take_chest_colliders(&mut self, chest: usize) {
        let cols = std::mem::take(&mut self.chest_cols[chest]);
        let id = chest as u32;
        if self.waiting() && !self.wait.chests.contains_key(&id) {
            let lifted = cols.into_iter().filter_map(|c| self.phys.lift(c)).collect();
            self.wait.chests.insert(id, (self.chests[chest], lifted));
        } else {
            cols.into_iter().for_each(|c| self.phys.remove(c));
        }
    }

    /// The Courier leaves: the island as it was when the wait began, and empty hands for everybody.
    pub(crate) fn end_wait(&mut self) {
        self.clear_builds();
        self.houses.checks.clear();
        self.restore_objects();
        self.restore_loot();
        for (k, list) in std::mem::take(&mut self.wait.hung) {
            self.hung[k].1 = list;
        }
        if self.wait.begun {
            self.rng = self.wait.rng.clone();
        }
        // what broke in the very last moment was never broken
        self.events.retain(|e| !matches!(e, GameEvent::ObjectDestroyed { .. } | GameEvent::PieceDestroyed { .. }));
        self.projectiles.clear();
        for (i, a) in self.actors.iter_mut().enumerate() {
            if let Some(&(slots, ammo)) = self.wait.kits.get(i) {
                a.slots = slots;
                a.ammo = ammo;
            }
            empty_hands(a);
        }
        self.wait.kits.clear();
    }

    fn clear_builds(&mut self) {
        let mut ids: Vec<u32> = self.build.pieces.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let cols = self.build.pieces.get_mut(&id).map(|p| std::mem::take(&mut p.colliders));
            cols.into_iter().flatten().for_each(|c| self.phys.remove(c));
        }
        let keep = self.build.keep_walls; self.build = std::mem::take(&mut self.wait.build); self.build.keep_walls = keep;
    }

    fn restore_objects(&mut self) {
        for i in std::mem::take(&mut self.shaking) {
            self.objects[i as usize].shake = 0.0;
        }
        for (i, kept) in std::mem::take(&mut self.wait.objects) {
            self.restore_object(i, kept);
        }
    }

    fn restore_object(&mut self, i: u32, kept: Kept) {
        let o = &mut self.objects[i as usize];
        if kept.alive && !o.alive {
            self.restored.push(i);
        }
        o.alive = kept.alive;
        o.hp = kept.hp;
        if let Some(lifted) = kept.lifted {
            o.colliders.drain(..).for_each(|c| self.phys.remove(c));
            o.colliders.extend(lifted.into_iter().map(|l| self.phys.put_back(l)));
        }
    }

    /// Client: the server says that an object broken during the wait stands again. True when it was gone here.
    pub fn return_object(&mut self, object: u32) -> bool {
        if self.objects.get(object as usize).is_none_or(|o| o.alive) {
            return false;
        }
        let Some(kept) = self.wait.objects.remove(&object) else {
            return false;
        };
        self.restore_object(object, kept);
        true
    }

    fn restore_loot(&mut self) {
        self.falling.clear();
        for (i, (chest, lifted)) in std::mem::take(&mut self.wait.chests) {
            let i = i as usize;
            std::mem::take(&mut self.chest_cols[i]).into_iter().for_each(|c| self.phys.remove(c));
            self.chest_cols[i] = lifted.into_iter().map(|l| self.phys.put_back(l)).collect();
            self.chests[i] = chest;
        }
        if self.wait.begun {
            self.pickups = std::mem::take(&mut self.wait.pickups);
            let first = self.wait.first_id;
            self.next_id = first;
            self.aims = std::mem::take(&mut self.wait.aims);
        }
    }
}

/// Materials, build mode, marks and counters of the wait are gone. Everything not named here starts afresh, so a new field needs no line.
fn empty_hands(a: &mut Actor) {
    let mut new = Actor::fresh(a.id, std::mem::take(&mut a.name), a.bot, a.outfit, a.buffer); // nobody can be hurt while waiting: the buffer is still full
    new.wear = a.wear;
    new.mv = a.mv.clone();
    new.input = a.input;
    new.prev = a.prev;
    new.health = a.health;
    new.shield = a.shield;
    new.slots = a.slots;
    new.ammo = a.ammo;
    new.ext_speed = a.ext_speed;
    new.ext_storm = a.ext_storm;
    // the picture notices a new action by its number
    new.action.seq = a.action.seq;
    *a = new;
}
