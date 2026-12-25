//! Quick, unbaked pictures of the wardrobe gliders with a figure hanging under them, as the player sees them.
//! `glider_view NAME [--outfit N]` -> shots/pal_gear/gliders/NAME_view.png. Prints the share of the player's picture that the glider hides.
//! NAME_flight.png: the same glider flown by the game's own animator, six moments each of flutter, a turn with 20 degrees of bank, brake and landing, every
//! one from behind and from the side (the turn from ahead); prints bank, brake and how far each piece flutters.
//! Rows of NAME_view.png: player's camera level / looking down, from behind above; side, from below, front; opening in six steps; black shape as the player sees it.
use pal_character::*;
use pal_core::*;
use pal_gear::gliders::{self, Flight, Glider};
use pal_preview::*;
fn skinned(m: &MeshData, pal: &[Mat4]) -> MeshData { let mut o = m.clone(); for (v, s) in o.verts.iter_mut().zip(&m.skin) { let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { let w = s.weights[k] as f32 / 255.0; if w > 0.0 { let b = pal[s.joints[k] as usize]; p += b.transform_point3(v.p()) * w; n += b.transform_vector3(v.n()) * w } } v.pos = p.into(); v.set_n(n) } o.skin.clear(); o }
/// The glider in the pieces the player gets, posed.
fn posed(g: &Glider, p: &[MeshData], f: &Flight) -> MeshData { let mut o = MeshData::new(); for (i, m) in p.iter().enumerate() { o.append(&m.clone().transform(g.at(i, f))); } o }
fn black(m: &MeshData) -> MeshData { m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }) }
/// One moment of a flight: the figure as the animator drew it, the place of the glider, the state of the air, metres of air under the feet.
struct Moment { body: MeshData, hang: Mat4, air: Flight, up: f32 }
/// Flies the figure with velocity `vel` (right, up, forward; m/s) from 2.5 s before 0 and keeps the moments `at`. He touches the ground at `down`, with `vel` as his run from there on.
fn fly(body: &MeshData, at: [f32; 6], vel: fn(f32) -> Vec3, down: f32) -> Vec<Moment> {
    let mut an = Animator::new(); let dt = 1.0 / 60.0; let mut o = vec![]; let mut t = -2.5f32;
    while o.len() < 6 {
        let v = vel(t); let up = ((down - t) * 3.5).clamp(0.0, 9.0); let i = if t < down { AnimInput { mode: MoveMode::Glide, grounded: false, vel_local: v, ..Default::default() } } else { AnimInput { grounded: true, vel_local: v, land_impact: if t < down + dt { 3.5 } else { 0.0 }, ..Default::default() } }; an.update(&i, dt, 0, &|_, _| if up < 0.9 { -up } else { 0.0 });
        if t >= at[o.len()] { let a = an.glide_air(); o.push(Moment { body: skinned(body, &an.palette), hang: an.glider_xform(), air: Flight { open: a.open, time: t + 10.0, bank: a.bank, brake: a.brake, speed: (v.z / 24.0).clamp(0.0, 1.0) }, up: if up < 0.9 { up } else { 0.0 } }) } t += dt
    } o
}
/// The four parts of the flight: name, moments in seconds, velocity, touch-down, direction of the second camera.
type Part = (&'static str, [f32; 6], fn(f32) -> Vec3, f32, Vec3);
fn ease(a: Vec3, b: Vec3, t: f32) -> Vec3 { a.lerp(b, pal_core::math::smoothstep(0.0, 1.0, t)) }
const FLIGHT: [Part; 4] = [
    ("flutter", [0.0, 0.09, 0.18, 0.27, 0.36, 0.45], |_| vec3(0.0, -7.0, 16.0), f32::MAX, vec3(1.0, 0.12, 0.25)),
    ("bank", [0.0, 0.25, 0.45, 0.65, 0.95, 1.6], |t| ease(vec3(0.0, -7.0, 16.0), vec3(12.5, -7.0, 10.0), t), f32::MAX, vec3(0.25, 0.10, -1.0)),
    ("brake", [0.0, 0.25, 0.45, 0.65, 0.95, 1.5], |t| ease(vec3(0.0, -7.0, 16.0), vec3(0.0, -7.5, 2.0), t), f32::MAX, vec3(1.0, 0.12, 0.25)),
    ("landing", [-0.35, -0.05, 0.04, 0.09, 0.14, 0.19], |t| if t < 0.0 { ease(vec3(0.0, -7.0, 16.0), vec3(0.0, -3.5, 10.0), t + 1.3) } else { vec3(0.0, 0.0, 5.6 * (1.0 - (t * 4.0).min(1.0))) }, 0.0, vec3(1.0, 0.12, 0.25))];
/// The flight sheet: two rows per part, from behind above and from the side.
fn flight_sheet(body: &MeshData, g: &Glider, pieces: &[MeshData]) -> Image {
    let (w, h) = (400u32, 350u32); let mut o = Image::new(w * 6, h * 2 * FLIGHT.len() as u32);
    for (r, (name, at, vel, down, side)) in FLIGHT.into_iter().enumerate() {
        let ms = fly(body, at, vel, down); println!("  {name}: {}", ms.iter().zip(at).map(|(m, t)| format!("{t:.2} s bank {:.0} deg brake {:.2} open {:.2}", -(m.hang.x_axis.y).asin().to_degrees(), m.air.brake, m.air.open)).collect::<Vec<_>>().join(", "));
        for (i, m) in ms.into_iter().enumerate() {
            let lift = Mat4::from_translation(Vec3::Y * m.up); let mut all = vec![m.body.transform(lift)]; if m.air.open > 0.0 { all.push(posed(g, pieces, &m.air).transform(lift * m.hang)) }
            for (v, d) in [vec3(0.15, 0.52, 1.0), side].into_iter().enumerate() { let c = vec3(0.0, 2.35, 0.0); o.blit(&render(&all, &Shot { eye: c + d.normalize() * 9.6, target: c, fov_deg: 27.0, size: (w, h), ground: name == "landing", transparent: false }), i as u32 * w, (r * 2 + v) as u32 * h) }
        }
    }
    // how far the air moves each piece in two seconds of straight flight, at its liveliest point
    let far: Vec<String> = pieces.iter().enumerate().map(|(k, m)| { let now = |t: f32| g.at(k, &Flight { speed: 0.67, time: t, ..Flight::REST }); let first = now(0.0); let d = (1..40).map(|i| { let a = now(i as f32 * 0.05); m.verts.iter().step_by(7).map(|v| a.transform_point3(v.p()).distance(first.transform_point3(v.p()))).fold(0.0, f32::max) }).fold(0.0, f32::max); format!("{:.0}", d * 1000.0) }).collect(); println!("  flutter of the pieces in mm: {}", far.join(" ")); o
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let outfit = a.iter().position(|x| x == "--outfit").and_then(|i| a.get(i + 1)).cloned().unwrap_or("0".into()); let dir = "shots/pal_gear/gliders"; let _ = std::fs::create_dir_all(dir);
    if a.iter().any(|x| x == "--parts") { for g in gliders::ALL.iter().filter(|g| a.iter().any(|n| n == g.name)) { let _ = (g.build)(); } return }
    let mut reg = MeshRegistry::new(); pal_character::register(&mut reg); let mut an = Animator::new(); let inp = AnimInput { mode: MoveMode::Glide, grounded: false, vel_local: vec3(0.0, -7.0, 16.0), ..Default::default() }; for _ in 0..150 { an.update(&inp, 1.0 / 60.0, 0, &|_, _| 0.0) }
    let body = reg.get(&format!("outfit/{outfit}")).map(|id| skinned(&reg.asset(id).lods[0], &an.palette)).unwrap_or_default(); let hang = an.glider_xform();
    for n in a.iter().filter(|x| !x.starts_with("--") && x.parse::<u32>().is_err()) {
        let Some(g) = gliders::ALL.iter().find(|g| g.name == n) else { eprintln!("no glider {n}"); std::process::exit(1) };
        let t = std::time::Instant::now(); let pieces: Vec<MeshData> = g.pieces.iter().filter_map(|p| pal_gear::entries().into_iter().find(|e| e.0 == *p)).map(|e| e.1().0).collect(); println!("{n}: {} triangles, pieces {:?}, built in {:.2} s", pieces.iter().map(|m| m.tris()).sum::<usize>(), pieces.iter().map(|m| m.tris()).collect::<Vec<_>>(), t.elapsed().as_secs_f32());
        let fly = Flight { speed: 0.6, time: 1.3, ..Flight::REST }; let m = posed(g, &pieces, &fly).transform(hang);
        // the real camera: 7.5 m behind a point 3.2 m above the feet, 58 degrees high
        let cam = |pitch: f32, size: (u32, u32)| { let d = vec3(0.0, pitch.sin(), -pitch.cos()); let at = vec3(0.0, 3.2, 0.0); Shot { eye: at - d * 7.5, target: at, fov_deg: 58.0, size, ground: false, transparent: false } };
        for (name, deg) in [("ahead", -8.0f32), ("down", -35.0), ("steep", -60.0), ("steep, leaning", -60.0)] { let lean = hang * gliders::lean(if name.ends_with("leaning") { 1.0 } else { 0.0 }) * hang.inverse(); let im = render(&[black(&m.clone().transform(lean))], &cam(deg.to_radians(), (1280, 800))); let dark = |p: &[u8; 4]| p[0] < 90 && p[2] < 90;  let hit = im.px.iter().filter(|p| dark(p)).count(); let mid = (0..800u32 * 1280).filter(|i| { let (x, y) = ((i % 1280) as f32 - 640.0, (i / 1280) as f32 - 400.0); x * x + y * y < 400.0 && dark(&im.px[*i as usize]) }).count(); println!("  {name}: hides {:.1} % of the picture, {:.0} % of the 40 pixels round the crosshair", hit as f32 / 10240.0, mid as f32 / 12.57) }
        let c = vec3(0.0, 2.6, 0.0); let far = |d: Vec3, k: f32, size: (u32, u32)| Shot { eye: c + d.normalize() * k, target: c, fov_deg: 26.0, size, ground: false, transparent: false }; let (w, h) = (800, 600); let mut o = Image::new(w * 3, h * 3 + 420); let both = [body.clone(), m.clone()];
        for (i, s) in [cam(-0.14, (w, h)), cam(-0.61, (w, h)), far(vec3(0.0, 0.52, 1.0), 9.0, (w, h)), far(vec3(1.0, 0.08, 0.15), 9.0, (w, h)), far(vec3(-0.5, -0.55, 0.9), 9.0, (w, h)), far(vec3(0.45, 0.25, -1.0), 9.0, (w, h))].iter().enumerate() { let i = i as u32; o.blit(&render(&both, s), i % 3 * w, i / 3 * h) }
        // close from behind above without the figure, left and right half; black shape
        let near = |x: f32| Shot { eye: vec3(x * 1.2, 5.6, 4.6), target: vec3(x, 3.60, 0.1), fov_deg: 26.0, size: (w, h), ground: false, transparent: false }; o.blit(&render(&[m.clone()], &near(-0.85)), 0, h * 2); o.blit(&render(&[m.clone()], &near(0.85)), w, h * 2); o.blit(&render(&[black(&m), black(&body)], &cam(-0.14, (w, h))), w * 2, h * 2);
        for (i, k) in [0.0f32, 0.45, 0.60, 0.72, 0.86, 1.12].into_iter().enumerate() { let q = posed(g, &pieces, &Flight { open: k, ..fly }).transform(hang); o.blit(&render(&[body.clone(), q], &far(vec3(0.35, 0.40, 1.0), 9.5, (400, 420))), i as u32 * 400, h * 3) }
        if let Err(e) = flight_sheet(&body, g, &pieces).save_png(format!("{dir}/{n}_flight.png")) { eprintln!("{n}: {e}") }
        let p = format!("{dir}/{n}_view.png"); match o.save_png(&p) { Ok(()) => println!("{p}"), Err(e) => { eprintln!("{p}: {e}"); std::process::exit(1) } }
    }
}
