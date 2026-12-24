//! Per-frame render submission. The app fills a FrameScene; pal_render draws it.
use crate::asset::MeshId;
use bytemuck::{Pod, Zeroable};
use glam::*;

#[derive(Clone, Copy, Debug)]
pub struct Camera { pub pos: Vec3, pub rot: Quat, pub fov_y: f32, pub near: f32 }
impl Default for Camera { fn default() -> Self { Camera { pos: Vec3::ZERO, rot: Quat::IDENTITY, fov_y: 0.95, near: 0.08 } } }
impl Camera {
    pub fn fwd(&self) -> Vec3 { self.rot * -Vec3::Z }
    pub fn view(&self) -> Mat4 { Mat4::from_rotation_translation(self.rot, self.pos).inverse() }
    /// Reversed-Z infinite projection (Metal clip z in 0..1, near = 1).
    pub fn proj(&self, aspect: f32) -> Mat4 { Mat4::perspective_infinite_reverse_rh(self.fov_y, aspect, self.near) }
    /// World -> pixel position; None if behind camera. z of result = view distance.
    pub fn project(&self, p: Vec3, size: Vec2) -> Option<Vec3> { let v = self.view().transform_point3(p); if v.z > -self.near { return None } let c = self.proj(size.x / size.y) * v.extend(1.0); Some(vec3((c.x / c.w * 0.5 + 0.5) * size.x, (0.5 - c.y / c.w * 0.5) * size.y, -v.z)) }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Instance {
    pub xform: Mat4, pub prev: Mat4,
    /// linear multiplier; applied to vertices with flags bit0 (all vertices if mesh has no flags), a unused
    pub tint: Vec4,
    /// applied to vertices with flags bit1
    pub tint2: Vec4,
    /// x: build-in 0..1 (1 = complete; below that dissolves/assembles from bottom up), y: hologram 0 none / 1 valid / 2 invalid / 3 edit-highlight,
    /// z: damage 0..1 (cracks, darkening); below 0 = see-through, -0.3 lets 30 % of the background in (camera close to the player: use this, never x), w: white hit-flash 0..1
    pub fx: Vec4,
}
impl Instance { pub fn new(m: Mat4) -> Self { Instance { xform: m, prev: m, tint: Vec4::ONE, tint2: Vec4::ONE, fx: vec4(1.0, 0.0, 0.0, 0.0) } } }
/// Bones index into FrameScene.bones / prev_bones (model-space skinning matrices, already multiplied by inverse bind).
#[derive(Clone, Copy, Debug)]
pub struct SkinnedInstance { pub mesh: MeshId, pub inst: Instance, pub bone_base: u32, pub bone_count: u32 }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Particle {
    pub pos: [f32; 3], pub size: f32,
    /// linear HDR colour, non-premultiplied; a = opacity
    pub color: [f32; 4],
    /// world-space stretch direction * length; zero = camera-facing billboard
    pub stretch: [f32; 3], pub rot: f32,
    /// sprite index in the 8x8 fx atlas
    pub sprite: u32,
    /// 0 = alpha blend, 1 = additive (in-between allowed)
    pub additive: f32,
    /// 0 = unlit, 1 = lit by sun/sky (smoke, dust)
    pub lit: f32,
    pub soft: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Decal { pub pos: Vec3, pub nrm: Vec3, pub size: f32, pub rot: f32, pub sprite: u32, pub color: Vec4 }
#[derive(Clone, Copy, Debug)]
pub struct PointLight { pub pos: Vec3, pub radius: f32, pub color: Vec3 }

/// Safe-zone wall. Rendered as a tall animated cylinder and screen-space tint when the camera is outside.
#[derive(Clone, Copy, Debug)]
pub struct StormViz { pub center: Vec2, pub radius: f32, pub active: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum UiTex { None, /// R8 signed distance field glyph atlas (0.5 = edge)
    Font, /// RGBA8 vector icons
    Icons, /// RGBA8 item renders, 8 columns, cell = ItemKind index
    Items, /// RGBA8 world map
    Map, /// RGBA8 pictures of the loading screen, see pal_ui loading.rs; white until the app sets them
    PictureA, /// the second one, for cross-fades
    PictureB }
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct UiVertex {
    /// pixels, top-left origin
    pub pos: [f32; 2], pub uv: [f32; 2], /// sRGB straight alpha
    pub color: [u8; 4],
    /// 0 solid/rounded-rect, 1 SDF text, 2 image
    pub mode: u32,
    /// mode 0: local pos px from rect centre (xy), half size (zw). mode 1: x = outline width (0..0.5 sdf units), y = softness
    pub rect: [f32; 4],
    /// mode 0: x = corner radius, y = border width (0 = filled), z = edge softness px. mode 1: outline sRGB rgb 0..1 + a in w
    pub extra: [f32; 4],
}
#[derive(Clone, Copy, Debug)]
pub struct UiCmd { pub tex: UiTex, pub first: u32, pub count: u32, /// x,y,w,h px
    pub scissor: Option<[f32; 4]> }
/// Non-indexed triangle list.
#[derive(Clone, Default, Debug)]
pub struct UiDrawList { pub verts: Vec<UiVertex>, pub cmds: Vec<UiCmd> }

#[derive(Clone, Default)]
pub struct FrameScene {
    pub cam: Camera, pub time: f32, pub dt: f32,
    /// true on camera cuts/teleports: reset temporal history
    pub cut: bool,
    /// (mesh, instance); renderer batches by mesh and LOD, and culls
    pub instances: Vec<(MeshId, Instance)>,
    pub skinned: Vec<SkinnedInstance>, pub bones: Vec<Mat4>, pub prev_bones: Vec<Mat4>,
    pub particles: Vec<Particle>, pub decals: Vec<Decal>, pub lights: Vec<PointLight>,
    pub storm: Option<StormViz>,
    /// 0..1 full-screen effects
    pub hurt: f32, pub heal: f32, pub scope: f32, pub saturation_loss: f32,
    /// pressure of a hit on the picture: screen direction it came from (xy, unit, +y down; zero = all round), strength 0..1 already faded, kind as in `BlowKind`
    pub blow: [f32; 4],
    pub ui: UiDrawList,
    /// metres from the camera to whoever is watched: leaves in between fade out so that they never hide them. 0 = off
    pub clear: f32,
    /// radius around whoever is watched of the cone from the lens that holds nothing solid: lamps, rails and posts in it fade out. 0 = off
    pub open: f32,
}
