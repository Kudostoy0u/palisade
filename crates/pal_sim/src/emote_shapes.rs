//! What a shot hits while somebody performs a gesture: head and chest follow the drawn body.
//!
//! `emote_table.rs` holds the measured places, this file reads them and eases out of them when a gesture ends. The animation tests
//! include this file as it is (`pal_character/src/emote_tests.rs`), so picture and shapes are compared for every frame.
use pal_core::{Carried, Emote, EmotePose, Vec3};

#[path = "emote_table.rs"]
mod emote_table;
use emote_table::*;

/// Seconds between two rows of the table.
const STEP: f32 = 0.1;
/// Half-life of the picture when a gesture ends (`pal_character::emote::END`), and when nothing of it is left, in seconds.
const END: f32 = 0.10;
pub const GONE: f32 = 0.8;
/// The feet need longer than the trunk by this factor.
const FEET_SLOWER: f32 = 0.45;

fn rows(emote: Emote, second: bool) -> &'static [Row] {
    match (emote, second) {
        (Emote::LevelBest, _) => LEVEL_BEST,
        (Emote::AllClear, _) => ALL_CLEAR,
        (Emote::DustOff, _) => DUST_OFF,
        (Emote::KettlesOn, _) => KETTLES_ON,
        (Emote::PaceItOut, _) => PACE_IT_OUT,
        (Emote::HoldTheStaff, false) => HOLD_THE_STAFF,
        (Emote::HoldTheStaff, true) => HOLD_THE_STAFF_SECOND,
        (Emote::StakeIt, _) => STAKE_IT,
        (Emote::SoundTheDeep, _) => SOUND_THE_DEEP,
        (Emote::TidesIn, _) => TIDES_IN,
        (Emote::SquallWatch, _) => SQUALL_WATCH,
        (Emote::Dowsing, _) => DOWSING,
        (Emote::HaulLine, false) => HAUL_LINE,
        (Emote::HaulLine, true) => HAUL_LINE_SECOND,
        (Emote::BilgePump, _) => BILGE_PUMP,
        (Emote::BellBuoy, _) => BELL_BUOY,
        (Emote::Sandpiper, _) => SANDPIPER,
    }
}

/// Where the parts of a body are that shots are measured against, from the point he stands on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Body {
    /// Centre of the head, and upper end of the chest: what `pal_core::carried` gives for everything else he does.
    pub head: Vec3,
    pub chest: Vec3,
    /// How far hips and feet are out of the middle, level. The hips of somebody who sits on the ground are lower too (y below 0).
    pub hips: Vec3,
    pub feet: Vec3,
}

/// Hips this high (metres) are so much lower than those the shapes of somebody on his feet are made for. Bent knees do not count.
fn sits(high: f32) -> f32 {
    let low = (STANDS - high).max(0.0);
    let k = ((low - 0.12) / 0.20).clamp(0.0, 1.0);
    -low * k * k * (3.0 - 2.0 * k)
}
/// Height of the hips of somebody at ease, metres.
const STANDS: f32 = 0.98;

/// The body at this moment of a gesture, in its own axes. None: nobody has measured it.
pub fn measured(pose: EmotePose) -> Option<Body> {
    let rows = rows(pose.emote, pose.second);
    let at = pose.emote.def().phase(pose.t) / STEP;
    let (now, next) = (rows.get(at as usize).or(rows.last())?, rows.get(at as usize + 1).or(rows.last())?);
    let k = at.fract();
    let x: [f32; 11] = std::array::from_fn(|n| (now[n] as f32 + (next[n] as f32 - now[n] as f32) * k) * 0.01);
    Some(Body {
        head: Vec3::new(x[0], x[1], x[2]),
        chest: Vec3::new(x[3], x[4], x[5]),
        hips: Vec3::new(x[6], if pose.emote.def().crouch { 0.0 } else { sits(x[10]) }, x[7]),
        feet: Vec3::new(x[8], 0.0, x[9]),
    })
}

/// `since` seconds after the gesture ended the trunk has flowed on towards its `usual` place, but it stands over the feet, and those have
/// to step back first.
pub fn leaving(was: Body, usual: Carried, since: f32) -> Body {
    let (trunk, feet) = (left_of_it(since), was.feet * left_of_it(since * FEET_SLOWER));
    Body {
        head: usual.0 + (was.head - was.feet - usual.0) * trunk + feet,
        chest: usual.1 + (was.chest - was.feet - usual.1) * trunk + feet,
        hips: (was.hips - was.feet) * trunk + feet,
        feet,
    }
}

/// How much of the last pose is still there `since` seconds after the gesture ended, 1 to 0.
pub fn left_of_it(since: f32) -> f32 {
    if since >= GONE {
        return 0.0;
    }
    let x = since * 1.386 / END;
    1.0 / (1.0 + x * x * (0.27 + x * (0.05 + 0.01 * x)))
}
