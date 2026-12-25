//! The colourways are computed twice, in mesh.metal and in pal_core::colourway. This runs the shader's `recolour` on the graphics chip (a compute pass, nothing is drawn) and compares.
use super::*;
use crate::assets::mat_table;
use pal_core::{colourway as cw, glam::vec3, material::{Mat, MATS}, math::Rng};

#[test]
fn the_shader_and_the_core_give_the_same_colours() {
    let g = Gpu::new().expect("a graphics chip"); let src = concat!(include_str!("shaders/common.metal"), "\n", include_str!("shaders/mesh.metal"), "
        kernel void ways_probe(device float4* io [[buffer(0)]], constant MatU* mats [[buffer(1)]], uint i [[thread_position_in_grid]]) { float4 c = io[i * 2], k = io[i * 2 + 1]; io[i * 2] = float4(float3(recolour(half3(c.xyz), uint(-k.x + 0.5), uint(k.y), uint(k.w), 0.0h, k.z, mats)), 1); }");
    let lib = library(&g, "mesh and probe", src).unwrap(); let pipe = g.dev.newComputePipelineStateWithFunction_error(&lib.newFunctionWithName(&ns("ways_probe")).unwrap()).unwrap();
    let mats = mat_table(&[]); assert!(mats.len() > MATS.len()); let mats = g.buf_with(&mats, "materials").unwrap();
    let (mut io, mut want, mut tied) = (vec![], vec![], 0); let mut r = Rng::new(9);
    for c in cw::CLOTH { for w in 0..=c.ways.len() { for person in [0u8, 3, 7] { let code = cw::code(c.outfit, w.checked_sub(1).map(|w| w as u8), person);
        for class in 1..=4u32 { for y in [0.1f32, 1.2] { for group in 0..=4usize { for _ in 0..4 { let a = vec3(r.range(0.01, 0.9), r.range(0.01, 0.9), r.range(0.01, 0.9)); let at = |k: f32| cw::recolour_as(code, class, group.checked_sub(1), y, a * k); if (at(1.01) - at(0.99)).abs().max_element() > 0.04 { tied += 1; continue } // between two keys: half floats may choose the other one
            io.push([a.x, a.y, a.z, 0.0]); io.push([code, class as f32, y, group as f32]); want.push(cw::recolour_as(code, class, group.checked_sub(1), y, a)) } } } }
    } } }
    let buf = g.buf_with(&io, "probe").unwrap(); let cb = g.command_buffer("ways").unwrap(); let e = cb.computeCommandEncoder().unwrap(); e.setComputePipelineState(&pipe);
    // SAFETY: both buffers outlive the command, which is waited for below.
    unsafe { e.setBuffer_offset_atIndex(Some(&buf), 0, 0); e.setBuffer_offset_atIndex(Some(&mats), 0, 1) }
    e.dispatchThreads_threadsPerThreadgroup(size(want.len() as u32, 1, 1), size(32, 1, 1)); e.endEncoding(); cb.commit(); cb.waitUntilCompleted();
    let mut got = vec![[0.0f32; 4]; io.len()]; read_buf(&buf, &mut got); let mut worst = 0.0f32;
    for (i, w) in want.iter().enumerate() { let v = got[i * 2]; let d = (vec3(v[0], v[1], v[2]) - *w).abs().max_element(); assert!(d < 0.035, "probe {:?} of {:?}: shader {v:?}, core {w:?}", io[i * 2 + 1], io[i * 2]); worst = worst.max(d) }
    println!("{} colours ({tied} between two keys left out), worst difference {worst:.4}", want.len()); assert_eq!(cw::class(Mat::MetalBare), 0);
}
