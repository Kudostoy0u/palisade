//! PALISADE hard-surface gear: tools, weapons, consumables, pickups, containers, transport and backpacks.
//! Guns are real gun types, modelled by us from published dimensions and photos (docs/ART_BIBLE.md 7); everything else is original Shoals design.
//!
//! **Start with** [`Gun`](guns::parts::Gun) (one row for each real gun: mesh, sockets, moving parts), [`Sockets`] (muzzle, support hand, ejection),
//! [`Asm`](tk::Asm) (the toolkit most pieces are built with).
//!
//! **Not here:** numbers of a gun (pal_sim `weapons.rs`), its row as an item (pal_core `items.rs`), how it is held (pal_character), painted textures
//! (the `bake/` folder beside `src/`).
//!
//! Origins: weapons/tools/consumables at the right palm, pointing -Z, up +Y. Pickups (ammo_*, res_*) and containers: bottom centre.
//! Glider: hand grip point. Courier: hull centre. Rotor: hub, spinning about +Y. Backpacks: upper-back surface, body on +Z.
use pal_core::*;
use rayon::prelude::*;
pub mod fish;
pub mod forage;
pub mod guns;
pub mod items;
mod spike_trap;
pub mod launch_pad;
pub mod launch_pad_folded;
pub mod backs;
pub mod gliders;
pub mod wear;
pub mod shockwave;
pub mod picks;
pub mod aid;
pub mod cells;
pub mod ammo;
pub mod stores;
pub mod props;
mod courier;
pub mod rays;
pub mod style;
pub mod tk;
pub use guns::{parts, sockets, Motion, Moves, Part, Sockets};
pub use props::{COURIER_HUBS, COURIER_RAMP};

/// Built mesh plus colliders.
pub type Built = (MeshData, Vec<Shape>);
pub type Entry = (&'static str, fn() -> Built);

/// Meshes that share pieces built once (`tk::kept`): one task builds them all.
fn family(mesh: &str) -> Option<&'static str> { guns::whole(mesh).or_else(|| mesh.starts_with("gear/glider_eaves").then_some("gear/glider_eaves")).or_else(|| gliders::find(mesh).map(|g| g.whole)) }

/// Runs `f` in a small thread pool of its own. The launcher keeps the number of sides of its far versions in a thread-local value: while its thread waits
/// for the parallel shadow bake, the shared pool would build another model there, and the flying rocket would come out with the launcher's few sides.
fn apart<T: Send>(f: impl FnOnce() -> T + Send) -> T { match rayon::ThreadPoolBuilder::new().num_threads(4).build() { Ok(p) => p.install(f), Err(_) => f() } }

/// Everything this crate registers.
pub fn entries() -> Vec<Entry> { let mut v = guns::list(); v.extend(items::list()); v.extend(props::list()); v.extend(fish::list()); v.extend([("gear/grapple_hook", parts::grappler::hook as fn() -> Built), ("gear/launch_pad", launch_pad::build), ("gear/launch_pad_folded", launch_pad_folded::build)]); v.extend(wear::list()); v.push(("gear/shockwave", shockwave::build)); v.push(("gear/spike_trap", spike_trap::build)); v.extend(gliders::list()); v.extend(backs::list()); v }

pub fn register(reg: &mut MeshRegistry) {
    // one task per gun: its meshes share pieces that are built once (`tk::kept`)
    let all = entries(); let tasks: Vec<&[Entry]> = all.chunk_by(|a, b| family(a.0).is_some_and(|g| family(b.0) == Some(g))).collect();
    let built: Vec<MeshRegistry> = tasks.par_iter().map(|t| { let mut r = MeshRegistry::new(); for (name, f) in t.iter() {
        // guns carry no colliders, and their own chain starts with the finished gun: do not build that twice
        if let Some(l) = if *name == "gear/launcher" { apart(|| guns::lods(name)) } else { guns::lods(name) }.or_else(|| wear::lods(name)).or_else(|| items::chain(name)).or_else(|| gliders::lods(name)).or_else(|| backs::lods(name)) { r.add_lods(name, l, vec![]); } else { let (m, s) = f(); let chain = if *name == "gear/courier" { courier::flight_lods(&m) } else { props::chain(name, &m) };
            r.add_lods(name, chain.or_else(|| match *name { "gear/launch_pad" => Some(launch_pad::lods()), "gear/shockwave" => Some(shockwave::lods()), "gear/grapple_hook" => Some(parts::grappler::hook_lods()), _ => None }).unwrap_or_else(|| tk::part_lods(&m)), s); } } r }).collect();
    tk::forget();
    for r in built { reg.merge(r) }
    picks::register(reg);
}
