//! Things that appear with a gesture and go with it: the survey staff, the stove and the cup, the stake, the wires, the pump.
//!
//! They exist only in the picture: nothing in the simulation knows them, no shot hits them. Each is held or stands where the hands of the
//! clip expect it, so nobody has to tell an application where to draw them: [`Animator::emote_props`].
use super::emote::{self, Performer};
use super::emote_make as make;
use super::emote_things as things;
use super::*;

/// One thing in the picture. Meshes are registered as `emote/<name>` by [`register_emote_props`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EmoteProp {
    pub mesh: &'static str,
    /// From the mesh to the body's own axes, like `Animator::weapon_xform`.
    pub at: Mat4,
}

/// Adds the meshes of all props. Takes a few milliseconds.
pub fn register_emote_props(reg: &mut MeshRegistry) {
    for (name, build) in make::ALL {
        reg.add(name, build(), vec![]);
    }
}

/// Seconds a thing needs to appear, and to go when the gesture is broken off.
const COMES: f32 = 0.16;
const GOES: f32 = 0.12;
/// From the wrist to the middle of a closed fist: along the hand and out of the palm, metres.
const FIST: (f32, f32) = (0.080, 0.030);
/// The same for a flat hand that holds a cup.
const PALM: (f32, f32) = (0.085, 0.022);

/// The hands as things see them.
struct Hands<'a> {
    joints: &'a [Mat4],
}

impl Hands<'_> {
    fn point(&self, side: usize, (along, out): (f32, f32)) -> Vec3 {
        let b = binds();
        self.joints[[J::HandL, J::HandR][side] as usize].transform_point3(b.h0[side] * along + b.p0[side] * out)
    }

    /// Where the knuckles point, and the direction of the thumb's side.
    fn axes(&self, side: usize) -> (Vec3, Vec3) {
        let b = binds();
        let hand = &self.joints[[J::HandL, J::HandR][side] as usize];
        let thumb = b.h0[side].cross(b.p0[side]) * sgn(side);
        (hand.transform_vector3(b.h0[side]).normalize_or(Vec3::NEG_Z), hand.transform_vector3(thumb).normalize_or(Vec3::Y))
    }
}

/// Origin, upward direction, forward direction (made square to it).
fn stands(at: Vec3, up: Vec3, ahead: Vec3) -> Mat4 {
    let back = (up * ahead.dot(up) - ahead).normalize_or(Vec3::Z);
    Mat4::from_cols(up.cross(back).extend(0.0), up.extend(0.0), back.extend(0.0), at.extend(1.0))
}

/// 0 before `from`, 1 for as long as it is there, 0 after `till`.
fn there(t: f32, from: f32, till: f32) -> f32 {
    smoothstep(from, from + COMES, t) * (1.0 - smoothstep(till - COMES, till, t))
}

impl Animator {
    /// What has to be drawn with the gesture of this frame. Empty for everybody who performs nothing.
    pub fn emote_props(&self) -> Vec<EmoteProp> {
        let Some((emote, second, t, since)) = self.emote.seen() else { return vec![] };
        if since >= GOES {
            return vec![];
        }
        let hands = Hands { joints: &self.joints };
        let mut out = vec![];
        let def = emote.def();
        // a round has no seam: what is there at its start is there at its end
        let forever = f32::MAX;
        let mut put = |mesh: &'static str, at: Mat4, shown: f32| {
            let size = shown * (1.0 - since / GOES);
            if size > 0.01 {
                out.push(EmoteProp { mesh, at: at * Mat4::from_scale(Vec3::splat(size)) });
            }
        };
        match (emote, second) {
            (Emote::LevelBest, _) => put(make::SPIRIT_LEVEL, spirit_level(&hands, t), there(t, 0.20, 5.12)),
            (Emote::AllClear, _) => put(make::FLAG, flag(&hands), there(t, 0.06, 4.66)),
            (Emote::HoldTheStaff, false) => put(make::STAFF, staff(&hands), there(t, 0.44, 6.10)),
            (Emote::HoldTheStaff, true) => put(make::LEVEL, Mat4::from_translation(LEVEL_AT), there(t, 0.12, 6.85)),
            (Emote::KettlesOn, _) => {
                put(make::STOVE, Mat4::from_translation(STOVE_AT), there(t, 0.30, forever));
                put(make::CUP, cup(&hands, t), there(t, 0.36, forever));
            }
            (Emote::StakeIt, _) => put(make::STAKE, stake(t, self.emote.floor), there(t, 0.34, def.seconds - 0.10)),
            (Emote::SoundTheDeep, _) => {
                let (left, right) = (hands.point(L, FIST), hands.point(R, FIST));
                let high = self.emote.floor.is_some();
                let ((coil, water), lead) = (emote::line_at(t, high), emote::lead_at(t, right, high));
                put(make::COIL, Mat4::from_translation(left) * Mat4::from_scale(Vec3::splat(coil.max(0.4))), there(t, 0.12, 4.10));
                if let Some(at) = lead {
                    put(make::LEAD, stands(at, (right - at).normalize_or(Vec3::Y), Vec3::NEG_Z), there(t, 0.14, f32::MAX));
                }
                let up = there(t, emote::MARK_SHOWN.0, emote::MARK_SHOWN.1);
                if let Some(way) = water.map(|at| (at - right).normalize_or(Vec3::NEG_Y)) {
                    put(make::MARK, Mat4::from_translation(right + way * MARK_UNDER_FIST), up);
                }
                let shown = there(t, 0.14, emote::MARK_SHOWN.1) * (1.0 - since / GOES);
                // he lets go of it with the left hand when he shows the mark
                let left = if t > emote::MARK_SHOWN.0 { right } else { left };
                let line = sounding_line(left, right, lead, water);
                out.extend(line.into_iter().flatten().filter(|_| shown > 0.01).map(|(a, b)| link(a, b, shown * 0.8)));
            }
            (Emote::Dowsing, _) => {
                for side in [L, R] {
                    let (ahead, up) = hands.axes(side);
                    put(make::WIRE, stands(hands.point(side, FIST), up, ahead), there(t, 0.50, forever));
                }
            }
            (Emote::BilgePump, _) => {
                let bar = emote::pump_handle(t, def);
                put(make::PUMP, Mat4::from_translation(emote::PUMP), there(t, 0.10, forever));
                put(make::HANDLE, Mat4::from_translation(emote::PUMP.with_y(bar)), there(t, 0.10, forever));
            }
            (Emote::HaulLine, _) => {
                let shown = there(t, 0.50, 4.74) * (1.0 - since / GOES);
                out.extend(rope(&hands, self.emote.mate).into_iter().filter(|_| shown > 0.01).map(|(a, b)| link(a, b, shown * HAWSER)));
            }
            _ => {}
        }
        out
    }
}

/// Where the mark is tied to the line, metres below the fist that holds it up: clear of the forearm.
const MARK_UNDER_FIST: f32 = 0.20;
/// How deep a stake goes into open ground at most, metres: enough for a slope.
const DEEP: f32 = 0.30;

/// The stake in his ground. What is in the ground is not seen; on a `floor` only so thick (metres) it must not come out below.
pub(super) fn stake(t: f32, floor: Option<f32>) -> Mat4 {
    let top = emote::stake_top(t);
    let part = (top.y + floor.unwrap_or(DEEP)) / make::STAKE_LONG;
    Mat4::from_translation(top) * Mat4::from_scale(vec3(1.0, part.min(1.0), 1.0))
}

/// The line of the lead: from the coil through the right hand to the lead, later from the hands into the water.
fn sounding_line(left: Vec3, right: Vec3, lead: Option<Vec3>, water: Option<Vec3>) -> [Option<(Vec3, Vec3)>; 2] {
    let (upper, lower) = if left.y > right.y { (left, right) } else { (right, left) };
    [Some((upper, lower)), lead.map(|at| (right, at)).or(water.map(|at| (lower, at)))]
}

/// Who hauls alone has his line made fast to the ground here, and what is left of it lies beside.
const MADE_FAST: [Vec3; 2] = [vec3(0.32, 0.02, -2.25), vec3(0.0, 0.03, -2.05)];
/// The rope hangs at this height in the middle between them: both halves have to meet.
const ROPE_MIDDLE: f32 = 0.99;
/// So many times as thick as other lines: it has to be seen from ten metres.
const HAWSER: f32 = 2.0;

/// Pieces of the loose end, from his near fist to the ground.
const TAIL: usize = 6;

/// His half of the rope: from the middle between him and his `mate` through both fists, then loose past his hip and down behind him.
fn rope(hands: &Hands, mate: Option<Vec3>) -> Vec<(Vec3, Vec3)> {
    let (near, reaching) = (hands.point(L, FIST), hands.point(R, FIST));
    let falls = [near, near + vec3(0.20, 0.03, 0.12), (near + vec3(0.36, 0.0, 0.22)).with_y(0.30), (near + vec3(0.30, 0.0, 0.50)).with_y(0.02)];
    let on_curve = |n: usize| {
        let t = n as f32 / TAIL as f32;
        let u = 1.0 - t;
        falls[0] * (u * u * u) + falls[1] * (3.0 * u * u * t) + falls[2] * (3.0 * u * t * t) + falls[3] * (t * t * t)
    };
    let mut way = mate.map_or(MADE_FAST.to_vec(), |far| vec![(far * 0.5).with_y(ROPE_MIDDLE)]);
    way.push(reaching);
    way.extend((0..=TAIL).map(on_curve));
    way.push(falls[3] + vec3(-0.22, 0.0, 0.14));
    way.windows(2).map(|ends| (ends[0], ends[1])).collect()
}

/// A piece of rope from here to there.
fn link(a: Vec3, b: Vec3, thick: f32) -> EmoteProp {
    let way = b - a;
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    let size = vec3(thick, way.length().max(1e-3), thick);
    EmoteProp { mesh: make::ROPE, at: Mat4::from_scale_rotation_translation(size, turn, a) }
}

/// Upright through both fists. It stands on the ground as long as the hands are where they took hold of it.
fn staff(hands: &Hands) -> Mat4 {
    let (low, high) = (hands.point(L, FIST), hands.point(R, FIST));
    let up = (high - low).normalize_or(Vec3::Y);
    // the hands are written for an upright pole: only as much of their slant as a pole would have
    let up = up.lerp(Vec3::Y, 0.75).normalize_or(Vec3::Y);
    let middle = (low + high) * 0.5;
    let foot = middle - up * (STAFF_HELD / up.y.max(0.5));
    stands(foot, up, Vec3::NEG_Z)
}
/// Height of the middle between the fists over the foot of the staff, metres.
const STAFF_HELD: f32 = 1.226;

/// Seconds in which the left hand lets go of the spirit level, and in which the right one holds it straight on its own.
const LEVEL_LET_GO: (f32, f32) = (3.36, 3.48);
const LEVEL_SHOWN: (f32, f32, f32, f32) = (3.90, 4.14, 4.92, 5.10);

/// From one fist to the other, later only through the right one; its top is where the knuckles point.
fn spirit_level(hands: &Hands, t: f32) -> Mat4 {
    let (knuckles, thumb) = hands.axes(R);
    let (right, left) = (hands.point(R, FIST), hands.point(L, FIST));
    let alone = smoothstep(LEVEL_LET_GO.0, LEVEL_LET_GO.1, t);
    let (a, b, c, d) = LEVEL_SHOWN;
    let straight = smoothstep(a, b, t) * (1.0 - smoothstep(c, d, t));
    let along = (right - left).normalize_or(Vec3::X).lerp(-thumb, alone);
    let along = along.lerp(along.with_y(0.0), straight).normalize_or(Vec3::X);
    let up = knuckles.lerp(Vec3::Y, straight);
    let up = (up - along * up.dot(along)).normalize_or(Vec3::Y);
    let both = (right + left) * 0.5;
    stands(both.lerp(right - along * things::LEVEL_GRIP, alone), up, up.cross(along))
}

/// The stick carries on where the forearm ends, a little towards the thumb; the cloth hangs outwards and down from it.
fn flag(hands: &Hands) -> Mat4 {
    let (knuckles, thumb) = hands.axes(R);
    let stick = (knuckles * 0.85 + thumb * 0.45).normalize_or(Vec3::Y);
    stands(hands.point(R, FIST), stick, vec3(0.80, -0.55, 0.30))
}

/// Where the one who sights has his instrument: the eyepiece before his right eye when he bends down.
const LEVEL_AT: Vec3 = Vec3::new(0.050, 0.0, -0.375);

/// The box with stove and kettle, on the ground in front of his knee.
const STOVE_AT: Vec3 = Vec3::new(0.060, 0.0, -0.600);
/// Where the cup waits on it.
const CUP_WAITS: Vec3 = Vec3::new(0.165, things::BOX_HIGH, -0.505);

/// Side of the right palm on the cup, metres from its middle, and how far up the cup the palm lies (part of its height).
const CUP_GRIP: (f32, f32) = (0.052, 0.08);

/// Round it goes the right hand, low, so that its upper half is seen; the left one carries it from below. From when they take it until it is back.
fn cup(hands: &Hands, t: f32) -> Mat4 {
    let def = Emote::KettlesOn.def();
    let t = def.phase(t);
    let held = smoothstep(4.48, 4.74, t) * (1.0 - smoothstep(9.02, 9.26, t));
    let (ahead, thumb) = hands.axes(R);
    let up = thumb.lerp(Vec3::Y, 0.55).normalize_or(Vec3::Y);
    let foot = hands.point(R, PALM) + thumb.cross(ahead) * CUP_GRIP.0 - up * things::CUP_HIGH * CUP_GRIP.1;
    let up = Vec3::Y.lerp(up, held).normalize_or(Vec3::Y);
    stands(CUP_WAITS.lerp(foot, held), up, ahead)
}

impl Performer {
    /// The gesture to be seen: which, which half, its second, and for how long it has been over.
    fn seen(&self) -> Option<(Emote, bool, f32, f32)> {
        self.now().map(|(emote, second, t)| (emote, second, t, 0.0)).or(self.was)
    }
}
