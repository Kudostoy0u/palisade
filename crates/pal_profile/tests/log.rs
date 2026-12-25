//! The Survey Log as the app uses it.
use pal_core::*;
use pal_profile::*;
use GameEvent as E;

const ME: ActorId = 0;
fn pois() -> Vec<Poi> { ["Port Ballast", "Carillon", "Stiltmere", "Emberside", "Kerfwood", "Sluicegate"].iter().enumerate().map(|(i, n)| Poi { name: n.to_string(), pos: vec2(i as f32 * 300.0, 0.0), radius: 80.0, named: true }).chain([Poi { name: "hut".into(), pos: vec2(0.0, 500.0), radius: 50.0, named: false }]).collect() }
fn new(seed: u64) -> Profile { let mut p = Profile::new(seed); p.set_places(&pois()); p }
fn board(p: &mut Profile) { p.begin(MatchInfo { local: ME, players: 50, ..Default::default() }); p.event(&E::TransportStart); }
fn start(p: &mut Profile) { board(p); p.event(&E::TransportJump { actor: ME, pos: Vec3::ZERO }) }
fn stay(p: &mut Profile, x: f32, z: f32, secs: f32, circle: u32) { for _ in 0..(secs * 60.0) as u32 { p.tick(&LocalTick { dt: 1.0 / 60.0, pos: vec3(x, 4.0, z), mode: MoveMode::Ground, circle }) } }
fn elim(actor: ActorId, by: Option<ActorId>) -> E { E::Eliminated { actor, by, item: Some(ItemKind::Smg), pos: Vec3::ZERO } }
fn wall(actor: ActorId) -> E { E::PiecePlaced { actor, piece: 1, kind: PieceKind::Wall, res: Resource::Wood, pos: Vec3::ZERO } }
fn end(place: u32) -> MatchEnd<'static> { MatchEnd { place, ..Default::default() } }
fn count(l: &Ledger, k: LineKind) -> u32 { l.lines.iter().find(|x| x.kind == k).map_or(0, |x| x.n) }

#[test] fn worst_first_match_still_pays_three_lines_and_an_unlock() {
    for seed in 0..50 { let mut p = new(seed); start(&mut p); p.event(&elim(ME, Some(3))); let l = p.finish(&end(50)).unwrap(); assert!(l.lines.len() >= 3, "{:?}", l.lines); assert_eq!(l.unlocked.len(), 1); assert_eq!((l.before.rank, l.after.rank), (1, 2)); assert!(p.has(l.unlocked[0].id)); }
}
#[test] fn nothing_counts_before_the_jump_or_without_begin() {
    let mut p = new(1); for e in [wall(ME), elim(4, Some(ME))] { p.event(&e) } assert!(p.finish(&end(3)).is_none());
    p.begin(MatchInfo { local: ME, players: 50, ..Default::default() }); for _ in 0..40 { p.event(&wall(ME)) } p.opened(Found::Locker); stay(&mut p, 0.0, 0.0, 5.0, 0); assert!(p.finish(&end(50)).is_none()); // lobby
    board(&mut p); assert!(p.finish(&end(50)).is_none()); assert_eq!((p.matches(), p.marks()), (0, 0)); // quit aboard
    p.begin(MatchInfo { local: ME, players: 50, ..Default::default() }); for _ in 0..40 { p.event(&wall(ME)) } p.event(&E::TransportStart); p.event(&E::TransportJump { actor: ME, pos: Vec3::ZERO }); let l = p.finish(&end(20)).unwrap(); assert_eq!(l.result.pieces, 0);
}
#[test] fn bots_never_touch_the_log() {
    let run = |noise: bool| { let mut p = new(5); start(&mut p); for i in 0..600u32 { if noise { let b = 1 + i % 49; for e in [wall(b), elim(b, Some(b % 49 + 1)), E::Damage { target: b, by: Some(b % 49 + 1), amount: 30.0, head: true, shield: false, pos: Vec3::ZERO }, E::Shot { actor: b, item: ItemKind::Smg, muzzle: Vec3::ZERO, dir: Vec3::Z },
            E::HarvestHit { actor: b, pos: Vec3::ZERO, nrm: Vec3::Y, surface: Surface::Wood, res: Resource::Wood, amount: 9, crit: true }, E::EditConfirm { actor: b, pos: Vec3::ZERO }, E::ConsumeEnd { actor: b, item: ItemKind::Medkit, pos: Vec3::ZERO }, E::StormDamage { actor: b }, E::TransportJump { actor: b, pos: Vec3::ZERO }, E::ChestOpened { pos: Vec3::ZERO }] { p.event(&e) } }
        p.tick(&LocalTick { dt: 1.0 / 60.0, pos: vec3(10.0, 4.0, 0.0), mode: MoveMode::Ground, circle: 0 }) } p.event(&elim(ME, None)); let l = p.finish(&end(30)).unwrap(); (format!("{:?}", l.lines), format!("{:?}", l.result), p.marks()) };
    assert_eq!(run(true), run(false));
}
#[test] fn places_need_two_seconds_on_foot_and_pay_once() {
    let mut p = new(2); start(&mut p); stay(&mut p, 300.0, 0.0, 1.0, 0); stay(&mut p, 450.0, 0.0, 1.0, 0); stay(&mut p, 0.0, 500.0, 5.0, 0);
    for _ in 0..300 { p.tick(&LocalTick { dt: 1.0 / 60.0, pos: vec3(600.0, 90.0, 0.0), mode: MoveMode::Glide, circle: 0 }) } stay(&mut p, 0.0, 0.0, 3.0, 0); stay(&mut p, 450.0, 0.0, 1.0, 0); stay(&mut p, 0.0, 0.0, 3.0, 0);
    let l = p.finish(&end(9)).unwrap(); assert_eq!((count(&l, LineKind::Place), count(&l, LineKind::NewPlace)), (1, 1)); assert_eq!(p.charted().len(), 1); assert_eq!(l.lines.iter().find(|x| x.kind == LineKind::Place).unwrap().to_string(), "Visited Port Ballast"); assert_eq!(l.result.landed, "Carillon");
    start(&mut p); stay(&mut p, 0.0, 0.0, 3.0, 0); let l = p.finish(&end(9)).unwrap(); assert_eq!((count(&l, LineKind::Place), count(&l, LineKind::NewPlace)), (1, 0));
}
#[test] fn after_the_end_nothing_more_counts() {
    let mut p = new(3); start(&mut p); p.event(&elim(9, Some(ME))); p.event(&E::MatchWon { actor: ME }); for _ in 0..50 { p.event(&wall(ME)) } p.event(&elim(8, Some(ME))); stay(&mut p, 0.0, 0.0, 6.0, 8); let l = p.finish(&end(1)).unwrap();
    assert_eq!((l.result.ending, l.result.elims, l.result.pieces, l.result.places), (Fate::Won, 1, 0, 0)); assert_eq!((l.lines[0].to_string(), l.lines[1].to_string(), l.lines[1].marks), ("Last one standing".into(), "Eliminated 1 player".into(), 40)); assert_eq!(p.wins(), 1);
    // out, but the rocket lands: that one counts, building does not
    start(&mut p); p.event(&elim(ME, Some(4))); p.event(&elim(4, Some(ME))); p.event(&wall(ME)); stay(&mut p, 0.0, 0.0, 6.0, 5); let l = p.finish(&end(7)).unwrap(); assert_eq!((l.result.elims, l.result.pieces, l.result.places, count(&l, LineKind::Circle)), (1, 0, 0, 0)); assert_eq!(l.result.ending, Fate::Beaten);
}
#[test] fn endings_are_told_apart() {
    let mut p = new(3); let mut run = |v: &[E]| { start(&mut p); for e in v { p.event(e) } p.finish(&end(20)).unwrap().result.ending };
    let hurt = |by| E::Damage { target: ME, by, amount: 5.0, head: false, shield: false, pos: Vec3::ZERO };
    assert_eq!(run(&[E::StormDamage { actor: ME }, hurt(None), elim(ME, None)]), Fate::Squall); assert_eq!(run(&[E::StormDamage { actor: ME }, hurt(None), hurt(Some(2)), elim(ME, Some(2))]), Fate::Beaten); assert_eq!(run(&[hurt(None), elim(ME, None)]), Fate::Fall); assert_eq!(run(&[]), Fate::Left);
}
#[test] fn ledger_adds_up_and_matches_the_live_lines() {
    let mut p = new(11); start(&mut p); stay(&mut p, 0.0, 0.0, 3.0, 0); for _ in 0..13 { p.opened(Found::Locker) } p.opened(Found::SupplyCrate); for _ in 0..31 { p.event(&wall(ME)) } p.event(&elim(5, Some(ME))); stay(&mut p, 300.0, 0.0, 61.0, 2);
    let so_far = p.earned_so_far(); let l = p.finish(&end(12)).unwrap(); assert_eq!(l.earned, l.lines.iter().map(|x| x.marks).sum::<u32>()); assert_eq!(p.marks(), l.earned as u64); let late: u32 = l.lines.iter().filter(|x| x.kind == LineKind::Placement).map(|x| x.marks).sum(); assert_eq!(so_far + late, l.earned);
    assert_eq!((count(&l, LineKind::Locker), l.lines.iter().find(|x| x.kind == LineKind::Locker).unwrap().marks), (13, 10 * LOCKER)); assert_eq!(count(&l, LineKind::Circle), 2);
}
#[test] fn one_line_at_a_time_and_bursts_merge() {
    let mut p = new(4); start(&mut p); stay(&mut p, 450.0, 0.0, 3.0, 0); for _ in 0..4 { p.opened(Found::Locker) } assert_eq!(p.notice().unwrap().line.to_string(), "Opened 4 salvage lockers"); assert_eq!(p.notice().unwrap().line.marks, 4 * LOCKER);
    let mut hud = HudState::default(); p.fill_earned(&mut hud.earned); let e = hud.earned.clone().unwrap(); assert_eq!((e.text.as_str(), e.marks), ("Opened 4 salvage lockers", 48));
    for _ in 0..90 { p.event(&wall(ME)) } p.opened(Found::SupplyCrate); p.event(&elim(7, Some(ME))); let mut seen: Vec<String> = vec![]; for _ in 0..60 * 12 { p.tick(&LocalTick { dt: 1.0 / 60.0, pos: vec3(450.0, 4.0, 0.0), mode: MoveMode::Ground, circle: 0 }); p.fill_earned(&mut hud.earned); if let Some(e) = &hud.earned { assert!(e.age < NOTICE_SECS); if seen.last() != Some(&e.text) { seen.push(e.text.clone()) } } }
    assert!(seen.len() >= 4 && hud.earned.is_none(), "{seen:?}");
}
#[test] fn hud_view_shows_menu_and_result() {
    let mut p = new(4); let mut v = LogView::default(); p.fill_log(None, &mut v); assert!(v.lines.is_empty() && v.unlock.is_empty() && v.commissions.len() == 3); assert_eq!((v.have, v.gained, v.need, v.rank.as_str(), v.next_rank.as_str()), (0, 0, 120, "Level 1", "Harbour teal"));
    start(&mut p); stay(&mut p, 0.0, 0.0, 3.0, 0); let l = p.finish(&end(40)).unwrap(); p.fill_log(Some(&l), &mut v); assert_eq!(v.lines.iter().map(|x| x.marks).sum::<u32>(), v.gained); assert_eq!((v.have, v.need), (0, 120)); assert_eq!(v.unlock, "Glider canvas: Harbour teal");
    let s = l.rank_steps(); assert_eq!((s[0].from, s[0].to, s[0].need), (0, 120, 120)); assert_eq!(s.iter().map(|x| x.to - x.from).sum::<u32>(), l.earned); assert_eq!(s.last().unwrap().to, l.after.into); assert_eq!(s[0].unlock, v.unlock); assert_eq!((v.steps.len(), v.notes.len(), v.recent.len(), v.finishes.len()), (s.len(), 3, 1, UNLOCKS.len())); assert!(!v.stats.is_empty() && v.can_swap && v.stake.is_none());
    assert_eq!(v.recent[0], (40, 50, l.earned, "Port Ballast. Left early".to_string())); let on = |p: &Profile| { let mut v = LogView { notice: "kept".into(), ..Default::default() }; p.fill_log(None, &mut v); assert_eq!(v.notice, "kept"); (v.finishes[0].have, v.finishes[0].fresh, v.finishes[0].worn, v.finishes[1].have) };
    assert_eq!(on(&p), (true, true, false, false)); assert!(p.toggle_finish(0) && !p.toggle_finish(1) && !p.toggle_finish(99)); p.mark_seen(); assert_eq!(on(&p), (true, false, true, false)); assert!(p.toggle_finish(0)); assert_eq!(on(&p), (true, false, false, false));
}
#[test] fn commissions_are_deterministic_varied_and_drawable() {
    let ids = |seed| { let mut p = new(seed); let mut v = vec![]; for i in 0..60 { v.push(p.commissions().map(|c| c.title.to_string())); start(&mut p); if i % 3 == 0 { stay(&mut p, 300.0 * (i % 6) as f32, 0.0, 3.0, 3) } for _ in 0..30 { p.event(&wall(ME)) } p.opened(Found::Locker); p.finish(&end(20)).unwrap(); } v };
    let a = ids(42); assert_eq!(a, ids(42)); assert_ne!(a, ids(43)); for t in &a { assert!(t[0] != t[1] && t[1] != t[2] && t[0] != t[2], "{t:?}"); assert!(t.iter().all(|x| !x.contains("{}"))) }
    let mut all: Vec<_> = (0..40).flat_map(ids).flatten().collect(); all.sort(); all.dedup(); assert!(all.len() > 20, "only {} different", all.len());
    // no island known (places not told): still three, none about a place we cannot name
    let p = Profile::new(9); assert_eq!(p.commissions().len(), 3);
}
#[test] fn pool_is_well_formed() {
    assert!(POOL.len() >= 25); let mut ids: Vec<_> = POOL.iter().map(|c| c.id).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), POOL.len());
    for c in &POOL { assert!(c.target > 0 && (100..=160).contains(&c.marks) && c.title.len() < 48 && c.note.len() < 90 && !c.title.ends_with('.') && c.note.ends_with('.'), "{}", c.id); assert_eq!(c.title.contains("{}"), c.metric == Metric::NamedPlace); assert!(!(c.starter && c.gate.is_some())) }
    assert!(POOL.iter().filter(|c| c.starter).count() >= 9);
}
#[test] fn finished_commissions_pay_and_untouched_ones_are_replaced() {
    let mut done = 0; let mut p = new(8); for _ in 0..30 { let before = p.commissions(); start(&mut p); for i in 0..6 { stay(&mut p, 300.0 * i as f32, 0.0, 2.5, i as u32) } for _ in 0..30 { p.event(&wall(ME)) } for _ in 0..6 { p.opened(Found::Locker) } let l = p.finish(&end(5)).unwrap();
        let paid = l.lines.iter().filter(|x| x.kind == LineKind::Commission).count(); assert_eq!(paid, l.commissions.iter().filter(|c| c.done).count()); done += paid; for (a, b) in before.iter().zip(&l.commissions) { assert_eq!(a.title, b.title) } assert!(p.commissions().iter().all(|c| !c.done)); }
    assert!(done >= 10, "{done}");
    let mut p = new(8); let first = p.commissions().map(|c| c.title); for _ in 0..STALE { start(&mut p); p.finish(&end(50)); } for t in p.commissions().map(|c| c.title) { assert!(!first.contains(&t), "{t} is still there") }
}
#[test] fn set_aside_once_per_match() {
    let mut p = new(8); let t = p.commissions()[1].title.clone(); assert!(p.set_aside(1)); assert_ne!(p.commissions()[1].title, t); assert!(!p.set_aside(0)); start(&mut p); assert!(!p.can_set_aside()); p.finish(&end(30)); assert!(p.set_aside(0)); assert!(!p.set_aside(7));
}
#[test] fn ranks_and_unlocks_line_up() {
    assert_eq!(UNLOCKS.len() as u32, RANKS - 1); let mut ids: Vec<_> = UNLOCKS.iter().map(|u| u.id).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), UNLOCKS.len()); for o in 0..8 { assert_eq!(UNLOCKS.iter().filter(|u| u.outfit == Some(o)).count(), (o < 4) as usize, "only outfits that are in the game") } assert!(unlock("outfit.floe.ember").is_some_and(|u| !UNLOCKS.contains(u)));
    assert_eq!((rank_of(0), rank_of(119), rank_of(120), rank_of(u64::MAX)), (1, 1, 2, RANKS)); for r in 2..RANKS { assert!(rank_cost(r) >= rank_cost(r - 1)); assert_eq!(rank_of(rank_start(r)), r); assert_eq!(unlock_rank(unlock_at(r).unwrap()), r) }
    // every unlock can be worn once earned and only then; the top rank keeps counting
    let mut p = new(1); assert!(!p.equip(UNLOCKS[0].id)); let mut n = 0; while p.rank().rank < RANKS || p.rank().bars == 0 { start(&mut p); for i in 0..6 { stay(&mut p, 300.0 * i as f32, 0.0, 2.1, 7) } for i in 0..12 { p.event(&elim(i + 1, Some(ME))) } p.event(&E::MatchWon { actor: ME }); p.finish(&end(1)).unwrap(); n += 1; assert!(n < 200) }
    for u in &UNLOCKS { assert!(p.equip(u.id)) } let l = *p.loadout(); assert!(l.outfit[..4].iter().all(|o| o.is_some()) && l.glider.is_some_and(|g| g.kind == UnlockKind::Glider)); p.unequip(UnlockKind::Glider, 0); assert!(p.loadout().glider.is_none()); assert!(p.rank().next.is_none()); assert_eq!(p.results().len(), HISTORY); assert!(!p.stat_rows().is_empty());
    assert_eq!(p.unseen().len(), UNLOCKS.len()); p.mark_seen(); assert!(p.unseen().is_empty());
}
#[test] fn opened_events_pay_the_opener_once() {
    let ev = |actor, what| GameEvent::Opened { actor, what, best: Rarity::Common, pos: Vec3::ZERO };
    let run = |f: &dyn Fn(&mut Profile)| { let mut p = new(4); start(&mut p); stay(&mut p, 450.0, 0.0, 3.0, 0); f(&mut p); stay(&mut p, 450.0, 0.0, 6.0, 0); p.finish(&end(20)).unwrap().lines.iter().map(|l| l.marks).sum::<u32>() };
    let none = run(&|_| {}); let called = run(&|p| for f in [Found::Locker, Found::SupplyCrate, Found::AmmoCase] { p.opened(f) });
    assert!(called > none); assert_eq!(run(&|p| for c in [Container::Locker, Container::SupplyCrate, Container::AmmoCase] { p.event(&ev(ME, c)) }), called);
    assert_eq!(run(&|p| for c in [Container::Locker, Container::SupplyCrate] { p.event(&ev(ME + 5, c)) }), none); // a bot's locker is the bot's
}

// ------------------------------------------------ teams
fn start_mode(p: &mut Profile, players: u32, team: TeamSize) { p.begin_mode(MatchInfo { local: ME, players, ..Default::default() }, MatchMode { team, build: true }); p.event(&E::TransportStart); p.event(&E::TransportJump { actor: ME, pos: Vec3::ZERO }) }
#[test] fn out_first_and_the_team_wins_is_first_place() {
    // the player lies out for minutes, then the team wins; the events of the winners come by rising id or with a mate's first
    for order in [[ME, 1, 2, 3], [2, 1, ME, 3]] {
        let mut p = new(3); start_mode(&mut p, 48, TeamSize::Squad); p.event(&elim(9, Some(ME))); p.event(&elim(ME, Some(12))); stay(&mut p, 0.0, 0.0, 90.0, 3); assert!(p.watching()); for a in order { p.event(&E::MatchWon { actor: a }) }
        // even if the caller only knows how many teams were left
        let l = p.finish(&MatchEnd { place: 2, by: "Ode", with: "Pistol", ..Default::default() }).unwrap();
        assert_eq!((l.result.ending, l.result.place, l.result.team, l.result.by.as_str()), (Fate::Won, 1, TeamSize::Squad, "")); assert_eq!((l.lines[0].to_string().as_str(), l.lines[0].marks), ("Last team standing", placement(1, 48))); assert_eq!((p.wins(), p.bests().streak), (1, 1)); assert!(l.result.line().ends_with("Last team standing"));
        assert_eq!((l.result.places, l.result.elims), (0, 1), "nothing is earned while others play on");
    }
    // another team wins: not a win for me
    let mut p = new(3); start_mode(&mut p, 48, TeamSize::Squad); p.event(&elim(ME, Some(12))); p.event(&E::MatchWon { actor: 12 }); let l = p.finish(&end(2)).unwrap(); assert_eq!((l.result.ending, l.result.place, p.wins()), (Fate::Beaten, 2, 0)); assert_eq!(l.lines[0].to_string(), "Finished 2nd of 12 teams");
}
#[test] fn every_place_of_every_team_size_is_paid_by_the_people_ahead() {
    for team in TeamSize::ALL {
        let (players, people) = (team.most_players(), team.people() as u32); let teams = players / people; let mut last = u32::MAX;
        for place in 1..=teams {
            let mut p = new(4); start_mode(&mut p, players, team); p.event(&elim(ME, Some(players - 1))); let l = p.finish(&end(place)).unwrap(); let ahead = (place - 1) * people;
            assert_eq!(l.lines[0].marks, placement(ahead + 1, players), "{team:?} {place}"); assert!(l.lines[0].marks <= last); last = l.lines[0].marks; assert_eq!((l.lines[0].n, l.lines[0].of, l.result.place), (place, teams, place));
            assert_eq!((p.total(Metric::Halves), p.total(Metric::Tens)), (((ahead + 1) * 2 <= players) as u64, (ahead + 1 <= 10) as u64), "{team:?} {place}");
        }
    }
    let pay = |team, place| { let mut p = new(4); start_mode(&mut p, 48, team); p.event(&elim(ME, None)); p.finish(&end(place)).unwrap().lines[0].marks };
    assert_eq!([1, 2, 3, 4, 7, 12].map(|n| pay(TeamSize::Squad, n)), [240, 96, 96, 57, 20, 20]); assert_eq!([1, 2, 5, 6, 12, 24].map(|n| pay(TeamSize::Duo, n)), [240, 144, 96, 57, 57, 20]);
}
#[test] fn a_team_place_sets_no_record_and_survives_the_file() {
    let mut p = new(6); start(&mut p); p.event(&elim(ME, Some(3))); p.finish(&end(9)).unwrap(); start_mode(&mut p, 48, TeamSize::Trio); p.event(&elim(ME, Some(7))); let l = p.finish(&end(2)).unwrap();
    assert_eq!(p.bests().place, 9); assert!(l.records.is_empty(), "{:?}", l.records); let mut v = LogView::default(); p.fill_log(Some(&l), &mut v); assert_eq!((v.recent[0].0, v.recent[0].1, v.recent[1].0, v.recent[1].1), (2, 16, 9, 50)); assert_eq!(v.lines[0].text, "Finished 2nd of 16 teams");
}
#[test] fn a_match_alone_is_what_it_was() {
    let run = |mode: Option<MatchMode>| { let mut p = new(8); let info = MatchInfo { local: ME, players: 50, ..Default::default() }; match mode { Some(m) => p.begin_mode(info, m), None => p.begin(info) } p.event(&E::TransportStart); p.event(&E::TransportJump { actor: ME, pos: Vec3::ZERO }); stay(&mut p, 0.0, 0.0, 70.0, 1); p.event(&elim(ME, Some(4))); format!("{:?}", p.finish(&end(6)).unwrap()) };
    assert_eq!(run(None), run(Some(MatchMode::default()))); assert_eq!(run(None), run(Some(MatchMode { build: false, ..Default::default() })).replace("no_build: true", "no_build: false")); assert!(run(None).contains("Placement"));
}
