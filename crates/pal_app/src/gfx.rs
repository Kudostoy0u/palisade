//! The renderer as the application sees it. On macOS, and elsewhere with the feature `vulkan`, this is pal_render (`cfg(pal_gpu)`, set by build.rs).
//! Without it (the Linux build boxes) a stand-in that draws nothing, so asset baking, scripts, long AI soaks and unit tests run there with the same code.
#[cfg(pal_gpu)]
pub use pal_render::{thermal_state, FrameCost, InUse, RenderInit, RenderStats, Renderer, PARTS};

#[cfg(not(pal_gpu))]
pub use null::*;
#[cfg(not(pal_gpu))]
mod null {
    use pal_core::{material::MaterialTextures, scene::FrameScene, *};
    use std::sync::Arc;
    pub struct RenderInit<'a> { pub reg: &'a MeshRegistry, pub materials: &'a MaterialTextures, pub fx_atlas: &'a Image, pub font: (u32, u32, &'a [u8]), pub icons: &'a Image, pub items: &'a Image }
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct InUse { pub apple_upscaler: bool, pub scale: f32 }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct RenderStats { pub gpu_ms: f32, pub cpu_ms: f32, pub draws: u32, pub tris: u64, pub scale: f32, pub passes: [f32; 12] }
    #[derive(Clone, Copy, Default, Debug)]
    pub struct FrameCost { pub id: u64, pub end: f64, pub interval_ms: f32, pub busy_ms: f32, pub vert: [f32; 12], pub frag: [f32; 12] }
    pub const PARTS: [&str; 0] = [];
    pub fn thermal_state() -> i32 { 0 }
    #[derive(Default)]
    pub struct Renderer { pub last_error: Option<String> }
    impl Renderer {
        pub fn new(_: &RenderInit) -> Result<Renderer, String> { Ok(Renderer::default()) }
        pub fn with_quality(_: &RenderInit, _: &Tuning) -> Result<Renderer, String> { Ok(Renderer::default()) }
        pub fn set_quality(&mut self, _: &Tuning) {}
        pub fn set_hero(&mut self, _: &MeshRegistry, _: &[hero::HeroSet]) -> Result<(), String> { Ok(()) }
        pub fn set_solid(&mut self, _: Vec<Vec<hidden::Face>>) {}
        pub fn set_world(&mut self, _: Arc<WorldData>) {}
        pub fn set_object_visible(&mut self, _: u32, _: bool) {}
        pub fn show_all_objects(&mut self) {}
        pub fn set_ui_picture(&mut self, _: scene::UiTex, _: Option<&Image>) -> Result<(), String> { Ok(()) }
        pub fn stats(&self) -> RenderStats { RenderStats::default() }
        pub fn in_use(&self) -> Option<InUse> { None }
        /// A 1x1 image: there is no GPU here, and a blank full-size picture could be mistaken for a rendering bug.
        pub fn capture(&mut self, _: &FrameScene, _: u32, _: u32) -> Image { Image::new(1, 1) }
    }
}
/// Internal scale of captures: what the picture is judged at, and what a player gets when the renderer is at its lowest allowed step.
pub const PLAY_SCALE: f32 = 0.48;
/// Set the internal scale and return the old one.
#[cfg(pal_gpu)]
pub fn set_scale(r: &mut Renderer, s: f32) -> f32 { std::mem::replace(&mut r.settings().scale, s) }
#[cfg(not(pal_gpu))]
pub fn set_scale(_: &mut Renderer, s: f32) -> f32 { s }
/// The scene as object classes instead of colours: the check that everything is drawn (tools/picture.sh).
/// One frame drawn without a window, as fast as the GPU takes them, with the automatic scale at work (`--gpu`).
#[cfg(pal_gpu)]
pub fn draw(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32, scale: f32) { let c = r.settings(); c.scale = scale; c.dynamic = true; r.render_offscreen(s, w, h) }
#[cfg(not(pal_gpu))]
pub fn draw(_: &mut Renderer, _: &pal_core::scene::FrameScene, _: u32, _: u32, _: f32) {}
#[cfg(pal_gpu)]
pub fn mask(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32) -> pal_core::Image { r.mask = true; let im = r.capture(s, w, h); r.mask = false; im }
#[cfg(not(pal_gpu))]
pub fn mask(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32) -> pal_core::Image { r.capture(s, w, h) }
/// One frame without a window at a fixed internal scale: the scaler would hide a change.
#[cfg(pal_gpu)]
pub fn draw_fixed(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32, scale: f32) { let c = r.settings(); c.scale = scale; c.dynamic = false; r.render_offscreen(s, w, h) }
#[cfg(pal_gpu)]
pub fn log_costs(r: &mut Renderer, on: bool) { r.log_costs(on) }
#[cfg(pal_gpu)]
pub fn take_costs(r: &mut Renderer) -> Vec<FrameCost> { r.take_costs() }
#[cfg(pal_gpu)]
pub fn leave_out(r: &mut Renderer, parts: u32) { r.leave_out(parts) }
#[cfg(not(pal_gpu))]
pub fn draw_fixed(_: &mut Renderer, _: &pal_core::scene::FrameScene, _: u32, _: u32, _: f32) {}
#[cfg(not(pal_gpu))]
pub fn log_costs(_: &mut Renderer, _: bool) {}
#[cfg(not(pal_gpu))]
pub fn take_costs(_: &mut Renderer) -> Vec<FrameCost> { vec![] }
#[cfg(not(pal_gpu))]
pub fn leave_out(_: &mut Renderer, _: u32) {}
#[cfg(pal_gpu)]
pub fn ready_costs(r: &mut Renderer) -> Vec<FrameCost> { r.ready_costs() }
#[cfg(pal_gpu)]
pub fn frame_id(r: &Renderer) -> u64 { r.frame_id() }
#[cfg(not(pal_gpu))]
pub fn ready_costs(_: &mut Renderer) -> Vec<FrameCost> { vec![] }
#[cfg(not(pal_gpu))]
pub fn frame_id(_: &Renderer) -> u64 { 0 }
/// The input order for the next frames: false = wait for the display inside `render`, true = before reading input.
#[cfg(pal_gpu)]
pub fn set_order(r: &mut Renderer, early: bool) { r.set_early_wait(early) }
/// What the renderer really did: the switch, and whether the latest picture was taken early.
#[cfg(pal_gpu)]
pub fn order_now(r: &Renderer) -> (bool, Option<bool>) { r.order_now() }
/// A frame for the layer with no window around it: the whole path of a window except the display.
#[cfg(pal_gpu)]
pub fn draw_layer(r: &mut Renderer, s: &pal_core::scene::FrameScene, scale: f32, dynamic: bool) { let c = r.settings(); c.scale = scale; c.dynamic = dynamic; r.render(s) }
#[cfg(pal_gpu)]
pub fn open_layer(r: &mut Renderer, w: u32, h: u32) { r.resize(w, h); r.track_shown() }
#[cfg(pal_gpu)]
pub fn layer_shown(r: &Renderer) -> Vec<(u64, f64)> { r.take_shown() }
#[cfg(pal_gpu)]
pub fn layer_wait(r: &mut Renderer) { r.wait_ready() }
#[cfg(not(pal_gpu))]
pub fn set_order(_: &mut Renderer, _: bool) {}
#[cfg(not(pal_gpu))]
pub fn order_now(_: &Renderer) -> (bool, Option<bool>) { (false, None) }
#[cfg(not(pal_gpu))]
pub fn draw_layer(_: &mut Renderer, _: &pal_core::scene::FrameScene, _: f32, _: bool) {}
#[cfg(not(pal_gpu))]
pub fn open_layer(_: &mut Renderer, _: u32, _: u32) {}
#[cfg(not(pal_gpu))]
pub fn layer_shown(_: &Renderer) -> Vec<(u64, f64)> { vec![] }
#[cfg(not(pal_gpu))]
pub fn layer_wait(_: &mut Renderer) {}
/// What the latest frame drew: view, mesh name, LOD, still scenery, count, triangles, of them cutout, by average size (<0.25 px, 1, 4, 16, above), of objects under two shadow texels.
#[cfg(pal_gpu)]
pub fn geometry(r: &Renderer, names: &dyn Fn(u32) -> String, h: f32, cam: &pal_core::scene::Camera) -> String {
    let mut s = String::from("view,mesh,lod,still,count,tris,cutout,t025,t1,t4,t16,big,tiny\n"); for g in r.geometry(h, cam.fov_y, cam.pos) { s += &format!("{},{},{},{},{},{},{},{},{},{},{},{},{}\n", g.view, names(g.mesh), g.lod, g.still as u8, g.count, g.tris, g.cutout, g.size[0], g.size[1], g.size[2], g.size[3], g.size[4], g.off_edge) } s
}
#[cfg(not(pal_gpu))]
pub fn geometry(_: &Renderer, _: &dyn Fn(u32) -> String, _: f32, _: &pal_core::scene::Camera) -> String { String::new() }
/// `--film`: the next frame of a running picture. No reset and no repeats, unlike `Renderer::capture`.
#[cfg(pal_gpu)]
pub fn film(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32, scale: f32) { let c = r.settings(); c.scale = scale; c.dynamic = false; r.render_offscreen(s, w, h) }
#[cfg(not(pal_gpu))]
pub fn film(_: &mut Renderer, _: &pal_core::scene::FrameScene, _: u32, _: u32, _: f32) {}
#[cfg(pal_gpu)]
pub fn film_shot(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32, scale: f32) -> pal_core::Image { film(r, s, w, h, scale); r.read_offscreen() }
#[cfg(not(pal_gpu))]
pub fn film_shot(r: &mut Renderer, s: &pal_core::scene::FrameScene, w: u32, h: u32, _: f32) -> pal_core::Image { r.capture(s, w, h) }
/// A picture for a file, or why there is none. On macOS a fault is only logged (`headless::flush`). A rented machine has nobody who reads its log, so there a lost
/// device or a picture of one single colour is an error and ends the program with exit code 1.
#[cfg(all(pal_gpu, not(target_os = "macos")))]
pub fn checked(r: &mut Renderer, im: pal_core::Image) -> Result<pal_core::Image, String> {
    if let Some(e) = r.last_error.take() { return Err(format!("the picture was not drawn: {e}")) }
    let first = im.px.first(); if im.px.iter().all(|p| Some(p) == first) { return Err(format!("the picture is empty: {} x {} points of one colour", im.w, im.h)) }
    Ok(im)
}
#[cfg(any(not(pal_gpu), target_os = "macos"))]
pub fn checked(_: &mut Renderer, im: pal_core::Image) -> Result<pal_core::Image, String> { Ok(im) }
