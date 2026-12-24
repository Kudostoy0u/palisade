//! Keeping the log on disk. One rule: whatever happens, the last good log is still somewhere in the folder.
//!
//! `survey.log` current, `survey.bak` the one before, `survey.damaged-N` unreadable files set aside, `survey.vN` untouched copy of a newer version's file.
use crate::{file::*, log::*};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, thread::JoinHandle};

/// What happened while opening. Worth a log line; `message()` is for the player.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Note { /// first start
    New, Loaded, /// the current file was damaged or missing; the previous save was used
    FromBackup, /// both were damaged; what could still be read was kept
    Salvaged, /// nothing readable was left. The damaged files are kept beside the new log
    StartedOver, /// written by a later version of the game; the original was copied to `survey.vN`
    Newer(u32), /// the file exists but cannot be read (permissions, disk): this session is not saved, so that nothing gets overwritten
    Unreadable(String) }
impl Note {
    /// One line for the player, None when there is nothing to say.
    pub fn message(&self) -> Option<&'static str> {
        match self { Note::New | Note::Loaded => None, Note::FromBackup => Some("The file with your progress was damaged. The previous copy is in use; at most one match is missing."), Note::Salvaged => Some("The file with your progress was damaged. Most of it could be read."),
            Note::StartedOver => Some("Your progress could not be read, so it starts again. The old file was kept."), Note::Newer(_) => Some("Your progress comes from a newer version. A copy was kept."), Note::Unreadable(_) => Some("Your progress could not be opened. This session will not be saved.") }
    }
}
pub struct Opened { pub store: Store, pub profile: Profile, pub note: Note, /// a match the game did not finish last time (crash, power cut), now paid out: show it once on the menu
    pub recovered: Option<Ledger> }
/// Writes a [`Profile`] to its folder.
pub struct Store { dir: PathBuf, /// the current file is known to be whole, so it may become the backup
    good: bool, frozen: bool, last: Vec<u8>, job: Option<JoinHandle<io::Result<()>>> }
impl Store {
    /// Open the log in `dir` (the app's Application Support folder), creating the folder if needed. Never fails: see [`Note`]. `seed` is used only for a new log.
    pub fn open(dir: &Path, seed: u64) -> Opened {
        let _ = fs::create_dir_all(dir); let mut s = Store { dir: dir.into(), good: false, frozen: false, last: vec![], job: None };
        let read = |n: &str| match fs::read(dir.join(n)) { Ok(b) => Ok(Some(b)), Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None), Err(e) => Err(e.to_string()) };
        let (cur, bak) = match (read(CUR), read(BAK)) { (Err(e), _) => { s.frozen = true; return Opened { store: s, profile: Profile::new(seed), note: Note::Unreadable(e), recovered: None } } (Ok(c), b) => (c, b.ok().flatten()) };
        let found = cur.is_some() || bak.is_some(); let (c, b) = (cur.as_deref().and_then(decode), bak.as_deref().and_then(decode));
        let whole = |x: &Option<(Profile, Health)>| x.as_ref().is_some_and(|x| x.1 != Health::Damaged);
        let (mut profile, note) = if whole(&c) { match c { Some((p, Health::Newer(v))) => (p, Note::Newer(v)), Some((p, _)) => (p, Note::Loaded), None => (Profile::new(seed), Note::New) } }
            else if whole(&b) { (b.map_or_else(|| Profile::new(seed), |b| b.0), Note::FromBackup) }
            else if !found { (Profile::new(seed), Note::New) }
            else { match [c, b].into_iter().flatten().max_by_key(|x| x.0.marks()) { Some(x) => (x.0, Note::Salvaged), None => (Profile::new(seed), Note::StartedOver) } };
        // Put originals somewhere safe before anything may overwrite them; if that fails, do not write at all.
        s.good = matches!(note, Note::Loaded | Note::Newer(_));
        let safe = match &note {
            Note::Newer(v) => { let to = dir.join(format!("survey.v{v}")); to.exists() || fs::copy(dir.join(CUR), to).is_ok() }
            Note::FromBackup => cur.is_none() || s.set_aside(CUR), Note::Salvaged | Note::StartedOver => (cur.is_none() || s.set_aside(CUR)) & (bak.is_none() || s.set_aside(BAK)), _ => true };
        s.frozen = !safe;
        let recovered = profile.bank_interrupted(); if recovered.is_some() || !matches!(note, Note::New | Note::Loaded) { let _ = s.save(&profile); }
        Opened { store: s, profile, note, recovered }
    }
    fn set_aside(&self, name: &str) -> bool { let to = (1..100).map(|i| self.dir.join(format!("survey.damaged-{i}"))).find(|p| !p.exists()); to.is_some_and(|t| fs::rename(self.dir.join(name), t).is_ok()) }
    /// Write now and wait for the disk (5-20 ms on a Mac): for quitting and tests.
    pub fn save(&mut self, p: &Profile) -> io::Result<()> { self.save_in_background(p)?; self.wait() }
    /// Write on another thread. Saves never overtake each other. An error of the previous save is returned here. For the usual
    /// `if profile.take_dirty() { store.save_in_background(&profile) }`.
    pub fn save_in_background(&mut self, p: &Profile) -> io::Result<()> {
        if p.is_staged() { return Err(io::Error::other("a profile staged for pictures is never saved")) }
        let before = self.wait(); if self.frozen { return Err(io::Error::other("your progress could not be opened safely, so it is not overwritten")) }
        let data = encode(p).into_bytes(); if data == self.last && before.is_ok() { return Ok(()) }
        let (dir, keep) = (self.dir.clone(), std::mem::replace(&mut self.good, true)); self.last.clone_from(&data);
        self.job = Some(std::thread::Builder::new().name("survey-log".into()).spawn(move || write(&dir, &data, keep))?); before
    }
    /// Wait for a background save.
    pub fn wait(&mut self) -> io::Result<()> {
        let r = self.job.take().map_or(Ok(()), |j| j.join().unwrap_or_else(|_| Err(io::Error::other("the save thread stopped")))); if r.is_err() { self.last.clear() } r
    }
    pub fn path(&self) -> PathBuf { self.dir.join(CUR) }
}
impl Drop for Store { fn drop(&mut self) { let _ = self.wait(); } }
const CUR: &str = "survey.log";
const BAK: &str = "survey.bak";
/// Current -> backup (by copy), new -> temporary, temporary -> current. A crash between any two steps leaves a whole `survey.log`.
fn write(dir: &Path, data: &[u8], keep: bool) -> io::Result<()> {
    fs::create_dir_all(dir)?; let (cur, id) = (dir.join(CUR), std::process::id());
    if keep { if let Ok(old) = fs::read(&cur) { if matches!(decode(&old), Some((_, h)) if h != Health::Damaged) { put(&dir.join(format!("survey.tmp-b{id}")), &dir.join(BAK), &old)? } } }
    put(&dir.join(format!("survey.tmp-{id}")), &cur, data)?; if let Ok(d) = fs::File::open(dir) { let _ = d.sync_all(); } Ok(())
}
fn put(tmp: &Path, to: &Path, data: &[u8]) -> io::Result<()> {
    let r = (|| { let mut f = fs::File::create(tmp)?; f.write_all(data)?; f.sync_all()?; drop(f); fs::rename(tmp, to) })(); if r.is_err() { let _ = fs::remove_file(tmp); } r
}
