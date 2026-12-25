//! The big moments with bad input: odd windows, letters the face lacks, numbers that are no numbers. Nothing may panic or leave the plane.
use pal_core::{scene::*, *};
use pal_ui::*;
const NAMES: [&str; 5] = ["Ünïcode ☃ 漢字", "", "x", "The very long name of a rival nobody could ever remember in a fight", "O'Neil-Ray 7"];
#[test] fn every_moment_survives_odd_sizes_and_garbage() {
    let sizes = [vec2(0., 0.), vec2(320., 200.), vec2(800., 600.), vec2(5120., 1440.), vec2(1000., 2000.), vec2(2560., 1664.)];
    for still in [false, true] { for s in [Screen::Playing, Screen::Defeat, Screen::Victory] { let (mut ui, _) = Ui::new(); ui.moments = true; for (n, name) in NAMES.iter().enumerate() { for cause in [EndCause::Rival, EndCause::Squall, EndCause::Fall, EndCause::Own] {
        let mut dl = UiDrawList::default(); let bad = [0.0f32, f32::NAN, f32::INFINITY, -3.0, 1e9][n];
        let mut h = HudState { screen: s, scale: 2.0, dt: 0.213, health: 100.0, mouse: vec2(-9., -9.), crosshair: true, survived: bad, place: [0, 1, 7, 50, u32::MAX][n], kills: [0, 1, 7, 99, u32::MAX][n], ..Default::default() };
        h.log.steps = (0..3).map(|i| RankStep { rank: [0, 1, 9, 100, u32::MAX - 9][n] + i, title: name.to_string(), from: 0, to: 120, need: 120, unlock: name.to_string() }).collect(); h.log.lines = vec![Earned { text: name.to_string(), marks: 120, age: 0.0 }];
        h.settings.reduced_motion = still; for f in 0..42u32 { let t = f as f32 * 0.213; h.size = sizes[f as usize % 6];
            h.ending = (s != Screen::Playing).then(|| Ending { age: t, won: s == Screen::Victory, by_kills: h.kills, players: h.place, by: name.to_string(), cause, distance: bad, item: Some(ItemKind::AssaultRifle), record: (n % 2 == 0).then(|| (name.to_string(), 3)), teams: [0, 1, 12, 25, u32::MAX][n], teams_left: [0, 1, 7, 25, u32::MAX][n], mates: (f / 14) % 2, late: [0.0, bad, t * 0.5, 0.0, 0.0][n], ..Default::default() });
            h.location = Some((name.to_string(), t)); h.banner = Some((format!("The Squall {name}"), name.to_string(), t));
            h.crosshair = true; h.shot_block = Some(pal_core::Vec3::new(bad, 1.5, -4.0));
            h.blows = [BlowKind::Health, BlowKind::Shield, BlowKind::ShieldBroken, BlowKind::Squall, BlowKind::NearMiss].into_iter().enumerate().map(|(i, kind)| Blow { yaw: (i != 3).then_some(i as f32 * 1.3), age: t % 1.2, amount: [0.0, 12.0, 100.0, 9999.0, 1.0][n], kind, seed: f as f32 }).collect();
            ui.frame(&h, &mut dl); for v in &dl.verts { assert!(v.pos.iter().chain(&v.uv).chain(&v.rect).chain(&v.extra).all(|x| x.is_finite()), "{s:?} {name:?} {cause:?} still {still} at {t}: {v:?}") } }
    } } } }
}

/// What the display draws in the moment face for these hits, `(amount, age)`.
fn sum_of(hits: &[(f32, f32)]) -> Vec<[f32; 2]> {
    let (mut ui, _) = Ui::new();
    ui.moments = true;
    let mut h = HudState { screen: Screen::Playing, size: vec2(2560.0, 1664.0), scale: 2.0, dt: 1.0 / 60.0, health: 100.0, hit_age: -1.0, ..Default::default() };
    let pos = h.cam.pos + h.cam.fwd() * 12.0;
    h.numbers = hits.iter().map(|&(amount, age)| DamageNumber { pos, amount, head: false, shield: false, age }).collect();
    let mut list = UiDrawList::default();
    ui.frame(&h, &mut list);
    list.verts.iter().filter(|v| v.mode == 3).map(|v| v.pos).collect()
}

#[test]
fn a_burst_keeps_its_sum_until_it_leaves() {
    let whole = sum_of(&[(120.0, 0.5)]);
    assert!(!whole.is_empty());
    assert_eq!(sum_of(&[(40.0, 1.0), (40.0, 0.75), (40.0, 0.5)]), whole, "the first hit is old, the burst is not");
    assert_eq!(sum_of(&[(40.0, 1.0), (120.0, 0.5)]), whole, "a pause begins a new sum");
    assert!(sum_of(&[(40.0, 1.0), (40.0, 0.9)]).is_empty(), "all of it is over");
}

#[test]
fn no_line_crosses_the_winner() {
    let letters = |won: bool| {
        let (mut ui, _) = Ui::new();
        ui.moments = true;
        let ending = won.then(|| Ending { won, age: 0.9, players: 50, ..Default::default() });
        let h = HudState { screen: Screen::Playing, size: vec2(2560.0, 1664.0), scale: 2.0, dt: 1.0 / 60.0, health: 100.0, hit_age: -1.0, elim_banner: Some(("Bramble".into(), 0.9)), ending, ..Default::default() };
        let mut list = UiDrawList::default();
        // the display fades in first
        for _ in 0..60 {
            list = UiDrawList::default();
            ui.frame(&h, &mut list);
        }
        list.verts.iter().filter(|v| v.mode == 3).count()
    };
    assert!(letters(false) > 0, "the elimination is told");
    assert_eq!(letters(true), 0, "it stands across the winner");
}
