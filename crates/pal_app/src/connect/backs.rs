//! Back pieces: which there are, over which outfits they fit, and how they sit on the back.
//! A new one is a line in [`BACKS`], with moving parts if `pal_gear::backs` has the mesh, and its words in `connect::lobby::goods`.
use super::wardrobe::Piece;
use pal_character::{ward_back::mesh_name, BackRoom};
use pal_core::{glam::*, scene::*, MeshId, MeshRegistry, Wear};
use pal_gear::backs::{self, Back, Carry};
use pal_gear::wear::gauge;
use pal_sim::Actor;

/// `Wear::back` counts from 1 in this list; 0 is an empty back.
pub const BACKS: &[Piece] = &[
    Piece { key: "pack_a", mesh: "gear/backpack_a", way: 0 },
    Piece { key: "pack_b", mesh: "gear/backpack_b", way: 0 },
    Piece { key: "pack_c", mesh: "gear/backpack_c", way: 0 },
    Piece { key: "water_gauge", mesh: GAUGE, way: 0 },
    Piece { key: "bird_box", mesh: "gear/back_birdbox", way: 0 },
    Piece { key: "storm_lantern", mesh: "gear/back_lantern", way: 0 },
    Piece { key: "plate_camera", mesh: "gear/back_platecam", way: 0 },
    Piece { key: "bundled_kite", mesh: "gear/back_boxkite", way: 0 },
];
const GAUGE: &str = "gear/backpack_gauge";
/// Metres a second of a sprint, for how much a hanging thing swings, and from where on he counts as moving.
const SPRINT: f32 = 6.5;
const MOVES: f32 = 0.3;
/// Depth of each piece against its mesh. Those that are not here are drawn as they are. Nobody may stand out more than 32 cm behind (docs/PLAY.md, "Silhouette").
const DEPTH: &[f32] = &[0.75, 0.81, 0.68];
/// Where a piece sits in the space of the chest joint.
const SEAT: Vec3 = Vec3::new(0.0, 0.05, 0.14);

/// May a back piece be worn over this outfit? Not where the back belongs to its own shape, like the boom of Davit.
pub fn fits(outfit: u8) -> bool {
    mesh_name(drawn(outfit)).is_some()
}

/// Number of the outfit that is drawn for a stored number.
fn drawn(outfit: u8) -> usize {
    outfit as usize % pal_character::OUTFITS_READY
}

/// Matrix of a piece in the space of the chest joint.
pub fn seat(piece: usize) -> Mat4 {
    let depth = DEPTH.get(piece).copied().unwrap_or(1.0);
    Mat4::from_translation(SEAT) * Mat4::from_scale(vec3(1.0, 1.0, depth))
}

/// What replaces an outfit's own back: its body without the gear there, and the piece on it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Worn {
    pub body: MeshId,
    /// Place in [`BACKS`]; None: an empty back.
    pub piece: Option<usize>,
}

/// What only the wearer on screen shows of his piece, kept from picture to picture.
#[derive(Clone, Copy)]
pub struct Own {
    shield: f32,
    carry: Carry,
}

impl Own {
    pub fn next(before: Option<Own>, actor: &Actor, dt: f32) -> Own {
        let was = before.map_or(Carry::REST, |own| own.carry);
        let speed = actor.mv.vel.length();
        let still = Carry::still_after(was.still, speed > MOVES, dt);
        let carry = Carry { time: was.time + dt, speed: (speed / SPRINT).min(1.0), still, ..Carry::REST };
        Own { shield: actor.shield / 100.0, carry }
    }
}

/// Meshes of all back pieces, looked up once. A missing one is not drawn.
pub struct Backs {
    pieces: Vec<Option<MeshId>>,
    /// The stiff parts of those that have some, for the wearer on screen.
    parts: Vec<Option<(&'static Back, Vec<MeshId>)>>,
    liquid: Option<MeshId>,
    /// How much room each takes on his back.
    rooms: Vec<Option<BackRoom>>,
    /// By outfit: the body without the gear on its own back.
    bodies: Vec<Option<MeshId>>,
}

impl Backs {
    pub fn new(reg: &MeshRegistry) -> Backs {
        let find = |piece: &Piece| {
            let id = reg.get(piece.mesh);
            if id.is_none() {
                crate::warn!("assets", "missing mesh {}", piece.mesh);
            }
            id
        };
        let bodies = (0..pal_character::OUTFITS_READY).map(|outfit| reg.get(&mesh_name(outfit)?)).collect();
        let parts = |piece: &Piece| {
            let design = backs::find(piece.mesh)?;
            let meshes: Option<Vec<MeshId>> = design.pieces.iter().map(|mesh| reg.get(mesh)).collect();
            Some((design, meshes?))
        };
        let room = |(n, piece): (usize, &Piece)| {
            let (mesh, seat) = (reg.asset(reg.get(piece.mesh)?), seat(n));
            Some(BackRoom { min: seat.transform_point3(mesh.min), max: seat.transform_point3(mesh.max) })
        };
        Backs {
            rooms: BACKS.iter().enumerate().map(room).collect(),
            pieces: BACKS.iter().map(find).collect(),
            parts: BACKS.iter().map(parts).collect(),
            liquid: reg.get("gear/backpack_gauge_liquid"),
            bodies,
        }
    }

    /// None: he wears what comes with the outfit, and is drawn as always.
    pub fn worn(&self, outfit: u8, wear: &Wear) -> Option<Worn> {
        let number = wear.back? as usize;
        let body = self.bodies.get(drawn(outfit)).copied().flatten()?;
        Some(Worn { body, piece: number.checked_sub(1).filter(|piece| *piece < BACKS.len()) })
    }

    /// The room his arms must leave it. None: an empty back, or what belongs to the outfit.
    pub fn room(&self, outfit: u8, wear: &Wear) -> Option<BackRoom> {
        self.rooms.get(self.worn(outfit, wear)?.piece?).copied().flatten()
    }

    /// The mesh on his back, for `closet`.
    pub fn mesh(&self, outfit: u8, wear: &Wear) -> Option<MeshId> {
        self.pieces.get(self.worn(outfit, wear)?.piece?).copied().flatten()
    }

    /// Draws a piece at `place` (`before`: last frame). `fx` as for the body. `own` only for the one on screen: everybody
    /// else's things hang still, and their water gauges show two thirds, so that nobody can read an enemy's shield.
    pub fn draw(&self, piece: usize, place: Mat4, before: Mat4, fx: Vec4, own: Option<&Own>, out: &mut FrameScene) {
        let mut add = |mesh: Option<MeshId>, now: Mat4, was: Mat4| {
            let Some(mesh) = mesh else { return };
            let mut instance = Instance::new(now);
            instance.prev = was;
            (instance.fx.x, instance.fx.z) = (fx.x, fx.z);
            out.instances.push((mesh, instance));
        };
        match own.zip(self.parts.get(piece).and_then(Option::as_ref)) {
            Some((own, (design, meshes))) => {
                let up = place.transpose().transform_vector3(Vec3::Y);
                for (part, mesh) in meshes.iter().enumerate() {
                    let pose = design.at(part, &Carry { up, ..own.carry });
                    add(Some(*mesh), place * pose, before * pose);
                }
            }
            None => add(self.pieces.get(piece).copied().flatten(), place, before),
        }
        let level = own.map_or(gauge::NEUTRAL, |own| own.shield);
        if BACKS.get(piece).is_some_and(|piece| piece.mesh == GAUGE) && level > 0.005 {
            let water = |place: Mat4| place * gauge::liquid(level, level_slope(place));
            add(self.liquid, water(place), water(before));
        }
    }
}

/// Slope of a level surface in the space of `place`: the liquid stays level while the back leans, that is why it
/// sloshes when he runs.
fn level_slope(place: Mat4) -> Vec2 {
    let up = place.transpose().transform_vector3(Vec3::Y);
    let flat = up.y.max(0.2);
    vec2(-up.x / flat, -up.z / flat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_replaces_the_back_only_where_it_fits() {
        let body = MeshId(7);
        let backs = Backs { pieces: vec![None; BACKS.len()], parts: Vec::new(), rooms: Vec::new(), liquid: None, bodies: vec![Some(body), None] };
        let wear = |back| Wear { back, ..Default::default() };
        assert_eq!(backs.worn(0, &wear(None)), None);
        assert_eq!(backs.worn(0, &wear(Some(0))), Some(Worn { body, piece: None }));
        assert_eq!(backs.worn(0, &wear(Some(4))), Some(Worn { body, piece: Some(3) }));
        // a number from a newer game, and an outfit that keeps its own back
        assert_eq!(backs.worn(0, &wear(Some(200))), Some(Worn { body, piece: None }));
        assert_eq!(backs.worn(1, &wear(Some(4))), None);
    }

    #[test]
    fn every_design_can_be_worn_and_only_the_wearer_sees_it_move() {
        let first = BACKS.len() - backs::ALL.len();
        let mut reg = MeshRegistry::new();
        for (piece, design) in BACKS[first..].iter().zip(backs::ALL) {
            assert_eq!(piece.mesh, design.whole);
            for mesh in design.pieces.iter().chain([&design.whole]) {
                reg.add_lods(mesh, vec![(Default::default(), 10.0)], Vec::new());
            }
        }
        let all = Backs::new(&reg);
        let drawn = |piece: usize, own: Option<&Own>| {
            let mut out = FrameScene::default();
            all.draw(piece, Mat4::IDENTITY, Mat4::IDENTITY, Vec4::X, own, &mut out);
            out.instances.iter().map(|(mesh, _)| *mesh).collect::<Vec<_>>()
        };
        let own = Own { shield: 1.0, carry: Carry::REST };
        for (place, design) in backs::ALL.iter().enumerate() {
            assert_eq!(drawn(first + place, None), [reg.id(design.whole)]);
            assert_eq!(drawn(first + place, Some(&own)), design.pieces.iter().map(|mesh| reg.id(mesh)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn the_water_stays_level_when_the_back_leans() {
        let lean = Mat4::from_rotation_x(0.3) * Mat4::from_rotation_z(-0.2);
        let slope = level_slope(lean);
        for way in [Vec2::X, Vec2::Y] {
            let along = lean.transform_vector3(vec3(way.x, slope.dot(way), way.y));
            assert!(along.y.abs() < 1e-5, "{along}");
        }
        assert_eq!(level_slope(Mat4::from_translation(Vec3::ONE)), Vec2::ZERO);
    }

    /// In a run and in the sprint, for every piece there is: forearm and hand of the free left arm stay outside the piece's box.
    #[test]
    fn the_free_arm_clears_every_piece() {
        use pal_character::Animator;
        use pal_core::{game::{AnimInput, Hold}, skeleton::J};
        let mut reg = MeshRegistry::new();
        pal_gear::register(&mut reg);
        let backs = Backs::new(&reg);
        let mut bad = Vec::new();
        for (room, piece) in backs.rooms.iter().zip(BACKS.iter()) {
            let Some(room) = room else { panic!("{} has no mesh", piece.mesh) };
            for (speed, sprint) in [(5.6, false), (7.8, true)] {
                let input = AnimInput { hold: Hold::Pickaxe, vel_local: vec3(0.0, 0.0, speed), sprint, grounded: true, ..Default::default() };
                let mut near = f32::MAX;
                let mut anim = Animator::new();
                anim.set_back(Some(*room));
                for frame in 0..170 {
                    anim.update(&input, 1.0 / 60.0, 0, &|_, _| 0.0);
                    if frame < 90 {
                        continue;
                    }
                    let to_chest = anim.joints[J::Chest as usize].inverse();
                    let at = |joint: J| to_chest.transform_point3(anim.joints[joint as usize].w_axis.truncate());
                    let (elbow, hand) = (at(J::ForeArmL), at(J::HandL));
                    for n in 0..=6 {
                        let p = elbow.lerp(hand, n as f32 / 6.0);
                        near = near.min(p.distance(p.clamp(room.min, room.max)));
                    }
                }
                println!("{:28} {:?} to {:?}, sprint {sprint}: {:.1} cm", piece.mesh, room.min, room.max, near * 100.0);
                if near < 0.03 {
                    bad.push(format!("{} sprint {sprint}: {:.1} cm", piece.mesh, near * 100.0));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
