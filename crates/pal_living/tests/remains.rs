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
/// Cars and crates come with several number plates and stencils (`clutter/car_sedan.b`, `.c`...; pal_world out.rs, `DRESSES`). All of them break like the first one.
#[test] fn another_number_plate_leaves_the_same_wreck() {
    let dressed = |base: &str| -> Vec<String> { reg().meshes.iter().filter(|m| m.name.strip_prefix(base).is_some_and(|rest| rest.starts_with('.'))).map(|m| m.name.to_string()).collect() };
    for base in ["clutter/car_sedan", "clutter/car_pickup"] {
        let names = dressed(base); assert!(!names.is_empty(), "{base} has no other plates"); let wreck = reg().id(&format!("remains/{base}"));
        for n in &names { let mut t = set(world(vec![obj(n, vec3(0.0, 0.0, -4.0), 0.3)]), &[Vec3::ZERO]); destroy(&mut t, 0); assert_eq!(t.l.remains.all.iter().map(|r| r.1).collect::<Vec<_>>(), [wreck], "{n}") }
    }
    let splinters = |n: &str| { let w = world(vec![obj(n, Vec3::ZERO, 0.0)]); pal_living::shards::bits(reg(), &w.objects[0]).iter().map(|b| b.mesh).collect::<Vec<_>>() };
    let whole = splinters("clutter/crate_stack"); assert!(!whole.is_empty());
    for n in dressed("clutter/crate_stack") { assert_eq!(splinters(&n), whole, "{n}") }
}
/// On every rock and car of the island: how much of the sheet's rim is under the ground, where it would be cut off along straight lines, and how far it stands clear on the other side.
#[test] fn on_the_island_the_ground_does_not_cut_them_off() {
    let w = pal_world::generate(1, reg()); let hf = &w.terrain.hf; let (mut n, mut new, mut old, mut clear, mut worst) = (0, 0, 0, 0.0f32, 0.0f32);
    for o in &w.objects { let name = &reg().asset(o.mesh).name; if !THINGS.contains(&name.as_str()) { continue } let a = reg().asset(reg().id(&format!("remains/{name}"))); let half = (a.max - a.min).xz() * 0.5 * o.scale; let f = (o.rot * Vec3::NEG_Z).xz(); let turn = Quat::from_rotation_y((-f.x).atan2(-f.y));
        if (hf.height(o.pos.x, o.pos.z) - o.pos.y).abs() > 1.0 { continue } n += 1; let g = |x: f32, z: f32| hf.height(x, z); let (y, up) = pal_living::remains::lie(o.pos, turn, half, g);
        let e = 0.9; let (x, z) = (o.pos.x, o.pos.z); let was = vec3(g(x - e, z) - g(x + e, z), 2.0 * e, g(x, z - e) - g(x, z + e)).normalize(); let (mut a, mut b) = (0, 0);
        for k in 0..24 { let p = Vec2::from_angle(k as f32 / 24.0 * std::f32::consts::TAU) * half * 0.85; let at = |y: f32, up: Vec3| { let q = vec3(x, y, z) + Quat::from_rotation_arc(Vec3::Y, up) * turn * vec3(p.x, 0.025, p.y); q.y - g(q.x, q.z) }; let (i, j) = (at(y, up), at(g(x, z), was)); a += (i < -0.01) as i32; b += (j < -0.01) as i32; clear += i.max(0.0); worst = worst.max(i) }
        new += (a > 4) as i32; old += (b > 4) as i32; }
    let clear = clear / (n * 24) as f32; println!("{n} on the island: more than a sixth of the rim is under the ground at {new} of them, at {old} with the slope of the middle alone; {clear:.3} m clear on average, {worst:.2} m at most"); assert!(n > 100 && new * 3 < old, "{new} of {old}"); assert!(clear < 0.08);
}
