//! The first picture of a match: where everybody stands while they wait for the Courier. The player looks over open ground at the Courier,
//! which hangs in the air ahead of them; nothing is close to the lens; people keep their distance and face the same way.
//!
//! It has a generator of its own, so the match draws the same numbers with it as without it.
use crate::*;

/// Metres between any two people (the rule is 2.5).
const APART: f32 = 2.6;
/// Nothing but the player and the ground comes closer to the lens than this.
const LENS_CLEAR: f32 = 6.0;
/// People start farther away than that: they walk about, and the first second counts.
const PEOPLE_CLEAR: f32 = 9.0;
/// How far the ground may rise or fall round the player and in the first steps ahead.
const LEVEL: f32 = 0.7;
/// The lens from the feet of somebody on foot: up, to the right, back (`pal_move::CameraRig`, not aiming).
const LENS: Vec3 = vec3(1.76, 0.72, 4.5);
/// How far the view over the ground is free, and how wide to either side (radians).
const VIEW: (f32, f32) = (24.0, 0.42);
/// Nobody stands in the middle of the picture closer than this.
const IN_FRONT: (f32, f32) = (13.0, 0.36);
/// The Courier: metres ahead of the player, metres above the highest ground below it, radians to the left (minus: to the
/// right, where neither the map nor the name of the place covers it), half its length and half its height.
const COURIER: (f32, f32, f32, f32, f32) = (46.0, 11.0, -0.3, 12.0, 4.5);
/// Half a person's width.
const BODY: f32 = 0.45;

/// Where the player stands and looks, and where the Courier hangs.
struct Place {
    feet: Vec3,
    yaw: f32,
    lens: Vec3,
    courier: Vec3,
}

/// Position of the lens behind somebody who stands at `feet` and looks along `yaw`.
fn lens(feet: Vec3, yaw: f32) -> Vec3 {
    feet + Vec3::Y * LENS.x + math::yaw_right(yaw) * LENS.y - math::yaw_dir(yaw) * LENS.z
}

fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

impl Sim {
    /// Middle and heading of the Courier while everybody waits for it. It is only there to be seen: nothing collides with it.
    pub fn waiting_courier(&self) -> Option<(Vec3, f32)> {
        self.hover.filter(|_| self.phase == Phase::Lobby)
    }

    /// Give everybody their place for the wait. Whoever finds none keeps the place they have.
    pub(crate) fn line_up(&mut self) {
        let mut rng = math::Rng::new(self.rng.clone().u32() as u64 ^ 0x5741_4954);
        let Some(p) = self.find_place(&mut rng) else {
            self.spread(None, &mut rng);
            return;
        };
        // broadside on, nose to the left or to the right
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        self.hover = Some((p.courier, math::wrap_angle(p.yaw + side * (std::f32::consts::FRAC_PI_2 - 0.3))));
        self.stand(0, p.feet, p.yaw);
        self.spread(Some(&p), &mut rng);
    }

    fn stand(&mut self, i: usize, p: Vec3, yaw: f32) {
        self.put(i, p, MoveMode::Ground);
        self.actors[i].mv.yaw = yaw;
    }

    /// The nearest good place to the start point, going round it from a different side in every match.
    fn find_place(&self, rng: &mut math::Rng) -> Option<Place> {
        let (from, look) = (rng.f() * std::f32::consts::TAU, rng.f() * std::f32::consts::TAU);
        // not the very middle: where that is free, every match would start on the same spot
        let mid = flat(self.world.lobby) + Vec2::from_angle(rng.f() * std::f32::consts::TAU) * rng.f().sqrt() * 14.0;
        let (soft, crowns) = (self.soft_things(mid, 130.0), self.crowns(mid, 160.0));
        for i in 0..1400 {
            let q = mid + Vec2::from_angle(from + i as f32 * 2.39996) * (i as f32).sqrt() * 2.8;
            let Some(feet) = self.standing(q) else { continue };
            for k in 0..16 {
                let yaw = math::wrap_angle(look + k as f32 * std::f32::consts::TAU / 16.0);
                if let Some(p) = self.good_view(feet, yaw, &soft, &crowns) {
                    return Some(p);
                }
            }
        }
        None
    }

    /// Things without a collider (bushes, reeds, cloth) as circles on the ground: they do not stop anybody, but they fill a picture.
    fn soft_things(&self, mid: Vec2, reach: f32) -> Vec<(Vec2, f32)> {
        let near = self.world.objects.iter().zip(&self.objects).zip(&self.half);
        near.filter(|((o, s), h)| s.colliders.is_empty() && h.y > 0.35 && flat(o.pos).distance(mid) < reach).map(|((o, _), h)| (flat(o.pos), h.x.max(h.z))).collect()
    }

    /// Tops of the trees and how wide they are: only the trunk has a collider, but the leaves hide what is behind them.
    fn crowns(&self, mid: Vec2, reach: f32) -> Vec<(Vec3, f32)> {
        let near = self.world.objects.iter().zip(&self.half).filter(|(o, h)| h.y > 1.8 && o.harvest.is_some_and(|x| x.res == Resource::Wood) && flat(o.pos).distance(mid) < reach);
        near.map(|(o, h)| (o.pos + Vec3::Y * h.y * 2.0, h.x.max(h.z))).collect()
    }

    /// Dry, open ground under the sky with room for a body.
    fn standing(&self, q: Vec2) -> Option<Vec3> {
        if !self.dry(q.x, q.y) {
            return None;
        }
        let p = vec3(q.x, self.phys.ground(q.x, q.y), q.y);
        (!self.touches(p + Vec3::Y * 0.5, p + Vec3::Y * 1.5, BODY) && self.surface_y(p.x, p.z, p.y + 60.0) < p.y + 0.1).then_some(p)
    }

    fn touches(&self, a: Vec3, b: Vec3, r: f32) -> bool {
        let mut hits = vec![];
        self.phys.capsule_contacts(a, b, r, &mut hits, |_| false);
        !hits.is_empty()
    }

    fn good_view(&self, feet: Vec3, yaw: f32, soft: &[(Vec2, f32)], crowns: &[(Vec3, f32)]) -> Option<Place> {
        let lens = lens(feet, yaw);
        // level ground from under the lens to the first steps ahead, and nothing near the lens
        let (ahead, right) = (math::yaw_dir(yaw), math::yaw_right(yaw));
        let level = |(f, r): (f32, f32)| {
            let q = feet + ahead * f + right * r;
            (self.phys.ground(q.x, q.z) - feet.y).abs() < LEVEL
        };
        if ![(-4.5, 0.7), (0.0, 5.0), (0.0, -5.0), (6.0, 3.0), (6.0, -3.0), (12.0, 0.0)].into_iter().all(level) || self.touches(lens, lens, LENS_CLEAR) {
            return None;
        }
        if soft.iter().any(|s| s.0.distance(flat(lens)) < LENS_CLEAR + s.1) {
            return None;
        }
        let open = |turn: f32| self.phys.raycast(lens, math::yaw_dir(yaw + turn), VIEW.0 + LENS.z, |_| false).is_none();
        if !(-8..=8).all(|k| open(k as f32 / 8.0 * VIEW.1)) {
            return None;
        }
        // rays pass a post or a fence: sweep the same fan with a thick beam, and the first steps ahead closer to the ground
        let beam = |k: i32| {
            let d = math::yaw_dir(yaw + k as f32 / 4.0 * VIEW.1);
            self.touches(lens + d * LENS_CLEAR, lens + d * VIEW.0, 1.2)
        };
        let step = |far: f32| feet + math::yaw_dir(yaw) * far + Vec3::Y * 1.3;
        if self.touches(step(1.0), step(11.0), 1.0) || (-4..=4).any(beam) {
            return None;
        }
        let courier = self.courier_ahead(feet, yaw, lens, crowns)?;
        Some(Place { feet, yaw, lens, courier })
    }

    /// Room for the Courier ahead of the player, and a free line of sight to its middle and both ends.
    fn courier_ahead(&self, feet: Vec3, yaw: f32, lens: Vec3, crowns: &[(Vec3, f32)]) -> Option<Vec3> {
        let (ahead, above, left, long, high) = COURIER;
        let c = flat(feet + math::yaw_dir(yaw + left) * ahead);
        let side = math::yaw_right(yaw + left) * long;
        let ground = |k: f32| self.phys.ground(c.x + side.x * k, c.y + side.z * k);
        let floor = [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().map(ground).fold(f32::MIN, f32::max).max(0.0);
        let at = vec3(c.x, floor + above, c.y);
        // not above the picture, and not in a hollow below it
        if !(6.0..15.0).contains(&(at.y - lens.y)) || self.touches(at - side, at + side, high) {
            return None;
        }
        let seen = |k: f32| {
            let end = at + side * k;
            let way = flat(end - lens);
            let hidden = |&(top, r): &(Vec3, f32)| {
                let t = (flat(top - lens).dot(way) / way.length_squared()).clamp(0.0, 1.0);
                flat(lens).lerp(flat(end), t).distance(flat(top)) < r && math::lerp(lens.y, end.y, t) < top.y
            };
            self.phys.line_clear(lens, end, |_| false) && !crowns.iter().any(hidden)
        };
        [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().all(seen).then_some(at)
    }

    /// Everybody else, loosely round the player: apart from each other, away from the lens and out of the middle of the picture.
    fn spread(&mut self, place: Option<&Place>, rng: &mut math::Rng) {
        let first = self.actors[0].mv.pos;
        let mid = place.map_or(flat(first), |p| flat(p.feet + math::yaw_dir(p.yaw) * 4.0));
        let wide = 5.0 + (self.actors.len() as f32).sqrt() * APART * 0.75;
        let mut taken = vec![flat(first)];
        let in_picture = |q: Vec2| {
            place.is_some_and(|p| {
                let d = q - flat(p.lens);
                let ahead = math::yaw_dir(p.yaw);
                let far = d.length();
                far < PEOPLE_CLEAR || (far < IN_FRONT.0 + LENS.z && d.dot(flat(ahead)) > far * IN_FRONT.1.cos())
            })
        };
        for i in 1..self.actors.len() {
            for k in 0..600 {
                let q = mid + rng.in_disc() * wide * (1.0 + k as f32 * 0.008);
                if in_picture(q) || taken.iter().any(|t| t.distance(q) < APART) {
                    continue;
                }
                let Some(p) = self.standing(q) else { continue };
                let look = self.hover.map_or(rng.range(-3.1, 3.1), |h| math::dir_to_yaw_pitch(h.0 - p).0 + rng.range(-0.5, 0.5));
                self.stand(i, p, look);
                taken.push(q);
                break;
            }
        }
    }
}
