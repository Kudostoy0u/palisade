//! Knocked down and helped up: what the drawing and the display need to know. The rule is `pal_sim::down`.
use crate::ActorId;

/// How the body of somebody who is down, or who helps, is held. Shares run from 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DownPose {
    /// On the ground, not moving.
    Lying,
    /// On the ground, moving at up to 1.2 m/s.
    Crawling,
    /// A mate helps him up; `t` = share done.
    Revived { t: f32 },
    /// Kneels beside a mate and helps him up; `t` = share done.
    Reviving { t: f32 },
}

/// The state of one player who is down.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct DownView {
    /// Last strength, 1 when he went down, 0 when he is out.
    pub left: f32,
    /// How often he has been down in this match, this time included.
    pub times: u32,
    /// Who brought him down. None: a fall, the Squall or he himself.
    pub by: Option<ActorId>,
    /// The mate who is helping him up now.
    pub reviver: Option<ActorId>,
    /// How far that is, 0 to 1. A helper who stops loses it.
    pub done: f32,
}

/// What the display tells somebody who is down besides his strength. The app fills it every frame.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct DownHelp {
    /// The mate played by the computer who has set out to him. Of people nobody knows what they plan, so for them it stays None.
    pub coming: Option<ActorId>,
    /// His own keys for moving, or the stick; empty = nothing is said about crawling.
    pub crawl: Vec<crate::options::LessonPart>,
    /// The line about crawling stays while he is down, not only at first: his first matches.
    pub stays: bool,
}

/// Where a body on the ground can be hit, as (metres ahead of the feet's point, metres above the ground). `pal_sim` hits exactly this;
/// the animator's test `he_lies_inside_the_shapes_that_are_hit` holds the drawn figure to it.
pub struct LyingBody {
    /// Middle of the head and its radius.
    pub head: (f32, f32),
    pub head_r: f32,
    /// The trunk is a capsule from hips to chest.
    pub chest: (f32, f32),
    pub hips: (f32, f32),
    pub trunk_r: f32,
    /// The legs are a capsule from the ankles to the hips.
    pub feet: (f32, f32),
    pub legs_r: f32,
}

pub const LYING: LyingBody = LyingBody {
    head: (0.55, 0.45),
    head_r: 0.185,
    chest: (0.25, 0.35),
    hips: (-0.35, 0.28),
    trunk_r: 0.22,
    feet: (-1.05, 0.12),
    legs_r: 0.14,
};
