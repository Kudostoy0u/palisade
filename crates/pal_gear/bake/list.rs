//! The real gun types and where their surfaces are painted: one file per gun, all with the nine finishes of finish.rs.
use super::*;
#[path = "assault_rifle.rs"] mod assault_rifle;
#[path = "rocket_launcher.rs"] mod rocket_launcher;
#[allow(dead_code)] #[path = "old.rs"] mod old; // paints of guns that wait for their successor
#[path = "battle_rifle.rs"] mod battle_rifle;
#[path = "bullpup_rifle.rs"] mod bullpup_rifle;
#[path = "combat_shotgun.rs"] mod combat_shotgun;
#[path = "compact_smg.rs"] mod compact_smg;
#[allow(dead_code)] #[path = "finish.rs"] pub mod finish; // some finishes wait for their gun
#[path = "heavy_shotgun.rs"] mod heavy_shotgun;
#[path = "minigun.rs"] mod minigun;
type Found = (&'static str, fn() -> pal_gear::tk::Asm, fn(&PaintPart) -> Look<'static>);
pub fn find(asset: &str) -> Option<Found> { Some(match asset { "battle_rifle_0" => ("gear/battle_rifle", guns::battle_rifle::asm, battle_rifle::look), "bullpup_rifle_0" => ("gear/bullpup_rifle", guns::bullpup_rifle::asm, bullpup_rifle::look), "minigun_0" => ("gear/minigun", guns::minigun::asm, minigun::look), "heavy_shotgun_0" => ("gear/heavy_shotgun", guns::heavy_shotgun::asm, heavy_shotgun::look), "ar_0" => ("gear/ar", guns::assault_rifle::asm, assault_rifle::look), "pump_0" => ("gear/pump", || guns::pump::asm(false), |p| old::brack(p, false)), "tac_0" => ("gear/tac", || guns::tac::asm(false), |p| old::brack(p, true)), "smg_0" => ("gear/smg", || guns::smg::asm(false), old::smg), "launcher_0" => ("gear/launcher", guns::rocket_launcher::asm, rocket_launcher::look), "combat_shotgun_0" => ("gear/combat_shotgun", guns::combat_shotgun::asm, combat_shotgun::look), "pistol_0" => ("gear/pistol", guns::pistol::asm, old::pistol), "compact_smg_0" => ("gear/compact_smg", guns::compact_smg::asm, compact_smg::look), _ => return None }) }
/// Texture size of an asset, and the texel share of one of its paints (None: the rule for guns).
pub fn size(asset: &str) -> u32 { match asset { "grapple_hook_0" => 512, "shockwave_0" => 1024, _ => 2048 } }
pub fn share(asset: &str, p: &PaintPart) -> Option<f32> { match (asset, p.col) { ("launch_pad_0", 0x2F6463 | 0x26345A) => Some(1.0), ("launch_pad_0", 0xE9DDC3 | 0xEE6345) => Some(0.9), ("launch_pad_0", _) => Some(0.55), ("grappler_0", 0xCDBB92) => Some(1.5), ("grappler_0", 0xE6E1D3) => Some(1.6), _ => None } }
