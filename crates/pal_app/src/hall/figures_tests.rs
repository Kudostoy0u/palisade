//! The figures of the lobby without a graphics card: how they turn, come and look, and what the picture shows.
use super::*;
use crate::hall::{camera::Lens, Guest, Guests};
use pal_core::{mesh::*, skeleton::{J, JOINTS}};

const DT: f32 = 1.0 / 60.0;
const GROUND: Ground = Ground { floor: Vec3::ZERO, yaw: 0.0 };

fn guests(many: usize) -> Guests {
    std::array::from_fn(|at| (at < many).then(|| Guest { outfit: at as u8 + 1, card: Default::default() }))
}

fn wish(guests: &Guests, pointer: Vec2, aspect: f32) -> Wish<'_> {
    Wish { page: LobbyPage::Play, sale: None, part: LockerPart::Outfit, outfit: 0, backdrop: 0, guests, pointer, aspect }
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
fn he_strikes_once_when_the_pickaxes_are_opened() {
    let (mut figures, none) = (armed(ItemKind::Pickaxe), guests(0));
    let tools = Wish { page: LobbyPage::Locker, part: LockerPart::Pickaxe, ..wish(&none, Vec2::ZERO, 1.5) };
    let hand = |figures: &Figures| joint(&figures.people[0], J::HandR).unwrap_or_default();
    let mut after = 0.0f32;
    for _ in 0..60 {
        figures.step(&GROUND, &wish(&none, Vec2::ZERO, 1.5), DT);
    }
    let (rest, mut was, mut fastest) = (hand(&figures), hand(&figures), 0.0f32);
    for n in 0..240 {
        figures.step(&GROUND, &tools, DT);
        let now = hand(&figures);
        let blow = (n as f32 * DT - READY) / BLOW;
        if (0.0..BLOWS).contains(&blow) {
            fastest = fastest.max(now.distance(was) / DT);
        } else if blow >= BLOWS {
            after = after.max(now.distance(was) / DT);
        }
        was = now;
    }
    println!("looks: the hand moves with up to {fastest:.1?} m/s, after the blow {after:.1}, back to {:.3} m", was.distance(rest));
    assert!(fastest > 3.0, "a blow");
    assert!(after < 6.0, "he takes it up again without a jump");
    assert!(was.distance(rest) < 0.06, "he holds it up again");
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
    // at once, not dissolving
    turn(&mut figures, LobbyPage::Locker, 1);
    assert!(figures.people[1].shown.is_none(), "alone in the Locker");
    turn(&mut figures, LobbyPage::Locker, 40);
    turn(&mut figures, LobbyPage::Play, 1);
    let middle = discs::middle(&GROUND, 1);
    assert!(figures.people[1].shown.is_some_and(|shown| shown.there >= 1.0), "back at once");
    let feet = figures.people[1].shown.map(|shown| shown.root.w_axis.truncate());
    assert!(feet.is_some_and(|feet| feet.distance(middle) < 0.001));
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
        let held = person.tool.filter(|_| !person.vis.anim.performing());
        let tool = held.and_then(|item| mesh(item.mesh_name()));
        all.extend(tool.map(|tool| tool.transform(root * person.vis.anim.weapon_xform())));
        let things = person.vis.anim.emote_props();
        all.extend(things.iter().filter_map(|thing| Some(mesh(thing.mesh)?.transform(root * thing.at))));
    }
    all
}

fn picture(figures: &Figures, reg: &MeshRegistry, wish: &Wish, size: (u32, u32), name: &str) {
    let path = format!("../../shots/pal_app/hall_{name}.png");
    seen(figures, reg, wish, size).save_png(&path).unwrap();
    println!("{path}");
}

/// What the camera of the lobby sees.
fn seen(figures: &Figures, reg: &MeshRegistry, wish: &Wish, size: (u32, u32)) -> Image {
    let camera = Lens::default().shot(&GROUND, wish, DT);
    let target = camera.pos + camera.rot * Vec3::NEG_Z * 8.0;
    let fov_deg = camera.fov_y.to_degrees();
    let eye = camera.pos;
    let shot = pal_preview::Shot { eye, target, fov_deg, size, ground: false, transparent: false };
    pal_preview::render(&models(figures, reg), &shot)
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

/// Free picture between two neighbours, in pixels at 2560 x 1664, from left to right; below 0 they overlap.
fn gaps(figures: &Figures, reg: &MeshRegistry, wish: &Wish) -> Vec<f32> {
    let camera = Lens::default().shot(&GROUND, wish, DT);
    let size = vec2(1664.0 * wish.aspect, 1664.0);
    let row = [1, 0, 2, 3].iter().filter_map(|&at| reach(figures, reg, at, &camera, size));
    let row: Vec<Vec2> = row.collect();
    row.windows(2).map(|pair| pair[1].x - pair[0].y).collect()
}

#[test]
fn he_performs_and_takes_up_his_tool_again() {
    [ItemKind::Pickaxe, ItemKind::AssaultRifle].into_iter().for_each(performs_with);
}

fn performs_with(tool: ItemKind) {
    let (mut figures, none) = (armed(tool), guests(0));
    let home = || wish(&none, Vec2::ZERO, 1.5);
    let hands = |figures: &Figures| [J::HandL, J::HandR].map(|j| joint(&figures.people[0], j).unwrap_or_default());
    let mut idle = vec![];
    for _ in 0..1800 {
        figures.step(&GROUND, &home(), DT);
        idle.push(hands(&figures));
    }
    let rest = hands(&figures);
    let from_idle = |now: [Vec3; 2]| {
        let apart = idle.iter().map(|was| now[0].distance(was[0]).max(now[1].distance(was[1])));
        apart.fold(f32::MAX, f32::min)
    };
    for emote in Emote::ALL.into_iter().filter(|emote| emote.ready()) {
        let def = emote.def();
        figures.perform(emote);
        let shown = emote.lacks_on_home().is_none();
        assert_eq!(figures.performs().is_some(), shown, "{}", def.id);
        let longest = def.enter + ROUNDS * def.seconds + 1.5;
        let (mut farthest, mut fastest, mut was) = (0.0f32, 0.0f32, hands(&figures));
        for _ in 0..(longest / DT) as usize {
            figures.step(&GROUND, &home(), DT);
            let now = hands(&figures);
            farthest = farthest.max(now[1].distance(rest[1]));
            // on the way back to his pickaxe nothing jumps
            if figures.performs().is_none() {
                fastest = fastest.max(now[0].distance(was[0]).max(now[1].distance(was[1])) / DT);
            }
            was = now;
        }
        assert!(farthest > 0.25 || !shown, "{}: the hand went {farthest} m", def.id);
        let left = from_idle(hands(&figures));
        println!("home: {} reaches {farthest:.2} m, ends {left:.3} m from his stance, goes back with up to {fastest:.1} m/s", def.id);
        assert!(fastest < 6.0, "{}: a hand jumps, {fastest} m/s", def.id);
        assert!(figures.performs().is_none() && !figures.people[0].vis.anim.performing(), "{} ends", def.id);
        assert!(left < 0.04, "{}: {left} m from any stance of his", def.id);
    }
    // another page ends it at once; in the Locker one round is shown
    figures.perform(Emote::AllClear);
    let locker = || Wish { page: LobbyPage::Locker, part: LockerPart::Gestures, ..home() };
    figures.step(&GROUND, &locker(), DT);
    assert!(figures.performs().is_none());
    let pump = Emote::BilgePump.def();
    figures.perform(Emote::BilgePump);
    let frames = (0..3000).take_while(|_| {
        figures.step(&GROUND, &locker(), DT);
        figures.performs().is_some()
    });
    let shown = frames.count() as f32 * DT;
    assert!((shown - pump.enter - pump.seconds).abs() < 0.1, "{shown} s");
}

/// He strikes when the pickaxes are opened; a gesture chosen in the middle of the blow takes over without a jump.
#[test]
fn a_gesture_in_the_middle_of_a_blow_does_not_jump() {
    let none = guests(0);
    let locker = |part| Wish { page: LobbyPage::Locker, part, ..wish(&none, Vec2::ZERO, 1.5) };
    let hands = |figures: &Figures| [J::HandL, J::HandR].map(|j| joint(&figures.people[0], j).unwrap_or_default());
    // the biggest change of a hand's speed from one frame to the next (m/s), and when; `gesture` seconds after the pickaxes
    let hardest = |gesture: f32| {
        let mut figures = Figures::new(0.0);
        (0..120).for_each(|_| figures.step(&GROUND, &locker(LockerPart::Outfit), DT));
        let (mut was, mut speed, mut jump) = (hands(&figures), [Vec3::ZERO; 2], (0.0f32, 0.0f32));
        for n in 0..(5.0 / DT) as usize {
            let t = n as f32 * DT;
            figures.step(&GROUND, &locker(if t < gesture { LockerPart::Pickaxe } else { LockerPart::Gestures }), DT);
            if t >= gesture && t - DT < gesture {
                figures.perform(Emote::LevelBest);
            }
            let now = hands(&figures);
            for side in 0..2 {
                let fast = (now[side] - was[side]) / DT;
                let change = fast.distance(speed[side]);
                jump = if change > jump.0 { (change, t) } else { jump };
                speed[side] = fast;
            }
            was = now;
        }
        jump
    };
    let blow = hardest(f32::MAX);
    let mut worst = 0.0f32;
    println!("blow: alone {:.1} m/s in one frame at {:.2} s", blow.0, blow.1);
    for wait in [0.45f32, 0.6, 0.8, 1.2, 1.6, 2.0] {
        let jump = hardest(wait);
        println!("blow: gesture after {wait} s, {:.1} m/s in one frame at {:.2} s", jump.0, jump.1);
        worst = worst.max(jump.0);
    }
    assert!(worst < blow.0.max(2.0) + 0.5, "a hand jumps: {worst} m/s in one frame, the blow alone {}", blow.0);
}

/// 24 pictures of each gesture as the camera of Home sees them, cut to the middle: `shots/pal_app/home_<gesture>.png`.
#[test]
#[ignore]
fn gestures_at_home() {
    const WHOLE: (u32, u32) = (554, 360);
    const TILE: (u32, u32) = (270, 360);
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_character::register_emote_props(&mut reg);
    pal_gear::register(&mut reg);
    let none = guests(0);
    let home = || Wish { outfit: 3, ..wish(&none, Vec2::ZERO, 1.54) };
    for emote in Emote::ALL.into_iter().filter(|emote| emote.ready() && emote.lacks_on_home().is_none()) {
        let mut figures = Figures::new(0.0);
        (0..60).for_each(|_| figures.step(&GROUND, &home(), DT));
        figures.perform(emote);
        let every = ((emote.def().enter + emote.def().seconds) / DT / 24.0).ceil() as usize;
        let mut strip = Image::new(TILE.0 * 8, TILE.1 * 3);
        for n in 0..24 {
            (0..every).for_each(|_| figures.step(&GROUND, &home(), DT));
            let whole = seen(&figures, &reg, &home(), WHOLE);
            let mut middle = Image::new(TILE.0, TILE.1);
            for (at, pixel) in middle.px.iter_mut().enumerate() {
                let (x, y) = (at as u32 % TILE.0 + (WHOLE.0 - TILE.0) / 2, at as u32 / TILE.0);
                *pixel = whole.px[(y * WHOLE.0 + x) as usize];
            }
            strip.blit(&middle, n % 8 * TILE.0, n / 8 * TILE.1);
        }
        strip.save_png(format!("../../shots/pal_app/home_{}.png", emote.def().id)).unwrap();
    }
}

/// How well the head of `tool` is seen from the camera of a page, in his hands: the share of it that something of
/// him covers, and the smallest distance to him (m), his forearms and hands left out.
fn shown(figures: &Figures, reg: &MeshRegistry, wish: &Wish, tool: &MeshData) -> Option<(f32, f32)> {
    let camera = Lens::default().shot(&GROUND, wish, DT);
    let person = &figures.people[0];
    let Shown { outfit, root, .. } = person.shown?;
    let bare = reg.asset(reg.get(&format!("outfit/{outfit}"))?).lods[0].clone();
    let body = skin(&bare, &person.vis.anim.palette, root);
    let arms = |at: &pal_core::mesh::SkinAttr| {
        let main = (0..4).max_by_key(|k| at.weights[*k]).unwrap_or(0);
        let mut joint = at.joints[main] as usize;
        while joint != 0 && ![J::ForeArmL as usize, J::ForeArmR as usize].contains(&joint) {
            joint = JOINTS[joint].1 as usize;
        }
        joint != 0
    };
    let trunk: Vec<Vec3> = body.verts.iter().zip(&bare.skin).filter(|(_, s)| !arms(s)).map(|(v, _)| v.p()).collect();
    let bvh = TriBvh::new(&body);
    let place = root * person.vis.anim.weapon_xform();
    let head = tool.verts.iter().filter(|v| v.p().y > 0.30).step_by(7);
    let head: Vec<Vec3> = head.map(|v| place.transform_point3(v.p())).collect();
    let covered = |p: &&Vec3| {
        let way = camera.pos - **p;
        bvh.hit_tri(**p + way.normalize() * 0.004, way.normalize(), way.length()).is_some()
    };
    let hidden = head.iter().filter(covered).count() as f32 / head.len().max(1) as f32;
    let near = |p: &Vec3| trunk.iter().map(|b| b.distance_squared(*p)).fold(f32::MAX, f32::min);
    Some((hidden, head.iter().map(near).fold(f32::MAX, f32::min).sqrt()))
}

/// The stock pickaxe, the longest and the widest of the wardrobe, as they are modelled.
fn pickaxes(reg: &MeshRegistry) -> Vec<(&'static str, MeshData)> {
    let stock = reg.get("gear/pickaxe").map(|id| ("stock", reg.asset(id).lods[0].clone()));
    let real = pal_gear::picks::ALL.iter().map(|pick| {
        let mut tool = MeshData::new();
        for part in pick.sculpt() {
            tool.append(&part.low);
        }
        (pick.mesh.trim_start_matches("gear/pickaxe_"), tool)
    });
    stock.into_iter().chain(real).collect()
}

/// The chosen pickaxe is what the player wants to see: all of its head, in every outfit, on both pages.
#[test]
#[ignore]
fn the_whole_pickaxe_is_seen() {
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_gear::register(&mut reg);
    let (tools, none) = (pickaxes(&reg), guests(0));
    let mut worst = (0.0f32, f32::MAX);
    for outfit in 0..pal_character::OUTFITS_READY as u8 {
        for page in [LobbyPage::Play, LobbyPage::Locker] {
            let wish = Wish { page, part: LockerPart::Pickaxe, outfit, ..wish(&none, Vec2::ZERO, 1.54) };
            let mut figures = armed(ItemKind::Pickaxe);
            for _ in 0..200 {
                figures.step(&GROUND, &wish, DT);
            }
            for (name, tool) in &tools {
                let Some((hidden, gap)) = shown(&figures, &reg, &wish, tool) else { continue };
                println!("looks {name}, outfit {outfit}, {page:?}: {:.1} % covered, {:.0} mm", hidden * 100.0, gap * 1000.0);
                worst = (worst.0.max(hidden), worst.1.min(gap));
                if page == LobbyPage::Play && (outfit == 0 || outfit > 4) {
                    let mut all = models(&figures, &reg);
                    all.pop();
                    let Some(held) = figures.people[0].shown.map(|s| s.root * figures.people[0].vis.anim.weapon_xform()) else { continue };
                    all.push(tool.clone().transform(held));
                    let camera = Lens::default().shot(&GROUND, &wish, DT);
                    let target = GROUND.at(0.0, 0.0, 1.25);
                    let eye = target + (camera.pos - target).normalize() * 3.4;
                    let shot = pal_preview::Shot { eye, target, fov_deg: 26.0, size: (420, 420), ground: false, transparent: false };
                    let path = format!("../../shots/pal_app/hall_held_{name}_{outfit}_{page:?}.png");
                    pal_preview::render(&all, &shot).save_png(&path).unwrap();
                }
            }
        }
    }
    assert!(worst.0 < 0.03 && worst.1 > 0.01, "covered and nearest: {worst:?}");
}

/// What the app tells the hands about a gun, see `assets::gun_meshes`.
fn grips(item: ItemKind) -> Option<pal_character::GunRig> {
    use pal_character::{Fore, GunRig, RigPart, Role, PARTS};
    let gun = pal_gear::guns::parts::gun(item.mesh_name())?;
    let (left, sight) = (gun.sockets.left_hand, gun.sockets.sight.y);
    let mut rig = GunRig { fore: Fore::of(gun.mesh), left, sight, ..Default::default() };
    for (slot, part) in rig.parts.iter_mut().zip(gun.parts.iter()).take(PARTS) {
        let role = Role::of(part.name);
        *slot = Some(RigPart { role, pivot: part.pivot, axis: part.axis, travel: part.travel, hand: part.hand });
    }
    Some(rig)
}

/// The lobby with a gun in the player's hands.
fn armed(item: ItemKind) -> Figures {
    let mut figures = Figures::new(0.0);
    (figures.own, figures.grips) = (item, grips(item));
    figures
}

/// Where both hands are on what is held, in its own space.
fn hold(anim: &pal_character::Animator) -> [Vec3; 2] {
    let back = anim.weapon_xform().inverse();
    [J::HandL, J::HandR].map(|hand| (back * anim.joints[hand as usize]).w_axis.truncate())
}

/// From him to the viewer.
fn to_viewer() -> Vec3 {
    let camera = Lens::default().shot(&GROUND, &wish(&guests(0), Vec2::ZERO, 1.5), DT);
    let way = camera.pos - discs::middle(&GROUND, 0);
    vec3(way.x, 0.0, way.z).normalize()
}

/// A triangle of clothes or gun.
type Face = [Vec3; 3];

/// The clothes as worn: the faces whose first corner hangs mainly on a joint that `counts`.
fn worn(coat: &MeshData, palette: &[Mat4], counts: &dyn Fn(usize) -> bool) -> Vec<Face> {
    let place = |at: u32| {
        let (vertex, skin) = (coat.verts[at as usize].p(), &coat.skin[at as usize]);
        (0..4).filter(|&k| skin.weights[k] > 0).fold(Vec3::ZERO, |sum, k| {
            sum + palette[skin.joints[k] as usize].transform_point3(vertex) * (skin.weights[k] as f32 / 255.0)
        })
    };
    let main = |at: u32| {
        let skin = &coat.skin[at as usize];
        (0..4).max_by_key(|&k| skin.weights[k]).map_or(0, |k| skin.joints[k] as usize)
    };
    coat.idx.chunks_exact(3).filter(|face| counts(main(face[0]))).map(|face| [0, 1, 2].map(|k| place(face[k]))).collect()
}

/// Does the way from `a` to `b` pass through a face?
fn passes(a: Vec3, b: Vec3, face: &Face) -> bool {
    let (way, u, v) = (b - a, face[1] - face[0], face[2] - face[0]);
    let across = way.cross(v);
    let size = u.dot(across);
    if size.abs() < 1e-12 {
        return false;
    }
    let from = a - face[0];
    let (x, q) = (from.dot(across) / size, from.cross(u));
    let (y, t) = (way.dot(q) / size, v.dot(q) / size);
    x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=1.0).contains(&t)
}

/// How near the gun comes to the clothes (m), and how many of its faces cut through them.
fn meets(cloth: &[Face], gun: &[Face]) -> (f32, usize) {
    const AROUND: f32 = 0.05;
    let mut near = AROUND;
    let mut cut = 0;
    for face in gun {
        let beside: Vec<&Face> = cloth.iter().filter(|cloth| cloth[0].distance_squared(face[0]) < AROUND * AROUND).collect();
        near = beside.iter().fold(near, |near, cloth| near.min(cloth[0].distance(face[0])));
        let sides = |face: &Face| [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])];
        let through = |cloth: &&&Face| {
            sides(face).iter().any(|(a, b)| passes(*a, *b, cloth)) || sides(cloth).iter().any(|(a, b)| passes(*a, *b, face))
        };
        cut += beside.iter().any(|cloth| through(&cloth)) as usize;
    }
    (near, cut)
}

/// The rifle hangs low across him: both hands lie on it as they do in the match, the muzzle points down and past
/// the viewer, it touches nobody's clothes, and his feet stay.
#[test]
fn the_rifle_lies_low_in_both_hands() {
    let item = ItemKind::AssaultRifle;
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_gear::register(&mut reg);
    let gun = reg.asset(reg.get(item.mesh_name()).expect("a rifle")).lods[0].clone();
    let faces: Vec<Face> = gun.idx.chunks_exact(3).map(|face| [0, 1, 2].map(|k| gun.verts[face[k] as usize].p())).collect();
    let mut anim = pal_character::Animator::new();
    anim.set_item(Some(item));
    anim.set_gun(grips(item));
    for _ in 0..200 {
        anim.update(&at_ease(0.0, 0.0, Some(item)), DT, 0, &|_, _| 0.0);
    }
    // hands and fore arms hold it: the clothes are the rest, and the sleeves of the fore arms by themselves
    let arms = [J::ForeArmL as usize, J::ForeArmR as usize];
    let on_arm = |mut joint: usize| {
        while joint != 0 && !arms.contains(&joint) {
            joint = pal_core::skeleton::JOINTS[joint].1 as usize;
        }
        joint != 0
    };
    let (in_match, viewer, none) = (hold(&anim), to_viewer(), guests(0));
    for outfit in 0..pal_character::OUTFITS_READY {
        let coat = reg.asset(reg.get(&format!("outfit/{outfit}")).expect("clothes")).lods[0].clone();
        let mut figures = armed(item);
        let wish = Wish { outfit: outfit as u8, ..wish(&none, Vec2::ZERO, 1.5) };
        for _ in 0..150 {
            figures.step(&GROUND, &wish, DT);
        }
        let feet = |figures: &Figures| [J::FootL, J::FootR].map(|foot| figures.people[0].vis.anim.joints[foot as usize].w_axis.truncate());
        let stood = feet(&figures);
        let (mut off, mut near, mut down, mut toward, mut slip) = (0.0f32, 9.0f32, -9.0f32, -9.0f32, 0.0f32);
        let (mut cuff, mut cut) = (9.0f32, [0; 2]);
        for frame in 0..1500 {
            figures.step(&GROUND, &wish, DT);
            let Some(Shown { root, .. }) = figures.people[0].shown else { continue };
            let anim = &figures.people[0].vis.anim;
            for (now, then) in hold(anim).iter().zip(&in_match) {
                off = off.max(now.distance(*then));
            }
            for (now, then) in feet(&figures).iter().zip(&stood) {
                slip = slip.max(now.distance(*then));
            }
            let barrel = (root * anim.weapon_xform()).transform_vector3(Vec3::NEG_Z).normalize();
            (down, toward) = (down.max(barrel.y), toward.max(barrel.dot(viewer)));
            if frame % 100 == 0 {
                let gun: Vec<Face> = faces.iter().map(|face| face.map(|p| anim.weapon_xform().transform_point3(p))).collect();
                let body = meets(&worn(&coat, &anim.palette, &|joint| !on_arm(joint)), &gun);
                let sleeves = meets(&worn(&coat, &anim.palette, &|joint| arms.contains(&joint)), &gun);
                (near, cuff) = (near.min(body.0), cuff.min(sleeves.0));
                cut = [cut[0].max(body.1), cut[1].max(sleeves.1)];
            }
        }
        println!(
            "rifle, outfit {outfit}: hands {:.1} mm off, {:.0} mm from the clothes, {:.0} from the sleeves, through them with {cut:?} faces, barrel {down:.2}, to the viewer {toward:.2}, feet {:.1} mm",
            off * 1000.0,
            near * 1000.0,
            cuff * 1000.0,
            slip * 1000.0
        );
        assert!(off < 0.003 && near > 0.012 && cut == [0, 0] && down < -0.35 && toward < 0.5 && slip < 0.003);
    }
}

/// Rifle to pickaxe when the pickaxes are opened, and back: no hand is ever thrown about.
#[test]
fn he_changes_between_rifle_and_pickaxe() {
    let none = guests(0);
    let mut figures = armed(ItemKind::AssaultRifle);
    let play = wish(&none, Vec2::ZERO, 1.5);
    let tools = Wish { page: LobbyPage::Locker, part: LockerPart::Pickaxe, ..wish(&none, Vec2::ZERO, 1.5) };
    for _ in 0..200 {
        figures.step(&GROUND, &play, DT);
    }
    for (wish, tool) in [(&tools, ItemKind::Pickaxe), (&play, ItemKind::AssaultRifle)] {
        let hands = |figures: &Figures| [J::HandL, J::HandR].map(|hand| figures.people[0].vis.anim.joints[hand as usize].w_axis.truncate());
        let (mut was, mut fast) = (hands(&figures), 0.0f32);
        for _ in 0..240 {
            figures.step(&GROUND, wish, DT);
            let now = hands(&figures);
            // his own blow is as fast as in the match
            if !figures.people[0].striking.is_some_and(|t| t > READY) {
                fast = now.iter().zip(&was).fold(fast, |fast, (now, was)| fast.max(now.distance(*was) / DT));
            }
            was = now;
        }
        println!("change to {tool:?}: hands at most {fast:.1} m/s");
        assert!(figures.people[0].tool == Some(tool) && fast < 6.0);
    }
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
            let sides = [("a", vec3(-0.3, 0.1, -2.6)), ("b", vec3(2.6, 0.1, -0.3)), ("c", vec3(0.5, 0.5, 2.6))];
            for (side, from) in sides {
                let target = shown.root.transform_point3(Vec3::Y * 1.0);
                let eye = target + shown.root.transform_vector3(from);
                let size = (420, 560);
                let fov_deg = 42.0;
                let shot = pal_preview::Shot { eye, target, fov_deg, size, ground: false, transparent: false };
                let path = format!("../../shots/pal_app/hall_near_{index}{side}.png");
                pal_preview::render(&models(&figures, &reg), &shot).save_png(&path).unwrap();
            }
        }
    }
    // the player with a rifle: the picture, and near from three sides
    let (mut figures, all) = (armed(ItemKind::AssaultRifle), guests(3));
    for _ in 0..200 {
        figures.step(&GROUND, &wish(&all, Vec2::ZERO, 1.54), DT);
    }
    picture(&figures, &reg, &wish(&all, Vec2::ZERO, 1.54), (1232, 800), "rifle_four");
    if let Some(shown) = figures.people[0].shown {
        // the right hand: is the finger outside the guard, does the stock clear the cuff
        let grip = shown.root * figures.people[0].vis.anim.weapon_xform();
        for (side, from) in [("right", vec3(0.35, 0.02, -0.08)), ("stock", vec3(0.10, 0.36, 0.20)), ("cuff", vec3(0.30, -0.10, 0.30))] {
            let target = grip.transform_point3(vec3(0.0, 0.02, if side == "right" { 0.0 } else { 0.12 }));
            let eye = target + grip.transform_vector3(from) * 1.3;
            let shot = pal_preview::Shot { eye, target, fov_deg: 38.0, size: (560, 560), ground: false, transparent: false };
            pal_preview::render(&models(&figures, &reg), &shot).save_png(&format!("../../shots/pal_app/hall_grip_{side}.png")).unwrap();
        }
        for (side, from) in [("a", vec3(0.3, 0.1, -2.1)), ("b", vec3(2.0, 0.1, -0.9)), ("c", vec3(-2.0, 0.1, -0.9))] {
            let target = shown.root.transform_point3(Vec3::Y * 1.05);
            let eye = target + shown.root.transform_vector3(from);
            let shot = pal_preview::Shot { eye, target, fov_deg: 38.0, size: (560, 560), ground: false, transparent: false };
            let path = format!("../../shots/pal_app/hall_rifle_{side}.png");
            pal_preview::render(&models(&figures, &reg), &shot).save_png(&path).unwrap();
        }
    }
    let (mut figures, one) = (Figures::new(0.0), guests(1));
    for n in 0..90 {
        figures.step(&GROUND, &wish(&one, Vec2::ZERO, 1.54), DT);
        if n % 8 == 5 {
            picture(&figures, &reg, &wish(&one, Vec2::ZERO, 1.54), (616, 400), &format!("join_{n:02}"));
        }
    }
    // the pickaxe is shown
    let (mut figures, none) = (Figures::new(0.0), guests(0));
    for n in 0..120 {
        let part = if n < 20 { LockerPart::Outfit } else { LockerPart::Pickaxe };
        let wish = Wish { page: LobbyPage::Locker, part, ..wish(&none, Vec2::ZERO, 1.54) };
        figures.step(&GROUND, &wish, DT);
        if n % 9 == 4 {
            picture(&figures, &reg, &wish, (616, 400), &format!("tool_{n:03}"));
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

#[path = "figures_tools_tests.rs"]
mod tools;
