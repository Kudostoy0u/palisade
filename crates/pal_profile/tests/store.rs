//! Survives restarts, crashes, damage and other versions. Every test has its own folder under the system temp directory.
use pal_core::*;
use pal_profile::*;
use std::{fs, path::PathBuf};

struct Dir(PathBuf);
impl Dir { fn new(n: &str) -> Dir { let d = std::env::temp_dir().join(format!("pal_profile_{n}_{}", std::process::id())); let _ = fs::remove_dir_all(&d); Dir(d) }
    fn f(&self, n: &str) -> PathBuf { self.0.join(n) } fn names(&self) -> Vec<String> { let mut v: Vec<String> = fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect(); v.sort(); v } }
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
fn pois() -> Vec<Poi> { ["Port Ballast", "Glasswort Co-op"].iter().enumerate().map(|(i, n)| Poi { name: n.to_string(), pos: vec2(i as f32 * 300.0, 0.0), radius: 80.0, named: true }).collect() }
fn play_part(p: &mut Profile) { p.begin(MatchInfo { local: 0, players: 50, outfit: 2, when: 1_766_500_000, ground_start: false }); p.event(&GameEvent::TransportStart); p.event(&GameEvent::TransportJump { actor: 0, pos: Vec3::ZERO }); for i in 0..400 { p.tick(&LocalTick { dt: 0.1, pos: vec3(if i < 200 { 0.0 } else { 300.0 }, 0.0, 0.0), mode: MoveMode::Ground, circle: i / 150 }) } p.opened(Found::Locker); }
fn play(p: &mut Profile, place: u32) -> Ledger { play_part(p); p.finish(&MatchEnd { place, shots: 20, hits: 7, by: "Ode | \n the Second", with: "Sandpiper SMG" }).unwrap() }
fn same(a: &Profile, b: &Profile) { assert_eq!((a.marks(), a.matches(), a.rank(), a.commissions(), a.charted(), a.loadout(), a.bests(), a.stat_rows()), (b.marks(), b.matches(), b.rank(), b.commissions(), b.charted(), b.loadout(), b.bests(), b.stat_rows())); assert!(a.results().map(|r| (r.place, r.marks, r.when)).eq(b.results().map(|r| (r.place, r.marks, r.when)))) }
/// A folder with `n` saved matches; returns the last two states.
fn played(d: &Dir, n: u32) -> (Profile, Profile) { let mut o = Store::open(&d.0, 77); assert_eq!(o.note, Note::New); o.profile.set_places(&pois()); let mut before = o.profile.clone(); for i in 0..n { before = o.profile.clone(); play(&mut o.profile, 30 - i); if i == 1 { assert!(o.profile.equip("glider.harbour")) } o.store.save(&o.profile).unwrap(); } (before, o.profile) }
fn open(d: &Dir) -> Opened { let mut o = Store::open(&d.0, 1); o.profile.set_places(&pois()); o }

#[test] fn restart_keeps_everything() { let d = Dir::new("restart"); let (_, p) = played(&d, 25); let o = open(&d); assert_eq!(o.note, Note::Loaded); assert!(o.recovered.is_none()); same(&o.profile, &p); assert_eq!(o.profile.results().next().unwrap().by, "Ode the Second"); assert_eq!(d.names(), ["survey.bak", "survey.log"]);
    // and the commissions that come next are the same too
    let (mut a, mut b) = (o.profile, p); for _ in 0..10 { play(&mut a, 20); play(&mut b, 20); } same(&a, &b) }
#[test] fn damaged_file_falls_back_to_the_backup_and_is_kept() {
    for (k, harm) in [|b: &mut Vec<u8>| b.truncate(b.len() / 2), |b: &mut Vec<u8>| { let i = b.len() / 3; b[i] ^= 4 }, |b: &mut Vec<u8>| b.clear(), |b: &mut Vec<u8>| b.fill(0)].into_iter().enumerate() {
        let d = Dir::new(&format!("damaged{k}")); let (before, _) = played(&d, 4); let mut b = fs::read(d.f("survey.log")).unwrap(); harm(&mut b); fs::write(d.f("survey.log"), &b).unwrap();
        let mut o = open(&d); assert_eq!(o.note, Note::FromBackup); assert!(o.note.message().is_some()); same(&o.profile, &before); assert_eq!(fs::read(d.f("survey.damaged-1")).unwrap(), b);
        play(&mut o.profile, 9); o.store.save(&o.profile).unwrap(); let again = open(&d); assert_eq!(again.note, Note::Loaded); same(&again.profile, &o.profile) }
}
#[test] fn both_damaged_salvages_what_is_readable() {
    let d = Dir::new("both"); let (_, p) = played(&d, 6); for n in ["survey.log", "survey.bak"] { let t = fs::read_to_string(d.f(n)).unwrap().replacen("total.lockers", "tot\u{1}l.lockers", 1); fs::write(d.f(n), t).unwrap() }
    let o = open(&d); assert_eq!(o.note, Note::Salvaged); assert_eq!((o.profile.marks(), o.profile.matches(), o.profile.results().len()), (p.marks(), 6, 6)); assert_eq!(o.profile.total(Metric::Lockers), 0); assert!(d.names().contains(&"survey.damaged-2".to_string()));
}
#[test] fn nothing_readable_starts_over_but_keeps_the_files() { let d = Dir::new("garbage"); fs::create_dir_all(&d.0).unwrap(); fs::write(d.f("survey.log"), [0u8, 159, 146, 150, 10, 255]).unwrap(); let mut o = open(&d); assert_eq!(o.note, Note::StartedOver); assert_eq!(fs::read(d.f("survey.damaged-1")).unwrap().len(), 6); play(&mut o.profile, 3); o.store.save(&o.profile).unwrap(); assert_eq!(open(&d).note, Note::Loaded) }
#[test] fn a_crash_while_writing_never_costs_the_log() {
    let d = Dir::new("torn"); let (before, p) = played(&d, 3); let whole = fs::read(d.f("survey.log")).unwrap();
    // stopped while the temporary file was being written
    fs::write(d.f("survey.tmp-1"), &whole[..100]).unwrap(); let o = open(&d); assert_eq!(o.note, Note::Loaded); same(&o.profile, &p); drop(o);
    // the current file is gone, whatever the reason
    fs::remove_file(d.f("survey.log")).unwrap(); let o = open(&d); assert_eq!(o.note, Note::FromBackup); same(&o.profile, &before)
}
#[test] fn a_crash_in_a_match_pays_what_was_earned() {
    let d = Dir::new("mid"); let (_, mut p) = played(&d, 2); let mut o = open(&d); play_part(&mut p); assert!(p.take_dirty()); o.store.save_in_background(&p).unwrap(); drop(o); let marks = open_marks(&d);
    let o = open(&d); assert!(o.recovered.is_none(), "paid twice"); assert_eq!(o.profile.matches(), 3); assert_eq!(o.profile.marks(), marks); let r = o.profile.results().next().unwrap(); assert_eq!((r.ending, r.places, r.lockers, r.landed.as_str()), (Fate::Interrupted, 2, 1, "Port Ballast"));
    fn open_marks(d: &Dir) -> u64 { let before = 2; let o = open(d); let l = o.recovered.expect("the match under way"); assert!(l.lines.len() >= 4 && l.earned > 0); assert_eq!(l.lines.iter().find(|x| x.kind == LineKind::Placement).unwrap().to_string(), "Match cut short"); assert_eq!(o.profile.matches(), before + 1); o.profile.marks() }
}
#[test] fn a_newer_file_is_copied_before_we_write() {
    let d = Dir::new("newer"); let (_, p) = played(&d, 2); let t = fs::read_to_string(d.f("survey.log")).unwrap().replacen(&format!("LOG {VERSION}"), "LOG 7", 1); let i = t.rfind("\nsum ").unwrap() + 1; let t = t[..i].to_string() + "medal.brass 2\n"; let sum = t.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ c as u64).wrapping_mul(0x100_0000_01b3)); let t = format!("{t}sum {sum:016x}\n"); fs::write(d.f("survey.log"), &t).unwrap();
    let mut o = open(&d); assert_eq!(o.note, Note::Newer(7)); assert_eq!(o.profile.marks(), p.marks()); assert_eq!(fs::read_to_string(d.f("survey.v7")).unwrap(), t); play(&mut o.profile, 5); o.store.save(&o.profile).unwrap(); assert!(fs::read_to_string(d.f("survey.log")).unwrap().contains("medal.brass 2"));
}
#[test] fn an_unreadable_file_is_never_overwritten() { let d = Dir::new("locked"); fs::create_dir_all(d.f("survey.log")).unwrap(); let mut o = open(&d); assert!(matches!(o.note, Note::Unreadable(_))); play(&mut o.profile, 5); assert!(o.store.save(&o.profile).is_err()); assert!(d.f("survey.log").is_dir()) }
/// The file a released version 1 writes. Never edit it: when the format changes, this must still load through the upgrade steps.
#[test] fn version_one_fixture_loads() {
    let d = Dir::new("v1"); fs::create_dir_all(&d.0).unwrap(); let body = "PALISADE SURVEY LOG 1\nseed 77\nmarks 1200\nrank 3\nmatches 4\nwins 1\nsecs 2400\nshots 90\nhits 30\ntotal.places 6\ntotal.elims 5\nbest.place 1\nbest.elims 3\ncharted Port Ballast\ncharted Kerfwood\ndraws 5\nswap 1\nopen timber|120||1\nopen named_place|0|Glasswort Co-op|0\nunlock glider.harbour\nunlock stake.mustard\nunseen stake.mustard\nwear glider.harbour\nresult 1766500000|1|50|900|3|412|3|4|22|40|14|620|2|won|Port Ballast||\n";
    let sum = body.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ c as u64).wrapping_mul(0x100_0000_01b3)); fs::write(d.f("survey.log"), format!("{body}sum {sum:016x}\n")).unwrap(); let o = open(&d); assert_eq!(o.note, Note::Loaded);
    let p = &o.profile; assert_eq!((p.marks(), p.matches(), p.wins(), p.rank().rank, p.charted().len(), p.total(Metric::Places)), (1200, 4, 1, 3, 2, 6)); assert_eq!(p.loadout().glider.unwrap().id, "glider.harbour"); assert_eq!(p.unseen().len(), 1); let c = p.commissions(); assert_eq!((c[0].progress, c[1].title.to_string()), (120, "Visit Glasswort Co-op".to_string())); assert_eq!(p.results().next().unwrap().ending, Fate::Won);
}
/// Any bytes at all: no panic, and never a log that breaks later calls.
#[test] fn fuzz() {
    let d = Dir::new("fuzz"); played(&d, 5); let good = fs::read(d.f("survey.log")).unwrap(); let mut r = math::Rng::new(9); let f = Dir::new("fuzz_in"); fs::create_dir_all(&f.0).unwrap();
    for i in 0..600 { let mut b = good.clone(); for _ in 0..1 + r.below(12) { let k = r.below(b.len().max(1)); match r.below(5) { 0 => b.truncate(k), 1 => if let Some(x) = b.get_mut(k) { *x = r.u32() as u8 }, 2 => { let n = b.len().min(k + r.below(200)); b.drain(k.min(n)..n); } 3 => { let at = k.min(b.len()); for c in b"99999999999999999999" { b.insert(at, *c) } } _ => { let n = b.len().min(k + 60); let s = b[k.min(n)..n].to_vec(); b.extend(s) } } }
        let _ = fs::remove_dir_all(&f.0); fs::create_dir_all(&f.0).unwrap(); fs::write(f.f("survey.log"), &b).unwrap(); let mut o = open(&f); play(&mut o.profile, 1 + i % 50); assert_eq!(o.profile.commissions().len(), 3); o.profile.stat_rows(); o.store.save(&o.profile).unwrap(); let p = o.profile.clone(); drop(o); let o = open(&f); assert_eq!(o.note, Note::Loaded); assert_eq!(o.profile.marks(), p.marks()) }
}
