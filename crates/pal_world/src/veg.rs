//! Trees, undergrowth, rocks and cliffs.
//!
//! How it works: `Fields` rasterises what the scatter needs to know about the ground (biomes, forest density, distances to roads, solids, water and
//! steep faces). Every layer then proposes `Cand`idates in parallel from jittered cells, each cell with its own hashed RNG, so nothing depends on the
//! thread count. Candidates are ordered by (layer, random key) and thrown one after another into a spatial grid (dart throwing), cliffs first, flowers
//! last. Accepted ones are seated on the terrain in parallel and emitted in order.
use crate::{biome::{biome_with, Biome}, plan::Snowline};
use crate::occ::*;
use crate::out::Out;
use crate::plan::Plan;
use crate::terrain::{road_line, seg_dist, Ground};
use pal_core::math::*;
use pal_core::*;
use rayon::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// Broad groups used for budgets, spacing rules and tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Class { Tree, Bush, Plant, Rock, Cliff, Wood }
/// Class of a `nature/` mesh (with or without the prefix); None for everything else.
pub fn class(name: &str) -> Option<Class> {
    let n = name.strip_prefix("nature/").unwrap_or(name); let p = |s: &[&str]| s.iter().any(|q| n.starts_with(q));
    Some(if p(&["oak", "maple", "birch", "pine", "palm", "poplar", "dead_tree"]) { Class::Tree } else if p(&["bush"]) { Class::Bush } else if p(&["fern", "flowers", "reeds", "grass_tuft", "mushroom"]) { Class::Plant }
        else if p(&["cliff", "arch", "sea_stack"]) { Class::Cliff } else if p(&["rock", "rubble"]) { Class::Rock } else if p(&["log", "stump"]) { Class::Wood } else { return None })
}
/// Upper limits per class; forests and undergrowth are thinned evenly when a terrain change pushes past them.
const CAP: [(Class, usize); 4] = [(Class::Tree, 9000), (Class::Bush, 5200), (Class::Plant, 7900), (Class::Rock, 3000)];

// ---------------------------------------------------------------- groves

/// One kind of tree per grove (mixtures and spacing from the Nature department).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stand { Oak, Gold, Crimson, Green, Birch, Poplar, Spire, Fir, Upland, Snow, Palm, Bog }
impl Stand { /// grown trees with weights, sapling, spacing in metres
    fn trees(self) -> (&'static [(&'static str, f32)], &'static str, f32) { match self {
        Stand::Oak => (&[("oak_a", 2.5), ("oak_b", 2.3), ("oak_c", 2.2), ("oak_old", 0.7)], "oak_young", 8.0), Stand::Gold => (&[("maple_b", 1.0)], "maple_young", 7.0), Stand::Crimson => (&[("maple_c", 7.0), ("maple_old", 2.0)], "maple_c", 7.0), Stand::Green => (&[("maple_a", 1.0)], "maple_a", 7.0),
        Stand::Birch => (&[("birch_a", 3.5), ("birch_b", 3.5), ("birch_old", 1.0)], "birch_young", 5.0), Stand::Poplar => (&[("poplar_a", 6.0), ("poplar_old", 2.0)], "poplar_young", 4.6), Stand::Spire => (&[("pine_a", 5.0), ("pine_old", 1.6)], "pine_young", 5.0), Stand::Fir => (&[("pine_b", 6.0), ("pine_old", 1.0)], "pine_young", 5.0),
        Stand::Upland => (&[("pine_c", 5.0), ("pine_c_old", 1.6)], "pine_c_young", 6.0), Stand::Snow => (&[("pine_snow_a", 4.0), ("pine_snow_b", 3.0)], "pine_snow_young", 5.0), Stand::Palm => (&[("palm_a", 4.0), ("palm_b", 3.0)], "palm_young", 5.0), Stand::Bog => (&[("dead_tree", 3.0), ("dead_tree_b", 2.0)], "birch_young", 6.0) } } }

// ---------------------------------------------------------------- ground knowledge

/// Forest density and biome at 4 m, distances (metres) at 2 m.
#[derive(Clone, Copy, Default)]
struct Cell { b: Biome, /// 0 open .. 1 forest core
    f: f32 }
struct Fields { cell: Vec<Cell>, road: Vec<f32>, solid: Vec<f32>, yard: Vec<f32>, water: Vec<f32>, steep: Vec<f32> }
const FN: usize = 512;
const DN: usize = 1024;
fn di(p: Vec2) -> usize { let q = ((p + WORLD_HALF) / 2.0).clamp(Vec2::ZERO, Vec2::splat(DN as f32 - 1.0)); q.y as usize * DN + q.x as usize }
fn fi(p: Vec2) -> usize { let q = ((p + WORLD_HALF) / 4.0).clamp(Vec2::ZERO, Vec2::splat(FN as f32 - 1.0)); q.y as usize * FN + q.x as usize }

/// Two-pass chamfer distance (metres) to the marked cells of a DN x DN raster.
fn distance(mark: impl Fn(usize, usize) -> bool + Sync) -> Vec<f32> {
    let mut d: Vec<f32> = (0..DN * DN).into_par_iter().map(|k| if mark(k % DN, k / DN) { 0.0 } else { 1e4 }).collect(); const A: f32 = 2.0; const B: f32 = 2.83;
    for j in 1..DN { for i in 1..DN - 1 { let k = j * DN + i; d[k] = d[k].min(d[k - 1] + A).min(d[k - DN] + A).min(d[k - DN - 1] + B).min(d[k - DN + 1] + B) } }
    for j in (0..DN - 1).rev() { for i in (1..DN - 1).rev() { let k = j * DN + i; d[k] = d[k].min(d[k + 1] + A).min(d[k + DN] + A).min(d[k + DN + 1] + B).min(d[k + DN - 1] + B) } }
    d
}
/// Uphill gradient (rise per metre) over a 6 m baseline: ignores small bumps.
fn grad(g: &Ground, p: Vec2) -> Vec2 { let e = 3.0; vec2(g.h(p + vec2(e, 0.)) - g.h(p - vec2(e, 0.)), g.h(p + vec2(0., e)) - g.h(p - vec2(0., e))) / (2.0 * e) }
/// tan of the slope above which rock faces take over.
const STEEP: f32 = 1.11;

impl Fields {
    fn new(sd: u32, g: &Ground, occ: &Occ, lines: &[Snowline]) -> Self {
        let at = |i: usize, j: usize| vec2(i as f32 * 2.0 + 1.0 - WORLD_HALF, j as f32 * 2.0 + 1.0 - WORLD_HALF);
        let any = |i: usize, j: usize, f: u8| { let k = j * 2 * 2048 + i * 2; (occ.m[k] | occ.m[k + 1] | occ.m[k + 2048] | occ.m[k + 2049]) & f != 0 };
        let ((road, solid), ((water, steep), yard)) = rayon::join(|| rayon::join(|| distance(|i, j| any(i, j, ROAD)), || distance(|i, j| any(i, j, SOLID))),
            || rayon::join(|| rayon::join(|| distance(|i, j| g.water_at(at(i, j)).is_some()), || distance(|i, j| { let p = at(i, j); g.h(p) > -2.0 && grad(g, p).length() > STEEP })), || distance(|i, j| any(i, j, YARD))));
        let cell = (0..FN * FN).into_par_iter().map(|k| { let p = vec2((k % FN) as f32 * 4.0 + 2.0 - WORLD_HALF, (k / FN) as f32 * 4.0 + 2.0 - WORLD_HALF); let h = g.h(p); if h < -1.0 { return Cell::default() } let mut b = biome_with(lines, p, h); let d = di(p); b.palm *= 1.0 - smoothstep(45.0, 80.0, g.coast[Ground::idx(p)]);
            Cell { b, f: forest(sd, p, h, &b) * smoothstep(3.0, 9.0, road[d]) * smoothstep(4.0, 14.0, yard[d]) * smoothstep(1.0, 6.0, water[d]) } }).collect();
        Fields { cell, road, solid, yard, water, steep }
    }
}
/// Forest density from biome weights and layered noise: groves, clearings, lanes, plus small copses in open country.
fn forest(sd: u32, p: Vec2, h: f32, b: &Biome) -> f32 {
    let grove = fbm2(p / 92.0, 3, sd + 201) + 0.35 * fbm2(p / 27.0, 2, sd + 202);
    let bias = (b.pine * 0.47).max(b.broad * 0.48).max(b.autumn * 0.70);
    let wood = smoothstep(0.44, 0.60, bias + grove * 0.95) * (1.0 - 0.85 * b.palm);
    let copse = smoothstep(0.40, 0.54, fbm2(p / 58.0, 2, sd + 203)) * 0.8 * (1.0 - b.wet * 0.6) * (1.0 - b.farm * 0.5) * smoothstep(3.5, 6.0, h) * (1.0 - b.snow);
    let lane = smoothstep(0.035, 0.10, noise2(p / 74.0, sd + 204).abs());
    let timberline = 1.0 - 0.8 * smoothstep(0.75, 1.0, b.snow);
    wood.max(copse) * lane * timberline * smoothstep(1.8, 4.0, h)
}

// ---------------------------------------------------------------- candidates

#[derive(Clone, Copy, Debug)]
struct Dim { lo: Vec3, hi: Vec3 }
impl Dim {
    fn hx(&self) -> f32 { (self.hi.x - self.lo.x) * 0.5 }
    fn hz(&self) -> f32 { (self.hi.z - self.lo.z) * 0.5 }
    fn r(&self) -> f32 { (self.hx() + self.hz()) * 0.5 }
}
/// How the object meets the ground.
#[derive(Clone, Copy, Debug)]
enum Seat { Trunk, /// lies on the ground: `up` follows the normal by this much, then sinks until no sampled edge shows, plus a share of its height
    Lie(f32, f32), /// height already decided
    At(f32) }
#[derive(Clone, Copy, Debug)]
struct Cand { layer: u8, key: u32, name: &'static str, class: Class, p: Vec2, /// solid radius: trunk, rock body
    r: f32, /// least distance to others of its class; for cliffs the share of the two half-widths that must stay apart
    sep: f32, scale: f32, rot: Quat, tint: [u8; 3], seat: Seat, /// may be dropped to stay inside the budget
    thin: bool }

const L_CLIFF: u8 = 0; const L_SEA: u8 = 1; const L_LANDMARK: u8 = 2; const L_LINE: u8 = 3; const L_SCREE: u8 = 4; const L_OPEN: u8 = 5; const L_SHORE: u8 = 6; const L_WOOD: u8 = 7; const L_EDGE: u8 = 8; const L_LOG: u8 = 9; const L_BUSH: u8 = 10; const L_PLANT: u8 = 11;

fn hash(seed: u64, layer: u32, i: i32, j: i32) -> u64 { let mut h = seed ^ (layer as u64) << 56; for v in [i as u32 as u64, j as u32 as u64] { h = (h ^ v).wrapping_mul(0x9FB21C651E98DF25); h ^= h >> 29 } h }
/// Runs `f` once per `size`-metre cell with a private RNG and a jittered point; output order is row-major whatever the thread count.
fn cells(seed: u64, salt: u32, size: f32, f: impl Fn(&mut Rng, Vec2, &mut Vec<Cand>) + Sync) -> Vec<Cand> {
    let n = (2.0 * (WORLD_HALF - 12.0) / size) as i32;
    (0..n).into_par_iter().map(|j| { let mut v = vec![]; for i in 0..n { let mut r = Rng::new(hash(seed, salt, i, j)); let p = vec2(i as f32 + r.range(0.06, 0.94), j as f32 + r.range(0.06, 0.94)) * size - WORLD_HALF + 12.0; f(&mut r, p, &mut v) } v }).collect::<Vec<_>>().concat()
}
fn polar(a: f32, d: f32) -> Vec2 { vec2(a.cos(), a.sin()) * d }

struct Cx<'a> { seed: u64, sd: u32, g: &'a Ground, plan: &'a Plan, occ: &'a Occ, f: Fields, dims: HashMap<&'static str, Dim>, /// cliffs as bands, see [`CLIFFS_ON`]
    bands: bool, /// in front of building doors: keep view and path free
    doors: Vec<(Vec2, Vec2)> }
const ALL: &[&str] = &["oak_a", "oak_b", "oak_c", "maple_a", "maple_b", "birch_a", "birch_b", "pine_a", "pine_b", "pine_c", "pine_snow_a", "pine_snow_b", "oak_snow_a", "palm_a", "palm_b", "dead_tree", "oak_young", "oak_old", "maple_c", "maple_young", "maple_old", "birch_young", "birch_old", "poplar_a", "poplar_young", "poplar_old", "pine_young", "pine_old", "pine_c_young", "pine_c_old", "pine_snow_young", "palm_young", "dead_tree_b", "bush_a", "bush_b", "bush_c", "bush_snow", "fern_a", "flowers_a", "flowers_b", "reeds_a", "grass_tuft_a", "mushroom_a",
    "rock_s_a", "rock_s_b", "rock_m_a", "rock_m_b", "rock_l_a", "rock_l_b", "rock_snow_a", "rock_l_a_bare", "rock_l_b_bare", "rock_m_a_bare", "cliff_a", "cliff_b", "cliff_c", "arch_a", "sea_stack_a", "log_a", "stump_a"];
const PETALS: [[u8; 3]; 5] = [[244, 116, 92], [250, 246, 236], [168, 132, 226], [252, 212, 84], [246, 156, 176]];

impl Cx<'_> {
    fn dim(&self, n: &str) -> Dim { self.dims.get(n).copied().unwrap_or(Dim { lo: vec3(-1., 0., -1.), hi: vec3(1., 2., 1.) }) }
    fn cell(&self, p: Vec2) -> &Cell { &self.f.cell[fi(p)] }
    fn slope(&self, p: Vec2) -> f32 { grad(self.g, p).length() }
    /// Leaf tint: slow drift between sun-warmed and cool green, plus a little per plant.
    fn leaf(&self, r: &mut Rng, p: Vec2) -> [u8; 3] { let b = self.cell(p).b; let w = (fbm2(p / 150.0, 2, self.sd + 301) * 1.5 + 0.35 * b.meadow + 0.25 * b.farm - 0.45 * b.pine + r.range(-0.35, 0.35)).clamp(-1.0, 1.0); let v = r.range(0.93, 1.0);
        let c = if w > 0.0 { vec3(255., 253. - 8. * w, 246. - 44. * w) } else { vec3(255. + 24. * w, 252. + 10. * w, 246.) }; tint(c * v) }
    fn autumn(&self, r: &mut Rng, p: Vec2) -> [u8; 3] { let k = fbm2(p / 34.0, 2, self.sd + 302) * 1.6 + r.range(-0.5, 0.5); tint(if k > 0.28 { vec3(255., 255., 206.) } else if k > -0.25 { vec3(255., 228., 212.) } else { vec3(240., 203., 206.) } * r.range(0.94, 1.0)) }
    fn stone(&self, r: &mut Rng, p: Vec2) -> [u8; 3] { let b = self.cell(p).b; let m = fbm2(p / 90.0, 2, self.sd + 303); let c = vec3(247., 249., 226.) /* the stone is a cool grey by itself, and the sky makes its shaded side violet */ + vec3(8., -4., -10.) * (b.palm + 0.5 * b.farm).min(1.0) + vec3(-14., -13., 0.) * b.pine /* darker, never bluer: the sky already colours the shaded side */ + m * 14.0; tint(c * r.range(0.93, 1.0)) }
    fn no_water(&self, p: Vec2, r: f32) -> bool { self.g.water_at(p).is_none() && (0..6).all(|i| self.g.water_at(p + polar(i as f32 * TAU / 6.0, r)).is_none()) }
    fn at_door(&self, p: Vec2) -> bool { self.doors.iter().any(|d| p.cmpge(d.0).all() && p.cmple(d.1).all()) }

    /// The models are combed by the west wind (they lean to +X), so yaw stays within a fan around zero; a third of the palms go their own way.
    fn comb(&self, r: &mut Rng, palm: bool) -> f32 { if palm && r.chance(0.35) { r.range(0., TAU) } else { r.range(-0.9, 0.9) } }
    /// Tree if the spot allows one. Leans up to 4 degrees, mostly downwind (+X).
    fn tree(&self, r: &mut Rng, layer: u8, name: &'static str, p: Vec2, scale: (f32, f32), sep: f32) -> Option<Cand> {
        let scale = r.range(scale.0, scale.1); let d = self.dim(name); let crown = d.r() * scale; let h = self.g.h(p); let palm = name.starts_with("palm"); let pine = name.starts_with("pine");
        if h < if palm { 1.0 } else { 0.7 } || !self.no_water(p, 1.0) || self.slope(p) > if pine { 1.0 } else { 0.8 } || self.g.n(p).y < 0.68 { return None }
        if self.occ.disc(p, 1.8) & ROAD != 0 || self.occ.disc(p, (crown * 0.75).max(2.2)) & SOLID != 0 || self.plan.clear.iter().any(|c| c.0.distance(p) < c.1 + crown * 0.5) { return None }
        let lean = vec2(r.range(-0.6, 1.4), r.range(-0.8, 0.8)) * 0.045; let rot = Quat::from_rotation_z(-lean.x) * Quat::from_rotation_x(lean.y) * Quat::from_rotation_y(self.comb(r, palm));
        let tint = if name == "maple_b" || name == "maple_young" { self.autumn(r, p) } else if name.contains("snow") || name.starts_with("dead_tree") || name == "maple_c" || name == "maple_old" { let v = r.range(228., 255.); tint(vec3(v, v, 250.)) } else { self.leaf(r, p) };
        Some(Cand { layer, key: r.u32(), name, class: Class::Tree, p, r: if name.ends_with("_old") { 0.8 } else { 0.45 } * scale, sep: sep.max(2.2), scale, rot, tint, seat: Seat::Trunk, thin: false })
    }
    fn rock(&self, r: &mut Rng, layer: u8, name: &'static str, p: Vec2, scale: f32) -> Option<Cand> {
        // on a hillside a boulder lies square to the ground and deep in it, or it looks stuck on
        let steep = smoothstep(0.45, 0.85, self.slope(p));
        let d = self.dim(name); let rad = d.r() * scale; let h = self.g.h(p); if let Some(w) = self.g.water_at(p) { let dep = w - h; if dep > 1.8 || h + d.hi.y * scale * 0.8 < w + 0.3 { return None } }
        let o = self.occ.disc(p, rad + 0.6); if o & ROAD != 0 || self.occ.disc(p, rad + 1.6) & SOLID != 0 || self.slope(p) > if self.bands { LIES } else { 1.0 } || self.at_door(p) { return None }
        Some(Cand { layer, key: r.u32(), name, class: Class::Rock, p, r: rad * 0.86, sep: 0.0, scale, rot: Quat::from_rotation_y(r.range(0., TAU)), tint: if name == "rock_snow_a" { [250, 252, 255] } else { self.stone(r, p) }, seat: Seat::Lie(lerp(0.75, 1.0, steep), lerp(0.18, 0.48, steep)), thin: layer != L_OPEN && scale * d.r() < 1.6 })
    }
    fn bush(&self, r: &mut Rng, layer: u8, name: &'static str, p: Vec2, scale: f32) -> Option<Cand> {
        let rad = self.dim(name).r() * scale; if self.g.h(p) < 1.6 || !self.no_water(p, 0.8) || self.slope(p) > 0.95 || self.occ.disc(p, rad * 0.8 + 0.4) & ROAD != 0 || self.occ.disc(p, rad * 0.8 + 1.5) & SOLID != 0 || self.at_door(p) { return None }
        Some(Cand { layer, key: r.u32(), name, class: Class::Bush, p, r: rad * 0.55, sep: rad * 1.15, scale, rot: Quat::from_rotation_y(self.comb(r, false) * 1.4), tint: if name == "bush_snow" { [255; 3] } else { self.leaf(r, p) }, seat: Seat::Lie(0.6, 0.05), thin: true })
    }
    fn plant(&self, r: &mut Rng, name: &'static str, p: Vec2, scale: (f32, f32), tint_: Option<[u8; 3]>) -> Option<Cand> {
        let scale = r.range(scale.0, scale.1);
        let h = self.g.h(p); let reed = name == "reeds_a"; let k = Ground::idx(p); if (name.starts_with("fern") || name.starts_with("flower")) && self.cell(p).b.snow > 0.10 { return None }
        if reed { if self.g.water_at(p).is_some_and(|w| w - h > 0.38) || h < -0.38 { return None } } else if h < 1.4 || !self.no_water(p, 0.4) { return None }
        // lawns count as paved in the raster; soft plants may stand on them, never on a driving surface or crop
        if self.g.road[k] > 12 && { let (a, b) = (self.g.t.splat_a[k], self.g.t.splat_b[k]); (a[0] as u32 + a[1] as u32) < 190 || b[2] > 10 || b[3] > 10 } { return None }
        if self.occ.disc(p, 0.7) & SOLID != 0 || self.slope(p) > 0.95 || self.at_door(p) { return None }
        let tint = tint_.unwrap_or_else(|| self.leaf(r, p));
        Some(Cand { layer: L_PLANT, key: r.u32(), name, class: Class::Plant, p, r: 0.1, sep: self.dim(name).r() * scale * if name == "flowers_b" { 0.72 } else { 0.95 }, scale, rot: Quat::from_rotation_y(r.range(0., TAU)), tint, seat: Seat::Lie(0.8, 0.02), thin: name != "reeds_a" })
    }

    // ---- species choice
    /// The grove a point belongs to: ragged patches about 30 m across, one kind each, chosen by the biome.
    fn stand(&self, p: Vec2) -> Stand { let b = self.cell(p).b; let q = p + vec2(noise2(p / 19.0, self.sd + 411), noise2(p / 19.0, self.sd + 412)) * 7.0; let id = worley2(q / 30.0, self.sd + 413).2; let mut r = Rng::new(hash(self.seed, 31, (id * 1e6) as i32, 0));
        let (cold, bog) = (r.range(0.3, 0.62), r.range(0.35, 0.7)); if b.snow > cold { return Stand::Snow } if b.wet > bog { return if r.chance(0.5) { Stand::Bog } else { Stand::Birch } }
        let w = [b.pine.powi(2) + 0.0015, b.broad.powi(2) + 0.06, b.autumn.powi(2) * 2.0]; let k = r.f(); match r.weighted(&w) {
            0 => if k < 0.42 { Stand::Spire } else if k < 0.76 { Stand::Fir } else { Stand::Upland },
            1 => if k < 0.56 { Stand::Oak } else if k < 0.82 { Stand::Birch } else if k < 0.96 { Stand::Green } else { Stand::Gold },
            _ => if k < 0.42 { Stand::Gold } else if k < 0.78 { Stand::Crimson } else if k < 0.90 { Stand::Birch } else { Stand::Oak } } }
    /// A tree of a grove. `young`: chance of a sapling. Names a registry does not have fall back to the grove's main tree.
    fn of(&self, r: &mut Rng, s: Stand, young: f32) -> (&'static str, bool) { let (grown, sapling, _) = s.trees(); if r.chance(young) && self.dims.contains_key(sapling) { return (sapling, true) } let w: Vec<f32> = grown.iter().map(|g| if self.dims.contains_key(g.0) { g.1 } else { 0.0 }).collect(); (grown[if w.iter().sum::<f32>() > 0.0 { r.weighted(&w) } else { 0 }].0, false) }
    /// A tree standing alone or in twos and threes. Crimson belongs to whole groves only.
    fn open_tree(&self, r: &mut Rng, p: Vec2) -> &'static str { let b = self.cell(p).b; let s = if b.palm > 0.45 { Stand::Palm } else { match self.stand(p) { Stand::Crimson => Stand::Gold, s => s } }; self.of(r, s, 0.12).0 }
    fn bush_name(&self, r: &mut Rng, p: Vec2) -> &'static str { let b = self.cell(p).b; if b.snow > r.range(0.06, 0.16) { "bush_snow" } else if b.pine > 0.5 || b.wet > 0.5 { *r.pick(&["bush_c", "bush_b", "bush_c"]) } else { *r.pick(&["bush_a", "bush_b", "bush_a", "bush_c"]) } }
    /// One colour per ~40 m patch, so meadows show drifts rather than confetti.
    fn petal(&self, p: Vec2) -> [u8; 3] { let q = p + vec2(noise2(p / 17.0, self.sd + 501), noise2(p / 17.0, self.sd + 502)) * 9.0; let id = worley2(q / 44.0, self.sd + 503).2; PETALS[((id * 5.0) as usize).min(4)] }

    // ---- composed groups
    fn rocks(&self, r: &mut Rng, layer: u8, p: Vec2, size: u8, v: &mut Vec<Cand>) {
        let snow = self.cell(p).b.snow > 0.55; let key = r.u32(); let mut push = |c: Option<Cand>| if let Some(mut c) = c { c.key = key; v.push(c); true } else { false };
        let main = if snow { "rock_snow_a" } else { match size { 2 => *r.pick(&["rock_l_a", "rock_l_b"]), 1 => *r.pick(&["rock_m_a", "rock_m_b"]), _ => *r.pick(&["rock_s_a", "rock_s_b"]) } };
        let s0 = r.range(0.85, 1.25); let r0 = self.dim(main).r() * s0; let c = self.rock(r, layer, main, p, s0); if !push(c) { return } let a0 = r.range(0., TAU);
        if size > 0 { for i in 0..1 + r.below(size as usize) { let n = if snow && r.chance(0.6) { "rock_snow_a" } else { *r.pick(if size == 2 { &["rock_m_a", "rock_m_b"] } else { &["rock_s_a", "rock_s_b"] }) }; let s = r.range(0.7, 1.05) * if n == "rock_snow_a" { 0.6 } else { 1.0 }; let q = p + polar(a0 + i as f32 * r.range(0.9, 1.7), (r0 + self.dim(n).r() * s) * r.range(0.92, 1.12)); let c = self.rock(r, layer, n, q, s); push(c); }
            for _ in 0..r.below(2 + size as usize) { let n = *r.pick(&["rock_s_a", "rock_s_b"]); let s = r.range(0.6, 1.1); let q = p + polar(a0 + r.range(-1.2, 2.6), r0 * r.range(1.35, 2.1) + 0.5); let c = self.rock(r, layer, n, q, s); push(c); } }
    }
    fn bushes(&self, r: &mut Rng, layer: u8, p: Vec2, n: usize, v: &mut Vec<Cand>) { let name = self.bush_name(r, p); let key = r.u32(); let a0 = r.range(0., TAU);
        for i in 0..n { let nm = if r.chance(0.7) { name } else { self.bush_name(r, p) }; let q = if i == 0 { p } else { p + polar(a0 + i as f32 * 2.1 + r.range(-0.5, 0.5), r.range(1.2, 1.7) + 0.35 * i as f32) }; let k = r.range(0.8, 1.3) * if i == 0 { 1.1 } else { 0.92 }; if let Some(mut c) = self.bush(r, layer, nm, q, k) { c.key = key; v.push(c) } } }
    /// Patch of small plants with a dense heart.
    fn patch(&self, r: &mut Rng, name: &'static str, p: Vec2, n: usize, rad: f32, v: &mut Vec<Cand>) { let key = r.u32(); for _ in 0..n { let q = p + polar(r.range(0., TAU), rad * r.f().powf(0.75)); let t = match name { "flowers_b" => Some(self.petal(p)), "flowers_a" | "mushroom_a" => Some([255; 3]), _ => None }; if let Some(mut c) = self.plant(r, name, q, (0.8, 1.3), t) { c.key = key; v.push(c) } } }

    // ---------------------------------------------------------------- layers

    /// Rock walls dressed onto genuinely steep ground, facing downhill.
    /// Lowers a wall until its skirt is under the ground at the middle and towards all four sides, however it is turned and leaned.
    fn buried(&self, name: &str, rot: Quat, s: f32, c: Vec2, y: f32) -> f32 { let m = self.dim(name); let mid = (m.lo + m.hi) * 0.5; let gap = [(0.0f32, 0.0f32), (0.75, 0.0), (-0.75, 0.0), (0.0, 0.75), (0.0, -0.75)].iter().map(|(a, b)| { let e = rot * (vec3(mid.x + (m.hi.x - mid.x) * a, m.lo.y * 0.75, mid.z + (m.hi.z - mid.z) * b) * s); y + e.y - self.g.h(c + vec2(e.x, e.z)) }).fold(0.0f32, f32::max); y - gap }
    fn cliffs(&self) -> Vec<Cand> {
        cells(self.seed, 1, 2.5, |r, p, v| { if self.f.steep[di(p)] > 2.0 || self.g.h(p) < -1.0 { return } let gr = grad(self.g, p); let sl = gr.length(); if sl < STEEP { return } let d = -gr / sl;
            // extent of the face up and down the fall line, tolerating narrow ledges
            let run = |s: f32| { let mut k = 0.0; while k < 30.0 { let q = p + d * s * k; if (self.g.h(q) - self.g.h(q + d * s * 3.0)) * s < 1.6 { break } k += 1.0 } k }; let (up, down) = (run(-1.0), run(1.0)); let (crest, foot) = (p - d * up, p + d * down); let drop = self.g.h(crest) - self.g.h(foot); if drop < 2.6 { return }
            let quarry = self.plan.quarry.is_some_and(|q| q.c.distance(p) < q.floor_r + (q.steps as f32 + 1.0) * (q.bench + 2.0)); let sea = self.g.h(foot) < 3.0;
            if !quarry && !sea && fbm2(p / 36.0, 2, self.sd + 601) < 0.02 { return }
            if self.cell(p).b.snow > 0.62 { let s = r.range(1.3, 2.1); let c = p + d * 0.4; if self.occ.disc(c, 2.7 * s) & (ROAD | SOLID) == 0 && r.chance(0.6) { v.push(Cand { layer: L_CLIFF, key: r.u32(), name: "rock_snow_a", class: Class::Rock, p: c, r: 1.7 * s, sep: 0.0, scale: s, rot: Quat::from_rotation_y((-d.x).atan2(-d.y) + r.range(-0.7, 0.7)), tint: [248, 250, 255], seat: Seat::Lie(0.35, 0.10), thin: false }) } return }
            let name = *r.pick(if self.bands { band(drop) } else if drop < 8.0 { &["cliff_b", "cliff_a", "cliff_b"] } else { &["cliff_a", "cliff_b", "cliff_c"] }); let m = self.dim(name); let tall = m.hi.y * 0.9;
            // one wall covers a low face from its foot; high faces are tiled in tiers wherever the dart fell
            let single = drop < tall * 1.3; let s = if single { ((drop + 1.0) / tall).clamp(0.62, 1.34) } else { r.range(0.95, 1.3) }; let at = if single { foot - d * ((up + down) * 0.3).min(2.2) } else { p };
            // an upright wall in the middle of a slope that is no cliff pokes out like a shelf: there only bedrock shows, half sunk and in groups, not sprinkled evenly; walls stand at the crest and the foot
            let steepness = sl.atan().to_degrees(); if !single && !quarry && steepness < 60.0 && up > 6.0 && down > 6.0 { if self.bands { return } if fbm2(p / 13.0, 2, self.sd + 611) > 0.10 && r.chance(0.85) { let (s, name) = (r.range(1.0, 2.3), *r.pick(&[("rock_l_a", "rock_l_a_bare"), ("rock_l_b", "rock_l_b_bare"), ("rock_m_a", "rock_m_a_bare")])); let name = if self.dims.contains_key(name.1) { name.1 } else { name.0 }; if self.occ.disc(p, 2.7 * s) & (ROAD | SOLID) == 0 { v.push(Cand { layer: L_CLIFF, key: r.u32(), name, class: Class::Rock, p, r: 1.6 * s, sep: 0.0, scale: s, rot: Quat::from_rotation_y((-d.x).atan2(-d.y) + r.range(-0.5, 0.5)), tint: self.stone(r, p), /* square to the slope and more than half in it: a low hump, no overhang to wedge under */ seat: Seat::Lie(1.0, 0.54), thin: false }) } } return }
            // and the wall leans back into the slope, by no more than 25 degrees
            let lean = if single || quarry { 0.0 } else { ((84.0 - steepness) * 0.8).clamp(0.0, 25.0).to_radians() };
            // the model's tall columns stand at about z = -1.3, its low steps in front of them
            let (w, body, front, back) = (m.hx() * s, 1.3 * s, -m.lo.z * s, m.hi.z * s); let c = at + d * (if quarry { 0.1 } else { 0.5 } - body); let side = d.perp();
            let rot = Quat::from_rotation_y((-d.x).atan2(-d.y) + r.range(-0.1, 0.1)) * Quat::from_rotation_z(r.range(-0.04, 0.04)) * Quat::from_rotation_x(lean + r.range(0.0, 0.05));
            let flat_proud = r.range(-0.1, 0.8); let slope_proud = r.range(0.6, 2.4); let (sl_, cl) = (lean.sin(), lean.cos());
            let seat = |c: Vec2| -> Option<f32> {
                // keep the whole footprint (and a margin in front) off roads and solids
                let mut a = -w; while a <= w { for q in [c + d * (front + 1.0), c, c - d * back] { let q = q + side * a; if self.occ.disc(q, 1.0) & (ROAD | SOLID) != 0 { return None } } a += 2.0 }
                let edge = |f: f32| [-0.9, -0.45, 0.0, 0.45, 0.9].map(|k| self.g.h(c + d * f + side * w * k)).iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h))); let (mid, toe) = (edge(body), edge(front * 0.92)); if mid.1 - mid.0 > 0.6 * m.hi.y * s { return None }
                let bq = c - d * back * 0.8; let hb = self.g.h(bq); let flat = grad(self.g, bq).length() < 0.6; let proud = if quarry { -0.3 } else if flat { flat_proud } else { slope_proud * cl };
                // leaning back lifts the front edge of the base
                Some((mid.0 - 0.3 - body * sl_).min(toe.0 - m.lo.y * s * 0.7 - front * sl_).min(hb + proud - m.hi.y * s * cl)) };
            // a face that is steeper than the wall swallows it and only the overhanging cap would come out: at least six of nine points on its front stand in the open
            let open = |c: Vec2, y: f32| (0..9).filter(|i| { let (a, h) = ((i % 3) as f32 * 0.6 - 0.6, (i / 3 + 1) as f32 * 0.25 * m.hi.y * s); self.g.h(c + side * w * a + d * (body * cl - h * sl_)) < y + body * sl_ + h * cl }).count() >= 6;
            let Some(y) = seat(c) else { return }; let y = { let b = self.buried(name, rot, s, c, y); if !single && !quarry && y - b > 1.0 { return } b }; if !open(c, y) { return } let (key, tint, sep) = (r.u32(), self.stone(r, p), if single { r.range(0.58, 0.70) } else { r.range(0.60, 0.78) });
            v.push(Cand { layer: L_CLIFF, key, name, class: Class::Cliff, p: c, r: w, sep, scale: s, rot, tint, seat: Seat::At(y), thin: false });
            // on a high face the same layer of rock goes on beside it: a band, not a single shelf
            if !single && !quarry { let more = 1 + r.below(2) as i32; let first = if r.chance(0.5) { 1.0f32 } else { -1.0 }; for k in 0..more { let q = c + side * (first * if k == 0 { 1.55 } else { -1.55 } * w); let gq = grad(self.g, q + d * body); if gq.length() < STEEP || (-gq.normalize()).dot(d) < 0.8 { continue } let Some(yq) = seat(q) else { continue }; if (yq - y).abs() > 1.6 { continue }
                let list: &[&'static str] = if self.bands { band(drop) } else { &["cliff_a", "cliff_b", "cliff_c"] }; let first = name; let name = *r.pick(list); let name = if self.bands { *list.iter().find(|n| **n != first).unwrap_or(&name) } else { name }; let k = self.dim(name); if (k.hi.y / m.hi.y - 1.0).abs() > 0.35 { continue } let (rot, s) = (rot * Quat::from_rotation_y(r.range(-0.08, 0.08)), s * m.hi.y / k.hi.y); let yb = self.buried(name, rot, s, q, yq); if yq - yb > 2.0 || !open(q, yb) { continue } v.push(Cand { layer: L_CLIFF, key: key.wrapping_add(1), name, class: Class::Cliff, p: q, r: k.hx() * s, sep: 0.6, scale: s, rot, tint, seat: Seat::At(yb), thin: false }) } } })
    }
    /// Finishes the bands of cliff: a wall with nobody beside it runs out low, two equal walls never stand side by side, fallen blocks lie
    /// along the foot and turf hangs over the crest where grass runs up to it.
    fn dress_cliffs(&self, keep: &mut Vec<Cand>) {
        let walls: Vec<usize> = (0..keep.len()).filter(|i| keep[*i].layer == L_CLIFF && keep[*i].class == Class::Cliff).collect(); let mut more: Vec<Cand> = vec![];
        let flat = |v: Vec3| vec2(v.x, v.z).normalize_or(Vec2::X); let half = |c: &Cand| self.dim(c.name).hx() * c.scale;
        for &i in &walls { let c = keep[i]; let (ax, front) = (flat(c.rot * Vec3::X), flat(c.rot * Vec3::NEG_Z)); let w = half(&c); let mut r = Rng::new(c.key as u64 ^ 0xC11F); let m = self.dim(c.name); let (toe, back) = (-m.lo.z * c.scale, m.hi.z * c.scale); let quarry = self.plan.quarry.is_some_and(|q| q.c.distance(c.p) < q.floor_r + (q.steps as f32 + 1.0) * (q.bench + 2.0));
            let beside = |s: f32| walls.iter().filter(|j| **j != i).map(|j| keep[*j]).find(|o| { let d = o.p - c.p; let a = d.dot(ax) * s; a > 0.0 && a < (w + half(o)) * 1.15 && d.dot(front).abs() < 7.0 }); let (left, right) = (beside(-1.0), beside(1.0));
            if matches!(c.name, "cliff_wall_a" | "cliff_wall_b") {
                if left.is_none() || right.is_none() { keep[i].name = "cliff_end_a"; if right.is_some() { keep[i].rot = c.rot * Quat::from_rotation_y(PI) }
                    // a wall standing alone becomes two ends back to back
                    if left.is_none() && right.is_none() { let rot = c.rot * Quat::from_rotation_y(PI); let q = c.p - ax * 7.4 * c.scale; if let Seat::At(y) = c.seat { let b = self.buried("cliff_end_a", rot, c.scale, q, y); if y - b < 2.2 && self.occ.disc(q, w) & (ROAD | SOLID) == 0 && !self.at_door(q) { more.push(Cand { name: "cliff_end_a", p: q, rot, seat: Seat::At(b), ..c }) } } } }
                else if left.is_some_and(|o| o.name == c.name) { keep[i].name = if c.name == "cliff_wall_a" { "cliff_wall_b" } else { "cliff_wall_a" } } }
            let yaw = Quat::from_rotation_y((-front.x).atan2(-front.y)); let clear = |q: Vec2, k: f32| self.g.h(q) > 0.2 && self.no_water(q, k) && self.occ.disc(q, k) & (ROAD | SOLID) == 0 && !self.at_door(q) && !self.plan.tame(q);
            let mut fallen = |r: &mut Rng, name: &'static str, q: Vec2, k: f32| if clear(q, k) && self.slope(q) < 0.9 { more.push(Cand { layer: L_CLIFF, key: r.u32(), name, class: Class::Rock, p: q, r: 1.4, sep: 0.0, scale: r.range(0.85, 1.1), rot: yaw * Quat::from_rotation_y(r.range(-0.15, 0.15)), tint: c.tint, seat: Seat::Lie(0.9, 0.28) /* low enough to step over, or people wedge between the blocks */, thin: false }) };
            let n = (w / 4.2).round().max(1.0) as i32; for k in 0..n { if r.chance(0.6) { let a = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0) * w * 0.8; let name = if r.chance(0.5) { "rubble_a" } else { "rubble_b" }; fallen(&mut r, name, c.p + ax * a + front * (toe + 0.7), 2.4) } }
            for (s, free) in [(-1.0f32, left.is_none()), (1.0, right.is_none())] { if free && r.chance(0.7) { fallen(&mut r, "rubble_c", c.p + ax * s * (w + 0.8) + front * 1.2, 2.0) } }
            if quarry || self.cell(c.p).b.snow > 0.3 { continue } let mut a = -w * 0.85; while a < w * 0.85 { let long = r.chance(0.6); let q = c.p + ax * a - front * (back + 0.2); if self.slope(q) < 0.55 && self.g.h(q) > 3.2 && clear(q, 1.2) { more.push(Cand { layer: L_CLIFF, key: r.u32(), name: if long { "grass_lip_a" } else { "grass_lip_b" }, class: Class::Plant, p: q, r: 0.3, sep: 0.0, scale: 1.0, rot: yaw * Quat::from_rotation_y(r.range(-0.14, 0.14)), tint: [255; 3], seat: Seat::Lie(1.0, -0.04), thin: false }) } a += if long { 3.4 } else { 2.1 } } }
        keep.append(&mut more)
    }
    /// Stacks and arches standing off the boldest stretches of coast.
    fn sea(&self) -> Vec<Cand> {
        let mut spots: Vec<(f32, Vec2, f32, u32)> = (0..90i32 * 90).into_par_iter().filter_map(|k| { let mut r = Rng::new(hash(self.seed, 2, k % 90, k / 90)); let p = vec2((k % 90) as f32 + r.f(), (k / 90) as f32 + r.f()) * 22.0 - 990.0; let h = self.g.h(p); if !(-8.0..-1.6).contains(&h) || self.occ.disc(p, 16.0) != 0 || self.plan.river.windows(2).any(|w| seg_dist(p, w[0].0, w[1].0).0 < w[0].1 + 40.0) { return None }
            let (mut best, mut dir) = (0.0f32, 0.0); for i in 0..16 { let a = i as f32 * TAU / 16.0; for d in [22.0f32, 34.0, 48.0] { let q = p + polar(a, d); let s = self.g.h(q).min(20.0) / d + if self.f.steep[di(q)] < 4.0 { 0.35 } else { 0.0 }; if s > best { best = s; dir = a } } } (best > 0.2).then(|| (best, p, dir, r.u32())) }).collect();
        spots.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.3.cmp(&b.3))); let mut kept: Vec<Vec2> = vec![]; let mut arches: Vec<Vec2> = vec![]; let mut v = vec![];
        for (_, p, dir, key) in spots { if kept.len() >= 13 { break } if kept.iter().any(|q| q.distance(p) < 75.0) { continue } kept.push(p); let mut r = Rng::new(key as u64); let arch = arches.len() < 2 && arches.iter().all(|q| q.distance(p) > 420.0);
            let mut add = |r: &mut Rng, n: &'static str, p: Vec2, s: f32, yaw: f32| if self.g.h(p) < -0.8 && self.occ.disc(p, self.dim(n).r() * s + 6.0) == 0 { let t = self.stone(r, p); v.push(Cand { layer: L_SEA, key: v.len() as u32, name: n, class: Class::Cliff, p, r: self.dim(n).r() * s, sep: 0.0, scale: s, rot: Quat::from_rotation_y(yaw), tint: t, seat: Seat::Lie(0.0, 0.04), thin: false }) };
            if arch { arches.push(p); let s = r.range(1.0, 1.25); add(&mut r, "arch_a", p, s, -dir) } else { let (s, y) = (r.range(0.8, 1.25), r.range(0., TAU)); add(&mut r, "sea_stack_a", p, s, y); if r.chance(0.6) { let q = p + polar(dir + r.range(1.1, 2.0), r.range(13.0, 19.0)); let (s, y) = (r.range(0.45, 0.7), r.range(0., TAU)); add(&mut r, "sea_stack_a", q, s, y) } }
            for i in 0..3 { let q = p + polar(dir + PI * 0.5 * i as f32 + r.range(0.3, 1.2), r.range(9.0, 14.0)); let n = *r.pick(&["rock_l_a", "rock_l_b"]); if let Some(c) = self.rock(&mut r, L_SCREE, n, q, 1.2) { v.push(c) } } }
        v
    }
    /// Boulders and scree collected at the feet of steep faces.
    fn scree(&self) -> Vec<Cand> {
        cells(self.seed, 3, 6.5, |r, p, v| { let ds = self.f.steep[di(p)]; if !(2.0..20.0).contains(&ds) { return } let h = self.g.h(p); if h < -1.2 { return } let up = (0..8).map(|i| self.g.h(p + polar(i as f32 * TAU / 8.0, ds + 5.0))).fold(f32::MIN, f32::max) - h; if up < 5.0 { return }
            let c = (0.62 - ds * 0.03) * smoothstep(-0.35, 0.25, fbm2(p / 24.0, 2, self.sd + 611)); /* on snow only in a few distinct falls */ let c = if self.cell(p).b.snow > 0.4 { c * smoothstep(0.12, 0.24, noise2(p / 17.0, self.sd + 612)) } else { c }; if !r.chance(c) { return } let size = if r.chance(0.30) { 2 } else if r.chance(0.6) { 1 } else { 0 }; self.rocks(r, L_SCREE, p, size, v) })
    }
    /// Rocks on beaches and in the shallows, in loose reefs; fewer where the palms are.
    fn shore_rocks(&self) -> Vec<Cand> {
        cells(self.seed, 4, 11.0, |r, p, v| { let h = self.g.h(p); if !(-1.5..2.6).contains(&h) || self.f.road[di(p)] < 6.0 { return } let b = self.cell(p).b; let k = smoothstep(0.02, 0.42, fbm2(p / 70.0, 2, self.sd + 621)) * (1.0 - 0.55 * b.palm) * (1.0 - 0.7 * b.wet); if !r.chance(k * 0.75) { return } let size = if r.chance(0.22) { 2 } else if r.chance(0.65) { 1 } else { 0 }; self.rocks(r, L_SHORE, p, size, v) })
    }
    /// Big solitary trees in meadows, each with its own ring of flowers.
    fn landmarks(&self) -> Vec<Cand> {
        cells(self.seed, 5, 96.0, |r, p, v| { let c = self.cell(p); let near = (0..8).all(|i| self.cell(p + polar(i as f32 * TAU / 8.0, 18.0)).f < 0.15); if !near || c.f > 0.1 || c.b.palm > 0.3 || c.b.snow > 0.2 || c.b.wet > 0.4 || self.f.yard[di(p)] < 12.0 || !r.chance(0.45 + 0.5 * c.b.meadow) { return }
            let (n, k) = if c.b.autumn > 0.3 { ("maple_old", 1.0) } else if c.b.pine > 0.4 { ("pine_c_old", 1.0) } else { *r.pick(&[("oak_old", 1.08), ("oak_old", 1.0), ("birch_old", 1.05), ("oak_c", 1.3)]) }; let (n, k) = if self.dims.contains_key(n) { (n, k) } else { ("oak_c", 1.28) }; let Some(t) = self.tree(r, L_LANDMARK, n, p, (k * 0.96, k * 1.04), 15.0) else { return }; v.push(t); let a = r.range(0., TAU);
            if r.chance(0.6) { let q = p + polar(a, r.range(3.6, 5.5)); self.rocks(r, L_OPEN, q, 1, v) } self.bushes(r, L_BUSH, p + polar(a + 2.4, 3.8), 2, v); for i in 0..3 { let k = *r.pick(&["flowers_b", "flowers_b", "flowers_a", "grass_tuft_a"]); let q = p + polar(a + 1.0 + i as f32 * 1.9, r.range(3.0, 6.5)); self.patch(r, k, q, 9, 2.2, v) } })
    }
    /// Avenue trees along some stretches of country road and what grows on the verges. Field edges stay clear: a designer plants them or nobody does.
    fn lines(&self) -> Vec<Cand> {
        let roads = self.plan.roads.par_iter().enumerate().filter(|(_, r)| !r.street).map(|(ri, road)| { let mut v = vec![]; let pts = road_line(road); let mut s = 0.0; let mut next = [0.0f32; 2]; let mut verge = [3.0f32; 2]; let mut r = Rng::new(hash(self.seed, 6, ri as i32, 0));
            for w in pts.windows(2) { let seg = w[1] - w[0]; let l = seg.length(); if l < 1e-3 { continue } let u = seg / l; s += l; let stretch = (s / 64.0) as i32; let mut q = Rng::new(hash(self.seed, 7, ri as i32, stretch)); let kind = q.f(); let c = self.cell(w[0]); let line = kind < if c.b.farm > 0.3 || c.b.meadow > 0.3 { 0.5 } else { 0.3 } && c.f < 0.3; let both = q.chance(0.45); let lead = q.below(2); let b = &c.b;
                let rows = if b.palm > 0.4 { Stand::Palm } else if b.autumn > 0.25 { Stand::Gold } else if b.snow > 0.4 { Stand::Snow } else if b.pine > 0.4 { *q.pick(&[Stand::Birch, Stand::Fir]) } else if (b.farm > 0.2 && q.chance(0.8)) || q.chance(0.3) { Stand::Poplar } else { *q.pick(&[Stand::Birch, Stand::Oak, Stand::Green]) }; let step = if rows == Stand::Poplar { q.range(5.6, 7.2) } else { q.range(9.0, 12.5) };
                for k in 0..2 { let side = u.perp() * if k == 0 { 1.0 } else { -1.0 };
                    if s >= next[k] { next[k] = s + step + r.range(-1.2, 1.2); if line && (both || k == lead) && !r.chance(0.12) { let p = w[0] + side * (road.half + 3.6 + r.range(-0.5, 0.7)); let name = self.of(&mut r, rows, 0.08).0; if let Some(t) = self.tree(&mut r, L_LINE, name, p, (0.92, 1.12), if rows == Stand::Poplar { 4.4 } else { 6.5 }) { v.push(t) } } }
                    if s >= verge[k] { let lush = smoothstep(-0.3, 0.4, noise2(w[0] / 38.0 + k as f32 * 9.0, self.sd + 631)); verge[k] = s + lerp(26.0, 8.5, lush) * r.range(0.7, 1.3); let p = w[0] + side * (road.half + 1.7 + r.range(0.0, 1.6)); let t = r.f(); if b.snow > 0.4 { if t < 0.4 { self.bushes(&mut r, L_BUSH, p + side, 1, &mut v) } } else if t < 0.42 { let k = if b.palm > 0.4 { "grass_tuft_a" } else { "flowers_b" }; self.patch(&mut r, k, p, 10, 1.9, &mut v) } else if t < 0.55 { self.patch(&mut r, "flowers_a", p, 9, 1.7, &mut v) } else if t < 0.8 { self.patch(&mut r, "grass_tuft_a", p, 5, 1.8, &mut v) } else { let n = 1 + r.below(3); self.bushes(&mut r, L_BUSH, p + side * 1.2, n, &mut v) } } } }
            v }).collect::<Vec<_>>().concat();
        roads
    }
    /// Sparse cover for open ground: one small group every 15-25 m, thinner along natural fire lanes.
    fn open(&self) -> Vec<Cand> {
        cells(self.seed, 9, 18.5, |r, p, v| { let c = *self.cell(p); let k = di(p); let h = self.g.h(p); if h < 2.6 || c.f > 0.12 || self.f.yard[k] < 7.0 || self.f.road[k] < 4.0 || self.f.steep[k] < 5.0 { return }
            let dense = smoothstep(-0.45, 0.2, fbm2(p / 120.0, 2, self.sd + 641)); if !r.chance(lerp(0.42, 0.9, dense)) { return } let b = &c.b;
            let grove = smoothstep(-0.22, 0.22, fbm2(p / 170.0, 2, self.sd + 642)); let tr = lerp(0.35, 2.1, grove);
            // tree, tree group, rocks, bush group, log/stump, flowers only
            let w = if b.palm > 0.5 { [0.5, 0.0, 0.5, 1.4, 0.05, 0.6] } else if b.snow > 0.5 { [0.8, 0.5, 1.6, 0.8, 0.1, 0.0] } else if b.wet > 0.4 { [1.2, 0.5, 0.4, 1.4, 0.5, 0.0] } else { [1.1 * tr, 0.7 * tr, 0.75 + b.pine * 0.6, 1.6, 0.3, 0.5] };
            match r.weighted(&w) {
                0 => { let n = self.open_tree(r, p); if let Some(t) = self.tree(r, L_OPEN, n, p, (0.9, 1.25), 9.0) { v.push(t); if r.chance(0.5) { let q = p + polar(r.range(0., TAU), 2.6); self.bushes(r, L_BUSH, q, 1, v) } } }
                1 => { let n = self.open_tree(r, p); let a = r.range(0., TAU); for i in 0..2 + r.below(3) { let q = p + polar(a + i as f32 * 2.0, if i == 0 { 0.0 } else { r.range(3.6, 5.6) }); let s = if i == 0 { r.range(1.0, 1.25) } else { r.range(0.65, 0.95) }; if let Some(t) = self.tree(r, L_OPEN, n, q, (s, s), 3.2) { v.push(t) } } self.bushes(r, L_BUSH, p + polar(a + 1.0, 3.0), 2, v) }
                2 => { let s = if r.chance(0.36) { 2 } else { 1 }; self.rocks(r, L_OPEN, p, s, v); if r.chance(0.4) { let q = p + polar(r.range(0., TAU), 3.6); self.bushes(r, L_BUSH, q, 1, v) } if b.snow < 0.3 { let q = p + polar(r.range(0., TAU), 3.0); self.patch(r, "grass_tuft_a", q, 3, 1.2, v) } }
                3 => { let n = 1 + r.below(4); self.bushes(r, L_BUSH, p, n, v) }
                4 => self.deadwood(r, p, v),
                _ => { let n = if r.chance(0.75) { "flowers_b" } else { "flowers_a" }; self.patch(r, n, p, 30, 2.8, v) } } })
    }
    fn deadwood(&self, r: &mut Rng, p: Vec2, v: &mut Vec<Cand>) { let log = r.chance(0.55); let name = if log { "log_a" } else { "stump_a" }; let s = r.range(0.85, 1.25); let d = self.dim(name); let rad = d.hx().max(d.hz()) * s; if self.g.h(p) < 1.6 || !self.no_water(p, rad) || self.slope(p) > 0.6 || self.occ.disc(p, rad + 0.6) & ROAD != 0 || self.occ.disc(p, rad + 1.6) & SOLID != 0 || self.f.yard[di(p)] < 4.0 { return }
        let gr = grad(self.g, p); let yaw = if log && gr.length() > 0.15 { (-gr.x).atan2(-gr.y) + if d.hx() > d.hz() { 0.0 } else { PI * 0.5 } + r.range(-0.3, 0.3) } else { r.range(0., TAU) };
        v.push(Cand { layer: L_LOG, key: r.u32(), name, class: Class::Wood, p, r: if log { rad * 0.7 } else { rad }, sep: 9.0, scale: s, rot: Quat::from_rotation_y(yaw), tint: tint(Vec3::splat(r.range(225., 255.))), seat: Seat::Lie(1.0, 0.06), thin: false });
        if self.cell(p).b.snow < 0.3 { let q = p + polar(r.range(0., TAU), rad * 0.6 + 0.4); self.patch(r, "mushroom_a", q, 3, 0.7, v); if r.chance(0.8) { let q = p + polar(r.range(0., TAU), rad * 0.7 + 0.6); self.patch(r, "fern_a", q, 4, 1.3, v) } } }
    /// Palms in small leaning clumps on the warm beaches.
    fn palms(&self) -> Vec<Cand> {
        cells(self.seed, 10, 25.0, |r, p, v| { let b = self.cell(p).b; let h = self.g.h(p); if b.palm < 0.35 || !(1.1..6.5).contains(&h) || self.f.yard[di(p)] < 5.0 || !r.chance(0.72 * smoothstep(-0.4, 0.15, noise2(p / 80.0, self.sd + 651))) { return }
            let n = 2 + r.below(5); let a = r.range(0., TAU); for i in 0..n { let q = p + polar(a + i as f32 * 2.4, if i == 0 { 0.0 } else { 2.0 + 0.95 * i as f32 * r.range(0.8, 1.2) }); let m = self.of(r, Stand::Palm, if i > 1 { 0.4 } else { 0.0 }).0; if let Some(t) = self.tree(r, L_SHORE, m, q, (0.8, 1.22), 2.9) { v.push(t) } }
            if r.chance(0.7) { self.bushes(r, L_BUSH, p + polar(a + 0.7, 3.4), 2, v) } self.patch(r, "grass_tuft_a", p + polar(a + 3.0, 2.2), 6, 2.4, v) })
    }
    /// Birches and alders on fresh water banks; reeds in the shallows.
    fn banks(&self) -> Vec<Cand> {
        let fresh = |p: Vec2| self.plan.lakes.iter().any(|l| ((p - l.c) / (l.r + 14.0)).length() < 1.15) || self.plan.river.windows(2).any(|w| w[1].1 < 40.0 && { let (d, t) = seg_dist(p, w[0].0, w[1].0); d < lerp(w[0].1, w[1].1, t) + 22.0 });
        let mut v = cells(self.seed, 11, 8.5, |r, p, v| { let k = di(p); if !(1.5..13.0).contains(&self.f.water[k]) || !fresh(p) || self.f.yard[k] < 5.0 { return } let b = self.cell(p).b; if !r.chance(0.42 * smoothstep(-0.25, 0.25, noise2(p / 42.0, self.sd + 661))) { return }
            let n = if b.snow > 0.4 { "pine_snow_b" } else if b.wet > 0.4 && r.chance(0.35) { "dead_tree" } else if b.pine > 0.6 && r.chance(0.5) { "pine_b" } else if b.autumn > 0.4 && r.chance(0.5) { "maple_b" } else { self.of(r, Stand::Birch, 0.3).0 }; if let Some(t) = self.tree(r, L_SHORE, n, p, (0.8, 1.15), 4.4) { v.push(t) } if r.chance(0.3) { let q = p + polar(r.range(0., TAU), 2.6); self.bushes(r, L_BUSH, q, 2, v) } });
        v.extend(cells(self.seed, 12, 1.9, |r, p, v| { let k = di(p); let wet = self.cell(p).b.wet; let h = self.g.h(p); let bog = wet > 0.5 && h < 2.6 && noise2(p / 19.0, self.sd + 663) > 0.24; if !bog && self.f.water[k] > if wet > 0.4 { 5.0 } else { 2.5 } { return } let w = self.g.water_at(p).unwrap_or_else(|| self.g.water.iter().find(|w| (p - w.center).abs().cmple(w.half + 3.0).all()).map_or(0.0, |w| w.level)); if h < w - 0.38 || !bog && (h > w + 0.55 + wet * 0.5 || !fresh(p)) || self.cell(p).b.snow > 0.3 { return }
            if !bog && noise2(p / 13.0, self.sd + 662) + 0.4 * wet < 0.10 || !r.chance(0.8) { return } if let Some(c) = self.plant(r, "reeds_a", p, (0.8, 1.25), None) { v.push(c) } }));
        v
    }
    /// The woods themselves: tight cores, loosening towards the edge.
    fn woods(&self) -> Vec<Cand> {
        cells(self.seed, 13, 3.1, |r, p, v| { let f = self.cell(p).f; if f < 0.08 || !r.chance(0.25 + 0.75 * f) { return } let core = smoothstep(0.35, 0.95, f); let kind = self.stand(p); let (name, young) = self.of(r, kind, lerp(0.45, 0.10, core)); let s = r.range(0.88, 1.12);
            let slim = (kind.trees().2 / 5.9).sqrt(); let sep = lerp(9.5, 4.75, core) * slim * if young { 0.62 } else { 1.0 }; if let Some(mut t) = self.tree(r, if core > 0.3 { L_WOOD } else { L_EDGE }, name, p, (s, s), sep) { t.thin = true; v.push(t) } })
    }
    /// Occasional shade tree and foundation planting inside villages.
    fn yards(&self) -> Vec<Cand> {
        let mut v = cells(self.seed, 14, 17.0, |r, p, v| { let k = di(p); if self.f.yard[k] > 1.0 || self.f.solid[k] < 5.0 || self.f.road[k] < 2.5 || self.g.h(p) < 1.6 || !r.chance(0.42) { return } let n = self.open_tree(r, p); let s = r.range(0.8, 1.05); if let Some(t) = self.tree(r, L_OPEN, n, p, (s, s), 9.0) { v.push(t); let q = p + polar(r.range(0., TAU), 1.6); self.patch(r, "flowers_b", q, 5, 1.2, v) } });
        v.extend(cells(self.seed, 15, 5.5, |r, p, v| { let k = di(p); if self.f.yard[k] > 1.0 || self.f.solid[k] > 6.5 || self.cell(p).b.snow > 0.5 { return } if r.chance(0.26) { let n = 1 + r.below(2); self.bushes(r, L_BUSH, p, n, v) } else if r.chance(0.16) { self.patch(r, "flowers_b", p, 5, 1.2, v) } }));
        v
    }
    /// Bushes: thick on forest margins, thin under the canopy.
    fn shrubs(&self) -> Vec<Cand> {
        cells(self.seed, 16, 4.6, |r, p, v| { let c = self.cell(p); if c.f < 0.03 { return } let edge = smoothstep(0.03, 0.2, c.f) * (1.0 - smoothstep(0.45, 0.8, c.f)); let clump = smoothstep(-0.25, 0.3, noise2(p / 12.0, self.sd + 671)); if !r.chance((0.95 * edge + 0.09) * clump) { return } let n = 1 + r.below(if edge > 0.5 { 3 } else { 2 }); self.bushes(r, L_BUSH, p, n, v) })
    }
    /// Forest floor: ferns in drifts, mushrooms, logs, stumps, flowers in the clearings.
    fn floor(&self) -> Vec<Cand> {
        let mut v = cells(self.seed, 17, 13.0, |r, p, v| { let c = self.cell(p); if c.f > 0.35 && c.b.snow < 0.6 && r.chance(0.42) { self.deadwood(r, p, v) } });
        v.extend(cells(self.seed, 18, 7.0, |r, p, v| { let c = self.cell(p); if c.f < 0.18 || c.b.snow > 0.35 { return } let k = fbm2(p / 21.0, 2, self.sd + 681); if k > 0.0 && r.chance(0.6) { let n = 12 + r.below(10); self.patch(r, "fern_a", p, n, 3.0, v) } else if k < -0.12 && c.f < 0.6 && r.chance(0.5) { self.patch(r, "flowers_b", p, 24, 2.4, v) } else if r.chance(0.05) { self.patch(r, "mushroom_a", p, 4, 0.9, v) }  }));
        // meadow drifts: long ribbons of one colour
        v.extend(cells(self.seed, 19, 8.0, |r, p, v| { let c = self.cell(p); if c.f > 0.12 || c.b.snow > 0.2 || c.b.palm > 0.5 || self.f.steep[di(p)] < 4.0 || self.g.h(p) < 3.0 { return } let band = 1.0 - smoothstep(0.0, 0.07, (noise2(p / vec2(52.0, 38.0), self.sd + 691) - 0.12).abs()); if r.chance(band * (0.07 + 0.20 * c.b.meadow)) { let n = if r.chance(0.8) { "flowers_b" } else { "flowers_a" }; self.patch(r, n, p, 46, 3.4, v) } }));
        v
    }
}
/// Cliffs as bands of joined walls with low ends, rubble and turf. Off: single walls and boulders on the faces.
pub const CLIFFS_ON: bool = true;
/// Steepest ground (rise over run) on which a loose boulder comes to rest.
const LIES: f32 = 0.62;
/// Every piece the bands are made of; without one of them the old cliffs stay.
const BAND: [&str; 10] = ["cliff_wall_a", "cliff_wall_b", "cliff_end_a", "cliff_low_a", "cliff_tall_a", "rubble_a", "rubble_b", "rubble_c", "grass_lip_a", "grass_lip_b"];
/// Walls for a face of this height.
fn band(drop: f32) -> &'static [&'static str] { if drop < 5.0 { &["cliff_low_a"] } else if drop < 12.0 { &["cliff_wall_a", "cliff_wall_b"] } else { &["cliff_tall_a", "cliff_c"] } }
fn tint(c: Vec3) -> [u8; 3] { c.clamp(Vec3::splat(200.0), Vec3::splat(255.0)).to_array().map(|x| x as u8) }

// ---------------------------------------------------------------- placement

/// Discs already on the ground, bucketed at 8 m. A cliff is one `Cliff` entry (half its width, only for spacing other cliffs) plus `Rock` discs along the wall.
struct Grid { head: Vec<i32>, item: Vec<(Vec2, f32, Class, i32)> }
const GN: i32 = 256;
impl Grid {
    fn new() -> Self { Grid { head: vec![-1; (GN * GN) as usize], item: Vec::with_capacity(48_000) } }
    fn ix(v: f32) -> i32 { (((v + WORLD_HALF) / 8.0) as i32).clamp(0, GN - 1) }
    fn put(&mut self, p: Vec2, r: f32, c: Class) { let k = (Self::ix(p.y) * GN + Self::ix(p.x)) as usize; self.item.push((p, r, c, self.head[k])); self.head[k] = self.item.len() as i32 - 1 }
    fn free(&self, c: &Cand) -> bool {
        let reach = if c.class == Class::Cliff { c.r + 14.0 } else { c.sep.max(c.r + MAX_R + 0.6) }; let (x0, x1, y0, y1) = (Self::ix(c.p.x - reach), Self::ix(c.p.x + reach), Self::ix(c.p.y - reach), Self::ix(c.p.y + reach));
        for y in y0..=y1 { for x in x0..=x1 { let mut i = self.head[(y * GN + x) as usize]; while i >= 0 { let (p, r, k, n) = self.item[i as usize]; let d = p.distance_squared(c.p);
            let need = if k == Class::Cliff { if c.class != Class::Cliff { 0.0 } else if c.layer == L_CLIFF { (r + c.r) * c.sep } else { (r + c.r) * 0.75 } } else if k == c.class { c.sep.max(if k == Class::Rock { (r + c.r) * 0.98 } else { 0.0 }) } else { match (c.class, k) { (Class::Tree, Class::Rock) => r + 0.75, (Class::Plant, Class::Bush | Class::Tree) => r + 0.12, (Class::Plant, Class::Plant) => 0.0, (Class::Cliff, Class::Rock) if c.layer == L_CLIFF => 0.0, _ => r + c.r } }; if d < need * need { return false } i = n } } }
        true
    }
}
const MAX_R: f32 = 3.8;

/// Heights at which the sampled base rectangle just disappears into the ground.
fn seat(g: &Ground, p: Vec2, rot: Quat, d: &Dim, s: f32, inset: f32) -> f32 { let mut y = g.h(p); for x in [-1.0f32, -0.5, 0.0, 0.5, 1.0] { for z in [-1.0f32, 0.0, 1.0] { let k = if x.abs() + z.abs() > 1.6 { 0.8 } else { 1.0 }; let c = (d.lo + d.hi) * 0.5; let q = rot * (vec3(c.x + d.hx() * x * k * inset, 0.0, c.z + d.hz() * z * k * inset) * s); y = y.min(g.h(p + vec2(q.x, q.z)) - q.y) } } y }

/// Where two groves meet, a tree whose nearest neighbour is of another kind takes that kind, so the border runs between groups instead of through single trees.
/// Snow, palms, dead wood, rows and landmark trees stay what they are.
fn join_groves(cx: &Cx, keep: &mut [Cand]) -> usize { let mut changed = 0;
    const MAIN: [(&str, &[&str]); 7] = [("oak", &["oak_a", "oak_b", "oak_c"]), ("maple_b", &["maple_b"]), ("maple_c", &["maple_c"]), ("maple_a", &["maple_a"]), ("birch", &["birch_a", "birch_b"]), ("pine_c", &["pine_c"]), ("pine", &["pine_a", "pine_b"])];
    let kind = |n: &str| -> Option<usize> { if n.contains("snow") { None } else if n == "maple_young" { Some(1) } else if n == "maple_old" { Some(2) } else { MAIN.iter().position(|m| n.starts_with(m.0)) } };
    let mut at: Vec<Vec<u32>> = vec![vec![]; (GN * GN) as usize]; for (i, c) in keep.iter().enumerate() { if c.class == Class::Tree { at[(Grid::ix(c.p.y) * GN + Grid::ix(c.p.x)) as usize].push(i as u32) } }
    for i in 0..keep.len() { let c = keep[i]; if c.class != Class::Tree || c.layer == L_LANDMARK || c.layer == L_LINE { continue } let Some(k) = kind(c.name) else { continue }; let mut best = (64.0f32, usize::MAX);
        for y in (Grid::ix(c.p.y) - 1).max(0)..=(Grid::ix(c.p.y) + 1).min(GN - 1) { for x in (Grid::ix(c.p.x) - 1).max(0)..=(Grid::ix(c.p.x) + 1).min(GN - 1) { for j in &at[(y * GN + x) as usize] { let d = keep[*j as usize].p.distance_squared(c.p); if *j as usize != i && d < best.0 { best = (d, *j as usize) } } } }
        if best.1 == usize::MAX { continue } let o = keep[best.1]; let Some(q) = kind(o.name) else { continue }; if q == k { continue } let list = MAIN[q].1; let name = list[c.key as usize % list.len()]; if !cx.dims.contains_key(name) { continue }
        // the new crown stays inside the old one's room: a little smaller if need be, and never a dwarf
        let scale = c.scale.min((cx.dim(c.name).r() * c.scale + 0.35) / cx.dim(name).r().max(0.1)); if scale < c.scale * 0.72 { continue } keep[i] = Cand { name, scale, r: 0.45 * scale, tint: o.tint, ..c }; changed += 1 } changed }

/// Fills the natural parts of the island. Never on roads, water, pads' interiors or authored props (see `Occ`).
pub fn scatter(seed: u64, g: &Ground, plan: &Plan, occ: &mut Occ, out: &mut Out) {
    let sd = (seed as u32).wrapping_mul(31).wrapping_add(0x7ee5); let t0 = std::time::Instant::now(); let dims: HashMap<&'static str, Dim> = ALL.iter().chain(BAND.iter()).filter_map(|n| out.bounds(&format!("nature/{n}")).map(|(lo, hi)| (*n, Dim { lo, hi }))).collect();
    let doors = plan.blds.iter().map(|b| { let m = b.w as f32 * 2.5; let (a, c) = (b.to_world(m - 2.5, 0., -5.0), b.to_world(m + 2.5, 0., 0.)); (vec2(a.x.min(c.x), a.z.min(c.z)), vec2(a.x.max(c.x), a.z.max(c.z))) }).collect();
    let bands = CLIFFS_ON && BAND.iter().all(|n| dims.contains_key(n)); let cx = Cx { bands, seed: seed ^ 0x5EED_1EAF, sd, g, plan, occ, f: Fields::new(sd, g, occ, &plan.snowlines), dims, doors }; let t1 = std::time::Instant::now();
    type Layer<'a> = fn(&Cx<'a>) -> Vec<Cand>; let layers: [Layer; 13] = [Cx::cliffs, Cx::sea, Cx::scree, Cx::shore_rocks, Cx::landmarks, Cx::lines, Cx::open, Cx::palms, Cx::banks, Cx::woods, Cx::yards, Cx::shrubs, Cx::floor];
    let mut cand: Vec<Cand> = layers.par_iter().map(|l| l(&cx)).collect::<Vec<_>>().concat(); cand.par_sort_by_key(|c| (c.layer, c.key)); let t2 = std::time::Instant::now();
    let edges = plan.crop_edges(); let mut grid = Grid::new(); let mut keep: Vec<Cand> = Vec::with_capacity(40_000); let mut dressed = !cx.bands;
    for c in cand.iter() { if !dressed && c.layer > L_CLIFF { dressed = true; let n = keep.len(); cx.dress_cliffs(&mut keep); for c in &keep[n..] { grid.put(c.p, c.r.min(MAX_R), if c.class == Class::Plant { Class::Plant } else { Class::Rock }) } } let margin = match c.class { Class::Tree => 5.0, Class::Bush => 3.5, _ => 1.0 }; if (c.class != Class::Cliff && plan.no_wild_in(&edges, c.p, margin)) || (c.class == Class::Cliff && plan.tame(c.p)) || (matches!(c.class, Class::Tree | Class::Bush) && g.water_at(c.p).is_some()) || !grid.free(c) { continue } match c.class {
        Class::Cliff => { let d = cx.dim(c.name); let ax = c.rot * Vec3::X; let ax = vec2(ax.x, ax.z); let half = d.hx() * c.scale; let r = (d.hz() * c.scale).min(MAX_R); grid.put(c.p, half, Class::Cliff); let n = (half / 3.0).ceil() as i32; for i in -n..=n { let a = i as f32 / n as f32 * (half - r * 0.6).max(0.0); grid.put(c.p + ax * a, r, Class::Rock) } }
        _ => grid.put(c.p, c.r.min(MAX_R), c.class) } keep.push(*c) }
    // even thinning if a class outgrew its budget; a patch shares one key, so whole drifts go and the rest stay dense
    for (class, cap) in CAP { let n = keep.iter().filter(|c| c.class == class).count(); let soft = keep.iter().filter(|c| c.class == class && c.thin).count(); if n > cap && soft > 0 { let drop = ((n - cap) as f32 / soft as f32).min(1.0); keep.retain(|c| !(c.class == class && c.thin && hash2(c.key as i32, class as i32, sd + 99) < drop)) } }
    let joined = join_groves(&cx, &mut keep); if std::env::var_os("PAL_VEG").is_some() { println!("veg: {joined} trees at grove borders took their neighbour's kind") }
    let seated: Vec<(Vec3, Quat)> = keep.par_iter().map(|c| { let h = g.h(c.p); match c.seat {
        Seat::Trunk => { let k = 0.42 * c.scale; let lo = (0..6).map(|i| g.h(c.p + polar(i as f32 * TAU / 6.0, k))).fold(h, f32::min); (vec3(c.p.x, (lo - 0.05).max(h - 1.1), c.p.y), c.rot) }
        Seat::Lie(follow, embed) => { let rot = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(g.n(c.p), follow).normalize()) * c.rot; let d = cx.dim(c.name); let y = seat(g, c.p, rot, &d, c.scale, if matches!(c.class, Class::Bush | Class::Plant) { 0.65 } else { 0.85 }); let mut y = y - embed * d.hi.y * c.scale;
            // a rock or log over a dip sinks until no underside shows
            if matches!(c.class, Class::Rock | Class::Wood) { let mid = (d.lo + d.hi) * 0.5; let gap = [(0.0f32, 0.0f32), (0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7)].iter().map(|(a, b)| { let q = rot * (vec3(mid.x + (d.hi.x - mid.x) * a, 0.0, mid.z + (d.hi.z - mid.z) * b) * c.scale); y + q.y - g.h(c.p + vec2(q.x, q.z)) + d.lo.y * c.scale }).fold(f32::MIN, f32::max); y -= (gap - 0.08).max(0.0) }
            (vec3(c.p.x, y, c.p.y), rot) }
        Seat::At(y) => (vec3(c.p.x, y, c.p.y), c.rot) } }).collect();
    let t3 = std::time::Instant::now();
    if std::env::var_os("PAL_VEG").is_some() { let ms = |a: std::time::Instant, b: std::time::Instant| (b - a).as_secs_f32() * 1000.0; let land = cx.f.cell.iter().enumerate().filter(|(k, _)| g.h(vec2((k % FN) as f32 * 4.0 + 2.0 - WORLD_HALF, (k / FN) as f32 * 4.0 + 2.0 - WORLD_HALF)) > 0.5).map(|c| *c.1).collect::<Vec<_>>(); let share = |f: &dyn Fn(&Cell) -> bool| land.iter().filter(|c| f(c)).count() as f32 / land.len() as f32 * 100.0;
        println!("veg: fields {:.0} ms, {} candidates {:.0} ms, place+seat {:.0} ms | land {:.2} km2, forest core {:.1} %, forest any {:.1} %, open {:.1} %", ms(t0, t1), cand.len(), ms(t1, t2), ms(t2, t3), land.len() as f32 * 16e-6, share(&|c| c.f > 0.6), share(&|c| c.f > 0.12), share(&|c| c.f <= 0.12)); let mut by = std::collections::BTreeMap::new(); for c in &keep { *by.entry((c.layer, c.name)).or_insert(0) += 1 } println!("veg: {by:?}") }
    drop(cx);
    for (c, (pos, rot)) in keep.iter().zip(&seated) { let before = out.objs.len(); out.put(&format!("nature/{}", c.name), *pos, *rot, c.scale, c.tint); if out.objs.len() > before && !matches!(c.class, Class::Plant | Class::Bush) { occ.mark_disc(c.p, c.r.min(MAX_R), SOLID) } }
}
