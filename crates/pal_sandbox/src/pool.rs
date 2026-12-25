//! The Glasswort brine works. Charged brine stands in low pans and in a vat on a deck; whoever stands in it gets shield back, slowly, in the open, and
//! glowing for everybody to see. Small cells of it break and give a burst to all who are close, friend or not.
use crate::*;
use pal_core::phys::*;

/// Shield per second in a pan and in the vat up on the deck, which is harder to reach and to leave.
pub const PAN: f32 = 4.0;
pub const VAT: f32 = 7.0;
/// Seconds until it starts, and seconds it stops after damage: no fighting from inside the bath.
const SOAK: f32 = 0.5;
const SHOCK: f32 = 2.0;
/// Cell: health, shield it gives, radius.
pub const CELL: (f32, f32, f32) = (30.0, 20.0, 4.0);
pub const RIM: f32 = 0.42;
pub const LEVEL: f32 = 0.34;
/// Deck above the ground.
pub const DECK: f32 = 2.5;
const CELLS: u32 = SANDBOX_PROP + (1 << 16);
const BODY: u32 = SANDBOX_PROP + (2 << 16);

/// A round pool that is part of a place and drawn there: how far from its middle one still stands in brine, and how high that is above the ground.
const POND: (f32, f32) = (2.3, 0.07);
/// Brine. `pos` = middle of its floor, `level` = its surface above that; a rectangle, or the round pool within it.
#[derive(Clone, Copy, Debug)]
pub struct Pool { pub pos: Vec3, pub rot: Quat, pub half: Vec2, pub rate: f32, pub level: f32, pub round: bool }
impl Pool { /// Are feet at `p` in the brine?
    pub fn holds(&self, p: Vec3) -> bool { let q = self.rot.inverse() * (p - self.pos); (if self.round { vec2(q.x, q.z).length() < self.half.x } else { q.x.abs() < self.half.x && q.z.abs() < self.half.y }) && (-0.25..self.level + 0.05).contains(&q.y) } }
pub struct Cell { pub pos: Vec3, pub rot: Quat, pub hp: f32, pub dead: bool, cols: Vec<ColliderId> }
/// (seconds in brine, shield since the last pulse, was in it)
#[derive(Clone, Copy, Debug, Default)]
struct Soak { pool: Option<u16>, t: f32, sum: f32, charging: bool }

/// The layout, in metres from the middle, x along the long side: (mesh, x, z, width, depth).
pub const PANS: [(usize, f32, f32, f32, f32); 3] = [(models::PAN_A, -10.0, -2.0, 12.0, 7.0), (models::PAN_B, 10.0, -1.0, 10.0, 6.0), (models::PAN_C, 0.0, -10.0, 7.0, 4.6)];
pub const VAT_SIZE: (f32, f32) = (5.0, 3.4);
const DECK_AT: Vec2 = vec2(0.0, 8.0);
const HEAPS: [(f32, f32, f32, f32); 4] = [(-16.5, 8.5, 0.3, 1.0), (15.5, 9.0, 2.0, 0.85), (8.5, -11.5, 4.0, 0.7), (-9.5, -12.0, 5.2, 0.6)];
const CELL_AT: [(f32, f32); 6] = [(-2.9, -4.4), (4.0, -5.6), (-14.5, -9.0), (16.0, -7.0), (6.8, 11.6), (-6.4, 11.8)];

pub struct Pools { pub pools: Vec<Pool>, pub cells: Vec<Cell>, still: Vec<(usize, Vec3, Quat, f32)>, who: Vec<Soak>, busy: Vec<bool> }
impl Pools {
    pub fn new(sim: &mut Sim, works: &[(Vec3, f32)]) -> Pools {
        let mut s = Pools { pools: vec![], cells: vec![], still: vec![], who: vec![Soak::default(); sim.actors.len()], busy: vec![] };
        for (c, yaw) in works { let q = Quat::from_rotation_y(*yaw); let at = |x: f32, z: f32| *c + q * vec3(x, 0.0, z); let still = &mut s.still; let mut body = |m: usize, p: Vec3, r: Quat, k: f32, sh: &[Shape]| { let id = Owner::Prop(BODY + still.len() as u32); sim.phys.add_all(sh, p, r, k, id); still.push((m, p, r, k)) };
            for (m, x, z, w, d) in PANS { body(m, at(x, z), q, 1.0, &pan_shapes(w, d)); s.pools.push(Pool { pos: at(x, z), rot: q, half: vec2(w, d) * 0.5 - 0.5, rate: PAN, level: LEVEL, round: false }) }
            let d = at(DECK_AT.x, DECK_AT.y); body(models::DECK, d, q, 1.0, &deck_shapes()); s.pools.push(Pool { pos: d + Vec3::Y * DECK, rot: q, half: vec2(VAT_SIZE.0, VAT_SIZE.1) * 0.5 - 0.3, rate: VAT, level: LEVEL, round: false });
            for (x, z, a, k) in HEAPS { body(models::HEAP, at(x, z), q * Quat::from_rotation_y(a), k, &[Shape::Cyl { c: Vec3::ZERO, r: 1.55, h: 0.45 }, Shape::Cyl { c: Vec3::Y * 0.4, r: 0.95, h: 0.5 }, Shape::Cyl { c: Vec3::Y * 0.85, r: 0.45, h: 0.4 }]) }
            for (i, (x, z)) in CELL_AT.iter().enumerate() { let (p, r) = (at(*x, *z), q * Quat::from_rotation_y(i as f32 * 1.1)); let cols = sim.phys.add_all(&[Shape::Cyl { c: Vec3::ZERO, r: 0.27, h: 0.86 }], p, r, 1.0, Owner::Prop(CELLS + s.cells.len() as u32)); s.cells.push(Cell { pos: p, rot: r, hp: CELL.0, dead: false, cols }) } }
        s.busy = vec![false; s.pools.len()]; s
    }
    /// Pools that the island draws itself: only what they do comes from here.
    pub fn with_ponds(mut self, ponds: &[Vec3]) -> Pools { self.pools.extend(ponds.iter().map(|p| Pool { pos: *p, rot: Quat::IDENTITY, half: Vec2::splat(POND.0), rate: PAN, level: POND.1, round: true })); self.busy = vec![false; self.pools.len()]; self }
    pub fn pool_at(&self, p: Vec3) -> Option<usize> { self.pools.iter().position(|q| q.holds(p)) }
    pub fn charging(&self, id: ActorId) -> bool { self.who.get(id as usize).is_some_and(|w| w.charging) }
    /// A cell that broke, as another machine says.
    pub(crate) fn hear(&mut self, sim: &mut Sim, k: usize, changed: &mut Vec<(Vec3, Vec3)>) { let Some(c) = self.cells.get_mut(k).filter(|c| !c.dead) else { return }; c.dead = true; c.hp = 0.0; for k in c.cols.drain(..) { sim.phys.remove(k) } if changed.len() < 64 { changed.push((c.pos - 0.4, c.pos + vec3(0.4, 1.0, 0.4))) } }
    /// Who stands in which pool, for the eye alone: gives nothing.
    pub(crate) fn coast(&mut self, sim: &Sim) {
        self.busy.fill(false); if self.pools.is_empty() { return }
        for (w, a) in self.who.iter_mut().zip(&sim.actors) { let now = if a.stands() && a.mv.mode == MoveMode::Ground { self.pools.iter().position(|q| q.holds(a.mv.pos)) } else { None }; w.t = if now.is_some() && sim.time - a.last_damage_time >= SHOCK { w.t + DT } else { 0.0 }; w.charging = w.t >= SOAK && a.shield < 100.0; if let Some(k) = now { self.busy[k] = true } }
    }
    pub fn listen(&mut self, sim: &mut Sim, changed: &mut Vec<(Vec3, Vec3)>) {
        if self.cells.iter().all(|c| c.dead) { return }
        let mut hit: [(usize, Option<ActorId>, f32); 16] = [(0, None, 0.0); 16]; let mut n = 0; let cells = &self.cells; let mut add = |i: usize, by, d| if n < hit.len() { hit[n] = (i, by, d); n += 1 };
        for h in hook::hits(sim, CELLS, cells.len()) { let c = &cells[h.prop as usize]; let m = c.pos + Vec3::Y * 0.45; let blast = m.distance(h.pos) > 0.75; if !c.dead && (!blast || sim.phys.line_clear(h.pos, m, |o| matches!(o, Owner::Prop(_)))) { add(h.prop as usize, h.by, h.dmg) } }
        for (i, by, d) in hit[..n].iter().copied() { let c = &mut self.cells[i]; if c.dead { continue } c.hp -= d; if c.hp > 0.0 { continue } c.dead = true; for k in c.cols.drain(..) { sim.phys.remove(k) }
            let p = c.pos + Vec3::Y * 0.45; if changed.len() < 64 { changed.push((c.pos - 0.4, c.pos + vec3(0.4, 1.0, 0.4))) }
            sim.events.push(GameEvent::Sandbox(SandboxEvent::CellBurst { by, pos: p, radius: CELL.2, amount: CELL.1 }));
            for a in &mut sim.actors { if a.stands() && a.center().distance(p) < CELL.2 && sim.phys.line_clear(p, a.center(), |o| matches!(o, Owner::Prop(_))) { a.shield = a.shield.max((a.shield + CELL.1).min(100.0)) } } }
    }
    pub fn step(&mut self, sim: &mut Sim) {
        if self.pools.is_empty() { return } self.busy.fill(false); let on = matches!(sim.phase, Phase::Playing | Phase::Transport);
        for (i, w) in self.who.iter_mut().enumerate() { let Some(a) = sim.actors.get_mut(i) else { continue }; let p = a.mv.pos; let ev = &mut sim.events; let id = i as u32;
            let now = if a.stands() && on && a.mv.mode == MoveMode::Ground { self.pools.iter().position(|q| q.holds(p)).map(|k| k as u16) } else { None }; w.charging = false;
            match (w.pool, now) { (None, Some(_)) => { *w = Soak { pool: now, ..Default::default() }; ev.push(GameEvent::Sandbox(SandboxEvent::PoolEnter { actor: id, pos: p })) } (Some(_), None) => { *w = Soak::default(); ev.push(GameEvent::Sandbox(SandboxEvent::PoolLeave { actor: id, pos: p })) } _ => w.pool = now }
            let Some(k) = now else { continue }; self.busy[k as usize] = true;
            if sim.time - a.last_damage_time < SHOCK { w.t = 0.0; w.sum = 0.0; continue } w.t += DT; if w.t < SOAK || a.shield >= 100.0 { continue }
            let add = (self.pools[k as usize].rate * DT).min(100.0 - a.shield); a.shield += add; w.sum += add; w.charging = true; let full = a.shield >= 99.999; if full { a.shield = 100.0 }
            if full || w.t >= SOAK + 0.5 { ev.push(GameEvent::Sandbox(SandboxEvent::PoolPulse { actor: id, pos: p, amount: w.sum })); w.t = SOAK; w.sum = 0.0 } if full { ev.push(GameEvent::Sandbox(SandboxEvent::PoolFull { actor: id, pos: p })) }
        }
    }
    pub fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        let near = |p: Vec3, k: f32| p.distance_squared(eye) < (range * k).powi(2);
        for s in &self.still { if near(s.1, 6.0) { f(s.0, s.1, s.2, s.3) } }
        for c in &self.cells { if near(c.pos, 2.0) { f(if c.dead { models::CELL_BROKEN } else { models::CELL }, c.pos, c.rot, 1.0) } }
    }
    pub fn ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) { for (i, p) in self.pools.iter().enumerate() { if p.pos.distance(eye) < range + p.half.length() { f(Ambience { key: 0x5000_0000 + i as u32, kind: AmbienceKind::Pool, pos: p.pos + Vec3::Y * p.level, dir: Vec3::Y, size: p.half.min_element(), k: if self.busy[i] { 1.0 } else { 0.35 } }) } } }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for c in &self.cells { u(c.hp.to_bits() as u64) } for w in &self.who { u(w.t.to_bits() as u64 ^ (w.pool.map_or(0, |p| p as u64 + 1) << 40)); } }
}
pub const CLIP: f32 = 1.3;
/// Walls of a pan `w` x `d`; the corner at +x, -z is clipped, like every sign and plate on the island.
pub fn pan_shapes(w: f32, d: f32) -> Vec<Shape> { let (h, t) = (RIM, 0.5); let y = h * 0.5 - 0.1; let hy = h * 0.5 + 0.1; let b = |x: f32, z: f32, a: f32, b: f32| Shape::Box { c: vec3(x, y, z), h: vec3(a, hy, b), rot: Quat::IDENTITY };
    let (x, z) = (w * 0.5, d * 0.5); let c = CLIP; let l = c * std::f32::consts::SQRT_2 * 0.5;
    vec![b(0.0, z - t * 0.5, x, t * 0.5), b(-x + t * 0.5, 0.0, t * 0.5, z), b(-c * 0.5, -z + t * 0.5, x - c * 0.5, t * 0.5), b(x - t * 0.5, c * 0.5, t * 0.5, z - c * 0.5), Shape::Box { c: vec3(x - c * 0.5 - t * 0.35, y, -z + c * 0.5 + t * 0.35), h: vec3(l, hy, t * 0.5), rot: Quat::from_rotation_y(-0.7854) }] }
/// Deck 8 x 6 with the vat on it, stairs on the +x side, three columns behind, two channels to the pans in front.
pub fn deck_shapes() -> Vec<Shape> { let b = |c: Vec3, s: Vec3| Shape::boxy(c, s); let (w, d) = VAT_SIZE; let y = DECK + RIM * 0.5;
    let mut v = vec![b(vec3(0.0, DECK - 0.12, 0.0), vec3(8.0, 0.24, 6.0)), b(vec3(0.0, y, d * 0.5 - 0.15), vec3(w, RIM, 0.3)), b(vec3(0.0, y, -d * 0.5 + 0.15), vec3(w, RIM, 0.3)), b(vec3(w * 0.5 - 0.15, y, 0.0), vec3(0.3, RIM, d)), b(vec3(-w * 0.5 + 0.15, y, 0.0), vec3(0.3, RIM, d))];
    for x in [-3.6, 0.0, 3.6] { for z in [-2.6, 2.6] { v.push(b(vec3(x, DECK * 0.5 - 0.2, z), vec3(0.32, DECK, 0.32))) } } for i in 0..5 { let h = DECK - 0.5 * (i + 1) as f32 + 0.02; v.push(b(vec3(4.35 + i as f32 * 0.7, h - 0.1, 0.9), vec3(0.7, 0.2, 1.8))) }
    for x in [-2.9, 0.0, 2.9] { v.push(Shape::Cyl { c: vec3(x, -0.1, 4.3), r: 0.95, h: 5.6 }) }
    for s in [-1.0f32, 1.0] { let (a, e) = (vec3(s * 3.0, 2.35, -3.0), vec3(s * 5.6, 0.95, -6.6)); let l = e - a; v.push(Shape::Box { c: (a + e) * 0.5, h: vec3(0.26, 0.14, l.length() * 0.5), rot: along(l) }) } v }
/// Rotation that turns +Z along `l` and keeps the top side up.
pub fn along(l: Vec3) -> Quat { let z = l.normalize_or(Vec3::Z); let x = Vec3::Y.cross(z).normalize_or(Vec3::X); Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) }
