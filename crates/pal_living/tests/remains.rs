mod common;
use common::*;
const THINGS: [&str; 11] = ["nature/rock_s_a", "nature/rock_s_b", "nature/rock_m_a", "nature/rock_m_b", "nature/rock_l_a", "nature/rock_l_b", "nature/rock_snow_a", "clutter/car_sedan", "clutter/car_pickup", "clutter/van", "clutter/tractor"];
fn destroy(t: &mut Set, object: u32) { let pos = t.s.world.objects[object as usize].pos; t.s.events.push(GameEvent::ObjectDestroyed { object, pos, half: Vec3::ONE, surface: Surface::Rock }); t.l.after(&mut t.s); t.ev.append(&mut t.s.events) }
#[test] fn the_models_are_low_and_sound() {
    for n in THINGS { let (a, whole) = (reg().asset(reg().id(&format!("remains/{n}"))), reg().asset(reg().id(n))); println!("{n}: {:?} triangles, {:.2} m high, {:.1} x {:.1} m", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), a.max.y, a.max.x - a.min.x, a.max.z - a.min.z);
        assert!(a.shapes.is_empty() && a.max.y < 0.45 && a.min.y > -0.3, "{n}: {} {}", a.min.y, a.max.y); assert!(a.max.x < whole.max.x + 0.6 && a.max.z < whole.max.z + 0.6 && a.min.x > whole.min.x - 0.6, "{n} is wider than what stood there"); assert!(a.lods[0].tris() < 6000);
        for m in &a.lods { for t in m.idx.chunks_exact(3) { let v = [0, 1, 2].map(|k| m.verts[t[k] as usize]); assert!(v.iter().all(|v| v.p().is_finite() && v.uv.iter().all(|u| u.is_finite()))) } } }
}
#[test] fn they_stay_once_and_stop_nobody() {
    let mut t = set(world(THINGS.iter().enumerate().map(|(k, n)| obj(n, vec3(k as f32 * 8.0 - 40.0, 0.0, -4.0), 0.3)).collect()), &[Vec3::ZERO]); for k in 0..11 { destroy(&mut t, k); destroy(&mut t, k) } assert_eq!(t.l.remains.all.len(), 11); let mut n = 0; t.l.remains.draw(Vec3::ZERO, 170.0, |d| { n += 1; assert!((d.pos.y - Y).abs() < 1e-3 && (d.rot * Vec3::Y).y > 0.999) }); assert_eq!(n, 11);
}
#[test] fn they_lie_along_the_slope_and_flat_on_floors() {
    let mut w = world(vec![obj("nature/rock_m_a", vec3(10.0, 0.0, 0.0), 0.0)]); let n = 65i32; let hf = &mut w.terrain.hf; for j in 0..n { for i in 0..n { let k = (j * n + i) as usize; hf.h[k] = Y + i as f32 * 8.0 } } let y = hf.height(10.0, 0.0); w.objects[0].pos.y = y; let mut t = set(w, &[vec3(0.0, 300.0, 0.0)]); destroy(&mut t, 0); let r = t.l.remains.all[0]; let up = r.3 * Vec3::Y; println!("up {up}, {} over the ground", r.2.y - y); assert!(up.x < -0.05 && up.y > 0.7 && (r.2.y - y).abs() < 0.05);
}
