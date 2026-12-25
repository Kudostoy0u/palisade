//! Per-frame uniforms, cascades and size-dependent render targets.
use crate::cull::View;
use crate::gpu::*;
use crate::light::SkyU;
use bytemuck::{Pod, Zeroable};
use pal_core::{glam::*, scene::*};

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct FrameU {
    pub vp: Mat4, pub vp_nj: Mat4, pub prev_vp: Mat4, pub view: Mat4,
    pub cam: Vec4, pub cam_r: Vec4, pub cam_u: Vec4, pub cam_f: Vec4, pub prev_cam: Vec4,
    pub size: Vec4, pub alloc: Vec4, pub jit: Vec4, pub sun: Vec4, pub sun_col: Vec4, pub amb_sky: Vec4, pub amb_hor: Vec4, pub amb_gnd: Vec4,
    pub fog: Vec4, pub storm: Vec4, pub terr: Vec4, pub wind: Vec4, pub misc: Vec4, pub grass: Vec4, pub out_size: Vec4,
    pub csm: [Mat4; 5], pub csm_p: [Vec4; 5], pub near: Vec4, /// see [`mark_movers`]
    pub movers: [UVec4; FAR_MAPS * 8], pub sky: SkyU, /// planes and ball of the house walls that are open (`FrameScene::holes`)
    pub holes: [Vec4; 3],
}
pub fn sun_dir() -> Vec3 { vec3(0.52, 0.58, 0.40).normalize() }
pub fn halton(mut i: u32, b: u32) -> f32 { let (mut f, mut r) = (1.0, 0.0); while i > 0 { f /= b as f32; r += f * (i % b) as f32; i /= b } r }

// ---------- shadow cascades ----------
pub const TOP_RES: u32 = 1024;
pub const RADII: [f32; 4] = [8.5, 27.0, 88.0, 300.0];
/// All cascades but the first are too dear to redraw every frame. Each has a second layer behind the four cascades for the dynamic things alone.
pub const FAR_MAPS: usize = 3;
/// First cascade with a second layer.
pub const FIRST_FAR: usize = RADII.len() - FAR_MAPS;
/// Cells per side of the grid that tells the shader where a far map has moving casters; one bit per cell, one row per `u32`.
const CELLS: f32 = 32.0;
/// Marks the cells that the shadow of a sphere reaches. The map looks along the light, so a caster and all of its shadow share the same cells.
pub fn mark_movers(grid: &mut [UVec4], map: &Cascade, size: u32, c: Vec3, r: f32) {
    let q = map.tex.transform_point3(c); let e = r / (map.texel * size as f32) + 4.0 / size as f32; // four texels for the soft edge
    let cell = |v: f32| (v * CELLS).floor(); let (x0, x1, y0, y1) = (cell(q.x - e).max(0.0), cell(q.x + e).min(CELLS - 1.0), cell(q.y - e).max(0.0), cell(q.y + e).min(CELLS - 1.0)); if !(x0 <= x1 && y0 <= y1) { return }
    let row = (u32::MAX >> (31 - (x1 - x0) as u32)) << x0 as u32; for y in y0 as usize..=y1 as usize { if let Some(g) = grid.get_mut(y / 4) { g[y % 4] |= row } }
}
#[derive(Clone, Default)]
pub struct Cascade { pub valid: bool, /// world -> clip for rendering
    pub vp: Mat4, /// world -> uv, depth
    pub tex: Mat4, pub texel: f32, pub depth: f32, pub view: Option<View> }
/// `size` is the edge of the map in texels.
/// Texel-snapped bounding-sphere cascade so the map never swims as the camera turns or moves. Index 4 looks straight down.
/// `sun`: unit direction towards the light. Casters towards it are never cut off, however low it stands: the view has no plane on that side.
pub fn cascade_to(i: usize, cam: &Camera, size: u32, sun: Vec3) -> Cascade {
    let top = i == 4; let r = if top { 52.0 } else { RADII[i] }; let res = if top { TOP_RES } else { size } as f32;
    let to = if top { Vec3::Y } else { sun }; let x = if top { Vec3::X } else { Vec3::Y.cross(to).normalize() }; let y = to.cross(x);
    let f = cam.fwd(); let flat = vec3(f.x, f.y * 0.6, f.z); let c = cam.pos + if top { vec3(f.x, 0.0, f.z) * r * 0.55 } else { flat * r * [0.55, 0.62, 0.70, 0.74][i] };
    let t = 2.0 * r / res; let snap = |v: f32| (v / t).floor() * t; let (cx, cy, cz) = (snap(c.dot(x)), snap(c.dot(y)), (c.dot(to) / 8.0).floor() * 8.0);
    let (up, down) = if top { (90.0, 40.0) } else { ([70.0, 120.0, 220.0, 420.0][i], r + 12.0) }; let depth = up + down; let near = cz + up;
    // clip.xy = (p·x - cx)/r etc.; clip.z grows away from the light
    let vp = Mat4::from_cols(vec4(x.x / r, y.x / r, -to.x / depth, 0.0), vec4(x.y / r, y.y / r, -to.y / depth, 0.0), vec4(x.z / r, y.z / r, -to.z / depth, 0.0), vec4(-cx / r, -cy / r, near / depth, 1.0));
    let tex = Mat4::from_cols(vec4(0.5, 0.0, 0.0, 0.0), vec4(0.0, -0.5, 0.0, 0.0), Vec4::Z, vec4(0.5, 0.5, 0.0, 1.0)) * vp; let cc = x * cx + y * cy + to * cz;
    Cascade { valid: true, vp, tex, texel: t, depth, view: Some(View::light(x, y, to, cc, r * 1.02, down, [0, 0, 1, 1, 1][i], [0.0, 0.10, 0.35, 1.3, 1.2][i], !top)) }
}

/// [`cascade_to`] by day.
#[cfg(test)] pub fn cascade(i: usize, cam: &Camera, size: u32) -> Cascade { cascade_to(i, cam, size, sun_dir()) }

// ---------- targets ----------
pub const BLOOM: usize = 6;
pub struct Targets {
    pub w: u32, pub h: u32, pub aw: u32, pub ah: u32,
    pub hdr: Tex, pub alb: Tex, pub nrm: Tex, pub misc: Tex, pub mot: Tex, pub zc: Tex, /// view depth in metres at half resolution, 0 = sky (ambient occlusion)
    pub zh: Tex, pub depth: Tex, pub hdr2: Tex, pub react: Tex, pub ao: [Tex; 2], pub up: [Tex; 2], pub bloom: Vec<(Tex, u32, u32)>, pub bloom_up: Vec<Tex>,
    pub scaler: Option<Upscaler>, pub out: Option<Tex>,
    // temporal state
    pub prev_vp: Mat4, pub prev_cam: Vec3, pub prev_time: f32, /// metres, see `cull::swap_band`
    pub swap: f32, pub frame: u32, pub fresh: bool, pub which: usize,
}
pub const HDR: Fmt = Fmt::Rgba16f;
pub const GBUF: [Fmt; 6] = [HDR, Fmt::Rgba8Srgb, Fmt::Rgb10a2, Fmt::Rgba8, Fmt::Rg16f, Fmt::R32f];
impl Targets {
    pub fn new(g: &Gpu, w: u32, h: u32, scale: f32, offscreen: bool, metalfx: bool) -> Result<Targets, String> {
        let (w, h) = (w.max(16), h.max(16)); let s = scale.clamp(0.34, 1.0); let (aw, ah) = (((w as f32 * s).ceil() as u32).max(8), ((h as f32 * s).ceil() as u32).max(8)); let d = |f| TexDesc::new(aw, ah, f);
        let scaler = if metalfx { Upscaler::new(g, (aw, ah), (w, h), HDR) } else { None }; let more = scaler.as_ref().map(|s| s.usage()).unwrap_or_default();
        let (mut bloom, mut bloom_up) = (vec![], vec![]); for i in 0..BLOOM as u32 { let (bw, bh) = ((w >> (i + 2)).max(1), (h >> (i + 2)).max(1)); bloom.push((g.tex(TexDesc::new(bw, bh, Fmt::Rg11b10f).rw(), "bloom")?, bw, bh)); bloom_up.push(g.tex(TexDesc::new(bw, bh, Fmt::Rg11b10f).rw(), "bloom up")?) }
        let up = |l| g.tex(TexDesc::new(w, h, HDR).rw().rt().also(more.out), l); let ao = || g.tex(TexDesc::new(aw / 2 + 1, ah / 2 + 1, Fmt::Rg16f).rw(), "ao"); let up0 = up("upscaled")?;
        Ok(Targets { w, h, aw, ah, hdr: g.tex(d(HDR).rt(), "hdr")?, alb: g.tex(d(GBUF[1]).tile_only(), "albedo tile")?, nrm: g.tex(d(GBUF[2]).tile_only(), "normal tile")?, misc: g.tex(d(GBUF[3]).tile_only(), "misc tile")?, mot: g.tex(d(GBUF[4]).rt().also(more.motion), "motion")?, zc: g.tex(d(GBUF[5]).rt(), "depth copy")?, zh: g.tex(TexDesc::new(aw / 2 + 1, ah / 2 + 1, Fmt::R32f).rw(), "half depth")?, depth: g.tex(d(Fmt::Depth32f).rt().also(more.depth), "depth")?, hdr2: g.tex(d(HDR).rt().also(more.color), "hdr composite")?, react: g.tex(d(Fmt::R8).rt().also(more.reactive), "reactive")?,
            ao: [ao()?, ao()?], up: [if scaler.is_some() { up0.clone() } else { up("upscaled b")? }, up0], bloom, bloom_up, scaler, out: if offscreen { Some(g.tex(TexDesc::new(w, h, Fmt::Bgra8).rt(), "offscreen")?) } else { None }, prev_vp: Mat4::IDENTITY, prev_cam: Vec3::ZERO, prev_time: 0.0, swap: 0.0, frame: 0, fresh: true, which: 0 })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lit(g: &[UVec4], q: Vec3) -> bool { let (x, y) = ((q.x * CELLS) as usize, (q.y * CELLS) as usize); g[y / 4][y % 4] >> x & 1 == 1 }
    /// A tiltrotor 180 m up marks the ground under its shadow, not the ground straight below it.
    #[test] fn movers_mark_the_ground_in_their_shadow() {
        let cam = Camera { pos: vec3(40.0, 200.0, -30.0), ..Default::default() }; let map = cascade(3, &cam, 2048); let mut g = [UVec4::ZERO; 8];
        let c = vec3(40.0, 180.0, -30.0); mark_movers(&mut g, &map, 2048, c, 12.0); let sun = sun_dir(); let ground = c - sun * (c.y / sun.y);
        assert!(lit(&g, map.tex.transform_point3(ground))); assert!(!lit(&g, map.tex.transform_point3(vec3(c.x, 0.0, c.z))));
    }
    /// Spheres over the rim or outside never write out of bounds, and one that covers the map fills it.
    #[test] fn movers_stay_inside_the_grid() {
        let map = cascade(2, &Camera::default(), 2048); let mid = map.vp.inverse().transform_point3(vec3(0.0, 0.0, 0.5)); let mut g = [UVec4::ZERO; 8];
        mark_movers(&mut g, &map, 2048, mid + Vec3::Y * 9000.0, 1.0); assert_eq!(g, [UVec4::ZERO; 8]); mark_movers(&mut g, &map, 2048, mid, 500.0); assert_eq!(g, [UVec4::MAX; 8]);
        mark_movers(&mut g, &map, 2048, Vec3::NAN, 1.0);
    }
}
