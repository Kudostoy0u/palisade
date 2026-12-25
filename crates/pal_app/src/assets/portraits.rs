//! One bind-space sculpt across the baked close-up, distant meshes and gear variants.
//! Keep UVs, skin weights and seams intact by moving coincident points together.
use pal_character::{face::Head, fetch::Fetch};
use pal_core::{math::smoothstep, vec3, MeshRegistry, Vec3};
use rayon::prelude::*;

fn mound(x: f32, center: f32, radius: f32) -> f32 {
    smoothstep(radius, 0.0, (x - center).abs())
}

fn fetch(p: Vec3) -> Vec3 {
    let q = Fetch::face_at(p);
    let (x, y) = (q.x.abs(), q.y);
    let front = smoothstep(0.008, 0.062, q.z) * smoothstep(0.16, 0.115, q.z) * smoothstep(0.088, 0.055, x);
    // Her existing jaw is very tapered. Round the transition into the chin
    // and shorten it, lifting the cheek pads toward the lower lids.
    let jaw = mound(y, -0.087, 0.064);
    let cheek = mound(x, 0.039, 0.034) * mound(y, -0.032, 0.037);
    let eye = mound(x, 0.033, 0.031) * mound(y, 0.0, 0.030);
    let brow = mound(x, 0.032, 0.036) * mound(y, 0.022, 0.022);
    let nose = mound(x, 0.0, 0.022) * mound(y, -0.037, 0.034);
    let lip = mound(y, -0.065, 0.020) * mound(x, 0.0, 0.033);
    let corner = mound(x, 0.021, 0.018) * mound(y, -0.063, 0.021);
    let dx = q.x * (0.085 * jaw + 0.076 * cheek) + q.x.signum() * (x - 0.033) * 0.14 * eye;
    let dy = 0.009 * jaw + 0.002 * cheek + 0.24 * y * eye + 0.003 * brow + 0.002 * corner
        + 0.22 * (y + 0.065) * lip + 0.002 * nose;
    let dz = 0.004 * nose + 0.002 * brow - 0.004 * cheek - 0.0018 * lip + 0.003 * jaw;
    p + front * vec3(dx, dy, dz)
}

fn sculpt(slot: usize, p: Vec3) -> Vec3 {
    if slot == 6 {
        return fetch(p);
    }
    let q = Head::local(p);
    let face = smoothstep(-0.055, 0.050, q.z) * smoothstep(0.19, 0.135, q.z) * smoothstep(0.135, 0.082, q.x.abs());
    let jaw = mound(q.y, -0.084, 0.081);
    let nose = mound(q.x, 0.0, 0.027) * mound(q.y, -0.036, 0.051);
    let cheek = mound(q.y, -0.024, 0.047);
    let (width, lift, depth) = match slot {
        // Datum: square jaw, pronounced chin and a firmer brow.
        0 => (0.13 * jaw, -0.004 * jaw, 0.006 * jaw + 0.004 * mound(q.y, 0.022, 0.023)),
        // Tidewright: a wide, short face with low cheeks and a broad nose.
        1 => (0.14 * cheek + 0.09 * jaw + 0.17 * nose, 0.011 * jaw, 0.006 * cheek - 0.003 * nose),
        // Weatherglass: a long lower face with a narrow chin and high bridge.
        _ => (-0.125 * jaw - 0.045 * cheek, -0.012 * jaw, 0.007 * nose + 0.003 * jaw),
    };
    let head = face * vec3(q.x * width, lift, -depth);

    // Fade before the hands and boots so the shared grips and ground contacts stay fixed.
    let chest = smoothstep(1.17, 1.35, p.y) * smoothstep(1.56, 1.43, p.y);
    let waist = mound(p.y, 1.100, 0.235);
    let thigh = mound(p.y, 0.740, 0.320);
    let body = smoothstep(0.47, 0.29, p.x.abs()) * smoothstep(0.275, 0.155, p.z.abs());
    let (breadth, girth) = match slot {
        0 => (0.075 * chest - 0.080 * waist + 0.055 * thigh, 0.060 * chest - 0.055 * waist),
        1 => (0.10 * chest + 0.145 * waist + 0.105 * thigh, 0.12 * chest + 0.16 * waist + 0.09 * thigh),
        _ => (-0.065 * chest - 0.115 * waist - 0.085 * thigh, -0.065 * chest - 0.10 * waist - 0.08 * thigh),
    };
    p + head + body * vec3(p.x * breadth, 0.0, p.z * girth)
}

pub(super) fn apply(reg: &mut MeshRegistry) {
    reg.meshes.par_iter_mut().for_each(|asset| {
        let Some(name) = asset.name.strip_prefix("outfit/") else { return };
        let slot = match name.split('/').next() {
            Some("0") => 0,
            Some("1") => 1,
            Some("3") => 3,
            Some("6") => 6,
            _ => return,
        };
        for mesh in &mut asset.lods {
            for v in &mut mesh.verts {
                let p = v.p();
                let moved = sculpt(slot, p);
                if moved == p {
                    continue;
                }
                // Cofactors of the local deformation transform the original smooth normals.
                let delta = |axis: Vec3| sculpt(slot, p + axis * 0.0005) - sculpt(slot, p - axis * 0.0005);
                let (x, y, z) = (delta(Vec3::X), delta(Vec3::Y), delta(Vec3::Z));
                let n = v.n();
                v.set_n(y.cross(z) * n.x + z.cross(x) * n.y + x.cross(y) * n.z);
                v.pos = moved.into();
            }
        }
        if let Some(near) = asset.lods.first() {
            (asset.min, asset.max) = near.bounds();
        }
    });
}
