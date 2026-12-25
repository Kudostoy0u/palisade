//! Everything authored about the island, decided BEFORE terrain exists: pads, roads, buildings, props, fields.
//! Coordinates are world metres (x east, z south). Heights are resolved once the terrain has been shaped around the plan.
use crate::building::Bld;
use pal_core::math::Rng;
use pal_core::*;

/// Levelled rectangle. `y` is the terrain height (building floors sit 0.1 m above it, on a multiple of 4 m).
#[derive(Clone, Debug)]
pub struct Pad { pub c: Vec2, pub half: Vec2, pub y: f32, /// metres of falloff outside the rectangle
    pub blend: f32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover { Asphalt, Gravel, Dirt, Sand, Field, Lawn }
#[derive(Clone, Debug)]
pub struct Road { pub pts: Vec<Vec2>, /// half width of the driving surface
    pub half: f32, pub cover: Cover, /// fixed terrain heights at positions on the road
    pub pins: Vec<(Vec2, f32)>, /// straight spans carried by bridge segments: (from, to, deck height); terrain is NOT graded between
    pub bridges: Vec<(Vec2, Vec2, f32)>, /// town street: straight polyline (no spline rounding), lies on pads
    pub street: bool, pub name: String }
#[derive(Clone, Copy, Debug)]
pub struct Pave { pub lo: Vec2, pub hi: Vec2, pub cover: Cover }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Y { /// rest on terrain, upright
    Ground, /// on storey n (0 = ground floor) of the building that covers the spot
    Floor(i32), /// terrain + offset
    Up(f32), Abs(f32), /// tilt to the terrain normal (vehicles)
    Tilt, /// pitch along local X so both ends of a long part touch the ground (fences)
    Span, /// flat on the mean plane under the whole footprint, ground never through it (towels)
    Lie }
#[derive(Clone, Debug)]
pub struct Prop { pub mesh: String, pub p: Vec2, pub y: Y, pub yaw: f32, pub scale: f32, pub tint: [u8; 3], /// footprint radius for region meshes, from their real bounds; 0 = by name
    pub r: f32 }
/// Starts on land and walks along `dir` until the terrain drops below the deck.
#[derive(Clone, Copy, Debug)]
pub struct Dock { pub from: Vec2, pub dir: Vec2, pub len: i32, pub tee: i32, pub boats: i32 }
#[derive(Clone, Copy, Debug)]
pub struct LootAt { pub p: Vec2, pub kind: LootKind, pub yaw: f32, /// absolute floor height, or None = terrain
    pub y: Option<f32> }
/// Elliptical basin; water surface at `level`, terrain rim must stay above it on the bounding rectangle.
#[derive(Clone, Copy, Debug)]
pub struct Lake { pub c: Vec2, pub r: Vec2, pub level: f32, pub depth: f32 }
/// Terraced pit: flat floor of radius floor_r at floor_y, then `steps` benches, 4 m rise each, `bench` metres wide.
#[derive(Clone, Copy, Debug)]
pub struct Quarry { pub c: Vec2, pub floor_r: f32, pub floor_y: f32, pub steps: i32, pub bench: f32 }
/// East-west dam along z: crest height `crest`, vertical downstream (south) face, steep upstream (north) face.
#[derive(Clone, Copy, Debug)]
pub struct Dam { pub x0: f32, pub x1: f32, pub z: f32, pub crest: f32 }

/// `wild`: random trees, bushes and rocks may still grow here.
#[derive(Clone, Copy, Debug)]
pub struct Claim { pub key: &'static str, pub lo: Vec2, pub hi: Vec2, pub wild: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Crop { Wheat, Barley, Maize, Sunflower, Lavender, Poppy, Reed, Stubble, /// clipped maize hedges of 2.4 m, the one crop above 1.3 m: only for the maze at the farm (Director, 24 Dec 08:15)
    Maze }
/// The maze at the farm in stalks of 2.4 m (`Crop::Maze`) with a rope round it. Off: the same paths and clearings in ordinary low maize, no rope. To be turned off if it costs more than 0.3 ms on High (Director, 24 Dec).
pub const TALL_MAZE: bool = true;
/// `poly`: convex outline, either way round. `rows`: yaw of the rows (0 = they run north-south). `gaps`: lanes (from, to, half width) kept free to walk.
#[derive(Clone, Debug)]
pub struct CropField { pub poly: Vec<Vec2>, pub kind: Crop, pub height: f32, pub rows: f32, pub gaps: Vec<(Vec2, Vec2, f32)> }
impl Crop {
    pub fn mesh(self) -> &'static str { match self { Crop::Wheat => "wheat", Crop::Barley => "barley", Crop::Maize => "maize", Crop::Sunflower => "sunflower", Crop::Lavender => "lavender", Crop::Poppy => "poppy", Crop::Reed => "reed", Crop::Stubble => "stubble", Crop::Maze => "maze" } }
    /// height of the mesh `nature/crop_<name>_a` as modelled; `CropField.height` scales it
    pub fn full(self) -> f32 { match self { Crop::Wheat | Crop::Barley | Crop::Maize | Crop::Sunflower | Crop::Reed => 1.2, Crop::Lavender => 0.6, Crop::Poppy => 0.6, Crop::Stubble => 0.2, Crop::Maze => 2.4 } } }
/// The edges of a crop field worked out once: start, direction, and which side is inside.
pub struct Edges(Vec<(Vec2, Vec2)>, pub(crate) f32);
impl Edges { /// `CropField::depth(p) > m`, given up at the first edge that says no
    pub fn deeper(&self, p: Vec2, m: f32) -> bool { !self.0.is_empty() && self.0.iter().all(|(a, d)| d.perp_dot(p - *a) * self.1 > m) } }
impl CropField {
    pub fn bounds(&self) -> (Vec2, Vec2) { self.poly.iter().fold((Vec2::MAX, Vec2::MIN), |a, p| (a.0.min(*p), a.1.max(*p))) }
    /// signed distance to the outline, positive inside
    pub fn depth(&self, p: Vec2) -> f32 { let n = self.poly.len(); if n < 3 { return -1e9 } let area: f32 = (0..n).map(|i| self.poly[i].perp_dot(self.poly[(i + 1) % n])).sum(); let s = if area < 0.0 { -1.0 } else { 1.0 }; (0..n).map(|i| { let (a, b) = (self.poly[i], self.poly[(i + 1) % n]); (b - a).normalize_or(Vec2::X).perp_dot(p - a) * s }).fold(f32::MAX, f32::min) }
    pub fn edges(&self) -> Edges { let n = self.poly.len(); if n < 3 { return Edges(vec![], 1.0) } let area: f32 = (0..n).map(|i| self.poly[i].perp_dot(self.poly[(i + 1) % n])).sum(); Edges((0..n).map(|i| { let (a, b) = (self.poly[i], self.poly[(i + 1) % n]); (a, (b - a).normalize_or(Vec2::X)) }).collect(), if area < 0.0 { -1.0 } else { 1.0 }) }
    /// height of the crop standing at p, 0 outside and in the lanes
    pub fn at(&self, p: Vec2) -> f32 { if self.depth(p) <= 0.0 || self.gaps.iter().any(|g| { let d = g.1 - g.0; let t = ((p - g.0).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); (g.0 + d * t).distance(p) < g.2 }) { 0.0 } else { self.height } } }
/// `tint` multiplies the ground's own colour (1 = unchanged), `grass` its density (0 = none), `fade` metres to blend out beyond the rectangle.
#[derive(Clone, Copy, Debug)]
pub struct Look { pub lo: Vec2, pub hi: Vec2, pub fade: f32, pub tint: [f32; 3], pub grass: f32 }

#[derive(Default)]
pub struct Plan {
    pub pads: Vec<Pad>, pub roads: Vec<Road>, pub paves: Vec<Pave>, pub blds: Vec<Bld>, pub props: Vec<Prop>, pub docks: Vec<Dock>, pub loot: Vec<LootAt>,
    pub pois: Vec<Poi>, pub lakes: Vec<Lake>, /// centre line points with water half-width; carved below y = 0, runs to the sea
    pub river: Vec<(Vec2, f32)>, pub quarry: Option<Quarry>, pub dam: Option<Dam>, /// tree-free discs (centre, radius)
    pub clear: Vec<(Vec2, f32)>, /// foot paths added by `dress` once doors are known; painted like roads, never graded
    /// authored props that could not be placed: mesh, where, why
    pub lost: Vec<(String, Vec2, &'static str)>, /// what the beaches were given: mesh (or "loot") and place, whether it could be put there or not
    pub meant: Vec<(String, Vec2)>,
    pub paths: Vec<Road>, /// raised timber decks (min, max) at building floor height; no ground dressing under them
    pub decks: Vec<(Vec2, Vec2)>, /// no street lamps and power poles inside these discs (centre, radius): keeps a view down a road open
    pub no_poles: Vec<(Vec2, f32)>, /// inclined timber ways: (top, bottom, top height, bottom height)
    pub ramps: Vec<(Vec2, Vec2, f32, f32)>,
    /// ground owned by a region: no random site, find, tree or bush inside unless it says so
    pub claims: Vec<Claim>, /// standing crops: painted on the ground and the map, filled with plants, block sight below their height
    pub crops: Vec<CropField>, /// look of the ground and its grass inside an area
    pub looks: Vec<Look>, /// banks and trenches along lines
    pub forms: Vec<Form>, /// places where snow begins lower than elsewhere
    pub snowlines: Vec<Snowline>,
}
/// Snow begins at height `line` inside the rectangle instead of 78 m, blending back to normal over `fade` metres. Ground, map, trees, rocks and bushes all follow.
#[derive(Clone, Copy, Debug)]
pub struct Snowline { pub lo: Vec2, pub hi: Vec2, pub fade: f32, pub line: f32 }
/// A bank (`h` > 0) or a trench (`h` < 0) along a line, on top of whatever ground is there: flat for `half` metres each side, then a slope `run` metres long, tapering out over the last `taper` metres at both ends.
/// Roads, building pads and lakes win: the form stops short of them, so a road cuts a gap through a bank. A trench that reaches below y = 0 fills with sea water.
#[derive(Clone, Debug)]
pub struct Form { pub pts: Vec<Vec2>, pub half: f32, pub h: f32, pub run: f32, pub taper: f32, /// bare earth on the flat part, 0..1
    pub bare: f32, /// cross-section instead of `half`, `h` and `run`: (metres to the right of the way, metres of height), from left to right; empty for a plain bank
    pub prof: Vec<(f32, f32)> }
impl Form {
    /// Height the cross-section adds `x` metres to the right of the line: eased between its points, 0 outside them.
    pub fn section(&self, x: f32) -> f32 { let v = &self.prof; if v.len() < 2 || x < v[0].0 || x > v[v.len() - 1].0 { return 0.0 } v.windows(2).find(|w| x <= w[1].0).map_or(0.0, |w| pal_core::math::lerp(w[0].1, w[1].1, pal_core::math::smoothstep(w[0].0, w[1].0.max(w[0].0 + 1e-3), x))) }
}

impl Plan {
    /// Take ground for a region, in world metres. Random sites, finds, trees and bushes stay out; `wild` lets the plants back in.
    pub fn claim(&mut self, key: &'static str, lo: Vec2, hi: Vec2, wild: bool) { self.claims.push(Claim { key, lo: lo.min(hi), hi: lo.max(hi), wild }) }
    pub fn claimed(&self, p: Vec2) -> bool { self.claims.iter().any(|c| p.cmpge(c.lo).all() && p.cmple(c.hi).all()) }
    /// Snow from height `line` up inside a rectangle in world metres. See [`Snowline`].
    pub fn snowline(&mut self, lo: Vec2, hi: Vec2, fade: f32, line: f32) { self.snowlines.push(Snowline { lo: lo.min(hi), hi: lo.max(hi), fade, line }) }
    /// Bank or trench through points in world metres; ends taper over 4 m or more. See [`Form`].
    pub fn form(&mut self, pts: &[(f32, f32)], half: f32, h: f32, run: f32, bare: f32) { self.forms.push(Form { pts: pts.iter().map(|q| vec2(q.0, q.1)).collect(), half, h, run: run.max(0.3), taper: (h.abs() * 2.0).max(4.0), bare, prof: vec![] }) }
    /// Any cross-section along a line in world metres, added to the natural ground: `prof` lists (metres to the right of the way, height) from left to right, eased in between; two points 0.1 m apart make a step (one metre wide on the ground grid).
    /// Give 0 at both outer points. The change fades in over the first and out over the last `taper` metres of the line, so let the line run that much further than what stands on it.
    pub fn form_profile(&mut self, pts: &[(f32, f32)], prof: &[(f32, f32)], taper: f32, bare: f32) { let half = prof.iter().fold(0.5f32, |m, q| m.max(q.0.abs())); let h = prof.iter().fold(0.0f32, |m, q| if q.1.abs() > m.abs() { q.1 } else { m });
        self.forms.push(Form { pts: pts.iter().map(|q| vec2(q.0, q.1)).collect(), half, h, run: 0.3, taper: taper.max(0.5), bare, prof: prof.to_vec() }) }
    /// No random plant may grow here.
    pub fn tame(&self, p: Vec2) -> bool { self.claims.iter().any(|c| !c.wild && p.cmpge(c.lo).all() && p.cmple(c.hi).all()) }
    /// Ploughed or planted ground, or a region's tidy ground: nothing wild within `m` metres.
    pub fn no_wild(&self, p: Vec2, m: f32) -> bool { self.paves.iter().any(|f| f.cover == Cover::Field && p.cmpge(f.lo - m).all() && p.cmple(f.hi + m).all()) || self.crops.iter().any(|c| c.depth(p) > -m) || self.tame(p) }
    /// As `no_wild`, with the edges of the crop fields from `crop_edges`: same answer, for many points and many fields.
    pub fn no_wild_in(&self, edges: &[Edges], p: Vec2, m: f32) -> bool { self.tame(p) || self.paves.iter().any(|f| f.cover == Cover::Field && p.cmpge(f.lo - m).all() && p.cmple(f.hi + m).all()) || edges.iter().any(|e| e.deeper(p, -m)) }
    pub fn crop_edges(&self) -> Vec<Edges> { self.crops.iter().map(|c| c.edges()).collect() }
    pub fn crop_at(&self, p: Vec2) -> Option<(Crop, f32)> { self.crops.iter().map(|c| (c.kind, c.at(p))).find(|c| c.1 > 0.0) }
}

pub const WHITE: [u8; 3] = [255; 3];
pub fn snap5(v: f32) -> f32 { (v / 5.0).round() * 5.0 }

/// Authoring helper: local coordinates around a grid-snapped centre.
pub struct Site<'a> { pub p: &'a mut Plan, pub c: Vec2, pub y: f32, pub rng: Rng, pub name: String }
impl<'a> Site<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(p: &'a mut Plan, name: &str, x: f32, z: f32, y: f32, radius: f32, named: bool, seed: u64) -> Self {
        let c = vec2(snap5(x), snap5(z)); p.pois.push(Poi { name: name.into(), pos: c, radius, named });
        Site { p, c, y, rng: Rng::new(seed ^ (c.x as i64 as u64).wrapping_mul(7919) ^ (c.y as i64 as u64).wrapping_mul(104729)), name: name.into() } }
    pub fn w(&self, x: f32, z: f32) -> Vec2 { self.c + vec2(x, z) }
    pub fn pad(&mut self, x: f32, z: f32, hx: f32, hz: f32, blend: f32) { let y = self.y; self.pad_y(x, z, hx, hz, blend, y) }
    pub fn pad_y(&mut self, x: f32, z: f32, hx: f32, hz: f32, blend: f32, y: f32) { let c = self.w(x, z); self.p.pads.push(Pad { c, half: vec2(hx, hz), y: y - 0.1, blend }) }
    pub fn street(&mut self, pts: &[(f32, f32)], half: f32, cover: Cover) { let v = pts.iter().map(|p| self.w(p.0, p.1)).collect(); let name = self.name.clone(); self.p.roads.push(Road { pts: v, half, cover, pins: vec![], bridges: vec![], street: true, name }) }
    /// Bank (`h` > 0) or trench (`h` < 0) through local points. See [`Form`].
    pub fn form(&mut self, pts: &[(f32, f32)], half: f32, h: f32, run: f32, bare: f32) { let q: Vec<(f32, f32)> = pts.iter().map(|q| { let w = self.w(q.0, q.1); (w.x, w.y) }).collect(); self.p.form(&q, half, h, run, bare) }
    /// Any cross-section along local points. See [`Plan::form_profile`].
    pub fn form_profile(&mut self, pts: &[(f32, f32)], prof: &[(f32, f32)], taper: f32, bare: f32) { let q: Vec<(f32, f32)> = pts.iter().map(|q| { let w = self.w(q.0, q.1); (w.x, w.y) }).collect(); self.p.form_profile(&q, prof, taper, bare) }
    pub fn pave(&mut self, x0: f32, z0: f32, x1: f32, z1: f32, cover: Cover) { let (lo, hi) = (self.w(x0.min(x1), z0.min(z1)), self.w(x0.max(x1), z0.max(z1))); self.p.paves.push(Pave { lo, hi, cover }) }
    /// Building centred near (x, z) (snapped so walls sit on world grid lines); `face`: 0 N, 1 W, 2 S, 3 E is where the front looks.
    pub fn bld(&mut self, x: f32, z: f32, face: u8, b: Bld) -> usize { let (fw, fd) = if face % 2 == 0 { (b.w, b.d) } else { (b.d, b.w) }; let c = self.w(x, z);
        let gx = ((c.x - fw as f32 * 2.5) / 5.0).round() as i32; let gz = ((c.y - fd as f32 * 2.5) / 5.0).round() as i32; let m = vec2(gx as f32 + fw as f32 * 0.5, gz as f32 + fd as f32 * 0.5) * 5.0; // the pad it stands on decides, the later one wins; the place's own level only where there is none
        let y = if b.y.is_nan() { self.p.pads.iter().rev().find(|p| (m - p.c).abs().cmple(p.half).all()).map_or(self.y, |p| p.y + 0.1) } else { b.y };
        let seed = self.rng.u32() as u64; self.p.blds.push(Bld { gx, gz, face, y, seed, ..b }); self.p.blds.len() - 1 }
    pub fn prop(&mut self, m: &str, x: f32, z: f32, yaw: f32) { self.put(m, x, z, yaw, Y::Ground, 1.0, WHITE) }
    #[allow(clippy::too_many_arguments)]
    pub fn put(&mut self, m: &str, x: f32, z: f32, yaw: f32, y: Y, scale: f32, tint: [u8; 3]) { let p = self.w(x, z); let mesh = if m.contains('/') { m.to_string() } else { format!("clutter/{m}") }; self.p.props.push(Prop { mesh, p, y, yaw, scale, tint, r: 0.0 }) }
    pub fn tint(&mut self, m: &str, x: f32, z: f32, yaw: f32, tint: [u8; 3]) { self.put(m, x, z, yaw, Y::Ground, 1.0, tint) }
    pub fn car(&mut self, x: f32, z: f32, yaw: f32) { let m = *self.rng.pick(&["car_sedan", "car_sedan", "car_pickup", "van"]); let t = *self.rng.pick(&CAR); let j = self.rng.range(-0.05, 0.05); self.put(m, x, z, yaw + j, Y::Tilt, 1.0, t) }
    /// n copies stepping by (dx, dz)
    #[allow(clippy::too_many_arguments)]
    pub fn row(&mut self, m: &str, x: f32, z: f32, dx: f32, dz: f32, n: i32, yaw: f32) { for i in 0..n { self.prop(m, x + dx * i as f32, z + dz * i as f32, yaw) } }
    /// Fence run from a to b with panels of `len`; `gaps` are distances along the run left open.
    pub fn fence(&mut self, m: &str, len: f32, a: (f32, f32), b: (f32, f32), gaps: &[f32]) { let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let d = b - a; let n = (d.length() / len).round() as i32; let u = d.normalize_or(Vec2::X); let yaw = (-u.y).atan2(u.x);
        for i in 0..n { let s = (i as f32 + 0.5) * len; if gaps.iter().any(|g| (g - s).abs() < len * 0.5 + 1.6) { continue } let q = a + u * s; self.put(m, q.x, q.y, yaw, Y::Span, 1.0, WHITE) } }
    /// Gaps in order N, E, S, W; N/S measured from x0, E/W from z0.
    #[allow(clippy::too_many_arguments)]
    pub fn fence_rect(&mut self, m: &str, len: f32, x0: f32, z0: f32, x1: f32, z1: f32, gaps: [&[f32]; 4]) { self.fence(m, len, (x0, z0), (x1, z0), gaps[0]); self.fence(m, len, (x1, z0), (x1, z1), gaps[1]); self.fence(m, len, (x0, z1), (x1, z1), gaps[2]); self.fence(m, len, (x0, z0), (x0, z1), gaps[3]) }
    pub fn loot(&mut self, kind: LootKind, x: f32, z: f32, yaw: f32) { let p = self.w(x, z); self.p.loot.push(LootAt { p, kind, yaw, y: None }) }
    pub fn dock(&mut self, x: f32, z: f32, dir: (f32, f32), len: i32, tee: i32, boats: i32) { let from = self.w(x, z); self.p.docks.push(Dock { from, dir: vec2(dir.0, dir.1), len, tee, boats }) }
}
pub const CAR: [[u8; 3]; 8] = [[214, 84, 62], [63, 122, 168], [236, 226, 206], [226, 168, 62], [92, 138, 98], [112, 118, 128], [70, 96, 130], [180, 196, 200]];
/// Yaw that makes a -Z-fronted object look north / west / south / east.
pub const N: f32 = 0.0;
pub const W: f32 = std::f32::consts::FRAC_PI_2;
pub const S: f32 = std::f32::consts::PI;
pub const E: f32 = -std::f32::consts::FRAC_PI_2;
