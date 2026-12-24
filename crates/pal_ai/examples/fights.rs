//! Do bots walk up to people? `cargo run --release -p pal_ai --example fights -- [matches] [first seed] [skill]`
//! One line per elimination by a gun (with `v`): distance at the winner's first shot at the victim, distance at the end, gun in hand at both moments, the best other gun in the bag.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, sync::Arc};
#[derive(Clone, Copy)]
struct F { t: f32, last: f32, d: f32, item: ItemKind, rifle: bool, shot: bool, bag: [Option<ItemKind>; 5], from: Vec3, at: Vec3 }
struct R { d0: f32, d1: f32, i0: ItemKind, i1: ItemKind, rifle: bool, shotgun: bool, walked: f32, came: f32, t: f32, bag: [Option<ItemKind>; 5] }
fn guns(a: &Actor) -> [Option<ItemKind>; 5] { std::array::from_fn(|i| a.slots[i].filter(|s| loot::has_ammo(a, s)).map(|s| s.item)) }
fn long(a: &Actor) -> bool { a.slots.iter().flatten().any(|s| s.item.def().bot.role == BotRole::Mid && s.item.def().bot.range >= 20.0 && loot::has_ammo(a, s)) }
fn play(w: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, skill: f32) -> Vec<R> {
    let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill }, seed); ai.set_crops(CropMap::new(w, reg)); ai.drive_skill(&s, 0, true, skill);
    let n = s.actors.len(); let mut inp = vec![InputFrame::default(); n]; let mut open: BTreeMap<(u32, u32), F> = BTreeMap::new(); let mut out = vec![];
    while s.phase != Phase::Over && s.time < 60.0 * 22.0 {
        ai.think(&s, &mut inp); s.step(&inp);
        for e in std::mem::take(&mut s.events) { match e {
            GameEvent::Shot { actor, item, .. } => if let Some(t) = ai.bot(actor).and_then(|b| b.fight.target) { let (a, v) = (&s.actors[actor as usize], &s.actors[t as usize]); let d = a.mv.pos.distance(v.mv.pos);
                let f = open.entry((actor, t)).or_insert(F { t: s.time, last: s.time, d, item, rifle: long(a), shot: a.slots.iter().flatten().any(|s| s.item.is_shotgun() && loot::has_ammo(a, s)), bag: guns(a), from: a.mv.pos, at: v.mv.pos }); if s.time - f.last > 15.0 { *f = F { t: s.time, last: s.time, d, item, rifle: long(a), shot: a.slots.iter().flatten().any(|s| s.item.is_shotgun() && loot::has_ammo(a, s)), bag: guns(a), from: a.mv.pos, at: v.mv.pos } } f.last = s.time }
            GameEvent::Eliminated { actor, by: Some(b), item: Some(i), pos } if i.is_gun() => { if let Some(f) = open.remove(&(b, actor)) { let a = &s.actors[b as usize]; let d1 = a.mv.pos.distance(pos);
                // how much of the gap each of the two closed, measured along the line of the first shot
                let l = (f.at - f.from).normalize_or(Vec3::X); out.push(R { d0: f.d, d1, i0: f.item, i1: i, rifle: f.rifle, shotgun: f.shot, walked: (a.mv.pos - f.from).dot(l), came: (f.at - pos).dot(l), t: s.time - f.t, bag: f.bag }) } open.retain(|k, _| k.0 != actor && k.1 != actor) }
            _ => {} } }
    } out
}
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let (n, first, skill) = (a.first().copied().unwrap_or(50.0) as u64, a.get(1).copied().unwrap_or(1.0) as u64, a.get(2).copied().unwrap_or(0.5));
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg); let w = Arc::new(pal_world::generate(1, &reg));
    let r: Vec<Vec<R>> = (first..first + n).into_par_iter().map(|s| play(&w, &reg, s, skill)).collect(); let r: Vec<R> = r.into_iter().flatten().collect(); if std::env::args().any(|a| a == "v") { for r in &r { println!("F {:.1} {:.1} {:?} {:?} rifle {} shotgun {} walked {:.1} came {:.1} t {:.1} bag {:?}", r.d0, r.d1, r.i0, r.i1, r.rifle, r.shotgun, r.walked, r.came, r.t, r.bag.iter().flatten().collect::<Vec<_>>()) } }
    let b = |d: f32| if d < 10.0 { 0 } else if d < 15.0 { 1 } else if d < 40.0 { 2 } else { 3 }; let m = n as f32; let names = ["under 10", "10-15", "15-40", "over 40"];
    println!("== {n} matches, skill {skill}, {:.1} eliminations by gun per match. Per match: rows = distance at the first shot, columns = at the elimination", r.len() as f32 / m); println!("== {:>10} {:>9} {:>9} {:>9} {:>9}", "", names[0], names[1], names[2], names[3]);
    for i in 0..4 { let c: Vec<f32> = (0..4).map(|j| r.iter().filter(|r| b(r.d0) == i && b(r.d1) == j).count() as f32 / m).collect(); println!("== {:>10} {:9.1} {:9.1} {:9.1} {:9.1}", names[i], c[0], c[1], c[2], c[3]) }
    let med = |mut v: Vec<f32>| { v.sort_by(f32::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) };
    for (name, f) in [("all begun beyond 15 m", Box::new(|_: &R| true) as Box<dyn Fn(&R) -> bool>), ("  rifle in the bag at the start", Box::new(|r: &R| r.rifle)), ("  rifle and shotgun in the bag", Box::new(|r: &R| r.rifle && r.shotgun)), ("  no rifle", Box::new(|r: &R| !r.rifle)), ("  first shot with a rifle", Box::new(|r: &R| r.i0.def().bot.role == BotRole::Mid && r.i0.def().bot.range >= 20.0)), ("  rifle at the first, shotgun at the last", Box::new(|r: &R| r.i0.def().bot.range >= 20.0 && r.i1.is_shotgun())), ("  first shot with a shotgun", Box::new(|r: &R| r.i0.is_shotgun())), ("  last shot with a shotgun", Box::new(|r: &R| r.i1.is_shotgun()))] {
        let v: Vec<&R> = r.iter().filter(|r| r.d0 >= 15.0 && f(r)).collect(); let near = v.iter().filter(|r| r.d1 < 10.0).count(); let k = v.len().max(1) as f32;
        println!("== {name:42} {:5.1} per match, {:3.0} % end under 10 m; the winner closed in by median {:.1} m, the victim by {:.1} m, {:.1} s", v.len() as f32 / m, near as f32 * 100.0 / k, med(v.iter().map(|r| r.walked).collect()), med(v.iter().map(|r| r.came).collect()), med(v.iter().map(|r| r.t).collect())) }
    let c: Vec<&R> = r.iter().filter(|r| r.d1 < 10.0).collect(); let k = c.len().max(1) as f32; println!("== of the eliminations under 10 m: {:.0} % began under 10 m, {:.0} % at 10-15, {:.0} % beyond 15", c.iter().filter(|r| r.d0 < 10.0).count() as f32 * 100.0 / k, c.iter().filter(|r| r.d0 >= 10.0 && r.d0 < 15.0).count() as f32 * 100.0 / k, c.iter().filter(|r| r.d0 >= 15.0).count() as f32 * 100.0 / k);
}
