//! The fallen on uneven ground: kerbs, stairs, slopes and high steps, from every side. BASICS 170.
use super::*;
use std::f32::consts::PI;

const DT: f32 = 1.0 / 60.0;
type Land = Box<dyn Fn(f32, f32) -> f32>;
/// A direction on the ground, 0 = ahead of him, turning left.
fn way(deg: f32) -> Vec2 { let a = deg.to_radians(); vec2(-a.sin(), -a.cos()) }
/// Raised by `h` beyond the line `e` metres away; his feet stand at 0.
fn kerb(h: f32, e: f32, deg: f32) -> Land { let n = way(deg); let y = move |p: Vec2| if p.dot(n) > e { h } else { 0.0 }; Box::new(move |x, z| y(vec2(x, z)) - y(Vec2::ZERO)) }
fn stair(deg: f32) -> Land { let n = way(deg); let y = move |p: Vec2| ((p.dot(n) + 0.1) / 0.28).floor() * 0.18; Box::new(move |x, z| y(vec2(x, z)) - y(Vec2::ZERO)) }
fn slope(deg: f32) -> Land { let n = way(deg); Box::new(move |x, z| vec2(x, z).dot(n) * 0.577) }

/// Name of the kill, where the shot goes, how fast he ran.
const KILLS: [(&str, Option<Vec3>, f32); 6] = [("front", Some(vec3(0.0, 0.0, 1.0)), 0.0), ("back", Some(vec3(0.0, 0.0, -1.0)), 0.0), ("left", Some(vec3(1.0, 0.0, 0.1)), 0.0), ("right", Some(vec3(-1.0, 0.0, -0.1)), 0.0), ("none", None, 0.0), ("run", Some(vec3(0.0, 0.0, -1.0)), 5.6)];
/// Name, and the drawn point: a joint, or a place between two.
const PARTS: [(&str, J, J, f32); 14] = { use J::*; [("hips", Hips, Hips, 0.0), ("chest", Chest, Chest, 0.0), ("head", Head, Head, 0.0), ("belly", Hips, Chest, 0.5), ("knee l", ShinL, ShinL, 0.0), ("knee r", ShinR, ShinR, 0.0), ("foot l", FootL, FootL, 0.0), ("foot r", FootR, FootR, 0.0), ("shin l", ShinL, FootL, 0.5), ("shin r", ShinR, FootR, 0.5), ("thigh l", ThighL, ShinL, 0.6), ("thigh r", ThighR, ShinR, 0.6), ("hand l", HandL, HandL, 0.0), ("hand r", HandR, HandR, 0.0)] };

/// Half the thickness of the body there (m).
const THICK: [f32; 14] = [0.11, 0.11, 0.09, 0.10, 0.060, 0.060, 0.050, 0.050, 0.050, 0.050, 0.075, 0.075, 0.032, 0.032];
/// A part of the body, and how high it is over the ground right under it.
#[derive(Clone, Copy)]
struct Spot { p: Vec3, high: f32 }
impl Spot {
    /// How far it is in the ground, by the shortest way out: up, or sideways past an edge.
    fn deep(&self, room: f32, land: &dyn Fn(f32, f32) -> f32) -> f32 {
        let up = room - self.high; if up <= 0.03 { return up } for r in 1..=(up * 100.0) as usize { for k in 0..8 { let q = self.p + Quat::from_rotation_y(k as f32 * PI * 0.25) * Vec3::X * (r as f32 * 0.01); if q.y - land(q.x, q.z) >= room - 0.01 { return up.min(r as f32 * 0.01) } } } up
    }
}

/// Room over the ground of every part once he lies still, and the largest vertical step of hips, chest or head in one frame after he is down.
fn fall(land: &dyn Fn(f32, f32) -> f32, kill: (&str, Option<Vec3>, f32), detail: u8) -> ([Spot; 14], f32) {
    let mut a = Animator::new(); let i = |mode, v| AnimInput { mode, vel_local: vec3(0.0, 0.0, v), hold: Hold::Rifle, grounded: true, ..Default::default() };
    for _ in 0..60 { a.update(&i(MoveMode::Ground, kill.2), DT, detail, land) } if let Some(d) = kill.1 { a.set_hit(d) }
    let at = |a: &Animator, j: J| a.joints[j as usize].w_axis.truncate(); let mut last = [0.0f32; 3]; let mut jerk = 0.0f32;
    for n in 0..150 { a.update(&i(MoveMode::Dead, if n == 0 { kill.2 } else { 0.0 }), DT, detail, land); let now = [J::Hips, J::Chest, J::Head].map(|j| at(&a, j).y); if n > 48 { for k in 0..3 { jerk = jerk.max((now[k] - last[k]).abs()) } } last = now }
    (PARTS.map(|(_, j, k, t)| { let p = at(&a, j).lerp(at(&a, k), t); Spot { p, high: p.y - land(p.x, p.z) } }), jerk)
}
#[test] fn the_fallen_lie_on_kerbs_stairs_and_slopes() {
    let flat = KILLS.map(|k| fall(&|_, _| 0.0, k, 0)); let mut lands: Vec<(&str, String, Land)> = vec![];
    for deg in [0.0, 45.0, 90.0, 180.0, 270.0] { for (n, h) in [("kerb 15", 0.15), ("kerb 20", 0.20), ("kerb 30", 0.30), ("step 50", 0.50), ("step 60", 0.60)] { for e in -6..=6 { let e = e as f32 * 0.15 + 0.02; lands.push((n, format!("at {e:.2} towards {deg}"), kerb(h, e, deg))) } } lands.push(("stair", format!("up towards {deg}"), stair(deg))); lands.push(("slope 30", format!("up towards {deg}"), slope(deg))); }
    let mut bad = vec![]; for name in ["slope 30", "stair", "kerb 15", "kerb 20", "kerb 30", "step 50", "step 60"] {
        let mut by = [(0, 0.0f32); 14]; let (mut sunk, mut high, mut jerk, mut deep, mut runs, mut air) = ((0.0f32, String::new()), (0.0f32, String::new()), (0.0f32, String::new()), 0, 0, 0.0);
        for (_, how, land) in lands.iter().filter(|l| l.0 == name) { for (k, kill) in KILLS.iter().enumerate() { let (room, step) = fall(land, *kill, 0); let mut worst = 0.0f32; runs += 1;
            for (p, part) in PARTS.iter().enumerate() { let s = room[p].deep(flat[k].0[p].high.min(THICK[p]), land); worst = worst.max(s); if s > 0.03 { by[p].0 += 1; by[p].1 = by[p].1.max(s) } if s > sunk.0 { sunk = (s, format!("{} of {} {how}", part.0, kill.0)) } }
            if worst > 0.03 { deep += 1 } let float = room[0].high - flat[k].0[0].high; air += float; if float > high.0 { high = (float, format!("{} {how}", kill.0)) } let more = step - flat[k].1; if more > jerk.0 { jerk = (more, format!("{} {how}", kill.0)) } } }
        println!("lying {name}: deeper than 3 cm in {deep} of {runs}, deepest {:.0} cm ({}); hips over the ground {:.1} cm more than on the flat, at most {:.0} cm ({}); quickest step {:.1} cm ({})", sunk.0 * 100.0, sunk.1, air / runs as f32 * 100.0, high.0 * 100.0, high.1, jerk.0 * 100.0, jerk.1);
        println!("lying {name}, parts too deep: {}", by.iter().enumerate().filter(|b| b.1.0 > 0).map(|(p, b)| format!("{} {}x {:.0}", PARTS[p].0, b.0, b.1 * 100.0)).collect::<Vec<_>>().join(", "));
        if sunk.0 > 0.03 { bad.push(format!("{name}: {:.0} cm in the ground, {}", sunk.0 * 100.0, sunk.1)) } if high.0 > 0.16 { bad.push(format!("{name}: hips {:.0} cm in the air, {}", high.0 * 100.0, high.1)) } if jerk.0 > 0.03 { bad.push(format!("{name}: jerks by {:.1} cm, {}", jerk.0 * 100.0, jerk.1)) }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Far away he lies on the same ground, only drawn with less.
#[test] fn the_fallen_lie_right_from_far_away_too() {
    let time = |land: &dyn Fn(f32, f32) -> f32| { let t = std::time::Instant::now(); for _ in 0..20 { for k in KILLS { fall(land, k, 0); } } t.elapsed().as_secs_f32() * 1e6 / (20.0 * 6.0 * 210.0) }; println!("lying time, microseconds a picture over the whole fall: flat {:.1}, kerb {:.1}, stair {:.1}", time(&|_, _| 0.0), time(&kerb(0.2, 0.42, 0.0)), time(&stair(0.0)));
    for detail in [1, 2] { for kill in KILLS { let flat = fall(&|_, _| 0.0, kill, detail).0; for (n, land) in [("kerb", kerb(0.2, -0.42, 180.0)), ("kerb", kerb(0.2, 0.42, 0.0)), ("stair", stair(0.0))] { let room = fall(&land, kill, detail).0; for (p, part) in PARTS.iter().enumerate() { let s = room[p].deep(flat[p].high.min(THICK[p]), &land); assert!(s < 0.05, "detail {detail}, {n}, {}: {} {:.0} cm in the ground", kill.0, part.0, s * 100.0) } } } }
}
