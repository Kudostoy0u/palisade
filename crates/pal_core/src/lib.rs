//! Shared foundation. Conventions (whole project):
//! * metres, Y up, right-handed. Yaw 0 looks down -Z; `yaw_dir(yaw)` = Ry(yaw) * -Z. Positive yaw turns LEFT (CCW from above).
//! * Pitch > 0 looks up. Characters and weapons are modelled facing -Z, +X is their right.
//! * CCW front faces. Colours in vertices are sRGB bytes. Sea level is y = 0.
//!
//! **Start with** [`InputFrame`] (all that a human or a bot can do in one tick), [`GameEvent`] (all that the simulation tells the outside),
//! [`MeshRegistry`] (every mesh by name). [`PhysWorld`](phys::PhysWorld) answers "what is in the way"; [`FrameScene`](scene::FrameScene) is one
//! picture as data.
//!
//! **Not here:** rules, looks and anything only one crate needs. Everybody compiles against this crate: add, never remove or change.
pub mod asset;
pub mod colourway;
pub mod crops;
pub mod carried;
pub mod emote;
pub mod game;
pub mod item_atlas;
pub mod items;
pub mod hero;
pub mod hidden;
pub mod hull;
pub mod interact;
pub mod living;
pub mod lobby;
pub mod material;
pub mod math;
pub mod mesh;
pub mod down;
pub mod mode;
pub mod options;
pub mod phys;
pub mod png_text;
pub mod quality;
pub mod rehearsal;
pub mod sandbox;
pub mod scene;
pub mod skeleton;
pub mod social;
pub mod stores;
pub mod team;
pub mod vehicle;
pub mod ware_atlas;
pub mod water;
pub mod wear;
pub mod world;
pub use glam;
pub use glam::{ivec3, vec2, vec3, vec4, EulerRot, IVec2, IVec3, Mat3, Mat4, Quat, Vec2, Vec3, Vec4};
pub use asset::*;
pub use crops::CropMap;
pub use emote::*;
pub use game::*;
pub use interact::*;
pub use items::{BotRole, BotRule, ItemClass, ItemDef, ITEMS};
pub use living::*;
pub use lobby::*;
pub use material::Mat;
pub use mesh::{MeshData, SkinAttr, Vertex};
pub use down::*;
pub use mode::*;
pub use options::*;
pub use quality::*;
pub use sandbox::*;
pub use social::*;
pub use stores::*;
pub use team::*;
pub use vehicle::*;
pub use water::*;
pub use wear::Wear;
pub use world::*;
