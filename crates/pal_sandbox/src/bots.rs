//! Bots using the sandbox. `Assist` runs between `AiDirector::think` and `Sandbox::before` and borrows a bot for a few seconds when it is safe and
//! worth it, by writing its InputFrame like any other brain would.
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum Job { #[default] None, /// walking to this piece of food
    Eat(u32), /// out of a blast or fire, along this yaw, until this time
    Flee(f32, f32), /// shooting this fuel tank because somebody stands beside it, until this time
    Shoot(u32, f32), /// standing in, or walking to, a place in the brine; until this time
    Soak(Vec3, f32), /// to the post of a line at this end (0 = a), then along it; until this time
    Line(u32, u8, f32) }
#[derive(Clone, Copy, Debug, Default)]
struct Mind { job: Job, /// has started to eat it
    began: bool, /// no new job before this time
    rest: f32, /// closest it has been to its goal, and when
    best: f32, best_at: f32, yaw: f32 }
/// Time without damage before a bot thinks about food.
const CALM: f32 = 5.0;
pub struct Assist { m: Vec<Mind>, /// totals for tuning
    pub eaten: u32, pub given_up: u32, pub fled: u32, pub tanks_shot: u32, pub soaked: u32, pub rode: u32, rng: Rng }
impl Assist {
    pub fn new(sim: &Sim) -> Assist { Assist { m: vec![Mind::default(); sim.actors.len()], eaten: 0, given_up: 0, fled: 0, tanks_shot: 0, soaked: 0, rode: 0, rng: Rng::new(0xB07 + sim.actors.len() as u64) } }
    pub fn working(&self, id: ActorId) -> bool { self.m.get(id as usize).is_some_and(|m| m.job != Job::None) }
    fn safe(sim: &Sim, i: usize, r: f32) -> bool {
        let a = &sim.actors[i]; if sim.time - a.last_damage_time < CALM || a.in_storm || a.mv.mode != MoveMode::Ground { return false }
        // no eyes through walls: only somebody in plain view counts
        !sim.actors.iter().any(|o| o.alive && o.id != a.id && o.mv.mode == MoveMode::Ground && o.mv.pos.distance_squared(a.mv.pos) < r * r && sim.phys.line_clear(a.mv.eye(), o.center() + Vec3::Y * 0.5, |_| false))
    }
    fn done(&mut self, i: usize, rest: f32, ok: bool) { if ok { self.eaten += 1 } else { self.given_up += 1 } self.m[i].job = Job::None; self.m[i].rest = rest }
    /// `idle(id)` = the brain has nothing urgent to do (pass `&|_| true` when unknown).
    pub fn run(&mut self, sb: &mut Sandbox, sim: &Sim, inputs: &mut [InputFrame], idle: &dyn Fn(ActorId) -> bool) {
        if !matches!(sim.phase, Phase::Playing | Phase::Transport) { return }
        for i in 0..self.m.len().min(sim.actors.len()).min(inputs.len()) {
            let a = &sim.actors[i]; if !a.bot { continue } if !a.alive { self.m[i].job = Job::None; continue }
            // fuel about to blow or ground on fire: nothing is more urgent
            if a.mv.mode == MoveMode::Ground && (sim.tick + i as u64) % 10 == 0 && !matches!(self.m[i].job, Job::Flee(..)) { if let Some(d) = sb.fuel.danger(a.mv.pos) { let y = away(sim, a.mv.pos, d); self.m[i].job = Job::Flee(y, sim.time + 1.4); self.m[i].yaw = a.mv.yaw; self.fled += 1 } }
            match self.m[i].job {
                Job::Flee(y, until) => { let m = &mut self.m[i]; if sim.time > until { m.job = Job::None; m.rest = sim.time + 2.0 } m.yaw = damp_angle(m.yaw, y, 12.0, DT); let w = wrap_angle(y - m.yaw);
                    inputs[i] = InputFrame { yaw: m.yaw, pitch: a.mv.pitch * 0.9, mv: vec2(-w.sin(), w.cos()), sprint: w.abs() < 0.6, ..Default::default() }; continue }
                Job::Shoot(k, until) => { let t = &sb.fuel.tanks[k as usize]; if t.dead || t.fuse.is_some() || sim.time > until || a.gun().is_none() { if t.fuse.is_some() { self.tanks_shot += 1 } self.m[i].job = Job::None; self.m[i].rest = sim.time + 3.0; continue }
                    let (y, p) = aim_angles_in(&a.mv, a.ads, t.mid(), &sim.phys); let m = &mut self.m[i]; m.yaw = damp_angle(m.yaw, y, 8.0, DT); let on = wrap_angle(y - m.yaw).abs() < 0.03; let shoot = on && sim.tick % 12 < 7;
                    inputs[i] = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, p, 8.0, DT), ads: true, fire: shoot, fire_pressed: on && sim.tick % 12 == 0, ..Default::default() }; continue }
                // at most 6.5 s in one place: the AI's own watchdog gives its plan up after 7
                Job::Soak(p, until) => { let there = sb.pools.pool_at(a.mv.pos).is_some(); let look = (sim.tick + i as u64 * 7) % 30 == 0; let over = sim.time > until || a.shield >= 99.0;
                    if over || look && !Self::safe(sim, i, 45.0) { if there { self.soaked += 1 } self.m[i].job = Job::None; self.m[i].rest = sim.time + 5.0; continue }
                    let m = &mut self.m[i]; let to = p - a.mv.pos; let d = xz(to).length(); if there && !m.began { m.began = true; m.job = Job::Soak(p, sim.time + 6.5) }
                    // look around while soaking
                    let y = if d > 1.0 { dir_to_yaw_pitch(to).0 } else { m.yaw + 0.5 }; m.yaw = damp_angle(m.yaw, y, if d > 1.0 { 9.0 } else { 1.5 }, DT); let mut inp = InputFrame { yaw: m.yaw, pitch: a.mv.pitch * 0.9, ..Default::default() };
                    if d > 0.5 { let w = xz(to) / d; inp.mv = vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))) } inputs[i] = inp; continue }
                Job::Line(k, e, until) => { let id = a.id; let l = &sb.lines.lines[k as usize]; let dead = l.dead; let (from, to) = if e == 0 { (l.a, l.b) } else { (l.b, l.a) }; let d = xz(to - from).normalize_or(Vec2::NEG_Y);
                    if let Some(r) = sb.ride(id) { // the brain keeps eyes and trigger; the hands belong to the line
                        self.m[i].began = true; let inp = &mut inputs[i]; let y = inp.yaw; let w = xz(r.dir); inp.mv = vec2(w.dot(xz(yaw_right(y))), w.dot(xz(yaw_dir(y)))); inp.jump_pressed = false; inp.crouch_pressed = false; inp.use_pressed = false; continue }
                    let m = &mut self.m[i]; if m.began { self.rode += 1; m.job = Job::None; m.rest = sim.time + 25.0; continue } if dead || sim.time > until { m.job = Job::None; m.rest = sim.time + 12.0; continue }
                    let to = xz(from) + d * 2.4 - xz(a.mv.pos); let far = to.length(); let y = if far > 1.0 { dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0 } else { dir_to_yaw_pitch(vec3(d.x, 0.0, d.y)).0 }; m.yaw = damp_angle(m.yaw, y, 9.0, DT);
                    let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, 0.1, 6.0, DT), ..Default::default() }; if far > 0.4 { let w = to / far; inp.mv = vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))) }
                    if far < 1.6 { let t = UseTarget { owner: UseOwner::Sandbox, id: line::USE + k }; inp.use_pressed = a.interact == Some(Interact::Other(t)) && sim.tick % 6 == 0; inp.use_held = inp.use_pressed; sb.claim(id) } inputs[i] = inp; continue }
                _ => {} }
            if self.m[i].job == Job::None && (sim.tick + i as u64 * 11) % 45 == 0 && sim.time > self.m[i].rest && a.gun().is_some() && a.build_piece.is_none() && a.action.kind == ActionKind::None { if let Some(k) = tempting(sb, sim, i) { if self.rng.chance(0.4) { self.m[i].job = Job::Shoot(k, sim.time + 1.8); self.m[i].yaw = a.mv.yaw; continue } } }
            // each bot looks around twice a second, spread over the ticks
            let look = (sim.tick + i as u64 * 7) % 30 == 0;
            if self.m[i].job == Job::None {
                // a line that leads towards the next safe circle saves the walk
                if look && sim.time > self.m[i].rest && sim.storm.active && a.mv.grounded && a.action.kind == ActionKind::None && a.interact.is_none() && idle(a.id) && xz(a.mv.pos).distance(sim.storm.next_center) > sim.storm.next_radius * 0.7 { if let Some((k, e)) = lift(sb, sim, a.mv.pos) { if Self::safe(sim, i, 50.0) { self.m[i] = Mind { job: Job::Line(k, e, sim.time + 6.5), yaw: a.mv.yaw, ..Default::default() }; continue } } }
                if !look || sim.time < self.m[i].rest || a.health > 92.0 && a.shield > 90.0 || a.action.kind != ActionKind::None || a.interact.is_some() || !a.mv.grounded || !idle(a.id) { continue }
                if a.shield < 70.0 { if let Some(p) = brine(sb, sim, a.mv.pos) { if Self::safe(sim, i, 60.0) { self.m[i] = Mind { job: Job::Soak(p, sim.time + 7.0), yaw: a.mv.yaw, ..Default::default() }; continue } } }
                let r = if a.health < 60.0 { 22.0 } else { 14.0 };
                let Some((k, p)) = sb.food.nearest(a.mv.pos, r, a.health <= 92.0, a.shield <= 90.0) else { continue };
                if (p.y - a.mv.pos.y).abs() > 2.5 || !Self::safe(sim, i, 60.0) || !walkable(sim, a.mv.pos, p) { self.m[i].rest = sim.time + 4.0; continue }
                self.m[i] = Mind { job: Job::Eat(k), began: false, rest: 0.0, best: f32::MAX, best_at: sim.time, yaw: a.mv.yaw };
            }
            let Job::Eat(k) = self.m[i].job else { continue };
            let danger = look && !Self::safe(sim, i, 45.0);
            if let Busy::Eat { .. } = sb.bodies[i].busy {
                self.m[i].began = true; if danger { self.done(i, sim.time + 6.0, false); continue } // the brain's own input takes over and may end the meal
                inputs[i] = InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }; continue
            }
            if self.m[i].began { self.done(i, sim.time + 0.3, true); continue }
            let f = sb.food.items[k as usize]; let to = f.pos - a.mv.pos; let d = xz(to).length();
            if d < self.m[i].best - 0.3 { self.m[i].best = d; self.m[i].best_at = sim.time }
            if f.gone || danger || sim.time - self.m[i].best_at > 1.6 { self.done(i, sim.time + 6.0, false); continue }
            let (yaw, pitch) = dir_to_yaw_pitch(f.pos + Vec3::Y * 0.1 - a.mv.eye()); let m = &mut self.m[i]; m.yaw = damp_angle(m.yaw, yaw, 9.0, DT);
            let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, if d < 4.0 { pitch } else { -0.15 }, 9.0, DT), ..Default::default() };
            if d > 0.9 { let w = xz(to) / d; inp.mv = vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))) }
            if d < 1.8 { sb.claim(a.id); inp.use_pressed = matches!(a.interact, Some(Interact::Other(t)) if t.owner == UseOwner::Sandbox) && sim.tick % 6 == 0 }
            inputs[i] = inp;
        }
    }
}
/// A straight walk is possible: nothing solid at knee and chest height, no deep water, step or drop on the way.
pub(crate) fn walkable(sim: &Sim, a: Vec3, b: Vec3) -> bool {
    if ![0.65, 1.3].into_iter().all(|h| sim.phys.line_clear(a + Vec3::Y * h, b + Vec3::Y * h, |_| false)) { return false }
    let n = (xz(a).distance(xz(b)) / 1.5).ceil().max(1.0) as i32; let mut y = sim.phys.ground(a.x, a.z);
    for k in 1..=n { let q = a.lerp(b, k as f32 / n as f32); let g = sim.phys.ground(q.x, q.z); if (g - y).abs() > 1.3 || sim.water_level(q.x, q.z).is_some_and(|l| l - g > 0.8) { return false } y = g }
    true
}
/// The way out: of eight directions the clearest one that leads away from `d`.
fn away(sim: &Sim, p: Vec3, d: Vec3) -> f32 {
    let (base, _) = dir_to_yaw_pitch(vec3(p.x - d.x, 0.0, p.z - d.z).normalize_or(Vec3::NEG_Z));
    for k in [0.0, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8] { let y = base + k; if walkable(sim, p, p + yaw_dir(y) * 5.0) { return y } } base
}
/// A sound fuel tank with an enemy beside it, both in plain view and far enough away.
fn tempting(sb: &Sandbox, sim: &Sim, i: usize) -> Option<u32> {
    let a = &sim.actors[i]; let eye = a.mv.eye();
    sb.fuel.tanks.iter().position(|t| { let d = t.pos.distance(a.mv.pos); !t.dead && t.fuse.is_none() && (13.0..60.0).contains(&d)
        && sim.actors.iter().any(|o| o.alive && o.id != a.id && o.mv.mode == MoveMode::Ground && o.mv.pos.distance_squared(t.pos) < 16.0 && sim.phys.line_clear(eye, o.center() + Vec3::Y * 0.5, |_| false))
        && sim.phys.raycast(eye, (t.mid() - eye).normalize_or(Vec3::NEG_Z), d + 3.0, |_| false).is_some_and(|h| h.pos.distance(t.mid()) < 0.9) }).map(|k| k as u32)
}
/// A spot in the nearest ground-level pan that can be walked to in a straight line, off its middle so two bots do not stand on each other.
fn brine(sb: &Sandbox, sim: &Sim, p: Vec3) -> Option<Vec3> {
    let q = sb.pools.pools.iter().filter(|q| q.rate == pool::PAN && q.pos.distance_squared(p) < 28.0 * 28.0).min_by(|a, b| a.pos.distance_squared(p).total_cmp(&b.pos.distance_squared(p)))?;
    let l = q.rot.inverse() * (p - q.pos); let h = q.half * 0.55; let t = q.pos + q.rot * vec3(l.x.clamp(-h.x, h.x), 0.0, l.z.clamp(-h.y, h.y)); walkable(sim, p, t).then_some(t)
}
/// The end of a line close by whose other end lies at least 40 m nearer to the middle of the next circle.
fn lift(sb: &Sandbox, sim: &Sim, p: Vec3) -> Option<(u32, u8)> {
    let c = sim.storm.next_center; sb.lines.lines.iter().enumerate().filter(|l| !l.1.dead).flat_map(|(k, l)| [(k, 0u8, l.a, l.b), (k, 1, l.b, l.a)]).find(|(_, _, a, b)| { let d = xz(*b - *a).normalize_or(Vec2::X) * 2.4; a.distance_squared(p) < 24.0 * 24.0 && (a.y - p.y).abs() < 2.5 && xz(*a).distance(c) - xz(*b).distance(c) > 40.0 && walkable(sim, p, *a + vec3(d.x, 0.0, d.y)) }).map(|(k, e, ..)| (k as u32, e))
}
