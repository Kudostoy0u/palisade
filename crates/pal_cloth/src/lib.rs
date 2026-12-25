//! Simulated cloth and secondary motion. Visual only: nothing here may feed back into the game, and nothing here is deterministic across frame rates.
//!
//! **Start with** [`Rig`] (the garments of one outfit, shared), [`ClothSim`] (one wearer), [`Bounce`] (hair and body that follow with a delay).
//!
//! **Not here:** the outfits themselves (pal_character) and everything that could decide a match.
//!
//! **Cloth** (capes, coat tails, skirts, scarves, flags, awnings, canopies)
//! 1. Cut each piece as a `Panel`: a grid of `Node`s with a flat `Pattern` (rest lengths and UVs) and a hanging place on the body. Pin the sewn rows.
//! 2. Pick a `Fabric`, give the `Cloth` a layer (1 tails, 2 cape, 3 scarf), describe the drawn surface with a `Look`.
//! 3. `Rig::new(garments, body::fit(&outfit_mesh, skip), &standing_palette)` once per outfit; `rig.register(&mut registry)`; share it in an `Arc`.
//! 4. Per wearer a `ClothSim`; per frame `update(&Inputs, dt, Detail)`, then `submit(&ids, instance, &mut frame)` with the actor's own instance.
//!    `reset()` on spawn, teleport and outfit change; `freeze()` on frames without an update.
//!
//! `Detail`: `Full` within about 10 m, `Near` to 30 m, `Far` beyond. The cloth follows level changes without a jump.
//!
//! **Loose hair**: `hair::HairRig` re-hangs an outfit's long hair on chains when it is loaded, `hair::Hair` moves it on one person.
//!
//! **Straps, pouches, tools, hair, packs**: `chain::Chain` (a string of links) and `chain::Bounce` (one stiff thing on a spring). Both give additive
//! transforms: multiply them onto the animated bone or attachment matrix.
pub mod body;
pub mod canopy;
pub mod chain;
pub mod fabric;
pub mod hair;
pub mod look;
pub mod pattern;
pub mod rig;
mod solver;
pub mod wardrobe;
pub mod wind;
pub use body::Capsule;
pub use chain::{Bounce, Chain, Motion};
pub use fabric::Fabric;
pub use look::{Look, Trim};
pub use pattern::{sector, sheet, Cloth, Follow, Node, Over, Panel};
pub use rig::{ClothSim, Detail, Garment, Inputs, Rig};
pub use wind::Wind;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod hair_tests;
