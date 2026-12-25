//! The grappler: aim, fire, the hook flies straight and bites into whatever it meets, and the line pulls its owner there fast. Letting go keeps the
//! speed. A bite costs one charge, a miss nothing. The item itself (model, hands, rarity, loot) is the Arsenal's; `Stack::mag` holds the charges.
use crate::*;
use pal_core::phys::Owner;

/// Metres of line, and how fast the hook flies out and comes back empty.
pub const LINE: f32 = 60.0;
pub(crate) const FLY: f32 = 130.0;
const HOME: f32 = 0.3;
/// Speed of the winch, how fast it gets there, and the pull of gravity that is left while the line is taut.
pub const PULL: f32 = 25.0;
const RAMP: f32 = 95.0;
const SAG: f32 = 0.35;
/// Steering across the line: this is the swing.
const SWING: f32 = 22.0;
const SIDE: f32 = 13.0;
/// The line lets go by itself this close to the hook, after this long, or when the body has stuck for this long.
const NEAR: f32 = 1.9;
const LONGEST: f32 = 4.5;
const STUCK: f32 = 0.45;
/// Nearer than this there is nothing to pull.
const SHORT: f32 = 3.0;
/// Seconds between two shots.
const AGAIN: f32 = 0.35;
/// How long the air carries somebody who let go at speed.
pub(crate) const FLING: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hook { /// on its way; metres of line left
    Out(f32), /// in something, with its normal
    Bite(Vec3), /// at the wall: up and over its edge to this spot, on the way past `Shot::was`
    Over(Vec3), /// coming back empty
    Back }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot { pub stage: Hook, /// where the hook is, and the way it flew
    pub at: Vec3, pub dir: Vec3, /// seconds in this stage
    pub t: f32, pub v: Vec3, was: Vec3, best: f32, since: f32 }
/// Numbers of a shot, for other machines.
pub(crate) const SHOT: usize = 19;
impl Shot {
    pub(crate) fn pack(&self) -> [f32; SHOT] { let (k, q) = match self.stage { Hook::Out(l) => (0.0, vec3(l, 0.0, 0.0)), Hook::Bite(n) => (1.0, n), Hook::Over(p) => (2.0, p), Hook::Back => (3.0, Vec3::ZERO) }; let (a, d, v, w) = (self.at, self.dir, self.v, self.was); [k, q.x, q.y, q.z, a.x, a.y, a.z, d.x, d.y, d.z, self.t, v.x, v.y, v.z, w.x, w.y, w.z, self.best, self.since] }
    pub(crate) fn unpack(n: &[f32; SHOT]) -> Shot { let q = vec3(n[1], n[2], n[3]); Shot { stage: match n[0] as u8 { 0 => Hook::Out(n[1].clamp(0.0, LINE)), 1 => Hook::Bite(q.normalize_or(Vec3::Y)), 2 => Hook::Over(q), _ => Hook::Back }, at: vec3(n[4], n[5], n[6]), dir: vec3(n[7], n[8], n[9]).normalize_or(Vec3::NEG_Z), t: n[10], v: held(vec3(n[11], n[12], n[13])), was: vec3(n[14], n[15], n[16]), best: n[17], since: n[18] } }
    /// One tick for the eye alone. False once the line is in.
    pub(crate) fn coast(&mut self) -> bool { self.t += DT; if let Hook::Out(l) = &mut self.stage { let d = (FLY * DT).min(*l); *l -= d; self.at += self.dir * d } self.stage != Hook::Back || self.t < HOME }
}

impl Sandbox {
    /// Holds a grappler, and the hands do nothing else than shoot it.
    fn has_hook(&self, a: &Actor) -> bool { self.gear.grappler.is_some() && a.held() == self.gear.grappler && a.build_piece.is_none() && a.edit.is_none() && matches!(a.action.kind, ActionKind::None | ActionKind::Fire) }
    pub(crate) fn can_hook(&self, a: &Actor) -> bool { self.has_hook(a) && a.action.kind == ActionKind::None && a.held_stack().is_some_and(|s| s.mag > 0) }
    /// From the shoulder to what the crosshair is on. The hook then takes the first thing in its way.
    fn line_of(sim: &Sim, a: &Actor, yaw: f32, pitch: f32) -> (Vec3, Vec3) {
        let mut mv = a.mv.clone(); mv.yaw = yaw; mv.pitch = pitch; let from = mv.pos + Vec3::Y * lerp(1.45, 1.0, a.crouch_t) + yaw_right(yaw) * 0.2; let (o, d, _) = pal_move::aim(&mv, a.ads, &sim.phys, 0.1);
        let o = o + d * (from - o).dot(d).max(0.0); let p = o + d * sim.phys.raycast(o, d, LINE, |_| false).map_or(LINE, |h| h.t); let v = p - from; let l = v.length(); (from, if l < 0.5 || v.dot(d) < l * 0.35 { d } else { v / l })
    }
    /// What the hook would bite now: the point and its normal. For the crosshair, and for bots.
    pub fn bite(sim: &Sim, a: &Actor, yaw: f32, pitch: f32) -> Option<(Vec3, Vec3)> { let (o, d) = Self::line_of(sim, a, yaw, pitch); let h = sim.phys.raycast(o, d, LINE, |_| false)?; (h.t >= SHORT && Self::holds(sim, a, h.pos, h.nrm, d)).then_some((h.pos, h.nrm)) }
    /// The hook bites here. Not under water, and under a ceiling only where there is a way out and up: nobody is to end hanging against it.
    fn holds(sim: &Sim, a: &Actor, at: Vec3, n: Vec3, dir: Vec3) -> bool { !wet(sim, at) && (n.y > -0.5 || Self::lip(sim, a, at, dir).is_some()) }
    pub(crate) fn hook_shoot(&mut self, sim: &mut Sim, i: usize, inp: &InputFrame) {
        let a = &sim.actors[i]; let (from, dir) = Self::line_of(sim, a, inp.yaw, inp.pitch); let pos = a.mv.pos;
        // a shot like any other, and it lasts as long as the hook is out: that is what holds the arm up along the view
        let a = &mut sim.actors[i]; a.action = Action { kind: ActionKind::Fire, t: 0.0, dur: LONGEST + 5.0, seq: a.action.seq.wrapping_add(1) };
        self.bodies[i].busy = Busy::Hook(Shot { stage: Hook::Out(LINE), at: from, dir, t: 0.0, v: Vec3::ZERO, was: pos, best: f32::MAX, since: 0.0 });
        sim.events.push(GameEvent::Sandbox(SandboxEvent::HookShot { actor: i as u32, pos: from, vel: dir * FLY }));
    }
    /// One tick with the hook out. `press` = fire went down this tick.
    pub(crate) fn hook_step(&mut self, sim: &mut Sim, i: usize, mut s: Shot, inp: &mut InputFrame, press: bool) {
        let a = &sim.actors[i]; let away = !self.has_hook(a) || inp.select_slot.is_some_and(|s| s != a.selected) || inp.slot_delta != 0 || inp.drop_pressed || inp.build_toggle || inp.build_piece.is_some() || inp.edit_pressed;
        if away { self.stop(sim, i); return }
        inp.fire = false; inp.fire_pressed = false; inp.reload_pressed = false; s.t += DT; let actor = i as u32; let tick = (sim.tick + i as u64) % 6 == 0;
        match s.stage {
            Hook::Out(left) => { let step = (FLY * DT).min(left); let hit = sim.phys.raycast(s.at, s.dir, step, |_| false);
                match hit { Some(h) => { s.at = h.pos; if LINE - left + h.t < SHORT || !Self::holds(sim, a, h.pos, h.nrm, s.dir) { self.hook_miss(sim, i, s); return }
                        let a = &mut sim.actors[i]; let k = (a.selected as usize).wrapping_sub(1); if let Some(Some(st)) = a.slots.get_mut(k) { st.mag = st.mag.saturating_sub(1) }
                        // off the ground at once, or the feet would drag
                        let mut v = a.mv.vel; if a.mv.grounded { v.y = v.y.max(4.5) } if a.mv.swimming { v.y = v.y.max(6.0) } a.placement = None; let d = h.pos.distance(a.center());
                        s = Shot { stage: Hook::Bite(h.nrm), t: 0.0, v, was: a.mv.pos, best: d, since: 0.0, ..s }; sim.events.push(GameEvent::Sandbox(SandboxEvent::HookBite { actor, pos: h.pos, nrm: h.nrm })) }
                    None => { s.at += s.dir * step; let left = left - step; if left <= 0.0 { self.hook_miss(sim, i, s); return } s.stage = Hook::Out(left) } } }
            Hook::Back => { if s.t >= HOME { self.bodies[i].busy = Busy::Free; return } }
            Hook::Over(q) => { let m = &sim.actors[i].mv; let to = q - m.pos; let h = xz(to); let l = h.length(); let up = to.y + 0.2;
                if l < 0.45 && up < 0.3 || s.t > 1.5 || inp.jump_pressed { s.v = if l > 0.05 { vec3(h.x / l * 4.0, 0.0, h.y / l * 4.0) } else { Vec3::ZERO }; let up = if inp.jump_pressed { 4.0 } else { 0.0 }; inp.jump_pressed = false; self.hook_off(sim, i, s, up); return }
                // below the edge: first out from under whatever sticks out, then up beside it, then across
                if up > 0.35 { let o = xz(s.was - m.pos); let far = o.length(); let k = 9.0 / far.max(0.9); s.v = vec3(o.x * k, if far > 0.5 { 0.5 } else { (up * 14.0).min(13.0) }, o.y * k) } else { let k = 7.5 / l.max(0.3); s.v = vec3(h.x * k, (up * 14.0).clamp(-3.0, 13.0), h.y * k) } Self::tow(sim, i, s.v, inp) }
            Hook::Bite(n) => { let a = &sim.actors[i]; let c = a.center(); let to = s.at + n * 0.45 - c; let d = to.length();
                // jumping, or fire once more, lets go with all the speed there is
                if inp.jump_pressed || press && s.t > 0.1 || inp.crouch_pressed { let up = if inp.jump_pressed { 4.0 } else { 0.0 }; inp.jump_pressed = false; inp.jump = false; inp.crouch_pressed = false; self.hook_off(sim, i, s, up); return }
                if (d < NEAR || s.since > STUCK && d < 5.0) && n.y < 0.5 { if let Some((was, q)) = Self::edge(sim, a, s.at, n).map(|q| (a.mv.pos, q)).or_else(|| Self::lip(sim, a, s.at, s.dir)) { self.bodies[i].busy = Busy::Hook(Shot { stage: Hook::Over(q), t: 0.0, was, ..s }); inp.mv = Vec2::ZERO; return } }
                if d < NEAR { // nothing to stand on: let go at the hook
                    let k = if n.y > 0.7 { 0.55 } else { 0.4 }; s.v = vec3(s.v.x * k, s.v.y.max(0.0) * 0.35, s.v.z * k); self.hook_off(sim, i, s, 5.0); return }
                if d < s.best - 0.25 { s.best = d; s.since = 0.0 } else { s.since += DT }
                let gone = tick && !sim.phys.raycast(s.at - s.dir * 0.4, s.dir, 1.0, |_| false).is_some_and(|h| h.t < 0.95);
                let cut = tick && sim.phys.raycast(c, (s.at - c) / s.at.distance(c).max(0.1), (s.at.distance(c) - 0.8).max(0.0), |_| false).is_some_and(|h| matches!(h.owner, Owner::Piece(_)));
                if gone || cut || s.since > STUCK || s.t > LONGEST { self.hook_off(sim, i, s, 0.0); return }
                // what the walls left of the speed, then the winch along the line and the swing across it
                let m = &a.mv; if s.t > DT * 1.5 { let real = (m.pos - s.was) / DT; if real.length_squared() < s.v.length_squared() { s.v = real } }
                let n = to / d; let along = s.v.dot(n); let mut side = s.v - n * along; let wish = yaw_right(inp.yaw) * inp.mv.x + yaw_dir(inp.yaw) * inp.mv.y; let f = wish * SWING - Vec3::Y * pal_move::GRAVITY * SAG; side += (f - n * f.dot(n)) * DT; side = (side * (-1.1 * DT).exp()).clamp_length_max(SIDE);
                s.v = n * (along.max(0.0) + RAMP * DT).min(PULL) + side; s.was = m.pos; Self::tow(sim, i, s.v, inp) }
        }
        self.bodies[i].busy = Busy::Hook(s);
    }
    /// Moves the body with `v` for this tick; the hands are taken.
    fn tow(sim: &mut Sim, i: usize, v: Vec3, inp: &mut InputFrame) {
        let m = &mut sim.actors[i].mv; m.vel = held(v); m.vel.y += pal_move::GRAVITY * DT * 0.5; m.carried = true; m.grounded = false; m.swimming = false; m.coyote = 0.0; m.jump_buf = 0.0; m.crouch = false; m.fall_from = m.pos.y;
        inp.mv = Vec2::ZERO; inp.jump = false; inp.jump_pressed = false; inp.sprint = false; inp.use_held = false; inp.use_pressed = false;
    }
    /// A place to stand behind the edge above the hook, if one is near and free.
    fn edge(sim: &Sim, a: &Actor, at: Vec3, n: Vec3) -> Option<Vec3> {
        let back = vec3(-n.x, 0.0, -n.z).normalize_or_zero(); if back == Vec3::ZERO { return None } let top = at + back * 0.55 + Vec3::Y * 2.6; let h = sim.phys.raycast(top, -Vec3::Y, 3.4, |_| false)?; if h.nrm.y < 0.75 || h.pos.y < a.mv.pos.y { return None }
        let free = |p: Vec3| { let mut c = Vec::with_capacity(4); sim.phys.capsule_contacts(p + Vec3::Y * 0.5, p + Vec3::Y * 1.45, 0.34, &mut c, |o| o == Owner::Terrain); c.is_empty() };
        let head = a.mv.pos + Vec3::Y * 1.4; let roofed = sim.phys.raycast(head, Vec3::Y, (h.pos.y + 0.5 - head.y).max(0.0), |_| false).is_some();
        (!roofed && free(h.pos) && free(vec3(a.mv.pos.x, h.pos.y, a.mv.pos.z))).then_some(h.pos)
    }
    /// The hook sits under something that sticks out: the way out from under it and the place to stand on top, at most 3 m out and 3 m up.
    fn lip(sim: &Sim, a: &Actor, at: Vec3, dir: Vec3) -> Option<(Vec3, Vec3)> {
        let out = vec3(-dir.x, 0.0, -dir.z).normalize_or_zero(); if out == Vec3::ZERO { return None } let low = at - Vec3::Y * 0.4;
        let r = (1..=8).map(|k| k as f32 * 0.4).find(|&r| sim.phys.raycast(low + out * (r - 0.4), out, 0.4, |_| false).is_none() && sim.phys.raycast(low + out * r, Vec3::Y, 4.0, |_| false).is_none())?;
        let h = sim.phys.raycast(low + out * (r - 0.85) + Vec3::Y * 3.6, -Vec3::Y, 3.6, |_| false)?; if h.nrm.y < 0.75 || h.pos.y < a.mv.pos.y { return None } let way = low + out * (r + 0.5);
        let mut c = Vec::with_capacity(4); let mut free = |p: Vec3| { c.clear(); sim.phys.capsule_contacts(p + Vec3::Y * 0.5, p + Vec3::Y * 1.45, 0.34, &mut c, |o| o == Owner::Terrain); c.is_empty() }; let up = h.pos.y - a.mv.pos.y;
        (free(h.pos) && (0..=4).all(|k| free(vec3(way.x, a.mv.pos.y + up * k as f32 * 0.25, way.z)))).then_some((way, h.pos))
    }
    /// The arm may come down: the shot is over.
    fn lower(a: &mut Actor) { if a.action.kind == ActionKind::Fire { a.action.kind = ActionKind::None; a.action.t = 0.0 } }
    fn hook_miss(&mut self, sim: &mut Sim, i: usize, s: Shot) { Self::lower(&mut sim.actors[i]); self.bodies[i].busy = Busy::Hook(Shot { stage: Hook::Back, t: 0.0, ..s }); sim.events.push(GameEvent::Sandbox(SandboxEvent::HookMiss { actor: i as u32, pos: s.at })) }
    /// The line lets go: the body flies on. Also when its owner needs the hands or falls.
    pub(crate) fn hook_off(&mut self, sim: &mut Sim, i: usize, s: Shot, up: f32) {
        self.bodies[i].busy = Busy::Free; self.bodies[i].wait = AGAIN; let Some(kind) = self.gear.grappler else { return }; let actor = i as u32; let a = &mut sim.actors[i]; Self::lower(a);
        // the last charge is spent: the empty thing goes
        if a.alive { for q in a.slots.iter_mut() { if q.is_some_and(|q| q.item == kind && q.mag == 0) { *q = None } } }
        if !matches!(s.stage, Hook::Bite(_) | Hook::Over(_)) { sim.events.push(GameEvent::Sandbox(SandboxEvent::HookMiss { actor, pos: s.at })); return }
        let v = vec3(s.v.x, s.v.y + up, s.v.z); if a.alive && a.mv.mode == MoveMode::Ground { a.mv.vel = v; a.mv.grounded = false; a.mv.fall_from = a.mv.pos.y; self.bodies[i].soft = line::SOFT; self.bodies[i].fling = FLING }
        sim.events.push(GameEvent::Sandbox(SandboxEvent::HookOff { actor, pos: a.mv.pos, vel: v }));
    }
    /// After letting go of a line at speed, the air carries: holding forward steers instead of braking down to a run.
    pub(crate) fn fling(&mut self, sim: &mut Sim, i: usize, inp: &mut InputFrame) {
        let b = &mut self.bodies[i]; if b.fling <= 0.0 { return } b.fling -= DT; let m = &mut sim.actors[i].mv; let h = xz(m.vel); let sp = h.length();
        if m.grounded || m.swimming || m.mode != MoveMode::Ground || sp < 7.0 { b.fling = 0.0; return }
        let wish = xz(yaw_right(inp.yaw) * inp.mv.x + yaw_dir(inp.yaw) * inp.mv.y); let h = (h + wish * 14.0 * DT).clamp_length_max(sp) * (1.0 - 0.22 * DT); let v = held(vec3(h.x, m.vel.y, h.y)); m.vel = v; inp.mv = Vec2::ZERO; inp.sprint = false;
    }

    // ---------------- what the app reads ----------------
    pub fn hooked(&self, id: ActorId) -> Option<&Shot> { match self.bodies.get(id as usize) { Some(Body { busy: Busy::Hook(s), .. }) => Some(s), _ => None } }
    /// Where the line leaves the gun this frame, once the body is posed.
    pub fn set_muzzle(&mut self, id: ActorId, p: Vec3) { self.set_tip(id, p) }
    pub(crate) fn hook_hud(&self, sim: &Sim, id: ActorId) -> Option<bool> { let a = sim.actors.get(id as usize)?; if !self.can_hook(a) || self.bodies.get(id as usize)?.busy != Busy::Free { return None } let (y, p) = a.view(); Some(Self::bite(sim, a, y, p).is_some()) }
    fn gun_end(&self, i: usize) -> Option<Vec3> { let b = &self.bodies[i]; b.tip.or_else(|| Some(b.feet + Vec3::Y * 1.4)) }
    pub(crate) fn hook_draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for i in 0..self.bodies.len() { let (Some(s), Some(from)) = (self.hooked(i as u32), self.gun_end(i)) else { continue }; if from.distance_squared(eye) > range * range * 4.0 { continue }
            let p = if s.stage == Hook::Back { s.at.lerp(from, smoothstep(0.0, HOME, s.t)) } else { s.at }; let l = from.distance(p); if l < 0.05 { continue } f(models::HOOK, p, pool::along(s.dir), (eye.distance(p) * 0.045).clamp(1.0, 2.2));
            // a wave in the first 0.15 s of the flight, never more than one and a half in all (from behind, more of them look like a spring); it hangs a little and is pulled straight by the bite
            let (wave, sag) = match s.stage { Hook::Out(left) => { let k = 1.0 - smoothstep(0.04, 0.15, (LINE - left) / FLY); ((0.012 * l + 0.06 * k).min(0.22) * k, 0.02 * l) } Hook::Bite(_) => { let k = (-s.t * 9.0).exp(); (0.05 * k, 0.02 * l * k) } Hook::Back => ((0.012 * l).min(0.30), 0.022 * l), Hook::Over(_) => (0.0, 0.0) };
            let n = if wave + sag < 0.004 { 1 } else { ((l / 0.8).ceil() as usize).clamp(4, 100) }; let side = pool::along(p - from) * Vec3::X;
            let at = |k: usize| { let t = k as f32 / n as f32; let w = (t * std::f32::consts::PI).sin(); from.lerp(p, t) + side * ((t * (l * 0.35).clamp(5.0, 9.5) - s.t * 22.0).sin() * wave * w) - Vec3::Y * sag * w };
            for k in 0..n { strand(models::CORD, CLOSE..0.22, FAR, at(k), at(k + 1), eye, f) } }
    }
    pub(crate) fn hook_ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        for i in 0..self.bodies.len() { let (Some(s), Some(p)) = (self.hooked(i as u32), self.gun_end(i)) else { continue }; if matches!(s.stage, Hook::Bite(_) | Hook::Over(_)) && p.distance_squared(eye) < range * range { f(Ambience { key: 0x7200_0000 + i as u32, kind: AmbienceKind::Winch, pos: p, dir: (s.at - p).normalize_or(Vec3::Y), size: 1.0, k: saturate(s.v.length() / PULL) }) } }
    }
}
/// How thick the cord's mesh is, how thick it looks close by, and how much of its distance it is across far away: three and a half lines of a picture of 1100.
pub(crate) const THICK: f32 = 0.032;
const CLOSE: f32 = 0.05;
const FAR: f32 = 0.0032;
/// One straight stretch of cord or fishing line, `size` thick at least and at most, `far` of its distance across. The mesh is scaled as a whole, so longer pieces are also thicker: they grow with the
/// distance from the eye.
pub(crate) fn strand(mesh: usize, size: std::ops::Range<f32>, far: f32, a: Vec3, b: Vec3, eye: Vec3, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
    let whole = a.distance(b); if whole < 1e-3 { return } let q = pool::along(b - a); let mut s = 0.0;
    for _ in 0..160 { let p = a.lerp(b, s / whole); let want = (eye.distance(p) * far).clamp(size.start, size.end) / THICK * 0.5; let left = whole - s; let l = if left < want * 1.5 { left } else { want }; f(mesh, p, q, l / 0.5); s += l; if s > whole - 1e-3 { return } }
}
/// Under the surface: nothing to bite.
fn wet(sim: &Sim, p: Vec3) -> bool { sim.water_level(p.x, p.z).is_some_and(|l| p.y < l - 0.2) }
/// The controller takes air drag back within the step.
fn held(mut v: Vec3) -> Vec3 { let h = xz(v); let l = h.length(); if l > 1e-3 { v.x += h.x / l * 5.0 * DT; v.z += h.y / l * 5.0 * DT } v }
