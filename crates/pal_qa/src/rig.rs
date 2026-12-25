//! What tests play with: small worlds made to measure, [`Rig`] (a match one drives by hand) and helpers that walk, aim and build.
use crate::*;
use pal_core::phys::*;
use pal_sim::*;
use std::sync::{Arc, OnceLock};

// ---------------------------------------------------------------- worlds
pub fn world_from(hf: HeightField, objects: Vec<WorldObject>, loot: Vec<LootSpot>) -> WorldData {
    let n = hf.n * hf.n;
    WorldData { terrain: Terrain { hf, splat_a: vec![[255, 0, 0, 0]; n], splat_b: vec![[0; 4]; n], tint: vec![[128, 128, 128, 255]; n] }, objects, loot,
        pois: vec![Poi { name: "QA Field".into(), pos: Vec2::ZERO, radius: 80.0, named: true }], water: vec![], map: Image::new(8, 8), lobby: vec3(0.0, GROUND, 0.0) }
}
pub fn flat_world() -> WorldData { world_from(HeightField::flat(513, 4.0, GROUND), vec![], vec![]) }
/// Registry with build pieces and gear only: enough for every synthetic test.
pub fn small_registry() -> &'static MeshRegistry { static R: OnceLock<MeshRegistry> = OnceLock::new(); R.get_or_init(|| { let mut r = MeshRegistry::new(); pal_gear::register(&mut r); pal_build::register(&mut r); r }) }
// ---------------------------------------------------------------- pilot
pub struct Rig { pub sim: Sim, pub inp: Vec<InputFrame>, /// (tick, event) for the whole run
    pub log: Vec<(u64, GameEvent)> }
impl Rig {
    pub fn with(world: WorldData, others: u32, seed: u64) -> Rig { Rig::on(Arc::new(world), small_registry(), others, seed) }
    pub fn on(world: Arc<WorldData>, reg: &MeshRegistry, others: u32, seed: u64) -> Rig { let sim = Sim::new(world, reg, &SimConfig { seed, bots: others, ground_start: true }); let n = sim.actors.len(); let mut r = Rig { sim, inp: vec![InputFrame::default(); n], log: vec![] };
        // spread everyone out of each other's way, unarmed and full of materials; tests then place who they need
        for i in 0..n { r.put(i, vec3(-600.0 + i as f32 * 12.0, GROUND, 600.0), 0.0) } r }
    pub fn flat(others: u32) -> Rig { Rig::with(flat_world(), others, 7) }
    pub fn put(&mut self, i: usize, pos: Vec3, yaw: f32) { let a = &mut self.sim.actors[i]; a.mv = standing(pos, yaw); self.inp[i].yaw = yaw; self.inp[i].pitch = 0.0; }
    pub fn a(&self) -> &Actor { &self.sim.actors[0] }
    pub fn give(&mut self, i: usize, slot: usize, item: ItemKind, rarity: Rarity, count: u32) { let mag = gun(item, rarity).map_or(item.def().charges, |g| g.mag); self.sim.actors[i].slots[slot] = Some(Stack { item, rarity, count, mag }); }
    pub fn stock(&mut self, i: usize, ammo: u32, res: u32) { let a = &mut self.sim.actors[i]; a.ammo = [ammo; 5]; a.res = [res; 3]; }
    /// One tick with the current inputs; edges are released afterwards.
    pub fn tick(&mut self) { self.sim.step(&self.inp); let t = self.sim.tick; self.log.extend(self.sim.events.drain(..).map(|e| (t, e))); for i in &mut self.inp { release_edges(i) } }
    pub fn run(&mut self, n: usize) { for _ in 0..n { self.tick() } }
    pub fn run_with(&mut self, n: usize, mut f: impl FnMut(&mut Rig, usize)) { for k in 0..n { f(self, k); self.tick() } }
    pub fn press(&mut self, f: impl FnOnce(&mut InputFrame)) { f(&mut self.inp[0]); self.tick() }
    pub fn idle(&mut self) { let (y, p) = (self.inp[0].yaw, self.inp[0].pitch); self.inp[0] = InputFrame { yaw: y, pitch: p, ..Default::default() }; }
    /// Select a slot and wait for the equip to finish.
    pub fn equip(&mut self, slot: u8) { self.press(|i| i.select_slot = Some(slot)); self.run(90); }
    /// Turn actor `i` so that its crosshair ray (third-person offset included) hits `target`.
    pub fn aim_at(&mut self, i: usize, target: Vec3) { let ads = self.sim.actors[i].ads; let mut m = self.sim.actors[i].mv.clone();
        for _ in 0..12 { let (o, _, _) = pal_move::aim(&m, ads, &self.sim.phys, 1000.0); let (y, p) = math::dir_to_yaw_pitch((target - o).normalize()); m.yaw = y; m.pitch = p; } self.inp[i].yaw = m.yaw; self.inp[i].pitch = m.pitch; }
    pub fn count(&self, f: impl Fn(&GameEvent) -> bool) -> usize { self.log.iter().filter(|e| f(&e.1)).count() }
    pub fn first(&self, f: impl Fn(&GameEvent) -> bool) -> Option<u64> { self.log.iter().find(|e| f(&e.1)).map(|e| e.0) }
}

// ---------------------------------------------------------------- invariants
/// Everything that must hold on every tick of any match. Returns the first violation.
pub fn violation(s: &Sim) -> Option<String> {
    for a in &s.actors { let p = a.mv.pos; let id = a.id;
        if !p.is_finite() || !a.mv.vel.is_finite() || !a.health.is_finite() || !a.shield.is_finite() || !a.mv.yaw.is_finite() || !a.mv.pitch.is_finite() { return Some(format!("actor {id}: non-finite state pos {p} vel {} hp {}", a.mv.vel, a.health)) }
        if !a.alive { continue }
        if a.health <= 0.0 && a.down.is_none() { return Some(format!("actor {id}: alive with health {}", a.health)) }
        if a.health > 100.01 || !(0.0..=100.01).contains(&a.shield) { return Some(format!("actor {id}: health {} shield {} out of range", a.health, a.shield)) }
        let edge = WORLD_HALF + if a.mv.mode == MoveMode::Ground { 1.0 } else { 40.0 }; // the Courier ejects its last passengers a little past the edge; they must be back inside once on foot
        if a.mv.mode != MoveMode::Transport && (p.x.abs() > edge || p.z.abs() > edge) { return Some(format!("actor {id}: outside the world at {p}")) }
        if p.y < s.phys.ground(p.x, p.z) - 1.0 { return Some(format!("actor {id}: {:.2} m under the terrain at {p}", s.phys.ground(p.x, p.z) - p.y)) }
        if a.mv.vel.length() > 80.0 { return Some(format!("actor {id}: speed {:.0} m/s", a.mv.vel.length())) }
        if a.selected > 5 { return Some(format!("actor {id}: selected {}", a.selected)) }
        for (k, st) in a.slots.iter().enumerate() { if let Some(st) = st { if st.count == 0 { return Some(format!("actor {id}: empty stack of {:?} in slot {k}", st.item)) }
            if let Some(g) = gun(st.item, st.rarity) { if st.mag > g.mag { return Some(format!("actor {id}: {:?} magazine {} > {}", st.item, st.mag, g.mag)) } if st.count != 1 { return Some(format!("actor {id}: {} guns in one slot", st.count)) } }
            if st.item.is_ammo_or_res() || st.item == ItemKind::Pickaxe { return Some(format!("actor {id}: {:?} in a weapon slot", st.item)) } } }
        if a.ammo.iter().any(|v| *v > 100_000) || a.res.iter().any(|v| *v > 100_000) { return Some(format!("actor {id}: counter underflow ammo {:?} res {:?}", a.ammo, a.res)) } }
    let mut ids: Vec<u32> = s.pickups.iter().map(|p| p.id).collect(); ids.sort_unstable(); let n = ids.len(); ids.dedup(); if ids.len() != n { return Some("duplicate pickup ids".into()) }
    if let Some(p) = s.pickups.iter().find(|p| !p.pos.is_finite() || p.pos.y < s.phys.ground(p.pos.x, p.pos.z) - 1.0 || p.stack.count == 0) { return Some(format!("bad pickup {p:?}")) }
    for (k, id) in &s.build.slots { if s.build.pieces.get(id).map(|p| p.key) != Some(*k) { return Some(format!("build slot {k:?} points at a missing piece {id}")) } }
    if s.build.slots.len() != s.build.pieces.len() { return Some(format!("{} build slots for {} pieces", s.build.slots.len(), s.build.pieces.len())) }
    if let Some(p) = s.build.pieces.values().find(|p| !(p.hp > 0.0 && p.hp <= p.max_hp + 0.01)) { return Some(format!("piece {} hp {}/{}", p.id, p.hp, p.max_hp)) }
    None
}
/// FNV over everything gameplay-relevant, for determinism checks.
pub fn hash(s: &Sim) -> u64 { let mut h = 0xcbf29ce484222325u64; let mut u = |v: u64| { h ^= v; h = h.wrapping_mul(0x100000001b3) }; let f = |v: f32| v.to_bits() as u64;
    u(s.tick); for a in &s.actors { for v in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.mv.vel.x, a.mv.vel.y, a.mv.vel.z, a.health, a.shield, a.bloom, a.action.t] { u(f(v)) } for v in a.ammo { u(v as u64) } for v in a.res { u(v as u64) } u(a.alive as u64); u(a.selected as u64); u(a.kills as u64);
        for st in a.slots.iter() { u(st.map_or(99, |s| s.item as u64 | (s.rarity as u64) << 8 | (s.count as u64) << 16 | (s.mag as u64) << 40)) } }
    let mut p: Vec<_> = s.build.pieces.values().collect(); p.sort_by_key(|p| p.id); for p in p { u(p.id as u64); u(p.mask as u64); u(f(p.hp)) } for p in &s.pickups { u(p.id as u64); u(f(p.pos.x)); u(f(p.pos.y)); u(f(p.pos.z)); u(p.stack.count as u64) }
    u(f(s.storm.radius)); u(f(s.storm.center.x)); h }
/// Total of every item in slots, reserves, resources and on the ground, indexed by ItemKind (magazine rounds count as their ammo type).
pub fn census(s: &Sim) -> [i64; ITEM_KINDS] { let mut c = [0i64; ITEM_KINDS]; let am = ItemKind::AmmoLight as usize; let rs = ItemKind::Wood as usize;
    let mut add = |st: &Stack| { c[st.item as usize] += st.count as i64; if let Some(g) = gun(st.item, st.rarity) { c[am + g.ammo] += st.mag as i64 } };
    for a in &s.actors { for st in a.slots.iter().flatten() { add(st) } } for p in &s.pickups { add(&p.stack) }
    for a in &s.actors { for k in 0..5 { c[am + k] += a.ammo[k] as i64 } for k in 0..3 { c[rs + k] += a.res[k] as i64 } } c }
/// Random but plausible-to-hostile inputs. Views jump, buttons mash, sticks exceed unit length now and then.
pub fn fuzz_input(r: &mut math::Rng, i: &mut InputFrame) {
    release_edges(i); if r.chance(0.03) { i.mv = vec2(r.range(-1.5, 1.5), r.range(-1.5, 1.5)) } if r.chance(0.02) { i.mv = vec2(0.0, 1.0) }
    if r.chance(0.02) { i.yaw = r.range(-10.0, 10.0) } else { i.yaw += r.range(-0.06, 0.06) } if r.chance(0.02) { i.pitch = r.range(-1.7, 1.7) }
    if r.chance(0.04) { i.sprint = !i.sprint } if r.chance(0.05) { i.fire = !i.fire; i.fire_pressed = i.fire } if r.chance(0.03) { i.ads = !i.ads } if r.chance(0.03) { i.use_held = !i.use_held; i.use_pressed = i.use_held } if r.chance(0.05) { i.jump = !i.jump; i.jump_pressed = i.jump }
    i.crouch_pressed = r.chance(0.01); i.reload_pressed = r.chance(0.01); i.drop_pressed = r.chance(0.004); if r.chance(0.02) { i.select_slot = Some(r.below(6) as u8) } if r.chance(0.01) { i.slot_delta = if r.chance(0.5) { 1 } else { -1 } }
    i.build_toggle = r.chance(0.006); if r.chance(0.04) { i.build_piece = Some([PieceKind::Wall, PieceKind::Floor, PieceKind::Ramp, PieceKind::Pyramid][r.below(4)]) } i.rotate_pressed = r.chance(0.01); i.cycle_material = r.chance(0.01); i.edit_pressed = r.chance(0.015);
}
