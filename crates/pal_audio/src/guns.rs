//! Which clips belong to which gun.
use super::*;
/// Everything one gun type sounds like. `secs` = usual reload, until a real one has been timed
#[derive(Clone, Copy)] pub(crate) struct Kit { pub near: Sfx, pub tail: Sfx, pub far: Sfx, pub mag: Option<([Sfx; 3], f32)>, pub draw: Sfx, pub dry: Sfx, /// case on hard ground, on soft ground, and which is thrown by the shot itself
    pub case: Option<[Sfx; 2]>, /// guns loaded one by one (`mag` = None): opened, one round goes in, ready again
    pub rounds: [Sfx; 3], /// the empty cases stay in the chambers until the gun is opened, and fall then
    pub cases_wait: bool, /// throws a charge that bounces and bursts by its fuse
    pub lobs: bool }
/// What most guns have in common
const PLAIN: Kit = Kit { near: Sfx::ShotAr, tail: Sfx::TailRifle, far: Sfx::FarRifle, mag: None, draw: Sfx::SwapGun, dry: Sfx::DryFire, case: None, rounds: [Sfx::SwapSoft, Sfx::ShellInsert, Sfx::PumpRack], cases_wait: false, lobs: false };
/// Real gun types that have no `ItemKind` yet; see [`Audio::stand_in`]
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum GunVoice { BattleRifle, Minigun, Rocket, HeavyShotgun, BullpupRifle, CompactSmg, CombatShotgun, DoubleBarrel, GrenadeLauncher }
pub(crate) const BATTLE: Kit = Kit { near: Sfx::ShotBattle, tail: Sfx::TailBattle, far: Sfx::FarBattle, mag: Some(([Sfx::MagOutBattle, Sfx::MagInBattle, Sfx::BoltBattle], 2.3)), draw: Sfx::DrawBattle, dry: Sfx::DryBattle, case: Some([Sfx::CaseLarge, Sfx::CaseSoft]), ..PLAIN };
pub(crate) const ROTARY: Kit = Kit { near: Sfx::ShotRotary, tail: Sfx::TailRifle, far: Sfx::FarRotary, mag: None, draw: Sfx::DrawRotary, dry: Sfx::DryRotary, case: Some([Sfx::CaseLarge, Sfx::CaseSoft]), ..PLAIN };
pub(crate) const ROCKET: Kit = Kit { near: Sfx::ShotLauncher, tail: Sfx::TailLauncher, far: Sfx::FarLauncher, mag: Some(([Sfx::RocketOut, Sfx::RocketIn, Sfx::RocketLock], 2.8)), draw: Sfx::DrawRocket, dry: Sfx::DryRocket, case: None, ..PLAIN };
const BRASS: Option<[Sfx; 2]> = Some([Sfx::Casing, Sfx::CaseSoft]); const HULL: Option<[Sfx; 2]> = Some([Sfx::ShellHull, Sfx::CaseSoft]);
pub(crate) const SPAS: Kit = Kit { near: Sfx::ShotSpas, tail: Sfx::TailShotgun, far: Sfx::FarSpas, mag: None, draw: Sfx::DrawSpas, dry: Sfx::DrySpas, case: HULL, ..PLAIN };
pub(crate) const BULLPUP: Kit = Kit { near: Sfx::ShotBullpup, tail: Sfx::TailRifle, far: Sfx::FarBullpup, mag: Some(([Sfx::MagOutBullpup, Sfx::MagInBullpup, Sfx::BoltBullpup], 2.4)), draw: Sfx::DrawBullpup, dry: Sfx::DryBullpup, case: BRASS, ..PLAIN };
pub(crate) const COMPACT: Kit = Kit { near: Sfx::ShotCompact, tail: Sfx::TailLight, far: Sfx::FarCompact, mag: Some(([Sfx::MagOutCompact, Sfx::MagInCompact, Sfx::BoltCompact], 2.5)), draw: Sfx::DrawCompact, dry: Sfx::DryCompact, case: BRASS, ..PLAIN };
pub(crate) const COMBAT: Kit = Kit { near: Sfx::ShotCombat, tail: Sfx::TailTac, far: Sfx::FarCombat, mag: Some(([Sfx::MagOutCombat, Sfx::MagInCombat, Sfx::BoltCombat], 3.2)), draw: Sfx::DrawCombat, dry: Sfx::DryCombat, case: HULL, ..PLAIN };
pub(crate) const HEAVY_PISTOL: Kit = Kit { near: Sfx::ShotHeavyPistol, tail: Sfx::TailPistol, far: Sfx::FarHeavyPistol, mag: Some(([Sfx::MagOutHeavyPistol, Sfx::MagInHeavyPistol, Sfx::BoltHeavyPistol], 1.8)), draw: Sfx::DrawHeavyPistol, dry: Sfx::DryHeavyPistol, case: Some([Sfx::CaseLarge, Sfx::CaseSoft]), ..PLAIN };
pub(crate) const HEAVY_SNIPER: Kit = Kit { near: Sfx::ShotHeavySniper, tail: Sfx::TailSniper, far: Sfx::FarHeavySniper, mag: Some(([Sfx::MagOutHeavySniper, Sfx::MagInHeavySniper, Sfx::BoltHeavySniper], 3.4)), draw: Sfx::DrawHeavySniper, dry: Sfx::DryHeavySniper, case: Some([Sfx::CaseLarge, Sfx::CaseSoft]), ..PLAIN };
pub(crate) const BURST_RIFLE: Kit = Kit { near: Sfx::ShotBurstRifle, tail: Sfx::TailRifle, far: Sfx::FarBurstRifle, mag: Some(([Sfx::MagOutBurstRifle, Sfx::MagInBurstRifle, Sfx::BoltBurstRifle], 2.2)), draw: Sfx::DrawBurstRifle, dry: Sfx::DryBurstRifle, case: BRASS, ..PLAIN };
/// Breaks open: lever, hinge and cases at 0 to 0.3 s, first shell 1.40 s; second shell and shutting move with the reload: 1.99 and 2.22 s of 2.34 s (Rare), 1.88 and 2.10 s of 2.21 s (Epic)
pub(crate) const DOUBLE: Kit = Kit { near: Sfx::ShotDouble, tail: Sfx::TailTac, far: Sfx::FarDouble, mag: Some(([Sfx::OpenDouble, Sfx::LoadDouble, Sfx::ShutDouble], 2.34)), draw: Sfx::DrawDouble, dry: Sfx::DryDouble, case: HULL, cases_wait: true, ..PLAIN };
/// Six chambers in a drum, loaded one by one
pub(crate) const LOBBER: Kit = Kit { near: Sfx::ShotLobber, tail: Sfx::TailLight, far: Sfx::FarLobber, draw: Sfx::DrawLobber, dry: Sfx::DryLobber, rounds: [Sfx::OpenLobber, Sfx::LoadLobber, Sfx::ShutLobber], lobs: true, ..PLAIN };
pub(crate) fn kit(i: ItemKind) -> Option<Kit> {
    use ItemKind::*; Some(match i {
        AssaultRifle => Kit { near: Sfx::ShotAr, tail: Sfx::TailRifle, far: Sfx::FarRifle, mag: Some(([Sfx::MagOutRifle, Sfx::MagInRifle, Sfx::ChargeRifle], 1.995)), draw: Sfx::SwapGun, dry: Sfx::DryFire, case: BRASS, ..PLAIN },
        PumpShotgun => Kit { near: Sfx::ShotPump, tail: Sfx::TailShotgun, far: Sfx::FarShotgun, mag: None, draw: Sfx::DrawShot, dry: Sfx::DryShotgun, case: None, ..PLAIN },
        TacShotgun => Kit { near: Sfx::ShotTac, tail: Sfx::TailTac, far: Sfx::FarTac, mag: None, draw: Sfx::DrawShot, dry: Sfx::DryShotgun, case: HULL, ..PLAIN },
        Smg => Kit { near: Sfx::ShotSmg, tail: Sfx::TailLight, far: Sfx::FarLight, mag: Some(([Sfx::MagOutSmg, Sfx::MagInSmg, Sfx::BoltSmg], 1.52)), draw: Sfx::DrawSmg, dry: Sfx::DrySmg, case: BRASS, ..PLAIN },
        Pistol => Kit { near: Sfx::ShotPistol, tail: Sfx::TailPistol, far: Sfx::FarPistol, mag: Some(([Sfx::MagOutLight, Sfx::MagInLight, Sfx::ChargeLight], 1.52)), draw: Sfx::DrawLight, dry: Sfx::DryPistol, case: BRASS, ..PLAIN },
        Sniper => Kit { near: Sfx::ShotSniper, tail: Sfx::TailSniper, far: Sfx::FarSniper, mag: Some(([Sfx::MagOutHeavy, Sfx::MagInHeavy, Sfx::ChargeHeavy], 2.47)), draw: Sfx::DrawHeavy, dry: Sfx::DrySniper, case: None, ..PLAIN }, Launcher => ROCKET,
        BattleRifle => BATTLE, Minigun => ROTARY, HeavyShotgun => SPAS, BullpupRifle => BULLPUP, CompactSmg => COMPACT, CombatShotgun => COMBAT, HeavyPistol => HEAVY_PISTOL, HeavySniper => HEAVY_SNIPER, BurstRifle => BURST_RIFLE, Revolver => BULLPUP, DrumLauncher => LOBBER, SawnOff => DOUBLE, _ => return i.borrows().and_then(kit) })
}
pub(crate) const SPINS: usize = 4; const L_SPIN: u8 = 210;
#[derive(Clone, Copy)] pub(crate) struct Spin { pub actor: ActorId, mine: bool, pub pos: Vec3, k: f32, up: bool }
impl Audio {
    /// For listening reels: from now on every event of `item` sounds like `voice` (None = like itself again).
    pub fn stand_in(&mut self, item: ItemKind, voice: Option<GunVoice>) { self.stand.retain(|s| s.0 != item); if let Some(v) = voice { self.stand.push((item, v)) } }
    pub(crate) fn kit(&self, i: ItemKind) -> Option<Kit> { match self.stand.iter().find(|s| s.0 == i) { Some((_, v)) => Some(match v { GunVoice::BattleRifle => BATTLE, GunVoice::Minigun => ROTARY, GunVoice::Rocket => ROCKET, GunVoice::HeavyShotgun => SPAS, GunVoice::BullpupRifle => BULLPUP, GunVoice::CompactSmg => COMPACT, GunVoice::CombatShotgun => COMBAT, GunVoice::DoubleBarrel => DOUBLE, GunVoice::GrenadeLauncher => LOBBER }), None => kit(i) } }
    /// The barrels of `actor`'s rotary gun start turning (`up`) or are let go: 0.9 s to full speed, 1.2 s to stand still. Call on both edges.
    pub fn spin(&mut self, actor: ActorId, pos: Vec3, up: bool, local: ActorId) {
        if !pos.is_finite() { return } let mine = actor == local; self.who(if up { Sfx::SpinOn } else { Sfx::SpinOff }, mine, pos, if mine && up { 0.34 } else if mine { 0.8 } else { 1.0 }, 0.0);
        if let Some(s) = self.spins.iter_mut().flatten().find(|s| s.actor == actor) { s.up = up; s.pos = pos; return } if !up { return }
        // more than four at once: the furthest one gives way
        let ear = self.l.pos; let k = match self.spins.iter().position(|s| s.is_none()) { Some(k) => k, None => { let d = |k: usize| self.spins[k].map_or(0.0, |s| if s.mine { 0.0 } else { s.pos.distance(ear) }); (0..SPINS).max_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(0) } }; self.spins[k] = Some(Spin { actor, mine, pos, k: 0.0, up });
    }
    /// Somebody else's gun is a warning: it is there at once and at a pitch that gets through, because its first bullet comes 0.9 s later.
    pub(crate) fn turn_barrels(&mut self, dt: f32) {
        for k in 0..SPINS { let Some(mut s) = self.spins[k] else { continue }; s.k = (s.k + if s.up { dt / 0.9 } else { -dt / 1.2 }).clamp(0.0, 1.0); let tag = LOOP_TAG | (L_SPIN as u32 + k as u32);
            if s.k <= 0.0 && !s.up { self.spins[k] = None; self.send(Cmd::Stop { tag, secs: 0.06 }); continue } self.spins[k] = Some(s);
            self.send(Cmd::Loop(LoopSet { slot: L_SPIN + k as u8, id: Sfx::LoopSpin as u16, gain: if s.mine { 0.044 + 0.393 * s.k.powf(1.3) } else { 0.64 + 0.36 * s.k }, rate: if s.mine { 0.22 + 0.78 * s.k } else { 0.55 + 0.45 * s.k }, lp: 20_000.0, pos: (!s.mine).then_some(s.pos), occ: 0.0, wide: false, threat: if s.mine { 0.0 } else { 0.8 } })) }
    }
    pub(crate) fn drop_gun(&mut self, actor: ActorId) { for s in self.spins.iter_mut().flatten() { if s.actor == actor { s.up = false } } }
    /// The gun was opened and throws its two cases out: they land where the player stands, one after the other
    pub(crate) fn cases_fall(&mut self, case: [Sfx; 2]) { let id = case[!self.hard_floor() as usize]; for k in 0..2 { let secs = 0.56 + 0.11 * k as f32 + self.rng.range(0.0, 0.05); self.play(id, Play { delay: (secs * 48_000.0) as u32, gain: 1.5 - 0.3 * k as f32, pan: 0.15 + 0.25 * k as f32, ..Play::default() }) } }
    /// A launcher's charge hits something at `speed` m/s and flies on. The sound of what it hits: soil, stone, wood or metal; `occ` as in [`Audio::event_occluded`].
    pub fn charge_bounce(&mut self, pos: Vec3, surface: Surface, speed: f32, occ: f32) {
        if !pos.is_finite() || !speed.is_finite() { return } self.lob_seen(pos, Vec3::ZERO);
        let id = match surface { Surface::Wood => Sfx::ChargeWood, Surface::Metal => Sfx::ChargeMetal, Surface::Rock | Surface::Brick | Surface::Concrete | Surface::Glass => Sfx::ChargeStone, Surface::Water => Sfx::Plunge, _ => Sfx::ChargeGround };
        self.play(id, Play { pos: Some(pos), gain: (0.35 + speed / 14.0).clamp(0.35, 1.1), rate: 0.96 + 0.004 * speed.min(20.0), occ, ..Play::default() })
    }
    /// is the player on ground that lets brass ring?
    pub(crate) fn hard_floor(&self) -> bool { matches!(self.floor, Surface::Rock | Surface::Brick | Surface::Concrete | Surface::Metal | Surface::Wood | Surface::Glass) }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// A gun may only be handed out as loot (`ready`) with sounds of its own; until then it may borrow.
    #[test] fn every_finished_gun_has_its_own_sounds() {
        let guns: Vec<&ItemDef> = ITEMS.iter().filter(|d| d.class == ItemClass::Gun).collect(); assert!(guns.len() >= 13); let sets: Vec<(ItemKind, Kit)> = guns.iter().filter(|d| d.ready || d.kind.borrows().is_none()).map(|d| (d.kind, kit(d.kind).unwrap_or_else(|| panic!("{:?} is ready and silent", d.kind)))).collect();
        for (k, (a, x)) in sets.iter().enumerate() { let d = a.def(); assert!(d.belt || x.mag.is_some() || d.hold == Hold::Shotgun || x.rounds[1] != Sfx::ShellInsert, "{a:?} loads without a sound"); for (b, y) in &sets[..k] { assert!(x.near != y.near && x.far != y.far, "{a:?} fires like {b:?}"); if let (Some(m), Some(n)) = (x.mag, y.mag) { assert!(m.0[0] != n.0[0] && m.0[1] != n.0[1], "{a:?} reloads like {b:?}") } if d.hold != Hold::Shotgun { assert!(x.dry != y.dry, "{a:?} clicks like {b:?}") } } }
        // those that are not ready yet already sound right, too
        for d in &guns { assert!(kit(d.kind).is_some(), "{:?} is silent", d.kind); if let Some(o) = d.kind.borrows() { assert!(kit(d.kind).unwrap().near != kit(o).unwrap().near, "{:?} still borrows from {o:?}", d.kind) } }
    }
}
