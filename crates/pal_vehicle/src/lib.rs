//! Drivable vehicles of the Shoals.
//!
//! **Start with** [`Vehicles`] (all of them, stepped around each tick), [`Spec`](tune::Spec) (the numbers of one kind), [`Rig`](models::Rig) (its
//! mesh and seats).
//!
//! **Not here:** who presses which key (pal_input), the crane and the barrow of the fuel stop (pal_sandbox), engine sound (pal_audio).
pub mod models;
pub mod tune;
pub mod drive;
pub mod world;
pub mod seats;
pub mod damage;
pub mod spawn;
pub mod bot;
pub use world::{Car, Look, Spot, Vehicles};
pub mod fly;
pub mod guns;
pub mod hunter;
pub mod wire;
mod plane;
pub mod show;
