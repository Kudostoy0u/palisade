//! Vehicle vocabulary shared by sim, AI, camera, animation, effects, audio and UI. Rules and physics live in pal_vehicle. Owner: Vehicles.
//! Things that last (engine, skid, smoke, wake) are read every frame from `VehicleSnapshot`; things that happen once are `GameEvent::Vehicle`.
use crate::{game::ActorId, world::Surface};
use glam::*;

pub type VehicleId = u32;
/// Vehicle colliders are `Owner::Prop(VEHICLE_PROP + id)`, up to but not including `VEHICLE_PROP_END` (chests start at 0, supplies at 1 << 20, world systems at 1 << 22).
pub const VEHICLE_PROP: u32 = 1 << 21;
pub const VEHICLE_PROP_END: u32 = 1 << 22;
/// The vehicle a collider belongs to.
pub fn vehicle_of(o: crate::phys::Owner) -> Option<VehicleId> { match o { crate::phys::Owner::Prop(i) if (VEHICLE_PROP..VEHICLE_PROP_END).contains(&i) => Some(i - VEHICLE_PROP), _ => None } }
pub const MAX_SEATS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
#[repr(u8)]
pub enum VehicleKind { /// "Stevedore": flatbed work truck, 4 seats
    #[default] Truck, /// "Sandhopper": light buggy, 2 seats
    Buggy, /// "Dabchick": open motor boat, 3 seats
    Skiff, /// "Turnstone": two-seat biplane with a gun in each root of the lower wing
    Plane }
impl VehicleKind {
    pub const ALL: [VehicleKind; 4] = [VehicleKind::Truck, VehicleKind::Buggy, VehicleKind::Skiff, VehicleKind::Plane];
    pub fn name(self) -> &'static str { ["Stevedore", "Sandhopper", "Dabchick", "Turnstone"][self as usize] }
    pub fn seats(self) -> usize { [4, 2, 4, 2][self as usize] }
}
/// What the body of an occupant does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
#[repr(u8)]
pub enum SeatRole { /// hands on the wheel or tiller, never shoots
    #[default] Driver, /// upright on a car seat, shoots through the side window or over the frame
    Cab, /// low on the open bed or a thwart, legs forward, one hand on a rail when idle, shoots all round
    Open }

/// How to draw one occupant. Vectors named "local" are in the character's own space (root between the feet, facing -Z, +X right).
#[derive(Clone, Copy, Debug, Default)]
pub struct SeatPose {
    /// world position and attitude of the character root; the hips sit at `hip` (local). Not upright on a slope: the body follows the vehicle
    pub pos: Vec3, pub rot: Quat, pub hip: Vec3, pub role: SeatRole, pub vehicle: VehicleId, pub kind: VehicleKind, pub seat: u8,
    /// -1 full right .. 1 full left
    pub steer: f32, /// local grip points: left hand, right hand (wheel rim, tiller, or rail)
    pub hands: [Vec3; 2], /// local soles: left, right
    pub feet: [Vec3; 2], /// felt acceleration in g, local: lean against it
    pub sway: Vec3, /// 0..1 through climbing in, 1 = seated. The sim already counts the actor as seated
    pub enter: f32, /// which side the climb starts from: -1 left, 1 right (local), 0 from behind
    pub side: f32,
    /// this seat may shoot now (view inside its arc)
    pub can_fire: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VehicleEvent {
    Enter { vehicle: VehicleId, actor: ActorId, seat: u8, pos: Vec3 }, Exit { vehicle: VehicleId, actor: ActorId, pos: Vec3 }, SeatChange { vehicle: VehicleId, actor: ActorId, seat: u8 },
    EngineStart { vehicle: VehicleId, pos: Vec3 }, EngineStop { vehicle: VehicleId, pos: Vec3 }, /// out of fuel or flooded
    EngineStall { vehicle: VehicleId, pos: Vec3 }, Shift { vehicle: VehicleId, gear: i8, pos: Vec3 }, Horn { vehicle: VehicleId, on: bool, pos: Vec3 },
    /// the body hit something solid; `speed` = closing speed along the normal, m/s
    Impact { vehicle: VehicleId, pos: Vec3, nrm: Vec3, speed: f32, surface: Surface },
    /// drove through a piece or prop; its own destroyed event follows
    Smash { vehicle: VehicleId, pos: Vec3, dir: Vec3, speed: f32, surface: Surface },
    /// wheels back on the ground after `air` seconds
    Land { vehicle: VehicleId, pos: Vec3, speed: f32, air: f32, surface: Surface }, Splash { vehicle: VehicleId, pos: Vec3, speed: f32 },
    Ram { vehicle: VehicleId, actor: ActorId, by: Option<ActorId>, pos: Vec3, dir: Vec3, speed: f32 },
    /// 0 whole, 1 battered, 2 smoking, 3 burning, 4 wreck
    Condition { vehicle: VehicleId, stage: u8, pos: Vec3 }, /// blows up in `secs`
    FireWarning { vehicle: VehicleId, secs: f32, pos: Vec3 }, /// `GameEvent::Explosion` is sent too
    WreckBlast { vehicle: VehicleId, kind: VehicleKind, pos: Vec3 }, Recover { vehicle: VehicleId, pos: Vec3 }, Refuelled { vehicle: VehicleId, fuel: f32, pos: Vec3 },
    /// a plane leaves the ground
    LiftOff { vehicle: VehicleId, pos: Vec3, speed: f32 },
    /// a fixed gun of a plane begins to turn (`on`), or stops; the first shot comes 0.4 s later: the warning for those in front of it
    GunSpin { vehicle: VehicleId, on: bool, pos: Vec3 },
    /// one shot of it, tracer from `muzzle` to `to`
    Gun { vehicle: VehicleId, actor: ActorId, left: bool, muzzle: Vec3, to: Vec3 },
}

/// One wheel, or for the skiff: 0 bow left, 1 bow right, 2 stern, 3 screw.
#[derive(Clone, Copy, Debug, Default)]
pub struct WheelSnapshot { /// contact point on the ground or water, or the lowest point of the tyre in the air
    pub contact: Vec3, pub nrm: Vec3, pub grounded: bool, pub surface: Option<Surface>, /// 0..1 how hard it slides (dust, skid mark, squeal)
    pub skid: f32, /// share of the weight on it, 1 = parked
    pub load: f32 }
/// Everything effects, sound and the HUD need to know about one vehicle this tick.
#[derive(Clone, Copy, Debug)]
pub struct VehicleSnapshot {
    pub id: VehicleId, pub kind: VehicleKind, /// middle of the body
    pub pos: Vec3, pub rot: Quat, pub vel: Vec3, pub occupied: bool, pub driver: Option<ActorId>,
    pub engine: bool, /// 0 idle .. 1 red line
    pub rpm: f32, /// 0 coasting .. 1 full throttle; -1..0 engine braking
    pub load: f32, /// -1 reverse, 0 neutral, 1..
    pub gear: i8, pub wheels: [WheelSnapshot; 4], pub airborne: bool, pub brake: bool, pub horn: bool, pub lights: bool,
    /// metres of water over the ground contact (land vehicles); 0..1 planing (skiff) in `plane`
    pub wade: f32, pub plane: f32, /// 0..1
    pub health: f32, pub fuel: f32, /// as `VehicleEvent::Condition`
    pub stage: u8, /// seconds to the blast while burning
    pub fuse: Option<f32>, /// world points: exhaust tip, bonnet (smoke), and the middle of the fire
    pub exhaust: Vec3, pub bonnet: Vec3 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SeatView { pub taken: bool, pub me: bool, pub role: SeatRole }
/// What only the pilot of a plane needs, beside `VehicleHud`: where the guns really shoot, how hot they are, how high he is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PilotHud { pub rotor: bool, /// point in the world both guns hit now
    pub aim: Vec3, /// metres above ground or water
    pub height: f32, /// 0..1, and too hot to fire
    pub heat: f32, pub hot: bool, /// 0..1, they fire at 1
    pub spin: f32, /// 0..1 how hot the boost is, and locked until it is cool
    pub boost: f32, pub boost_hot: bool, /// too slow to stay up
    pub stall: bool, /// off the ground
    pub flying: bool, /// m/s downwards; a landing is soft up to 6 and a crash from 10
    pub fall: f32 }
/// HUD data for the local player while seated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleHud { pub disc: u8, pub boosting: bool, pub kind: VehicleKind, /// km/h, unsigned
    pub speed: f32, /// -1, 0, 1..
    pub gear: i8, pub rpm: f32, /// 0..1
    pub fuel: f32, pub health: f32, pub stage: u8, pub fuse: Option<f32>, pub seats: [SeatView; MAX_SEATS], pub seat_count: u8, /// this seat may shoot
    pub can_fire: bool, /// on its side: "hold jump to right it"
    pub flipped: bool, pub flooded: bool }
