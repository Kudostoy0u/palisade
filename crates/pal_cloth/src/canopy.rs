//! The glider's sail: it streams out narrow, fills from the middle to the tips, breathes in flight and folds after landing.
//!
//! No solver. The sail hangs on a small grid of bones, and closed curves of the time since opening say where each bone is. That costs next to nothing,
//! gives the same picture at every frame rate, and works with any glider mesh that is built round the hand grips like "gear/glider".
//! ```ignore
//! let wing = Arc::new(Wing::new(&reg.asset(id).lods));                     // once, while loading
//! let mut canopy = Canopy::new(wing);                                      // one per actor
//! canopy.update(dt, gliding, vel_local, yaw_rate, far);                    // every frame
//! canopy.submit(mesh, instance, &mut frame);                               // draws nothing while folded
//! ```
use glam::{vec3, Mat3, Mat4, Quat, Vec3};
use pal_core::{math::smoothstep, mesh::{MeshData, SkinAttr}, scene::{FrameScene, Instance, SkinnedInstance}, MeshId};
use std::{f32::consts::{PI, TAU}, sync::Arc};

/// Bones across the span and from the leading to the trailing edge.
const ACROSS: usize = 9;
const DEEP: usize = 4;
/// Bar, ring and risers: they stay in the hands and never bend.
const RIGID: usize = ACROSS * DEEP;
pub const BONES: usize = RIGID + 1;

/// Seconds from the pull until the sail stands still, and from touching down until it is gone.
pub const OPENING: f32 = 0.60;
pub const FOLDING: f32 = 0.25;
/// When the middle begins to fill, how much later the tips do, and how long one place takes.
const FILL_AT: f32 = 0.08;
const TIPS_LATER: f32 = 0.10;
const FILL_IN: f32 = 0.10;
/// How far a filling sail shoots past its shape.
const OVERSHOOT: f32 = 0.10;
/// Metres per second between which the sail goes from full and slow to tight and nearly still.
const SLOW: f32 = 8.0;
const FAST: f32 = 24.0;
/// Below the ring (metres above the grips) everything is rigid; between ring and sail the lines stretch.
const RING: f32 = 0.235;

/// A glider mesh bound to the bones of its sail, shared by all actors who carry it.
pub struct Wing {
    /// Same triangles, UVs and materials as the rigid mesh, with skin weights. One per level of detail.
    pub lods: Vec<MeshData>,
    /// The sail's own place at every bone.
    rest: [Vec3; RIGID],
    /// Half the span.
    half: f32,
}

impl Wing {
    /// `lods`: the rigid glider, finest first, grips at the origin, leading edge towards -Z.
    pub fn new(lods: &[MeshData]) -> Wing {
        let empty = MeshData::default();
        let finest = lods.first().unwrap_or(&empty);
        let half = finest.verts.iter().map(|v| v.pos[0].abs()).fold(0.1, f32::max);
        let lead = finest.verts.iter().filter(|v| v.pos[1] > RING + 0.1).map(|v| v.pos[2]).fold(0.0, f32::min);
        // streamers hang on behind the trailing edge, which is about as far back as the leading edge is in front
        let depth = -2.0 * lead;
        let rest = std::array::from_fn(|k| {
            let (u, c) = grid(k);
            let (x, z) = (u * half, lead + c * depth);
            vec3(x, height(finest, x, z), z)
        });
        let mut wing = Wing { lods: lods.to_vec(), rest, half };
        let skins: Vec<Vec<SkinAttr>> = wing.lods.iter().map(|m| m.verts.iter().map(|v| wing.weights(v.p())).collect()).collect();
        for (mesh, skin) in wing.lods.iter_mut().zip(skins) { mesh.skin = skin }
        wing
    }

    /// The four bones round a point of the ground plan, with their shares.
    fn around(&self, x: f32, z: f32) -> [(usize, f32); 4] {
        let (lead, trail) = (self.rest[0].z, self.rest[RIGID - 1].z);
        let u = ((x / self.half + 1.0) * 0.5).clamp(0.0, 1.0) * (ACROSS - 1) as f32;
        let c = ((z - lead) / (trail - lead).max(1e-3)).clamp(0.0, 1.0) * (DEEP - 1) as f32;
        let (i, j) = ((u as usize).min(ACROSS - 2), (c as usize).min(DEEP - 2));
        let (fu, fc) = (u - i as f32, c - j as f32);
        [(j * ACROSS + i, (1.0 - fu) * (1.0 - fc)), (j * ACROSS + i + 1, fu * (1.0 - fc)), ((j + 1) * ACROSS + i, (1.0 - fu) * fc), ((j + 1) * ACROSS + i + 1, fu * fc)]
    }

    /// Bones of one vertex. A line between ring and sail belongs to the place where it is tied to the sail, less and less towards the ring:
    /// so it stays straight whatever the sail does.
    fn weights(&self, p: Vec3) -> SkinAttr {
        let (mut near, mut hang) = (self.around(p.x, p.z), 1.0);
        for _ in 0..6 {
            let sail: f32 = near.iter().map(|(k, w)| self.rest[*k].y * w).sum();
            hang = ((p.y - RING) / (sail - RING - 0.06).max(0.05)).clamp(0.0, 1.0);
            near = self.around(p.x / hang.max(0.02), p.z / hang.max(0.02));
        }
        if hang < 1.0 {
            // a vertex has room for four bones: the least of the four makes way for the rigid one
            near.sort_by(|a, b| b.1.total_cmp(&a.1));
            let kept: f32 = near[..3].iter().map(|n| n.1).sum();
            for n in &mut near[..3] { n.1 *= hang / kept.max(1e-6) }
            near[3] = (RIGID, 1.0 - hang);
        }
        let mut weights = near.map(|(_, w)| (w * 255.0).round() as u8);
        let most = (0..4).max_by_key(|k| weights[*k]).unwrap_or(0);
        let others: u32 = (0..4).filter(|k| *k != most).map(|k| weights[k] as u32).sum();
        weights[most] = 255u32.saturating_sub(others) as u8;
        SkinAttr { joints: near.map(|(k, _)| k as u8), weights }
    }
}

/// Where bone `k` sits: -1..1 across the span, 0 leading .. 1 trailing edge.
fn grid(k: usize) -> (f32, f32) { ((k % ACROSS) as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0, (k / ACROSS) as f32 / (DEEP - 1) as f32) }

/// Height of the sail over a point of the ground plan: the nearest vertex that belongs to the sail, not to a line or the bar.
fn height(mesh: &MeshData, x: f32, z: f32) -> f32 {
    let away = |p: Vec3| (p.x - x).powi(2) + (p.z - z).powi(2);
    let near = mesh.verts.iter().map(|v| v.p()).filter(|p| p.y > RING + 0.1).map(away).fold(f32::MAX, f32::min);
    mesh.verts.iter().map(|v| v.p()).filter(|p| away(*p) < near + 0.0036).map(|p| p.y).fold(RING + 0.1, f32::max)
}

/// How far a place on the sail is filled, `t` seconds after the pull: 0 streamer, 1 its own shape, a little more while it overshoots.
fn filled(t: f32, u: f32) -> f32 {
    let t = t - FILL_AT - TIPS_LATER * u.abs();
    if t <= 0.0 { return 0.0 }
    if t < FILL_IN { return smoothstep(0.0, FILL_IN, t) * (1.0 + OVERSHOOT) }
    let t = t - FILL_IN;
    1.0 + OVERSHOOT * (-t / 0.085).exp() * (t / 0.30 * TAU).cos()
}

/// One actor's sail.
pub struct Canopy {
    wing: Arc<Wing>,
    /// Seconds since opening; `None` while folded away.
    open: Option<f32>,
    /// Seconds since touching down, and how far the sail was open then.
    fold: Option<f32>,
    /// 0..1 speed, -1..1 turn to the right, 0..1 last flare before the ground: all eased, so that nothing jumps.
    speed: f32,
    turn: f32,
    flare: f32,
    forward: f32,
    /// Phases of the slow breathing and of the fluttering edge, in turns.
    breath: f32,
    flutter: f32,
    bones: [Mat4; BONES],
    prev: [Mat4; BONES],
}

impl Canopy {
    pub fn new(wing: Arc<Wing>) -> Canopy {
        Canopy { wing, open: None, fold: None, speed: 0.0, turn: 0.0, flare: 0.0, forward: 0.0, breath: 0.0, flutter: 0.0, bones: [Mat4::ZERO; BONES], prev: [Mat4::ZERO; BONES] }
    }

    /// Something to draw?
    pub fn visible(&self) -> bool { self.open.is_some() }

    /// Matrices of this frame and the last.
    pub fn bones(&self) -> (&[Mat4], &[Mat4]) { (&self.bones, &self.prev) }

    /// Once a frame. `gliding`: the actor is in `MoveMode::Glide`. `vel`: `AnimInput::vel_local` (x right, z forward). `yaw_rate`: positive turns left.
    /// `far`: opens and folds as usual, but holds its shape in between, for gliders too far away to see cloth move.
    pub fn update(&mut self, dt: f32, gliding: bool, vel: Vec3, yaw_rate: f32, far: bool) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        let vel = if vel.is_finite() { vel } else { Vec3::ZERO };
        let yaw_rate = if yaw_rate.is_finite() { yaw_rate } else { 0.0 };
        let was = self.open;
        match (gliding, was) {
            (true, None) => { self.open = Some(0.0); self.fold = None; self.forward = vel.z; self.speed = pace(vel); self.turn = 0.0; self.flare = 0.0 }
            (true, Some(t)) => { self.open = Some(t + dt); self.fold = None }
            (false, None) => return,
            (false, Some(_)) => {
                let t = self.fold.map_or(0.0, |t| t + dt);
                self.fold = Some(t);
                if t >= FOLDING { self.open = None; self.fold = None; return }
            }
        }
        self.prev = self.bones;
        let still = far && self.fold.is_none() && was.is_some_and(|t| t > OPENING);
        if still { return }

        let ease = |seconds: f32| 1.0 - (-dt / seconds).exp();
        self.speed += (pace(vel) - self.speed) * ease(0.30);
        self.turn += ((vel.x / 8.0 - yaw_rate / 1.5).clamp(-1.0, 1.0) - self.turn) * ease(0.25);
        // the last flare: sinking slowly while the forward speed is being given away
        let braking = if dt > 0.0 { (self.forward - vel.z) / dt } else { 0.0 };
        let flaring = if vel.y > -4.0 && braking > 2.0 { 1.0 } else { 0.0 };
        self.flare += (flaring - self.flare) * ease(if flaring > 0.0 { 0.16 } else { 0.35 });
        self.forward = vel.z;
        self.breath = (self.breath + dt * (0.45 + 0.35 * self.speed)).fract();
        self.flutter = (self.flutter + dt * (3.0 + 5.0 * self.speed)).fract();

        self.pose();
        if was.is_none() { self.prev = self.bones }
    }

    /// Draw it with the instance of the rigid glider (same root, same colours).
    pub fn submit(&self, mesh: MeshId, inst: Instance, out: &mut FrameScene) {
        if !self.visible() { return }
        let base = out.bones.len() as u32;
        out.bones.extend_from_slice(&self.bones);
        out.prev_bones.extend_from_slice(&self.prev);
        out.skinned.push(SkinnedInstance { mesh, inst, bone_base: base, bone_count: BONES as u32 });
    }

    /// CPU-skinned copy in the glider's own space, for previews and tests.
    pub fn posed(&self, lod: usize) -> MeshData {
        self.wing.lods.get(lod).map_or_else(MeshData::default, |m| crate::rig::skinned(m, &self.bones))
    }

    fn pose(&mut self) {
        let t = self.open.unwrap_or(0.0);
        let shut = self.fold.map_or(0.0, |f| f / FOLDING);
        let at: [Vec3; RIGID] = std::array::from_fn(|k| {
            let (u, c) = grid(k);
            // folding runs the other way: the tips collapse first, the middle last
            let hold = 1.0 - smoothstep(0.30 * (1.0 - u.abs()), 0.30 * (1.0 - u.abs()) + 0.60, shut);
            self.streamer(u, c, t, shut).lerp(self.flying(k, u, c), filled(t, u) * hold)
        });
        for k in 0..RIGID {
            // a gathered sail has no direction of its own, so it only turns with its neighbours once it is half full
            let turn = Quat::IDENTITY.slerp(turned(&self.wing.rest, &at, k), smoothstep(0.5, 0.95, filled(t, grid(k).0) * (1.0 - shut)));
            self.bones[k] = Mat4::from_translation(at[k]) * Mat4::from_quat(turn) * Mat4::from_translation(-self.wing.rest[k]);
        }
        // the bar snaps out in the hands at once and goes last
        let bar = smoothstep(0.0, 0.05, t).max(0.05) * (1.0 - smoothstep(0.70, 1.0, shut));
        self.bones[RIGID] = Mat4::from_scale(Vec3::splat(bar.max(1e-3)));
    }

    /// The gathered cloth before it catches air and after landing: a narrow tail that streams away behind and above the hands.
    fn streamer(&self, u: f32, c: f32, t: f32, shut: f32) -> Vec3 {
        let length = smoothstep(0.0, FILL_AT, t) * (1.0 - smoothstep(0.55, 1.0, shut));
        let along = c * 1.1 + u.abs() * 0.35;
        let whip = (along * 6.0 - t * 40.0).sin() * 0.05 * along;
        vec3(u * (0.10 + 0.08 * c) + whip, 0.45 + 0.70 * along, 0.85 * along) * length.max(0.02)
    }

    /// The full sail in the air: rest shape plus breathing, fluttering edge, soft inner half and flare.
    fn flying(&self, k: usize, u: f32, c: f32) -> Vec3 {
        let mut p = self.wing.rest[k];
        let belly = (c * PI).sin();
        let slow = 1.0 - self.speed;
        p.y += belly * (0.055 * slow - 0.020 * self.speed);
        p.y += belly * (0.006 + 0.028 * slow) * ((self.breath + u * 0.30) * TAU).sin();
        p.y += c * c * c * (0.005 + 0.013 * self.speed) * ((self.flutter + u * 1.40) * TAU).sin();
        // right of the middle is the inner half in a turn to the right
        let inner = (u * self.turn).max(0.0);
        p.y += inner * belly * (-0.150 + 0.030 * ((self.breath * 3.0 + c * 0.6 + u) * TAU).sin());
        // it carries less, so its tip sinks and comes in a little, while the outer half stands up
        p.y -= inner * inner * 0.13;
        p.x -= inner * inner * 0.06 * u.signum();
        p.y += (-u * self.turn).max(0.0).powi(2) * 0.06;
        p.y -= self.flare * 0.24 * c.powf(2.2);
        p.z -= self.flare * 0.07 * c.powf(2.2);
        p
    }
}

/// 0 slow and full, 1 fast and tight.
fn pace(vel: Vec3) -> f32 { smoothstep(SLOW, FAST, vel.z.hypot(vel.x)) }

/// Rotation of the sail at bone `k` against its rest shape, from its neighbours.
fn turned(rest: &[Vec3; RIGID], at: &[Vec3; RIGID], k: usize) -> Quat {
    let (i, j) = (k % ACROSS, k / ACROSS);
    let (left, right) = (j * ACROSS + i.saturating_sub(1), j * ACROSS + (i + 1).min(ACROSS - 1));
    let (front, back) = (j.saturating_sub(1) * ACROSS + i, (j + 1).min(DEEP - 1) * ACROSS + i);
    let frame = |p: &[Vec3; RIGID]| {
        let x = (p[right] - p[left]).normalize_or(Vec3::X);
        let y = (p[back] - p[front]).cross(x).normalize_or(Vec3::Y);
        Mat3::from_cols(x, y, x.cross(y))
    };
    Quat::from_mat3(&(frame(at) * frame(rest).transpose())).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::mesh::Vertex;

    /// A plain sail with one line down to the ring and a bar.
    fn wing() -> Arc<Wing> {
        let mut m = MeshData::default();
        let mut put = |p: Vec3| { let mut v = Vertex { pos: p.into(), ..Default::default() }; v.set_n(Vec3::Y); m.verts.push(v) };
        for j in 0..=24 { for i in 0..=48 { let (u, c) = (i as f32 / 24.0 - 1.0, j as f32 / 24.0); put(vec3(u * 1.77, 0.86 - 0.36 * u * u + 0.2 * (c * PI).sin(), c * 1.32 - 0.66)) } }
        for i in 0..=10 { put(vec3(0.0, RING, 0.0).lerp(vec3(0.6, 0.95, 0.2), i as f32 / 10.0)) }
        for x in [-0.3, 0.0, 0.3] { put(vec3(x, 0.0, 0.0)) }
        Arc::new(Wing::new(&[m]))
    }
    fn fly(c: &mut Canopy, seconds: f32, hz: f32, vel: Vec3, yaw: f32) { for _ in 0..(seconds * hz).round() as usize { c.update(1.0 / hz, true, vel, yaw, false) } }
    fn span(c: &Canopy) -> f32 { c.posed(0).verts.iter().map(|v| v.pos[0].abs()).fold(0.0, f32::max) }
    /// Largest distance between two posed sails.
    fn apart(a: &MeshData, b: &MeshData) -> f32 { a.verts.iter().zip(&b.verts).map(|(a, b)| a.p().distance(b.p())).fold(0.0, f32::max) }
    const CRUISE: Vec3 = vec3(0.0, -5.0, 16.0);

    #[test]
    fn weights_are_whole_and_the_bar_is_rigid() {
        let w = wing();
        for (v, s) in w.lods[0].verts.iter().zip(&w.lods[0].skin) {
            assert_eq!(s.weights.iter().map(|w| *w as u32).sum::<u32>(), 255);
            assert!(s.joints.iter().all(|j| (*j as usize) < BONES));
            if v.pos[1] <= RING { assert!(s.joints.iter().zip(&s.weights).all(|(j, w)| *w == 0 || *j as usize == RIGID), "{v:?}") }
        }
    }
    #[test]
    fn opens_narrow_fills_overshoots_and_settles() {
        let mut c = Canopy::new(wing());
        assert!(!c.visible());
        c.update(0.0, true, CRUISE, 0.0, false);
        fly(&mut c, 0.07, 100.0, CRUISE, 0.0);
        assert!(span(&c) < 0.45, "still a streamer: {}", span(&c));
        fly(&mut c, 0.21, 100.0, CRUISE, 0.0);
        let widest = span(&c);
        assert!((1.85..2.05).contains(&widest), "overshoots by about a tenth: {widest}");
        fly(&mut c, 0.32, 100.0, CRUISE, 0.0);
        let shape = apart(&c.posed(0), &c.wing.lods[0]);
        assert!(shape < 0.09, "settled near its own shape: {shape}");
    }
    #[test]
    fn folds_in_a_quarter_second_and_can_open_again() {
        let mut c = Canopy::new(wing());
        fly(&mut c, 1.0, 60.0, CRUISE, 0.0);
        let mut frames = 0;
        while c.visible() && frames < 100 { c.update(1.0 / 60.0, false, Vec3::ZERO, 0.0, false); frames += 1 }
        assert!((14..=17).contains(&frames), "{frames} frames at 60 Hz");
        fly(&mut c, 0.02, 100.0, CRUISE, 0.0);
        assert!(c.visible() && span(&c) < 0.45);
    }
    #[test]
    fn never_jumps() {
        for hz in [30.0f32, 60.0, 120.0] {
            let mut c = Canopy::new(wing());
            fly(&mut c, OPENING + 0.1, hz, CRUISE, 0.0);
            let mut last = c.posed(0);
            for k in 0..(6.0 * hz) as usize {
                let t = k as f32 / hz;
                let vel = vec3((t * 2.0).sin() * 8.0, -5.0 + 3.0 * (t * 0.7).sin(), 16.0 + 8.0 * (t * 1.1).sin());
                c.update(1.0 / hz, true, vel, (t * 1.7).cos() * 1.5, false);
                let now = c.posed(0);
                let speed = apart(&now, &last) * hz;
                assert!(speed < 2.5, "{speed} m/s at {t} s, {hz} Hz");
                last = now;
            }
        }
    }
    #[test]
    fn looks_the_same_at_every_frame_rate() {
        let pose = |hz: f32| { let mut c = Canopy::new(wing()); c.update(0.0, true, CRUISE, 0.0, false); fly(&mut c, 2.0, hz, CRUISE, 0.4); c.posed(0) };
        for hz in [30.0, 120.0] { let d = apart(&pose(60.0), &pose(hz)); assert!(d < 0.01, "{hz} Hz: {d}") }
    }
    #[test]
    fn far_ones_hold_still_and_bad_input_does_no_harm() {
        let mut c = Canopy::new(wing());
        for _ in 0..60 { c.update(1.0 / 60.0, true, CRUISE, 0.0, true) }
        let held = c.posed(0);
        for _ in 0..30 { c.update(1.0 / 60.0, true, vec3(8.0, -5.0, 24.0), 1.0, true) }
        assert_eq!(apart(&held, &c.posed(0)), 0.0);
        c.update(f32::NAN, true, Vec3::NAN, f32::INFINITY, false);
        c.update(1.0, true, CRUISE, 0.0, false);
        assert!(c.posed(0).verts.iter().all(|v| v.p().is_finite()));
        assert!(Wing::new(&[]).lods.is_empty());
    }
}
