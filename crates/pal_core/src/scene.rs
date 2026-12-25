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
    /// x: 2 on warm skinned actors in thermal view, otherwise build-in 0..1 (1 = complete; below that dissolves/assembles from bottom up), y: hologram 0 none / 1 valid / 2 invalid / 3 edit-highlight,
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
    PictureB, /// RGBA8 pictures of what can be worn, places in ware_atlas.rs; white until the app sets them
    Wares }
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

/// The light of a staged picture: opening scene, loading pictures. `FrameScene::light = None` is the ordinary day of a match.
/// Start from [`SceneLight::day`] and change what the picture needs. All colours are linear, not sRGB.
/// Meant to stand still during a shot: a visible jump redraws the whole cloud dome once, which costs one slow frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SceneLight {
    /// towards the sun or moon; any length. The renderer keeps it between 2 and 85 degrees above the horizon
    pub dir: Vec3,
    /// colour times strength of the direct light. Also scales the disc in the sky, the lit side of clouds and glints
    pub sun: Vec3,
    /// light from the open sky on surfaces that face up. Its brightness also scales what is not lit: water body, Squall
    pub sky: Vec3,
    /// light from below, bounced off the ground
    pub ground: Vec3,
    /// sky colour overhead, half way up and at the horizon
    pub zenith: Vec3, pub middle: Vec3, pub horizon: Vec3,
    /// wide glow around the sun
    pub glow: Vec3,
    /// what distant land fades into, and the same looking towards the sun
    pub haze: Vec3, pub haze_sun: Vec3,
    /// 1/m near sea level, at most 0.02. The day has 0.00062: about 35 % haze at 500 m
    pub haze_density: f32,
    /// 0 = the eye adapts (a dark picture is lifted by up to 1.75); above 0 = this fixed exposure, 1 = as outdoors by day
    pub exposure: f32,
}
impl Default for SceneLight { fn default() -> Self { SceneLight::day() } }
impl SceneLight {
    /// The light of every match.
    pub fn day() -> SceneLight {
        SceneLight {
            dir: vec3(0.52, 0.58, 0.40).normalize(), sun: vec3(1.0, 0.90, 0.74) * 2.85, sky: vec3(0.50, 0.62, 0.84) * 1.34, ground: vec3(0.40, 0.37, 0.28) * 1.15,
            zenith: vec3(0.036, 0.205, 0.66), middle: vec3(0.15, 0.43, 0.86), horizon: vec3(0.56, 0.77, 0.93), glow: vec3(1.0, 0.72, 0.42),
            haze: vec3(0.50, 0.735, 0.90), haze_sun: vec3(0.90, 0.77, 0.56), haze_density: 0.00062, exposure: 0.0,
        }
    }
    /// The same light with the sun `degrees` above the horizon, in the same compass direction.
    pub fn at_height(mut self, degrees: f32) -> SceneLight {
        let flat = vec2(self.dir.x, self.dir.z).normalize_or(Vec2::X); let (up, along) = degrees.to_radians().sin_cos();
        self.dir = vec3(flat.x * along, up, flat.y * along); self
    }
}
/// A blow of air on grass and crops (explosion, shockwave, landing). `strength` 1 = as hard as a runner right beside the plant; the strongest wins, they do not add up.
/// `time`: seconds until the edge reaches `radius` (0 = at once). `dir`: direction on the ground (x, z); zero = outward.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlantPush { pub pos: Vec3, pub radius: f32, pub strength: f32, pub time: f32, pub dir: Vec2 }
/// Somebody in a crop: feet as drawn, and speed (0 = he stands there); a vehicle leaves its lane for longer.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlantMover { pub pos: Vec3, pub vel: Vec3, pub vehicle: bool }
impl FrameScene {
    /// Is this place outside, between the lens and a wall that the view passes through (`holes`), at least `by` metres past it? The wall would hide it.
    pub fn past_wall(&self, at: Vec3, by: f32) -> bool {
        let [a, b, ball] = self.holes; ball.w > 0.0 && at.distance_squared(ball.truncate()) < ball.w * ball.w
            && [a, b].iter().any(|p| { let n = p.truncate().length(); n > 1e-3 && p.truncate().dot(at) + p.w > by * n })
    }
    /// Nothing out there may be seen through the hole: shots, smoke, vehicles, things on the ground. The world itself is left out by the shader.
    pub fn close_holes(&mut self) {
        if self.holes[2].w <= 0.0 { return } let holes = FrameScene { holes: self.holes, ..Default::default() };
        self.particles.retain(|p| !holes.past_wall(Vec3::from(p.pos), 0.0)); self.instances.retain(|i| !holes.past_wall(i.1.xform.w_axis.truncate(), 0.45));
    }
}
#[derive(Clone, Default)]
pub struct FrameScene {
    /// blows of air that start in this frame; plants lean away and swing back by themselves. Hand each one over once
    pub pushes: Vec<PlantPush>,
    /// everybody (and every vehicle) moving within 62 m of the camera where `CropMap::height` > 0, drawn or not: the crop bends around them
    pub movers: Vec<PlantMover>,
    pub cam: Camera, pub time: f32, pub dt: f32,
    /// true on camera cuts/teleports: reset temporal history
    pub cut: bool,
    /// (mesh, instance); renderer batches by mesh and LOD, and culls
    pub instances: Vec<(MeshId, Instance)>,
    pub skinned: Vec<SkinnedInstance>, pub bones: Vec<Mat4>, pub prev_bones: Vec<Mat4>,
    pub particles: Vec<Particle>, pub decals: Vec<Decal>, pub lights: Vec<PointLight>,
    /// open boats, from the world to boat space (see `hull`): no sea is drawn inside them. Empty = sea everywhere
    pub hulls: Vec<Mat4>,
    pub storm: Option<StormViz>,
    pub storm_focus: Option<Vec3>,
    /// Fraction of the squall visible during its arrival. Absent means fully formed.
    pub storm_opacity: Option<f32>,
    /// 0..1 full-screen effects
    pub hurt: f32, pub heal: f32, pub scope: f32, pub thermal: bool, pub saturation_loss: f32,
    /// pressure of a hit on the picture: screen direction it came from (xy, unit, +y down; zero = all round), strength 0..1 already faded, kind as in `BlowKind`
    pub blow: [f32; 4],
    pub ui: UiDrawList,
    /// metres from the camera to whoever is watched: leaves in between fade out so that they never hide them. 0 = off
    pub clear: f32,
    /// radius around whoever is watched of the cone from the lens that holds nothing solid: lamps, rails and posts in it fade out. 0 = off
    pub open: f32,
    /// half the width of the vehicle that is watched: leaves and crops make room for all of it. 0 = a person, who stands left of the view line
    pub girth: f32,
    /// house walls the view passes through (`CameraRig::holes`): two planes, and the ball in which they count. Zero = off
    pub holes: [Vec4; 3],
    /// light of a staged picture; None = the day of a match
    pub light: Option<SceneLight>,
}
