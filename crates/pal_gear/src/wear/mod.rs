//! Wardrobe pieces made by Gear: harvesting tools, back pieces and gliders of their own design. One file each; a new piece is one line in `list`.
//! Harvesting tools keep the grip points and reach of `gear/pickaxe`, back pieces sit where `gear/backpack_*` sit, gliders keep the bar of `gear/glider`.
use crate::guns::{finish, Sockets};
use crate::style::*;
use crate::tk::*;
use crate::{Built, Entry};
use pal_core::math::{lerp, saturate, smoothstep};
use pal_core::*;
pub mod eaves;
pub mod gauge;
pub mod kedge;

pub fn list() -> Vec<Entry> {
    vec![("gear/pickaxe_kedge", kedge::build), ("gear/pickaxe_kedge_crane", kedge::build_crane), ("gear/backpack_gauge", gauge::build), ("gear/backpack_gauge_liquid", gauge::build_liquid),
        ("gear/glider_eaves", eaves::build), ("gear/glider_eaves_body", eaves::build_body), ("gear/glider_eaves_gutter", eaves::build_gutter), ("gear/glider_eaves_slate", eaves::build_slate)]
}
/// Pieces with a LOD chain of their own; None for `tk::part_lods`.
pub fn lods(mesh: &str) -> Option<Vec<(MeshData, f32)>> { match mesh { "gear/pickaxe_kedge" => Some(kedge::lods(&kedge::PLAIN)), "gear/pickaxe_kedge_crane" => Some(kedge::lods(&kedge::CRANE)), _ => None } }
/// Attachment points of a harvesting tool: `muzzle` is the point that strikes. None for the stock pickaxe and unknown names.
pub fn tool_sockets(mesh: &str) -> Option<Sockets> { matches!(mesh, "gear/pickaxe_kedge" | "gear/pickaxe_kedge_crane").then_some(kedge::S) }
/// True for gliders that bring their own painted colours: the player's canvas tint must stay white on them. False for `gear/glider` and unknown names.
pub fn own_colours(mesh_name: &str) -> bool { eaves::own_colours(mesh_name) }
