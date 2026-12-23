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
}
/// Small things one can search. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum StoreKind { Fridge, Till, ToolBag, CoolBox }
