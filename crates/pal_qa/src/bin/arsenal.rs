//! Loot and weapon statistics for the arsenal: `cargo run --release -p pal_qa --features world --bin arsenal -- [matches] [skill]`.
//! From touch-down to the first gun (where was the nearest one, where did the bot go), and what every weapon does by range.
use pal_ai::*;
use pal_core::*;
use pal_qa::*;
use pal_sim::*;
const BANDS: [(&str, f32); 3] = [("under 10 m", 10.0), ("10 to 40 m", 40.0), ("beyond 40 m", f32::MAX)];
fn band(d: f32) -> usize { if d < BANDS[0].1 { 0 } else if d < BANDS[1].1 { 1 } else { 2 } }
#[derive(Clone, Default)]
struct Drop { t: Option<f32>, gun: f32, locker: f32, moved: f32, straight: f32, still: f32, lockers: u32, ammo: u32, items: u32, by_locker: bool, dead: bool }
#[derive(Clone, Default)]
struct M { drops: Vec<Drop>, shots: Vec<[u32; 3]>, hits: Vec<[u32; 3]>, dmg: Vec<[f32; 3]>, kills: Vec<[u32; 3]>, held: Vec<[u32; 3]>, owned: Vec<[u32; 3]>, throws: u32, picks: Vec<u32>, kept: Vec<u32>, secs: f32, streaks: Vec<(f32, bool)>, shotgun: [u32; 2], lie: [[f32; 5]; 2], by_rarity: [u32; 5] }
fn is_shotgun(k: ItemKind) -> bool { format!("{k:?}").ends_with("Shotgun") }
fn guns(a: &Actor) -> bool { a.slots.iter().flatten().any(|s| s.item.is_gun()) }
fn play(seed: u64, skill: f32) -> M {
    let (w, reg) = real_world(); let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let n = s.actors.len();
    let mut ai = AiDirector::new(&s, AiConfig { skill }, seed); let mut inp = vec![InputFrame::default(); n]; let z = vec![[0u32; 3]; ITEM_KINDS];
    let mut m = M { shots: z.clone(), hits: z.clone(), dmg: vec![[0.0; 3]; ITEM_KINDS], kills: z.clone(), held: z.clone(), owned: z, picks: vec![0; ITEM_KINDS], kept: vec![0; ITEM_KINDS], ..M::default() }; let mut bag: Vec<Vec<ItemKind>> = vec![vec![]; n]; for q in s.pickups.iter().filter(|q| q.stack.item.is_gun()) { m.lie[0][q.stack.rarity as usize] += 1.0 } let mut r = math::Rng::new(seed); let c = s.chests.iter().filter(|c| !c.ammo).count(); for _ in 0..c { m.lie[1][roll_gun(&mut r, 1).rarity as usize] += 1.0 }
    let mut began = None; let mut had: Vec<Vec<ItemKind>> = vec![vec![]; n];
    let mut land: Vec<Option<(u64, Vec3, Drop)>> = vec![None; n]; let mut flew = vec![false; n]; /* the lobby is ground too: only a touch-down after the fall counts */ let mut last = vec![Vec3::ZERO; n]; let mut arm = vec![ItemKind::Pickaxe; n];
    let mut under = vec![(-99.0f32, -99.0f32); n]; // first and latest hit of the running attack from under 10 m
    while s.phase != Phase::Over && s.tick < 60 * 60 * 30 {
        ai.think(&s, &mut inp); inp[0] = InputFrame { jump_pressed: s.tick % 240 == 200, ..Default::default() }; s.step(&inp); let ev = std::mem::take(&mut s.events);
        if began.is_none() && s.phase == Phase::Playing { began = Some(s.time) } m.secs = s.time - began.unwrap_or(s.time);
        // guns taken: whatever is in the bag now and was not a tick ago; kept: still in the bag when the owner goes out or wins
        for i in 1..n { let a = &s.actors[i]; if !a.alive { for k in bag[i].drain(..) { m.kept[k as usize] += 1 } continue } let now: Vec<ItemKind> = a.slots.iter().flatten().map(|q| q.item).filter(|k| k.is_gun()).collect(); let rs: Vec<usize> = a.slots.iter().flatten().filter(|q| q.item.is_gun()).map(|q| q.rarity as usize).collect(); had[i].clear(); had[i].append(&mut bag[i]);
            for (j, k) in now.iter().enumerate() { if let Some(x) = had[i].iter().position(|h| h == k) { had[i].swap_remove(x); } else { m.picks[*k as usize] += 1; m.by_rarity[rs[j]] += 1 } } bag[i] = now }
        for i in 1..n { let a = &s.actors[i]; let p = a.mv.pos;
            flew[i] |= matches!(a.mv.mode, MoveMode::Skydive | MoveMode::Glide);
            if flew[i] && land[i].is_none() && a.mv.mode == MoveMode::Ground && a.mv.grounded {
                let gun = s.pickups.iter().filter(|q| q.stack.item.is_gun()).map(|q| q.pos.distance(p)).fold(999.0, f32::min); let locker = s.chests.iter().filter(|c| !c.ammo && !c.opened).map(|c| c.pos.distance(p)).fold(999.0, f32::min);
                land[i] = Some((s.tick, p, Drop { gun, locker, ..Drop::default() })); last[i] = p
            } else if let Some((t0, p0, d)) = &mut land[i] { if d.t.is_none() && !d.dead { let step = p.distance(last[i]); d.moved += step; if step < 0.4 / 60.0 { d.still += 1.0 / 60.0 } last[i] = p;
                if !a.alive { d.dead = true } else if guns(a) { d.t = Some((s.tick - *t0) as f32 / 60.0); d.straight = p.distance(*p0) } } }
        }
        for e in &ev { match *e {
            GameEvent::Opened { actor, what, .. } => if let Some(Some((_, _, d))) = land.get_mut(actor as usize) { if d.t.is_none() { if matches!(what, Container::AmmoCase) { d.ammo += 1 } else { d.lockers += 1; d.by_locker = true } } }
            GameEvent::Pickup { actor, .. } => if let Some(Some((_, _, d))) = land.get_mut(actor as usize) { if d.t.is_none() { d.items += 1 } }
            // the range of a shot is the distance to the living body nearest to its line, within 12 degrees
            GameEvent::Shot { actor, item, dir, .. } => { let p = s.actors[actor as usize].center(); let mut b = (0.978f32, None); for a in s.actors.iter().filter(|a| a.alive && a.id != actor) { let v = a.center() - p; let c = v.normalize_or(Vec3::Y).dot(dir); if c > b.0 { b = (c, Some(v.length())) } } if let Some(d) = b.1 { m.shots[item as usize][band(d)] += 1 } arm[actor as usize] = item }
            GameEvent::GrenadeThrown { actor, .. } => { m.throws += 1; arm[actor as usize] = ItemKind::Grenade }
            GameEvent::Damage { by: Some(b), amount, target, .. } if b != target => { let d = s.actors[b as usize].center().distance(s.actors[target as usize].center()); let k = arm[b as usize] as usize; if d < 10.0 { let u = &mut under[target as usize]; if s.time - u.1 > 4.0 { if u.0 >= 0.0 { m.streaks.push((u.1 - u.0, false)) } u.0 = s.time } u.1 = s.time } m.hits[k][band(d)] += 1; m.dmg[k][band(d)] += amount }
            GameEvent::Eliminated { actor, by: Some(b), item: Some(k), .. } if b != actor => { let d = s.actors[b as usize].center().distance(s.actors[actor as usize].center()); m.kills[k as usize][band(d)] += 1; let u = &mut under[actor as usize]; if d < 10.0 && u.0 >= 0.0 { m.streaks.push((s.time - u.0, true)) } *u = (-99.0, -99.0) }
            _ => {} } }
        // twice a second: everybody with a living enemy in plain sight, what is in the hand and what is in the bag
        if s.tick % 30 == 0 && s.phase == Phase::Playing { for a in s.actors.iter().filter(|a| a.bot && a.alive && s.time - a.last_damage_time < 3.0 && guns(a)) { let near = s.actors.iter().filter(|b| b.alive && b.id != a.id).map(|b| b.center().distance(a.center())).fold(999.0, f32::min); if near > 60.0 { continue } let k = band(near);
            if k == 0 && a.slots.iter().flatten().any(|q| is_shotgun(q.item) && loot::has_ammo(a, q)) { m.shotgun[0] += 1; m.shotgun[1] += a.held().is_some_and(is_shotgun) as u32 }
            if let Some(h) = a.held() { m.held[h as usize][k] += 1 } for st in a.slots.iter().flatten().filter(|q| q.item.is_gun()) { m.owned[st.item as usize][k] += 1 } } }
    }
    for b in &bag { for k in b { m.kept[*k as usize] += 1 } }
    m.drops = land.into_iter().skip(1).flatten().map(|x| x.2).collect(); m
}
fn q(v: &mut Vec<f32>, k: f32) -> f32 { v.sort_by(f32::total_cmp); if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f32 * k) as usize] } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let n: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(50); let skill: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.5);
    real_world(); let ms: Vec<M> = seeds(1..n + 1, |s| play(s, skill)); let d: Vec<&Drop> = ms.iter().flat_map(|m| &m.drops).collect(); let all = d.len() as f32;
    let share = |t: f32| d.iter().filter(|x| x.t.is_some_and(|y| y <= t)).count() as f32 * 100.0 / all; let med = |f: &dyn Fn(&Drop) -> f32, g: &dyn Fn(&Drop) -> bool| { let mut v: Vec<f32> = d.iter().filter(|x| g(x)).map(|x| f(x)).collect(); (q(&mut v, 0.5), q(&mut v, 0.9), v.len()) };
    println!("\n### {n} matches, skill {skill}: from touch-down to the first gun\n"); println!("armed within 15/30/45/60/90 s: {:.0} / {:.0} / {:.0} / {:.0} / {:.0} % of {all} bots; {} eliminated without a gun", share(15.0), share(30.0), share(45.0), share(60.0), share(90.0), d.iter().filter(|x| x.dead).count());
    let any = |_: &Drop| true; let got = |x: &Drop| x.t.is_some();
    for (name, v) in [("seconds to the first gun", med(&|x| x.t.unwrap_or(0.0), &got)), ("nearest loose gun at touch-down, m", med(&|x| x.gun, &any)), ("nearest full locker at touch-down, m", med(&|x| x.locker, &any)), ("metres walked", med(&|x| x.moved, &got)), ("straight line, m", med(&|x| x.straight, &got)), ("seconds standing still", med(&|x| x.still, &got)), ("lockers opened before", med(&|x| x.lockers as f32, &got)), ("ammunition boxes opened before", med(&|x| x.ammo as f32, &got)), ("things picked up before", med(&|x| x.items as f32, &got))] { println!("- {name}: median {:.1}, p90 {:.1} ({})", v.0, v.1, v.2) }
    println!("- first gun out of a locker: {:.0} %", d.iter().filter(|x| x.t.is_some() && x.by_locker).count() as f32 * 100.0 / d.iter().filter(|x| got(x)).count().max(1) as f32);
    let f = n as f32; let sum = |g: &dyn Fn(&M, usize, usize) -> f32, i: usize, b: usize| ms.iter().map(|m| g(m, i, b)).sum::<f32>();
    let (own, hand) = ms.iter().fold((0, 0), |t, m| (t.0 + m.shotgun[0], t.1 + m.shotgun[1])); println!("\nunder fire within 10 m with a loaded shotgun in the bag: it is in the hand in {:.0} % of {own} samples", hand as f32 * 100.0 / own.max(1) as f32);
    let st: Vec<(f32, bool)> = ms.iter().flat_map(|m| m.streaks.clone()).collect(); let mut k: Vec<f32> = st.iter().filter(|x| x.1).map(|x| x.0).collect(); let (k1, k5, k9) = (q(&mut k, 0.1), q(&mut k, 0.5), q(&mut k, 0.9)); let kn = k.len();
    println!("attacks from under 10 m: {:.1} per match, {:.0} % end in elimination; first hit to elimination: p10 {k1:.2} s, median {k5:.2} s, p90 {k9:.2} s ({kn})", st.len() as f32 / f, kn as f32 * 100.0 / st.len().max(1) as f32);
    println!("\ngrenades thrown per match: {:.1}", ms.iter().map(|m| m.throws).sum::<u32>() as f32 / f);
    for b in 0..3 { let tot: f32 = (0..ITEM_KINDS).map(|i| sum(&|m, i, b| m.kills[i][b] as f32, i, b)).sum(); let seen: f32 = (0..ITEM_KINDS).map(|i| sum(&|m, i, b| m.held[i][b] as f32, i, b)).sum();
        println!("\n**{}**: {:.1} eliminations per match\n\n| item | share | shots/match | hits per shot | damage per shot | in the hand under fire | in the bag under fire |\n|---|---|---|---|---|---|---|", BANDS[b].0, tot / f);
        for k in ItemKind::ALL { let i = k as usize; let (ki, sh, hi, dm, he, ow) = (sum(&|m, i, b| m.kills[i][b] as f32, i, b), sum(&|m, i, b| m.shots[i][b] as f32, i, b), sum(&|m, i, b| m.hits[i][b] as f32, i, b), sum(&|m, i, b| m.dmg[i][b], i, b), sum(&|m, i, b| m.held[i][b] as f32, i, b), sum(&|m, i, b| m.owned[i][b] as f32, i, b));
            if ki + sh + hi + ow == 0.0 { continue } println!("| {k:?} | {:.0} % | {:.0} | {:.2} | {:.1} | {:.0} % | {:.0} % |", ki * 100.0 / tot.max(1.0), sh / f, hi / sh.max(1.0), dm / sh.max(1.0), he * 100.0 / seen.max(1.0), ow * 100.0 / seen.max(1.0)) } }
    let pct = |v: [f32; 5]| { let t = v.iter().sum::<f32>().max(1.0); format!("{:.1} / {:.1} / {:.1} / {:.1} / {:.1} % of {:.0}", v[0] * 100.0 / t, v[1] * 100.0 / t, v[2] * 100.0 / t, v[3] * 100.0 / t, v[4] * 100.0 / t, t / f) };
    let add = |g: &dyn Fn(&M) -> [f32; 5]| ms.iter().fold([0.0f32; 5], |mut a, m| { let b = g(m); for i in 0..5 { a[i] += b[i] } a });
    println!("\nguns per match, Common / Uncommon / Rare / Epic / Legendary:\n- on the floor: {}\n- in lockers: {}\n- both: {}\n- taken: {}", pct(add(&|m| m.lie[0])), pct(add(&|m| m.lie[1])), pct(add(&|m| std::array::from_fn(|i| m.lie[0][i] + m.lie[1][i]))), pct(add(&|m| m.by_rarity.map(|x| x as f32))));
    let mut len: Vec<f32> = ms.iter().map(|m| m.secs).collect(); let all_k: f32 = ms.iter().flat_map(|m| m.kills.iter().flatten()).sum::<u32>() as f32;
    println!("\nmatch length, s: median {:.0}, p10 {:.0}, p90 {:.0}\n\n| gun | eliminations | taken per match | still in the bag at the end |\n|---|---|---|---|", q(&mut len, 0.5), q(&mut len, 0.1), q(&mut len, 0.9));
    for k in ItemKind::ALL { let i = k as usize; let (ki, pi, ke) = ms.iter().fold((0, 0, 0), |t, m| (t.0 + m.kills[i].iter().sum::<u32>(), t.1 + m.picks[i], t.2 + m.kept[i])); if ki + pi > 0 { println!("| {k:?} | {:.0} % | {:.1} | {:.0} % |", ki as f32 * 100.0 / all_k.max(1.0), pi as f32 / f, ke as f32 * 100.0 / pi.max(1) as f32) } }
}
