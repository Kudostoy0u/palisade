//! Car radio: which vehicle plays which station, from the seat and from the roadside. The tunes are in `music_radio.rs`.
use super::*;

/// Stations in the order of their numbers, 1 first; 0 is off.
pub const STATIONS: [&str; 3] = ["Shoals Radio", "Night Survey", "Salvage FM"];
const TUNES: [Sfx; 3] = [Sfx::RadioShoals, Sfx::RadioNight, Sfx::RadioSalvage];
/// Radios of other people that are heard at a time.
const NEAR: usize = 3;
const L_RADIO: u8 = 150;
/// The player's own has a slot of its own, because it is not a place in the world but the dashboard.
const L_OWN: u8 = L_RADIO + NEAR as u8;
/// What comes through the bodywork, Hz, in `VehicleKind` order: a cab with doors, an open frame, an open boat, a cockpit.
const THROUGH: [f32; VehicleKind::ALL.len()] = [750.0, 2100.0, 1900.0, 900.0];
/// Seconds without a call after which every radio falls silent.
const LOST: f64 = 0.25;

#[derive(Default)]
pub(crate) struct Tuner {
    known: Vec<(VehicleId, u8)>,
    near: [Option<VehicleId>; NEAR],
    own: bool,
    seen: f64,
}

impl Tuner {
    /// How much of the score is left beside the player's own radio: two tunes at a time are none.
    pub(crate) fn score(&self) -> f32 { if self.own { 0.1 } else { 1.0 } }
}

impl Audio {
    /// Call every frame right after [`Audio::vehicles`], with one entry for every occupied vehicle: 0 off, 1 to 3 a station of [`STATIONS`].
    /// A vehicle that is left out is silent, and when the calls stop everything fades. A station plays the same bar in every vehicle.
    pub fn radio(&mut self, all: &[(VehicleId, u8)]) {
        let mut tuner = std::mem::take(&mut self.tuner);
        tuner.seen = self.clock;
        let ride = self.fleet.ride;
        let mut own = None;
        let mut near: [Option<(f32, VehicleId, u8, VehicleKind, Vec3)>; NEAR] = [None; NEAR];
        for &(id, number) in all {
            let Some((kind, pos)) = self.fleet.place(id) else { continue };
            let turned = tuner.known.iter().any(|old| old.0 == id && old.1 != number);
            if turned { self.play(Sfx::RadioKnob, Play { pos: (ride != Some(id)).then_some(pos), ..Play::default() }) }
            if !(1..=TUNES.len() as u8).contains(&number) { continue }
            if ride == Some(id) { own = Some(number); continue }
            let mut entry = (pos.distance(self.l.pos), id, number, kind, pos);
            if entry.0 > Sfx::RadioShoals.def().far { continue }
            for place in &mut near {
                match place {
                    Some(other) if other.0 <= entry.0 => {}
                    Some(other) => std::mem::swap(other, &mut entry),
                    None => { *place = Some(entry); break }
                }
            }
        }
        tuner.known.clear();
        tuner.known.extend_from_slice(all);

        // a vehicle keeps its slot while it is among the nearest, so that nothing jumps
        for slot in 0..NEAR {
            if tuner.near[slot].is_some_and(|id| !near.iter().flatten().any(|n| n.1 == id)) { tuner.near[slot] = None; self.radio_off(L_RADIO + slot as u8) }
        }
        let loud = self.radio_level();
        for (_, id, number, kind, pos) in near.into_iter().flatten() {
            let slot = tuner.near.iter().position(|s| *s == Some(id)).or_else(|| tuner.near.iter().position(|s| s.is_none()));
            let Some(slot) = slot else { continue };
            tuner.near[slot] = Some(id);
            self.radio_on(L_RADIO + slot as u8, number, loud, THROUGH[kind as usize], Some(pos));
        }
        match own {
            Some(number) => self.radio_on(L_OWN, number, 0.62 * loud, 20_000.0, None),
            None => if tuner.own { self.radio_off(L_OWN) },
        }
        tuner.own = own.is_some() && loud > 0.0;
        self.tuner = tuner;
    }

    /// Whoever turned the music off does not want to hear it from a dashboard either.
    pub(crate) fn radio_level(&self) -> f32 { smooth(0.0, 0.3, self.music_set) }

    fn radio_on(&mut self, slot: u8, number: u8, gain: f32, lp: f32, pos: Option<Vec3>) {
        let id = TUNES[(number as usize - 1).min(TUNES.len() - 1)] as u16;
        let occ = if pos.is_some() { 0.3 * self.indoors } else { 0.0 };
        self.send(Cmd::Loop(LoopSet { slot, id, gain, rate: 1.0, lp, pos, occ, wide: false, threat: 0.0 }));
    }

    fn radio_off(&mut self, slot: u8) { self.send(Cmd::Stop { tag: LOOP_TAG | slot as u32, secs: 0.2 }) }

    /// Falls silent when the app stops calling: pause, end of a match.
    pub(crate) fn radio_lost(&mut self) {
        if self.clock - self.tuner.seen <= LOST || self.tuner.known.is_empty() && !self.tuner.own { return }
        self.tuner = Tuner { seen: self.tuner.seen, ..Tuner::default() };
        for slot in L_RADIO..=L_OWN { self.radio_off(slot) }
    }
}
