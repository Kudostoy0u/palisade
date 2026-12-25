//! A match that runs on a server (docs/ONLINE.md). This Mac runs its own player ahead, shows everybody else a moment late and decides nothing.
//! A server on this machine is reached directly, every other one through the encrypted line (`pal_net::road`).
use crate::{connect::Extra, play::{Assets2, Match, MatchCfg}};
use pal_core::*;
use pal_net::{client::Copy, road::{Place, Road}, udp::{Answer, Knock, Slow}, Client, Hello, Link, Tag, PROTOCOL};
use super::{replay::{Keeper, Replay, Shower}, teams::Lineup};
use pal_sim::{net::Cmd, Sim, SimConfig};
use std::{sync::{atomic::{AtomicU64, Ordering}, Arc}, time::{Duration, Instant}};

/// Where to play and as whom. Copies share the key, so that the same place is taken again after leaving.
#[derive(Clone, Debug)]
pub struct Join { pub server: Place, pub name: String, pub key: Arc<AtomicU64>, /// for tests: seconds of delay and jitter each way, share of lost packets
    pub line: [f32; 3], /// for tests: keep this match in a file, or show one from a file
    pub replay: Replay }
/// Seconds without a word before the match is given up.
const GIVE_UP: f32 = 10.0;
/// From here on the player is told that the connection is bad.
const WORRY: f32 = 1.0;
const FRAME: Duration = Duration::from_nanos(16_666_667);

pub struct Online { pub client: Client, link: Slow<Road>, /// asked for by the menus, sent with the next tick
    asked: Option<Cmd>, over: bool, keep: Option<Keeper>, show: Option<Shower> }
/// Packets that have been taken in already.
struct Taken(std::collections::VecDeque<Vec<u8>>);
impl Link for Taken {
    fn send(&mut self, _: &[u8]) {}
    fn recv(&mut self) -> Option<Vec<u8>> { self.0.pop_front() }
}
/// The same, and what is sent goes out.
struct Through<'a> { packets: std::collections::VecDeque<Vec<u8>>, link: &'a mut Slow<Road> }
impl Link for Through<'_> {
    fn send(&mut self, packet: &[u8]) { self.link.send(packet) }
    fn recv(&mut self) -> Option<Vec<u8>> { self.packets.pop_front() }
}
impl Online {
    /// A match from a file goes on without a server and without this Mac's own input.
    pub fn is_shown(&self) -> bool { self.show.is_some() }
    /// The same for a match from a file. Where the player looks; None at the end of the file.
    fn show(&mut self, sim: &mut Sim, extra: &mut Extra) -> Option<(f32, f32)> {
        let (Some(l), Some(v), Some(s)) = (&mut extra.living, &mut extra.vehicle, &mut extra.sandbox) else { return None }; l.live.loose.vehicles(&v.v.snapshots); let t = self.show.as_mut()?.tick()?;
        self.client.tick(&mut Copy { sim, living: &mut l.live, cars: &mut v.v, sandbox: &mut s.sb }, &t.frame, t.cmd, &mut Taken(t.packets)); Some((t.frame.yaw, t.frame.pitch))
    }
    /// One tick: send this player's input, take in what has arrived. Events are in `sim.events`. Some: a match from a file, and where its player looks.
    pub fn tick(&mut self, sim: &mut Sim, extra: &mut Extra, f: &InputFrame) -> Option<(f32, f32)> {
        if self.show.is_some() { let v = self.show(sim, extra); self.over |= v.is_none(); return v }
        let (Some(l), Some(v), Some(s)) = (&mut extra.living, &mut extra.vehicle, &mut extra.sandbox) else { return None }; l.live.loose.vehicles(&v.v.snapshots); let cmd = self.asked.take(); let before = self.client.started();
        let mut copy = Copy { sim: &mut *sim, living: &mut l.live, cars: &mut v.v, sandbox: &mut s.sb };
        if let Some(k) = &mut self.keep { let packets = std::iter::from_fn(|| self.link.recv()).take(256).collect(); k.tick(f, cmd, &packets); self.client.tick(&mut copy, f, cmd, &mut Through { packets, link: &mut self.link }) } else { self.client.tick(&mut copy, f, cmd, &mut self.link) } if !before { self.asked = cmd }
        self.over |= sim.winner.is_some(); None
    }
    pub fn finish_recording(&mut self) { self.keep=None; }
    pub fn ask(&mut self, c: Cmd) { self.asked = Some(c) }
    /// What is left of the last correction, in metres: added to the own body and fading, so that nobody sees a jump.
    pub fn smooth(&self) -> Vec3 { self.client.smooth }
    /// How fast this match should run, 1 = 60 ticks per second.
    pub fn rate(&self) -> f32 { self.client.rate() as f32 }
    /// Seconds without a word, once they are worth telling.
    pub fn waiting(&self) -> Option<f32> { Some(self.client.silence()).filter(|s| *s > WORRY && !self.over) }
    /// Why the match cannot go on.
    pub fn lost(&self) -> Option<String> { (self.client.silence() > GIVE_UP && !self.over).then(|| "The connection to the server was lost. Choose Play to go back to your place.".into()) }
    pub fn line(&self) -> String { let s = &self.client.stats; format!("ticks {} ahead {} snapshots {} lost {} corrections {} largest {:.2} m refused {} of {} placed", s.ticks, self.client.ahead(), s.snapshots, s.lost, s.jumps, s.jump_max, s.refused, s.placed) }
}
impl Drop for Online { fn drop(&mut self) { for _ in 0..3 { self.link.link.send(&[Tag::Bye as u8]) } crate::info!("online", "left: {}", self.line()) } }

/// `--island-number`: the number of this program's island, as `pal_server --pack` says it too. No picture, no line to anybody. For the proof of
/// every release: a server refuses a game with another number.
pub fn island_number(o: &crate::cli::Opts, paths: &crate::paths::Paths) -> i32 {
    match crate::assets::load(o, paths, &Default::default()) {
        Ok((a, _)) => { println!("island {:016x}", pal_net::island_mark(&a.world, &a.reg)); 0 }
        Err(e) => { eprintln!("{e}"); 1 }
    }
}

/// The way in: knock at the server until it answers, or open the file.
type Way = (Slow<Road>, pal_net::Welcome, Option<Keeper>, Option<Shower>);
fn enter(j: &Join, mark: u64, outfit: u8) -> Result<Way, String> {
    if let Replay::Show(file) = &j.replay { let (s, w) = Shower::open(file)?; return Ok((Slow::new(Road::Nowhere, 0.0, 0.0, 0.0), w, None, Some(s))) }
    let link = Road::to(&j.server).map_err(|e| format!("Cannot reach the server: {e}"))?; let [d, u, l] = j.line; let mut link = Slow::new(link, d, u, l);
    let mut k = Knock::new(Hello { protocol: PROTOCOL, build: pal_net::build(), island: mark, key: j.key.load(Ordering::Relaxed), name: j.name.clone(), outfit });
    let w = loop { match k.tick(&mut link) { Answer::Wait => std::thread::sleep(FRAME), Answer::In(w) => break w, Answer::No(r) => return Err(r.text().into()), Answer::Silent => return Err("The server does not answer.".into()) } };
    let keep = match &j.replay { Replay::Keep(file) => Keeper::new(file, &w).map_err(|e|crate::warn!("replay","{e}")).ok(), _ => None }; Ok((link, w, keep, None))
}
/// Knock, build the island's copy, and wait for the first picture of the match. Blocks: call it on the match-building thread.
pub fn join(a: &Assets2, cfg: MatchCfg, j: &Join) -> Result<Match, String> {
    let mark = pal_net::island_mark(&a.world, &a.reg); crate::info!("online", "island {mark:016x}: {} objects, {} loot, {} places, exactly {:x?}", a.world.objects.len(), a.world.loot.len(), a.world.pois.len(), pal_net::island_bits(&a.world));
    let (mut link, w, keep, show) = enter(j, mark, cfg.outfit)?;
    j.key.store(w.key, Ordering::Relaxed);
    let mut sim = Sim::with_mode(a.world.clone(), &a.reg, &SimConfig { seed: 0, bots: w.actors - 1, ground_start: false }, &w.plan(), w.mode); sim.blow_steps = true; let extra = Extra::online(&mut sim, &a.reg, w.sites); let client = Client::new(&mut sim, w);
    while link.recv().is_some() {} // what has piled up meanwhile is old by now
    let mut m = Match::with(sim, extra, None, MatchCfg { autoplay: false, time_scale: 1.0, lineup: Lineup { plan: w.plan(), outfits: vec![] }, mode: w.mode, ..cfg }); m.know_walls(&a.reg); let mut o = Online { client, link, asked: None, over: false, keep, show };
    let t = Instant::now(); while !o.client.started() { if o.over {return Err("Incomplete party replay".into())} if t.elapsed().as_secs_f32() > GIVE_UP { return Err("The server let us in and then said nothing.".into()) } o.tick(&mut m.sim, &mut m.extra, &InputFrame::default()); if !o.is_shown() { std::thread::sleep(FRAME) } }
    crate::info!("online", "in: place {} of {}, tick {}", w.me, w.actors, w.tick); m.net = Some(o); m.sim.events.clear(); m.face(); Ok(m)
}
