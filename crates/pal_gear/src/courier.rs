//! Stowed configuration of the transport. Keep the deployed model in props
//! for the gear viewer, and fit the flight doors to each registered LOD.
use crate::{style::*, tk::*};
use pal_core::*;

pub fn flight_lods(full: &MeshData) -> Option<Vec<(MeshData, f32)>> {
    let mut chain = crate::props::chain("gear/courier", full)?;
    for (level, (mesh, _)) in chain.iter_mut().enumerate() {
        // Behind the floor hinge only the deployed deck, its runners and
        // hydraulic rods project below this plane. Keep the hinge itself.
        let mut kept = Vec::with_capacity(mesh.idx.len());
        for tri in mesh.idx.chunks_exact(3) {
            if !tri.iter().any(|&i| {
                let p = mesh.verts[i as usize].p();
                p.z > 5.33 && p.y < -1.60
            }) {
                kept.extend_from_slice(tri);
            }
        }
        mesh.idx = kept;
        *mesh = mesh.compact();
        mesh.append(&doors(level));
    }
    Some(chain)
}

fn doors(level: usize) -> MeshData {
    let mut a = Asm::default();
    let ivory = ORANGE.hue(0xEADFC4);
    // Stations along the two existing sill rails (z, lower face, half-width).
    let stations = [(5.08, -1.93, 1.80), (6.3, -1.69, 1.91), (7.4, -1.42, 1.91),
        (8.5, -1.05, 1.83), (9.7, -0.63, 1.72), (10.85, -0.13, 1.56)];
    let sections: Vec<_> = stations.iter().map(|&(z, y, w)| {
        vec![vec3(-w, y + 0.14, z), vec3(-w + 0.26, y, z), vec3(w - 0.26, y, z),
            vec3(w, y + 0.14, z), vec3(w, y + 0.46, z), vec3(-w, y + 0.46, z)]
    }).collect();
    a.add(skin(&sections, 25.0).pt(ivory));
    let rail = |x: f32, w: f32| {
        let rings: Vec<_> = stations.iter().map(|&(z, y, _)| {
            vec![vec3(x - w, y + 0.03, z), vec3(x - w, y - 0.07, z),
                vec3(x + w, y - 0.07, z), vec3(x + w, y + 0.03, z)]
        }).collect();
        skin(&rings, 30.0)
    };
    a.add(rail(0.92, 0.08).both().pt(SLATE));
    // Arched hatch inset just behind the hoop, with a high-visibility sill.
    let outline: Vec<_> = (0..=20).map(|i| {
        let (s, c) = (std::f32::consts::PI * i as f32 / 20.0).sin_cos();
        vec2(1.54 * c.signum() * c.abs().powf(2.0 / 3.3), 1.98 * s.max(0.0).powf(2.0 / 3.3))
    }).collect();
    a.add(slab(&outline, &[], 0.18, 0.0).at(vec3(0.0, 0.0, 10.69)).pt(ORANGE));
    a.add(block(3.12, 0.22, 0.22, 0.03).at(vec3(0.0, 0.0, 10.86)).pt(SLATE));
    a.add(block(2.90, 0.22, 0.13, 0.02).at(vec3(0.0, 0.22, 10.86)).pt(ivory));
    if level < 2 {
        // Paired inspection windows and latch handles.
        for (w, h, z, paint) in [(1.04, 0.70, 10.79, SLATE), (0.85, 0.52, 10.84, LENS)] {
            a.add(slab(&rrect(0.62, 1.09, w, h, 0.16, 3), &[], 0.09, 0.02).at(vec3(0.0, 0.0, z)).both().pt(paint));
        }
        a.add(block(0.52, 0.18, 0.15, 0.03).at(vec3(0.93, 0.51, 10.82)).both().pt(STEEL_DK));
        a.add(block(0.36, 0.09, 0.08, 0.02).at(vec3(0.93, 0.51, 10.90)).both().pt(ivory));
    }
    if level == 0 {
        a.add(rail(0.30, 0.045).both().pt(STEEL));
        for i in -4..=4 {
            a.add(block(0.13, 0.20, 0.04, 0.008).rz(-0.45).at(vec3(i as f32 * 0.31, 0.22, 10.93)).pt(STEEL_DK));
        }
    }
    a.done(3.0, 1.5, false)
}
