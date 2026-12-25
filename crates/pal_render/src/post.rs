//! Cheaper versions of two full-screen passes in shaders/{light,post}.metal; the renderer chooses per frame.
use crate::{frame::Targets, gpu::*};

pub struct Post { half: Cps, /// as designed, less, more (`Tuning::ao`)
    ao: [Cps; 3], blur: Cps, /// final picture when no hurt, heal, scope or squall effect is on
    pub calm: Rps }
impl Post {
    pub fn new(g: &Gpu, sh: &Shaders) -> Result<Post, String> {
        let calm = sh.pipeline(g, &Pso { module: Module::Post, vs: "fs_vs", fs: Some("final_calm_fs"), consts: vec![], color: vec![WindowSurface::FORMAT], depth: None, blend: Blend::Off, label: "final, calm" })?;
        Ok(Post { half: sh.compute(g, Module::Light, "ao_half_cs", &[])?, ao: [sh.compute(g, Module::Light, "ao2_cs", &[])?, sh.compute(g, Module::Light, "ao2_cs", &[(8, true)])?, sh.compute(g, Module::Light, "ao2_cs", &[(9, true)])?], blur: sh.compute(g, Module::Light, "ao_blur2_cs", &[])?, calm })
    }
    /// Ambient occlusion into `t.ao[1]`; the frame uniforms are bound at buffer 0. `quality`: `Tuning::ao[0]`, 2 = as designed.
    pub fn ao(&self, e: &ComputePass, t: &Targets, rw: u32, rh: u32, quality: u32) {
        let (w, h) = (rw / 2, rh / 2); e.t(0, &t.zc); e.t(1, &t.zh); e.run(&self.half, w, h); e.t(1, &t.ao[0]); e.t(2, &t.zh); e.run(&self.ao[match quality { 0 | 1 => 1, 2 => 0, _ => 2 }], w, h); e.t(0, &t.ao[0]); e.t(1, &t.ao[1]); e.run(&self.blur, w, h);
    }
}
