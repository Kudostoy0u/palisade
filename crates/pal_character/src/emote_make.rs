//! The meshes of the things that appear with gestures: names, and the simple ones. Those one looks at closely are in `emote_things.rs`.
//! Metres, origin where the thing stands or is held, up = +Y, front = -Z. Each 200 to 2500 triangles.
use super::emote_things as things;
use pal_core::{mesh::*, *};
use std::f32::consts::{PI, TAU};

pub(super) const STAFF: &str = "emote/staff";
pub(super) const STOVE: &str = "emote/stove";
pub(super) const CUP: &str = "emote/cup";
pub(super) const STAKE: &str = "emote/stake";
pub(super) const WIRE: &str = "emote/wire";
pub(super) const PUMP: &str = "emote/pump";
pub(super) const HANDLE: &str = "emote/pump_handle";
pub(super) const LEVEL: &str = "emote/level";
pub(super) const ROPE: &str = "emote/rope";
pub(super) const FLAG: &str = "emote/flag";
pub(super) const SPIRIT_LEVEL: &str = "emote/spirit_level";
pub(super) const LEAD: &str = "emote/lead";
pub(super) const COIL: &str = "emote/coil";
pub(super) const MARK: &str = "emote/mark";
pub(super) const ALL: [(&str, fn() -> MeshData); 14] = [
    (LEAD, lead),
    (COIL, coil),
    (MARK, mark),
    (ROPE, rope),
    (LEVEL, level),
    (STAFF, things::staff),
    (STOVE, things::stove),
    (CUP, things::cup),
    (FLAG, things::flag),
    (SPIRIT_LEVEL, things::spirit_level),
    (STAKE, stake),
    (WIRE, wire),
    (PUMP, pump),
    (HANDLE, pump_handle),
];

const INK: u32 = 0x27324A;
const CREAM: u32 = 0xEFE6D0;
const ORANGE: u32 = 0xE8742C;
const BRASS: u32 = 0xD8A95A;
const STEEL: u32 = 0xAEB6BA;
const WOOD: u32 = 0xB98A56;

fn bar(size: Vec3, middle: Vec3, bevel: f32, mat: Mat, colour: u32) -> MeshData {
    bbox(size, bevel, 1).at(middle).paint(mat, rgb(colour))
}

fn round(r0: f32, r1: f32, height: f32, foot: Vec3, mat: Mat, colour: u32) -> MeshData {
    cylinder(r0, r1, height, 20, 0.003).at(foot).paint(mat, rgb(colour))
}

/// Sounding lead, the origin is its eye and it hangs down from there. Bigger than a real one, so that it is seen flying.
fn lead() -> MeshData {
    let mut m = cylinder(0.052, 0.036, 0.165, 24, 0.008).at(vec3(0.0, -0.195, 0.0)).paint(Mat::MetalPainted, rgb(INK));
    m.append(&cylinder(0.0475, 0.0455, 0.040, 24, 0.003).at(vec3(0.0, -0.110, 0.0)).paint(Mat::MetalPainted, rgb(ORANGE)));
    m.append(&tube(&ring(0.020, 0.0, 14, Vec3::NEG_Y * 0.016), &[0.0065], 8).paint(Mat::MetalBare, rgb(BRASS)));
    m
}

/// A closed circle of `points` points across X, its middle at `middle`; `rise` lifts it on the way round.
fn ring(radius: f32, rise: f32, points: usize, middle: Vec3) -> Vec<Vec3> {
    let at = |n: usize| (n as f32 / points as f32, n as f32 / points as f32 * TAU);
    (0..=points).map(at).map(|(u, a)| middle + vec3(a.sin() * radius, a.cos() * radius, rise * u)).collect()
}

/// Three loops of line hanging from a fist, which is the origin.
fn coil() -> MeshData {
    let mut m = MeshData::new();
    for (radius, x) in [(0.105, -0.016), (0.120, 0.0), (0.098, 0.017)] {
        m.append(&tube(&ring(radius, 0.010, 28, vec3(0.0, -radius, x)), &[0.0095], 8).paint(Mat::Fabric, rgb(0xC9B184)));
    }
    m
}

/// The mark on the line: two leather strips and a red one, hanging from the origin. Broad enough to be counted from afar.
fn mark() -> MeshData {
    let mut m = round(0.016, 0.016, 0.030, vec3(0.0, -0.015, 0.0), Mat::Fabric, CREAM);
    for (x, long, colour) in [(-0.075, 0.300, ORANGE), (0.0, 0.370, 0xD6402F), (0.075, 0.300, ORANGE)] {
        let strip = [vec3(0.0, 0.0, 0.0), vec3(x * 0.8, -0.050, 0.006), vec3(x, -long * 0.6, -0.008), vec3(x * 1.25, -long, 0.010)];
        m.append(&loft(&strip, |_, a| vec2(a.cos() * 0.034, a.sin() * 0.003), 10).paint(Mat::Fabric, rgb(colour)));
    }
    m
}

/// Boundary stake with a painted head and a strip of cloth. The origin is its top, so it can go down blow by blow.
pub(super) const STAKE_LONG: f32 = 1.24;
fn stake() -> MeshData {
    let mut m = bar(vec3(0.044, STAKE_LONG, 0.044), vec3(0.0, -STAKE_LONG * 0.5, 0.0), 0.004, Mat::WoodRough, WOOD);
    m.append(&bar(vec3(0.047, 0.10, 0.047), vec3(0.0, -0.051, 0.0), 0.005, Mat::WoodPainted, ORANGE));
    m.append(&bar(vec3(0.050, 0.020, 0.050), vec3(0.0, -0.135, 0.0), 0.004, Mat::Fabric, CREAM));
    let strip: Vec<Vec3> = [(0.024, -0.135, 0.0), (0.060, -0.150, 0.010), (0.090, -0.185, 0.0), (0.108, -0.235, 0.014)].map(|p| vec3(p.0, p.1, p.2)).to_vec();
    m.append(&loft(&strip, |_, a| vec2(a.cos() * 0.0025, a.sin() * 0.012), 8).paint(Mat::Fabric, rgb(CREAM)));
    m
}

/// Bent brass wire: the short end goes through the fist, the long one looks ahead and has a red bead so that it can be seen.
fn wire() -> MeshData {
    let path = [vec3(0.0, -0.085, 0.0), vec3(0.0, 0.055, 0.0), vec3(0.0, 0.074, -0.006), vec3(0.0, 0.080, -0.024), vec3(0.0, 0.080, -0.200), vec3(0.0, 0.076, -0.400)];
    let mut m = tube(&path, &[0.0032], 8).paint(Mat::MetalBare, rgb(BRASS));
    m.append(&sphere(0.013, 14).at(vec3(0.0, 0.076, -0.405)).paint(Mat::MetalPainted, rgb(0xD6402F)));
    m.append(&sphere(0.007, 10).at(vec3(0.0, -0.087, 0.0)).paint(Mat::MetalBare, rgb(BRASS)));
    m
}

/// Hand pump of a boat: foot, barrel with brass bands, spout to the side with a drop of water at it.
fn pump() -> MeshData {
    const HIGH: f32 = 0.62;
    let mut m = bar(vec3(0.26, 0.030, 0.22), vec3(0.0, 0.015, 0.0), 0.006, Mat::WoodPlanks, WOOD);
    m.append(&round(0.075, 0.070, HIGH - 0.03, vec3(0.0, 0.03, 0.0), Mat::MetalPainted, INK));
    for y in [0.06, 0.32, HIGH - 0.035] {
        m.append(&round(0.080, 0.080, 0.030, vec3(0.0, y, 0.0), Mat::MetalBare, BRASS));
    }
    m.append(&round(0.026, 0.020, 0.030, vec3(0.0, HIGH, 0.0), Mat::MetalBare, STEEL));
    let spout = [vec3(0.060, 0.47, 0.0), vec3(0.150, 0.475, 0.0), vec3(0.195, 0.455, 0.0), vec3(0.208, 0.405, 0.0)];
    m.append(&tube(&spout, &[0.030, 0.028, 0.027, 0.029], 14).paint(Mat::MetalPainted, rgb(ORANGE)));
    m
}

/// Cross bar and rod of the pump. The origin is the middle of the bar; the rod is long enough to end in the barrel at every height.
fn pump_handle() -> MeshData {
    let mut m = round(0.011, 0.011, 0.72, vec3(0.0, -0.72, 0.0), Mat::MetalBare, STEEL);
    m.append(&cylinder(0.0145, 0.0145, 0.44, 14, 0.004).rz(PI * 0.5).at(vec3(0.22, 0.0, 0.0)).paint(Mat::WoodPainted, rgb(WOOD)));
    m.append(&round(0.022, 0.022, 0.044, vec3(0.0, -0.022, 0.0), Mat::MetalBare, BRASS));
    for x in [-0.222, 0.222] {
        m.append(&sphere(0.019, 14).at(vec3(x, 0.0, 0.0)).paint(Mat::MetalBare, rgb(BRASS)));
    }
    m
}

/// One metre of rope, three strands. It is stretched to the length of the piece that is needed.
fn rope() -> MeshData {
    let mut m = MeshData::new();
    for strand in 0..3 {
        let turn = strand as f32 / 3.0 * TAU;
        let path: Vec<Vec3> = (0..=36).map(|n| n as f32 / 36.0).map(|y| (y, turn + y * 9.0 * TAU)).map(|(y, a)| vec3(a.cos() * 0.0075, y, a.sin() * 0.0075)).collect();
        m.append(&tube(&path, &[0.0088], 6).paint(Mat::Fabric, rgb(0xC9B184)));
    }
    m
}

/// Height of the telescope's axis over the ground.
pub(super) const SIGHT_HIGH: f32 = 1.49;

/// Surveyor's level on three wooden legs. The eyepiece is at the back, the big lens in front.
fn level() -> MeshData {
    const HEAD: f32 = SIGHT_HIGH - 0.085;
    let mut m = round(0.062, 0.055, 0.022, vec3(0.0, HEAD - 0.022, 0.0), Mat::MetalPainted, INK);
    for n in 0..3 {
        // one leg ahead, two beside him
        let a = n as f32 / 3.0 * TAU - PI * 0.5;
        let out = vec3(a.cos(), 0.0, a.sin());
        let (top, foot) = (out * 0.048 + Vec3::Y * (HEAD - 0.030), out * 0.330 + Vec3::Y * 0.10);
        m.append(&tube(&[top, foot], &[0.015, 0.012], 10).paint(Mat::WoodPainted, rgb(ORANGE)));
        m.append(&tube(&[top.lerp(foot, 0.55), out * 0.360 + Vec3::Y * 0.06], &[0.0095, 0.0085], 8).paint(Mat::WoodRough, rgb(WOOD)));
        m.append(&tube(&[out * 0.355 + Vec3::Y * 0.075, out * 0.385], &[0.011, 0.002], 8).paint(Mat::MetalBare, rgb(STEEL)));
        m.append(&sphere(0.016, 12).at(top.lerp(foot, 0.55)).paint(Mat::MetalBare, rgb(BRASS)));
    }
    m.append(&round(0.034, 0.034, 0.030, vec3(0.0, HEAD, 0.0), Mat::MetalBare, BRASS));
    m.append(&bar(vec3(0.058, 0.050, 0.110), vec3(0.0, HEAD + 0.052, 0.0), 0.010, Mat::MetalPainted, 0x3E7D8C));
    // the telescope lies along Z: its cylinders are made upright and laid down with their top forward
    for (r0, r1, long, from, mat, colour) in [
        (0.021, 0.021, 0.17, 0.085, Mat::MetalPainted, 0x3E7D8C),
        (0.026, 0.030, 0.050, -0.080, Mat::MetalPainted, INK),
        (0.013, 0.015, 0.042, 0.120, Mat::MetalPainted, INK),
        (0.0155, 0.0155, 0.010, 0.127, Mat::MetalBare, BRASS),
        (0.024, 0.024, 0.004, -0.1285, Mat::Flat, 0x9CC7D6),
    ] {
        m.append(&cylinder(r0, r1, long, 20, 0.002).rx(-PI * 0.5).at(vec3(0.0, SIGHT_HIGH, from)).paint(mat, rgb(colour)));
    }
    // the screw he turns
    m.append(&cylinder(0.015, 0.015, 0.018, 14, 0.003).rz(-PI * 0.5).at(vec3(0.029, SIGHT_HIGH - 0.030, 0.015)).paint(Mat::MetalBare, rgb(BRASS)));
    m
}
