//! Bots using the sandbox. `Assist` runs between `AiDirector::think` and `Sandbox::before` and borrows a bot for a few seconds when it is safe and
//! worth it, by writing its InputFrame like any other brain would.
use crate::*;
#[allow(unused_imports)]
use crate::kinds::*;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum Job { #[default] None, /// walking to this piece of food
    Eat(u32), /// out of a blast or fire, along this yaw, until this time
    Flee(f32, f32), /// shooting this fuel tank because somebody stands beside it, until this time
    Shoot(u32, f32), /// standing in, or walking to, a place in the brine; until this time
    Soak(Vec3, f32), /// to the post of a line at this end (0 = a), then along it; until this time
    Line(u32, u8, f32), /// fishing at this spot, first at this rack for a rod (255 = has one), until this time
    Fish(u16, u16, f32), /// digging up this cache until this time
    Dig(u16, f32), /// grappler in this slot: pull towards this point, until this time
    Hook(u8, Vec3, f32), /// at this fire, until this time
    Warm(u16, f32), /// Launch Pad in this slot: set it down, step on it and glide to this point; until this time
    Pad(u8, Vec2, f32) }
#[derive(Clone, Copy, Debug, Default)]
struct Mind { job: Job, /// has started to eat it
    began: bool, /// thrown up by its pad
    flown: bool, /// no new job before this time
    rest: f32, /// closest it has been to its goal, and when
    best: f32, best_at: f32, yaw: f32 }
/// Time without damage before a bot thinks about food.
const CALM: f32 = 5.0;
pub struct Assist { /// send bots to food; false when the brain gets the list from `Forage::uses` itself
    pub food: bool, m: Vec<Mind>, /// totals for tuning
    pub eaten: u32, pub given_up: u32, pub fled: u32, pub tanks_shot: u32, pub soaked: u32, pub rode: u32, pub fished: u32, pub dug: u32, pub hooked: u32, pub warmed: u32, pub padded: u32, rng: Rng }
impl Assist {
    pub fn new(sim: &Sim) -> Assist { Assist { food: true, m: vec![Mind::default(); sim.actors.len()], eaten: 0, given_up: 0, fled: 0, tanks_shot: 0, soaked: 0, rode: 0, fished: 0, dug: 0, hooked: 0, warmed: 0, padded: 0, rng: Rng::new(0xB07 + sim.actors.len() as u64) } }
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
                Job::Fish(s, r, until) => { let look = (sim.tick + i as u64 * 7) % 30 == 0; // called away: the rod stays here, the brain goes on with a gun in hand
                    if sim.time > until || look && (!idle(a.id) || !Self::safe(sim, i, 55.0)) { self.m[i].job = Job::None; self.m[i].rest = sim.time + 40.0; if a.held() == Some(TideRod) { let n = &mut inputs[i]; n.drop_pressed = true; n.fire = false; n.fire_pressed = false; n.select_slot = None } continue }
                    let (inp, over) = angle(sb, sim, &mut self.m[i], &mut self.rng, i, s, r); if over { self.fished += 1; self.m[i].job = Job::None; self.m[i].rest = sim.time + 90.0 } inputs[i] = inp; continue }
                Job::Dig(k, until) => { let Some(c) = sb.caches.list.get(k as usize) else { self.m[i].job = Job::None; continue }; let look = (sim.tick + i as u64 * 7) % 30 == 0; let over = c.open();
                    if over || sim.time > until || look && (!idle(a.id) || !Self::safe(sim, i, 50.0)) { if over { self.dug += 1 } self.m[i].job = Job::None; self.m[i].rest = sim.time + if over { 6.0 } else { 20.0 }; continue }
                    let m = &mut self.m[i]; let to = xz(c.pos - a.mv.pos); let d = to.length(); let (y, _) = dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)); m.yaw = damp_angle(m.yaw, y, 9.0, DT); let p = dir_to_yaw_pitch(c.pos + Vec3::Y * 0.12 - a.mv.eye()).1;
                    let near = d < 1.35; let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, if near { p } else { 0.0 }, 8.0, DT), ..Default::default() }; if a.selected != 0 { inp.select_slot = Some(0) }
                    if !near { let w = to / d; inp.mv = vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))) } else if a.selected == 0 && (a.mv.pitch - p).abs() < 0.2 { inp.fire = true; inp.fire_pressed = sim.tick % 8 == 0 } inputs[i] = inp; continue }
                Job::Hook(k, p, until) => { if let Some(s) = sb.hooked(a.id) { // steer nothing, watch where it goes
                        self.m[i].began = true; let y = dir_to_yaw_pitch(s.at - a.mv.eye()); let m = &mut self.m[i]; m.yaw = damp_angle(m.yaw, y.0, 8.0, DT); inputs[i] = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, y.1, 8.0, DT), ..Default::default() }; continue }
                    let gun = a.slots.get(k as usize - 1).copied().flatten().is_some_and(|q| Some(q.item) == sb.gear.grappler && q.mag > 0);
                    if self.m[i].began { self.hooked += 1; self.m[i].job = Job::None; self.m[i].rest = sim.time + 1.2; continue } if !gun || sim.time > until { self.m[i].job = Job::None; self.m[i].rest = sim.time + 8.0; continue }
                    let (y, q) = aim_angles_in(&a.mv, a.ads, p, &sim.phys); let m = &mut self.m[i]; m.yaw = damp_angle(m.yaw, y, 10.0, DT); let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, q, 10.0, DT), ..Default::default() };
                    if a.selected != k { inp.select_slot = Some(k) } else if wrap_angle(y - m.yaw).abs() < 0.03 && (a.mv.pitch - q).abs() < 0.03 && a.action.kind == ActionKind::None { inp.fire = sim.tick % 8 < 2; inp.fire_pressed = sim.tick % 8 == 0 } inputs[i] = inp; continue }
                Job::Pad(k, goal, until) => { let m = &mut self.m[i]; let to = goal - xz(a.mv.pos); let far = to.length(); let y = dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0;
                    if m.flown && (a.mv.grounded || a.mv.swimming) && a.mv.mode == MoveMode::Ground { self.padded += 1; m.job = Job::None; m.rest = sim.time + 10.0; continue }
                    if sim.time > until { m.job = Job::None; m.rest = sim.time + 10.0; continue }
                    // in the air: the brain would steer for the place where it once landed
                    if a.mv.mode != MoveMode::Ground || !a.mv.grounded && sb.bodies.get(i).is_some_and(|b| b.loft > 0.0) { m.flown = true; m.yaw = damp_angle(m.yaw, y, 4.0, DT); let up = (a.mv.pos.y - sim.phys.ground(a.mv.pos.x, a.mv.pos.z).max(0.0)).max(1.0);
                        inputs[i] = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, -0.3, 4.0, DT), mv: vec2(0.0, if far < 4.0 { -0.35 } else { saturate(far / (up * 2.3) * 1.35 - 0.15) }), ..Default::default() }; continue }
                    if a.mv.mode == MoveMode::Ground && a.mv.swimming { m.job = Job::None; m.rest = sim.time + 5.0; continue }
                    // one that stands here already does as well, whoever set it down
                    if let Some(p) = sb.springs.list.iter().filter(|d| !d.dead && d.kind == launch::Spring::Pad && d.pos.distance_squared(a.mv.pos) < 4.5 * 4.5).map(|d| d.pos).next() { let w = xz(p - a.mv.pos); let d = w.length().max(1e-3); let w = w / d;
                        m.yaw = damp_angle(m.yaw, dir_to_yaw_pitch(vec3(w.x, 0.0, w.y)).0, 9.0, DT); inputs[i] = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, -0.2, 8.0, DT), mv: vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))), sprint: d > 1.5, ..Default::default() }; continue }
                    if !a.slots.get(k as usize - 1).copied().flatten().is_some_and(|q| Some(q.item) == sb.gear.pad && q.count > 0) { m.job = Job::None; m.rest = sim.time + 5.0; continue }
                    m.yaw = damp_angle(m.yaw, y, 10.0, DT); let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, PAD_LOOK, 10.0, DT), ..Default::default() };
                    if a.selected != k { inp.select_slot = Some(k) } else if a.mv.grounded && wrap_angle(y - m.yaw).abs() < 0.12 && (a.mv.pitch - PAD_LOOK).abs() < 0.08 && a.action.kind == ActionKind::None { inp.fire = sim.tick % 12 < 2; inp.fire_pressed = sim.tick % 12 == 0 } inputs[i] = inp; continue }
                Job::Warm(k, until) => { let look = (sim.tick + i as u64 * 7) % 30 == 0; let Some(f) = sb.fires.list.get(k as usize) else { self.m[i].job = Job::None; continue }; let near = f.near(a.mv.pos); let ready = f.left <= 0.0 && f.rest <= 0.0 && a.res[0] >= fire::COST;
                    if sim.time > until || a.health >= 99.0 || f.left <= 0.0 && !ready || look && !Self::safe(sim, i, 45.0) { if self.m[i].began { self.warmed += 1 } self.m[i].job = Job::None; self.m[i].rest = sim.time + 5.0; continue }
                    // light it, then sit in its warmth and look about; like the bath, at most 6.5 s in one go
                    let m = &mut self.m[i]; if near && !m.began { m.began = true; m.job = Job::Warm(k, sim.time + 6.5) } let to = xz(f.pos - a.mv.pos); let d = to.length(); let go = d > if f.left > 0.0 { 2.4 } else { 1.5 };
                    let y = if go || f.left <= 0.0 { dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0 } else { m.yaw + 0.5 }; m.yaw = damp_angle(m.yaw, y, if go || f.left <= 0.0 { 9.0 } else { 1.5 }, DT); let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, if f.left <= 0.0 { -0.4 } else { 0.0 }, 8.0, DT), ..Default::default() };
                    if go { let w = to / d.max(1e-3); inp.mv = vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))) } else if f.left <= 0.0 { let t = UseTarget { owner: UseOwner::Sandbox, id: fire::USE + k as u32 }; sb.claim(a.id); inp.use_held = a.interact == Some(Interact::Other(t)); inp.use_pressed = inp.use_held && a.interact_t <= 0.0 } inputs[i] = inp; continue }
                _ => {} }
            if self.m[i].job == Job::None && (sim.tick + i as u64 * 11) % 45 == 0 && sim.time > self.m[i].rest && a.gun().is_some() && a.build_piece.is_none() && a.action.kind == ActionKind::None { if let Some(k) = tempting(sb, sim, i) { if self.rng.chance(0.4) { self.m[i].job = Job::Shoot(k, sim.time + 1.8); self.m[i].yaw = a.mv.yaw; continue } } }
            // each bot looks around twice a second, spread over the ticks
            let look = (sim.tick + i as u64 * 7) % 30 == 0;
            if self.m[i].job == Job::None {
                // out of the Squall, out of a losing fight, or a long way to go: the grappler
                if look && sb.gear.grappler.is_some() && sim.time > self.m[i].rest && !a.mv.swimming && a.build_piece.is_none() && matches!(a.action.kind, ActionKind::None) { if let Some(k) = a.slots.iter().position(|q| q.is_some_and(|q| Some(q.item) == sb.gear.grappler && q.mag > 0)) {
                    let far = xz(a.mv.pos).distance(sim.storm.next_center) - sim.storm.next_radius; let hurt = sim.time - a.last_damage_time < 1.5 && a.health + a.shield < 60.0; if hurt || a.in_storm || sim.storm.active && far > 60.0 && idle(a.id) { if let Some(p) = perch(sim, a, hurt && !a.in_storm) { self.m[i] = Mind { job: Job::Hook(k as u8 + 1, p, sim.time + 2.5), yaw: a.mv.yaw, ..Default::default() }; continue } } } }
                // the same three reasons, and a Launch Pad in the bag
                if look && sb.gear.pad.is_some() && sim.time > self.m[i].rest && a.mv.grounded && !a.mv.swimming && a.build_piece.is_none() && matches!(a.action.kind, ActionKind::None) { if let Some(k) = a.slots.iter().position(|q| q.is_some_and(|q| Some(q.item) == sb.gear.pad && q.count > 0)) {
                    let far = xz(a.mv.pos).distance(sim.storm.next_center) - sim.storm.next_radius; let hurt = sim.time - a.last_damage_time < 1.5 && a.health + a.shield < 60.0;
                    if hurt || a.in_storm || sim.storm.active && far > 60.0 && idle(a.id) { if let Some(g) = glide_to(sb, sim, a, hurt && !a.in_storm) { self.m[i] = Mind { job: Job::Pad(k as u8 + 1, g, sim.time + 30.0), yaw: a.mv.yaw, ..Default::default() }; continue } self.m[i].rest = sim.time + 2.0 } } }
                // a line that leads towards the next safe circle saves the walk
                if look && sim.time > self.m[i].rest && sim.storm.active && a.mv.grounded && a.action.kind == ActionKind::None && a.interact.is_none() && idle(a.id) && xz(a.mv.pos).distance(sim.storm.next_center) > sim.storm.next_radius * 0.7 { if let Some((k, e)) = lift(sb, sim, a.mv.pos) { if Self::safe(sim, i, 50.0) { self.m[i] = Mind { job: Job::Line(k, e, sim.time + 6.5), yaw: a.mv.yaw, ..Default::default() }; continue } } }
                // a stake with a rag, and nobody about
                if look && sim.time > self.m[i].rest && a.mv.grounded && !a.mv.swimming && a.action.kind == ActionKind::None && a.interact.is_none() && idle(a.id) {
                    if let Some(k) = sb.caches.list.iter().position(|c| !c.open() && c.pos.distance_squared(a.mv.pos) < 26.0 * 26.0 && (c.pos.y - a.mv.pos.y).abs() < 6.0) { if Self::safe(sim, i, 60.0) && walkable(sim, a.mv.pos, sb.caches.list[k].pos) { self.m[i] = Mind { job: Job::Dig(k as u16, sim.time + 9.0), yaw: a.mv.yaw, ..Default::default() }; continue } } }
                // a quiet moment by the water, inside the circle, with a free pocket: some take a rod
                if look && sim.time > self.m[i].rest && a.mv.grounded && !a.mv.swimming && a.action.kind == ActionKind::None && a.interact.is_none() && idle(a.id) && (a.gun().is_some() || a.slots.iter().flatten().any(|s| gun(s.item, s.rarity).is_some())) && a.slots.iter().filter(|s| s.is_none()).count() >= 2 && (!sim.storm.active || xz(a.mv.pos).distance(sim.storm.next_center) < sim.storm.next_radius * 0.9) {
                    if let Some((s, r)) = water(sb, sim, a) { if self.rng.chance(0.35) && Self::safe(sim, i, 70.0) { self.m[i] = Mind { job: Job::Fish(s, r, sim.time + 32.0), yaw: a.mv.yaw, best: 0.0, best_at: 0.0, ..Default::default() }; continue } self.m[i].rest = sim.time + 20.0 } }
                if !look || sim.time < self.m[i].rest || a.health > 92.0 && a.shield > 90.0 || a.action.kind != ActionKind::None || a.interact.is_some() || !a.mv.grounded || !idle(a.id) { continue }
                if a.shield < 70.0 { if let Some(p) = brine(sb, sim, a.mv.pos) { if Self::safe(sim, i, 60.0) { self.m[i] = Mind { job: Job::Soak(p, sim.time + 7.0), yaw: a.mv.yaw, ..Default::default() }; continue } } }
                if a.health < 70.0 { if let Some(k) = sb.fires.nearest(a.mv.pos, 30.0, a.res[0]) { if walkable(sim, a.mv.pos, sb.fires.list[k].pos + ((a.mv.pos - sb.fires.list[k].pos) * vec3(1.0, 0.0, 1.0)).normalize_or(Vec3::X) * 1.4) && Self::safe(sim, i, 60.0) { self.m[i] = Mind { job: Job::Warm(k as u16, sim.time + 7.0), yaw: a.mv.yaw, ..Default::default() }; continue } } }
                if !self.food { continue }
                let r = if a.health < 60.0 { 22.0 } else { 14.0 };
                let Some((k, p)) = sb.food.nearest(a.mv.pos, r, a.health <= 92.0, a.shield <= 90.0) else { continue };
                if (p.y - a.mv.pos.y).abs() > 2.5 || !Self::safe(sim, i, 60.0) || !walkable(sim, a.mv.pos, p) { self.m[i].rest = sim.time + 4.0; continue }
                self.m[i] = Mind { job: Job::Eat(k), began: false, flown: false, rest: 0.0, best: f32::MAX, best_at: sim.time, yaw: a.mv.yaw };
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
/// The next move of a fishing bot, and whether it is done. `best` = power it wants, `best_at` = when it reacts next.
fn angle(sb: &mut Sandbox, sim: &Sim, m: &mut Mind, rng: &mut Rng, i: usize, s: u16, r: u16) -> (InputFrame, bool) {
    let a = &sim.actors[i]; let id = a.id; let mut inp = InputFrame { yaw: m.yaw, pitch: damp(a.mv.pitch, 0.0, 6.0, DT), ..Default::default() }; let spot = sb.fish.spots[s as usize];
    let slot = a.slots.iter().position(|q| q.is_some_and(|q| q.item == TideRod)).map(|k| k as u8 + 1); let go = |m: &mut Mind, inp: &mut InputFrame, p: Vec3, stop: f32| -> f32 { let to = xz(p - a.mv.pos); let d = to.length(); m.yaw = damp_angle(m.yaw, dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0, 9.0, DT); inp.yaw = m.yaw; if d > stop { let w = to / d; inp.mv = vec2(w.dot(xz(yaw_right(m.yaw))), w.dot(xz(yaw_dir(m.yaw)))) } d };
    let Some(slot) = slot else {
        if m.began { return (inp, true) } let Some(r) = sb.fish.racks.get(r as usize).copied() else { return (inp, true) }; if r.left == 0 { return (inp, true) } let front = r.pos + yaw_dir(r.yaw) * 0.75; let d = go(m, &mut inp, front, 0.35); if d < 1.0 { m.yaw = damp_angle(m.yaw, dir_to_yaw_pitch(r.pos - a.mv.pos).0, 9.0, DT); inp.yaw = m.yaw; sb.claim(id); inp.use_pressed = matches!(a.interact, Some(Interact::Other(t)) if t.id >= fish::RACK && t.owner == UseOwner::Sandbox) && sim.tick % 6 == 0; inp.use_held = inp.use_pressed }
        return (inp, false) };
    if a.selected != slot { inp.select_slot = Some(slot); return (inp, false) }
    let cast = sb.cast(id).copied(); let Some(c) = cast else {
        if m.began || spot.left == 0 { inp.drop_pressed = true; return (inp, false) } // done: somebody else may have the rod
        let from = xz(spot.pos - a.mv.pos).length(); if from > 13.0 { go(m, &mut inp, spot.pos, 0.5); return (inp, false) }
        go(m, &mut inp, spot.pos, 99.0); let y = dir_to_yaw_pitch(spot.pos - a.mv.pos).0; if wrap_angle(y - m.yaw).abs() > 0.03 || !a.mv.grounded || a.action.kind != ActionKind::None { return (inp, false) }
        // the power whose flight ends nearest to the ripples
        let mut best = (f32::MAX, 0.0); for k in 1..=12 { let p = k as f32 / 12.0; let (q, w) = fish::flight(sim, fish::rod_tip(&a.mv, y), fish::launch(y, 0.0, p), |_| {}); let d = xz(q).distance(xz(spot.pos)); if w && d < best.0 { best = (d, p) } } if best.0 > 2.2 { m.began = true; return (inp, false) } m.best = best.1; inp.pitch = 0.0; inp.fire = true; inp.fire_pressed = true; return (inp, false) };
    inp.yaw = m.yaw; match c.stage {
        FishStage::Charge => { m.began = true; inp.pitch = 0.0; inp.fire = c.power < m.best } FishStage::Wait => m.best_at = 0.0,
        FishStage::Bite => { if m.best_at == 0.0 { m.best_at = rng.range(0.22, 1.05) } if c.t >= m.best_at { inp.fire = true; inp.fire_pressed = true; m.best_at = f32::MAX } }
        FishStage::Reel => inp.fire = c.strain < if c.pulling() { 0.4 } else { 0.72 }, _ => {} }
    (inp, false)
}
/// Ripples in reach of a short walk, and a rack with rods unless the bot has one.
fn water(sb: &Sandbox, sim: &Sim, a: &Actor) -> Option<(u16, u16)> {
    let p = a.mv.pos; let has = a.slots.iter().flatten().any(|s| s.item == TideRod);
    let near = |q: Vec3, d: f32| sb.fish.spots.iter().position(|s| s.left > 0 && s.pos.distance_squared(q) < d * d).map(|k| k as u16);
    if has { return near(p, 16.0).map(|s| (s, u16::MAX)) } let (k, r) = sb.fish.racks.iter().enumerate().find(|(_, r)| r.left > 0 && r.pos.distance_squared(p) < 22.0 * 22.0)?; let s = near(r.pos, 18.0)?; walkable(sim, p, r.pos + yaw_dir(r.yaw) * 0.75).then_some((s, k as u16))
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
/// Something to hook: the point that brings a bot furthest towards the next circle, or furthest from where it stands when it only wants to get `away`.
fn perch(sim: &Sim, a: &Actor, away: bool) -> Option<Vec3> {
    let to = sim.storm.next_center - xz(a.mv.pos); let base = if away { a.mv.yaw + 2.6 } else { dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0 }; let mut best = (14.0, None);
    for y in [0.0, 0.25, -0.25, 0.55, -0.55] { for p in [0.06, 0.16, 0.28, 0.42] { let Some((q, _)) = Sandbox::bite(sim, a, base + y, p) else { continue }; let d = xz(q - a.mv.pos); let gain = d.dot(Vec2::from(xz(yaw_dir(base)))) + (q.y - a.mv.pos.y).clamp(0.0, 8.0) * 0.6; if gain > best.0 { best = (gain, Some(q)) } } } best.1
}
/// Where a bot looks to set its pad down in front of its feet.
const PAD_LOOK: f32 = -0.5;
/// Dry ground a glide away, towards the next circle or `away` from the fight, if a pad can stand in that direction.
fn glide_to(sb: &Sandbox, sim: &Sim, a: &Actor, away: bool) -> Option<Vec2> {
    let to = sim.storm.next_center - xz(a.mv.pos); let base = if away { a.mv.yaw + 2.6 } else { dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0 }; let far = if away { 110.0 } else { to.length().min(170.0) };
    [0.0, 0.4, -0.4, 0.8, -0.8].into_iter().find_map(|t| { let y = base + t; if !sb.pad_spot(sim, a, y, PAD_LOOK).2 { return None } let g = xz(a.mv.pos) + xz(yaw_dir(y)) * far; (!sim.water_level(g.x, g.y).is_some_and(|l| l - sim.phys.ground(g.x, g.y) > 0.6)).then_some(g) })
}
/// The end of a line close by whose other end lies at least 40 m nearer to the middle of the next circle.
fn lift(sb: &Sandbox, sim: &Sim, p: Vec3) -> Option<(u32, u8)> {
    let c = sim.storm.next_center; sb.lines.lines.iter().enumerate().filter(|l| !l.1.dead).flat_map(|(k, l)| [(k, 0u8, l.a, l.b), (k, 1, l.b, l.a)]).find(|(_, _, a, b)| { let d = xz(*b - *a).normalize_or(Vec2::X) * 2.4; a.distance_squared(p) < 24.0 * 24.0 && (a.y - p.y).abs() < 2.5 && xz(*a).distance(c) - xz(*b).distance(c) > 40.0 && walkable(sim, p, *a + vec3(d.x, 0.0, d.y)) }).map(|(k, e, ..)| (k as u32, e))
}
