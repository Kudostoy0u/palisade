//! Lying on ground that is not flat. The fall itself (`anim_modes`) knows one plane; here the body is laid over what is really under it: a kerb, a stair, the
//! edge of a slope. `place` picks the spot once, when he falls, `Bed` then bends hips, back, head, knees, feet and hands down to the ground, or up on it.
//! Everything is measured as "how far is the ground away from the plane here", so on a plane nothing changes at all.
use super::anim_math::*;
use pal_core::{skeleton::*, *};

type Ground<'a> = &'a dyn Fn(f32, f32) -> f32;
/// Nobody lies over a step higher than this (m): he comes to rest beside it.
const HIGH: f32 = 0.45;
/// How steep the back may lean on an edge (tangent); more than that lifts the hips.
const STEEP: f32 = 0.70;
/// The bends follow the ground this fast (1/s), and for so long after he has stopped moving (s).
const FOLLOW: f32 = 16.0;
const AWAKE: f32 = 0.6;

/// Height of the ground, never further from his feet than the ray that asks for it reaches.
fn height(ground: Ground, p: Vec3) -> f32 { let y = ground(p.x, p.z); if y.is_finite() { y.clamp(-0.9, 0.7) } else { 0.0 } }

// ------------------------------------------------------------------------------------------------ where he comes to rest

/// Heights along the body (`along` in steps of 0.1 m from the hips to the head, `across` in steps of 0.15 m), each asked for once.
struct Strip<'a> { ground: Ground<'a>, at: Vec2, dir: Vec2, seen: [[f32; 7]; 37] }
impl Strip<'_> {
    fn y(&mut self, along: i32, across: i32) -> f32 {
        let (row, col) = ((along + 18).clamp(0, 36) as usize, (across + 3).clamp(0, 6) as usize);
        if self.seen[row][col].is_nan() { let p = self.at + self.dir * (along as f32 * 0.1) + self.dir.perp() * (across as f32 * 0.15); self.seen[row][col] = height(self.ground, vec3(p.x, 0.0, p.y)) }
        self.seen[row][col]
    }
    /// Highest and lowest ground under one slice of the body.
    fn slice(&mut self, along: i32, across: i32) -> (f32, f32) { let y = [-1, 0, 1].map(|k| self.y(along, across + k)); (y[0].max(y[1]).max(y[2]), y[0].min(y[1]).min(y[2])) }
    /// How badly he would lie with his hips moved by (`a`, `b`) steps: air under him, a back that is too steep, and the way there.
    fn cost(&mut self, a: i32, b: i32) -> f32 {
        let hips = [-1, 0, 1].map(|k| self.slice(a + k, b)); let back = [2, 4, 6, 7].map(|k| (k as f32 * 0.1, self.slice(a + k, b)));
        let mut hip = hips[0].0.max(hips[1].0).max(hips[2].0); for (d, s) in back { hip = hip.max(s.0 - STEEP * d) }
        let lean = back.iter().map(|(d, s)| (s.0 - hip) / d).fold(-0.6, f32::max); let air = back.iter().map(|(d, s)| hip + lean * d - s.1).sum::<f32>() / 4.0;
        let [thigh, knee, shin, foot] = [-2, -4, -6, -8].map(|k| self.slice(a + k, b)); let bend = knee.0.max(2.0 * thigh.0 - hip).max(2.0 * shin.0 - foot.0);
        let steps = [-8, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7].map(|k| self.y(a + k, b)); let step = steps.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        0.30 * vec2(a as f32 * 0.1, b as f32 * 0.15).length() + 1.6 * (hip - hips[1].1) + 0.5 * air + 0.4 * (bend - knee.1) + 0.2 * (foot.0 - foot.1) + if step > HIGH { 2.0 } else { 0.0 } + 0.10 * hip
    }
}
/// Where the hips come to rest near `at`, the head towards `dir`. On a plane that is `at` itself; at a kerb he lies clear of the edge if that is close by,
/// and beside a step too high to lie over he slides off to the lower side.
pub fn place(ground: Ground, at: Vec2, dir: Vec2) -> Vec2 {
    let mut s = Strip { ground, at, dir, seen: [[f32::NAN; 7]; 37] };
    let (o, along, across) = (s.y(0, 0), (s.y(6, 0) - s.y(-8, 0)) / 14.0, (s.y(0, 1) - s.y(0, -1)) / 2.0);
    let even = [-8, -6, -4, -2, 2, 4, 6].into_iter().all(|a| [-1, 0, 1].into_iter().all(|b| (s.y(a, b) - o - along * a as f32 - across * b as f32).abs() < 0.04));
    if even { return at }
    // a spot right beside a bad one is worth less: he turns a few degrees more before he lies still
    let cost: [[f32; 5]; 19] = std::array::from_fn(|a| std::array::from_fn(|b| s.cost(a as i32 - 9, b as i32 - 2)));
    let safe = |a: usize, b: usize| 0.65 * cost[a][b] + 0.0875 * (cost[a.saturating_sub(1)][b] + cost[(a + 1).min(18)][b] + cost[a][b.saturating_sub(1)] + cost[a][(b + 1).min(4)]);
    let mut best = (safe(9, 2) - 0.02, 0, 0); for a in 0..19 { for b in 0..5 { let c = safe(a, b); if c < best.0 { best = (c, a as i32 - 9, b as i32 - 2) } } }
    at + dir * (best.1 as f32 * 0.1) + dir.perp() * (best.2 as f32 * 0.15)
}

// ------------------------------------------------------------------------------------------------ how he lies there

/// What bends the body off its plane. Metres and radians, limbs left and right.
#[derive(Clone, Copy, Debug, Default)]
struct Bend { lift: f32, back: f32, nod: f32, foot: [Laid; 2], hand: [Laid; 2] }
/// One limb: its end goes up by `rise` and towards its root by the share `tuck`, the middle joint turns about the line between them (rad).
#[derive(Clone, Copy, Debug, Default)]
struct Laid { rise: f32, tuck: f32, turn: f32 }
impl Bend {
    fn toward(&mut self, to: &Bend, k: f32) {
        let mix = |a: &mut f32, b: f32| *a += (b - *a) * k; mix(&mut self.lift, to.lift); mix(&mut self.back, to.back); mix(&mut self.nod, to.nod);
        for (a, b) in self.foot.iter_mut().chain(&mut self.hand).zip(to.foot.iter().chain(&to.hand)) { mix(&mut a.rise, b.rise); mix(&mut a.tuck, b.tuck); mix(&mut a.turn, b.turn) }
    }
}
/// The body over uneven ground, from the fall until it is taken away.
#[derive(Clone, Debug, Default)]
pub struct Bed { bend: Bend, awake: f32, /// ground against the plane, in cells of 5 cm round his feet: a dying body asks for each spot once
    seen: Vec<f32>, /// how far his feet have moved since these were asked for
    moved: Vec3 }
const CELL: f32 = 0.05;
const CELLS: usize = 80;

/// Ground under a body: the plane it fell on plus what differs from it.
struct Land<'a> { plane: Ground<'a>, ground: Ground<'a>, seen: std::cell::RefCell<Vec<f32>> }
impl Land<'_> {
    /// Height of the ground above the plane at a spot.
    fn off(&self, p: Vec3) -> f32 {
        let i = |x: f32| (x / CELL + CELLS as f32 * 0.5).floor(); let (a, b) = (i(p.x), i(p.z)); let real = |x: f32, z: f32| height(self.ground, vec3(x, 0.0, z)) - (self.plane)(x, z); let in_ = |v: f32| (0.0..CELLS as f32).contains(&v);
        if !in_(a) || !in_(b) { return real(p.x, p.z) } let mut seen = self.seen.borrow_mut(); let n = a as usize * CELLS + b as usize; let Some(cell) = seen.get_mut(n) else { return real(p.x, p.z) };
        if cell.is_nan() { let mid = |v: f32| (v + 0.5 - CELLS as f32 * 0.5) * CELL; *cell = real(mid(a), mid(b)) } *cell
    }
    /// Height of a point over the plane, and how much it lacks to have `room` over the ground.
    fn room(&self, p: Vec3) -> f32 { p.y - (self.plane)(p.x, p.z) }
    fn short(&self, p: Vec3, room: f32) -> f32 { self.off(p) + room - self.room(p) }
}

/// Half the thickness of a leg and of an arm at `points`.
const LEG: [f32; 6] = [0.080, 0.060, 0.057, 0.053, 0.050, 0.050];
const ARM: [f32; 6] = [0.050, 0.042, 0.039, 0.037, 0.034, 0.032];

/// Points along the back: how far from the hips, and where. The last one is the head.
fn spine(rig: &Rig) -> [Vec3; 5] { let t = rig.torso(); let neck = (t.sh[0] + t.sh[1]) * 0.5; [rig.hp.lerp(t.chest, 0.55), rig.hp.lerp(t.chest, 0.9), t.chest.lerp(neck, 0.5), neck, t.eye] }
/// Root of a leg or an arm, its end, and the pole.
fn leg(rig: &Rig, s: usize) -> (Vec3, Vec3, Vec3) { (rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)), rig.foot[s].p, rig.foot[s].pole) }
fn arm(rig: &Rig, s: usize) -> (Vec3, Vec3, Vec3) { (rig.torso().sh[s], rig.hand[s].p, rig.hand[s].pole) }
/// Middle joint and end, as `Limb::solve` places them.
fn joints(l: &Limb, root: Vec3, end: Vec3, pole: Vec3) -> (Vec3, Vec3) {
    let d = end - root; let raw = d.length().max(1e-4); let dir = d / raw; let len = raw.clamp(l.reach() * 0.31, l.reach() - 0.01); let perp = (pole - dir * pole.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    let c = ((l.a * l.a + len * len - l.b * l.b) / (2.0 * l.a * len)).clamp(-1.0, 1.0); (root + (dir * c + perp * (1.0 - c * c).sqrt()) * l.a, root + dir * len)
}
/// Where along a limb it is measured: upper half, middle joint, three times on the lower half, end.
fn points(root: Vec3, mid: Vec3, end: Vec3) -> [Vec3; 6] { [root.lerp(mid, 0.6), mid, mid.lerp(end, 0.25), mid.lerp(end, 0.5), mid.lerp(end, 0.75), end] }

impl Laid {
    /// The limb with this bend on it: end and pole.
    fn on(&self, (root, end, pole): (Vec3, Vec3, Vec3)) -> (Vec3, Vec3) { let e = end + (root - end).with_y(0.0) * self.tuck + Vec3::Y * self.rise; (e, Quat::from_axis_angle((e - root).normalize_or(Vec3::Y), self.turn) * pole) }
    /// Lay a limb on the ground: `need` = how much its end must rise at a spot. As it is if that will do, otherwise the least that keeps all of it out of the ground.
    /// Also says how deep it still is, the upper half first of all.
    fn fit(l: &Limb, limb: (Vec3, Vec3, Vec3), was: [f32; 6], need: &dyn Fn(Vec3) -> f32, land: &Land, now: &Laid) -> (Laid, f32) {
        let sink = |a: &Laid| { let (e, pole) = a.on(limb); let (mid, end) = joints(l, limb.0, e, pole); let mut each = points(limb.0, mid, end).into_iter().zip(was).map(|(p, w)| (land.short(p, w) - 0.004).max(0.0)); let first = each.next().unwrap_or(0.0); let (sum, most) = each.fold((0.0f32, 0.0f32), |a, d| (a.0 + d, a.1.max(d))); (first + sum, first.max(most - 0.010)) };
        let base = |tuck: f32| Laid { rise: need(limb.1 + (limb.0 - limb.1).with_y(0.0) * tuck), tuck, turn: 0.0 }; let plain = base(0.0); let all = sink(&plain); if all.0 <= 0.0 { return (plain, 0.0) }
        let cost = |a: &Laid, more: f32, sunk: f32| 8.0 * sunk + 0.6 * more + 0.3 * a.tuck + 0.05 * a.turn.abs() + 0.03 * (a.turn - now.turn).abs() + if plain.rise > 0.2 { 0.3 * a.rise.max(0.0) } else { 0.0 };
        let mut best = (cost(&plain, 0.0, all.0), plain, all.1);
        let edge = plain.rise.abs() > 0.12; for tuck in &[0.0, 0.15, 0.30, 0.45, 0.60][..if edge { 5 } else { 1 }] { let low = base(*tuck); for more in &[0.0, 0.03, 0.07, 0.12, 0.18, 0.26, 0.36, 0.48][..if plain.rise < -0.12 { 8 } else { 6 }] { let more = *more; for k in -8..=8 {
            let a = Laid { rise: low.rise + more, turn: k as f32 * 0.35, ..low }; if cost(&a, more, 0.0) >= best.0 { continue } let s = sink(&a); let c = cost(&a, more, s.0); if c < best.0 { best = (c, a, s.1) } } } }
        (best.1, best.2)
    }
}
impl Bend {
    fn torso(&self, rig: &Rig, way: Vec3) -> Rig {
        let mut r = *rig; let turn = |a: f32| Quat::from_axis_angle(way.cross(Vec3::Y).normalize_or(Vec3::X), a); let q = turn(self.back);
        r.hp.y += self.lift; r.set_torso(turn(self.back * 0.35) * rig.hq, q * rig.cq, turn(self.back + self.nod) * rig.hdq);
        // the hands go with the shoulders
        let (old, new) = (rig.torso(), r.torso()); for s in [L, R] { r.hand[s].p = new.sh[s] + q * (rig.hand[s].p - old.sh[s]); r.hand[s].q = q * rig.hand[s].q; r.hand[s].pole = q * rig.hand[s].pole }
        r
    }
    fn limbs(&self, r: &mut Rig) { for s in [L, R] { (r.foot[s].p, r.foot[s].pole) = self.foot[s].on(leg(r, s)); (r.hand[s].p, r.hand[s].pole) = self.hand[s].on(arm(r, s)) } }
    /// The bends that lay `rig` on `land`; `now` = how he is bent already.
    fn fit(rig: &Rig, way: Vec3, land: &Land, now: &Bend) -> Bend {
        let mut b = Bend::default(); let side = way.cross(Vec3::Y);
        // --- hips on the highest thing under them; an edge close to them under the back lifts them as well
        let wide = |p: Vec3, w: f32| land.off(p - side * w).max(land.off(p)).max(land.off(p + side * w));
        b.lift = [-0.11, 0.0, 0.11].map(|d| wide(rig.hp + way * d, 0.12)).into_iter().fold(-0.9, f32::max);
        let back = spine(rig); let far = |p: Vec3| (p - rig.hp).dot(way).max(0.12); for p in &back[..4] { b.lift = b.lift.max(wide(*p, 0.12) - STEEP * far(*p)) }
        // over the plane every part had this much room; over the ground it gets the same, and never less than its own thickness
        let of = |l: &Limb, limb: (Vec3, Vec3, Vec3), thick: [f32; 6]| { let (mid, end) = joints(l, limb.0, limb.1, limb.2); let p = points(limb.0, mid, end); std::array::from_fn(|n| land.room(p[n]).clamp(thick[n] * 0.85, thick[n])) };
        for pass in 0..3 {
            // --- the back leans on the first edge it meets, the head hangs further if there is room
            b.back = 0.0; b.nod = 0.0; for _ in 0..4 { let mut most = -1.0f32; for (n, (p, was)) in spine(&b.torso(rig, way)).iter().zip(&back).enumerate() { let w = if n == 4 { 0.06 } else { 0.12 }; let r = land.room(*was); most = most.max([-w, 0.0, w].map(|w| land.short(*p + side * w, r)).into_iter().fold(-1.0f32, f32::max).atan2(far(*p))) } b.back = (b.back + most).clamp(-0.60, 0.70) }
            b.nod = (land.short(b.torso(rig, way).torso().eye, land.room(back[4])) / 0.24).clamp(-0.45, 0.35); let r = b.torso(rig, way); let mut deep = 0.0f32;
            for s in [L, R] {
                // --- feet with heel and toes on the ground, the knee where shin and thigh have room
                let limb = &binds().leg[s]; let toe = r.foot[s].q * (bp([J::ToeL, J::ToeR][s]) - bp([J::FootL, J::FootR][s])); let (heel, tip) = (land.room(rig.foot[s].p), land.room(rig.foot[s].p + toe));
                let (a, d) = Laid::fit(limb, leg(&r, s), of(limb, leg(rig, s), LEG), &|p| land.short(p, heel.max(0.05)).max(land.short(p + toe, tip.max(0.02))), land, &now.foot[s]); b.foot[s] = a; deep = deep.max(d);
                // --- a hand that lay on the ground lies on it again, one that lay on the body stays there
                let limb = &binds().arm[s]; let was = land.room(rig.hand[s].p); let finger = r.hand[s].q * (binds().h0[s] * 0.15);
                let (a, _) = Laid::fit(limb, arm(&r, s), of(limb, arm(rig, s), ARM), &|p| { let down = land.short(p, was.clamp(0.035, 0.06)).max(land.short(p + finger, 0.02)); if was < 0.12 { down } else { down.max(0.0) } }, land, &now.hand[s]); b.hand[s] = a;
            }
            // an edge under a thigh that no knee gets round: the hips come up for it
            if deep < 0.008 || pass == 2 { break } b.lift += deep.min(0.06);
        }
        b
    }
}
impl Bed {
    pub fn asleep(&self) -> bool { self.awake <= 0.0 }
    pub fn wake(&mut self) { *self = Bed { bend: Bend::default(), awake: AWAKE, seen: vec![f32::NAN; CELLS * CELLS], moved: Vec3::ZERO } }
    /// `lie` 0..1: how far down he is; `falls`: he is still on his way down; `v`: how his feet still move. Once he has lain still for a moment the ground is not asked any more.
    #[allow(clippy::too_many_arguments)]
    pub fn settle(&mut self, rig: &mut Rig, lie: f32, falls: bool, v: Vec3, plane: Ground, ground: Ground, dt: f32) {
        if lie <= 0.0 { return } self.awake = if falls || lie < 1.0 || v.length() > 0.05 { AWAKE } else { (self.awake - dt).max(0.0) };
        self.moved += v * dt; if self.moved.length() > 0.02 { self.moved = Vec3::ZERO; self.seen.fill(f32::NAN) }
        let way = (rig.torso().eye - rig.hp).with_y(0.0).normalize_or(Vec3::NEG_Z);
        if self.awake > 0.0 { let land = Land { plane, ground, seen: std::cell::RefCell::new(std::mem::take(&mut self.seen)) }; let to = Bend::fit(rig, way, &land, &self.bend); self.seen = land.seen.into_inner(); self.bend.toward(&to, 1.0 - (-FOLLOW * dt).exp()) }
        let mut b = Bend::default(); b.toward(&self.bend, lie); let mut r = b.torso(rig, way); b.limbs(&mut r); *rig = r;
    }
}
