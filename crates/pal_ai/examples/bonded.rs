//! Does a bonded locker decide matches? `cargo run --release -p pal_ai --example bonded -- [matches] [first seed]`
//! For everybody who opens a container the chance to win at that moment is 1 / (players still alive). Wins divided by the sum of these chances is the
//! "lift": 1.0 = as often as anybody else alive then. Openers live longer than others in any case, so the ordinary locker is the measure, not 1.0.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;

const NAMES: [&str; 4] = ["locker", "ammo case", "supply crate", "bonded locker"];
struct Row { opened: Vec<(usize, u32, f32, usize, Rarity)>, winner: Option<u32>, places: Vec<u32>, stood: usize, mins: f32 }

fn play(w: &Arc<WorldData>, reg: &MeshRegistry, seed: u64) -> Row {
    let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); ai.set_crops(CropMap::new(w, reg)); ai.drive_skill(&s, 0, true, 0.5);
    let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut opened = vec![]; let stood = s.chests.iter().filter(|c| c.bonded).count();
    while s.phase != Phase::Over && s.time < 60.0 * 22.0 {
        ai.think(&s, &mut inp); s.step(&inp); let alive = s.alive();
        for e in std::mem::take(&mut s.events) { if let GameEvent::Opened { actor, what, best, .. } = e { opened.push((what as usize, actor, s.time, alive, best)) } }
    }
    Row { opened, winner: s.winner, places: s.actors.iter().map(|a| a.place).collect(), stood, mins: s.time / 60.0 }
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let (n, first) = (a.first().copied().unwrap_or(50), a.get(1).copied().unwrap_or(1));
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg); let w = Arc::new(pal_world::generate(1, &reg));
    for l in w.loot.iter().filter(|l| l.kind == LootKind::Bonded) { println!("place {:8.1} {:6.1} {:8.1}  {}", l.pos.x, l.pos.y, l.pos.z, pal_world::places::bonded::region(vec2(l.pos.x, l.pos.z))) }
    let rows: Vec<Row> = (first..first + n).into_par_iter().map(|s| play(&w, &reg, s)).collect();
    println!("{n} matches, {:.1} minutes on average, bonded lockers standing: {:.2} a match", rows.iter().map(|r| r.mins).sum::<f32>() / n as f32, rows.iter().map(|r| r.stood).sum::<usize>() as f32 / n as f32);
    println!("{:14} {:>7} {:>7} {:>6} {:>8} {:>6} {:>8} {:>7} {:>6}", "", "opened", "openers", "wins", "expected", "lift", "minute", "place", "gold");
    for (k, name) in NAMES.iter().enumerate() {
        let (mut all, mut who, mut wins, mut want, mut at, mut place, mut gold) = (0, 0, 0, 0.0f64, 0.0f64, 0.0f64, 0);
        for r in &rows { let mut seen = vec![]; for o in r.opened.iter().filter(|o| o.0 == k) { all += 1; at += o.2 as f64 / 60.0; gold += (o.4 == Rarity::Legendary) as u32; if seen.contains(&o.1) { continue } seen.push(o.1); who += 1; wins += (r.winner == Some(o.1)) as u32; want += 1.0 / o.3.max(1) as f64; place += r.places.get(o.1 as usize).copied().unwrap_or(0) as f64 } }
        println!("{name:14} {all:7} {who:7} {wins:6} {want:8.2} {:6.2} {:8.1} {:7.1} {gold:6}", wins as f64 / want.max(1e-9), at / all.max(1) as f64, place / who.max(1) as f64);
    }
}
