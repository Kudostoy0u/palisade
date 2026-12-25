//! What one person costs per update: `cargo run --release -p pal_character --example anim_bench [clip]`. Budget: detail 0 < 15 us, detail 2 < 3 us (on the M4).
//! Every run is the same from frame to frame, so each frame counts with its fastest of `RUNS` tries: what the machine does besides falls away, and `worst` is
//! the dearest frame of the animator itself. Column `2 far` steps as the game does beyond 110 m, every third picture.
use pal_character::{anim::Animator, Fore, GunRig, RigPart, Role, PARTS};
use pal_core::{down::DownPose, *};
use std::{hint::black_box, time::Instant};

const RUNS: usize = 9;
const FRAMES: usize = 1200;

/// Everything the game tells the hands about a gun, as `gun_meshes` in pal_app does it.
fn rig(k: ItemKind) -> Option<GunRig> {
    let g = pal_gear::guns::parts::gun(k.mesh_name())?;
    let mut rig = GunRig { fore: Fore::of(g.mesh), left: g.sockets.left_hand, sight: g.sockets.sight.y, ..Default::default() };
    for (n, p) in g.parts.iter().take(PARTS).enumerate() {
        rig.parts[n] = Some(RigPart { role: Role::of(p.name), pivot: p.pivot, axis: p.axis, travel: p.travel, hand: p.hand });
        rig.carrier[n] = pal_gear::guns::parts::carrier(g.mesh, p.name).and_then(|c| g.parts.iter().position(|q| q.name == c)).map(|k| k as u8);
    }
    Some(rig)
}

type Step = Box<dyn Fn(f32, &mut AnimInput, &mut Animator)>;
struct Clip { name: String, gun: bool, step: Step }
fn clip(name: &str, gun: bool, step: impl Fn(f32, &mut AnimInput, &mut Animator) + 'static) -> Clip { Clip { name: name.into(), gun, step: Box::new(step) } }
fn act(i: &mut AnimInput, a: ActionKind, t: f32, len: f32) { i.action = a; i.action_t = (t / len).fract(); i.action_seq = (t / len) as u32 + 1 }

fn clips() -> Vec<Clip> {
    let go = |z: f32| vec3(0.0, 0.0, z);
    let mut all = vec![
        clip("stand", false, |_, _, _| {}),
        clip("stand, rifle", true, |_, _, _| {}),
        clip("run", false, move |_, i, _| i.vel_local = go(5.6)),
        clip("run, rifle", true, move |_, i, _| i.vel_local = go(5.6)),
        clip("aim, sidestep", true, |_, i, _| { i.vel_local = vec3(4.0, 0.0, 1.0); i.ads = 1.0; i.aim_pitch = 0.4 }),
        clip("creep, rifle", true, move |_, i, _| { i.vel_local = go(2.8); i.crouch = true }),
        clip("sprint", false, move |_, i, _| { i.vel_local = go(7.8); i.sprint = true }),
        clip("sprint, rifle", true, move |_, i, _| { i.vel_local = go(7.8); i.sprint = true }),
        clip("slide, rifle", true, move |t, i, _| { let s = t % 1.6; i.vel_local = go(7.8); if s < 0.95 { i.slide = s + 0.016; i.crouch = true } else { i.sprint = true } }),
        clip("slide, tails", false, move |t, i, a| { a.set_outfit(2); let s = t % 1.6; i.vel_local = go(7.8); if s < 0.95 { i.slide = s + 0.016; i.crouch = true } else { i.sprint = true } }),
        clip("fire, running", true, move |t, i, _| { i.vel_local = go(5.6); act(i, ActionKind::Fire, t, 0.12) }),
        clip("reload", true, move |t, i, _| { i.vel_local = go(4.0); act(i, ActionKind::Reload, t, 2.2) }),
        clip("swing in the air", false, |t, i, _| { i.hold = Hold::Pickaxe; act(i, ActionKind::Swing, t, 0.5) }),
        clip("blow", false, |t, i, a| { i.hold = Hold::Pickaxe; act(i, ActionKind::Swing, t, 0.5); a.set_strike(Some((vec3(0.15, 1.3, -1.0), Vec3::Z))) }),
        clip("blow, running", false, move |t, i, a| { i.hold = Hold::Pickaxe; i.vel_local = go(5.6); act(i, ActionKind::Swing, t, 0.5); a.set_strike(Some((vec3(0.15, 1.3, -1.0), Vec3::Z))) }),
        clip("lying", false, |_, i, _| i.down = Some(DownPose::Lying)),
        clip("crawling", false, move |_, i, _| { i.vel_local = go(1.2); i.down = Some(DownPose::Crawling) }),
        clip("helping up", false, |t, i, a| { a.set_mate(Some((vec3(0.0, 0.0, -0.8), 0.0))); i.down = Some(DownPose::Reviving { t: (t / 8.0).fract() }) }),
        clip("free fall", false, |_, i, _| { i.mode = MoveMode::Skydive; i.grounded = false; i.vel_local = vec3(0.0, -40.0, 12.0) }),
        clip("glide", false, |_, i, _| { i.mode = MoveMode::Glide; i.grounded = false; i.vel_local = vec3(3.0, -7.0, 16.0) }),
        clip("glider opens", false, |t, i, _| { i.mode = if t % 1.0 < 0.2 { MoveMode::Skydive } else { MoveMode::Glide }; i.grounded = false; i.vel_local = vec3(0.0, -7.0, 16.0) }),
        clip("falls, out", false, |t, i, _| { i.mode = if t % 2.0 < 0.4 { MoveMode::Ground } else { MoveMode::Dead } }),
    ];
    for e in Emote::ALL { let d = e.def(); let (enter, len, looped) = (d.enter, d.seconds, d.loops);
        all.push(clip(&format!("gesture {}", d.id), false, move |t, i, _| { let t = if looped { t % (enter + 3.0 * len) } else { t % len }; i.emote = Some(EmotePose { emote: e, t, second: false }) })) }
    all
}

/// Fastest time of every frame, in us, sorted.
fn cost(c: &Clip, gun: Option<GunRig>, detail: u8, dt: f32) -> Vec<f64> {
    let ground = |x: f32, z: f32| (x * 0.7).sin() * 0.1 + z * 0.05; let mut best = vec![f64::MAX; FRAMES];
    for _ in 0..RUNS { let mut a = Animator::new(); if c.gun && detail < 2 { a.set_gun(gun) }
        for (k, b) in best.iter_mut().enumerate() { let mut i = AnimInput { grounded: true, hold: if c.gun { Hold::Rifle } else { Hold::Empty }, ..Default::default() }; (c.step)(k as f32 * dt, &mut i, &mut a);
            let t = Instant::now(); a.update(black_box(&i), dt, detail, &ground); black_box(&a.palette); *b = b.min(t.elapsed().as_secs_f64() * 1e6) } }
    let empty = (0..2000).map(|_| { let t = Instant::now(); t.elapsed().as_secs_f64() * 1e6 }).fold(f64::MAX, f64::min);
    let mut v: Vec<f64> = best.into_iter().skip(1).map(|t| t - empty).collect(); v.sort_by(f64::total_cmp); v
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default(); let gun = rig(ItemKind::ALL.into_iter().find(|k| k.mesh_name() == "gear/assault_rifle").unwrap_or(ItemKind::ALL[0])).or_else(|| ItemKind::ALL.into_iter().filter(|k| k.is_gun()).find_map(rig));
    println!("us per update, median / worst frame, {} {}, gun with {} parts", std::env::consts::OS, std::env::consts::ARCH, gun.as_ref().map_or(0, |g| g.parts.iter().flatten().count()));
    println!("{:22} {:>15} {:>15} {:>15} {:>15}", "clip", "detail 0", "detail 1", "detail 2", "2 far");
    let mut top = [(0.0f64, 0.0f64); 4];
    for c in clips().iter().filter(|c| c.name.contains(&only)) { print!("{:22}", c.name);
        for (n, (detail, dt)) in [(0u8, 1.0 / 60.0), (1, 1.0 / 60.0), (2, 1.0 / 60.0), (2, 0.05)].into_iter().enumerate() { let v = cost(c, gun, detail, dt); let (m, w) = (v[v.len() / 2], v[v.len() - 1]); top[n] = (top[n].0.max(m), top[n].1.max(w)); print!(" {m:7.2} {w:7.2}") }
        println!() }
    println!("{:22}{}", "highest", top.map(|t| format!(" {:7.2} {:7.2}", t.0, t.1)).concat());
}
