//! Each level of the graphics menu, right after the start and after a change in play: does the renderer use what the level says?
#![cfg(target_os = "macos")]
#[path = "../examples/common/mod.rs"] mod common;
use pal_core::{material::Mat, mesh::*, quality::Level, scene::*, *};
use pal_render::*;
const SIZE: (u32, u32) = (320, 208);

/// One frame at a level, as the window does it: limit of the scale, quality, picture. Then what is wrong, in words.
fn wrong(r: &mut Renderer, l: Level, when: &str) -> Vec<String> {
    let t = l.quality().tuning(); let c = r.settings(); c.scale = l.scale(); c.dynamic = true; r.set_quality(&t);
    let far = Vec3::Y * 40.0; r.render_offscreen(&FrameScene { cam: common::cam(far + Vec3::Z * 5.0, far, 0.8), dt: 0.016, ..Default::default() }, SIZE.0, SIZE.1);
    let Some(u) = r.in_use() else { return vec![format!("{when}: nothing drawn")] };
    let mut bad = vec![]; let mut same = |what: &str, is: f32, want: f32| if (is - want).abs() > 0.01 { bad.push(format!("{} {when}: {what} is {is}, wanted {want}", l.label())) };
    let apple = t.metalfx && std::env::var_os("PAL_NO_METALFX").is_none();
    same("Apple's upscaler", u.apple_upscaler as u8 as f32, apple as u8 as f32);
    same("scale", u.scale, l.scale()); same("share of the inner picture", u.inner as f32 / u.outer as f32, l.scale());
    same("shadow map", u.shadow_edge as f32, t.shadow_res as f32); same("distances of detail", u.detail.unwrap_or(0.0), t.lod);
    if let Some(e) = r.last_error.take() { bad.push(format!("{} {when}: {e}", l.label())) }
    bad
}

#[test] fn every_level_is_what_the_renderer_uses() {
    let ball = |n| sphere(1.2, n).paint(Mat::Plastic, [235, 30, 20]);
    let mut reg = MeshRegistry::new(); reg.add_lods("ball", vec![(ball(24), 20.0), (ball(12), 200.0), (ball(6), 900.0)], vec![]);
    let mats = common::materials(); let one = Image::new(8, 8); let mut bad = vec![];
    for start in Level::ALL {
        let init = RenderInit { reg: &reg, materials: &mats, fx_atlas: &one, font: (8, 8, &[0u8; 64]), icons: &one, items: &one };
        let mut r = Renderer::with_quality(&init, &start.quality().tuning()).expect("renderer");
        bad.extend(wrong(&mut r, start, "at the start"));
        for next in Level::ALL { bad.extend(wrong(&mut r, next, &format!("after a start at {}", start.label()))); bad.extend(wrong(&mut r, start, "back again")) }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
