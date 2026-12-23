//! Weapons and the harvesting tool, one file each. Gun space: x right, y up, f forward (-Z); origin at the right palm.
//! Every file owns `pub const S: Sockets` and builds its mesh OUT FROM those points, so hands, sights and flashes cannot drift from the geometry
//! (tests/sockets.rs checks 5 mm). Meaning of the points:
//! * muzzle: centre of the front face of the barrel. * left_hand: where the palm touches (underside of the fore-end; haft axis for the tool;
//!   side of the grip for the pistol). * eject: centre of the ejection port surface. * mag: centre of the magazine (or loading gate).
//! * sight: centre of the sight aperture or lens; ADS brings this height to the eye.
use crate::style::*;
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::math::{lerp, saturate, smoothstep};
use pal_core::mesh::TriBvh;
use pal_core::*;
pub mod ar;
pub mod launcher;
pub mod pickaxe;
pub mod pistol;
pub mod pump;
pub mod smg;
pub mod sniper;
pub mod tac;

/// Attachment points in weapon-local space, matching the geometry.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sockets { pub muzzle: Vec3, pub left_hand: Vec3, pub eject: Vec3, pub mag: Vec3, pub sight: Vec3 }

pub fn sockets(k: ItemKind) -> Sockets {
    match k { ItemKind::AssaultRifle => ar::S, ItemKind::PumpShotgun => pump::S, ItemKind::TacShotgun => tac::S, ItemKind::Smg => smg::S, ItemKind::Pistol => pistol::S, ItemKind::Sniper => sniper::S, ItemKind::Launcher => launcher::S,
        ItemKind::Pickaxe => pickaxe::S, ItemKind::BuildPlan => Sockets { left_hand: Vec3::new(-0.215, 0.0, 0.0), ..Sockets::default() }, _ => Sockets::default() }
}
pub fn list() -> Vec<Entry> { vec![("gear/pickaxe", pickaxe::build), ("gear/ar", ar::build), ("gear/pump", pump::build), ("gear/tac", tac::build), ("gear/smg", smg::build), ("gear/pistol", pistol::build), ("gear/sniper", sniper::build), ("gear/launcher", launcher::build)] }

// ---------- shared weapon parts ----------
/// Finish a weapon: 12 cm tessellation, 6 cm AO reach.
pub fn finish(a: Asm) -> Built { (a.done(0.12, 0.06, false), vec![]) }
/// All faces that share one paint, ready for pal_bake.
pub struct PaintPart { pub mat: Mat, pub col: u32, pub mesh: MeshData }
/// Split a weapon by paint and drop faces buried inside other parts (they would only waste texels). The paint of a connected piece is its most
/// common exact vertex colour: chamfers carry noise-mixed wear colours that never repeat.
pub fn paint_parts(a: Asm) -> Vec<PaintPart> {
    use rayon::prelude::*; use std::collections::{BTreeMap, HashMap};
    let m = a.0; let bvh = TriBvh::new(&m); let mut rng = pal_core::math::Rng::new(5); let dirs: Vec<Vec3> = (0..40).map(|_| rng.on_sphere()).collect(); let v = |i: u32| &m.verts[i as usize];
    let fnrm: Vec<Vec3> = m.idx.chunks(3).map(|t| (v(t[1]).p() - v(t[0]).p()).cross(v(t[2]).p() - v(t[0]).p()).normalize_or_zero()).collect();
    let seen: Vec<bool> = m.idx.par_chunks(3).enumerate().map(|(i, t)| { let p = [v(t[0]).p(), v(t[1]).p(), v(t[2]).p()]; let c = (p[0] + p[1] + p[2]) / 3.0; let n = fnrm[i]; if n == Vec3::ZERO { return false }
        // sample every 8 mm: a big face may be hidden except for one corner
        let k = ((p[0].distance(p[1]).max(p[1].distance(p[2])).max(p[2].distance(p[0])) / 0.008).ceil() as usize).clamp(2, 14); let q: Vec<Vec3> = (0..=k).flat_map(|i| (0..=k - i).map(move |j| (i, j))).map(|(i, j)| { let (u, w) = (i as f32 / k as f32, j as f32 / k as f32); (p[0] * u + p[1] * w + p[2] * (1.0 - u - w)).lerp(c, 0.06) }).collect();
        q.iter().any(|q| { let o = *q + n * 0.0001; let back = dirs.iter().filter(|d| { let d = if d.dot(n) < 0.0 { -**d } else { **d }; bvh.hit_tri(o, d, 0.5).is_some_and(|(_, k)| fnrm[k as usize].dot(d) > 0.0) }).count(); back * 2 <= dirs.len() }) }).collect();
    // cloth panels meet edge to edge in different colours, so for fabric the colour keeps pieces apart
    let mut id: HashMap<([i32; 3], u32), u32> = HashMap::new(); let key: Vec<u32> = m.verts.iter().map(|v| { let n = id.len() as u32; let c = if v.mat == Mat::Fabric as u8 { 1 + ((v.col[0] as u32) << 16 | (v.col[1] as u32) << 8 | v.col[2] as u32) } else { 0 }; *id.entry((v.pos.map(|x| (x * 65536.0).round() as i32), c)).or_insert(n) }).collect();
    let mut up: Vec<u32> = (0..id.len() as u32).collect(); fn root(up: &mut [u32], mut i: u32) -> u32 { while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize] } i }
    for t in m.idx.chunks(3) { let q = root(&mut up, key[t[0] as usize]); for k in 1..3 { let c = root(&mut up, key[t[k] as usize]); up[c as usize] = q } }
    let mut tally: HashMap<u32, BTreeMap<(u8, u32), u32>> = HashMap::new(); for (i, v) in m.verts.iter().enumerate() { let r = root(&mut up, key[i]); *tally.entry(r).or_default().entry((v.mat, (v.col[0] as u32) << 16 | (v.col[1] as u32) << 8 | v.col[2] as u32)).or_insert(0) += 1; }
    let paint: HashMap<u32, (u8, u32)> = tally.into_iter().filter_map(|(r, t)| t.into_iter().max_by_key(|x| x.1).map(|x| (r, x.0))).collect();
    let mut o: BTreeMap<(u8, u32), Vec<u32>> = BTreeMap::new(); for (i, t) in m.idx.chunks(3).enumerate() { if !seen[i] { continue } let r = root(&mut up, key[t[0] as usize]); if let Some(p) = paint.get(&r) { o.entry(*p).or_default().extend_from_slice(t) } }
    o.into_iter().map(|((mat, col), idx)| PaintPart { mat: Mat::from_u8(mat), col, mesh: MeshData { verts: m.verts.clone(), idx, skin: vec![] }.compact() }).collect()
}
/// Pistol grip through the palm at the origin: raked back, palm swell, finger grooves, ribbed back strap, flared foot. `w` = half width.
pub fn pistol_grip(a: &mut Asm, body: Pt, strap: Pt, top: f32, len: f32, w: f32) {
    let v = vec3(0.0, 0.26, -1.0); let at = |t: f32| g(0.0, top - len * t, 0.010 - 0.050 * t);
    a.add(grip(&[(at(0.0), w * 0.88, 0.028), (at(0.16), w * 0.90, 0.0245), (at(0.30), w, 0.0265), (at(0.42), w * 1.04, 0.0245), (at(0.56), w * 1.06, 0.0268), (at(0.70), w * 1.02, 0.0245), (at(0.86), w * 1.05, 0.0270), (at(1.0), w * 1.12, 0.0295)], v, 3.0, 14).pt(body));
    // raised side panel with raked ribs, and a full-length back strap
    for i in 0..5 { let c = at(0.30 + 0.115 * i as f32); a.add(plate(&slot(-c.z - 0.001, c.y, 0.027, 0.0056, 0.005, 0.0), &[], w * 2.1 + 0.003, 0.0011).pt(strap)); }
    let (p, q) = (at(0.10), at(0.96)); let o = |c: Vec3, d: f32| vec2(-c.z + d, c.y - d * 0.26);
    a.add(plate(&[o(p, -0.016), o(p, -0.0275), o(at(0.36), -0.0268), o(at(0.56), -0.0288), o(q, -0.0300), o(q, -0.018)], &[], w * 1.15, 0.002).pt(strap));
    let c = at(1.05); a.add(block(w * 2.42, 0.010, 0.063, 0.003).rx(-0.26).at(c).pt(strap));
}
/// Trigger guard loop plus curved trigger. `y` = receiver underside.
pub fn trigger(a: &mut Asm, f0: f32, f1: f32, y: f32, drop: f32, body: Pt, blade: Pt) {
    let t = 0.0058; let o = rnd(&[(f0, y + 0.004, 0.0), (f0 - 0.004, y - drop * 0.9, 0.008), (f0 + 0.012, y - drop, 0.008), (f1 - 0.012, y - drop, 0.012), (f1, y - drop * 0.35, 0.008), (f1 + 0.006, y + 0.004, 0.0)], 2);
    let h = rnd(&[(f0 + t, y - 0.001, 0.002), (f0 + t, y - drop + t, 0.007), (f1 - 0.012 - t * 0.3, y - drop + t, 0.01), (f1 - t, y - drop * 0.35, 0.006), (f1 - t * 0.6, y - 0.001, 0.002)], 2);
    a.add(plate(&o, &[h], 0.015, 0.0018).pt(body));
    let c = f0 + (f1 - f0) * 0.45; a.add(plate(&pts(&[(c + 0.004, y + 0.002), (c - 0.004, y + 0.002), (c - 0.0045, y - drop * 0.32), (c + 0.001, y - drop * 0.68), (c + 0.0055, y - drop * 0.66), (c + 0.0015, y - drop * 0.34)]), &[], 0.008, 0.001).pt(blade));
}
/// Coral / cream / ink ranging band (3:1:1) wrapped around a barrel along forward from `f`, total length `l`.
pub fn ranging_band(a: &mut Asm, y: f32, f: f32, l: f32, r: f32, segs: u32) { let u = l / 5.0; let mut p = f; for (k, n) in [3.0, 1.0, 1.0].iter().enumerate() { a.add(rod(r, u * n - 0.0006, 0.0008, segs).fwd().go(0.0, y, p).pt(BAND[k])); p += u * n; } }
/// Enamel rarity tag on both flanks: framed plate with one clipped corner. `x` = flank half width.
pub fn rarity_tag(a: &mut Asm, x: f32, y: f32, f: f32, w: f32, h: f32, frame: Pt) { let c = h * 0.32; a.add(plate(&clip_rect(f, y, w + 0.005, h + 0.005, c), &[], x * 2.0 + 0.0024, 0.0009).pt(frame)); a.add(plate(&clip_rect(f, y, w, h, c), &[], x * 2.0 + 0.0046, 0.0011).pt(TAG)); }
/// The four-stake Palisade mark, `h` tall, raised on the +X flank.
pub fn stakes(a: &mut Asm, x: f32, y: f32, f: f32, h: f32, p: Pt) { let u = h / 7.0; for (i, n) in [5.0f32, 7.0, 4.0, 6.0].iter().enumerate() { let c = f + (i as f32 - 1.5) * u * 1.7; let (l, t) = (y - h * 0.5, y - h * 0.5 + u * n); let d = if i % 2 == 0 { u } else { 0.0 }; a.add(plate(&pts(&[(c - u * 0.5, l), (c + u * 0.5, l), (c + u * 0.5, t - u + d), (c - u * 0.5, t - d)]), &[], 0.0016, 0.0).go(x, 0.0, 0.0).pt(p)); } a.add(plate(&rrect(f, y - h * 0.1, u * 7.4, u * 0.8, 0.0, 1), &[], 0.0019, 0.0).go(x, 0.0, 0.0).pt(p)); }
/// Knurled dial with a raised hub and screw, axis along +X, centred at x.
pub fn dial(x: f32, y: f32, f: f32, r: f32, t: f32, rim: Pt, hub: Pt) -> MeshData { let s = x.signum(); let n = (r * 700.0).clamp(7.0, 10.0) as u32; let q = |m: MeshData| m.ry(std::f32::consts::FRAC_PI_2);
    q(slab(&knurl(r * 0.92, r, n), &[], t, t * 0.16)).go(x, y, f).pt(rim).with(turn(&[(r * 0.62, 0.0), (r * 0.62, t * 0.32), (0.0, t * 0.32)], t * 0.1, 12).rz(-s * std::f32::consts::FRAC_PI_2).go(x + s * t * 0.45, y, f).pt(hub)).with(screw(r * 0.24).rz(-s * std::f32::consts::FRAC_PI_2).go(x + s * t * 0.82, y, f).pt(STEEL_LT)) }
/// Hex nut or bolt head, axis +X, centred at x.
pub fn hexnut(x: f32, y: f32, f: f32, r: f32, t: f32, p: Pt) -> MeshData { slab(&ngon(0.0, 0.0, r, 6, 0.25), &[], t, t * 0.2).ry(std::f32::consts::FRAC_PI_2).go(x, y, f).pt(p) }
/// Placeholder body for weapons still in production; keeps names, scale and sockets valid.
pub fn rough(s: Sockets, back: f32, p: Pt) -> Built { let mut a = Asm::default(); let l = -s.muzzle.z + back; a.add(block(0.05, 0.075, l * 0.6, 0.01).go(0.0, s.muzzle.y - 0.005, -back + l * 0.3).pt(p)); a.add(rod(0.016, -s.muzzle.z, 0.003, 12).fwd().go(0.0, s.muzzle.y, 0.0).pt(STEEL)); pistol_grip(&mut a, COAL, RUBBER, 0.05, 0.11, 0.017); finish(a) }
