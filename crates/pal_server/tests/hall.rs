//! Lobby, friends and matches together, over a line that delays, repeats and loses packets.
use pal_core::{math::Rng, MatchMode, TeamSize};
use pal_net::{call::*, lobby::*, *};
use pal_server::{hall::*, island::{self, Island}, random::Source};
use std::{collections::VecDeque, net::SocketAddr, sync::{Arc, OnceLock}};
fn isl() -> (Arc<Island>, u64) { static I: OnceLock<(Arc<Island>, u64)> = OnceLock::new(); I.get_or_init(|| { let i = island::build(1); let m = island_mark(&i.world, &i.reg); (Arc::new(i), m) }).clone() }
#[derive(Default)] struct Wire { out: Vec<Vec<u8>>, inn: VecDeque<Vec<u8>> }
impl Link for Wire { fn send(&mut self, p: &[u8]) { self.out.push(p.to_vec()) } fn recv(&mut self) -> Option<Vec<u8>> { self.inn.pop_front() } }
struct One { at: SocketAddr, c: Caller, w: Wire, off: bool }
struct World { hall: Hall, all: Vec<One>, r: Rng, loss: f32, /// packets on their way: when, to the server or to whom
    way: Vec<(u32, bool, SocketAddr, Vec<u8>)>, t: u32 }
fn at(n: u16) -> SocketAddr { SocketAddr::from(([127, 0, 0, 1], 4000 + n)) }
impl World {
    fn new(names: &[&str], loss: f32) -> World { let (i, m) = isl(); let hall = Hall::new(i, m, 1, Plan { actors: 12, skill: 0.5, ground: true }, Source::Test(Rng::new(9)), Source::Test(Rng::new(5))); World { hall, all: names.iter().enumerate().map(|(k, n)| One { at: at(k as u16), c: Caller::new(1, n, k as u8, vec![]), w: Wire::default(), off: false }).collect(), r: Rng::new(4), loss, way: vec![], t: 0 } }
    fn tick(&mut self) {
        self.t += 1; let t = self.t; let mut send = |up: bool, a: SocketAddr, p: Vec<u8>, r: &mut Rng| { assert!(p.len() <= MAX_PACKET); if r.f() < self.loss { return } self.way.push((t + r.below(12) as u32, up, a, p.clone())); if r.chance(0.05) { self.way.push((t + r.below(40) as u32, up, a, p)) } };
        for o in &mut self.all { if o.off { continue } o.c.tick(&mut o.w); for p in o.w.out.drain(..) { send(true, o.at, p, &mut self.r) } } for (a, p) in self.hall.out.drain(..) { send(false, a, p, &mut self.r) }
        let mut k = 0; while k < self.way.len() { if self.way[k].0 > t { k += 1; continue } let (_, up, a, p) = self.way.remove(k); if up { self.hall.packet(a, &p) } else if let Some(o) = self.all.iter_mut().find(|o| o.at == a && !o.off) { o.w.inn.push_back(p) } } self.hall.tick()
    }
    fn run(&mut self, n: u32) { for _ in 0..n { self.tick() } }
    fn until(&mut self, what: &str, f: impl Fn(&World) -> bool) { for _ in 0..60 * 40 { if f(self) { return } self.tick(); if self.t % 60 == 0 { std::thread::sleep(std::time::Duration::from_millis(5)) } } panic!("never: {what}") }
    fn party(&self, k: usize) -> Option<&Party> { match &self.all[k].c.word.as_ref()?.tell { Tell::Party(p) => Some(p), _ => None } }
    fn together(&mut self) -> Code { self.all[0].c.ask(Ask::Open { name: "xx".into(), outfit: 0 }); self.until("a party", |w| w.party(0).is_some()); let code = self.party(0).unwrap().code; let n = self.all.len(); for k in 1..n { self.all[k].c.ask(Ask::Join { code, name: "xx".into(), outfit: 0 }) } self.until("everybody", |w| (0..n).all(|k| w.party(k).is_some_and(|p| p.friends.len() == n))); code }
    fn key(&self, k: usize) -> Option<u64> { self.all[k].c.word.as_ref()?.go }
}
fn hello(key: u64, name: &str) -> Vec<u8> { Hello { protocol: PROTOCOL, build: 1, island: isl().1, key, name: name.into(), outfit: 0 }.write() }
fn answer(h: &mut Hall, a: SocketAddr) -> Option<Result<Welcome, Refusal>> { let i = h.out.iter().position(|o| o.0 == a && matches!(Tag::of(&o.1), Some(Tag::Welcome | Tag::Refused)))?; let p = h.out.remove(i).1; Some(match Welcome::read(&p) { Some(w) => Ok(w), None => Err(Refusal::ALL[p[1] as usize]) }) }

#[test] fn four_friends_play_over_a_bad_line() {
    let mut w = World::new(&["Ada", "Bo", "Cleo", "Dag"], 0.3); w.together(); assert_eq!(w.party(2).unwrap().friends.iter().map(|f| f.name.as_str()).collect::<std::collections::BTreeSet<_>>(), ["Ada", "Bo", "Cleo", "Dag"].into()); w.all[0].c.ask(Ask::Start); w.until("not everybody is ready", |w| w.all[0].c.refused == Some(No::NotReady));
    for k in 1..4 { w.all[k].c.ask(Ask::Ready(true)) } w.until("ready", |w| w.party(0).unwrap().friends.iter().filter(|f| f.ready).count() == 3); w.all[0].c.ask(Ask::Start);
    // making a match takes real seconds on a thread of its own, so this waits by the clock on the wall
    let t0 = std::time::Instant::now(); while !(0..4).all(|k| w.key(k).is_some()) { assert!(t0.elapsed().as_secs() < 90, "no key: playing {:?}, rooms {}, refused {:?}", w.party(0).map(|p| p.playing), w.hall.rooms().count(), w.all[0].c.refused); w.tick(); std::thread::sleep(std::time::Duration::from_millis(4)) } println!("match ready after {:.1} s", t0.elapsed().as_secs_f32());
    // all four into the same match, each at their own place; with a guessed key nobody gets in
    let keys: Vec<u64> = (0..4).map(|k| w.key(k).unwrap()).collect(); let mut me = std::collections::BTreeSet::new(); for (k, key) in keys.iter().enumerate() { let a = at(100 + k as u16); w.hall.packet(a, &hello(*key, "whoever")); let x = answer(&mut w.hall, a).unwrap().unwrap(); assert_eq!(x.actors, 12); me.insert(x.me); } assert_eq!(me.len(), 4); assert_eq!(w.hall.rooms().count(), 1);
    { let r = w.hall.rooms().next().unwrap(); let four: Vec<u32> = me.iter().copied().collect(); assert_eq!(r.host.sim.plan().members(0).collect::<Vec<_>>(), four, "the party is one team"); assert!(r.host.sim.mates(four[0], four[3])); let mut n: Vec<_> = me.iter().map(|m| r.host.sim.actors[*m as usize].name.clone()).collect(); n.sort(); assert_eq!(n, ["Ada", "Bo", "Cleo", "Dag"]); }
    for bad in [0, 1, keys[0] ^ 2] { w.hall.packet(at(200), &hello(bad, "Eve")); assert_eq!(answer(&mut w.hall, at(200)), Some(Err(Refusal::Unknown))) }
    assert!(w.party(1).unwrap().playing); w.all[0].c.ask(Ask::Start); w.until("no second match", |w| w.all[0].c.refused == Some(No::Playing));
    // they leave; after a while the match is closed and the party can start another one
    for k in 0..4 { w.hall.packet(at(100 + k), &[Tag::Bye as u8]) } let t = w.t; for _ in 0..60 * 100 { w.tick() } assert!(w.t - t >= 6000); assert_eq!(w.hall.rooms().count(), 0); w.until("back in the lobby", |w| (0..4).all(|k| w.key(k).is_none() && w.party(k).is_some_and(|p| !p.playing && p.friends.len() == 4)));
}
#[test] fn friends_find_each_other_again() {
    let mut w = World::new(&["Ada", "Bo"], 0.2); w.together(); let seat = |w: &World, me: usize| (0..2u8).find(|s| *s != w.party(me).unwrap().you).unwrap(); let s = seat(&w, 0); w.all[0].c.ask(Ask::Befriend(s)); w.until("Bo hears of it", |w| w.all[1].c.word.as_ref().is_some_and(|x| x.wants.is_some())); assert!(w.all[1].c.friends.is_empty());
    let s = seat(&w, 1); w.all[1].c.ask(Ask::Befriend(s)); w.until("both are friends", |w| w.all.iter().all(|o| o.c.friends.len() == 1 && o.c.word.as_ref().unwrap().bonds.is_empty())); let f: Vec<_> = w.all.iter().map(|o| o.c.friends.clone()).collect(); assert_eq!(f[0][0].0, f[1][0].0); assert_eq!((f[0][0].1.as_str(), f[1][0].1.as_str()), ("Bo", "Ada"));
    // another evening: another server that has never heard of them
    let mut w = World::new(&["Ada", "Bo", "Eve"], 0.2); for k in 0..2 { w.all[k].c = Caller::new(1, ["Ada", "Bo"][k], 0, f[k].clone()) } let t = f[0][0].0; let there = move |w: &World, k: usize| w.all[k].c.word.as_ref().and_then(|x| x.here.first().copied()); w.until("they see each other", |w| there(w, 0) == Some((t, Where::Menu)) && there(w, 1) == Some((t, Where::Menu))); assert_eq!(there(&w, 2), None);
    w.all[0].c.ask(Ask::Invite(t)); w.until("no party yet", |w| w.all[0].c.refused == Some(No::NoParty)); w.all[0].c.ask(Ask::Open { name: "xx".into(), outfit: 0 }); w.all[0].c.ask(Ask::Invite(t)); w.until("invited", |w| w.all[1].c.word.as_ref().unwrap().asked.as_deref() == Some("Ada")); assert_eq!(there(&w, 1), Some((t, Where::Party(1)))); w.all[1].c.ask(Ask::Answer(true)); w.until("together", |w| w.party(0).is_some_and(|p| p.friends.len() == 2) && w.party(1).is_some()); w.until("in the same party", |w| [0, 1].iter().all(|k| matches!(there(w, *k), Some((x, Where::With(p))) if x == t && p != w.party(*k).unwrap().you)));
    w.all[1].c.ask(Ask::Leave); w.until("left", |w| w.party(1).is_none()); w.all[1].c.ask(Ask::Follow(t)); w.until("followed", |w| w.party(1).is_some());
    // a stranger cannot use a number that they do not hold, and one who was forgotten sees nothing
    w.all[2].c.ask(Ask::Follow(t)); w.until("a stranger is refused", |w| w.all[2].c.refused == Some(No::NotHere)); w.all[0].c.forget(t); w.until("forgotten", |w| there(w, 1).is_none() && there(w, 0).is_none());
}
/// Whatever the leader has chosen before he invites is what the party plays, on both screens and in the match.
#[test]
fn a_party_plays_what_its_leader_has_chosen() {
    for team in TeamSize::ALL {
        for build in [true, false] {
            let mut w = World::new(&["Ada", "Bo"], 0.2);
            let chosen = MatchMode { team, build };
            w.all[0].c.open("Ada".into(), 0, chosen);
            let plays = move |w: &World, k: usize, mode: MatchMode| w.party(k).is_some_and(|p| (p.mode, p.build) == (mode.team, mode.build));
            w.until("the choice", |w| plays(w, 0, chosen));
            let code = w.party(0).unwrap().code;
            w.all[1].c.ask(Ask::Join { code, name: "Bo".into(), outfit: 0 });
            // Solo grows with whoever joins
            let both = MatchMode { team: if team == TeamSize::Solo { TeamSize::Duo } else { team }, build };
            w.until("the same for both", |w| (0..2).all(|k| w.party(k).is_some_and(|p| p.friends.len() == 2) && plays(w, k, both)));
            assert!(w.all.iter().all(|o| o.c.refused.is_none()));
            if chosen != (MatchMode { team: TeamSize::Trio, build: false }) { continue }
            w.all[1].c.ask(Ask::Ready(true));
            w.until("ready", |w| w.party(0).unwrap().friends.iter().any(|f| f.ready));
            w.all[0].c.ask(Ask::Start);
            let start = std::time::Instant::now();
            while w.key(1).is_none() {
                assert!(start.elapsed().as_secs() < 90, "no match");
                w.tick();
                std::thread::sleep(std::time::Duration::from_millis(4));
            }
            assert_eq!(w.hall.rooms().next().unwrap().host.sim.mode(), chosen);
        }
    }
}
/// A leader who opens another party takes the choice there and leaves the old one as it is.
#[test]
fn the_choice_goes_to_the_new_party_only() {
    let mut w = World::new(&["Ada", "Bo"], 0.0);
    let (name, outfit) = (String::from("Ada"), 0);
    w.all[0].c.ask(Ask::Open { name: name.clone(), outfit });
    w.until("a party", |w| w.party(0).is_some());
    let code = w.party(0).unwrap().code;
    w.all[1].c.ask(Ask::Join { code, name: "Bo".into(), outfit });
    w.until("both", |w| w.party(1).is_some());
    // Ada leaves with a new party of her own; Bo is not in it
    w.all[0].c.open(name, outfit, MatchMode { team: TeamSize::Squad, build: false });
    w.until("her own", |w| w.party(0).is_some_and(|p| p.code != code && p.friends.len() == 1 && p.mode == TeamSize::Squad && !p.build));
    assert!(w.party(1).is_some_and(|p| p.code == code && p.build), "his is as it was");
}
#[test] fn a_lost_line_keeps_the_place_and_a_new_server_starts_clean() {
    let mut w = World::new(&["Ada", "Bo"], 0.1); w.together(); w.all[1].off = true; w.until("Bo is missing", |w| w.party(0).unwrap().friends.iter().any(|f| !f.here)); w.all[1].off = false; w.all[1].at = at(77); w.until("back from another address", |w| w.party(0).unwrap().friends.iter().all(|f| f.here)); assert_eq!(w.party(1).unwrap().friends.len(), 2);
    let (i, m) = isl(); w.hall = Hall::new(i, m, 1, Plan { actors: 12, skill: 0.5, ground: true }, Source::Test(Rng::new(90)), Source::Test(Rng::new(50))); w.way.clear(); w.until("alone on the new server", |w| (0..2).all(|k| w.all[k].c.word.is_some() && w.party(k).is_none())); w.together();
}
#[test] fn wrong_builds_and_crowds_are_refused() {
    let mut w = World::new(&["Ada"], 0.0); w.run(30); w.hall.packet(at(50), &Call { build: 2, session: 0, seen: 0, name: "Eve".into(), outfit: 0, level: 0, ask: None }.write()); assert!(w.hall.out.iter().any(|o| o.0 == at(50) && o.1 == [Tag::Refused as u8, 0])); w.hall.out.clear();
    for k in 0..500 { w.hall.packet(at(1000 + k), &Call { build: 1, session: 0, seen: 0, name: "Eve".into(), outfit: 0, level: 0, ask: None }.write()) } assert!(w.hall.people() <= 24, "{}", w.hall.people());
}
#[test] fn noise_is_harmless() {
    let mut w = World::new(&["Ada", "Bo"], 0.0); w.together(); let mut r = Rng::new(12); let mut read = 0; let good = [Call { build: 1, session: 0, seen: 3, name: "Eve".into(), outfit: 1, level: 0, ask: Some((1, Ask::Friends(vec![1, 2, 3]))) }.write(), hello(5, "Eve"), w.all[0].c.word.clone().unwrap().write()];
    for n in 0..300_000u32 { let mut p = good[r.below(3)].clone(); if n % 3 == 0 { p = (0..r.below(260)).map(|_| r.u32() as u8).collect(); if !p.is_empty() { p[0] = r.below(9) as u8 } } else { for _ in 0..1 + r.below(4) { let i = r.below(p.len()); p[i] ^= 1 << r.below(8) } if r.chance(0.2) { p.truncate(r.below(p.len())) } } read += (Call::read(&p).is_some() || Word::read(&p).is_some()) as u32; w.hall.packet(at(300 + r.below(40) as u16), &p); if n % 200 == 0 { w.tick() } w.hall.out.retain(|o| o.0.port() < 4100) }
    assert!(read > 1000, "{read}"); w.run(120); assert_eq!(w.party(0).unwrap().friends.len(), 2);
}
#[test] fn the_largest_word_fits() { let n = "\u{10400}".repeat(16); let n = clean_name(&n).unwrap(); assert_eq!(n.len(), 64); let f = Friend { name: n.clone(), outfit: 255, ready: true, here: true, level: 999 }; let w = Word { session: u64::MAX, number: u32::MAX, done: u32::MAX, no: Some(No::NotHere), tell: Tell::Party(Party { code: Code::from_random(7), mode: TeamSize::Squad, build: false, playing: true, leader: 3, you: 3, friends: vec![f; 4] }), go: Some(u64::MAX), asked: Some(n.clone()), wants: Some(3), meets: Some(n.clone()), here: vec![(u64::MAX, Where::Match); FRIENDS], bonds: vec![(u64::MAX, n); BONDS] }; let p = w.write(); assert!(p.len() <= MAX_PACKET, "{}", p.len()); assert_eq!(Word::read(&p), Some(w)) }

/// Writes to the party that this one is in.
fn say(w: &mut World, k: usize, line: &str) -> bool {
    let Some(code) = w.party(k).map(|p| p.code) else { return false };
    w.all[k].c.chat.say(code, line)
}

/// What this one can read now.
fn read(w: &World, k: usize) -> Vec<String> {
    let Some(party) = w.party(k) else { return vec![] };
    w.all[k].c.chat.lines(party.code).map(|l| format!("{}: {}", l.name, l.text)).collect()
}

#[test]
fn a_party_talks_over_a_bad_line() {
    let mut w = World::new(&["Ada", "Bo", "Cleo", "Dag"], 0.3);
    w.together();
    let early = w.all[0].c.chat.say(Code::from_random(77), "to a party that he is not in");
    assert!(!early);
    w.until("the chat is open for all", |w| (0..4).all(|k| w.all[k].c.chat.is_open(w.party(k).unwrap().code)));
    // everybody writes at the same time, as fast as the game lets them
    let mut written = 0;
    for turn in 0..240 {
        for k in 0..4 {
            if turn % 20 == 0 && say(&mut w, k, &format!("line {turn}")) {
                written += 1;
            }
        }
        w.tick();
    }
    assert!((20..=28).contains(&written), "{written}");
    w.until("everybody has every line", |w| (0..4).all(|k| read(w, k).len() == written));
    let first = read(&w, 0);
    assert!((1..4).all(|k| read(&w, k) == first), "the same order for all");
    let mut once = first.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), first.len(), "nothing twice");
    for name in ["Ada", "Bo", "Cleo", "Dag"] {
        let turns: Vec<u32> = first.iter().filter_map(|l| l.strip_prefix(&format!("{name}: line "))?.parse().ok()).collect();
        assert!(turns.len() >= 5 && turns.is_sorted(), "{name} in his own order: {turns:?}");
    }
    assert_eq!(w.all[2].c.chat.on_the_way().count(), 0);
    // and then it is quiet: two sides that thank each other for thanks would never stop
    w.run(120);
    w.hall.out.clear();
    let mut packets = 0;
    for _ in 0..240 {
        w.tick();
        packets += w.hall.out.iter().filter(|o| Tag::of(&o.1) == Some(Tag::Lines)).count();
    }
    assert_eq!(packets, 0);
}

#[test]
fn what_is_said_in_a_party_stays_there() {
    let mut w = World::new(&["Ada", "Bo", "Cleo"], 0.1);
    w.all[0].c.ask(Ask::Open { name: "xx".into(), outfit: 0 });
    w.until("a party", |w| w.party(0).is_some());
    let code = w.party(0).unwrap().code;
    w.run(60);
    assert!(say(&mut w, 0, "nobody is here yet"));
    w.until("written", |w| read(w, 0).len() == 1);
    for k in 1..3 {
        w.all[k].c.ask(Ask::Join { code, name: "xx".into(), outfit: 0 });
    }
    w.until("everybody", |w| (0..3).all(|k| w.party(k).is_some_and(|p| p.friends.len() == 3)));
    w.run(120);
    assert!(read(&w, 1).is_empty(), "who comes later does not see what was said before");
    assert!(say(&mut w, 1, "hello"));
    w.until("heard", |w| read(w, 0).len() == 2 && read(w, 2).len() == 1);
    // a line that is written in the moment of leaving does not turn up in the next party
    w.all[1].c.ask(Ask::Leave);
    w.until("left", |w| w.party(1).is_none());
    assert!(read(&w, 1).is_empty());
    w.all[1].c.chat.say(code, "this belongs to the old party");
    w.all[1].c.ask(Ask::Open { name: "xx".into(), outfit: 0 });
    w.until("a party of his own", |w| w.party(1).is_some());
    w.run(240);
    assert!(read(&w, 1).is_empty() && read(&w, 0).len() == 2 && read(&w, 2).len() == 1, "{:?}", read(&w, 1));
    // whoever loses the line for a while gets what he has missed
    w.all[2].off = true;
    assert!(say(&mut w, 0, "where is Cleo?"));
    w.run(120);
    w.all[2].off = false;
    w.until("caught up", |w| read(w, 2).last().is_some_and(|l| l == "Ada: where is Cleo?"));
}

#[test]
fn nobody_floods_the_party_and_no_noise_gets_in() {
    use pal_net::chat::{Lines, Talk};
    let mut w = World::new(&["Ada", "Bo"], 0.0);
    w.together();
    w.run(60);
    // a changed game that ignores the limit: 24 lines a second for ten seconds
    let session = w.all[1].c.word.as_ref().unwrap().session;
    let mut number = 0;
    for tick in 0..600 {
        if tick % 3 == 0 {
            number += 1;
            w.hall.packet(at(1), &Talk { session, turn: 1, seen: 0, say: Some((number, format!("spam {number}"))) }.write());
        }
        w.tick();
    }
    w.run(60);
    assert!(read(&w, 0).len() <= 14, "{}", read(&w, 0).len());
    // without the number of a player nothing is taken, whatever it looks like
    let before = read(&w, 0).len();
    w.hall.packet(at(1), &Talk { session: session ^ 1, turn: 1, seen: 0, say: Some((9999, "Eve".into())) }.write());
    let mut r = Rng::new(3);
    let good = [Talk { session: 5, turn: 1, seen: 3, say: Some((4, "hello there".into())) }.write(), Lines { code: Code::from_random(3), turn: 1, you: 1, done: 2, lines: vec![pal_net::chat::Line { id: 1, who: 2, name: "Eve".into(), text: "hi".into() }] }.write()];
    let mut understood = 0;
    for n in 0..300_000u32 {
        let mut p = good[r.below(2)].clone();
        for _ in 0..1 + r.below(4) {
            let i = r.below(p.len());
            p[i] ^= 1 << r.below(8);
        }
        if r.chance(0.2) {
            p.truncate(r.below(p.len()));
        }
        understood += (Talk::read(&p).is_some() || Lines::read(&p).is_some()) as u32;
        w.hall.packet(at(300), &p);
        if n % 1000 == 0 {
            w.tick();
        }
    }
    assert!(understood > 1000, "{understood}");
    w.run(60);
    assert_eq!(read(&w, 0).len(), before);
}

/// Friends without ever having been in one party: by the name and the code of the party the other one sits in.
#[test]
fn friends_by_name_and_code() {
    let mut w = World::new(&["Ada", "Bo", "Cleo"], 0.2);
    w.all[0].c.level = 41;
    for k in 0..2 {
        w.all[k].c.ask(Ask::Open { name: "xx".into(), outfit: 0 });
    }
    w.until("two parties", |w| w.party(0).is_some() && w.party(1).is_some());
    let code = w.party(0).unwrap().code;
    w.until("the level", |w| w.party(0).unwrap().friends[0].level == 41);
    // a wrong name and a wrong code get the same answer
    w.all[1].c.ask(Ask::Meet { code, name: "Eve".into() });
    w.until("nobody of this name", |w| w.all[1].c.refused == Some(No::Nobody));
    w.all[1].c.refused = None;
    w.all[1].c.ask(Ask::Meet { code: Code::from_random(3), name: "Ada".into() });
    w.until("nobody with this code", |w| w.all[1].c.refused == Some(No::Nobody));
    // the first one is sent away, the second one is welcome
    let meets = |w: &World| w.all[0].c.word.as_ref().and_then(|w| w.meets.clone());
    w.all[2].c.ask(Ask::Meet { code, name: "ada".into() });
    w.until("Cleo asks", |w| meets(w).as_deref() == Some("Cleo"));
    w.all[0].c.ask(Ask::Accept(false));
    w.until("no", |w| meets(w).is_none());
    w.all[1].c.ask(Ask::Meet { code, name: "Ada".into() });
    w.until("Bo asks", |w| meets(w).as_deref() == Some("Bo"));
    assert!(w.all[1].c.friends.is_empty());
    w.all[0].c.ask(Ask::Accept(true));
    w.until("friends", |w| (0..2).all(|k| w.all[k].c.friends.len() == 1));
    assert!(w.all[0].c.friends[0].1 == "Bo" && w.all[1].c.friends[0].1 == "Ada" && w.all[0].c.friends[0].0 == w.all[1].c.friends[0].0);
    assert!(w.all[2].c.friends.is_empty() && w.party(0).unwrap().friends.len() == 1);
    // whoever tries names one after the other has to wait
    for _ in 0..12 {
        w.all[2].c.ask(Ask::Meet { code, name: "Eve".into() });
    }
    w.until("too many", |w| w.all[2].c.refused == Some(No::TooManyTries));
}

#[test]
fn online_friend_by_name_without_a_party() {
    let mut w = World::new(&["Ada", "Bo", "Cara", "cara"], 0.2);
    w.until("all present", |w| w.all.iter().all(|a| a.c.word.is_some()));
    w.all[1].c.ask(Ask::AddName("CARA".into()));
    w.until("ambiguous", |w| w.all[1].c.refused == Some(No::Nobody));
    w.all[1].c.ask(Ask::AddName("aDa".into()));
    w.until("incoming", |w| w.all[0].c.word.as_ref().unwrap().meets.as_deref() == Some("Bo"));
    assert!(w.all.iter().all(|a| a.c.friends.is_empty()));
    w.all[0].c.ask(Ask::Accept(true));
    w.until("mutual presence", |w| (0..2).all(|k| w.all[k].c.word.as_ref().unwrap().here.len() == 1));
    assert_eq!(w.all[0].c.friends[0].0, w.all[1].c.friends[0].0);
    for _ in 0..10 {
        w.all[1].c.ask(Ask::AddName("Unknown".into()));
    }
    w.until("enforce shared limit", |w| w.all[1].c.refused == Some(No::TooManyTries));
}
