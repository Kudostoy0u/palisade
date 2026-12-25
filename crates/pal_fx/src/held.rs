//! Shots start at the gun as it is drawn, and their fire hangs on it: it goes along with the kick and with a gun that is still coming up.
use crate::*;
use pal_core::math::smoothstep;

/// Where a gun is drawn in this picture.
#[derive(Clone, Copy)]
pub(crate) struct GunAt { actor: ActorId, pub(crate) muzzle: Vec3, pub(crate) dir: Vec3, pub(crate) port: Vec3 }
/// A shot or a tracer of this tick. It waits for `update`, because only then is it known where the gun is drawn.
pub(crate) enum Shot { Fire { actor: ActorId, item: ItemKind, muzzle: Vec3, dir: Vec3, mine: bool }, Tracer { actor: ActorId, item: ItemKind, from: Vec3, to: Vec3, mine: bool }, /// the double-barrel is broken open; `left` = seconds until it stands open
    Breech { actor: ActorId, pos: Vec3, left: f32 }, /// an empty shell thrown out by hand
    Case { actor: ActorId, pos: Vec3, right: Vec3, size: f32, col: Vec3 }, /// sparks and smoke of a shot whose barrel is still coming up, out of a sprint; `left` = seconds they still wait for it at most
    Exhaust { actor: ActorId, item: ItemKind, pos: Vec3, dir: Vec3, left: f32, mine: bool }, /// a streak that waits in the same way
    Streak { actor: ActorId, item: ItemKind, from: Vec3, to: Vec3, left: f32, mine: bool } }
impl Shot { fn actor(&self) -> ActorId { match *self { Shot::Fire { actor, .. } | Shot::Tracer { actor, .. } | Shot::Case { actor, .. } | Shot::Breech { actor, .. } | Shot::Exhaust { actor, .. } | Shot::Streak { actor, .. } => actor } } }
/// The burning fire of one shot. The parts are placed relative to the muzzle and to the direction at the moment of the shot.
pub(crate) struct Fire { actor: ActorId, at: Vec3, dir: Vec3, age: f32, parts: Vec<Spawn> }
const MAX_FIRES: usize = 64;
const MAX_SHOTS: usize = 512;
/// Narrower than this (radians) the player looks through a scope.
const SCOPED: f32 = 0.6;

impl Fx {
    /// Tell where a gun is drawn in this picture: muzzle, direction of the barrel, and the port the empty cases come out of (`None`: estimated from the muzzle). Call it after the events and before `update`,
    /// every picture, for every drawn gun; those that do not fire cost nothing. Without it a shot starts and stays where its event put it.
    pub fn gun(&mut self, actor: ActorId, muzzle: Vec3, dir: Vec3, port: Option<Vec3>) {
        let d = dir.normalize_or_zero(); if !(ok(muzzle) && ok(dir) && port.is_none_or(ok)) || d == Vec3::ZERO || !(self.shots.iter().any(|s| s.actor() == actor) || self.fires.iter().any(|f| f.actor == actor) || self.has_barrel(actor)) { return }
        let g = GunAt { actor, muzzle, dir: d, port: port.unwrap_or(muzzle - d * 0.42) }; if let Some(o) = self.guns.iter_mut().find(|g| g.actor == actor) { *o = g } else { self.guns.push(g) }
    }
    pub(crate) fn later(&mut self, s: Shot) { if self.shots.len() < MAX_SHOTS { self.shots.push(s) } }
    pub(crate) fn hang(&mut self, actor: ActorId, at: Vec3, dir: Vec3, parts: Vec<Spawn>) { if self.fires.len() >= MAX_FIRES { self.fires.remove(0); } self.fires.push(Fire { actor, at, dir, age: 0.0, parts }) }
    /// The bullet of a sniper reports its whole way, piece by piece, and it flies along the line of sight, not out of the barrel. Drawn, it leaves the muzzle and slides into its true path over 45 m:
    /// one line instead of two. Behind that it is exactly where the sim has it.
    fn flight(&mut self, actor: ActorId, from: Vec3, to: Vec3, muzzle: Option<Vec3>) -> (Vec3, Vec3) {
        let now = self.time; self.flights.retain(|f| now - f.3 < 0.25);
        if let Some(f) = self.flights.iter_mut().find(|f| f.0 == actor && f.1.distance(from) < 0.3) {
            let gone = f.2.1; let far = gone + from.distance(to); let at = |s: f32| f.2.0 * (1.0 - smoothstep(0.0, 45.0, s)); let r = (from + at(gone), to + at(far)); *f = (actor, to, (f.2.0, far), now); return r
        }
        // the first piece: how far the muzzle lies beside the line this bullet will take
        let a = muzzle.filter(|m| m.distance(from) < 12.0).unwrap_or(from); let dir = self.aim.get(&actor).copied().unwrap_or(to - from).normalize_or(Vec3::NEG_Z); let gone = (to - a).dot(dir).max(0.0); let aside = a + dir * gone - to;
        if self.flights.len() < 16 { self.flights.push((actor, to, (aside, gone), now)) } (a, to + aside * (1.0 - smoothstep(0.0, 45.0, gone)))
    }
    /// Automatic guns show the first round of every burst and then every third one, so the streaks can be told apart and the target stays visible. All others show each shot.
    fn is_traced(&mut self, actor: ActorId, item: ItemKind) -> bool {
        use ItemKind::*; if matches!(item, PumpShotgun | TacShotgun | HeavyShotgun | CombatShotgun | SawnOff | Pistol) { return true }
        let now = self.time; self.rounds.retain(|r| now - r.2 < 0.3); let Some(r) = self.rounds.iter_mut().find(|r| r.0 == actor) else { self.rounds.push((actor, 1, now)); return true };
        r.2 = now; r.1 += 1; r.1 % 3 == 1
    }
    /// The streak of a round starts at the drawn muzzle, once the barrel points along it: an opponent must not see shots coming out of a hip.
    #[allow(clippy::too_many_arguments)]
    fn streak(&mut self, actor: ActorId, item: ItemKind, from: Vec3, to: Vec3, left: f32, mine: bool, g: Option<GunAt>, dt: f32) {
        let a = g.map_or(from, |g| g.muzzle); let low = g.is_some_and(|g| g.dir.dot((to - g.muzzle).normalize_or(g.dir)) < events::UP);
        if low && left > dt * 0.5 { self.later(Shot::Streak { actor, item, from: a, to, left, mine }) } else { self.tracer(item, a, to, mine) }
    }
    pub(crate) fn step_held(&mut self, dt: f32) {
        let mut guns = std::mem::take(&mut self.guns);
        for s in std::mem::take(&mut self.shots) { let g = guns.iter().find(|g| g.actor == s.actor()).copied(); match s {
            Shot::Fire { actor, item, muzzle, dir, mine } => { let (p, d) = g.map_or((muzzle, dir), |g| (g.muzzle, g.dir)); if item == ItemKind::DrumLauncher { self.lob(p) } if item == ItemKind::Minigun { self.barrel_shot(actor, p, d, mine, g.map(|g| g.port)) } else { self.shot(actor, item, p, d, dir.normalize_or(d), mine, g) } }
            Shot::Exhaust { actor, item, pos, dir, left, mine } => { let (p, d) = g.map_or((pos, dir), |g| (g.muzzle, g.dir)); if d.dot(dir) >= events::UP || left - dt <= dt * 0.5 { self.shot_smoke(item, p, d, mine) } else { self.later(Shot::Exhaust { actor, item, pos: p, dir, left: left - dt, mine }) } }
            Shot::Breech { actor, pos, left } => if left > dt * 0.5 { self.later(Shot::Breech { actor, pos, left: left - dt }) } else if let Some(g) = g { self.breech_smoke(g.port, g.dir) }
            Shot::Case { pos, right, size, col, .. } => self.casing(g.map_or(pos, |g| g.port), g.map_or(right, |g| g.dir.cross(Vec3::Y).normalize_or(right)), size, col),
            Shot::Tracer { actor, item: ItemKind::Sniper, from, to, mine } => { // through the scope the gun itself is not to be seen: the round comes up from straight below the sight
                let scoped = mine && self.cam.fov_y < SCOPED; let below = self.cam.pos + self.cam.fwd() * 8.0 - self.cam.rot * Vec3::Y * 8.0 * (self.cam.fov_y * 0.46).tan(); let (a, b) = self.flight(actor, from, to, if scoped { Some(below) } else { g.map(|g| g.muzzle) }); self.slug(a, b, mine) }
            Shot::Tracer { actor, item, from, to, mine } => if self.is_traced(actor, item) { self.streak(actor, item, from, to, 0.05, mine, g, dt) }
            Shot::Streak { actor, item, from, to, left, mine } => self.streak(actor, item, from, to, left - dt, mine, g, dt) } }
        for g in &guns { self.move_barrel(g.actor, g.muzzle, g.dir) }
        let mut fires = std::mem::take(&mut self.fires); let view = self.view;
        fires.retain_mut(|f| {
            let (at, turn) = guns.iter().find(|g| g.actor == f.actor).map_or((f.at, Quat::IDENTITY), |g| (g.muzzle, Quat::from_rotation_arc(f.dir, g.dir))); let mut alive = false;
            for s in &f.parts {
                let t = f.age / s.life.max(0.01); if t >= 1.0 { continue } alive = true; let e = if s.ease == 2.0 { t * (2.0 - t) } else { t }; let size = s.size.0 + (s.size.1 - s.size.0) * e;
                let a = s.alpha * ((1.0 - t) / (1.0 - s.fade.1).max(1e-4)).min(1.0); let pos = at + turn * (s.pos + s.vel * f.age); let stretch = if let Stretch::Fixed(v) = s.stretch { turn * v } else { Vec3::ZERO };
                let Some(z) = view.depth(pos, size.max(stretch.length()) * 0.71) else { continue }; let a = a * math::smoothstep(0.12 + size * 0.12, 0.3 + size * 0.55, z); if a <= 0.004 { continue }
                let c = s.col.0 + (s.col.1 - s.col.0) * t; self.now.push((z, Particle { pos: pos.to_array(), size, color: [c.x, c.y, c.z, a], stretch: stretch.to_array(), rot: s.rot, sprite: s.sprite, additive: s.additive, lit: s.lit, soft: s.soft }))
            }
            f.age += dt; alive
        }); self.fires = fires; guns.clear(); self.guns = guns;
    }
}
