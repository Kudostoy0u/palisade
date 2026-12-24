//! How the first drive feels, in numbers and pictures: squat, dive, roll, slide, jump and settling on road and on grass, read from the real driving model.
//! `feel` = table; `feel film` = also filmstrips from a chase camera with the real meshes, PNGs in shots/pal_vehicle/.
//! `feel turn` = only the turn back onto the wheels, from side and roof: how heavy it looks, in numbers and stills.
#[path = "../tests/common/mod.rs"] mod common;
use common::*;
use pal_core::{math::*, mesh::*, *};
use pal_preview::*;
use pal_sim::Sim;
use pal_vehicle::{models, tune::spec, *};

const CARS: [VehicleKind; 2] = [VehicleKind::Truck, VehicleKind::Buggy];
/// Rises 2.2 m over 14 m of road from z = -90, then ends.
fn ramp(_: f32, z: f32) -> f32 { let t = -z - 90.0; if (0.0..14.0).contains(&t) { Y + 2.2 * smoothstep(0.0, 14.0, t) } else { Y } }
fn setup(k: VehicleKind, road: bool, h: impl Fn(f32, f32) -> f32) -> (Sim, Vehicles) {
    let r = reg(); let mut s = arena_in(&r, world(&r, 1.0, h, road, &[]), &[vec3(4.0, 0.0, 0.0), vec3(300.0, 0.0, 300.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some(0)); (s, v) }
/// nose up and lean to the left against the ground plane of flat land, degrees
fn lean(v: &Vehicles) -> (f32, f32) { let b = &v.cars[0].body; (b.fwd().y.clamp(-1.0, 1.0).asin().to_degrees(), (b.rot * Vec3::X).y.clamp(-1.0, 1.0).asin().to_degrees()) }
fn slip(v: &Vehicles) -> f32 { let b = &v.cars[0].body; let f = vec3(b.vel.x, 0.0, b.vel.z); if f.length() < 2.0 { 0.0 } else { b.fwd().angle_between(f).to_degrees() } }

fn table(k: VehicleKind, road: bool) {
    let sp = spec(k); println!("\n{} on {}", k.name(), if road { "road" } else { "grass" });
    // launch and brake
    let (mut s, mut v) = setup(k, road, |_, _| Y); hold(&mut v, &mut s, 30, 0.0, 0.0, false); let rest = lean(&v).0; let (mut up, mut t10, mut t20) = (0.0f32, 0, 0);
    for t in 1..=900 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); up = up.max(lean(&v).0 - rest); let q = v.cars[0].speed(); if t10 == 0 && q > 10.0 { t10 = t } if t20 == 0 && q > 20.0 { t20 = t } }
    let top = v.cars[0].speed(); println!("  0-10 m/s {:.2} s   0-20 m/s {:.2} s   fastest {top:.1} of {:.1} m/s   nose up {up:.1} deg", t10 as f32 / 60.0, t20 as f32 / 60.0, sp.top);
    let (mut down, mut n, p) = (0.0f32, 0, v.cars[0].body.pos); while v.cars[0].speed() > 0.4 && n < 900 { hold(&mut v, &mut s, 1, 0.0, -1.0, false); n += 1; down = down.min(lean(&v).0 - rest) }
    println!("  brakes from {top:.1} m/s: {:.1} m, {:.2} s, nose down {:.1} deg", v.cars[0].body.pos.distance(p), n as f32 / 60.0, -down);
    // corner at 14 m/s, throttle held to keep the speed
    let (mut s, mut v) = setup(k, road, |_, _| Y); while v.cars[0].speed() < 14.0 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); } let (mut roll, mut late, mut rate, mut sl, mut first) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0);
    for t in 1..=120 { let was = v.cars[0].body.vel; let g = if v.cars[0].body.vel.length() < 14.0 { 0.8 } else { 0.0 }; hold(&mut v, &mut s, 1, 1.0, g, false); let b = &v.cars[0].body; let side = b.rot * Vec3::X; let a = (b.vel - was).dot(side) * 60.0; if t > 10 { late = late.max(a) } rate = rate.max(b.ang.y.abs().to_degrees()); if first == 0 && b.ang.y.abs() > 0.3 { first = t } roll = roll.max(lean(&v).1.abs()); sl = sl.max(slip(&v)) }
    println!("  full lock at 14 m/s: turns in after {} ms, {rate:.0} deg/s, {late:.1} m/s2 sideways, leans {roll:.1} deg, slips {sl:.0} deg", first * 1000 / 60);
    // handbrake turn, then let go
    let (mut s, mut v) = setup(k, road, |_, _| Y); while v.cars[0].speed() < 17.0 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); } let mut sl = 0.0f32; for _ in 0..45 { hold(&mut v, &mut s, 1, 1.0, 0.7, true); sl = sl.max(slip(&v)) } let out = v.cars[0].body.vel.length(); let mut n = 0; while slip(&v) > 5.0 && n < 240 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); n += 1; sl = sl.max(slip(&v)) }
    println!("  handbrake 0.75 s at 17 m/s: slides {sl:.0} deg, still {out:.1} m/s, straight again after {:.2} s", n as f32 / 60.0);
    // jump
    let (mut s, mut v) = setup(k, road, ramp); let (mut air, mut high, mut land, mut squash) = (0.0f32, 0.0f32, None, 0.0f32); let mut ys = vec![];
    for t in 0..900 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; let z = c.body.pos.z; air = air.max(c.air); if z < -104.0 { high = high.max(c.body.origin().y - Y); if land.is_none() && c.air == 0.0 && air > 0.1 { land = Some((t, z)) } } if land.is_some() { ys.push(c.body.origin().y - Y); squash = squash.max(c.tyres.iter().map(|t| t.x).fold(0.0, f32::max)) } if ys.len() > 150 { break } }
    let low = ys.iter().copied().fold(0.0f32, f32::min); let calm = ys.iter().rposition(|y| y.abs() > 0.03).unwrap_or(0); let hops = ys.windows(3).filter(|w| w[1] > w[0] && w[1] > w[2] && w[1] > 0.03).count();
    println!("  ramp 2.2 m: {:.2} s in the air, {:.0} m far, {high:.1} m high, sinks {:.0} cm (springs {:.0} %), {hops} rebounds, calm after {:.2} s", air, land.map_or(0.0, |l| -104.0 - l.1), -low * 100.0, squash / (sp.droop + sp.bump) * 100.0, calm as f32 / 60.0);
}

fn tinted(m: &MeshData, p: ([f32; 3], [f32; 3])) -> MeshData { let f = |c: u8, k: f32| (((c as f32 / 255.0).powf(2.2) * k).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8; m.clone().map(|v| for i in 0..3 { if v.flags & 1 != 0 { v.col[i] = f(v.col[i], p.0[i]) } else if v.flags & 2 != 0 { v.col[i] = f(v.col[i], p.1[i]) } }) }
/// The car in its pose, with a checkered piece of the ground it is on. Squares are 2 m.
fn frame(meshes: &MeshRegistry, s: &Sim, v: &Vehicles, road: bool, size: (u32, u32), fixed: Option<(Vec3, Vec3)>) -> Image {
    let l = v.look(0, 1.0).unwrap(); let r = models::rig(l.kind); let base = Mat4::from_rotation_translation(l.rot, l.pos); let mut o = MeshData::new();
    r.parts(&l.pose, |n, x| if n != "glass" { if let Some(id) = meshes.get(&r.mesh(n)) { o.append(&tinted(&meshes.asset(id).lods[0], r.paints[1]).transform(base * x)); } });
    let c = (l.pos / 2.0).round(); for i in -9..=9 { for j in -22..=9 { let (x, z) = ((c.x + i as f32) * 2.0, (c.z + j as f32) * 2.0); let y = s.phys.ground(x, z); let n = s.phys.hf.normal(x, z); let odd = (c.x as i32 + i + c.z as i32 + j) & 1 == 0; let col = match (road, odd) { (true, true) => [118, 116, 114], (true, false) => [104, 102, 101], (false, true) => [112, 142, 74], _ => [100, 130, 66] };
        o.append(&bbox(vec3(2.02, 0.1, 2.02), 0.0, 1).paint(Mat::Flat, col).rot(Quat::from_rotation_arc(Vec3::Y, n)).at(vec3(x, y - 0.05, z))); } }
    let b = &v.cars[0].body; let yaw = if b.vel.length() > 3.0 { dir_to_yaw_pitch(b.vel).0 } else { b.yaw() }; /* where a player looks: along the way, not along the nose */ let back = -yaw_dir(yaw); let eye = l.pos + back * 6.6 + Quat::from_rotation_y(yaw) * vec3(1.6, 2.5, 0.0); let (eye, target) = fixed.unwrap_or((eye, l.pos + Vec3::Y * 1.0)); render(&[o], &Shot { eye, target, fov_deg: 58.0, size, ground: false, transparent: false })
}
fn film(meshes: &MeshRegistry, name: &str, k: VehicleKind, road: bool, jump: bool, mut key: impl FnMut(usize, &Vehicles) -> (f32, f32, bool), from: impl Fn(&Vehicles) -> bool, every: usize) {
    let (mut s, mut v) = if jump { setup(k, road, ramp) } else { setup(k, road, |_, _| Y) }; let mut t = 0; while !from(&v) && t < 1500 { let q = key(0, &v); hold(&mut v, &mut s, 1, q.0, q.1, q.2); t += 1 }
    let (w, h) = (560, 380); let mut o = Image::new(4 * w, 3 * h); for i in 0..12 { let im = frame(meshes, &s, &v, road, (w, h), None); o.blit(&im, i % 4 * w, i / 4 * h); for _ in 0..every { let q = key(1 + i as usize * every, &v); hold(&mut v, &mut s, 1, q.0, q.1, q.2); } }
    let f = format!("shots/pal_vehicle/feel_{name}.png"); o.save_png(&f).ok(); println!("{f}");
}
/// Laid down on level grass (roll 1.57 left side, 3.14 roof) with the driver in, or sliding on it down a slope.
fn laid(k: VehicleKind, roll: f32, slope: f32, going: f32) -> (Sim, Vehicles) { let (s, mut v) = setup(k, false, |_, z| Y + z.min(20.0) * slope); let b = &mut v.cars[0].body; b.rot = b.rot * Quat::from_rotation_z(roll); b.pos.y = if slope == 0.0 && roll < 2.0 { Y + spec(k).size.x * 0.5 + 0.03 } else { b.pos.y + 0.9 }; b.vel = b.fwd() * going; (s, v) }
/// On its side on level ground a car falls back by itself before the automatic turn comes, so there the driver holds the key; on its roof nobody touches anything. Ticks of the first lift, of the wheels coming down and of the last movement over 1 cm, and the height of the body over its rest at every tick.
fn turn(k: VehicleKind, roll: f32) -> (usize, usize, usize, Vec<f32>, f32) {
    let (mut s, mut v) = setup(k, false, |_, _| Y); hold(&mut v, &mut s, 120, 0.0, 0.0, false); let rest = v.cars[0].body.pos.y; let (mut s, mut v) = laid(k, roll, 0.0, 0.0); let (mut lift, mut down) = (0, 0); let mut ys = vec![]; let mut gap = 0.0f32;
    for t in 0..720 { hold(&mut v, &mut s, 1, 0.0, 0.0, roll < 2.0 && lift == 0); let c = &v.cars[0]; if lift == 0 && c.turning.is_some() { lift = t } if c.turning.is_some() && c.body.up().y > -0.05 { gap = gap.max(wheels_over(c, Y).0) } if lift > 0 && down == 0 && c.turning.is_none() && c.tyres.iter().filter(|w| w.on).count() == 4 { down = t } ys.push(c.body.pos.y - rest) }
    let calm = ys.iter().rposition(|y| y.abs() > 0.01).unwrap_or(0).max(down); (lift, down, calm, ys, gap)
}
fn turns(meshes: &MeshRegistry) {
    let (w, h) = (480, 340); for k in CARS { for (name, roll) in [("side", 1.57), ("roof", 3.14)] {
        let (lift, down, calm, ys, gap) = turn(k, roll); let f = |a: usize, b: usize| (b - a.min(b)) as f32 / 60.0; let after = &ys[down.min(ys.len() - 1)..]; let high = ys[lift..].iter().copied().fold(0.0, f32::max); let low = after.iter().copied().fold(0.0, f32::min); let rocks = after.windows(3).filter(|w| w[1] >= w[0] && w[1] > w[2] && w[1] > 0.005).count();
        if lift == 0 { println!("{} from its {name}: falls back onto its wheels by itself, no turn", k.name()) }
        println!("{} from its {name}: lies {:.2} s, first lift to wheels down {:.2} s, highest {high:.2} m over rest, lower wheels at most {:.0} cm off the ground from its side on, sinks {:.1} cm, rocks {rocks} times, still after another {:.2} s", k.name(), f(0, lift), f(lift, down), gap * 100.0, -low * 100.0, f(down, calm));
        let (mut s, mut v) = laid(k, roll, 0.0, 0.0); let mut o = Image::new(5 * w, 2 * h); let mut t = 0; let at = v.cars[0].body.pos; let cam = (vec3(at.x + 3.6, Y + 2.3, at.z - 6.2), vec3(at.x, Y + 1.0, at.z));
        for i in 0..10 { let to = lift + (calm - lift) * i as usize / 9 + 1; while t < to { hold(&mut v, &mut s, 1, 0.0, 0.0, roll < 2.0 && t <= lift); t += 1 } o.blit(&frame(meshes, &s, &v, false, (w, h), Some(cam)), i % 5 * w, i / 5 * h) }
        let f = format!("shots/pal_vehicle/turn_{}_{name}.png", k.name().to_lowercase().replace(' ', "_")); o.save_png(&f).ok(); println!("{f}") } }
    // it slides for so long that it has not lain still for two seconds when the 3.5 s rule turns it
    for k in CARS { let (mut s, mut v) = laid(k, 3.14, 0.62, 16.0); let mut o = Image::new(4 * w, 3 * h); let (mut turned, mut slow) = (None, None); for t in 0..324 {
            if t % 27 == 0 { let (i, p) = (t as u32 / 27, v.cars[0].body.pos); o.blit(&frame(meshes, &s, &v, false, (w, h), Some((p + vec3(5.5, 2.4, 5.0), p))), i % 4 * w, i / 4 * h) }
            hold(&mut v, &mut s, 1, 0.0, 0.0, false); let c = &v.cars[0]; if slow.is_none() && c.body.vel.length() < pal_vehicle::world::RIGHT_SLOW { slow = Some(t) } if turned.is_none() && c.turning.is_some() { turned = Some(t) } }
        let f = |t: Option<usize>| t.map_or("never".to_string(), |t| format!("after {:.2} s", t as f32 / 60.0)); println!("{} on its roof down a slope of 32 degrees from 16 m/s: under 4 m/s {}, turned {}", k.name(), f(slow), f(turned));
        let f = format!("shots/pal_vehicle/turn_{}_sliding.png", k.name().to_lowercase().replace(' ', "_")); o.save_png(&f).ok(); println!("{f}") }
}
fn main() {
    if std::env::args().any(|a| a == "turn") { std::fs::create_dir_all("shots/pal_vehicle").ok(); let mut m = MeshRegistry::new(); models::register(&mut m); return turns(&m) }
    for k in CARS { for road in [true, false] { table(k, road) } }
    if std::env::args().any(|a| a == "film") { std::fs::create_dir_all("shots/pal_vehicle").ok(); let mut m = MeshRegistry::new(); models::register(&mut m);
        for k in CARS { let n = if k == VehicleKind::Truck { "truck" } else { "buggy" };
            film(&m, &format!("{n}_jump"), k, true, true, |_, _| (0.0, 1.0, false), |v| v.cars[0].body.pos.z < -92.0, 8);
            film(&m, &format!("{n}_slide"), k, false, false, |t, _| if t == 0 { (0.0, 1.0, false) } else if t < 48 { (1.0, 0.7, true) } else { (0.0, 1.0, false) }, |v| v.cars[0].speed() > 17.0, 8);
            film(&m, &format!("{n}_brake"), k, true, false, |t, _| if t == 0 { (0.0, 1.0, false) } else { (0.0, -1.0, false) }, |v| v.cars[0].speed() > 19.0, 7); } }
}
