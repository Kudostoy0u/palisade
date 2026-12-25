//! Down and revive on the display: bad numbers, odd windows, and that each state really shows something.
use pal_core::{options::LessonPart, scene::*, *};
use pal_ui::*;

const DT: f32 = 1.0 / 60.0;

fn playing() -> HudState {
    let mate = |actor: ActorId| MateHud { actor, name: format!("Mate {actor}"), place: actor as u8, pos: vec3(5.0, 0.0, 5.0), ..Default::default() };
    HudState { screen: Screen::Playing, size: vec2(2560.0, 1664.0), scale: 2.0, dt: DT, health: 100.0, hit_age: -1.0, crosshair: true, team: vec![mate(1), mate(2)], ..Default::default() }
}

fn ui() -> Ui {
    let (mut ui, _) = Ui::new();
    ui.moments = true;
    ui
}

/// Letters of the moment face drawn after `frames` more frames of the same state.
fn letters(ui: &mut Ui, h: &HudState, frames: usize) -> usize {
    let mut list = UiDrawList::default();
    for _ in 0..frames {
        ui.frame(h, &mut list);
    }
    list.verts.iter().filter(|v| v.mode == 3).count()
}

#[test]
fn garbage_never_panics_or_leaves_the_plane() {
    let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -3.0, 1e9, 0.0, 0.5, 1.0];
    let sizes = [vec2(0.0, 0.0), vec2(320.0, 200.0), vec2(5120.0, 1440.0), vec2(1000.0, 2000.0), vec2(2560.0, 1664.0)];
    let names = ["", "Ünïcode 漢字", "x", "The very long name of a mate nobody could ever remember in a fight, and longer still"];
    for still in [false, true] {
        let mut ui = ui();
        let mut list = UiDrawList::default();
        for f in 0..900usize {
            let v = bad[f / 7 % bad.len()];
            let states = [MateState::Up, MateState::Down { left: v }, MateState::Reviving { done: v }, MateState::Out, MateState::Away];
            let mut h = playing();
            h.settings.reduced_motion = still;
            h.size = sizes[f / 11 % sizes.len()];
            for (i, m) in h.team.iter_mut().enumerate() {
                m.state = states[(f / 5 + i) % states.len()];
                m.name = names[(f / 40 + i) % names.len()].into();
                // places are always real numbers in a match, but they may be far away
                m.pos = if v.is_finite() { vec3(v, 0.0, v) } else { Vec3::ZERO };
                m.place = (f % 256) as u8;
            }
            // 9 is nobody: the mate may have left in the same frame
            let who = [None, Some(1), Some(9)][f / 13 % 3];
            h.down = (f / 60 % 2 == 0).then_some(DownView { left: v, times: f as u32 % 5, by: None, reviver: who, done: v });
            h.health = if h.down.is_some() { 0.0 } else { 30.0 };
            h.prompt = Some(WorldPrompt { pos: vec3(5.0, 0.0, 5.0), title: "Team mate".into(), sub: String::new(), rarity: None, key: "E".into(), progress: v, item: None });
            ui.frame(&h, &mut list);
            let finite = |v: &UiVertex| v.pos.iter().chain(&v.uv).chain(&v.rect).chain(&v.extra).all(|x| x.is_finite());
            let odd = list.verts.iter().find(|v| !finite(v));
            assert!(odd.is_none(), "still {still}, frame {f}, value {v}: {odd:?}");
        }
    }
}

#[test]
fn a_mate_who_goes_down_and_gets_up_is_told_once_each() {
    let mut ui = ui();
    let mut h = playing();
    let quiet = letters(&mut ui, &h, 30);
    h.team[0].state = MateState::Down { left: 1.0 };
    assert!(letters(&mut ui, &h, 60) > quiet, "nothing said when the mate went down");
    assert_eq!(letters(&mut ui, &h, 240), quiet, "the line stays for ever");
    // being helped is not a second fall
    h.team[0].state = MateState::Reviving { done: 0.5 };
    assert_eq!(letters(&mut ui, &h, 60), quiet, "a revive that starts is told as news");
    h.team[0].state = MateState::Up;
    assert!(letters(&mut ui, &h, 60) > quiet, "nothing said when the mate got up");
    assert_eq!(letters(&mut ui, &h, 240), quiet);
}

#[test]
fn getting_up_is_told_but_being_out_is_not_called_back_up() {
    for (health, told) in [(30.0, true), (0.0, false)] {
        let mut ui = ui();
        let mut h = playing();
        let quiet = letters(&mut ui, &h, 30);
        h.health = 0.0;
        h.down = Some(DownView { left: 0.5, times: 1, ..Default::default() });
        assert!(letters(&mut ui, &h, 120) > quiet, "no fence");
        h.down = None;
        h.health = health;
        assert_eq!(letters(&mut ui, &h, 45) > quiet, told, "health {health}");
        assert_eq!(letters(&mut ui, &h, 240), quiet);
    }
}

#[test]
fn a_new_match_starts_without_old_news() {
    let mut ui = ui();
    let mut h = playing();
    let quiet = letters(&mut ui, &h, 30);
    h.team[0].state = MateState::Down { left: 1.0 };
    letters(&mut ui, &h, 5);
    h.screen = Screen::Menu;
    letters(&mut ui, &h, 5);
    let fresh = playing();
    assert_eq!(letters(&mut ui, &fresh, 60), quiet);
}

/// Runs `secs` and gives back every beat with the time it came.
fn beats(ui: &mut Ui, h: &HudState, secs: f32, change: impl Fn(f32, &mut HudState)) -> Vec<(DownBeat, f32)> {
    let mut h = h.clone();
    let mut all = vec![];
    for n in 0..(secs * 60.0) as u32 {
        let t = n as f32 / 60.0;
        change(t, &mut h);
        letters(ui, &h, 1);
        all.extend(ui.take_down().into_iter().map(|b| (b, t)));
    }
    all
}

#[test]
fn every_beat_comes_once_and_on_its_frame() {
    let mut ui = ui();
    let h = playing();
    let heard = beats(&mut ui, &h, 9.0, |t, h| {
        h.health = if t < 8.0 { 0.0 } else { 30.0 };
        // a blow at 2 s takes three stakes; from 3 s on a mate helps
        let left = if t < 2.0 { 0.95 } else { 0.65 };
        let helped = (t >= 3.0).then_some(((t - 3.0) / 5.0).min(1.0));
        h.down = (t < 8.0).then_some(DownView { left, times: 1, reviver: helped.map(|_| 1), done: helped.unwrap_or(0.0), ..Default::default() });
    });
    let names: Vec<DownBeat> = heard.iter().map(|b| b.0).collect();
    use DownBeat::*;
    let ends = [names[names.len() - 2], names[names.len() - 1]];
    assert_eq!(names[..3], [Down, DownLands, StakeFalls(7)]);
    assert!(names.len() == 5 && ends.contains(&RingCloses) && ends.contains(&BackUp), "{names:?}");
    for ((_, t), due) in heard.iter().zip([0.0, 0.96, 2.0, 8.0, 8.0]) {
        assert!((t - due).abs() < 0.04, "{heard:?}");
    }
}

#[test]
fn the_one_being_watched_gets_no_line_of_his_own() {
    let mut ui = ui();
    let mut h = playing();
    h.spectating = Some("Mate 1".into());
    letters(&mut ui, &h, 30);
    h.team[0].state = MateState::Down { left: 1.0 };
    assert_eq!(letters(&mut ui, &h, 30), 0, "the fence and the word say it already");
    h.team[1].state = MateState::Down { left: 1.0 };
    assert!(letters(&mut ui, &h, 30) > 0, "the other mate has a line");
}

/// Everything drawn after `secs` more seconds of the same state.
fn drawn(ui: &mut Ui, h: &HudState, secs: f32) -> usize {
    let mut list = UiDrawList::default();
    for _ in 0..(secs * 60.0) as usize {
        ui.frame(h, &mut list);
    }
    list.verts.len()
}

fn on_the_ground(stays: bool) -> HudState {
    let mut h = playing();
    h.health = 0.0;
    h.down = Some(DownView { left: 0.75, times: 1, ..Default::default() });
    h.down_help.crawl = ["W", "A", "S", "D"].map(|k| LessonPart::Key(k.into())).to_vec();
    h.down_help.stays = stays;
    h
}

#[test]
fn the_line_about_crawling_goes_after_four_seconds_and_stays_in_the_first_matches() {
    for stays in [false, true] {
        let (mut ui, mut bare) = (ui(), ui());
        let h = on_the_ground(stays);
        let mut without = h.clone();
        without.down_help.crawl.clear();
        assert!(drawn(&mut ui, &h, 3.0) > drawn(&mut bare, &without, 3.0), "no line while it is needed");
        assert_eq!(drawn(&mut ui, &h, 3.0) > drawn(&mut bare, &without, 3.0), stays, "stays: {stays}");
        // a hand on his shoulder is more important
        let mut helped = h.clone();
        helped.down.as_mut().unwrap().reviver = Some(1);
        without.down = helped.down;
        assert_eq!(drawn(&mut ui, &helped, 1.0), drawn(&mut bare, &without, 1.0));
    }
}

#[test]
fn only_a_mate_on_his_feet_is_coming() {
    let mut h = on_the_ground(false);
    let away = drawn(&mut ui(), &h, 2.0);
    h.down_help.coming = Some(2);
    let coming = drawn(&mut ui(), &h, 2.0);
    assert_ne!(away, coming, "the display does not say that he is coming");
    // the app's word is a frame older than the state: he has just gone down himself
    h.team[1].state = MateState::Down { left: 0.9 };
    let mut nobody = h.clone();
    nobody.down_help.coming = None;
    assert_eq!(drawn(&mut ui(), &h, 6.0), drawn(&mut ui(), &nobody, 6.0));
}

#[test]
fn the_end_of_a_team_is_one_word_and_then_the_place() {
    // Seconds since the team ended against a team that still plays. The player himself has been out for so long
    // that every other line has left the picture.
    const OUT: f32 = 9.0;
    let words = |size: usize, known: f32| {
        let shown = |mates: u32, late: f32| {
            let mut h = playing();
            h.team.truncate(size);
            h.place = 9;
            let mut ui = ui();
            letters(&mut ui, &h, 5);
            h.health = 0.0;
            h.ending = Some(Ending { age: OUT, mates, late, teams: 17, teams_left: 8, players: 50, ..Default::default() });
            letters(&mut ui, &h, 1) as i64
        };
        shown(0, OUT - known) - shown(1, OUT)
    };
    let (squad, both) = (words(2, 0.8), words(1, 0.8));
    assert!(squad > both && both > 0, "{squad} {both}");
    assert_eq!(words(0, 0.8), 0, "alone nobody is a squad");
    assert_eq!(words(2, 1.5), 0, "the word has gone, the place has not begun");
    assert!(words(2, 1.9) > 0, "no place after the word");
}

/// Winners get up from the ground with little health: no red edge in their picture, and no news about it.
#[test]
fn the_winners_picture_has_no_red_edge_and_no_news() {
    let won = |health: f32, fell: bool| {
        let (mut ui, mut h) = (ui(), playing());
        h.health = health;
        if fell {
            h.team[0].state = MateState::Down { left: 0.6 };
        }
        drawn(&mut ui, &h, 4.0);
        h.team[0].state = MateState::Up;
        h.ending = Some(Ending { won: true, teams: 12, teams_left: 1, ..Default::default() });
        let news = letters(&mut ui, &h, 6);
        (news, drawn(&mut ui, &h, 2.0))
    };
    let calm = won(100.0, false);
    assert_eq!(won(100.0, true), calm, "news about getting up after the win");
    // 29 has an edge and 31 has none, with as many figures to write
    let plays = |health: f32| drawn(&mut ui(), &HudState { health, ..playing() }, 2.0);
    assert!(plays(29.0) > plays(31.0), "no edge while he plays: this test sees nothing");
    assert_eq!(won(29.0, false).1, won(31.0, false).1, "the red edge stays after the win");
}
