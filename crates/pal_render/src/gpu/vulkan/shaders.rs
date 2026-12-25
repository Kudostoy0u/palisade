//! Vulkan pipelines from the SPIR-V that `tools/slang/build.sh` makes and `tools/slang/spirv_table.sh` puts into `src/shaders/spirv/`.
//! The files are part of the program; `PAL_SPIRV=<folder>` replaces those that are found there as `<function>.spv`.
//! What a pipeline binds is read from the shaders themselves ([`super::spirv`]). A missing shader gives an empty pipeline, nothing is drawn with it.
use super::bind::{SetLayout, Shared, Stage};
use super::device::native;
use super::spirv::{self, Kind, Reflection};
use super::Gpu;
use crate::gpu::{Blend, Fmt, Module, Pso};
use ash::vk;
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// `SPIRV`: name of the function and the file.
#[path = "../../shaders/spirv/table.rs"]
pub mod table;

/// What the caller sets before the first draw of a pass; the values in the pipeline are not used.
const DYNAMIC: [vk::DynamicState; 9] = [
    vk::DynamicState::VIEWPORT,
    vk::DynamicState::SCISSOR,
    vk::DynamicState::CULL_MODE,
    vk::DynamicState::DEPTH_TEST_ENABLE,
    vk::DynamicState::DEPTH_WRITE_ENABLE,
    vk::DynamicState::DEPTH_COMPARE_OP,
    vk::DynamicState::DEPTH_BIAS_ENABLE,
    vk::DynamicState::DEPTH_BIAS,
    vk::DynamicState::DEPTH_CLAMP_ENABLE_EXT,
];

/// A render or compute pipeline and what it binds.
pub struct Pipeline {
    /// null: a shader is missing, leave the draw out
    pub raw: vk::Pipeline,
    pub layout: vk::PipelineLayout,
    /// reads colour targets of the running pass: it needs a barrier after the draws that wrote them
    pub reads_tile: bool,
    pub(super) label: String,
    /// set 0 and, for render pipelines, set 1
    pub(super) sets: Vec<Arc<SetLayout>>,
    /// Shaders with switches name slots that only the switched-on part reads, so an unbound slot is no fault there.
    switches: bool,
    told: AtomicBool,
    shared: Arc<Shared>,
}

pub type Rps = Arc<Pipeline>;
pub type Cps = Arc<Pipeline>;

impl Pipeline {
    /// Slots (bit n: binding n) that the shader names and nobody bound: a fault, or a line once when the shader has switches.
    pub(super) fn not_bound(&self, stage: Stage, bindings: u64) -> Result<(), String> {
        let names = || {
            let one = |b: &u32| if *b < 16 { format!("buffer {b}") } else { format!("texture {}", b - 16) };
            let list: Vec<_> = (0..u64::BITS).filter(|b| bindings >> b & 1 == 1).map(|b| one(&b)).collect();
            format!("{}: {stage:?} {} not bound", self.label, list.join(", "))
        };
        if !self.switches {
            return Err(names());
        }
        if !self.told.swap(true, Ordering::Relaxed) {
            eprintln!("pal_render: {}, zeros stand in", names())
        }
        Ok(())
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        // SAFETY: made by this device and destroyed once; the renderer waits for the GPU before it drops its pipelines. Null is allowed.
        unsafe { self.shared.dev.raw.destroy_pipeline(self.raw, None) }
    }
}

struct Code {
    module: vk::ShaderModule,
    entry: CString,
    about: Reflection,
}

/// All compiled shader functions. Only needed while pipelines are made.
pub struct Shaders {
    code: HashMap<String, Code>,
    /// names already reported as missing
    told: Mutex<HashSet<String>>,
    shared: Arc<Shared>,
}

impl Drop for Shaders {
    fn drop(&mut self) {
        // SAFETY: made by this device and destroyed once; finished pipelines do not need their modules.
        self.code.drain().for_each(|(_, c)| unsafe { self.shared.dev.raw.destroy_shader_module(c.module, None) })
    }
}

/// Reads one file. An empty one is a shader that did not compile.
fn load(shared: &Shared, bytes: &[u8]) -> Result<Code, String> {
    let words = spirv::words(bytes)?;
    let about = spirv::reflect(&words)?;
    let [(_, name)] = &about.entries[..] else { return Err(format!("{} functions in one file", about.entries.len())) };
    let entry = CString::new(name.as_str()).map_err(|e| e.to_string())?;
    let info = vk::ShaderModuleCreateInfo::default().code(&words);
    // SAFETY: SPIR-V words with a valid header; that the contents are valid is checked by tools/slang/validate.sh.
    let module = unsafe { shared.dev.raw.create_shader_module(&info, None) }.map_err(|e| e.to_string())?;
    Ok(Code { module, entry, about })
}

impl Shaders {
    pub fn new(g: &Gpu) -> Result<Shaders, String> {
        let dir = std::env::var_os("PAL_SPIRV").map(PathBuf::from);
        let mut files: HashMap<String, Vec<u8>> = table::SPIRV.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect();
        if let Some(dir) = &dir {
            for f in std::fs::read_dir(dir).map_err(|e| format!("PAL_SPIRV: {e}"))?.flatten() {
                if let Some(name) = f.file_name().to_string_lossy().strip_suffix(".spv") {
                    files.insert(name.to_string(), std::fs::read(f.path()).map_err(|e| format!("PAL_SPIRV {name}: {e}"))?);
                }
            }
        }
        let mut s = Shaders { code: HashMap::new(), told: Mutex::default(), shared: g.shared.clone() };
        for (name, bytes) in files.into_iter().filter(|(_, b)| !b.is_empty()) {
            match load(&s.shared, &bytes) {
                Ok(c) => drop(s.code.insert(name, c)),
                Err(e) => eprintln!("pal_render: shader {name}: {e}"),
            }
        }
        Ok(s)
    }

    /// `None`: not there, said once.
    fn code(&self, name: &str, stage: spirv::Stage) -> Result<Option<&Code>, String> {
        let Some(c) = self.code.get(name) else {
            if self.told.lock().unwrap_or_else(PoisonError::into_inner).insert(name.to_string()) {
                eprintln!("pal_render: shader {name} is missing, what it draws stays empty")
            }
            return Ok(None);
        };
        match c.about.entries.first() {
            Some((s, _)) if *s == stage => Ok(Some(c)),
            other => Err(format!("shader {name} is {other:?}, not {stage:?}")),
        }
    }

    fn finish(&self, label: String, code: &[&Code], sets: Vec<Arc<SetLayout>>, layout: vk::PipelineLayout) -> Pipeline {
        let reads = |c: &&Code| c.about.resources.iter().any(|r| r.kind == Kind::Tile);
        Pipeline {
            raw: vk::Pipeline::null(),
            layout,
            reads_tile: code.iter().any(reads),
            label,
            sets,
            switches: code.iter().any(|c| !c.about.constants.is_empty()),
            told: AtomicBool::new(false),
            shared: self.shared.clone(),
        }
    }

    fn empty(&self, label: String) -> Arc<Pipeline> {
        Arc::new(self.finish(label, &[], vec![], vk::PipelineLayout::null()))
    }

    /// A render pipeline. May run on several threads at once.
    pub fn pipeline(&self, _: &Gpu, p: &Pso) -> Result<Rps, String> {
        let label = format!("pipeline {} ({}, {})", p.label, p.vs, p.fs.unwrap_or("depth only"));
        let vs = self.code(p.vs, spirv::Stage::Vertex)?;
        let fs = p.fs.map(|f| self.code(f, spirv::Stage::Fragment)).transpose()?;
        let (Some(vs), true) = (vs, !matches!(fs, Some(None))) else { return Ok(self.empty(label)) };
        let fs = fs.flatten();
        let resources = |c: Option<&Code>| c.map(|c| c.about.resources.clone()).unwrap_or_default();
        let sets = vec![
            self.shared.set_layout(&resources(Some(vs)), vk::ShaderStageFlags::VERTEX),
            self.shared.set_layout(&resources(fs), vk::ShaderStageFlags::FRAGMENT),
        ];
        let sets = sets.into_iter().collect::<Result<Vec<_>, _>>().map_err(|e| format!("{label}: {e}"))?;
        let layout = self.shared.pipeline_layout(&sets)?;
        let code: Vec<_> = [Some(vs), fs].into_iter().flatten().collect();
        let mut made = self.finish(label, &code, sets, layout);
        if made.reads_tile && !self.shared.dev.local_read {
            eprintln!("pal_render: {}: this card cannot read targets inside a pass, left out", made.label);
            return Ok(self.empty(made.label.clone()));
        }
        made.raw = self.create(p, vs, fs, layout).map_err(|e| format!("{}: {e}", made.label))?;
        Ok(Arc::new(made))
    }

    fn create(&self, p: &Pso, vs: &Code, fs: Option<&Code>, layout: vk::PipelineLayout) -> Result<vk::Pipeline, String> {
        let (entries, values) = switches(&p.consts);
        let special = vk::SpecializationInfo::default().map_entries(&entries).data(bytemuck::cast_slice(&values));
        let stage = |c, flag| stage(c, flag).specialization_info(&special);
        let mut stages = vec![stage(vs, vk::ShaderStageFlags::VERTEX)];
        stages.extend(fs.map(|f| stage(f, vk::ShaderStageFlags::FRAGMENT)));
        // shaders fetch their vertices themselves
        let vertices = vk::PipelineVertexInputStateCreateInfo::default();
        let triangles =
            vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        // one of each, their values are dynamic
        let views = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        // Front faces are counter-clockwise on the screen, as on Metal. The specification takes the area of a triangle in framebuffer
        // coordinates, y down, as a = -1/2 * sum(x[i] * y[i+1] - x[i+1] * y[i]), and COUNTER_CLOCKWISE means: a > 0 is the front. With y down
        // the sum is negative for a triangle that is counter-clockwise to the eye, so a > 0. The viewport of negative height puts y of clip space
        // up on the screen, as Metal does: the same triangles look counter-clockwise on both, and no swap is needed.
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vk::PolygonMode::FILL)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .line_width(1.0);
        let samples =
            vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let depth = vk::PipelineDepthStencilStateCreateInfo::default();
        let written = fs.map_or(0, |f| f.about.outputs);
        let blends: Vec<_> = p.color.iter().enumerate().map(|(i, f)| blend(i, *f, p.blend, written >> i & 1 == 1)).collect();
        let blends = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blends);
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&DYNAMIC);
        let formats: Vec<_> = p.color.iter().map(|f| native(*f)).collect();
        // Without more words, input attachment n is colour target n: the default of VK_KHR_dynamic_rendering_local_read.
        let mut targets = vk::PipelineRenderingCreateInfo::default()
            .color_attachment_formats(&formats)
            .depth_attachment_format(p.depth.map_or(vk::Format::UNDEFINED, native));
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertices)
            .input_assembly_state(&triangles)
            .viewport_state(&views)
            .rasterization_state(&raster)
            .multisample_state(&samples)
            .depth_stencil_state(&depth)
            .color_blend_state(&blends)
            .dynamic_state(&dynamic)
            .layout(layout)
            .push_next(&mut targets);
        // SAFETY: everything `info` points to lives until the call returns; the cache may be used by several threads.
        let made = unsafe { self.shared.dev.raw.create_graphics_pipelines(self.shared.cache, &[info], None) };
        first(made)
    }

    pub fn compute(&self, _: &Gpu, _: Module, name: &str, consts: &[(usize, bool)]) -> Result<Cps, String> {
        let label = format!("compute {name}");
        let Some(c) = self.code(name, spirv::Stage::Compute)? else { return Ok(self.empty(label)) };
        let set = self.shared.set_layout(&c.about.resources, vk::ShaderStageFlags::COMPUTE);
        let sets = vec![set.map_err(|e| format!("{label}: {e}"))?];
        let layout = self.shared.pipeline_layout(&sets)?;
        let mut made = self.finish(label, &[c], sets, layout);
        let (entries, values) = switches(consts);
        let values = vk::SpecializationInfo::default().map_entries(&entries).data(bytemuck::cast_slice(&values));
        let stage = stage(c, vk::ShaderStageFlags::COMPUTE).specialization_info(&values);
        let info = vk::ComputePipelineCreateInfo::default().stage(stage).layout(layout);
        // SAFETY: as in `create`.
        let raw = unsafe { self.shared.dev.raw.create_compute_pipelines(self.shared.cache, &[info], None) };
        made.raw = first(raw).map_err(|e| format!("{}: {e}", made.label))?;
        Ok(Arc::new(made))
    }
}

fn stage(c: &Code, flag: vk::ShaderStageFlags) -> vk::PipelineShaderStageCreateInfo<'_> {
    vk::PipelineShaderStageCreateInfo::default().stage(flag).module(c.module).name(&c.entry)
}

fn first(made: Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>) -> Result<vk::Pipeline, String> {
    made.map_err(|(_, e)| e.to_string())?.first().copied().ok_or_else(|| "no pipeline came back".into())
}

/// The switches of a pipeline as Vulkan wants them: where each value lies, and the values. A number the shader does not have is allowed.
fn switches(consts: &[(usize, bool)]) -> (Vec<vk::SpecializationMapEntry>, Vec<vk::Bool32>) {
    const SIZE: usize = std::mem::size_of::<vk::Bool32>();
    let entry = |(i, c): (usize, &(usize, bool))| vk::SpecializationMapEntry {
        constant_id: c.0 as u32,
        offset: (i * SIZE) as u32,
        size: SIZE,
    };
    (consts.iter().enumerate().map(entry).collect(), consts.iter().map(|c| c.1 as vk::Bool32).collect())
}

/// Blending of colour target `i`, the same as in `metal/shaders.rs`. A target the shader does not write keeps what it holds, as on Metal;
/// in Vulkan it would become undefined, so writing is masked off.
fn blend(i: usize, f: Fmt, b: Blend, written: bool) -> vk::PipelineColorBlendAttachmentState {
    use vk::BlendFactor as B;
    let out = vk::PipelineColorBlendAttachmentState::default();
    if !written {
        return out;
    }
    let out = out.color_write_mask(vk::ColorComponentFlags::RGBA);
    // the reactive mask keeps the larger value
    if i == 1 && f == Fmt::R8 {
        let max = out.blend_enable(true).color_blend_op(vk::BlendOp::MAX).alpha_blend_op(vk::BlendOp::MAX);
        return max
            .src_color_blend_factor(B::ONE)
            .dst_color_blend_factor(B::ONE)
            .src_alpha_blend_factor(B::ONE)
            .dst_alpha_blend_factor(B::ONE);
    }
    let src = match b {
        Blend::Off => return out,
        Blend::Premul => B::ONE,
        Blend::Alpha => B::SRC_ALPHA,
    };
    out.blend_enable(true)
        .src_color_blend_factor(src)
        .dst_color_blend_factor(B::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(B::ONE)
        .dst_alpha_blend_factor(B::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_lie_one_behind_the_other() {
        let (entries, values) = switches(&[(0, true), (2, false), (4, true)]);
        assert_eq!(values, [1, 0, 1]);
        assert_eq!(entries.iter().map(|e| (e.constant_id, e.offset, e.size)).collect::<Vec<_>>(), [(0, 0, 4), (2, 4, 4), (4, 8, 4)]);
    }

    #[test]
    fn blending_is_that_of_metal() {
        let mask = blend(1, Fmt::R8, Blend::Premul, true);
        assert_eq!((mask.color_blend_op, mask.dst_color_blend_factor), (vk::BlendOp::MAX, vk::BlendFactor::ONE));
        let glass = blend(0, Fmt::Rgba16f, Blend::Premul, true);
        assert_eq!((glass.blend_enable, glass.src_color_blend_factor), (vk::TRUE, vk::BlendFactor::ONE));
        assert_eq!(blend(0, Fmt::Bgra8, Blend::Alpha, true).src_color_blend_factor, vk::BlendFactor::SRC_ALPHA);
        assert_eq!(blend(3, Fmt::Rgba8, Blend::Off, true).blend_enable, vk::FALSE);
        assert!(blend(3, Fmt::Rgba8, Blend::Off, false).color_write_mask.is_empty());
    }
}
