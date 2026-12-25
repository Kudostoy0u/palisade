//! Gliders made of pieces (`pal_gear::gliders`). Close by they unfold, flex and flutter piece by piece; far away each is one mesh that springs open.
//! The stock glider is cloth and lives in `pal_cloth::canopy`. Off switch: `GLIDERS`, or `PALISADE_GLIDERS=0` for one run; then everybody flies the stock one.
use pal_core::{math::{lerp, smoothstep}, scene::*, *};
use pal_gear::gliders::{self, Flight, Glider};

/// Gliders of the wardrobe in the game.
pub const GLIDERS: bool = true;
const SWITCH: &str = "PALISADE_GLIDERS";

struct Wing { glider: &'static Glider, whole: MeshId, pieces: Vec<MeshId> }
/// Every glider whose meshes are all there, in the order of `gliders::ALL`, and which one each outfit flies; looked up once.
pub struct Wings { all: Vec<Option<Wing>>, worn: Vec<Option<usize>>, ways: Vec<u8> }
/// A glider and its colouring (colour layer of its pack).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pick { glider: usize, way: u8 }
impl Pick {
    /// As in `Wear::glider` and for `Audio::glider`: 1 = the first design; 0 is the stock one.
    pub fn number(self) -> u8 { self.glider as u8 + 1 }
}
/// What one flier's glider needs from frame to frame.
#[derive(Default)]
pub struct Trail { prev: Vec<Mat4>, near: bool, which: usize, lean: f32, unfold: Unfold }
/// How far the shape itself is open. The animator's curve is made for a canopy that cracks open within 0.06 s of the pull; ribs, wheels and roofs need time to be seen.
/// So this follows the animator until the hands have the bar, then opens in its own time: it stands 0.41 s later, cracks a little past it and rests 0.2 s after that.
#[derive(Default)]
struct Unfold { open: f32, last: f32, stood: f32 }
/// The bar is in the hands (`CATCH` in pal_character), opening per second from there, how far it cracks past open and for how long.
const HELD: f32 = 0.45; const PACE: f32 = 1.35; const CRACK: (f32, f32) = (0.12, 0.20);
impl Unfold {
    /// `now` = `GliderAir::open` of this picture. Somebody who is seen for the first time in full flight has his glider open.
    fn step(&mut self, now: f32, dt: f32) -> f32 {
        let folding = now < self.last && now < 1.0; let first = self.last <= 0.0 && now >= 1.0; self.last = now;
        if first { self.open = 1.0; self.stood = CRACK.1 } else if folding { self.open = self.open.min(now); self.stood = CRACK.1 } else if now <= HELD { self.open = now; self.stood = 0.0 }
        else if self.open < 1.0 { self.open = (self.open.max(HELD) + PACE * dt.max(0.0)).min(1.0) } else { self.stood += dt.max(0.0) }
        self.open + CRACK.0 * (std::f32::consts::PI * (self.stood / CRACK.1).clamp(0.0, 1.0)).sin() * (self.open >= 1.0) as u8 as f32
    }
}
/// State of the air for one flier: `open`, `bank` and `brake` from `Animator::glide_air`, forward speed in m/s, `lean` 0..1 when its owner looks steeply down, seconds.
#[derive(Clone, Copy)]
pub struct Air { pub open: f32, pub bank: f32, pub brake: f32, pub speed: f32, pub lean: f32, pub time: f32, pub dt: f32 }
/// Who flies: the choice from the locker (`Wear::glider`), the outfit, the number of a bot, and whether the player has put a canvas of his own on the stock glider.
#[derive(Clone, Copy, Default)]
pub struct Flier { pub choice: Option<u8>, pub outfit: u8, pub bot: Option<u32>, pub canvas: bool }

/// Place in `gliders::ALL`; `None` = the stock glider. A choice counts before everything; bots fly anything, by their number, so that the sky of a drop is colourful;
/// a canvas that somebody earned is only seen on the stock glider and so counts before the outfit's.
fn pick(f: Flier, worn: Option<usize>, count: usize) -> Option<usize> {
    match (f.choice, f.bot) {
        (Some(n), _) => (n as usize).checked_sub(1).filter(|k| *k < count),
        (None, Some(id)) => { let mix = (id.wrapping_mul(37).wrapping_add(f.outfit as u32 * 11)).wrapping_mul(0x9E37_79B1) >> 16; Some(mix as usize % (count + 1)).filter(|k| *k < count) }
        (None, None) if f.canvas => None, (None, None) => worn,
    }
}
/// How far the rig leans when the camera looks along `fwd`: from 40 degrees down on, all of it at 60.
pub fn steep(fwd: Vec3) -> f32 { smoothstep(0.64, 0.87, -fwd.y) }

impl Wings {
    pub fn new(r: &MeshRegistry) -> Wings {
        if !GLIDERS || std::env::var_os(SWITCH).is_some_and(|v| v == "0") { return Wings { all: vec![], worn: vec![], ways: vec![] } }
        let wing = |g: &&'static Glider| { let pieces: Vec<MeshId> = g.pieces.iter().filter_map(|p| r.get(p)).collect(); (pieces.len() == g.pieces.len()).then_some(Wing { glider: *g, whole: r.get(g.whole)?, pieces }) };
        let place = |outfit: &&str| gliders::of_set(outfit).and_then(|n| gliders::ALL.iter().position(|g| g.name == n));
        Wings { all: gliders::ALL.iter().map(wing).collect(), worn: pal_character::OUTFIT_NAMES.iter().map(place).collect(), ways: pal_character::OUTFIT_NAMES.iter().map(|o| gliders::way_of_set(o)).collect() }
    }
    /// The glider that somebody flies; `None` = the stock one, also when the meshes of his own are missing.
    /// The glider of his own outfit comes in the colours of the outfit, every other in its first.
    pub fn of(&self, f: Flier) -> Option<Pick> {
        let own = self.worn.get(f.outfit as usize).copied().flatten(); let glider = pick(f, own, self.all.len()).filter(|k| self.all.get(*k).is_some_and(|w| w.is_some()))?;
        Some(Pick { glider, way: if own == Some(glider) { self.ways.get(f.outfit as usize).copied().unwrap_or(0) } else { 0 } })
    }
    /// Draws glider `which` at `x` (grip point between the hands) and tells where its wing tips are in the world, left and right. `near`: piece by piece.
    /// Call it while `air.open` is above 0.
    pub fn submit(&self, which: Pick, near: bool, x: Mat4, air: Air, t: &mut Trail, out: &mut FrameScene) -> Option<[Vec3; 2]> {
        let air = Air { open: t.unfold.step(air.open, air.dt), ..air }; self.draw(which, near, x, air, t, out)
    }
    /// For lobby, locker and shop: the glider of `who` at `x`, piece by piece, exactly as far open as `air.open` says: 0.42 = folded, 1 = open. `x` is the point between the
    /// hands on the bar; the open wing stands 1.1 to 2.3 m above it, folded it lies round (0, 0.3, 0). `false` = he flies the stock one, nothing was drawn.
    pub fn show(&self, who: Flier, x: Mat4, air: Air, t: &mut Trail, out: &mut FrameScene) -> bool { self.of(who).is_some_and(|k| self.draw(k, true, x, air, t, out).is_some()) }
    fn draw(&self, Pick { glider: which, way }: Pick, near: bool, x: Mat4, air: Air, t: &mut Trail, out: &mut FrameScene) -> Option<[Vec3; 2]> {
        let Some(Some(w)) = self.all.get(which) else { return None };
        t.lean += (air.lean - t.lean) * (1.0 - (-7.0 * air.dt.max(0.0)).exp()); let x = x * gliders::lean(t.lean);
        if t.near != near || t.which != which { t.prev.clear(); t.near = near; t.which = which }
        let mut add = |k: usize, mesh: MeshId, m: Mat4| { let mut i = Instance::new(m); i.fx.y = -(way as f32); if let Some(p) = t.prev.get_mut(k) { i.prev = *p; *p = m } else { t.prev.push(m) } out.instances.push((mesh, i)) };
        let f = Flight { open: air.open, time: air.time, bank: air.bank, brake: air.brake, speed: (air.speed / 24.0).clamp(0.0, 1.0) };
        if near { for (k, id) in w.pieces.iter().enumerate() { add(k, *id, x * w.glider.at(k, &f)) } }
        else { let k = smoothstep(0.42, 0.95, air.open); add(0, w.whole, x * Mat4::from_scale(vec3(lerp(0.15, 1.0, k), lerp(0.40, 1.0, k), lerp(0.25, 1.0, k)))) }
        Some(w.glider.tips_at(&f).map(|p| x.transform_point3(p)))
    }
}
impl Trail { /// The glider is put away: the next one starts without a past.
    pub fn end(&mut self) { self.prev.clear(); self.lean = 0.0; self.unfold = Unfold::default() } }

#[cfg(test)]
mod tests {
    use super::*;
    /// The animator's curve at 60 pictures a second: nothing jumps, the shape takes its time, and folding away is not held up.
    #[test]
    fn the_shape_opens_in_its_own_time() {
        let curve = |t: f32| { let p = [(0.0, 0.0), (0.15, 0.45), (0.21, 1.0), (0.27, 1.12), (0.46, 1.0), (9.0, 1.0f32)]; let i = p.windows(2).position(|w| t < w[1].0).unwrap_or(4); lerp(p[i].1, p[i + 1].1, (t - p[i].0) / (p[i + 1].0 - p[i].0)) };
        let mut u = Unfold::default(); let mut stands = 0.0; let mut before = 0.0; let mut top = 0.0f32;
        for k in 0..90 { let t = k as f32 / 60.0; let o = u.step(curve(t), 1.0 / 60.0); assert!((o - before).abs() < 0.08, "jumps at {t}: {before} {o}"); if stands == 0.0 && o >= 1.0 { stands = t } top = top.max(o); before = o }
        assert!((0.50..0.65).contains(&stands), "stands at {stands}"); assert!((1.08..=1.13).contains(&top) && before == 1.0, "{top} {before}");
        assert!(u.step(0.5, 1.0 / 60.0) <= 0.5 && Unfold::default().step(1.0, 0.1) == 1.0);
    }
    #[test]
    fn a_choice_counts_before_the_outfit_and_bots_fly_them_all() {
        let n = gliders::ALL.len(); let me = Flier { outfit: 1, ..Flier::default() };
        assert_eq!(pick(me, Some(3), n), Some(3)); assert_eq!(pick(me, None, n), None); assert_eq!(pick(Flier { canvas: true, ..me }, Some(3), n), None);
        assert_eq!(pick(Flier { choice: Some(0), ..me }, Some(3), n), None); assert_eq!(pick(Flier { choice: Some(1), canvas: true, ..me }, Some(3), n), Some(0)); assert_eq!(pick(Flier { choice: Some(200), ..me }, Some(3), n), None);
        let seen: std::collections::BTreeSet<_> = (0..99).map(|id| pick(Flier { bot: Some(id), outfit: (id % 5) as u8, ..Flier::default() }, None, n)).collect(); assert_eq!(seen.len(), n + 1, "{seen:?}");
        assert_eq!(pick(Flier { bot: Some(4), ..me }, None, 0), None); assert!(steep(vec3(0.0, -0.5, -0.86)) == 0.0 && steep(-Vec3::Y) == 1.0);
    }
}
