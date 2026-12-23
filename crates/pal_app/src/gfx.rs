//! The renderer as the application sees it. On macOS this is pal_render; elsewhere (the Linux build box) a stand-in that draws nothing, so asset
//! baking, scripts, long AI soaks and unit tests run there with the same code.
#[cfg(target_os = "macos")]
pub use pal_render::{RenderInit, RenderStats, Renderer};

#[cfg(not(target_os = "macos"))]
pub use null::*;
#[cfg(not(target_os = "macos"))]
mod null {
    use pal_core::{material::MaterialTextures, scene::FrameScene, *};
    use std::sync::Arc;
    pub struct RenderInit<'a> { pub reg: &'a MeshRegistry, pub materials: &'a MaterialTextures, pub fx_atlas: &'a Image, pub font: (u32, u32, &'a [u8]), pub icons: &'a Image, pub items: &'a Image }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct RenderStats { pub gpu_ms: f32, pub cpu_ms: f32, pub draws: u32, pub tris: u64, pub scale: f32, pub passes: [f32; 12] }
    #[derive(Default)]
    pub struct Renderer { pub last_error: Option<String> }
    impl Renderer {
        pub fn new(_: &RenderInit) -> Result<Renderer, String> { Ok(Renderer::default()) }
        pub fn set_hero(&mut self, _: &MeshRegistry, _: &[hero::HeroSet]) -> Result<(), String> { Ok(()) }
        pub fn set_world(&mut self, _: Arc<WorldData>) {}
        pub fn set_object_visible(&mut self, _: u32, _: bool) {}
        pub fn show_all_objects(&mut self) {}
        pub fn stats(&self) -> RenderStats { RenderStats::default() }
        /// A 1x1 image: there is no GPU here, and a blank full-size picture could be mistaken for a rendering bug.
        pub fn capture(&mut self, _: &FrameScene, _: u32, _: u32) -> Image { Image::new(1, 1) }
    }
}
/// Internal scale of captures: what the picture is judged at, and what a player gets when the renderer is at its lowest allowed step.
pub const PLAY_SCALE: f32 = 0.48;
/// Set the internal scale and return the old one.
#[cfg(target_os = "macos")]
pub fn set_scale(r: &mut Renderer, s: f32) -> f32 { std::mem::replace(&mut r.settings().scale, s) }
#[cfg(not(target_os = "macos"))]
pub fn set_scale(_: &mut Renderer, s: f32) -> f32 { s }
/// The scene as object classes instead of colours: the check that everything is drawn (tools/picture.sh).
#[cfg(target_os = "macos")]
pub fn mask(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32) -> pal_core::Image { r.mask = true; let im = r.capture(s, w, h); r.mask = false; im }
#[cfg(not(target_os = "macos"))]
pub fn mask(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32) -> pal_core::Image { r.capture(s, w, h) }
