//! cargo run -p pal_render --example scene -- [shot names... | bench | all]
#[cfg(target_os = "macos")] #[path = "common/shots.rs"] mod shots;
fn main() { #[cfg(target_os = "macos")] shots::main() }
