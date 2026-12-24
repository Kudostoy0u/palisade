//! What the air carries, place by place: read once from the trees that really stand there, the ground under them and the kilns that burn.
//! Everything that drifts asks at its own position, not at the camera's, so two regions mix across their border and nothing switches at once.
use crate::{sim::*, *};
use pal_core::{math::{saturate, smoothstep}, world::{WorldData, WORLD_HALF}};
use std::f32::consts::TAU;

const CELL: f32 = 16.0; const N: usize = (WORLD_HALF * 2.0 / CELL) as usize;
/// kinds of leaf, then needles, snow, meadow, ash
const LEAVES: usize = 6; const NEEDLE: usize = 6; const SNOW: usize = 7; const MEADOW: usize = 8; const ASH: usize = 9; const K: usize = 10;
/// this many trees in a cell make a full wood
const FULL: f32 = 3.5;
/// leaf colours, taken from the crowns in pal_props::nature_tree: oak, green maple, golden maple, red maple, birch, poplar
const HUES: [[u32; 3]; LEAVES] = [[0x5C8A24, 0x7C9A1E, 0x93A024], [0x8C9A20, 0xA08A1E, 0xC8A826], [0xDE9230, 0xFCCE5C, 0xE87434], [0xDE6030, 0xB8443A, 0xFCA44C], [0xB8BB21, 0xE6C149, 0xF0DA55], [0x669870, 0x88AA68, 0xB4CC92]];

/// Which leaves, needles, snow, seeds and ash are in the air of each part of the island. Build it once per world and hand it to `Fx::set_drift`.
pub struct DriftMap { cells: Vec<[u8; K]> }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Mix { v: [f32; K] }
impl Mix {
    pub(crate) fn leaves(&self) -> f32 { self.v[..LEAVES].iter().sum::<f32>().min(1.0) }
    pub(crate) fn needles(&self) -> f32 { self.v[NEEDLE] } pub(crate) fn snow(&self) -> f32 { self.v[SNOW] } pub(crate) fn meadow(&self) -> f32 { self.v[MEADOW] } pub(crate) fn ash(&self) -> f32 { self.v[ASH] }
    /// How much of the ground is covered by living green or litter, so that a blast finds no dust.
    pub(crate) fn green(&self) -> f32 { ((self.v[MEADOW] + self.leaves() + self.needles() * 0.6) * (1.0 - self.snow())).clamp(0.0, 1.0) }
    /// The kind of leaf for a random number 0..1, each as often as its trees.
    fn pick(&self, u: f32) -> usize { let mut left = u * self.v[..LEAVES].iter().sum::<f32>(); for i in 0..LEAVES { left -= self.v[i]; if left <= 0.0 && self.v[i] > 0.0 { return i } } 0 }
    /// Without a map: a guess from the hints about the camera's surroundings. Snow lets no leaf fly.
    pub(crate) fn of(b: Biome) -> Mix { let mut v = [0.0; K]; let green = b.forest * (1.0 - b.snow); v[0] = green * (1.0 - b.autumn); v[2] = green * b.autumn; v[NEEDLE] = b.forest * b.snow; v[SNOW] = b.snow; v[MEADOW] = b.meadow * (1.0 - b.snow); Mix { v } }
}
/// Which kind of litter a plant drops. `None`: palms, dead trees, everything that is no tree.
fn litter(mesh: &str) -> Option<usize> {
    let n = mesh.strip_prefix("nature/")?;
    if n.starts_with("pine") || n.starts_with("larch") { Some(NEEDLE) } else if n.contains("snow") { None } else if n.starts_with("oak") { Some(0) } else if n == "maple_b" || n == "maple_young" { Some(2) } else if n == "maple_old" { Some(3) } else if n.starts_with("maple") { Some(1) } else if n.starts_with("birch") { Some(4) } else if n.starts_with("poplar") { Some(5) } else { None }
}
/// The four cells around a point and their shares. Outside the island everything clamps to its edge.
fn around(x: f32, z: f32) -> [(usize, f32); 4] {
    let f = |v: f32| { let g = ((v + WORLD_HALF) / CELL - 0.5).clamp(0.0, N as f32 - 1.001); (g as usize, g.fract()) }; let ((i, u), (j, w)) = (f(x), f(z));
    [(j * N + i, (1.0 - u) * (1.0 - w)), (j * N + i + 1, u * (1.0 - w)), ((j + 1) * N + i, (1.0 - u) * w), ((j + 1) * N + i + 1, u * w)]
}
impl DriftMap {
    pub fn new(reg: &MeshRegistry, world: &WorldData) -> DriftMap {
        let kind: Vec<Option<usize>> = reg.meshes.iter().map(|m| litter(&m.name)).collect(); let mut c = vec![[0.0f32; K]; N * N];
        for o in &world.objects { let Some(&Some(k)) = kind.get(o.mesh.0 as usize) else { continue }; if !ok(o.pos) { continue } for (i, w) in around(o.pos.x, o.pos.z) { c[i][k] += w / FULL } }
        // the ground: snow and meadow as shares of the painted layers
        let t = &world.terrain; let hf = &t.hf; let mut n = vec![0u32; N * N]; let mut g = vec![[0.0f32; 2]; N * N];
        for j in (0..hf.n).step_by(2) { for i in (0..hf.n).step_by(2) { let k = j * hf.n + i; let p = hf.origin + vec2(i as f32, j as f32) * hf.spacing; let at = |v: f32| (((v + WORLD_HALF) / CELL) as usize).min(N - 1); let q = at(p.y) * N + at(p.x);
            if let (Some(a), Some(b)) = (t.splat_a.get(k), t.splat_b.get(k)) { g[q][0] += b[1] as f32 / 255.0; g[q][1] += a[1] as f32 / 255.0; n[q] += 1 } } }
        // the charcoal kilns of Emberside smoke all day, and the wind carries their ash over the northern hills
        let kilns: Vec<(Vec2, f32)> = world.pois.iter().filter(|p| p.name.eq_ignore_ascii_case("Emberside")).map(|p| (p.pos, p.radius)).collect();
        let cells = c.iter_mut().enumerate().map(|(q, v)| {
            let k = 1.0 / n[q].max(1) as f32; let snow = saturate(smoothstep(0.12, 0.6, g[q][0] * k)); v[SNOW] = snow; v[MEADOW] = saturate(g[q][1] * k * 1.4) * (1.0 - snow);
            // broad leaves lie under the snow, and a crowded cell is no more than a full wood
            let sum: f32 = v[..LEAVES].iter().sum(); let s = (1.0 - snow) * (1.0 - snow) / sum.max(1.0); for x in &mut v[..LEAVES] { *x *= s } v[NEEDLE] = v[NEEDLE].min(1.0);
            let at = (vec2((q % N) as f32, (q / N) as f32) + 0.5) * CELL - WORLD_HALF; v[ASH] = kilns.iter().map(|(p, r)| 1.0 - smoothstep(r + 40.0, r + 260.0, at.distance(*p))).fold(0.0, f32::max);
            v.map(|x| (saturate(x) * 255.0 + 0.5) as u8)
        }).collect(); DriftMap { cells }
    }
    pub(crate) fn at(&self, x: f32, z: f32) -> Mix { let mut v = [0.0; K]; for (i, w) in around(x, z) { if let Some(c) = self.cells.get(i) { for (v, c) in v.iter_mut().zip(c) { *v += *c as f32 * w / 255.0 } } } Mix { v } }
}
impl Fx {
    /// One piece out of a crown at this place: sprite, colour, size against a leaf. Without a map it is a green leaf.
    pub(crate) fn litter_of(&mut self, p: Vec3) -> (u32, Vec3, f32) {
        let m = self.drift.as_ref().map(|d| d.at(p.x, p.z)); let leaf = if self.rng.chance(0.5) { spr::LEAF_A } else { spr::LEAF_B }; let Some(m) = m.filter(|m| m.leaves() + m.needles() + m.snow() > 0.02) else { return (leaf, hex(*self.rng.pick(&[0x7DB23E, 0x92BE46, 0xA6C94E]), 1.0), 1.0) };
        let (l, n, s) = (m.leaves(), m.needles(), m.snow() * 0.8); let u = self.r(0.0, l + n + s); if u < s { return (spr::SNOW_CLUMP, Vec3::ONE, 1.1) } if u < s + n { return (spr::GRASS_BIT, hex(*self.rng.pick(&[0x2F6B48, 0x3F7F4E, 0x4A8A58]), 1.0), 0.6) }
        let w = self.r(0.0, 1.0); let k = m.pick(w); (if k < 4 { spr::LEAF_A } else { spr::LEAF_B }, hex(*self.rng.pick(&HUES[k]), 1.0), if k < 4 { 1.0 } else { 0.8 })
    }
    /// Ties leaves, needles, snow, seeds and ash to the places they belong to. Call it once after the world is made; without it `set_biome` gives a rough guess.
    pub fn set_drift(&mut self, m: Option<DriftMap>) { self.drift = m }
    pub(crate) fn mix_at(&self, q: Vec3, b: Biome) -> Mix { self.drift.as_ref().map_or_else(|| Mix::of(b), |d| d.at(q.x, q.z)) }
    /// Leaves, needles, seeds, snow and ash. `calm` 0..1 by height over the ground and weather, `low` the same without weather.
    pub(crate) fn drifting(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, open: &dyn Fn(Vec3, Vec3) -> bool, calm: f32, low: f32, b: Biome) {
        for _ in 0..self.amb.tick(1, dt * 11.0 * calm) { let q = self.around(20.0); let m = self.mix_at(q, b); if !self.rng.chance(m.leaves()) { continue } let y = ground(q.x, q.z); if y < -0.05 { continue }
            let h = self.r(2.0, 6.0); let at = vec3(q.x, y + h, q.z); if !self.outdoors(at, self.wind * 0.95 - Vec3::Y * 0.94, (h / 0.94 - 0.1).min(7.0), open) { continue }
            let u = self.r(0.0, 1.0); let k = m.pick(u); let c = hex(*self.rng.pick(&HUES[k]), 1.0); let z = self.r(0.1, 0.18) * if k >= 4 { 0.75 } else { 1.0 };
            let s = Spawn { pos: at, vel: self.wind, size: (z, z), life: 7.0, col: (c, c), sprite: if k < 4 { spr::LEAF_A } else { spr::LEAF_B }, rot: self.r(0.0, TAU), spin: self.r(-2.6, 2.6), lit: 1.0, fade: (0.08, 0.85), drag: 1.8, accel: -1.7, wind: 0.9, swirl: 0.9, soft: 0.0, hit: Hit::Bounce(0.0), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.amb.tick(13, dt * 6.0 * calm) { let q = self.around(14.0); let m = self.mix_at(q, b); if !self.rng.chance(m.needles()) { continue } let y = ground(q.x, q.z); if y < -0.05 { continue }
            let h = self.r(1.5, 5.0); let at = vec3(q.x, y + h, q.z); if !self.outdoors(at, self.wind * 0.6 - Vec3::Y * 1.3, (h / 1.3 - 0.1).min(4.5), open) { continue }
            let c = hex(*self.rng.pick(&[0x2F6B48, 0x3F7F4E, 0x8A6B3A]), 1.0); let z = self.r(0.07, 0.12); let s = Spawn { pos: at, vel: self.wind * 0.6 - Vec3::Y * 0.6, size: (z, z), life: 4.5, col: (c, c), sprite: spr::GRASS_BIT, rot: self.r(0.0, TAU), spin: self.r(-5.0, 5.0), lit: 1.0, fade: (0.1, 0.85), drag: 1.5, accel: -2.0, wind: 0.6, swirl: 0.3, soft: 0.0, hit: Hit::Bounce(0.0), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.amb.tick(2, dt * 4.0 * calm) { let q = self.around(16.0); let m = self.mix_at(q, b); if !self.rng.chance(m.meadow()) { continue } let y = ground(q.x, q.z); if y < -0.05 { continue }
            let h = self.r(0.5, 2.4); let at = vec3(q.x, y + h, q.z); if !self.outdoors(at, self.wind * 0.9 + Vec3::Y * 0.05, 8.0, open) { continue }
            let z = self.r(0.05, 0.085); let s = Spawn { pos: at, vel: self.wind * 0.6 + Vec3::Y * 0.3, size: (z, z), life: 8.0, col: (Vec3::ONE * 1.1, Vec3::ONE * 1.1), sprite: spr::SEED, rot: self.r(-0.4, 0.4), spin: self.r(-0.3, 0.3), lit: 1.0, fade: (0.12, 0.8), drag: 1.2, accel: 0.06, wind: 0.8, swirl: 0.45, soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.amb.tick(3, dt * 105.0 * low) { let q = self.around(17.0); let m = self.mix_at(q, b); if !self.rng.chance(m.snow()) { continue } let y = ground(q.x, q.z).max(self.cam.pos.y - 6.0);
            let h = self.r(0.5, 9.0); let at = vec3(q.x, y + h, q.z); if !self.outdoors(at, self.wind * 0.9 - Vec3::Y * 1.2, (h / 1.2 - 0.1).clamp(0.0, 4.5), open) { continue }
            let z = self.r(0.05, 0.12); let s = Spawn { pos: at, vel: self.wind - Vec3::Y * 1.2, size: (z, z), life: 4.5, col: (Vec3::ONE * 1.15, Vec3::ONE * 1.15), alpha: 0.9, sprite: if z > 0.07 { spr::SNOWFLAKE } else { spr::GLOW_CORE }, spin: self.r(-1.5, 1.5), lit: 1.0, fade: (0.12, 0.85), drag: 1.0, accel: -1.25, wind: 0.9, swirl: 0.7, soft: 0.0, hit: Hit::Die, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        // flakes of ash: they tumble, hang and sink, paler than the ground they come from
        for _ in 0..self.amb.tick(14, dt * 14.0 * calm) { let q = self.around(17.0); let m = self.mix_at(q, b); if !self.rng.chance(m.ash()) { continue } let y = ground(q.x, q.z); if y < -0.05 { continue }
            let h = self.r(1.0, 6.0); let at = vec3(q.x, y + h, q.z); if !self.outdoors(at, self.wind * 0.9 - Vec3::Y * 0.4, (h / 0.4 - 0.1).min(7.0), open) { continue }
            let c = hex(*self.rng.pick(&[0xB9B4B0, 0x8E8886, 0x5E5A5C]), 1.0); let z = self.r(0.045, 0.09); let s = Spawn { pos: at, vel: self.wind * 0.8, size: (z, z), life: 7.0, col: (c, c), alpha: 0.9, sprite: spr::STONE_CHIP, rot: self.r(0.0, TAU), spin: self.r(-3.0, 3.0), lit: 1.0, fade: (0.12, 0.8), drag: 1.6, accel: -0.65, wind: 0.9, swirl: 0.7, soft: 0.0, hit: Hit::Die, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn each_tree_drops_its_own() {
        assert_eq!([litter("nature/oak_b"), litter("nature/oak_snow_a"), litter("nature/pine_snow_b"), litter("nature/maple_b"), litter("nature/maple_a"), litter("nature/palm_a"), litter("props/oak_table")], [Some(0), None, Some(NEEDLE), Some(2), Some(1), None, None]);
        let snowy = Mix::of(Biome { forest: 1.0, meadow: 0.5, snow: 1.0, autumn: 0.5 }); assert!(snowy.leaves() == 0.0 && snowy.meadow() == 0.0 && snowy.needles() > 0.0 && snowy.snow() == 1.0);
    }
    #[test] fn borders_mix_over_twenty_metres() {
        // west of x = 0 snow, east of it oak wood
        let cells = (0..N * N).map(|q| { let mut c = [0u8; K]; if q % N < N / 2 { c[SNOW] = 255 } else { c[0] = 255 } c }).collect(); let d = DriftMap { cells }; let mut last = 1.1; let (mut a, mut b) = (f32::NAN, f32::NAN);
        for i in -60..=60 { let x = i as f32 * 0.5; let m = d.at(x, 3.0); assert!((m.snow() + m.leaves() - 1.0).abs() < 0.01 && m.snow() <= last + 1e-4); if last > 0.95 && m.snow() <= 0.95 { a = x } if last > 0.05 && m.snow() <= 0.05 { b = x } last = m.snow() }
        assert!((10.0..26.0).contains(&(b - a)), "border {} m", b - a); for p in [-5000.0, 5000.0] { let m = d.at(p, p); assert!(m.snow() <= 1.0 && m.leaves() <= 1.0) }
    }
}
