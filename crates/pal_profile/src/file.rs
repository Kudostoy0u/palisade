//! The file format: a header with the version, one `key value` line per fact, and a checksum. Readable, and every line stands alone, so a damaged file
//! still gives back most of what was in it. Upgrades are steps from one version to the next, see [`STEPS`].
use crate::{chits::{Bought, THINGS_MAX}, claims::Claim, commissions::*, log::*, quest_pool::*, quests::*, rules::*, unlocks::*};
use pal_core::{ItemKind, TeamSize, ITEM_KINDS};
use std::{fmt::Write, sync::Arc};

const HEAD: &str = "PALISADE SURVEY LOG";
/// Parsed lines in file order.
pub(crate) type Doc = Vec<(String, String)>;
/// `STEPS[i]` turns a version `i + 1` document into version `i + 2`. To change the format: append a step, never edit an old one, and add a test with a real old file.
/// New keys need no step: a missing key reads as its default.
pub(crate) const STEPS: &[fn(&mut Doc)] = &[shop_opens];
/// 1 to 2: chits. Remembers how many marks there were before, because those are paid only once and only in part. Version 1 throws away lines it does not know
/// from its own files but keeps those of a newer one, hence the new number. The line may be there already: version 1 once saved a file of version 2.
fn shop_opens(d: &mut Doc) { if !d.iter().any(|x| x.0 == "chits_since") { let marks = d.iter().rev().find(|x| x.0 == "marks").map_or("0".into(), |x| x.1.clone()); d.push(("chits_since".into(), marks)) } }
pub const VERSION: u32 = STEPS.len() as u32 + 1;

/// How a text was read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Health { Good, /// written by a later version of the game; whole
    Newer(u32), Damaged }

fn fnv(b: &[u8]) -> u64 { b.iter().fold(0xcbf2_9ce4_8422_2325, |h, c| (h ^ *c as u64).wrapping_mul(0x100_0000_01b3)) }
/// Names go into `|`-separated lines.
pub(crate) fn clean(s: &str) -> String { s.split(|c: char| c == '|' || c.is_control() || c.is_whitespace()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").chars().take(80).collect() }

pub(crate) fn encode(p: &Profile) -> String {
    let mut o = String::with_capacity(6144); let _ = writeln!(o, "{HEAD} {VERSION}");
    let mut kv = |k: &str, v: &dyn std::fmt::Display| { let _ = writeln!(o, "{k} {v}"); };
    kv("seed", &p.seed); kv("marks", &p.marks); kv("rank", &p.rank_floor); kv("matches", &p.matches); kv("wins", &p.wins); kv("secs", &p.secs); kv("shots", &p.shots); kv("hits", &p.hits);
    for m in Metric::ALL { if p.totals[m as usize] > 0 { kv(&format!("total.{}", m.key()), &p.totals[m as usize]) } }
    let b = &p.bests; for (k, v) in [("place", b.place), ("elims", b.elims), ("damage", b.damage), ("places", b.places), ("reach", b.reach), ("marks", b.marks), ("streak", b.streak), ("best_streak", b.best_streak)] { kv(&format!("best.{k}"), &v) }
    for c in &p.charted { kv("charted", &clean(c)) }
    kv("draws", &p.draws); kv("swap", &(p.swap_left as u8)); for r in &p.recent { kv("recent", r) }
    for s in &p.slots { kv("open", &format!("{}|{}|{}|{}", s.def.id, s.progress, s.place.as_deref().map(clean).unwrap_or_default(), s.age)) }
    for u in &p.earned { kv("unlock", &u.id) } for u in &p.unseen { kv("unseen", &u.id) } for u in p.loadout.all() { kv("wear", &u.id) }
    for r in &p.results {
        kv("result", &format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}{}", r.when, r.place, r.players, r.secs, r.elims, r.damage, r.places, r.lockers, r.pieces, r.shots, r.hits, r.marks, r.outfit, r.ending.key(), clean(&r.landed), clean(&r.by), clean(&r.with), team_and_mode(r)))
    }
    // the match under way, so that a crash costs minutes and not the match
    if let Some(l) = p.live.as_ref().filter(|l| l.counted) {
        kv("now", &format!("{}|{}|{}|{}|{}|{}{}", l.info.when, l.info.players, l.info.outfit, l.secs as u32, l.reach, l.info.ground_start as u8, team_field(l.team))); if l.no_build { kv("now_no_build", &1) } for m in Metric::ALL { if l.n[m as usize] > 0 { kv(&format!("now.{}", m.key()), &l.n[m as usize]) } }
        for c in &l.charted { kv("now_charted", &clean(c)) } if let Some(x) = &l.landed { kv("now_landed", &clean(x)) }
    }
    kv("chits_since", &p.purse.since); for b in &p.purse.bought { kv("own", &format!("{}|{}|{}", clean(&b.id), b.price, b.returnable as u8)) } for s in &p.purse.seen { kv("seen_ware", &clean(s)) }
    for c in &p.claims.list { kv("claim", &format!("{}|{}|{}", clean(&c.quest), c.chits, c.ware.as_deref().map_or("-".into(), clean))) }
    if p.claims.folded > 0 { kv("claimed_chits", &p.claims.folded) } if let Some(d) = p.claims.closed { kv("claims_closed", &d) }
    let guns = |n: &[u32; ITEM_KINDS]| ItemKind::ALL.iter().zip(n).filter(|x| *x.1 > 0).map(|(k, n)| format!("{k:?}|{n}")).collect::<Vec<_>>();
    for v in guns(&p.guns) { kv("gun", &v) } if let Some(l) = p.live.as_ref().filter(|l| l.counted) { for v in guns(&l.guns) { kv("gun_now", &v) } }
    let q = &p.quests; if let Some(n) = q.day { kv("quest_day", &write_dated(n, &q.daily)); if q.stand_ins.iter().any(|o| o.done > 0) { kv("quest_day_stand_ins", &write_dated(n, &q.stand_ins)) } } if let Some(n) = q.week { kv("quest_week", &write_dated(n, &q.weekly)) }
    for (s, x) in STORY.iter().zip(&q.stories) { if x.chapter > 0 || x.done > 0 { kv("quest_story", &format!("{}|{}|{}", s.region, x.chapter, x.done)) } }
    if let Some(l) = p.live.as_ref().filter(|l| l.counted) { for i in 0..STORIES { if let Some(v) = write_regional(&l.regional, i) { kv("quest_now", &v) } } }
    for x in &p.extras { let _ = writeln!(o, "{x}"); }
    let sum = fnv(o.as_bytes()); let _ = writeln!(o, "sum {sum:016x}"); o
}
/// Reads anything. Never panics. None if there is no trace of a log in it (empty, zeros, some other file).
pub(crate) fn decode(bytes: &[u8]) -> Option<(Profile, Health)> { decode_with(bytes, STEPS) }
pub(crate) fn decode_with(bytes: &[u8], steps: &[fn(&mut Doc)]) -> Option<(Profile, Health)> {
    let text = String::from_utf8_lossy(bytes); let mine = steps.len() as u32 + 1;
    let version = text.lines().next().and_then(|l| l.strip_prefix(HEAD)).and_then(|v| v.trim().parse::<u32>().ok()).filter(|v| *v > 0);
    let whole = match (version, text.rfind("\nsum ")) { (Some(_), Some(i)) => { let rest = &text[i + 5..]; rest.len() == 17 && rest.ends_with('\n') && u64::from_str_radix(rest.trim_end(), 16).ok() == Some(fnv(&text.as_bytes()[..i + 1])) } _ => false };
    let mut doc: Doc = text.lines().skip(version.is_some() as usize).filter(|l| !l.starts_with("sum ") && !l.contains('\u{fffd}')).filter_map(|l| l.split_once(' ')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    if let Some(v) = version { for s in steps.iter().skip(v as usize - 1) { s(&mut doc) } }
    let (p, known) = read(&doc, version.is_some_and(|v| v > mine) && whole); if known == 0 { return None }
    Some((p, if !whole { Health::Damaged } else { match version { Some(v) if v > mine => Health::Newer(v), _ => Health::Good } }))
}
/// A match alone writes nothing: its line looks as it did before there were teams, and lines without the field are matches alone.
/// A game from before No Build reads the team and passes over the rest.
fn team_and_mode(r: &MatchResult) -> String { if r.no_build { format!("|{}|1", r.team as u8) } else { team_field(r.team) } }
fn team_field(t: TeamSize) -> String { if t == TeamSize::Solo { String::new() } else { format!("|{}", t as u8) } }
fn team(s: Option<&&str>) -> TeamSize { s.and_then(|s| num::<usize>(s)).and_then(|i| TeamSize::ALL.get(i).copied()).unwrap_or_default() }
fn num<T: std::str::FromStr>(s: &str) -> Option<T> { s.trim().parse().ok() }
/// Lifetime counters stop here, so sums can never overflow whatever a file says.
const TOP: u64 = 1 << 48;
/// Returns the profile and how many lines made sense. Unknown keys are kept for writing back only from a whole file of a newer version.
fn read(doc: &Doc, keep: bool) -> (Profile, usize) {
    let mut p = Profile::blank(0); let mut known = 0; let mut live: Option<Live> = None; let mut wear = vec![];
    for (k, v) in doc {
        let big = |x: &mut u64| num::<u64>(v).map(|n| *x = n.min(TOP)); let small = |x: &mut u32| num::<u32>(v).map(|n| *x = n);
        let ok: Option<()> = match k.as_str() {
            "seed" => num(v).map(|n| p.seed = n), "marks" => big(&mut p.marks), "rank" => num::<u32>(v).map(|n| p.rank_floor = n.clamp(1, RANKS)), "matches" => small(&mut p.matches), "wins" => small(&mut p.wins), "secs" => big(&mut p.secs), "shots" => big(&mut p.shots), "hits" => big(&mut p.hits),
            "charted" => name(v).map(|n| if !p.charted.contains(&n) && p.charted.len() < 256 { p.charted.push(n) }),
            "draws" => small(&mut p.draws), "swap" => num::<u8>(v).map(|n| p.swap_left = n != 0), "recent" => commission(v).map(|c| if p.recent.len() < 8 { p.recent.push(c.id.into()) }),
            "open" => slot(v).map(|s| if p.slots.len() < SLOTS && !p.slots.iter().any(|o| o.def.id == s.def.id) { p.slots.push(s) }),
            "unlock" => unlock(v).map(|u| if !p.earned.contains(&u) { p.earned.push(u) }), "unseen" => unlock(v).map(|u| if !p.unseen.contains(&u) { p.unseen.push(u) }), "chits_since" => big(&mut p.purse.since), "own" => bought(v).map(|b| if p.purse.bought.len() < THINGS_MAX && !p.has_bought(&b.id) { p.purse.bought.push(b) }),
            "seen_ware" => name(v).map(|n| if p.purse.seen.len() < THINGS_MAX && !p.has_seen(&n) { p.purse.seen.push(n) }), "wear" => crate::stock::finish(v).map(|u| wear.push(u)),
            "claim" => claim(v).map(|c| if p.claims.list.len() < THINGS_MAX && !p.claims.has_quest(&c.quest) { p.claims.list.push(c) }), "claimed_chits" => big(&mut p.claims.folded), "claims_closed" => num(v).map(|d| p.claims.closed = Some(d)),
            "gun" => gun(v).map(|(i, n)| p.guns[i] = n), "gun_now" => live.as_mut().zip(gun(v)).map(|(l, (i, n))| l.guns[i] = n.min(200)),
            "quest_day" => read_dated(v, &[&DAILY, &FIRST], DAY_QUESTS).map(|(n, o)| (p.quests.day, p.quests.daily) = (Some(n), o)), "quest_week" => read_dated(v, &[&WEEKLY], WEEK_QUESTS).map(|(n, o)| (p.quests.week, p.quests.weekly) = (Some(n), o)),
            // the line stands behind the one of the day it belongs to
            "quest_day_stand_ins" => read_dated(v, &[&DAILY, &FIRST_STAND_IN], DAY_QUESTS).map(|(n, mut o)| { o.retain(|o| !is_for_builders(o.quest.metric)); if p.quests.day == Some(n) { p.quests.stand_ins = o } }),
            "now_no_build" => live.as_mut().map(|l| l.no_build = true),
            "quest_story" => story(v).map(|(i, s)| p.quests.stories[i] = s), "quest_now" => live.as_mut().and_then(|l| read_regional(v, &mut l.regional)),
            "result" => result(v).map(|r| if p.results.len() < HISTORY { p.results.push_back(r) }),
            "now" => now(v).map(|l| live = Some(l)), "now_landed" => name(v).and_then(|n| live.as_mut().map(|l| l.landed = Some(n))),
            "now_charted" => name(v).and_then(|n| live.as_mut().map(|l| if l.charted.len() < 64 && !l.charted.contains(&n) { l.charted.push(n) })),
            _ => if let Some(m) = k.strip_prefix("total.").and_then(metric) { big(&mut p.totals[m as usize]) } else if let Some(m) = k.strip_prefix("now.").and_then(metric) { live.as_mut().and_then(|l| small(&mut l.n[m as usize]).map(|_| l.n[m as usize] = l.n[m as usize].min(1_000_000))) }
                else if let Some(b) = k.strip_prefix("best.") { let q = &mut p.bests; match b { "place" => small(&mut q.place), "elims" => small(&mut q.elims), "damage" => small(&mut q.damage), "places" => small(&mut q.places), "reach" => small(&mut q.reach), "marks" => small(&mut q.marks), "streak" => small(&mut q.streak), "best_streak" => small(&mut q.best_streak), _ => None } } else { None },
        };
        if ok.is_some() { known += 1 } else if keep && p.extras.len() < 500 { p.extras.push(format!("{k} {v}")) }
    }
    // Things that must agree with each other whatever the file said.
    p.matches = p.matches.min(u32::MAX / 2).max(p.results.len() as u32); p.wins = p.wins.min(p.matches); p.hits = p.hits.min(p.shots); p.bests.streak = p.bests.streak.min(p.wins); p.bests.best_streak = p.bests.best_streak.min(p.wins).max(p.bests.streak);
    p.purse.since = p.purse.since.min(p.marks); p.promote(); let earned = p.earned.clone(); p.unseen.retain(|u| earned.contains(u)); p.refill();
    for u in wear { if p.has(u.id) { if let Some(s) = p.loadout.slot(u.kind, u.outfit.unwrap_or(0)) { *s = Some(u) } } }
    if let Some(mut l) = live { l.n[Metric::Places as usize] = l.charted.len() as u32; l.n[Metric::NewPlaces as usize] = l.charted.iter().filter(|c| !p.charted.contains(c)).count() as u32; l.n[Metric::Circles as usize] = l.n[Metric::Circles as usize].min(8); p.live = Some(l) }
    (p, known)
}
/// A thing this version does not know stays paid for.
fn bought(v: &str) -> Option<Bought> { let mut f = v.split('|'); Some(Bought { id: name(f.next()?)?, price: num(f.next()?)?, returnable: num::<u8>(f.next()?)? != 0 }) }
/// `quest|chits|thing`, `-` for no thing.
fn claim(v: &str) -> Option<Claim> { let mut f = v.split('|'); Some(Claim { quest: name(f.next()?)?, chits: num(f.next()?)?, ware: name(f.next()?).filter(|w| &**w != "-") }) }
/// `<name of the item>|<eliminations>`; an item this version does not know is dropped.
fn gun(v: &str) -> Option<(usize, u32)> { let (k, n) = v.split_once('|')?; Some((ItemKind::ALL.iter().position(|x| format!("{x:?}") == k.trim())?, num(n)?)) }
fn story(v: &str) -> Option<(usize, StoryState)> { let mut f = v.split('|'); let i = story_index(f.next()?.trim())?; Some((i, StoryState::new(&STORY[i], num(f.next()?)?, num(f.next()?)?))) }
fn metric(k: &str) -> Option<Metric> { Metric::ALL.into_iter().find(|m| m.key() == k) }
fn name(v: &str) -> Option<Arc<str>> { let c = clean(v); (!c.is_empty()).then(|| c.into()) }
fn slot(v: &str) -> Option<Slot> {
    let mut f = v.split('|'); let def = commission(f.next()?)?; let progress = num(f.next()?)?; let place = f.next().and_then(name); let age = f.next().and_then(num::<u32>).unwrap_or(0).min(STALE);
    // a finished commission is never stored; a full one means a bad line
    if progress >= def.target || (def.metric == Metric::NamedPlace) != place.is_some() { return None } Some(Slot { age, ..Slot::new(def, progress, place) })
}
fn result(v: &str) -> Option<MatchResult> {
    let f: Vec<&str> = v.split('|').collect(); let n = |i: usize| f.get(i).and_then(|s| num::<u32>(s)); let t = |i: usize| f.get(i).map(|s| clean(s)).unwrap_or_default();
    Some(MatchResult { when: num(f.first()?)?, place: n(1)?, players: n(2)?, secs: n(3)?, elims: n(4)?, damage: n(5)?, places: n(6)?, lockers: n(7)?, pieces: n(8)?, shots: n(9)?, hits: n(10)?, marks: n(11)?, outfit: n(12)? as u8, ending: Fate::from_key(f.get(13)?), landed: t(14), by: t(15), with: t(16), team: team(f.get(17)), no_build: f.get(18).is_some_and(|s| s.trim() == "1") })
}
fn now(v: &str) -> Option<Live> {
    let f: Vec<&str> = v.split('|').collect(); let n = |i: usize| f.get(i).and_then(|s| num::<u32>(s));
    let mut l = Live::new(MatchInfo { local: 0, when: num(f.first()?)?, players: n(1)?.min(1000), outfit: n(2)? as u8, ground_start: n(5)? != 0 }); l.counted = true; l.secs = n(3)?.min(7200) as f32; l.reach = n(4)?.min(5000); l.team = team(f.get(6)); Some(l)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn played() -> Profile {
        let mut p = Profile::new(7); p.marks = 900; p.matches = 3; p.charted = vec!["Port Ballast".into()]; p.results.push_front(MatchResult { when: 5, place: 4, players: 50, marks: 300, landed: "Port Ballast".into(), by: "Tansy".into(), ..Default::default() }); p.promote(); p
    }
    #[test] fn upgrade_steps_run_in_order_and_only_when_needed() {
        // a pretend future: version 2 renamed "marks" to "points", version 3 counts them in tens
        fn two(d: &mut Doc) { for x in d.iter_mut() { if x.0 == "marks" { x.0 = "points".into() } } }
        fn three(d: &mut Doc) { for x in d.iter_mut() { if x.0 == "points" { x.0 = "marks".into(); x.1 += "0" } } }
        let old = resum(&encode(&played()).replacen(&format!("LOG {VERSION}"), "LOG 1", 1)); let (p, h) = decode_with(old.as_bytes(), &[two, three]).unwrap(); assert_eq!((p.marks, h), (9000, Health::Good));
        let as_v3 = resum(&old.replacen("LOG 1", "LOG 3", 1)); let (p, h) = decode_with(as_v3.as_bytes(), &[two, three]).unwrap(); assert_eq!((p.marks, h), (900, Health::Good));
    }
    #[test] fn newer_files_keep_what_we_do_not_know() {
        let t = encode(&played()).replacen(&format!("LOG {VERSION}"), "LOG 9", 1).replacen("wins 0\n", "wins 0\nmedal.brass 4\nunlock pack.not_yet_invented\n", 1); let (p, h) = decode(resum(&t).as_bytes()).unwrap(); assert_eq!(h, Health::Newer(9)); assert_eq!(p.marks, 900);
        let again = encode(&p); assert!(again.contains("medal.brass 4\n") && again.contains("unlock pack.not_yet_invented\n"));
    }
    #[test] fn a_file_with_missing_keys_reads_with_defaults() { let (p, h) = decode(resum("PALISADE SURVEY LOG 1\nseed 3\nmarks 130\nsum x\n").as_bytes()).unwrap(); assert_eq!(h, Health::Good); assert_eq!(p.rank().rank, 2); assert_eq!(p.slots.len(), SLOTS); assert!(p.has(UNLOCKS[0].id)); }
    #[test] fn the_team_size_is_a_field_at_the_end_that_old_files_lack() {
        let alone = encode(&played()); assert!(alone.contains("|Port Ballast|Tansy|\n"), "a match alone is written as ever"); assert_eq!(decode(alone.as_bytes()).unwrap().0.results[0].team, TeamSize::Solo);
        let mut p = played(); p.results[0].team = TeamSize::Trio; let mut l = Live::new(MatchInfo { players: 48, ..Default::default() }); (l.counted, l.team) = (true, TeamSize::Squad); p.live = Some(l); let (q, h) = decode(encode(&p).as_bytes()).unwrap();
        assert_eq!((h, q.results[0].team, q.live.as_ref().map(|l| l.team)), (Health::Good, TeamSize::Trio, Some(TeamSize::Squad))); let odd = encode(&p).replace("|Tansy||2", "|Tansy||77"); assert_eq!(decode(resum(&odd).as_bytes()).unwrap().0.results[0].team, TeamSize::Solo);
    }
    fn resum(t: &str) -> String { let i = t.rfind("\nsum ").unwrap() + 1; format!("{}sum {:016x}\n", &t[..i], fnv(&t.as_bytes()[..i])) }
}
