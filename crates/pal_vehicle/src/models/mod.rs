//! Vehicle meshes, all built in code. Owner: vehicle modeller.
//!
//! Names are "vehicle/<kind>/<part>" with kind truck | buggy | skiff | plane. Every separate part is modelled around its own pivot; [`rig`] says where that
//! pivot sits in model space (origin on the ground in the middle, nose toward -Z, +X right, metres) and [`Rig::parts`] assembles the whole thing.
//!
//! Paint: `flag(1)` = main paint (near-white in the mesh, so `Instance.tint` IS the colour), `flag(2)` = trim paint (cream in the mesh; `tint2` = 1 leaves it cream).
//! Suggested colours: [`Rig::paints`]. The renderer tints flagless meshes as a whole, so every mesh here carries at least one flagged vertex: the same tint may be passed to all parts.
mod buggy;
mod kit;
mod plane;
mod skiff;
mod truck;
use pal_core::*;

/// Where the loose parts of one vehicle sit. Wheel order is that of `tune::Spec::wheels` (front left, front right, rear left, rear right).
#[derive(Clone, Copy, Debug)]
pub struct Rig {
    pub kind: VehicleKind, /// "truck" | "buggy" | "skiff": the middle of the mesh names
    pub name: &'static str,
    /// wheel hubs at rest, same as tune.rs
    pub hubs: &'static [Vec3],
    /// steering wheel: pivot (centre of the rim), lean of its axis (rotation about X; axis = local +Y pointing at the driver), rim radius, turns of the wheel per turn of the road wheels
    pub steer: Option<(Vec3, f32, f32, f32)>,
    /// front hinges of the left and right door (vertical axis) and how far they open, radians
    pub doors: Option<([Vec3; 2], f32)>,
    /// bottom hinge of the tailgate (axis along X) and how far it drops
    pub tail: Option<(Vec3, f32)>,
    /// inner pivots of the suspension arms (axis along Z), in wheel order. The arm mesh runs along +X to the hub; left ones are turned 180 degrees about Y
    pub arms: &'static [Vec3],
    /// coil springs, in wheel order: fixed top eye in model space, and the lower eye in ARM space (+X outward, before the 180 degree turn)
    pub springs: &'static [(Vec3, Vec3)],
    /// length the spring mesh was modelled at (along -Y from its top eye); stretch Y by real / this
    pub spring_len: [f32; 2],
    /// outboard motor: steering pivot on the transom (axis Y) and greatest swing
    pub motor: Option<(Vec3, f32)>,
    /// screw shaft in MOTOR space (axis Z)
    pub screw: Option<Vec3>,
    /// suggested paint: (main for `tint`, trim for `tint2`), linear multipliers
    pub paints: &'static [([f32; 3], [f32; 3])],
}

/// Everything that moves. All zeros = parked and whole.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose { /// road wheels or motor, radians, positive = left turn
    pub steer: f32, /// wheel travel from rest, metres, up positive, and spin about the axle (positive = rolling forward)
    pub lift: [f32; 4], pub spin: [f32; 4], /// 0..1
    pub doors: [f32; 2], pub tail: f32, /// screw angle
    pub screw: f32, /// as `VehicleSnapshot::stage`: 0 whole, 1 battered, 2 and 3 body_worn2, 4 wreck
    pub stage: u8, pub lights: bool, pub brake: bool }

const HALF_TURN: Quat = Quat::from_xyzw(0.0, 1.0, 0.0, 0.0);
fn at(p: Vec3, q: Quat) -> Mat4 { Mat4::from_rotation_translation(q, p) }

impl Rig {
    pub fn mesh(&self, part: &str) -> String { format!("vehicle/{}/{part}", self.name) }
    /// Body mesh for a condition stage.
    pub fn body(stage: u8) -> &'static str { match stage { 0 => "body", 1 => "body_worn1", 2 | 3 => "body_worn2", _ => "wreck" } }
    /// Steering wheel, `turn` = angle of the ROAD wheels (positive left).
    pub fn steer_xf(&self, turn: f32) -> Mat4 { self.steer.map_or(Mat4::IDENTITY, |(p, lean, _, ratio)| at(p, Quat::from_rotation_x(lean) * Quat::from_rotation_y(turn * ratio))) }
    /// i = 0 left, 1 right; `open` 0..1.
    pub fn door_xf(&self, i: usize, open: f32) -> Mat4 { self.doors.map_or(Mat4::IDENTITY, |(h, a)| at(h[i.min(1)], Quat::from_rotation_y(if i == 0 { -a } else { a } * open))) }
    pub fn tail_xf(&self, open: f32) -> Mat4 { self.tail.map_or(Mat4::IDENTITY, |(h, a)| at(h, Quat::from_rotation_x(a * open))) }
    /// Road wheel i. Left wheels are the same mesh turned half round, so their outer face looks to -X.
    pub fn wheel_xf(&self, i: usize, steer: f32, lift: f32, spin: f32) -> Mat4 {
        let Some(h) = self.hubs.get(i) else { return Mat4::IDENTITY }; let left = i % 2 == 0; let yaw = Quat::from_rotation_y(if i < 2 { steer } else { 0.0 });
        at(*h + Vec3::Y * lift, yaw * Quat::from_rotation_x(-spin) * if left { HALF_TURN } else { Quat::IDENTITY })
    }
    /// Swing of arm i, radians, for a wheel lifted by `lift`.
    pub fn arm_angle(&self, i: usize, lift: f32) -> f32 { match (self.arms.get(i), self.hubs.get(i)) { (Some(a), Some(h)) => { let (dx, dy) = ((h.x - a.x).abs(), h.y - a.y); let l = dx.hypot(dy); ((dy + lift) / l).clamp(-0.98, 0.98).asin() - (dy / l).asin() } _ => 0.0 } }
    pub fn arm_xf(&self, i: usize, lift: f32) -> Mat4 { let Some(a) = self.arms.get(i) else { return Mat4::IDENTITY }; at(*a, if i % 2 == 0 { HALF_TURN } else { Quat::IDENTITY } * Quat::from_rotation_z(self.arm_angle(i, lift))) }
    /// Spring i, stretched from its fixed top eye to the arm.
    pub fn spring_xf(&self, i: usize, lift: f32) -> Mat4 {
        let Some((top, foot)) = self.springs.get(i) else { return Mat4::IDENTITY }; let d = self.arm_xf(i, lift).transform_point3(*foot) - *top; let l = d.length().max(1e-3);
        Mat4::from_scale_rotation_translation(vec3(1.0, l / self.spring_len[usize::from(i > 1)], 1.0), Quat::from_rotation_arc(-Vec3::Y, d / l), *top)
    }
    /// The motor swings against the turn: screw to the right pushes the stern right and the bow left.
    pub fn motor_xf(&self, steer: f32) -> Mat4 { self.motor.map_or(Mat4::IDENTITY, |(p, m)| at(p, Quat::from_rotation_y((-steer).clamp(-m, m)))) }
    pub fn screw_xf(&self, steer: f32, angle: f32) -> Mat4 { self.motor_xf(steer) * at(self.screw.unwrap_or(Vec3::ZERO), Quat::from_rotation_z(angle)) }
    /// Every mesh of the vehicle in this pose with its place in model space. `glass` comes last (it is blended).
    pub fn parts(&self, p: &Pose, mut f: impl FnMut(&'static str, Mat4)) {
        f(Self::body(p.stage), Mat4::IDENTITY); if p.stage > 3 { return }
        for i in 0..self.hubs.len() { f(if i < 2 { "wheel_f" } else { "wheel_r" }, self.wheel_xf(i, p.steer, p.lift[i.min(3)], p.spin[i.min(3)])) }
        for i in 0..self.arms.len() { f(if i < 2 { "arm_f" } else { "arm_r" }, self.arm_xf(i, p.lift[i.min(3)])) }
        for i in 0..self.springs.len() { f(if i < 2 { "spring_f" } else { "spring_r" }, self.spring_xf(i, p.lift[i.min(3)])) }
        if self.steer.is_some() { f("steer", self.steer_xf(p.steer)) }
        if self.doors.is_some() { if p.stage < 2 { f("door_l", self.door_xf(0, p.doors[0])); f("door_r", self.door_xf(1, p.doors[1])) } else { f("door_l_worn", self.door_xf(0, p.doors[0])) } }
        if self.tail.is_some() { f(if p.stage < 2 { "tailgate" } else { "tailgate_worn" }, self.tail_xf(p.tail)) }
        if self.motor.is_some() { f(if p.stage < 2 { "motor" } else { "motor_worn" }, self.motor_xf(p.steer)); f("screw", self.screw_xf(p.steer, p.screw)) }
        if p.lights { f("lights", Mat4::IDENTITY) } if p.brake { f("brake", Mat4::IDENTITY) }
        if p.stage < 2 && self.kind != VehicleKind::Skiff { f("glass", Mat4::IDENTITY) }
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
const CREAM: [f32; 3] = [1.0, 1.0, 1.0];
pub static TRUCK: Rig = Rig { kind: VehicleKind::Truck, name: "truck", hubs: &[v(-0.93, 0.48, -1.78), v(0.93, 0.48, -1.78), v(-0.93, 0.48, 1.72), v(0.93, 0.48, 1.72)],
    steer: Some((v(-0.47, 1.56, -1.42), 0.62, 0.20, 2.6)), doors: Some(([v(-1.055, 1.10, -1.60), v(1.055, 1.10, -1.60)], 1.15)), tail: Some((v(0.0, 1.03, 2.83), 1.5708)),
    arms: &[], springs: &[], spring_len: [1.0; 2], motor: None, screw: None,
    paints: &[([0.700, 0.330, 0.045], CREAM), ([0.130, 0.260, 0.420], CREAM), ([0.860, 0.125, 0.058], CREAM), ([0.030, 0.330, 0.320], CREAM)] };
pub static BUGGY: Rig = Rig { kind: VehicleKind::Buggy, name: "buggy", hubs: &[v(-0.82, 0.40, -1.28), v(0.82, 0.40, -1.28), v(-0.83, 0.46, 1.14), v(0.83, 0.46, 1.14)],
    steer: Some((v(-0.35, 0.98, -0.30), 1.05, 0.165, 2.2)), doors: None, tail: None,
    arms: &[v(-0.27, 0.42, -1.28), v(0.27, 0.42, -1.28), v(-0.30, 0.48, 1.14), v(0.30, 0.48, 1.14)],
    springs: &[(v(-0.36, 0.90, -1.20), v(0.30, 0.03, 0.08)), (v(0.36, 0.90, -1.20), v(0.30, 0.03, -0.08)), (v(-0.42, 1.06, 1.00), v(0.27, 0.03, 0.14)), (v(0.42, 1.06, 1.00), v(0.27, 0.03, -0.14))], spring_len: [0.50, 0.60],
    motor: None, screw: None, paints: &[([0.880, 0.130, 0.055], CREAM), ([0.270, 0.370, 0.160], CREAM), ([0.720, 0.360, 0.040], CREAM), ([0.130, 0.240, 0.460], CREAM)] };
pub static SKIFF: Rig = Rig { kind: VehicleKind::Skiff, name: "skiff", hubs: &[], steer: None, doors: None, tail: None, arms: &[], springs: &[], spring_len: [1.0; 2],
    motor: Some((v(0.0, 0.80, 2.56), 0.62)), screw: Some(v(0.0, -0.70, 0.24)),
    paints: &[([0.110, 0.200, 0.420], CREAM), ([0.700, 0.360, 0.045], CREAM), ([0.330, 0.420, 0.170], CREAM), ([0.030, 0.330, 0.320], CREAM)] };
/// `motor` is the engine in the open nose (it does not swing), `screw` the propeller, `brake` the glow of hot gun barrels.
pub static PLANE: Rig = Rig { kind: VehicleKind::Plane, name: "plane", hubs: &[v(-1.14, 0.44, -1.30), v(1.14, 0.44, -1.30), v(0.0, 0.76, 3.45)], steer: None, doors: None, tail: None, arms: &[], springs: &[], spring_len: [1.0; 2],
    motor: Some((v(0.0, 1.52, -2.36), 0.0)), screw: Some(v(0.0, 0.0, -0.94)),
    paints: &[([0.030, 0.330, 0.320], CREAM), ([0.700, 0.360, 0.045], CREAM), ([0.330, 0.420, 0.170], CREAM)] };
/// Layout of the loose parts of one kind.
pub fn rig(k: VehicleKind) -> &'static Rig { match k { VehicleKind::Truck => &TRUCK, VehicleKind::Buggy => &BUGGY, VehicleKind::Skiff => &SKIFF, VehicleKind::Plane => &PLANE } }

/// All vehicle meshes, built in parallel, registered in a fixed order. From LOD2 on a vehicle is one single mesh: see [`join_far`].
pub fn register(reg: &mut MeshRegistry) {
    use rayon::prelude::*;
    let jobs: Vec<kit::Part> = truck::PARTS.iter().chain(buggy::PARTS).chain(skiff::PARTS).chain(plane::PARTS).copied().collect();
    let mut done: Vec<Vec<(MeshData, f32)>> = jobs.par_iter().map(kit::build).collect(); for k in VehicleKind::ALL { join_far(rig(k), &jobs, &mut done) }
    for (j, l) in jobs.iter().zip(done) { reg.add_lods(j.name, l, vec![]); }
}
/// Third version of each body = the whole parked vehicle in one mesh. The loose parts keep an empty third version, so that their shadow comes from the whole one too, and end a little behind the
/// body's switch: a part's own centre may be nearer to the camera or farther away than the body's, and while both fade there must never be a hole. The steering wheel ends before that, `lights` and `brake` stay apart.
fn join_far(r: &Rig, jobs: &[kit::Part], done: &mut [Vec<(MeshData, f32)>]) {
    let find = |n: &str| { let n = r.mesh(n); jobs.iter().position(|j| j.name == n) }; let mid = |l: &[(MeshData, f32)]| l.first().map_or(Vec3::ZERO, |m| { let (a, b) = m.0.bounds(); (a + b) * 0.5 });
    let mut loose: Vec<(usize, f32)> = vec![]; let mut whole = vec![];
    for stage in 0..3u8 {
        let Some(b) = find(Rig::body(stage)) else { continue }; let Some((body, _)) = done[b].get(2) else { continue }; let mut m = body.clone(); let c = mid(&done[b]);
        r.parts(&Pose { stage, ..Default::default() }, |n, x| { if n == Rig::body(stage) || n == "steer" { return } let Some(i) = find(n) else { return }; let Some((p, _)) = done[i].get(2) else { return };
            let mut p = p.clone(); p.idx = p.idx.chunks_exact(3).filter(|t| t[0] != t[1] || t[1] != t[2]).flatten().copied().collect(); m.append(&p.compact().transform(x));
            let far = done[b][1].1 + ((x.transform_point3(mid(&done[i])).distance(c) + 0.5) / 0.9).ceil(); match loose.iter_mut().find(|q| q.0 == i) { Some(q) => q.1 = q.1.max(far), None => loose.push((i, far)) } });
        whole.push((b, m));
    }
    for (b, m) in whole { done[b][2].0 = m } for (i, far) in loose { let l = &mut done[i]; if l.len() > 2 { l[1].1 = far; l[2] = (MeshData::new(), far) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The far mesh reaches as far as the assembled vehicle in every direction, and stays inside the sphere the renderer culls the body by, give or take 20 cm (the outboard motor: three pixels at the switch).
    #[test]
    fn far_mesh_reaches_as_far_as_the_parts() {
        let mut reg = MeshRegistry::new(); register(&mut reg); let mut short = vec![];
        for k in VehicleKind::ALL { let r = rig(k); for stage in 0..3u8 {
            let lod = |n: &str, l: usize| reg.get(&r.mesh(n)).map(|i| &reg.asset(i).lods[l]).expect("mesh"); let mut near = MeshData::new(); r.parts(&Pose { stage, ..Default::default() }, |n, x| { near.append(&lod(n, 1).clone().transform(x)); }); let far = lod(Rig::body(stage), 2);
            let reach = |m: &MeshData, d: Vec3| m.idx.iter().map(|i| m.verts[*i as usize].p().dot(d)).fold(f32::MIN, f32::max);
            for y in -4..=4 { for a in 0..if i32::abs(y) == 4 { 1 } else { 24 } { let (e, a) = (y as f32 / 8.0 * std::f32::consts::PI, a as f32 / 24.0 * std::f32::consts::TAU); let d = vec3(e.cos() * a.cos(), e.sin(), e.cos() * a.sin()); let gap = reach(&near, d) - reach(far, d); if gap.abs() >= 0.05 { short.push(format!("{} stage {stage} toward {d:.2}: {:.1} cm", r.name, gap * 100.0)) } } }
            let a = reg.asset(reg.get(&r.mesh(Rig::body(stage))).expect("body")); let (c, q) = ((a.min + a.max) * 0.5, (a.max - a.min).length() * 0.5); let out = far.verts.iter().map(|v| v.p().distance(c)).fold(0.0, f32::max); assert!(out < q + 0.20, "{} stage {stage}: {out:.2} m of {q:.2} m", r.name);
        } }
        assert!(short.is_empty(), "{}", short.join("\n"));
    }
}
