//! What the player holds in the lobby: the rifle hides nobody, tools are put away quietly, and in the Locker his
//! hands are empty beside the clothes.
use super::*;

/// The fastest a hand may move when he puts something away or takes it up (m/s).
const QUIET: f32 = 5.0;
/// The most both feet may leave the disc together when he comes to stand again (m).
const LIFT: f32 = 0.02;
/// So many pixels of a pickaxe may still be seen when it goes; in his hands it covers about 2900 (see `bare`).
const HIDDEN: usize = 400;

/// How many pixels show the player's tool.
fn bare(figures: &mut Figures, reg: &MeshRegistry, wish: &Wish) -> usize {
    let with = seen(figures, reg, wish, (640, 416));
    let tool = figures.people[0].tool.take();
    let without = seen(figures, reg, wish, (640, 416));
    figures.people[0].tool = tool;
    with.px.iter().zip(&without.px).filter(|(a, b)| a != b).count()
}

fn hands(figures: &Figures) -> [Vec3; 2] {
    [J::HandL, J::HandR].map(|hand| figures.people[0].vis.anim.joints[hand as usize].w_axis.truncate())
}

/// Rows into which the picture is cut to see who covers whom, at 1664 pixels of height.
const ROWS: usize = 64;

/// How far somebody reaches to the left and to the right in every row of the picture, in pixels; his tool counts.
fn outline(figures: &Figures, reg: &MeshRegistry, index: usize, camera: &Camera, size: Vec2) -> [Vec2; ROWS] {
    let mut rows = [vec2(f32::MAX, f32::MIN); ROWS];
    let person = &figures.people[index];
    let Some(Shown { outfit, root, .. }) = person.shown else { return rows };
    let mesh = |name: &str| reg.get(name).map(|id| reg.asset(id).lods[0].clone());
    let tool = person.tool.and_then(|item| mesh(item.mesh_name()));
    let tool = tool.map(|tool| tool.transform(root * person.vis.anim.weapon_xform()));
    let body = mesh(&format!("outfit/{outfit}")).map(|body| skin(&body, &person.vis.anim.palette, root));
    for vertex in body.into_iter().chain(tool).flat_map(|mesh| mesh.verts) {
        let Some(at) = camera.project(vertex.p(), size) else { continue };
        let row = &mut rows[((at.y / size.y * ROWS as f32) as usize).min(ROWS - 1)];
        *row = vec2(row.x.min(at.x), row.y.max(at.x));
    }
    rows
}

/// Free picture to the friend on the left and on the right of the player where they are nearest, in pixels at 2560 x 1664.
fn beside(figures: &Figures, reg: &MeshRegistry, wish: &Wish) -> [f32; 2] {
    let camera = Lens::default().shot(&GROUND, wish, DT);
    let size = vec2(1664.0 * wish.aspect, 1664.0);
    let [own, left, right] = [0, 1, 2].map(|index| outline(figures, reg, index, &camera, size));
    let least = |a: &[Vec2; ROWS], b: &[Vec2; ROWS]| {
        let rows = a.iter().zip(b).filter(|(a, b)| a.y > a.x && b.y > b.x);
        rows.fold(f32::MAX, |least, (a, b)| least.min(b.x - a.y))
    };
    [least(&left, &own), least(&own, &right)]
}

/// Over half a minute of standing, in every outfit: the rifle covers nobody beside him.
#[test]
#[ignore]
fn the_rifle_covers_no_friend() {
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_gear::register(&mut reg);
    let mut worst = [f32::MAX; 2];
    for outfit in 0..pal_character::OUTFITS_READY as u8 {
        for tool in [ItemKind::Pickaxe, ItemKind::AssaultRifle] {
            let (mut figures, all) = (armed(tool), guests(3));
            let wish = Wish { outfit, ..wish(&all, Vec2::ZERO, 1.54) };
            let mut least = [f32::MAX; 2];
            for frame in 0..1800 {
                figures.step(&GROUND, &wish, DT);
                if frame > 120 && frame % 60 == 0 {
                    let gaps = beside(&figures, &reg, &wish);
                    least = [least[0].min(gaps[0]), least[1].min(gaps[1])];
                }
            }
            println!("beside, outfit {outfit}, {tool:?}: at least {least:.0?} pixels to the left and right");
            if tool.is_gun() {
                worst = [worst[0].min(least[0]), worst[1].min(least[1])];
            }
        }
    }
    // when both lean the same way his shoulder stands before a sleeve of the friend on the left: that is not the rifle
    assert!(worst[0] > -40.0 && worst[1] > 8.0, "a friend is covered: {worst:?} pixels");
}

/// Through the Locker and home, also away from the pickaxes in the middle of the blow: no hand is thrown about,
/// and a pickaxe goes only when next to nothing of it is to be seen.
#[test]
fn he_puts_his_tool_away_before_his_hands_are_empty() {
    let none = guests(0);
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_gear::register(&mut reg);
    let locker = |part| Wish { page: LobbyPage::Locker, part, ..wish(&none, Vec2::ZERO, 1.5) };
    let home = || wish(&none, Vec2::ZERO, 1.5);
    use LockerPart::{Back, Outfit, Pickaxe};
    for own in [ItemKind::Pickaxe, ItemKind::AssaultRifle] {
        for blow in [2.6f32, 0.2, 0.5, 0.7, 1.0, 1.5] {
            let mut figures = armed(own);
            let way = [
                (home(), 3.0),
                (locker(Outfit), 2.0),
                (locker(Back), 1.0),
                (locker(Pickaxe), blow),
                (locker(Outfit), 4.0),
                (locker(Pickaxe), blow),
                (locker(Back), 4.0),
                (home(), 2.0),
            ];
            let (mut fast, mut open, mut was) = ((0.0f32, 0), [0usize; 2], hands(&figures));
            let (mut stood, mut lifted) = (0.0f32, (0.0f32, 0));
            for (leg, (wish, seconds)) in way.iter().enumerate() {
                for frame in 0..(seconds / DT) as usize {
                    let held = figures.people[0].tool;
                    let leaves = held == Some(ItemKind::Pickaxe) && wish.page == LobbyPage::Locker && wish.part != Pickaxe;
                    let last = figures.people[0].stowing.is_some_and(|t| t > STOWING - 1.5 * DT);
                    if leaves && (frame == 0 || last) {
                        open[last as usize] = open[last as usize].max(bare(&mut figures, &reg, wish));
                    }
                    figures.step(&GROUND, wish, DT);
                    let (own, now) = (&figures.people[0], hands(&figures));
                    // one foot is always on the disc, also when he takes a step
                    let foot = [J::FootL, J::FootR].map(|j| own.vis.anim.joints[j as usize].w_axis.y);
                    let foot = foot[0].min(foot[1]);
                    if leg == 0 {
                        stood = foot;
                    } else if foot - stood > lifted.0 {
                        lifted = (foot - stood, leg);
                    }
                    // the blow and the way home from it are the match's
                    if leg > 0 && own.striking.is_none_or(|t| t < READY) {
                        let most = now.iter().zip(&was).fold(0.0f32, |most, (now, was)| most.max(now.distance(*was) / DT));
                        fast = if most > fast.0 { (most, leg) } else { fast };
                    }
                    if held == Some(ItemKind::Pickaxe) && own.tool.is_none() {
                        assert!(own.striking.is_none(), "not out of a blow");
                    }
                    was = now;
                }
                let holds = match wish.page {
                    LobbyPage::Locker => Some(ItemKind::Pickaxe).filter(|_| wish.part == Pickaxe),
                    _ => Some(own),
                };
                assert_eq!(figures.people[0].tool, holds, "{:?} {:?}", wish.page, wish.part);
            }
            println!("away: {own:?}, {blow} s of pickaxe: hands at most {:.1} m/s (step {}), {open:?} pixels of it at first and at last, feet up {:.0} mm (step {})", fast.0, fast.1, lifted.0 * 1000.0, lifted.1);
            assert!(fast.0 < QUIET && open[1] < HIDDEN && lifted.0 < LIFT);
        }
    }
}

/// With the fist on his hip: the hand lies on the clothes, not in them, on either leg.
#[test]
fn the_fist_rests_on_the_hip() {
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    let mut deep = 0.0f32;
    let none = guests(0);
    for outfit in 0..pal_character::OUTFITS_READY as u8 {
        let mesh = reg.asset(reg.get(&format!("outfit/{outfit}")).expect("clothes")).lods[0].clone();
        let mut figures = armed(ItemKind::Pickaxe);
        let wish = Wish { page: LobbyPage::Locker, outfit, ..wish(&none, Vec2::ZERO, 1.5) };
        let (mut cut, mut whole) = (0, 0);
        for frame in 0..1500 {
            figures.step(&GROUND, &wish, DT);
            if frame > 200 && frame % 100 == 0 {
                let within = |mut joint: usize, of: J| {
                    while joint != 0 && joint != of as usize {
                        joint = pal_core::skeleton::JOINTS[joint].1 as usize;
                    }
                    joint != 0
                };
                let palette = &figures.people[0].vis.anim.palette;
                let hand = worn(&mesh, palette, &|joint| within(joint, J::HandR));
                let coat = worn(&mesh, palette, &|joint| !within(joint, J::ForeArmR) && !within(joint, J::ForeArmL));
                whole = hand.len();
                cut = cut.max(meets(&coat, &hand).1);
            }
        }
        println!("hip, outfit {outfit}: {cut} of {whole} faces of the hand pass through the clothes");
        deep = deep.max(cut as f32 / whole.max(1) as f32);
    }
    assert!(deep < 0.05, "a fist is in the coat");
}

/// How it looks when he puts the pickaxe or the rifle away and takes it up: `shots/pal_app/hall_strip_*.png`, a picture every
/// 0.12 s from the first frame of the new page.
#[test]
#[ignore]
fn strips() {
    const SIZE: (u32, u32) = (230, 360);
    let mut reg = MeshRegistry::new();
    pal_character::register(&mut reg);
    pal_gear::register(&mut reg);
    let none = guests(0);
    use LockerPart::{Back, Outfit, Pickaxe};
    use LobbyPage::{Locker, Play};
    let ways = [
        ("pickaxe_outfit", ItemKind::Pickaxe, (Locker, Pickaxe), 3.0, (Locker, Outfit)),
        ("blow_outfit", ItemKind::Pickaxe, (Locker, Pickaxe), 0.55, (Locker, Outfit)),
        ("pickaxe_back", ItemKind::Pickaxe, (Locker, Pickaxe), 3.0, (Locker, Back)),
        ("early_outfit", ItemKind::Pickaxe, (Locker, Pickaxe), 0.2, (Locker, Outfit)),
        ("outfit_back", ItemKind::Pickaxe, (Locker, Outfit), 3.0, (Locker, Back)),
        ("back_pickaxe", ItemKind::Pickaxe, (Locker, Back), 3.0, (Locker, Pickaxe)),
        ("rifle_away", ItemKind::AssaultRifle, (Play, Outfit), 3.0, (Locker, Outfit)),
        ("rifle_taken", ItemKind::AssaultRifle, (Locker, Outfit), 3.0, (Play, Outfit)),
    ];
    for outfit in [0, 2] {
        for (name, own, from, seconds, to) in ways {
            let page = |(page, part)| Wish { page, part, outfit, ..wish(&none, Vec2::ZERO, 1.5) };
            let mut figures = armed(own);
            let before = if from.1 == Pickaxe { (Locker, Outfit) } else { from };
            (0..180).for_each(|_| figures.step(&GROUND, &page(before), DT));
            (0..(seconds / DT) as usize).for_each(|_| figures.step(&GROUND, &page(from), DT));
            let mut strip = Image::new(SIZE.0 * 9, SIZE.1 * 2);
            for n in 0..18 {
                (0..7).for_each(|_| figures.step(&GROUND, &page(to), DT));
                let target = GROUND.at(0.0, 0.0, 1.0);
                let shot = Lens::default().shot(&GROUND, &page(to), DT);
                let eye = target + (shot.pos - target).normalize() * 4.4;
                let shot = pal_preview::Shot { eye, target, fov_deg: 30.0, size: SIZE, ground: false, transparent: false };
                let picture = pal_preview::render(&models(&figures, &reg), &shot);
                strip.blit(&picture, n % 9 * SIZE.0, n / 9 * SIZE.1);
            }
            strip.save_png(&format!("../../shots/pal_app/hall_strip_{name}_{outfit}.png")).unwrap();
        }
    }
}
