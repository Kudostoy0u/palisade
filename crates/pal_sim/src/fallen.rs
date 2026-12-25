//! Where a knocked-out player will lie, so that what he carried lands beside him and not in his legs.
//!
//! The drawing (pal_character, `Fall::begin`) lets a body fall along the last hit, its own run and the slope, and a little
//! to one side of the shot. The same is added up here. Which side only the drawing knows: then both count as taken.
//! Keep the numbers in step with `Fall::begin`; pal_app `feel::fallen_tests` compares the two.
use crate::*;

/// The body reaches this far from its hips, towards the feet and towards the head, metres.
const LEGS: f32 = 0.95;
const TRUNK: f32 = 0.85;
/// From the middle line of the body to the edge of anything beside it.
const BESIDE: f32 = 0.45;
/// Seconds after which nothing of his is still on its way.
const FRESH: f32 = 5.0;
/// Weaker than this no push decides the direction.
const CLEAR_PUSH: f32 = 0.35;
/// A shot against the run of more than this (m/s) stops the chest while the legs run on: the shot alone decides.
const AGAINST: f32 = 2.2;
/// A body glides for this part of its speed (s) from where it was hit, and this far along its fall (m): shot from the front, any other way, sinking.
const GLIDE: f32 = 0.20;
const SHOVED: [f32; 3] = [0.32, 0.27, 0.08];
/// Shot from the front or the back he falls this far beside the shot (radians), to either side.
const BESIDE_SHOT: f32 = 0.42;

/// The two ends of the line a body will lie along, and a second line where the side is not decided.
#[derive(Clone, Copy, Debug)]
pub struct Fallen {
    /// where his feet come to rest
    pub feet: Vec3,
    pub lines: [(Vec3, Vec3); 2],
}

impl Fallen {
    /// Level distance from `p` to the nearer of the two lines.
    pub fn distance(&self, p: Vec3) -> f32 {
        let p = vec2(p.x, p.z);
        let to = |(a, b): (Vec3, Vec3)| {
            let (a, b) = (vec2(a.x, a.z), vec2(b.x, b.z));
            let along = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(a.lerp(b, along))
        };
        to(self.lines[0]).min(to(self.lines[1]))
    }

    /// Places on the ground that are taken, as (middle, radius), the way loot counts them.
    fn places(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.lines.iter().flat_map(|(a, b)| (0..=9).map(|k| (a.lerp(*b, k as f32 / 9.0), BESIDE)))
    }
}

fn level(v: Vec3) -> Vec2 {
    vec2(v.x, v.z)
}

/// A rising slope is no wall.
fn solid(h: &phys::RayHit) -> bool {
    !matches!(h.owner, Owner::Terrain)
}

impl Sim {
    /// Call when `i` is out, before his things fly. `by`: who gets the credit.
    pub(crate) fn lay_down(&mut self, i: usize, by: Option<ActorId>, vel: Vec3) {
        let a = &self.actors[i];
        let push = by.filter(|b| *b != a.id).map_or(Vec2::ZERO, |b| self.push_on(a.mv.pos, b));
        let run = level(vel).clamp_length_max(8.0);
        let feet = self.end_of_slide(i);
        let hill = self.downhill(feet) * math::lerp(1.3, 0.4, math::smoothstep(2.0, 5.0, run.length()));
        let want = if push.dot(run) < -AGAINST { push } else { push + run * 0.14 + hill };
        // what he slides on his feet counts towards the glide
        let way = run.normalize_or_zero();
        let rest = (run.length() * GLIDE - level(feet - a.mv.pos).dot(way)).max(0.0);
        let line = |dir: Vec2, slide: f32| {
            let hips = feet + self.as_far_as_open(feet, way * rest + dir * slide);
            let dir = vec3(dir.x, 0.0, dir.y);
            (hips - dir * LEGS, hips + dir * TRUNK)
        };
        let (ahead, right) = (level(math::yaw_dir(a.mv.yaw)), level(math::yaw_right(a.mv.yaw)));
        let lines = if want.length() < CLEAR_PUSH {
            [1.0, -1.0].map(|side| line((right * side + ahead * 0.25).normalize(), SHOVED[2]))
        } else {
            let dir = want.normalize();
            let off = |d: Vec2| d.angle_to(ahead).abs();
            let (back, front) = (off(dir) > 2.0, off(dir) < 1.05);
            // running with the shot he goes over his head, straight on
            let tumbles = front && run.length() > 4.4 && run.normalize().dot(dir) > 0.4;
            let beside = |by: f32| {
                let d = Vec2::from_angle(by).rotate(dir);
                let stays = if back { off(d) > 2.1 } else { front && !tumbles && off(d) < 1.0 };
                if stays && push != Vec2::ZERO { d } else { dir }
            };
            [BESIDE_SHOT, -BESIDE_SHOT].map(|by| line(beside(by), if back { SHOVED[0] } else { SHOVED[1] }))
        };
        self.actors[i].fallen = Some(Fallen { feet, lines });
    }

    /// A body does not glide into a wall or over an edge: as much of `way` as leaves its hips 0.75 m short of either (`Fall::rest`).
    fn as_far_as_open(&self, from: Vec3, way: Vec2) -> Vec3 {
        let far = way.length();
        let way = vec3(way.x, 0.0, way.y);
        if far <= 0.01 {
            return way;
        }
        let blocked = |d: &f32| {
            let floor = self.floor_below(from + way * (*d / far) + Vec3::Y * 1.2).map_or(-1.4, |f| f.y - from.y);
            !(-0.85..0.60).contains(&floor)
        };
        let wall = self.phys.raycast(from + Vec3::Y * 0.4, way / far, far + 0.7, inventory::loose).filter(solid).map(|h| h.t);
        let end = wall.into_iter().chain((1..=12).map(|k| (far + 0.7) * k as f32 / 12.0).find(blocked)).reduce(f32::min);
        way * end.map_or(1.0, |d| ((d - 0.75) / far).clamp(0.0, 1.0))
    }

    /// Where the hit pushed him: away from a blast that was reported just before, else away from `by`.
    fn push_on(&self, at: Vec3, by: ActorId) -> Vec2 {
        use GameEvent::*;
        let told = |e: &&GameEvent| !matches!(e, Damage { .. } | ShieldBreak { .. } | Eliminated { .. } | PieceHit { .. } | PieceDestroyed { .. } | Dropped { .. });
        let blast = match self.events.iter().rev().find(told) {
            Some(Explosion { pos, radius }) if pos.distance(at) < radius + 3.0 => Some(*pos),
            _ => None,
        };
        let from = blast.or_else(|| self.actors.get(by as usize).map(|b| b.mv.pos));
        from.map_or(Vec2::ZERO, |from| level(at - from).normalize_or_zero())
    }

    /// The body slides on or falls first: the same steps it will take, up to a second and a half ahead.
    fn end_of_slide(&self, i: usize) -> Vec3 {
        let a = &self.actors[i];
        let mut mv = a.mv.clone();
        let input = InputFrame { yaw: mv.yaw, pitch: mv.pitch, ..Default::default() };
        let mut events = vec![];
        for _ in 0..90 {
            if mv.grounded && mv.vel.length_squared() < 0.01 {
                break;
            }
            pal_move::step(&mut mv, &input, &self.phys, &MoveMods::default(), DT, &mut events);
        }
        mv.pos
    }

    /// Slope of open ground, 0 on floors and roofs.
    fn downhill(&self, p: Vec3) -> Vec2 {
        if (self.phys.ground(p.x, p.z) - p.y).abs() > 0.3 {
            return Vec2::ZERO;
        }
        let up = |x: f32, z: f32| self.phys.ground(p.x + x, p.z + z);
        -vec2(up(0.5, 0.0) - up(-0.5, 0.0), up(0.0, 0.5) - up(0.0, -0.5)).clamp_length_max(0.8)
    }

    /// The middle of what he drops from `pos`: it keeps moving with him up to the next wall, but it does not go over
    /// an edge or into the water where he himself does not.
    pub(crate) fn loot_middle(&self, i: usize, pos: Vec3, vel: Vec3) -> Option<Vec3> {
        let below = self.floor_below(pos)?;
        let run = vec3(vel.x, 0.0, vel.z);
        let far = (run.length() * 0.35).min(3.0);
        if far <= 0.1 {
            return Some(below);
        }
        let dir = run.normalize();
        let wall = self.phys.raycast(below + Vec3::Y * 0.4, dir, far + 0.3, inventory::loose);
        let far = wall.map_or(far, |h| (h.t - 0.3).max(0.0));
        let feet = self.actors[i].fallen.map_or(below, |f| f.feet);
        let like_his = |c: &Vec3| (c.y - feet.y).abs() < 0.5 + 0.7 * far && (!self.under_water(*c) || self.under_water(feet));
        let ahead = [1.0, 0.5, 0.25].into_iter().filter_map(|k| self.floor_below(pos + dir * far * k));
        ahead.chain(self.floor_below(feet + Vec3::Y * 0.5)).find(like_his).or(Some(below))
    }

    /// Below the middle of the body (of both, where the side is open), where that is the floor the heap lies on; else the middle of the heap.
    pub(crate) fn beside_body(&self, i: usize, heap: Option<Vec3>) -> Option<Vec3> {
        let body = self.actors[i].fallen?;
        let middle = body.lines.iter().map(|(a, b)| (*a + *b) * 0.25).sum::<Vec3>();
        // never behind a wall: back along the way from his feet to the last free place
        let way = vec3(middle.x - body.feet.x, 0.0, middle.z - body.feet.z);
        let far = way.length();
        let wall = if far > 0.01 { self.phys.raycast(body.feet + Vec3::Y * 0.4, way / far, far + 0.3, inventory::loose).filter(solid) } else { None };
        let middle = wall.map_or(middle, |h| body.feet + way * ((h.t - 0.3).max(0.0) / far));
        let same_floor = |c: &Vec3| heap.is_some_and(|h| (c.y - h.y).abs() < 0.5 + 0.7 * h.distance(*c));
        self.floor_below(middle + Vec3::Y * 0.8).filter(same_floor).or(heap)
    }

    /// Room that people take who have just gone down around `c`.
    pub(crate) fn fallen_near(&self, c: Vec3) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let fresh = self.actors.iter().filter(|a| !a.alive && self.time - a.last_damage_time < FRESH);
        let near = fresh.filter(move |a| a.mv.pos.distance_squared(c) < 100.0);
        near.filter_map(|a| a.fallen.as_ref()).flat_map(|f| f.places())
    }

    /// Does the floor end just beyond `p`? What hops there would roll over the edge.
    pub(crate) fn at_edge(&self, p: Vec3, yaw: f32) -> bool {
        let beyond = p + math::yaw_dir(yaw) * 0.3;
        let floor = self.phys.raycast(beyond + Vec3::Y * 1.3, -Vec3::Y, 1.7, inventory::loose);
        floor.is_none()
    }

    /// Deeper than shins: things that fall there would hardly be seen.
    pub(crate) fn under_water(&self, p: Vec3) -> bool {
        self.water_level(p.x, p.z).is_some_and(|level| level > p.y + 0.3)
    }
}
