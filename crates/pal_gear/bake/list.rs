//! The real gun types and where their surfaces are painted: one file per gun, all with the nine finishes of finish.rs.
use super::*;
#[allow(dead_code)] #[path = "old.rs"] mod old; // paints of guns that wait for their successor
#[path = "assault_rifle.rs"] mod assault_rifle;
#[path = "battle_rifle.rs"] mod battle_rifle;
#[path = "bullpup_rifle.rs"] mod bullpup_rifle;
#[path = "combat_shotgun.rs"] mod combat_shotgun;
#[path = "compact_smg.rs"] mod compact_smg;
#[allow(dead_code)] #[path = "finish.rs"] pub mod finish; // some finishes wait for their gun
#[path = "light_machine_gun.rs"] mod light_machine_gun;
#[path = "heavy_pistol.rs"] mod heavy_pistol;
#[path = "burst_rifle.rs"] mod burst_rifle;
#[path = "heavy_sniper.rs"] mod heavy_sniper;
#[path = "grappler.rs"] mod grappler;
#[path = "launch_pad.rs"] mod launch_pad;
#[path = "launch_pad_folded.rs"] mod launch_pad_folded;
#[path = "marksman_rifle.rs"] mod marksman_rifle;
#[path = "bolt_sniper.rs"] mod bolt_sniper;
#[path = "pump_shotgun.rs"] mod pump_shotgun;
#[path = "revolver.rs"] mod revolver;
#[path = "shockwave.rs"] mod shockwave;
#[path = "heavy_shotgun.rs"] mod heavy_shotgun;
#[path = "minigun.rs"] mod minigun;
#[path = "rocket_launcher.rs"] mod rocket_launcher;
/// Paint of the sniper before the real type. It stays in guns.rs until that file changes for another reason: its text is in the key of every gun's pack.
#[allow(dead_code)] const OLD_SNIPER: fn(&PaintPart) -> Look<'static> = sniper;
type Found = (&'static str, fn() -> pal_gear::tk::Asm, fn(&PaintPart) -> Look<'static>);
pub fn find(asset: &str) -> Option<Found> { Some(match asset { "sniper_0" => ("gear/sniper", guns::sniper::asm, bolt_sniper::look), "battle_rifle_0" => ("gear/battle_rifle", guns::battle_rifle::asm, battle_rifle::look), "bullpup_rifle_0" => ("gear/bullpup_rifle", guns::bullpup_rifle::asm, bullpup_rifle::look), "minigun_0" => ("gear/minigun", guns::minigun::asm, minigun::look), "heavy_shotgun_0" => ("gear/heavy_shotgun", guns::heavy_shotgun::asm, heavy_shotgun::look), "ar_0" => ("gear/ar", guns::assault_rifle::asm, assault_rifle::look), "pump_0" => ("gear/pump", guns::pump_shotgun::asm, pump_shotgun::look), "tac_0" => ("gear/tac", || guns::tac::asm(false), |p| old::brack(p, true)), "smg_0" => ("gear/smg", || guns::smg::asm(false), old::smg), "launcher_0" => ("gear/launcher", guns::rocket_launcher::asm, rocket_launcher::look), "combat_shotgun_0" => ("gear/combat_shotgun", guns::combat_shotgun::asm, combat_shotgun::look), "pistol_0" => ("gear/pistol", guns::pistol::asm, old::pistol), "compact_smg_0" => ("gear/compact_smg", guns::compact_smg::asm, compact_smg::look), "light_machine_gun_0" => ("gear/light_machine_gun", guns::light_machine_gun::asm, light_machine_gun::look), "heavy_pistol_0" => ("gear/heavy_pistol", guns::heavy_pistol::asm, heavy_pistol::look), "burst_rifle_0" => ("gear/burst_rifle", guns::burst_rifle::asm, burst_rifle::look), "heavy_sniper_0" => ("gear/heavy_sniper", guns::heavy_sniper::asm, heavy_sniper::look), "grappler_0" => ("gear/grappler", guns::grappler::asm, grappler::look), "grapple_hook_0" => ("gear/grapple_hook", guns::grappler::hook_asm, grappler::hook), "launch_pad_0" => ("gear/launch_pad", pal_gear::launch_pad::asm, launch_pad::look), "launch_pad_folded_0" => ("gear/launch_pad_folded", pal_gear::launch_pad_folded::asm, launch_pad_folded::look), "marksman_rifle_0" => ("gear/marksman_rifle", guns::marksman_rifle::asm, marksman_rifle::look), "revolver_0" => ("gear/revolver", guns::revolver::asm, revolver::look), "shockwave_0" => ("gear/shockwave", pal_gear::shockwave::asm, shockwave::look), _ => return None }) }
/// The same guns sorted by what moves (body, magazine, bolt...); None for things in one piece.
pub fn pieces(asset: &str) -> Option<Vec<(&'static str, pal_gear::tk::Asm)>> { Some(match asset { "battle_rifle_0" => guns::battle_rifle::groups().into(), "bullpup_rifle_0" => guns::bullpup_rifle::groups().into(), "minigun_0" => guns::minigun::groups().into(), "heavy_shotgun_0" => guns::heavy_shotgun::groups().into(), "ar_0" => guns::assault_rifle::groups().into(), "launcher_0" => guns::rocket_launcher::groups().into(), "combat_shotgun_0" => guns::combat_shotgun::groups().into(), "compact_smg_0" => guns::compact_smg::groups().into(), "light_machine_gun_0" => guns::light_machine_gun::groups().into(), "heavy_pistol_0" => guns::heavy_pistol::groups().into(), "burst_rifle_0" => guns::burst_rifle::groups().into(), "heavy_sniper_0" => guns::heavy_sniper::groups().into(), "grappler_0" => guns::grappler::groups().into(), "marksman_rifle_0" => guns::marksman_rifle::groups().into(), "sniper_0" => guns::sniper::groups().into(), "pump_0" => guns::pump_shotgun::groups().into(), "revolver_0" => guns::revolver::groups().into(), _ => return None }) }
/// Texture size of an asset, and the texel share of one of its paints (None: the rule for guns).
pub fn size(asset: &str) -> u32 { match asset { "grapple_hook_0" => 512, "launch_pad_folded_0" => 1024, "shockwave_0" => 1024, _ => 2048 } }
pub fn share(asset: &str, p: &PaintPart) -> Option<f32> { match (asset, p.col) { ("launch_pad_0", 0x2F6463 | 0x26345A) => Some(1.0), ("launch_pad_0", 0xE9DDC3 | 0xEE6345) => Some(0.9), ("launch_pad_0", _) => Some(0.55), ("launch_pad_folded_0", 0x2F6463 | 0x26345A | 0xE9DDC3 | 0xEE6345) => Some(1.25), ("launch_pad_folded_0", _) => Some(0.55), ("grappler_0", 0xCDBB92) => Some(1.5), ("grappler_0", 0xE6E1D3) => Some(1.6), _ => None } }
