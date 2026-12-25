//! How other people's feet are heard: the one place to turn when steps are too loud, too far or too alike.
//!
//! Distances count from the camera, which stands about 4.5 m behind the player.
use super::*;

/// One line of [`FALL`].
struct Fall {
    metres: f32,
    /// level against a step at 10 m
    db: f32,
    /// what is left of the high tones: a low-pass in Hz
    highs: f32,
}

/// Level and brightness of a step by distance, straight lines in between. Near and far must be told apart by both:
/// up to 25 m from the player (28 m here) steps are clear, beyond that they get quieter quickly and dull. Must always fall.
const FALL: [Fall; 14] = [
    Fall { metres: 2.0, db: 5.6, highs: 20_000.0 },
    Fall { metres: 4.0, db: 4.9, highs: 20_000.0 },
    Fall { metres: 6.0, db: 3.2, highs: 20_000.0 },
    Fall { metres: 8.0, db: 1.1, highs: 20_000.0 },
    Fall { metres: 10.0, db: 0.0, highs: 20_000.0 },
    Fall { metres: 15.0, db: -0.5, highs: 20_000.0 },
    Fall { metres: 20.0, db: -1.3, highs: 20_000.0 },
    Fall { metres: 25.0, db: -2.2, highs: 18_000.0 },
    Fall { metres: 28.0, db: -2.8, highs: 14_000.0 },
    Fall { metres: 34.0, db: -4.0, highs: 8_500.0 },
    Fall { metres: 40.0, db: -5.9, highs: 3_300.0 },
    Fall { metres: 44.0, db: -8.3, highs: 1_480.0 },
    Fall { metres: 50.0, db: -11.5, highs: 1_280.0 },
    Fall { metres: 60.0, db: -20.0, highs: 1_100.0 },
];

/// How far a gait carries: (loudness the game sends, metres up to which it is heard in full). It is gone at 1.7 times that.
/// Crouched 0.15, aiming or swimming 0.35, running 0.6 and more.
const GAIT: [(f32, f32); 3] = [(0.15, 8.0), (0.35, 20.0), (0.6, 34.0)];
const GONE: f32 = 1.7;

/// Level at `d` metres as a factor, and the low-pass in Hz.
fn fall(d: f32) -> (f32, f32) {
    let last = FALL.len() - 1;
    let i = FALL.iter().position(|row| d < row.metres).unwrap_or(last).clamp(1, last);
    let (a, b) = (&FALL[i - 1], &FALL[i]);
    let t = ((d - a.metres) / (b.metres - a.metres)).clamp(0.0, 1.0);
    (10f32.powf((a.db + (b.db - a.db) * t) / 20.0), a.highs * (b.highs / a.highs).powf(t))
}

/// Gain that gives a step the level of [`FALL`] in spite of the mixer's own distance law.
pub(crate) fn reach(d: f32) -> f32 {
    fall(d).0 / attenuation(d, 9.0, 75.0).max(0.05)
}

/// Low-pass in Hz for a step at `d` metres.
pub(crate) fn highs(d: f32) -> f32 {
    fall(d).1
}

/// What the missing high tones cost in loudness, dB, as measured: the rustle of grass is made of them, a hard floor knocks on without them.
pub(crate) fn dulled(id: Sfx, d: f32) -> f32 {
    let (per_octave, from) = if id == Sfx::StepGrass { (1.1, 16_000.0f32) } else { (1.0, 12_000.0) };
    per_octave * (from / highs(d)).log2().max(0.0)
}

/// 1 while a gait of this loudness carries, 0 where it is gone.
pub(crate) fn range(loud: f32, d: f32) -> f32 {
    let loud = loud.clamp(GAIT[0].0, GAIT[2].0);
    let (a, b) = if loud < GAIT[1].0 { (GAIT[0], GAIT[1]) } else { (GAIT[1], GAIT[2]) };
    let clear = a.1 + (b.1 - a.1) * (loud - a.0) / (b.0 - a.0);
    1.0 - smooth(clear, clear * GONE, d)
}
