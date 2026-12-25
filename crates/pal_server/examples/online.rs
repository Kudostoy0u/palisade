//! Whole online matches in simulated time: server, wire and players in one program, so nothing depends on how busy the machine is.
//!   online [players] [round trip ms] [jitter ms each way] [loss %] [seconds] [actors] [seed]   (WHY=1 prints every correction)
use glam::*;
use pal_core::*;
use pal_net::{client::Copy, *};
use pal_server::{host::Host, island, lab::*, room::Room};
use pal_living::Living;
use pal_sim::*;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, time::Instant};
struct P { c: Client, sim: Sim, living: Living, cars: pal_vehicle::Vehicles, sandbox: pal_sandbox::Sandbox, end: End, s: Script, acc: f64, seat: usize, asked: BTreeMap<u64, (PieceKind, IVec3, u8)>, shown_late: u32, hits_seen: u32 }
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let g = |i: usize, d: f64| a.get(i).copied().unwrap_or(d);
    let (n, rtt, jit, loss, secs, actors, seed) = (g(0, 2.0) as usize, g(1, 60.0) as f32, g(2, 5.0) as f32, g(3, 2.0) as f32 / 100.0, g(4, 60.0), g(5, 50.0) as u32, g(6, 7.0) as u64);
    let isl = island::build(1); let mut host = Host::new(&isl, seed, actors, 0, 0.5, true);
    for a in host.sim.actors.iter_mut().take(n) { a.res = [500; 3]; a.ammo = [200; 5]; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1)); a.slots[1] = Some(Stack::new(ItemKind::PumpShotgun, Rarity::Rare, 1)); a.slots[2] = Some(Stack::new(ItemKind::Grenade, Rarity::Common, 3)); a.slots[3] = Some(Stack::new(ItemKind::ShieldSmall, Rarity::Uncommon, 3)); a.shield = 100.0 }
    let mut room = Room::new(host, 1234); let mut ps: Vec<P> = (0..n).map(|k| {
        let (seat, w) = room.join(&Hello { protocol: PROTOCOL, build: 0, island: 0, key: 0, name: format!("Tester {k}"), outfit: k as u8 }).expect("a place"); let wire = |d: u64| Rc::new(RefCell::new(Wire::new(seed * 100 + k as u64 * 2 + d, rtt * 0.5, jit, loss)));
        let mut sim = Sim::new(isl.world.clone(), &isl.reg, &SimConfig { seed: 0, bots: w.actors - 1, ground_start: false }); let living = Living::new(&sim, &isl.reg); let cars = pal_vehicle::Vehicles::new(&mut sim, &[]); let sites = pal_sandbox::Sites::plan_for(&sim.world, &isl.reg, &sim.phys, w.sites, None); let sandbox = pal_sandbox::Sandbox::with_sites(&mut sim, sites, 0);
        P { c: Client::new(&mut sim, w), sim, living, cars, sandbox, end: End { up: wire(0), down: wire(1), now: 0 }, s: Script::new(seed * 31 + k as u64), acc: k as f64 * 0.37, seat, asked: BTreeMap::new(), shown_late: 0, hits_seen: 0 } }).collect();
    let (mut srv, mut cli) = (vec![], vec![]); let mut hits = BTreeMap::<u32, (u32, u32, f32)>::new(); let mut tolerance = vec![]; let mut recent: Vec<(u64, GameEvent)> = vec![];
    for t in 0..(secs * 60.0) as u64 {
        let now = t * 16_667; for p in &mut ps { p.end.now = now; while let Some(b) = p.end.up.borrow_mut().take(now) { room.packet(p.seat, &b) } }
        let c = Instant::now(); room.tick(); let at = room.host.sim.tick; recent.extend(room.told.iter().map(|e| (at, *e))); recent.retain(|e| e.0 + 40 > at); srv.push(c.elapsed().as_secs_f64() * 1e3); for (k, b) in std::mem::take(&mut room.out) { ps[k].end.down.borrow_mut().put(now, b) }
        for a in room.host.sim.actors.iter().take(n) { hits.insert(a.id, (a.shots, a.hits, a.damage_dealt)); }
        for p in &mut ps {
            p.acc += p.c.rate(); while p.acc >= 1.0 { p.acc -= 1.0; let f = p.s.play(&p.sim, p.c.me); let c = Instant::now(); let before = p.c.now; p.c.tick(&mut Copy { sim: &mut p.sim, living: &mut p.living, cars: &mut p.cars, sandbox: &mut p.sandbox }, &f, None, &mut p.end); cli.push(c.elapsed().as_secs_f64() * 1e3);
                while let Some(l) = p.c.stats.log.pop_front() { if l.1 != "alive" { let now = room.host.sim.tick; let near: Vec<_> = room.host.sim.build.pieces.values().filter(|q| q.owner != p.c.id && (room.host.sim.build.bounds(q.id).map_or(1e9, |b| b.0.distance(room.host.sim.actors[p.c.id as usize].mv.pos))) < 5.0).map(|q| (q.owner, q.key.kind, (q.built * 100.0) as u32)).collect(); let ev: Vec<_> = recent.iter().filter(|e: &&(u64, GameEvent)| e.0 + 25 > now && match e.1 { GameEvent::Explosion { pos, .. } | GameEvent::ObjectDestroyed { pos, .. } | GameEvent::PieceDestroyed { pos, .. } => pos.distance(p.sim.actors[p.c.me as usize].mv.pos) < 9.0, _ => false }).map(|e| (e.0, format!("{:?}", e.1).chars().take(40).collect::<String>())).collect(); if std::env::var("WHY").is_ok() { println!("  {now} player {} {:?} foreign {:?} {:?}", p.c.id, l, near, ev) } } }
                for e in std::mem::take(&mut p.sim.events) { match e { GameEvent::PiecePlaced { actor, piece, kind, .. } if actor == p.c.me => { let ok = p.sim.build.pieces.get(&piece); if ok.is_none() || p.c.now < before { p.shown_late += 1 } else if let Some(q) = ok { p.asked.insert(p.c.now, (kind, q.key.cell, q.key.edge)); } } GameEvent::Damage { by: Some(b), .. } if b == p.c.me => p.hits_seen += 1, _ => {} } } }
            // where a rival is shown against where the server had them at that moment is what shots are judged by
            if t % 30 == 0 && p.c.started() { for a in &p.sim.actors { if a.alive && a.id != p.c.me && p.c.visible(a.id) && a.mv.pos.distance(p.sim.actors[p.c.me as usize].mv.pos) < 80.0 { tolerance.push((a.mv.pos.distance(room.host.sim.actors[fields::swap(a.id, p.c.id) as usize].mv.pos), a.mv.vel.length())) } } }
        }
    }
    // stop pressing; for the last two seconds nothing changes any more, but messages go on, so that everything arrives; then both sides must be equal
    for t in 0..240u64 { let now = ((secs * 60.0) as u64 + t) * 16_667; for p in &mut ps { p.end.now = now; while let Some(b) = p.end.up.borrow_mut().take(now) { room.packet(p.seat, &b) } } room.still = t >= 120; room.tick(); for (k, b) in std::mem::take(&mut room.out) { ps[k].end.down.borrow_mut().put(now, b) }
        for p in &mut ps { p.end.up.borrow_mut().loss = 0.0; p.end.down.borrow_mut().loss = 0.0; let f = InputFrame { yaw: p.s.play(&p.sim, 9999).yaw, ..Default::default() }; p.c.tick(&mut Copy { sim: &mut p.sim, living: &mut p.living, cars: &mut p.cars, sandbox: &mut p.sandbox }, &f, None, &mut p.end); p.sim.events.clear() } }
    let q = |v: &mut Vec<f64>, p: f64| { v.sort_by(|a, b| a.total_cmp(b)); v.get(((v.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(0.0) }; let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    println!("== {n} players of {actors}, round trip {rtt} ms, jitter 0..{jit} ms each way, loss {:.0} %, {secs} s, seed {seed}", loss * 100.0);
    println!("server tick ms: mean {:.3} p99 {:.3} max {:.3} | client tick ms: mean {:.3} p99 {:.3} max {:.3}", mean(&srv), q(&mut srv, 0.99), q(&mut srv, 1.0), mean(&cli), q(&mut cli, 0.99), q(&mut cli, 1.0));
    let sim = &room.host.sim; let mut wrong = 0;
    for p in &ps {
        let (s, st) = (&p.c.stats, &room.seats[p.seat].stat); let min = secs / 60.0; let h = hits[&p.c.id]; let me = &sim.actors[p.c.id as usize];
        println!("{:<10} placed {:4} refused {:3} not shown at the press {} | jumps/min {:.1} mean {:.3} m max {:.3} | replays {:?}", me.name, s.placed, s.refused, p.shown_late, s.jumps as f64 / min, s.jump_sum / s.jumps.max(1) as f32, s.jump_max, { let mut r: Vec<_> = s.replays.iter().collect(); r.sort(); r });
        println!("           down {:.1} kB/s (own {:.1} people {:.1} things {:.1} events {:.1}) up {:.1} kB/s largest {} crowded {} | late inputs {} of {} | lost {} bad {} guessed {} stalled {} ahead {} | shots {} hits {} damage {:.0} place {}", st.down as f64 / secs / 1e3, st.own as f64 / 8.0 / secs / 1e3, st.bodies as f64 / 8.0 / secs / 1e3, st.ents as f64 / 8.0 / secs / 1e3, st.events as f64 / 8.0 / secs / 1e3,
            st.up as f64 / secs / 1e3, st.largest, st.crowded, st.missed, st.ticks, s.lost, s.bad, s.guessed, s.stalled, p.c.ahead(), h.0, h.1, h.2, me.place);
        // equal at the end?
        let mut diff = vec![]; let key = |s: &Sim, me: u32| { let mut v: Vec<_> = s.build.pieces.values().map(|p| ((p.key.kind as u8, p.key.cell.to_array(), p.key.edge), p.rot, p.res as u8, p.mask, fields::swap(p.owner, me))).collect::<Vec<_>>(); v.sort(); v };
        let (a, b) = (key(sim, 0), key(&p.sim, p.c.id)); let (sa, sb): (std::collections::BTreeSet<_>, std::collections::BTreeSet<_>) = (a.iter().collect(), b.iter().collect()); let d = sa.symmetric_difference(&sb).count(); if d > 0 { diff.push(format!("{d} pieces of {}", a.len())) }
let lost = |s: &Sim, id: u32| match ent::of_sim(s, ent::Class::Piece, id) { Some(ent::Thing::Piece(p)) => pal_server::ledger::missing(&p), _ => -1.0 };
        let hp = sim.build.pieces.keys().filter(|id| (lost(sim, **id) - lost(&p.sim, p.c.piece(**id).unwrap_or(0))).abs() > 1.0).count(); if hp > 0 { diff.push(format!("{hp} strengths")); let mut ids: Vec<u32> = sim.build.pieces.keys().copied().collect(); ids.sort_unstable(); for id in ids { let l = p.c.piece(id).unwrap_or(0); if (lost(sim, id) - lost(&p.sim, l)).abs() > 1.0 { if let (Some(a), Some(b)) = (sim.build.pieces.get(&id), p.sim.build.pieces.get(&l)) { println!("           piece {id} {:?} of {}: server hp {:.2} built {:.4}, here hp {:.2} built {:.4}", a.res, a.owner, a.hp, a.built, b.hp, b.built) } } } }
        let me = room.eyes(p.seat).unwrap_or(me); // what lies near counts from the one being watched
        let c = sim.chests.iter().zip(&p.sim.chests).filter(|(a, b)| (a.opened != b.opened || a.pos != b.pos) && a.pos.distance(me.mv.pos) < 100.0).count(); if c > 0 { diff.push(format!("{c} lockers")) } let o = sim.objects.iter().zip(&p.sim.objects).filter(|(a, b)| a.alive != b.alive).count(); if o > 0 { diff.push(format!("{o} objects")) }
        let near = |s: &Sim| { let mut v: Vec<_> = s.pickups.iter().filter(|q| q.pos.distance(me.mv.pos) < 110.0).map(|q| (q.id, q.stack.item as u8, q.stack.count)).collect(); v.sort(); v }; let (a, b) = (near(sim), near(&p.sim)); if a != b { diff.push(format!("loot {} against {}", a.len(), b.len())) }
        let al = sim.actors.iter().map(|a| (a, &p.sim.actors[fields::swap(a.id, p.c.id) as usize])).filter(|(a, b)| a.alive != b.alive || a.name != b.name).count(); if al > 0 { diff.push(format!("{al} people")) }
        let dd = room.host.living.doors.all.iter().zip(&p.living.doors.all).filter(|(a, b)| a.state != b.state || a.state != pal_living::DoorState::Gone && (a.goal - b.goal).abs() > 0.01).count(); if dd > 0 { diff.push(format!("{dd} doors")) } let st = room.host.living.stores.all.iter().zip(&p.living.stores.all).filter(|(a, b)| (a.done != b.done || a.gone != b.gone) && a.pos.distance(me.mv.pos) < 100.0).count(); if st > 0 { diff.push(format!("{st} stores")) }
        wrong += diff.len(); println!("           at the end: {}", if diff.is_empty() { format!("equal ({} pieces, {} lockers opened, {} objects gone, {} loot near, {} doors moved)", sim.build.pieces.len(), sim.chests.iter().filter(|c| c.opened).count(), sim.objects.iter().filter(|o| !o.alive).count(), a.len(), room.host.living.doors.all.iter().filter(|d| d.angle != d.home).count()) } else { diff.join(", ") });
    }
    let mut e: Vec<f64> = tolerance.iter().filter(|t| t.1 > 2.0).map(|t| t.0 as f64).collect(); println!("others running within 80 m are shown behind the server by: median {:.2} m, p95 {:.2} m ({} samples)", q(&mut e, 0.5), q(&mut e, 0.95), e.len());
    if wrong > 0 { std::process::exit(1) }
}
