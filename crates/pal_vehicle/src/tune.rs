//! Numbers of the vehicles: geometry (shared by physics, seats, colliders and models) and driving feel.
//! Model space: origin on the ground in the middle at rest height (skiff: lowest point of the keel), nose toward -Z, +X right, metres.
use pal_core::*;

/// Gravity for vehicles: softer than the 24 of people, so jumps carry, stronger than real, so things feel heavy.
pub const GRAVITY: f32 = 15.0;

#[derive(Clone, Copy, Debug)]
pub struct Wheel { /// hub at rest
    pub hub: Vec3, pub r: f32, pub w: f32, pub steer: bool, pub drive: bool }
#[derive(Clone, Copy, Debug)]
pub struct Seat { pub role: SeatRole, /// hips of the occupant and the way the seat faces (0 = forward, + = left)
    pub hip: Vec3, pub yaw: f32, /// left and right grip, left and right sole, model space
    pub hands: [Vec3; 2], pub feet: [Vec3; 2], /// where one climbs in: -1 left, 1 right, 0 behind
    pub side: f32, /// half arc in radians around `yaw` in which this seat may shoot; 0 = never
    pub arc: f32 }

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub kind: VehicleKind, pub mass: f32, /// centre of mass
    pub com: Vec3, /// body box for inertia, broadphase and spawning (full size, and its centre)
    pub size: Vec3, pub mid: Vec3, pub wheels: &'static [Wheel], pub seats: &'static [Seat],
    /// solid body as balls (centre, radius): they slide along walls and never catch on edges
    pub balls: &'static [(Vec3, f32)],
    /// boxes other people, bullets and rays meet (centre, full size). Windows are gaps
    pub boxes: &'static [(Vec3, Vec3)],
    pub exhaust: Vec3, pub bonnet: Vec3, pub fuel_cap: Vec3,
    // ---- driving
    /// springs: travel below and above rest, damping in and out (fraction of critical), roll bar share
    pub droop: f32, pub bump: f32, pub damp_in: f32, pub damp_out: f32, pub bar: f32,
    /// greatest wheel force and power per kg (m/s2, W/kg), top speeds forward and back, brake m/s2
    pub push: f32, pub power: f32, pub top: f32, pub back: f32, pub brake: f32,
    /// steering angle at standstill and at top speed, radians; how fast the wheels turn, 1/s
    pub lock: f32, pub lock_fast: f32, pub steer_rate: f32,
    /// tyre grip on dry road: before and while sliding; share of it left at the back under the handbrake
    pub grip: f32, pub grip_slide: f32, pub hand_grip: f32, /// 0 = tyre forces act at the centre of mass (never tips over), 1 = at the ground
    pub tip: f32, pub gears: i8,
    /// wading: power fades from the first to the second depth, metres over the ground; beyond it the engine floods
    pub wade: (f32, f32),
    // ---- rules
    pub health: f32, /// seconds of full throttle in a full tank
    pub tank: f32, /// structure damage = ram * speed^2
    pub ram: f32,
}

const fn w(x: f32, y: f32, z: f32, r: f32, w: f32, steer: bool, drive: bool) -> Wheel { Wheel { hub: Vec3::new(x, y, z), r, w, steer, drive } }
const fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
const PI: f32 = std::f32::consts::PI;
const HALF: f32 = std::f32::consts::FRAC_PI_2;

pub static TRUCK: Spec = Spec {
    kind: VehicleKind::Truck, mass: 2300.0, com: v(0.0, 0.82, -0.05), size: v(2.24, 2.1, 5.8), mid: v(0.0, 1.35, 0.0),
    wheels: &[w(-0.93, 0.48, -1.78, 0.48, 0.30, true, false), w(0.93, 0.48, -1.78, 0.48, 0.30, true, false), w(-0.93, 0.48, 1.72, 0.48, 0.34, false, true), w(0.93, 0.48, 1.72, 0.48, 0.34, false, true)],
    seats: &[
        Seat { role: SeatRole::Driver, hip: v(-0.47, 1.24, -0.92), yaw: 0.0, hands: [v(-0.66, 1.56, -1.42), v(-0.28, 1.56, -1.42)], feet: [v(-0.58, 0.80, -1.60), v(-0.36, 0.80, -1.60)], side: -1.0, arc: 0.0 },
        Seat { role: SeatRole::Cab, hip: v(0.47, 1.24, -0.92), yaw: 0.0, hands: [v(0.30, 1.42, -1.38), v(0.92, 1.66, -1.10)], feet: [v(0.36, 0.80, -1.58), v(0.58, 0.80, -1.58)], side: 1.0, arc: 2.2 },
        Seat { role: SeatRole::Open, hip: v(-0.62, 1.50, 0.62), yaw: HALF, hands: [v(-0.90, 1.52, 0.95), v(-0.90, 1.52, 0.28)], feet: [v(-0.86, 1.06, 0.74), v(-0.86, 1.06, 0.50)], side: 0.0, arc: PI },
        Seat { role: SeatRole::Open, hip: v(0.62, 1.50, 0.62), yaw: -HALF, hands: [v(0.90, 1.52, 0.28), v(0.90, 1.52, 0.95)], feet: [v(0.86, 1.06, 0.50), v(0.86, 1.06, 0.74)], side: 0.0, arc: PI }],
    balls: &[(v(-0.72, 0.85, -2.48), 0.40), (v(0.0, 0.85, -2.50), 0.40), (v(0.72, 0.85, -2.48), 0.40), (v(-0.72, 0.85, 2.48), 0.40), (v(0.0, 0.85, 2.48), 0.40), (v(0.72, 0.85, 2.48), 0.40),
        (v(-0.72, 0.85, -1.25), 0.38), (v(0.72, 0.85, -1.25), 0.38), (v(-0.72, 0.85, -0.42), 0.38), (v(0.72, 0.85, -0.42), 0.38), (v(-0.72, 0.85, 0.42), 0.38), (v(0.72, 0.85, 0.42), 0.38), (v(-0.72, 0.85, 1.25), 0.38), (v(0.72, 0.85, 1.25), 0.38), (v(-0.72, 0.9, 1.9), 0.38), (v(0.72, 0.9, 1.9), 0.38),
        (v(-0.62, 1.95, -1.55), 0.38), (v(0.62, 1.95, -1.55), 0.38), (v(-0.62, 1.95, -0.75), 0.38), (v(0.62, 1.95, -0.75), 0.38), (v(-0.72, 1.12, -1.95), 0.38), (v(0.72, 1.12, -1.95), 0.38), (v(0.0, 0.80, -1.55), 0.38), (v(0.0, 0.80, -0.6), 0.38), (v(0.0, 0.80, 0.15), 0.38), (v(0.0, 0.80, 0.9), 0.38), (v(0.0, 0.80, 1.75), 0.38)],
    boxes: &[(v(0.0, 0.98, -2.35), v(2.1, 0.86, 1.0)), (v(0.0, 0.95, -1.15), v(2.16, 0.80, 1.5)), (v(0.0, 2.28, -1.15), v(1.9, 0.12, 1.5)), (v(0.0, 1.35, -0.36), v(2.0, 1.0, 0.12)),
        (v(-0.95, 1.8, -1.82), v(0.12, 0.9, 0.14)), (v(0.95, 1.8, -1.82), v(0.12, 0.9, 0.14)), (v(-0.95, 1.8, -0.42), v(0.12, 0.9, 0.16)), (v(0.95, 1.8, -0.42), v(0.12, 0.9, 0.16)),
        (v(0.0, 0.84, 1.3), v(2.2, 0.40, 3.2)), (v(-1.07, 1.2, 1.3), v(0.08, 0.36, 3.2)), (v(1.07, 1.2, 1.3), v(0.08, 0.36, 3.2)), (v(0.0, 1.2, 2.86), v(2.2, 0.36, 0.08))],
    exhaust: v(1.02, 0.55, 0.2), bonnet: v(0.0, 1.45, -2.45), fuel_cap: v(-1.12, 1.0, 0.1),
    droop: 0.20, bump: 0.17, damp_in: 0.40, damp_out: 0.55, bar: 0.05,
    push: 6.6, power: 62.0, top: 21.5, back: 7.5, brake: 13.0, lock: 0.58, lock_fast: 0.13, steer_rate: 3.6, grip: 1.08, grip_slide: 0.86, hand_grip: 0.30, tip: 0.50, gears: 4, wade: (0.75, 1.25),
    health: 1000.0, tank: 300.0, ram: 1.28 };

pub static BUGGY: Spec = Spec {
    kind: VehicleKind::Buggy, mass: 820.0, com: v(0.0, 0.52, 0.12), size: v(1.98, 1.70, 3.5), mid: v(0.0, 0.98, 0.0),
    wheels: &[w(-0.82, 0.40, -1.28, 0.40, 0.24, true, true), w(0.82, 0.40, -1.28, 0.40, 0.24, true, true), w(-0.83, 0.46, 1.14, 0.46, 0.32, false, true), w(0.83, 0.46, 1.14, 0.46, 0.32, false, true)],
    seats: &[
        Seat { role: SeatRole::Driver, hip: v(-0.35, 0.66, 0.22), yaw: 0.0, hands: [v(-0.51, 0.98, -0.30), v(-0.19, 0.98, -0.30)], feet: [v(-0.33, 0.42, -0.70), v(-0.17, 0.42, -0.70)], side: -1.0, arc: 0.0 },
        Seat { role: SeatRole::Cab, hip: v(0.35, 0.66, 0.22), yaw: 0.0, hands: [v(0.20, 0.96, -0.32), v(0.78, 1.10, -0.05)], feet: [v(0.17, 0.42, -0.70), v(0.33, 0.42, -0.70)], side: 1.0, arc: PI }],
    balls: &[(v(-0.42, 0.66, -1.42), 0.32), (v(0.0, 0.68, -1.46), 0.32), (v(0.42, 0.66, -1.42), 0.32), (v(-0.50, 0.72, 1.42), 0.32), (v(0.0, 0.72, 1.44), 0.32), (v(0.50, 0.72, 1.42), 0.32),
        (v(-0.66, 0.58, -0.62), 0.30), (v(0.66, 0.58, -0.62), 0.30), (v(-0.68, 0.58, 0.0), 0.30), (v(0.68, 0.58, 0.0), 0.30), (v(-0.66, 0.58, 0.58), 0.30), (v(0.66, 0.58, 0.58), 0.30), (v(0.0, 0.56, 0.0), 0.30),
        (v(-0.80, 0.58, -1.28), 0.18), (v(0.80, 0.58, -1.28), 0.18), (v(-0.80, 0.62, 1.14), 0.20), (v(0.80, 0.62, 1.14), 0.20), (v(-0.44, 1.46, 0.30), 0.26), (v(0.44, 1.46, 0.30), 0.26), (v(0.0, 1.42, -0.22), 0.24), (v(0.0, 1.38, 0.72), 0.24)],
    boxes: &[(v(0.0, 0.70, -1.15), v(0.95, 0.46, 1.0)), (v(0.0, 0.50, 0.0), v(1.5, 0.30, 1.5)), (v(0.0, 0.88, 1.18), v(1.1, 0.62, 0.95)), (v(0.0, 1.66, 0.22), v(1.05, 0.08, 0.9)), (v(-0.56, 1.24, 0.70), v(0.09, 0.86, 0.09)), (v(0.56, 1.24, 0.70), v(0.09, 0.86, 0.09)),
        (v(-0.82, 0.40, -1.28), v(0.24, 0.72, 0.72)), (v(0.82, 0.40, -1.28), v(0.24, 0.72, 0.72)), (v(-0.83, 0.46, 1.14), v(0.32, 0.84, 0.84)), (v(0.83, 0.46, 1.14), v(0.32, 0.84, 0.84))],
    exhaust: v(0.34, 0.92, 1.72), bonnet: v(0.0, 1.10, 1.25), fuel_cap: v(-0.47, 0.94, 0.82),
    droop: 0.22, bump: 0.24, damp_in: 0.32, damp_out: 0.48, bar: 0.10,
    push: 10.5, power: 128.0, top: 27.0, back: 9.0, brake: 15.0, lock: 0.60, lock_fast: 0.12, steer_rate: 5.5, grip: 1.22, grip_slide: 0.92, hand_grip: 0.38, tip: 0.50, gears: 4, wade: (0.55, 0.95),
    health: 650.0, tank: 240.0, ram: 0.88 };

pub static SKIFF: Spec = Spec {
    kind: VehicleKind::Skiff, mass: 560.0, com: v(0.0, 0.46, 0.30), size: v(2.0, 1.35, 5.3), mid: v(0.0, 0.66, 0.0), wheels: &[],
    seats: &[
        Seat { role: SeatRole::Driver, hip: v(-0.42, 0.66, 1.62), yaw: 0.0, hands: [v(-0.84, 0.90, 1.34), v(-0.10, 0.92, 1.86)], feet: [v(-0.52, 0.22, 1.02), v(-0.28, 0.22, 1.04)], side: -1.0, arc: 0.0 },
        // two side by side on the mid thwart, one alone in the bow: the outer hand holds the rail, the inner one the edge of the thwart
        Seat { role: SeatRole::Open, hip: v(0.36, 0.64, 0.42), yaw: 0.0, hands: [v(0.10, 0.60, 0.26), v(0.88, 0.90, 0.30)], feet: [v(0.24, 0.20, -0.10), v(0.50, 0.20, -0.10)], side: 1.0, arc: PI },
        Seat { role: SeatRole::Open, hip: v(0.0, 0.66, -0.92), yaw: 0.0, hands: [v(-0.74, 0.96, -1.10), v(0.74, 0.96, -1.10)], feet: [v(-0.14, 0.24, -1.46), v(0.14, 0.24, -1.46)], side: -1.0, arc: PI },
        Seat { role: SeatRole::Open, hip: v(-0.36, 0.64, 0.42), yaw: 0.0, hands: [v(-0.88, 0.90, 0.30), v(-0.10, 0.60, 0.26)], feet: [v(-0.50, 0.20, -0.10), v(-0.24, 0.20, -0.10)], side: -1.0, arc: PI }],
    balls: &[(v(0.0, 0.70, -2.25), 0.32), (v(-0.34, 0.60, -1.70), 0.34), (v(0.34, 0.60, -1.70), 0.34), (v(-0.60, 0.46, -0.95), 0.36), (v(0.60, 0.46, -0.95), 0.36), (v(-0.62, 0.42, -0.20), 0.36), (v(0.62, 0.42, -0.20), 0.36), (v(-0.62, 0.42, 0.55), 0.36), (v(0.62, 0.42, 0.55), 0.36),
        (v(-0.60, 0.42, 1.30), 0.36), (v(0.60, 0.42, 1.30), 0.36), (v(-0.54, 0.44, 2.05), 0.36), (v(0.54, 0.44, 2.05), 0.36), (v(0.0, 0.34, -1.0), 0.30), (v(0.0, 0.32, 0.2), 0.32), (v(0.0, 0.32, 1.5), 0.32)],
    boxes: &[(v(0.0, 0.14, 0.6), v(1.1, 0.16, 3.6)), (v(-0.88, 0.52, 0.55), v(0.12, 0.70, 3.7)), (v(0.88, 0.52, 0.55), v(0.12, 0.70, 3.7)), (v(0.0, 0.52, 2.45), v(1.7, 0.70, 0.12)), (v(-0.52, 0.62, -1.50), v(0.30, 0.62, 0.40)), (v(0.52, 0.62, -1.50), v(0.30, 0.62, 0.40)), (v(-0.34, 0.64, -1.95), v(0.36, 0.60, 0.50)), (v(0.34, 0.64, -1.95), v(0.36, 0.60, 0.50)), (v(0.0, 0.70, -2.25), v(0.5, 0.60, 0.5)), (v(0.0, 0.93, 2.60), v(0.30, 0.82, 0.46))],
    exhaust: v(0.0, 0.35, 2.75), bonnet: v(0.0, 1.2, 2.55), fuel_cap: v(0.4, 0.5, 2.1),
    droop: 0.0, bump: 0.0, damp_in: 0.0, damp_out: 0.0, bar: 0.0,
    push: 6.5, power: 66.0, top: 19.0, back: 4.5, brake: 5.0, lock: 0.62, lock_fast: 0.34, steer_rate: 4.0, grip: 0.0, grip_slide: 0.0, hand_grip: 0.0, tip: 0.0, gears: 1, wade: (99.0, 99.0),
    health: 600.0, tank: 300.0, ram: 0.70 };

pub fn spec(k: VehicleKind) -> &'static Spec { match k { VehicleKind::Truck => &TRUCK, VehicleKind::Buggy => &BUGGY, VehicleKind::Skiff => &SKIFF, VehicleKind::Plane => &PLANE } }

/// How well tyres hold, and how much the ground slows them (1/s at speed).
pub fn grip_of(s: Surface) -> (f32, f32) {
    use Surface::*;
    match s { Concrete | Brick => (1.0, 0.0), Metal => (0.92, 0.0), Wood => (0.95, 0.0), Dirt => (0.90, 0.02), Grass => (0.86, 0.04), Rock => (0.92, 0.02), Sand => (0.78, 0.10), Snow => (0.62, 0.05), Water => (0.72, 0.10), _ => (0.85, 0.03) }
}

/// "Turnstone". Only geometry and rules: how it flies stands in fly.rs. `size` is the body without the wings, so that people get in and out beside the seats and not at the wing tips.
pub static PLANE: Spec = Spec {
    kind: VehicleKind::Plane, mass: 900.0, com: v(0.0, 1.35, -0.6), size: v(1.3, 1.9, 7.2), mid: v(0.0, 1.40, 0.2),
    wheels: &[w(-1.14, 0.44, -1.30, 0.44, 0.28, false, false), w(1.14, 0.44, -1.30, 0.44, 0.28, false, false), w(0.0, 0.76, 3.45, 0.17, 0.12, true, false)],
    seats: &[
        Seat { role: SeatRole::Driver, hip: v(0.0, 1.84, 0.26), yaw: 0.0, hands: [v(-0.13, 1.92, -0.18), v(0.13, 1.92, -0.18)], feet: [v(-0.16, 1.30, -0.46), v(0.16, 1.30, -0.46)], side: -1.0, arc: 0.0 },
        Seat { role: SeatRole::Open, hip: v(0.0, 1.92, 1.44), yaw: 0.0, hands: [v(-0.44, 2.10, 1.20), v(0.44, 2.10, 1.20)], feet: [v(-0.14, 1.26, 0.92), v(0.14, 1.26, 0.92)], side: -1.0, arc: PI }],
    balls: &crate::fly::BALLS,
    boxes: &[(v(0.0, 1.50, -2.35), v(0.84, 0.92, 1.6)), (v(0.0, 1.38, 0.2), v(1.04, 0.86, 3.5)), (v(0.0, 1.62, 2.95), v(0.56, 0.62, 2.1)), (v(0.0, 2.76, -0.87), v(9.6, 0.13, 1.5)), (v(-2.1, 1.20, -0.85), v(3.2, 0.13, 1.3)), (v(2.1, 1.20, -0.85), v(3.2, 0.13, 1.3)),
        (v(0.0, 1.79, 3.66), v(3.2, 0.08, 0.92)), (v(-1.62, 2.0, 3.65), v(0.08, 1.24, 1.0)), (v(1.62, 2.0, 3.65), v(0.08, 1.24, 1.0)), (v(-1.14, 0.44, -1.3), v(0.28, 0.80, 0.80)), (v(1.14, 0.44, -1.3), v(0.28, 0.80, 0.80))],
    exhaust: v(0.58, 1.29, -0.72), bonnet: v(0.0, 1.95, -2.4), fuel_cap: v(-0.5, 1.7, -1.2),
    droop: 0.0, bump: 0.0, damp_in: 0.0, damp_out: 0.0, bar: 0.0,
    push: 6.0, power: 60.0, top: 38.0, back: 4.0, brake: 7.0, lock: 0.5, lock_fast: 0.2, steer_rate: 3.0, grip: 1.0, grip_slide: 0.8, hand_grip: 0.5, tip: 0.0, gears: 1, wade: (0.9, 1.4),
    health: 550.0, tank: 150.0, ram: 1.32 };
