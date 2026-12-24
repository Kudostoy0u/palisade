//! The match is won: cut pieces of signal-flag cloth come down once round the winner. Each falls like cloth and at its own pace, settles on whatever lies
//! under the sky there (ground, slope, roof) and stays until `Fx::clear`. No piece ever falls between the camera and the winner.
use crate::*;
use pal_core::{material::Mat, math::{noise2, smoothstep}, mesh::{MeshData, Vertex}};
use std::f32::consts::{PI, TAU};

const SHAPES: usize = 4; const POSES: usize = 3;
/// how strongly the piece is bent: in the air, just touching down, lying
const BEND: [f32; POSES] = [1.0, 0.45, 0.12];
/// few and large, or it is confetti
const PIECES: usize = 60; const REACH: f32 = 5.0; const HEIGHT: f32 = 5.5; const SWAY: f32 = 0.3;
/// no piece comes down closer than this to the line of sight, sway and size included in the reserve
const CLEAR: f32 = 1.4;
/// the lowest thread lies this far above the ground
const LIFT: f32 = 0.006;

pub(crate) struct Flag { base: Vec3, delay: f32, age: f32, scale: f32, col: Vec3, shape: usize, phase: f32, rate: f32, pace: f32, sway: Vec3, yaw: f32, roll: f32, /// height and slope of the place where it comes to lie, found when it starts
    rest: Option<(f32, Vec3)>, /// seconds since it touched down
    down: Option<f32>, prev: Option<Mat4> }

/// One cut piece, about 0.18 m long, in the XZ plane with Y up: pennant, swallowtail, slanted offcut, torn square with one corner folded over.
fn piece(shape: usize, bend: f32) -> MeshData {
    const NX: usize = 12; const NY: usize = 10; let seed = 540 + shape as u32;
    let at = |i: usize, j: usize| -> Vec3 {
        let (u, v) = (i as f32 / NX as f32 - 0.5, j as f32 / NY as f32); let fray = if j == NY { (if i % 2 == 0 { 0.5 } else { -0.5 } + noise2(vec2(i as f32 * 0.9, 3.0), seed)) * 0.005 } else { 0.0 };
        let (x, z) = match shape { 0 => (u * 0.125 * (1.0 - 0.86 * v), v * 0.185), 1 => (u * 0.115, v * (0.18 - 0.055 * (1.0 - 2.0 * u.abs()))), 2 => (u * 0.14, v * (0.105 + 0.06 * u) + 0.05 * u), _ => (u * 0.135 + 0.006 * (v * 7.0).sin(), v * 0.14) }; let (mut x, mut z) = (x, z + fray - 0.08); let mut y = 0.0;
        // the last piece keeps a corner folded back over itself
        if shape == 3 { let s = (x + z) * 0.7071 - 0.052; if s > 0.0 { x -= 1.41421 * s; z -= 1.41421 * s; let k = (s / 0.045).min(1.0); y = 0.004 + 0.012 * k * (1.0 - 0.6 * k) } }
        // a roll across the diagonal and two soft folds; none of it reaches below zero
        let d = (x * 0.8 + z * 0.6) / 0.09; y += bend * (0.034 * d * d + 0.010 * (1.0 + (x * 46.0 - z * 30.0 + shape as f32).sin()) + 0.006 * (1.0 + (z * 70.0 + x * 18.0).sin())); vec3(x, y, z)
    };
    let mut m = MeshData::new();
    for face in [1.0f32, -1.0] {
        let b = m.verts.len() as u32;
        for j in 0..=NY { for i in 0..=NX {
            let p = at(i, j); let (dx, dz) = (at((i + 1).min(NX), j) - at(i.saturating_sub(1), j), at(i, (j + 1).min(NY)) - at(i, j.saturating_sub(1))); let n = dz.cross(dx).normalize_or(Vec3::Y);
            m.verts.push(Vertex::new(p + n * 0.0006 * face, n * face, vec2(i as f32 / NX as f32 * 0.14, j as f32 / NY as f32 * 0.18)));
        } }
        for j in 0..NY as u32 { for i in 0..NX as u32 { let w = NX as u32 + 1; let (a, c) = (b + j * w + i, b + (j + 1) * w + i); if face > 0.0 { m.idx.extend([a, c, a + 1, a + 1, c, c + 1]) } else { m.idx.extend([a, a + 1, c, a + 1, c + 1, c]) } } }
    }
    let row = NX + 1; let mut m = m.paint(Mat::Fabric, [255; 3]);
    // the doubled hem with its line of stitches at the uncut side, darker threads at the frayed one, the back a little darker
    for (k, v) in m.verts.iter_mut().enumerate() { let (back, k) = (k >= row * (NY + 1), k % (row * (NY + 1))); let (i, j) = (k % row, k / row); let c = match j { 0 => 0.78, 1 => if i % 2 == 0 { 0.62 } else { 0.9 }, NY => 0.8, _ => 1.0 } * if back { 0.9 } else { 1.0 }; let c = (255.0 * c) as u8; v.col = [c, c, c, v.col[3]] }
    m
}
/// Adds the meshes of this crate. Call once, before `Fx::set_cloth`.
pub fn register(reg: &mut MeshRegistry) { for s in 0..SHAPES { for (k, b) in BEND.iter().enumerate() { reg.add_lods(&format!("fx_flag_{s}_{k}"), vec![(piece(s, *b), 80.0)], vec![]); } } }

impl Fx {
    /// Looks up the meshes of `register`. Without them `victory` does nothing.
    pub fn set_cloth(&mut self, reg: &MeshRegistry) { self.cloth = (0..SHAPES * POSES).filter_map(|i| reg.get(&format!("fx_flag_{}_{}", i / POSES, i % POSES))).collect() }
    /// Call once when the winner is shown: his feet, and the place where the camera will stand still.
    pub fn victory(&mut self, feet: Vec3, camera: Vec3) {
        self.flags.clear(); if !(ok(feet) && ok(camera)) || self.cloth.len() != SHAPES * POSES { return } let look = vec2(camera.x - feet.x, camera.z - feet.z); let l = look.length() + 1.5; let look = look.normalize_or(Vec2::Y);
        for i in 0..PIECES { for _ in 0..12 {
            let d = self.rng.in_disc() * REACH; if d.length() < 0.7 { continue } let t = d.dot(look).clamp(0.0, l); if (d - look * t).length() < CLEAR { continue }
            // navy and white carry it, coral is the accent: one in six, so that no country's flag comes to mind
            let col = match i % 12 { 0 | 7 => hex(0xF0634A, 1.0), 1 | 3 | 5 | 8 | 10 => hex(0xF2EEE4, 1.0), _ => hex(0x24345C, 1.0) } * self.r(0.9, 1.05);
            let (a, k) = (self.r(0.0, TAU), self.r(0.0, 1.0)); let base = vec3(feet.x + d.x, feet.y + HEIGHT + self.r(0.0, 1.0), feet.z + d.y); let sway = vec3(a.cos(), 0.0, a.sin()) * self.r(0.12, SWAY);
            let p = Flag { base, delay: 2.4 * k * k, age: 0.0, scale: self.r(0.7, 1.05), col, shape: i * 7 % 5 % SHAPES, phase: self.r(0.0, TAU), rate: self.r(2.2, 3.8), pace: self.r(0.75, 1.3), sway, yaw: self.r(0.0, TAU), roll: self.r(-1.0, 1.0), rest: None, down: None, prev: None }; self.flags.push(p); break
        } }
    }
    pub(crate) fn step_flags(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, open: &dyn Fn(Vec3, Vec3) -> bool, out: &mut Vec<(MeshId, Instance)>) {
        if self.flags.is_empty() { return } let mut all = std::mem::take(&mut self.flags); let view = self.view; let cloth = std::mem::take(&mut self.cloth);
        all.retain_mut(|p| {
            if p.delay > 0.0 { p.delay -= dt; return true }
            let (rest, nrm) = match p.rest { Some(r) => r, None => {
                let top = p.base.y; let land = |x: f32, z: f32| { let g = ground(x, z); let a = vec3(x, top, z); if open(a, vec3(x, g + 0.03, z)) { return g } let (mut hi, mut lo) = (top, g); for _ in 0..12 { let m = (hi + lo) * 0.5; if open(a, vec3(x, m, z)) { hi = m } else { lo = m } } hi };
                // over water, or started inside something solid: there is no place for it
                let y = land(p.base.x, p.base.z); if !y.is_finite() || y < -0.05 || y > top - 0.3 { return false }
                // the slope from two neighbours; across an edge the piece lies flat
                let e = 0.12; let (dx, dz) = (land(p.base.x + e, p.base.z) - y, land(p.base.x, p.base.z + e) - y); let n = if dx.abs().max(dz.abs()) < e * 1.6 { vec3(-dx / e, 1.0, -dz / e).normalize_or(Vec3::Y) } else { Vec3::Y }; p.rest = Some((y, n)); (y, n) } };
            let lie = Quat::from_rotation_arc(Vec3::Y, nrm) * Quat::from_rotation_y(p.yaw); let floor = vec3(p.base.x, rest, p.base.z) + nrm * LIFT;
            let (pos, rot, pose, grow) = if let Some(t) = &mut p.down { *t += dt; (floor, lie, if *t < 0.12 { 1 } else { 2 }, 1.0) } else {
                // cloth: it slides down to one side, stalls, tips over and slides the other way; sway and tilt die just above the ground
                p.age += dt; p.phase += p.rate * dt; p.yaw += p.roll * 0.8 * dt; p.base.y -= p.pace * (0.6 + 1.3 * p.phase.cos().abs()) * dt;
                if p.base.y <= rest + LIFT { p.down = Some(0.0); (floor, lie, 1, 1.0) } else {
                    let k = smoothstep(0.0, 0.9, p.base.y - rest); let u = p.sway.normalize_or(Vec3::X); let tip = -(p.phase + 0.5).cos() * 1.15 + p.roll * (p.phase * 0.37).sin() * PI * 0.8; let tilt = Quat::from_axis_angle(Vec3::Y.cross(u).normalize_or(Vec3::Z), tip * k);
                    // tilted, it needs room for its half length above the ground
                    (p.base + p.sway * p.phase.sin() * k + Vec3::Y * 0.09 * (tip * k).sin().abs(), tilt * Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Y, nrm), 1.0 - k) * Quat::from_rotation_y(p.yaw), if p.base.y - rest < 0.12 { 1 } else { 0 }, smoothstep(0.0, 0.2, p.age))
                } };
            let m = Mat4::from_scale_rotation_translation(Vec3::splat((p.scale * grow).max(0.01)), rot.normalize(), pos); let prev = p.prev.replace(m).unwrap_or(m);
            if let Some(id) = cloth.get(p.shape * POSES + pose) { if view.depth(pos, 6.0).is_some() { out.push((*id, Instance { prev, tint: p.col.extend(1.0), ..Instance::new(m) })) } } true
        }); self.flags = all; self.cloth = cloth;
    }
}
