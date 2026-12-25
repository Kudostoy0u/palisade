//! Left hand against the real guns: how deep the middle line of each finger lies inside the mesh.
use super::*;
use super::anim_grip::*;
use super::anim_guns::*;
use crate::body::rig::{weigh, Mask, AD, AP, SH, TH0, TH1, TH2, WRIST};
use pal_core::mesh::{MeshData, TriBvh};
use rayon::prelude::*;
const K: f32 = 1.2; // size of the gloves: 1.18 and 1.24
const NAMES: [&str; 5] = ["index", "middle", "ring", "little", "thumb"];
/// How deep the middle of a finger may lie in the gun. Its skin is 11 mm away from it: at 3 mm nothing comes out on the other side.
const DEEP: f32 = 0.003;
/// Guns whose grip is still wrong. They are measured and printed, but do not fail the test. A gun leaves this list when it is cured; none may be added to get a new gun through.
const OPEN: &[&str] = &[]; // guns whose grip is not solved yet; none since 24 Dec

/// A point of the left hand in the pose the body was made in, with the joints that move it.
struct Pt { at: Vec3, w: [(usize, f32); 4], finger: usize, along: f32 }
fn point(s: f32, v: f32, f: f32, finger: usize, along: f32) -> Pt { let mut p = SH + AD * (WRIST + s * K) + AP * (v * K); p.z = 0.008 - f * K; p.x = -p.x; let all = weigh(p, Mask::Hand); let mut w: Vec<(usize, f32)> = all.iter().copied().enumerate().filter(|x| x.1 > 1e-4).collect(); w.sort_by(|a, b| b.1.total_cmp(&a.1)); w.truncate(4); let sum: f32 = w.iter().map(|x| x.1).sum(); let mut o = [(0, 0.0); 4]; for (o, x) in o.iter_mut().zip(w) { *o = (x.0, x.1 / sum) } Pt { at: p, w: o, finger, along } }
/// The middle lines of the five fingers as the glove is sculpted (body_form.rs `hand`), then nine points on the skin of the palm (finger 5).
fn hand_points() -> Vec<Pt> {
    let mut o = vec![];
    for (n, (z, s0, l, a, bend)) in [(0.0318f32, 0.088f32, 0.074f32, 0.060f32, 0.55f32), (0.0106, 0.093, 0.082, 0.014, 0.95), (-0.0106, 0.090, 0.076, -0.030, 1.10), (-0.0312, 0.082, 0.060, -0.085, 1.30)].into_iter().enumerate() {
        let dir = |b: f32| vec3(b.cos(), -b.sin(), a); let mut p = vec3(s0 - 0.006, 0.0025, z); let mut along = 0.0; for (b, part) in [(0.16, 0.46), (0.50, 0.30), (0.76, 0.24)] { for _ in 0..4 { p += dir(b * bend) * (l * part / 4.0); along += part / 4.0; o.push(point(p.x, p.y, p.z, n, along)) } } }
    for i in 1..=10 { let u = i as f32 / 10.0; let c = if u < 0.5 { TH0.lerp(TH1, u * 2.0) } else { TH1.lerp(TH2, u * 2.0 - 1.0) }; o.push(point(c.x - WRIST, c.y, c.z, 4, u)) }
    for s in [0.030f32, 0.055, 0.080] { for f in [-0.024f32, 0.0, 0.022] { o.push(point(s, -0.0145, f, 5, 0.0)) } }
    o
}
/// How deep a point lies in the gun, 0 outside. Inside is where the gun is met on every side of the barrel, or on every side seen from above; a hollow handguard is as solid as a full one.
fn depth(gun: &TriBvh, p: Vec3) -> f32 {
    let ring = |a: Vec3, b: Vec3| -> f32 { let mut least = 9.0f32; for k in 0..16 { let (s, c) = ((k as f32 + 0.37) / 16.0 * TAU).sin_cos(); let d = a * c + b * s; let mut far = 0.0f32; let mut o = 0.0f32; while let Some(h) = gun.hit_tri(p + d * o, d, 0.08 - o) { far = o + h.0; o = far + 2e-4; if o >= 0.08 { break } } if far == 0.0 { return 0.0 } least = least.min(far) } least };
    ring(Vec3::X, Vec3::Y).max(ring(Vec3::X, Vec3::Z))
}
/// The same for a hand that goes through an opening (a carrying handle, the space behind an upright grip): inside is where most ways out leave through the back of a face.
fn in_metal(gun: &TriBvh, whole: &MeshData, p: Vec3) -> f32 { let (mut back, mut near) = (0, 9.0f32); for k in 0..26 { let k = if k < 13 { k } else { k + 1 }; let d = vec3((k % 3) as f32 - 1.0, (k / 3 % 3) as f32 - 1.0, (k / 9) as f32 - 1.0).normalize(); if let Some((t, f)) = gun.hit_tri(p, d, 1.0) { let v = |i: usize| whole.verts[whole.idx[f as usize * 3 + i] as usize].p(); if (v(1) - v(0)).cross(v(2) - v(0)).dot(d) > 0.0 { back += 1; near = near.min(t) } } } if back >= 17 { near } else { 0.0 } }
struct Gun { mesh: &'static str, hold: Hold, rig: GunRig, whole: MeshData }
impl Gun { fn fist(&self) -> bool { matches!(self.rig.fore, Fore::Post(_) | Fore::Top(_)) } fn inside(&self, bvh: &TriBvh, p: Vec3) -> f32 { if self.fist() { in_metal(bvh, &self.whole, p) } else { depth(bvh, p) } } }
/// Every gun of the game that has a model of its own and is held with both hands on it (a pistol has the left hand round the right one).
fn guns() -> Vec<Gun> { let make = |mesh: &'static str, hold: Hold, s: pal_gear::Sockets, parts: &[pal_gear::guns::parts::Part], build: fn() -> pal_gear::Built| { let mut rig = GunRig { fore: Fore::of(mesh), left: s.left_hand, sight: s.sight.y, ..Default::default() }; for (o, p) in rig.parts.iter_mut().zip(parts) { *o = Some(RigPart { role: Role::of(p.name), pivot: p.pivot, axis: p.axis, travel: p.travel, hand: p.hand }) } Gun { mesh, hold, rig, whole: build().0 } };
    let all = pal_gear::entries(); // one-handed guns by their hold in the item table; two models may be here before they are in it
    let mut seen: Vec<&str> = ItemKind::ALL.iter().filter(|k| k.is_gun() && k.def().hold == Hold::Pistol).map(|k| k.mesh_name()).chain(["gear/heavy_pistol", "gear/revolver"]).collect(); let mut l: Vec<(&'static str, Hold, pal_gear::Sockets, &[pal_gear::guns::parts::Part], fn() -> pal_gear::Built)> = ItemKind::ALL.iter().filter(|k| k.is_gun() && k.def().hold != Hold::Pistol).filter_map(|k| { let m = k.mesh_name(); if seen.contains(&m) { return None } seen.push(m); all.iter().find(|e| e.0 == m).map(|e| (m, k.def().hold, pal_gear::sockets(*k), pal_gear::guns::parts::parts(*k), e.1)) }).collect();
    for g in pal_gear::guns::parts::GUNS.iter().filter(|g| !seen.contains(&g.mesh)) { let h = match g.mesh { m if m.contains("shotgun") || m.contains("pump") => Hold::Shotgun, m if m.contains("sniper") => Hold::Sniper, m if m.contains("smg") => Hold::Smg, _ => Hold::Rifle }; if let Some(e) = all.iter().find(|e| e.0 == g.mesh) { l.push((g.mesh, h, g.sockets, g.parts, e.1)) } }
    l.into_par_iter().map(|(m, h, s, p, b)| make(m, h, s, p, b)).collect() }

/// No finger of the left hand goes through the gun: standing, running, crouching and aiming, on every gun.
#[test] fn no_finger_goes_through_the_gun() {
    let pts = hand_points(); let rows: Vec<(String, f32)> = guns().par_iter().map(|g| { let bvh = TriBvh::new(&g.whole); let mut worst = [(0.0f32, "", 0.0f32); 5];
        for (pose, ads, vel, crouch) in [("stands", 0.0, 0.0, false), ("runs", 0.0, 5.6, false), ("crouches", 0.0, 0.0, true), ("aims", 1.0, 0.0, false)] { let i = AnimInput { grounded: true, hold: g.hold, ads, vel_local: vec3(0.0, 0.0, vel), crouch, ..Default::default() }; let mut a = Animator::new(); a.set_gun(Some(g.rig)); for _ in 0..90 { a.update(&i, 1.0 / 60.0, 0, &|_, _| 0.0) }
            let inv = a.weapon_xform().inverse(); for q in pts.iter().filter(|q| q.finger < 5) { let p = inv.transform_point3(q.w.iter().map(|(j, w)| a.palette[*j].transform_point3(q.at) * *w).sum::<Vec3>()); let d = g.inside(&bvh, p); if d > worst[q.finger].0 { worst[q.finger] = (d, pose, q.along) } } }
        let l: String = NAMES.iter().zip(&worst).map(|(n, w)| if w.0 > 0.0 { format!(" {n} {:.0} mm ({}, at {:.0} %)", w.0 * 1000.0, w.1, w.2 * 100.0) } else { format!(" {n} free") }).collect(); (format!("{:<24}{l}", g.mesh), worst.iter().map(|w| w.0).fold(0.0, f32::max)) }).collect();
    let open = |r: &(String, f32)| OPEN.iter().any(|o| r.0.split(' ').next() == Some(*o)); for r in &rows { println!("GRIP {} {}", if r.1 <= DEEP { "good" } else if open(r) { "OPEN" } else { "BAD " }, r.0) } let bad: Vec<&str> = rows.iter().filter(|r| r.1 > DEEP && !open(r)).map(|r| r.0.trim()).collect(); assert!(bad.is_empty(), "fingers in the gun: {bad:#?}");
}

/// Signed distance to the gun near its fore-end: 2.5 mm cells, negative inside.
struct Field { lo: Vec3, n: [usize; 3], d: Vec<f32> }
const CELL: f32 = 0.0025;
impl Field {
    fn new(g: &Gun, gun: &TriBvh, c: Vec3) -> Field { let n = [72usize, 84, 112]; let lo = c - vec3(n[0] as f32, n[1] as f32, n[2] as f32 * 0.5 + 4.0) * CELL * vec3(0.5, 0.5, 1.0); let at = |i: usize| lo + vec3((i % n[0]) as f32, (i / n[0] % n[1]) as f32, (i / n[0] / n[1]) as f32) * CELL; let len = n[0] * n[1] * n[2];
        let solid: Vec<bool> = (0..len).into_par_iter().map(|i| g.inside(gun, at(i)) > 0.0).collect(); let far = |want: bool| -> Vec<f32> { let mut g: Vec<f32> = solid.iter().map(|s| if *s == want { 0.0 } else { 1e6 }).collect();
            for (step, m) in [(1usize, n[0]), (n[0], n[1]), (n[0] * n[1], n[2])] { let starts: Vec<usize> = (0..len).filter(|i| i / step % m == 0).collect(); let lines: Vec<(usize, Vec<f32>)> = starts.par_iter().map(|s| { let f: Vec<f32> = (0..m).map(|k| g[s + k * step]).collect(); (*s, (0..m).map(|a| f.iter().enumerate().map(|(b, v)| v + (a as f32 - b as f32).powi(2)).fold(f32::MAX, f32::min)).collect()) }).collect(); for (s, l) in lines { for (k, v) in l.into_iter().enumerate() { g[s + k * step] = v } } } g };
        let (o, i) = (far(true), far(false)); Field { lo, n, d: o.iter().zip(&i).map(|(o, i)| (if *o > 0.0 { o.sqrt() - 0.5 } else { 0.5 - i.sqrt() }) * CELL).collect() } }
    fn at(&self, p: Vec3) -> f32 { let q = ((p - self.lo) / CELL).clamp(Vec3::ZERO, vec3(self.n[0] as f32, self.n[1] as f32, self.n[2] as f32) - 1.001); let (i, f) = (q.floor(), q.fract()); let v = |x: usize, y: usize, z: usize| self.d[(i.x as usize + x) + self.n[0] * ((i.y as usize + y) + self.n[1] * (i.z as usize + z))];
        let x = |y, z| lerp(v(0, y, z), v(1, y, z), f.x); lerp(lerp(x(0, 0), x(1, 0), f.y), lerp(x(0, 1), x(1, 1), f.y), f.z) }
}
/// The hand on the gun at rest, in gun space, exactly as `Upper` places it.
fn placed(g: &Gun, f: &Fit, pts: &[Pt]) -> Vec<Vec3> { let b = binds(); let (p, q) = if g.fist() { let mut rig = g.rig; let n = match g.rig.fore { Fore::Top(_) => (vec3(0.93, -0.05, -0.36), vec3(0.0, -1.0, 0.12), 0.066), _ => (vec3(0.10, 0.05, -1.0), vec3(1.0, 0.0, 0.10), 0.072) }; let v = rig.left; if matches!(rig.fore, Fore::Post(_)) && v.x.abs() < 0.004 { rig.left = v + vec3(-0.0155, 0.0, -0.020) } let (h, p) = f.turn(n.0, n.1); grip_frame(At::P(rig.left - p.normalize() * f.palm, h, p, n.2, 1.0)) }
    else { let (h, n) = f.hand(); let q = hand_rot(L, h, n); (within_reach(g.hold, g.rig.hold_at()) - Vec3::Z * f.ahead - q * (b.h0[L] * 0.072 + b.p0[L] * f.palm), q) }; let [k, m, t] = f.joints(); let (hand, f1, f2, th) = (bp(J::HandL), bp(J::FingersL), bp(J::Fingers2L), bp(J::ThumbL));
    let a = p + q * (f1 - hand); let c = a + q * k * (f2 - f1); let xf = |j: usize, v: Vec3| if j == J::FingersL as usize { a + q * k * (v - f1) } else if j == J::Fingers2L as usize { c + q * k * m * (v - f2) } else if j == J::ThumbL as usize { p + q * (th - hand) + q * t * (v - th) } else { p + q * (v - hand) };
    pts.iter().map(|x| x.w.iter().map(|(j, w)| xf(*j, x.at) * *w).sum()).collect() }
/// What is wrong with a grip: fingers in the gun above all, then pads and palm that do not touch, then a hand that is bent oddly.
fn cost(g: &Gun, s: &Field, f: &Fit, pts: &[Pt]) -> f32 { let want = WANT.iter().find(|w| w.0 == g.mesh); let mut c = 0.0; for (x, p) in pts.iter().zip(placed(g, f, pts)) { if let Some((_, (back, front), top, _)) = want { if x.finger < 4 && x.along > 0.10 { c += (((back + p.z).max(0.0) + (-p.z - front).max(0.0)) * 1000.0 * 0.35).powi(2) + ((p.y - top).max(0.0) * 1000.0 * 0.9).powi(2) } } let d = s.at(p) * 1000.0; if x.finger == 5 { c += (d * if d < 0.0 { 0.45 } else { 0.10 }).powi(2) } else { let r = if x.finger == 4 { 12.5 } else { 11.0 }; c += ((r * 0.80 - d).max(0.0)).powi(2) * 1.6; if x.along > 0.70 { c += ((d - r).clamp(0.0, 30.0) * if want.is_some() { 0.40 } else { 0.11 }).powi(2) } } }
    c + 90.0 * f.roll.powi(2) + 10.0 * f.yaw.powi(2) + 25.0 * (f.fingers[0] - f.fingers[1]).powi(2) + 5.0 * (f.thumb[0] - 0.15).powi(2) + 5.0 * f.thumb[1].powi(2) }
/// Guns to fit; empty: all of them.
const ONLY: &[&str] = &[];
/// Where the four fingers belong on some guns: (gun, from and to, metres before the grip, highest place for the middle of a finger, how much nearer to the muzzle the arm lets the wrist go).
const WANT: &[(&str, (f32, f32), f32, f32)] = &[("gear/heavy_sniper", (0.290, 0.450), 0.110, 0.060), ("gear/pump", (0.325, 0.500), 0.046, 0.025), ("gear/burst_rifle", (0.110, 0.260), 0.083, 0.070), ("gear/ar", (0.215, 0.370), 0.110, 0.060), ("gear/battle_rifle", (0.250, 0.420), 0.120, 0.040)];
const RANGE: [(f32, f32); 7] = [(-0.005, 0.070), (-0.55, 0.55), (-0.80, 0.80), (0.15, 1.45), (0.10, 1.55), (-0.90, 0.80), (-0.90, 0.90)];
/// Prints a row of `FITS` for every gun: `cargo test -p pal_character --lib fit_the_grips -- --ignored --nocapture`
#[test] #[ignore] fn fit_the_grips() {
    let pts = hand_points(); for g in guns() { let bvh = TriBvh::new(&g.whole); let s = if ONLY.is_empty() || ONLY.contains(&g.mesh) { Field::new(&g, &bvh, within_reach(g.hold, g.rig.hold_at())) } else { continue };
        let best = (0..48u64).into_par_iter().map(|n| { let mut r = Rng::new(901 + n); let far = WANT.iter().find(|w| w.0 == g.mesh).map_or(0.0, |w| w.3); let mk = |v: &[f32; 8]| Fit::row(std::array::from_fn(|k| v[k])).ahead(v[7]); let wrist = |f: &Fit| { let (h, n) = f.hand(); let q = hand_rot(L, h, n); (within_reach(g.hold, g.rig.hold_at()) - Vec3::Z * f.ahead - q * (binds().h0[L] * 0.072 + binds().p0[L] * f.palm)).z }; let was = wrist(&Fit { ahead: 0.0, ..g.rig.fore.fit() }); let cost = |g: &Gun, s: &Field, f: &Fit, pts: &[Pt]| cost(g, s, f, pts) + if g.fist() { 0.0 } else { ((was - far - wrist(f)).max(0.0) * 1000.0 * 1.5).powi(2) };
            let range: [(f32, f32); 8] = std::array::from_fn(|k| if k == 7 { (0.0, if far > 0.0 { 0.12 } else { 0.0 }) } else if g.fist() && (1..3).contains(&k) { (-0.20, 0.20) } else if k == 4 && far > 0.0 { (0.45, 1.55) } else { RANGE[k] }); // a fist stays where the arm can bring it
            let mut v: [f32; 8] = std::array::from_fn(|k| r.range(range[k].0, range[k].1)); let mut c = cost(&g, &s, &mk(&v), &pts); let mut size = 0.30f32; for _ in 0..5000 { let mut w = v; for k in 0..8 { if r.chance(0.45) { w[k] = (w[k] + r.range(-1.0, 1.0) * size * (range[k].1 - range[k].0)).clamp(range[k].0, range[k].1) } } let d = cost(&g, &s, &mk(&w), &pts); if d < c { c = d; v = w } size = (size * 0.9990).max(0.004) } (c, v) }).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((9e9, [0.0; 8]));
        let v = best.1; let p = placed(&g, &Fit::row(std::array::from_fn(|k| v[k])).ahead(v[7]), &pts); let (zs, ys) = pts.iter().zip(&p).filter(|x| x.0.finger < 4 && x.0.along > 0.1).fold(((9.0f32, -9.0f32), -9.0f32), |a, x| ((a.0.0.min(-x.1.z), a.0.1.max(-x.1.z)), a.1.max(x.1.y))); let near = |f: usize| pts.iter().zip(&p).filter(|x| x.0.finger == f).map(|x| s.at(*x.1) * 1000.0).fold(99.0f32, f32::min);
        println!("FIT     (\"{}\", Fit::row([{:.3}, {:.2}, {:.2}, {:.2}, {:.2}, {:.2}, {:.2}]).ahead({:.3})), // {:?}, fingers from {:.3} to {:.3}, up to {:.3}; cost {:.0}; middle lines from the gun (mm): {:.0} {:.0} {:.0} {:.0}, thumb {:.0}, palm {:.0}", g.mesh, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], g.rig.fore, zs.0, zs.1, ys, best.0, near(0), near(1), near(2), near(3), near(4), near(5)) }
}

/// Seconds a reload takes in the simulation (pal_sim weapons.rs); a gun that is not listed here takes 2.2.
const RELOAD: &[(&str, f32)] = &[("gear/pump", 0.62), ("gear/tac", 0.46), ("gear/heavy_shotgun", 0.58), ("gear/smg", 1.9), ("gear/compact_smg", 2.5), ("gear/pistol", 1.4), ("gear/heavy_pistol", 1.8), ("gear/sniper", 2.7), ("gear/heavy_sniper", 3.4), ("gear/launcher", 2.8), ("gear/battle_rifle", 2.3), ("gear/minigun", 4.0), ("gear/bullpup_rifle", 2.4), ("gear/combat_shotgun", 3.2)];
/// His trunk (hips to the root of the neck) in the pose the body was made in.
struct Trunk { mesh: MeshData, bvh: TriBvh }
impl Trunk {
    fn new(m: &MeshData) -> Trunk { let on = |v: u32| { let s = &m.skin[v as usize]; let mut b = 0; for k in 1..4 { if s.weights[k] > s.weights[b] { b = k } } matches!(s.joints[b], 1..=4) }; let mut mesh = m.clone(); mesh.idx = m.idx.chunks(3).filter(|t| t.iter().all(|v| on(*v))).flatten().copied().collect(); let bvh = TriBvh::new(&mesh); Trunk { mesh, bvh } }
    /// How often the trunk goes round a point: 1 inside, 0 outside, also where neck, arms and legs are cut off and leave holes, and where one garment lies over another.
    fn around(&self, p: Vec3) -> f32 { self.mesh.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| self.mesh.verts[t[k] as usize].p() - p); let (la, lb, lc) = (a.length(), b.length(), c.length()); 2.0 * a.dot(b.cross(c)).atan2(la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb) }).sum::<f32>() / (4.0 * std::f32::consts::PI) }
    /// Ways out of 26 that leave through the back of a face, and the shortest of them, metres.
    fn ways_out(&self, p: Vec3) -> (usize, f32) { (0..27).filter(|k| *k != 13).fold((0, 9.0), |(n, near), k| { let d = vec3((k % 3) as f32 - 1.0, (k / 3 % 3) as f32 - 1.0, (k / 9) as f32 - 1.0).normalize(); let Some((t, f)) = self.bvh.hit_tri(p, d, 1.0) else { return (n, near) }; let v = |i: usize| self.mesh.verts[self.mesh.idx[f as usize * 3 + i] as usize].p(); if (v(1) - v(0)).cross(v(2) - v(0)).dot(d) > 0.0 { (n + 1, near.min(t)) } else { (n, near) } }) }
    /// How deep a point lies in him, metres; 0 outside. The exact count is slow and only asked where a third of the ways out speak for inside.
    fn depth(&self, p: Vec3) -> f32 { let (n, near) = self.ways_out(p); if n >= 9 && self.around(p) > 0.5 { near } else { 0.0 } }
}
/// How deep the middle line of the left forearm gets into his trunk during a whole reload: metres, when, and where between elbow (0) and wrist (1). Last: how straight the elbow gets, degrees.
fn forearm(b: &Trunk, mesh: &str, hold: Hold, rig: GunRig, base: &AnimInput) -> (f32, f32, f32, f32) {
    let len = RELOAD.iter().find(|r| r.0 == mesh).map_or(2.2, |r| r.1); let shells = rig.find(Role::Shell).is_some(); let dt = 1.0 / 60.0; let mut a = Animator::new(); a.set_gun(Some(rig)); let i = AnimInput { hold, grounded: true, ..*base }; for _ in 0..80 { a.update(&i, dt, 0, &|_, _| 0.0) }
    let n = (len / dt) as usize * if shells { 2 } else { 1 }; let mut worst = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for k in 0..n { let u = k as f32 * dt / len; a.update(&AnimInput { action: if shells { ActionKind::ReloadShell } else { ActionKind::Reload }, action_t: u.fract(), action_seq: 1 + u as u32, ..i }, dt, 0, &|_, _| 0.0); if k % 2 != 0 { continue }
        let at = |j: J| a.joints[j as usize].w_axis.truncate(); let (s, e, w) = (at(J::UpArmL), at(J::ForeArmL), at(J::HandL)); worst.3 = worst.3.max(180.0 - (e - s).angle_between(w - e).to_degrees());
        // the trunk bends little: the arm is looked at from the chest and from the waist, and counts where both find it inside
        let back = [J::Chest, J::Spine].map(|j| a.palette[j as usize].inverse()); for q in 0..=8 { let l = q as f32 / 8.0; let p = e.lerp(w, l); let d = back.iter().map(|m| b.depth(m.transform_point3(p))).fold(9.0, f32::min); if d > worst.0 { worst = (d, u, l, worst.3) } } }
    worst
}
/// Every gun with a left hand at work, two-handed or not.
fn reloaded() -> Vec<(&'static str, Hold, GunRig)> { let mut l: Vec<_> = guns().into_iter().map(|g| (g.mesh, g.hold, g.rig)).collect(); for k in [ItemKind::Pistol, ItemKind::HeavyPistol, ItemKind::Revolver] { let (s, m) = (pal_gear::sockets(k), k.mesh_name()); let mut rig = GunRig { fore: Fore::of(m), left: s.left_hand, sight: s.sight.y, ..Default::default() }; for (o, p) in rig.parts.iter_mut().zip(pal_gear::guns::parts::parts(k)) { *o = Some(RigPart { role: Role::of(p.name), pivot: p.pivot, axis: p.axis, travel: p.travel, hand: p.hand }) } for (n, p) in pal_gear::guns::parts::parts(k).iter().enumerate() { rig.carrier[n] = pal_gear::guns::parts::carrier(m, p.name).and_then(|c| pal_gear::guns::parts::parts(k).iter().position(|q| q.name == c)).map(|c| c as u8) } if !l.iter().any(|x| x.0 == m) { l.push((m, Hold::Pistol, rig)) } } l }
const STANCES: [(&str, f32, f32, bool); 5] = [("stands", 0.0, 0.0, false), ("runs", 5.6, 0.0, false), ("sprints", 7.8, 0.0, false), ("crouches", 0.0, 0.0, true), ("aims", 0.0, 1.0, false)];
/// The left forearm stays outside his trunk through every reload, however he stands or runs (not yet the rocket launcher at a sprint, whose carry is still to be made anew): on the slimmest body, on Datum and on Fetch. The two are dressed, and a sleeve may press a coat in by its own thickness.
#[test] fn no_reload_goes_through_the_chest() {
    let bodies: Vec<(&str, f32, Trunk)> = [("the bare body", 0.004, 7usize), ("Datum", 0.018, 0), ("Fetch", 0.018, 6)].into_par_iter().map(|(n, most, o)| (n, most, Trunk::new(&crate::build(o).finish(&crate::LOD_TRIS).swap_remove(1)))).collect();
    assert!(bodies.iter().all(|b| b.2.depth(vec3(0.0, 1.25, 0.0)) > 0.05), "the middle of the chest must count as inside");
    let bad: Vec<String> = reloaded().par_iter().flat_map_iter(|(mesh, hold, rig)| bodies.iter().flat_map(move |(who, most, b)| STANCES.iter().filter(|s| s.0 != "sprints" || *hold != Hold::Launcher).filter_map(move |(how, v, ads, crouch)| { let w = forearm(b, mesh, *hold, *rig, &AnimInput { vel_local: vec3(0.0, 0.0, *v), sprint: *v > 7.0, ads: *ads, crouch: *crouch, ..Default::default() }); (w.0 > *most).then(|| format!("{mesh} on {who}, {how}: {:.0} mm inside at {:.2} of the reload, {:.1} of the way from elbow to wrist", w.0 * 1000.0, w.1, w.2)) }))).collect();
    assert!(bad.is_empty(), "the left forearm goes through him:\n{}", bad.join("\n"))
}
/// The revolver's frame swings out to the left, the empties are gone, six fresh rounds come back, and everything sits in its place again at the end; also when the reload is broken off.
#[test] fn the_revolver_opens_is_emptied_and_shuts() {
    let (_, hold, rig) = reloaded().into_iter().find(|g| g.0 == "gear/revolver").expect("the revolver"); let n = |r: Role| rig.find(r).expect("a moving part").0; let (cyl, rounds, crane) = (n(Role::Cylinder), n(Role::Mag), n(Role::Crane)); let at = rig.parts[cyl].map(|p| p.pivot).expect("its axis");
    let base = AnimInput { hold, grounded: true, ..Default::default() }; let whole = |a: &Animator| rig.parts.iter().zip(a.gun_parts().iter()).all(|(p, q)| p.is_none() || q.shown && q.xf.abs_diff_eq(Mat4::IDENTITY, 1e-2));
    for stop in [1.0f32, 0.40, 0.60] { let mut a = Animator::new(); a.set_gun(Some(rig)); for _ in 0..80 { a.update(&base, 1.0 / 60.0, 0, &|_, _| 0.0) } assert!(whole(&a), "whole before the reload");
        for f in 0..132 { let t = f as f32 / 132.0; if t >= stop { break } a.update(&AnimInput { action: ActionKind::Reload, action_t: t, action_seq: 1, ..base }, 1.0 / 60.0, 0, &|_, _| 0.0); let p = a.gun_parts(); let aside = p[cyl].xf.transform_point3(at).x - at.x;
            if (0.20..0.88).contains(&t) { assert!(aside < -0.02, "the cylinder stands out to the left at {t:.2}: {aside:.3} m") } if (0.32..0.50).contains(&t) { assert!(!p[rounds].shown, "empty at {t:.2}") } if t > 0.52 { assert!(p[rounds].shown, "fresh rounds at {t:.2}") }
            if t > 0.87 { assert!((p[rounds].xf.to_cols_array().iter().zip(p[crane].xf.to_cols_array())).all(|(x, y)| (x - y).abs() < 1e-2), "the rounds sit in the cylinder at {t:.2}") } }
        for _ in 0..45 { a.update(&AnimInput { action_seq: 1, ..base }, 1.0 / 60.0, 0, &|_, _| 0.0) } assert!(whole(&a), "whole after a reload that ended at {stop}") }
}

/// Aiming a throw he holds it behind his ear, and the throw goes on from there without a jump. The launch pad is put down, not thrown: it stays low in front of him.
#[test] fn an_aimed_throw_starts_from_the_drawn_arm() { for (item, back) in [(ItemKind::Grenade, true), (ItemKind::LaunchPad, false)] { let mut a = Animator::new(); a.set_item(Some(item)); let b = AnimInput { grounded: true, hold: Hold::Throwable, ads: 1.0, ..Default::default() };
    let hand = |a: &Animator| a.weapon_xform().w_axis.truncate() - a.joints[J::Chest as usize].w_axis.truncate(); for _ in 0..60 { a.update(&b, 1.0 / 60.0, 0, &|_, _| 0.0) } let at = hand(&a); assert_eq!(at.z > 0.05 && at.y > 0.12, back, "{item:?} is held at {at:.2}");
    if back { let mut last = at; for f in 0..5 { a.update(&AnimInput { action: ActionKind::Throw, action_t: f as f32 / 27.0, action_seq: 1, ..b }, 1.0 / 60.0, 0, &|_, _| 0.0); let h = hand(&a); assert!(h.distance(last) < 0.16 && h.z > -0.10, "picture {f} of the throw: from {last:.2} to {h:.2}"); last = h } } } }

/// Sneaking and walking, every way and on a slope, no long gun turns by more than 6 degrees from one picture to the next (it was 60 for the shotguns, 45 for the launcher).
#[test] fn no_barrel_whips_up_while_he_sneaks() { let long: Vec<Gun> = guns().into_iter().filter(|g| g.hold != Hold::Pistol).collect(); long.par_iter().for_each(|g| for crouch in [true, false] { for dir in [vec3(0.0, 0.0, 1.0), vec3(0.0, 0.0, -1.0), vec3(1.0, 0.0, 0.0), vec3(-1.0, 0.0, 0.0), vec3(0.7, 0.0, 0.7)] { for up in [0.0f32, 0.577, -0.4] { for speed in if crouch { [1.6f32, 3.0] } else { [2.5, 5.5] } {
    let i = AnimInput { grounded: true, hold: g.hold, crouch, vel_local: dir * speed, slope: up.atan(), ..Default::default() }; let mut a = Animator::new(); a.set_gun(Some(g.rig)); let mut last = Vec3::ZERO;
    for f in 0..300 { a.update(&i, 1.0 / 60.0, 0, &|_, z| -z * up); let d = a.weapon_xform().transform_vector3(Vec3::NEG_Z).normalize(); if f > 60 { let t = d.angle_between(last).to_degrees(); assert!(t < 6.0, "{} crouched {crouch}, {speed} m/s towards {dir}, slope {up}: {t:.0} degrees in picture {f}", g.mesh) } last = d } } } } }) }

/// Crouched or sneaking on a slope of 30 degrees, up it or along it, no muzzle goes into the ground (the .50 was 48 cm deep).
#[test] fn no_muzzle_goes_into_the_slope() { guns().par_iter().filter(|g| g.hold != Hold::Pistol).for_each(|g| { let m = g.whole.verts.iter().map(|v| v.p()).min_by(|a, b| a.z.total_cmp(&b.z)).unwrap_or_default(); for (sx, sz) in [(0.0f32, -0.577f32), (0.577, 0.0), (-0.577, 0.0), (-0.408, -0.408)] { for v in [0.0f32, 2.2] {
    let i = AnimInput { grounded: true, hold: g.hold, crouch: true, vel_local: vec3(0.0, 0.0, v), slope: (-sz).atan(), ..Default::default() }; let mut a = Animator::new(); a.set_gun(Some(g.rig)); let mut least = 9.0f32;
    for f in 0..240 { a.update(&i, 1.0 / 60.0, 0, &|x, z| x * sx + z * sz); if f > 90 { let q = a.weapon_xform().transform_point3(m); least = least.min(q.y - q.x * sx - q.z * sz) } }
    println!("ROOM {:<22} slope {sx:.2} {sz:.2} at {v} m/s: {:.0} cm", g.mesh, least * 100.0); assert!(least > 0.03, "{} at {v} m/s on a slope of {sx}, {sz}: muzzle {:.0} cm above it", g.mesh, least * 100.0) } } }) }

/// Whatever small thing he carries, the player sees more than half of it past his body in every stance, looking level and 20 degrees down, on the slimmest outfit and on the widest; standing, a third of it is seen past the fist
/// as well; and it stays clear of the crosshair. Eye points: `pal_move::CameraRig` on open ground.
#[test] fn small_things_are_seen_past_him() {
    let things: Vec<(ItemKind, Vec<Vec3>)> = pal_gear::entries().into_iter().filter_map(|e| { let k = ItemKind::ALL.into_iter().find(|k| k.mesh_name() == e.0 && k.def().hold == Hold::Consumable)?; let m = e.1().0; Some((k, m.verts.iter().step_by((m.verts.len() / 150).max(1)).map(|v| v.p()).collect())) }).collect(); assert!(things.len() >= 5, "{} small things", things.len());
    let bodies: Vec<(usize, MeshData)> = vec![(4, crate::build(4).finish(&crate::LOD_TRIS).swap_remove(1)), (3, crate::build(3).finish(&crate::LOD_TRIS).swap_remove(1))]; let of_hand = |j: u8| { let mut j = j as usize; loop { if j == J::HandR as usize { return true } let up = JOINTS[j].1; if up as usize >= j { return false } j = up as usize } };
    let mut cases = vec![]; for (n, v, c) in [("stands", 0.0f32, false), ("walks", 4.4, false), ("sprints", 7.8, false), ("crouches", 0.0, true), ("sneaks", 2.2, true)] { for p in [0.0f32, -0.349] { for b in 0..2 { for t in 0..things.len() { cases.push((n, v, c, p, b, t)) } } } }
    let bad: Vec<String> = cases.par_iter().filter_map(|&(name, v, crouch, pitch, b, t)| { let (o, m) = &bodies[b]; let (k, pts) = &things[t]; let mut a = Animator::new(); a.set_item(Some(*k)); let i = AnimInput { hold: k.def().hold, grounded: true, vel_local: vec3(0.0, 0.0, v), sprint: v > 7.0, crouch, aim_pitch: pitch, ..Default::default() };
        let look = vec3(0.0, pitch.sin(), -pitch.cos()); let eye = vec3(0.72, if crouch { 1.24 } else { 1.76 }, 0.0) - look * 4.5; let (mut clear, mut seen, mut near) = (0.0f32, 0.0f32, 90.0f32);
        for f in 0..142 { a.update(&i, 1.0 / 60.0, 0, &|_, _| 0.0); if f < 112 || f % 16 != 0 { continue }
            let mut posed = m.clone(); for (q, s) in posed.verts.iter_mut().zip(&m.skin) { let p = q.p(); q.pos = (0..4).map(|k| a.palette[s.joints[k] as usize].transform_point3(p) * (s.weights[k] as f32 / 255.0)).sum::<Vec3>().to_array() } let all = TriBvh::new(&posed);
            let on = |v: u32| { let s = &m.skin[v as usize]; (0..4).any(|k| s.weights[k] > 90 && of_hand(s.joints[k])) }; posed.idx = m.idx.chunks(3).filter(|t| !t.iter().any(|v| on(*v))).flatten().copied().collect(); let trunk = TriBvh::new(&posed); let x = a.weapon_xform();
            let free = |b: &TriBvh| pts.iter().filter(|p| { let d = x.transform_point3(**p) - eye; b.hit_tri(eye, d.normalize(), d.length()).is_none() }).count() as f32 / pts.len() as f32 * 0.5; clear += free(&trunk); seen += free(&all); for p in pts { near = near.min((x.transform_point3(*p) - eye).angle_between(look).to_degrees()) } }
        let past_fist = if k.def().class == ItemClass::Fish { 0.10 } else { 0.33 }; // limit: a small fish lies almost whole in the fist
        let l = format!("{k:?} on outfit {o}, {name}, looking {pitch:.2}: {:.0} % clear of him, {:.0} % seen, {near:.1} degrees from the crosshair", clear * 100.0, seen * 100.0); if clear < 0.65 { println!("{l}") } (clear < 0.5 || near < 3.0 || (name == "stands" && seen < past_fist)).then_some(l) }).collect();
    assert!(bad.is_empty(), "hidden behind him:\n{}", bad.join("\n"))
}
