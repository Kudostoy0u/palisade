//! A dressed body: garments and colliders shared by everyone who wears the outfit (`Rig`), and one wearer's moving cloth (`ClothSim`).
//!
//! The simulation runs in a frame that travels with the actor's root but keeps the world's axes. Steady speed is therefore only an airflow, turning and
//! speeding up are felt as inertia, and coordinates stay small anywhere on the map. Output is one matrix per node in model space, i.e. a bone palette.
use crate::{body::{Capsule, ARMS, LEGS}, look::Look, pattern::*, solver::*, wind::*};
use glam::*;
use pal_core::{scene::*, math::smoothstep, skeleton::{J, JOINTS}, MeshData, MeshId, MeshRegistry};
use std::sync::Arc;

/// Most colliders one garment meets.
const CAPS: usize = 40;
/// Metres.
const GIVE: f32 = 0.075;
/// How much of the calm reference is the hips, the rest is the chest: what hangs down to the thighs does not turn with a swing of the arms.
const HIPS: f32 = 0.5;
/// Seconds in which `STEADY` follows the chest.
/// How firmly forearm and hand, and the upper arm, move cloth per pass: it slides off them outward instead of riding up. Less than this and the sleeve shows.
const CALM: f32 = 0.35; const SHELTER: f32 = 0.9; const FORE: f32 = 0.15; const UPPER: f32 = 0.3;
pub struct Garment { pub cloth: Cloth, /// (mesh, distance at which the next one takes over)
    pub lods: Vec<(MeshData, f32)>, fine: Net, coarse: Net, bind: Vec<(Mat3A, Vec3A, f32)>, hang: Vec<Vec3A>, under: Option<usize>, /// per node how much of it the garment over it covers, 0..1
    pub(crate) cover: Vec<f32>, /// nothing hangs further than a hand from its seam: it swings too little to need the full rate
    short: bool }
/// Immutable; build once per outfit while loading and share through `Arc`.
pub struct Rig { pub garments: Vec<Garment>, pub body: Vec<Capsule>, nodes: usize }

/// How much work a wearer gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Detail { /// every node, about 180 steps a second: the player and anyone close
    #[default] Full, /// a quarter of the nodes at half the rate
    Near, /// no simulation: the settled shape leans with the airflow
    Far }

/// One frame of input. Everything is visual; nothing flows back to the game.
#[derive(Clone, Copy)]
pub struct Inputs<'a> {
    /// skinning matrices in model space (`Animator::palette`), or one identity for things without a skeleton
    pub bones: &'a [Mat4], /// model to world, rotation and translation only
    pub root: Mat4, pub time: f32, pub wind: Wind, /// a point and the normal of the ground below, world space
    pub ground: Option<(Vec3, Vec3)>,
    /// held item, pack: already posed, model space. Keep the order stable from frame to frame
    pub extra: &'a [Capsule],
}
struct Part { fine: State, coarse: State, bones: Vec<Mat4>, prev: Vec<Mat4>, x0: Vec<Vec3A> }
pub struct ClothSim { rig: Arc<Rig>, parts: Vec<Part>, caps: Vec<(Cap, u8)>, root: Mat4, vel: Vec3, fresh: bool, level: Detail, sway: (Vec3, Vec3), resets: u32, water: Option<f32>, /// the chest's bone, slowly followed
    steady: (Quat, Vec3), /// the chest's bone in the last frame
    trunk: Mat4 }

fn finite(m: &Mat4) -> bool { m.to_cols_array().iter().all(|x| x.is_finite()) }
fn blend(f: &Follow, bones: &[Mat4], steady: &Mat4) -> Mat4 { let mut m = Mat4::ZERO; for (j, w) in f.0 { if w > 0.0 { m += *if j as usize == STEADY { steady } else { bones.get(j as usize).unwrap_or(&Mat4::IDENTITY) } * w } } m }
/// A pin goes along with its other joints, but only `GIVE` away from where its first joint holds it: a seam gives a little, it does not move to the arm.
fn stay(m: &mut Mat4, n: &Node, bones: &[Mat4]) { let Some(b) = bones.get(n.follow.0[0].0 as usize) else { return }; let d = m.transform_point3(n.pose) - b.transform_point3(n.pose); let l = d.length(); if l > GIVE { m.w_axis -= (d * (1.0 - GIVE / l)).extend(0.0) } }
/// How much of the trunk's own movement in this frame is given to the cloth for free, 0..1, and that movement (model space). Somebody who throws
/// himself into a slide drops half a metre in a tenth of a second and turns on his back: cloth that had to follow by itself would stay hanging over his head.
fn carried(now: Mat4, last: Mat4, dt: f32) -> (f32, Mat4) {
    let step = now * last.inverse();
    if !finite(&step) { return (0.0, Mat4::IDENTITY) }
    let speed = now.transform_point3(TRUNK).distance(last.transform_point3(TRUNK)) / dt;
    let turn = Quat::from_mat4(&step).normalize();
    let spin = 2.0 * turn.w.abs().min(1.0).acos() / dt;
    ((1.0 - DROP / speed.max(1e-3)).max(1.0 - ROLL / spin.max(1e-3)).max(0.0), step)
}
/// The middle of the trunk, bind pose.
const TRUNK: Vec3 = vec3(0.0, 1.25, 0.05);
/// The fastest the trunk may move (m/s) and turn (rad/s) against the wearer's root with the cloth following by itself.
const DROP: f32 = 2.5;
const ROLL: f32 = 7.0;
fn chest(bones: &[Mat4]) -> Mat4 { bones.get(J::Chest as usize).copied().unwrap_or(Mat4::IDENTITY) }

impl Rig {
    /// `stand`: skinning matrices of a relaxed standing pose; the cloth settles on it once so that spawns and teleports start from a believable drape.
    /// Garments with more than 255 nodes cannot be drawn and are left out.
    pub fn new(clothes: Vec<(Cloth, Look)>, body: Vec<Capsule>, stand: &[Mat4]) -> Rig {
        let mut g: Vec<Garment> = clothes.into_iter().filter(|(c, _)| { let n: usize = c.panels.iter().map(|p| p.nodes.len()).sum(); if n > 255 { eprintln!("pal_cloth: {} has {n} nodes, the limit is 255", c.name) } n > 0 && n <= 255 }).map(|(cloth, look)| {
            let (fine, coarse) = (Net::new(&cloth.panels, &cloth.fabric, 1), Net::new(&cloth.panels, &cloth.fabric, 2));
            let x0: Vec<Vec3A> = cloth.panels.iter().flat_map(|p| (0..p.nodes.len()).map(|k| { let (u, v) = p.at(k); Vec3A::from((p.cut)(u, v)) })).collect();
            let bind = (0..fine.len()).map(|i| { let b = frame(&fine, &x0, i, None); (b.inverse(), x0[i], (x0[fine.nb[i][1] as usize] - x0[fine.nb[i][0] as usize]).length().max(1e-4)) }).collect();
            let hang = fine.node.iter().map(|n| Vec3A::from(n.pose)).collect(); let lods = look.build(&cloth); let short = fine.arc.iter().all(|a| *a < 0.22); let cover = vec![0.0; fine.len()]; Garment { cloth, lods, fine, coarse, bind, hang, under: None, cover, short }
        }).collect();
        g.sort_by_key(|g| g.cloth.layer); for i in 1..g.len() { g[i].under = (0..i).rev().find(|j| g[*j].cloth.layer < g[i].cloth.layer) }
        for i in 1..g.len() { if let Some(u) = g[i].under { let (low, high) = g.split_at_mut(i); shelter(&mut low[u], &high[0]) } }
        let nodes = g.iter().map(|g| g.fine.len()).sum(); let mut rig = Arc::new(Rig { garments: g, body, nodes });
        let mut s = ClothSim::new(rig.clone()); let i = Inputs { bones: stand, root: Mat4::IDENTITY, time: 0.0, wind: Wind::CALM, ground: None, extra: &[] }; for _ in 0..300 { s.update(&i, 1.0 / 60.0, Detail::Full) }
        let set: Vec<Vec<Vec3A>> = s.parts.iter().zip(&s.rig.garments).map(|(p, g)| p.fine.x.iter().zip(&g.fine.node).map(|(x, n)| Vec3A::from(blend(&n.follow, stand, &chest(stand)).inverse().transform_point3(Vec3::from(*x)))).collect()).collect(); drop(s);
        if let Some(r) = Arc::get_mut(&mut rig) { for (g, h) in r.garments.iter_mut().zip(set) { if h.iter().all(|x| x.is_finite()) { g.hang = h } } }
        Arc::try_unwrap(rig).unwrap_or_else(|_| Rig { garments: vec![], body: vec![], nodes: 0 })
    }
    /// Adds one skinned mesh per garment under its own name.
    pub fn register(&self, reg: &mut MeshRegistry) { for g in &self.garments { reg.add_lods(&g.cloth.name, g.lods.clone(), vec![]); } }
    /// Mesh ids in garment order for `ClothSim::submit`.
    pub fn ids(&self, reg: &MeshRegistry) -> Vec<Option<MeshId>> { self.garments.iter().map(|g| reg.get(&g.cloth.name)).collect() }
    pub fn nodes(&self) -> usize { self.nodes }
}
/// Marks the nodes of `low` that hang under `high`: within a hand of it all of the way, at two hands no more.
fn shelter(low: &mut Garment, high: &Garment) {
    for (cover, n) in low.cover.iter_mut().zip(&low.fine.node) {
        let near = high.fine.node.iter().map(|h| h.pose.distance(n.pose)).fold(f32::MAX, f32::min);
        *cover = cover.max(1.0 - smoothstep(0.08, 0.16, near));
    }
}
/// Node frame [across, down, out], columns as long as the threads they span. `rest` = resting length across: then the outward column carries fold
/// depth, so cloth that is pushed together folds deeper. Kept slight, because the renderer sends normals through the same matrix.
#[inline]
fn frame(n: &Net, x: &[Vec3A], i: usize, rest: Option<f32>) -> Mat3A {
    let b = n.nb[i]; let (u, v) = (x[b[1] as usize] - x[b[0] as usize], x[b[3] as usize] - x[b[2] as usize]); let o = (u.cross(v) * n.flip[i]).normalize_or(Vec3A::Z);
    let s = rest.map_or(1.0, |r| (1.0 + 1.6 * (1.0 - u.length() / r)).clamp(0.85, 1.4)); Mat3A::from_cols(u, v, o * s)
}

impl ClothSim {
    pub fn new(rig: Arc<Rig>) -> ClothSim {
        let parts = rig.garments.iter().map(|g| { let n = g.fine.len(); Part { fine: State::new(&g.fine), coarse: State::new(&g.coarse), bones: vec![Mat4::IDENTITY; n], prev: vec![Mat4::IDENTITY; n], x0: vec![Vec3A::ZERO; n] } }).collect();
        ClothSim { rig, parts, caps: vec![], root: Mat4::IDENTITY, vel: Vec3::ZERO, fresh: true, level: Detail::Full, sway: (Vec3::ZERO, Vec3::ZERO), resets: 0, water: None, steady: (Quat::IDENTITY, Vec3::ZERO), trunk: Mat4::IDENTITY }
    }
    pub fn rig(&self) -> &Arc<Rig> { &self.rig }
    /// Forget all motion (respawn, teleport, camera cut, a change of outfit): the next update starts from the settled drape with no motion vectors.
    pub fn reset(&mut self) { self.fresh = true }
    /// World height of the water surface around a swimmer, `None` on land. Cloth below it floats up and trails. Set it before `update`.
    pub fn set_water(&mut self, level: Option<f32>) { self.water = level.filter(|y| y.is_finite()) }
    /// Call on frames where `update` is skipped (pause, distant actors), so motion vectors do not go stale.
    pub fn freeze(&mut self) { for p in &mut self.parts { p.prev.copy_from_slice(&p.bones) } }
    /// Times the safety net had to start over because the state left all reason.
    pub fn resets(&self) -> u32 { self.resets }

    pub fn update(&mut self, i: &Inputs, dt: f32, level: Detail) { if self.advance(i, dt, level) { self.resets += 1; self.fresh = true; if self.advance(i, dt, level) { self.fresh = true; self.freeze() } } }
    /// True when the result is unusable and the wearer has to start over.
    fn advance(&mut self, i: &Inputs, dt: f32, level: Detail) -> bool {
        if self.parts.is_empty() { return false }
        let ok = dt.is_finite() && finite(&i.root) && i.time.is_finite() && i.wind.mean.is_finite() && i.wind.gust.is_finite() && i.bones.iter().all(finite); if !ok || (dt <= 1e-5 && !self.fresh) { self.freeze(); return false }
        let dt = dt.clamp(1e-3, 0.1); let q = Quat::from_mat4(&i.root); let q = if q.is_finite() && q.length_squared() > 1e-6 { q.normalize() } else { Quat::IDENTITY }; let p = i.root.w_axis.truncate();
        let (q0, p0) = (Quat::from_mat4(&self.root), self.root.w_axis.truncate()); let rig = self.rig.clone(); let p1 = p;
        let mv = (p - p0) / dt; if mv.length() > 110.0 && (p - p0).length() > 2.0 { self.fresh = true } let fresh = self.fresh; let r = Mat3A::from_quat(q); let vel0 = self.vel;
        self.vel = if fresh { Vec3::ZERO } else { self.vel + (mv - self.vel) * (1.0 - (-dt / 0.030).exp()) };
        // --- a mouse flick turns the body faster than any cloth could follow: past 7 rad/s the rest is given to the cloth for free
        let e = if fresh { Quat::IDENTITY } else { let d = q * q0.conjugate(); let a = (if d.w < 0.0 { -d } else { d }).to_scaled_axis(); let l = a.length(); let m = 7.0 * dt; if l > m && l.is_finite() { Quat::from_scaled_axis(a * ((l - m) / l)) } else { Quat::IDENTITY } };
        let turn = e != Quat::IDENTITY; let e3 = Mat3A::from_quat(e);
        let (free, step) = if fresh { (0.0, Mat4::IDENTITY) } else { carried(chest(i.bones), self.trunk, dt) }; self.trunk = chest(i.bones);
        let steady = { let hips = i.bones.get(J::Hips as usize).copied().unwrap_or(Mat4::IDENTITY); let c = chest(i.bones) * (1.0 - HIPS) + hips * HIPS; let to = (Quat::from_mat4(&c).normalize(), c.w_axis.truncate()); let k = (1.0 - (-dt / CALM).exp()).max(free); let (q, p) = self.steady; self.steady = if fresh || !(q.is_finite() && p.is_finite()) { to } else { (q.slerp(to.0, k), p.lerp(to.1, k)) }; Mat4::from_rotation_translation(self.steady.0, self.steady.1) };
        // --- colliders
        let count = rig.body.len() + i.extra.len(); let chest = i.bones.get(J::Chest as usize).copied().unwrap_or(Mat4::IDENTITY); let (rear, right) = ((r * chest.transform_vector3a(Vec3A::Z)).normalize_or(Vec3A::Z), (r * chest.transform_vector3a(Vec3A::X)).normalize_or(Vec3A::X)); let side_of = |j: u8| if j < J::ClavR as u8 { -right } else { right }; let fore = |j: u8| (J::ForeArmL as u8..J::ClavR as u8).contains(&j) || (J::ForeArmR as u8..J::ThighL as u8).contains(&j);
        // an arm that swings back does so above the seam of a cape: it passes over the cloth, which stays on the back
        let swung = |j: u8| { let (a, b) = if j < J::ClavR as u8 { (J::UpArmL, J::ForeArmL) } else { (J::UpArmR, J::ForeArmR) }; let at = |j: J| r * i.bones.get(j as usize).copied().unwrap_or(Mat4::IDENTITY).transform_point3a(JOINTS[j as usize].2.into()); smoothstep(0.50, 0.70, (at(b) - at(a)).normalize_or(Vec3A::NEG_Y).dot(rear)) };
        for (k, c) in rig.body.iter().chain(i.extra).enumerate() {
            let m = if k < rig.body.len() { i.bones.get(c.joint as usize).copied().unwrap_or(Mat4::IDENTITY) } else { Mat4::IDENTITY }; let (a, b) = (r * m.transform_point3a(c.a.into()), r * m.transform_point3a(c.b.into()));
            if !(a.is_finite() && b.is_finite() && c.ra.is_finite() && c.rb.is_finite()) { self.freeze(); return false } let tag = if c.gear { 62 } else { c.joint }; let limb = 1u64 << c.joint.min(61); let from = if k >= rig.body.len() { 0.0 } else if ARMS & limb != 0 { 0.14 } else if LEGS & limb != 0 { 0.06 } else { 0.0 }; let new = Cap { a0: a, b0: b, a, b, ra: c.ra, rb: c.rb, from, leg: k < rig.body.len() && LEGS & limb != 0, arm: k < rig.body.len() && ARMS & limb != 0, way: { let out = if fore(c.joint) { 1.2 } else { 0.6 }; (rear + side_of(c.joint) * out).normalize_or(rear) }, push: (if fore(c.joint) { FORE } else { UPPER }) * if ARMS & limb != 0 { 1.0 - swung(c.joint) } else { 1.0 } };
            match self.caps.get_mut(k) { Some((o, j)) if !fresh && *j == tag => { let (a0, b0) = (e3 * o.a, e3 * o.b); *o = if a0.distance_squared(a) > 1.0 { new } else { Cap { a0, b0, ..new } } } Some(s) => *s = (new, tag), None => self.caps.push((new, tag)) }
        }
        self.caps.truncate(count);
        // his back faces the ground: he lies on the cloth, and no wind gets under it
        let lie = smoothstep(0.15, 0.50, -rear.y);
        // --- felt acceleration: capped, because a landing at 20 m/s must slam the cloth down, not turn it inside out
        let dv = if fresh { Vec3A::ZERO } else { let d = self.vel - vel0; Vec3A::from(d / (1.0 + d.length() / 3.5)) };
        let flow = soften(i.wind.at(p, i.time) - self.vel); let speed = flow.length(); let along = Vec3A::from(flow.normalize_or(Vec3::X)); let flow3 = Vec3A::from(flow);
        let ground = i.ground.filter(|g| g.0.is_finite() && g.1.is_finite()).map(|g| (Vec3A::from(g.0 - p), Vec3A::from(g.1.normalize_or(Vec3::Y))));
        { // far actors: a damped lean
            let want = (flow * 0.055 - Vec3::from(dv) * 0.15).clamp_length_max(0.75); let (x, v) = self.sway; let k = 5.5f32; let j = v + (x - want) * k; let ex = (-k * dt).exp(); self.sway = if fresh { (want, Vec3::ZERO) } else { (want + (x - want + j * dt) * ex, (v - j * k * dt) * ex) }; }
        let was = if fresh { level } else { self.level }; let full = level == Detail::Full; let (steps, h) = { let n = (dt * if full { 180.0 } else { 120.0 }).round().clamp(1.0, 24.0); (n as usize, dt / n) };
        for gi in 0..rig.garments.len() {
            let g = &rig.garments[gi]; let (below, rest) = self.parts.split_at_mut(gi); let Some(p) = rest.first_mut() else { continue }; std::mem::swap(&mut p.prev, &mut p.bones);
            if level == Detail::Far { let s = Vec3A::from(self.sway.0); for (k, nd) in g.fine.node.iter().enumerate() { let m = blend(&nd.follow, i.bones, &steady); let a = g.fine.arc[k]; p.fine.x[k] = r * m.transform_point3a(g.hang[k]) + (s - Vec3A::Y * (0.35 * s.length_squared())) * (a * nd.open) } }
            else {
                // hand the motion over when the level changes
                if was != level { if full && was == Detail::Near { upsample(g, &p.coarse, &mut p.fine) } else if full { p.fine.v.fill(Vec3A::ZERO) } else { for (k, f) in g.coarse.fine.iter().enumerate() { p.coarse.x[k] = p.fine.x[*f as usize]; p.coarse.v[k] = if was == Detail::Full { p.fine.v[*f as usize] } else { Vec3A::ZERO }; } } }
                let (net, s) = if full { (&g.fine, &mut p.fine) } else { (&g.coarse, &mut p.coarse) }; let anew = fresh || was != level; s.resume(anew);
                for k in 0..net.len() {
                    let nd = &net.node[k]; let mut m = blend(&nd.follow, i.bones, &steady); if nd.pin { stay(&mut m, nd, i.bones) } let now = (r * m.transform_point3a(nd.pose.into()), (r * m.transform_vector3a(nd.out.into())).normalize_or(Vec3A::Y)); let old = s.ref1[k]; s.ref0[k] = if anew { now } else { (e3 * old.0, e3 * old.1) }; s.ref1[k] = now;
                    if fresh { s.x[k] = r * m.transform_point3a(g.hang[net.fine[k] as usize]); s.v[k] = Vec3A::ZERO; s.n[k] = now.1 } else { if turn { s.x[k] = e3 * s.x[k]; s.v[k] = e3 * s.v[k] } if free > 0.0 { let at = s.x[k]; s.x[k] = at.lerp(r * step.transform_point3a(r.transpose() * at), free) } s.v[k] -= dv }
                    s.air[k] = (flow3 + eddy(s.x[k], along, speed, i.time) * (speed * g.cloth.fabric.flutter)) * ((0.45 + 0.55 * nd.open) * (1.0 - lie));
                    // in a fall the air comes from below and presses the upper cloth onto the lower one: it cannot blow that one up through it
                    s.air[k].y -= s.air[k].y.max(0.0) * SHELTER * g.cover[net.fine[k] as usize];
                }
                for k in 0..net.len() { let b = net.nb[k]; s.up[k] = (s.ref1[b[2] as usize].0 - s.ref1[b[3] as usize].0).normalize_or(Vec3A::Y); s.side[k] = ((s.ref1[b[3] as usize].0 - s.ref1[b[2] as usize].0).cross(s.ref1[k].1) * net.sign[k]).normalize_or(Vec3A::X) }
                let under = g.under.map(|u| { let (gu, pu) = (&rig.garments[u], &below[u]); let (net, st) = if full { (&gu.fine, &pu.fine) } else { (&gu.coarse, &pu.coarse) }; Under { net, x0: &pu.x0, x: &st.x, n: &st.n, gap: g.cloth.fabric.gap + 0.009 } }); if anew { if let Some(u) = &under { s.find_near(u) } }
                let mut caps = [Cap::default(); CAPS]; let mut nc = 0; for (c, j) in &self.caps { if nc < CAPS && (g.cloth.touch >> (*j).min(63)) & 1 == 1 { caps[nc] = Cap { push: 1.0 - (1.0 - c.push).max(0.0).powf(h * 180.0), ..*c }; nc += 1 } } // as firm at any frame rate
                if g.cloth.web { let th = |j: J| self.caps.iter().find(|c| c.1 == j as u8).map(|c| c.0); if let (Some(l), Some(r)) = (th(J::ThighL), th(J::ThighR)) { for s in [0.08f32, 0.26] { if nc < CAPS { caps[nc] = Cap { a0: l.a0.lerp(l.b0, s), b0: r.a0.lerp(r.b0, s), a: l.a.lerp(l.b, s), b: r.a.lerp(r.b, s), ra: l.ra + (l.rb - l.ra) * s, rb: r.ra + (r.rb - r.ra) * s, from: l.from, leg: false, arm: false, way: Vec3A::Z, push: 1.0 }; nc += 1 } } } }
                p.x0[..net.len()].copy_from_slice(&s.x); let env = Env { fabric: &g.cloth.fabric, caps: &caps[..nc], ground, under, lift: g.cloth.lift, lie, water: self.water.map(|y| (y - p1.y, Vec3A::from(-self.vel))) };
                s.gather(net, &env, dt); let (steps, h) = if g.short { let n = steps.div_ceil(2); (n, dt / n as f32) } else { (steps, h) }; for k in 0..steps { s.step(net, &env, h, k as f32 / steps as f32, (k + 1) as f32 / steps as f32) } s.finish(net, &env, if full { 4 } else { 2 });
                net.normals(&s.x, &mut s.n); if !s.sound(5.0) { return true } if !full { upsample(g, &p.coarse, &mut p.fine) }
            }
            // --- node frames to matrices
            let rt = r.transpose(); let n = g.fine.len(); let mut xm = [Vec3A::ZERO; 256]; for (o, x) in xm.iter_mut().zip(&p.fine.x) { *o = rt * *x }
            for k in 0..n { let (inv, x0, len) = &g.bind[k]; let a = frame(&g.fine, &xm[..n], k, Some(*len)) * *inv; p.bones[k] = Mat4::from_cols(a.x_axis.extend(0.0), a.y_axis.extend(0.0), a.z_axis.extend(0.0), (xm[k] - a * *x0).extend(1.0)) }
            if !p.bones.iter().all(finite) { return true } if fresh { p.prev.copy_from_slice(&p.bones) }
        }
        self.root = Mat4::from_rotation_translation(q, p); self.level = level; self.fresh = false; false
    }
    /// Draw: one `SkinnedInstance` per garment with the actor's own instance (same root, previous root, dissolve and flash as the body).
    /// Appends equally to `bones` and `prev_bones`; every skinned mesh of the frame depends on those two staying in step.
    pub fn submit(&self, ids: &[Option<MeshId>], inst: Instance, out: &mut FrameScene) {
        for (p, id) in self.parts.iter().zip(ids) { let Some(mesh) = *id else { continue }; let base = out.bones.len() as u32; out.bones.extend_from_slice(&p.bones); out.prev_bones.extend_from_slice(&p.prev); out.skinned.push(SkinnedInstance { mesh, inst, bone_base: base, bone_count: p.bones.len() as u32 }) }
    }
    /// Matrices of garment `g`, this frame and last.
    pub fn bones(&self, g: usize) -> (&[Mat4], &[Mat4]) { self.parts.get(g).map_or((&[], &[]), |p| (&p.bones, &p.prev)) }
    /// Node positions of garment `g` relative to the actor's root, world axes.
    pub fn points(&self, g: usize) -> &[Vec3A] { self.parts.get(g).map_or(&[], |p| &p.fine.x) }
    /// (largest, 99th percentile) thread stretch over all garments, 0.03 = 3 %.
    pub fn strain(&self) -> (f32, f32) { self.parts.iter().zip(&self.rig.garments).fold((0.0, 0.0), |a: (f32, f32), (p, g)| { let s = match self.level { Detail::Near => g.coarse.strain(&p.coarse.x), _ => g.fine.strain(&p.fine.x) }; (a.0.max(s.0), a.1.max(s.1)) }) }
    /// The same for one garment.
    pub fn stretch(&self, g: usize) -> (f32, f32) { self.parts.get(g).zip(self.rig.garments.get(g)).map_or((0.0, 0.0), |(p, g)| match self.level { Detail::Near => g.coarse.strain(&p.coarse.x), _ => g.fine.strain(&p.fine.x) }) }
    /// Most stretched thread of garment `g` as grid nodes on the full grid; meaningful after a `Full` update.
    pub fn worst(&self, g: usize) -> (u16, u16, f32) { self.parts.get(g).zip(self.rig.garments.get(g)).map_or((0, 0, 0.0), |(p, g)| g.fine.worst(&p.fine.x)) }
    /// CPU-skinned copy of every garment in model space, for previews and tests.
    pub fn posed(&self, lod: usize) -> Vec<MeshData> { self.parts.iter().zip(&self.rig.garments).filter_map(|(p, g)| { let m = &g.lods.get(lod.min(g.lods.len().max(1) - 1))?.0; Some(skinned(m, &p.bones)) }).collect() }
}
/// Skin a mesh on the CPU the way the renderer does.
pub fn skinned(m: &MeshData, bones: &[Mat4]) -> MeshData {
    let mut o = m.clone(); for (v, s) in o.verts.iter_mut().zip(&m.skin) { let (mut a, mut n) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { let w = s.weights[k] as f32 / 255.0; if w > 0.0 { let b = bones.get(s.joints[k] as usize).unwrap_or(&Mat4::IDENTITY); a += b.transform_point3(v.p()) * w; n += b.transform_vector3(v.n()) * w } } v.pos = a.into(); v.set_n(n) } o.skin.clear(); o
}
/// Fill the full grid from every second node: four-point interpolation, so a reduced cloth keeps round folds.
fn upsample(g: &Garment, c: &State, f: &mut State) {
    for (k, i) in g.coarse.fine.iter().enumerate() { f.x[*i as usize] = c.x[k]; f.v[*i as usize] = c.v[k] }
    let mut base = 0;
    for p in &g.cloth.panels {
        let (w, h) = (p.cols, p.rows);
        let mut line = |start: usize, step: usize, n: usize| { for i in (1..n).step_by(2) { let at = |k: usize| base + start + k * step; let (a, b) = (at(i - 1), at(i + 1)); let mid = (f.x[a] + f.x[b]) * 0.5; f.x[at(i)] = if i >= 3 && i + 3 < n { mid * 1.125 - (f.x[at(i - 3)] + f.x[at(i + 3)]) * 0.0625 } else { mid }; f.v[at(i)] = (f.v[a] + f.v[b]) * 0.5 } };
        for j in (0..h).step_by(2) { line(j * w, 1, w) } for i in 0..w { line(i, w, h) } base += w * h
    }
}
