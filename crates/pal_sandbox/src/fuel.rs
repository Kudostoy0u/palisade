//! Fuel stops. A pump that is hit sprays; badly hit it rings an alarm for two seconds and then goes up, takes drums, vehicles and builds nearby with
//! it and leaves burning ground. Everybody can see, hear and outrun it: nothing here explodes without a warning except as part of a chain.
use crate::*;
use pal_core::phys::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TankKind { Pump, Drum }
/// Numbers of one kind of tank. Damage runs from `damage` within `core` metres to `edge` at `radius`.
#[derive(Clone, Copy, Debug)]
pub struct TankRule { pub hp: f32, /// below this it is going to blow
    pub critical: f32, pub fuse: f32, pub radius: f32, pub core: f32, pub damage: f32, pub edge: f32, pub structure: f32 }
pub const fn rule_of(k: TankKind) -> TankRule { match k { TankKind::Pump => TankRule { hp: 130.0, critical: 60.0, fuse: 2.6, radius: 8.0, core: 2.0, damage: 110.0, edge: 15.0, structure: 450.0 },
    TankKind::Drum => TankRule { hp: 45.0, critical: 20.0, fuse: 1.2, radius: 5.0, core: 1.2, damage: 70.0, edge: 10.0, structure: 220.0 } } }
/// One chain can take at most this much from one person within `CAP_SECS`: a full-health player survives any single stop.
pub const CAP: f32 = 120.0;
const CAP_SECS: f32 = 4.0;
/// However much is fired into it: this share of the alarm is always heard.
const HURRY: f32 = 0.7;
/// Burning ground: seconds, damage every half second, damage to wooden pieces every half second.
pub const FIRE: (f32, f32, f32) = (6.0, 6.0, 15.0);
/// Share of a full tank per second at a pump.
pub const REFUEL: f32 = 0.1;
const HOSE: f32 = 4.5;

pub struct Tank { pub kind: TankKind, pub pos: Vec3, pub rot: Quat, pub hp: f32, /// (local position, local direction, seconds since)
    pub leaks: [(Vec3, Vec3, f32); 3], pub leaking: usize, /// seconds left and how long it was
    pub fuse: Option<(f32, f32)>, /// seconds the alarm has rung
    rung: f32, /// who gets the blame
    pub by: Option<ActorId>, pub dead: bool, /// seconds since it blew up
    pub since: f32, pub serving: Option<VehicleId>, cols: Vec<ColliderId> }
impl Tank {
    pub fn mid(&self) -> Vec3 { self.pos + Vec3::Y * if self.kind == TankKind::Pump { 1.0 } else { 0.45 } }
    fn shapes(&self) -> &'static [Shape] { const P: [Shape; 2] = [Shape::Box { c: vec3(0.0, 0.03, 0.0), h: vec3(0.7, 0.13, 0.5), rot: Quat::IDENTITY }, Shape::Box { c: vec3(0.0, 1.0, 0.0), h: vec3(0.37, 0.85, 0.23), rot: Quat::IDENTITY }];
        const D: [Shape; 1] = [Shape::Cyl { c: Vec3::ZERO, r: 0.31, h: 0.92 }]; const W: [Shape; 1] = [Shape::Box { c: vec3(0.0, 0.03, 0.0), h: vec3(0.7, 0.13, 0.5), rot: Quat::IDENTITY }];
        match (self.kind, self.dead) { (TankKind::Pump, false) => &P, (TankKind::Pump, true) => &W, (TankKind::Drum, false) => &D, _ => &[] } }
    /// It has blown up: the stump stands where it stood.
    fn wreck(&mut self, sim: &mut Sim, i: usize, changed: &mut Vec<(Vec3, Vec3)>) {
        self.dead = true; self.since = 0.0; self.fuse = None; self.hp = 0.0; self.leaking = 0; for k in self.cols.drain(..) { sim.phys.remove(k) } let p = self.pos;
        self.cols = sim.phys.add_all(self.shapes(), p, self.rot, 1.0, Owner::Prop(SANDBOX_PROP + i as u32)); if changed.len() < 64 { changed.push((p - vec3(1.0, 0.2, 1.0), p + vec3(1.0, 2.0, 1.0))) }
    }
    /// Is `p` on its skin?
    fn touches(&self, p: Vec3) -> bool { let q = self.rot.inverse() * (p - self.pos); let e = 0.07; match self.kind { TankKind::Pump => q.x.abs() < 0.37 + e && q.z.abs() < 0.23 + e && (0.15..1.85 + e).contains(&q.y), TankKind::Drum => q.x.hypot(q.z) < 0.31 + e && (-e..0.92 + e).contains(&q.y) } }
}
#[derive(Clone, Copy, Debug)]
pub struct Fire { pub pos: Vec3, pub r: f32, pub left: f32, pub by: Option<ActorId>, key: u32 }
/// What the sandbox wants done to a vehicle; the app passes it on. `fuel` as a share of a full tank, `damage` as a weapon would do it to a vehicle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarOut { pub vehicle: VehicleId, pub fuel: f32, pub damage: f32, pub push: Vec3, pub by: Option<ActorId> }

pub struct Fuel { pub tanks: Vec<Tank>, pub fires: Vec<Fire>, pub cars: Vec<VehicleSnapshot>, pub out: Vec<CarOut>, /// per actor: taken from blasts lately, and when that is forgotten
    taken: Vec<(f32, f32)>, near: Vec<Near>, hit: Vec<Owner>, /// objects blasts leave standing
    spare: Vec<u32> }
fn mine(o: Owner) -> bool { matches!(o, Owner::Prop(p) if (SANDBOX_PROP..SANDBOX_PROP * 2).contains(&p)) }
impl Fuel {
    pub fn new(sim: &mut Sim, spots: &[TankSpot], spare: &[u32]) -> Fuel {
        let mut f = Fuel { tanks: Vec::with_capacity(spots.len()), fires: Vec::with_capacity(48), cars: Vec::with_capacity(32), out: Vec::with_capacity(32), taken: vec![(0.0, 0.0); sim.actors.len()], near: Vec::with_capacity(256), hit: Vec::with_capacity(128), spare: spare.to_vec() };
        for s in spots {
            // the world's pump steps aside: the sandbox owns its body from now on
            if let Some(o) = s.object.and_then(|o| sim.objects.get_mut(o as usize)) { o.alive = false; for c in std::mem::take(&mut o.colliders) { sim.phys.remove(c) } }
            let mut t = Tank { kind: s.kind, pos: s.pos, rot: s.rot, hp: rule_of(s.kind).hp, leaks: Default::default(), leaking: 0, fuse: None, rung: 0.0, by: None, dead: false, since: 0.0, serving: None, cols: vec![] };
            t.cols = sim.phys.add_all(t.shapes(), t.pos, t.rot, 1.0, Owner::Prop(SANDBOX_PROP + f.tanks.len() as u32)); f.tanks.push(t);
        }
        f
    }
    /// Damage a tank as a bullet would.
    pub fn damage(&mut self, sim: &mut Sim, i: usize, by: Option<ActorId>, dmg: f32, pos: Vec3, nrm: Vec3) {
        let Some(t) = self.tanks.get_mut(i) else { return }; if t.dead || !(dmg > 0.0) { return } let r = rule_of(t.kind);
        t.hp -= dmg; t.by = by.or(t.by); let inv = t.rot.inverse(); let q = inv * (pos - t.pos);
        if t.leaking < 3 && t.leaks[..t.leaking].iter().all(|l| l.0.distance(q) > 0.22) { t.leaks[t.leaking] = (q, inv * nrm.normalize_or(Vec3::Y), 0.0); t.leaking += 1; sim.events.push(GameEvent::Sandbox(SandboxEvent::FuelHit { tank: i as u32, by, pos, nrm })) }
        match &mut t.fuse { // shooting on makes it quicker, but never instant
            Some(f) => f.0 = f.0.min((f.0 - dmg * 0.012).max(r.fuse * HURRY - t.rung)),
            None if t.hp <= r.critical => { t.fuse = Some((r.fuse, r.fuse)); sim.events.push(GameEvent::Sandbox(SandboxEvent::FuelAlarm { tank: i as u32, pos: t.mid(), secs: r.fuse })) } None => {} }
    }
    /// How much of `d` person `v` still has to take: blasts and falling roofs share one limit.
    pub(crate) fn allow(&mut self, v: usize, d: f32, now: f32) -> f32 { let Some(k) = self.taken.get_mut(v) else { return 0.0 }; if now > k.1 { *k = (0.0, now + CAP_SECS) } let d = d.min(CAP - k.0).max(0.0); k.0 += d; d }
    /// Take the hits of this tick out of the event list.
    pub fn listen(&mut self, sim: &mut Sim, from: usize) {
        let mut v: [(usize, Option<ActorId>, f32, Vec3, Vec3); 24] = [(0, None, 0.0, Vec3::ZERO, Vec3::Y); 24]; let mut n = 0; let tanks = &self.tanks;
        let mut add = |i: usize, by, d, p, m| if n < v.len() { v[n] = (i, by, d, p, m); n += 1 };
        for h in hook::hits(sim, SANDBOX_PROP, tanks.len()) { let i = h.prop as usize; let t = &tanks[i]; if t.dead { continue } if t.touches(h.pos) { add(i, h.by, h.dmg, h.pos, h.nrm); continue }
            // a blast: it has to see the tank
            let d = t.mid().distance(h.pos); if sim.phys.line_clear(h.pos, t.mid(), mine) { add(i, h.by, remap(d, 1.0, 6.0, 140.0, 40.0), t.mid(), (h.pos - t.mid()).normalize_or(Vec3::Y)) } }
        for e in sim.events.get(from..).unwrap_or(&[]) { match e {
            GameEvent::Vehicle(VehicleEvent::Impact { pos, nrm, speed, vehicle, .. }) => if let Some(i) = tanks.iter().position(|t| !t.dead && xz(t.pos).distance(xz(*pos)) < 1.2) { let by = self.cars.iter().find(|c| c.id == *vehicle).and_then(|c| c.driver); add(i, by, speed * 8.0, *pos, *nrm) },
            _ => {} } }
        for h in &v[..n] { self.damage(sim, h.0, h.1, h.2, h.3, h.4) }
    }
    pub fn step(&mut self, sim: &mut Sim, rng: &mut Rng, changed: &mut Vec<(Vec3, Vec3)>) {
        for i in 0..self.tanks.len() { let t = &mut self.tanks[i]; if t.dead { t.since = (t.since + DT).min(99.0); continue } for l in &mut t.leaks[..t.leaking] { l.2 += DT }
            if let Some(f) = &mut t.fuse { f.0 -= DT; t.rung += DT; if f.0 <= 1e-4 { self.blow(sim, rng, i, changed) } } }
        for f in &mut self.fires { f.left -= DT } let ev = &mut sim.events; self.fires.retain(|f| { if f.left <= 0.0 { ev.push(GameEvent::Sandbox(SandboxEvent::FireOut { pos: f.pos })) } f.left > 0.0 });
        if sim.tick % 30 == 0 && !self.fires.is_empty() { self.burn(sim) }
        self.serve(sim);
    }
    fn blow(&mut self, sim: &mut Sim, rng: &mut Rng, i: usize, changed: &mut Vec<(Vec3, Vec3)>) {
        let t = &mut self.tanks[i]; let (kind, by, base) = (t.kind, t.by, t.pos); let r = rule_of(kind); let c = t.mid();
        if let Some(v) = t.serving.take() { sim.events.push(GameEvent::Sandbox(SandboxEvent::RefuelStop { vehicle: v, pos: base })) }
        t.wreck(sim, i, changed);
        sim.events.push(GameEvent::Explosion { pos: c, radius: r.radius }); sim.events.push(GameEvent::Sandbox(SandboxEvent::FuelBlast { tank: i as u32, by, pos: c, radius: r.radius, drum: kind == TankKind::Drum }));
        let at = |d: f32| if d > r.radius { 0.0 } else { remap(d, r.core, r.radius, r.damage, r.edge) };
        // people first, while the walls that cover them still stand. Each of head, chest and legs in the open counts
        for v in 0..sim.actors.len() { let a = &sim.actors[v]; if !a.alive || a.mv.pos.distance_squared(c) > (r.radius + 2.0).powi(2) { continue }
            let m = a.center(); let body = [m, a.mv.eye(), a.mv.pos + Vec3::Y * 0.35]; let near = body.iter().map(|q| q.distance(c)).fold(f32::MAX, f32::min) - 0.25; let seen = body.iter().filter(|q| sim.phys.line_clear(c, **q, mine)).count();
            let mut d = at(near.max(0.0)) * [0.0, 0.6, 0.85, 1.0][seen]; if d <= 0.0 { continue } d = self.allow(v, d, sim.time); if d <= 0.0 { continue }
            if hook::harm(sim, v, by, d, m) && sim.actors[v].alive { let push = (m - c).normalize_or(Vec3::Y); sim.actors[v].mv.knock((push + Vec3::Y * 0.5) * 7.5 * d / r.damage) } }
        for o in &self.cars { let d = (o.pos.distance(c) - 1.4).max(0.0); let k = at(d); if k > 0.0 && sim.phys.line_clear(c, o.pos + Vec3::Y * 0.4, |w| mine(w) || matches!(w, Owner::Prop(_))) { let p = ((o.pos - c).normalize_or(Vec3::Y) + Vec3::Y * 0.6) * 6.0 * k / r.damage; push(&mut self.out, CarOut { vehicle: o.id, fuel: 0.0, damage: k * 2.5, push: p, by }) } }
        // chain: later, one after another, after two or three strokes of the bell, so it can be heard and run from
        for k in 0..self.tanks.len() { let o = &self.tanks[k]; if o.dead || k == i || o.mid().distance(c) > r.radius || !sim.phys.line_clear(c, o.mid(), mine) { continue } let s = 0.6 + rng.f() * 0.35 + o.mid().distance(c) * 0.03; let o = &mut self.tanks[k]; o.by = by.or(o.by);
            if o.fuse.map_or(true, |f| f.0 > s) { if o.fuse.is_none() { sim.events.push(GameEvent::Sandbox(SandboxEvent::FuelAlarm { tank: k as u32, pos: o.mid(), secs: s })) } o.fuse = Some((s, s)) } }
        // builds and objects
        let e = r.radius * 0.7; let (mut near, mut hit) = (std::mem::take(&mut self.near), std::mem::take(&mut self.hit)); near.clear(); hit.clear(); sim.phys.gather(c - e, c + e, &mut near);
        for n in &near { let q = c.clamp(n.lo, n.hi); if matches!(n.owner, Owner::Piece(_) | Owner::Object(_)) && !hit.contains(&n.owner) && q.distance(c) < e && !matches!(n.owner, Owner::Object(o) if self.spare.contains(&o)) { hit.push(n.owner); hook::harm_solid(sim, n.owner, r.structure, q) } } self.near = near; self.hit = hit;
        self.scorch(sim, i, by);
    }
    /// What burns where tank `i` stood. Always the same for one tank, so that it does not have to be told to other machines.
    fn scorch(&mut self, sim: &Sim, i: usize, by: Option<ActorId>) {
        let Some(t) = self.tanks.get(i) else { return }; let (base, pump) = (t.pos, t.kind == TankKind::Pump); let key = (i as u32) << 2; let mut g = Rng::new(0xF12E ^ (i as u64) << 8); self.ignite(sim, base, if pump { 3.4 } else { 2.3 }, by, key);
        if pump { for k in 0..2 { let a = g.f() * 3.0 + k as f32 * 3.14; self.ignite(sim, base + vec3(a.cos(), 0.0, a.sin()) * g.range(3.0, 4.2), g.range(1.5, 2.2), by, key + 1 + k as u32) } }
    }
    /// The state of a tank, as another machine says. `dead` = seconds since it blew up.
    pub(crate) fn hear(&mut self, sim: &mut Sim, i: usize, dead: Option<f32>, fuse: Option<(f32, f32)>, serving: Option<VehicleId>, changed: &mut Vec<(Vec3, Vec3)>) {
        let Some(t) = self.tanks.get_mut(i) else { return }; t.serving = serving.filter(|_| dead.is_none()); if t.dead { return }
        let Some(s) = dead else { t.fuse = fuse; return }; t.wreck(sim, i, changed); t.since = s; if s >= FIRE.0 { return } self.scorch(sim, i, None); for f in &mut self.fires { if f.key >> 2 == i as u32 { f.left = FIRE.0 - s } }
    }
    pub(crate) fn hear_leak(&mut self, i: usize, k: usize, pos: Vec3, dir: Vec3, age: f32) { let Some(t) = self.tanks.get_mut(i).filter(|t| !t.dead && k < 3 && k <= t.leaking) else { return }; if k == t.leaking { t.leaking += 1; t.leaks[k] = (pos, dir, age) } }
    /// Time goes on for the eye and the ear. Nothing blows up and nobody is hurt.
    pub(crate) fn coast(&mut self) { for t in &mut self.tanks { if t.dead { t.since = (t.since + DT).min(99.0); continue } for l in &mut t.leaks[..t.leaking] { l.2 += DT } if let Some(f) = &mut t.fuse { f.0 = (f.0 - DT).max(0.0) } } self.fires.retain_mut(|f| { f.left -= DT; f.left > 0.0 }) }
    fn ignite(&mut self, sim: &Sim, p: Vec3, r: f32, by: Option<ActorId>, key: u32) {
        let y = sim.phys.raycast(p + Vec3::Y * 1.0, Vec3::NEG_Y, 12.0, mine).map_or_else(|| sim.phys.ground(p.x, p.z), |h| h.pos.y); if sim.water_level(p.x, p.z).is_some_and(|l| l > y) { return }
        if self.fires.len() >= 48 { self.fires.remove(0); } self.fires.push(Fire { pos: vec3(p.x, y, p.z), r, left: FIRE.0, by, key });
    }
    /// Every half second: one dose for whoever stands in fire, however many fires overlap there.
    fn burn(&mut self, sim: &mut Sim) {
        for v in 0..sim.actors.len() { let a = &sim.actors[v]; if !a.alive { continue } let p = a.mv.pos; let Some(f) = self.fires.iter().find(|f| f.left > 1.0 && xz(f.pos).distance_squared(xz(p)) < f.r * f.r && (-0.8..1.3).contains(&(p.y - f.pos.y))) else { continue }; hook::harm(sim, v, f.by, FIRE.1, p + Vec3::Y * 0.5); }
        let (mut near, mut hit) = (std::mem::take(&mut self.near), std::mem::take(&mut self.hit)); hit.clear();
        for f in &self.fires { if f.left < 1.0 { continue } near.clear(); sim.phys.gather(f.pos - vec3(f.r, 0.3, f.r), f.pos + vec3(f.r, 1.2, f.r), &mut near);
            for n in &near { let Owner::Piece(id) = n.owner else { continue }; let q = f.pos.clamp(n.lo, n.hi); if hit.contains(&n.owner) || xz(q).distance(xz(f.pos)) > f.r || sim.build.pieces.get(&id).map_or(true, |p| p.res != Resource::Wood) { continue } hit.push(n.owner); hook::harm_solid(sim, n.owner, FIRE.2, q) } }
        self.near = near; self.hit = hit;
    }
    /// Slow vehicles beside a sound pump fill up by themselves: no key, no menu, and no reason to sit still for long.
    fn serve(&mut self, sim: &mut Sim) {
        for t in &mut self.tanks { if t.kind != TankKind::Pump { continue }
            let ok = |c: &&VehicleSnapshot| c.vel.length_squared() < 2.2 && c.fuel < 0.995 && c.stage < 3 && xz(c.pos).distance(xz(t.pos)) < HOSE && (c.pos.y - t.pos.y).abs() < 3.0;
            let new = if t.dead || t.fuse.is_some() { None } else { self.cars.iter().filter(ok).min_by(|a, b| a.pos.distance_squared(t.pos).total_cmp(&b.pos.distance_squared(t.pos))) }.map(|c| c.id);
            if new != t.serving { if let Some(v) = t.serving { sim.events.push(GameEvent::Sandbox(SandboxEvent::RefuelStop { vehicle: v, pos: t.pos })) } if let Some(v) = new { sim.events.push(GameEvent::Sandbox(SandboxEvent::RefuelStart { vehicle: v, pos: t.pos })) } t.serving = new }
            if let Some(v) = new { push(&mut self.out, CarOut { vehicle: v, fuel: REFUEL * DT, ..Default::default() }) } }
    }
    /// Closest tank about to blow whose blast reaches `p`, and how far along it is.
    pub fn warning(&self, p: Vec3) -> Option<(Vec3, f32)> { self.tanks.iter().filter_map(|t| t.fuse.filter(|_| t.mid().distance(p) < rule_of(t.kind).radius + 2.5).map(|f| (f.0, t.mid(), 1.0 - f.0 / f.1.max(0.01)))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|w| (w.1, w.2)) }
    /// Is this a bad place to be right now? Returns the middle of the trouble.
    pub fn danger(&self, p: Vec3) -> Option<Vec3> { self.warning(p).map(|w| w.0).or_else(|| self.fires.iter().find(|f| xz(f.pos).distance(xz(p)) < f.r + 0.6 && (p.y - f.pos.y).abs() < 2.0).map(|f| f.pos)) }
    pub fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for t in &self.tanks { if t.pos.distance_squared(eye) > (range * 3.0).powi(2) { continue } let m = match (t.kind, t.dead) { (TankKind::Pump, false) => models::PUMP, (TankKind::Pump, true) => models::PUMP_WRECK, (TankKind::Drum, false) => models::DRUM, _ => models::DRUM_WRECK };
            // it shudders harder and harder before it goes
            let (mut p, mut q) = (t.pos, t.rot); if let Some((l, d)) = t.fuse { let k = 1.0 - l / d.max(0.01); let s = (l * 71.0).sin() * 0.012 * (0.3 + k); p += t.rot * vec3(s, (l * 53.0).sin().abs() * 0.01 * k, 0.0); q *= Quat::from_rotation_z(s * 0.8) } f(m, p, q, 1.0) }
    }
    pub fn ambience(&self, eye: Vec3, range: f32, f: &mut impl FnMut(Ambience)) {
        let near = |p: Vec3| p.distance_squared(eye) < range * range;
        for (i, t) in self.tanks.iter().enumerate() { if t.dead || !near(t.pos) { continue } let key = (i as u32) << 3;
            for (n, l) in t.leaks[..t.leaking].iter().enumerate() { let k = lerp(1.0, 0.3, saturate(l.2 / 9.0)); f(Ambience { key: key + n as u32, kind: AmbienceKind::FuelLeak, pos: t.pos + t.rot * l.0, dir: t.rot * l.1, size: 1.6 * k, k }) }
            if let Some((l, d)) = t.fuse { f(Ambience { key: key + 4, kind: AmbienceKind::FuelAlarm, pos: t.mid(), dir: Vec3::Y, size: rule_of(t.kind).radius, k: saturate(1.0 - l / d.max(0.01)) }) }
            if let Some(c) = t.serving.and_then(|v| self.cars.iter().find(|c| c.id == v)) { let p = t.pos + Vec3::Y * 1.05; let d = c.pos - p; f(Ambience { key: key + 5, kind: AmbienceKind::Hose, pos: p, dir: d.normalize_or(Vec3::Y), size: d.length(), k: 1.0 }) } }
        for x in &self.fires { if near(x.pos) { f(Ambience { key: 0x4000_0000 + x.key, kind: AmbienceKind::Fire, pos: x.pos, dir: Vec3::Y, size: x.r, k: saturate(x.left / 1.6) * saturate((FIRE.0 - x.left) * 5.0) }) } }
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for t in &self.tanks { u(t.hp.to_bits() as u64); u(t.fuse.map_or(0, |f| f.0.to_bits() as u64) + t.dead as u64); u(t.leaking as u64) } for f in &self.fires { u(f.pos.x.to_bits() as u64); u(f.left.to_bits() as u64) } }
}
fn push(v: &mut Vec<CarOut>, c: CarOut) { if v.len() < 256 { v.push(c) } }
