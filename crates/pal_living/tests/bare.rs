//! The app empties the vertices of every mesh once they are on the GPU (`pal_app/src/assets.rs`), and only then a match begins. Everything here has to work without them.
mod common;
use common::*;
#[test] fn a_match_on_emptied_meshes_is_the_same() {
    let mut bare = fresh(); for m in &mut bare.meshes { for l in &mut m.lods { *l = MeshData::default() } }
    let town = || { let mut o = vec![]; for k in 0..4 { o.push(obj("kit/suburb/wall_door", vec3(k as f32 * 5.0 - 7.5, 0.0, 0.0), 0.0)) } for (k, m) in ["nature/oak_a", "nature/pine_a", "nature/palm_a", "clutter/car_sedan", "nature/rock_m_a", "clutter/fridge", "clutter/crate", "clutter/table"].iter().enumerate() { if reg().get(m).is_some() { o.push(obj(m, vec3(k as f32 * 9.0 - 30.0, 0.0, -14.0), 0.4)) } } let mut w = world(o); furnish(&mut w, reg(), 5); w };
    let run = |r: &MeshRegistry| { let mut t = set(town(), &[vec3(-7.5, 0.0, 2.5), vec3(-2.5, 0.0, -2.5), vec3(12.0, 0.0, 6.0)]); t.l = Living::new(&t.s, r); t.l.fell = true; t.l.alive = true; let n = t.s.objects.len(); let mut h = vec![]; let mut bits = 0;
        t.press(&[0]); for k in 0..900 { if k % 40 == 20 && k / 40 < n { let i = (k / 40) as u32; bits += t.l.bits(&t.s.world.clone(), r, i).len(); let at = t.s.world.objects[i as usize].pos; t.s.harm_solid(pal_core::phys::Owner::Object(i), 9999.0, at) } t.wait(1); if k % 30 == 0 { let mut d = 0u64; t.l.draw(&t.s.world.clone(), Vec3::ZERO, 200.0, 0.5, |x| for v in x.matrix(1.0).to_cols_array() { d = d.rotate_left(7) ^ v.to_bits() as u64 ^ x.mesh.0 as u64 }); h.push((t.l.hash(), d)) } }
        let ev: Vec<String> = t.ev.iter().filter_map(|e| match e { GameEvent::Living(l) => Some(format!("{l:?}")), _ => None }).collect(); (h, ev, bits) };
    let (a, b) = (run(reg()), run(&bare)); println!("{} events, {} pieces to break into", a.1.len(), a.2); for (x, y) in a.1.iter().zip(&b.1) { assert_eq!(x, y) } assert!(a.1.iter().any(|e| e.contains("TreeBreak")) && a.1.len() > 12 && a.2 > 0); assert_eq!(a.2, b.2); assert!(a.0 == b.0, "what is drawn or hashed differs");
}
