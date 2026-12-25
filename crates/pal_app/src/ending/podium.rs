//! Where the winners stand for their picture.
//!
//! The last hit may land in a box of planks, in a cellar, in a lake or in the air, with the team spread over half the island. None of that is a
//! picture. So the winners are brought together: side by side on dry, level ground under the open sky, as near as possible to where they won, with
//! land and sky behind them and nothing in front.
//!
//! [`Hunt`] looks for that place, a slice per frame. It begins with the last hit, while time still runs slowly.
use super::{Crown, Leaves, Stand, PARTS};
use pal_core::{phys::PhysWorld, *};

/// Off switch: with `false` the winner is photographed where he stands, as before.
pub(super) const TOGETHER: bool = true;
/// Metres from one winner to the next.
const APART: f32 = 1.05;
/// Who is the hero of the picture stands in front, the others half a step behind each other.
const BEHIND: f32 = 0.35;
/// Metres from the middle of the row to the camera, by the number of winners.
const AWAY: [f32; 4] = [3.3, 3.8, 4.3, 4.8];
/// Heights of the camera above their feet: eye to eye, or a little from above.
const HEIGHTS: [f32; 2] = [1.15, 1.9];
/// Directions tried at every spot.
const ROUND: usize = 16;
/// Distances of the spots from the place of the last hit.
const RINGS: [f32; 14] = [0.0, 2.5, 5.0, 8.0, 12.0, 17.0, 23.0, 30.0, 38.0, 48.0, 60.0, 75.0, 95.0, 120.0];
/// The row stands on a floor this level.
const STEP: f32 = 0.28;
/// How far the land behind them should reach.
const VIEW: f32 = 45.0;
/// A spot this much farther away must have a picture better by one tenth of the scale.
const WALK: f32 = 0.004;

/// The picture: who stands where, and the camera.
#[derive(Clone, Debug)]
pub(super) struct Podium {
    /// Feet, from left to right in the picture.
    pub places: Vec<Vec3>,
    pub middle: Vec3,
    pub eye: Vec3,
}

pub(super) struct Hunt {
    team: usize,
    start: Vec3,
    spots: Vec<Vec2>,
    /// The next spot, and the next direction at it.
    at: (usize, usize),
    /// Crowns near the spot being looked at.
    near: Vec<Crown>,
    best: Option<(f32, Podium)>,
    pub slowest: f32,
}

/// Which place in a row of this many is the hero's.
pub(super) fn hero(team: usize) -> usize {
    team / 2
}

impl Hunt {
    pub fn new(start: Vec3, team: usize) -> Hunt {
        let mut spots = vec![];
        for (ring, far) in RINGS.into_iter().enumerate() {
            let count = if far == 0.0 { 1 } else { 6 + ring };
            for i in 0..count {
                let turn = (i as f32 + ring as f32 * 0.4) / count as f32 * std::f32::consts::TAU;
                spots.push(vec2(start.x, start.z) + Vec2::from_angle(turn) * far);
            }
        }
        Hunt { team: team.clamp(1, AWAY.len()), start, spots, at: (0, 0), near: vec![], best: None, slowest: 0.0 }
    }

    /// Look for at most `ms` milliseconds. True when there is nothing better to be found; then ask [`Hunt::best`].
    pub fn step(&mut self, phys: &PhysWorld, leaves: &Leaves, water: &[WaterBody], ms: f32) -> bool {
        let clock = std::time::Instant::now();
        let spent = || clock.elapsed().as_secs_f32() * 1e3;
        while let Some(&spot) = self.spots.get(self.at.0) {
            let walk = spot.distance(vec2(self.start.x, self.start.z)) * WALK;
            if self.best.as_ref().is_some_and(|(cost, _)| *cost <= walk) {
                break;
            }
            if spent() > ms {
                self.slowest = self.slowest.max(spent());
                return false;
            }
            let feet = level(phys, water, spot, self.team);
            if let (Some(feet), true) = (feet, self.at.1 == 0) {
                self.near = crowns(leaves, feet);
            }
            if let (Some(feet), true) = (feet, self.at.1 < ROUND) {
                self.look(phys, leaves, water, feet, self.at.1 as f32 / ROUND as f32 * std::f32::consts::TAU, walk);
                self.at.1 += 1;
            } else {
                self.at = (self.at.0 + 1, 0);
            }
        }
        self.slowest = self.slowest.max(spent());
        true
    }

    pub fn best(self) -> Option<Podium> {
        self.best.map(|(_, podium)| podium)
    }

    /// One direction at one spot: is it a picture, and a better one than the best so far?
    fn look(&mut self, phys: &PhysWorld, leaves: &Leaves, water: &[WaterBody], feet: Vec3, turn: f32, walk: f32) {
        let toward = vec3(turn.sin(), 0.0, turn.cos());
        // seen from the camera, the first place is on the left
        let side = toward.cross(Vec3::Y);
        let away = AWAY[self.team - 1];
        let sun = crate::scene::SUN.with_y(0.0).normalize_or_zero();
        // the sun over the camera's shoulder: light on their faces, shadow on one side of them
        let up = (feet.y - self.start.y).abs() * 0.02;
        let cost = walk + up + (toward.dot(sun) - 0.3).abs() * 0.45;
        if self.best.as_ref().is_some_and(|(best, _)| *best <= cost) {
            return;
        }
        let mut places = vec![];
        for i in 0..self.team {
            let out = i as f32 - (self.team as f32 - 1.0) * 0.5;
            let back = i.abs_diff(hero(self.team)) as f32 * BEHIND;
            let xz = feet - side * out * APART - toward * back;
            let Some(place) = dry(phys, water, vec2(xz.x, xz.z)).filter(|p| (p.y - feet.y).abs() < STEP) else { return };
            if self.near.iter().any(|c| c.holds(place + Vec3::Y * 1.5) || c.holds(place + Vec3::Y * 0.7)) {
                return;
            }
            places.push(place);
        }
        for height in HEIGHTS {
            let eye = feet + toward * away + Vec3::Y * height;
            let Some(framing) = self.framing(phys, feet, eye) else { continue };
            let cost = cost + framing + (height - HEIGHTS[0]) * 0.12;
            if self.best.as_ref().is_some_and(|(best, _)| *best <= cost) || !self.free(phys, leaves, &places, eye) {
                continue;
            }
            self.best = Some((cost, Podium { places: places.clone(), middle: feet, eye }));
        }
    }

    /// 0 = open land and sky behind them, 1 = a wall. None: something stands between the camera and the edges of the row.
    fn framing(&self, phys: &PhysWorld, feet: Vec3, eye: Vec3) -> Option<f32> {
        let ahead = (feet - eye).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let right = ahead.cross(Vec3::Y);
        let away = AWAY[self.team - 1];
        let mut closed = 0.0;
        for i in -4..=4 {
            let to = ahead + right * i as f32 * 0.19;
            for lift in [0.0f32, 0.16] {
                let dir = (to + Vec3::Y * lift).normalize();
                let far = phys.raycast(eye, dir, VIEW, |_| false).map_or(VIEW, |hit| hit.t);
                if far < away + 0.8 && lift == 0.0 {
                    return None;
                }
                closed += 1.0 - far / VIEW;
            }
            let end = eye + to.normalize() * (away + 0.5);
            if self.near.iter().any(|c| c.blocks(eye, end)) {
                return None;
            }
        }
        Some(closed / 18.0)
    }

    /// Is every winner seen from head to foot?
    fn free(&self, phys: &PhysWorld, leaves: &Leaves, places: &[Vec3], eye: Vec3) -> bool {
        let loose = leaves.sheer(places[0]);
        places.iter().all(|feet| {
            Stand::solid_free(phys, *feet, eye) == PARTS.len()
                && !Stand::parts(*feet, eye).any(|part| loose.blocks(part, eye))
                && !Stand::figure(*feet, eye).any(|part| self.near.iter().any(|c| c.blocks(part, eye)) || !phys.line_clear(part, eye, |_| false))
        })
    }
}

/// Crowns, bushes and reeds that could stand in a picture taken here.
fn crowns(leaves: &Leaves, feet: Vec3) -> Vec<Crown> {
    const REACH: f32 = 16.0;
    let near = |all: &[Crown]| {
        let from = all.partition_point(|c| c.0.x < feet.x - REACH);
        all[from..].iter().take_while(|c| c.0.x < feet.x + REACH).filter(|c| (c.0.z - feet.z).abs() < REACH).copied().collect::<Vec<_>>()
    };
    let mut plants = near(leaves.crowns.as_deref().unwrap_or(&[]));
    plants.extend(near(&leaves.reeds));
    plants
}

/// The surface under the open sky here, unless it is under water.
fn dry(phys: &PhysWorld, water: &[WaterBody], xz: Vec2) -> Option<Vec3> {
    const SKY: f32 = 90.0;
    let ground = phys.ground(xz.x, xz.y);
    let top = phys.raycast(vec3(xz.x, ground + SKY, xz.y), Vec3::NEG_Y, SKY, |_| false).map_or(ground, |hit| hit.pos.y.max(ground));
    let lake = water.iter().any(|w| (xz - w.center).abs().cmplt(w.half).all() && w.level > top - 0.05);
    (top > 0.5 && !lake).then_some(vec3(xz.x, top + 0.01, xz.y))
}

/// Level ground for the whole row, whichever way it will face.
fn level(phys: &PhysWorld, water: &[WaterBody], xz: Vec2, team: usize) -> Option<Vec3> {
    let middle = dry(phys, water, xz)?;
    let reach = 0.4 + (team as f32 - 1.0) * 0.5 * APART;
    let round = (0..6).map(|i| xz + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3) * reach);
    round.into_iter().all(|p| dry(phys, water, p).is_some_and(|q| (q.y - middle.y).abs() < STEP + reach * 0.1)).then_some(middle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::{asset::Shape, math::Rng, phys::{HeightField, Owner}};

    fn plain() -> PhysWorld {
        PhysWorld::new(HeightField::flat(129, 4.0, 5.0))
    }

    fn found(phys: &PhysWorld, water: &[WaterBody], start: Vec3, team: usize) -> Podium {
        let mut hunt = Hunt::new(start, team);
        while !hunt.step(phys, &Leaves { crowns: Some(vec![]), ..Default::default() }, water, 1.5) {}
        hunt.best().expect("a place")
    }

    #[test]
    fn out_of_the_box_and_under_the_sky() {
        let mut phys = plain();
        let start = vec3(0.0, 5.0, 0.0);
        for (at, size) in [
            (vec3(0.0, 2.0, 2.5), vec3(5.0, 4.0, 0.2)),
            (vec3(0.0, 2.0, -2.5), vec3(5.0, 4.0, 0.2)),
            (vec3(2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0)),
            (vec3(-2.5, 2.0, 0.0), vec3(0.2, 4.0, 5.0)),
        ] {
            phys.add(&Shape::boxy(at, size), start, Quat::IDENTITY, 1.0, Owner::Piece(1));
        }
        phys.add(&Shape::boxy(vec3(0.0, 4.0, 0.0), vec3(5.0, 0.2, 5.0)), start, Quat::IDENTITY, 1.0, Owner::Piece(2));
        for team in 1..=4 {
            let podium = found(&phys, &[], start, team);
            assert_eq!(podium.places.len(), team);
            for place in &podium.places {
                assert!(phys.raycast(*place + Vec3::Y * 0.1, Vec3::Y, 60.0, |_| false).is_none(), "under a roof: {podium:?}");
                assert!(phys.line_clear(*place + Vec3::Y * 1.6, podium.eye, |_| false));
            }
            assert!(podium.middle.distance(start) < 25.0, "{podium:?}");
        }
    }

    #[test]
    fn out_of_the_lake_and_down_from_the_sky() {
        let lake = [WaterBody { center: Vec2::ZERO, half: vec2(30.0, 30.0), level: 6.5 }];
        for start in [vec3(0.0, 5.5, 0.0), vec3(4.0, 80.0, 0.0)] {
            let podium = found(&plain(), &lake, start, 4);
            assert!(podium.places.iter().all(|p| p.x.abs().max(p.z.abs()) > 30.0 && (p.y - 5.0).abs() < 0.1), "{podium:?}");
        }
    }

    #[test]
    fn stays_where_the_place_is_good() {
        let start = vec3(3.0, 5.0, 4.0);
        assert!(found(&plain(), &[], start, 1).middle.distance(start) < 0.1);
    }

    /// On a bank full of reeds they stand where none covers a body, and that is not far away.
    #[test]
    fn nobody_poses_behind_reeds() {
        let mut rng = Rng::new(5);
        let mut reeds: Vec<Crown> = (0..60).map(|i| Crown(vec3(rng.f() * 24.0 - 12.0, 5.8, rng.f() * 24.0 - 12.0), 0.7, 0.8, i)).collect();
        reeds.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        let leaves = Leaves { crowns: Some(vec![]), reeds: reeds.clone(), ..Default::default() };
        for team in 1..=4 {
            let mut hunt = Hunt::new(vec3(0.0, 5.0, 0.0), team);
            while !hunt.step(&plain(), &leaves, &[], 1.5) {}
            let podium = hunt.best().expect("a place");
            for part in podium.places.iter().flat_map(|feet| Stand::figure(*feet, podium.eye)) {
                assert!(!reeds.iter().any(|c| c.blocks(part, podium.eye)), "{podium:?}");
            }
            assert!(podium.middle.distance(vec3(0.0, 5.0, 0.0)) < 25.0, "{podium:?}");
        }
    }

    /// Nobody stands behind anybody, and the row is as wide as the picture allows.
    #[test]
    fn all_of_them_are_in_the_picture() {
        for team in 1..=4 {
            let podium = found(&plain(), &[], vec3(0.0, 5.0, 0.0), team);
            let ahead = (podium.middle - podium.eye).with_y(0.0).normalize();
            let turn = |p: &Vec3| ahead.cross((*p - podium.eye).with_y(0.0).normalize()).y;
            let turns: Vec<f32> = podium.places.iter().map(turn).collect();
            assert!(turns.windows(2).all(|w| (w[0] - w[1]).abs() > 0.15), "{turns:?}");
            assert!(turns.iter().all(|t| t.abs() < 0.40), "{turns:?}");
        }
    }

    /// The real island: in woods, in houses, in the water, high up and anywhere, with one to four winners. Slow (it loads the world).
    #[test]
    #[ignore]
    fn a_picture_everywhere_on_the_island() {
        const EACH: usize = 40;
        let options = crate::cli::Opts::default();
        let (assets, _) = crate::assets::load(&options, &crate::paths::Paths::resolve(), &Default::default()).expect("assets");
        let sim = pal_sim::Sim::new(assets.world.clone(), &assets.reg, &pal_sim::SimConfig { seed: 11, bots: 1, ground_start: true });
        let phys = &sim.phys;
        let mut leaves = Leaves::default();
        leaves.learn(&assets);
        let trees: Vec<Vec3> = leaves.crowns.iter().flatten().filter(|c| c.2 > 1.2).map(|c| c.0).collect();
        let mut rng = Rng::new(909);
        for kind in ["wood", "house", "water", "high up", "anywhere"] {
            let (mut n, mut none, mut far, mut worst, mut slowest, mut frames) = (0, 0, 0.0f32, 0.0f32, 0.0f32, 0);
            while n < EACH {
                let mut xz = vec2(rng.f() - 0.5, rng.f() - 0.5) * 1500.0;
                if kind == "wood" {
                    let tree = trees[(rng.f() * trees.len() as f32) as usize % trees.len()];
                    xz = vec2(tree.x, tree.z) + Vec2::from_angle(rng.f() * 6.28) * 1.5;
                } else if kind == "house" {
                    let place = &assets.world.pois[(rng.f() * assets.world.pois.len() as f32) as usize % assets.world.pois.len()];
                    xz = place.pos + vec2(rng.f() - 0.5, rng.f() - 0.5) * 2.0 * place.radius;
                }
                let ground = phys.ground(xz.x, xz.y);
                let roof = phys.raycast(vec3(xz.x, ground + 1.6, xz.y), Vec3::Y, 8.0, |_| false).is_some();
                // a swimmer near a shore, not a castaway: nobody wins a match in the open sea, the Squall ends on land
                let shore = || (0..12).any(|i| phys.ground(xz.x + (i as f32 * 0.52).sin() * 60.0, xz.y + (i as f32 * 0.52).cos() * 60.0) > 1.5);
                if (ground < 0.6) != (kind == "water") || kind == "house" && !roof || kind == "water" && !shore() {
                    continue;
                }
                let start = vec3(xz.x, ground.max(0.0) + if kind == "high up" { 60.0 } else { 0.0 }, xz.y);
                let mut hunt = Hunt::new(start, 1 + n % 4);
                n += 1;
                frames = frames.max(1);
                let mut took = 1;
                while !hunt.step(phys, &leaves, &assets.world.water, 1.5) { took += 1 }
                frames = frames.max(took);
                slowest = slowest.max(hunt.slowest);
                let Some((cost, podium)) = hunt.best.clone() else {
                    none += 1;
                    println!("{kind}: nothing near {start}");
                    continue;
                };
                far = far.max(podium.middle.distance(start.with_y(podium.middle.y)));
                worst = worst.max(cost);
                for place in &podium.places {
                    assert!(phys.raycast(*place + Vec3::Y * 0.5, Vec3::Y, 40.0, |_| false).is_none(), "{kind} {podium:?}");
                    for i in 0..60 {
                        let part = *place + vec3((i % 5) as f32 * 0.1 - 0.2, 0.15 + i as f32 * 0.026, 0.0);
                        assert!(phys.line_clear(part, podium.eye, |_| false), "{kind} {podium:?}");
                    }
                }
            }
            println!("PODIUM {kind}: {} of {n} found, farthest {far:.0} m, worst cost {worst:.2}, at most {frames} frames, longest slice {slowest:.2} ms", n - none);
            assert!(none * 20 <= n, "{kind}: {none} of {n} without a place");
        }
    }
}
