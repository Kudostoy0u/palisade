//! Gestures ("emotes"): which there are, how long they take, and what a match has to know about them.
//!
//! Start at [`EMOTES`], one row per gesture. The movement itself lives in `pal_character/src/emote_*.rs`,
//! the rules of starting and ending in `pal_sim`. The order of [`Emote`] is saved and sent: append only.
use crate::{Vec2, Vec3};

/// Everything somebody can perform. All movements are ours (docs/LOBBY.md, section 4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Emote {
    LevelBest,
    AllClear,
    DustOff,
    KettlesOn,
    PaceItOut,
    HoldTheStaff,
    StakeIt,
    SoundTheDeep,
    TidesIn,
    SquallWatch,
    Dowsing,
    HaulLine,
    BilgePump,
    BellBuoy,
    Sandpiper,
}

/// The small noises a gesture makes. Heard for [`EMOTE_EARSHOT`] metres.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum EmoteSound {
    /// A sleeve or trouser leg moving quickly.
    Cloth,
    /// A flat hand on cloth.
    Pat,
    /// Fist into palm, or a fist on something that is not there.
    Thump,
    /// A short breath in.
    Breath,
    /// A long breath out, content.
    Sigh,
    /// Blowing on something hot.
    Blow,
    Sip,
    Cough,
    /// Two fingers.
    Snap,
    /// A heel set down hard.
    Stamp,
    /// Rope through a hand.
    Rope,
    /// Drops from a boot.
    Drip,
    /// The tunes of the gestures that dance, in pieces: whoever breaks off leaves no more than the end of a piece. Two seconds each.
    PumpTuneA,
    PumpTuneB,
    PumpTuneC,
    PumpTuneD,
    /// Two sways each, 2.4 s.
    BuoyTuneA,
    BuoyTuneB,
    BuoyTuneC,
    /// Four beats each, 1.6 s.
    PiperTuneA,
    PiperTuneB,
    PiperTuneC,
    PiperTuneD,
}

/// Off: nobody can begin a gesture, the wheel stays empty and everything is as it was before there were any.
pub const EMOTES_ON: bool = true;
/// So many gestures, from the top of [`EMOTES`], are finished: moved, measured and allowed.
pub const EMOTES_READY: usize = 15;

/// A walking gesture needs this long to reach its speed, in seconds.
pub const EMOTE_START: f32 = 0.6;

/// How far the sounds of a gesture carry, in metres.
pub const EMOTE_EARSHOT: f32 = 15.0;

/// One row of [`EMOTES`]. Times in seconds, speed in metres a second.
#[derive(Clone, Copy, Debug)]
pub struct EmoteDef {
    /// Name in saved files and on the command line. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// What the wheel says under the name.
    pub line: &'static str,
    /// Time before the repeating part begins. 0 for a gesture that plays once.
    pub enter: f32,
    /// Length: of the whole gesture, or of one round of the repeating part.
    pub seconds: f32,
    pub loops: bool,
    /// Walking gestures move forward this fast and steer with the view. 0 = stands.
    pub speed: f32,
    /// Has a second part for a mate.
    pub pair: bool,
    /// Performed in a crouch; the shapes that shots hit are those of a crouch too.
    pub crouch: bool,
    /// Everybody owns it from the start.
    pub free: bool,
    /// When it makes which sound; for a repeating gesture the times lie in `0..enter + seconds`.
    pub sounds: &'static [(f32, EmoteSound)],
}

const STANDS: EmoteDef = EmoteDef {
    id: "",
    name: "",
    line: "",
    enter: 0.0,
    seconds: 4.0,
    loops: false,
    speed: 0.0,
    pair: false,
    crouch: false,
    free: false,
    sounds: &[],
};

const DUST_OFF: &[(f32, EmoteSound)] = &[
    (0.63, EmoteSound::Pat),
    (0.83, EmoteSound::Pat),
    (1.03, EmoteSound::Pat),
    (1.83, EmoteSound::Pat),
    (2.06, EmoteSound::Pat),
    (3.02, EmoteSound::Cough),
    (3.90, EmoteSound::Cloth),
    (4.80, EmoteSound::Pat),
];
const KETTLES_ON: &[(f32, EmoteSound)] = &[
    (1.80, EmoteSound::Blow),
    (2.22, EmoteSound::Blow),
    (2.74, EmoteSound::Cough),
    (3.45, EmoteSound::Cloth),
    (3.75, EmoteSound::Cloth),
    (5.40, EmoteSound::Blow),
    (5.92, EmoteSound::Blow),
    (6.52, EmoteSound::Sip),
    (7.50, EmoteSound::Sip),
    (8.40, EmoteSound::Sigh),
];

const STAKE_IT: &[(f32, EmoteSound)] = &[
    (0.62, EmoteSound::Pat),
    (1.16, EmoteSound::Thump),
    (1.70, EmoteSound::Thump),
    (2.06, EmoteSound::Thump),
    (2.86, EmoteSound::Thump),
    (3.56, EmoteSound::Cloth),
    (3.92, EmoteSound::Cloth),
    (4.55, EmoteSound::Breath),
];
const SOUND_THE_DEEP: &[(f32, EmoteSound)] = &[
    (0.55, EmoteSound::Cloth),
    (1.08, EmoteSound::Cloth),
    (1.46, EmoteSound::Cloth),
    (1.78, EmoteSound::Cloth),
    (1.98, EmoteSound::Breath),
    (2.42, EmoteSound::Drip),
    (2.76, EmoteSound::Rope),
    (3.02, EmoteSound::Rope),
    (3.28, EmoteSound::Rope),
    (3.54, EmoteSound::Rope),
    (3.80, EmoteSound::Rope),
    (3.96, EmoteSound::Snap),
    (4.50, EmoteSound::Cloth),
    (5.55, EmoteSound::Stamp),
];
const TIDES_IN: &[(f32, EmoteSound)] = &[
    (0.28, EmoteSound::Drip),
    (1.06, EmoteSound::Cloth),
    (1.20, EmoteSound::Drip),
    (2.06, EmoteSound::Cloth),
    (2.20, EmoteSound::Drip),
    (3.64, EmoteSound::Pat),
    (3.82, EmoteSound::Pat),
    (4.00, EmoteSound::Pat),
    (4.20, EmoteSound::Drip),
    (4.80, EmoteSound::Drip),
    (5.02, EmoteSound::Sigh),
];
const SQUALL_WATCH: &[(f32, EmoteSound)] = &[
    (1.00, EmoteSound::Breath),
    (3.42, EmoteSound::Cloth),
    (4.05, EmoteSound::Cloth),
    (4.36, EmoteSound::Snap),
    (5.35, EmoteSound::Cloth),
    (6.10, EmoteSound::Sigh),
];
const DOWSING: &[(f32, EmoteSound)] = &[
    (3.92, EmoteSound::Snap),
    (4.32, EmoteSound::Pat),
    (5.40, EmoteSound::Breath),
];
const HAUL_LINE: &[(f32, EmoteSound)] = &[
    (1.20, EmoteSound::Rope),
    (1.95, EmoteSound::Rope),
    (2.65, EmoteSound::Rope),
    (3.30, EmoteSound::Rope),
    (4.05, EmoteSound::Breath),
    (4.30, EmoteSound::Rope),
    (4.60, EmoteSound::Snap),
    (5.08, EmoteSound::Thump),
    (5.60, EmoteSound::Sigh),
    (6.70, EmoteSound::Cloth),
];

const BILGE_PUMP: &[(f32, EmoteSound)] = &[
    (1.00, EmoteSound::PumpTuneA),
    (1.00, EmoteSound::Stamp),
    (2.00, EmoteSound::Stamp),
    (3.00, EmoteSound::PumpTuneB),
    (3.00, EmoteSound::Stamp),
    (4.00, EmoteSound::Stamp),
    (5.00, EmoteSound::PumpTuneC),
    (5.00, EmoteSound::Stamp),
    (6.00, EmoteSound::Stamp),
    (7.00, EmoteSound::PumpTuneD),
    (7.00, EmoteSound::Stamp),
    (8.52, EmoteSound::Thump),
];

/// One row per gesture, in the order of [`Emote`].
pub const EMOTES: [EmoteDef; 15] = [
    EmoteDef {
        id: "level_best",
        name: "Level Best",
        line: "Straighten the horizon",
        seconds: 5.6,
        sounds: &[
            (0.36, EmoteSound::Cloth),
            (1.30, EmoteSound::Cloth),
            (2.12, EmoteSound::Cloth),
            (3.46, EmoteSound::Breath),
            (4.10, EmoteSound::Stamp),
        ],
        ..STANDS
    },
    EmoteDef {
        id: "all_clear",
        name: "All Clear",
        line: "Signal somebody far away",
        seconds: 4.8,
        free: true,
        sounds: &[(0.55, EmoteSound::Cloth), (1.35, EmoteSound::Cloth), (2.75, EmoteSound::Cloth), (3.15, EmoteSound::Stamp), (3.72, EmoteSound::Pat)],
        ..STANDS
    },
    EmoteDef { id: "dust_off", name: "Dust Off", line: "Half the island comes off", seconds: 5.4, free: true, sounds: DUST_OFF, ..STANDS },
    EmoteDef {
        id: "kettles_on",
        name: "Kettle's On",
        line: "Warm your hands, blow, sip",
        enter: 1.2,
        seconds: 8.4,
        loops: true,
        crouch: true,
        free: true,
        sounds: KETTLES_ON,
        ..STANDS
    },
    EmoteDef {
        id: "pace_it_out",
        name: "Pace It Out",
        line: "Measure the ground in strides",
        enter: 1.1,
        // four double strides of 1.56 m
        seconds: 4.8,
        loops: true,
        speed: 1.3,
        sounds: &[(0.6, EmoteSound::Cloth), (4.1, EmoteSound::Cloth), (5.25, EmoteSound::Breath)],
        ..STANDS
    },
    EmoteDef {
        id: "hold_the_staff",
        name: "Hold the Staff",
        line: "One holds, one sights. For two",
        seconds: 7.0,
        pair: true,
        free: true,
        sounds: &[(0.76, EmoteSound::Thump), (1.55, EmoteSound::Cloth), (2.40, EmoteSound::Cloth), (3.88, EmoteSound::Cloth), (5.80, EmoteSound::Breath)],
        ..STANDS
    },
    EmoteDef {
        id: "stake_it",
        name: "Stake It",
        line: "Long, short, short, long",
        seconds: 5.2,
        sounds: STAKE_IT,
        ..STANDS
    },
    EmoteDef {
        id: "sound_the_deep",
        name: "Sound the Deep",
        line: "Deep enough",
        seconds: 6.2,
        free: true,
        sounds: SOUND_THE_DEEP,
        ..STANDS
    },
    EmoteDef {
        id: "tides_in",
        name: "Tide's In",
        line: "Wet feet",
        seconds: 5.6,
        sounds: TIDES_IN,
        ..STANDS
    },
    EmoteDef {
        id: "squall_watch",
        name: "Squall Watch",
        line: "Here it comes",
        seconds: 6.0,
        enter: 1.4,
        loops: true,
        sounds: SQUALL_WATCH,
        ..STANDS
    },
    EmoteDef {
        id: "dowsing",
        name: "Dowsing",
        line: "There is water here",
        seconds: 6.0,
        // four double strides of 1.05 m
        enter: 1.0,
        loops: true,
        speed: 0.7,
        sounds: DOWSING,
        ..STANDS
    },
    EmoteDef {
        id: "haul_line",
        name: "Haul Line",
        line: "Hand over hand. For two",
        seconds: 7.8,
        pair: true,
        sounds: HAUL_LINE,
        ..STANDS
    },
    EmoteDef {
        id: "bilge_pump",
        name: "Bilge Pump",
        line: "She's not sinking today",
        enter: 1.0,
        // sixteen beats, 120 a minute
        seconds: 8.0,
        loops: true,
        free: true,
        sounds: BILGE_PUMP,
        ..STANDS
    },
    EmoteDef {
        id: "bell_buoy",
        name: "Bell Buoy",
        line: "Rocks, never tips over",
        enter: 1.2,
        // six sways
        seconds: 7.2,
        loops: true,
        free: true,
        sounds: &[(1.20, EmoteSound::BuoyTuneA), (3.60, EmoteSound::BuoyTuneB), (6.00, EmoteSound::BuoyTuneC)],
        ..STANDS
    },
    EmoteDef {
        id: "sandpiper",
        name: "Sandpiper",
        line: "Quick feet, dry feet",
        enter: 0.8,
        // sixteen beats, 150 a minute
        seconds: 6.4,
        loops: true,
        free: true,
        sounds: &[(0.80, EmoteSound::PiperTuneA), (2.40, EmoteSound::PiperTuneB), (4.00, EmoteSound::PiperTuneC), (5.60, EmoteSound::PiperTuneD)],
        ..STANDS
    },
];

impl Emote {
    pub const ALL: [Emote; 15] = [
        Emote::LevelBest,
        Emote::AllClear,
        Emote::DustOff,
        Emote::KettlesOn,
        Emote::PaceItOut,
        Emote::HoldTheStaff,
        Emote::StakeIt,
        Emote::SoundTheDeep,
        Emote::TidesIn,
        Emote::SquallWatch,
        Emote::Dowsing,
        Emote::HaulLine,
        Emote::BilgePump,
        Emote::BellBuoy,
        Emote::Sandpiper,
    ];

    pub fn def(self) -> &'static EmoteDef {
        &EMOTES[self as usize]
    }

    /// Can be performed: switched on, and its movement is finished.
    pub fn ready(self) -> bool {
        EMOTES_ON && (self as usize) < EMOTES_READY
    }

    /// Why the figure on Home cannot show it, as a line for the wheel. None = he can.
    pub fn lacks_on_home(self) -> Option<&'static str> {
        match self {
            Emote::HaulLine => Some("Needs a mate at the other end"),
            _ if self.def().speed > 0.0 => Some("Needs room to walk. Try it on the island"),
            _ => None,
        }
    }

    /// From a saved file or a command line.
    pub fn parse(id: &str) -> Option<Emote> {
        Emote::ALL.into_iter().find(|emote| emote.def().id == id)
    }
}

impl EmoteDef {
    /// How fast it walks after `t` seconds: starts gently, then constant.
    pub fn speed_at(&self, t: f32) -> f32 {
        let u = (t / EMOTE_START).clamp(0.0, 1.0);
        self.speed * u * u * (3.0 - 2.0 * u)
    }

    /// Where in the written movement second `t` lies: a repeating gesture goes back to the end of its beginning.
    pub fn phase(&self, t: f32) -> f32 {
        let t = if t.is_finite() { t.max(0.0) } else { 0.0 };
        if self.loops && t >= self.enter { self.enter + (t - self.enter) % self.seconds } else { t.min(self.enter + self.seconds) }
    }

    /// True once a gesture that plays only once is through.
    pub fn over(&self, t: f32) -> bool {
        !self.loops && t >= self.enter + self.seconds
    }

    /// The sounds that fall between two moments, `before` not included.
    pub fn sounds_between(&self, before: f32, now: f32) -> impl Iterator<Item = EmoteSound> + '_ {
        let (a, b) = (self.phase(before), self.phase(now));
        let wrapped = b < a;
        self.sounds.iter().filter(move |s| if wrapped { s.0 > a || s.0 <= b && s.0 >= self.enter } else { s.0 > a && s.0 <= b }).map(|s| s.1)
    }
}

/// Which gesture runs, for how many seconds, and which half of a pair.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EmotePose {
    pub emote: Emote,
    pub t: f32,
    pub second: bool,
}

/// The gesture somebody is performing right now, as the simulation keeps it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Performing {
    pub pose: EmotePose,
    /// Where the body faces. A standing gesture keeps it while the view goes round; a walking one follows the view.
    pub yaw: f32,
    /// The mate of a pair, once there is one.
    pub mate: Option<crate::ActorId>,
}

/// Centre of the head and upper end of the chest, from the point between the feet, in the body's own axes (front = -Z).
pub type Carried = (Vec3, Vec3);

/// The wheel of somebody who has never chosen: up first, then clockwise. The first one is also what the very first tap of the key shows.
pub const FIRST_WHEEL: [Emote; 8] = [
    Emote::BilgePump,
    Emote::BellBuoy,
    Emote::KettlesOn,
    Emote::AllClear,
    Emote::SoundTheDeep,
    Emote::Sandpiper,
    Emote::DustOff,
    Emote::HoldTheStaff,
];

/// The wheel to choose a gesture from, as the interface draws it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EmoteWheel {
    /// Up first, then clockwise.
    pub slots: [Option<Emote>; 8],
    /// What letting go of the key would start.
    pub pick: Option<usize>,
    /// Where the pointer is: inside the unit circle, x right, y up.
    pub pointer: Vec2,
    /// He has never started a gesture: the wheel says how.
    pub hint: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gesture_has_a_row_of_its_own() {
        for (n, emote) in Emote::ALL.into_iter().enumerate() {
            let def = emote.def();
            assert_eq!(emote as usize, n);
            assert_eq!(Emote::parse(def.id), Some(emote));
            assert!(!def.name.is_empty() && !def.line.is_empty() && def.seconds > 1.0, "{emote:?}");
            assert!(def.sounds.iter().all(|s| s.0 <= def.enter + def.seconds), "{emote:?}: a sound after the end");
        }
        assert_eq!(Emote::ALL.iter().filter(|e| e.def().free).count(), 8);
        assert!(Emote::ALL.iter().all(|e| e.def().free == FIRST_WHEEL.contains(e)), "the first wheel holds what everybody has");
        assert_eq!(Emote::parse("nothing"), None);
    }

    #[test]
    fn the_repeating_part_repeats_and_the_beginning_does_not() {
        let kettle = Emote::KettlesOn.def();
        assert_eq!(kettle.phase(0.5), 0.5);
        assert!((kettle.phase(kettle.enter + kettle.seconds + 0.25) - kettle.enter - 0.25).abs() < 1e-4);
        assert!(!kettle.over(1e4));
        let once = Emote::LevelBest.def();
        assert_eq!(once.phase(99.0), once.seconds);
        assert!(once.over(once.seconds) && !once.over(once.seconds - 0.01));
        assert_eq!(once.phase(f32::NAN), 0.0);
    }

    #[test]
    fn every_sound_is_heard_once_a_round() {
        for def in &EMOTES {
            let (mut heard, step) = (0, 1.0 / 60.0);
            let frames = ((def.enter + def.seconds) / step) as usize + 2;
            for n in 0..frames {
                heard += def.sounds_between(n as f32 * step, (n + 1) as f32 * step).count();
            }
            assert!(heard >= def.sounds.len(), "{}: {heard} of {}", def.id, def.sounds.len());
        }
    }
}
