//! Real pal_ui draw lists through the renderer, compared with pal_ui's CPU reference composited over the same frame.
//! cargo run -p pal_render --features ui --example ui_check
#![cfg(target_os = "macos")]
use pal_core::{material::*, math::*, scene::*, *};
use pal_render::*;
use pal_ui::{soft::*, *};
fn diff(a: &Image, b: &Image) -> (f64, i32, u32) { let (mut sum, mut mx, mut bad) = (0f64, 0, 0); for (a, b) in a.px.iter().zip(&b.px) { let e = (0..3).map(|i| (a[i] as i32 - b[i] as i32).abs()).max().unwrap_or(0); sum += e as f64; mx = mx.max(e); bad += (e > 8) as u32 } (sum / a.px.len() as f64, mx, bad) }
fn main() -> Result<(), String> {
    let (w, h) = (1600u32, 1040u32); let (mut ui, t) = Ui::new(); let n = MATS.len() as u32; let block = [0u8; 16].repeat(n as usize); let mats = MaterialTextures { size: 4, mips: 1, layers: n, albedo: block.clone(), nrm: block };
    let mut items = Image::new(1024, 384); for (i, p) in items.px.iter_mut().enumerate() { let q = vec2((i % 1024 % 128) as f32, (i / 1024 % 128) as f32) - 64.0; *p = [220, 180, 90, ((50.0 - q.length()) * 255.).clamp(0., 255.) as u8] }
    let mut r = Renderer::new(&RenderInit { reg: &MeshRegistry::new(), materials: &mats, fx_atlas: &Image { w: 8, h: 8, px: vec![[255; 4]; 64] }, font: (t.font.0, t.font.1, &t.font.2), icons: &t.icons, items: &items })?; let mut worst = 0.0f64;
    for sc in [Screen::Playing, Screen::Settings, Screen::Victory, Screen::Inventory] {
        let mut hs = HudState { screen: sc, size: vec2(w as f32, h as f32), scale: 1.25, time: 1.0, dt: 1.0 / 60.0, health: 61.0, shield: 40.0, crosshair: true, spread_px: 30.0, hit_age: 0.05, alive: 30, kills: 2, storm_label: "Squall closes in".into(), storm_secs: 42.0, zone: (vec2(20., 30.), 110.0), next_zone: Some((vec2(-30., 0.), 60.0)), location: Some(("Copper Landing".into(), 1.0)), item_name: "Ridgeline Carbine".into(), mag: 22, reserve: 90, selected: 1, yaw: 0.4, mouse: vec2(-9., -9.), ..Default::default() };
        hs.slots[0] = SlotView { item: Some(ItemKind::AssaultRifle), rarity: Some(Rarity::Epic), count: 22, is_gun: true };
        let mut s = FrameScene { cam: Camera { pos: vec3(0.0, 30.0, 0.0), /* below the horizon: clouds advance between captures and would swamp the comparison */ rot: look_rot(0.6, -0.9), fov_y: 0.95, near: 0.08 }, time: 3.0, dt: 1.0 / 60.0, ..Default::default() }; let first = r.capture(&s, w, h); let mut want = r.capture(&s, w, h); let floor = diff(&first, &want); println!("{sc:?}: background alone, two captures: mean {:.4}, max {}, {} px > 8", floor.0, floor.1, floor.2);
        let mut dl = UiDrawList::default(); for _ in 0..200 { ui.frame(&hs, &mut dl); } let white = Image { w: 1, h: 1, px: vec![[255; 4]] }; composite(&mut want, &dl, &SoftTex { font: Some((t.font.0, t.font.1, &t.font.2)), icons: Some(&t.icons), items: Some(&items), map: Some(&white) });
        s.ui = dl; let got = r.capture(&s, w, h); let (mean, mx, bad) = diff(&got, &want); let mut bb = [w, h, 0, 0]; for (i, (a, b)) in got.px.iter().zip(&want.px).enumerate() { if (0..3).any(|c| (a[c] as i32 - b[c] as i32).abs() > 8) { let (x, y) = (i as u32 % w, i as u32 / w); bb = [bb[0].min(x), bb[1].min(y), bb[2].max(x), bb[3].max(y)] } } println!("  differing px within {bb:?}"); worst = worst.max(mean - floor.0); println!("{sc:?}: mean diff {mean:.4}/255, max {mx}, {bad} px differ by > 8, ui draws {}", s.ui.cmds.len()); let k = format!("{sc:?}").to_lowercase(); got.save_png(format!("shots/pal_render/ui_{k}.png")).map_err(|e| e.to_string())?; if let Some(e) = r.last_error.take() { return Err(e) }
    }
    if worst > 0.5 { return Err(format!("UI differs from the pal_ui reference (mean {worst:.3})")) } Ok(())
}
