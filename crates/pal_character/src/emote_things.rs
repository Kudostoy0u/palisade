//! Models of the things a gesture brings along: levelling staff, camp stove with its kettle, cup, signal flag, spirit level.
//!
//! Only shapes and colours: where a thing stands or is held, and when it appears, is written in `emote_props.rs`. Everything is ours, tools of people
//! who survey, salvage and brew tea on a box. Metres, up = +Y, front = -Z. Each has 600 to 2500 triangles; a mesh is painted by material and
//! vertex colour like the small things of the island, so no texture has to be baked or loaded for it.
use pal_core::{math::*, mesh::*, *};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Height of the box the stove stands on, and of the cup. The clips of the hands are written for both.
pub const BOX_HIGH: f32 = 0.300;
pub const CUP_HIGH: f32 = 0.101;

const INK: u32 = 0x27324A;
const CREAM: u32 = 0xEFE6D0;
const ORANGE: u32 = 0xE8742C;
const BRASS: u32 = 0xD8A95A;
const STEEL: u32 = 0xAEB6BA;
const WOOD: u32 = 0xB98A56;
const LEATHER: u32 = 0x7A4A2C;
const GLASS: u32 = 0xA9DB6E;
const BUBBLE: u32 = 0xF6FBE4;

// ---------- shapes that every thing here uses ----------

/// Flat board, `size.y` along its grain, its two broad faces chamfered: 28 triangles where a bevelled box has 108.
fn board(size: Vec3, bevel: f32) -> MeshData {
    let (x, y) = (size.x * 0.5, size.y * 0.5);
    extrude(&[vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)], size.z, bevel)
}

/// Painted rectangle on a surface that looks to +Z.
fn decal(size: Vec2, middle: Vec3, colour: u32) -> MeshData {
    let mut m = MeshData::new();
    for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
        let p = vec2(x * size.x, y * size.y);
        m.verts.push(Vertex::new(p.extend(0.0) + middle, Vec3::Z, vec2(p.x, -p.y)));
    }
    m.idx = vec![0, 1, 2, 0, 2, 3];
    m.paint(Mat::Flat, rgb(colour))
}

/// A numeral of straight strokes, `size.y` high, on a surface that looks to +Z.
fn numeral(n: u32, size: Vec2, middle: Vec3, colour: u32) -> MeshData {
    // strokes: top, upper right, lower right, bottom, lower left, upper left, middle
    const STROKES: [u8; 10] = [0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111, 0b1111111, 0b1101111];
    let thick = size.x * 0.32;
    let (x, y) = ((size.x - thick) * 0.5, (size.y - thick) * 0.5);
    let (lying, standing) = (vec2(size.x, thick), vec2(thick, size.y * 0.5));
    let places = [(0.0, y, lying), (x, size.y * 0.25, standing), (x, size.y * -0.25, standing), (0.0, -y, lying), (-x, size.y * -0.25, standing), (-x, size.y * 0.25, standing), (0.0, 0.0, lying)];
    let mut m = MeshData::new();
    for (i, (x, y, size)) in places.into_iter().enumerate() {
        if STROKES[(n % 10) as usize] >> i & 1 == 1 {
            // the lying strokes a hair lower, so that crossing ones never share a plane
            m.append(&decal(size, middle + vec3(x, y, if size.x > size.y { 0.0 } else { 0.0002 }), colour));
        }
    }
    m
}

fn turned(profile: &[(f32, f32)], segs: u32, mat: Mat, colour: u32) -> MeshData {
    lathe(&profile.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>(), segs).paint(mat, rgb(colour))
}

/// The same on the far side.
fn both_faces(m: MeshData) -> MeshData {
    m.clone().with(m.ry(PI))
}

// ---------- levelling staff ----------

/// Levelling staff, 2 m, origin at its foot. Per decimetre a comb of 2 cm teeth and the number; ink up to one metre, orange above it, on both faces.
pub fn staff() -> MeshData {
    const WIDE: f32 = 0.046;
    const FACE: f32 = 0.0124;
    let mut m = turned(&[(0.0, 0.0), (0.012, 0.0), (0.020, 0.010), (0.024, 0.014), (0.024, 0.052), (0.0, 0.052)], 14, Mat::MetalBare, BRASS);
    m.append(&board(vec3(WIDE, 1.92, 0.024), 0.003).at(Vec3::Y * 1.01).paint(Mat::WoodPainted, rgb(CREAM)));

    let mut scale = MeshData::new();
    for n in 1..19u32 {
        let y = n as f32 * 0.10;
        let colour = if n < 10 { INK } else { ORANGE };
        for tooth in 0..3 {
            scale.append(&decal(vec2(0.021, 0.020), vec3(0.0105, y + 0.010 + tooth as f32 * 0.040, FACE), colour));
        }
        scale.append(&decal(vec2(0.0055, 0.060), vec3(0.01825, y + 0.050, FACE + 0.0002), colour));
        scale.append(&numeral(n, vec2(0.0150, 0.040), vec3(-0.0115, y + 0.050, FACE), colour));
    }
    m.append(&both_faces(scale));

    // where the two halves are joined: a band and a clasp on the edge
    m.append(&board(vec3(0.052, 0.018, 0.030), 0.003).at(Vec3::Y * 1.0).paint(Mat::MetalBare, rgb(BRASS)));
    m.append(&board(vec3(0.007, 0.060, 0.014), 0.002).at(vec3(0.0265, 1.012, 0.0)).paint(Mat::MetalBare, rgb(STEEL)));
    m.append(&board(vec3(0.056, 0.022, 0.034), 0.004).at(Vec3::Y * 1.975).paint(Mat::MetalBare, rgb(BRASS)));

    // round level on a bracket at the back: he watches its bubble
    let cup = vec3(0.0, 1.520, 0.036);
    m.append(&board(vec3(0.030, 0.046, 0.005), 0.001).at(vec3(0.0, 1.512, 0.0145)).paint(Mat::MetalBare, rgb(BRASS)));
    m.append(&turned(&[(0.0, 0.0), (0.019, 0.0), (0.021, 0.003), (0.021, 0.012), (0.017, 0.014), (0.017, 0.011)], 16, Mat::MetalBare, BRASS).at(cup));
    m.append(&turned(&[(0.017, 0.011), (0.010, 0.0145), (0.0, 0.0155)], 16, Mat::Plastic, GLASS).emissive(30).at(cup));
    m.append(&turned(&[(0.005, 0.0150), (0.0, 0.0168)], 10, Mat::Plastic, BUBBLE).at(cup));
    m
}

// ---------- stove, kettle, cup ----------

/// Salvage box as a table, on it a small petrol stove with its flame, the kettle, and a tin of tea. The right front corner stays free for the cup.
pub fn stove() -> MeshData {
    let burner = vec3(-0.085, BOX_HIGH, 0.0);
    let mut m = salvage_box();
    m.append(&petrol_stove().at(burner));
    m.append(&kettle().at(burner + Vec3::Y * 0.084));
    let tin = vec3(0.150, BOX_HIGH, -0.080);
    m.append(&turned(&[(0.032, 0.0), (0.032, 0.056), (0.034, 0.056), (0.034, 0.072), (0.0, 0.072)], 10, Mat::MetalPainted, 0x3E7D8C).at(tin));
    m.append(&turned(&[(0.0330, 0.016), (0.0330, 0.042)], 10, Mat::MetalPainted, CREAM).at(tin));
    m.bake_ao(24, 0.12, true)
}

/// Box of planks with a gap between them, irons at the lid's corners, a rope at each end.
fn salvage_box() -> MeshData {
    const LONG: f32 = 0.46;
    const DEEP: f32 = 0.28;
    let tones = [WOOD, 0xA87A48, 0xC59A66];
    let mut m = bbox(vec3(LONG - 0.024, BOX_HIGH - 0.03, DEEP - 0.024), 0.0, 1).at(Vec3::Y * (BOX_HIGH * 0.5)).paint(Mat::Flat, rgb(0x3A2A1C));
    let mut half = MeshData::new();
    for row in 0..3usize {
        let y = 0.049 + row as f32 * 0.092;
        // the grain runs along the plank: drawn upright, then laid down
        half.append(&board(vec3(0.088, LONG, 0.012), 0.002).rz(FRAC_PI_2).at(vec3(0.0, y, DEEP * 0.5 - 0.006)).paint(Mat::WoodRough, rgb(tones[row])));
        half.append(&board(vec3(0.088, DEEP - 0.024, 0.012), 0.002).rz(FRAC_PI_2).ry(FRAC_PI_2).at(vec3(LONG * 0.5 - 0.006, y, 0.0)).paint(Mat::WoodRough, rgb(tones[(row + 1) % 3])));
    }
    for x in [-0.196, 0.196] {
        half.append(&board(vec3(0.034, BOX_HIGH - 0.026, 0.010), 0.002).at(vec3(x, BOX_HIGH * 0.5 - 0.012, DEEP * 0.5 + 0.005)).paint(Mat::MetalPainted, rgb(INK)));
    }
    let end = LONG * 0.5;
    let rope = [(0.0, 0.200, -0.062), (0.015, 0.190, -0.056), (0.018, 0.163, -0.030), (0.019, 0.155, 0.0), (0.018, 0.163, 0.030), (0.015, 0.190, 0.056), (0.0, 0.200, 0.062)].map(|p: (f32, f32, f32)| vec3(end + p.0, p.1, p.2));
    half.append(&tube(&rope, &[0.0065], 5).paint(Mat::Fabric, rgb(0xC9B184)));
    // its number, as on every box of the salvage store
    half.append(&numeral(4, vec2(0.036, 0.070), vec3(-0.026, 0.141, DEEP * 0.5 + 0.0006), INK));
    half.append(&numeral(7, vec2(0.036, 0.070), vec3(0.026, 0.141, DEEP * 0.5 + 0.0006), INK));
    m.append(&both_faces(half));

    for row in 0..4usize {
        let z = (row as f32 - 1.5) * 0.0752;
        m.append(&board(vec3(0.0730, 0.48, 0.022), 0.0025).rx(-FRAC_PI_2).ry(FRAC_PI_2).at(vec3(0.0, BOX_HIGH - 0.011, z)).paint(Mat::WoodRough, rgb([0xCBA06C, 0xBE925E, 0xD2A974, 0xC4985F][row])));
    }
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.append(&board(vec3(0.044, 0.025, 0.044), 0.002).at(vec3(x * 0.2205, BOX_HIGH - 0.0115, z * 0.1305)).paint(Mat::MetalPainted, rgb(INK)));
    }
    m
}

/// Brass tank with pump and valve, burner with five flames, three legs that carry the pot. Origin under the tank; the pot stands at 0.084.
fn petrol_stove() -> MeshData {
    let mut m = turned(&[(0.0, 0.002), (0.046, 0.002), (0.053, 0.009), (0.053, 0.022), (0.046, 0.032), (0.022, 0.037), (0.012, 0.039), (0.012, 0.044)], 14, Mat::MetalBare, BRASS);
    m.append(&turned(&[(0.012, 0.043), (0.026, 0.047), (0.028, 0.052), (0.024, 0.056), (0.0, 0.056)], 10, Mat::MetalBare, 0x6E6A66));
    // pump at the side, a red valve wheel in front of it
    m.append(&tube(&[vec3(0.046, 0.018, 0.0), vec3(0.076, 0.018, 0.0)], &[0.0060], 8).paint(Mat::MetalBare, rgb(STEEL)));
    m.append(&tube(&[vec3(0.076, 0.018, 0.0), vec3(0.083, 0.018, 0.0)], &[0.0105], 10).paint(Mat::MetalBare, rgb(BRASS)));
    m.append(&tube(&[vec3(0.010, 0.041, 0.010), vec3(0.018, 0.041, 0.068)], &[0.0032], 6).paint(Mat::MetalBare, rgb(STEEL)));
    m.append(&tube(&[vec3(0.018, 0.041, 0.066), vec3(0.0188, 0.041, 0.072)], &[0.0110], 10).paint(Mat::MetalPainted, rgb(0xC23A2C)));
    for n in 0..3 {
        let a = n as f32 / 3.0 * TAU + 0.5;
        let out = vec3(a.cos(), 0.0, a.sin());
        m.append(&tube(&[out * 0.064, out * 0.061 + Vec3::Y * 0.076, out * 0.054 + Vec3::Y * 0.0815, out * 0.020 + Vec3::Y * 0.0815], &[0.0032], 6).paint(Mat::MetalBare, rgb(STEEL)));
    }
    for n in 0..5 {
        let a = n as f32 / 5.0 * TAU;
        let at = vec3(a.cos() * 0.023, 0.053, a.sin() * 0.023);
        m.append(&turned(&[(0.0, 0.0), (0.0085, 0.006), (0.0050, 0.017), (0.0, 0.027)], 6, Mat::Emissive, 0xFFB13B).at(at));
    }
    m
}

/// Enamel kettle: soot under it, an ink rim, a lid with a wooden knob, a bow with a wooden grip. Origin under its foot, the grip 0.158 above it.
pub fn kettle() -> MeshData {
    const BOW: f32 = 0.076;
    let mut m = turned(&[(0.0, 0.0), (0.070, 0.0), (0.080, 0.007), (0.0825, 0.016)], 20, Mat::MetalPainted, 0x4A2A20);
    m.append(&turned(&[(0.0825, 0.016), (0.0830, 0.030), (0.0800, 0.050), (0.0710, 0.070), (0.0580, 0.084)], 20, Mat::MetalPainted, ORANGE));
    m.append(&turned(&[(0.0580, 0.083), (0.0612, 0.086), (0.0600, 0.0905), (0.0560, 0.0905)], 20, Mat::MetalPainted, INK));
    m.append(&turned(&[(0.0560, 0.0895), (0.0350, 0.0985), (0.0080, 0.1020)], 20, Mat::MetalPainted, 0xD4642A));
    m.append(&turned(&[(0.0070, 0.1010), (0.0125, 0.1080), (0.0110, 0.1150), (0.0, 0.1180)], 10, Mat::WoodPainted, 0x6B4326));
    let spout = [vec3(-0.066, 0.028, 0.0), vec3(-0.094, 0.044, 0.0), vec3(-0.108, 0.070, 0.0), vec3(-0.125, 0.096, 0.0)];
    m.append(&tube(&spout, &[0.0185, 0.0140, 0.0105, 0.0090], 10).paint(Mat::MetalPainted, rgb(ORANGE)));
    m.append(&tube(&[spout[3] - vec3(-0.0012, 0.0020, 0.0), spout[3] + vec3(-0.0022, 0.0032, 0.0)], &[0.0108], 10).paint(Mat::MetalPainted, rgb(INK)));
    for x in [-1.0f32, 1.0] {
        m.append(&board(vec3(0.010, 0.022, 0.014), 0.002).at(vec3(x * 0.0635, BOW, 0.0)).paint(Mat::MetalPainted, rgb(INK)));
    }
    let bow: Vec<Vec3> = (0..=10).map(|n| n as f32 / 10.0 * PI).map(|a| vec3(a.cos() * 0.064, BOW + a.sin() * 0.082, 0.0)).collect();
    m.append(&tube(&bow, &[0.0036], 6).paint(Mat::MetalBare, rgb(STEEL)));
    let grip: Vec<Vec3> = [0.36f32, 0.43, 0.50, 0.57, 0.64].map(|t| t * PI).map(|a| vec3(a.cos() * 0.064, BOW + a.sin() * 0.082, 0.0)).to_vec();
    m.append(&tube(&grip, &[0.0070, 0.0092, 0.0096, 0.0092, 0.0070], 8).paint(Mat::WoodPainted, rgb(0x6B4326)));
    m
}

/// Enamel mug in coral: cream rim, a band below it, ink foot, a strap as its handle at the right, tea in it. Origin under its foot.
pub fn cup() -> MeshData {
    const R: f32 = 0.047;
    const H: f32 = CUP_HIGH;
    let mut m = turned(&[(0.0, 0.002), (R - 0.006, 0.002), (R - 0.005, 0.0), (R - 0.001, 0.002), (R, 0.007)], 24, Mat::MetalPainted, INK);
    m.append(&turned(&[(R, 0.007), (R, 0.073)], 24, Mat::MetalPainted, ORANGE));
    m.append(&turned(&[(R, 0.073), (R, 0.084)], 24, Mat::MetalPainted, CREAM));
    m.append(&turned(&[(R, 0.084), (R, H - 0.006)], 24, Mat::MetalPainted, ORANGE));
    m.append(&turned(&[(R, H - 0.006), (R + 0.0024, H - 0.004), (R + 0.0020, H - 0.0005), (R - 0.0010, H), (R - 0.0035, H - 0.004)], 24, Mat::MetalPainted, CREAM));
    m.append(&turned(&[(R - 0.0035, H - 0.004), (R - 0.0035, H - 0.022)], 24, Mat::MetalPainted, 0xDAD0B8));
    m.append(&turned(&[(R - 0.0035, H - 0.022), (0.0, H - 0.0225)], 24, Mat::Plastic, 0x7A3F1C));
    // strap: a half ring cut from sheet, its ends folded against the wall
    let ring = |r: f32, up: bool| (0..=10).map(move |n| (n as f32 / 10.0 - 0.5) * PI * if up { 1.0 } else { -1.0 }).map(move |a| vec2(R - 0.001 + a.cos() * r, H * 0.47 + a.sin() * (r + 0.001)));
    let strap: Vec<Vec2> = ring(0.0290, true).chain(ring(0.0255, false)).collect();
    m.append(&extrude(&strap, 0.012, 0.001).paint(Mat::MetalPainted, rgb(INK)));
    m.bake_ao(24, 0.05, false)
}

// ---------- signal flag ----------

/// Signal flag, origin in the middle of the fist, stick upwards, cloth towards -Z in one fixed wave. Orange with a cream band, one corner clipped.
pub fn flag() -> MeshData {
    let mut m = turned(&[(0.0125, -0.056), (0.0125, 0.056), (0.0105, 0.066), (0.0085, 0.470)], 12, Mat::WoodPainted, WOOD);
    m.append(&turned(&[(0.0, -0.124), (0.010, -0.120), (0.0140, -0.108), (0.0110, -0.094), (0.0125, -0.088), (0.0125, -0.056)], 12, Mat::MetalBare, BRASS));
    m.append(&turned(&[(0.0085, 0.468), (0.0125, 0.474), (0.0130, 0.484), (0.0060, 0.494), (0.0, 0.496)], 12, Mat::MetalBare, BRASS));
    // cord round the grip, held by the fist
    for n in 0..7 {
        let y = -0.048 + n as f32 * 0.016;
        m.append(&turned(&[(0.0120, y - 0.0066), (0.0136, y), (0.0120, y + 0.0066)], 12, Mat::Fabric, if n % 6 == 0 { INK } else { 0xC9B184 }));
    }
    // sleeve on the stick, then three fields of cloth
    m.append(&turned(&[(0.0085, TOP - HIGH + 0.004), (0.0122, TOP - HIGH + 0.006), (0.0118, TOP - 0.006), (0.0085, TOP - 0.004)], 12, Mat::Fabric, CREAM));
    for (from, till, colour) in [(0.0, 0.125, ORANGE), (0.125, 0.235, CREAM), (0.235, LONG, ORANGE)] {
        m.append(&cloth(from, till).paint(Mat::Fabric, rgb(colour)));
    }
    m
}

/// Upper edge of the cloth over the fist, its height, its length from the stick.
const TOP: f32 = 0.458;
const HIGH: f32 = 0.320;
const LONG: f32 = 0.400;

/// Point of the cloth: `s` metres from the stick, `t` 0 lower .. 1 upper edge. The wave grows towards the free end and runs a little ahead at the top.
fn cloth_at(s: f32, t: f32) -> Vec3 {
    let clipped = 0.090 * saturate((s - (LONG - 0.090)) / 0.090);
    let y = lerp(TOP - HIGH + clipped, TOP, t) - 0.10 * s * s;
    let wave = 0.032 * smoothstep(0.0, 0.30, s) * (s * 21.0 + t * 0.9).sin() + 0.010 * (s * 9.0 - t * 2.0).sin() * s / LONG;
    vec3(wave, y, -0.010 - s * 0.965)
}

/// Both sides of the cloth between two distances from the stick, with a hem round its edge.
fn cloth(from: f32, till: f32) -> MeshData {
    const ROWS: u32 = 8;
    let columns = ((till - from) / 0.0205).ceil() as u32;
    let mut m = MeshData::new();
    for side in [1.0f32, -1.0] {
        let first = m.verts.len() as u32;
        for i in 0..=columns {
            let s = lerp(from, till, i as f32 / columns as f32);
            for j in 0..=ROWS {
                let t = j as f32 / ROWS as f32;
                const D: f32 = 0.002;
                let (along, up) = (cloth_at(s + D, t) - cloth_at(s - D, t), cloth_at(s, t + D) - cloth_at(s, t - D));
                let normal = up.cross(along).normalize_or(Vec3::X) * side;
                m.verts.push(Vertex::new(cloth_at(s, t) + normal * 0.0012, normal, vec2(s, -t * HIGH)));
            }
        }
        for i in 0..columns {
            for j in 0..ROWS {
                let a = first + i * (ROWS + 1) + j;
                let q = [a, a + 1, a + ROWS + 2, a + ROWS + 1];
                m.idx.extend(if side > 0.0 { [q[0], q[1], q[2], q[0], q[2], q[3]] } else { [q[0], q[2], q[1], q[0], q[3], q[2]] });
            }
        }
    }
    m
}

// ---------- spirit level ----------

/// From the middle of the spirit level to the middle of each of its two grips, metres.
pub const LEVEL_GRIP: f32 = 0.205;

/// Builder's level, 1 m along X, origin in its middle at the height of the two grips, bubbles upwards, the same on both faces. A grip is
/// 28 x 27 mm so that a fist closes round it.
pub fn spirit_level() -> MeshData {
    const HALF: f32 = 0.500;
    const FOOT: f32 = -0.014;
    const HEAD: f32 = 0.050;
    const THICK: f32 = 0.025;
    // the notch over a grip: half its width below and above, and the height of its floor
    const NOTCH: (f32, f32, f32) = (0.052, 0.074, 0.013);
    let (low, high, floor) = NOTCH;
    let outline = [
        (-HALF, FOOT), (HALF, FOOT), (HALF, HEAD),
        (LEVEL_GRIP + high, HEAD), (LEVEL_GRIP + low, floor), (LEVEL_GRIP - low, floor), (LEVEL_GRIP - high, HEAD),
        (-LEVEL_GRIP + high, HEAD), (-LEVEL_GRIP + low, floor), (-LEVEL_GRIP - low, floor), (-LEVEL_GRIP - high, HEAD),
        (-HALF, HEAD),
    ];
    let mut m = extrude(&outline.map(|p| vec2(p.0, p.1)), THICK, 0.0025).paint(Mat::WoodPainted, rgb(ORANGE));
    // shoe along the straight edge, plates at both ends
    m.append(&board(vec3(0.022, HALF * 2.0 + 0.008, 0.004), 0.001).rz(FRAC_PI_2).rx(FRAC_PI_2).at(vec3(0.0, FOOT - 0.0005, 0.0)).paint(Mat::MetalBare, rgb(BRASS)));
    for x in [-1.0f32, 1.0] {
        m.append(&board(vec3(0.030, HEAD - FOOT + 0.004, 0.007), 0.002).ry(FRAC_PI_2).at(vec3(x * (HALF + 0.001), (HEAD + FOOT) * 0.5, 0.0)).paint(Mat::MetalBare, rgb(BRASS)));
        // a cream band near each end, to be seen from far off
        m.append(&board(vec3(0.060, HEAD - FOOT + 0.002, 0.0270), 0.001).at(vec3(x * 0.410, (HEAD + FOOT) * 0.5, 0.0)).paint(Mat::WoodPainted, rgb(0xEFE6D0)));
        let wrap = [(-0.0480, -0.0140), (0.0480, -0.0140), (0.0480, 0.0140), (-0.0480, 0.0140)];
        let leather = extrude(&wrap.map(|p| vec2(p.0, p.1)), 0.0270, 0.0050).paint(Mat::Leather, rgb(LEATHER));
        m.append(&leather.at(vec3(x * LEVEL_GRIP, 0.0, 0.0)));
        for n in -2..=2 {
            let at = vec3(x * LEVEL_GRIP + n as f32 * 0.0180, 0.0, 0.0);
            m.append(&board(vec3(0.0016, 0.0286, 0.0276), 0.0048).at(at).paint(Mat::Leather, rgb(0x4E2E1C)));
        }
    }
    m.append(&both_faces_of_level(THICK * 0.5));
    m
}

/// Long vial left of the middle, round one right of it. Turned to the far face they would change arms, so each face gets its own.
fn both_faces_of_level(face: f32) -> MeshData {
    const LONG_AT: Vec2 = Vec2::new(-0.055, 0.0180);
    const ROUND_AT: Vec2 = Vec2::new(0.065, 0.0180);
    let mut m = MeshData::new();
    for side in [1.0f32, -1.0] {
        let look = if side > 0.0 { 0.0 } else { PI };
        let at = |p: Vec2, out: f32| vec3(p.x, p.y, side * (face + out));
        // brass frame, dark bed, the glass lying in it, two marks and the bubble between them
        m.append(&board(vec3(0.030, 0.070, 0.003), 0.001).rz(FRAC_PI_2).at(at(LONG_AT, 0.0010)).paint(Mat::MetalBare, rgb(BRASS)));
        m.append(&decal(vec2(0.062, 0.022), vec3(0.0, 0.0, 0.0028), 0x232A33).ry(look).at(at(LONG_AT, 0.0)));
        let glass = [vec3(-0.028, 0.0, 0.0), vec3(-0.026, 0.0, 0.0), vec3(0.026, 0.0, 0.0), vec3(0.028, 0.0, 0.0)].map(|p| p + at(LONG_AT, 0.0010));
        m.append(&tube(&glass, &[0.0050, 0.0078, 0.0078, 0.0050], 12).paint(Mat::Plastic, rgb(GLASS)).emissive(40));
        for x in [-0.0090, 0.0090] {
            let p = at(LONG_AT, 0.0010) + Vec3::X * x;
            m.append(&tube(&[p - Vec3::X * 0.0008, p + Vec3::X * 0.0008], &[0.0081], 12).paint(Mat::Flat, rgb(INK)));
        }
        m.append(&sphere(1.0, 10).scaled(vec3(0.0072, 0.0036, 0.0030)).at(at(LONG_AT, 0.0072) + Vec3::Y * 0.0026).paint(Mat::Plastic, rgb(BUBBLE)).emissive(60));
        // the round one shows whether something stands upright
        let round = |profile: &[(f32, f32)], mat: Mat, colour: u32| turned(profile, 16, mat, colour).rx(FRAC_PI_2 * side).at(at(ROUND_AT, 0.0));
        m.append(&round(&[(0.0165, -0.001), (0.0165, 0.0030), (0.0135, 0.0040), (0.0125, 0.0020)], Mat::MetalBare, BRASS));
        m.append(&round(&[(0.0130, 0.0018), (0.0070, 0.0034), (0.0, 0.0038)], Mat::Plastic, GLASS).emissive(40));
        for x in [-0.0042, 0.0042] {
            m.append(&decal(vec2(0.0012, 0.0200), vec3(0.0, 0.0, 0.0041), INK).ry(look).at(at(ROUND_AT, 0.0) + Vec3::X * x));
        }
        m.append(&sphere(1.0, 8).scaled(vec3(0.0032, 0.0046, 0.0016)).at(at(ROUND_AT, 0.0036) + Vec3::Y * 0.0040).paint(Mat::Plastic, rgb(BUBBLE)).emissive(60));
    }
    m
}
