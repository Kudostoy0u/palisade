//! Fights inside houses: whole matches on the real island with the shipped AI. Watched from outside, events and positions only. Prints numbers; the limits are agreed with AI (qa/TESTPLAN.md, BOT-05) and come in when 48 matches have run on a copy.
use pal_ai::*;
use pal_core::phys::Owner;
use pal_core::*;
use pal_qa::*;
use pal_sim::*;

/// How long a bot is watched after a hit, and how far he has to get for "moved".
const WATCH: u64 = 360;
const MOVED: f32 = 2.0;
struct Watch { bot: usize, from: Vec3, until: u64, roof: bool, far: f32, shot: bool, wall: bool, by_roof: bool, place: usize }
/// What the hits of one kind came to.
#[derive(Default, Clone, Copy)] struct Sum { n: u32, dead: u32, shot: u32, moved: u32, built: u32, idle: u32 }
impl Sum { fn add(&mut self, o: Sum) { self.n += o.n; self.dead += o.dead; self.shot += o.shot; self.moved += o.moved; self.built += o.built; self.idle += o.idle } }

/// Under the roof of a house of the island: something solid that nobody built, at most 8 m above the head.
fn under_roof(s: &Sim, p: Vec3) -> bool { s.phys.raycast(p + Vec3::Y * 1.7, Vec3::Y, 8.0, |o| !matches!(o, Owner::Object(_))).is_some_and(|h| matches!(h.owner, Owner::Object(_))) }

#[test] #[ignore] fn fights_in_houses() {
    let mut c = Checks::new(); let (w, reg) = real_world(); let pois: Vec<_> = w.pois.iter().filter(|p| p.named).collect(); let runs: u64 = std::env::var("PAL_QA_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(if BOX { 48 } else { 1 });
    let near = |q: Vec3| { let d = |p: &Poi| p.pos.distance(vec2(q.x, q.z)) - p.radius; pois.iter().enumerate().min_by(|a, b| d(a.1).total_cmp(&d(b.1))).map_or(0, |x| x.0) };
    let all = seeds(1..runs + 1, |seed| {
        let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill: 0.5 }, seed); let mut inp = vec![InputFrame::default(); s.actors.len()];
        // [under a roof, in the open]; the same under a roof per place; shooter and victim both in houses
        let mut sum = [Sum::default(); 2]; let mut at = vec![Sum::default(); pois.len()]; let mut both = Sum::default(); let mut open: Vec<Watch> = vec![]; let mut idle = vec![];
        while s.phase != Phase::Over && s.tick < 60 * 60 * 30 {
            ai.think(&s, &mut inp); inp[0] = InputFrame { jump_pressed: s.tick % 600 == 0, ..Default::default() }; s.step(&inp); let ev = std::mem::take(&mut s.events);
            for e in &ev { match e {
                GameEvent::Shot { actor, .. } => for x in open.iter_mut().filter(|x| x.bot == *actor as usize) { x.shot = true },
                GameEvent::PiecePlaced { actor, .. } => for x in open.iter_mut().filter(|x| x.bot == *actor as usize) { x.wall = true },
                GameEvent::Damage { target, by: Some(b), .. } if b != target && *target != 0 => { let i = *target as usize; let Some(a) = s.actors.get(i) else { continue }; if !a.alive || a.mv.mode != MoveMode::Ground || open.iter().any(|x| x.bot == i) { continue }
                    let from = a.mv.pos; open.push(Watch { bot: i, from, until: s.tick + WATCH, roof: under_roof(&s, from), far: 0.0, shot: false, wall: false, by_roof: s.actors.get(*b as usize).is_some_and(|k| under_roof(&s, k.mv.pos)), place: near(from) }) }
                _ => {} } }
            for x in &mut open { let a = &s.actors[x.bot]; x.far = x.far.max(a.mv.pos.distance(x.from)) }
            let now = s.tick; let mut left = vec![]; for x in open.drain(..) { let dead = !s.actors[x.bot].alive; if !dead && now < x.until { left.push(x); continue }
                let nothing = !dead && !x.shot && !x.wall && x.far < MOVED; let one = Sum { n: 1, dead: dead as u32, shot: x.shot as u32, moved: (x.far >= MOVED) as u32, built: x.wall as u32, idle: nothing as u32 };
                sum[!x.roof as usize].add(one); if x.roof { at[x.place].add(one); if x.by_roof { both.add(one) } if nothing { idle.push(format!("seed {seed} bot {} at {:.1}, {}, tick {}", x.bot, x.from, pois[x.place].name, x.until - WATCH)) } } } open = left }
        (sum, at, both, idle, s.phase == Phase::Over) });
    let (mut sum, mut at, mut both, mut idle, mut ended) = ([Sum::default(); 2], vec![Sum::default(); pois.len()], Sum::default(), vec![], 0u64);
    for (a, b, d, i, e) in all { for (x, y) in sum.iter_mut().zip(a) { x.add(y) } for (x, y) in at.iter_mut().zip(b) { x.add(y) } both.add(d); idle.extend(i); ended += e as u64 }
    let show = |name: &str, x: &Sum| { let pc = |v: u32| 100.0 * v as f32 / x.n.max(1) as f32; println!("  {name:<24}{:>6} hits: dead within 6 s {:>5.1} %, shot back {:>5.1} %, moved {:>5.1} %, built {:>5.1} %, did nothing {:>5.1} % ({})", x.n, pc(x.dead), pc(x.shot), pc(x.moved), pc(x.built), pc(x.idle), x.idle) };
    println!("BOT-05 {runs} matches, bots watched for 6 s after a hit"); show("under a roof", &sum[0]); show("in the open", &sum[1]); show("both under a roof", &both); for (p, x) in pois.iter().zip(&at) { if x.n > 0 { show(&p.name, x) } }
    for l in idle.iter().take(20) { println!("  did nothing: {l}") }
    // limit: 16 matches gave 212 and 123 hits on 24 Dec, so 48 of them, and at least 200 hits to say anything in per cent
    c.ok("BOT-05", "every match ends", ended == runs, ended); c.ok("BOT-05", "enough hits under a roof to judge", sum[0].n as u64 >= if BOX { 200 } else { 1 }, sum[0].n);
    // limit: agreed with AI; release 9 had 0.0 % and 79.4 % of 369 hits, the worst run before it 1.9 % and 76.9 % of 212, so chance alone does not reach them, QA yes
    let pc = |v: u32| 100.0 * v as f32 / sum[0].n.max(1) as f32; c.ok("BOT-05", "hit under a roof and did nothing, at most 5 %", pc(sum[0].idle) <= 5.0, format!("{:.1} %", pc(sum[0].idle))); c.ok("BOT-05", "hit under a roof and shot back, at least 68 %", pc(sum[0].shot) >= 68.0, format!("{:.1} %", pc(sum[0].shot))); c.done()
}
