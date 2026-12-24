//! New `ItemKind`s must not change what a log on disk means. The text below was written by the build of 23 December with 22 kinds.
use pal_core::*;
use pal_profile::*;
use std::fs;
const LOG: &str = "PALISADE SURVEY LOG 1
seed 77
marks 1471
rank 3
matches 3
wins 0
secs 117
shots 60
hits 21
total.places 6
total.new_places 2
total.landings 3
total.lockers 3
total.elims 9
total.far_elims 9
total.circles 6
total.heals 3
total.cells 3
total.minutes 3
total.halves 3
total.tens 3
best.place 7
best.elims 3
best.damage 0
best.places 2
best.reach 300
best.marks 597
best.streak 0
best.best_streak 0
charted Port Ballast
charted Glasswort Co-op
draws 5
swap 1
recent cells
recent timber
recent circles
recent ramps
recent out_three
open cells|3||3
open out_three|0||0
open ramps|0||1
unlock glider.harbour
unlock stake.mustard
unseen glider.harbour
unseen stake.mustard
result 1766500000|7|50|39|3|0|2|1|0|20|7|377|2|left|Port Ballast|Ode|Sandpiper SMG
result 1766500000|8|50|39|3|0|2|1|0|20|7|497|2|left|Port Ballast|Ode|Sandpiper SMG
result 1766500000|9|50|39|3|0|2|1|0|20|7|597|2|left|Port Ballast|Ode|Sandpiper SMG
sum 41c0b72572d02fc0
";
#[test] fn a_log_from_before_the_new_kinds_loads_whole() {
    let dir = std::env::temp_dir().join(format!("pal_profile_kinds_{}", std::process::id())); let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap(); fs::write(dir.join("survey.log"), LOG).unwrap();
    let mut o = Store::open(&dir, 1); assert_eq!(o.note, Note::Loaded); assert!(o.recovered.is_none()); assert_eq!((o.profile.marks(), o.profile.matches()), (1471, 3));
    let r: Vec<_> = o.profile.results().map(|r| (r.place, r.elims, r.marks)).collect(); assert_eq!(r, [(7, 3, 377), (8, 3, 497), (9, 3, 597)]); assert_eq!((o.profile.total(Metric::Elims), o.profile.total(Metric::Lockers)), (9, 3)); assert!(o.profile.stat_rows().iter().any(|r| r.1 == "7th"), "best finish");
    // and a match in which every kind there is turns up is counted, saved and read back whole
    o.profile.begin(MatchInfo { local: 0, players: 50, outfit: 2, when: 1_766_500_000, ground_start: true });
    for k in ItemKind::ALL { for e in [GameEvent::Pickup { actor: 0, item: k, rarity: Rarity::Epic, pos: Vec3::ZERO }, GameEvent::ConsumeEnd { actor: 0, item: k, pos: Vec3::ZERO }, GameEvent::Eliminated { actor: 3, by: Some(0), item: Some(k), pos: Vec3::ZERO }] { o.profile.event(&e) } }
    // the program ends in the middle of it: the match is booked at the next start, on top of the three
    o.store.save(&o.profile).unwrap(); let again = Store::open(&dir, 1); assert_eq!(again.note, Note::Loaded); assert!(again.recovered.is_some()); assert_eq!(again.profile.matches(), 4); assert!(again.profile.marks() >= 1471, "{}", again.profile.marks()); let _ = fs::remove_dir_all(&dir);
}
