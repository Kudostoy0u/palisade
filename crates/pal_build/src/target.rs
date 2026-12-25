//! Where a piece goes. Everything is reasoned from the player's own cell and the quarter turn they face, never from raw surface hits, so the answer is
//! predictable at speed. Each rule set lists slots from most to least expected; the first one that can really be built wins, otherwise the most expected
//! one is shown as invalid.
//!
//! * `ahead(cell)` is "blocked" when an intact wall stands on the edge being faced: you are boxed in, so ramps, floors and roofs go in your own cell.
//! * On a ramp, facing up it, everything targets the next cell of the climb.
//! * Facing sideways near the top of a ramp (or in the air above it), the level above your ramp counts as yours: that is the turning tower and the side jump.
use crate::*;
use PieceKind::*;

const UP: f32 = 0.45;
const DOWN: f32 = -0.35;
/// Below this much progress through a cell a new ramp still fits in it ahead of the player.
const OWN_RAMP: f32 = 0.3;
/// Edges this far above the feet can be walked onto (a little inside what the controller allows).
const STEP: f32 = 0.45;
const JUMP_G: f32 = 24.0;
/// A wall that ends less than this above the feet does not hide a standing player.
pub const COVER: f32 = 2.1;
/// Where the crosshair line starts, seen from the eye: to the right and up (the standing frame in pal_move::camera).
const SHOULDER: (f32, f32) = (0.72, 0.14);
/// Will someone in the air reach an edge `rise` above the feet and `dist` ahead? Without a velocity they are taken to be at the top of the arc: a jump
/// that is still rising is then offered the higher edge a few ticks late, but one that is coming down is never sent against it.
fn jumpable(vel: Option<Vec3>, rise: f32, dist: f32) -> bool {
    let (vy, vh) = vel.map_or((0.0, 6.5), |v| (v.y, vec2(v.x, v.z).length().max(5.6)));
    let h = |d: f32| { let t = d.max(0.0) / vh; vy * t - 0.5 * JUMP_G * t * t }; h(dist - 0.38).min(h(dist - 0.15)) > rise - 0.25
}

struct View { feet: Vec3, pitch: f32, dir: u8, step: IVec3, cell: IVec3, /// progress through the cell along `dir`, 0 at the near edge
    t: f32, /// ramp being climbed: (its cell, its ascent direction)
    ramp: Option<(IVec3, u8)>, /// height of the feet above that ramp's surface
    over: f32, vel: Option<Vec3>, /// not standing on terrain
    raised: bool }

impl BuildWorld {
    /// Where the piece would go for this view. Always returns a placement (possibly invalid) so the preview never flickers.
    pub fn target(&self, eye: Vec3, yaw: f32, pitch: f32, feet: Vec3, kind: PieceKind, rot: u8, phys: &PhysWorld) -> Placement {
        self.aim(eye, yaw, pitch, feet, None, kind, rot, phys)
    }
    fn aim(&self, eye: Vec3, yaw: f32, pitch: f32, feet: Vec3, vel: Option<Vec3>, kind: PieceKind, rot: u8, phys: &PhysWorld) -> Placement { let mut v = self.view(yaw, pitch, feet, phys); v.vel = vel; if kind == Wall { if let Some(p) = self.under(&v, eye, yaw, pitch, phys) { return p } } self.solve(&v, kind, rot, phys) }
    /// A wall is a flat panel on a fixed level, so where the ground falls away its foot can hang in the air. Whoever puts the crosshair on that foot, or
    /// under it, wants the gap closed: the wall below, on whichever side of the cell they point at. Everywhere else a level view keeps its usual meaning.
    fn under(&self, v: &View, eye: Vec3, yaw: f32, pitch: f32, phys: &PhysWorld) -> Option<Placement> {
        if v.ramp.is_some() || pitch > -0.15 { return None }
        let eye = eye + math::yaw_right(yaw) * SHOULDER.0 + Vec3::Y * SHOULDER.1; let look = math::look_dir(yaw, pitch); let bias = if v.raised { 0.8 } else { 0.3 }; let mut own = v.cell; own.y = ((v.feet.y + bias) / GRID_H).floor() as i32; let mid = (own.as_vec3() + vec3(0.5, 0.0, 0.5)) * GRID;
        for (d, near) in [(v.dir, false), ((v.dir + 1) & 3, false), ((v.dir + 3) & 3, false), (v.dir, true)] { let l = dir_step(d).as_vec3(); let c = if GRID * 0.5 - (v.feet - mid).dot(l) < 0.3 { own + dir_step(d) } else { own }; // standing on an edge, the next one counts
            let mid = (c.as_vec3() + vec3(0.5, 0.0, 0.5)) * GRID + l * (GRID * 0.5); let k = look.dot(l); if k < 0.05 { continue }
            let s = (mid - eye).dot(l) / k; if s < 0.0 { continue } let q = eye + look * s; let across = (q - mid) - l * (q - mid).dot(l); if !near && vec2(across.x, across.z).length() > GRID * 0.5 + 0.25 { continue }
            for y in [c.y, c.y - 1] { let top = SlotKey::wall(ivec3(c.x, y, c.z), d); if !self.slots.contains_key(&top) { break } let base = y as f32 * GRID_H;
                // straight at the gap, or (straight ahead only) at the lowest part of the wall that hangs over it, or steeply down
                let aimed = if near { q.y < base + 0.75 || pitch < -0.8 } else { q.y < base + 0.15 && q.y > phys.ground(q.x, q.z) - 0.3 }; if !aimed { continue }
                let side = dir_step((d + 1) & 3).as_vec3(); let gap = [-2.4f32, -1.2, 0.0, 1.2, 2.4].iter().any(|x| { let p = mid + side * *x; base - phys.ground(p.x, p.z) > 0.35 }); if !gap { continue }
                let key = SlotKey::wall(ivec3(c.x, y - 1, c.z), d); if matches!(self.check(&key, d, phys), Slot::Free(_)) { return Some(Placement { key, rot: d, valid: true }) } } }
        None
    }
    /// `target` with stickiness: pass the previous tick's placement and it is kept while it is still buildable and only just out of favour,
    /// so hovering on a boundary does not make the preview jump back and forth.
    pub fn target_sticky(&self, prev: Option<&Placement>, eye: Vec3, yaw: f32, pitch: f32, feet: Vec3, kind: PieceKind, rot: u8, phys: &PhysWorld) -> Placement { self.sticky(prev, eye, yaw, pitch, feet, None, kind, rot, phys) }
    /// `target_sticky` for a player moving at `vel`. The best one to call each tick: knowing where a jump will land, it offers the next level's ramp in a
    /// 90 degree tower exactly when it can be reached.
    pub fn target_moving(&self, prev: Option<&Placement>, eye: Vec3, yaw: f32, pitch: f32, feet: Vec3, vel: Vec3, kind: PieceKind, rot: u8, phys: &PhysWorld) -> Placement { self.sticky(prev, eye, yaw, pitch, feet, Some(vel), kind, rot, phys) }
    fn sticky(&self, prev: Option<&Placement>, eye: Vec3, yaw: f32, pitch: f32, feet: Vec3, vel: Option<Vec3>, kind: PieceKind, rot: u8, phys: &PhysWorld) -> Placement {
        let now = self.aim(eye, yaw, pitch, feet, vel, kind, rot, phys); let Some(p) = prev else { return now }; if p.key.kind != kind || !p.valid || (p.key == now.key && p.rot == now.rot) { return now }
        if !matches!(self.stands(&p.key, p.rot, phys), Slot::Free(_)) { return now }
        let f = math::yaw_dir(yaw); let near = [(0.1, 0.0, 0.0), (-0.1, 0.0, 0.0), (0.0, 0.07, 0.0), (0.0, -0.07, 0.0), (0.0, 0.0, 0.15), (0.0, 0.0, -0.15)];
        for (dy, dp, df) in near { let q = self.aim(eye, yaw + dy, pitch + dp, feet + f * df, vel, kind, rot, phys); if q.key == p.key && q.rot == p.rot { return *p } } now
    }

    /// For the preview of a wall that is too low to hide behind: the wall that a held key, or the next click, puts on top of it. `feet` is where the player
    /// stands and `pieces` how many they can pay for. None if the first one covers them, cannot be built, or nothing goes on top.
    pub fn cover_above(&self, p: &Placement, feet: Vec3, pieces: u32) -> Option<Placement> {
        if p.key.kind != Wall || !p.valid || pieces < 2 || ((p.key.cell.y + 1) as f32) * GRID_H >= feet.y + COVER { return None }
        let key = SlotKey { cell: p.key.cell + IVec3::Y, ..p.key }; if key.cell.y > MAX_LAYER || self.slots.contains_key(&key) { return None }
        Some(Placement { key, ..*p })
    }
    fn view(&self, yaw: f32, pitch: f32, feet: Vec3, phys: &PhysWorld) -> View {
        let dir = (yaw / std::f32::consts::FRAC_PI_2).round().rem_euclid(4.0) as u8 & 3; let step = dir_step(dir); let cell = cell_of(feet + Vec3::Y * 0.35);
        let f = step.as_vec3(); let c = (vec3(cell.x as f32, 0.0, cell.z as f32) + vec3(0.5, 0.0, 0.5)) * GRID; let t = ((feet - c).dot(f) / GRID + 0.5).clamp(0.0, 1.0);
        // the ramp under (or just below) the feet, jumping included
        let ramp = [cell.y, cell.y - 1].into_iter().find_map(|y| { let k = ivec3(cell.x, y, cell.z); let p = self.at(&SlotKey::flat(Ramp, k))?; let u = ((feet - c).dot(dir_step(p.rot).as_vec3()) / GRID + 0.5).clamp(0.0, 1.0); let h = feet.y - (y as f32 * GRID_H + u * GRID_H + TOP); (h > -0.6 && h < if y == cell.y { 3.2 } else { 1.7 } && p.mask == 0).then_some(((k, p.rot), h)) }); let over = ramp.map_or(0.0, |r| r.1); let ramp = ramp.map(|r| r.0);
        View { feet, pitch, dir, step, cell, t, ramp, over, vel: None, raised: feet.y - phys.ground(feet.x, feet.z) > 0.6 }
    }
    /// A wall without a walkable opening on side `dir` of the cell.
    fn blocked(&self, cell: IVec3, dir: u8) -> bool { self.wall_at(&SlotKey::wall(cell, dir)).is_some_and(|w| !(0..3).any(|c| w.mask >> c & 1 == 1 && w.mask >> (c + 3) & 1 == 1)) }

    /// Closed in on at least three sides: whoever builds upward here wants a lid, not the next step of a climb.
    fn boxed(&self, cell: IVec3) -> bool { (0..4).filter(|d| self.blocked(cell, *d)).count() >= 3 }

    fn solve(&self, v: &View, kind: PieceKind, rot: u8, phys: &PhysWorld) -> Placement {
        let rot = if kind == Ramp { (v.dir + rot) & 3 } else if kind == Wall { v.dir } else { rot & 3 };
        let mut first: Option<SlotKey> = None; let mut last = None;
        // try a slot; Some(verdict) lets the rules below react to why it failed
        let mut go = |k: SlotKey| -> Result<Placement, Slot> { first.get_or_insert(k); match self.check(&k, rot, phys) { Slot::Free(_) => Ok(Placement { key: k, rot, valid: true }), why => { last = Some(k); Err(why) } } };
        let hit = match kind { Wall => self.wall(v, phys, &mut go), Floor => self.flat(v, Floor, &mut go), Pyramid => self.flat(v, Pyramid, &mut go), Ramp => self.ramp(v, &mut go) };
        hit.or_else(|| if kind == Floor { self.first_floor(v, phys) } else { None }).map(|p| Placement { rot, ..p }).unwrap_or_else(|| Placement { key: first.or(last).unwrap_or(SlotKey::flat(kind, v.cell)), rot, valid: false })
    }

    fn wall(&self, v: &View, phys: &PhysWorld, go: &mut impl FnMut(SlotKey) -> Result<Placement, Slot>) -> Option<Placement> {
        let up = IVec3::Y; let w = |c: IVec3| SlotKey::wall(c, v.dir);
        if let Some((c, _)) = v.ramp.filter(|r| r.1 == v.dir) { // climbing: guard the high end of this ramp, then of the next one; never across the path
            if v.pitch <= UP { let next = c + v.step + up; if let Ok(p) = go(w(c)) { return Some(p) } if let Ok(p) = go(w(next)) { return Some(p) }
                let u = v.t; let ahead = self.slots.contains_key(&SlotKey::flat(Ramp, next)); return if u > 0.8 && !ahead { go(w(c + up)).ok() } else { None } }
            return go(w(c + up)).or_else(|_| go(w(c))).ok()
        }
        // sprinting off the upper part of a ramp to the side: a wall on this edge would only be waist high and would shut the way to the next ramp, so guard
        // the far end of where that ramp goes (buildable once it stands). Whoever stands or walks still gets the near edge
        if let Some((c, _)) = v.ramp.filter(|r| (r.1 ^ v.dir) & 1 == 1 && v.pitch < UP) { let rise = ((c.y + 1) as f32) * GRID_H + TOP - v.feet.y; let n = c + v.step;
            let next = |k: IVec3| self.slots.contains_key(&SlotKey::flat(Ramp, k)) || self.slots.contains_key(&SlotKey::flat(Floor, k + up));
            if rise > 0.0 && !self.slots.contains_key(&SlotKey::flat(Floor, c + up)) && v.vel.is_some_and(|s| vec2(s.x, s.z).length() > 5.0) && !next(n) && !next(n + up) && !self.blocked(c, v.dir) { // low on that ramp the near wall is a real one, and whoever runs straight at it gets it; not while still in the air or drifting on from a turn
                let arriving = v.over > 0.05 || v.vel.is_some_and(|s| s.dot(v.step.as_vec3()) < 0.8 * vec2(s.x, s.z).length()); if rise < 1.5 || arriving { return go(w(n)).ok() } } }
        // which edge: the one in front, unless we are already standing on it
        let e = (1.0 - v.t) * GRID; let mut c = v.cell; let bias = if v.raised { 0.8 } else { 0.3 }; c.y = ((v.feet.y + bias) / GRID_H).floor() as i32; if e < 0.3 { c += v.step }
        // a ramp of ours starts right there: put the wall behind it instead of across its foot
        let above_ramp = v.ramp.is_some_and(|r| r.0.y == c.y - 1) && !self.slots.contains_key(&SlotKey::flat(Floor, c));
        if v.pitch < UP && (above_ramp || v.feet.y < c.y as f32 * GRID_H) && self.at(&SlotKey::flat(Ramp, c - up + v.step)).is_some_and(|r| r.rot == v.dir) { c -= up }
        if self.at(&SlotKey::flat(Ramp, c + v.step)).is_some_and(|r| r.rot == v.dir) && !self.blocked(c, v.dir) && v.pitch < UP { c += v.step }
        // built from open ground: the level that covers a standing player, closed down to the ground. Beside a ramp the walls keep to the ramp's level
        if ground::GROUND_WALLS && !v.raised && v.ramp.is_none() && ![c, c + v.step].iter().any(|k| [0, 1].iter().any(|y| self.at(&SlotKey::flat(Ramp, *k - up * *y)).is_some_and(|r| r.rot == v.dir))) { c.y = self.ground_level(&w(c), phys) }
        let base = w(c); let taken = self.slots.contains_key(&base);
        if v.pitch > UP || (taken && v.pitch > 0.2) { if let Ok(p) = go(w(c + up)) { return Some(p) } }
        if v.pitch < -0.8 && v.raised { if let Ok(p) = go(w(c - up)) { return Some(p) } }
        match go(base) { Ok(p) => Some(p),
            // sunk into rising ground, or too low to hide behind: continue upward
            Err(Slot::Buried) => go(w(c + up)).ok(), // (but never across the top of a ramp leading there)
            Err(Slot::Taken) if self.at(&SlotKey::flat(Ramp, c)).is_some_and(|r| r.rot == v.dir) => None, Err(Slot::Taken) if ((c.y + 1) as f32) * GRID_H < v.feet.y + COVER => go(w(c + up)).ok(),
            // hanging over falling ground: start from below
            Err(Slot::Unsupported) => go(w(c - up)).ok(), _ => None }
    }

    fn ramp(&self, v: &View, go: &mut impl FnMut(SlotKey) -> Result<Placement, Slot>) -> Option<Placement> {
        let up = IVec3::Y; let r = |c: IVec3| SlotKey::flat(Ramp, c);
        if let Some((c, _)) = v.ramp.filter(|r| r.1 == v.dir) { return if self.blocked(c + up, v.dir) { go(r(c + up)).ok() } else { go(r(c + v.step + up)).ok() } }
        // turned sideways on a ramp (the 90 degree tower): the next level's ramp, as soon as its foot is within reach - a step up when walking, a jump once
        // in the air - and until then one on this level, so there is never a chest-high edge in the way
        let mut level = None; if let Some((c, _)) = v.ramp.filter(|r| (r.1 ^ v.dir) & 1 == 1) { let rise = ((c.y + 1) as f32) * GRID_H + TOP - v.feet.y;
            // walled in: the next ramp goes right overhead. Rising in a jump, wait for the moment it slides in under the player instead of over their head
            if self.blocked(c + up, v.dir) || self.blocked(c, v.dir) { let k = r(c + up); let under = rise + v.t * GRID_H - 2.6 * TOP; let rising = v.over > 0.012 && v.vel.map_or(true, |s| s.y > 0.0);
                return if rising && under > 1.68 { Some(Placement { key: k, rot: v.dir, valid: false }) } else { go(k).ok() } }
            let reach = if v.over > 0.012 { jumpable(v.vel, rise, (1.0 - v.t) * GRID) } else { rise < STEP }; if !reach { level = Some(c.y) } else if rise > 0.0 { if let Ok(p) = go(r(c + v.step + up)) { return Some(p) } } }
        let lv = |b: f32| ((v.feet.y + b) / GRID_H).floor() as i32; let lo = level.unwrap_or(lv(STEP - TOP)); let why;
        let own = ivec3(v.cell.x, lo, v.cell.z); let lift = ((v.feet.y - lo as f32 * GRID_H) / GRID_H * 0.6).clamp(0.0, 0.2); let walled = self.blocked(own, v.dir);
        let fits = (walled || v.t < OWN_RAMP + lift) && !self.slots.contains_key(&r(own));
        match go(r(if fits { own } else { own + v.step })) { Ok(p) => return Some(p), Err(e) => why = e }
        if walled && !fits { if let Ok(p) = go(r(own + up)) { return Some(p) } }
        let front = ivec3(v.cell.x, lo, v.cell.z) + v.step; match why { Slot::Buried => go(r(front + up)).ok(), Slot::Unsupported => go(r(front - up)).ok(), _ => None }
    }

    /// The first floor on open ground, where the floor in front of the player would lie completely under the grass: the one exactly a level higher, if it comes
    /// near enough to the ground (`ground::HANG`). Never in his own cell, where it would go through him, and never for a floor that touches a piece.
    fn first_floor(&self, v: &View, phys: &PhysWorld) -> Option<Placement> {
        if v.raised || v.ramp.is_some() { return None }
        let mut c = v.cell + v.step; c.y = ((v.feet.y + 0.5) / GRID_H).floor() as i32; let (low, key) = (SlotKey::flat(Floor, c), SlotKey::flat(Floor, c + IVec3::Y));
        let near = match (v.step.x, v.step.z) { (0, 1) => 0, (-1, _) => 1, (0, _) => 2, _ => 3 }; // his side of that floor, in the order of `edge_gaps`
        if edge_gaps(&key, phys)[near] > HANG_NEAR { return None }
        (!self.graph.touches_support(&low, 0) && !self.graph.touches_support(&key, 0) && self.hangs_low(&key, phys) && matches!(self.stands(&key, 0, phys), Slot::Free(_))).then_some(Placement { key, rot: 0, valid: true })
    }
    fn flat(&self, v: &View, kind: PieceKind, go: &mut impl FnMut(SlotKey) -> Result<Placement, Slot>) -> Option<Placement> {
        let up = IVec3::Y; let k = |c: IVec3| SlotKey::flat(kind, c);
        let mut own = v.cell; own.y = ((v.feet.y + 0.5) / GRID_H).floor() as i32; let level = v.pitch > DOWN && v.pitch < UP;
        // walls that close this level with their legs end one level higher: so does the lid
        let over = own + if (0..4).any(|d| self.at(&SlotKey::wall(own, d)).is_none() && self.wall_at(&SlotKey::wall(own, d)).is_some()) { up * 2 } else { up };
        if let Some((c, _)) = v.ramp.filter(|r| r.1 == v.dir && level) { let next = c + up; return if self.blocked(next, v.dir) || self.boxed(c) { go(k(next)).ok() } else { go(k(next + v.step)).ok() } }
        let walled = self.blocked(own, v.dir);
        if v.pitch >= UP { return go(k(over)).or_else(|_| go(k(over + v.step))).ok() }
        if v.pitch <= DOWN { return go(k(own)).or_else(|e| if walled { Err(e) } else { go(k(own + v.step)) }).ok() }
        if kind == Pyramid { return if walled { go(k(over)).or_else(|_| go(k(own))).ok() } else { go(k(own + v.step)).or_else(|_| go(k(own))).ok() } }
        // level view: fill the hole we are standing or jumping over first, then extend forward
        let hole = v.raised && !self.slots.contains_key(&k(own)); if hole || walled { if let Ok(p) = go(k(own)) { return Some(p) } if walled { return go(k(over)).ok() } }
        go(k(own + v.step)).or_else(|_| go(k(own))).ok()
    }
}
