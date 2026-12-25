//! Building with human hands: a queue of placements and edits, each needing the view to turn there first.
use crate::aim::*;
use crate::bot::Cmd;
use crate::loot::mats;
use pal_build::{cell_of, dir_step, SlotKey};
use pal_core::{math::*, *};
use pal_sim::*;
use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug)]
pub enum Step { Place { kind: PieceKind, yaw: f32, pitch: f32 }, /// open cells of an own piece (dragged in one stroke)
    Edit { piece: u32, cells: [u8; 2], n: u8 }, /// walk this way for some seconds (up a ramp)
    Run { yaw: f32, secs: f32 } }
pub struct Builder { q: VecDeque<Step>, t: f32, sub: u8, seq: u32, gap: f32, /// keep to this spot while working (boxing up)
    pub stand: Option<Vec2>, pub done_at: f32, pub placed: u32, pub edits: u32, /// edits in a row that came to nothing: after the first one an axe is quicker
    pub edit_fails: u8, /// the wall opened last, and how often in a row: one that stays shut is broken down
    shut: (u32, u8) }

pub fn snap(yaw: f32) -> f32 { (yaw / FRAC_PI_2).round() * FRAC_PI_2 }
pub fn quarter(yaw: f32) -> u8 { (yaw / FRAC_PI_2).round().rem_euclid(4.0) as u8 & 3 }
/// The wall piece on that side of the cell the actor stands in.
pub fn walled(sim: &Sim, a: &Actor, yaw: f32) -> Option<u32> { let c = cell_of(a.mv.pos + Vec3::Y * 0.35); sim.build.wall_at(&SlotKey::wall(c, quarter(yaw))).map(|p| p.id) }
pub fn boxed(sim: &Sim, a: &Actor) -> bool { (0..4).all(|k| walled(sim, a, k as f32 * FRAC_PI_2).is_some()) }

/// Would the head hit the top of an ordinary doorway? On a slope the feet stand higher than the foot of the wall.
pub fn low_lintel(sim: &Sim, a: &Actor, piece: u32) -> bool {
    let cells = sim.build.edit_cells(piece);
    let top = cells.get(4).map_or(f32::MAX, |c| c.iter().map(|q| q.y).fold(f32::MIN, f32::max));
    a.mv.pos.y + HEAD_ROOM > top
}

/// The cells an edit wants open; a gap over the whole height includes the middle.
fn wanted(cells: [u8; 2], n: u8) -> u16 {
    let ends = 1u16 << cells[0] | 1 << cells[usize::from(n) - 1];
    if n == 2 && cells == [7, 1] { ends | 1 << 4 } else { ends }
}

/// Height a doorway needs above the feet (metres).
const HEAD_ROOM: f32 = 1.9;

impl Builder {
    pub fn new() -> Self { Builder { q: VecDeque::new(), t: 0.0, sub: 0, seq: 0, gap: 0.0, stand: None, done_at: -9.0, placed: 0, edits: 0, edit_fails: 0, shut: (0, 0) } }
    pub fn busy(&self) -> bool { !self.q.is_empty() }
    pub fn cancel(&mut self) { self.q.clear(); self.stand = None; self.sub = 0; self.t = 0.0 }
    fn start(&mut self, s: impl IntoIterator<Item = Step>) { self.cancel(); self.q.extend(s) }
    pub fn wall(&mut self, yaw: f32) { self.start([Step::Place { kind: PieceKind::Wall, yaw, pitch: 0.0 }]) }
    /// Wall towards the threat, then a ramp behind it to look over.
    pub fn wall_ramp(&mut self, yaw: f32) { let y = snap(yaw); self.start([Step::Place { kind: PieceKind::Wall, yaw: y, pitch: 0.0 }, Step::Place { kind: PieceKind::Ramp, yaw: y, pitch: 0.0 }]) }
    pub fn box_up(&mut self, sim: &Sim, a: &Actor, threat: f32, lid: bool) {
        if a.mv.water_level - a.mv.pos.y > 0.7 { return } // whoever swims can neither open nor break a wall
        let y = snap(threat); let c = cell_of(a.mv.pos + Vec3::Y * 0.35); let side = if wrap_angle(threat - y) > 0.0 { 1.0 } else { -1.0 };
        self.start([y, y + side * FRAC_PI_2, y - side * FRAC_PI_2, y + 2.0 * FRAC_PI_2].into_iter().filter(|w| walled(sim, a, *w).is_none()).map(|yaw| Step::Place { kind: PieceKind::Wall, yaw, pitch: 0.0 }));
        if lid { self.q.push_back(Step::Place { kind: PieceKind::Floor, yaw: y, pitch: 0.75 }) }
        self.stand = Some(vec2(c.x as f32 + 0.5, c.z as f32 + 0.5) * GRID);
    }
    /// From inside a finished box: ramp up in place, climb and fence the next level.
    pub fn tower(&mut self, yaw: f32) {
        let y = snap(yaw); let w = |yaw| Step::Place { kind: PieceKind::Wall, yaw, pitch: 0.0 };
        self.start([Step::Place { kind: PieceKind::Ramp, yaw: y, pitch: 0.0 }, Step::Run { yaw: y, secs: 0.75 }, w(y), w(y + FRAC_PI_2), w(y - FRAC_PI_2)]);
    }
    /// One leg of a push: ramp with a wall guarding its high end, then climb it.
    pub fn push_leg(&mut self, yaw: f32) { let y = snap(yaw); self.start([Step::Place { kind: PieceKind::Ramp, yaw: y, pitch: 0.0 }, Step::Place { kind: PieceKind::Wall, yaw: y, pitch: 0.0 }, Step::Run { yaw: y, secs: 0.42 }]) }
    pub fn ramp(&mut self, yaw: f32) { let y = snap(yaw); self.start([Step::Place { kind: PieceKind::Ramp, yaw: y, pitch: 0.0 }, Step::Run { yaw: y, secs: 0.9 }]) }
    pub fn open(&mut self, piece: u32, door: bool) {
        self.shut = (piece, if self.shut.0 == piece { self.shut.1.saturating_add(1) } else { 1 });
        if self.shut.1 > 2 {
            (self.shut.1, self.edit_fails) = (0, self.edit_fails.saturating_add(1));
            return;
        }
        self.start([Step::Edit { piece, cells: if door { [4, 1] } else { [4, 4] }, n: if door { 2 } else { 1 } }])
    }

    /// Drives view and buttons while there is work. `skill` 0..1 sets the pace.
    pub fn tick(&mut self, sim: &Sim, a: &Actor, aim: &AimCtl, skill: f32, cmd: &mut Cmd) -> bool {
        let Some(s) = self.q.front().copied() else { return false };
        self.t += DT; self.gap -= DT; cmd.grip = Grip { freq: lerp(2.6, 5.0, skill), damp: 0.85, max: lerp(9.0, 17.0, skill) };
        if let Some(c) = self.stand { let v = c - vec2(a.mv.pos.x, a.mv.pos.z); cmd.dir = if v.length() > 0.5 { v.normalize_or_zero() * saturate(v.length()) } else { Vec2::ZERO }; cmd.sprint = false; }
        let mut next = false;
        match s {
            Step::Place { kind, yaw, pitch } => {
                cmd.look = Some((yaw, pitch));
                if self.sub == 1 { if a.action.kind == ActionKind::PlacePiece && a.action.seq != self.seq { self.placed += 1; self.gap = lerp(0.24, 0.05, skill); next = true } else if self.t > 0.10 { self.gap = 0.05; next = true } }
                else if mats(a) == 0 { self.cancel(); return false }
                else if self.gap <= 0.0 && wrap_angle(aim.yaw - yaw).abs() < 0.55 && (aim.pitch - pitch).abs() < 0.25 {
                    let t = sim.build.target(a.mv.eye(), aim.yaw, aim.pitch, a.mv.pos, kind, a.build_rot, &sim.phys);
                    if !t.valid { next = true } else {
                        // a wall that ends below the head gets a second one on top, unless a ramp is about to look over it
                        if kind == PieceKind::Wall && !matches!(self.q.get(1), Some(Step::Place { kind: PieceKind::Ramp, .. } | Step::Run { .. })) && sim.build.cover_above(&t, a.mv.pos, mats(a) as u32).is_some() { self.q.insert(1, s) }
                        cmd.build = Some(kind); cmd.fire = true; cmd.press = true; self.seq = a.action.seq; self.sub = 1; self.t = 0.0 }
                } else if self.t > 1.2 { next = true }
            }
            Step::Edit { piece, cells, n } => {
                if !sim.build.pieces.contains_key(&piece) || self.t > 1.7 { self.edit_fails = self.edit_fails.saturating_add(1); self.cancel(); return false }
                if self.sub == 0 && a.edit.is_some() { cmd.select = Some(a.selected as u8); return true } // still open from the last try, with cells marked: start afresh
                let cells = if n == 2 && low_lintel(sim, a, piece) { [7, 1] } else { cells };
                let q = sim.build.edit_cells(piece); let c = |i: usize| q.get(cells[i] as usize).map_or(a.mv.eye(), |q| (q[0] + q[1] + q[2] + q[3]) * 0.25);
                let k = if self.sub >= 3 && n > 1 { 1 } else { 0 }; let (y, p) = aim_angles_in(&a.mv, a.ads, c(k), &sim.phys); cmd.look = Some((y, p)); let on = aim.off(y, p) < 0.09;
                match self.sub {
                    0 => if on { cmd.edit = true; self.sub = 1; self.gap = 0.2 },
                    1 => if a.edit.is_some() { if self.gap < 0.2 - lerp(0.12, 0.03, skill) { self.sub = 2 } } else if self.gap < 0.0 { self.edit_fails = self.edit_fails.saturating_add(1); self.cancel(); return false },
                    2 => { cmd.fire = true; cmd.press = true; self.sub = 3 }
                    3 => { cmd.fire = true; let want = wanted(cells, n); if a.edit.as_ref().map_or(true, |e| e.mask & want == want) { self.sub = 4; self.gap = lerp(0.10, 0.02, skill) } }
                    4 => if self.gap <= 0.0 { cmd.edit = true; self.sub = 5; self.gap = 0.1 },
                    _ => if self.gap <= 0.0 {
                        // only an opening that is really there counts
                        let want = wanted(cells, n);
                        if sim.build.pieces.get(&piece).is_some_and(|p| p.mask & want == want) { self.edits += 1; self.edit_fails = 0; next = true } else { self.edit_fails = self.edit_fails.saturating_add(1); self.cancel(); return false }
                    },
                }
            }
            Step::Run { yaw, secs } => { cmd.look = Some((yaw, 0.0)); let d = yaw_dir(yaw); cmd.dir = vec2(d.x, d.z); cmd.sprint = true; self.stand = None; if self.t > secs { next = true } }
        }
        if next { self.q.pop_front(); self.sub = 0; self.t = 0.0; if self.q.is_empty() { self.stand = None; self.done_at = sim.time } }
        true
    }
}
/// Middle of the wall on that side of the actor's cell.
pub fn wall_pos(a: &Actor, yaw: f32) -> Vec3 { let c = cell_of(a.mv.pos + Vec3::Y * 0.35); let s = dir_step(quarter(yaw)).as_vec3(); (c.as_vec3() + vec3(0.5, 0.0, 0.5)) * vec3(GRID, GRID_H, GRID) + s * GRID * 0.5 }
