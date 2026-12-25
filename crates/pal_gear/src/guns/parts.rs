//! Guns made of named groups, and how their moving parts move. A new gun is one line in `GUNS`; nothing else in the crate changes.
//!
//! Meshes: `<gun>` is the whole gun at rest (other players, ground loot, icons, everything far away). `<gun>_body` plus `<gun>_<part>` are the same
//! gun in pieces, all in gun space at rest: draw those INSTEAD of the whole gun where a part moves and can be seen, never both.
use super::*;
#[path = "assault_rifle.rs"] pub mod assault_rifle;
#[path = "rocket_launcher.rs"] pub mod rocket_launcher;
#[path = "smg.rs"] pub mod smg;
#[path = "battle_rifle.rs"] pub mod battle_rifle;
#[path = "bullpup_rifle.rs"] pub mod bullpup_rifle;
#[path = "combat_shotgun.rs"] pub mod combat_shotgun;
#[path = "compact_smg.rs"] pub mod compact_smg;
#[path = "light_machine_gun.rs"] pub mod light_machine_gun;
#[path = "heavy_pistol.rs"] pub mod heavy_pistol;
#[path = "burst_rifle.rs"] pub mod burst_rifle;
#[path = "heavy_sniper.rs"] pub mod heavy_sniper;
#[path = "grappler.rs"] pub mod grappler;
#[path = "marksman_rifle.rs"] pub mod marksman_rifle;
#[path = "pump_shotgun.rs"] pub mod pump_shotgun;
#[path = "revolver.rs"] pub mod revolver;
#[path = "tactical_feed.rs"] pub mod tactical_feed;
#[path = "outline.rs"] mod outline; // solids from side outlines and cross-sections
#[path = "service_pistol.rs"] pub mod service_pistol;
#[path = "heavy_shotgun.rs"] pub mod heavy_shotgun;
#[path = "minigun.rs"] pub mod minigun;
#[path = "tactical_shotgun.rs"] pub mod tactical_shotgun;

/// `Slide`: runs `travel` metres along `axis` and comes back. `Turn`: turns `travel` radians around `axis` through `pivot` (right-handed).
/// `Leave`: goes out along `axis`, is clear of the gun after `travel` metres, and a new one comes back the same way (magazine, drum, rocket, shell).
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Motion { Slide, Turn, Leave }
/// When it moves. `Spin`: turns for as long as the gun fires, `travel` is then 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Moves { Shot, Reload, Both, Spin }
/// One moving part. `pivot` is a point on its axis. `hand` is where a hand takes hold of it, on the part's own mesh; the sign of x says from which side.
#[derive(Clone, Copy, Debug)]
pub struct Part { pub name: &'static str, pub motion: Motion, pub moves: Moves, pub pivot: Vec3, pub axis: Vec3, pub travel: f32, pub hand: Option<Vec3> }

/// `lods`: the gun's own chain, or None for `tk::part_lods`.
pub struct Gun { pub mesh: &'static str, pub sockets: Sockets, pub parts: &'static [Part], pub lods: Option<fn() -> Vec<(MeshData, f32)>>, pub entries: &'static [Entry] }
/// One group of a gun, finished. The unfinished pieces of a gun are built once for all its meshes (`tk::kept`) until `tk::forget`.
fn one<const N: usize>(gun: &'static str, piece: &'static str, groups: fn() -> [(&'static str, Asm); N]) -> Built {
    let m = kept(piece, || { let mut mine = MeshData::default(); for (n, a) in groups() { let key = GUNS.iter().filter(|g| g.mesh == gun).flat_map(|g| g.entries).map(|e| e.0).find(|e| e.strip_prefix(gun).and_then(|r| r.strip_prefix('_')) == Some(n)); if key == Some(piece) { mine = a.0 } else if let Some(k) = key { keep(k, a.0) } } mine });
    if matches!(gun, "gear/heavy_sniper") { return (Asm(m).done(0.24, 0.06, false), vec![]) } // cut like the whole gun
    if matches!(gun, "gear/sniper" | "gear/marksman_rifle") { return (Asm(m).done(0.30, 0.06, false), vec![]) } // cut like the whole gun
    finish(Asm(m))
}
macro_rules! gun { ($mesh:literal, $m:ident, $lods:expr, [$($p:literal),*]) => { Gun { mesh: $mesh, sockets: $m::S, parts: $m::PARTS, lods: $lods, entries: &[($mesh, $m::build), (concat!($mesh, "_body"), || one($mesh, concat!($mesh, "_body"), $m::groups)), $((concat!($mesh, "_", $p), || one($mesh, concat!($mesh, "_", $p), $m::groups))),*] } } }

pub static GUNS: &[Gun] = &[
    gun!("gear/ar", assault_rifle, Some(assault_rifle::lods), ["bolt", "charge", "mag", "trigger"]),
    gun!("gear/launcher", rocket_launcher, Some(rocket_launcher::lods), ["rocket", "trigger"]),
    gun!("gear/compact_smg", compact_smg, Some(compact_smg::lods), ["handle", "mag", "trigger"]),
    gun!("gear/combat_shotgun", combat_shotgun, Some(combat_shotgun::lods), ["bolt", "handle", "trigger", "mag"]),
    gun!("gear/battle_rifle", battle_rifle, Some(battle_rifle::lods), ["bolt", "mag", "trigger"]),
    gun!("gear/bullpup_rifle", bullpup_rifle, Some(bullpup_rifle::lods), ["bolt", "handle", "mag", "trigger"]),
    gun!("gear/minigun", minigun, Some(minigun::lods), ["barrels", "trigger", "mag"]),
    gun!("gear/light_machine_gun", light_machine_gun, Some(light_machine_gun::lods), ["belt", "cover", "box", "handle", "trigger"]),
    gun!("gear/heavy_pistol", heavy_pistol, Some(heavy_pistol::lods), ["slide", "mag", "trigger", "hammer"]),
    gun!("gear/burst_rifle", burst_rifle, Some(burst_rifle::lods), ["bolt", "handle", "trigger", "mag"]),
    gun!("gear/heavy_sniper", heavy_sniper, Some(heavy_sniper::lods), ["barrel", "bolt", "mag", "trigger"]),
    gun!("gear/grappler", grappler, Some(grappler::lods), ["hook", "trigger", "drum"]),
    gun!("gear/marksman_rifle", marksman_rifle, Some(marksman_rifle::lods), ["bolt", "mag", "trigger"]),
    // the whole sniper is registered by `list` in mod.rs, only its pieces come from here
    Gun { mesh: "gear/sniper", sockets: sniper::S, parts: sniper::PARTS, lods: Some(sniper::lods), entries: &[("gear/sniper_body", || one("gear/sniper", "gear/sniper_body", sniper::groups)), ("gear/sniper_bolt", || one("gear/sniper", "gear/sniper_bolt", sniper::groups)),
        ("gear/sniper_handle", || one("gear/sniper", "gear/sniper_handle", sniper::groups)), ("gear/sniper_mag", || one("gear/sniper", "gear/sniper_mag", sniper::groups)), ("gear/sniper_trigger", || one("gear/sniper", "gear/sniper_trigger", sniper::groups))] },
    gun!("gear/pump", pump_shotgun, Some(pump_shotgun::lods), ["pump", "bolt", "shell", "trigger"]),
    gun!("gear/revolver", revolver, Some(revolver::lods), ["cylinder", "crane", "ejector", "mag", "hammer", "trigger"]),
    gun!("gear/tac", tactical_feed, Some(tactical_feed::lods), ["bolt", "trigger", "gate", "shell"]),
    gun!("gear/pistol", service_pistol, Some(service_pistol::lods), ["slide", "mag", "trigger", "hammer"]),
    gun!("gear/smg", smg, Some(smg::lods), ["bolt", "handle", "mag", "trigger"]),
    gun!("gear/heavy_shotgun", heavy_shotgun, Some(heavy_shotgun::lods), ["pump", "bolt", "trigger", "shell"]),
];
/// The gun a mesh belongs to, whole or part.
pub fn whole(mesh: &str) -> Option<&'static str> { GUNS.iter().find(|g| g.entries.iter().any(|e| e.0 == mesh)).map(|g| g.mesh) }
pub fn gun(mesh: &str) -> Option<&'static Gun> { GUNS.iter().find(|g| g.mesh == mesh) }
/// Hands, sight and muzzle of a gun from the table above; those of the item it borrows its look from while nobody has modelled it, else zero.
pub(super) fn sockets_of(k: ItemKind) -> Sockets { if let Some(o) = OLD.iter().find(|o| o.0 == k) { return o.1 } gun(k.mesh_name()).map_or_else(|| k.borrows().map_or_else(Sockets::default, sockets), |g| g.sockets) }
/// The piece that takes `piece` along when it moves itself (the revolver's crane swings out the cylinder). None: it hangs on the gun.
pub fn carrier(mesh: &str, piece: &str) -> Option<&'static str> { let table: &[(&str, &str)] = if mesh == "gear/revolver" { revolver::CARRIED } else { &[] }; table.iter().find(|c| c.0 == piece).map(|c| c.1) }
/// Moving parts of an item, empty if it has none (yet).
pub fn parts(k: ItemKind) -> &'static [Part] { gun(k.mesh_name()).map_or(&[], |g| g.parts) }
pub fn lods(mesh: &str) -> Option<Vec<(MeshData, f32)>> { gun(mesh)?.lods.map(|f| f()) }
/// Guns in one piece that wait for their successor.
static OLD: &[(ItemKind, Sockets, Entry)] = &[];
pub(super) fn old() -> impl Iterator<Item = Entry> { OLD.iter().map(|o| o.2) }
