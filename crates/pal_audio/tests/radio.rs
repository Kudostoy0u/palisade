//! The car radio: three different tunes, one programme for all cars, and never louder than what a player has to hear.
use pal_audio::{bank, dsp, sfx::Sfx, *};
use pal_core::vehicle::*;
use pal_core::*;
#[allow(dead_code)]
mod events;

const FRAME: usize = 800;
const TUNES: [Sfx; 3] = [Sfx::RadioShoals, Sfx::RadioNight, Sfx::RadioSalvage];

fn quiet() -> Ambient { Ambient { storm_dist: 9999.0, ..Ambient::default() } }

/// A listener at the origin, trucks at some distances, and their radios.
struct Road { audio: Audio, cars: Vec<VehicleSnapshot>, radio: Vec<(VehicleId, u8)>, mood: MusicMood }

impl Road {
    fn new(at: &[f32]) -> Road {
        let mut audio = Audio::offline_shared(true);
        audio.set_ambience(0.0);
        let cars: Vec<_> = at.iter().enumerate().map(|(k, d)| {
            let mut car = events::snapshot(k as u32 + 1, VehicleKind::Truck, vec3(*d, 0.5, 0.0));
            car.engine = false;
            car.vel = Vec3::ZERO;
            car
        }).collect();
        let radio = cars.iter().map(|car| (car.id, 0)).collect();
        Road { audio, cars, radio, mood: MusicMood::None }
    }

    fn board(&mut self) {
        let car = &self.cars[0];
        let enter = VehicleEvent::Enter { vehicle: car.id, actor: 0, seat: 0, pos: car.pos };
        self.audio.vehicles(&self.cars);
        self.audio.event(&GameEvent::Vehicle(enter), 0);
        self.run(2.0);
    }

    fn run(&mut self, secs: f32) -> Vec<f32> {
        let set = Settings { volume: 1.0, music: 0.7, ..Settings::default() };
        let ear = Listener { pos: vec3(0.0, 1.7, 0.0), ..Listener::default() };
        let mut block = [0f32; FRAME * 2];
        let mut out = vec![];
        for _ in 0..(secs * 60.0) as usize {
            self.audio.vehicles(&self.cars);
            self.audio.radio(&self.radio);
            self.audio.update_dt(1.0 / 60.0, &ear, &set, self.mood, &quiet());
            self.audio.render(&mut block);
            out.extend(block.chunks(2).map(|c| (c[0] + c[1]) * 0.5));
        }
        out
    }
}

fn level(v: &[f32]) -> f32 { dsp::loudness(v, 0.0) }

fn bands(v: &[f32]) -> Vec<f32> {
    [150.0f32, 300.0, 600.0, 1200.0, 2400.0, 4800.0].iter().map(|f| level(&dsp::S(v.to_vec()).bp(*f, 1.0).0)).collect()
}

/// How many times a second the tune attacks: how busy it is.
fn busy(v: &[f32]) -> f32 {
    let env: Vec<f32> = v.chunks(960).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / 960.0).sqrt()).collect();
    env.windows(2).filter(|w| w[1] > w[0] * 1.35).count() as f32 / (v.len() as f32 / 48_000.0)
}

#[test]
fn three_stations_that_nobody_confuses() {
    let mut picture = vec![];
    for (name, id) in STATIONS.iter().zip(TUNES) {
        let clip = bank::render_clip(id, 0);
        let clip: Vec<f32> = clip.data.iter().map(|x| *x as f32 * clip.scale).collect();
        let secs = clip.len() as f32 / 48_000.0;
        let (tone, pace) = (bands(&clip), busy(&clip));
        println!("radio {name}: {secs:.1} s, {:.1} dB, {pace:.1} attacks a second, bands {tone:.0?}", level(&clip));
        assert!((45.0..75.0).contains(&secs));
        picture.push((tone, pace));
    }
    for a in 0..3 { for b in 0..a {
        let tone = (picture[a].0.iter().zip(&picture[b].0).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / 6.0).sqrt();
        let pace = (picture[a].1 / picture[b].1).max(picture[b].1 / picture[a].1);
        println!("radio {} / {}: tone {tone:.1} dB, pace x{pace:.2}", STATIONS[b], STATIONS[a]);
        assert!(tone > 1.5 || pace > 1.4);
    } }
}

#[test]
fn from_the_roadside_it_is_muffled_and_ends_at_the_corner() {
    let mut levels = vec![];
    for d in [4.0f32, 12.0, 22.0, 36.0] {
        let mut road = Road::new(&[d]);
        road.radio[0].1 = 1;
        road.run(1.0);
        levels.push(level(&road.run(8.0)));
    }
    println!("radio outside at 4, 12, 22, 36 m: {levels:.1?} dB");
    assert!(levels[0] > levels[1] + 5.0 && levels[1] > levels[2] + 5.0);
    assert!((-66.0..-45.0).contains(&levels[2]) && levels[3] < -90.0);

    let (mut outside, mut inside) = (Road::new(&[4.0]), Road::new(&[4.0]));
    outside.radio[0].1 = 1;
    inside.radio[0].1 = 1;
    outside.run(2.0);
    inside.board();
    let treble = |v: &[f32]| { let b = bands(v); b[4] - b[1] };
    let (o, i) = (treble(&outside.run(8.0)), treble(&inside.run(8.0)));
    println!("radio treble against bass: outside {o:.1}, inside {i:.1} dB");
    assert!(i > o + 6.0);
}

#[test]
fn all_cars_play_the_same_bar() {
    // one car switches on eight seconds after the other: together they are one tune, 6 dB up, not two
    let late = |both: bool| {
        let mut road = Road::new(&[6.0, 6.0]);
        road.radio[0].1 = 3;
        road.run(8.0);
        if both { road.radio[1].1 = 3 }
        road.run(1.0);
        level(&road.run(6.0))
    };
    let (one, two) = (late(false), late(true));
    println!("radio one car {one:.1}, two cars {two:.1} dB");
    assert!((two - one - 6.0).abs() < 0.7, "two different places of the tune would add 3 dB");
}

/// Ten steps, or as much time without them, from the driver's seat.
fn seat(station: u8, mood: MusicMood, steps: bool) -> Vec<f32> {
    let mut road = Road::new(&[0.8]);
    road.mood = mood;
    road.radio[0].1 = station;
    road.board();
    road.run(6.0);
    let mut out = vec![];
    for _ in 0..10 {
        if steps { road.audio.event(&GameEvent::Footstep { actor: 7, pos: vec3(6.0, 0.0, -8.0), surface: Surface::Dirt, loud: 0.6 }, 0) }
        out.extend(road.run(0.35));
    }
    out
}

/// Level in each third of an octave, as it is exceeded for `1 - share` of the time.
fn thirds(v: &[f32], share: f32) -> Vec<f32> {
    (0..12).map(|k| {
        let band = dsp::S(v.to_vec()).bp(350.0 * 2f32.powf(k as f32 / 3.0), 3.0).0;
        let mut levels: Vec<f32> = band.chunks(2400).map(level).collect();
        levels.sort_by(f32::total_cmp);
        levels[((levels.len() - 1) as f32 * share) as usize]
    }).collect()
}

#[test]
fn the_score_makes_room_and_steps_stay_clear() {
    let score = level(&seat(0, MusicMood::Tension, false));
    let with = level(&seat(2, MusicMood::Tension, false));
    let alone = level(&seat(2, MusicMood::None, false));
    println!("radio seat: score {score:.1}, radio {alone:.1}, radio with the score {with:.1} dB");
    assert!((with - alone).abs() < 1.0, "two tunes at a time");
    let step = thirds(&seat(0, MusicMood::None, true), 0.9);
    for station in 1..=3 {
        // without steps the radio plays at its loudest: while somebody walks near, the mixer pushes it down as well
        let rest = thirds(&seat(station, MusicMood::None, false), 0.75);
        let over = step.iter().zip(&rest).map(|(a, b)| a - b).fold(f32::MIN, f32::max);
        println!("radio {}: a run at 10 m stands {over:.1} dB over it", STATIONS[station as usize - 1]);
        assert!(over > 3.0);
    }
}

#[test]
fn the_knob_crackles_and_silence_is_silence() {
    let mut road = Road::new(&[5.0]);
    road.audio.trace = Some(vec![]);
    road.run(0.5);
    let knobs = |road: &mut Road, number: u8| {
        road.radio[0].1 = number;
        road.run(0.5);
        road.audio.trace.replace(vec![]).unwrap_or_default().iter().filter(|id| **id == Sfx::RadioKnob).count()
    };
    let heard: Vec<usize> = [1, 1, 2, 200, 3].into_iter().map(|number| knobs(&mut road, number)).collect();
    assert_eq!(heard, [1, 0, 1, 1, 1]);
    road.radio.clear();
    road.run(1.0);
    assert!(level(&road.run(1.0)) < -90.0, "left out is silent");

    // nonsense from the app, and then no calls any more
    road.radio = vec![(road.cars[0].id, 1), (77, 2)];
    road.run(1.0);
    road.cars[0].pos = Vec3::NAN;
    road.run(0.2);
    let mut block = [0f32; FRAME * 2];
    let mut last = 0.0;
    for _ in 0..90 {
        road.audio.update_dt(1.0 / 60.0, &Listener::default(), &Settings::default(), MusicMood::None, &quiet());
        road.audio.render(&mut block);
        last = block.iter().fold(0f32, |a, x| a.max(x.abs()));
    }
    assert!(last < 1e-4, "{last}");
}
