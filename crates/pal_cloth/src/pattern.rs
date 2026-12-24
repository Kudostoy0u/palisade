//! Authoring: a garment is one or more panels, each a grid of nodes cut from a flat pattern and hung on the body.
use crate::fabric::Fabric;
use glam::*;
use std::sync::Arc;

/// Joints a point follows, weights summing to 1. Same rule as skinning, four at most.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Follow(pub [(u8, f32); 4]);
/// Joint number for `Follow`: the chest without the twist of each stride. It takes over posture and turns within about half a second.
pub const STEADY: usize = 254;
impl Follow {
    pub fn one(j: usize) -> Follow { Follow([(j as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]) }
    pub fn mix(a: usize, b: usize, t: f32) -> Follow { let t = t.clamp(0.0, 1.0); Follow([(a as u8, 1.0 - t), (b as u8, t), (0, 0.0), (0, 0.0)]) }
}
/// One simulated point.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// where it hangs before the first settling, model space, bind pose
    pub pose: Vec3, /// away from the body, model space, bind pose
    pub out: Vec3,
    pub follow: Follow, /// sewn to the body: goes exactly where `follow` says
    pub pin: bool,
    /// how far it may sink behind its hanging place, metres. Keeps cloth on its own side of the body whatever happens
    pub back: f32,
    /// how far it may lift off its hanging place, metres; `f32::MAX` = free. For cloth that runs under a strap or a pack
    pub front: f32,
    /// how far it may wander sideways before it is drawn back, metres; keeps a free edge from folding over
    pub side: f32,
    /// 0 sheltered by the body .. 1 in the open air
    pub open: f32,
}
/// Flat pattern as a function of (u, v) in 0..1: u runs along the pinned edge, v away from it. Metres. This decides every rest length and all UVs.
/// Keep it near the place where the cloth is worn: the renderer culls by the pattern's bounds.
pub type Pattern = Arc<dyn Fn(f32, f32) -> Vec3 + Send + Sync>;
/// `cols` and `rows` must be odd (every second node drives the reduced simulation); v = 0 is the first row.
#[derive(Clone)]
pub struct Panel { pub cols: usize, pub rows: usize, pub cut: Pattern, pub nodes: Vec<Node> }
impl Panel {
    pub fn new(cols: usize, rows: usize, cut: Pattern, f: impl Fn(f32, f32) -> Node) -> Panel {
        let (cols, rows) = (cols.max(3) | 1, rows.max(3) | 1);
        let nodes = (0..cols * rows).map(|k| f((k % cols) as f32 / (cols - 1) as f32, (k / cols) as f32 / (rows - 1) as f32)).collect(); Panel { cols, rows, cut, nodes }
    }
    pub fn at(&self, k: usize) -> (f32, f32) { ((k % self.cols) as f32 / (self.cols - 1) as f32, (k / self.cols) as f32 / (self.rows - 1) as f32) }
}
/// A circle-sector pattern: top edge `top` metres long, hem `hem` metres long, `len(u)` metres from top to hem. Hem wider than the body makes the folds.
pub fn sector(top: f32, hem: f32, longest: f32, centre: Vec3, len: impl Fn(f32) -> f32 + Send + Sync + 'static) -> Pattern {
    let ang = ((hem - top) / longest.max(0.05)).max(0.02); let r0 = top / ang;
    Arc::new(move |u, v| { let a = (u - 0.5) * ang; let r = r0 + len(u) * v; centre + vec3(a.sin() * r, r0 - a.cos() * r, 0.0) })
}
/// A plain rectangle, pinned along its top edge.
pub fn sheet(w: f32, h: f32, centre: Vec3) -> Pattern { Arc::new(move |u, v| centre + vec3((u - 0.5) * w, -v * h, 0.0)) }

/// Everything the simulation needs to know about one garment. At most 255 nodes over all panels.
#[derive(Clone)]
pub struct Cloth {
    /// mesh name in the registry
    pub name: String, pub fabric: Fabric, pub panels: Vec<Panel>,
    /// drawing order on the body: a garment never passes through the ones listed before it with a lower layer
    pub layer: u8,
    /// joints whose colliders it meets; `!0` = all
    pub touch: u64,
    /// inflation along the outward normal per m/s of airspeed squared, N/m2 (canopies)
    pub lift: f32,
    /// closed round the legs: they push it as one shape, so it never falls between them
    pub web: bool,
}
/// Something stiff worn over the cloth, on the back: a strip from `a` to `b` in bind-pose x and y, `half` metres to each side, its inner face at
/// depth `za`..`zb`. Turn it into `Node::front` limits.
#[derive(Clone, Copy, Debug)]
pub struct Over { pub joint: u8, pub a: Vec2, pub b: Vec2, pub half: f32, pub za: f32, pub zb: f32 }
impl Over {
    /// how far out a point may go: up to the inner face underneath, opening at 50 degrees beside it
    pub fn limit(&self, p: Vec3) -> f32 { let (q, ab) = (p.truncate() - self.a, self.b - self.a); let t = (q.dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0); self.za + (self.zb - self.za) * t + 1.2 * (q.distance(ab * t) - self.half).max(0.0) }
}
