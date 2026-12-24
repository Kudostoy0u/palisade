//! The figures of the lobby without a graphics card: how they turn, come, look, and what the picture shows of them.
use super::*;
use crate::hall::{camera::Lens, Guest, Guests};
use pal_core::{mesh::*, skeleton::J};

const DT: f32 = 1.0 / 60.0;
const GROUND: Ground = Ground { floor: Vec3::ZERO, yaw: 0.0 };

fn guests(many: usize) -> Guests {
    std::array::from_fn(|at| (at < many).then(|| Guest { outfit: at as u8 + 1, card: Default::default() }))
}

fn wish(guests: &Guests, pointer: Vec2, aspect: f32) -> Wish<'_> {
    Wish { page: LobbyPage::Play, part: LockerPart::Outfit, outfit: 0, backdrop: 0, guests, pointer, aspect }
}

fn joint(person: &Person, j: J) -> Option<Vec3> {
    let shown = person.shown?;
    Some(shown.root.transform_point3(person.vis.anim.joints[j as usize].w_axis.truncate()))
}

#[test]
fn he_swings_on_a_little_and_comes_back_to_the_front() {
    let mut table = Turntable::default();
    for _ in 0..20 {
        table.pull(0.05);
        table.step(DT);
    }
    let let_go = table.angle;
    assert!((let_go - 1.0).abs() < 0.01, "he goes with the hand: {let_go}");
    for _ in 0..90 {
        table.step(DT);
    }
    let swing = table.angle - let_go;
    assert!((0.2..0.8).contains(&swing), "swing {swing}");
    for _ in 0..240 {
        table.step(DT);
    }
    assert!((table.angle - let_go - swing).abs() < 0.01, "he stays for six seconds");
    let mut most = 0.0f32;
    for _ in 0..240 {
        table.step(DT);
        most = most.max(table.speed.abs());
    }
    assert!(table.angle.abs() < 0.01 && most < 3.5, "back at {} with up to {most} rad/s", table.angle);
}

#[test]
fn he_shows_his_back_while_that_is_being_chosen() {
    let mut table = Turntable::default();
    table.show(BACK);
    for _ in 0..180 {
        table.step(DT);
    }
    assert!((table.angle - BACK).abs() < 0.02, "{}", table.angle);
    table.show(0.0);
    for _ in 0..180 {
        table.step(DT);
    }
    assert!(table.angle.abs() < 0.02, "{}", table.angle);
}

#[test]
fn a_friend_walks_onto_his_disc_and_stands_in_the_middle() {
    let (mut figures, all, none) = (Figures::new(0.0), guests(1), guests(0));
    figures.step(&GROUND, &wish(&none, Vec2::ZERO, 1.5), DT);
    assert!(figures.people[1].shown.is_none());
    let (mut was, mut jump, mut slip, mut down) = ([None; 3], 0.0f32, 0.0f32, [0.0f32; 3]);
    let watched = [J::Hips, J::FootL, J::FootR];
    for n in 1..150 {
        figures.step(&GROUND, &wish(&all, Vec2::ZERO, 1.5), DT);
        let now = watched.map(|j| joint(&figures.people[1], j));
        for (k, (a, b)) in was.iter().zip(now).enumerate() {
            if let (Some(a), Some(b)) = (a, b) {
                let speed = Vec3::distance(*a, b) / DT;
                if k == 0 { jump = jump.max(speed) }
                // how far a foot goes while it is on the ground; one that steps begins anew
                down[k] = if b.y < 0.095 { down[k] + speed * DT } else { 0.0 };
                if k > 0 && n as f32 * DT > 0.9 { slip = slip.max(down[k]) }
            }
        }
        was = now;
        if n == 48 {
            let middle = discs::middle(&GROUND, 1);
            let hips = now[0].map_or(9.0, |p| vec2(p.x, p.z).distance(vec2(middle.x, middle.z)));
            assert!(hips < 0.20, "after 0.8 s he is {hips} m from the middle");
        }
    }
    println!("hips at most {jump:.2} m/s, then a foot travels {slip:.3} m on the ground");
    assert!(jump < 3.0 && slip < 0.03);
    for _ in 0..30 {
        figures.step(&GROUND, &wish(&none, Vec2::ZERO, 1.5), DT);
    }
    assert!(figures.people[1].shown.is_none(), "he left");
    // another page and back: he stands where he stood, without walking up again
    let turn = |figures: &mut Figures, page, frames| {
        for _ in 0..frames {
            figures.step(&GROUND, &Wish { page, ..wish(&all, Vec2::ZERO, 1.5) }, DT);
        }
    };
    turn(&mut figures, LobbyPage::Play, 90);
    turn(&mut figures, LobbyPage::Locker, 40);
    assert!(figures.people[1].shown.is_none(), "alone in the Locker");
    turn(&mut figures, LobbyPage::Play, 1);
    let middle = discs::middle(&GROUND, 1);
    assert!(figures.people[1].shown.is_some_and(|shown| shown.root.w_axis.truncate().distance(middle) < 0.001));
}

#[test]
fn he_looks_at_the_pointer_unless_it_is_behind_him() {
    let none = guests(0);
    let face = |pointer: Vec2, pulled: f32| {
        let mut figures = Figures::new(0.0);
        figures.turn(pulled);
        for n in 0..120 {
            let shake = vec2(0.01 * (n % 2) as f32, 0.0);
            figures.step(&GROUND, &wish(&none, pointer + shake, 1.5), DT);
        }
        let person = &figures.people[0];
        let root = person.shown.map_or(Mat4::IDENTITY, |shown| shown.root);
        let ahead = (root * person.vis.anim.joints[J::Head as usize]).transform_vector3(Vec3::NEG_Z);
        (-ahead.x).atan2(-ahead.z)
    };
    let (left, right) = (face(vec2(-0.8, 0.0), 0.0), face(vec2(0.8, 0.0), 0.0));
    let away = face(vec2(0.8, 0.0), 3.0);
    println!("looks {left:.2} for a pointer at the left, {right:.2} at the right; turned away {away:.2}");
    // the picture's right is at his left, and yaw is positive to the left
    assert!(right > 0.35 && left < -0.35);
    assert!((math::wrap_angle(away - 3.0 - TURN[0])).abs() < 0.6);
}

fn skin(mesh: &MeshData, palette: &[Mat4], root: Mat4) -> MeshData {
    let mut out = mesh.clone();
    for (v, s) in out.verts.iter_mut().zip(&mesh.skin) {
        let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 {
            let w = s.weights[k] as f32 / 255.0;
            if w > 0.0 {
                let m = root * palette[s.joints[k] as usize];
                p += m.transform_point3(v.p()) * w;
                n += m.transform_vector3(v.n()) * w;
            }
        }
        v.pos = p.into();
        v.set_n(n);
    }
    out.skin.clear();
    out
}

/// Everybody as he stands, his pickaxe, and four plain discs.
fn models(figures: &Figures, reg: &MeshRegistry) -> Vec<MeshData> {
    let mesh = |name: &str| reg.get(name).map(|id| reg.asset(id).lods[0].clone());
    let mut all = vec![];
    for (index, person) in figures.people.iter().enumerate() {
        let middle = discs::middle(&GROUND, index);
        let colour = if index == 0 { [240, 190, 110] } else { [150, 155, 165] };
        let disc = cylinder(DISC.0, DISC.0, DISC.1, 48, 0.02);
        all.push(disc.at(middle - Vec3::Y * DISC.1 * 0.5).paint(Mat::Flat, colour));
        let Some(Shown { outfit, root, there }) = person.shown else { continue };
        if there < 0.5 {
            continue;
        }
        all.extend(mesh(&format!("outfit/{outfit}")).map(|body| skin(&body, &person.vis.anim.palette, root)));
        let tool = person.tool.and_then(|item| mesh(item.mesh_name()));
        all.extend(tool.map(|tool| tool.transform(root * person.vis.anim.weapon_xform())));
    }
    all
}

fn picture(figures: &Figures, reg: &MeshRegistry, wish: &Wish, size: (u32, u32), name: &str) {
    let camera = Lens::default().shot(&GROUND, wish, DT);
    let target = camera.pos + camera.rot * Vec3::NEG_Z * 8.0;
    let fov_deg = camera.fov_y.to_degrees();
    let shot = pal_preview::Shot { eye: camera.pos, target, fov_deg, size, ground: false, transparent: false };
    let path = format!("../../shots/pal_app/hall_{name}.png");
    pal_preview::render(&models(figures, reg), &shot).save_png(&path).unwrap();
    println!("{path}");
}

/// How far somebody reaches to the left and to the right in a picture of `size`, in pixels; his tool counts.
fn reach(figures: &Figures, reg: &MeshRegistry, index: usize, camera: &Camera, size: Vec2) -> Option<Vec2> {
    let person = &figures.people[index];
    let Shown { outfit, root, .. } = person.shown?;
    let mesh = |name: &str| reg.get(name).map(|id| reg.asset(id).lods[0].clone());
    let tool = person.tool.and_then(|item| mesh(item.mesh_name()));
    let tool = tool.map(|tool| tool.transform(root * person.vis.anim.weapon_xform()));
    let body = mesh(&format!("outfit/{outfit}")).map(|body| skin(&body, &person.vis.anim.palette, root));
    let verts = body.into_iter().chain(tool).flat_map(|mesh| mesh.verts);
    let across = verts.filter_map(|v| camera.project(v.p(), size)).map(|p| p.x);
    Some(across.fold(vec2(f32::MAX, f32::MIN), |r, x| vec2(r.x.min(x), r.y.max(x))))
}

/// Free picture between two neighbours, in pixels at 2560 x 1664, from left to right; less than nothing: they overlap.
fn gaps(figures: &Figures, reg: &MeshRegistry, wish: &Wish) -> Vec<f32> {
    let camera = Lens::default().shot(&GROUND, wish, DT);
    let size = vec2(1664.0 * wish.aspect, 1664.0);
    let row: Vec<Vec2> = [1, 0, 2, 3].iter().filter_map(|&at| reach(figures, reg, at, &camera, size)).collect();
    row.windows(2).map(|pair| pair[1].x - pair[0].y).collect()
}

/// Pictures by the processor: `shots/pal_app/hall_*.png`.
#[test]
#[ignore]
fn preview() {
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_gear::register(&mut reg);
    for (name, aspect, size) in [("3x2", 1.54, (1232, 800)), ("16x9", 16.0 / 9.0, (1422, 800))] {
        let (mut figures, all) = (Figures::new(0.0), guests(3));
        for _ in 0..200 {
            figures.step(&GROUND, &wish(&all, Vec2::ZERO, aspect), DT);
        }
        picture(&figures, &reg, &wish(&all, Vec2::ZERO, aspect), size, &format!("four_{name}"));
        println!("gaps at {name}: {:.0?} pixels", gaps(&figures, &reg, &wish(&all, Vec2::ZERO, aspect)));
        // everybody from near: from the front, from his right, from behind
        for index in (0..PLACES).filter(|_| name == "3x2") {
            let Some(shown) = figures.people[index].shown else { continue };
            for (side, from) in [("a", vec3(-0.3, 0.1, -2.6)), ("b", vec3(2.6, 0.1, -0.3)), ("c", vec3(0.5, 0.5, 2.6))] {
                let target = shown.root.transform_point3(Vec3::Y * 1.0);
                let eye = target + shown.root.transform_vector3(from);
                let size = (420, 560);
                let shot = pal_preview::Shot { eye, target, fov_deg: 42.0, size, ground: false, transparent: false };
                let path = format!("../../shots/pal_app/hall_near_{index}{side}.png");
                pal_preview::render(&models(&figures, &reg), &shot).save_png(&path).unwrap();
            }
        }
    }
    let (mut figures, one) = (Figures::new(0.0), guests(1));
    for n in 0..90 {
        figures.step(&GROUND, &wish(&one, Vec2::ZERO, 1.54), DT);
        if n % 8 == 5 {
            picture(&figures, &reg, &wish(&one, Vec2::ZERO, 1.54), (616, 400), &format!("join_{n:02}"));
        }
    }
    // twelve seconds of the player alone
    let (mut figures, none) = (Figures::new(0.0), guests(0));
    for n in 0..720 {
        let pointer = if n < 360 { vec2(-0.9 + n as f32 / 200.0, 0.1) } else { vec2(0.9, 0.1) };
        figures.step(&GROUND, &wish(&none, pointer, 1.54), DT);
        if n % 90 == 60 {
            picture(&figures, &reg, &wish(&none, Vec2::ZERO, 1.54), (616, 400), &format!("alone_{n:03}"));
        }
    }
}
