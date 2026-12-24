//! What hit the watched player, from where and how hard, for the arc on the screen (`HudState.blows`) and the push of light on the picture (`FrameScene.blow`).
//! Hits from one side within a second are one blow that grows; it keeps its torn shape while it does, so a burst pulses instead of flickering.
use pal_core::*;

const LIFE: f32 = 1.2;
/// Hits closer together than this are one shot (pellets, shield and health of one bullet), the same window as the camera's.
const SAME: f32 = 0.08;
struct Hit { from: Option<Vec3>, age: f32, amount: f32, kind: BlowKind, seed: f32 }
#[derive(Default)]
pub struct Blows { list: Vec<Hit>, storm: bool, count: u32, me: ActorId }
fn flat(from: Vec3, me: Vec3) -> Vec3 { let d = from - me; vec3(d.x, 0.0, d.z).normalize_or_zero() }

impl Blows {
    /// `me` = who is watched, `pos` = their feet, `of` = where an actor stands.
    pub fn event(&mut self, e: &GameEvent, me: ActorId, pos: Vec3, of: &dyn Fn(ActorId) -> Option<Vec3>) {
        if me != self.me { self.clear(); self.me = me } // somebody else is watched now
        match *e {
            GameEvent::StormDamage { actor } if actor == me => self.storm = true,
            GameEvent::Damage { target, by, amount, shield, .. } if target == me => {
                let squall = std::mem::take(&mut self.storm) && by.is_none(); let from = by.filter(|b| *b != me).and_then(of);
                self.add(from, pos, amount, if squall { BlowKind::Squall } else if shield { BlowKind::Shield } else { BlowKind::Health });
            }
            GameEvent::ShieldBreak { actor, .. } if actor == me => if let Some(h) = self.list.iter_mut().filter(|h| h.age < SAME).min_by(|a, b| a.age.total_cmp(&b.age)) { h.kind = BlowKind::ShieldBroken; h.amount += 20.0 },
            // a bullet that goes past the chest at less than 1.7 m, and does not end there
            GameEvent::Tracer { actor, from, to, .. } if actor != me => {
                let (c, d) = (pos + Vec3::Y * 1.2, to - from); let t = (c - from).dot(d) / d.length_squared().max(1e-4);
                if t > 0.0 && t < 1.0 && from.distance(c) > 6.0 && to.distance(c) > 1.7 && (from + d * t).distance(c) < 1.7 && self.list.iter().all(|h| h.age > 0.25) { self.add(Some(from), pos, 6.0, BlowKind::NearMiss) }
            }
            _ => {}
        }
    }
    fn add(&mut self, from: Option<Vec3>, me: Vec3, amount: f32, kind: BlowKind) {
        if !amount.is_finite() || amount <= 0.0 { return }
        let near = |h: &Hit| match (h.from, from) { (Some(a), Some(b)) => flat(a, me).dot(flat(b, me)) > 0.77, (None, None) => (h.kind == BlowKind::Squall) == (kind == BlowKind::Squall), _ => false };
        if let Some(h) = self.list.iter_mut().find(|h| near(h)) {
            h.amount = (h.amount * (1.0 - h.age / LIFE).max(0.0) + amount).min(140.0); h.from = from; if h.kind != BlowKind::ShieldBroken || h.age > 0.35 { h.kind = kind }
            if h.age > SAME { h.age = 0.0 } return
        }
        if self.list.len() >= 6 { self.list.remove(0); } self.count += 1; self.list.push(Hit { from, age: 0.0, amount, kind, seed: (self.count % 97) as f32 * 1.73 });
    }
    pub fn update(&mut self, dt: f32) { self.storm = false; for h in &mut self.list { h.age += dt } self.list.retain(|h| h.age < LIFE) }
    pub fn clear(&mut self) { self.list.clear(); self.storm = false }
    /// `pos`, `yaw` = the view; an arc turns with it.
    pub fn fill(&self, out: &mut Vec<Blow>, pos: Vec3, yaw: f32) {
        out.clear(); out.extend(self.list.iter().map(|h| Blow { yaw: h.from.map(|p| math::wrap_angle(math::dir_to_yaw_pitch(p - pos).0 - yaw)), age: h.age, amount: h.amount, kind: h.kind, seed: h.seed }));
    }
    /// The strongest blow of the moment: direction on the screen (+y down, zero = all round), strength fading over 0.45 s, kind.
    pub fn light(blows: &[Blow]) -> [f32; 4] {
        let s = |b: &Blow| if b.kind == BlowKind::NearMiss { 0.0 } else { (b.amount / 70.0).clamp(0.0, 1.0).sqrt() * (1.0 - b.age / 0.45).max(0.0) };
        let Some(b) = blows.iter().max_by(|a, b| s(a).total_cmp(&s(b))) else { return [0.0; 4] }; let (x, y) = b.yaw.map_or((0.0, 0.0), |y| (-y.sin(), -y.cos())); [x, y, s(b), b.kind as u8 as f32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FOE: Vec3 = Vec3::new(0.0, 0.0, -20.0);
    fn hit(b: &mut Blows, by: Option<ActorId>, amount: f32, shield: bool) { b.event(&GameEvent::Damage { target: 0, by, amount, head: false, shield, pos: Vec3::Y }, 0, Vec3::ZERO, &|a| Some(if a == 1 { FOE } else { -FOE })) }
    fn see(b: &Blows, yaw: f32) -> Vec<Blow> { let mut v = vec![]; b.fill(&mut v, Vec3::ZERO, yaw); v }
    #[test]
    fn a_burst_from_one_side_is_one_growing_blow() {
        let mut b = Blows::default(); hit(&mut b, Some(1), 20.0, false); let seed = see(&b, 0.0)[0].seed; b.update(0.1); hit(&mut b, Some(1), 20.0, false); hit(&mut b, Some(2), 9.0, false);
        let v = see(&b, 0.0); assert_eq!(v.len(), 2); assert!(v[0].amount > 35.0 && v[0].age == 0.0 && v[0].seed == seed); assert!(v[0].yaw.unwrap().abs() < 1e-3 && v[1].yaw.unwrap().abs() > 3.1);
        let l = Blows::light(&v); assert!(l[1] < -0.99 && l[2] > 0.5, "from ahead is up on the screen: {l:?}"); b.update(2.0); assert!(see(&b, 0.0).is_empty()); assert_eq!(Blows::light(&[]), [0.0; 4]);
    }
    #[test]
    fn turning_left_moves_the_arc_to_the_right() { let mut b = Blows::default(); hit(&mut b, Some(1), 20.0, false); let l = Blows::light(&see(&b, 1.0)); assert!(l[0] > 0.8, "{l:?}") }
    #[test]
    fn kinds() {
        let mut b = Blows::default(); hit(&mut b, Some(1), 10.0, true); assert_eq!(see(&b, 0.0)[0].kind, BlowKind::Shield);
        b.event(&GameEvent::ShieldBreak { actor: 0, pos: Vec3::Y }, 0, Vec3::ZERO, &|_| None); hit(&mut b, Some(1), 15.0, false); let v = see(&b, 0.0); assert_eq!((v.len(), v[0].kind), (1, BlowKind::ShieldBroken));
        let mut b = Blows::default(); b.event(&GameEvent::StormDamage { actor: 0 }, 0, Vec3::ZERO, &|_| None); hit(&mut b, None, 1.0, false); let v = see(&b, 0.0); assert_eq!((v[0].yaw, v[0].kind), (None, BlowKind::Squall));
    }
    #[test]
    fn the_bullet_that_breaks_a_shield_is_one_blow() {
        let mut b = Blows::default(); hit(&mut b, Some(1), 12.0, true); b.event(&GameEvent::ShieldBreak { actor: 0, pos: Vec3::Y }, 0, Vec3::ZERO, &|_| None); hit(&mut b, Some(1), 23.0, false);
        let v = see(&b, 0.0); assert_eq!((v.len(), v[0].kind), (1, BlowKind::ShieldBroken)); assert!((v[0].amount - 55.0).abs() < 0.1, "both parts and the break: {}", v[0].amount);
    }
    #[test]
    fn only_a_close_bullet_is_a_near_miss() {
        let shot = |x: f32, to: f32| { let mut b = Blows::default(); b.event(&GameEvent::Tracer { actor: 1, item: ItemKind::Smg, from: vec3(x, 1.2, -20.0), to: vec3(x, 1.2, to) }, 0, Vec3::ZERO, &|_| None); see(&b, 0.0).len() };
        assert_eq!((shot(1.0, 20.0), shot(4.0, 20.0), shot(1.0, -10.0), shot(0.0, 0.0)), (1, 0, 0, 0));
    }
}
