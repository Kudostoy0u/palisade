//! Clinker's painted surface: fired brick with soot where the smoke comes out, mortar, scaled iron rubbed bright, scorched leather, and the fire.
//! Shapes and base colours belong to `pal_character/src/ward_clinker.rs`; baked by `examples/bake_ward.rs`, so that no other pack hangs on this file.
use super::*;
use pal_core::skeleton::J;
use std::collections::BTreeMap;

const SOOT: u32 = 0x2f292a;
/// Where smoke comes out: head door, chest door, the gap in his back, the pot. Reach to the side and back, down, up.
const VENTS: [(Vec3, Vec3); 4] = [(vec3(0.0, 1.690, -0.125), vec3(0.085, 0.050, 0.085)), (vec3(0.0, 1.300, -0.180), vec3(0.120, 0.060, 0.130)), (vec3(0.035, 1.190, 0.175), vec3(0.070, 0.030, 0.150)), (vec3(-0.250, 1.735, 0.215), vec3(0.085, 0.110, 0.080))];
/// 0..1: smoke laid down over the vents, in clouds.
fn smoked(p: Vec3) -> f32 {
    let t = VENTS.iter().map(|(c, r)| { let d = p - *c; (-((d.x / r.x).powi(2) + (d.y / if d.y < 0.0 { r.y } else { r.z }).powi(2) + (d.z / 0.085).powi(2))).exp() }).fold(0.0f32, f32::max);
    saturate(t * (0.35 + 1.5 * fbm3(p * vec3(26.0, 13.0, 26.0), 4, 61)))
}
/// 0..1: iron that the fire has heated often.
fn heated(p: Vec3) -> f32 { VENTS[..2].iter().map(|(c, r)| { let d = (p - *c + Vec3::Y * 0.030) / vec3(r.x * 0.85, r.x * 0.75, 0.07); (-d.length_squared()).exp() }).fold(0.0f32, f32::max) }
fn over(o: &mut Px, k: f32, col: u32, rough: f32, metal: f32) { o.col = o.col.lerp(hex(col), k); o.rough = lerp(o.rough, rough, k); o.metal = lerp(o.metal, metal, k) }

/// Brick and mortar share their meshes; mortar is told by its greyer colour.
fn masonry() -> Look<'static> {
    let mortar = |s: &Surf| smoothstep(0.67, 0.74, s.vc.y / s.vc.x.max(0.05)) * smoothstep(0.66, 0.56, s.vc.x);
    Look::mesh(vec![], 0.86, 0.0)
        // the kiln's own marks: darker flashes across a face, iron spots, a few hairline cracks
        .with(move |s, o| { let k = 1.0 - mortar(s); let n = fbm3(s.p * vec3(17.0, 24.0, 17.0), 4, 3); o.col = o.col.lerp(o.col * vec3(0.66, 0.58, 0.62), 0.55 * k * smoothstep(0.52, 0.72, n)); o.col = o.col.lerp(o.col * vec3(1.12, 1.10, 0.98), 0.60 * k * smoothstep(0.45, 0.28, n));
            let spot = smoothstep(0.80, 0.90, noise3(s.p * 210.0, 5)) * smoothstep(0.40, 0.62, noise3(s.p * 34.0, 6)); o.col = o.col.lerp(hex(0x4a2e29), 0.60 * k * spot); o.rough -= 0.25 * k * spot;
            let line = 1.0 - (fbm3(s.p * 21.0, 3, 9) * 2.0 - 1.0).abs(); let c = k * smoothstep(0.975, 0.997, line) * smoothstep(0.52, 0.64, noise3(s.p * 15.0, 11)); o.h -= 0.00045 * c; o.col = tint(o.col, -0.75 * c) })
        // pressed clay with drag marks; mortar is sand
        .with(move |s, o| { let m = mortar(s); let pit = smoothstep(0.70, 0.82, noise3(s.p * 180.0, 13)); o.h -= 0.00040 * pit * (1.0 - m); o.col = tint(o.col, -0.35 * pit * (1.0 - m)); let drag = noise3(s.p * vec3(60.0, 700.0, 60.0), 15) - 0.5; o.h += 0.00012 * drag * (1.0 - m);
            let sand = noise3(s.p * 330.0, 17) - 0.5; o.h += 0.00050 * sand * m; o.col = tint(o.col, 0.50 * sand * m); o.rough = lerp(o.rough, 0.96, m) })
        .grain(0.0020, 0.8, 5).light(0.50).chips(0xd3a282, 0.92, 0.0, 0.40, 8).dirt(0x3c3130, 0.75)
        .with(|s, o| { let t = smoked(s.p) * (0.55 + 0.45 * s.ao); over(o, 0.86 * t, SOOT, 0.95, 0.0); o.h *= 1.0 - 0.4 * t })
}
/// Forge scale: dark, hardly metallic; bright where it is knocked and handled; straw and brown where the fire heats it; rust starts in the creases.
fn iron() -> Look<'static> {
    let handled = |s: &Surf| smoothstep(0.42, 0.52, s.vc.dot(Vec3::splat(1.0 / 3.0)));
    Look::mesh(vec![], 0.58, 0.40).with(move |s, o| { let k = handled(s); o.rough = lerp(o.rough, 0.34, k); o.metal = lerp(o.metal, 0.95, k) })
        .mottle(0.30, 0.045, 5).hammered(0.012, 0.00020, 3).light(0.65).brushed(0.25, 9)
        .with(|s, o| { let t = heated(s.p); let n = fbm3(s.p * 30.0, 3, 21) - 0.5; let u = saturate(t + 0.35 * n * t); o.col = o.col.lerp(hex(0x5b4334), 0.70 * smoothstep(0.25, 0.60, u)).lerp(hex(0x6d5a3c), 0.45 * smoothstep(0.62, 0.85, u)) })
        .with(|s, o| { let n = fbm3(s.p * 38.0, 4, 23); let t = 0.75 * smoothstep(0.64, 0.78, n + 0.40 * (1.0 - s.ao) + 0.25 * (-s.edge).max(0.0)); let f = fbm3(s.p * 170.0, 3, 24); over(o, t, if f > 0.52 { 0x74452c } else { 0x523224 }, 0.92, 0.05); o.h += 0.00015 * t * f })
        .chips(0x9a958f, 0.34, 1.0, 0.46, 8).dirt(0x241d1b, 0.70)
        .with(|s, o| { let t = smoked(s.p); over(o, 0.55 * t * (1.0 - o.worn), SOOT, 0.90, 0.1) })
}
/// Apron and straps: thick hide, burnt by sparks, stiff and dark at the hem.
fn apron() -> Look<'static> {
    Look::mesh(vec![], 0.70, 0.0).mottle(0.30, 0.07, 7).hide(0.0042, 0.80).light(0.55)
        .with(|s, o| { let (a, _, id) = worley2(vec2(s.p.x * 22.0 + s.p.z.signum() * 9.0, s.p.y * 22.0) + 0.35 * noise3(s.p * 90.0, 32), 31); let r = 0.04 + 0.12 * (id - 0.80) / 0.20; if id < 0.80 { return } let hole = smoothstep(r, r * 0.55, a); let rim = (-((a - r * 1.25) / (r * 0.45)).powi(2)).exp(); o.col = o.col.lerp(hex(0x241b1a), 0.85 * hole).lerp(hex(0x8a6a52), 0.30 * rim * (1.0 - hole)); o.h -= 0.00050 * hole; o.rough = lerp(o.rough, 0.95, hole) })
        .with(|s, o| { let n = fbm3(s.p * vec3(20.0, 7.0, 20.0), 4, 33); let t = smoothstep(0.80, 0.58, s.p.y + 0.10 * (n - 0.5)); o.col = o.col.lerp(hex(0x3a2f2d), 0.60 * t); o.rough += 0.10 * t })
        .chips(0x93745c, 0.62, 0.0, 0.30, 6).dirt(0x2a2120, 0.65)
}
/// Sleeves, gloves, trousers and boots: dark stuff with brick dust in the folds of the lower legs.
fn dark() -> Look<'static> {
    let cloth = Look::new(0, 0.90, 0.0).mottle(0.20, 0.08, 6).light(0.50).weave(Weave::Twill, 0.0034, 0.45).fade(0.25).dirt(0x1f1a1c, 0.5);
    let hide = Look::new(0, 0.62, 0.0).mottle(0.25, 0.05, 8).light(0.50).hide(0.0034, 0.60).fade(0.20).chips(0x5d5050, 0.55, 0.0, 0.18, 6).dirt(0x1f1a1c, 0.5);
    let sole = Look::new(0, 0.88, 0.0).light(0.40).grain(0.0020, 0.8, 3);
    Look::mesh(vec![], 0.80, 0.0).on(Mat::Fabric, cloth).on(Mat::Leather, hide).on(Mat::Rubber, sole).dust(0x7a5c4c, 0.02, 0.26, 0.26)
}
/// The colour of the fire stays in the vertices ([`relight`]); the texture only says where it burns low. White = the full colour of the model.
fn fire() -> Look<'static> { Look::new(0xffffff, 1.0, 0.0).with(|s, o| { let n = fbm3(s.p * vec3(48.0, 30.0, 48.0), 4, 41); let vein = 1.0 - (fbm3(s.p * 62.0, 3, 43) * 2.0 - 1.0).abs(); let t = saturate(smoothstep(0.60, 0.36, n) - 0.8 * smoothstep(0.86, 0.98, vein)); o.col = Vec3::ONE.lerp(hex(0x9a3a18), 0.85 * t); o.ao = 1.0 }) }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Stuff { Masonry, Under, Iron, Apron, Dark, Fire }
fn stuff(v: &Vertex) -> Stuff { match Mat::from_u8(v.mat) { Mat::Concrete => Stuff::Masonry, Mat::GunMetal | Mat::MetalBare => Stuff::Iron, Mat::Leather if v.col[0] as i32 - v.col[2] as i32 > 20 => Stuff::Apron, _ => Stuff::Dark } }
/// What moves together may shade each other; an arm must not leave its shadow on the chest.
fn limb(m: &MeshData) -> &'static str {
    let mut n = BTreeMap::new(); for s in &m.skin { let j = (0..4).max_by_key(|k| s.weights[*k]).map_or(0, |k| s.joints[k]); *n.entry(j).or_insert(0usize) += 1 } let j = n.into_iter().max_by_key(|x| x.1).map_or(0, |x| x.0); let is = |l: &[J]| l.iter().any(|x| *x as u8 == j);
    if is(&[J::Head]) { "head" } else if is(&[J::ClavL, J::UpArmL, J::ForeArmL, J::HandL, J::FingersL, J::Fingers2L, J::ThumbL]) { "arm_l" } else if is(&[J::ClavR, J::UpArmR, J::ForeArmR, J::HandR, J::FingersR, J::Fingers2R, J::ThumbR, J::IndexR, J::Index2R]) { "arm_r" } else if is(&[J::ThighL, J::ShinL, J::FootL, J::ToeL, J::ThighR, J::ShinR, J::FootR, J::ToeR]) { "legs" } else { "trunk" }
}
/// Fire is what glows at every corner. A rim that glows only on its inner side keeps the paint of its material.
fn of(m: &MeshData, t: &[u32]) -> Stuff { if t.iter().all(|i| m.verts[*i as usize].emis > 0) { Stuff::Fire } else { stuff(&m.verts[t[0] as usize]) } }
fn only(m: &MeshData, s: Stuff) -> MeshData { let mut o = m.clone(); o.idx = m.idx.chunks_exact(3).filter(|t| of(m, t) == s).flatten().copied().collect(); if o.idx.is_empty() { MeshData::new() } else { o.optimized() } }

pub fn hero(mesh: &str) -> Hero<'static> {
    let mut all: BTreeMap<(&'static str, Stuff), MeshData> = BTreeMap::new();
    for p in pal_character::clinker::clinker().parts {
        // plain walls behind the bricks: only the far versions show them
        let under = p.last == 3 && p.imp == 1.9; let w = limb(&p.m);
        for s in [Stuff::Masonry, Stuff::Iron, Stuff::Apron, Stuff::Dark, Stuff::Fire] { let m = only(&p.m, s); if m.idx.is_empty() { continue } let (w, s) = if under { (w, Stuff::Under) } else if s == Stuff::Apron && w != "arm_l" && w != "arm_r" { ("apron", s) } else { (w, s) }; all.entry((w, s)).or_default().append(&m); }
    }
    let name = |k: &(&'static str, Stuff)| format!("{}_{:?}", k.0, k.1).to_lowercase(); let keys: Vec<_> = all.keys().copied().collect(); let mut h = Hero::new(mesh, 2048);
    for (k, m) in all {
        let (look, density) = match k.1 { Stuff::Masonry => (masonry(), 1.0), Stuff::Under => (masonry(), 0.10), Stuff::Iron => (iron(), 1.0), Stuff::Apron => (apron(), 0.75), Stuff::Dark => (dark(), 0.70), Stuff::Fire => (fire(), 0.45) };
        let apart: Vec<String> = keys.iter().filter(|o| o.0 != k.0 || o.1 == Stuff::Under).map(&name).collect(); let apart: Vec<&str> = apart.iter().map(|s| s.as_str()).collect();
        h = h.part(Part::new(&name(&k), m, Src::Own).look(look).density(if k.0 == "head" { density * 1.35 } else { density }).hard(60.0, 40.0).no_shade_from(&apart));
    }
    h
}
/// The baker turns every vertex white, and the shader takes the colour of a glow from the vertex: baked like that, ember comes out as pale peach. The model's colour goes back on.
pub fn relight(b: &mut Baked) -> usize {
    let key = |v: &Vertex| (v.pos.map(f32::to_bits), v.emis); let mut was = std::collections::HashMap::new(); let mut lost = 0;
    for p in &pal_character::clinker::clinker().parts { for v in p.m.verts.iter().filter(|v| v.emis > 0) { was.insert(key(v), v.col); } }
    for m in std::iter::once(&mut b.mesh).chain(b.also.iter_mut().map(|a| &mut a.1)) {
        for v in m.verts.iter_mut().filter(|v| v.emis > 0) { match was.get(&key(v)) { Some(c) => v.col = [c[0], c[1], c[2], 255], None => lost += 1 } }
    }
    lost
}
