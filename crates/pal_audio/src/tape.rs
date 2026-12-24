//! Sound for clips: the same mixer, stepped with the pictures and written to a WAV file.
use super::*;
use std::{fs::File, io::{BufWriter, Seek, SeekFrom, Write}, path::Path};
pub(crate) struct Tape { w: BufWriter<File>, step: f64, /// samples owed that do not fill a frame yet
    owed: f64, frames: u32, saved: u32, buf: Vec<f32> }
fn header(frames: u32) -> [u8; 44] {
    let mut h = [0u8; 44]; let data = frames.saturating_mul(4); let mut put = |at: usize, b: &[u8]| h[at..at + b.len()].copy_from_slice(b);
    put(0, b"RIFF"); put(4, &data.saturating_add(36).to_le_bytes()); put(8, b"WAVEfmt "); put(16, &16u32.to_le_bytes()); put(20, &1u16.to_le_bytes()); put(22, &2u16.to_le_bytes()); put(24, &48_000u32.to_le_bytes()); put(28, &192_000u32.to_le_bytes()); put(32, &4u16.to_le_bytes()); put(34, &16u16.to_le_bytes()); put(36, b"data"); put(40, &data.to_le_bytes()); h
}
impl Tape {
    fn open(path: &Path, step: f32) -> std::io::Result<Tape> { if let Some(d) = path.parent() { std::fs::create_dir_all(d)? } let mut w = BufWriter::new(File::create(path)?); w.write_all(&header(0))?; let step = if step.is_finite() { step.clamp(0.001, 0.25) } else { 1.0 / 60.0 }; Ok(Tape { w, step: step as f64, owed: 0.0, frames: 0, saved: 0, buf: vec![] }) }
    fn save(&mut self) -> std::io::Result<()> { self.saved = self.frames; self.w.seek(SeekFrom::Start(0))?; self.w.write_all(&header(self.frames))?; self.w.seek(SeekFrom::End(0))?; self.w.flush() }
    fn add(&mut self, e: &mut Engine) -> std::io::Result<()> {
        self.owed += self.step * 48_000.0; let n = (self.owed + 1e-6).floor(); self.owed -= n; let n = n as usize; self.buf.resize(n * 2, 0.0); e.render(&mut self.buf);
        for x in &self.buf { self.w.write_all(&((x.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())? }
        self.frames = self.frames.saturating_add(n as u32); if self.frames - self.saved >= 48_000 { self.save()? } Ok(())
    }
}
impl Drop for Tape { fn drop(&mut self) { let _ = self.save(); } }
impl Audio {
    /// For captures: opens no device. Every [`Audio::update`] counts as `step` seconds, whatever the clock says, and appends that much sound to `path` (WAV, 16 bit, stereo,
    /// 48 kHz). Use it instead of `new`; nothing else changes. All sounds are ready when it returns (a few seconds). The file is valid at any time to the last full second, and complete
    /// when `Audio` is dropped. A file that cannot be written is reported once and the game goes on silent.
    pub fn to_wav(path: impl AsRef<Path>, step: f32) -> Audio { let mut a = Self::offline(); match Tape::open(path.as_ref(), step) { Ok(t) => a.tape = Some(t), Err(e) => eprintln!("sound: {}: {e}", path.as_ref().display()) } a }
    pub(crate) fn taped(&mut self) -> Option<f32> { self.tape.as_ref().map(|t| t.step as f32) }
    pub(crate) fn roll(&mut self) { let (Some(t), Some(e)) = (&mut self.tape, &mut self.offline) else { return }; if let Err(x) = t.add(e) { eprintln!("sound: {x}"); self.tape = None } }
}
