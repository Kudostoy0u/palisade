//! Gliders of the wardrobe (docs/WARDROBE.md), one file each. The model of Eaves lives in `crate::wear::eaves`.
//!
//! Every glider is a list of stiff pieces. Each piece is modelled in its place on the OPEN glider and gets one matrix per frame from `Glider::pose`:
//! that is how it unfolds, flaps and flexes. The player's own glider is drawn piece by piece (`Glider::pieces`); everybody else's is the one whole
//! mesh `gear/glider_<name>`. Never both at once.
//!
//! Space: origin between the hands, front -Z, up +Y, metres. The bar and its grips are the ones of `gear/glider`, so hands and poses fit unchanged.
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::math::{lerp, saturate, smoothstep};
use pal_core::*;
pub mod bellcanopy;
pub mod common;
pub mod eaves;
pub mod glasshouse;
pub mod keelwing;
pub mod oddment;
pub mod pleat;
pub mod snowkite;
pub mod tatter;
pub mod vanewheel;

/// What the air and the player do to a glider right now. Any value is safe: `calm` limits them before a glider sees them.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// 0 in the pack, 0.45 both hands hold the bar, 1 open, up to 1.15 as overshoot. From `pal_character::Animator::glide_air`, which owns the curve:
    /// 0.45 at 0.15 s, 1.0 at 0.21 s, 1.12 at 0.27 s, 1.0 from 0.46 s; closing 0.22 s. So below 0.45 everything is a small bundle over the bar, and
    /// all the big cloth fills between 0.45 and 1.0, together with the jerk and the sound.
    pub open: f32,
    /// Seconds, for flutter. Counted by the caller, never read from a clock here.
    pub time: f32,
    /// -1 leaning fully left .. 1 fully right. The whole glider is already tilted by the animator: use it only for flex, sag and rudders.
    pub bank: f32,
    /// 0 none .. 1 full brake (flare). The nose is already lifted by the animator, too.
    pub brake: f32,
    /// Speed through the air, 0 .. 1 of the fastest dive (24 m/s).
    pub speed: f32,
}
impl Flight {
    /// Open and at rest: every pose is the identity.
    pub const REST: Flight = Flight { open: 1.0, time: 0.0, bank: 0.0, brake: 0.0, speed: 0.0 };
    pub fn opening(open: f32) -> Flight { Flight { open, ..Flight::REST } }
    fn calm(self) -> Flight {
        let c = |v: f32, lo: f32, hi: f32, other: f32| if v.is_finite() { v.clamp(lo, hi) } else { other };
        Flight { open: c(self.open, 0.0, 1.15, 1.0), time: c(self.time, 0.0, 1e6, 0.0), bank: c(self.bank, -1.0, 1.0, 0.0), brake: c(self.brake, 0.0, 1.0, 0.0), speed: c(self.speed, 0.0, 1.0, 0.0) }
    }
    /// The part of the opening between `a` and `b`, eased, 0..1, plus the overshoot at the end: pieces that start one after the other look alive.
    pub fn stage(&self, a: f32, b: f32) -> f32 { smoothstep(a, b, self.open) + (self.open - 1.0).max(0.0) }
    /// Flutter, -1..1, `hz` times a second at full speed; `phase` 0..1 makes neighbours differ. Zero at speed 0.
    pub fn flutter(&self, hz: f32, phase: f32) -> f32 { let t = (self.time * hz + phase) * std::f32::consts::TAU; (t.sin() * 0.7 + (t * 1.73 + 1.0).sin() * 0.3) * self.speed }
}

/// One glider design.
pub struct Glider {
    /// Name of the design, as in `gear/glider_<name>` and in the pack `glider_<name>_0`.
    pub name: &'static str,
    /// The whole glider, open: for other players, the menu and the far view.
    pub whole: &'static str,
    /// Mesh names of the stiff pieces, in the order of `build` and `pose`.
    pub pieces: &'static [&'static str],
    /// Unfinished pieces in their open places; same length and order as `pieces`. The baker paints them.
    pub build: fn() -> Vec<Asm>,
    /// Where piece `i` is now, relative to its open place. The identity at `Flight::REST`.
    pub pose: fn(usize, &Flight) -> Mat4,
}
impl Glider {
    /// Name for the player.
    pub fn title(&self) -> &'static str { SHELF.iter().find(|s| s.0 == self.name).map_or(self.name, |s| s.1) }
    /// One sentence for the shelf.
    pub fn line(&self) -> &'static str { SHELF.iter().find(|s| s.0 == self.name).map_or("", |s| s.2) }
    pub fn asm(&self) -> Asm { let mut a = Asm::default(); for p in (self.build)() { a.0.append(&p.0); } a }
    /// Left and right wing tip: the piece that carries it and the point on it, open.
    fn tips(&self) -> [(usize, [f32; 3]); 2] { TIPS.iter().find(|t| t.0 == self.name).map_or([(0, [0.0; 3]); 2], |t| t.1) }
    /// Where the wing tips are now, left and right, in glider space.
    pub fn tips_at(&self, f: &Flight) -> [Vec3; 2] { self.tips().map(|(i, p)| self.at(i, f).transform_point3(Vec3::from(p))) }
    /// Matrix of piece `i` in glider space. Safe for every number and every flight.
    pub fn at(&self, i: usize, f: &Flight) -> Mat4 { let m = (self.pose)(i.min(self.pieces.len() - 1), &f.calm()); if m.is_finite() { m } else { Mat4::IDENTITY } }
}

/// Every design. Only ever add at the end: a player's choice is saved as the place in this list, counted from 1.
pub const ALL: &[&Glider] = &[&keelwing::GLIDER, &tatter::GLIDER, &eaves::GLIDER, &bellcanopy::GLIDER, &vanewheel::GLIDER, &glasshouse::GLIDER, &oddment::GLIDER, &snowkite::GLIDER, &pleat::GLIDER];
/// Wing tips, where the wind draws its streaks. Here and not beside each design, because the packs are keyed by those files. Vanewheel: on the still arms.
const TIPS: [(&str, [(usize, [f32; 3]); 2]); 9] = [
    ("keelwing", [(2, [-1.85, 1.568, -0.32]), (3, [1.85, 1.568, -0.32])]),
    ("tatter", [(0, [-1.827, 1.521, 0.02]), (1, [1.827, 1.521, 0.02])]),
    ("eaves", [(0, [-1.905, 1.798, 0.0]), (0, [1.825, 1.86, 0.012])]),
    ("bellcanopy", [(6, [-1.472, 1.457, -0.539]), (2, [1.472, 1.44, -0.637])]),
    ("vanewheel", [(1, [-1.857, 1.846, -0.145]), (2, [1.857, 1.846, -0.145])]),
    ("glasshouse", [(1, [-1.853, 1.68, -0.688]), (2, [1.853, 1.68, -0.688])]),
    ("oddment", [(0, [-1.785, 2.283, -0.011]), (1, [1.815, 1.993, -0.075])]),
    ("snowkite", [(2, [-1.853, 1.157, 0.372]), (4, [1.853, 1.157, 0.372])]),
    ("pleat", [(3, [-1.836, 1.939, -0.194]), (6, [1.836, 1.939, -0.194])]),
];
/// Name and one sentence for the shelf in the Locker, by `Glider::name`.
const SHELF: [(&str, &str, &str); 9] = [
    ("keelwing", "Keelwing", "A dinghy that ran out of water and kept going."), ("tatter", "Tatter", "What the storm left of the biggest sail on the island."), ("eaves", "Eaves", "Half a roof, all of the slates. Most of them."),
    ("snowkite", "Snowkite", "A survey kite from the heights, frost included."), ("pleat", "Pleat", "Two sails folded by somebody with patience."), ("vanewheel", "Vanewheel", "Two wind pumps, no well."),
    ("glasshouse", "Glasshouse", "Keeps tomatoes warm up to four hundred metres."), ("bellcanopy", "Bellcanopy", "You will be heard before you land."), ("oddment", "Deck Chair", "Folds the wrong way first. Always.")];
/// The design a mesh belongs to, whole or piece. None for `gear/glider`, Eaves and unknown names.
pub fn find(mesh: &str) -> Option<&'static Glider> { ALL.iter().copied().find(|g| g.whole == mesh || g.pieces.contains(&mesh)) }
/// Which glider belongs to which outfit (docs/WARDROBE.md, "Back piece, pickaxe, glider, trail"). The first eight outfits have none of their own there:
/// they get the shape that fits their trade, Datum keeps the stock one. A set may appear here before its glider or outfit is finished.
pub const SETS: [(&str, &str); 29] = [
    ("Fetch", "tatter"), ("Dogwatch", "tatter"), ("Samphire", "glasshouse"), ("Bogle", "glasshouse"), ("Dulse", "glasshouse"), ("Highwater", "keelwing"), ("Strake", "keelwing"), ("Bight", "keelwing"), ("Clinker", "vanewheel"), ("Ballast", "vanewheel"),
    ("Cornice", "snowkite"), ("Trig", "snowkite"), ("Briming", "snowkite"), ("Tenor", "bellcanopy"), ("Davit", "bellcanopy"), ("Cornet", "bellcanopy"), ("Spindrift", "pleat"), ("Gannet", "pleat"), ("Leadline", "pleat"), ("Oddment", "oddment"), ("Sedge", "eaves"), ("Carvel", "eaves"),
    ("Tidewright", "keelwing"), ("Kilnhand", "vanewheel"), ("Weatherglass", "glasshouse"), ("Haywarden", "tatter"), ("Switchline", "bellcanopy"), ("Floe", "snowkite"), ("Brightwork", "pleat")];
/// Outfits that fly their glider in another colouring than the first: colour layer of its pack (`ways` in bake/gliders/mod.rs says how many there are).
pub const WAYS: [(&str, u8); 3] = [("Trig", 1), ("Gannet", 1), ("Leadline", 2)];
pub fn way_of_set(outfit: &str) -> u8 { WAYS.iter().find(|s| s.0.eq_ignore_ascii_case(outfit)).map_or(0, |s| s.1) }
/// Name of the glider that belongs to an outfit; `None` = the stock one.
pub fn of_set(outfit: &str) -> Option<&'static str> { SETS.iter().find(|s| s.0.eq_ignore_ascii_case(outfit)).map(|s| s.1) }

/// True for gliders with painted colours of their own: the player's canvas tint must stay white on them.
pub fn own_colours(mesh: &str) -> bool { find(mesh).is_some() }

/// Mesh of a piece or of the whole glider, plain: shading, textures and the far versions come from the baked pack (`examples/bake_glider.rs`), so that the start of
/// the game stays quick. One build serves all pieces (`tk::kept`, emptied at the end of `register`).
fn piece(mesh: &str) -> Option<MeshData> {
    let g = find(mesh)?; let one = |i: usize| crate::tk::kept(g.pieces[i], || { let mut own = MeshData::default(); for (k, a) in (g.build)().into_iter().enumerate() { let m = grade(a.0, 0.12); if k == i { own = m } else if let Some(n) = g.pieces.get(k) { crate::tk::keep(n, m) } } own });
    if g.whole != mesh { return g.pieces.iter().position(|p| *p == mesh).map(one) } let mut all = MeshData::default(); for i in 0..g.pieces.len() { all.append(&one(i)); } Some(all)
}
/// One level each: the pack brings the others. Eaves is registered by `wear`.
pub fn lods(mesh: &str) -> Option<Vec<(MeshData, f32)>> { if find(mesh)?.name == "eaves" { return None } piece(mesh).map(|m| vec![(m, FAR)]) }
/// Pieces and the finest whole glider are drawn up to `NEAR` metres, the coarsest up to `FAR`. The scene shows pieces up to 28 m.
pub const NEAR: f32 = 34.0; pub const FAR: f32 = 900.0;
/// How far the rig leans forward about the bar when its owner looks steeply down (`k` 0..1): the landing place stays free and the hands stay where they are.
pub fn lean(k: f32) -> Mat4 { Mat4::from_rotation_x(if k.is_finite() { -0.34 * k.clamp(0.0, 1.0) } else { 0.0 }) }
macro_rules! entry { ($m:expr) => { { fn f() -> Built { (piece($m).unwrap_or_default(), vec![]) } ($m, f as fn() -> Built) } } }
pub fn list() -> Vec<Entry> { let mut v: Vec<Entry> = vec![]; v.extend(keelwing::entries()); v.extend(tatter::entries()); v.extend(bellcanopy::entries()); v.extend(vanewheel::entries()); v.extend(glasshouse::entries()); v.extend(oddment::entries()); v.extend(snowkite::entries()); v.extend(pleat::entries()); v }
pub(crate) use entry;

#[cfg(test)]
mod tests {
    use super::*;
    /// How much room each one takes folded: printed for lobby and locker. No piece may lie far from the bar then.
    #[test]
    fn folded_it_is_small() {
        for g in ALL { let f = Flight { open: 0.42, ..Flight::REST }; let mut m = MeshData::default(); for (i, a) in (g.build)().into_iter().enumerate() { m.append(&a.0.transform(g.at(i, &f))); } let (lo, hi) = m.bounds(); let s = hi - lo;
            println!("FOLDED {}: {:.2} wide, {:.2} high, {:.2} long, from {lo:.2} to {hi:.2}", g.name, s.x, s.y, s.z); assert!(s.max_element() < 1.0, "{} folded: {s}", g.name) }
    }
    #[test]
    fn tips_are_the_ends_of_the_wings() {
        for g in ALL {
            // against the whole glider: the tips of Vanewheel hang on the still arms, at the edge of the wheels that turn on them
            let all = g.asm().0; assert!(TIPS.iter().any(|t| t.0 == g.name), "{} has no tips", g.name); for ((i, p), side) in g.tips().map(|(i, p)| (i, Vec3::from(p))).into_iter().zip([-1.0f32, 1.0]) { let end = all.verts.iter().map(|v| v.p().x * side).fold(f32::MIN, f32::max); let near = all.verts.iter().map(|v| v.p().distance(p)).fold(f32::MAX, f32::min);
                assert!(i < g.pieces.len() && (end - p.x * side).abs() < 0.08 && near < 0.08, "{} piece {i}: the wing ends at {end}, the tip is at {p}, {near} from the mesh", g.name) }
            for x in [0.0, 0.5, 1.0, f32::NAN] { assert!(g.tips_at(&Flight { open: x, time: x, bank: x, brake: x, speed: x }).iter().all(|p| p.is_finite() && p.length() < 4.0), "{} tips at {x}", g.name) }
        }
    }
    /// What the gliders add to the start of the game. Printed, not judged: a busy machine is slow.
    #[test]
    fn cost_at_the_start() {
        let t = std::time::Instant::now(); let mut n = 0; for (name, _) in list().iter().filter(|e| find(e.0).is_some_and(|g| g.name != "eaves")) { let l = lods(name).unwrap_or_default(); assert!(l.len() == 1 && l[0].0.tris() > 0, "{name} is empty"); n += 1 }
        println!("start: {n} meshes in {:.3} s on one core", t.elapsed().as_secs_f32()); assert!(n > 60);
    }
    #[test]
    fn gliders_keep_the_rules() {
        for g in ALL {
            let built = (g.build)(); assert_eq!(built.len(), g.pieces.len(), "{}", g.name); let m = g.asm().0; let bad = m.verts.iter().position(|v| !v.p().is_finite() || !v.n().is_finite()); assert!(bad.is_none(), "{}: vertex {bad:?} is not a number (powf of a tiny negative cosine?)", g.name); let (lo, hi) = m.bounds(); println!("{} {} tris in {} pieces, {lo:?} {hi:?}", g.name, m.tris(), built.len());
            assert!((3_000..=15_000).contains(&m.tris()), "{}: {} triangles", g.name, m.tris()); let wide = if g.name == "eaves" { 1.92 } else { 1.862 }; /* the gutter of Eaves reaches 4 cm further, as its own test allows */ assert!(lo.x >= -wide && hi.x <= 1.862, "{}: half span {lo:?} {hi:?}", g.name);
            assert!(m.verts.iter().filter(|v| (0.115..=0.255).contains(&v.p().x.abs()) && v.p().y.abs() < 0.03 && v.p().z.abs() < 0.03).count() > 40, "{}: no grips", g.name);
            for i in 0..g.pieces.len() { assert!(g.pieces[..i].contains(&g.pieces[i]) || g.at(i, &Flight::REST).abs_diff_eq(Mat4::IDENTITY, 1e-4), "{} piece {i} does not rest in its place: {:?}", g.name, g.at(i, &Flight::REST));
                for x in [-9.0, 0.0, 0.3, 1.0, 9.0, f32::NAN, f32::INFINITY] { let f = Flight { open: x, time: x, bank: x, brake: x, speed: x }; let q = g.at(i, &f); assert!(q.is_finite() && q.determinant() > 1e-9, "{} piece {i} at {x}: turned inside out or flat", g.name) } }
            let names: std::collections::HashSet<_> = g.pieces.iter().chain([&g.whole]).collect(); assert!(names.len() == g.pieces.len() + 1 || g.name == "eaves"); assert!(g.title() != g.name && !g.line().is_empty(), "{}: no name for the shelf", g.name); for n in names { assert!(n.starts_with(&format!("gear/glider_{}", g.name)) && crate::entries().iter().any(|e| e.0 == *n), "{n} is not registered") }
        }
        assert!(!own_colours("gear/glider") && !own_colours("") && Flight::REST.flutter(3.0, 0.2) == 0.0);
    }
}
