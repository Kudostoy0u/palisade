//! Every way a mesh reaches the screen must put its colour there. APP-001: a lost line in mesh_vs hid all meshes while everything else kept working.
#![cfg(target_os = "macos")]
#[path = "../examples/common/mod.rs"] mod common;
use pal_core::{hero::HeroSet, material::Mat, mesh::*, scene::*, world::*, *};
use pal_render::*;
use std::sync::Arc;
/// How red the middle of the picture is, 0..1.
fn red(im: &Image) -> f32 { let (mut n, mut k) = (0, 0); for y in im.h / 2 - 20..im.h / 2 + 20 { for x in im.w / 2 - 20..im.w / 2 + 20 { let p = im.px[(y * im.w + x) as usize]; k += 1; n += (p[0] as i32 > p[1].max(p[2]) as i32 + 40) as u32 } } n as f32 / k as f32 }
#[test] fn every_mesh_path_draws() {
    let ball = sphere(1.2, 24).paint(Mat::Plastic, [235, 30, 20]); let mut skinned = ball.clone(); skinned.skin = vec![SkinAttr { joints: [0; 4], weights: [255, 0, 0, 0] }; skinned.verts.len()];
    let mut white = sphere(1.2, 24).paint(Mat::Plastic, [255; 3]); for v in &mut white.verts { v.uv = [0.5, 0.5] }
    let mut reg = MeshRegistry::new(); let id = reg.add("ball", ball, vec![]); let sk = reg.add("skinned", skinned, vec![]); let he = reg.add("hero", white, vec![]); let far = Vec3::Y * 40.0;
    // a baked person: two metres up in its own space (below half a metre boots keep their own colour), cloth in the hero's Main colour, a green second layer that must never show
    let mut person = sphere(1.2, 24).paint(Mat::Fabric, [255; 3]); for v in &mut person.verts { v.uv = [0.5, 0.5]; v.pos[1] += 2.0 } person.skin = vec![SkinAttr { joints: [0; 4], weights: [255, 0, 0, 0] }; person.verts.len()]; let pe = reg.add("person", person, vec![]); let coat = colourway::cloth(0).map_or([200; 3], |c| c.from[0]);
    let mats = common::materials(); let one = Image::new(8, 8); let mut r = Renderer::new(&RenderInit { reg: &reg, materials: &mats, fx_atlas: &one, font: (8, 8, &[0u8; 64]), icons: &one, items: &one }).expect("renderer");
    let world = |objects: Vec<WorldObject>| Arc::new(WorldData { terrain: Terrain { hf: phys::HeightField::flat(65, 4.0, 0.0), splat_a: vec![[255, 0, 0, 0]; 65 * 65], splat_b: vec![[0; 4]; 65 * 65], tint: vec![[128, 128, 128, 0]; 65 * 65] }, objects, loot: vec![], pois: vec![], water: vec![], map: Image::new(8, 8), lobby: Vec3::ZERO });
    let block = |c: [u8; 4]| common::bc7_block(&[c; 16]).to_vec(); let set = HeroSet { name: "hero".into(), size: 4, mips: 1, ways: 1, lods: 1, albedo: block([230, 25, 15, 255]), normal: { let mut n = vec![0u8; 16]; n[0] = 128; n[1] = 128; n[8] = 128; n[9] = 128; n }, orm: block([255, 120, 0, 255]), ..Default::default() };
    let two = HeroSet { name: "person".into(), ways: 2, albedo: [block([coat[0], coat[1], coat[2], 255]), block([10, 220, 10, 255])].concat(), ..set.clone() };
    r.set_hero(&reg, &[set, two]).expect("hero set");
    let base = FrameScene { cam: common::cam(far + Vec3::Z * 5.0, far, 0.8), time: 20.0, dt: 0.016, ..Default::default() }; let mut bad = vec![];
    let mut check = |what: &str, r: &mut Renderer, s: &FrameScene, want: bool| { let v = red(&r.capture(s, 320, 240)); if let Some(e) = r.last_error.take() { bad.push(format!("{what}: {e}")) } if if want { v < 0.95 } else { v > 0.05 } { bad.push(format!("{what}: {:.0} % red", v * 100.0)) } };
    r.set_world(world(vec![])); check("empty", &mut r, &base, false);
    let mut s = base.clone(); s.instances.push((id, Instance::new(Mat4::from_translation(far)))); check("dynamic", &mut r, &s, true);
    let mut s = base.clone(); s.bones = vec![Mat4::IDENTITY]; s.prev_bones = s.bones.clone(); s.skinned.push(SkinnedInstance { mesh: sk, inst: Instance::new(Mat4::from_translation(far)), bone_base: 0, bone_count: 1 }); check("skinned", &mut r, &s, true);
    for (what, way, want) in [("a baked person as made", None, false), ("a baked person in a red colourway", Some(0), true)] { let mut s = base.clone(); s.bones = vec![Mat4::IDENTITY]; s.prev_bones = s.bones.clone(); let mut inst = Instance::new(Mat4::from_translation(far - Vec3::Y * 2.0)); inst.fx.y = colourway::code(0, way, 0); s.skinned.push(SkinnedInstance { mesh: pe, inst, bone_base: 0, bone_count: 1 }); check(what, &mut r, &s, want) }
    let mut s = base.clone(); s.instances.push((he, Instance::new(Mat4::from_translation(far)))); check("hero textures", &mut r, &s, true);
    let mut s = base.clone(); let mut i = Instance::new(Mat4::from_translation(far)); i.fx.z = 0.05; s.instances.push((id, i)); check("damaged (fx variant)", &mut r, &s, true);
    let mut s = base.clone(); let mut i = Instance::new(Mat4::from_translation(far)); i.fx.z = -1.0; s.instances.push((id, i)); check("fully see-through (fx.z = -1)", &mut r, &s, false);
    r.set_world(world(vec![WorldObject { mesh: id, pos: far, rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: false }])); check("static world object", &mut r, &base, true);
    assert!(bad.is_empty(), "{bad:#?}");
}
