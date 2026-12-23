//! What cloth costs per frame: `cargo run --release -p pal_cloth --example bench`. One thread, outfit 0 running at 60 Hz.
//! Budget on the MacBook Air M4: 0.35 ms for the player, 1.0 ms with 12 more near actors. Numbers from the build box only compare changes.
use pal_character::{body::{hero::Datum, LOD_TRIS}, Animator};
use pal_cloth::{body::fit, wardrobe::*, *};
use glam::*;
use pal_core::game::AnimInput;
use std::{hint::black_box, sync::Arc, time::Instant};

fn main() {
    let flat = |_: f32, _: f32| 0.0; let hero = Datum::new(); let kit = hero.kit(false, false); let skin = kit.finish(&LOD_TRIS).swap_remove(0); let mut caps = fit(&skin, |p| p.z > 0.24); caps.extend(FIELD_BOOK);
    let mut a = Animator::new(); for _ in 0..120 { a.update(&AnimInput { grounded: true, ..Default::default() }, 1.0 / 60.0, 0, &flat) } let stand = a.palette.to_vec();
    let rig = Arc::new(Rig::new(vec![coat_hem(&hero.tail_pins(), &caps), survey_cape(&hero.cape_pins(), &caps, Some(TRIPOD))], caps, &stand));
    let run: Vec<Vec<Mat4>> = (0..600).map(|_| { a.update(&AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, 5.6), ..Default::default() }, 1.0 / 60.0, 0, &flat); a.palette.to_vec() }).collect();
    let time = |level: Detail| { let mut s = ClothSim::new(rig.clone()); let mut ms: Vec<f32> = vec![]; for (k, b) in run.iter().enumerate() { let t = k as f32 / 60.0; let i = Inputs { bones: b, root: Mat4::from_translation(vec3(0.0, 0.0, -5.6 * t)), time: t, wind: Wind::default(), ground: Some((Vec3::ZERO, Vec3::Y)), extra: &[] }; let c = Instant::now(); s.update(&i, 1.0 / 60.0, level); black_box(s.bones(0)); if k > 60 { ms.push(c.elapsed().as_secs_f32() * 1e3) } } ms.sort_by(f32::total_cmp); let q = |p: f32| ms[((ms.len() - 1) as f32 * p) as usize]; (q(0.5), q(0.95)) };
    let (f, n, r) = (time(Detail::Full), time(Detail::Near), time(Detail::Far));
    println!("bench: {} nodes; full {:.3} ms (p95 {:.3}), near {:.3} (p95 {:.3}), far {:.3} (p95 {:.3}); player + 12 near {:.3} ms", rig.nodes(), f.0, f.1, n.0, n.1, r.0, r.1, f.0 + 12.0 * n.0);
}
