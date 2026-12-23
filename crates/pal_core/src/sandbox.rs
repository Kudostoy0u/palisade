//! World-system vocabulary (food, fuel stops, charge pools, cargo lines, fishing) shared by sim, animation, effects, audio and UI.
//! Rules live in pal_sandbox. Owner: World systems. Things that last are read every frame from `pal_sandbox::Sandbox` as `Ambience`, `BodyPose` and
//! `SandboxHud`; things that happen once are `GameEvent::Sandbox`. New values are appended.
use crate::{game::ActorId, world::Surface};
use glam::*;

/// Colliders are `Owner::Prop(SANDBOX_PROP + i)` (chests from 0, supplies from 1 << 20, vehicles from 1 << 21).
pub const SANDBOX_PROP: u32 = 1 << 22;

/// Things to eat that lie in the landscape. Eaten on the spot, never carried.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
#[repr(u8)]
pub enum Food { #[default] Apple, Saltberry, Tincap, Cabbage }
impl Food {
    pub const ALL: [Food; 4] = [Food::Apple, Food::Saltberry, Food::Tincap, Food::Cabbage];
    pub fn name(self) -> &'static str { ["Windfall apple", "Saltberries", "Tincap mushroom", "Field cabbage"][self as usize] }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SandboxEvent {
    /// taken from the ground, eaten (`amount` restored), put down unfinished. `pos` = feet of the actor
    EatStart { actor: ActorId, food: Food, pos: Vec3 }, EatEnd { actor: ActorId, food: Food, amount: f32, shield: bool, pos: Vec3 }, EatStop { actor: ActorId, food: Food, pos: Vec3 },
    /// a fuel pump or drum was holed at `pos`; the jet that follows is `AmbienceKind::FuelLeak`
    FuelHit { tank: u32, by: Option<ActorId>, pos: Vec3, nrm: Vec3 }, /// it will blow up in `secs` (alarm, rattle, heat haze)
    FuelAlarm { tank: u32, pos: Vec3, secs: f32 }, /// it blew up; `GameEvent::Explosion` is sent too. `drum` = the small one
    FuelBlast { tank: u32, by: Option<ActorId>, pos: Vec3, radius: f32, drum: bool }, FireOut { pos: Vec3 },
    /// a slow vehicle at a pump: hose on, hose off
    RefuelStart { vehicle: u32, pos: Vec3 }, RefuelStop { vehicle: u32, pos: Vec3 },
    /// stepping into a charge pool, out of it, every half second while it restores (`amount`), and once when the shield is full
    PoolEnter { actor: ActorId, pos: Vec3 }, PoolLeave { actor: ActorId, pos: Vec3 }, PoolPulse { actor: ActorId, pos: Vec3, amount: f32 }, PoolFull { actor: ActorId, pos: Vec3 },
    /// a small brine drum broke and restored `amount` shield to everybody within `radius` who can see it
    CellBurst { by: Option<ActorId>, pos: Vec3, radius: f32, amount: f32 },
    /// cargo lines: hooked on, let go with `vel`, stopped by something in the way, and a cable that lost its support
    LineAttach { actor: ActorId, line: u32, pos: Vec3 }, LineRelease { actor: ActorId, line: u32, pos: Vec3, vel: Vec3 }, LineBlocked { actor: ActorId, line: u32, pos: Vec3 }, LineSnap { line: u32, pos: Vec3 },
}

/// What a body is busy with, besides the ordinary actions of the sim. `t` 0..1 through it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BodyPose { #[default] None, /// left hand to mouth, weapon lowered in the right; legs keep running
    Eat { food: Food, t: f32 },
    /// hanging under a cargo line by the left hand, body trailing, right hand free to shoot. `grip` (always 1.95 m above the feet) and `dir` (along the
    /// cable, the way it moves) are local to the actor: root between the feet, facing -Z, +X right. `speed` in m/s
    Ride { grip: Vec3, dir: Vec3, speed: f32 } }

/// Something that lasts and wants an effect or a sound loop this frame. `key` is stable while it lasts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ambience { pub key: u32, pub kind: AmbienceKind, pub pos: Vec3, /// direction where that makes sense, else up
    pub dir: Vec3, /// metres: radius of a fire or pool, reach of a jet, length of a hose
    pub size: f32, /// strength 0..1
    pub k: f32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum AmbienceKind { /// thin jet of fuel out of a hole, along `dir`
    FuelLeak, /// a tank about to blow: `k` rises to 1 at the blast. Warning bell, shaking, heat haze above it
    FuelAlarm, /// burning ground; `k` falls while it goes out
    Fire, /// fuel hose running from the pump at `pos` along `dir` to a vehicle
    Hose, /// a charge pool: glow, slow bubbles, hum. `k` = 1 while somebody stands in it
    Pool, /// trolley running along a cable at `pos`; `k` = share of top speed (whine, sparks when braking)
    Trolley }

/// For the local player's HUD.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct SandboxHud { /// ring in the middle of the screen: label, 0..1
    pub progress: Option<(&'static str, f32)>, /// something close by is about to blow up: (where, 0..1 of the way there)
    pub danger: Option<(Vec3, f32)>, /// the shield is being restored by a pool or drum
    pub charging: bool }

/// Surface of a sandbox prop, for impacts and footsteps.
pub const PROP_SURFACE: Surface = Surface::Metal;
