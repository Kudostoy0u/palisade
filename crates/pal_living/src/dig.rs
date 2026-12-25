//! Somebody left a spade standing in the sand, and what he was digging for is still there: three blows with the pickaxe beside it bring it up, once a match.
//! Only the rules change (a find on the ground, one event), so a client needs nothing of its own.
use pal_core::*;
use pal_sim::*;

/// The one switch. false: a spade is only a spade.
pub const DIG: bool = true;
const SPADE: &str = "clutter/spade";
const BLOWS: u8 = 3; /// so near to the spade a blow counts, metres
const NEAR: f32 = 1.2; /// bots hear the digging this far
const LOUD: f32 = 14.0;
/// What people bury on a beach, with its weight and how many: never a gun, so nobody has to dig to keep up.
const FINDS: [(ItemKind, f32, u32); 4] = [(ItemKind::ShieldSmall, 34.0, 2), (ItemKind::Bandage, 26.0, 3), (ItemKind::AmmoLight, 20.0, 60), (ItemKind::AmmoMedium, 20.0, 40)];

#[derive(Default)]
pub struct Digs { /// every spade by its object, and the blows it has had
    pub all: Vec<(u32, u8)> }
impl Digs {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Digs { let Some(mesh) = reg.get(SPADE).filter(|_| DIG) else { return Digs::default() }; Digs { all: sim.world.objects.iter().enumerate().filter(|(_, o)| o.mesh == mesh).map(|(i, _)| (i as u32, 0)).collect() } }
    /// After the sim's step. `from`: the first event of this tick. The spade itself may be broken by then: its place counts.
    pub fn step(&mut self, sim: &mut Sim, from: usize, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        if self.all.is_empty() || sim.phase == Phase::Lobby { return }
        for e in from.min(sim.events.len())..sim.events.len() {
            let (pos, by) = match sim.events[e] { GameEvent::Impact { pos, .. } => { let Some(i) = sim.actors.iter().position(|a| a.action.kind == ActionKind::Swing && a.strike.is_some_and(|s| s.0 == pos)) else { continue }; (pos, i as ActorId) } GameEvent::HarvestHit { pos, actor, .. } => (pos, actor), _ => continue };
            let w = sim.world.clone(); let Some((d, at)) = self.all.iter_mut().filter(|d| d.1 < BLOWS).filter_map(|d| { let p = w.objects.get(d.0 as usize)?.pos; let v = pos - p; (vec2(v.x, v.z).length() < NEAR && v.y.abs() < 1.0).then_some((d, p)) }).min_by(|a, b| a.1.distance_squared(pos).total_cmp(&b.1.distance_squared(pos))) else { continue };
            d.1 += 1; if heard.len() < 64 { heard.push((by, at, LOUD)) } if d.1 < BLOWS { continue }
            let object = d.0; let (item, _, n) = FINDS[sim.rng.weighted(&FINDS.map(|f| f.1)).min(FINDS.len() - 1)]; let back = sim.actors.get(by as usize).map_or(Vec3::ZERO, |a| (a.mv.pos - at).with_y(0.0).normalize_or(Vec3::ZERO));
            sim.spawn_pickup(Stack::new(item, item.def().rarity.0, n), at + Vec3::Y * 0.35, back * 1.2 + Vec3::Y * 4.2); sim.events.push(GameEvent::Living(LivingEvent::Crumbled { object, what: LooseKind::Castle, pos: at, actor: Some(by) }));
        }
    }
    pub(crate) fn restore(&mut self) { for d in &mut self.all { d.1 = 0 } }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for d in self.all.iter().filter(|d| d.1 > 0) { u((d.0 as u64) << 8 | d.1 as u64) } }
}
