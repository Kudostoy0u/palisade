//! CAM-10 (trial for QA-012): the view through the player's own wall, `CameraRig::see_through`. The game still has it switched off, but it runs in the gate already: it holds the rule that a faded wall never shows a rival. What players get today is `body_visible_in_a_box` in camera.rs.
use pal_core::{phys::*, *};
use pal_move::*;
use pal_qa::*;
const BOX5: [(Vec3, Vec3); 5] = [(vec3(0., 2., -2.5), vec3(5., 4., 0.2)), (vec3(0., 2., 2.5), vec3(5., 4., 0.2)), (vec3(-2.5, 2., 0.), vec3(0.2, 4., 5.)), (vec3(2.5, 2., 0.), vec3(0.2, 4., 5.)), (vec3(0., 3.9, 0.), vec3(5., 0.2, 5.))];
#[derive(Default)] struct N { n: usize, bad: usize, front: usize, most: usize, faded: usize, rivals: usize, open: usize, shown: usize, ex: String }
/// Every view of the 1x1 box: 7 x 7 places, 16 headings, 4 pitches. `walls` false = open ground, the control for the rivals.
fn look(walls: bool, own: bool, building: bool) -> N {
    let mut p = PhysWorld::new(HeightField::flat(65, 4.0, GROUND)); if walls { for (id, (q, h)) in BOX5.into_iter().enumerate() { p.add(&Shape::boxy(Vec3::ZERO, h), q + Vec3::Y * GROUND, Quat::IDENTITY, 1.0, Owner::Piece(id as u32)); } }
    let mut r = N::default();
    for xi in -3..=3 { for zi in -3..=3 { let at = vec3(xi as f32 / 3.0 * 1.85, GROUND, zi as f32 / 3.0 * 1.85); for y in 0..16 { for pitch in [-0.4f32, -0.2, 0.0, 0.2] {
        let yaw = y as f32 * std::f32::consts::TAU / 16.0; let i = CamInput { pos: at, yaw, pitch, mode: MoveMode::Ground, crouch: false, sprint: false, ads: 0.0, scoped: false, building, fov_deg: 80.0, kick: Vec2::ZERO, vel: Vec3::ZERO };
        let mut g = CameraRig::default(); g.see_through = true; g.indoor = true; let mut cam = g.update_with(&i, &p, &|_| own, 1. / 60.); for _ in 0..90 { cam = g.update_with(&i, &p, &|_| own, 1. / 60.) } r.n += 1;
        let side = math::yaw_right(yaw); let (f, rt, up) = (cam.fwd(), cam.rot * Vec3::X, cam.rot * Vec3::Y); let t = (cam.fov_y * 0.5).tan(); let pts = [at + Vec3::Y * 1.66, at + Vec3::Y * 1.42 + side * 0.22, at + Vec3::Y * 1.42 - side * 0.22];
        let off = pts.iter().any(|q| { let d = *q - cam.pos; let z = d.dot(f); z < cam.near || (d.dot(up) / (z * t)).abs() > 1.0 || (d.dot(rt) / (z * t * 1.6)).abs() > 1.0 });
        let hid = pts.iter().any(|q| !p.line_clear(cam.pos, *q, |o| matches!(o, Owner::Piece(id) if g.veil(id) > 0.5)));
        if off || hid || g.char_alpha < 0.5 { r.bad += 1; if r.ex.is_empty() { r.ex = format!("at ({:.1}, {:.1}) yaw {yaw:.2} pitch {pitch}: off {off} hidden {hid} alpha {:.2}, camera {:.2} m away", at.x, at.z, g.char_alpha, (cam.pos - pts[0]).length()) } }
        // a side wall is "in front" when its middle lies more than 1 m ahead of the player: that one must stay solid
        let v: Vec<usize> = (0..5).filter(|k| g.veil(*k as u32) > 0.05).collect(); r.faded += !v.is_empty() as usize; r.most = r.most.max(v.len()); let fl = f.with_y(0.0).normalize(); r.front += v.iter().any(|k| *k < 4 && (BOX5[*k].0 - at).with_y(0.0).dot(fl) > 1.0) as usize;
        for a in 0..16 { let d = a as f32 * std::f32::consts::TAU / 16.0; for far in [4.5, 8.0] { let at = vec3(d.sin() * far, GROUND, d.cos() * far); r.rivals += 1;
            // `shows` also says yes when a solid wall hides him anyway: a leak is a rival who is drawn AND whose head, chest or feet lie in a clear line through what has faded
            let clear = [1.7, 1.2, 0.3].iter().any(|h| p.line_clear(cam.pos, at + Vec3::Y * *h, |o| matches!(o, Owner::Piece(id) if g.veil(id) > 0.0))); r.open += clear as usize; r.shown += (clear && g.shows(&p, &standing(at, 0.0))) as usize } }
    } } } } r }
#[test] fn own_wall_view() { let mut c = Checks::new();
    for b in [false, true] { let m = if b { ", build mode" } else { "" };
        let o = look(true, true, b); println!("NOTE CAM-10  own box{m}: a piece fades in {} of {} views, at most {} at once, one ahead of the player in {}; first bad view {}", o.faded, o.n, o.most, o.front, o.ex);
        c.ok("CAM-10", &format!("own box{m}: head and shoulders visible in 98 % of views"), o.bad * 50 <= o.n, format!("{} of {} views fail", o.bad, o.n)); c.ok("CAM-10", &format!("own closed box{m}: no rival outside is shown"), o.shown == 0, format!("{} of {}; {} of them would show if the game drew everybody", o.shown, o.rivals, o.open));
        let e = look(true, false, b); c.ok("CAM-10", &format!("somebody else's box{m}: nothing fades"), e.faded == 0, format!("{} of {} views, {} fail as before", e.faded, e.n, e.bad)); c.ok("CAM-10", &format!("somebody else's closed box{m}: no rival outside is shown"), e.shown == 0, format!("{} of {}", e.shown, e.rivals)); }
    let k = look(false, true, false); c.ok("CAM-10", "control, open ground: every rival is shown", k.shown == k.rivals, format!("{} of {}", k.shown, k.rivals)); c.done() }
