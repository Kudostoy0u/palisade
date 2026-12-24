//! Harvesting tools of the wardrobe (docs/WARDROBE.md): one file per pickaxe, all drawn with the tools in `kit`.
//!
//! A pickaxe is sculpted from distance fields, which takes about two seconds of processor time, so the game never builds one. `register` puts a
//! copy of the stock pickaxe under every name; the baked pack (mesh, far versions, textures) takes its place when the game loads it. Without its
//! pack a player therefore holds the finished stock tool, never a stand-in.
use crate::guns::Sockets;
use pal_core::*;
pub mod kit;
mod adze;
mod conductor;
mod gaff;
mod icebeak;
mod mattock;
mod sieve;
mod stakemaul;
mod striker;

/// Every finished pickaxe. A new one is its `mod` line above and one entry here.
pub const ALL: &[&kit::Pick] = &[&adze::PICK, &conductor::PICK, &gaff::PICK, &icebeak::PICK, &mattock::PICK, &sieve::PICK, &stakemaul::PICK, &striker::PICK];

pub fn find(mesh: &str) -> Option<&'static kit::Pick> {
    ALL.iter().copied().find(|p| p.mesh == mesh)
}

/// Attachment points of a wardrobe pickaxe: `muzzle` is the middle of the face that strikes. None for the stock pickaxe and unknown names.
pub fn tool_sockets(mesh: &str) -> Option<Sockets> {
    find(mesh).map(|p| p.sockets)
}

/// Reserve the names, see the top of this file. Call it when `gear/pickaxe` is in the registry.
pub fn register(reg: &mut MeshRegistry) {
    let Some(stock) = reg.get("gear/pickaxe").map(|id| reg.asset(id).clone()) else { return };
    for pick in ALL {
        let levels = stock.lods.iter().cloned().zip(stock.lod_dist.iter().copied()).collect();
        reg.add_lods(pick.mesh, levels, vec![]);
    }
}
