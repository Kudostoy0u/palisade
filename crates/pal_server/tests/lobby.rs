//! Parties: invite, ready, start, leave, come back. Needs no island and no socket.
use pal_core::math::Rng;
use pal_net::{bits::{Reader, Writer}, lobby::*};
use pal_server::{lobby::Lobby, random::{random, Source}};

fn lobby() -> Lobby { Lobby::new(Source::Test(Rng::new(5)), 100) }
fn open(l: &mut Lobby, who: u32, name: &str) -> Code { l.ask(who, Ask::Open { name: name.into(), outfit: 1 }, 0).unwrap(); party(l, who).code }
fn join(l: &mut Lobby, who: u32, code: Code, name: &str) -> Result<(), No> { l.ask(who, Ask::Join { code, name: name.into(), outfit: 2 }, 0).map(|s| assert!(s.is_none())) }
fn party(l: &Lobby, who: u32) -> Party { match l.view(who) { Tell::Party(p) => p, o => panic!("{o:?}") } }

#[test] fn four_friends_start_together() {
    let mut l = lobby(); let c = open(&mut l, 1, "Ada"); assert_eq!(party(&l, 1).mode, TeamSize::Solo); join(&mut l, 2, c, "Bo").unwrap(); assert_eq!(party(&l, 1).mode, TeamSize::Duo); join(&mut l, 3, c, "Cy").unwrap(); assert_eq!(party(&l, 1).mode, TeamSize::Trio); join(&mut l, 4, c, "Di").unwrap();
    assert_eq!(join(&mut l, 5, c, "Ed"), Err(No::Full)); assert_eq!(party(&l, 4).mode, TeamSize::Squad); assert_eq!(party(&l, 4).you, 3); assert_eq!(l.ask(1, Ask::Mode(TeamSize::Duo), 0), Err(No::Full));
    assert_eq!(l.ask(2, Ask::Start, 0), Err(No::NotLeader)); assert_eq!(l.ask(1, Ask::Start, 0), Err(No::NotReady)); for w in 2..5 { l.ask(w, Ask::Ready(true), 0).unwrap(); }
    let s = l.ask(1, Ask::Start, 0).unwrap().unwrap(); assert_eq!(s.players.iter().map(|p| p.0).collect::<Vec<_>>(), [1, 2, 3, 4]); assert_eq!(s.mode, TeamSize::Squad); assert_eq!(l.ask(1, Ask::Start, 0), Err(No::Playing));
    l.finished(c); let p = party(&l, 1); assert!(!p.playing && p.friends.iter().all(|f| !f.ready) && p.friends.len() == 4);
}
#[test] fn the_lead_passes_on_and_places_are_kept_for_a_minute() {
    let mut l = lobby(); let c = open(&mut l, 1, "Ada"); join(&mut l, 2, c, "Bo").unwrap(); join(&mut l, 3, c, "Cy").unwrap(); l.lost(1, 100); l.tick(110); assert_eq!(party(&l, 2).leader, 0); assert!(!party(&l, 2).friends[0].here);
    l.tick(115); assert_eq!(party(&l, 2).leader, 1); assert!(l.back(1, 9)); assert_eq!(party(&l, 9).you, 0); assert_eq!(l.view(1), Tell::Alone); l.lost(9, 200); l.tick(259); assert_eq!(party(&l, 2).friends.len(), 3); l.tick(260); assert_eq!(party(&l, 2).friends.len(), 2); assert!(!l.back(9, 10));
    l.ask(2, Ask::Leave, 0).unwrap(); assert_eq!(party(&l, 3).leader, 0); assert_eq!(l.ask(3, Ask::Kick(0), 0), Err(No::NoParty)); l.ask(3, Ask::Leave, 0).unwrap(); assert_eq!(l.people(), 0); assert_eq!(join(&mut l, 4, c, "Di"), Err(No::NoSuchCode));
}
#[test] fn the_leader_switches_building_and_everybody_decides_anew() {
    let mut l = lobby(); let c = open(&mut l, 1, "Ada"); assert!(party(&l, 1).build); join(&mut l, 2, c, "Bo").unwrap(); l.ask(2, Ask::Ready(true), 0).unwrap();
    assert_eq!(l.ask(2, Ask::Build(false), 0), Err(No::NotLeader)); l.ask(1, Ask::Build(true), 0).unwrap(); assert!(party(&l, 1).friends[1].ready, "nothing has changed");
    l.ask(1, Ask::Build(false), 0).unwrap(); let p = party(&l, 2); assert!(!p.build && !p.friends[1].ready); assert_eq!(l.ask(1, Ask::Start, 0), Err(No::NotReady)); l.ask(2, Ask::Ready(true), 0).unwrap();
    let s = l.ask(1, Ask::Start, 0).unwrap().unwrap(); assert!(!s.build && s.mode == TeamSize::Duo); l.finished(c); assert!(!party(&l, 1).build, "the choice stays for the next match");
}
#[test] fn the_sizes_are_those_of_the_plan() { assert_eq!(TeamSize::ALL.map(|m| (m as u8, m.people())), [(0, 1), (1, 2), (2, 3), (3, 4)]); for n in 1..=4 { assert_eq!(TeamSize::for_people(n).people(), n) } assert_eq!((TeamSize::for_people(0), TeamSize::for_people(99)), (TeamSize::Solo, TeamSize::Squad)) }
#[test] fn somebody_absent_does_not_hold_up_the_start() { let mut l = lobby(); let c = open(&mut l, 1, "Ada"); join(&mut l, 2, c, "Bo").unwrap(); l.lost(2, 0); let s = l.ask(1, Ask::Start, 0).unwrap().unwrap(); assert_eq!(s.players.len(), 1) }
#[test] fn sent_away_by_the_leader_only() { let mut l = lobby(); let c = open(&mut l, 1, "Ada"); join(&mut l, 2, c, "Bo").unwrap(); assert_eq!(l.ask(2, Ask::Kick(0), 0), Err(No::NotLeader)); l.news.clear(); l.ask(1, Ask::Kick(1), 0).unwrap(); assert_eq!(l.view(2), Tell::Alone); assert!(l.news.contains(&2) && l.news.contains(&1)) }
#[test] fn codes_cannot_be_tried_out() {
    let mut l = lobby(); let c = open(&mut l, 1, "Ada"); let mut n = 0; for k in 0..50u64 { match join(&mut l, 2, Code::from_random(k), "Eve") { Err(No::NoSuchCode) => n += 1, Err(No::TooManyTries) => {} o => panic!("{o:?}") } } assert_eq!(n, 8);
    assert_eq!(join(&mut l, 2, c, "Eve"), Err(No::TooManyTries)); l.tick(60); l.ask(2, Ask::Join { code: c, name: "Eve".into(), outfit: 0 }, 60).unwrap();
}
#[test] fn codes_survive_being_typed() { for k in 0..2000u64 { let c = Code::from_random(k * 987_654_321_987); assert_eq!(Code::parse(&c.to_string()), Some(c)); assert_eq!(Code::parse(&format!(" {} ", c.to_string().to_lowercase().replace('-', " "))), Some(c)) } for s in ["", "ABC", "ABCDEFG", "ABC-DE0", "ABC\u{202e}DE", "ÄBCDEF"] { assert_eq!(Code::parse(s), None, "{s}") } }
#[test] fn the_system_gives_random_numbers() { let v: std::collections::BTreeSet<_> = (0..100).map(|_| random().unwrap()).collect(); assert_eq!(v.len(), 100) }

fn some(r: &mut Rng, l: &mut Lobby, who: u32) -> Ask { let name = ["Ada", "Bo", "x", "\u{202e}abc", "a very long name indeed"][r.below(5)].to_string(); let outfit = r.below(256) as u8;
    match r.below(9) { 0 => Ask::Open { name, outfit }, 1 | 2 => { let other = r.below(12) as u32; let code = match l.view(other) { Tell::Party(p) => p.code, _ => Code::from_random(r.u32() as u64) }; let _ = who; Ask::Join { code, name, outfit } } 3 => Ask::Leave, 4 => Ask::Ready(r.chance(0.7)), 5 => if r.chance(0.7) { Ask::Mode(TeamSize::ALL[r.below(4)]) } else { Ask::Build(r.chance(0.5)) }, 6 => Ask::Kick(r.below(4) as u8), 7 => Ask::Start, _ => Ask::Outfit(outfit) } }
#[test] fn a_leader_taken_for_lost_does_not_start_an_empty_match() {
    let mut l = lobby(); assert!(l.ask(1, Ask::Open { name: "Ada".into(), outfit: 0 }, 0).is_ok()); l.lost(1, 5); let s = l.ask(1, Ask::Start, 6).ok().flatten().expect("a start"); assert_eq!(s.players.len(), 1); let Tell::Party(p) = l.view(1) else { panic!("no party") }; assert!(p.friends[0].here && p.playing);
}
/// Anything at all, in any order: parties stay whole, and what is told survives the wire.
#[test] fn nothing_gets_out_of_step() {
    let mut l = lobby(); let mut r = Rng::new(3); let mut now = 0; let mut starts = 0; let mut playing: Vec<Code> = vec![];
    for step in 0..200_000 { let who = r.below(12) as u32; match r.below(30) { 0 => l.lost(who, now), 1 => { l.back(who, who); } 2 => { now += r.below(20) as u64; l.tick(now) } 3 => if !playing.is_empty() { let c = playing.swap_remove(r.below(playing.len())); l.finished(c) }, _ => { let a = some(&mut r, &mut l, who); if let Ok(Some(s)) = l.ask(who, a, now) { starts += 1; assert!(!s.players.is_empty() && s.players.len() <= s.mode.people()); playing.push(s.code) } } }
        l.news.clear(); for w in 0..12 { let t = l.view(w); if let Tell::Party(p) = &t { assert!(p.friends.len() <= p.mode.people().max(1), "step {step}: {p:?}"); assert!((p.leader as usize) < p.friends.len()); for f in &p.friends { assert_eq!(pal_net::clean_name(&f.name).as_deref(), Some(f.name.as_str())) } }
            if step % 50 == 0 { let mut b = Writer::new(); t.write(&mut b); let b = b.finish(); assert!(b.len() < 400); assert_eq!(Tell::read(&mut Reader::new(&b)), Some(t)) } } }
    assert!(starts > 1000, "{starts}");
}
#[test] fn broken_messages_are_harmless() {
    let mut r = Rng::new(8); let mut l = lobby(); let mut good = 0; for k in 0..2_000_000u32 { let n = r.below(40); let mut b: Vec<u8> = (0..n).map(|_| r.u32() as u8).collect(); if k % 2 == 0 { let mut w = Writer::new(); some(&mut r, &mut l, 1).write(&mut w); b = w.finish(); if !b.is_empty() { let i = r.below(b.len()); b[i] ^= 1 << r.below(8); b.truncate(r.below(b.len()) + 1) } }
        if let Some(a) = Ask::read(&mut Reader::new(&b)) { good += 1; let _ = l.ask(r.below(12) as u32, a, k as u64 / 1000); l.news.clear() } let _ = Tell::read(&mut Reader::new(&b)); } assert!(good > 10_000)
}
