//! The lobby: its music goes round without a seam and grows with the party, and every change on the discs is heard once.
use pal_audio::{bank, dsp, music::{self, Track}, sfx::Sfx, *};
use pal_core::lobby::{DiscGuest, LobbyPage, LobbyView};
use pal_core::*;
use std::sync::OnceLock;

const FRAME: usize = 800;

fn stem(track: Track) -> &'static bank::Stem {
    static STEMS: OnceLock<Vec<bank::Stem>> = OnceLock::new();
    let all = STEMS.get_or_init(|| [Track::Menu, Track::Mate2, Track::Mate3, Track::Mate4].into_iter().map(music::render).collect());
    &all[match track { Track::Menu => 0, Track::Mate2 => 1, Track::Mate3 => 2, _ => 3 }]
}

fn mono(stem: &bank::Stem) -> Vec<f32> { stem.data.chunks(2).map(|c| (c[0] as f32 + c[1] as f32) * 0.5 * stem.scale).collect() }

fn view(friends: usize) -> LobbyView {
    let mut view = LobbyView { on: true, chits: Some(900), ..LobbyView::default() };
    for disc in view.discs.iter_mut().skip(1).take(friends) { disc.who = Some(DiscGuest { here: true, ..DiscGuest::default() }) }
    view
}

struct Room { audio: Audio, view: LobbyView, amb: Ambient, mood: MusicMood }

impl Room {
    fn new(friends: usize) -> Room {
        let mut audio = Audio::offline_shared(true);
        audio.set_ambience(0.0);
        Room { audio, view: view(friends), amb: Ambient { storm_dist: 9999.0, ..Ambient::default() }, mood: MusicMood::Menu }
    }

    fn run(&mut self, secs: f32) -> Vec<f32> {
        let set = Settings { volume: 1.0, music: 0.7, ..Settings::default() };
        let mut block = [0f32; FRAME * 2];
        let mut out = vec![];
        for _ in 0..(secs * 60.0) as usize {
            self.audio.lobby(&self.view);
            self.audio.update_dt(1.0 / 60.0, &Listener::default(), &set, self.mood, &self.amb);
            self.audio.render(&mut block);
            out.extend(block.chunks(2).map(|c| (c[0] + c[1]) * 0.5));
        }
        out
    }
}

#[test]
fn the_theme_is_long_quiet_and_has_no_seam() {
    let home = stem(Track::Menu);
    let secs = home.frames() as f32 / 48_000.0;
    println!("lobby theme {secs:.1} s, {:.1} dB", dsp::loudness(&mono(home), 0.0));
    assert_eq!(secs, 48.0);
    for track in [Track::Mate2, Track::Mate3, Track::Mate4] {
        assert_eq!(stem(track).frames(), home.frames(), "{track:?} stays with the theme for ever");
    }
    for track in [Track::Menu, Track::Mate2, Track::Mate3, Track::Mate4] {
        let v = mono(stem(track));
        let n = v.len();
        let step = |i: usize| (v[(i + 1) % n] - v[i]).abs();
        let mut steps: Vec<f32> = (0..n - 1).step_by(7).map(step).collect();
        steps.sort_by(f32::total_cmp);
        assert!(step(n - 1) <= steps[steps.len() * 999 / 1000] * 1.5 + 1e-4, "{track:?} clicks where it comes round");
    }
    // Check for variation across quarters of the recording.
    let v = mono(home);
    let round = v.len() / 4;
    let mut bands = vec![];
    for q in 0..4 { bands.push([90.0f32, 220.0, 520.0, 1200.0, 2800.0, 6000.0].map(|f| dsp::loudness(&dsp::S(v[q * round..(q + 1) * round].to_vec()).bp(f, 1.0).0, 0.0))) }
    for a in 0..4 { for b in 0..a {
        let gap = (bands[a].iter().zip(&bands[b]).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / 6.0).sqrt();
        println!("lobby rounds {b} and {a} differ by {gap:.1} dB");
        assert!(gap > 1.0);
    } }
}

#[test]
fn every_friend_adds_a_voice_in_time() {
    // alone and with friends from the start: the difference is their voices, at the place of the theme
    let alone = Room::new(0).run(30.0);
    let mut old = dsp::loudness(&alone[48_000 * 6..], 0.0);
    for (friends, track) in [(1, Track::Mate2), (2, Track::Mate3), (3, Track::Mate4)] {
        let with = Room::new(friends).run(30.0);
        let less = if friends == 1 { alone.clone() } else { Room::new(friends - 1).run(30.0) };
        let v = mono(stem(track));
        let from = 48_000 * 8;
        let voice: Vec<f32> = (from..with.len()).map(|i| with[i] - less[i]).collect();
        // the mixer looks ahead a little: try the first few milliseconds
        let fit = (0..1500).step_by(1).map(|lag| {
            let (mut ab, mut aa, mut bb) = (0f64, 0f64, 0f64);
            for i in (lag..voice.len()).step_by(97) { let (a, b) = (voice[i] as f64, v[(from + i - lag) % v.len()] as f64); ab += a * b; aa += a * a; bb += b * b }
            (ab / (aa * bb).sqrt().max(1e-12)) as f32
        }).fold(f32::MIN, f32::max);
        let level = dsp::loudness(&with[48_000 * 6..], 0.0);
        println!("lobby with {friends}: {level:.1} dB (before {old:.1}), voice fits {fit:.2}");
        assert!(fit > 0.85, "{track:?} is not where it belongs: {fit}");
        assert!(level > old - 0.1 && level < old + 3.0, "grows, but stays a background");
        old = level;
    }
}

#[test]
fn it_steps_back_while_a_match_loads_and_hands_over() {
    let mut room = Room::new(3);
    let before = room.run(12.0);
    room.audio.screen(Screen::Menu);
    room.audio.screen(Screen::Loading);
    let during = room.run(8.0);
    let (a, b) = (dsp::loudness(&before[48_000 * 6..], 0.0), dsp::loudness(&during[48_000 * 3..], 0.0));
    room.audio.screen(Screen::Playing);
    room.mood = MusicMood::Drop;
    room.view = LobbyView::default();
    let after = room.run(8.0);
    let c = dsp::loudness(&after[48_000 * 4..], 0.0);
    println!("lobby {a:.1}, loading {b:.1}, flight {c:.1} dB");
    assert!(b < a - 5.0 && b > a - 16.0 && c > b + 1.0);
    let hole = after.chunks(4800).map(|c| dsp::loudness(c, 0.0)).fold(f32::MAX, f32::min);
    assert!(hole > -75.0, "no hole of silence between the two pieces: {hole}");
}

/// What was started since the last look.
fn heard(room: &mut Room) -> Vec<Sfx> { room.audio.trace.replace(vec![]).unwrap_or_default() }

#[test]
fn changes_are_heard_once_and_only_changes() {
    let mut room = Room::new(1);
    room.audio.trace = Some(vec![]);
    room.run(0.5);
    assert!(heard(&mut room).is_empty(), "who is already there makes no noise");
    let expect = |room: &mut Room, change: &dyn Fn(&mut LobbyView), id: Sfx| {
        change(&mut room.view);
        room.run(0.4);
        assert_eq!(heard(room), vec![id]);
    };
    expect(&mut room, &|v| v.discs[2].who = Some(DiscGuest::default()), Sfx::DiscJoinB);
    expect(&mut room, &|v| v.discs[2].who = Some(DiscGuest { ready: true, ..DiscGuest::default() }), Sfx::ReadyOn);
    expect(&mut room, &|v| v.discs[2].who = Some(DiscGuest::default()), Sfx::ReadyOff);
    expect(&mut room, &|v| v.discs[2].who = None, Sfx::DiscLeave);
    expect(&mut room, &|v| v.page = LobbyPage::Shop, Sfx::LobbyPage);
    expect(&mut room, &|v| v.chits = Some(400), Sfx::Bought);
    room.view.chits = Some(450);
    room.run(0.4);
    assert!(heard(&mut room).is_empty(), "earned is not bought");
    room.audio.ui_action(&UiAction::Play);
    assert_eq!(heard(&mut room), vec![Sfx::LobbyPlay]);
}
