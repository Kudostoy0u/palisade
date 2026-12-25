//! Headless authoritative match host. No window, no sound, no Metal.
/// The game's own file format for a finished island. It expects `paths` at the root of the crate that uses it, as in the examples of pal_render and pal_props.
#[path = "../../pal_app/src/world_cache.rs"]
mod world_cache;
mod paths {
    pub fn write_atomic(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
        std::fs::write(path, data)
    }
}
pub mod crowd;
pub mod hall;
pub mod host;
pub mod island;
pub mod lab;
pub mod ledger;
pub mod load;
pub mod lobby;
pub mod random;
pub mod room;
pub mod door;
pub mod post;
pub mod serve;
pub mod talk;
pub mod way;
