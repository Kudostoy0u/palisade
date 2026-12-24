//! Shots start at the gun as it is drawn, and their fire hangs on it: it goes along with the kick and with a gun that is still coming up.
use crate::*;

/// Where a gun is drawn in this picture.
#[derive(Clone, Copy)]
pub(crate) struct GunAt { actor: ActorId, pub(crate) muzzle: Vec3, pub(crate) dir: Vec3, pub(crate) port: Vec3 }
/// A shot or a tracer of this tick. It waits for `update`, because only then is it known where the gun is drawn.
pub(crate) enum Shot { Fire { actor: ActorId, item: ItemKind, muzzle: Vec3, dir: Vec3, mine: bool }, Tracer { actor: ActorId, item: ItemKind, from: Vec3, to: Vec3, mine: bool }, /// an empty shell thrown out by hand
    Case { actor: ActorId, pos: Vec3, right: Vec3, size: f32, col: Vec3 } }
impl Shot { fn actor(&self) -> ActorId { match *self { Shot::Fire { actor, .. } | Shot::Tracer { actor, .. } | Shot::Case { actor, .. } => actor } } }
/// The burning fire of one shot. The parts are placed relative to the muzzle and to the direction at the moment of the shot.
pub(crate) struct Fire { actor: ActorId, at: Vec3, dir: Vec3, age: f32, parts: Vec<Spawn> }
const MAX_FIRES: usize = 64;
const MAX_SHOTS: usize = 512;

impl Fx {
    /// Tell where a gun is drawn in this picture: muzzle, direction of the barrel, and the port the empty cases come out of (`None`: estimated from the muzzle). Call it after the events and before `update`,
    /// every picture, for every drawn gun; those that do not fire cost nothing. Without it a shot starts and stays where its event put it.
    pub fn gun(&mut self, actor: ActorId, muzzle: Vec3, dir: Vec3, port: Option<Vec3>) {
        let d = dir.normalize_or_zero(); if !(ok(muzzle) && ok(dir) && port.is_none_or(ok)) || d == Vec3::ZERO || !(self.shots.iter().any(|s| s.actor() == actor) || self.fires.iter().any(|f| f.actor == actor) || self.has_barrel(actor)) { return }
        let g = GunAt { actor, muzzle, dir: d, port: port.unwrap_or(muzzle - d * 0.42) }; if let Some(o) = self.guns.iter_mut().find(|g| g.actor == actor) { *o = g } else { self.guns.push(g) }
    }
    pub(crate) fn later(&mut self, s: Shot) { if self.shots.len() < MAX_SHOTS { self.shots.push(s) } }
    pub(crate) fn hang(&mut self, actor: ActorId, at: Vec3, dir: Vec3, parts: Vec<Spawn>) { if self.fires.len() >= MAX_FIRES { self.fires.remove(0); } self.fires.push(Fire { actor, at, dir, age: 0.0, parts }) }
    pub(crate) fn step_held(&mut self, dt: f32) {
        let mut guns = std::mem::take(&mut self.guns);
        for s in std::mem::take(&mut self.shots) { let g = guns.iter().find(|g| g.actor == s.actor()).copied(); match s {
            Shot::Fire { actor, item, muzzle, dir, mine } => { let (p, d) = g.map_or((muzzle, dir), |g| (g.muzzle, g.dir)); if item == ItemKind::Minigun { self.barrel_shot(actor, p, d, mine, g.map(|g| g.port)) } else { self.shot(actor, item, p, d, mine, g) } }
            Shot::Case { pos, right, size, col, .. } => self.casing(g.map_or(pos, |g| g.port), g.map_or(right, |g| g.dir.cross(Vec3::Y).normalize_or(right)), size, col),
            Shot::Tracer { item, from, to, mine, .. } => self.tracer(item, g.map_or(from, |g| g.muzzle), to, mine) } }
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
