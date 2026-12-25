//! Shader sources, compiled when the program starts, and the pipelines made from them.
//! `PAL_SHADERS=<folder>` replaces the .metal files found there (comparing versions, proving that a test catches a fault).
//! `PAL_SLANG=<folder>` uses functions that Slang produced (`<function>.metal.txt`, tools/slang/build.sh), see docs/VULKAN.md. A pipeline takes them
//! only when all its functions are there; without the variable nothing of this runs.
use super::*;
use rayon::prelude::*;
use std::{collections::HashMap, path::PathBuf};

type Lib = Obj<dyn MTLLibrary>;

#[cfg(test)]
#[path = "../../ways_tests.rs"]
mod ways_tests;

const COMMON: &str = include_str!("../../shaders/common.metal");

/// File name (without `.metal`) and text.
fn source(m: Module) -> (&'static str, &'static str) {
    match m {
        Module::Mesh => ("mesh", include_str!("../../shaders/mesh.metal")),
        Module::Terrain => ("terrain", include_str!("../../shaders/terrain.metal")),
        Module::Light => ("light", include_str!("../../shaders/light.metal")),
        Module::Trans => ("trans", include_str!("../../shaders/trans.metal")),
        Module::Post => ("post", include_str!("../../shaders/post.metal")),
        Module::Sky => ("sky", include_str!("../../shaders/sky.metal")),
        Module::SkyStaged => ("sky_staged", concat!("#define STAGED\n", include_str!("../../shaders/sky.metal"))),
    }
}

/// The compiled shader files.
pub struct Shaders {
    /// in the order of [`MODULES`]
    libs: Vec<Lib>,
    /// one library per function made by Slang
    slang: HashMap<String, Lib>,
}

impl Shaders {
    pub fn new(g: &Gpu) -> Result<Shaders, String> {
        let dir = std::env::var_os("PAL_SHADERS").map(PathBuf::from);
        let get = |name: &str, own: &str| {
            let file = dir.as_ref().and_then(|d| std::fs::read_to_string(d.join(format!("{name}.metal"))).ok());
            file.unwrap_or_else(|| own.to_string())
        };
        let common = get("common", COMMON);
        let one = |m: &Module| {
            let (name, own) = source(*m);
            library(g, name, &format!("{common}\n#line 1\n{}", get(name, own)))
        };
        let libs = MODULES.par_iter().map(one).collect::<Result<_, _>>()?;
        Ok(Shaders { libs, slang: slang(g)? })
    }

    fn function(&self, module: Module, name: &str, consts: &[(usize, bool)], slang: bool) -> Result<Obj<dyn MTLFunction>, String> {
        let own = self.libs.get(module as usize);
        let lib = if slang { self.slang.get(name) } else { own }.ok_or_else(|| format!("no library for {name}"))?;
        let c = MTLFunctionConstantValues::new();
        for (i, v) in consts {
            // SAFETY: pointer to a live bool, matching the declared type.
            unsafe { c.setConstantValue_type_atIndex(NonNull::from(v).cast(), MTLDataType::Bool, *i) }
        }
        lib.newFunctionWithName_constantValues_error(&ns(name), &c).map_err(|e| format!("function {name}: {}", e.localizedDescription()))
    }

    pub fn pipeline(&self, g: &Gpu, p: &Pso) -> Result<Rps, String> {
        let slang = self.slang.contains_key(p.vs) && p.fs.map_or(true, |f| self.slang.contains_key(f));
        let d = MTLRenderPipelineDescriptor::new();
        d.setLabel(Some(&ns(p.label)));
        d.setVertexFunction(Some(&*self.function(p.module, p.vs, &p.consts, slang)?));
        if let Some(fs) = p.fs {
            d.setFragmentFunction(Some(&*self.function(p.module, fs, &p.consts, slang)?));
        }
        for (i, f) in p.color.iter().enumerate() {
            // SAFETY: at most 8 attachments are ever described.
            let c = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) };
            c.setPixelFormat(native(*f));
            blend(&c, if i == 1 && *f == Fmt::R8 { None } else { Some(p.blend) })
        }
        if let Some(f) = p.depth {
            d.setDepthAttachmentPixelFormat(native(f))
        }
        g.dev.newRenderPipelineStateWithDescriptor_error(&d).map_err(|e| format!("pipeline {}: {}", p.label, e.localizedDescription()))
    }

    pub fn compute(&self, g: &Gpu, module: Module, name: &str, consts: &[(usize, bool)]) -> Result<Cps, String> {
        let f = self.function(module, name, consts, self.slang.contains_key(name))?;
        g.dev.newComputePipelineStateWithFunction_error(&f).map_err(|e| format!("compute {name}: {}", e.localizedDescription()))
    }
}

/// `None`: the reactive mask, which keeps the larger value.
fn blend(c: &MTLRenderPipelineColorAttachmentDescriptor, b: Option<Blend>) {
    use MTLBlendFactor as B;
    let (src, dst) = match b {
        Some(Blend::Off) => return,
        Some(Blend::Premul) => (B::One, B::OneMinusSourceAlpha),
        Some(Blend::Alpha) => (B::SourceAlpha, B::OneMinusSourceAlpha),
        None => {
            c.setRgbBlendOperation(MTLBlendOperation::Max);
            (B::One, B::One)
        }
    };
    c.setBlendingEnabled(true);
    c.setSourceRGBBlendFactor(src);
    c.setDestinationRGBBlendFactor(dst);
    if b.is_some() {
        c.setSourceAlphaBlendFactor(B::One);
        c.setDestinationAlphaBlendFactor(B::OneMinusSourceAlpha)
    }
}

fn library(g: &Gpu, name: &str, src: &str) -> Result<Lib, String> {
    let o = MTLCompileOptions::new();
    o.setLanguageVersion(MTLLanguageVersion::Version3_1);
    #[allow(deprecated)]
    o.setFastMathEnabled(true);
    g.dev.newLibraryWithSource_options_error(&ns(src), Some(&o)).map_err(|e| format!("shader {name}: {}", e.localizedDescription()))
}

// ---------- shaders made by Slang ----------

pub(super) fn slang_folder() -> Option<PathBuf> {
    std::env::var_os("PAL_SLANG").map(PathBuf::from)
}

fn slang(g: &Gpu) -> Result<HashMap<String, Lib>, String> {
    let Some(dir) = slang_folder() else { return Ok(HashMap::new()) };
    let mut files = vec![];
    for f in std::fs::read_dir(&dir).map_err(|e| format!("PAL_SLANG: {e}"))?.flatten() {
        if let Some(name) = f.file_name().to_string_lossy().strip_suffix(".metal.txt") {
            files.push((name.to_string(), std::fs::read_to_string(f.path()).map_err(|e| e.to_string())?))
        }
    }
    let made: HashMap<_, _> = files.par_iter().map(|(n, s)| Ok((n.clone(), library(g, n, s)?))).collect::<Result<_, String>>()?;
    eprintln!("pal_render: {} functions from Slang", made.len());
    Ok(made)
}

/// The samplers of common.slang, in its order.
pub(super) fn samplers(dev: &ProtocolObject<dyn MTLDevice>) -> Result<Vec<Obj<dyn MTLSamplerState>>, String> {
    use MTLSamplerMipFilter as Mip;
    let (clamp, repeat) = (MTLSamplerAddressMode::ClampToEdge, MTLSamplerAddressMode::Repeat);
    let (linear, nearest) = (MTLSamplerMinMagFilter::Linear, MTLSamplerMinMagFilter::Nearest);
    // address, filter, between mips, anisotropy, compares depth
    let table = [
        (clamp, linear, Mip::Linear, 1, false),
        (repeat, linear, Mip::Linear, 1, false),
        (clamp, nearest, Mip::NotMipmapped, 1, false),
        (repeat, linear, Mip::Linear, 4, false),
        (repeat, linear, Mip::Linear, 8, false),
        (clamp, linear, Mip::NotMipmapped, 1, true),
    ];
    let make = |&(address, filter, mip, anisotropy, compare): &(_, _, _, usize, bool)| {
        let d = MTLSamplerDescriptor::new();
        d.setMinFilter(filter);
        d.setMagFilter(filter);
        d.setMipFilter(mip);
        d.setSAddressMode(address);
        d.setTAddressMode(address);
        d.setRAddressMode(address);
        d.setMaxAnisotropy(anisotropy);
        if compare {
            d.setCompareFunction(MTLCompareFunction::LessEqual)
        }
        dev.newSamplerStateWithDescriptor(&d).ok_or_else(|| "sampler".to_string())
    };
    table.iter().map(make).collect()
}
