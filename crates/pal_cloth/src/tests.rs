use crate::{body::*, wardrobe::*, *};
use glam::*;
use pal_core::{math::Rng, scene::*, skeleton::*, *};
use std::sync::Arc;

/// Skinning matrices from local joint rotations.
fn pose(rot: impl Fn(usize) -> Quat) -> Vec<Mat4> { let mut w: Vec<Mat4> = vec![]; for (k, (_, par, at)) in JOINTS.iter().enumerate() { let base = if *par < 0 { Mat4::IDENTITY } else { w[*par as usize] }; w.push(base * Mat4::from_translation(*at) * Mat4::from_quat(rot(k)) * Mat4::from_translation(-*at)) } w }
fn standing() -> Vec<Mat4> { pose(|k| if k == J::UpArmL as usize { Quat::from_rotation_z(0.75) } else if k == J::UpArmR as usize { Quat::from_rotation_z(-0.75) } else { Quat::IDENTITY }) }
/// A crude run: legs and arms swing in opposition, the chest leans and counters.
fn running(t: f32) -> Vec<Mat4> { let s = (t * 10.0).sin(); pose(|k| { let k = k as u8; if k == J::ThighL as u8 { Quat::from_rotation_x(s * 0.8) } else if k == J::ThighR as u8 { Quat::from_rotation_x(-s * 0.8) } else if k == J::ShinL as u8 || k == J::ShinR as u8 { Quat::from_rotation_x(-0.7) } else if k == J::UpArmL as u8 { Quat::from_rotation_x(-s * 0.7) * Quat::from_rotation_z(0.75) } else if k == J::UpArmR as u8 { Quat::from_rotation_x(s * 0.7) * Quat::from_rotation_z(-0.75) } else if k == J::Spine as u8 { Quat::from_rotation_y(s * 0.12) * Quat::from_rotation_x(-0.15) } else { Quat::IDENTITY } }) }
/// Body of the default sizes: no mesh needed.
fn rig() -> Arc<Rig> { static R: std::sync::OnceLock<Arc<Rig>> = std::sync::OnceLock::new(); R.get_or_init(|| { let body = fit(&MeshData::new(), |_| false); let cape: Vec<Vec3> = (0..13).map(|i| { let x = -0.20 + i as f32 * 0.025; clear(&body, vec3(x, 1.36, 0.17), 0.006, ARMS) }).collect(); let mut waist = ring(&body, 1.035, -std::f32::consts::PI, std::f32::consts::PI, 33, 0.004); waist.reverse(); Arc::new(Rig::new(vec![survey_cape(&cape, &body, Some(TRIPOD)), coat_hem(&waist, &body)], body, &standing())) }).clone() }
fn go<'a>(bones: &'a [Mat4], root: Mat4, time: f32) -> Inputs<'a> { Inputs { bones, root, time, wind: Wind::default(), ground: Some((Vec3::ZERO, Vec3::Y)), extra: &[] } }
fn check(s: &ClothSim, what: &str) { for g in 0..s.rig().garments.len() { let (b, p) = s.bones(g); assert_eq!(b.len(), p.len()); assert!(b.iter().chain(p).all(|m| m.to_cols_array().iter().all(|x| x.is_finite())), "{what}: garment {g} not finite"); assert!(s.points(g).iter().all(|x| x.is_finite() && x.length() < 5.0), "{what}: garment {g} left the body {:?}, resets {}", s.points(g).iter().map(|x| x.length()).fold(0.0, f32::max), s.resets()) } }
fn moved(a: &[Vec3A], b: &[Vec3A]) -> f32 { a.iter().zip(b).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max) }

#[test]
fn never_breaks() {
    let r = rig();
    for seed in 0..24 { let mut g = Rng::new(0xC107 + seed); let mut s = ClothSim::new(r.clone()); let mut pos = Vec3::ZERO; let mut yaw = 0.0f32; let mut t = 0.0f32;
        for f in 0..700 {
            let wild = g.f() < 0.06; let rnd = |g: &mut Rng, k: f32| (g.f() * 2.0 - 1.0) * k; let dt: f32 = match (g.f() * 8.0) as u32 { 0 => 0.0, 1 => 0.5, 2 => 1.0 / 240.0, 3 => 1.0 / 30.0, _ => 1.0 / 60.0 };
            let v = vec3(rnd(&mut g, 25.0), rnd(&mut g, 40.0), rnd(&mut g, 25.0)); pos += v * dt.min(0.1); if g.f() < 0.02 { pos += vec3(rnd(&mut g, 2e3), rnd(&mut g, 300.0), rnd(&mut g, 2e3)) } yaw += rnd(&mut g, 1.6); t += dt; let k = g.f() * 3.0;
            let mut bones = if wild { let q: Vec<Quat> = (0..JN).map(|_| Quat::from_euler(EulerRot::XYZ, g.f() * 6.0, g.f() * 6.0, g.f() * 6.0)).collect(); pose(|j| q[j]) } else { running(t * k) }; let mut root = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), pos); let mut time = t; let mut step = dt;
            match (g.f() * 90.0) as u32 { 0 => root = Mat4::from_cols_array(&[f32::NAN; 16]), 1 => time = f32::INFINITY, 2 => step = f32::NAN, 3 => bones[J::Chest as usize] = Mat4::from_translation(Vec3::splat(f32::NAN)), 4 => bones.truncate(3), 5 => step = -1.0, 6 => root = Mat4::ZERO, 7 => bones[J::Hips as usize] = Mat4::ZERO, _ => {} }
            let level = match (g.f() * 12.0) as u32 { 0 => Detail::Near, 1 => Detail::Far, _ => Detail::Full }; let mut i = go(&bones, root, time); i.wind = Wind { mean: vec3(rnd(&mut g, 40.0), 0.0, rnd(&mut g, 40.0)), gust: 1.0 }; if g.f() < 0.02 { s.reset() } s.update(&i, step, level); check(&s, &format!("seed {seed} frame {f}"));
        } }
}
#[test]
fn settles_and_rests() { let mut s = ClothSim::new(rig()); let b = standing(); let mut i = go(&b, Mat4::IDENTITY, 0.0); i.wind = Wind::CALM; for _ in 0..240 { s.update(&i, 1.0 / 60.0, Detail::Full) } for g in 0..2 { let a = s.points(g).to_vec(); s.update(&i, 1.0 / 60.0, Detail::Full); let d = moved(&a, s.points(g)); println!("garment {g} creeps {:.3} mm a frame at rest", d * 1e3); assert!(d < 4e-4, "garment {g} creeps {d}") } let (m, p) = s.strain(); println!("strain at rest {m} {p}"); assert!(p < 0.02) }
#[test]
fn frame_rates_agree() {
    let run = |hz: f32, level: Detail| { let mut s = ClothSim::new(rig()); let (mut t, dt) = (0.0, 1.0 / hz); let mut sum = Vec3A::ZERO; let mut n = 0.0; while t < 6.0 { let b = running(t); s.update(&go(&b, Mat4::from_translation(vec3(0.0, 0.0, -5.6 * t)), t), dt, level); if t > 2.0 { let x = &s.points(1)[200..225]; sum += x.iter().sum::<Vec3A>() / 25.0; n += 1.0 } t += dt } sum / n };
    let base = run(60.0, Detail::Full); for hz in [30.0, 90.0, 120.0] { let d = (run(hz, Detail::Full) - base).length(); println!("{hz} Hz: mean hem place differs by {:.1} mm", d * 1e3); assert!(d < 0.045, "{hz} Hz: {d}") } let d = (run(60.0, Detail::Near) - base).length(); println!("Near: {:.1} mm", d * 1e3); assert!(d < 0.10, "Near: {d}");
}
#[test]
fn teleport_and_pause_have_no_motion() {
    let mut s = ClothSim::new(rig()); let b = standing(); for k in 0..60 { s.update(&go(&b, Mat4::from_translation(vec3(0.0, 0.0, -0.09 * k as f32)), k as f32 / 60.0), 1.0 / 60.0, Detail::Full) }
    s.update(&go(&b, Mat4::from_translation(vec3(900.0, 40.0, -300.0)), 1.0), 1.0 / 60.0, Detail::Full); for g in 0..2 { let (a, p) = s.bones(g); assert_eq!(a, p, "teleport must not smear") }
    for k in 0..9 { s.update(&go(&b, Mat4::from_translation(vec3(900.0, 40.0, -300.0 - 0.1 * k as f32)), 1.0), 1.0 / 60.0, Detail::Full) } let x = s.points(1).to_vec(); s.update(&go(&b, Mat4::from_translation(vec3(900.0, 40.0, -300.8)), 1.0), 0.0, Detail::Full); assert_eq!(moved(&x, s.points(1)), 0.0); let (a, p) = s.bones(1); assert_eq!(a, p);
}
#[test]
fn survives_spin_and_landing() {
    let b = standing(); let mut s = ClothSim::new(rig()); let (mut jolt, mut worst) = (0f32, 0f32); for k in 0..240 { let t = k as f32 / 60.0; s.update(&go(&b, Mat4::from_rotation_y(t * 20.0), t), 1.0 / 60.0, Detail::Full); let p = s.strain().1; if k < 20 { jolt = jolt.max(p) } else { worst = worst.max(p) } } println!("spin 20 rad/s: p99 strain {worst:.3}, {jolt:.3} in the first third of a second from a standing start"); assert!(worst < 0.05 && jolt < 0.10); check(&s, "spin");
    s.reset(); let mut by = [0f32; 2]; let (mut jolt, mut worst) = (0f32, 0f32); for k in 0..180 { let t = k as f32 / 60.0; let y = (20.0 - 20.0 * t).max(0.0); s.update(&go(&b, Mat4::from_translation(vec3(0.0, y, 0.0)), t), 1.0 / 60.0, Detail::Full); let p = s.strain().1; if k >= 80 { worst = worst.max(p) } else if k >= 60 { if p > jolt { by = [s.stretch(0).1, s.stretch(1).1]; } jolt = jolt.max(p) } } println!("landing at 20 m/s: p99 strain {jolt:.3} at the impact, {worst:.3} from a third of a second after it; coat hem {:.3}, cape {:.3}", by[0], by[1]); assert!(worst < 0.05 && jolt < 0.10); assert_eq!(s.resets(), 0);
}
#[test]
fn level_changes_do_not_jump() { let mut s = ClothSim::new(rig()); let mut last: Option<Vec<Vec3A>> = None; let (mut worst, mut usual) = (0f32, 0f32); for k in 0..360 { let t = k as f32 / 60.0; let b = running(t * 0.6); let l = if (k / 40) % 2 == 0 { Detail::Full } else { Detail::Near }; s.update(&go(&b, Mat4::from_translation(vec3(0.0, 0.0, -3.0 * t)), t), 1.0 / 60.0, l); if let Some(l) = &last { let d = moved(l, s.points(1)); if k > 30 { if k % 40 == 0 { worst = worst.max(d) } else { usual = usual.max(d) } } } last = Some(s.points(1).to_vec()) } println!("largest step at a level change {:.0} mm, on other frames {:.0} mm", worst * 1e3, usual * 1e3); assert!(worst < usual * 1.3, "{worst}") }
#[test]
fn draws_in_step() {
    let r = rig(); let mut reg = MeshRegistry::new(); r.register(&mut reg); let ids = r.ids(&reg); assert!(ids.iter().all(|i| i.is_some())); let mut s = ClothSim::new(r.clone()); let b = standing(); s.update(&go(&b, Mat4::IDENTITY, 0.0), 1.0 / 60.0, Detail::Full); let mut f = FrameScene::default(); s.submit(&ids, Instance::new(Mat4::IDENTITY), &mut f); assert_eq!(f.bones.len(), f.prev_bones.len()); assert_eq!(f.bones.len(), r.nodes()); assert_eq!(f.skinned.len(), 2);
    for g in &r.garments { let n: usize = g.cloth.panels.iter().map(|p| p.nodes.len()).sum(); assert!(n <= 255); for (m, _) in &g.lods { assert_eq!(m.verts.len(), m.skin.len()); assert!(m.skin.iter().all(|s| s.weights.iter().map(|w| *w as u32).sum::<u32>() == 255 && s.joints.iter().all(|j| (*j as usize) < n))) } assert!(g.lods[0].0.tris() < 22000 && g.lods[2].0.tris() < 1300) }
}
#[test]
fn chains_and_packs_hold() {
    let mut g = Rng::new(7); let mut m = Motion::default(); let p = |y: f32| vec3(0.0, y, 0.2); let mut c = [Chain::strap(3, vec![p(1.3), p(1.2), p(1.1)]), Chain::hair(5, vec![p(1.7), p(1.6), p(1.5)]), Chain::antenna(3, vec![p(1.5), p(1.7), p(1.9)]), Chain::plumb(1, vec![p(1.0), p(0.8)])]; let mut b = Bounce::pack(3, p(1.4), p(1.2)); let mut pos = Vec3::ZERO; let mut yaw = 0.0;
    for f in 0..6000 { let dt = [1.0 / 60.0, 1.0 / 30.0, 0.0, 0.2][(g.f() * 3.99) as usize]; pos += vec3(g.f() - 0.5, g.f() - 0.5, g.f() - 0.5) * 60.0 * dt; if g.f() < 0.01 { pos.x += 500.0 } yaw += g.f() - 0.5; let bones = running(f as f32 * 0.02); let root = if g.f() < 0.01 { Mat4::from_cols_array(&[f32::NAN; 16]) } else { Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), pos) }; m.update(root, &Wind::default(), f as f32 / 60.0, dt);
        for c in &mut c { c.update(&m, &bones, &[]); assert!(c.links().iter().all(|m| m.to_cols_array().iter().all(|x| x.is_finite()))); assert!(c.points().iter().all(|x| x.length() < 5.0)) } let o = b.update(&m, &bones); assert!(o.to_cols_array().iter().all(|x| x.is_finite())); assert!((o.transform_point3(p(1.4)) - p(1.4)).length() < 1.0) }
    let still = standing(); let mut m = Motion::default(); let mut b = Bounce::pack(3, p(1.4), p(1.2)); let mut o = Mat4::IDENTITY; for _ in 0..200 { m.update(Mat4::IDENTITY, &Wind::CALM, 0.0, 1.0 / 60.0); o = b.update(&m, &still) } assert!(o.abs_diff_eq(Mat4::IDENTITY, 1e-3));
}

#[test]
fn trails_in_water() {
    // swimming at 2 m/s with the shoulders at the surface: the water must carry the hem back and up, further than air does at the same speed, without shaking
    let b = standing(); let (mut dry, mut wet) = (ClothSim::new(rig()), ClothSim::new(rig())); wet.set_water(Some(1.30)); let (mut last, mut step) = (vec![], 0f32);
    for k in 0..360 { let t = k as f32 / 60.0; let mut i = go(&b, Mat4::from_translation(vec3(0.0, 0.0, -2.0 * t)), t); i.wind = Wind::CALM; dry.update(&i, 1.0 / 60.0, Detail::Full); wet.update(&i, 1.0 / 60.0, Detail::Full); check(&wet, "water"); if k > 240 { step = step.max(moved(&last, wet.points(1))) } last = wet.points(1).to_vec() }
    let hem = |s: &ClothSim| { let p = s.points(1); let n = p.len(); p[n - 25..].iter().fold(Vec3A::ZERO, |a, x| a + *x) / 25.0 }; let (d, w) = (hem(&dry), hem(&wet)); println!("hem in water {w:.2}, on land {d:.2}, at most {:.1} mm a frame", step * 1e3);
    assert!(w.z > d.z + 0.05 && w.y > d.y && w.y < 1.40, "{w} {d}"); assert!(step < 0.02); assert_eq!(wet.resets(), 0);
    let i = go(&b, Mat4::IDENTITY, 7.0); wet.set_water(Some(f32::NAN)); wet.update(&i, 1.0 / 60.0, Detail::Near); check(&wet, "bad level");
}

/// Sliding he lies on his cape: it goes down with him instead of flying over his head, and nothing of it sinks into the ground, level or sloping.
#[test]
fn a_cape_goes_down_with_a_slide() {
    for tilt in [0.0f32, 0.3, -0.3] {
        let up = Quat::from_rotation_x(tilt) * Vec3::Y;
        let (high, low) = slide_on(up);
        println!("slide, ground tilted {tilt}: cape {:.0} mm above its seam at most, {:.0} mm above the ground at least", high * 1e3, low * 1e3);
        assert!(high < 0.08, "tilt {tilt}: {high} m above the seam");
        assert!(low > -0.012, "tilt {tilt}: {low} m, below the ground");
    }
}
/// A sprint and then a slide along ground with the normal `up`: how far the cape rises above its seam and its smallest distance from the ground.
fn slide_on(up: Vec3) -> (f32, f32) {
    let mut anim = pal_character::Animator::new();
    let mut s = ClothSim::new(rig());
    let along = (Vec3::NEG_Z - up * Vec3::NEG_Z.dot(up)).normalize();
    let (dt, mut feet, mut t) = (1.0 / 60.0, Vec3::ZERO, -1.5f32);
    let (mut high, mut low) = (f32::MIN, f32::MAX);
    while t < 1.0 {
        let sliding = t >= 0.0;
        let speed = if sliding { 9.0 - 3.0 * t } else { 7.8 };
        let i = AnimInput { grounded: true, sprint: !sliding, crouch: sliding, slide: if sliding { t + dt } else { 0.0 }, vel_local: vec3(0.0, 0.0, speed), ..Default::default() };
        feet += along * speed * dt;
        anim.update(&i, dt, 0, &|_, _| 0.0);
        let mut inputs = go(&anim.palette, Mat4::from_translation(feet), t + 5.0);
        inputs.ground = Some((feet, up));
        s.update(&inputs, dt, Detail::Full);
        if t > 0.05 {
            let cape = s.points(1);
            let seam = cape[..25].iter().map(|p| p.y).fold(f32::MIN, f32::max);
            high = high.max(cape[25..].iter().map(|p| p.y - seam).fold(f32::MIN, f32::max));
            low = low.min(cape.iter().map(|p| Vec3::from(*p).dot(up)).fold(f32::MAX, f32::min));
        }
        t += dt;
    }
    (high, low)
}

/// Falling, the air comes from below. The coat may blow up where it is free, but where the cape lies over it, it must not come out through the cape,
/// neither in the fall nor at the impact.
#[test]
fn a_fall_does_not_blow_the_coat_through_the_cape() {
    const FALL: f32 = 1.2;
    let mut anim = pal_character::Animator::new();
    let mut s = ClothSim::new(rig());
    let dt = 1.0 / 60.0;
    let (mut air, mut impact, mut height) = (0.0f32, 0.0f32, 0.0f32);
    for k in 0..168 {
        let t = k as f32 * dt - 1.0;
        let falling = (0.0..FALL).contains(&t);
        let speed = if falling { (t * 24.0).min(18.0) } else { 0.0 }; // the game's gravity
        height -= speed * dt;
        let land_impact = if (FALL..FALL + dt).contains(&t) { 18.0 } else { 0.0 };
        let i = AnimInput { grounded: !falling, time_in_air: if falling { t } else { 0.0 }, vel_local: Vec3::NEG_Y * speed, land_impact, ..Default::default() };
        anim.update(&i, dt, 0, &|_, _| 0.0);
        let mut inputs = go(&anim.palette, Mat4::from_translation(Vec3::Y * height), t + 5.0);
        inputs.wind = Wind::CALM;
        inputs.ground = None;
        s.update(&inputs, dt, Detail::Full);
        let most = if t < FALL { &mut air } else { &mut impact };
        *most = most.max(in_front(s.points(0), s.points(1)));
    }
    println!("fall: coat in front of the cape {:.0} mm in the air, {:.0} mm at the impact", air * 1e3, impact * 1e3);
    assert!(air < 0.012 && impact < 0.012, "coat in front of the cape: {air} m in the air, {impact} m at the impact");
}
/// How far a point of `coat` lies on the outer side of `cape` at most, looking only at points right behind or before one of the cape's inner points.
/// Where a fold turns the cape sideways there is no before and behind.
fn in_front(coat: &[Vec3A], cape: &[Vec3A]) -> f32 {
    const COLUMNS: usize = 25;
    let mut most = 0.0f32;
    for k in COLUMNS..cape.len() - COLUMNS {
        if k % COLUMNS == 0 || k % COLUMNS == COLUMNS - 1 { continue }
        let out = (cape[k + 1] - cape[k - 1]).cross(cape[k - COLUMNS] - cape[k + COLUMNS]).normalize_or(Vec3A::Z);
        let out = if out.z < 0.0 { -out } else { out };
        if out.z < 0.6 { continue }
        for p in coat {
            let q = *p - cape[k];
            let depth = q.dot(out);
            if depth < 0.10 && (q - out * depth).length() < 0.012 { most = most.max(depth) }
        }
    }
    most
}
