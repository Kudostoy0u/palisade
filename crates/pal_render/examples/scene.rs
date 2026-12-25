//! cargo run -p pal_render --example scene -- [shot names... | bench | all]
#[path = "common/shots.rs"] mod shots;
fn main() { shots::main() }
