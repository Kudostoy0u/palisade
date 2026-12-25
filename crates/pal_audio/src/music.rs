//! Recorded score. Each family shares a playhead and frame count.
//! Workers decode stereo signed 16-bit PCM once before publishing to the mixer.
use crate::{bank::{make_stem, Stem}, dsp::*};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track { Menu, Drop, Tension1, Tension2, Tension3, Victory, Defeat, /// four bars that bring the flight home when boots touch the ground
    Landing, /// fourth tension layer, for the last few players: the motif in minor over running strings
    Final, /// the voice each further member of the party adds to the lobby
    Mate2, Mate3, Mate4 }
impl Track { pub const N: usize = 12; pub const ALL: [Track; 12] = [Track::Menu, Track::Drop, Track::Tension1, Track::Tension2, Track::Tension3, Track::Victory, Track::Defeat, Track::Landing, Track::Final, Track::Mate2, Track::Mate3, Track::Mate4];
    pub fn bpm(self) -> f32 { match self { Track::Menu | Track::Mate2 | Track::Mate3 | Track::Mate4 => 90.0, Track::Drop | Track::Landing => 120.0, Track::Tension1 | Track::Tension2 | Track::Tension3 | Track::Final => 100.0, Track::Victory => 104.0, Track::Defeat => 76.0 } }
    /// samples per 4/4 bar; every piece starts on a bar line
    pub fn bar(self) -> f32 { 240.0 / self.bpm() * SR }
    /// layers that share one playhead
    pub fn layered(self) -> bool { matches!(self, Track::Tension1 | Track::Tension2 | Track::Tension3 | Track::Final) }
    /// The piece whose playhead this one follows, so that layers stay together to the sample.
    pub fn lead(self) -> Track { if self.layered() { Track::Tension1 } else if matches!(self, Track::Mate2 | Track::Mate3 | Track::Mate4) { Track::Menu } else { self } } }


pub struct Mixed { pub l: Vec<f32>, pub r: Vec<f32>, pub looped: bool }

pub fn mix(t: Track) -> Mixed {
    use Track::*;
    macro_rules! song { ($name:literal) => {
        include_bytes!(concat!("../media/b17/", $name, ".pcm")).as_slice()
    }}
    let pcm = match t {
        Menu => song!("menu"),
        Drop => song!("drop"),
        Landing => song!("land"),
        Tension1 => song!("tension"),
        Tension2 => song!("drums"),
        Tension3 => song!("pulse"),
        Final => song!("final"),
        Victory => song!("win"),
        Defeat => song!("loss"),
        Mate2 => song!("mate2"),
        Mate3 => song!("mate3"),
        Mate4 => song!("mate4"),
    };
    let (l, r) = pcm.chunks_exact(4).map(|x| (
        i16::from_le_bytes([x[0],x[1]]) as f32 / 32768.,
        i16::from_le_bytes([x[2],x[3]]) as f32 / 32768.,
    )).unzip();
    Mixed { l, r, looped: !matches!(t, Victory|Defeat|Landing) }
}
fn target(t: Track) -> f32 { match t { Track::Menu => -20.0, Track::Mate2 => -27.5, Track::Mate3 => -26.0, Track::Mate4 => -26.5, Track::Drop => -17.0, Track::Tension1 => -26.0, Track::Tension2 => -24.0, Track::Tension3 => -21.5, Track::Victory => -13.5, Track::Defeat => -17.0, Track::Landing => -18.5, Track::Final => -21.5 } }
pub fn stereo_loudness(l: &[f32], r: &[f32]) -> f32 { let p = |v: &[f32]| 10f32.powf(loudness(v, 0.0) / 10.0); 10.0 * (p(l) + p(r)).max(1e-12).log10() }
pub fn render(t: Track) -> Stem { let m = mix(t); let g = db(target(t) - stereo_loudness(&m.l, &m.r)); make_stem(&m.l, &m.r, g, m.looped) }
