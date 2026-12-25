//! People: the outfits as skinned meshes (`body*.rs`, `ward_*.rs`) and the animation of the one skeleton they share (`anim*.rs`).
//!
//! **Start with** [`Animator`] (from [`AnimInput`](pal_core::AnimInput) to the matrices of the bones), [`Kit`](body::rig::Kit) (an outfit under
//! construction), `ward_table.rs` (which outfits exist).
//!
//! **Not here:** cloth that swings (pal_cloth), hit shapes and speeds (pal_sim, pal_move), which outfit somebody wears (pal_app).
pub mod anim;
pub mod body;
pub mod ward_back;
pub use anim::*;
pub use body::*;
