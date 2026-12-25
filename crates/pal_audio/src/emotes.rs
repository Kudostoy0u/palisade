//! Gestures: the small noises somebody makes while performing one.
use super::*;
use pal_core::emote::EmoteSound;

fn row(s: EmoteSound) -> Sfx {
    use EmoteSound::*;
    match s { Cloth => Sfx::EmoteCloth, Pat => Sfx::EmotePat, Thump => Sfx::EmoteThump, Breath => Sfx::EmoteBreath, Sigh => Sfx::EmoteSigh, Blow => Sfx::EmoteBlow, Sip => Sfx::EmoteSip, Cough => Sfx::EmoteCough, Snap => Sfx::EmoteSnap, Stamp => Sfx::EmoteStamp, Rope => Sfx::EmoteRope, Drip => Sfx::EmoteDrip,
        // a tune in pieces, so that a gesture that is broken off leaves at most one of them behind
        PumpTuneA => Sfx::PumpTuneA, PumpTuneB => Sfx::PumpTuneB, PumpTuneC => Sfx::PumpTuneC, PumpTuneD => Sfx::PumpTuneD, BuoyTuneA => Sfx::BuoyTuneA, BuoyTuneB => Sfx::BuoyTuneB, BuoyTuneC => Sfx::BuoyTuneC,
        PiperTuneA => Sfx::PiperTuneA, PiperTuneB => Sfx::PiperTuneB, PiperTuneC => Sfx::PiperTuneC, PiperTuneD => Sfx::PiperTuneD }
}
impl Audio {
    /// One noise of a gesture, at the performer; heard for 15 m (`EMOTE_EARSHOT`). When each is due: `EmoteDef::sounds_between`.
    pub fn emote(&mut self, s: EmoteSound, pos: Vec3) { if pos.is_finite() { self.at(row(s), pos + Vec3::Y * 1.2, 1.0) } }
}
