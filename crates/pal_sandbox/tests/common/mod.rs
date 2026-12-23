#![allow(dead_code)]
use pal_core::{mesh::bbox, phys::HeightField, *};
use pal_sandbox::*;
use pal_sim::*;
use std::sync::Arc;

pub const Y: f32 = 5.0;
pub fn reg() -> MeshRegistry {
    let mut r = MeshRegistry::new();
    r.add("tree", bbox(vec3(0.8, 6.0, 0.8), 0.0, 1).at(Vec3::Y * 3.0), vec![Shape::Cyl { c: Vec3::ZERO, r: 0.4, h: 6.0 }]);
    r.add("block", bbox(vec3(6.0, 4.0, 1.0), 0.0, 1).at(Vec3::Y * 2.0), vec![Shape::boxy(vec3(0.0, 2.0, 0.0), vec3(6.0, 4.0, 1.0))]);
    r
}
/// Flat grass, 2 km, y = 5. `forest` scatters trees, blocks and loot over it.
pub fn world(reg: &MeshRegistry, forest: bool) -> WorldData {
    let mut objects = vec![]; let mut loot = vec![]; let mut rng = math::Rng::new(9);
    let obj = |m: &str, p: Vec3, harvest| WorldObject { mesh: reg.id(m), pos: p, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest, surface: Surface::Wood, solid: true };
    if forest {
        for _ in 0..3000 { let p = rng.in_disc() * 700.0; objects.push(obj(if rng.chance(0.8) { "tree" } else { "block" }, vec3(p.x, Y, p.y), Some(Harvest { res: Resource::Wood, hp: 200.0, yield_: 30 }))) }
        for i in 0..700 { let p = rng.in_disc() * 600.0; loot.push(LootSpot { pos: vec3(p.x, Y, p.y), yaw: rng.f() * 6.0, kind: [LootKind::Floor, LootKind::Floor, LootKind::Chest, LootKind::AmmoBox][i % 4] }) }
    }
    WorldData { terrain: Terrain { hf: HeightField::flat(65, 32.0, Y), splat_a: vec![], splat_b: vec![], tint: vec![] }, objects, loot,
        pois: (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect(), water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, Y, 0.0) }
}
/// Actors on an empty plain at the given spots, all facing -Z, with nothing in their pockets.
pub fn arena(spots: &[Vec3]) -> Sim {
    let r = reg(); let w = Arc::new(world(&r, false));
    let mut s = Sim::new(w, &r, &SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true });
    for (a, p) in s.actors.iter_mut().zip(spots) { a.mv = pal_move::MoveState::spawn(*p + Vec3::Y * Y, 0.0, MoveMode::Ground); a.mv.grounded = true; }
    s.storm.active = false; s.events.clear(); s
}
pub fn arm(s: &mut Sim, i: usize, k: ItemKind) { arm_r(s, i, k, Rarity::Common) }
pub fn arm_r(s: &mut Sim, i: usize, k: ItemKind, r: Rarity) { let a = &mut s.actors[i]; a.slots[0] = Some(Stack::new(k, r, stack_max(k).min(3))); a.selected = 1; a.ammo = [200; 5]; }
/// Neutral input for everyone, keeping current view angles.
pub fn idle(s: &Sim) -> Vec<InputFrame> { s.actors.iter().map(|a| InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }).collect() }
pub fn run(s: &mut Sim, ticks: usize, mut f: impl FnMut(&Sim, usize, &mut [InputFrame])) -> Vec<GameEvent> {
    let mut ev = vec![];
    for t in 0..ticks { let mut i = idle(s); f(s, t, &mut i); s.step(&i); ev.append(&mut s.events); }
    ev
}
pub fn look_at(s: &Sim, i: usize, p: Vec3, inp: &mut InputFrame) { let a = &s.actors[i]; let (y, q) = aim_angles(&a.mv, a.ads, p); inp.yaw = y - a.recoil.y; inp.pitch = q - a.recoil.x; }
/// Aim at another actor's chest.
pub fn aim_at(s: &Sim, i: usize, t: usize, inp: &mut InputFrame) { look_at(s, i, s.actors[t].center() + Vec3::Y * 0.2, inp) }
pub fn count(ev: &[GameEvent], f: impl Fn(&GameEvent) -> bool) -> usize { ev.iter().filter(|e| f(e)).count() }
pub fn dealt(ev: &[GameEvent], t: u32) -> f32 { ev.iter().map(|e| match e { GameEvent::Damage { target, amount, .. } if *target == t => *amount, _ => 0.0 }).sum() }
/// One game tick the way the app runs it.
pub fn tick(sb: &mut Sandbox, s: &mut Sim, i: &mut [InputFrame]) { sb.before(s, i); s.step(i); sb.after(s) }
/// `run` with the sandbox around the sim.
pub fn play(sb: &mut Sandbox, s: &mut Sim, ticks: usize, mut f: impl FnMut(&Sim, &mut Sandbox, usize, &mut [InputFrame])) -> Vec<GameEvent> {
    let mut ev = vec![];
    for t in 0..ticks { let mut i = idle(s); f(s, sb, t, &mut i); tick(sb, s, &mut i); ev.append(&mut s.events); }
    ev
}
pub fn sites(food: &[(Food, Vec3)]) -> Sites { Sites { food: food.iter().map(|(f, p)| FoodSpot { food: *f, pos: *p + Vec3::Y * Y, yaw: 0.0, scale: 1.0 }).collect(), ..Default::default() } }
