//! Animator cost per update: `cargo run --release -p pal_character --example anim_bench`. Budget: detail 0 < 15 us, detail 2 < 3 us (on the M4).
use pal_character::anim::Animator;
use pal_core::*;
use std::time::Instant;
fn main() {
    let clips: [(&str, AnimInput); 9] = [
        ("idle", AnimInput { grounded: true, ..Default::default() }),
        ("run+rifle", AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, 5.6), hold: Hold::Rifle, ..Default::default() }),
        ("strafe+ads", AnimInput { grounded: true, vel_local: vec3(4.0, 0.0, 1.0), hold: Hold::Rifle, ads: 1.0, aim_pitch: 0.4, ..Default::default() }),
        ("reload", AnimInput { grounded: true, vel_local: vec3(0.0, 0.0, 4.0), hold: Hold::Rifle, action: ActionKind::Reload, action_seq: 1, ..Default::default() }),
        ("swing", AnimInput { grounded: true, hold: Hold::Pickaxe, action: ActionKind::Swing, action_seq: 1, ..Default::default() }),
        ("blow", AnimInput { grounded: true, hold: Hold::Pickaxe, action: ActionKind::Swing, action_seq: 1, ..Default::default() }),
        ("skydive", AnimInput { mode: MoveMode::Skydive, vel_local: vec3(0.0, -40.0, 12.0), ..Default::default() }),
        ("glide", AnimInput { mode: MoveMode::Glide, vel_local: vec3(3.0, -7.0, 16.0), ..Default::default() }),
        ("glider open", AnimInput { mode: MoveMode::Glide, vel_local: vec3(0.0, -7.0, 16.0), ..Default::default() }),
    ];
    let ground = |x: f32, z: f32| (x * 0.7).sin() * 0.1 + z * 0.05;
    println!("{:12} {:>10} {:>10} {:>10}   (us per update, best of 5 x 20000, {} {})", "clip", "detail 0", "detail 1", "detail 2", std::env::consts::OS, std::env::consts::ARCH);
    for (name, i) in clips {
        let us = [0u8, 1, 2].map(|d| (0..5).map(|_| {
            let mut a = Animator::new(); let mut i = i; let n = 20_000; let t = Instant::now();
            for k in 0..n { if i.action != ActionKind::None { i.action_t = (k % 60) as f32 / 60.0; if k % 60 == 0 { i.action_seq = i.action_seq.wrapping_add(1) } } if name == "blow" { a.set_strike(Some((vec3(0.15, 1.3, -1.0), Vec3::Z))) } if name == "glider open" { i.mode = if k % 60 < 12 { MoveMode::Skydive } else { MoveMode::Glide } } a.update(std::hint::black_box(&i), 1.0 / 60.0, d, &ground); std::hint::black_box(&a.palette); }
            t.elapsed().as_secs_f64() * 1e6 / n as f64 }).fold(f64::MAX, f64::min));
        println!("{name:12} {:10.2} {:10.2} {:10.2}", us[0], us[1], us[2]);
    }
}
