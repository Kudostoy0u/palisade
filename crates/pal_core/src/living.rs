//! Living-world vocabulary (doors; small containers, breaking furniture, falling trees and animals follow). Rules live in pal_living. Owner: Living world.
//! Things that move are read every frame from `pal_living::Living`; things that happen once are `GameEvent::Living`. New values are appended.
use crate::{game::ActorId, world::Surface};
use glam::*;

/// `door` = index into WorldData.objects, `pos` = middle of the leaf where it is at that moment, `loud` 0..1 (a crouching hand .. a slam).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LivingEvent {
    /// The latch gives and the leaf starts to swing. `burst` = run open at a sprint: a bang, and the leaf slams against its stop.
    DoorOpen { door: u32, actor: Option<ActorId>, pos: Vec3, surface: Surface, burst: bool, loud: f32 },
    /// starts to swing shut
    DoorClose { door: u32, actor: Option<ActorId>, pos: Vec3, surface: Surface, loud: f32 },
    /// reached the frame: latch click and a thud
    DoorShut { door: u32, pos: Vec3, surface: Surface, loud: f32 },
    /// reached its open stop
    DoorStop { door: u32, pos: Vec3, surface: Surface, loud: f32 },
    /// somebody walked into a closed door: knuckles on wood
    DoorKnock { door: u32, actor: ActorId, pos: Vec3, surface: Surface },
    /// the use key met a door that something solid holds: a short rattle
    DoorRattle { door: u32, actor: ActorId, pos: Vec3, surface: Surface },
    /// somebody starts to rummage in a small container: about 0.9 s of rustling, unless they let go
    SearchStart { object: u32, what: StoreKind, actor: ActorId, pos: Vec3 },
    /// it is open and stays open; what was in it drops at the same moment
    SearchDone { object: u32, what: StoreKind, actor: ActorId, pos: Vec3 },
    /// Furniture came apart, in the same tick as its `ObjectDestroyed`: what was in it, for the second sound and the dust of its own kind. `pos` = middle.
    Broke { object: u32, what: BreakKind, pos: Vec3, half: Vec3 },
    /// A tree is cut through: it leans and cracks for 0.4 s, then falls along `dir`. Comes directly before the `ObjectDestroyed` of the same object,
    /// so whoever draws or plays it can leave out the ordinary burst. `pos` = middle of the cut, `radius` = of the trunk there
    TreeCrack { object: u32, pos: Vec3, dir: Vec3, height: f32, radius: f32 },
    /// the lean is over, now it goes: creak and rush of leaves. `pos` = middle of the tree
    TreeFall { object: u32, pos: Vec3, dir: Vec3, height: f32 },
    /// It is down. It touches along the line `from` .. `to` (trunk to tip), `crown` = radius of the crown, `speed` = of the tip in m/s, `leaf` = sRGB, none for a bare tree
    TreeDown { object: u32, from: Vec3, to: Vec3, crown: f32, speed: f32, surface: Surface, leaf: Option<[u8; 3]> },
    /// half a second later it breaks up along `from` .. `to`: leaves, dust and splinters hide that the logs go. Only the stump stays
    TreeBreak { object: u32, from: Vec3, to: Vec3, crown: f32, leaf: Option<[u8; 3]> },
    /// Something big begins to move, or goes on after it had to wait. `actor` = who pulled the lever; its running sound comes from `pal_living::Movers::sounds`
    MoverStart { object: u32, what: MoverKind, pos: Vec3, actor: Option<ActorId> },
    /// somebody or something is in its way: it has stopped and gives its signal (horn, creak). Again every 6 s while it waits
    MoverHold { object: u32, what: MoverKind, pos: Vec3 },
    /// Gulls go up from their roof or from the sand: wings and cries. `actor` = who frightened them
    GullsUp { flock: u32, pos: Vec3, count: u8, actor: Option<ActorId> },
    /// it has reached a stop and rests there; 0 = as the world placed it
    MoverRest { object: u32, what: MoverKind, pos: Vec3, stop: u8 },
    /// A bird was hit: it bursts into feathers and is gone for this match. `dir` = the way the shot went, zero for a blast
    BirdHit { flock: u32, bird: u8, pos: Vec3, dir: Vec3, actor: Option<ActorId> },
    /// Something small was kicked, shot, driven into or blown away and begins to roll. `speed` in m/s
    Knocked { object: u32, what: LooseKind, pos: Vec3, speed: f32, actor: Option<ActorId> },
    /// it strikes the ground or a wall on its way. `speed` = into the surface
    Bounced { object: u32, what: LooseKind, pos: Vec3, speed: f32 },
    /// it does not hold any longer and stays as a heap
    Crumbled { object: u32, what: LooseKind, pos: Vec3, actor: Option<ActorId> },
    /// Crows or sparrows go up. Gulls keep `GullsUp`
    BirdsUp { flock: u32, kind: BirdKind, pos: Vec3, count: u8, actor: Option<ActorId> },
    /// a lamp was shot out; `pos` is the middle of its glass
    LampOut { object: u32, pos: Vec3, actor: Option<ActorId> },
    /// A harvester is cutting, four times a second while stalks fall: `pos` = middle of its reel, `dir` = the way it drives, `wide` = half its cut. Chaff flies behind it
    Mown { object: u32, pos: Vec3, dir: Vec3, wide: f32 },
    /// A great bell was struck. `count` = how many of the tower's four have rung within the last minute, 0 for a bell elsewhere; at 4 a door opens
    BellRung { object: u32, pos: Vec3, count: u8, actor: Option<ActorId> },
    /// a ball went over the line between the posts of `goal`; `actor` = who touched it last
    Goal { goal: u32, ball: u32, pos: Vec3, actor: Option<ActorId> },
}
/// Birds that sit and fly up. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum BirdKind { Gull, Crow, Sparrow }
/// What a piece of furniture is full of. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum BreakKind { /// boards and nails
    Timber, /// plates and mugs: a clatter of china
    Crockery, /// books, papers: thumps and loose sheets
    Books, /// tins, boxes, tools rolling
    Goods, /// springs, stuffing, torn cloth
    Cushion, /// a screen pops: glass and sparks
    Screen, /// enamel, and water for a few seconds
    Plumbing, /// sheet metal, a hiss, sparks
    Appliance, /// bulb and shade
    Lamp, /// hollow metal
    Tin, /// a soft burst of stalks
    Straw }
/// Big slow things that move by themselves or by a lever. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum MoverKind { /// old diesel, belts, a reel; horn
    Harvester, /// a great iron drum on a hinge: creaks
    Drum, /// a wagon on a rope, wheels on rails
    Wagon }
/// Small things one can search. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum StoreKind { Fridge, Till, ToolBag, CoolBox }
/// Small things that roll, tip over or crumble. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum LooseKind { /// large, light, full of air
    BeachBall, Football, Cone, Bucket, /// made of sand
    Castle, Bottle, Tin }
