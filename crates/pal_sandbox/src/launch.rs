//! Everything that throws people into the air: tarpaulin trampolines, the Launch Pad one carries along, blowholes in the shore rocks. One rule for
//! all: step or fall on it and up you go, without harm on the way down. Pad and blowhole throw so high that the glider opens again (jump).
use crate::*;
use pal_core::phys::*;

/// Trampolines, blowholes and the updraught of the Long Flue stand on the island.
pub const PLACED: bool = true;
pub const SPRINGS: u32 = SANDBOX_PROP + (6 << 16);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spring { Trampoline, Pad, Blowhole, /// warm air out of a chimney that lies up the hill: it blows all the time, and the grate it comes through belongs to the island
    Flue }
#[derive(Clone, Copy, Debug)]
pub struct SpringRule { /// speed upwards; apex = up² / 48 metres
    pub up: f32, pub glide: bool, /// half size of what throws (radius for a blowhole), and its height
    pub half: Vec2, pub top: f32, pub hp: f32 }
pub const fn rule_of(k: Spring) -> SpringRule { match k {
    Spring::Trampoline => SpringRule { up: 21.0, glide: false, half: vec2(1.5, 1.1), top: 0.48, hp: f32::INFINITY }, Spring::Pad => SpringRule { up: 60.0, glide: true, half: vec2(0.8, 0.8), top: 0.2, hp: 200.0 },
    Spring::Blowhole => SpringRule { up: 38.0, glide: true, half: vec2(1.5, 1.5), top: 0.34, hp: f32::INFINITY }, Spring::Flue => SpringRule { up: 38.0, glide: true, half: vec2(1.0, 1.5), top: 0.0, hp: f32::INFINITY } } }
/// A blowhole: seconds from one jet to the next, how long it gurgles before, how long it blows.
pub const BLOW: (f32, f32, f32) = (10.0, 1.4, 1.1);
/// Middle of the grate in the mesh `north/flue_crown`, and how much it rises per metre towards +X.
pub(crate) const FLUE_MID: Vec3 = vec3(5.142, 0.658, 0.0);
const FLUE_RISE: f32 = 0.128;
/// Pads that stand at the same time; past that the oldest goes.
pub(crate) const PADS: usize = 40;
/// Seconds in which the same body is not thrown again, and in which it falls without harm.
const AGAIN: f32 = 0.35;
const LOFT: f32 = 9.0;
/// How far the drawn pad stands over the ground, so that no blade of grass comes through its deck.
pub(crate) const LIFT: f32 = 0.07;
/// Height over the ground from which the glider opens.
const OPEN: f32 = 5.0;

#[derive(Clone, Copy, Debug)]
pub struct SpringSpot { pub kind: Spring, pub pos: Vec3, pub yaw: f32 }
pub struct Device { pub kind: Spring, pub pos: Vec3, pub rot: Quat, pub hp: f32, pub dead: bool, /// 1 when it threw somebody, then falling
    pub kick: f32, /// what stands beside it, an index into the models
    beside: Option<usize>, /// when it was set down, for the oldest
    age: u64, cols: Vec<ColliderId> }
impl Device {
    /// Seconds into the round of a blowhole, each with its own beat.
    fn beat(&self, time: f32) -> f32 { (time + self.pos.x * 0.37 + self.pos.z * 0.61).rem_euclid(BLOW.0) }
    /// Does it throw now?
    pub fn live(&self, time: f32) -> bool { !self.dead && (self.kind != Spring::Blowhole || self.beat(time) < BLOW.2) }
    fn over(&self, p: Vec3, vy: f32) -> bool { let r = rule_of(self.kind); let l = self.rot.inverse() * (p - self.pos); let deep = (-vy * DT * 2.0).max(0.3); let l = if self.kind == Spring::Flue { l - Vec3::Y * l.x * FLUE_RISE } else { l };
        if self.kind == Spring::Blowhole { l.x.hypot(l.z) < r.half.x && (-0.4..6.0).contains(&l.y) } else { l.x.abs() < r.half.x && l.z.abs() < r.half.y && (r.top - 0.15..r.top + deep).contains(&l.y) } }
}
#[derive(Default)]
pub struct Springs { pub list: Vec<Device>, /// how many of them came with the island; the rest are pads
    pub fixed: usize }
fn shapes(k: Spring) -> [Shape; 1] { let r = rule_of(k); [Shape::boxy(vec3(0.0, r.top * 0.5, 0.0), vec3(r.half.x * 2.0 + 0.2, r.top, r.half.y * 2.0 + 0.2))] }
/// How far in front of him the pad stands when he looks over the ground, metres: nearer, his own back hides it from him.
const AHEAD: f32 = 3.2;
impl Springs {
    pub fn new(sim: &mut Sim, spots: &[SpringSpot]) -> Springs { let mut s = Springs { list: Vec::with_capacity(spots.len() + PADS), fixed: spots.len() }; for q in spots { s.add(sim, q.kind, q.pos, Quat::from_rotation_y(q.yaw)) } s }
    fn add(&mut self, sim: &mut Sim, kind: Spring, pos: Vec3, rot: Quat) {
        let k = self.list.iter().position(|d| d.dead).unwrap_or(self.list.len()); self.put(sim, k, kind, pos, rot)
    }
    fn put(&mut self, sim: &mut Sim, k: usize, kind: Spring, pos: Vec3, rot: Quat) {
        let own = Owner::Prop(SPRINGS + k as u32);
        // the collar of a blowhole: two steps, each low enough to walk up
        let cols = if kind == Spring::Flue { vec![] } else if kind == Spring::Blowhole { [(2.3, 0.16, 0.0), (2.3, 0.16, 0.785), (1.5, 0.36, 0.0), (1.5, 0.36, 0.785)].iter().map(|&(w, h, y)| sim.phys.add(&Shape::boxy(Vec3::Y * h * 0.5, vec3(w, h, w)), pos, rot * Quat::from_rotation_y(y), 1.0, own)).collect() } else { sim.phys.add_all(&shapes(kind), pos, rot, 1.0, own) };
        let mut cols = cols; let beside = (kind == Spring::Trampoline && crate::company::COMPANY).then(|| if crate::company::cold(&sim.world, pos) { models::WITH_SKIS } else { models::WITH_SHOES });
        if beside == Some(models::WITH_SHOES) { let (c, d) = crate::company::CRATE; cols.push(sim.phys.add(&Shape::boxy(c, d), pos, rot, 1.0, own)) }
        let d = Device { kind, pos, rot, hp: rule_of(kind).hp, dead: false, kick: 0.0, beside, age: sim.tick, cols }; if k < self.list.len() { self.list[k] = d } else { self.list.push(d) }
    }
    fn drop(&mut self, sim: &mut Sim, k: usize, changed: &mut Vec<(Vec3, Vec3)>) {
        let d = &mut self.list[k]; if d.dead { return } d.dead = true; for c in d.cols.drain(..) { sim.phys.remove(c) } let p = d.pos; if changed.len() < 64 { changed.push((p - Vec3::splat(1.6), p + Vec3::splat(1.6))) } sim.events.push(GameEvent::Sandbox(SandboxEvent::PadBroken { pos: p }));
    }
    /// A pad in place `k` of its room, or an empty place, as another machine says.
    pub(crate) fn hear(&mut self, sim: &mut Sim, k: usize, pad: Option<(Vec3, Quat)>, changed: &mut Vec<(Vec3, Vec3)>) {
        if k >= PADS { return } let k = self.fixed + k; if pad.is_none() && self.list.len() <= k { return }
        while self.list.len() <= k { self.list.push(Device { kind: Spring::Pad, pos: Vec3::ZERO, rot: Quat::IDENTITY, hp: 0.0, dead: true, kick: 0.0, beside: None, age: 0, cols: vec![] }) }
        for c in std::mem::take(&mut self.list[k].cols) { sim.phys.remove(c) } let mut far = |p: Vec3| if changed.len() < 64 { changed.push((p - Vec3::splat(1.6), p + Vec3::splat(1.6))) }; if !self.list[k].dead { far(self.list[k].pos) } self.list[k].dead = true; if let Some((p, q)) = pad { far(p); self.put(sim, k, Spring::Pad, p, q) }
    }
    pub(crate) fn coast(&mut self) { for d in &mut self.list { d.kick = (d.kick - if d.kind == Spring::Trampoline { DT / crate::bounce::SWING } else { DT * 4.0 }).max(0.0) } }
    pub(crate) fn listen(&mut self, sim: &mut Sim, changed: &mut Vec<(Vec3, Vec3)>) {
        self.coast(); let n = self.list.len();
        for j in 0..sim.prop_hits.len() { let h = sim.prop_hits[j]; let Some(k) = h.prop.checked_sub(SPRINGS).map(|k| k as usize).filter(|k| *k < n) else { continue }; self.list[k].hp -= h.dmg }
        for k in 0..n { let d = &self.list[k]; if d.dead { continue } let look = (sim.tick + k as u64 * 7) % 30 == 0;
            // whatever it stood on is gone
            let bare = d.kind == Spring::Pad && look && sim.phys.raycast(d.pos + d.rot * Vec3::Y * 0.1, d.rot * -Vec3::Y, 0.5, |o| o == Owner::Prop(SPRINGS + k as u32)).is_none();
            if d.hp <= 0.0 || bare { self.drop(sim, k, changed); continue } if d.kind != Spring::Blowhole { continue }
            let (now, was) = (d.beat(sim.time), d.beat(sim.time - DT)); let gurgle = BLOW.0 - BLOW.1; let pos = d.pos;
            if now < was { sim.events.push(GameEvent::Sandbox(SandboxEvent::Blowhole { pos, jet: true, secs: BLOW.2 })) } else if was < gurgle && now >= gurgle { sim.events.push(GameEvent::Sandbox(SandboxEvent::Blowhole { pos, jet: false, secs: BLOW.1 })) } }
    }
    /// The device under these feet, or that they fall on within two ticks.
    fn under(&self, p: Vec3, vy: f32, time: f32) -> Option<usize> { self.list.iter().position(|d| (d.pos.x - p.x).abs() < 2.0 && (d.pos.z - p.z).abs() < 2.0 && d.live(time) && d.over(p, vy)) }
    pub fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for d in &self.list { if d.dead || d.pos.distance_squared(eye) > range * range * 6.0 { continue } let m = match d.kind { Spring::Trampoline => { if let Some(b) = d.beside { f(b, d.pos, d.rot, 1.0) } f(crate::bounce::cloth_at((1.0 - d.kick) * crate::bounce::SWING), d.pos, d.rot, 1.0); models::TRAMPOLINE } Spring::Pad => models::PAD, Spring::Blowhole => models::BLOWHOLE, Spring::Flue => continue };
            f(m, d.pos + if d.kind == Spring::Pad { d.rot * Vec3::Y * (LIFT + 0.1 * d.kick) } else { Vec3::ZERO }, d.rot, 1.0) }
    }
    /// The wet ground round a blowhole and the steam that thickens before the jet.
    pub(crate) fn ambience(&self, time: f32, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        for (k, d) in self.list.iter().enumerate() { if d.kind == Spring::Blowhole && !d.dead && d.pos.distance_squared(eye) < range * range { f(Ambience { key: 0x7500_0000 + k as u32, kind: AmbienceKind::Blowhole, pos: d.pos, dir: Vec3::Y, size: 2.8, k: d.beat(time) / BLOW.0 }) } }
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for d in &self.list { u(d.dead as u64 | (d.hp.to_bits() as u64) << 32); u(d.pos.x.to_bits() as u64 | (d.pos.z.to_bits() as u64) << 32) } }
}
impl Sandbox {
    /// Before the step, for everybody on foot or in the air: throws, and opens the glider for whoever was thrown high.
    pub(crate) fn spring(&mut self, sim: &mut Sim, i: usize, inp: &mut InputFrame) {
        let b = &mut self.bodies[i]; b.shot = (b.shot - DT).max(0.0); let m = &sim.actors[i].mv; let (p, v) = (m.pos, m.vel);
        if b.busy == Busy::Free && matches!(sim.phase, Phase::Playing | Phase::Transport) {
            if let Some(&base) = self.rifts.iter().find(|&&q| (p - q - Vec3::Y * 0.55).length_squared() < 1.45 * 1.45) {
                let exit = base + Vec3::Y * 155.0 + yaw_dir(inp.yaw) * 12.0;
                let a = &mut sim.actors[i];
                a.mv = pal_move::MoveState::spawn(exit, inp.yaw, MoveMode::Skydive);
                a.mv.drop_from_transport(yaw_dir(inp.yaw) * 20.0);
                a.build_piece = None;
                b.loft = 0.0; b.fling = 0.0; b.soft = 0.0;
                inp.jump_pressed = false;
                sim.events.push(GameEvent::Shockwave { pos: base + Vec3::Y, radius: 3.0 });
                sim.events.push(GameEvent::Shockwave { pos: exit, radius: 4.0 });
                return
            }
        }
        if b.loft > 0.0 { b.loft -= DT; if m.grounded && b.shot <= 0.0 || m.swimming { b.loft = 0.0 }
            else if (inp.jump_pressed || sim.actors[i].bot && v.y < 1.0) && b.busy == Busy::Free && sim.actors[i].build_piece.is_none() && open_air(sim, p) { b.loft = 0.0; b.fling = 0.0; b.soft = 0.0; inp.jump_pressed = true; sim.actors[i].mv.mode = MoveMode::Skydive; return } }
        if b.shot > 0.0 || v.y > 1.5 || matches!(b.busy, Busy::Ride(_) | Busy::Hook(_)) { return } let Some(k) = self.springs.under(p, v.y, sim.time) else { return };
        let d = &mut self.springs.list[k]; let r = rule_of(d.kind); d.kick = 1.0; let pad = d.kind != Spring::Trampoline; let wish = yaw_right(inp.yaw) * inp.mv.x + yaw_dir(inp.yaw) * inp.mv.y; // a trampoline brakes and leaves the steering to the legs, so that one can stay on it
        let h = if pad { (xz(v) * 1.1 + xz(wish) * 2.0).clamp_length_max(11.0) } else { xz(v) * 0.25 + xz(wish) * 1.5 };
        let b = &mut self.bodies[i]; b.shot = AGAIN; b.soft = LOFT; b.fling = if pad { grapple::FLING } else { 0.0 }; b.loft = if r.glide { LOFT } else { 0.0 }; inp.jump_pressed = false;
        let m = &mut sim.actors[i].mv; m.vel = vec3(h.x, r.up, h.y); m.grounded = false; m.swimming = false; m.coyote = 0.0; m.jump_buf = 0.0; m.crouch = false; m.fall_from = p.y; let vel = m.vel;
        sim.events.push(GameEvent::Sandbox(SandboxEvent::Launched { actor: i as u32, pos: p, vel, pad }));
    }
    /// Jump opens the glider now: for the hint.
    pub(crate) fn may_glide(&self, sim: &Sim, id: ActorId) -> bool { let (Some(b), Some(a)) = (self.bodies.get(id as usize), sim.actors.get(id as usize)) else { return false }; b.loft > 0.0 && a.alive && a.mv.mode == MoveMode::Ground && !a.mv.grounded && open_air(sim, a.mv.pos) }
    /// Thrown high by a pad or a blowhole and not down again: the body falls free, the hands are empty of a pad.
    pub fn thrown(&self, sim: &Sim, id: ActorId) -> bool { let (Some(b), Some(a)) = (self.bodies.get(id as usize), sim.actors.get(id as usize)) else { return false }; b.loft > 0.0 && b.loft < LOFT - 0.12 && a.alive && a.mv.mode == MoveMode::Ground && !a.mv.grounded && !a.mv.swimming }
    /// Where a pad held by `a` would stand, and whether it may.
    pub fn pad_spot(&self, sim: &Sim, a: &Actor, yaw: f32, pitch: f32) -> (Vec3, Quat, bool) {
        let eye = a.mv.eye(); let turn = Quat::from_rotation_y(yaw); let own = |o: Owner| matches!(o, Owner::Prop(p) if p >= SPRINGS && p < SPRINGS + (1 << 16));
        let at = sim.phys.raycast(eye, look_dir(yaw, pitch.min(-0.05)), 4.5, own).filter(|h| h.nrm.y > 0.8).map_or_else(|| { let d = yaw_dir(yaw); let free = sim.phys.raycast(a.mv.pos + Vec3::Y, d, AHEAD, own).map_or(AHEAD, |h| (h.t - 0.1).max(0.0)); a.mv.pos + d * free }, |h| h.pos); let Some(h) = sim.phys.raycast(vec3(at.x, at.y.max(a.mv.pos.y) + 0.9, at.z), -Vec3::Y, 3.0, own) else { return (at, turn, false) };
        let q = Quat::from_rotation_arc(Vec3::Y, h.nrm.normalize_or(Vec3::Y)) * turn; let e = rule_of(Spring::Pad).half.x + 0.05;
        let flat = h.nrm.y > 0.85 && [(e, e), (-e, e), (e, -e), (-e, -e)].iter().all(|c| sim.phys.raycast(h.pos + q * vec3(c.0, 0.5, c.1), q * -Vec3::Y, 0.75, own).is_some());
        let mut buf = Vec::with_capacity(8); sim.phys.capsule_contacts(h.pos + Vec3::Y * 1.0, h.pos + Vec3::Y * 5.0, 0.6, &mut buf, |_| false); let apart = self.springs.list.iter().all(|d| d.dead || d.pos.distance_squared(h.pos) > 2.2 * 2.2); let dry = sim.water_level(h.pos.x, h.pos.z).map_or(true, |l| h.pos.y > l - 0.1);
        (h.pos, q, flat && buf.is_empty() && apart && dry)
    }
    pub(crate) fn pad_place(&mut self, sim: &mut Sim, i: usize, inp: &InputFrame) {
        let a = &sim.actors[i]; let (p, q, ok) = self.pad_spot(sim, a, inp.yaw, inp.pitch); if !ok || !a.mv.grounded { sim.events.push(GameEvent::BuildDenied { actor: i as u32 }); self.bodies[i].wait = 0.2; return }
        let s = &mut self.springs; let old = |d: &&(usize, u64)| d.1; let v: Vec<(usize, u64)> = s.list.iter().enumerate().filter(|(_, d)| !d.dead && d.kind == Spring::Pad).map(|(k, d)| (k, d.age)).collect(); if v.len() >= PADS { if let Some(k) = v.iter().min_by_key(old) { s.drop(sim, k.0, &mut self.changed) } }
        self.springs.add(sim, Spring::Pad, p, q); if self.changed.len() < 64 { self.changed.push((p - Vec3::splat(1.6), p + Vec3::splat(1.6))) } self.bodies[i].wait = 0.5;
        let a = &mut sim.actors[i]; let k = (a.selected as usize).wrapping_sub(1); if let Some(s) = a.slots.get_mut(k) { if let Some(st) = s { st.count = st.count.saturating_sub(1); if st.count == 0 { *s = None } } } sim.events.push(GameEvent::Sandbox(SandboxEvent::PadPlaced { actor: i as u32, pos: p }));
    }
}
fn open_air(sim: &Sim, p: Vec3) -> bool { sim.phys.raycast(p + Vec3::Y * 0.3, -Vec3::Y, OPEN, |_| false).is_none() && sim.water_level(p.x, p.z).map_or(true, |l| p.y - l > OPEN) }
