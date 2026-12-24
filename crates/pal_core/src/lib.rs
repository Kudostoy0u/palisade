//! Shared foundation. Conventions (whole project):
//! * metres, Y up, right-handed. Yaw 0 looks down -Z; `yaw_dir(yaw)` = Ry(yaw) * -Z. Positive yaw turns LEFT (CCW from above).
//! * Pitch > 0 looks up. Characters and weapons are modelled facing -Z, +X is their right.
//! * CCW front faces. Colours in vertices are sRGB bytes. Sea level is y = 0.
pub mod asset;
pub mod crops;
pub mod carried;
pub mod game;
pub mod item_atlas;
pub mod items;
pub mod hero;
pub mod interact;
pub mod living;
pub mod material;
pub mod math;
pub mod mesh;
pub mod mode;
pub mod options;
pub mod phys;
pub mod quality;
pub mod sandbox;
pub mod scene;
pub mod skeleton;
pub mod team;
pub mod vehicle;
pub mod water;
pub mod world;
pub use glam;
pub use glam::{ivec3, vec2, vec3, vec4, EulerRot, IVec2, IVec3, Mat3, Mat4, Quat, Vec2, Vec3, Vec4};
pub use asset::*;
pub use crops::CropMap;
pub use game::*;
pub use interact::*;
pub use items::{BotRole, BotRule, ItemClass, ItemDef, ITEMS};
pub use living::*;
pub use material::Mat;
pub use mesh::{MeshData, SkinAttr, Vertex};
pub use mode::*;
pub use options::*;
pub use quality::*;
pub use sandbox::*;
pub use team::*;
pub use vehicle::*;
pub use water::*;
pub use world::*;
