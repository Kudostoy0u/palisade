//! Ammunition boxes lying on the ground, one silhouette per kind so that it is known from afar: flip-lid tin (light), wooden crate with chargers (medium),
//! strapped cradle (heavy), stair dispenser (shells), rack (rockets). Bottom centre on y = 0, front at -z, painted in bake/ammo.rs.
//! Drawn at the size of a tool box and shown at `SHOW` of it: they lie beside people 1.8 m tall.
use crate::aid::{CORAL, CREAM, IRON, ZINC};
use crate::items::{clip1, ribbon, tub};
use crate::style::{RUBBER, VOID};
use crate::tk::*;
use crate::Built;
use pal_core::math::lerp;
use pal_core::mesh::tube;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub const TEAL: Pt = pt(Mat::MetalPainted, 0x2F6463, 0.40);
pub const SLATE: Pt = pt(Mat::MetalPainted, 0x4F5F6C, 0.40);
pub const PLY: Pt = pt(Mat::WoodPainted, 0xB98F5C, 0.30);
pub const BATTEN: Pt = pt(Mat::WoodPainted, 0x7A5636, 0.30);
pub const CASE: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.40);
pub const COPPER: Pt = pt(Mat::MetalBare, 0xA5603A, 0.40);
pub const HULL: Pt = pt(Mat::Plastic, 0x9A2A24, 0.10);
pub const ROPE: Pt = pt(Mat::Knit, 0xCDBB92, 0.20);
pub const WEBBING: Pt = pt(Mat::Fabric, 0xC9932F, 0.20);
const SHOW: f32 = 0.78;

fn bx(w: f32, h: f32, d: f32, b: f32, x: f32, y: f32, z: f32) -> MeshData { block(w, h, d, b).at(vec3(x, y, z)) }
fn shown(a: Asm) -> Asm { Asm(a.0.scaled(Vec3::splat(SHOW))) }
fn done(a: Asm) -> Built { (a.done(0.18, 0.07, true), vec![]) }
fn chain(m: MeshData) -> Vec<(MeshData, f32)> { let (b, c) = (reduce(&m, 0.0090, 0.0010), reduce(&m, 0.0240, 0.0024)); vec![(m, 14.0), (b, 38.0), (c, 75.0)] }
/// Cartridge pointing +Y from its base: radius, length of the case, length of the bullet. `blunt` 1 = pistol, 0 = rifle; `foot` shows rim and groove.
fn round(r: f32, hc: f32, ht: f32, blunt: f32, foot: bool, n: u32) -> MeshData {
    let neck = r * lerp(0.68, 0.96, blunt); let mut c = if foot { vec![(0.0, hc * 0.008), (r * 0.30, hc * 0.008), (r * 0.33, hc * 0.003), (r * 0.36, 0.0), (r * 0.94, 0.0), (r, hc * 0.010), (r, hc * 0.045), (r * 0.80, hc * 0.060), (r * 0.80, hc * 0.090), (r, hc * 0.115)] } else { vec![(0.0, 0.0), (r, 0.0)] }; c.extend([(r * lerp(0.95, 1.0, blunt), hc * 0.80), (neck, hc * 0.90), (neck, hc), (0.0, hc)]);
    let b = neck * 0.93; let k = |t: f32| (b * (1.0 - t.powf(lerp(1.9, 2.8, blunt))).max(0.0).powf(lerp(0.85, 0.62, blunt)), hc + ht * t); let mut p = vec![(0.0, hc - 0.002), (b, hc - 0.002)]; p.extend([0.12, 0.35, 0.55, 0.72, 0.86, 0.95].map(k)); p.push((0.0, hc + ht));
    turn(&c, 0.0, n).pt(CASE).with(turn(&p, 0.0, n).pt(COPPER))
}

pub fn light() -> Built { done(light_asm()) }
pub fn light_lods() -> Vec<(MeshData, f32)> { chain(light().0) }
/// Teal tin with its lid thrown back: neat ranks of stubby pistol rounds, one missing.
pub fn light_asm() -> Asm {
    let mut a = Asm::default(); let (w, d) = (0.210, 0.136);
    a.add(tub(w, d, 0.078, 0.0060, 0.0, 0.0022, 0.016).pt(TEAL)); a.add(bx(w - 0.012, 0.010, d - 0.012, 0.0, 0.0, 0.040, 0.0).pt(VOID));
    for y in [0.010f32, 0.0745] { a.add(deck(&rrect(0.0, 0.0, w + 0.0050, d + 0.0050, 0.0180, 3), &[rrect(0.0, 0.0, w - 0.0060, d - 0.0060, 0.0130, 3)], 0.0070, 0.0024).at(vec3(0.0, y, 0.0)).pt(TEAL)); }
    // tray of pressed card with the rounds standing in it
    a.add(bx(w - 0.0130, 0.0060, d - 0.0130, 0.0010, 0.0, 0.0560, 0.0).pt(BATTEN)); for i in 0..5 { for j in 0..3 { let p = vec3(-0.0760 + 0.0380 * i as f32, 0.0, -0.0390 + 0.0390 * j as f32); if (i, j) == (4, 0) { a.add(hoop(0.0145, 0.0170, 0.0030, 0.0, 14).at(p + Vec3::Y * 0.0590).pt(VOID)); continue } a.add(round(0.0150, 0.0540, 0.0280, 1.0, false, 14).at(p + Vec3::Y * 0.0260)); } }
    // lid with a rolled edge and a raised field, on a long hinge
    let lid = |m: MeshData| m.rx(0.30).at(vec3(0.0, 0.0820, d * 0.5 + 0.0060)); a.add(lid(slab(&clip1(0.0, 0.0660, w + 0.0040, 0.1260, 0.0120, 0.0300), &[], 0.0110, 0.0036)).pt(TEAL)); a.add(lid(slab(&clip1(0.0, 0.0660, w - 0.0180, 0.1060, 0.0080, 0.0260), &[], 0.0040, 0.0016).at(Vec3::Z * 0.0066)).pt(TEAL)); a.add(lid(slab(&clip1(0.0, 0.0660, w - 0.0200, 0.1040, 0.0080, 0.0260), &[], 0.0016, 0.0).at(Vec3::Z * -0.0060)).pt(CREAM));
    a.add(rod(0.0050, 0.1700, 0.0010, 10).right().at(vec3(-0.0850, 0.0800, d * 0.5 + 0.0050)).pt(ZINC)); for x in [-0.0560f32, 0.0560] { a.add(lid(bx(0.0300, 0.0260, 0.0024, 0.0006, x, 0.0180, -0.0072)).pt(IRON)); }
    // hasp in front, wire handle at the left end
    a.add(bx(0.0300, 0.0320, 0.0050, 0.0014, 0.0600, 0.0620, -d * 0.5 - 0.0030).pt(IRON)); a.add(bx(0.0180, 0.0120, 0.0060, 0.0020, 0.0600, 0.0560, -d * 0.5 - 0.0070).pt(ZINC));
    let e = -w * 0.5 - 0.0040; for z in [-0.0300f32, 0.0300] { a.add(bx(0.0080, 0.0130, 0.0100, 0.0016, e + 0.0010, 0.0500, z).pt(IRON)); } a.add(tube(&spline(&[vec3(e, 0.0500, -0.0300), vec3(e - 0.0120, 0.0440, -0.0300), vec3(e - 0.0170, 0.0360, -0.0200), vec3(e - 0.0170, 0.0360, 0.0200), vec3(e - 0.0120, 0.0440, 0.0300), vec3(e, 0.0500, 0.0300)], 2), &[0.0026], 6).pt(ZINC));
    shown(a)
}

pub fn medium() -> Built { done(medium_asm()) }
pub fn medium_lods() -> Vec<(MeshData, f32)> { chain(medium().0) }
/// Board crate with battens and rope handles; two chargers of rifle rounds stand in it.
pub fn medium_asm() -> Asm {
    let mut a = Asm::default(); let (w, d, h) = (0.220, 0.140, 0.140);
    // four sides of three boards each, open joints between them
    for k in 0..3 { let y = 0.0240 + 0.0460 * k as f32; for z in [-1.0f32, 1.0] { a.add(bx(w, 0.0440, 0.0090, 0.0014, 0.0, y, z * (d * 0.5 - 0.0045)).pt(PLY)); } for x in [-1.0f32, 1.0] { a.add(bx(0.0090, 0.0440, d - 0.0190, 0.0014, x * (w * 0.5 - 0.0045), y, 0.0).pt(PLY)); } }
    a.add(bx(w - 0.0190, 0.0080, d - 0.0190, 0.0, 0.0, 0.0060, 0.0).pt(BATTEN)); a.add(bx(w - 0.0190, 0.0040, d - 0.0190, 0.0, 0.0, 0.0940, 0.0).pt(VOID));
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { a.add(bx(0.0240, h + 0.0020, 0.0080, 0.0016, x * (w * 0.5 - 0.0170), h * 0.5 + 0.0010, z * (d * 0.5 + 0.0035)).pt(BATTEN)); } a.add(bx(0.0080, 0.0220, d + 0.0060, 0.0016, x * (w * 0.5 + 0.0035), 0.0400, 0.0).pt(BATTEN)); }
    // corner irons on the upper edge
    for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { a.add(bx(0.0300, 0.0140, 0.0020, 0.0005, x * (w * 0.5 - 0.0140), h - 0.0060, z * (d * 0.5 + 0.0084)).pt(IRON)); a.add(bx(0.0020, 0.0140, 0.0320, 0.0005, x * (w * 0.5 + 0.0010), h - 0.0060, z * (d * 0.5 - 0.0080)).pt(IRON)); } }
    for z in [-0.0290f32, 0.0290] { for i in 0..5 { a.add(round(0.0160, 0.1000, 0.0560, 0.0, false, 14).at(vec3(-0.0760 + 0.0380 * i as f32, 0.0900, z))); }
        // charger: a folded steel strip that grips the necks
        for s in [-1.0f32, 1.0] { a.add(bx(0.1900, 0.0120, 0.0024, 0.0006, 0.0, 0.1420, z + s * 0.0174).pt(IRON)); } a.add(bx(0.1900, 0.0024, 0.0350, 0.0, 0.0, 0.1360, z).pt(IRON)); }
    for x in [-1.0f32, 1.0] { let e = x * (w * 0.5 + 0.0020); a.add(tube(&spline(&[vec3(e, 0.1000, -0.0320), vec3(e + x * 0.0200, 0.0900, -0.0290), vec3(e + x * 0.0270, 0.0740, 0.0), vec3(e + x * 0.0200, 0.0900, 0.0290), vec3(e, 0.1000, 0.0320)], 4), &[0.0060], 8).pt(ROPE)); for z in [-0.0320f32, 0.0320] { a.add(hoop(0.0060, 0.0110, 0.0040, 0.0010, 12).rz(FRAC_PI_2).at(vec3(e + x * 0.0010, 0.1000, z)).pt(IRON)); } }
    shown(a)
}

pub fn heavy() -> Built { done(heavy_asm()) }
pub fn heavy_lods() -> Vec<(MeshData, f32)> { chain(heavy().0) }
/// Five very large rounds lying in the saddles of a sledge, held by a webbing strap with a ratchet.
pub fn heavy_asm() -> Asm {
    let mut a = Asm::default(); let r = 0.0250; let lie = |m: MeshData, y: f32, z: f32, flip: bool| if flip { m.rz(FRAC_PI_2).at(vec3(0.1600, y, z)) } else { m.right().at(vec3(-0.1600, y, z)) };
    for x in [-0.1050f32, 0.0900] { let mut o = vec![vec2(-0.0980, 0.0200), vec2(0.0980, 0.0200), vec2(0.0980, 0.0600)]; for c in [0.0560f32, 0.0, -0.0560] { for i in 0..=8 { let t = i as f32 / 8.0 * PI; o.push(vec2(c + t.cos() * r * 1.03, 0.0620 - t.sin() * r)); } } o.push(vec2(-0.0980, 0.0600)); a.add(slab(&o, &[], 0.0260, 0.0020).ry(FRAC_PI_2).at(vec3(x, 0.0, 0.0)).pt(BATTEN)); }
    for z in [-0.0720f32, 0.0, 0.0720] { a.add(bx(0.3300, 0.0120, 0.0560, 0.0018, 0.0, 0.0200, z).pt(PLY)); } for x in [-0.1200f32, 0.1200] { a.add(bx(0.0400, 0.0140, 0.2000, 0.0022, x, 0.0070, 0.0).pt(BATTEN)); }
    for (i, z) in [-0.0560f32, 0.0, 0.0560].iter().enumerate() { a.add(lie(round(r, 0.2300, 0.0920, 0.0, true, 20), 0.0620, *z, i == 1)); } for (i, z) in [-0.0280f32, 0.0280].iter().enumerate() { a.add(lie(round(r, 0.2300, 0.0920, 0.0, true, 20), 0.0620 + r * 1.66, *z, i == 0)); }
    let half = [(0.0160f32, 0.1010f32), (0.0400, 0.0975), (0.0620, 0.0880), (0.0780, 0.0800), (0.1080, 0.0610), (0.1290, 0.0440), (0.1350, 0.0280)]; let mut s: Vec<Vec3> = half.iter().map(|q| vec3(-0.0080, q.0, -q.1)).collect(); s.extend(half.iter().rev().map(|q| vec3(-0.0080, q.0, q.1))); a.add(ribbon(&spline(&s, 2), Vec3::X, 0.0340, 0.0034).pt(WEBBING));
    // ratchet: frame, drum, lever
    let set = |m: MeshData| m.rx(-0.85).at(vec3(-0.0080, 0.0975, -0.0735)); for s in [-1.0f32, 1.0] { a.add(set(bx(0.0030, 0.0180, 0.0460, 0.0008, s * 0.0205, 0.0, 0.0)).pt(IRON)); } a.add(set(rod(0.0070, 0.0440, 0.0010, 12).right().at(vec3(-0.0220, 0.0, 0.0))).pt(ZINC)); a.add(set(bx(0.0440, 0.0040, 0.0260, 0.0012, 0.0, 0.0090, -0.0140)).pt(ZINC));
    for x in [-1.0f32, 1.0] { a.add(tube(&spline(&[vec3(x * 0.1640, 0.0200, -0.0400), vec3(x * 0.1820, 0.0260, -0.0340), vec3(x * 0.1880, 0.0280, 0.0), vec3(x * 0.1820, 0.0260, 0.0340), vec3(x * 0.1640, 0.0200, 0.0400)], 3), &[0.0055], 8).pt(ROPE)); }
    shown(a)
}

pub fn shells() -> Built { done(shells_asm()) }
pub fn shells_lods() -> Vec<(MeshData, f32)> { chain(shells().0) }
/// Pressed tin in three terraces, red shells brass side up, one gone.
pub fn shells_asm() -> Asm {
    let mut a = Asm::default(); let step = |g: f32| rnd(&[(0.0840 + g, 0.0, 0.0030), (0.0840 + g, 0.0380 + g, 0.0050), (0.0280 + g, 0.0380 + g, 0.0020), (0.0280 + g, 0.0760 + g, 0.0050), (-0.0280 + g, 0.0760 + g, 0.0020), (-0.0280 + g, 0.1140 + g, 0.0050), (-0.0840 - g, 0.1140 + g, 0.0050), (-0.0840 - g, 0.0, 0.0030)], 3);
    a.add(plate(&step(0.0), &[], 0.2000, 0.0020).pt(CORAL)); for x in [-0.1030f32, 0.1030] { a.add(plate(&step(0.0050), &[], 0.0070, 0.0022).at(Vec3::X * x).pt(CORAL)); }
    for k in 0..3 { for i in 0..4 { let p = vec3(-0.0720 + 0.0480 * i as f32, 0.0380 + 0.0380 * k as f32, -0.0560 + 0.0560 * k as f32); a.add(hoop(0.0196, 0.0232, 0.0030, 0.0, 16).at(p + Vec3::Y * 0.0006).pt(CORAL)); if (k, i) == (0, 3) { a.add(rod(0.0200, 0.0012, 0.0, 16).at(p - Vec3::Y * 0.0004).pt(VOID)); continue }
        a.add(turn(&[(0.0190, 0.0), (0.0190, 0.0200)], 0.0, 16).at(p).pt(HULL)); a.add(turn(&[(0.0190, 0.0190), (0.0197, 0.0200), (0.0197, 0.0402), (0.0217, 0.0412), (0.0217, 0.0446), (0.0207, 0.0456), (0.0075, 0.0456), (0.0068, 0.0440), (0.0, 0.0440)], 0.0, 16).at(p).pt(CASE)); } }
    for s in [-1.0f32, 1.0] { a.add(bx(0.0200, 0.0160, 0.0050, 0.0012, s * 0.0600, 0.1000, 0.0862).pt(IRON)); } a.add(tube(&spline(&[vec3(-0.0600, 0.1020, 0.0870), vec3(-0.0560, 0.1220, 0.0960), vec3(-0.0300, 0.1320, 0.1010), vec3(0.0300, 0.1320, 0.1010), vec3(0.0560, 0.1220, 0.0960), vec3(0.0600, 0.1020, 0.0870)], 3), &[0.0040], 8).pt(ZINC));
    for x in [-0.0760f32, 0.0760] { for z in [-0.0600f32, 0.0600] { a.add(rod(0.0090, 0.0050, 0.0010, 10).at(vec3(x, -0.0030, z)).pt(RUBBER)); } } a.0 = a.0.at(Vec3::Y * 0.0030);
    shown(a)
}

pub fn rockets() -> Built { done(rockets_asm()) }
pub fn rockets_lods() -> Vec<(MeshData, f32)> { chain(rockets().0) }
/// Three rockets of the launcher standing nose up in a steel rack. What is hidden in the rack is not there.
pub fn rockets_asm() -> Asm {
    let mut a = Asm::default(); let [_, (_, r), _] = crate::guns::rocket_launcher::groups(); let (lo, hi) = r.0.bounds(); let c = (lo + hi) * 0.5; let mut one = reduce(&r.0.at(vec3(-c.x, -c.y, -lo.z)).rx(FRAC_PI_2), 0.0060, 0.0010); let (_, top) = one.bounds(); one = one.at(Vec3::Y * (0.4600 - top.y));
    one.idx = one.idx.chunks(3).filter(|t| t.iter().any(|&i| one.verts[i as usize].pos[1] > 0.0930)).flatten().copied().collect(); one = one.compact(); for v in &mut one.verts { v.pos[1] = v.pos[1].max(0.0600) }
    for (i, x) in [-0.1120f32, 0.0, 0.1120].iter().enumerate() { a.0.append(&one.clone().ry(0.4 + 0.7 * i as f32).at(vec3(*x, 0.0, 0.0))); }
    a.add(tub(0.3600, 0.1400, 0.0900, 0.0060, 0.0120, 0.0022, 0.0160).pt(SLATE)); a.add(bx(0.3460, 0.0040, 0.1260, 0.0, 0.0, 0.0900, 0.0).pt(VOID)); for y in [0.0180f32, 0.0990] { a.add(deck(&rrect(0.0, 0.0, 0.3650, 0.1450, 0.0180, 3), &[rrect(0.0, 0.0, 0.3520, 0.1320, 0.0130, 3)], 0.0070, 0.0024).at(Vec3::Y * y).pt(SLATE)); }
    let holes: Vec<_> = [-0.1120f32, 0.0, 0.1120].iter().map(|x| ngon(*x, 0.0, 0.0400, 16, 0.5)).collect(); a.add(deck(&rrect(0.0, 0.0, 0.3520, 0.1200, 0.0160, 3), &holes, 0.0090, 0.0020).at(Vec3::Y * 0.2100).pt(SLATE)); for x in [-0.1120f32, 0.0, 0.1120] { a.add(hoop(0.0370, 0.0410, 0.0140, 0.0010, 16).at(vec3(x, 0.2100, 0.0)).pt(RUBBER)); }
    for x in [-1.0f32, 1.0] { let q = |y: f32, z: f32| vec3(x * 0.1720, y, z); a.add(tube(&spline(&[q(0.0300, -0.0500), q(0.1800, -0.0500), q(0.2560, -0.0420), q(0.2800, 0.0), q(0.2560, 0.0420), q(0.1800, 0.0500), q(0.0300, 0.0500)], 3), &[0.0070], 8).pt(ZINC)); a.add(rod(0.0110, 0.0520, 0.0016, 14).rx(FRAC_PI_2).at(vec3(x * 0.1720, 0.2790, -0.0260)).pt(CORAL)); }
    for x in [-0.1150f32, 0.1150] { a.add(bx(0.0400, 0.0140, 0.1600, 0.0030, x, 0.0070, 0.0).pt(RUBBER)); }
    shown(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ammo_sizes() { for (n, m) in [("light", light().0), ("medium", medium().0), ("heavy", heavy().0), ("shells", shells().0), ("rockets", rockets().0)] { let (a, b) = m.bounds(); println!("ammo {n} {} tris {a:?} {b:?}", m.tris()); assert!((2_000..=6_500).contains(&m.tris()), "{n} {}", m.tris()); assert!(a.y > -0.002 && a.y < 0.002, "{n} does not stand on the ground"); } }
}
