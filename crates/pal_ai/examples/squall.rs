//! Where the circles lie and how the last ten go out. `cargo run --release -p pal_ai --example squall -- [matches] [first seed] [skill]`
//! C lines: seed, phase, centre x z, radius (every new circle). L lines: seed, place, time, actor, by (- = nobody), cause, hit by a player within 10 s, position,
//! storm radius, then for the Squall: seconds in it, share of them swimming / stuck / wanting to leave, metres won towards the circle per second, path failures, act.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy, Default)]
struct In { t0: f32, from: f32, swim: f32, stuck: f32, away: f32, stuck0: f32 }
fn play(w: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, skill: f32, watch: bool) -> (Vec<String>, BTreeMap<String, u32>) {
    let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill }, seed); ai.set_crops(CropMap::new(w, reg)); ai.drive_skill(&s, 0, true, skill);
    let n = s.actors.len(); let mut inp = vec![InputFrame::default(); n]; let (mut out, mut sum) = (vec![], BTreeMap::new()); let mut circle = (0u32, Vec2::splat(1e9)); let mut hit = vec![-99.0f32; n]; let mut st = vec![None::<In>; n];
    while s.phase != Phase::Over && s.time < 60.0 * 22.0 {
        ai.think(&s, &mut inp); let left = s.alive(); s.step(&inp); let o = &s.storm;
        if o.active && (o.phase, o.next_center) != circle { circle = (o.phase, o.next_center); out.push(format!("C {seed} {} {:.1} {:.1} {:.1}", o.phase, o.next_center.x, o.next_center.y, o.next_radius)) }
        let edge = |p: Vec3| vec2(p.x, p.z).distance(o.center);
        for a in &s.actors { let i = a.id as usize; if !a.alive { continue } if !a.in_storm { st[i] = None; continue } let b = ai.bot(a.id); let sk = b.map_or(0.0, |b| b.travel.stuck);
            let e = st[i].get_or_insert(In { t0: s.time, from: edge(a.mv.pos), stuck0: sk, ..Default::default() }); if a.mv.swimming { e.swim += DT } if b.is_some_and(|b| matches!(b.act, bot::Act::Rotate)) { e.away += DT } e.stuck = sk - e.stuck0;
            if watch && s.tick % 60 == 0 && s.time - e.t0 > 2.5 && s.alive() <= 11 { out.push(format!("S {seed} {:.0} {} {:.1} v {:.1} edge {:.0} of {:.0} cmd {:.1} {:?} {:?} build {:?} | {}", s.time, a.id, a.mv.pos, vec2(a.mv.vel.x, a.mv.vel.z).length(), edge(a.mv.pos), o.radius, inp[i].mv, a.action.kind, b.map(|b| b.act), a.build_piece, b.map(|b| b.travel.debug(s.time)).unwrap_or_default())) } }
        for e in std::mem::take(&mut s.events) { match e {
            GameEvent::Damage { target, by: Some(b), .. } if b != target => hit[target as usize] = s.time,
            GameEvent::Eliminated { actor, by, item, pos } if left <= 11 => { let i = actor as usize; let storm = by.is_none() && item.is_none() && s.actors[i].in_storm; let fails = ai.bot(actor).map_or(0, |b| b.travel.debug(s.time).split("fails ").nth(1).and_then(|t| t.split(' ').next()?.parse::<u32>().ok()).unwrap_or(0)); let act = ai.bot(actor).map_or("", |b| bot::Act::NAMES[b.act.index()]);
                let mut why = String::new(); let mut l = format!("L {seed} {} {:.1} {actor} {} {} {} {:.1} {:.1} {:.1} r {:.0}", s.actors[i].place, s.time, by.map_or("-".into(), |b| b.to_string()), if storm { "squall".into() } else { item.map_or("fall".into(), |i| format!("{i:?}")) }, (s.time - hit[i] < 10.0) as u8, pos.x, pos.y, pos.z, s.storm.radius);
                if storm { let q = st[i].unwrap_or_default(); let t = (s.time - q.t0).max(DT); let won = (q.from - edge(pos)) / t;
                    why = if s.storm.radius < 6.0 { "circle closed to nothing" } else if q.swim > t * 0.4 { "in the water" } else if q.stuck > t * 0.3 { "stuck" } else if fails > 2 { "no way found" } else if t < 6.0 { "weak when it arrived" } else if won > 2.0 { "running, set off too late" } else if q.away > t * 0.5 { "wants to leave, gets nowhere" } else { "does something else" }.to_string();
                    l += &format!(" in {t:.1} swim {:.2} stuck {:.2} leaving {:.2} won {won:.1} fails {fails} {act} | {why}", q.swim / t, q.stuck / t, q.away / t) }
                out.push(l); *sum.entry(if storm { format!("squall: {why}{}", if s.time - hit[i] < 10.0 { " (hit by a player within 10 s)" } else { "" }) } else if by.is_some() { "by a player".into() } else { "fall or own explosion".into() }).or_default() += 1 }
            _ => {} } }
    }
    out.push(format!("E {seed} {:.0} s, winner {:?}, standing {}", s.time, s.winner, s.alive())); (out, sum)
}
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let (n, first, skill) = (a.first().copied().unwrap_or(50.0) as u64, a.get(1).copied().unwrap_or(1.0) as u64, a.get(2).copied().unwrap_or(0.5));
    let watch = std::env::args().any(|a| a == "watch"); let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg); let w = Arc::new(pal_world::generate(1, &reg));
    let r: Vec<_> = (first..first + n).into_par_iter().map(|s| play(&w, &reg, s, skill, watch)).collect(); let mut sum = BTreeMap::<String, u32>::new();
    for (l, m) in &r { for l in l { println!("{l}") } for (k, v) in m { *sum.entry(k.clone()).or_default() += v } }
    let all: u32 = sum.values().sum(); println!("== {n} matches, skill {skill}: {all} eliminations among the last ten"); for (k, v) in sum { println!("== {v:4}  {:5.1} %  {k}", v as f32 * 100.0 / all.max(1) as f32) }
}
