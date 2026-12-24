//! CPU view of the flag cloth: rows = cut shapes, columns = in the air / touching down / lying -> shots/pal_fx/cloth.png
use glam::*; use pal_core::asset::{Image, MeshRegistry};
fn main() {
    let mut reg = MeshRegistry::new(); pal_fx::register(&mut reg); const C: usize = 360; let (w, h) = (C * 3, C * 4); let mut px = vec![[196u8, 204, 176, 255]; w * h]; let mut zb = vec![f32::MAX; w * h];
    let sun = vec3(0.542, 0.7296, 0.4169); let eye = vec3(0.0, 0.8, 0.9).normalize(); let rt = Vec3::X; let up = eye.cross(rt); let cols = [vec3(0.14, 0.2, 0.36), vec3(0.95, 0.93, 0.89), vec3(0.94, 0.39, 0.29), vec3(0.95, 0.93, 0.89)];
    for s in 0..4 { for k in 0..3 { let Some(id) = reg.get(&format!("fx_flag_{s}_{k}")) else { continue }; let a = reg.asset(id); let m = &a.lods[0]; println!("shape {s} pose {k}: {} triangles, {:.3} x {:.3} x {:.3} m, lowest {:.4}", m.tris(), a.max.x - a.min.x, a.max.y - a.min.y, a.max.z - a.min.z, a.min.y);
        let pr = |p: Vec3| { let q = p * 1500.0; vec3(q.dot(rt) + (k * C + C / 2) as f32, -q.dot(up) + (s * C + C / 2) as f32, -q.dot(eye)) };
        for t in m.idx.chunks_exact(3) { let v = [0, 1, 2].map(|i| &m.verts[t[i] as usize]); let p = v.map(|v| pr(v.p())); let ar = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate()); if ar >= 0.0 { continue }
            let lo = p[0].min(p[1]).min(p[2]); let hi = p[0].max(p[1]).max(p[2]);
            for y in lo.y.max(0.0) as usize..=(hi.y as usize).min(h - 1) { for x in lo.x.max(0.0) as usize..=(hi.x as usize).min(w - 1) { let q = vec2(x as f32 + 0.5, y as f32 + 0.5); let e = |a: Vec3, b: Vec3| (b - a).truncate().perp_dot(q - a.truncate()) / ar; let b = [e(p[1], p[2]), e(p[2], p[0]), e(p[0], p[1])]; if b.iter().any(|b| *b < 0.0) { continue }
                let z = p[0].z * b[0] + p[1].z * b[1] + p[2].z * b[2]; let i = y * w + x; if z >= zb[i] { continue } zb[i] = z; let n = (v[0].n() * b[0] + v[1].n() * b[1] + v[2].n() * b[2]).normalize_or(Vec3::Y); let c = (v[0].col[0] as f32 * b[0] + v[1].col[0] as f32 * b[1] + v[2].col[0] as f32 * b[2]) / 255.0; let o = cols[s] * c * (0.4 + 0.65 * n.dot(sun).max(0.0)); px[i] = [(o.x.min(1.0) * 255.0) as u8, (o.y.min(1.0) * 255.0) as u8, (o.z.min(1.0) * 255.0) as u8, 255] } } } } }
    let im = Image { w: w as u32, h: h as u32, px }; let _ = std::fs::create_dir_all("shots/pal_fx"); im.save_png("shots/pal_fx/cloth.png").expect("png");
}
