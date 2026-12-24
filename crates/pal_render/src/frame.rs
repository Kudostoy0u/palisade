//! Per-frame uniforms, cascades and size-dependent render targets.
use crate::cull::View;
use crate::gpu::*;
use bytemuck::{Pod, Zeroable};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_metal::MTLPixelFormat as F;
use objc2_metal_fx::*;
use pal_core::{glam::*, scene::*};

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct FrameU {
    pub vp: Mat4, pub vp_nj: Mat4, pub prev_vp: Mat4, pub view: Mat4,
    pub cam: Vec4, pub cam_r: Vec4, pub cam_u: Vec4, pub cam_f: Vec4, pub prev_cam: Vec4,
    pub size: Vec4, pub alloc: Vec4, pub jit: Vec4, pub sun: Vec4, pub sun_col: Vec4, pub amb_sky: Vec4, pub amb_hor: Vec4, pub amb_gnd: Vec4,
    pub fog: Vec4, pub storm: Vec4, pub terr: Vec4, pub wind: Vec4, pub misc: Vec4, pub grass: Vec4, pub out_size: Vec4,
    pub csm: [Mat4; 5], pub csm_p: [Vec4; 5], pub near: Vec4,
}
pub fn sun_dir() -> Vec3 { vec3(0.52, 0.58, 0.40).normalize() }
pub fn halton(mut i: u32, b: u32) -> f32 { let (mut f, mut r) = (1.0, 0.0); while i > 0 { f /= b as f32; r += f * (i % b) as f32; i /= b } r }

// ---------- shadow cascades ----------
pub const SHADOW_RES: u32 = 2048;
pub const TOP_RES: u32 = 1024;
pub const RADII: [f32; 4] = [8.5, 27.0, 88.0, 300.0];
#[derive(Clone, Default)]
pub struct Cascade { pub valid: bool, /// world -> clip for rendering
    pub vp: Mat4, /// world -> uv, depth
    pub tex: Mat4, pub texel: f32, pub depth: f32, pub view: Option<View> }
/// Texel-snapped bounding-sphere cascade so the map never swims as the camera turns or moves. Index 4 looks straight down.
pub fn cascade(i: usize, cam: &Camera) -> Cascade {
    let top = i == 4; let r = if top { 52.0 } else { RADII[i] }; let res = if top { TOP_RES } else { SHADOW_RES } as f32;
    let to = if top { Vec3::Y } else { sun_dir() }; let x = if top { Vec3::X } else { Vec3::Y.cross(to).normalize() }; let y = to.cross(x);
    let f = cam.fwd(); let flat = vec3(f.x, f.y * 0.6, f.z); let c = cam.pos + if top { vec3(f.x, 0.0, f.z) * r * 0.55 } else { flat * r * [0.55, 0.62, 0.70, 0.74][i] };
    let t = 2.0 * r / res; let snap = |v: f32| (v / t).floor() * t; let (cx, cy, cz) = (snap(c.dot(x)), snap(c.dot(y)), (c.dot(to) / 8.0).floor() * 8.0);
    let (up, down) = if top { (90.0, 40.0) } else { ([70.0, 120.0, 220.0, 420.0][i], r + 12.0) }; let depth = up + down; let near = cz + up;
    // clip.xy = (p·x - cx)/r etc.; clip.z grows away from the light
    let vp = Mat4::from_cols(vec4(x.x / r, y.x / r, -to.x / depth, 0.0), vec4(x.y / r, y.y / r, -to.y / depth, 0.0), vec4(x.z / r, y.z / r, -to.z / depth, 0.0), vec4(-cx / r, -cy / r, near / depth, 1.0));
    let tex = Mat4::from_cols(vec4(0.5, 0.0, 0.0, 0.0), vec4(0.0, -0.5, 0.0, 0.0), Vec4::Z, vec4(0.5, 0.5, 0.0, 1.0)) * vp; let cc = x * cx + y * cy + to * cz;
    Cascade { valid: true, vp, tex, texel: t, depth, view: Some(View::light(x, y, to, cc, r * 1.02, down, [0, 0, 1, 1, 1][i], [0.0, 0.10, 0.35, 1.3, 1.2][i], !top)) }
}

// ---------- targets ----------
pub const BLOOM: usize = 6;
pub struct Targets {
    pub w: u32, pub h: u32, pub aw: u32, pub ah: u32,
    pub hdr: Tex, pub alb: Tex, pub nrm: Tex, pub misc: Tex, pub mot: Tex, pub zc: Tex, /// view depth in metres at half resolution, 0 = sky (ambient occlusion)
    pub zh: Tex, pub depth: Tex, pub hdr2: Tex, pub react: Tex, pub ao: [Tex; 2], pub up: [Tex; 2], pub bloom: Vec<(Tex, u32, u32)>, pub bloom_up: Vec<Tex>,
    pub scaler: Option<Retained<ProtocolObject<dyn MTLFXTemporalScaler>>>, pub out: Option<Tex>,
    // temporal state
    pub prev_vp: Mat4, pub prev_cam: Vec3, pub prev_time: f32, pub frame: u32, pub fresh: bool, pub which: usize,
}
pub const HDR: F = F::RGBA16Float;
pub const GBUF: [F; 6] = [HDR, F::RGBA8Unorm_sRGB, F::RGB10A2Unorm, F::RGBA8Unorm, F::RG16Float, F::R32Float];
impl Targets {
    pub fn new(g: &Gpu, w: u32, h: u32, scale: f32, offscreen: bool, metalfx: bool) -> Result<Targets, String> {
        let (w, h) = (w.max(16), h.max(16)); let s = scale.clamp(0.34, 1.0); let (aw, ah) = (((w as f32 * s).ceil() as u32).max(8), ((h as f32 * s).ceil() as u32).max(8)); let d = |f| TexDesc::new(aw, ah, f);
        let mut scaler = None;
        // SAFETY: MetalFX descriptor setters take plain values; support is queried first.
        unsafe { if metalfx && MTLFXTemporalScalerDescriptor::supportsDevice(&g.dev) { let sd = MTLFXTemporalScalerDescriptor::new(); sd.setColorTextureFormat(HDR); sd.setDepthTextureFormat(F::Depth32Float); sd.setMotionTextureFormat(F::RG16Float); sd.setOutputTextureFormat(HDR); sd.setInputWidth(aw as usize); sd.setInputHeight(ah as usize); sd.setOutputWidth(w as usize); sd.setOutputHeight(h as usize); sd.setAutoExposureEnabled(false); sd.setRequiresSynchronousInitialization(true);
            sd.setInputContentPropertiesEnabled(true); let hi = MTLFXTemporalScalerDescriptor::supportedInputContentMaxScaleForDevice(&g.dev); sd.setInputContentMinScale(1.0); sd.setInputContentMaxScale(hi.min(3.0)); sd.setReactiveMaskTextureEnabled(true); sd.setReactiveMaskTextureFormat(F::R8Unorm); scaler = sd.newTemporalScalerWithDevice(&g.dev); } }
        let no = objc2_metal::MTLTextureUsage::Unknown; let (mut uc, mut um, mut ud, mut uo, mut ur) = (no, no, no, no, no); if let Some(s) = &scaler { // SAFETY: plain getters.
            unsafe { uc = s.colorTextureUsage(); um = s.motionTextureUsage(); ud = s.depthTextureUsage(); uo = s.outputTextureUsage(); ur = s.reactiveTextureUsage(); } }
        let (mut bloom, mut bloom_up) = (vec![], vec![]); for i in 0..BLOOM as u32 { let (bw, bh) = ((w >> (i + 2)).max(1), (h >> (i + 2)).max(1)); bloom.push((g.tex(TexDesc::new(bw, bh, F::RG11B10Float).rw(), "bloom")?, bw, bh)); bloom_up.push(g.tex(TexDesc::new(bw, bh, F::RG11B10Float).rw(), "bloom up")?) }
        let up = |l| g.tex(TexDesc::new(w, h, HDR).rw().rt().usage(uo), l); let ao = || g.tex(TexDesc::new(aw / 2 + 1, ah / 2 + 1, F::RG16Float).rw(), "ao"); let up0 = up("upscaled")?;
        Ok(Targets { w, h, aw, ah, hdr: g.tex(d(HDR).rt(), "hdr")?, alb: g.tex(d(GBUF[1]).tile_only(), "albedo tile")?, nrm: g.tex(d(GBUF[2]).tile_only(), "normal tile")?, misc: g.tex(d(GBUF[3]).tile_only(), "misc tile")?, mot: g.tex(d(GBUF[4]).rt().usage(um), "motion")?, zc: g.tex(d(GBUF[5]).rt(), "depth copy")?, zh: g.tex(TexDesc::new(aw / 2 + 1, ah / 2 + 1, F::R32Float).rw(), "half depth")?, depth: g.tex(d(F::Depth32Float).rt().usage(ud), "depth")?, hdr2: g.tex(d(HDR).rt().usage(uc), "hdr composite")?, react: g.tex(d(F::R8Unorm).rt().usage(ur), "reactive")?,
            ao: [ao()?, ao()?], up: [if scaler.is_some() { up0.clone() } else { up("upscaled b")? }, up0], bloom, bloom_up, scaler, out: if offscreen { Some(g.tex(TexDesc::new(w, h, F::BGRA8Unorm).rt(), "offscreen")?) } else { None }, prev_vp: Mat4::IDENTITY, prev_cam: Vec3::ZERO, prev_time: 0.0, frame: 0, fresh: true, which: 0 })
    }
}
