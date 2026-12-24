//! Sound for films made of single pictures: every headless frame is mixed for its 1/60 s, and what belongs to a picture is written out, raw f32, stereo, 48 kHz.
//! `ffmpeg -framerate 60 -i c%04d.png -f f32le -ar 48000 -ac 2 -i FILE ...`
use std::{fs::File, io::{BufWriter, Write}, path::Path};

/// Samples of both channels in 1/60 s.
const STEP: usize = 1600;
pub struct Tape { out: BufWriter<File>, buf: [f32; STEP], bytes: Vec<u8> }
impl Tape {
    pub fn new(path: &Path) -> Result<Tape, String> { let f = File::create(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?; Ok(Tape { out: BufWriter::new(f), buf: [0.0; STEP], bytes: Vec::with_capacity(STEP * 4) }) }
    /// After every frame, or sound and picture drift apart; `keep` when the frame becomes a picture.
    pub fn frame(&mut self, audio: Option<&mut pal_audio::Audio>, keep: bool) -> Result<(), String> {
        self.buf.fill(0.0); if let Some(a) = audio { a.render(&mut self.buf) } if !keep { return Ok(()) }
        self.bytes.clear(); for s in self.buf { self.bytes.extend_from_slice(&s.to_le_bytes()) } self.out.write_all(&self.bytes).map_err(|e| format!("sound: {e}"))
    }
    pub fn finish(mut self) -> Result<(), String> { self.out.flush().map_err(|e| format!("sound: {e}")) }
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn one_sixtieth_per_picture() { let p = std::env::temp_dir().join(format!("pal_tape_{}.f32", std::process::id())); let mut t = Tape::new(&p).unwrap(); for k in 0..90 { t.frame(None, k >= 30).unwrap() } t.finish().unwrap(); let n = std::fs::metadata(&p).unwrap().len(); let _ = std::fs::remove_file(&p); assert_eq!(n, 60 * 800 * 2 * 4) }
}
