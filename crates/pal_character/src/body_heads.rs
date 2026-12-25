//! The people in the outfits after Datum: who they are ([`face`]), and their head with hair, beard and what sits in it, as named parts of the kit.
//! A person is a skull, a nose, a jaw and a pair of ears of their own, one or two marks of a life outdoors, and one resting expression.
use super::{face::*, hair::*, rig::*, sculpt::*};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::*;
use pal_core::*;

const fn mood(lid: f32, squint: f32, brow: f32, corner: f32, tuck: f32) -> Mood { Mood { lid, squint, brow, corner, tuck } }
/// Face of outfit `i` (1 Tidewright, 2 Kilnhand, 3 Weatherglass).
pub fn face(i: usize) -> Face {
    match i {
        // Dock rigger, early forties, amused: broad low skull, nose broken long ago, ears that stand out, eyes that laugh first.
        1 => Face { width: 1.055, temple: 0.965, crown: 0.95, slope: 0.003, jaw: 1.17, angle: 0.9, chin: 1.12, neck: 1.16, cheek: 1.15, bone: 0.5, brow: 0.45, nose_w: 1.36, nose_len: 1.00, nose_f: 0.001, bridge: -0.1, bent: -0.0040, lip: 0.86, mouth_w: 1.24, open: 0.0034, ear: 1.10, ear_out: 0.22, hood: 0.25, bags: 0.45, crow: 0.8, age: 0.50,
            eye_open: 0.92, lash: 0.25, brow_w: 1.25, brow_tilt: -0.35, smile: 0.0010, mood: [mood(0.08, 0.75, 0.0026, 0.0074, 1.0), mood(0.12, 0.80, 0.0010, 0.0062, 0.9)],
            skin: rgb(0xAB7049), lips: rgb(0x96583F), blush: rgb(0xA8543A), iris: rgb(0x5A3C22), hair: rgb(0x33251E), stubble: Some((rgb(0x4A3429), 0.35)),
            marks: vec![Mark { a: vec3(-0.0400, 0.0300, 0.074), b: vec3(-0.0460, 0.0165, 0.070), w: 0.0016, deep: 0.0007, col: rgb(0xC48D6B), k: 0.75 }], roots: Some(([0.072, 0.060, 0.000, -0.002, -0.052], 0.45)), ..Default::default() },
        // Kiln master, mid forties, attentive: round high cheekbones, short turned-up nose, wide-open eyes, brows up; a pale burn on the cheekbone.
        2 => Face { width: 1.00, temple: 1.02, crown: 1.02, jaw: 0.81, angle: 0.10, chin: 0.82, chin_f: 0.001, neck: 0.84, cheek: 1.08, bone: 1.0, brow: 0.05, nose_w: 1.20, nose_len: 0.90, nose_f: -0.002, bridge: -0.5, tip_up: 0.0014, lip: 1.26, mouth_w: 0.98, ear: 0.90, age: 0.30, bags: 0.15, crow: 0.3,
            eye_open: 1.22, eye_w: 1.10, eye_tilt: 0.0010, lash: 0.85, open: 0.0011, brow_w: 0.78, brow_tilt: -0.70, smile: 0.0006, mood: [mood(0.0, 0.0, 0.0038, 0.0008, 0.0), mood(0.0, 0.0, 0.0034, 0.0010, 0.0)],
            skin: rgb(0x7C4E33), lips: rgb(0x8C4A3E), blush: rgb(0x8A3F2A), iris: rgb(0x4A2C18), hair: rgb(0x1C1412),
            marks: vec![Mark { a: vec3(0.0470, -0.0130, 0.066), b: vec3(0.0550, -0.0215, 0.052), w: 0.0038, deep: 0.0004, col: rgb(0xB07A62), k: 0.55 }], roots: Some(([0.066, 0.050, -0.006, -0.010, -0.060], 0.55)), ..Default::default() },
        // Weather observer in his forties, sceptical: long narrow face, high forehead, straight nose burnt by the sun, one brow up, one corner of the mouth pressed in; freckles, sandy stubble, straw hair the wind has combed back, a brass spyglass pushed up on its head strap.
        3 => Face { width: 0.935, temple: 1.03, crown: 1.05, slope: -0.001, long: 1.055, jaw: 0.84, angle: 0.35, chin: 0.86, chin_f: 0.002, chin_y: 0.002, neck: 0.88, cheek: 0.15, bone: 0.95, brow: 0.30, nose_w: 0.94, nose_len: 1.07, nose_f: 0.002, bridge: 0.25, lip: 0.86, mouth_w: 0.93, ear: 1.05, ear_out: 0.16, age: 0.78, crow: 0.9, bags: 0.25,
            eye_open: 0.92, eye_tilt: 0.0012, lash: 0.35, brow_w: 0.95, brow_tilt: 0.10, smile: 0.0002, mood: [mood(0.0, 0.10, 0.0072, -0.0008, 0.0), mood(0.35, 0.55, -0.0018, 0.0036, 1.0)],
            skin: rgb(0xE0B08C), lips: rgb(0xBD7866), blush: rgb(0xD06C52), iris: rgb(0x5E7A6A), hair: rgb(0x8E6A40), stubble: Some((rgb(0x967260), 0.38)), freckles: true,
            marks: vec![Mark { a: vec3(-0.0290, -0.0470, 0.079), b: vec3(-0.0290, -0.0470, 0.079), w: 0.0013, deep: -0.0006, col: rgb(0x5E3A2A), k: 0.9 }], roots: Some(([0.080, 0.062, -0.012, -0.012, -0.056], 0.40)), ..Default::default() },
        _ => Face { jaw: 0.97, cheek: 0.66, ..Face::default() },
    }
}
/// Head and hair of outfit `i`, added to the kit as the parts "head", "eye", "lid", "lash", "brow", "hair", "hair_cap", "beard".
pub fn grow(i: usize, k: &mut Kit) -> (Head, Grown) {
    let f = face(i); let h = Head::new(f.clone()); k.cloth(h.mesh(1.46, [2900, 2700, 2750, 2700][i.min(3)]), Mask::Neck, 2.2, 3); k.tag("head"); h.features(k);
    let mut g = Grown { line: Line(f.roots.map(|r| r.0).unwrap_or(Line::default().0)), thick: 0.0060, ..Default::default() };
    match i { 1 => rigger(k, &h, &mut g), 2 => kiln(k, &h, &mut g), 3 => weather(k, &h, &mut g), _ => {} } (h, g)
}
/// Where hair lies thin on the skin at its edge, the skin shows through: no hard line.
fn thin_edge(m: MeshData, skin: Rgb, under: &Field) -> MeshData { m.map(|v| { let c = mix_rgb([v.col[0], v.col[1], v.col[2]], skin, 0.42 * smoothstep(0.0036, 0.0008, under(v.p()))); v.col[..3].copy_from_slice(&c) }) }
/// The close cap below loose hair; the skin under it is left out.
fn close_cap(k: &mut Kit, h: &Head, g: &Grown, tris: usize) {
    let (lo, hi) = head_box(); wear(k, thin_edge(hair_mesh_on(h, &|p| g.cap(h, p), lo, hi, 0.0044, tris, mul_rgb(h.f.hair, 0.80)), h.f.skin, &|p| h.skull(p)), 0.7, 3); k.tag("hair_cap"); k.hide_under(&|p| g.cap(h, p), 0.0030);
}
/// Outfit 1: tight coils cropped close at the sides and fuller on top, tips bleached by salt and sun, a full trimmed beard with a grey patch at the chin.
fn rigger(k: &mut Kit, h: &Head, g: &mut Grown) {
    let f = &h.f; let (lo, hi) = head_box(); let sun = rgb(0x7A543A);
    let grey = |m: MeshData| m.map(|v| { let q = Head::local(v.p()); let x = q.x + 0.0025 * (q.y * 90.0).sin(); let run = [(-0.0150f32, 0.0036f32), (0.0020, 0.0046), (0.0180, 0.0030)].iter().map(|(c, w)| (-((x - c) / w).powi(2)).exp()).fold(0.0, f32::max); let g = 1.5 * run * smoothstep(0.050, 0.070, q.z) * smoothstep(-0.080, -0.094, q.y); let c = mix_rgb([v.col[0], v.col[1], v.col[2]], rgb(0xA39A90), 0.55 * g); v.col[..3].copy_from_slice(&c) });
    g.beard = Some([0.0085, 0.010, 0.003]); g.coils = Some(Coils::new(h, g.line, 330, 0.0062, 0.0098, 11));
    let b = |p: Vec3| g.beard(h, p); wear(k, grey(thin_edge(hair_mesh(&b, vec3(-0.115, 1.50, -0.16), vec3(0.115, 1.72, 0.05), 0.0040, 720, f.hair), f.skin, &|p| h.sdf(p))), 0.9, 3); k.tag("beard"); k.hide_under(&b, 0.0035);
    let mut l = Locks::new(f.hair, mix_rgb(f.hair, sun, 0.5), 5);
    for i in 0..16 { let a = lerp(-1.15, 1.15, (i as f32 + 0.5) / 16.0); if a.abs() < 0.10 { continue } let q = vec3(a.sin() * 0.058, -0.094 - 0.016 * a.cos() + 0.010 * (i % 2) as f32, 0.018 + a.cos() * 0.058); let (s, n) = project(&b, Head::world(q), 0.0); let fall = (Vec3::NEG_Y - n * Vec3::NEG_Y.dot(n)).normalize_or(Vec3::NEG_Y); let side = vec3(-a.sin() * 0.3, 0.0, 0.0); let len = 0.017 * l.rng().range(0.8, 1.25);
        l.lay(&[s - fall * len * 0.9 - n * 0.0015, s + n * 0.0010, s + (fall + side).normalize() * len * 0.8 + n * 0.0006], 0.0050, 0.45, 4, 3) }
    g.locks.append(&mut l.paths); k.bone(grey(l.m), J::Head, 0.7, 1); k.tag("beard");
    let c = g.coils.as_ref(); let hair = |p: Vec3| c.map_or(1.0, |c| c.sdf(h, 0.0060, p)); let tips = |m: MeshData| m.map(|v| { let t = smoothstep(0.0090, 0.0190, h.skull(v.p())) * smoothstep(-0.1, 0.7, v.n().y); let c = mix_rgb([v.col[0], v.col[1], v.col[2]], sun, 0.60 * t); v.col[..3].copy_from_slice(&c) });
    wear(k, tips(thin_edge(hair_mesh_on(h, &hair, lo, hi, 0.0032, 1500, f.hair), f.skin, &|p| h.skull(p))), 1.0, 3); k.tag("hair"); k.hide_under(&|p| g.cap(h, p), 0.0030);
}
/// Outfit 2: hair tied up under the wrap (which the outfit adds), springy curls that got away at the temples and in the neck.
fn kiln(k: &mut Kit, h: &Head, g: &mut Grown) {
    let f = &h.f; close_cap(k, h, g, 340);
    let mut l = Locks::new(f.hair, rgb(0x5A3826), 21);
    // bundles of three: anchor (azimuth, elevation), length
    for (n, (az, el, len)) in [(-50.0f32, 19.0f32, 0.050f32), (-64.0, 13.0, 0.044), (52.0, 18.0, 0.046), (66.0, 12.0, 0.040), (150.0, -22.0, 0.032), (180.0, -25.0, 0.034), (-152.0, -22.0, 0.030)].into_iter().enumerate() { for j in 0..3 { let s = j as f32 - 1.0; let (az, el) = (az + 5.0 * s, el + 2.0 * (j % 2) as f32); let len = len * l.rng().range(0.75, 1.15); let r = l.rng().range(0.0046, 0.0062); let turn = if (n + j) % 2 == 0 { 1.0 } else { -1.0 }; let lean = 0.16 * s;
        let p = scalp(h, az, el, 0.0035); let n = (p - Head::world(vec3(0.0, 0.0, 0.0))).with_y(0.0).normalize_or(Vec3::X); let t = n.cross(Vec3::Y); let q: Vec<Vec3> = (0..8).map(|i| { let u = i as f32 / 7.0; let a = turn * (u * 9.5 + j as f32 * 2.1); p + Vec3::NEG_Y * len * u + n * (0.0045 + r * a.cos()) + t * (r * a.sin() + lean * len * u) }).collect();
        l.lay(&q, 0.0050, 0.85, 7, 3) } }
    g.locks.append(&mut l.paths); k.bone(l.m, J::Head, 0.7, 1); k.tag("hair");
}
/// Outfit 3: straw hair that the wind has combed straight back from the forehead, tips bleached, short at the sides.
fn weather(k: &mut Kit, h: &Head, g: &mut Grown) {
    let f = &h.f; g.thick = 0.0044; close_cap(k, h, g, 380);
    let mut l = Locks::new(f.hair, rgb(0xDDBB84), 33); const CROWN: (f32, f32) = (170.0, 62.0);
    // three rows from the hairline straight back, the front one highest; neighbours lean a little to his right, where the wind comes from
    for (row, (e0, n, len, up)) in [(33.0f32, 11usize, 58.0f32, 0.0185f32), (52.0, 9, 56.0, 0.0150), (70.0, 7, 52.0, 0.0125)].into_iter().enumerate() { for i in 0..n { let t = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0; let a = t * [43.0f32, 54.0, 62.0][row] + l.rng().range(-2.0, 2.0); let up = up * if i % 2 == 0 { 1.0 } else { 0.78 } * (1.0 - 0.38 * t * t); let run = l.rng().range(0.90, 1.10);
        let back = |d: f32, lift: f32| { let (s, c) = (a + 8.0 * d).to_radians().sin_cos(); let e = (e0 + if row == 0 { [2.5f32, -1.5, 5.5, 0.5, 4.0][i % 5] - 4.0 * t * t } else { 0.0 }).to_radians(); let q = vec3(s * e.cos(), e.sin(), c * e.cos()); let r = Quat::from_rotation_x(-(d * len * run).to_radians()) * q; scalp(h, r.x.atan2(r.z).to_degrees(), r.y.clamp(-1.0, 1.0).asin().to_degrees(), lift) };
        let q = [back(-0.02, -0.0030), back(0.18, up * 0.42), back(0.45, up * 0.92), back(0.78, up * 0.82), back(1.08, 0.0060)]; l.lay(&q, [0.0122, 0.0118, 0.0108][row] * lerp(1.0, l_w(i), 0.6), 0.42, 5, 3) } }
    // sides back over the ears
    for s in [1.0f32, -1.0] { for i in 0..5 { let e = [36.0f32, 29.0, 22.0, 13.0, 6.0, 0.0][i]; let a = [62.0f32, 66.0, 70.0, 74.0, 78.0, 82.0][i]; let run = l.rng().range(0.85, 1.15); l.on(h, &[(a * s, e + 4.0, 0.0010), ((a + 18.0 * run) * s, e + 1.0, 0.0053), ((a + 46.0 * run) * s, e - 9.0, 0.0040)], 0.0120 * lerp(1.0, l_w(i), 0.5), 0.26, 4, 3) } }
    // the back, out of the crown, the lower row first
    for (n, r0, r1, hi) in [(13usize, 62.0f32, 104.0f32, 0.0060f32), (12, 36.0, 76.0, 0.0078), (8, 6.0, 48.0, 0.0090)] { for i in 0..n { let a = -112.0 + 190.0 * (i as f32 + 0.5) / n as f32 + l.rng().range(-6.0, 6.0); let end = r1 + l.rng().range(-7.0, 6.0); let q: Vec<Vec3> = [(0.0f32, 0.0012f32), (0.5, hi), (1.0, 0.0038)].iter().map(|(u, li)| whorl(h, CROWN, a + 24.0 * u, lerp(r0, end, *u), *li)).collect(); l.lay(&q, 0.0092 * l_w(i), 0.40, 4, 3) } }
    g.locks.append(&mut l.paths); k.bone(l.m, J::Head, 1.0, 1); k.tag("hair");
}
/// Three widths in turn.
fn l_w(i: usize) -> f32 { [1.0, 0.72, 0.88][i % 3] }
