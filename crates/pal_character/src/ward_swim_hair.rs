//! High Summer: hair of Dulse and Leadline.
//!
//! Every head of hair is a cap that lies close to the skull, with its strands carved in the direction it is combed, and locks of three
//! sizes that grow out of the cap (their first point is buried) and end in a tip. Hanging locks follow the hair joint until Cloth moves them.
use super::{face::Head, hair::*, rig::*, sculpt::*, swim::Woman};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::{J, JN};
use pal_core::*;

/// Size class of a lock: detail along it, detail around it, thickness over width, width along it.
struct Cut {
    rings: usize,
    sides: u32,
    flat: f32,
    taper: &'static [f32],
}
const LARGE: Cut = Cut { rings: 17, sides: 4, flat: 0.46, taper: &[0.30, 0.85, 1.0, 1.02, 1.0, 0.92, 0.74, 0.42, 0.04] };
const MEDIUM: Cut = Cut { rings: 12, sides: 4, flat: 0.56, taper: &[0.25, 0.85, 1.0, 1.0, 0.92, 0.72, 0.42, 0.04] };
const SMALL: Cut = Cut { rings: 9, sides: 3, flat: 0.80, taper: &[0.30, 0.90, 1.0, 0.90, 0.60, 0.05] };
/// Short lock that lies on the head and dives back into the cap at its end.
const COMBED: Cut = Cut { rings: 7, sides: 4, flat: 0.42, taper: &[0.25, 0.90, 1.0, 0.85, 0.30] };
/// Long flat lock from the parting over the temple to behind the ear.
const SWEPT: Cut = Cut { rings: 12, sides: 4, flat: 0.26, taper: &[0.10, 0.70, 1.0, 1.05, 1.0, 0.85, 0.40] };

fn strand(path: &[Vec3], width: f32, cut: &Cut, col: Rgb) -> MeshData {
    let widths: Vec<f32> = cut.taper.iter().map(|t| t * width).collect();
    let out = |p: Vec3| vec3(p.x, (p.y - 1.70).max(0.0), p.z - 0.015).normalize_or(Vec3::Z);
    set_paint(lock(&curve(path, cut.rings), &widths, cut.flat, out, cut.sides), Mat::Hair, col).map(|v| {
        v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3];
        let c = mul_rgb([v.col[0], v.col[1], v.col[2]], 0.92 + 0.14 * noise3(v.p() * 60.0, 5));
        v.col[..3].copy_from_slice(&c);
    })
}

/// Keep the cap and parting pinned. The cloth solver starts a chain at 2%
/// HairA and takes it over at 22%. Bring the first bend up behind the ear,
/// staggering it around the skull so the hair does not hinge on a horizontal line.
fn hang_weights(p: Vec3) -> [f32; JN] {
    let back = smoothstep(-0.028, 0.092, p.z);
    let root = lerp(1.686, 1.721, back) - 0.012 * smoothstep(0.04, 0.10, p.x.abs());
    let upper = smoothstep(root, root - 0.123, p.y);
    let lower = smoothstep(root - 0.090, 1.31, p.y);
    sway(0.26 * upper + 0.74 * lower)
}

/// Elevation (degrees) at which the hairline crosses the azimuth `az`.
fn hairline(h: &Head, line: &Line, az: f32) -> f32 {
    let starts = |el: &f32| {
        let q = Head::local(scalp(h, az, *el, 0.0));
        q.y > line.at(q)
    };
    (-60..75).map(|el| el as f32).find(starts).unwrap_or(30.0)
}

/// Lets a lock fall from `from` to `to`, waving, and keeps it `gap` metres above head, shoulders and back.
fn fall(w: &Woman, from: Vec3, to: Vec3, gap: f32, wave: f32, phase: f32) -> Vec<Vec3> {
    const STEPS: usize = 8;
    let solid = |p: Vec3| w.body(p).min(w.head.skull(p));
    let step = |i: usize| {
        let t = i as f32 / STEPS as f32;
        let mut p = from.lerp(to, t);
        let (turn, free) = (t * 9.5 + phase, wave * smoothstep(0.0, 0.35, t));
        p.x += turn.sin() * free;
        p.z += 0.45 * (turn + 1.3).sin() * free;
        for _ in 0..3 {
            let d = solid(p);
            if d < gap {
                p += grad(&solid, p, 0.006).normalize_or(Vec3::Z) * (gap - d);
            }
        }
        p
    };
    (1..=STEPS).map(step).collect()
}

/// Fine short hairs along the hairline between two azimuths; they soften the change from cap to skin.
fn baby_hair(h: &Head, line: &Line, kit: &mut Kit, r: &mut Rng, from: f32, to: f32, count: usize, lean: f32, rise: f32, col: Rgb) {
    for i in 0..count {
        let az = lerp(from, to, (i as f32 + r.range(0.1, 0.9)) / count as f32);
        let el = hairline(h, line, az);
        let (lean, rise) = (lean * r.range(0.6, 1.3), rise * r.range(0.6, 1.3));
        let path = [scalp(h, az, el - r.range(0.5, 4.0), 0.0002), scalp(h, az + lean * 0.45, el + rise * 0.45, 0.0042), scalp(h, az + lean, el + rise, 0.0062)];
        kit.bone(strand(&path, r.range(0.0016, 0.0028), &Cut { rings: 4, sides: 3, flat: 0.6, taper: &[0.1, 0.9, 1.0] }, col), J::Head, 0.4, 1);
    }
}

pub const DULSE_LINE: Line = Line([0.088, 0.066, 0.004, -0.010, -0.070]);
pub const LEADLINE_LINE: Line = Line([0.079, 0.068, 0.018, 0.000, -0.056]);

/// Loose, heavy waves from a side parting down to the shoulder blades.
pub fn dulse_hair(w: &Woman, kit: &mut Kit, base: Rgb, light: Rgb) {
    let h = &w.head;
    let line = DULSE_LINE;
    const PART: f32 = 14.0; // degrees right of the middle
    let part_x = 0.016;
    // strands leave the parting to both sides and fall slightly backwards
    let relief = move |q: Vec3| {
        let away = (q.x - part_x).abs();
        let sweep = lerp(0.35, 0.80, smoothstep(0.030, 0.075, q.z)); // from the forehead they run back at a slant
        let along = 0.085 * (away + 0.030).atan2(q.z + 0.010) + sweep * (q.y - 0.090);
        let n = noise3(q * 38.0, 4);
        let ridges = 0.0016 * (along * 480.0 + 2.2 * n).sin() + 0.0008 * (along * 1130.0 + 3.0 * n).sin();
        let valley = 0.0050 * bump(away, 0.0032) * smoothstep(0.055, 0.075, q.y) * smoothstep(-0.03, 0.0, q.z);
        let edge = smoothstep(0.004, 0.034, q.y - line.at(q)); // flat at the hairline, so that no rim stands over the forehead
        ridges * smoothstep(0.0, 0.015, away) * edge - valley
    };
    // the cap starts 8 mm behind the hairline; in between the bake paints fine strands that fade out on the skin
    let Line(l) = line;
    let field = cap(h, Line([l[0] + 0.008, l[1] + 0.008, l[2] + 0.005, l[3], l[4]]), 0.0065, relief);
    let (lo, hi) = head_box();
    wear(kit, hair_mesh(&|p| field(p), lo, hi, 0.0036, 1000, mul_rgb(base, 0.92)), 1.4, 3);
    let mut r = Rng::new(34);
    let tone = |r: &mut Rng, k: f32| {
        let pick = r.f();
        if pick > 0.78 { mix_rgb(base, light, 0.55) } else { mul_rgb(base, k * r.range(0.92, 1.06)) }
    };
    // the back, from the lowest and largest locks to the finest on top
    let layers = [(14usize, 0.0180f32, &LARGE, 0.009f32, 0.84f32, [1.215f32, 1.265f32]), (15, 0.0110, &MEDIUM, 0.017, 0.98, [1.225, 1.300]), (14, 0.0052, &SMALL, 0.023, 1.06, [1.230, 1.340])];
    for (count, width, cut, gap, dark, end) in layers {
        for i in 0..count {
            let u = (i as f32 + r.range(0.25, 0.75)) / count as f32;
            let az = lerp(60.0, 300.0, u);
            let side = az.to_radians().sin(); // +1 right, -1 left
            let el = r.range(-5.0, 5.0);
            // roots at three heights in turn, up to the parting: a common height would show as a ring round the head
            let root = [46.0, 73.0, 60.0][i % 3] + 1.4 * el;
            let mut path = vec![scalp(h, az, root, -0.002), scalp(h, az, 0.62 * root, 0.005 + 0.25 * gap), scalp(h, az, 14.0 + el, 0.005 + 0.35 * gap), scalp(h, az, -10.0 + el, 0.003 + 0.5 * gap)];
            // all of them run on to the back between the shoulder blades: further out the armpit swallows them and only the tips come out
            let to = vec3((side * 0.066 + r.range(-0.012, 0.012)).clamp(-0.050, 0.050), r.range(end[0], end[1]) + 0.075 * side.abs().powi(3), 0.120 + r.range(0.0, 0.014));
            path.extend(fall(w, path[3], to, gap, 0.024, u * 3.4 + r.range(-0.35, 0.35)));
            let col = tone(&mut r, dark);
            kit.custom(strand(&path, width * r.range(0.88, 1.12), cut, col), false, hang_weights, 1.0, 3);
        }
    }
    // from the parting, 2 to 3 cm behind the hairline, flat over the temple and behind the ear; nothing in front of them stands up as a rim
    for s in [-1.0f32, 1.0] {
        for j in 0..4 {
            let t = (j as f32 + r.range(0.2, 0.8)) / 4.0;
            let root = lerp(hairline(h, &line, PART) + 15.0, 84.0, t);
            let path = [
                scalp(h, PART + s * 2.0, root, 0.0005),
                scalp(h, lerp(PART, s * 48.0, 0.45), lerp(root, 62.0, 0.35), 0.0050),
                scalp(h, s * (52.0 + 8.0 * t), 44.0 + 14.0 * t, 0.0055),
                scalp(h, s * (78.0 + 10.0 * t), 25.0 + 14.0 * t, 0.0060),
                scalp(h, s * (100.0 + 10.0 * t), 6.0 + 10.0 * t, 0.0060),
                scalp(h, s * (118.0 + 10.0 * t), -14.0 + 8.0 * t, 0.0030),
            ];
            let col = tone(&mut r, 1.0);
            kit.bone(strand(&path, r.range(0.0125, 0.0155), &SWEPT, col), J::Head, 1.0, 3);
        }
    }
    // locks that frame the face: in front of the left shoulder, tucked back on the right
    let front = [(-1.0f32, 0.0f32, 1.310f32, &LARGE, 0.0150f32), (-1.0, 0.5, 1.330, &LARGE, 0.0140), (-1.0, 0.25, 1.290, &MEDIUM, 0.0095), (-1.0, 0.8, 1.350, &MEDIUM, 0.0090), (-1.0, 0.1, 1.360, &SMALL, 0.0045), (-1.0, 0.6, 1.300, &SMALL, 0.0048), (1.0, 0.6, 1.430, &LARGE, 0.0130), (1.0, 0.9, 1.400, &MEDIUM, 0.0095), (1.0, 0.4, 1.450, &SMALL, 0.0045)];
    for (i, (s, t, end, cut, width)) in front.into_iter().enumerate() {
        let mut path = vec![scalp(h, s * (50.0 + 12.0 * t), 42.0, 0.003), scalp(h, s * (66.0 + 12.0 * t), 22.0, 0.0085), scalp(h, s * (80.0 + 12.0 * t), -2.0, 0.0095)];
        let to = if s < 0.0 { vec3(-0.094 - 0.034 * t, end, -0.105 + 0.030 * t) } else { vec3(0.108, end, 0.010 + 0.040 * t) };
        path.extend(fall(w, path[2], to, 0.008 + 0.004 * (i % 3) as f32, 0.018, 0.4 + i as f32 * 0.35));
        let col = tone(&mut r, 1.0);
        kit.custom(strand(&path, width, cut, col), false, hang_weights, 1.2, 3);
    }
}

/// Combed back to a knot at the back of the crown, breaking to the left in one wave with sun-bleached ends.
pub fn leadline_hair(w: &Woman, kit: &mut Kit, base: Rgb, light: Rgb, ring_col: Rgb) {
    let h = &w.head;
    let line = LEADLINE_LINE;
    const KNOT: (f32, f32) = (176.0, 41.0); // higher, and the tail stands more than 4 cm over the skull when she crouches and aims
    let (az, el) = (KNOT.0.to_radians(), KNOT.1.to_radians());
    let to_knot = vec3(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
    let (u, v) = (to_knot.cross(Vec3::X).normalize(), to_knot.cross(to_knot.cross(Vec3::X)).normalize());
    // all strands run to the knot, so the relief depends only on the angle round it
    let relief = move |q: Vec3| {
        let d = (q - vec3(0.0, 0.028, -0.004)).normalize_or(Vec3::Y);
        let near = d.dot(to_knot);
        let turn = d.dot(u).atan2(d.dot(v));
        let n = noise3(q * 36.0, 6);
        let ridges = 0.0010 * (turn * 21.0 + 2.6 * n).sin() + 0.0004 * (turn * 62.0 + 3.0 * n).sin();
        ridges * smoothstep(0.985, 0.90, near) + 0.0070 * smoothstep(0.55, 1.0, near)
    };
    let field = cap(h, line, 0.0055, relief);
    let (lo, hi) = head_box();
    wear(kit, hair_mesh(&|p| field(p), lo, hi, 0.0034, 1060, base), 1.4, 3);
    let knot = scalp(h, KNOT.0, KNOT.1, 0.020);
    let mut r = Rng::new(27);
    for i in 0..18 {
        let az = (i as f32 + r.range(0.1, 0.9)) / 18.0 * 360.0 - 180.0;
        let front = az.abs() < 95.0;
        let start = hairline(h, &line, az) + r.range(4.0, 14.0);
        let near = az.signum() * lerp(az.abs(), KNOT.0, 0.42);
        let path = [
            scalp(h, az, start, 0.002),
            scalp(h, lerp(az, near, 0.3), lerp(start, 62.0, 0.32), 0.0085),
            scalp(h, lerp(az, near, 0.7), if front { 64.0 } else { 28.0 }, 0.0105),
            scalp(h, near, if front { 72.0 } else { 40.0 }, 0.0110),
            knot,
        ];
        let col = if i % 5 == 0 { mix_rgb(base, light, 0.18) } else { mul_rgb(base, r.range(0.94, 1.12)) };
        kit.bone(strand(&path, r.range(0.0050, 0.0095), &COMBED, col), J::Head, 0.8, 2);
    }
    for s in [-1.0f32, 1.0] {
        baby_hair(h, &line, kit, &mut r, s * 3.0, s * 82.0, 12, s * 16.0, 13.0, mul_rgb(base, 0.96));
    }
    // two loose locks at the left temple, a thin plait with beads at the right one
    for (i, end) in [1.612f32, 1.640].into_iter().enumerate() {
        let k = i as f32;
        let path = [scalp(h, -58.0 - 8.0 * k, 38.0, 0.003), scalp(h, -66.0 - 8.0 * k, 20.0, 0.009), vec3(-0.079 - 0.002 * k, 1.672, -0.040 + 0.012 * k), vec3(-0.083, end + 0.020, -0.046 + 0.012 * k), vec3(-0.076, end, -0.050 + 0.012 * k)];
        // in front of the ear they lie on the cheek
        let cheek = |p: Vec3| w.face.sdf(p);
        let path: Vec<Vec3> = path.iter().enumerate().map(|(i, p)| if i < 2 { *p } else { project(&cheek, *p, 0.0030 + 0.0012 * k).0 }).collect();
        kit.bone(strand(&path, 0.0038, &SMALL, mix_rgb(base, light, 0.25)), J::Head, 0.8, 2);
    }
    let plait = curve(&[scalp(h, 60.0, 36.0, 0.004), scalp(h, 66.0, 20.0, 0.008), vec3(0.079, 1.672, -0.036), vec3(0.082, 1.630, -0.038), vec3(0.078, 1.592, -0.040)], 17);
    let lobes: Vec<f32> = (0..17).map(|i| if i % 2 == 0 { 0.0040 } else { 0.0026 }).collect();
    kit.bone(set_paint(tube(&plait, &lobes, 5), Mat::Hair, mul_rgb(base, 1.08)), J::Head, 0.8, 1);
    for (k, col) in [(12usize, ring_col), (15, rgb(0x7FC4C0))] {
        kit.bone(set_paint(sphere(0.0058, 6).at(plait[k]), Mat::Plastic, col), J::Head, 0.6, 1);
    }
    // ring round the root of the tail, square to its direction
    let along = vec3(-0.044, 0.026, 0.020).normalize();
    let (ru, rv) = (along.cross(Vec3::Y).normalize(), along.cross(along.cross(Vec3::Y)).normalize());
    let round = |i: i32| {
        let a = i as f32 / 16.0 * std::f32::consts::TAU;
        knot + along * 0.020 + (ru * a.cos() + rv * a.sin()) * 0.0215
    };
    kit.bone(set_paint(tube(&(0..=16).map(round).collect::<Vec<_>>(), &[0.0050; 17], 6), Mat::Plastic, ring_col), J::Head, 1.0, 2);
    // the tail: large locks inside, medium round them, fine ones that leave the outline
    for (count, width, cut, spread, reach) in [(8usize, 0.0185f32, &LARGE, 0.45f32, [0.92f32, 1.00f32]), (12, 0.0115, &MEDIUM, 0.85, [0.88, 1.08]), (13, 0.0052, &SMALL, 1.12, [0.72, 1.14])] {
        for i in 0..count {
            let a = i as f32 * 2.399 + spread * 3.0;
            let k = spread * ((i as f32 + 0.7) / count as f32).sqrt();
            let (u, v, long) = (a.cos() * k, a.sin() * k, r.range(reach[0], reach[1]));
            let at = |x: f32, y: f32, z: f32, wide: f32| knot + vec3(x + 0.030 * v * wide, y * long + 0.018 * v * wide, z + 0.040 * u * wide);
            let curl = r.range(-0.012, 0.018);
            let path = [at(0.004, 0.0, -0.004, 0.25), at(-0.040, 0.012, 0.016, 0.7), at(-0.088, 0.004, 0.030, 1.0), at(-0.116, -0.045, 0.034, 1.1), at(-0.122, -0.115, 0.030, 1.05), at(-0.116 + 0.4 * curl, -0.180, 0.022, 0.85), at(-0.100 + curl, -0.235, 0.016, 0.55)];
            let tone = mul_rgb(base, (0.84 + 0.22 * k) * r.range(0.94, 1.06));
            let m = strand(&path, width, cut, tone).map(|p| {
                let far = smoothstep(-0.060, -0.190, p.pos[1] - knot.y);
                let c = mix_rgb([p.col[0], p.col[1], p.col[2]], light, 0.85 * far);
                p.col[..3].copy_from_slice(&c);
            });
            // The ring stays rigid. Bend just beyond it, then follow the tail
            // through its arch even where the outer locks curl back in.
            kit.custom(m, false, |p| {
                let d = p.distance(knot);
                sway(0.32 * smoothstep(0.025, 0.075, d) + 0.53 * smoothstep(0.060, 0.20, d))
            }, 1.0, 3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_hair_flexes_above_the_shoulders_but_stays_pinned_at_the_crown() {
        let weight = |y| hang_weights(vec3(0.025, y, 0.10))[J::HairA as usize];
        assert_eq!(weight(1.74), 0.);
        assert!(weight(1.68) > 0.02 && weight(1.68) < 0.22);
        assert!(weight(1.62) >= 0.22);
        assert_eq!(weight(1.29), 1.);
    }
}
