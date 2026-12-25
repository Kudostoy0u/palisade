//! What cloth costs per frame: `cargo run --release -p pal_cloth --example bench`. One thread, outfit 0 running at 60 Hz.
//! Budget on the MacBook Air M4: 0.35 ms for the player, 1.0 ms with 12 more near actors. Numbers from the build box only compare changes.
use pal_character::{body::{hero::Datum, LOD_TRIS}, Animator};
use pal_cloth::{wardrobe::datum, *};
use glam::*;
use pal_core::game::AnimInput;
use std::{hint::black_box, sync::Arc, time::Instant};

fn main() {
    let flat = |_: f32, _: f32| 0.0; let hero = Datum::new(); let kit = hero.kit(false, false); let skin = kit.finish(&LOD_TRIS).swap_remove(0); let mut a = Animator::new(); for _ in 0..120 { a.update(&AnimInput { grounded: true, ..Default::default() }, 1.0 / 60.0, 0, &flat) } let stand = a.palette.to_vec();
    let rig = Arc::new(datum(&skin, &hero.cape_pins(), &hero.tail_pins(), &stand));
    let run: Vec<Vec<Mat4>> = (0..600).map(|_| { a.update(&AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, 5.6), ..Default::default() }, 1.0 / 60.0, 0, &flat); a.palette.to_vec() }).collect();
    let time = |level: Detail| { let mut s = ClothSim::new(rig.clone()); let mut ms: Vec<f32> = vec![]; for (k, b) in run.iter().enumerate() { let t = k as f32 / 60.0; let i = Inputs { bones: b, root: Mat4::from_translation(vec3(0.0, 0.0, -5.6 * t)), time: t, wind: Wind::default(), ground: Some((Vec3::ZERO, Vec3::Y)), extra: &[] }; let c = Instant::now(); s.update(&i, 1.0 / 60.0, level); black_box(s.bones(0)); if k > 60 { ms.push(c.elapsed().as_secs_f32() * 1e3) } } ms.sort_by(f32::total_cmp); let q = |p: f32| ms[((ms.len() - 1) as f32 * p) as usize]; (q(0.5), q(0.95)) };
    let (f, n, r) = (time(Detail::Full), time(Detail::Near), time(Detail::Far));
    let long = Arc::new(hair::HairRig::new(&pal_character::body::levels(8)).expect("outfit 8 has long hair"));
    let mut heads: Vec<hair::Hair> = (0..13).map(|_| hair::Hair::new(long.clone())).collect();
    let mut ms: Vec<f32> = run.iter().enumerate().map(|(k, b)| {
        let t = k as f32 / 60.0;
        let start = Instant::now();
        for h in &mut heads { h.update(&hair::Wearer { palette: b, root: Mat4::from_translation(Vec3::NEG_Z * 5.6 * t), wind: Wind::default(), time: t, detail: 1.0, worn: &[] }, 1.0 / 60.0) }
        black_box(&heads);
        start.elapsed().as_secs_f32() * 1e3
    }).collect();
    ms.sort_by(f32::total_cmp);
    println!("bench: long hair, player + 12 near {:.3} ms (p95 {:.3})", ms[ms.len() / 2], ms[ms.len() * 95 / 100]);
    println!("bench: {} nodes; full {:.3} ms (p95 {:.3}), near {:.3} (p95 {:.3}), far {:.3} (p95 {:.3}); player + 12 near {:.3} ms", rig.nodes(), f.0, f.1, n.0, n.1, r.0, r.1, f.0 + 12.0 * n.0);
}
