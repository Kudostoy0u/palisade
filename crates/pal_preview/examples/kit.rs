use pal_core::{*, mesh::*, math::sdf};
fn main() {
    let b = bbox(vec3(1., 1., 1.), 0.12, 3).paint(Mat::Flat, [220, 90, 60]).at(vec3(-2., 0.5, 0.));
    let c = cylinder(0.4, 0.3, 1.2, 24, 0.05).paint(Mat::WoodPlanks, [200, 160, 100]).at(vec3(-0.7, 0., 0.));
    let t = tube(&[vec3(0., 0., 0.), vec3(0.1, 0.6, 0.), vec3(0.5, 1.2, 0.2)], &[0.2, 0.15, 0.05], 12).paint(Mat::Bark, [130, 100, 70]).at(vec3(0.4, 0., 0.));
    let e = extrude(&[vec2(0., 0.), vec2(1., 0.), vec2(1., 0.4), vec2(0.5, 0.4), vec2(0.5, 1.), vec2(0., 1.)], 0.3, 0.04).paint(Mat::GunMetal, [90, 100, 120]).at(vec3(1.5, 0., 0.));
    let s = sdf_mesh(vec3(-1., -0.1, -1.), vec3(1., 2., 1.), 0.03, |p| sdf::su(sdf::sphere(p, vec3(0., 0.5, 0.), 0.45), sdf::sphere(p, vec3(0., 1.15, 0.), 0.3), 0.25), |_, _, v| v.col = [240, 200, 120, 255]).at(vec3(0., 0., 1.6)).bake_ao(48, 0.6, true);
    println!("sdf tris {} simplified {}", s.tris(), s.simplified(0.1, 0.05).tris());
    pal_preview::render(&[b, c, t, e, s], &pal_preview::Shot { eye: vec3(2.5, 2.2, 6.), target: vec3(0., 0.6, 0.), fov_deg: 40., ..Default::default() }).save_png("shots/kit.png").unwrap();
}
