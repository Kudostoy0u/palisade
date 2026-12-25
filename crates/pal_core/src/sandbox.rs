//! World-system vocabulary (food, fuel stops, charge pools, cargo lines, fishing) shared by sim, animation, effects, audio and UI.
//! Rules live in pal_sandbox. Owner: World systems. Things that last are read every frame from `pal_sandbox::Sandbox` as `Ambience`, `BodyPose` and
//! `SandboxHud`; things that happen once are `GameEvent::Sandbox`. New values are appended.
use crate::{game::{ActorId, ItemKind}, world::Surface};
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
    /// fishing. The rod swings (`pos` = its tip, `vel` = of the lure); the lure comes down in water or on something solid; the line is drawn in empty
    CastOut { actor: ActorId, pos: Vec3, vel: Vec3 }, LureDown { actor: ActorId, pos: Vec3, water: bool }, LureBack { actor: ActorId, pos: Vec3 },
    /// a small tug that is no bite yet, the bite (the float goes under: press now), hooked, the fish pulls hard for half a second. `pos` = the float
    FishNibble { actor: ActorId, pos: Vec3 }, FishBite { actor: ActorId, pos: Vec3 }, FishHook { actor: ActorId, pos: Vec3 }, FishPull { actor: ActorId, pos: Vec3 },
    /// it got away; `snapped` = the line broke. / It leaves the water at `pos` and is in the hand half a second later; `item` may also be a weapon
    FishLost { actor: ActorId, pos: Vec3, snapped: bool }, FishLanded { actor: ActorId, item: ItemKind, pos: Vec3 },
    /// a rod was taken from a rack; a fish with a timed effect was eaten (`secs` it lasts)
    RodTaken { actor: ActorId, pos: Vec3 }, FishEffect { actor: ActorId, item: ItemKind, secs: f32 },
    /// the roof of a fuel stop groans and will lie on the ground after `secs`; now it does. `pos` = middle of the slab, `half` = its half extents, `rot` = how it lies (tilted once it is down)
    RoofBreak { pos: Vec3, half: Vec3, rot: Quat, secs: f32 }, RoofDown { pos: Vec3, half: Vec3, rot: Quat },
    /// a buried cache: one blow with the pickaxe (`left` until it is up), the tin is up, and the chart in it shows another cache at `pos`
    Dig { actor: ActorId, pos: Vec3, left: u8 }, /// the rod goes back: winding up begins (0.9 s to full power, or cancelled)
    CastWind { actor: ActorId, pos: Vec3 },
    CacheOpen { actor: ActorId, pos: Vec3 }, ChartFound { actor: ActorId, pos: Vec3 },
    /// grappler: fired from `pos`, the hook is in something at `pos`, it comes back empty, its owner lets go with `vel`
    HookShot { actor: ActorId, pos: Vec3, vel: Vec3 }, HookBite { actor: ActorId, pos: Vec3, nrm: Vec3 }, HookMiss { actor: ActorId, pos: Vec3 }, HookOff { actor: ActorId, pos: Vec3, vel: Vec3 },
    /// thrown up by a trampoline, or by a Launch Pad or blowhole (`pad`: the glider may open). A pad is set down, a pad goes to pieces.
    Launched { actor: ActorId, pos: Vec3, vel: Vec3, pad: bool }, PadPlaced { actor: ActorId, pos: Vec3 }, PadBroken { pos: Vec3 },
    /// a blowhole gurgles for `secs`, then (`jet`) throws a column of spray about 20 m high for `secs`
    Blowhole { pos: Vec3, jet: bool, secs: f32 },
    /// a driftwood fire is lit (for others in earshot too), and has burnt down
    FireLit { actor: ActorId, pos: Vec3 }, FireDown { pos: Vec3 },
    /// this one has just seen the circle after the next one on the Squall Table, before everybody else; `pos` = where the needle hangs
    SquallSeen { actor: ActorId, pos: Vec3 },
}

/// Where an angler is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FishStage { /// rod back, winding up
    #[default] Charge, /// the lure is in the air
    Fly, /// float on the water
    Wait, /// float under water, for a moment
    Bite, /// fish on the hook
    Reel, /// the catch flies to the hand
    Land, /// it is in the bag and held up for a second; ends at once when the hands are needed
    Show }

/// What a body is busy with, besides the ordinary actions of the sim. `t` 0..1 through it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BodyPose { #[default] None, /// left hand to mouth, weapon lowered in the right; legs keep running
    Eat { food: Food, t: f32 },
    /// hanging under a cargo line by the left hand, body trailing, right hand free to shoot. `grip` (always 1.95 m above the feet) and `dir` (along the
    /// cable, the way it moves) are local to the actor: root between the feet, facing -Z, +X right. `speed` in m/s
    Ride { grip: Vec3, dir: Vec3, speed: f32 },
    /// both hands on the rod. `k`: how far it is wound up (Charge), how far it bends (Reel), else 0; `t` = seconds in this stage; `lure` local like `grip`
    Fish { stage: FishStage, t: f32, k: f32, lure: Vec3 },
    /// grappler out: `to` = the hook, local like `grip`. `pull`: the line is taut, both hands on the gun, body stretched behind it and trailing
    Hook { to: Vec3, pull: bool } }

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
    Trolley, /// good fishing spot on the water, `size` across: rings, bubbles, a shadow. `k` = how much is left in it
    Ripple, /// fishing reel under load at the angler; `k` = strain of the line
    Reel, /// driftwood fire: crackle, flames about 1 m high, light, sparks, and a pale column of smoke that everybody sees over the trees. `k` 0..1 rises when it is lit and falls while it burns down
    Campfire, /// the grappler pulls its owner: `k` = share of full speed, `size` 1
    Winch, /// a blowhole at rest: dark wet ground with puddles round it, `size` metres from its middle, a little steam. `k` rises from 0 after a jet to 1 at the next one
    Blowhole, /// lamp over the Squall Table: `k` 0..1 = somebody stands there. Warm light through the windows, seen from outside
    TableLamp }

/// For the local player's HUD.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct SandboxHud { /// ring in the middle of the screen: label, 0..1
    pub progress: Option<(&'static str, f32)>, /// something close by is about to blow up: (where, 0..1 of the way there)
    pub danger: Option<(Vec3, f32)>, /// the shield is being restored by a pool or drum
    pub charging: bool, /// rod in use, see `FishHud`
    pub fish: Option<FishHud>, /// fish effects that run: which one, seconds left, share left 0..1
    pub effects: [Option<(ItemKind, f32, f32)>; 3], /// a torn chart shows a buried cache here: for the map and a mark in the world
    pub chart: Option<Vec3>, /// the circle after the next one (middle, radius), learnt at the Squall Table: a thin ring on this player's map only. Never send it to anybody else
    pub next_ring: Option<(Vec2, f32)>, /// grappler in hand and ready: is there something under the crosshair that the hook reaches?
    pub hook: Option<bool>, /// thrown high: jump opens the glider
    pub glide: bool, /// beside a fire and getting better
    pub warm: bool, /// closed lockers that a Glass Perch shows through walls to the one who ate it: middle of each, nearest first. Never send them to anybody else
    pub lockers: [Option<Vec3>; 12] }
/// `power` 0..1 while winding up. While reeling: `strain` breaks the line at 1 and `done` lands the fish at 1; `pull` = the fish is pulling hard, let go.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FishHud { pub stage: FishStage, pub power: f32, pub strain: f32, pub done: f32, pub pull: bool, /// what came up, during `Land` and `Show`; may also be a weapon
    pub caught: Option<ItemKind> }

/// Surface of a sandbox prop, for impacts and footsteps.
pub const PROP_SURFACE: Surface = Surface::Metal;
