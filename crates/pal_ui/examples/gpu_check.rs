//! Draws UI screens with FRAGMENT_MSL on the GPU and compares them with the CPU reference (soft.rs). Writes shots/pal_ui/gpu_*.png.
#[cfg(not(target_os = "macos"))]
fn main() { eprintln!("needs Metal (macOS)") }
#[cfg(target_os = "macos")]
fn main() { gpu::main() }
#[cfg(target_os = "macos")]
mod gpu {
use objc2::{rc::Retained, runtime::ProtocolObject as P};
use objc2_foundation::NSString;
use objc2_metal::*;
use pal_core::{scene::*, *};
use pal_ui::{soft::*, *};
use std::{ffi::c_void, ptr::NonNull};

const VS: &str = r#"#include <metal_stdlib>
using namespace metal; constexpr sampler s_lin(filter::linear, address::clamp_to_edge);
struct V { packed_float2 pos, uv; uchar4 col; uint mode; packed_float4 rect, extra; };
struct UO { float4 pos [[position]]; float2 uv; float4 col; float4 rect; float4 extra [[flat]]; uint mode [[flat]]; };
vertex UO ui_vs(uint i [[vertex_id]], const device V* v [[buffer(0)]], constant float2& s [[buffer(1)]]) { UO o; float2 p = float2(v[i].pos) / s; o.pos = float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1); o.uv = v[i].uv; o.col = float4(v[i].col) / 255; o.rect = v[i].rect; o.extra = v[i].extra; o.mode = v[i].mode; return o; }
"#;
type Tex = Retained<P<dyn MTLTexture>>;
fn tex(d: &P<dyn MTLDevice>, w: u32, h: u32, f: MTLPixelFormat, bpp: usize, px: &[u8], usage: MTLTextureUsage) -> Tex {
    unsafe { let t = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, w as usize, h as usize, false); t.setUsage(usage); t.setStorageMode(MTLStorageMode::Shared); let t = d.newTextureWithDescriptor(&t).expect("texture");
        t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w as usize, height: h as usize, depth: 1 } }, 0, NonNull::new(px.as_ptr() as *mut c_void).expect("ptr"), w as usize * bpp); t }
}
pub fn main() {
    let (w, h) = (2560u32, 1664u32); let (mut ui, t) = Ui::new(); let mut map = Image::new(256, 256); for (i, p) in map.px.iter_mut().enumerate() { *p = [(i % 256) as u8, (i / 256) as u8, 120, 255] } let mut items = Image::new(1024, 384); for (i, p) in items.px.iter_mut().enumerate() { let (x, y) = (i % 1024 % 128, i / 1024 % 128); let d = ((x as f32 - 64.).powi(2) + (y as f32 - 64.).powi(2)).sqrt(); *p = [220, 180, 90, ((50.0 - d) * 255.).clamp(0., 255.) as u8] }
    let d = MTLCreateSystemDefaultDevice().expect("no Metal device"); let q = d.newCommandQueue().expect("queue"); let src = NSString::from_str(&format!("{VS}{FRAGMENT_MSL}")); let lib = d.newLibraryWithSource_options_error(&src, None).unwrap_or_else(|e| panic!("MSL: {e}"));
    let pd = MTLRenderPipelineDescriptor::new(); pd.setVertexFunction(lib.newFunctionWithName(&NSString::from_str("ui_vs")).as_deref()); pd.setFragmentFunction(lib.newFunctionWithName(&NSString::from_str("ui_fs")).as_deref());
    unsafe { let c = pd.colorAttachments().objectAtIndexedSubscript(0); c.setPixelFormat(MTLPixelFormat::RGBA8Unorm); c.setBlendingEnabled(true); c.setSourceRGBBlendFactor(MTLBlendFactor::SourceAlpha); c.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha); c.setSourceAlphaBlendFactor(MTLBlendFactor::Zero); c.setDestinationAlphaBlendFactor(MTLBlendFactor::One); }
    let pso = d.newRenderPipelineStateWithDescriptor_error(&pd).unwrap_or_else(|e| panic!("PSO: {e}")); let rd = MTLTextureUsage::ShaderRead; let bytes = |i: &Image| -> Vec<u8> { i.px.iter().flatten().copied().collect() };
    let (ft, it, mt, xt) = (tex(&d, t.font.0, t.font.1, MTLPixelFormat::R8Unorm, 1, &t.font.2, rd), tex(&d, t.icons.w, t.icons.h, MTLPixelFormat::RGBA8Unorm, 4, &bytes(&t.icons), rd), tex(&d, map.w, map.h, MTLPixelFormat::RGBA8Unorm, 4, &bytes(&map), rd), tex(&d, items.w, items.h, MTLPixelFormat::RGBA8Unorm, 4, &bytes(&items), rd));
    for sc in [Screen::Playing, Screen::Map, Screen::Settings, Screen::Victory] {
        let mut hs = HudState { screen: sc, size: vec2(w as f32, h as f32), scale: 2.0, time: 1.0, dt: 1.0 / 60.0, health: 61.0, shield: 40.0, crosshair: true, spread_px: 30.0, hit_age: 0.05, alive: 30, kills: 2, storm_label: "Squall closes in".into(), storm_secs: 42.0, zone: (vec2(20., 30.), 110.0), next_zone: Some((vec2(-30., 0.), 60.0)), location: Some(("Copper Landing".into(), 1.0)), item_name: "Ridgeline Carbine".into(), mag: 22, reserve: 90, selected: 1, yaw: 0.4, mouse: vec2(-9., -9.), ..Default::default() }; hs.slots[0] = SlotView { item: Some(ItemKind::AssaultRifle), rarity: Some(Rarity::Epic), count: 22, is_gun: true };
        let mut dl = UiDrawList::default(); for _ in 0..200 { ui.frame(&hs, &mut dl); } let mut bg = Image::new(w, h); for (i, p) in bg.px.iter_mut().enumerate() { *p = [120, 170 - (i / w as usize / 20) as u8, 80, 255] }
        let rt = tex(&d, w, h, MTLPixelFormat::RGBA8Unorm, 4, &bytes(&bg), MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead); let mut out = bg.clone(); composite(&mut out, &dl, &SoftTex { font: Some((t.font.0, t.font.1, &t.font.2)), icons: Some(&t.icons), items: Some(&items), map: Some(&map) }); let vb: &[u8] = bytemuck::cast_slice(&dl.verts); let size = [w as f32, h as f32];
        let cb = q.commandBuffer().expect("cb"); unsafe {
            let buf = d.newBufferWithBytes_length_options(NonNull::new(vb.as_ptr() as *mut c_void).expect("ptr"), vb.len(), MTLResourceOptions::empty()).expect("vb"); let rp = MTLRenderPassDescriptor::new(); let a = rp.colorAttachments().objectAtIndexedSubscript(0); a.setTexture(Some(&rt)); a.setLoadAction(MTLLoadAction::Load); a.setStoreAction(MTLStoreAction::Store);
            let e = cb.renderCommandEncoderWithDescriptor(&rp).expect("enc"); e.setRenderPipelineState(&pso); e.setVertexBuffer_offset_atIndex(Some(&buf), 0, 0); e.setVertexBytes_length_atIndex(NonNull::from(&size).cast(), 8, 1);
            for c in &dl.cmds { let s = c.scissor.unwrap_or([0., 0., w as f32, h as f32]); let (x, y) = (s[0].clamp(0., w as f32) as usize, s[1].clamp(0., h as f32) as usize); let (x1, y1) = ((s[0] + s[2]).clamp(0., w as f32) as usize, (s[1] + s[3]).clamp(0., h as f32) as usize); if x1 <= x || y1 <= y { continue } e.setScissorRect(MTLScissorRect { x, y, width: x1 - x, height: y1 - y }); let tx = match c.tex { UiTex::Icons => &it, UiTex::Items => &xt, UiTex::Map => &mt, _ => &ft }; e.setFragmentTexture_atIndex(Some(tx), 0); e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, c.first as usize, c.count as usize) }
            e.endEncoding(); cb.commit(); cb.waitUntilCompleted(); let mut g = Image::new(w, h); rt.getBytes_bytesPerRow_fromRegion_mipmapLevel(NonNull::new(g.px.as_mut_ptr() as *mut c_void).expect("ptr"), w as usize * 4, MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w as usize, height: h as usize, depth: 1 } }, 0);
            let (mut mx, mut sum, mut bad) = (0i32, 0f64, 0usize); for (a, b) in g.px.iter().zip(&out.px) { let e = (0..3).map(|i| (a[i] as i32 - b[i] as i32).abs()).max().unwrap_or(0); mx = mx.max(e); sum += e as f64; bad += (e > 8) as usize } println!("{sc:?}: mean diff {:.4}/255, max {mx}, {bad} px differ by > 8, GPU {:.3} ms", sum / (w * h) as f64, (cb.GPUEndTime() - cb.GPUStartTime()) * 1e3); let _ = g.save_png(format!("shots/pal_ui/gpu_{}.png", format!("{sc:?}").to_lowercase()));
        }
    }
}
}
